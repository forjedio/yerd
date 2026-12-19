//! `ProxyServer::serve` - accept loops + per-connection hyper service -
//! `ProxyServer::serve_tunnel`, the loopback-only tunnel origin listener, and
//! `ProxyServer::serve_lan_site` (in [`lan`]), one site on its own LAN port.

mod lan;

pub use lan::LanSiteBinding;

use std::collections::HashMap;
use std::future::Future;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::Arc;
use std::time::Duration;

use http::header::{
    ACCEPT, ALLOW, AUTHORIZATION, CACHE_CONTROL, CONTENT_SECURITY_POLICY,
    CONTENT_SECURITY_POLICY_REPORT_ONLY, CONTENT_TYPE, COOKIE, HOST, LOCATION, RETRY_AFTER, SERVER,
    SET_COOKIE, WWW_AUTHENTICATE,
};
use http::{HeaderValue, Method, StatusCode};
use http_body_util::BodyExt;
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;
use tokio::sync::Notify;
use tokio_rustls::TlsAcceptor;
use yerd_core::site_process::{
    has_forwarding_header, request_origin, RequestOrigin, LOADING_RETRY_AFTER,
};
use yerd_core::{
    match_rule, PhpVersion, ResponseHeader, Route, RouteRule, Site, SiteKind, SiteRouter,
    UpstreamTarget, WebTool, WebToolBackend,
};

use crate::admission::{hold_lease, Admission, AdmitRequest};
use crate::backend::Backend;
use crate::client_tls::ProxyClientTls;
use crate::error::ProxyError;
use crate::forward::{
    bytes_body, empty_body, fcgi, http as http_fwd, owned_bytes_body, proxy as proxy_fwd,
    script_file, static_file, upgrade, BoxBody,
};
use crate::insights::{RequestClock, RequestInfo, RequestTap, Ticket};
use crate::pure::cgi_params;
use crate::pure::insights_ignore::is_insights_ignored;
use crate::pure::query;
use crate::pure::redirect::{build_redirect_uri, directory_redirect_location};
use crate::pure::response_headers;
use crate::pure::route_rules::match_route;
use crate::pure::try_files::{has_hidden_component, is_hidden_request, is_php_source};
use crate::pure::tunnel::{
    basic_auth_password, keep_out_of_shared_caches, normalize_host, password_matches,
};
use crate::pure::unbound::{self, PickerSite};
use crate::pure::warmup;
use crate::tls::build_server_config;
use crate::traits::{BackendResolver, CertStore, LoginTokenConsumer};

/// Query param carrying a one-click login token: a `WordPress` site's (see
/// [`consume_login_token_if_present`]) or a web tool's (see
/// [`serve_web_tool`]).
const LOGIN_TOKEN_PARAM: &str = "yerd_login_token";

/// Body of the `403` a web tool answers to anything but a local browser.
const WEB_TOOL_FORBIDDEN: &[u8] =
    b"Yerd's web tools are only available from a browser on this computer.\n";

/// Body of the `503` for a web tool backend this proxy cannot serve.
const WEB_TOOL_UNAVAILABLE: &[u8] = b"This Yerd web tool is not available right now.\n";

/// Router shared between the proxy's request path (read) and the daemon's
/// mutation path (write-replace). Reads are brief and uncontended - each
/// request takes a read guard only long enough to resolve + clone its
/// [`yerd_core::Site`]; the daemon swaps the whole router under a write guard
/// when a site is parked/linked/unlinked or its PHP version changes.
pub type SharedRouter = Arc<tokio::sync::RwLock<yerd_core::SiteRouter>>;

/// One public host's entry in the tunnel route map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TunnelRoute {
    /// The local site name the public host serves.
    pub site: String,
    /// The share password, when the site is protected by HTTP basic auth.
    pub password: Option<String>,
}

/// The tunnel listener's `normalized public host -> route` map, owned and
/// rebuilt by the daemon and read per request by [`ProxyServer::serve_tunnel`].
/// Same pattern as [`SharedRouter`]: brief read guards, whole-map swaps.
pub type SharedTunnelRoutes = Arc<tokio::sync::RwLock<HashMap<String, TunnelRoute>>>;

/// Parameters for [`ProxyServer::serve_tunnel`].
pub struct TunnelBinding {
    /// The bound loopback listener `cloudflared` dials as its origin.
    pub listener: TcpListener,
    /// The public host route map.
    pub routes: SharedTunnelRoutes,
    /// The `WordPress` public-URL `auto_prepend_file` script, when the daemon
    /// wrote one. `None` disables the override.
    pub public_url_prepend: Option<PathBuf>,
}

/// Discriminator threaded into each per-request service so the redirect
/// rule knows whether the connection arrived on the HTTP or HTTPS
/// listener.
#[derive(Clone, Copy, Debug)]
enum Listener {
    Http,
    Https,
}

/// HTTPS-related parameters for [`ProxyServer::serve`].
pub struct HttpsBinding<C: CertStore> {
    /// The bound TCP listener (caller obtained from `PortBinder::bind_pair`
    /// and converted via `tokio::net::TcpListener::from_std`).
    pub listener: TcpListener,
    /// Public port the HTTP→HTTPS redirect should target - not
    /// necessarily what `listener.local_addr()` reports (rootless mode may
    /// bind 8443 while a live privileged-port redirect, e.g. `yerd elevate
    /// ports`'s macOS port forwarder, makes 443 the port to advertise instead).
    /// Shared (not a plain `u16`) so the daemon can flip it as that redirect
    /// goes up or down, without restarting the proxy to pick up the change.
    pub public_port: Arc<AtomicU16>,
    /// Cert lookup. Arc-wrapped so the SNI resolver can clone cheaply.
    pub cert_store: Arc<C>,
}

/// Top-level proxy entry point.
pub struct ProxyServer;

