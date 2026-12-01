//! Reverse-proxy integration test: whole-host proxy, path-into-site rule with
//! PHP fall-through, and 502 on a dead upstream. Drives `ProxyServer::serve`
//! against a fake HTTP upstream that echoes the request path and whether an
//! `X-Forwarded-For` header was present (proxied requests carry it; the plain
//! FrankenPHP fall-through does not).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::doc_markdown
)]

use std::net::SocketAddr;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use async_trait::async_trait;
use bytes::Bytes;
use http_body_util::{BodyExt, Empty};
use hyper::Request;
use hyper_util::rt::TokioIo;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

use yerd_core::{
    Domain, PhpVersion, ProxyRule, ProxySite, ResponseHeader, RouterConfig, Site, SiteRouter, Tld,
    UpstreamTarget,
};
use yerd_proxy::{Backend, BackendResolver, CertStore, ProxyClientTls, ProxyError, ProxyServer};

struct StaticResolver {
    backend: Backend,
}

#[async_trait]
impl BackendResolver for StaticResolver {
    async fn backend_for(&self, _site: &Site) -> Result<Backend, ProxyError> {
        Ok(self.backend.clone())
    }
}

struct StubCertStore;
impl CertStore for StubCertStore {
    fn certified_key(&self, _: &str) -> Option<Arc<rustls::sign::CertifiedKey>> {
        None
    }
}
impl std::fmt::Debug for StubCertStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("StubCertStore")
    }
}

struct NoLoginTokens;
impl yerd_proxy::LoginTokenConsumer for NoLoginTokens {
    fn consume(&self, _site: &str, _token: &str) -> Option<String> {
        None
    }
}

fn test_client_tls() -> Arc<ProxyClientTls> {
    let local = ProxyClientTls::no_verify_config().unwrap();
    let public = ProxyClientTls::no_verify_config().unwrap();
    Arc::new(ProxyClientTls::new(local, public))
}

/// Spawn a fake HTTP/1.1 upstream: for each connection, read the request head
/// and reply with a body echoing the request path and whether `x-forwarded-for`
/// was present. Runs until `shutdown` fires.
async fn spawn_upstream(shutdown: oneshot::Receiver<()>) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let mut shutdown = shutdown;
        loop {
            tokio::select! {
                _ = &mut shutdown => break,
                accepted = listener.accept() => {
                    let Ok((mut stream, _)) = accepted else { continue };
                    tokio::spawn(async move {
                        let mut buf = Vec::new();
                        let mut chunk = [0u8; 1024];
                        let head_end = loop {
                            let n = match stream.read(&mut chunk).await {
                                Ok(0) | Err(_) => return,
                                Ok(n) => n,
                            };
                            buf.extend_from_slice(&chunk[..n]);
                            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                                break pos + 4;
                            }
                        };
                        let text = String::from_utf8_lossy(&buf[..head_end]).to_ascii_lowercase();
                        let path = String::from_utf8_lossy(&buf[..head_end])
                            .lines()
                            .next()
                            .and_then(|line| line.split_whitespace().nth(1))
                            .unwrap_or("?")
                            .to_owned();
                        let xff = text.contains("x-forwarded-for:");
                        let conn_upgrade = text
                            .lines()
                            .filter(|l| l.starts_with("connection:"))
                            .any(|l| l.contains("upgrade"));
                        let want: usize = text
                            .lines()
                            .find_map(|l| l.strip_prefix("content-length:"))
                            .and_then(|v| v.trim().parse().ok())
                            .unwrap_or(0);
                        let mut body_bytes = buf.len().saturating_sub(head_end);
                        while body_bytes < want {
                            let n = match stream.read(&mut chunk).await {
                                Ok(0) | Err(_) => break,
                                Ok(n) => n,
                            };
                            body_bytes += n;
                        }
                        let body = format!(
                            "path={path};xff={};bodylen={body_bytes};connupg={}",
                            u8::from(xff),
                            u8::from(conn_upgrade)
                        );
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\nX-Powered-By: upstream\r\n\r\n{body}",
                            body.len()
                        );
                        let _ = stream.write_all(resp.as_bytes()).await;
                        let _ = stream.flush().await;
                    });
                }
            }
        }
    });
    addr
}

