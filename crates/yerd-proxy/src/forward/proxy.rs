//! Reverse-proxy forwarder for whole-host proxies and path-into-site rules.
//!
//! Forwards a request to an arbitrary `http(s)://host:port` upstream. Handles
//! both normal requests (streaming the original body and response) and
//! `Connection: Upgrade` websockets (via [`crate::forward::upgrade::tunnel_over`]).
//! A dead or unreachable upstream yields `Ok(502 Bad Gateway)` - never an `Err`,
//! which `handle_request` would map to a 500.
//!
//! [`forward_loopback`] is the same forwarder aimed at an app listening on a
//! loopback port (a Laravel Rust site); it reports a refused connection
//! distinctly so the caller can show the loading page instead of a 502.

use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::Duration;

use http::header::{CONTENT_TYPE, SERVER};
use http::{HeaderMap, HeaderName, HeaderValue, Request, Response, StatusCode};
use http_body_util::BodyExt;
use hyper::body::Incoming;
use hyper_util::rt::TokioIo;
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use yerd_core::UpstreamTarget;

use crate::client_tls::ProxyClientTls;
use crate::error::ProxyError;
use crate::forward::upgrade;
use crate::forward::{bytes_body, empty_body, BoxBody};

/// Cap on establishing the upstream connection (TCP connect, then TLS handshake
/// for an https upstream), so a black-hole host can't hang the request
/// indefinitely. Deliberately bounds *connection setup* only, not the
/// response-header wait or the body stream, so a legitimately slow-first-byte or
/// long-lived streaming upstream is never cut off.
const UPSTREAM_CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

/// Cap on the [`loopback_listening`] probe.
const LOOPBACK_PROBE_TIMEOUT: Duration = Duration::from_secs(1);

/// Client-supplied forwarding headers [`forward_loopback`] drops before adding
/// its own. The app is told to trust `127.0.0.1`, so a client must not be able
/// to smuggle these through it.
const UNTRUSTED_FORWARDING: [&str; 3] = ["forwarded", "x-forwarded-port", "x-forwarded-prefix"];

/// The outcome of [`forward_loopback`].
pub enum Forwarded {
    /// The app answered (or the connection failed in a way that maps to 502).
    Response(Response<BoxBody>),
    /// Nothing is listening on the port: the app is down or rebuilding.
    Refused,
}

/// Forward `req` to an app on loopback `port` (see [`connect_loopback`]), keeping `Host`, adding
/// `X-Forwarded-*` and passing WebSocket upgrades through. A plain request's
/// hop-by-hop headers are dropped before the forwarding headers are added, so a
/// client's `Connection: x-forwarded-for` can't remove Yerd's own. A refused
/// connection yields [`Forwarded::Refused`]; any other connect failure or a
/// timeout yields a 502 response.
pub async fn forward_loopback(
    mut req: Request<Incoming>,
    port: u16,
    peer: IpAddr,
    https: bool,
    client_host: &str,
) -> Result<Forwarded, ProxyError> {
    strip_untrusted_forwarding(req.headers_mut());
    let is_upgrade = upgrade::is_upgrade(req.headers());
    if !is_upgrade {
        upgrade::strip_hop_by_hop_only(req.headers_mut());
    }
    add_forwarded_headers(req.headers_mut(), peer, https, client_host);
    let connect = connect_loopback(port);
    let tcp = match tokio::time::timeout(UPSTREAM_CONNECT_TIMEOUT, connect).await {
        Ok(Ok(t)) => t,
        Ok(Err(e)) if e.kind() == ErrorKind::ConnectionRefused => return Ok(Forwarded::Refused),
        Ok(Err(e)) => {
            tracing::debug!(
                target: "yerd_proxy::proxy",
                error = %e,
                port,
                "app connect failed"
            );
            return Ok(Forwarded::Response(bad_gateway_response()));
        }
        Err(_) => {
            tracing::debug!(
                target: "yerd_proxy::proxy",
                port,
                timeout_secs = UPSTREAM_CONNECT_TIMEOUT.as_secs(),
                "app connect timed out"
            );
            return Ok(Forwarded::Response(bad_gateway_response()));
        }
    };
    run(req, TokioIo::new(tcp), is_upgrade)
        .await
        .map(Forwarded::Response)
}

/// Whether something accepts TCP connections on loopback `port` (see
/// [`connect_loopback`]) within a short timeout.
pub async fn loopback_listening(port: u16) -> bool {
    let connect = connect_loopback(port);
    matches!(
        tokio::time::timeout(LOOPBACK_PROBE_TIMEOUT, connect).await,
        Ok(Ok(_))
    )
}

/// Connect to loopback `port` on `127.0.0.1`, then on `[::1]` when IPv4
/// refuses, matching the site-process readiness probe. If `[::1]` fails too,
/// the IPv4 refusal is returned so callers still see `ConnectionRefused`.
async fn connect_loopback(port: u16) -> std::io::Result<TcpStream> {
    match TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await {
        Err(e) if e.kind() == ErrorKind::ConnectionRefused => {
            TcpStream::connect((Ipv6Addr::LOCALHOST, port))
                .await
                .map_err(|_| e)
        }
        other => other,
    }
}