impl ProxyServer {
    /// Run until `shutdown` resolves.
    ///
    /// Spawns one task per accepted connection; cancels them on shutdown
    /// via an internal `Notify`. In-flight requests run to their (hyper-
    /// default) timeouts.
    /// `peer_filter` (set from `config.lan_enabled`) filters connections on
    /// **both** the HTTP and HTTPS accept loops by [`yerd_core::is_lan_source`]
    /// before serving: a peer whose source address is not RFC1918 / link-local /
    /// loopback is dropped. It is a blast-radius reducer for the `0.0.0.0` bind in
    /// LAN mode - a source-address check only, not authentication, and it does not
    /// enforce a particular subnet or interface (a private-range VPN peer, for
    /// example, still passes).
    #[allow(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        clippy::fn_params_excessive_bools
    )]
    pub async fn serve<R, C, S, L>(
        http_listener: TcpListener,
        https: Option<HttpsBinding<C>>,
        router: SharedRouter,
        backend_resolver: Arc<R>,
        login_tokens: Arc<L>,
        login_prepend_script: Option<std::path::PathBuf>,
        symlink_protection: Arc<AtomicBool>,
        client_tls: Arc<ProxyClientTls>,
        peer_filter: bool,
        shutdown: S,
    ) -> Result<(), ProxyError>
    where
        R: BackendResolver,
        C: CertStore,
        S: Future<Output = ()> + Send + 'static,
        L: LoginTokenConsumer,
    {
        crate::tls::init_crypto_once();

        let notify = Arc::new(Notify::new());

        let notify_for_shutdown = notify.clone();
        let shutdown_task = tokio::spawn(async move {
            shutdown.await;
            notify_for_shutdown.notify_waiters();
        });

        let redirect_port = https.as_ref().map(|h| h.public_port.clone());
        let tls_acceptor = https
            .as_ref()
            .map(|h| TlsAcceptor::from(build_server_config(h.cert_store.clone())));
        let https_listener_opt = https.map(|h| h.listener);

        let http_router = router.clone();
        let http_resolver = backend_resolver.clone();
        let http_login_tokens = login_tokens.clone();
        let http_login_prepend = login_prepend_script.clone();
        let http_symlink_protection = symlink_protection.clone();
        let http_client_tls = client_tls.clone();
        let http_notify = notify.clone();
        let http_accept = tokio::spawn(async move {
            let notified = http_notify.notified();
            tokio::pin!(notified);
            loop {
                tokio::select! {
                    biased;
                    () = &mut notified => break,
                    accepted = http_listener.accept() => {
                        match accepted {
                            Ok((stream, peer)) => {
                                if peer_filter && !yerd_core::is_lan_source(peer.ip()) {
                                    continue;
                                }
                                let router = http_router.clone();
                                let resolver = http_resolver.clone();
                                let login_tokens = http_login_tokens.clone();
                                let login_prepend = http_login_prepend.clone();
                                let symlink_protection = http_symlink_protection.clone();
                                let client_tls = http_client_tls.clone();
                                tokio::spawn(serve_http_connection(
                                    stream, peer, router, resolver, login_tokens, login_prepend, redirect_port.clone(), symlink_protection, client_tls,
                                ));
                            }
                            Err(e) => {
                                tracing::debug!(
                                    target: "yerd_proxy::accept",
                                    error = %e,
                                    "HTTP accept failed",
                                );
                            }
                        }
                    }
                }
            }
        });

        let tls_accept = if let (Some(listener), Some(acceptor)) =
            (https_listener_opt, tls_acceptor)
        {
            let router = router.clone();
            let resolver = backend_resolver.clone();
            let login_tokens = login_tokens.clone();
            let login_prepend_script = login_prepend_script.clone();
            let symlink_protection = symlink_protection.clone();
            let secure_client_tls = client_tls.clone();
            let notify_https = notify.clone();
            Some(tokio::spawn(async move {
                let notified = notify_https.notified();
                tokio::pin!(notified);
                loop {
                    tokio::select! {
                        biased;
                        () = &mut notified => break,
                        accepted = listener.accept() => {
                            match accepted {
                                Ok((stream, peer)) => {
                                    if peer_filter && !yerd_core::is_lan_source(peer.ip()) {
                                        continue;
                                    }
                                    let router = router.clone();
                                    let resolver = resolver.clone();
                                    let login_tokens = login_tokens.clone();
                                    let login_prepend = login_prepend_script.clone();
                                    let symlink_protection = symlink_protection.clone();
                                    let acceptor = acceptor.clone();
                                    let client_tls = secure_client_tls.clone();
                                    tokio::spawn(serve_https_connection(
                                        stream, peer, router, resolver, login_tokens, login_prepend, acceptor, symlink_protection, client_tls,
                                    ));
                                }
                                Err(e) => {
                                    tracing::debug!(
                                        target: "yerd_proxy::accept",
                                        error = %e,
                                        "HTTPS accept failed",
                                    );
                                }
                            }
                        }
                    }
                }
            }))
        } else {
            None
        };

        let _ = http_accept.await;
        if let Some(h) = tls_accept {
            let _ = h.await;
        }
        let _ = shutdown_task.await;
        Ok(())
    }

    /// Serve the tunnel origin listener until `shutdown` resolves.
    ///
    /// Plain HTTP/1.1 (with upgrades) on a loopback socket that only
    /// `cloudflared` dials, so there is no peer filter. Each request is routed
    /// by its **public** `Host` through `binding.routes`, gated by the site's
    /// share password if one is set, and then served by the same dispatch tail
    /// as the main listeners - presented to PHP as HTTPS on port 443 with the
    /// public host, never redirected to HTTPS, and never consuming a one-click
    /// login token. An unmapped host, or a mapped host whose site no longer
    /// exists, answers `404`.
    pub async fn serve_tunnel<R, S>(
        binding: TunnelBinding,
        router: SharedRouter,
        backend_resolver: Arc<R>,
        symlink_protection: Arc<AtomicBool>,
        client_tls: Arc<ProxyClientTls>,
        shutdown: S,
    ) -> Result<(), ProxyError>
    where
        R: BackendResolver,
        S: Future<Output = ()> + Send + 'static,
    {
        crate::tls::init_crypto_once();
        let TunnelBinding {
            listener,
            routes,
            public_url_prepend,
        } = binding;
        let ctx = Arc::new(TunnelCtx {
            routes,
            router,
            resolver: backend_resolver,
            symlink_protection,
            client_tls,
            public_url_prepend,
        });
        tokio::pin!(shutdown);
        loop {
            tokio::select! {
                biased;
                () = &mut shutdown => break,
                accepted = listener.accept() => {
                    match accepted {
                        Ok((stream, peer)) => {
                            tokio::spawn(serve_tunnel_connection(stream, peer, ctx.clone()));
                        }
                        Err(e) => {
                            tracing::debug!(
                                target: "yerd_proxy::accept",
                                error = %e,
                                "tunnel accept failed",
                            );
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

/// Shared state for every tunnel connection.
struct TunnelCtx<R> {
    routes: SharedTunnelRoutes,
    router: SharedRouter,
    resolver: Arc<R>,
    symlink_protection: Arc<AtomicBool>,
    client_tls: Arc<ProxyClientTls>,
    public_url_prepend: Option<PathBuf>,
}

async fn serve_tunnel_connection<R: BackendResolver>(
    stream: tokio::net::TcpStream,
    peer: SocketAddr,
    ctx: Arc<TunnelCtx<R>>,
) {
    let server_addr = stream
        .local_addr()
        .unwrap_or_else(|_| "0.0.0.0:0".parse().unwrap_or(([0, 0, 0, 0], 0).into()));
    let io = TokioIo::new(stream);
    let svc = service_fn(move |req| handle_tunnel_request(req, peer, server_addr, ctx.clone()));
    let conn = hyper::server::conn::http1::Builder::new()
        .serve_connection(io, svc)
        .with_upgrades();
    let _ = conn.await;
}

/// Tunnel service entry point. Infallible, like [`handle_request`].
async fn handle_tunnel_request<R: BackendResolver>(
    req: Request<Incoming>,
    peer_addr: SocketAddr,
    server_addr: SocketAddr,
    ctx: Arc<TunnelCtx<R>>,
) -> Result<Response<BoxBody>, std::convert::Infallible> {
    match dispatch_tunnel(req, peer_addr, server_addr, &ctx).await {
        Ok(resp) => Ok(resp),
        Err(e) => Ok(failed_tunnel_response(&e)),
    }
}

/// The `500` answering a tunnelled request whose handling failed, logged here.
fn failed_tunnel_response(e: &ProxyError) -> Response<BoxBody> {
    tracing::warn!(
        target: "yerd_proxy::request",
        error = %e,
        "tunnel request failed",
    );
    internal_error_response()
}

/// Route one tunnelled request: public host lookup, the share-password gate
/// (stripping `Authorization` once it passes, so the password never reaches PHP
/// or an upstream), site lookup by name in the live router, then
/// [`serve_routed`] as HTTPS on port 443.
///
/// The gate's `401` carries only the site's CORS headers. Every response
/// behind a password, including a `404` for a vanished site and the `500` for
/// a failed request, is kept out of shared caches, since the edge's cache key
/// ignores `Authorization` and a cached page would bypass the gate.
async fn dispatch_tunnel<R: BackendResolver>(
    mut req: Request<Incoming>,
    peer_addr: SocketAddr,
    server_addr: SocketAddr,
    ctx: &TunnelCtx<R>,
) -> Result<Response<BoxBody>, ProxyError> {
    let Some(host) = req
        .headers()
        .get(HOST)
        .and_then(|v| v.to_str().ok())
        .and_then(normalize_host)
    else {
        return Ok(tunnel_not_found_response());
    };
    let Some(route) = ctx.routes.read().await.get(&host).cloned() else {
        return Ok(tunnel_not_found_response());
    };

    if let Some(expected) = route.password.as_deref() {
        let authorized = req
            .headers()
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(basic_auth_password)
            .is_some_and(|given| password_matches(&given, expected));
        if !authorized {
            let headers = ctx.router.read().await.shared_response_headers(&route.site);
            let mut resp = unauthorized_response();
            response_headers::apply_cors(&mut resp, headers.as_deref().unwrap_or_default());
            return Ok(resp);
        }
        req.headers_mut().remove(AUTHORIZATION);
    }

    let result = serve_shared_site(req, &host, &route.site, peer_addr, server_addr, ctx).await;
    if route.password.is_none() {
        return result;
    }
    let mut resp = result.unwrap_or_else(|e| failed_tunnel_response(&e));
    keep_out_of_shared_caches(resp.headers_mut());
    Ok(resp)
}

/// The part of [`dispatch_tunnel`] after the share-password gate: site lookup
/// by name in the live router (a miss is `404`), then [`serve_routed`] as
/// HTTPS on port 443.
async fn serve_shared_site<R: BackendResolver>(
    req: Request<Incoming>,
    host: &str,
    site_name: &str,
    peer_addr: SocketAddr,
    server_addr: SocketAddr,
    ctx: &TunnelCtx<R>,
) -> Result<Response<BoxBody>, ProxyError> {
    let (site, matched, rule, headers) = {
        let guard = ctx.router.read().await;
        let Some(site) = guard.get(site_name).cloned() else {
            return Ok(tunnel_not_found_response());
        };
        let (matched, rule) = site_path_rules(&guard, &site, req.uri().path());
        let headers = guard.shared_response_headers(site.name());
        (site, matched, rule, headers)
    };

    let prepend = match ctx.public_url_prepend.as_deref() {
        Some(script) if ctx.resolver.is_wordpress(&site).await => PrependSource::PublicUrl {
            script,
            url: format!("https://{host}"),
        },
        _ => PrependSource::None,
    };

    serve_routed(
        req,
        &site,
        matched,
        rule,
        RoutedCtx {
            resolver: ctx.resolver.as_ref(),
            client_tls: ctx.client_tls.as_ref(),
            host,
            server_addr: SocketAddr::new(server_addr.ip(), 443),
            peer_addr,
            origin: RequestOrigin::Tunnel,
            https: true,
            symlink_protection: ctx.symlink_protection.load(Ordering::Relaxed),
            prepend,
            headers,
        },
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn serve_http_connection<R: BackendResolver, L: LoginTokenConsumer>(
    stream: tokio::net::TcpStream,
    peer: SocketAddr,
    router: SharedRouter,
    resolver: Arc<R>,
    login_tokens: Arc<L>,
    login_prepend_script: Option<std::path::PathBuf>,
    redirect_port: Option<Arc<AtomicU16>>,
    symlink_protection: Arc<AtomicBool>,
    client_tls: Arc<ProxyClientTls>,
) {
    let server_addr = stream
        .local_addr()
        .unwrap_or_else(|_| "0.0.0.0:0".parse().unwrap_or(([0, 0, 0, 0], 0).into()));
    let io = TokioIo::new(stream);
    let svc = service_fn(move |req| {
        handle_request(
            req,
            peer,
            server_addr,
            Listener::Http,
            router.clone(),
            resolver.clone(),
            login_tokens.clone(),
            login_prepend_script.clone(),
            redirect_port.clone(),
            symlink_protection.clone(),
            client_tls.clone(),
        )
    });
    let conn = hyper::server::conn::http1::Builder::new()
        .serve_connection(io, svc)
        .with_upgrades();
    let _ = conn.await;
}

#[allow(clippy::too_many_arguments)]
async fn serve_https_connection<R: BackendResolver, L: LoginTokenConsumer>(
    stream: tokio::net::TcpStream,
    peer: SocketAddr,
    router: SharedRouter,
    resolver: Arc<R>,
    login_tokens: Arc<L>,
    login_prepend_script: Option<std::path::PathBuf>,
    acceptor: TlsAcceptor,
    symlink_protection: Arc<AtomicBool>,
    client_tls: Arc<ProxyClientTls>,
) {
    let server_addr = stream
        .local_addr()
        .unwrap_or_else(|_| "0.0.0.0:0".parse().unwrap_or(([0, 0, 0, 0], 0).into()));
    let tls = match acceptor.accept(stream).await {
        Ok(t) => t,
        Err(e) => {
            tracing::debug!(
                target: "yerd_proxy::tls",
                error = %e,
                "TLS handshake failed"
            );
            return;
        }
    };
    let io = TokioIo::new(tls);
    let svc = service_fn(move |req| {
        handle_request(
            req,
            peer,
            server_addr,
            Listener::Https,
            router.clone(),
            resolver.clone(),
            login_tokens.clone(),
            login_prepend_script.clone(),
            None,
            symlink_protection.clone(),
            client_tls.clone(),
        )
    });
    let conn = hyper::server::conn::http1::Builder::new()
        .serve_connection(io, svc)
        .with_upgrades();
    let _ = conn.await;
}

/// Service entry point. Infallible - internal errors translate to 5xx
/// responses so hyper's connection loop keeps going.
#[allow(clippy::too_many_arguments)]
async fn handle_request<R: BackendResolver, L: LoginTokenConsumer>(
    req: Request<Incoming>,
    peer_addr: SocketAddr,
    server_addr: SocketAddr,
    listener: Listener,
    router: SharedRouter,
    resolver: Arc<R>,
    login_tokens: Arc<L>,
    login_prepend_script: Option<std::path::PathBuf>,
    redirect_port: Option<Arc<AtomicU16>>,
    symlink_protection: Arc<AtomicBool>,
    client_tls: Arc<ProxyClientTls>,
) -> Result<Response<BoxBody>, std::convert::Infallible> {
    match dispatch(
        req,
        peer_addr,
        server_addr,
        listener,
        router,
        resolver,
        login_tokens,
        login_prepend_script,
        redirect_port,
        symlink_protection,
        client_tls,
    )
    .await
    {
        Ok(resp) => Ok(resp),
        Err(e) => Ok(failed_request_response(&e)),
    }
}

/// The `500` answering a request whose handling failed, logged once here.
fn failed_request_response(e: &ProxyError) -> Response<BoxBody> {
    tracing::warn!(
        target: "yerd_proxy::request",
        error = %e,
        "proxy request failed",
    );
    internal_error_response()
}

/// Route one request and produce its response.
///
/// For a PHP site or whole-host proxy every response, including the
/// HTTP→HTTPS redirect, a proxy's `502`/`101` and the `500` for a failed
/// backend, passes through [`finish_site_response`] to pick up its custom
/// response headers. The one exemption is a path-prefix proxy rule, whose
/// upstream response is returned untouched.
#[allow(clippy::too_many_arguments)]
async fn dispatch<R: BackendResolver, L: LoginTokenConsumer>(
    req: Request<Incoming>,
    peer_addr: SocketAddr,
    server_addr: SocketAddr,
    listener: Listener,
    router: SharedRouter,
    resolver: Arc<R>,
    login_tokens: Arc<L>,
    login_prepend_script: Option<std::path::PathBuf>,
    redirect_port: Option<Arc<AtomicU16>>,
    symlink_protection: Arc<AtomicBool>,
    client_tls: Arc<ProxyClientTls>,
) -> Result<Response<BoxBody>, ProxyError> {
    let redirect_port = redirect_port.map(|p| p.load(Ordering::Relaxed));
    let Some(host) = req
        .headers()
        .get(HOST)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
    else {
        return Ok(bad_request_response());
    };

    let https = matches!(listener, Listener::Https);
    let origin = request_origin(
        peer_addr.ip(),
        false,
        has_forwarding_header(req.headers().keys().map(http::HeaderName::as_str)),
    );

    let (site, unbound, matched, route, headers) =
        match resolve_request(&router, &req, &host).await? {
            Routed::Site {
                site,
                unbound,
                matched,
                route,
                headers,
            } => (site, unbound, matched, route, headers),
            Routed::Proxy {
                forward,
                secure,
                unbound,
                headers,
            } => {
                if matches!(listener, Listener::Http) && !unbound {
                    if let (true, Some(port)) = (secure, redirect_port) {
                        return Ok(finish_site_response(
                            https_redirect(&host, &req, port),
                            headers.as_deref(),
                        ));
                    }
                }
                let result = proxy_fwd::forward(
                    req,
                    &forward.target,
                    client_tls.as_ref(),
                    &forward.tld,
                    peer_addr.ip(),
                    https,
                    &host,
                )
                .await;
                return Ok(finish_site_response(result, headers.as_deref()));
            }
            Routed::WebTool(tool) => {
                return serve_web_tool(
                    req,
                    &tool,
                    WebToolCtx {
                        origin,
                        resolver: resolver.as_ref(),
                        login_tokens: login_tokens.as_ref(),
                        server_addr,
                        peer_addr,
                        https,
                    },
                )
                .await;
            }
            Routed::Respond(resp) => return Ok(resp),
        };

    if matches!(listener, Listener::Http) && !unbound {
        if let (true, Some(port)) = (site.secure(), redirect_port) {
            return Ok(finish_site_response(
                https_redirect(&host, &req, port),
                headers.as_deref(),
            ));
        }
    }

    serve_routed(
        req,
        &site,
        matched,
        route,
        RoutedCtx {
            resolver: resolver.as_ref(),
            client_tls: client_tls.as_ref(),
            host: &host,
            server_addr,
            peer_addr,
            origin,
            https,
            symlink_protection: symlink_protection.load(Ordering::Relaxed),
            prepend: PrependSource::LoginToken {
                tokens: login_tokens.as_ref(),
                script: login_prepend_script.as_deref(),
            },
            headers,
        },
    )
    .await
}

/// Per-request context for [`serve_web_tool`].
struct WebToolCtx<'a, R, L: ?Sized> {
    origin: RequestOrigin,
    resolver: &'a R,
    login_tokens: &'a L,
    server_addr: SocketAddr,
    peer_addr: SocketAddr,
    https: bool,
}

/// Serve a request routed to a daemon-owned web tool. Main listeners only: the
/// tunnel listener looks sites up by name and never reaches a web tool.
///
/// Anything but a [`RequestOrigin::Local`] request (a LAN peer, or a loopback
/// peer carrying tunnel forwarding headers) gets a `403`. Every other request
/// runs the tool's entry script on the FPM pool of its PHP version: there are
/// no static files, no script resolution, no HTTP→HTTPS redirect, no Insights
/// recording, no site-process gate and no custom response headers. A `GET`
/// carrying a valid login token for the tool's scope has the token stripped and
/// its payload passed to the entry script as
/// [`cgi_params::WEB_TOOL_LOGIN_PARAM`].
async fn serve_web_tool<R: BackendResolver, L: LoginTokenConsumer + ?Sized>(
    mut req: Request<Incoming>,
    tool: &WebTool,
    ctx: WebToolCtx<'_, R, L>,
) -> Result<Response<BoxBody>, ProxyError> {
    if ctx.origin != RequestOrigin::Local {
        return Ok(web_tool_response(
            StatusCode::FORBIDDEN,
            WEB_TOOL_FORBIDDEN.to_vec(),
        ));
    }
    if upgrade::is_upgrade(req.headers()) {
        return Ok(fcgi::upgrade_not_supported());
    }
    let (entry, php) = match tool.backend() {
        WebToolBackend::Php { entry, php } => (entry, *php),
        _ => return Ok(web_tool_unavailable_response()),
    };
    let (Some(root), Some(script)) = (entry.parent(), entry.file_name()) else {
        return Ok(web_tool_unavailable_response());
    };
    let backend = match ctx.resolver.web_tool_backend(php).await {
        Ok(bk @ (Backend::PhpFpm { .. } | Backend::PhpFpmTcp { .. })) => bk,
        Ok(Backend::FrankenPhp { .. }) => return Ok(web_tool_unavailable_response()),
        Err(e) => {
            tracing::warn!(
                target: "yerd_proxy::request",
                tool = tool.kind().id(),
                %php,
                error = %e,
                "web tool backend unavailable",
            );
            return Ok(web_tool_response(
                StatusCode::SERVICE_UNAVAILABLE,
                web_tool_needs_php_body(php).into_bytes(),
            ));
        }
    };
    let payload = if *req.method() == Method::GET {
        take_login_token(&mut req, tool.kind().token_scope(), ctx.login_tokens)
    } else {
        None
    };
    let params = payload
        .as_deref()
        .map(|payload| cgi_params::PrependParams::WebToolLogin { payload });
    fcgi::forward(
        req,
        backend,
        root.to_path_buf(),
        Some(PathBuf::from(script)),
        None,
        ctx.server_addr,
        ctx.peer_addr,
        ctx.https,
        params,
        None,
    )
    .await
}

/// The `503` body when a web tool's PHP version can't be started.
fn web_tool_needs_php_body(php: PhpVersion) -> String {
    format!(
        "This tool runs on Yerd's default PHP version ({php}), which could not be started. \
         Install it with `yerd install php {php}`.\n"
    )
}

fn web_tool_unavailable_response() -> Response<BoxBody> {
    web_tool_response(
        StatusCode::SERVICE_UNAVAILABLE,
        WEB_TOOL_UNAVAILABLE.to_vec(),
    )
}

fn web_tool_response(status: StatusCode, body: Vec<u8>) -> Response<BoxBody> {
    Response::builder()
        .status(status)
        .header(SERVER, server_header())
        .header(CACHE_CONTROL, "no-store")
        .header(CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(owned_bytes_body(body))
        .unwrap_or_else(|_| Response::new(empty_body()))
}

/// Where a FastCGI request's `auto_prepend_file` override comes from.
enum PrependSource<'a> {
    /// The main listeners: a one-click `WordPress` login token on `/wp-admin`,
    /// consumed in [`serve_php_fpm`] (see [`consume_login_token_if_present`]).
    LoginToken {
        tokens: &'a dyn LoginTokenConsumer,
        script: Option<&'a std::path::Path>,
    },
    /// The tunnel listener: a fixed public-URL override for a `WordPress` site.
    /// Login tokens are never consumed on this path.
    PublicUrl {
        script: &'a std::path::Path,
        url: String,
    },
    /// No prepend at all.
    None,
}

/// Per-request context for [`serve_routed`], the dispatch tail shared by the
/// main listeners and the tunnel listener.
struct RoutedCtx<'a, R> {
    resolver: &'a R,
    client_tls: &'a ProxyClientTls,
    /// The client-facing host: the `.test` host on the main listeners, the
    /// normalized public host on the tunnel.
    host: &'a str,
    /// The address presented to PHP as `SERVER_ADDR`/`SERVER_PORT`.
    server_addr: SocketAddr,
    peer_addr: SocketAddr,
    /// Where the request came from, for the site-process gate.
    origin: RequestOrigin,
    https: bool,
    symlink_protection: bool,
    prepend: PrependSource<'a>,
    /// The site's configured response headers, applied by [`serve_routed`].
    headers: Option<Arc<[ResponseHeader]>>,
}

/// The post-routing tail of a request: the site-process gate
/// ([`BackendResolver::admit`]), then a path-prefix proxy rule forward, or
/// [`serve_site`] with the site's custom response headers applied to whatever
/// it produces, including the `500` for a failed backend. Shared by
/// [`dispatch`] and [`dispatch_tunnel`] so both listeners serve a site
/// identically once it is routed. A proxy rule's upstream response is returned
/// untouched; a gate response gets the site's headers and then
/// `Cache-Control: no-store`.
async fn serve_routed<R: BackendResolver>(
    mut req: Request<Incoming>,
    site: &Site,
    matched: Option<ProxyTarget>,
    route: Option<RouteRule>,
    ctx: RoutedCtx<'_, R>,
) -> Result<Response<BoxBody>, ProxyError> {
    let local = ctx.origin == RequestOrigin::Local;
    if local && warmup::is_gate_log(req.headers()) {
        let lines = ctx.resolver.gate_log(site).await;
        return Ok(gate_response(
            gate_log_response(lines.as_deref()),
            ctx.headers.as_deref(),
        ));
    }
    let navigation = warmup::is_navigation(req.method(), req.headers());
    let admission = ctx
        .resolver
        .admit(
            site,
            AdmitRequest {
                origin: ctx.origin,
                navigation,
            },
        )
        .await;
    let app_port = ctx.resolver.app_port(site).await;
    let mut held = None;
    match admission {
        Admission::Ready(_) if warmup::is_gate_poll(req.headers()) => {
            let resp = match app_port {
                Some(port) if !proxy_fwd::loopback_listening(port).await => {
                    warming_response(ctx.host, false, local, LOADING_RETRY_AFTER)
                }
                _ => gate_ready_response(),
            };
            return Ok(gate_response(resp, ctx.headers.as_deref()));
        }
        Admission::Ready(Some(lease)) => {
            req.extensions_mut().insert(lease.clone());
            held = Some(lease);
        }
        Admission::Ready(None) => {}
        Admission::WarmingUp { retry_after } => {
            let resp = warming_response(ctx.host, navigation, local, retry_after);
            return Ok(gate_response(resp, ctx.headers.as_deref()));
        }
        Admission::Failed {
            process,
            message,
            log_tail,
            retry_after,
        } => {
            let failure = GateFailure {
                site: site.name(),
                process: &process,
                message: &message,
                log_tail: &log_tail,
                retry_after,
            };
            let resp = failed_response(ctx.origin, ctx.host, navigation, &failure);
            return Ok(gate_response(resp, ctx.headers.as_deref()));
        }
    }

    if let Some(forward) = matched {
        return proxy_fwd::forward(
            req,
            &forward.target,
            ctx.client_tls,
            &forward.tld,
            ctx.peer_addr.ip(),
            ctx.https,
            ctx.host,
        )
        .await
        .map(|resp| hold_lease(resp, held));
    }

    let headers = ctx.headers.clone();
    if let Some(port) = app_port {
        let forwarded =
            proxy_fwd::forward_loopback(req, port, ctx.peer_addr.ip(), ctx.https, ctx.host).await?;
        return Ok(match forwarded {
            proxy_fwd::Forwarded::Response(resp) => {
                hold_lease(finish_site_response(Ok(resp), headers.as_deref()), held)
            }
            proxy_fwd::Forwarded::Refused => gate_response(
                warming_response(ctx.host, navigation, local, LOADING_RETRY_AFTER),
                headers.as_deref(),
            ),
        });
    }
    let result = serve_site(req, site, route, ctx).await;
    Ok(hold_lease(
        finish_site_response(result, headers.as_deref()),
        held,
    ))
}

/// A site-process gate response with the site's custom headers applied, then
/// its own `Content-Type` restored and `Cache-Control: no-store` inserted last,
/// so no configured header can retype or cache a loading or failure page. A site's Content-Security-Policy is
/// dropped: the page is Yerd's own, and its inline style and script would
/// otherwise be blocked.
fn gate_response(resp: Response<BoxBody>, headers: Option<&[ResponseHeader]>) -> Response<BoxBody> {
    let content_type = resp.headers().get(CONTENT_TYPE).cloned();
    let mut resp = finish_site_response(Ok(resp), headers);
    let out = resp.headers_mut();
    if let Some(content_type) = content_type {
        out.insert(CONTENT_TYPE, content_type);
    }
    out.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    out.remove(CONTENT_SECURITY_POLICY);
    out.remove(CONTENT_SECURITY_POLICY_REPORT_ONLY);
    resp
}

/// The `503` for a site whose processes are warming up: the self-refreshing
/// loading page for a navigation (with the output panel for a `local` one), a
/// short text body otherwise.
fn warming_response(
    host: &str,
    navigation: bool,
    local: bool,
    retry_after: Duration,
) -> Response<BoxBody> {
    let secs = retry_after.as_secs().max(1);
    if navigation {
        unavailable_response(
            secs,
            warmup::GATE_STARTING,
            "text/html; charset=utf-8",
            warmup::loading_page(host, secs, local),
        )
    } else {
        unavailable_response(
            secs,
            warmup::GATE_STARTING,
            "text/plain; charset=utf-8",
            warmup::loading_text().to_owned(),
        )
    }
}

/// The proxy's own answer to the loading page's output fetch: `200` with the
/// lines as text, or `204` when the site has no processes.
fn gate_log_response(lines: Option<&[String]>) -> Response<BoxBody> {
    let (status, body) = match lines {
        Some(lines) => (
            StatusCode::OK,
            owned_bytes_body(warmup::gate_log_text(lines).into_bytes()),
        ),
        None => (StatusCode::NO_CONTENT, empty_body()),
    };
    Response::builder()
        .status(status)
        .header(SERVER, server_header())
        .header(CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(body)
        .unwrap_or_else(|_| Response::new(empty_body()))
}

/// The proxy's own `204` to the loading page's poll once the site is ready,
/// so the poll is never forwarded to the app.
fn gate_ready_response() -> Response<BoxBody> {
    Response::builder()
        .status(StatusCode::NO_CONTENT)
        .header(SERVER, server_header())
        .header(warmup::GATE_HEADER, warmup::GATE_READY)
        .body(empty_body())
        .unwrap_or_else(|_| Response::new(empty_body()))
}

/// The details of a failed warm-up, as carried by [`Admission::Failed`].
struct GateFailure<'a> {
    site: &'a str,
    process: &'a str,
    message: &'a str,
    log_tail: &'a [String],
    retry_after: Duration,
}

/// The `503` for a site whose processes failed to start. Only a local request
/// sees the process name, message and log tail; LAN and tunnel requests get a
/// generic page or text, so local details never leave the machine.
fn failed_response(
    origin: RequestOrigin,
    host: &str,
    navigation: bool,
    failure: &GateFailure<'_>,
) -> Response<BoxBody> {
    let secs = failure.retry_after.as_secs().max(1);
    let local = origin == RequestOrigin::Local;
    let (content_type, body) = match (local, navigation) {
        (true, true) => (
            "text/html; charset=utf-8",
            warmup::failure_page(
                host,
                failure.site,
                failure.process,
                failure.message,
                failure.log_tail,
                secs,
            ),
        ),
        (true, false) => (
            "text/plain; charset=utf-8",
            warmup::failure_text(failure.process, failure.message, failure.log_tail),
        ),
        (false, true) => (
            "text/html; charset=utf-8",
            warmup::shared_failure_page(host, secs),
        ),
        (false, false) => (
            "text/plain; charset=utf-8",
            warmup::shared_failure_text().to_owned(),
        ),
    };
    unavailable_response(secs, warmup::GATE_FAILED, content_type, body)
}

fn unavailable_response(
    retry_after_secs: u64,
    gate: &'static str,
    content_type: &'static str,
    body: String,
) -> Response<BoxBody> {
    Response::builder()
        .status(StatusCode::SERVICE_UNAVAILABLE)
        .header(SERVER, server_header())
        .header(RETRY_AFTER, retry_after_secs)
        .header(warmup::GATE_HEADER, gate)
        .header(CONTENT_TYPE, content_type)
        .body(owned_bytes_body(body.into_bytes()))
        .unwrap_or_else(|_| Response::new(empty_body()))
}

/// Turn a site or whole-host proxy response, or the error that replaced it,
/// into the final response with its custom headers applied.
fn finish_site_response(
    result: Result<Response<BoxBody>, ProxyError>,
    headers: Option<&[ResponseHeader]>,
) -> Response<BoxBody> {
    let mut resp = result.unwrap_or_else(|e| failed_request_response(&e));
    response_headers::apply(&mut resp, headers.unwrap_or_default());
    resp
}

/// Backend resolution, a WebSocket upgrade, `FrankenPHP`, or the PHP-FPM path
/// (static files, scripts, routing rules) for a routed site.
///
/// For an Insights-enabled site the clock starts before `backend_for`, so
/// pool spawn time counts as wait. Only the PHP-FPM path records anything; a
/// failed resolve, an upgrade and `FrankenPHP` discard the clock.
///
/// A request path with a hidden (dot-prefixed) segment is refused with `403`
/// first, before backend resolution, on every listener, and records nothing.
/// A path Insights ignores ([`is_insights_ignored`]) is served normally but
/// records nothing.
async fn serve_site<R: BackendResolver>(
    req: Request<Incoming>,
    site: &Site,
    route: Option<RouteRule>,
    ctx: RoutedCtx<'_, R>,
) -> Result<Response<BoxBody>, ProxyError> {
    if is_hidden_request(req.uri().path()) {
        return Ok(static_file::hidden_path_response(req.uri().path()));
    }
    let tap = ctx
        .resolver
        .request_tap()
        .filter(|tap| tap.is_enabled(site.name()) && !is_insights_ignored(req.uri().path()))
        .map(|tap| TapCtx {
            tap,
            clock: RequestClock::start(),
        });
    let served_root = site.served_root();
    let allowed_root = site.document_root().to_path_buf();

    let backend = ctx.resolver.backend_for(site).await.map_err(|e| match e {
        ProxyError::BackendResolver { .. }
        | ProxyError::BackendConnect { .. }
        | ProxyError::BackendProtocol { .. } => e,
        other => ProxyError::BackendResolver {
            host: ctx.host.to_owned(),
            source: Box::new(other),
        },
    })?;

    if upgrade::is_upgrade(req.headers()) {
        return match backend {
            Backend::FrankenPhp { addr } => upgrade::forward(req, addr).await,
            Backend::PhpFpm { .. } | Backend::PhpFpmTcp { .. } => Ok(fcgi::upgrade_not_supported()),
        };
    }

    match backend {
        Backend::FrankenPhp { addr } => http_fwd::forward(req, addr).await,
        bk @ (Backend::PhpFpm { .. } | Backend::PhpFpmTcp { .. }) => {
            serve_php_fpm(
                req,
                bk,
                ctx.resolver,
                site,
                ctx.prepend,
                &served_root,
                &allowed_root,
                route.as_ref(),
                ctx.server_addr,
                ctx.peer_addr,
                ctx.https,
                ctx.symlink_protection,
                tap,
            )
            .await
        }
    }
}

/// The Insights tap for a request to an enabled site, with its start clock.
struct TapCtx<'a> {
    tap: &'a RequestTap,
    clock: RequestClock,
}

/// The `Backend::PhpFpm`/`PhpFpmTcp` half of [`serve_site`]: static files,
/// then a real script (gated by
/// [`BackendResolver::allows_direct_script_execution`]), then the site
/// root's `index.php`.
///
/// The one-click `WordPress` login token is consumed here via
/// [`consume_login_token_if_present`] - only ever on `/wp-admin`, only when a
/// token is both present and valid for *this* site, and only once every
/// earlier answer (HTTP->HTTPS `301` in [`dispatch`], static file, symlink
/// `403`, trailing-slash `301`) has been ruled out. A redirect must never
/// burn the token: its `Location` keeps the query intact, so the token
/// survives to the followed request and is consumed there. On success the
/// token is stripped from the forwarded URI (never reaching PHP or logging)
/// and `auto_prepend_file` plus the resolved target user are added for this
/// one request only. On the tunnel listener `prepend` is
/// [`PrependSource::PublicUrl`] or [`PrependSource::None`], so no token is
/// ever consumed there.
///
/// With `tap` set, a served static file is noted, and a forwarded request is
/// recorded: its body is wrapped in a [`crate::insights::RecordingBody`], or a
/// forward error sends a `proxy_error` sample at once. Redirects, `403`s and
/// routing-rule answers record nothing.
///
/// A resolved direct script whose path has a hidden (dot-prefixed) component
/// is refused with `403`, so `/assets.php/.hidden/x.php` cannot reach a script
/// under a dot directory when `assets.php` is itself a directory.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
async fn serve_php_fpm<R: BackendResolver>(
    mut req: Request<Incoming>,
    backend: Backend,
    resolver: &R,
    site: &yerd_core::Site,
    prepend: PrependSource<'_>,
    served_root: &std::path::Path,
    allowed_root: &std::path::Path,
    route: Option<&RouteRule>,
    server_addr: SocketAddr,
    peer_addr: SocketAddr,
    https: bool,
    symlink_protection: bool,
    tap: Option<TapCtx<'_>>,
) -> Result<Response<BoxBody>, ProxyError> {
    let outcome = static_file::try_serve(
        req.method(),
        req.uri().path(),
        served_root,
        allowed_root,
        symlink_protection,
    )
    .await;
    note_static_served(tap.as_ref(), site, &outcome);
    if let Some(resp) = resolve_static_outcome(outcome) {
        return Ok(resp);
    }
    let outcome = static_file::try_serve_index(
        req.method(),
        req.uri().path(),
        served_root,
        allowed_root,
        symlink_protection,
    )
    .await;
    note_static_served(tap.as_ref(), site, &outcome);
    if let Some(resp) = resolve_static_outcome(outcome) {
        return Ok(resp);
    }
    let resolution = resolve_script_if_allowed(
        resolver,
        site,
        req.uri().path(),
        served_root,
        allowed_root,
        symlink_protection,
    )
    .await;
    let (script_rel, path_info) = match resolution {
        script_file::ScriptResolution::Script(script)
        | script_file::ScriptResolution::ScriptWithPathInfo(script, _)
            if has_hidden_component(&script) =>
        {
            return Ok(static_file::hidden_path_response(req.uri().path()));
        }
        script_file::ScriptResolution::Script(script) => (Some(script), None),
        script_file::ScriptResolution::ScriptWithPathInfo(script, extra) => {
            (Some(script), Some(extra))
        }
        script_file::ScriptResolution::DirectoryRedirect
            if *req.method() == Method::GET || *req.method() == Method::HEAD =>
        {
            return trailing_slash_redirect(&req);
        }
        script_file::ScriptResolution::DirectoryRedirect
        | script_file::ScriptResolution::Fallback => {
            match apply_route(&req, route, served_root, allowed_root, symlink_protection).await {
                RouteOutcome::Respond(resp) => return Ok(resp),
                RouteOutcome::Script(rel) => (Some(rel), None),
                RouteOutcome::Fallback => (None, None),
            }
        }
    };
    let login_target_user = match &prepend {
        PrependSource::LoginToken { tokens, .. } => {
            consume_login_token_if_present(&mut req, site.name(), *tokens)
        }
        PrependSource::PublicUrl { .. } | PrependSource::None => None,
    };
    let params = match (&prepend, &login_target_user) {
        (
            PrependSource::LoginToken {
                script: Some(prepend_script),
                ..
            },
            Some(target_user),
        ) => Some(cgi_params::PrependParams::AutoLogin {
            prepend_script,
            target_user: target_user.as_str(),
        }),
        (PrependSource::PublicUrl { script, url }, _) => {
            Some(cgi_params::PrependParams::PublicUrl {
                prepend_script: script,
                url: url.as_str(),
            })
        }
        _ => None,
    };
    let recording = tap.map(|tap| begin_recording(tap, site, &req, script_rel.as_deref()));
    let trace = recording
        .as_ref()
        .and_then(|(ticket, _, _)| ticket.trace_params());
    let result = fcgi::forward(
        req,
        backend,
        served_root.to_path_buf(),
        script_rel,
        path_info,
        server_addr,
        peer_addr,
        https,
        params,
        trace,
    )
    .await;
    match recording {
        Some((ticket, clock, info)) => finish_recording(result, ticket, clock, info),
        None => result,
    }
}

/// Note a static file answered for an Insights-enabled site. A symlink or
/// hidden-path `403` and a miss are not noted.
fn note_static_served(tap: Option<&TapCtx<'_>>, site: &Site, outcome: &static_file::StaticOutcome) {
    if let (Some(tap), static_file::StaticOutcome::Served(_)) = (tap, outcome) {
        tap.tap.note_static(site.name());
    }
}

/// Mint the Insights ticket and capture the request facts for a request about
/// to be forwarded to PHP-FPM.
fn begin_recording(
    tap: TapCtx<'_>,
    site: &Site,
    req: &Request<Incoming>,
    script_rel: Option<&std::path::Path>,
) -> (Ticket, RequestClock, RequestInfo) {
    let ticket = tap.tap.begin(site.name(), site.php().is_legacy());
    let info = RequestInfo {
        php: site.php().to_string(),
        method: req.method().as_str().to_owned(),
        path: path_and_query_or_root(req.uri()).to_owned(),
        script: script_rel.map(|rel| rel.to_string_lossy().replace('\\', "/")),
    };
    (ticket, tap.clock, info)
}

/// Hand the forward result to the ticket: a response gets a recording body,
/// an error sends a `proxy_error` sample. The result itself is unchanged.
fn finish_recording(
    result: Result<Response<BoxBody>, ProxyError>,
    ticket: Ticket,
    clock: RequestClock,
    info: RequestInfo,
) -> Result<Response<BoxBody>, ProxyError> {
    match result {
        Ok(resp) => {
            let (parts, body) = resp.into_parts();
            let content_type = parts
                .headers
                .get(CONTENT_TYPE)
                .and_then(|v| v.to_str().ok());
            let body = ticket
                .record(clock, info, parts.status.as_u16(), content_type, body)
                .boxed();
            Ok(Response::from_parts(parts, body))
        }
        Err(e) => {
            ticket.proxy_error(clock, info);
            Err(e)
        }
    }
}

fn path_and_query_or_root(uri: &http::Uri) -> &str {
    uri.path_and_query()
        .map_or("/", http::uri::PathAndQuery::as_str)
}

/// What applying a routing rule (or the automatic SPA default) decided.
enum RouteOutcome {
    /// Answer with this response and forward nothing.
    Respond(Response<BoxBody>),
    /// Execute this script, relative to `served_root`.
    Script(std::path::PathBuf),
    /// Nothing applied; fall back to the site root's `index.php`, exactly as
    /// before the rule existed.
    Fallback,
}

/// Apply the routing rule already matched in [`resolve_request`], or - when no
/// rule matched - the automatic SPA default.
///
/// Reached only once every real-file answer has been ruled out (static file,
/// directory index, real script in direct mode, trailing-slash `301`), which is
/// what makes "a real file wins" true without checking for one here. Note that
/// precedence only holds for GET/HEAD, the sole methods yerd serves static
/// content for, so a `POST` to a real non-PHP file under a rule prefix is
/// handled by the rule target.
///
/// An unusable target is logged and degraded to [`RouteOutcome::Fallback`]
/// rather than surfaced as an error, so the site behaves exactly as it did
/// before the rule was added. The one exception is a **static** target that
/// escapes `allowed_root` with symlink protection on: that answers `403`, the
/// same as any other escaping static path, rather than quietly serving the
/// site's front controller in its place.
async fn apply_route(
    req: &Request<Incoming>,
    route: Option<&RouteRule>,
    served_root: &std::path::Path,
    allowed_root: &std::path::Path,
    symlink_protection: bool,
) -> RouteOutcome {
    let Some(rule) = route else {
        let outcome = static_file::try_serve_index(
            req.method(),
            "/",
            served_root,
            allowed_root,
            symlink_protection,
        )
        .await;
        return match resolve_static_outcome(outcome) {
            Some(resp) => RouteOutcome::Respond(resp),
            None => RouteOutcome::Fallback,
        };
    };

    let target = std::path::Path::new(rule.target());

    if is_php_source(target) {
        let resolved =
            script_file::resolve_rule_target(served_root, allowed_root, target, symlink_protection)
                .await;
        let Some(rel) = resolved else {
            warn_unusable_target(rule, req.uri().path());
            return RouteOutcome::Fallback;
        };
        return RouteOutcome::Script(rel);
    }

    if *req.method() != Method::GET && *req.method() != Method::HEAD {
        return RouteOutcome::Respond(method_not_allowed_response());
    }

    let outcome = static_file::serve_target_file(
        req.method(),
        req.uri().path(),
        served_root,
        allowed_root,
        target,
        symlink_protection,
    )
    .await;
    let Some(resp) = resolve_static_outcome(outcome) else {
        warn_unusable_target(rule, req.uri().path());
        return RouteOutcome::Fallback;
    };
    RouteOutcome::Respond(resp)
}

/// Log a configured routing rule whose target could not be used, so a typo or a
/// since-deleted file is visible in the daemon log rather than silently
/// behaving as if the rule were absent.
fn warn_unusable_target(rule: &RouteRule, requested_path: &str) {
    tracing::warn!(
        target: "yerd_proxy::route_rule",
        prefix = %rule.prefix(),
        rule_target = %rule.target(),
        requested_path = %requested_path,
        "routing rule target is missing, is not a regular file, or escapes the site root; \
    falling back to the site root's index.php",
    );
}

/// `405` for a non-GET/HEAD request matching a **static** routing target, the
/// same answer nginx gives for a static file. A PHP target takes every method,
/// which is the point of a nested front controller.
fn method_not_allowed_response() -> Response<BoxBody> {
    Response::builder()
        .status(StatusCode::METHOD_NOT_ALLOWED)
        .header(SERVER, server_header())
        .header(ALLOW, "GET, HEAD")
        .header(CACHE_CONTROL, "no-store")
        .header(CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(bytes_body(
            b"405 Method Not Allowed\n\nThis path is served by a static routing rule target, \
which only answers GET and HEAD.\n",
        ))
        .unwrap_or_else(|_| Response::new(empty_body()))
}

/// [`script_file::resolve_script`], gated by
/// [`BackendResolver::allows_direct_script_execution`] -
/// [`script_file::ScriptResolution::Fallback`] (send the request to the site
/// root's `index.php`) for any site the resolver hasn't opted in, without
/// touching the filesystem to find out. Front-controller sites route `/foo`
/// themselves, so they must get neither direct execution nor the
/// trailing-slash redirect.
async fn resolve_script_if_allowed<R: BackendResolver>(
    resolver: &R,
    site: &yerd_core::Site,
    uri_path: &str,
    served_root: &std::path::Path,
    allowed_root: &std::path::Path,
    symlink_protection: bool,
) -> script_file::ScriptResolution {
    if !resolver.allows_direct_script_execution(site).await {
        return script_file::ScriptResolution::Fallback;
    }
    script_file::resolve_script(uri_path, served_root, allowed_root, symlink_protection).await
}

/// One-click `WordPress` login: only ever considered on `/wp-admin`, only
/// ever acted on when a token is both present and valid for `site_name`.
/// Consuming happens here - the caller must only call this once the request
/// is definitely being forwarded to FastCGI, strictly after the HTTP->HTTPS
/// redirect check and every other early answer (static file, symlink `403`,
/// trailing-slash `301`), so no redirect or non-PHP response ever burns the
/// token. On success, strips the token from `req`'s URI (so it never
/// reaches PHP or request logging) and returns `Some(target_user)` (`""` = no
/// preference); the caller decides what "success" means for its own request
/// (adding `auto_prepend_file`/`YERD_LOGIN_USER`).
fn consume_login_token_if_present<B, L: LoginTokenConsumer + ?Sized>(
    req: &mut Request<B>,
    site_name: &str,
    login_tokens: &L,
) -> Option<String> {
    if !req.uri().path().starts_with("/wp-admin") {
        return None;
    }
    take_login_token(req, site_name, login_tokens)
}

/// Consume the [`LOGIN_TOKEN_PARAM`] token on `req` for `scope`, if present
/// and valid. On success the token is stripped from `req`'s URI, so it never
/// reaches PHP or request logging, and the payload chosen at mint time is
/// returned.
fn take_login_token<B, L: LoginTokenConsumer + ?Sized>(
    req: &mut Request<B>,
    scope: &str,
    login_tokens: &L,
) -> Option<String> {
    let token = query::get_param(req.uri().query(), LOGIN_TOKEN_PARAM).map(str::to_owned)?;
    let payload = login_tokens.consume(scope, &token)?;
    let stripped = query::strip_param(path_and_query_or_root(req.uri()), LOGIN_TOKEN_PARAM);
    if let Ok(new_uri) = stripped.parse::<http::Uri>() {
        *req.uri_mut() = new_uri;
    }
    Some(payload)
}

/// Turn a [`static_file::StaticOutcome`] into a response to return
/// immediately, or `None` to fall through to the front controller. A symlink
/// escape and a hidden path both become a `403`.
fn resolve_static_outcome(outcome: static_file::StaticOutcome) -> Option<Response<BoxBody>> {
    match outcome {
        static_file::StaticOutcome::Served(resp) => Some(resp),
        static_file::StaticOutcome::SymlinkEscape {
            requested_path,
            resolved,
            allowed_root,
        } => Some(static_file::symlink_escape_response(
            &requested_path,
            &resolved,
            &allowed_root,
        )),
        static_file::StaticOutcome::Hidden { requested_path } => {
            Some(static_file::hidden_path_response(&requested_path))
        }
        static_file::StaticOutcome::NotFound => None,
    }
}

/// `301` HTTP→HTTPS redirect to `host` on `port`, preserving the path+query.
/// Shared by the whole-host-proxy and PHP-site redirect branches in
/// [`dispatch`].
fn https_redirect(
    host: &str,
    req: &Request<Incoming>,
    port: u16,
) -> Result<Response<BoxBody>, ProxyError> {
    let pq = req
        .uri()
        .path_and_query()
        .map_or("/", http::uri::PathAndQuery::as_str);
    moved_permanently(&build_redirect_uri(host, pq, port))
}

/// `301` to the trailing-slash form of this request's path, for a path that
/// names a real directory on disk (`/sub` -> `/sub/`). What Apache's
/// `DirectorySlash` and nginx's `try_files $uri $uri/` do, and what legacy
/// multi-directory PHP apps rely on: without it a subdirectory request
/// silently executes the *root* `index.php`, so an app whose front page
/// redirects into a subdirectory loops forever.
///
/// Sent with `Cache-Control: no-store`, deliberately diverging from
/// Apache/nginx: a bare `301` is cached by browsers indefinitely, and on a
/// dev box the answer stops being true the moment the directory is deleted
/// or the site is switched to front-controller mode - Yerd has no way to
/// evict it afterwards. The `Location` may also carry a one-shot login
/// token, which has no business in a disk cache.
fn trailing_slash_redirect(req: &Request<Incoming>) -> Result<Response<BoxBody>, ProxyError> {
    let mut resp = moved_permanently(&directory_redirect_location(path_and_query_or_root(
        req.uri(),
    )))?;
    resp.headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(resp)
}

/// A bodyless `301` to `location`. Shared by both redirect kinds so they can't
/// drift in status or `Location` handling.
fn moved_permanently(location: &str) -> Result<Response<BoxBody>, ProxyError> {
    Response::builder()
        .status(StatusCode::MOVED_PERMANENTLY)
        .header(
            LOCATION,
            HeaderValue::from_str(location).map_err(|_| ProxyError::BackendProtocol {
                source: std::io::Error::other("invalid redirect URI"),
            })?,
        )
        .body(empty_body())
        .map_err(|_| ProxyError::BackendProtocol {
            source: std::io::Error::other("redirect response build failed"),
        })
}

/// A resolved reverse-proxy forward: the upstream plus the router's TLD,
/// both captured while the router read guard is held so the forward path in
/// [`dispatch`] needs no second lock acquisition. The TLD is allocated only when
/// a request actually forwards to a proxy, never on the plain-PHP path.
struct ProxyTarget {
    target: UpstreamTarget,
    tld: String,
}

/// Outcome of resolving a request: a PHP site to serve (optionally intercepted
/// by a path-prefix proxy rule), a whole-host proxy, or a ready-made response
/// (404 / 303 switch / picker) to return as-is.
enum Routed {
    /// A PHP site to forward to. `unbound` skips the HTTP→HTTPS redirect;
    /// `matched` is `Some` when a path-prefix *proxy* rule intercepts this
    /// request (forwarding to an upstream, bypassing PHP entirely); `route` is
    /// `Some` when a path-prefix *routing* rule matched, which is applied far
    /// later, in `serve_php_fpm`, only once no real file has answered.
    Site {
        site: Site,
        unbound: bool,
        matched: Option<ProxyTarget>,
        route: Option<RouteRule>,
        /// The site's configured response headers, applied in [`dispatch`].
        headers: Option<Arc<[ResponseHeader]>>,
    },
    /// A whole-host reverse proxy to forward to.
    Proxy {
        forward: ProxyTarget,
        secure: bool,
        unbound: bool,
        /// The proxy's configured response headers, applied in [`dispatch`].
        headers: Option<Arc<[ResponseHeader]>>,
    },
    /// A daemon-owned web tool, served by [`serve_web_tool`].
    WebTool(WebTool),
    /// A synthetic response to return directly.
    Respond(Response<BoxBody>),
}

/// The path-prefix rules that apply to `path` on `site`: the proxy rule that
/// intercepts it (with the router's TLD, captured under the same guard) and
/// the routing rule to apply later in `serve_php_fpm`.
fn site_path_rules(
    router: &SiteRouter,
    site: &Site,
    path: &str,
) -> (Option<ProxyTarget>, Option<RouteRule>) {
    let matched = match_rule(router.rules_for(site.name()), path).map(|rule| ProxyTarget {
        target: rule.target().clone(),
        tld: router.config().tld().to_owned(),
    });
    let route = match_route(router.route_rules_for(site.name()), path).cloned();
    (matched, route)
}

/// Resolve a request to a [`Routed`] outcome.
///
/// Normal `Host` resolution is tried first (unchanged behaviour). On a miss, if
/// the Host is loopback, the unbound (`localhost`) fallback is applied via
/// [`classify_unbound`]; otherwise it's a 404 as before.
async fn resolve_request(
    router: &SharedRouter,
    req: &Request<Incoming>,
    host: &str,
) -> Result<Routed, ProxyError> {
    let guard = router.read().await;
    match guard.resolve_route(host) {
        Some(Route::Php(site)) => {
            let site = site.clone();
            let (matched, route) = site_path_rules(&guard, &site, req.uri().path());
            return Ok(Routed::Site {
                headers: guard.shared_response_headers(site.name()),
                site,
                unbound: false,
                matched,
                route,
            });
        }
        Some(Route::Proxy(proxy)) => {
            return Ok(Routed::Proxy {
                forward: ProxyTarget {
                    target: proxy.target().clone(),
                    tld: guard.config().tld().to_owned(),
                },
                secure: proxy.secure(),
                unbound: false,
                headers: guard.shared_response_headers(proxy.name()),
            });
        }
        Some(Route::WebTool(tool)) => return Ok(Routed::WebTool(tool.clone())),
        None => {}
    }
    if !unbound::is_loopback_host(host) {
        return Ok(Routed::Respond(not_found_response()));
    }

    let site_header = site_header_value(req.headers());
    let cookie = req.headers().get(COOKIE).and_then(|v| v.to_str().ok());
    let accept = req.headers().get(ACCEPT).and_then(|v| v.to_str().ok());

    match classify_unbound(
        &guard,
        req.method(),
        req.uri().path(),
        req.uri().query(),
        site_header,
        cookie,
        accept,
    ) {
        UnboundDecision::Serve(site) => {
            let (matched, route) = site_path_rules(&guard, &site, req.uri().path());
            Ok(Routed::Site {
                headers: guard.shared_response_headers(site.name()),
                site,
                unbound: true,
                matched,
                route,
            })
        }
        UnboundDecision::Switch { name, location } => {
            Ok(Routed::Respond(switch_response(&name, &location)?))
        }
        UnboundDecision::Picker { dest, clear } => {
            let tld = guard.config().tld();
            let summaries: Vec<(String, String, bool, &'static str)> = guard
                .iter()
                .map(|s| {
                    let primary = guard
                        .primary_domain(s.name())
                        .map_or_else(|| format!("{}.{tld}", s.name()), |d| d.to_fqdn(tld));
                    (
                        s.name().to_owned(),
                        primary,
                        s.secure(),
                        kind_label(s.kind()),
                    )
                })
                .collect();
            drop(guard);
            let picker_sites: Vec<PickerSite<'_>> = summaries
                .iter()
                .map(|(name, primary, secure, kind)| PickerSite {
                    name,
                    primary,
                    secure: *secure,
                    kind,
                })
                .collect();
            let body = unbound::render_picker(&picker_sites, &dest);
            Ok(Routed::Respond(picker_response(body, clear)?))
        }
        UnboundDecision::NotFound { clear } => Ok(Routed::Respond(unbound_not_found(clear)?)),
        UnboundDecision::ClearPin => Ok(Routed::Respond(clear_response()?)),
    }
}

/// One of the ways an unbound (resolver-off, loopback) request resolves to a
/// site or a synthetic response.
enum UnboundDecision {
    /// Serve this site directly - a pin-cookie hit or an `X-Yerd-Site` header.
    Serve(Site),
    /// `303` to `location`, setting the pin cookie to `name`.
    Switch { name: String, location: String },
    /// Render the picker for `dest`; `clear` also drops a stale pin cookie.
    Picker { dest: String, clear: bool },
    /// `404`; `clear` also drops a stale pin cookie.
    NotFound { clear: bool },
    /// `303` to `/`, clearing the pin cookie - the bare `/~` escape hatch.
    ClearPin,
}

/// Classify a loopback request that didn't resolve via the normal `Host` path.
///
/// Priority: explicit `X-Yerd-Site` header → bare `/~` clear → `/~domain`
/// switch → pin cookie → picker (browser navigations) / `404` (everything
/// else). Pure: returns owned data so the caller can drop the router guard
/// immediately.
fn classify_unbound(
    router: &SiteRouter,
    method: &Method,
    path: &str,
    query: Option<&str>,
    site_header: Option<&str>,
    cookie: Option<&str>,
    accept: Option<&str>,
) -> UnboundDecision {
    let is_html_get = *method == Method::GET && accept.is_some_and(|a| a.contains("text/html"));

    if let Some(value) = site_header.map(str::trim).filter(|v| !v.is_empty()) {
        return match router.resolve(value).or_else(|| router.get(value)) {
            Some(site) => UnboundDecision::Serve(site.clone()),
            None => UnboundDecision::NotFound { clear: false },
        };
    }

    if unbound::is_clear_switch(path) {
        return UnboundDecision::ClearPin;
    }

    if let Some(sw) = unbound::parse_switch(path) {
        if let Some(site) = router.resolve(sw.domain).or_else(|| router.get(sw.domain)) {
            return UnboundDecision::Switch {
                name: site.name().to_owned(),
                location: join_path_query(sw.remainder, query),
            };
        }
        return decide_picker(is_html_get, join_path_query(sw.remainder, query), false);
    }

    if let Some(name) = cookie.and_then(unbound::parse_cookie_site) {
        if let Some(site) = router.get(name) {
            return UnboundDecision::Serve(site.clone());
        }
        return decide_picker(is_html_get, join_path_query(path, query), true);
    }

    decide_picker(is_html_get, join_path_query(path, query), false)
}

/// Show the picker for browser navigations; otherwise 404 (so asset/XHR/API
/// stray traffic never receives HTML).
fn decide_picker(is_html_get: bool, dest: String, clear: bool) -> UnboundDecision {
    if is_html_get {
        UnboundDecision::Picker { dest, clear }
    } else {
        UnboundDecision::NotFound { clear }
    }
}

/// Join a path with an optional non-empty query string. The path is normalised
/// to a same-origin absolute path first ([`unbound::sanitize_dest`]) so a
/// protocol-relative remainder can't become an off-origin redirect/href.
fn join_path_query(path: &str, query: Option<&str>) -> String {
    let path = unbound::sanitize_dest(path);
    match query {
        Some(q) if !q.is_empty() => format!("{path}?{q}"),
        _ => path.into_owned(),
    }
}

/// Read the per-request site directive header (`X-Yerd-Site`, or its dash-free
/// alias), if present and valid UTF-8.
fn site_header_value(headers: &http::HeaderMap) -> Option<&str> {
    headers
        .get(unbound::SITE_HEADER)
        .or_else(|| headers.get(unbound::SITE_HEADER_ALIAS))
        .and_then(|v| v.to_str().ok())
}

/// Human label for a site kind, used in the picker rows.
fn kind_label(kind: SiteKind) -> &'static str {
    match kind {
        SiteKind::Parked => "parked",
        SiteKind::Linked => "linked",
    }
}

/// Build a `ProxyError` for a (practically unreachable) synthetic-response
/// construction failure.
fn synthetic_error(msg: &'static str) -> ProxyError {
    ProxyError::BackendProtocol {
        source: std::io::Error::other(msg),
    }
}

/// `303 See Other` to `location`, pinning the origin to `name` via `Set-Cookie`.
fn switch_response(name: &str, location: &str) -> Result<Response<BoxBody>, ProxyError> {
    let set_cookie = unbound::build_set_cookie(name);
    Response::builder()
        .status(StatusCode::SEE_OTHER)
        .header(
            LOCATION,
            HeaderValue::from_str(location)
                .map_err(|_| synthetic_error("invalid switch location"))?,
        )
        .header(
            SET_COOKIE,
            HeaderValue::from_str(&set_cookie)
                .map_err(|_| synthetic_error("invalid pin cookie"))?,
        )
        .header(CACHE_CONTROL, "no-store")
        .header(SERVER, server_header())
        .body(empty_body())
        .map_err(|_| synthetic_error("switch response build failed"))
}

/// `303 See Other` to `/`, clearing the pin cookie - the bare `/~` escape
/// hatch back to the picker.
fn clear_response() -> Result<Response<BoxBody>, ProxyError> {
    Response::builder()
        .status(StatusCode::SEE_OTHER)
        .header(LOCATION, HeaderValue::from_static("/"))
        .header(
            SET_COOKIE,
            HeaderValue::from_str(&unbound::build_clear_cookie())
                .map_err(|_| synthetic_error("invalid clear cookie"))?,
        )
        .header(CACHE_CONTROL, "no-store")
        .header(SERVER, server_header())
        .body(empty_body())
        .map_err(|_| synthetic_error("clear response build failed"))
}

/// `200` picker page; clears a stale pin cookie when `clear` is set.
fn picker_response(body_html: String, clear: bool) -> Result<Response<BoxBody>, ProxyError> {
    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(SERVER, server_header())
        .header(CACHE_CONTROL, "no-store")
        .header(CONTENT_TYPE, "text/html; charset=utf-8");
    if clear {
        builder = builder.header(
            SET_COOKIE,
            HeaderValue::from_str(&unbound::build_clear_cookie())
                .map_err(|_| synthetic_error("invalid clear cookie"))?,
        );
    }
    builder
        .body(owned_bytes_body(body_html.into_bytes()))
        .map_err(|_| synthetic_error("picker response build failed"))
}

/// `404` for unbound requests. Always `Cache-Control: no-store` - in unbound
/// mode the same localhost URL serves different sites by pin, so a negative
/// response must never be cached and resurface after the user pins a site.
/// Clears a stale pin cookie when `clear` is set.
fn unbound_not_found(clear: bool) -> Result<Response<BoxBody>, ProxyError> {
    let mut builder = Response::builder()
        .status(StatusCode::NOT_FOUND)
        .header(SERVER, server_header())
        .header(CACHE_CONTROL, "no-store")
        .header(CONTENT_TYPE, "text/plain; charset=utf-8");
    if clear {
        builder = builder.header(
            SET_COOKIE,
            HeaderValue::from_str(&unbound::build_clear_cookie())
                .map_err(|_| synthetic_error("invalid clear cookie"))?,
        );
    }
    builder
        .body(bytes_body(b"No site matches this Host.\n"))
        .map_err(|_| synthetic_error("not found response build failed"))
}

/// `Server: yerd` - stamped on every synthetic (proxy-originated) response so
/// the macOS port-redirect probe can confirm a connection to 80/443 actually
/// reaches *this* proxy, not some other listener. See [`yerd_core::PROXY_SERVER_ID`].
fn server_header() -> HeaderValue {
    HeaderValue::from_static(yerd_core::PROXY_SERVER_ID)
}

fn bad_request_response() -> Response<BoxBody> {
    Response::builder()
        .status(StatusCode::BAD_REQUEST)
        .header(SERVER, server_header())
        .header(CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(bytes_body(b"Missing or invalid Host header.\n"))
        .unwrap_or_else(|_| Response::new(empty_body()))
}

fn not_found_response() -> Response<BoxBody> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .header(SERVER, server_header())
        .header(CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(bytes_body(b"No site matches this Host.\n"))
        .unwrap_or_else(|_| Response::new(empty_body()))
}

/// `421 Misdirected Request` for a LAN-port request whose `Host` is neither an
/// IP literal nor one of the site's own names, so a DNS-rebinding page can't
/// read the site.
fn misdirected_response() -> Response<BoxBody> {
    Response::builder()
        .status(StatusCode::MISDIRECTED_REQUEST)
        .header(SERVER, server_header())
        .header(CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(bytes_body(b"This port only answers to its IP address.\n"))
        .unwrap_or_else(|_| Response::new(empty_body()))
}

fn tunnel_not_found_response() -> Response<BoxBody> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .header(SERVER, server_header())
        .header(CACHE_CONTROL, "no-store")
        .header(CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(bytes_body(b"No shared site matches this Host.\n"))
        .unwrap_or_else(|_| Response::new(empty_body()))
}

/// `401` asking for the share password. `Cache-Control: no-store` so an edge or
/// browser never caches the challenge in place of the protected page.
fn unauthorized_response() -> Response<BoxBody> {
    Response::builder()
        .status(StatusCode::UNAUTHORIZED)
        .header(SERVER, server_header())
        .header(
            WWW_AUTHENTICATE,
            r#"Basic realm="Yerd share", charset="UTF-8""#,
        )
        .header(CACHE_CONTROL, "no-store")
        .header(CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(bytes_body(b"This shared site is password protected.\n"))
        .unwrap_or_else(|_| Response::new(empty_body()))
}

fn internal_error_response() -> Response<BoxBody> {
    Response::builder()
        .status(StatusCode::INTERNAL_SERVER_ERROR)
        .header(SERVER, server_header())
        .header(CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(bytes_body(b"Proxy internal error.\n"))
        .unwrap_or_else(|_| Response::new(empty_body()))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod unbound_tests {
    use super::*;
    use yerd_core::{PhpVersion, RouterConfig};

    const HTML: Option<&str> = Some("text/html,application/xhtml+xml");

    fn router() -> SiteRouter {
        let cfg = RouterConfig::new("test").unwrap();
        SiteRouter::from_sites(
            cfg,
            [
                Site::parked("app", "/srv/app", PhpVersion::new(8, 3)).unwrap(),
                Site::linked("blog", "/srv/blog", PhpVersion::new(8, 3)).unwrap(),
            ],
        )
        .unwrap()
    }

    /// GET classification with the shared router.
    fn classify(
        path: &str,
        query: Option<&str>,
        header: Option<&str>,
        cookie: Option<&str>,
        accept: Option<&str>,
    ) -> UnboundDecision {
        classify_unbound(&router(), &Method::GET, path, query, header, cookie, accept)
    }

    fn served_name(d: UnboundDecision) -> String {
        match d {
            UnboundDecision::Serve(s) => s.name().to_owned(),
            other => panic!("expected Serve, got {}", variant(&other)),
        }
    }

    fn variant(d: &UnboundDecision) -> &'static str {
        match d {
            UnboundDecision::Serve(_) => "Serve",
            UnboundDecision::Switch { .. } => "Switch",
            UnboundDecision::Picker { .. } => "Picker",
            UnboundDecision::NotFound { .. } => "NotFound",
            UnboundDecision::ClearPin => "ClearPin",
        }
    }

    #[test]
    fn header_routes_directly() {
        assert_eq!(
            served_name(classify("/", None, Some("app.test"), None, None)),
            "app"
        );
        assert_eq!(
            served_name(classify("/", None, Some("blog"), None, None)),
            "blog"
        );
    }

    #[test]
    fn header_unknown_is_404_not_picker() {
        match classify("/", None, Some("ghost.test"), None, HTML) {
            UnboundDecision::NotFound { clear } => assert!(!clear),
            other => panic!("expected NotFound, got {}", variant(&other)),
        }
    }

    #[test]
    fn switch_sets_cookie_and_location() {
        match classify("/~app.test", None, None, None, HTML) {
            UnboundDecision::Switch { name, location } => {
                assert_eq!(name, "app");
                assert_eq!(location, "/");
            }
            other => panic!("expected Switch, got {}", variant(&other)),
        }
        match classify("/~app.test/x", Some("y=1"), None, None, None) {
            UnboundDecision::Switch { name, location } => {
                assert_eq!(name, "app");
                assert_eq!(location, "/x?y=1");
            }
            other => panic!("expected Switch, got {}", variant(&other)),
        }
    }

    #[test]
    fn switch_works_for_any_method() {
        let d = classify_unbound(
            &router(),
            &Method::POST,
            "/~app.test/login",
            None,
            None,
            None,
            None,
        );
        assert!(matches!(d, UnboundDecision::Switch { .. }));
    }

    #[test]
    fn switch_beats_existing_cookie() {
        assert_eq!(
            match classify("/~blog.test/p", None, None, Some("yerd-site=app"), HTML) {
                UnboundDecision::Switch { name, .. } => name,
                other => panic!("expected Switch, got {}", variant(&other)),
            },
            "blog"
        );
    }

    #[test]
    fn bare_tilde_clears_pin() {
        for path in ["/~", "/~/"] {
            assert!(
                matches!(
                    classify(path, None, None, None, HTML),
                    UnboundDecision::ClearPin
                ),
                "path {path:?} with no cookie"
            );
            assert!(
                matches!(
                    classify(path, None, None, Some("yerd-site=app"), HTML),
                    UnboundDecision::ClearPin
                ),
                "path {path:?} should clear an existing pin"
            );
        }
    }

    #[test]
    fn header_beats_bare_clear() {
        assert_eq!(
            served_name(classify("/~", None, Some("app.test"), None, HTML)),
            "app"
        );
    }

    #[test]
    fn domain_switch_not_confused_with_clear() {
        for path in ["/~app.test", "/~app.test/"] {
            assert!(
                matches!(
                    classify(path, None, None, None, HTML),
                    UnboundDecision::Switch { .. }
                ),
                "path {path:?} should still switch"
            );
        }
    }

    #[test]
    fn unknown_switch_degrades_to_picker_for_browsers() {
        match classify("/~nope.test/p", None, None, None, HTML) {
            UnboundDecision::Picker { dest, clear } => {
                assert_eq!(dest, "/p");
                assert!(!clear);
            }
            other => panic!("expected Picker, got {}", variant(&other)),
        }
        assert!(matches!(
            classify("/~nope.test/p", None, None, None, Some("application/json")),
            UnboundDecision::NotFound { .. }
        ));
    }

    #[test]
    fn cookie_serves_pinned_site() {
        assert_eq!(
            served_name(classify(
                "/dashboard",
                None,
                None,
                Some("yerd-site=app"),
                None
            )),
            "app"
        );
    }

    #[test]
    fn stale_cookie_clears_and_picks_or_404s() {
        match classify("/x", None, None, Some("yerd-site=ghost"), HTML) {
            UnboundDecision::Picker { dest, clear } => {
                assert_eq!(dest, "/x");
                assert!(clear);
            }
            other => panic!("expected Picker, got {}", variant(&other)),
        }
        match classify(
            "/x.css",
            None,
            None,
            Some("yerd-site=ghost"),
            Some("text/css"),
        ) {
            UnboundDecision::NotFound { clear } => assert!(clear),
            other => panic!("expected NotFound, got {}", variant(&other)),
        }
    }

    #[test]
    fn no_cookie_navigation_shows_picker_with_dest() {
        match classify("/example", Some("x=1"), None, None, HTML) {
            UnboundDecision::Picker { dest, clear } => {
                assert_eq!(dest, "/example?x=1");
                assert!(!clear);
            }
            other => panic!("expected Picker, got {}", variant(&other)),
        }
    }

    #[test]
    fn no_cookie_asset_request_is_404() {
        assert!(matches!(
            classify("/app.css", None, None, None, Some("text/css,*/*;q=0.1")),
            UnboundDecision::NotFound { clear: false }
        ));
    }

    #[test]
    fn header_beats_switch() {
        assert_eq!(
            served_name(classify(
                "/~blog.test/p",
                None,
                Some("app.test"),
                None,
                HTML
            )),
            "app"
        );
    }

    #[test]
    fn blank_header_falls_through() {
        match classify("/", None, Some("   "), None, HTML) {
            UnboundDecision::Picker { dest, .. } => assert_eq!(dest, "/"),
            other => panic!("expected Picker, got {}", variant(&other)),
        }
    }

    #[test]
    fn switch_location_is_same_origin() {
        match classify("/~app.test//evil.com", None, None, None, HTML) {
            UnboundDecision::Switch { location, .. } => assert_eq!(location, "/evil.com"),
            other => panic!("expected Switch, got {}", variant(&other)),
        }
        match classify("//evil.com", None, None, None, HTML) {
            UnboundDecision::Picker { dest, .. } => assert_eq!(dest, "/evil.com"),
            other => panic!("expected Picker, got {}", variant(&other)),
        }
    }

    #[test]
    fn site_header_value_prefers_canonical_then_alias() {
        let mut h = http::HeaderMap::new();
        assert_eq!(site_header_value(&h), None);
        h.insert("x-yerdsite", "blog".parse().unwrap());
        assert_eq!(site_header_value(&h), Some("blog"));
        h.insert("x-yerd-site", "app.test".parse().unwrap());
        assert_eq!(site_header_value(&h), Some("app.test"));
    }

    fn header(resp: &Response<BoxBody>, name: http::header::HeaderName) -> Option<String> {
        resp.headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    }

    #[test]
    fn switch_response_shape() {
        let resp = switch_response("app", "/x?y=1").unwrap();
        assert_eq!(resp.status(), StatusCode::SEE_OTHER);
        assert_eq!(header(&resp, LOCATION).as_deref(), Some("/x?y=1"));
        assert_eq!(header(&resp, CACHE_CONTROL).as_deref(), Some("no-store"));
        assert!(header(&resp, SET_COOKIE).unwrap().contains("yerd-site=app"));
    }

    #[test]
    fn clear_response_shape() {
        let resp = clear_response().unwrap();
        assert_eq!(resp.status(), StatusCode::SEE_OTHER);
        assert_eq!(header(&resp, LOCATION).as_deref(), Some("/"));
        assert_eq!(header(&resp, CACHE_CONTROL).as_deref(), Some("no-store"));
        let set_cookie = header(&resp, SET_COOKIE).unwrap();
        assert!(set_cookie.contains("Max-Age=0"));
        assert!(set_cookie.contains("yerd-site=;"));
    }

    #[test]
    fn picker_response_shape() {
        let plain = picker_response("<html></html>".to_owned(), false).unwrap();
        assert_eq!(plain.status(), StatusCode::OK);
        assert_eq!(header(&plain, CACHE_CONTROL).as_deref(), Some("no-store"));
        assert!(header(&plain, CONTENT_TYPE).unwrap().contains("text/html"));
        assert!(header(&plain, SET_COOKIE).is_none());

        let cleared = picker_response("<html></html>".to_owned(), true).unwrap();
        assert!(header(&cleared, SET_COOKIE).unwrap().contains("Max-Age=0"));
    }

    #[test]
    fn unbound_not_found_clear_variant_carries_no_store_and_clear_cookie() {
        let cleared = unbound_not_found(true).unwrap();
        assert_eq!(cleared.status(), StatusCode::NOT_FOUND);
        assert_eq!(header(&cleared, CACHE_CONTROL).as_deref(), Some("no-store"));
        assert!(header(&cleared, SET_COOKIE).unwrap().contains("Max-Age=0"));

        let plain = unbound_not_found(false).unwrap();
        assert_eq!(plain.status(), StatusCode::NOT_FOUND);
        assert_eq!(header(&plain, CACHE_CONTROL).as_deref(), Some("no-store"));
        assert!(header(&plain, SET_COOKIE).is_none());
    }

    #[test]
    fn bare_label_switch_resolves_like_header() {
        match classify("/~app/dash", None, None, None, HTML) {
            UnboundDecision::Switch { name, location } => {
                assert_eq!(name, "app");
                assert_eq!(location, "/dash");
            }
            other => panic!("expected Switch, got {}", variant(&other)),
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod synthetic_response_tests {
    use super::*;

    fn header_val(resp: &Response<BoxBody>, name: http::header::HeaderName) -> Option<String> {
        resp.headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    }

    #[test]
    fn join_path_query_appends_non_empty_query() {
        assert_eq!(join_path_query("/x", Some("a=1")), "/x?a=1");
    }

    #[test]
    fn join_path_query_drops_empty_or_missing_query() {
        assert_eq!(join_path_query("/x", Some("")), "/x");
        assert_eq!(join_path_query("/x", None), "/x");
    }

    /// sanitize_dest collapses a protocol-relative remainder to same-origin.
    #[test]
    fn join_path_query_normalises_protocol_relative_path() {
        assert_eq!(join_path_query("//evil.com", None), "/evil.com");
        assert_eq!(join_path_query("//evil.com", Some("q=1")), "/evil.com?q=1");
    }

    #[test]
    fn kind_label_maps_each_variant() {
        assert_eq!(kind_label(SiteKind::Parked), "parked");
        assert_eq!(kind_label(SiteKind::Linked), "linked");
    }

    #[test]
    fn synthetic_error_is_backend_protocol() {
        let e = synthetic_error("boom");
        assert!(matches!(e, ProxyError::BackendProtocol { .. }));
        assert!(e.to_string().contains("backend protocol"));
    }

    #[test]
    fn server_header_is_proxy_id() {
        assert_eq!(
            server_header().to_str().unwrap(),
            yerd_core::PROXY_SERVER_ID
        );
    }

    #[test]
    fn decide_picker_picks_for_html_get() {
        match decide_picker(true, "/x".to_owned(), false) {
            UnboundDecision::Picker { dest, clear } => {
                assert_eq!(dest, "/x");
                assert!(!clear);
            }
            _ => panic!("expected Picker"),
        }
    }

    #[test]
    fn decide_picker_404s_for_non_html() {
        match decide_picker(false, "/x".to_owned(), true) {
            UnboundDecision::NotFound { clear } => assert!(clear),
            _ => panic!("expected NotFound"),
        }
    }

    #[test]
    fn bad_request_response_shape() {
        let resp = bad_request_response();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            header_val(&resp, SERVER).as_deref(),
            Some(yerd_core::PROXY_SERVER_ID)
        );
        assert!(header_val(&resp, CONTENT_TYPE)
            .unwrap()
            .contains("text/plain"));
    }

    #[test]
    fn not_found_response_shape() {
        let resp = not_found_response();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            header_val(&resp, SERVER).as_deref(),
            Some(yerd_core::PROXY_SERVER_ID)
        );
        assert!(header_val(&resp, CONTENT_TYPE)
            .unwrap()
            .contains("text/plain"));
    }

    #[test]
    fn internal_error_response_shape() {
        let resp = internal_error_response();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            header_val(&resp, SERVER).as_deref(),
            Some(yerd_core::PROXY_SERVER_ID)
        );
        assert!(header_val(&resp, CONTENT_TYPE)
            .unwrap()
            .contains("text/plain"));
    }

    /// A control char in the Location makes `HeaderValue::from_str` fail,
    /// exercising the synthetic_error map_err branch (otherwise unreachable
    /// from the sanitised happy path).
    #[test]
    fn switch_response_rejects_invalid_location() {
        let err = switch_response("app", "/bad\nlocation").unwrap_err();
        assert!(matches!(err, ProxyError::BackendProtocol { .. }));
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod login_token_tests {
    use super::*;

    struct FakeConsumer {
        valid: bool,
        target_user: &'static str,
    }
    impl LoginTokenConsumer for FakeConsumer {
        fn consume(&self, _site: &str, _token: &str) -> Option<String> {
            self.valid.then(|| self.target_user.to_owned())
        }
    }

    /// A consumer with real single-use semantics: valid exactly once.
    struct OnceConsumer(std::sync::atomic::AtomicBool);
    impl LoginTokenConsumer for OnceConsumer {
        fn consume(&self, _site: &str, _token: &str) -> Option<String> {
            self.0
                .swap(false, std::sync::atomic::Ordering::SeqCst)
                .then(String::new)
        }
    }

    fn get_req(uri: &str) -> Request<()> {
        Request::builder().uri(uri).body(()).unwrap()
    }

    fn path_and_query(req: &Request<()>) -> &str {
        req.uri()
            .path_and_query()
            .map_or("/", http::uri::PathAndQuery::as_str)
    }

    #[test]
    fn valid_token_strips_query_and_returns_target_user() {
        let mut req = get_req("/wp-admin/?a=1&yerd_login_token=abc&b=2");
        let consumer = FakeConsumer {
            valid: true,
            target_user: "",
        };
        assert!(consume_login_token_if_present(&mut req, "blog", &consumer).is_some());
        assert_eq!(path_and_query(&req), "/wp-admin/?a=1&b=2");
    }

    #[test]
    fn valid_token_with_configured_user_returns_that_username() {
        let mut req = get_req("/wp-admin/?yerd_login_token=abc");
        let consumer = FakeConsumer {
            valid: true,
            target_user: "editor",
        };
        assert_eq!(
            consume_login_token_if_present(&mut req, "blog", &consumer).as_deref(),
            Some("editor")
        );
    }

    #[test]
    fn path_outside_wp_admin_is_never_considered() {
        let mut req = get_req("/?yerd_login_token=abc");
        let consumer = FakeConsumer {
            valid: true,
            target_user: "",
        };
        assert!(consume_login_token_if_present(&mut req, "blog", &consumer).is_none());
        assert_eq!(path_and_query(&req), "/?yerd_login_token=abc");
    }

    #[test]
    fn missing_token_is_declined() {
        let mut req = get_req("/wp-admin/");
        let consumer = FakeConsumer {
            valid: true,
            target_user: "",
        };
        assert!(consume_login_token_if_present(&mut req, "blog", &consumer).is_none());
    }

    #[test]
    fn invalid_token_leaves_query_untouched() {
        let mut req = get_req("/wp-admin/?yerd_login_token=abc");
        let consumer = FakeConsumer {
            valid: false,
            target_user: "",
        };
        assert!(consume_login_token_if_present(&mut req, "blog", &consumer).is_none());
        assert_eq!(path_and_query(&req), "/wp-admin/?yerd_login_token=abc");
    }

    /// The same token presented twice must only work once.
    #[test]
    fn replayed_token_is_rejected_on_second_presentation() {
        let consumer = OnceConsumer(std::sync::atomic::AtomicBool::new(true));
        let mut req1 = get_req("/wp-admin/?yerd_login_token=abc");
        assert!(consume_login_token_if_present(&mut req1, "blog", &consumer).is_some());
        let mut req2 = get_req("/wp-admin/?yerd_login_token=abc");
        assert!(consume_login_token_if_present(&mut req2, "blog", &consumer).is_none());
        assert_eq!(
            path_and_query(&req2),
            "/wp-admin/?yerd_login_token=abc",
            "a rejected replay must leave the query untouched, not strip it"
        );
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod classify_fallthrough_tests {
    use super::*;
    use yerd_core::{PhpVersion, RouterConfig, Site};

    const HTML: Option<&str> = Some("text/html");

    fn router() -> SiteRouter {
        let cfg = RouterConfig::new("test").unwrap();
        SiteRouter::from_sites(
            cfg,
            [Site::parked("app", "/srv/app", PhpVersion::new(8, 3)).unwrap()],
        )
        .unwrap()
    }

    /// A cookie that carries no `yerd-site` pin must NOT clear anything and
    /// must fall through to the no-pin picker/404 path.
    #[test]
    fn unparseable_cookie_falls_through_to_normal_classification() {
        let d = classify_unbound(
            &router(),
            &Method::GET,
            "/dash",
            None,
            None,
            Some("session=abc; theme=dark"),
            HTML,
        );
        match d {
            UnboundDecision::Picker { dest, clear } => {
                assert_eq!(dest, "/dash");
                assert!(!clear);
            }
            other => panic!("expected Picker, got {other:?}"),
        }
    }

    /// POST with an HTML Accept is still not a browser navigation we render a
    /// picker for, so it must 404 (no HTML to non-GET traffic).
    #[test]
    fn non_get_navigation_without_pin_is_not_found() {
        let d = classify_unbound(&router(), &Method::POST, "/", None, None, None, HTML);
        assert!(matches!(d, UnboundDecision::NotFound { clear: false }));
    }

    /// The dotted `app.test` form resolves through `router.resolve` (not the
    /// bare-label `get` fallback) and serves directly.
    #[test]
    fn header_domain_form_resolves_via_resolver() {
        let d = classify_unbound(
            &router(),
            &Method::GET,
            "/",
            None,
            Some("app.test"),
            None,
            None,
        );
        match d {
            UnboundDecision::Serve(s) => assert_eq!(s.name(), "app"),
            other => panic!("expected Serve, got {other:?}"),
        }
    }

    impl std::fmt::Debug for UnboundDecision {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let label = match self {
                UnboundDecision::Serve(_) => "Serve",
                UnboundDecision::Switch { .. } => "Switch",
                UnboundDecision::Picker { .. } => "Picker",
                UnboundDecision::NotFound { .. } => "NotFound",
                UnboundDecision::ClearPin => "ClearPin",
            };
            f.write_str(label)
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod gate_response_tests {
    use super::*;
    use http_body_util::BodyExt;

    async fn body_text(resp: Response<BoxBody>) -> String {
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    fn failure() -> GateFailure<'static> {
        static TAIL: [String; 0] = [];
        GateFailure {
            site: "app",
            process: "secret-worker",
            message: "token=hunter2",
            log_tail: &TAIL,
            retry_after: Duration::from_secs(10),
        }
    }

    #[tokio::test]
    async fn shared_origins_never_see_failure_details() {
        let tail = vec!["DB_PASSWORD=hunter2".to_owned()];
        let detailed = GateFailure {
            log_tail: &tail,
            ..failure()
        };
        for origin in [RequestOrigin::Lan, RequestOrigin::Tunnel] {
            for navigation in [true, false] {
                let resp = failed_response(origin, "app.test", navigation, &detailed);
                assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
                assert_eq!(resp.headers()[RETRY_AFTER], "10");
                assert_eq!(resp.headers()[warmup::GATE_HEADER], warmup::GATE_FAILED);
                let body = body_text(resp).await;
                let markup = body
                    .rsplit_once("</style>")
                    .map_or(body.as_str(), |(_, rest)| rest);
                for secret in ["secret-worker", "hunter2", "DB_PASSWORD"] {
                    assert!(
                        !markup.contains(secret),
                        "{origin:?} nav={navigation}: {body}"
                    );
                }
                assert!(body.contains("failed to start"), "{body}");
            }
        }
    }

    #[tokio::test]
    async fn local_origin_sees_failure_details() {
        let tail = vec!["line one".to_owned()];
        let detailed = GateFailure {
            log_tail: &tail,
            ..failure()
        };
        for navigation in [true, false] {
            let resp = failed_response(RequestOrigin::Local, "app.test", navigation, &detailed);
            let body = body_text(resp).await;
            assert!(body.contains("secret-worker"), "{body}");
            assert!(body.contains("line one"), "{body}");
        }
    }

    #[tokio::test]
    async fn warming_response_shapes() {
        let nav = warming_response("app.test", true, true, Duration::from_secs(2));
        assert_eq!(nav.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(nav.headers()[RETRY_AFTER], "2");
        assert_eq!(nav.headers()[CONTENT_TYPE], "text/html; charset=utf-8");
        assert_eq!(nav.headers()[warmup::GATE_HEADER], warmup::GATE_STARTING);
        assert!(body_text(nav).await.contains("http-equiv=\"refresh\""));
        let api = warming_response("app.test", false, true, Duration::from_millis(10));
        assert_eq!(api.headers()[RETRY_AFTER], "1");
        assert_eq!(api.headers()[CONTENT_TYPE], "text/plain; charset=utf-8");
        assert_eq!(api.headers()[warmup::GATE_HEADER], warmup::GATE_STARTING);
    }

    #[tokio::test]
    async fn warming_page_offers_output_only_locally() {
        let local = warming_response("app.test", true, true, Duration::from_secs(2));
        assert!(body_text(local).await.contains("id=\"output\""));
        let shared = warming_response("app.test", true, false, Duration::from_secs(2));
        assert!(!body_text(shared).await.contains("id=\"output\""));
    }

    #[tokio::test]
    async fn gate_log_response_shapes() {
        let lines = vec!["\u{1b}[1mbuilding\u{1b}[0m".to_owned()];
        let resp = gate_log_response(Some(&lines));
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(resp.headers()[CONTENT_TYPE], "text/plain; charset=utf-8");
        assert_eq!(body_text(resp).await, "building\n");
        assert_eq!(gate_log_response(None).status(), StatusCode::NO_CONTENT);
    }

    #[test]
    fn gate_response_forces_no_store_over_site_headers() {
        let headers = [
            ResponseHeader::new("Cache-Control", "public, max-age=600").unwrap(),
            ResponseHeader::new("X-Site", "yes").unwrap(),
            ResponseHeader::new("Content-Security-Policy", "default-src 'self'").unwrap(),
            ResponseHeader::new("Content-Security-Policy-Report-Only", "script-src 'none'")
                .unwrap(),
            ResponseHeader::new("Content-Type", "application/json").unwrap(),
        ];
        let resp = gate_response(
            warming_response("app.test", true, true, Duration::from_secs(2)),
            Some(&headers),
        );
        let values: Vec<_> = resp.headers().get_all(CACHE_CONTROL).iter().collect();
        assert_eq!(values, ["no-store"]);
        assert_eq!(resp.headers()["x-site"], "yes");
        assert_eq!(resp.headers()[CONTENT_TYPE], "text/html; charset=utf-8");
        assert!(!resp.headers().contains_key(CONTENT_SECURITY_POLICY));
        assert!(!resp
            .headers()
            .contains_key(CONTENT_SECURITY_POLICY_REPORT_ONLY));
    }
}