async fn client_get(addr: SocketAddr, host: &str, path: &str) -> (u16, String) {
    let stream = TcpStream::connect(addr).await.unwrap();
    let io = TokioIo::new(stream);
    let (mut sender, conn) = hyper::client::conn::http1::handshake::<_, Empty<Bytes>>(io)
        .await
        .unwrap();
    tokio::spawn(async move {
        let _ = conn.await;
    });
    let req = Request::builder()
        .method("GET")
        .uri(path)
        .header("Host", host)
        .body(Empty::<Bytes>::new())
        .unwrap();
    let resp = sender.send_request(req).await.unwrap();
    let status = resp.status().as_u16();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn whole_host_and_path_rules_and_bad_gateway() {
    yerd_proxy::tls::init_crypto_once();

    let (up_tx, up_rx) = oneshot::channel::<()>();
    let upstream = spawn_upstream(up_rx).await;
    let upstream_url = format!("http://127.0.0.1:{}", upstream.port());

    // A controlled failing upstream: accept each connection and immediately close
    // it, so a proxied request deterministically fails with 502 - no reliance on
    // an ephemeral port staying free (which would race the request's connect).
    let dead_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dead_port = dead_listener.local_addr().unwrap().port();
    let (dead_tx, mut dead_rx) = oneshot::channel::<()>();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = &mut dead_rx => break,
                accepted = dead_listener.accept() => {
                    if let Ok((stream, _)) = accepted {
                        drop(stream);
                    }
                }
            }
        }
    });

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let cfg = RouterConfig::with_tld(Tld::new("test").unwrap());
    let mut router = SiteRouter::new(cfg);
    let app = Site::linked("app", "/srv/www/app", PhpVersion::new(8, 3)).unwrap();
    router.insert(app).unwrap();
    router.set_proxy_rules(
        "app",
        vec![ProxyRule::new("/ws", UpstreamTarget::from_url_str(&upstream_url).unwrap()).unwrap()],
    );
    router
        .insert_proxy(
            ProxySite::new(
                "reverb",
                UpstreamTarget::from_url_str(&upstream_url).unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
    router
        .insert_proxy(
            ProxySite::new(
                "dead",
                UpstreamTarget::from_url_str(&format!("http://127.0.0.1:{dead_port}")).unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::FrankenPhp { addr: upstream },
    });

    let (tx_shutdown, rx_shutdown) = oneshot::channel::<()>();
    let proxy_task = tokio::spawn(async move {
        let _ = ProxyServer::serve::<_, StubCertStore, _, _>(
            proxy_listener,
            None,
            router,
            resolver,
            Arc::new(NoLoginTokens),
            None,
            Arc::new(AtomicBool::new(true)),
            test_client_tls(),
            false,
            async move {
                let _ = rx_shutdown.await;
            },
        )
        .await;
    });

    let (status, body) = client_get(proxy_addr, "reverb.test", "/foo").await;
    assert_eq!(status, 200);
    assert_eq!(body, "path=/foo;xff=1;bodylen=0;connupg=0");

    let (status, body) = client_get(proxy_addr, "app.test", "/ws/x").await;
    assert_eq!(status, 200);
    assert_eq!(body, "path=/ws/x;xff=1;bodylen=0;connupg=0");

    let (status, body) = client_get(proxy_addr, "app.test", "/plain").await;
    assert_eq!(status, 200);
    assert_eq!(body, "path=/plain;xff=0;bodylen=0;connupg=0");

    let (status, body) = client_post(proxy_addr, "reverb.test", "/submit", "hello-body").await;
    assert_eq!(status, 200);
    assert_eq!(body, "path=/submit;xff=1;bodylen=10;connupg=0");

    let (status, _) = client_get(proxy_addr, "dead.test", "/").await;
    assert_eq!(status, 502);

    let _ = tx_shutdown.send(());
    let _ = up_tx.send(());
    let _ = dead_tx.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// Proxy rules and routing rules are separate namespaces that may both carry
/// the same prefix. The proxy rule wins: it intercepts in `resolve_request` and
/// forwards to the upstream, so `serve_php_fpm` - where routing rules are
/// applied - is never reached. Lives here rather than beside the other
/// routing-rule tests because it needs a real HTTP upstream.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn proxy_rule_wins_over_route_rule_on_same_prefix() {
    yerd_proxy::tls::init_crypto_once();

    let (up_tx, up_rx) = oneshot::channel::<()>();
    let upstream = spawn_upstream(up_rx).await;
    let upstream_url = format!("http://127.0.0.1:{}", upstream.port());

    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* app */").unwrap();
    std::fs::create_dir(docroot.path().join("app")).unwrap();
    std::fs::write(docroot.path().join("app/index.php"), b"<?php /* nested */").unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let cfg = RouterConfig::with_tld(Tld::new("test").unwrap());
    let mut router = SiteRouter::new(cfg);
    router
        .insert(Site::linked("app", docroot.path(), PhpVersion::new(8, 3)).unwrap())
        .unwrap();
    router.set_proxy_rules(
        "app",
        vec![ProxyRule::new("/app", UpstreamTarget::from_url_str(&upstream_url).unwrap()).unwrap()],
    );
    router.set_route_rules(
        "app",
        vec![yerd_core::RouteRule::new("/app", "app/index.php").unwrap()],
    );
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp {
            addr: "127.0.0.1:1".parse().unwrap(),
        },
    });

    let (tx_shutdown, rx_shutdown) = oneshot::channel::<()>();
    let proxy_task = tokio::spawn(async move {
        let _ = ProxyServer::serve::<_, StubCertStore, _, _>(
            proxy_listener,
            None,
            router,
            resolver,
            Arc::new(NoLoginTokens),
            None,
            Arc::new(AtomicBool::new(true)),
            test_client_tls(),
            false,
            async move {
                let _ = rx_shutdown.await;
            },
        )
        .await;
    });

    let (status, body) = client_get(proxy_addr, "app.test", "/app/x").await;
    assert_eq!(status, 200);
    assert_eq!(
        body, "path=/app/x;xff=1;bodylen=0;connupg=0",
        "the proxy rule forwards upstream; the FastCGI backend is unreachable, \
so reaching the route rule would fail the request"
    );

    let _ = tx_shutdown.send(());
    let _ = up_tx.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// Site response headers never touch a path-into-site proxy rule's upstream