fn strip_untrusted_forwarding(headers: &mut HeaderMap) {
    for name in UNTRUSTED_FORWARDING {
        headers.remove(name);
    }
}

/// Forward `req` to `target`. `peer`/`https`/`client_host` seed the
/// `X-Forwarded-*` headers; `client_tls`/`tld` choose the upstream TLS policy.
pub async fn forward(
    mut req: Request<Incoming>,
    target: &UpstreamTarget,
    client_tls: &ProxyClientTls,
    tld: &str,
    peer: IpAddr,
    https: bool,
    client_host: &str,
) -> Result<Response<BoxBody>, ProxyError> {
    add_forwarded_headers(req.headers_mut(), peer, https, client_host);
    let is_upgrade = upgrade::is_upgrade(req.headers());

    let connect = TcpStream::connect((target.host(), target.port()));
    let tcp = match tokio::time::timeout(UPSTREAM_CONNECT_TIMEOUT, connect).await {
        Ok(Ok(t)) => t,
        Ok(Err(e)) => {
            tracing::debug!(
                target: "yerd_proxy::proxy",
                error = %e,
                upstream = %target,
                "upstream connect failed"
            );
            return Ok(bad_gateway_response());
        }
        Err(_) => {
            tracing::debug!(
                target: "yerd_proxy::proxy",
                upstream = %target,
                timeout_secs = UPSTREAM_CONNECT_TIMEOUT.as_secs(),
                "upstream connect timed out"
            );
            return Ok(bad_gateway_response());
        }
    };

    if target.secure() {
        let config = client_tls.config_for(target, tld);
        let connector = TlsConnector::from(config);
        let server_name =
            match rustls::pki_types::ServerName::try_from(target.server_name().to_owned()) {
                Ok(name) => name,
                Err(e) => {
                    tracing::debug!(
                        target: "yerd_proxy::proxy",
                        error = %e,
                        upstream = %target,
                        "invalid upstream server name"
                    );
                    return Ok(bad_gateway_response());
                }
            };
        let handshake = connector.connect(server_name, tcp);
        let tls = match tokio::time::timeout(UPSTREAM_CONNECT_TIMEOUT, handshake).await {
            Ok(Ok(t)) => t,
            Ok(Err(e)) => {
                tracing::debug!(
                    target: "yerd_proxy::proxy",
                    error = %e,
                    upstream = %target,
                    "upstream TLS handshake failed"
                );
                return Ok(bad_gateway_response());
            }
            Err(_) => {
                tracing::debug!(
                    target: "yerd_proxy::proxy",
                    upstream = %target,
                    timeout_secs = UPSTREAM_CONNECT_TIMEOUT.as_secs(),
                    "upstream TLS handshake timed out"
                );
                return Ok(bad_gateway_response());
            }
        };
        run(req, TokioIo::new(tls), is_upgrade).await
    } else {
        run(req, TokioIo::new(tcp), is_upgrade).await
    }
}

/// Drive the request over an already-connected `io` (TCP or TLS).
async fn run<IO>(
    req: Request<Incoming>,
    io: IO,
    is_upgrade: bool,
) -> Result<Response<BoxBody>, ProxyError>
where
    IO: hyper::rt::Read + hyper::rt::Write + Unpin + Send + 'static,
{
    if is_upgrade {
        upgrade::tunnel_over(req, io).await
    } else {
        forward_plain(req, io).await
    }
}

/// Non-upgrade path: stream the original request body upstream and the response
/// body back, stripping hop-by-hop headers on both sides.
async fn forward_plain<IO>(req: Request<Incoming>, io: IO) -> Result<Response<BoxBody>, ProxyError>
where
    IO: hyper::rt::Read + hyper::rt::Write + Unpin + Send + 'static,
{
    let (mut sender, conn) = match hyper::client::conn::http1::handshake(io).await {
        Ok(pair) => pair,
        Err(e) => {
            tracing::debug!(target: "yerd_proxy::proxy", error = %e, "upstream handshake failed");
            return Ok(bad_gateway_response());
        }
    };
    tokio::spawn(async move {
        if let Err(e) = conn.await {
            tracing::debug!(target: "yerd_proxy::proxy", error = %e, "upstream connection ended");
        }
    });

    let (mut parts, body) = req.into_parts();
    upgrade::strip_hop_by_hop_only(&mut parts.headers);
    let upstream_req = Request::from_parts(parts, body);

    let resp = match sender.send_request(upstream_req).await {
        Ok(r) => r,
        Err(e) => {
            tracing::debug!(target: "yerd_proxy::proxy", error = %e, "upstream request failed");
            return Ok(bad_gateway_response());
        }
    };
    let (mut rparts, rbody) = resp.into_parts();
    upgrade::strip_hop_by_hop_only(&mut rparts.headers);
    let boxed: BoxBody = rbody
        .map_err(|e| std::io::Error::other(e.to_string()))
        .boxed();
    Ok(Response::from_parts(rparts, boxed))
}

