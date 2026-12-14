//! `ProxyServer::serve_lan_site`: one site served on its own LAN port.
//!
//! A device on the LAN opens `http://<lan-ip>:<port>`, so there is no `.test`
//! name to route by: the listener serves one fixed site. The request's real
//! `Host` (`<lan-ip>:<port>`) is passed through to PHP and to any upstream as
//! `X-Forwarded-Host`, so the app builds links the device can follow.

use std::future::Future;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use http::header::HOST;
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinSet;
use yerd_core::site_process::{has_forwarding_header, request_origin};

use super::{
    bad_request_response, failed_request_response, misdirected_response, not_found_response,
    serve_routed, site_path_rules, PrependSource, RoutedCtx, SharedRouter,
};
use crate::client_tls::ProxyClientTls;
use crate::error::ProxyError;
use crate::forward::upgrade::CloseSignal;
use crate::forward::BoxBody;
use crate::traits::BackendResolver;
use crate::ProxyServer;

/// Parameters for [`ProxyServer::serve_lan_site`].
pub struct LanSiteBinding {
    /// The bound listener, normally `0.0.0.0:<port>`.
    pub listener: TcpListener,
    /// The name of the one site this listener serves.
    pub site: String,
    /// The `WordPress` public-URL `auto_prepend_file` script, when the daemon
    /// wrote one. `None` disables the override.
    pub public_url_prepend: Option<PathBuf>,
}

struct LanCtx<R> {
    site: String,
    router: SharedRouter,
    resolver: Arc<R>,
    symlink_protection: Arc<AtomicBool>,
    client_tls: Arc<ProxyClientTls>,
    public_url_prepend: Option<PathBuf>,
}

impl ProxyServer {
    /// Serve one site on its LAN port until `shutdown` resolves. On shutdown
    /// the listener closes, idle keep-alive connections and upgraded tunnels
    /// end, and requests in flight get a short grace period, so the site is
    /// no longer served once this returns.
    ///
    /// Plain HTTP/1.1 (with upgrades). Each connection passes the same
    /// [`yerd_core::is_lan_source`] peer filter as the main listeners in LAN
    /// mode. Every request is served as `binding.site`, never redirected to
    /// HTTPS, and never consumes a one-click login token. A `WordPress` site
    /// gets the public-URL override for the request's own host, as on the
    /// tunnel. A request without a `Host` answers `400`, and one whose `Host`
    /// is neither an IP literal nor one of the site's own names answers `421`
    /// (DNS rebinding). Once the site is gone, every request answers `404`.
    pub async fn serve_lan_site<R, S>(
        binding: LanSiteBinding,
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
        let LanSiteBinding {
            listener,
            site,
            public_url_prepend,
        } = binding;
        let ctx = Arc::new(LanCtx {
            site,
            router,
            resolver: backend_resolver,
            symlink_protection,
            client_tls,
            public_url_prepend,
        });
        let (close_tx, close_rx) = watch::channel(false);
        let mut connections = JoinSet::new();
        tokio::pin!(shutdown);
        loop {
            tokio::select! {
                biased;
                () = &mut shutdown => break,
                Some(_) = connections.join_next(), if !connections.is_empty() => {}
                accepted = listener.accept() => {
                    match accepted {
                        Ok((stream, peer)) => {
                            if !yerd_core::is_lan_source(peer.ip()) {
                                continue;
                            }
                            connections.spawn(serve_lan_connection(
                                stream,
                                peer,
                                ctx.clone(),
                                close_rx.clone(),
                            ));
                        }
                        Err(e) => {
                            tracing::debug!(
                                target: "yerd_proxy::accept",
                                error = %e,
                                "LAN site accept failed",
                            );
                        }
                    }
                }
            }
        }
        drop(listener);
        let _ = close_tx.send(true);
        let drained = async { while connections.join_next().await.is_some() {} };
        if tokio::time::timeout(CLOSE_GRACE, drained).await.is_err() {
            connections.abort_all();
        }
        Ok(())
    }
}

/// How long a closing LAN listener lets in-flight requests finish before it
/// drops their connections.
const CLOSE_GRACE: Duration = Duration::from_secs(1);

/// Serve one connection until it ends or `close` turns `true`. On close, an
/// idle keep-alive connection ends at once, a request in flight finishes
/// first, and an upgraded tunnel (which carries the same signal) ends too.
async fn serve_lan_connection<R: BackendResolver>(
    stream: tokio::net::TcpStream,
    peer: SocketAddr,
    ctx: Arc<LanCtx<R>>,
    mut close: watch::Receiver<bool>,
) {
    let server_addr = stream
        .local_addr()
        .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], 0)));
    let io = TokioIo::new(stream);
    let signal = CloseSignal(close.clone());
    let svc = service_fn(move |mut req: Request<Incoming>| {
        req.extensions_mut().insert(signal.clone());
        handle_lan_request(req, peer, server_addr, ctx.clone())
    });
    let conn = hyper::server::conn::http1::Builder::new()
        .serve_connection(io, svc)
        .with_upgrades();
    tokio::pin!(conn);
    tokio::select! {
        _ = conn.as_mut() => return,
        _ = close.wait_for(|closed| *closed) => {}
    }
    conn.as_mut().graceful_shutdown();
    let _ = conn.await;
}

async fn handle_lan_request<R: BackendResolver>(
    req: Request<Incoming>,
    peer_addr: SocketAddr,
    server_addr: SocketAddr,
    ctx: Arc<LanCtx<R>>,
) -> Result<Response<BoxBody>, std::convert::Infallible> {
    match dispatch_lan(req, peer_addr, server_addr, &ctx).await {
        Ok(resp) => Ok(resp),
        Err(e) => Ok(failed_request_response(&e)),
    }
}

async fn dispatch_lan<R: BackendResolver>(
    req: Request<Incoming>,
    peer_addr: SocketAddr,
    server_addr: SocketAddr,
    ctx: &LanCtx<R>,
) -> Result<Response<BoxBody>, ProxyError> {
    let Some(host) = req
        .headers()
        .get(HOST)
        .and_then(|v| v.to_str().ok())
        .filter(|h| !h.is_empty())
        .map(str::to_owned)
    else {
        return Ok(bad_request_response());
    };
    let (site, matched, route, headers) = {
        let guard = ctx.router.read().await;
        let Some(site) = guard.get(&ctx.site).cloned() else {
            return Ok(not_found_response());
        };
        let own_name = guard.resolve(&host).is_some_and(|s| s.name() == ctx.site);
        if !own_name && !yerd_core::lan::host_is_ip_literal(&host) {
            return Ok(misdirected_response());
        }
        let (matched, route) = site_path_rules(&guard, &site, req.uri().path());
        let headers = guard.shared_response_headers(site.name());
        (site, matched, route, headers)
    };

    let prepend = match ctx.public_url_prepend.as_deref() {
        Some(script) if ctx.resolver.is_wordpress(&site).await => PrependSource::PublicUrl {
            script,
            url: format!("http://{host}"),
        },
        _ => PrependSource::None,
    };
    let origin = request_origin(
        peer_addr.ip(),
        false,
        has_forwarding_header(req.headers().keys().map(http::HeaderName::as_str)),
    );

    serve_routed(
        req,
        &site,
        matched,
        route,
        RoutedCtx {
            resolver: ctx.resolver.as_ref(),
            client_tls: ctx.client_tls.as_ref(),
            host: &host,
            server_addr,
            peer_addr,
            origin,
            https: false,
            symlink_protection: ctx.symlink_protection.load(Ordering::Relaxed),
            prepend,
            headers,
        },
    )
    .await
}