/// response, while the site's own responses outside the prefix carry them.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn proxy_rule_upstream_response_is_not_given_site_headers() {
    yerd_proxy::tls::init_crypto_once();

    let (up_tx, up_rx) = oneshot::channel::<()>();
    let upstream = spawn_upstream(up_rx).await;
    let upstream_url = format!("http://127.0.0.1:{}", upstream.port());

    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* app */").unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let cfg = RouterConfig::with_tld(Tld::new("test").unwrap());
    let mut router = SiteRouter::new(cfg);
    router
        .insert(Site::linked("app", docroot.path(), PhpVersion::new(8, 3)).unwrap())
        .unwrap();
    router.set_proxy_rules(
        "app",
        vec![ProxyRule::new("/ws", UpstreamTarget::from_url_str(&upstream_url).unwrap()).unwrap()],
    );
    router.set_response_headers(
        "app",
        vec![yerd_core::ResponseHeader::new("X-Site-Header", "on").unwrap()],
    );
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp {
            addr: "127.0.0.1:1".parse().unwrap(),
        },
    });

    let (tx_shutdown, rx_shutdown) = oneshot::channel::<()>();
    let proxy_task = tokio::spawn(async move {
        let _ = ProxyServer::serve::<_, StubCertStore, _, _>(
            proxy_listener,
            None,
            router,
            resolver,
            Arc::new(NoLoginTokens),
            None,
            Arc::new(AtomicBool::new(true)),
            test_client_tls(),
            false,
            async move {
                let _ = rx_shutdown.await;
            },
        )
        .await;
    });

    let (status, headers) = client_get_headers(proxy_addr, "app.test", "/ws/x").await;
    assert_eq!(status, 200);
    assert!(
        headers.get("x-site-header").is_none(),
        "the proxy-rule upstream response must be left untouched"
    );

    let (status, headers) = client_get_headers(proxy_addr, "app.test", "/").await;
    assert_eq!(status, 500);
    assert_eq!(
        headers.get("x-site-header").map(|v| v.to_str().unwrap()),
        Some("on")
    );

    let _ = tx_shutdown.send(());
    let _ = up_tx.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