/// Set `X-Forwarded-*` / `X-Real-IP` on the outgoing request. The proxy is the
/// trust boundary for these `.test` requests, so `X-Forwarded-For` is
/// **overwritten** with the immediate peer rather than appended to a
/// client-supplied chain (which a client could otherwise spoof). The original
/// `Host` header is left untouched (upstreams like Reverb key on it).
fn add_forwarded_headers(headers: &mut HeaderMap, peer: IpAddr, https: bool, client_host: &str) {
    let proto = if https { "https" } else { "http" };
    if let Ok(v) = HeaderValue::from_str(proto) {
        headers.insert(HeaderName::from_static("x-forwarded-proto"), v);
    }
    if let Ok(v) = HeaderValue::from_str(client_host) {
        headers.insert(HeaderName::from_static("x-forwarded-host"), v);
    }
    let peer_str = peer.to_string();
    if let Ok(v) = HeaderValue::from_str(&peer_str) {
        headers.insert(HeaderName::from_static("x-real-ip"), v.clone());
        headers.insert(HeaderName::from_static("x-forwarded-for"), v);
    }
}

/// `502 Bad Gateway` for an unreachable/failed upstream.
fn bad_gateway_response() -> Response<BoxBody> {
    Response::builder()
        .status(StatusCode::BAD_GATEWAY)
        .header(SERVER, HeaderValue::from_static(yerd_core::PROXY_SERVER_ID))
        .header(CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(bytes_body(b"Proxy upstream unavailable.\n"))
        .unwrap_or_else(|_| {
            let mut resp = Response::new(empty_body());
            *resp.status_mut() = StatusCode::BAD_GATEWAY;
            resp
        })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use super::*;

    #[test]
    fn forwarded_for_overwrites_client_supplied_chain() {
        let mut headers = HeaderMap::new();
        // A client-supplied (spoofable) chain must be replaced, not appended to.
        headers.insert(
            HeaderName::from_static("x-forwarded-for"),
            HeaderValue::from_static("203.0.113.7, 10.0.0.1"),
        );
        add_forwarded_headers(
            &mut headers,
            "198.51.100.2".parse().unwrap(),
            true,
            "app.test",
        );
        assert_eq!(headers.get("x-forwarded-for").unwrap(), "198.51.100.2");
        assert_eq!(headers.get("x-forwarded-proto").unwrap(), "https");
        assert_eq!(headers.get("x-forwarded-host").unwrap(), "app.test");
        assert_eq!(headers.get("x-real-ip").unwrap(), "198.51.100.2");
    }

    #[test]
    fn forwarded_for_sets_peer_when_absent() {
        let mut headers = HeaderMap::new();
        add_forwarded_headers(
            &mut headers,
            "198.51.100.2".parse().unwrap(),
            false,
            "app.test",
        );
        assert_eq!(headers.get("x-forwarded-for").unwrap(), "198.51.100.2");
        assert_eq!(headers.get("x-forwarded-proto").unwrap(), "http");
    }

    #[test]
    fn untrusted_forwarding_headers_are_stripped() {
        let mut headers = HeaderMap::new();
        for (name, value) in [
            ("forwarded", "for=203.0.113.7;proto=https"),
            ("x-forwarded-port", "443"),
            ("x-forwarded-prefix", "/evil"),
            ("x-forwarded-for", "203.0.113.7"),
            ("accept", "text/html"),
        ] {
            headers.insert(
                HeaderName::from_static(name),
                HeaderValue::from_static(value),
            );
        }
        strip_untrusted_forwarding(&mut headers);
        assert!(headers.get("forwarded").is_none());
        assert!(headers.get("x-forwarded-port").is_none());
        assert!(headers.get("x-forwarded-prefix").is_none());
        assert_eq!(headers.get("x-forwarded-for").unwrap(), "203.0.113.7");
        assert_eq!(headers.get("accept").unwrap(), "text/html");
    }

    #[tokio::test]
    async fn loopback_listening_tracks_a_bound_listener() {
        let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(loopback_listening(port).await);
        drop(listener);
        assert!(!loopback_listening(port).await);
    }

    #[tokio::test]
    async fn loopback_connect_falls_back_to_ipv6() {
        let Ok(listener) = tokio::net::TcpListener::bind((Ipv6Addr::LOCALHOST, 0)).await else {
            return;
        };
        let port = listener.local_addr().unwrap().port();
        if std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_err() {
            return;
        }
        let stream = connect_loopback(port).await.unwrap();
        assert!(stream.peer_addr().unwrap().is_ipv6());
        assert!(loopback_listening(port).await);
        drop(listener);
        assert_eq!(
            connect_loopback(port).await.unwrap_err().kind(),
            ErrorKind::ConnectionRefused
        );
        assert!(!loopback_listening(port).await);
    }

    #[test]
    fn bad_gateway_is_502() {
        assert_eq!(bad_gateway_response().status(), StatusCode::BAD_GATEWAY);
    }
}