fn header(name: &str, value: &str) -> ResponseHeader {
    ResponseHeader::new(name, value).unwrap()
}

fn assert_single(headers: &hyper::HeaderMap, name: &str, value: &str) {
    let values: Vec<&str> = headers
        .get_all(name)
        .iter()
        .map(|v| v.to_str().unwrap())
        .collect();
    assert_eq!(values, [value], "{name}");
}

async fn spawn_dead_upstream(shutdown: oneshot::Receiver<()>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let mut shutdown = shutdown;
        loop {
            tokio::select! {
                _ = &mut shutdown => break,
                accepted = listener.accept() => {
                    if let Ok((stream, _)) = accepted {
                        drop(stream);
                    }
                }
            }
        }
    });
    port
}

async fn spawn_upgrade_upstream(shutdown: oneshot::Receiver<()>) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let mut shutdown = shutdown;
        loop {
            tokio::select! {
                _ = &mut shutdown => break,
                accepted = listener.accept() => {
                    let Ok((mut stream, _)) = accepted else { continue };
                    tokio::spawn(async move {
                        let mut buf = Vec::new();
                        let mut chunk = [0u8; 1024];
                        loop {
                            let n = match stream.read(&mut chunk).await {
                                Ok(0) | Err(_) => return,
                                Ok(n) => n,
                            };
                            buf.extend_from_slice(&chunk[..n]);
                            if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                                break;
                            }
                        }
                        let resp = "HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nX-Powered-By: upstream\r\n\r\n";
                        let _ = stream.write_all(resp.as_bytes()).await;
                        let _ = stream.flush().await;
                        while let Ok(n) = stream.read(&mut chunk).await {
                            if n == 0 {
                                break;
                            }
                        }
                    });
                }
            }
        }
    });
    addr
}

fn spawn_proxy_server(
    listener: TcpListener,
    router: SiteRouter,
) -> (oneshot::Sender<()>, tokio::task::JoinHandle<()>) {
    let router = Arc::new(tokio::sync::RwLock::new(router));
    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp {
            addr: "127.0.0.1:1".parse().unwrap(),
        },
    });
    let (tx_shutdown, rx_shutdown) = oneshot::channel::<()>();
    let task = tokio::spawn(async move {
        let _ = ProxyServer::serve::<_, StubCertStore, _, _>(
            listener,
            None,
            router,
            resolver,
            Arc::new(NoLoginTokens),
            None,
            Arc::new(AtomicBool::new(true)),
            test_client_tls(),
            false,
            async move {
                let _ = rx_shutdown.await;
            },
        )
        .await;
    });
    (tx_shutdown, task)
}

/// Whole-host proxy headers replace the upstream's same-named header on every
/// domain the proxy answers (apex, exact alias, wildcard) and also reach Yerd's
/// own `502` for a dead upstream; a proxy with no headers is left untouched.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn whole_host_proxy_headers_replace_upstream_and_cover_502_and_aliases() {
    yerd_proxy::tls::init_crypto_once();

    let (up_tx, up_rx) = oneshot::channel::<()>();
    let upstream = spawn_upstream(up_rx).await;
    let upstream_url = format!("http://127.0.0.1:{}", upstream.port());
    let (dead_tx, dead_rx) = oneshot::channel::<()>();
    let dead_port = spawn_dead_upstream(dead_rx).await;

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let mut router = SiteRouter::new(RouterConfig::with_tld(Tld::new("test").unwrap()));
    let apex = Domain::apex("reverb");
    router
        .insert_proxy_with_domains(
            ProxySite::new(
                "reverb",
                UpstreamTarget::from_url_str(&upstream_url).unwrap(),
            )
            .unwrap(),
            vec![
                apex.clone(),
                Domain::parse_subpart("*.reverb").unwrap(),
                Domain::parse_subpart("alias").unwrap(),
            ],
            apex,
        )
        .unwrap();
    router.set_response_headers(
        "reverb",
        vec![
            header("X-Powered-By", "yerd"),
            header("Access-Control-Allow-Origin", "*"),
        ],
    );
    router
        .insert_proxy(
            ProxySite::new(
                "dead",
                UpstreamTarget::from_url_str(&format!("http://127.0.0.1:{dead_port}")).unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
    router.set_response_headers("dead", vec![header("X-Dead", "yes")]);
    router
        .insert_proxy(
            ProxySite::new(
                "plain",
                UpstreamTarget::from_url_str(&upstream_url).unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
    let (tx_shutdown, proxy_task) = spawn_proxy_server(proxy_listener, router);

    for host in ["reverb.test", "alias.test", "ws.reverb.test"] {
        let (status, headers) = client_get_headers(proxy_addr, host, "/x").await;
        assert_eq!(status, 200, "{host}");
        assert_single(&headers, "x-powered-by", "yerd");
        assert_single(&headers, "access-control-allow-origin", "*");
    }

    let (status, headers) = client_get_headers(proxy_addr, "dead.test", "/").await;
    assert_eq!(status, 502);
    assert_single(&headers, "x-dead", "yes");

    let (status, headers) = client_get_headers(proxy_addr, "plain.test", "/").await;
    assert_eq!(status, 200);
    assert_single(&headers, "x-powered-by", "upstream");
    assert!(headers.get("access-control-allow-origin").is_none());

    let _ = tx_shutdown.send(());
    let _ = up_tx.send(());
    let _ = dead_tx.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// A whole-host proxy's `101 Switching Protocols` carries its configured
/// headers while the upgrade handshake headers stay intact.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn whole_host_proxy_upgrade_101_carries_headers() {
    yerd_proxy::tls::init_crypto_once();

    let (up_tx, up_rx) = oneshot::channel::<()>();
    let upstream = spawn_upgrade_upstream(up_rx).await;

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let mut router = SiteRouter::new(RouterConfig::with_tld(Tld::new("test").unwrap()));
    router
        .insert_proxy(
            ProxySite::new(
                "reverb",
                UpstreamTarget::from_url_str(&format!("http://127.0.0.1:{}", upstream.port()))
                    .unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
    router.set_response_headers("reverb", vec![header("X-Powered-By", "yerd")]);
    let (tx_shutdown, proxy_task) = spawn_proxy_server(proxy_listener, router);

    let stream = TcpStream::connect(proxy_addr).await.unwrap();
    let io = TokioIo::new(stream);
    let (mut sender, conn) = hyper::client::conn::http1::handshake::<_, Empty<Bytes>>(io)
        .await
        .unwrap();
    tokio::spawn(async move {
        let _ = conn.with_upgrades().await;
    });
    let req = Request::builder()
        .method("GET")
        .uri("/app")
        .header("Host", "reverb.test")
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket")
        .body(Empty::<Bytes>::new())
        .unwrap();
    let resp = sender.send_request(req).await.unwrap();
    assert_eq!(resp.status().as_u16(), 101);
    assert_single(resp.headers(), "x-powered-by", "yerd");
    assert_single(resp.headers(), "upgrade", "websocket");

    let _ = tx_shutdown.send(());
    let _ = up_tx.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

async fn client_get_headers(addr: SocketAddr, host: &str, path: &str) -> (u16, hyper::HeaderMap) {
    let stream = TcpStream::connect(addr).await.unwrap();
    let io = TokioIo::new(stream);
    let (mut sender, conn) = hyper::client::conn::http1::handshake::<_, Empty<Bytes>>(io)
        .await
        .unwrap();
    tokio::spawn(async move {
        let _ = conn.await;
    });
    let req = Request::builder()
        .method("GET")
        .uri(path)
        .header("Host", host)
        .body(Empty::<Bytes>::new())
        .unwrap();
    let resp = sender.send_request(req).await.unwrap();
    let status = resp.status().as_u16();
    let headers = resp.headers().clone();
    let _ = resp.into_body().collect().await;
    (status, headers)
}

async fn client_post(addr: SocketAddr, host: &str, path: &str, body: &str) -> (u16, String) {
    use http_body_util::Full;
    let stream = TcpStream::connect(addr).await.unwrap();
    let io = TokioIo::new(stream);
    let (mut sender, conn) = hyper::client::conn::http1::handshake::<_, Full<Bytes>>(io)
        .await
        .unwrap();
    tokio::spawn(async move {
        let _ = conn.await;
    });
    let req = Request::builder()
        .method("POST")
        .uri(path)
        .header("Host", host)
        .header("Content-Length", body.len())
        .body(Full::new(Bytes::from(body.to_owned())))
        .unwrap();
    let resp = sender.send_request(req).await.unwrap();
    let status = resp.status().as_u16();
    let out = resp.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&out).into_owned())
}

/// Counts drops, standing in for the daemon's lease guard.
struct DropCounter(Arc<std::sync::atomic::AtomicUsize>);

impl Drop for DropCounter {
    fn drop(&mut self) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Hands every admitted request a fresh lease whose drop is counted.
struct LeasingResolver {
    drops: Arc<std::sync::atomic::AtomicUsize>,
}

#[async_trait]
impl BackendResolver for LeasingResolver {
    async fn backend_for(&self, _site: &Site) -> Result<Backend, ProxyError> {
        Ok(Backend::PhpFpmTcp {
            addr: "127.0.0.1:1".parse().unwrap(),
        })
    }

    async fn admit(
        &self,
        _site: &Site,
        _request: yerd_proxy::AdmitRequest,
    ) -> yerd_proxy::Admission {
        yerd_proxy::Admission::Ready(Some(yerd_proxy::ActivityLease::new(DropCounter(
            self.drops.clone(),
        ))))
    }
}

/// An upgraded (WebSocket) connection through a site's proxy rule keeps its
/// activity lease alive for as long as the connection is open, and releases it
/// once the connection closes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn upgraded_connection_holds_lease_until_closed() {
    yerd_proxy::tls::init_crypto_once();
    let (up_tx, up_rx) = oneshot::channel::<()>();
    let upstream = spawn_upgrade_upstream(up_rx).await;
    let docroot = tempfile::tempdir().unwrap();

    let mut router = SiteRouter::new(RouterConfig::with_tld(Tld::new("test").unwrap()));
    router
        .insert(Site::linked("app", docroot.path(), PhpVersion::new(8, 3)).unwrap())
        .unwrap();
    router.set_proxy_rules(
        "app",
        vec![ProxyRule::new(
            "/ws",
            UpstreamTarget::from_url_str(&format!("http://127.0.0.1:{}", upstream.port())).unwrap(),
        )
        .unwrap()],
    );
    let router = Arc::new(tokio::sync::RwLock::new(router));
    let drops = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let resolver = Arc::new(LeasingResolver {
        drops: drops.clone(),
    });
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (tx_shutdown, rx_shutdown) = oneshot::channel::<()>();
    let proxy_task = tokio::spawn(async move {
        let _ = ProxyServer::serve::<_, StubCertStore, _, _>(
            proxy_listener,
            None,
            router,
            resolver,
            Arc::new(NoLoginTokens),
            None,
            Arc::new(AtomicBool::new(true)),
            test_client_tls(),
            false,
            async move {
                let _ = rx_shutdown.await;
            },
        )
        .await;
    });

    let stream = TcpStream::connect(proxy_addr).await.unwrap();
    let (mut sender, conn) =
        hyper::client::conn::http1::handshake::<_, Empty<Bytes>>(TokioIo::new(stream))
            .await
            .unwrap();
    tokio::spawn(async move {
        let _ = conn.with_upgrades().await;
    });
    let req = Request::builder()
        .method("GET")
        .uri("/ws/app")
        .header("Host", "app.test")
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket")
        .body(Empty::<Bytes>::new())
        .unwrap();
    let resp = sender.send_request(req).await.unwrap();
    assert_eq!(resp.status().as_u16(), 101);
    let upgraded = hyper::upgrade::on(resp).await.unwrap();

    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(
        drops.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "the lease must stay alive while the upgraded connection is open"
    );

    drop(upgraded);
    drop(sender);
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        while drops.load(std::sync::atomic::Ordering::SeqCst) == 0 {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the lease is released once the upgraded connection closes");
    assert_eq!(drops.load(std::sync::atomic::Ordering::SeqCst), 1);

    let _ = tx_shutdown.send(());
    let _ = up_tx.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}
