//! HTTP-only integration test: drive `ProxyServer::serve` against a fake
//! FastCGI listener and a hyper client. Asserts the routing + CGI param
//! flow end-to-end.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::doc_markdown
)]

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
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

use yerd_core::{PhpVersion, RouterConfig, Site, SiteRouter, Tld};
use yerd_proxy::{
    Backend, BackendResolver, ProxyClientTls, ProxyError, ProxySample, ProxyServer, RequestTap,
    TapMessage,
};

/// A client-TLS bundle for tests: both configs accept any certificate (tests
/// only reach loopback upstreams).
fn test_client_tls() -> Arc<ProxyClientTls> {
    let local = ProxyClientTls::no_verify_config().unwrap();
    let public = ProxyClientTls::no_verify_config().unwrap();
    Arc::new(ProxyClientTls::new(local, public))
}

// ─── Test resolver ──────────────────────────────────────────────────

struct StaticResolver {
    backend: Backend,
}

#[async_trait]
impl BackendResolver for StaticResolver {
    async fn backend_for(&self, _site: &Site) -> Result<Backend, ProxyError> {
        Ok(self.backend.clone())
    }

    /// These tests predate the `WordPress`-only `resolve_script` gate and
    /// exercise plenty of scenarios that rely on direct script execution
    /// being on (e.g. `subdirectory_index_php_wins_over_root_index_php`), so
    /// this stub opts every site into it. The gate itself is proven by
    /// `direct_script_execution_gated_to_wordpress_sites` below.
    async fn allows_direct_script_execution(&self, _site: &Site) -> bool {
        true
    }
}

/// Resolver stub for `direct_script_execution_gated_to_wordpress_sites`:
/// resolves a backend like [`StaticResolver`] but leaves
/// `allows_direct_script_execution` at the trait's safe `false` default, to
/// prove a non-`WordPress` site never gets direct script execution.
struct NonWordPressResolver {
    backend: Backend,
}

#[async_trait]
impl BackendResolver for NonWordPressResolver {
    async fn backend_for(&self, _site: &Site) -> Result<Backend, ProxyError> {
        Ok(self.backend.clone())
    }
}

// ─── Cert store stub (unused on HTTP path) ──────────────────────────

#[derive(Debug)]
struct StubCertStore;
impl yerd_proxy::CertStore for StubCertStore {
    fn certified_key(&self, _: &str) -> Option<Arc<rustls::sign::CertifiedKey>> {
        None
    }
}

// ─── Login-token stub (one-click WP Admin login isn't exercised here) ──

struct NoLoginTokens;
impl yerd_proxy::LoginTokenConsumer for NoLoginTokens {
    fn consume(&self, _site: &str, _token: &str) -> Option<String> {
        None
    }
}

/// Valid for exactly one (site, token) pair, and only once - mirrors the
/// real `LoginTokenRegistry`'s single-use semantics closely enough to test
/// `dispatch`'s interception branch without pulling in the daemon crate.
struct OneShotLoginToken {
    site: &'static str,
    token: &'static str,
    target_user: &'static str,
    consumed: std::sync::atomic::AtomicBool,
}
impl yerd_proxy::LoginTokenConsumer for OneShotLoginToken {
    fn consume(&self, site: &str, token: &str) -> Option<String> {
        if self
            .consumed
            .swap(true, std::sync::atomic::Ordering::SeqCst)
        {
            return None;
        }
        (site == self.site && token == self.token).then(|| self.target_user.to_owned())
    }
}

// ─── Fake FastCGI listener ──────────────────────────────────────────

/// Accept exactly one connection; parse records; respond with the
/// canned stdout payload.
async fn run_fake_fcgi(
    listener: TcpListener,
    stdout_payload: Vec<u8>,
    captured_params: Arc<tokio::sync::Mutex<HashMap<String, String>>>,
) {
    let (mut conn, _) = listener.accept().await.unwrap();
    let mut params_buf: Vec<u8> = Vec::new();
    loop {
        let mut header = [0u8; 8];
        if conn.read_exact(&mut header).await.is_err() {
            break;
        }
        let record_type = header[1];
        let content_len = u16::from_be_bytes([header[4], header[5]]) as usize;
        let padding = header[6] as usize;
        let mut content = vec![0u8; content_len];
        if content_len > 0 {
            conn.read_exact(&mut content).await.unwrap();
        }
        if padding > 0 {
            let mut pad = vec![0u8; padding];
            conn.read_exact(&mut pad).await.unwrap();
        }
        // record types: 4 = PARAMS, 5 = STDIN
        if record_type == 4 {
            if content.is_empty() {
            } else {
                params_buf.extend_from_slice(&content);
            }
        } else if record_type == 5 && content.is_empty() {
            break;
        }
    }

    let parsed = decode_params(&params_buf);
    {
        let mut guard = captured_params.lock().await;
        *guard = parsed;
    }

    write_record(&mut conn, 6 /* STDOUT */, &stdout_payload).await;
    write_record(&mut conn, 6 /* STDOUT */, &[]).await;
    write_record(
        &mut conn,
        3, /* END_REQUEST */
        &[0, 0, 0, 0, 0, 0, 0, 0],
    )
    .await;
    let _ = conn.shutdown().await;
}

async fn write_record(conn: &mut TcpStream, record_type: u8, content: &[u8]) {
    let len = u16::try_from(content.len()).unwrap();
    let header: [u8; 8] = [
        1, // version
        record_type,
        0,
        1, // request_id = 1
        (len >> 8) as u8,
        (len & 0xFF) as u8,
        0,
        0, // padding + reserved
    ];
    conn.write_all(&header).await.unwrap();
    if !content.is_empty() {
        conn.write_all(content).await.unwrap();
    }
}

fn decode_params(buf: &[u8]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut idx = 0;
    while idx < buf.len() {
        let (name_len, used) = read_len(&buf[idx..]);
        idx += used;
        let (value_len, used) = read_len(&buf[idx..]);
        idx += used;
        let name = String::from_utf8_lossy(&buf[idx..idx + name_len]).to_string();
        idx += name_len;
        let value = String::from_utf8_lossy(&buf[idx..idx + value_len]).to_string();
        idx += value_len;
        out.insert(name, value);
    }
    out
}

fn read_len(buf: &[u8]) -> (usize, usize) {
    if buf[0] & 0x80 == 0 {
        (buf[0] as usize, 1)
    } else {
        let v = u32::from_be_bytes([buf[0] & 0x7F, buf[1], buf[2], buf[3]]);
        (v as usize, 4)
    }
}

// ─── Test ───────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn proxy_forwards_to_fcgi_backend() {
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let captured_for_fake = captured.clone();
    let stdout_payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nhello".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        stdout_payload,
        captured_for_fake,
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", PathBuf::from("/srv/www/app"), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp { addr: fcgi_addr },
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

    let response_body = client_get(proxy_addr, "app.test", "/foo?bar=1").await;
    assert_eq!(response_body, b"hello");

    let params = captured.lock().await.clone();
    assert_eq!(
        params.get("REQUEST_METHOD").map(String::as_str),
        Some("GET")
    );
    assert_eq!(
        params.get("REQUEST_URI").map(String::as_str),
        Some("/foo?bar=1")
    );
    assert_eq!(
        params.get("SCRIPT_NAME").map(String::as_str),
        Some("/index.php")
    );
    assert!(params
        .get("SCRIPT_FILENAME")
        .unwrap()
        .ends_with("/index.php"));
    assert_eq!(params.get("PATH_INFO").map(String::as_str), Some("/foo"));
    assert_eq!(
        params.get("QUERY_STRING").map(String::as_str),
        Some("bar=1")
    );
    assert_eq!(
        params.get("SERVER_NAME").map(String::as_str),
        Some("app.test")
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// A valid one-click WordPress login token on `/wp-admin/`: the forwarded
/// request must carry `PHP_VALUE: auto_prepend_file=...`, and the token must
/// be gone from `QUERY_STRING`/`REQUEST_URI` - never reaching PHP or logging.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn valid_login_token_adds_auto_prepend_and_strips_token_from_query() {
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let captured_for_fake = captured.clone();
    let stdout_payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nadmin".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        stdout_payload,
        captured_for_fake,
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked(
        "blog",
        PathBuf::from("/srv/www/blog"),
        PhpVersion::new(8, 3),
    )
    .unwrap();
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp { addr: fcgi_addr },
    });
    let login_tokens = Arc::new(OneShotLoginToken {
        site: "blog",
        token: "sekrit",
        target_user: "editor",
        consumed: std::sync::atomic::AtomicBool::new(false),
    });
    let prepend_path = PathBuf::from("/opt/yerd/wordpress-autologin-prepend.php");

    let (tx_shutdown, rx_shutdown) = oneshot::channel::<()>();
    let proxy_task = tokio::spawn(async move {
        let _ = ProxyServer::serve::<_, StubCertStore, _, _>(
            proxy_listener,
            None,
            router,
            resolver,
            login_tokens,
            Some(prepend_path),
            Arc::new(AtomicBool::new(true)),
            test_client_tls(),
            false,
            async move {
                let _ = rx_shutdown.await;
            },
        )
        .await;
    });

    let response_body = client_get(
        proxy_addr,
        "blog.test",
        "/wp-admin/?yerd_login_token=sekrit",
    )
    .await;
    assert_eq!(response_body, b"admin");

    let params = captured.lock().await.clone();
    assert_eq!(
        params.get("PHP_VALUE").map(String::as_str),
        Some("auto_prepend_file=/opt/yerd/wordpress-autologin-prepend.php")
    );
    assert_eq!(
        params.get("YERD_LOGIN_USER").map(String::as_str),
        Some("editor")
    );
    // The token must never reach PHP: stripped from both REQUEST_URI and
    // QUERY_STRING, and no dangling `?` or `&` left behind.
    assert_eq!(
        params.get("REQUEST_URI").map(String::as_str),
        Some("/wp-admin/")
    );
    assert_eq!(params.get("QUERY_STRING").map(String::as_str), Some(""));

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// Ordering invariant: for a secure site presenting a login token over
/// plain HTTP, the HTTP->HTTPS redirect must happen *before* the token is
/// ever looked at, so a secure site's token is never burned by the 301
/// itself (see `dispatch`'s comment on `consume_login_token_if_present`'s
/// call site). Every other login-token test uses a non-secure site, so this
/// ordering was previously unverified.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn secure_site_redirect_does_not_consume_login_token() {
    let proxy_http_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_http_addr = proxy_http_listener.local_addr().unwrap();
    let https_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let mut site = Site::linked(
        "blog",
        PathBuf::from("/srv/www/blog"),
        PhpVersion::new(8, 3),
    )
    .unwrap();
    site.set_secure(true);
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp {
            addr: "127.0.0.1:1".parse().unwrap(),
        },
    });
    let login_tokens = Arc::new(OneShotLoginToken {
        site: "blog",
        token: "sekrit",
        target_user: "editor",
        consumed: std::sync::atomic::AtomicBool::new(false),
    });
    let login_tokens_for_assert = login_tokens.clone();

    let https = yerd_proxy::HttpsBinding {
        listener: https_listener,
        public_port: Arc::new(std::sync::atomic::AtomicU16::new(8443)),
        cert_store: Arc::new(StubCertStore),
    };

    let (tx_shutdown, rx_shutdown) = oneshot::channel::<()>();
    let proxy_task = tokio::spawn(async move {
        let _ = ProxyServer::serve(
            proxy_http_listener,
            Some(https),
            router,
            resolver,
            login_tokens,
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

    let (status, location) = client_get_status_and_location(
        proxy_http_addr,
        "blog.test",
        "/wp-admin/?yerd_login_token=sekrit",
    )
    .await;
    assert_eq!(status, 301);
    assert_eq!(
        location.as_deref(),
        Some("https://blog.test:8443/wp-admin/?yerd_login_token=sekrit"),
        "the token must still be in the redirect Location, untouched"
    );
    assert!(
        !login_tokens_for_assert
            .consumed
            .load(std::sync::atomic::Ordering::SeqCst),
        "the 301 redirect must never consume the token"
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn unknown_host_returns_404() {
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let router = Arc::new(tokio::sync::RwLock::new(SiteRouter::new(cfg)));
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

    let status = client_get_status(proxy_addr, "missing.test", "/").await;
    assert_eq!(status, 404);

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn missing_host_header_returns_400() {
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let router = Arc::new(tokio::sync::RwLock::new(SiteRouter::new(cfg)));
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

    let mut s = TcpStream::connect(proxy_addr).await.unwrap();
    s.write_all(b"GET / HTTP/1.1\r\n\r\n").await.unwrap();
    let mut buf = Vec::new();
    let _ = tokio::time::timeout(std::time::Duration::from_secs(2), s.read_to_end(&mut buf)).await;
    let resp = String::from_utf8_lossy(&buf);
    assert!(resp.contains("400"), "expected 400, got: {resp}");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn static_file_is_served_without_touching_fcgi() {
    let docroot = tempfile::tempdir().unwrap();
    let favicon = b"\x00\x00\x01\x00 fake-ico-bytes";
    std::fs::write(docroot.path().join("favicon.ico"), favicon).unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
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

    let (status, content_type, body) =
        client_get_response(proxy_addr, "app.test", "/favicon.ico").await;
    assert_eq!(status, 200);
    assert_eq!(content_type.as_deref(), Some("image/x-icon"));
    assert_eq!(body, favicon);

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// The configured FastCGI backend (`127.0.0.1:1`) is deliberately
/// unreachable: if the request ever fell through to `fcgi::forward` it
/// would hard-fail, so a 200 here proves the directory index short-circuited
/// the front-controller path.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn directory_index_html_served_when_no_index_php() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.html"), b"<h1>static site</h1>").unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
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

    let (status, content_type, body) = client_get_response(proxy_addr, "app.test", "/").await;
    assert_eq!(status, 200);
    assert_eq!(content_type.as_deref(), Some("text/html; charset=utf-8"));
    assert_eq!(body, b"<h1>static site</h1>");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn directory_index_htm_served_as_fallback() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::create_dir(docroot.path().join("blog")).unwrap();
    std::fs::write(docroot.path().join("blog/index.htm"), b"blog home").unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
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

    let (status, content_type, body) = client_get_response(proxy_addr, "app.test", "/blog/").await;
    assert_eq!(status, 200);
    assert_eq!(content_type.as_deref(), Some("text/html; charset=utf-8"));
    assert_eq!(body, b"blog home");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// The response body alone can't distinguish "correctly deferred to the
/// front controller" from "the fix is entirely absent" - both forward to
/// FastCGI and get the same canned reply. The assertion on `SCRIPT_NAME`
/// below is what proves the request actually reached `index.php`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn index_php_present_wins_over_index_html() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php ?>").unwrap();
    std::fs::write(docroot.path().join("index.html"), b"should not be served").unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let captured_for_fake = captured.clone();
    let stdout_payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom fpm".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        stdout_payload,
        captured_for_fake,
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp { addr: fcgi_addr },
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

    let body = client_get(proxy_addr, "app.test", "/").await;
    assert_eq!(body, b"from fpm");

    let params = captured.lock().await.clone();
    assert_eq!(
        params.get("SCRIPT_NAME").map(String::as_str),
        Some("/index.php")
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// The exact WordPress `/wp-admin/` bug report: a real subdirectory script
/// (`wp-admin/index.php`) must execute directly, not the site root's own
/// `index.php` - a request for a specific admin/login/cron entry point must
/// never silently render the front page instead.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn subdirectory_index_php_wins_over_root_index_php() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* front page */").unwrap();
    std::fs::create_dir(docroot.path().join("wp-admin")).unwrap();
    std::fs::write(
        docroot.path().join("wp-admin/index.php"),
        b"<?php /* wp-admin */",
    )
    .unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let captured_for_fake = captured.clone();
    let stdout_payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom fpm".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        stdout_payload,
        captured_for_fake,
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("blog", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp { addr: fcgi_addr },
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

    let body = client_get(proxy_addr, "blog.test", "/wp-admin/").await;
    assert_eq!(body, b"from fpm");

    let params = captured.lock().await.clone();
    assert_eq!(
        params.get("SCRIPT_NAME").map(String::as_str),
        Some("/wp-admin/index.php")
    );
    assert_eq!(
        params.get("SCRIPT_FILENAME").map(String::as_str),
        Some(docroot.path().join("wp-admin/index.php").to_str().unwrap())
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// Issue #198: in direct mode a request for a real directory *without* a
/// trailing slash must earn a `301` to the slashed form, the way Apache's
/// `DirectorySlash` and nginx's `try_files $uri $uri/` answer it. Without the
/// redirect the root `index.php` runs instead, and a legacy app whose front
/// page redirects into a subdirectory loops until the browser gives up
/// (`ERR_TOO_MANY_REDIRECTS`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn directory_request_without_trailing_slash_redirects() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* root */").unwrap();
    std::fs::create_dir(docroot.path().join("sub")).unwrap();
    std::fs::write(docroot.path().join("sub/index.php"), b"<?php /* sub */").unwrap();
    std::fs::create_dir(docroot.path().join("static-only")).unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let captured_for_fake = captured.clone();
    let stdout_payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom fpm".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        stdout_payload,
        captured_for_fake,
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked(
        "legacy",
        docroot.path().to_path_buf(),
        PhpVersion::new(8, 3),
    )
    .unwrap();
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp { addr: fcgi_addr },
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

    let (status, headers) = client_get_headers(proxy_addr, "legacy.test", "/sub").await;
    assert_eq!(status, 301);
    assert_eq!(
        headers
            .get(hyper::header::LOCATION)
            .and_then(|v| v.to_str().ok()),
        Some("/sub/")
    );
    assert_eq!(
        headers
            .get(hyper::header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store"),
        "a cached 301 would outlive the directory and the site's routing mode"
    );
    assert_eq!(
        client_get_status_and_location(proxy_addr, "legacy.test", "/sub?x=1").await,
        (301, Some("/sub/?x=1".to_owned())),
        "the query string must survive the redirect"
    );
    assert_eq!(
        client_get_status_and_location(proxy_addr, "legacy.test", "/static-only").await,
        (301, Some("/static-only/".to_owned())),
        "the 301 depends on the directory existing, not on it holding an index.php"
    );

    let body = client_get(proxy_addr, "legacy.test", "/sub/").await;
    assert_eq!(body, b"from fpm");
    let params = captured.lock().await.clone();
    assert_eq!(
        params.get("SCRIPT_NAME").map(String::as_str),
        Some("/sub/index.php"),
        "the redirect target must itself resolve, or the loop just moves"
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// The trailing-slash redirect is direct-mode only. A front-controller site
/// (Laravel, Symfony, ...) owns `/sub` as a framework route, so redirecting it
/// would break the app - `/sub` must keep reaching the root `index.php`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn front_controller_mode_does_not_redirect_directories() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* root */").unwrap();
    std::fs::create_dir(docroot.path().join("sub")).unwrap();
    std::fs::write(docroot.path().join("sub/index.php"), b"<?php /* sub */").unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let captured_for_fake = captured.clone();
    let stdout_payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom fpm".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        stdout_payload,
        captured_for_fake,
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(NonWordPressResolver {
        backend: Backend::PhpFpmTcp { addr: fcgi_addr },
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

    let (status, _, body) = client_get_response(proxy_addr, "app.test", "/sub").await;
    assert_eq!(status, 200, "a framework route must not be redirected");
    assert_eq!(body, b"from fpm");

    let params = captured.lock().await.clone();
    assert_eq!(
        params.get("SCRIPT_NAME").map(String::as_str),
        Some("/index.php")
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// The trailing-slash redirect is GET/HEAD-only: a `301` would make the
/// client drop the body and retry as GET, so a POST to a directory path must
/// instead keep reaching the root front controller exactly as it did before
/// the redirect existed. `sub/index.php` is real here, proving it is the
/// method gate deciding, not a missing directory.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn post_to_directory_is_not_redirected() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* root */").unwrap();
    std::fs::create_dir(docroot.path().join("sub")).unwrap();
    std::fs::write(docroot.path().join("sub/index.php"), b"<?php /* sub */").unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let captured_for_fake = captured.clone();
    let stdout_payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom fpm".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        stdout_payload,
        captured_for_fake,
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked(
        "legacy",
        docroot.path().to_path_buf(),
        PhpVersion::new(8, 3),
    )
    .unwrap();
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp { addr: fcgi_addr },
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

    let (status, body) = client_post(proxy_addr, "legacy.test", "/sub").await;
    assert_eq!(status, 200, "a POST must never be answered with the 301");
    assert_eq!(body, b"from fpm");

    let params = captured.lock().await.clone();
    assert_eq!(
        params.get("REQUEST_METHOD").map(String::as_str),
        Some("POST")
    );
    assert_eq!(
        params.get("SCRIPT_NAME").map(String::as_str),
        Some("/index.php"),
        "the directory outcome must degrade to the root front controller for POST"
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// A one-click login token on the slashless `/wp-admin` form must survive the
/// trailing-slash `301` unconsumed and untouched in `Location`, then actually
/// work on the slashed follow-up request. Companion to
/// `secure_site_redirect_does_not_consume_login_token`, which pins the same
/// no-redirect-burns-the-token invariant for the HTTP->HTTPS `301`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn directory_redirect_preserves_login_token_unconsumed() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* root */").unwrap();
    std::fs::create_dir(docroot.path().join("wp-admin")).unwrap();
    std::fs::write(docroot.path().join("wp-admin/index.php"), b"<?php").unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let captured_for_fake = captured.clone();
    let stdout_payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nadmin".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        stdout_payload,
        captured_for_fake,
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("blog", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp { addr: fcgi_addr },
    });
    let login_tokens = Arc::new(OneShotLoginToken {
        site: "blog",
        token: "sekrit",
        target_user: "editor",
        consumed: std::sync::atomic::AtomicBool::new(false),
    });
    let login_tokens_for_assert = login_tokens.clone();
    let prepend_path = PathBuf::from("/opt/yerd/wordpress-autologin-prepend.php");

    let (tx_shutdown, rx_shutdown) = oneshot::channel::<()>();
    let proxy_task = tokio::spawn(async move {
        let _ = ProxyServer::serve::<_, StubCertStore, _, _>(
            proxy_listener,
            None,
            router,
            resolver,
            login_tokens,
            Some(prepend_path),
            Arc::new(AtomicBool::new(true)),
            test_client_tls(),
            false,
            async move {
                let _ = rx_shutdown.await;
            },
        )
        .await;
    });

    let (status, location) = client_get_status_and_location(
        proxy_addr,
        "blog.test",
        "/wp-admin?yerd_login_token=sekrit",
    )
    .await;
    assert_eq!(status, 301);
    assert_eq!(
        location.as_deref(),
        Some("/wp-admin/?yerd_login_token=sekrit"),
        "the token must still be in the redirect Location, untouched"
    );
    assert!(
        !login_tokens_for_assert
            .consumed
            .load(std::sync::atomic::Ordering::SeqCst),
        "the trailing-slash 301 must never consume the token"
    );

    let body = client_get(
        proxy_addr,
        "blog.test",
        "/wp-admin/?yerd_login_token=sekrit",
    )
    .await;
    assert_eq!(body, b"admin");
    assert!(
        login_tokens_for_assert
            .consumed
            .load(std::sync::atomic::Ordering::SeqCst),
        "the followed redirect is where the token gets spent"
    );

    let params = captured.lock().await.clone();
    assert_eq!(
        params.get("PHP_VALUE").map(String::as_str),
        Some("auto_prepend_file=/opt/yerd/wordpress-autologin-prepend.php"),
        "autologin must actually engage on the slashed request"
    );
    assert_eq!(
        params.get("REQUEST_URI").map(String::as_str),
        Some("/wp-admin/"),
        "the consumed token must be stripped before reaching PHP"
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// A non-`WordPress` site must never get `resolve_script`'s direct-real-
/// file-execution treatment: a stray real script under the document root
/// (a debug `phpinfo.php`, an old admin tool) stays unreachable directly and
/// every request still funnels through the site root's `index.php`, exactly
/// as it did before the `WordPress` front-controller policy existed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn direct_script_execution_gated_to_wordpress_sites() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* front page */").unwrap();
    std::fs::write(docroot.path().join("phpinfo.php"), b"<?php phpinfo();").unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let captured_for_fake = captured.clone();
    let stdout_payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom fpm".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        stdout_payload,
        captured_for_fake,
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("shop", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(NonWordPressResolver {
        backend: Backend::PhpFpmTcp { addr: fcgi_addr },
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

    let body = client_get(proxy_addr, "shop.test", "/phpinfo.php").await;
    assert_eq!(body, b"from fpm");

    let params = captured.lock().await.clone();
    assert_eq!(
        params.get("SCRIPT_NAME").map(String::as_str),
        Some("/index.php")
    );
    assert_eq!(
        params.get("SCRIPT_FILENAME").map(String::as_str),
        Some(docroot.path().join("index.php").to_str().unwrap())
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// Moodle-style slash arguments: a real script followed by opaque path data
/// must execute that script with the remainder in `PATH_INFO`, while
/// `REQUEST_URI` still carries the whole original path.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn php_script_with_path_info_forwards_split_to_fcgi() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* front page */").unwrap();
    std::fs::create_dir(docroot.path().join("theme")).unwrap();
    std::fs::write(
        docroot.path().join("theme").join("styles.php"),
        b"<?php /* styles */",
    )
    .unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let captured_for_fake = captured.clone();
    let stdout_payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom fpm".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        stdout_payload,
        captured_for_fake,
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("lms", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp { addr: fcgi_addr },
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

    let body = client_get(proxy_addr, "lms.test", "/theme/styles.php/moove//123/all").await;
    assert_eq!(body, b"from fpm");

    let params = captured.lock().await.clone();
    assert_eq!(
        params.get("SCRIPT_NAME").map(String::as_str),
        Some("/theme/styles.php")
    );
    assert_eq!(
        params.get("SCRIPT_FILENAME").map(String::as_str),
        Some(
            docroot
                .path()
                .join("theme")
                .join("styles.php")
                .to_str()
                .unwrap()
        )
    );
    assert_eq!(
        params.get("PATH_INFO").map(String::as_str),
        Some("/moove//123/all")
    );
    assert_eq!(
        params.get("REQUEST_URI").map(String::as_str),
        Some("/theme/styles.php/moove//123/all")
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// A real directory with none of index.php/html/htm must still reach the
/// front controller rather than dead-ending in a 404.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn directory_with_no_index_at_all_falls_through_to_fcgi() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::create_dir(docroot.path().join("empty")).unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let captured_for_fake = captured.clone();
    let stdout_payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom fpm".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        stdout_payload,
        captured_for_fake,
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp { addr: fcgi_addr },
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

    let body = client_get(proxy_addr, "app.test", "/empty/").await;
    assert_eq!(body, b"from fpm");
    assert_eq!(
        captured.lock().await.get("SCRIPT_NAME").map(String::as_str),
        Some("/index.php")
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// Covers the trailing-slash pretty-URL framework route (e.g.
/// `/blog/some-post/`) where nothing on disk matches the path:
/// `canonicalize()` fails, and the request must still reach `index.php`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nonexistent_directory_falls_through_to_fcgi() {
    let docroot = tempfile::tempdir().unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let captured_for_fake = captured.clone();
    let stdout_payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom fpm".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        stdout_payload,
        captured_for_fake,
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let resolver = Arc::new(StaticResolver {
        backend: Backend::PhpFpmTcp { addr: fcgi_addr },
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

    let body = client_get(proxy_addr, "app.test", "/blog/some-post/").await;
    assert_eq!(body, b"from fpm");
    assert_eq!(
        captured.lock().await.get("SCRIPT_NAME").map(String::as_str),
        Some("/index.php")
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn head_request_to_directory_index_returns_empty_body() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.html"), b"<h1>hello</h1>").unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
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

    let stream = TcpStream::connect(proxy_addr).await.unwrap();
    let io = TokioIo::new(stream);
    let (mut sender, conn) = hyper::client::conn::http1::handshake::<_, Empty<Bytes>>(io)
        .await
        .unwrap();
    tokio::spawn(async move {
        let _ = conn.await;
    });
    let req = Request::builder()
        .method("HEAD")
        .uri("/")
        .header("Host", "app.test")
        .body(Empty::<Bytes>::new())
        .unwrap();
    let resp = sender.send_request(req).await.unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(
        resp.headers()
            .get(hyper::header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok()),
        Some("14")
    );
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    assert!(body.is_empty());

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// Regression test for the Laravel `public/storage -> ../storage/app/public`
/// shape: a symlink under the served root that points outside it, but stays
/// within the site's `document_root`, must be served normally rather than
/// rejected. Uses a relative symlink target, matching exactly what
/// `artisan storage:link` creates (as opposed to an absolute target).
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn symlink_within_document_root_outside_served_root_is_served() {
    let docroot = tempfile::tempdir().unwrap();
    let storage_dir = docroot.path().join("storage/app/public");
    std::fs::create_dir_all(&storage_dir).unwrap();
    std::fs::write(storage_dir.join("logo.png"), b"logo-bytes").unwrap();

    let public_dir = docroot.path().join("public");
    std::fs::create_dir_all(&public_dir).unwrap();
    std::os::unix::fs::symlink("../storage/app/public", public_dir.join("storage")).unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let mut site =
        Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    site.set_web_subpath("public");
    router.insert(site).unwrap();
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

    let (status, _content_type, body) =
        client_get_response(proxy_addr, "app.test", "/storage/logo.png").await;
    assert_eq!(status, 200);
    assert_eq!(body, b"logo-bytes");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// A symlink that escapes the site's `document_root` entirely still gets
/// rejected - but now with an explicit `403` from yerd-proxy naming only the
/// requested path (the resolved path and allowed root are logged, not echoed,
/// to avoid leaking local absolute paths), instead of a silent fallthrough to
/// FastCGI.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn symlink_escaping_document_root_returns_403() {
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("secret.txt"), b"leaked-secret").unwrap();

    let docroot = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("secret.txt"),
        docroot.path().join("evil.txt"),
    )
    .unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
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

    let (status, _content_type, body) =
        client_get_response(proxy_addr, "app.test", "/evil.txt").await;
    assert_eq!(status, 403);
    assert!(!body
        .windows(b"leaked-secret".len())
        .any(|w| w == b"leaked-secret"));
    let body_str = String::from_utf8_lossy(&body);
    assert!(body_str.contains("/evil.txt"));
    assert!(!body_str.contains(&docroot.path().to_string_lossy().into_owned()));

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// Issue #112: with `symlink_protection` off, an asset reached through a symlink
/// that resolves outside the site's document root (e.g. a shared theme kept
/// beside the site) is served normally instead of the `403` above - the
/// user-opt-out this setting exists for.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn symlink_escaping_document_root_is_served_when_protection_off() {
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("style.css"), b"shared-theme-css").unwrap();

    let docroot = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("style.css"),
        docroot.path().join("style.css"),
    )
    .unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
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
            Arc::new(AtomicBool::new(false)),
            test_client_tls(),
            false,
            async move {
                let _ = rx_shutdown.await;
            },
        )
        .await;
    });

    let (status, _content_type, body) =
        client_get_response(proxy_addr, "app.test", "/style.css").await;
    assert_eq!(status, 200);
    assert_eq!(body, b"shared-theme-css");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// Regression test for a symlink-escape hole: `try_serve_index` used to
/// canonicalise only the *directory*, then serve `directory.join("index.html")`
/// without re-canonicalising the resolved file. A symlink named `index.html`
/// pointing outside the site's `document_root` (or at PHP source inside it)
/// was served verbatim as a 200 `text/html` response. It's now rejected with
/// an explicit `403 Forbidden` from yerd-proxy rather than a silent
/// fallthrough to FastCGI.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn symlinked_index_html_escaping_root_is_not_served() {
    let secret_dir = tempfile::tempdir().unwrap();
    let secret_path = secret_dir.path().join("secret.php");
    std::fs::write(&secret_path, b"<?php secret_credentials(); ?>").unwrap();

    let docroot = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(&secret_path, docroot.path().join("index.html")).unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();

    let tld = Tld::new("test").unwrap();
    let cfg = RouterConfig::with_tld(tld);
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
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

    let (status, _content_type, body) = client_get_response(proxy_addr, "app.test", "/").await;
    assert_eq!(status, 403);
    assert!(!body
        .windows(b"secret_credentials".len())
        .any(|w| w == b"secret_credentials"));

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

// ─── Routing rules (`yerd route`) ───────────────────────────────────

/// Spawn the proxy over `router` with `resolver`, returning the shutdown sender
/// and the server task. Extracted for the routing-rule tests below, which would
/// otherwise repeat this block a dozen times over.
fn spawn_route_proxy<R: BackendResolver>(
    proxy_listener: TcpListener,
    router: SiteRouter,
    resolver: Arc<R>,
) -> (oneshot::Sender<()>, tokio::task::JoinHandle<()>) {
    let router = Arc::new(tokio::sync::RwLock::new(router));
    let (tx_shutdown, rx_shutdown) = oneshot::channel::<()>();
    let task = tokio::spawn(async move {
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
    (tx_shutdown, task)
}

/// A router holding one linked site rooted at `docroot` with `rules` attached.
fn router_with_route_rules(
    docroot: &std::path::Path,
    rules: Vec<yerd_core::RouteRule>,
) -> SiteRouter {
    let cfg = RouterConfig::with_tld(Tld::new("test").unwrap());
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("portal", docroot.to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
    router.set_route_rules("portal", rules);
    router
}

fn rule(prefix: &str, target: &str) -> yerd_core::RouteRule {
    yerd_core::RouteRule::new(prefix, target).unwrap()
}

/// A backend address nothing listens on: any request that reaches FastCGI
/// hard-fails, so a success here proves the rule answered before FPM.
fn unreachable_backend() -> Backend {
    Backend::PhpFpmTcp {
        addr: "127.0.0.1:1".parse().unwrap(),
    }
}

/// Issue #196's literal repro: a legacy portal with a Yii/CodeIgniter app
/// mounted at `/api`. `POST /api/user/login` must execute `api/index.php` with
/// the original `REQUEST_URI` intact, or the nested app cannot route it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn post_under_rule_prefix_reaches_nested_front_controller() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* portal */").unwrap();
    std::fs::create_dir(docroot.path().join("api")).unwrap();
    std::fs::write(docroot.path().join("api/index.php"), b"<?php /* yii */").unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom api".to_vec(),
        captured.clone(),
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), vec![rule("/api", "api/index.php")]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let (status, body) = client_post(proxy_addr, "portal.test", "/api/user/login").await;
    assert_eq!(status, 200);
    assert_eq!(body, b"from api");

    let params = captured.lock().await.clone();
    assert_eq!(
        params.get("SCRIPT_NAME").map(String::as_str),
        Some("/api/index.php"),
        "the nested front controller must be the executed script"
    );
    assert!(params
        .get("SCRIPT_FILENAME")
        .unwrap()
        .ends_with("api/index.php"));
    assert_eq!(
        params.get("REQUEST_URI").map(String::as_str),
        Some("/api/user/login"),
        "Yii2 and CodeIgniter route from REQUEST_URI minus SCRIPT_NAME"
    );
    assert_eq!(
        params.get("PATH_INFO").map(String::as_str),
        Some("/api/user/login")
    );
    assert_eq!(
        params.get("REQUEST_METHOD").map(String::as_str),
        Some("POST")
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// `try_files` semantics: a real file under the rule prefix beats the rule.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn real_file_under_rule_prefix_wins() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* portal */").unwrap();
    std::fs::create_dir(docroot.path().join("api")).unwrap();
    std::fs::write(docroot.path().join("api/index.php"), b"<?php /* yii */").unwrap();
    std::fs::write(docroot.path().join("api/openapi.json"), b"{\"openapi\":1}").unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), vec![rule("/api", "api/index.php")]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: unreachable_backend(),
        }),
    );

    let (status, content_type, body) =
        client_get_response(proxy_addr, "portal.test", "/api/openapi.json").await;
    assert_eq!(status, 200);
    assert_eq!(content_type.as_deref(), Some("application/json"));
    assert_eq!(body, b"{\"openapi\":1}");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// The GET/HEAD caveat on "real file wins": yerd has never served static
/// content for other methods, so `try_serve` returns `NotFound` for a POST and
/// the rule target handles it. A deliberate change from the old behaviour of
/// funnelling such a request to the *root* `index.php`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn post_to_real_static_file_under_rule_prefix_goes_to_target() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* portal */").unwrap();
    std::fs::create_dir(docroot.path().join("api")).unwrap();
    std::fs::write(docroot.path().join("api/index.php"), b"<?php /* yii */").unwrap();
    std::fs::write(docroot.path().join("api/openapi.json"), b"{}").unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom api".to_vec(),
        captured.clone(),
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), vec![rule("/api", "api/index.php")]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let (status, _) = client_post(proxy_addr, "portal.test", "/api/openapi.json").await;
    assert_eq!(status, 200);
    assert_eq!(
        captured.lock().await.get("SCRIPT_NAME").map(String::as_str),
        Some("/api/index.php")
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// Rules apply in front-controller mode too, where the gate returns `Fallback`
/// without touching the filesystem at all. This is also the path a rule prefix
/// naming a real directory takes in that mode, since no directory probe runs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rule_applies_in_front_controller_mode() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* portal */").unwrap();
    std::fs::create_dir(docroot.path().join("api")).unwrap();
    std::fs::write(docroot.path().join("api/index.php"), b"<?php /* yii */").unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom api".to_vec(),
        captured.clone(),
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), vec![rule("/api", "api/index.php")]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(NonWordPressResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let body = client_get(proxy_addr, "portal.test", "/api/user").await;
    assert_eq!(body, b"from api");
    assert_eq!(
        captured.lock().await.get("SCRIPT_NAME").map(String::as_str),
        Some("/api/index.php"),
        "the gate blocks URL-chosen scripts, not the operator-configured target"
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// Composition with the PR #199 trailing-slash `301`: in direct mode `$uri/`
/// beats the `try_files` fallback, so a real directory under a rule prefix
/// still redirects rather than being swallowed by the rule.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn directory_301_wins_over_rule_in_direct_mode() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* portal */").unwrap();
    std::fs::create_dir(docroot.path().join("api")).unwrap();
    std::fs::write(docroot.path().join("api/index.php"), b"<?php /* yii */").unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), vec![rule("/api", "api/index.php")]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: unreachable_backend(),
        }),
    );

    assert_eq!(
        client_get_status_and_location(proxy_addr, "portal.test", "/api").await,
        (301, Some("/api/".to_owned()))
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// The other half of that composition: a non-GET/HEAD request never redirects,
/// so it falls into rule evaluation and reaches the nested front controller
/// instead of the root `index.php` it used to hit.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn post_to_rule_prefixed_directory_reaches_target() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* portal */").unwrap();
    std::fs::create_dir(docroot.path().join("api")).unwrap();
    std::fs::write(docroot.path().join("api/index.php"), b"<?php /* yii */").unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom api".to_vec(),
        captured.clone(),
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), vec![rule("/api", "api/index.php")]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let (status, _) = client_post(proxy_addr, "portal.test", "/api").await;
    assert_eq!(status, 200);
    assert_eq!(
        captured.lock().await.get("SCRIPT_NAME").map(String::as_str),
        Some("/api/index.php")
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// SPA history-API routing via an explicit `/` rule, plus the accepted
/// trade-off it carries: because a real file wins and nothing else does, a
/// genuinely missing asset returns `index.html` with 200 rather than a 404.
/// That is what `try_files` and Vite's preview server do; it is pinned here so
/// nobody "fixes" it into an extension heuristic by accident.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn spa_rule_serves_index_html_for_deep_links_and_missing_assets() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.html"), b"<!doctype html>spa").unwrap();
    std::fs::create_dir(docroot.path().join("assets")).unwrap();
    std::fs::write(docroot.path().join("assets/app.js"), b"console.log(1)").unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), vec![rule("/", "index.html")]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: unreachable_backend(),
        }),
    );

    let (status, content_type, body) =
        client_get_response(proxy_addr, "portal.test", "/dashboard/settings").await;
    assert_eq!(status, 200);
    assert_eq!(content_type.as_deref(), Some("text/html; charset=utf-8"));
    assert_eq!(body, b"<!doctype html>spa");

    let (status, _, body) = client_get_response(proxy_addr, "portal.test", "/assets/app.js").await;
    assert_eq!(status, 200);
    assert_eq!(body, b"console.log(1)", "a real asset still wins");

    let (status, _, body) =
        client_get_response(proxy_addr, "portal.test", "/assets/missing.js").await;
    assert_eq!(
        status, 200,
        "accepted trade-off: a missing asset yields index.html, not a 404"
    );
    assert_eq!(body, b"<!doctype html>spa");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// The automatic SPA default: a served root with an `index.html` and no
/// `index.php` gets history-API routing with no rule configured at all.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn automatic_spa_fallback_without_rule() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.html"), b"<!doctype html>auto").unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), vec![]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: unreachable_backend(),
        }),
    );

    let (status, content_type, body) =
        client_get_response(proxy_addr, "portal.test", "/dashboard/settings").await;
    assert_eq!(status, 200);
    assert_eq!(content_type.as_deref(), Some("text/html; charset=utf-8"));
    assert_eq!(body, b"<!doctype html>auto");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// The automatic default must never shadow a PHP app: an `index.php` in the
/// served root short-circuits it, so the request still reaches FastCGI.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn automatic_spa_fallback_yields_to_index_php() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* app */").unwrap();
    std::fs::write(docroot.path().join("index.html"), b"<!doctype html>auto").unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom fpm".to_vec(),
        captured.clone(),
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), vec![]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let body = client_get(proxy_addr, "portal.test", "/dashboard/settings").await;
    assert_eq!(body, b"from fpm");
    assert_eq!(
        captured.lock().await.get("SCRIPT_NAME").map(String::as_str),
        Some("/index.php")
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// A static rule target answers only GET/HEAD, the same as nginx serving a
/// static file. A PHP target takes every method, which is the whole point of a
/// nested front controller.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn post_to_static_rule_target_is_405() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.html"), b"<!doctype html>spa").unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), vec![rule("/", "index.html")]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: unreachable_backend(),
        }),
    );

    let (status, _) = client_post(proxy_addr, "portal.test", "/dashboard").await;
    assert_eq!(status, 405);

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// A rule can never become an arbitrary-file-execution primitive: a PHP target
/// symlinked outside the document root is refused and the site degrades to the
/// behaviour it had before the rule existed.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn escaping_php_rule_target_falls_back_to_root_index_php() {
    let docroot = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php /* portal */").unwrap();
    std::fs::write(outside.path().join("evil.php"), b"<?php /* elsewhere */").unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("evil.php"),
        docroot.path().join("api.php"),
    )
    .unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom root".to_vec(),
        captured.clone(),
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), vec![rule("/api", "api.php")]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let (status, _) = client_post(proxy_addr, "portal.test", "/api/thing").await;
    assert_eq!(status, 200);
    assert_eq!(
        captured.lock().await.get("SCRIPT_NAME").map(String::as_str),
        Some("/index.php"),
        "the escaping target must never be executed"
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// The static half of the same guarantee: an escaping static target is a `403`,
/// matching what `try_serve` already answers for an escaping request path.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn escaping_static_rule_target_is_403() {
    let docroot = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("secret.html"), b"leaked").unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("secret.html"),
        docroot.path().join("index.html"),
    )
    .unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), vec![rule("/app", "index.html")]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: unreachable_backend(),
        }),
    );

    let (status, _, body) = client_get_response(proxy_addr, "portal.test", "/app/x").await;
    assert_eq!(status, 403);
    assert!(!body.windows(6).any(|w| w == b"leaked"));

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

// ─── Hidden (dot-prefixed) paths (#340) ─────────────────────────────

/// Issue #340: a dot-prefixed path is refused with `403` on every route into
/// the site (static file, directory index, PATH_INFO script, front-controller
/// fallback, any method), while `/.well-known/` is still served. The backend
/// is unreachable, so any request that reached PHP would be a `5xx`.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn dot_prefixed_paths_are_refused_with_403() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(docroot.path().join(".git")).unwrap();
    std::fs::write(docroot.path().join(".git/config"), b"git-config-secret").unwrap();
    std::fs::write(docroot.path().join(".git/index.html"), b"git-index-secret").unwrap();
    std::fs::create_dir_all(docroot.path().join(".hidden")).unwrap();
    std::fs::write(docroot.path().join(".hidden/x.php"), b"<?php echo 1;").unwrap();
    std::fs::create_dir_all(docroot.path().join("assets.php/.hidden")).unwrap();
    std::fs::write(
        docroot.path().join("assets.php/.hidden/debug.php"),
        b"<?php echo 1;",
    )
    .unwrap();
    std::fs::create_dir_all(docroot.path().join(".well-known")).unwrap();
    std::fs::write(
        docroot.path().join(".well-known/security.txt"),
        b"Contact: mailto:security@example.test",
    )
    .unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), Vec::new());
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: unreachable_backend(),
        }),
    );

    for path in [
        "/.git/config",
        "/.git/",
        "/.env",
        "/%2eenv",
        "/.hidden/x.php/foo",
        "/assets.php/.hidden/debug.php",
    ] {
        let (status, _, body) = client_get_response(proxy_addr, "portal.test", path).await;
        assert_eq!(status, 403, "{path}");
        assert!(!body.windows(6).any(|w| w == b"secret"), "{path}");
    }

    let (status, _) = client_post(proxy_addr, "portal.test", "/.env").await;
    assert_eq!(status, 403);

    let (status, _, body) =
        client_get_response(proxy_addr, "portal.test", "/.well-known/security.txt").await;
    assert_eq!(status, 200);
    assert_eq!(body, b"Contact: mailto:security@example.test");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// Issue #340: a non-dot URL that resolves, via a symlink, to a dotfile is
/// refused with `403` rather than served or handed to PHP.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn symlink_to_dotfile_returns_403() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join(".env"), b"APP_KEY=secret").unwrap();
    std::os::unix::fs::symlink(docroot.path().join(".env"), docroot.path().join("env.txt"))
        .unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_route_rules(docroot.path(), Vec::new());
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: unreachable_backend(),
        }),
    );

    let (status, _, body) = client_get_response(proxy_addr, "portal.test", "/env.txt").await;
    assert_eq!(status, 403);
    assert!(!body.windows(6).any(|w| w == b"secret"));
    assert!(String::from_utf8_lossy(&body).contains("/env.txt"));

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

// ─── Response headers (`yerd header`) ───────────────────────────────

fn header(name: &str, value: &str) -> yerd_core::ResponseHeader {
    yerd_core::ResponseHeader::new(name, value).unwrap()
}

/// A router holding one linked site `portal` rooted at `docroot`, answering on
/// both `portal.test` and `alias.test`, with `headers` attached.
fn router_with_headers(
    docroot: &std::path::Path,
    headers: Vec<yerd_core::ResponseHeader>,
) -> SiteRouter {
    let cfg = RouterConfig::with_tld(Tld::new("test").unwrap());
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("portal", docroot.to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    let apex = yerd_core::Domain::apex("portal");
    let alias = yerd_core::Domain::parse_subpart("alias").unwrap();
    router
        .insert_with_domains(site, vec![apex.clone(), alias], apex)
        .unwrap();
    router.set_response_headers("portal", headers);
    router
}

fn assert_single_header(headers: &hyper::HeaderMap, name: &str, value: &str) {
    let values: Vec<_> = headers.get_all(name).iter().collect();
    assert_eq!(
        values.len(),
        1,
        "{name} must appear exactly once: {values:?}"
    );
    assert_eq!(values[0], value, "{name}");
}

async fn client_get_headers_and_body(
    addr: SocketAddr,
    host: &str,
    path: &str,
) -> (u16, hyper::HeaderMap, Vec<u8>) {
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
    let body = resp
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec();
    (status, headers, body)
}

/// Replace semantics: the configured value wins over the app's own
/// `Access-Control-Allow-Origin`, leaving exactly one, while unrelated backend
/// headers and the body pass through.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn php_response_header_replaces_backend_value() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php").unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        b"Status: 200 OK\r\nAccess-Control-Allow-Origin: *\r\nX-Backend: kept\r\n\r\nhello"
            .to_vec(),
        Arc::new(tokio::sync::Mutex::new(HashMap::new())),
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_headers(
        docroot.path(),
        vec![header("Access-Control-Allow-Origin", "https://app.test")],
    );
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let (status, headers, body) = client_get_headers_and_body(proxy_addr, "portal.test", "/").await;
    assert_eq!(status, 200);
    assert_single_header(&headers, "access-control-allow-origin", "https://app.test");
    assert_single_header(&headers, "x-backend", "kept");
    assert_eq!(body, b"hello");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn php_404_carries_configured_header() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php").unwrap();

    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        b"Status: 404 Not Found\r\nContent-Type: text/plain\r\n\r\nmissing".to_vec(),
        Arc::new(tokio::sync::Mutex::new(HashMap::new())),
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_headers(docroot.path(), vec![header("X-Frame-Options", "DENY")]);
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let (status, headers) = client_get_headers(proxy_addr, "portal.test", "/nope").await;
    assert_eq!(status, 404);
    assert_single_header(&headers, "x-frame-options", "DENY");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn static_file_carries_configured_header_on_every_domain() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("app.css"), b"body{}").unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_headers(
        docroot.path(),
        vec![header("Access-Control-Allow-Origin", "*")],
    );
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: unreachable_backend(),
        }),
    );

    for host in ["portal.test", "alias.test"] {
        let (status, headers) = client_get_headers(proxy_addr, host, "/app.css").await;
        assert_eq!(status, 200, "{host}");
        assert_single_header(&headers, "access-control-allow-origin", "*");
    }

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn backend_failure_500_carries_configured_header() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php").unwrap();

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let router = router_with_headers(
        docroot.path(),
        vec![header("Access-Control-Allow-Origin", "*")],
    );
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: unreachable_backend(),
        }),
    );

    let (status, headers) = client_get_headers(proxy_addr, "portal.test", "/").await;
    assert_eq!(status, 500);
    assert_single_header(&headers, "access-control-allow-origin", "*");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn https_redirect_carries_configured_header() {
    let proxy_http_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_http_addr = proxy_http_listener.local_addr().unwrap();
    let https_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();

    let cfg = RouterConfig::with_tld(Tld::new("test").unwrap());
    let mut router = SiteRouter::new(cfg);
    let mut site = Site::linked(
        "blog",
        PathBuf::from("/srv/www/blog"),
        PhpVersion::new(8, 3),
    )
    .unwrap();
    site.set_secure(true);
    router.insert(site).unwrap();
    router.set_response_headers("blog", vec![header("Access-Control-Allow-Origin", "*")]);
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let https = yerd_proxy::HttpsBinding {
        listener: https_listener,
        public_port: Arc::new(std::sync::atomic::AtomicU16::new(8443)),
        cert_store: Arc::new(StubCertStore),
    };

    let (tx_shutdown, rx_shutdown) = oneshot::channel::<()>();
    let proxy_task = tokio::spawn(async move {
        let _ = ProxyServer::serve(
            proxy_http_listener,
            Some(https),
            router,
            Arc::new(StaticResolver {
                backend: unreachable_backend(),
            }),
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

    let (status, headers) = client_get_headers(proxy_http_addr, "blog.test", "/").await;
    assert_eq!(status, 301);
    assert_single_header(&headers, "access-control-allow-origin", "*");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn proxy_https_redirect_carries_configured_header() {
    let proxy_http_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_http_addr = proxy_http_listener.local_addr().unwrap();
    let https_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();

    let cfg = RouterConfig::with_tld(Tld::new("test").unwrap());
    let mut router = SiteRouter::new(cfg);
    let mut proxy = yerd_core::ProxySite::new(
        "reverb",
        yerd_core::UpstreamTarget::from_url_str("http://127.0.0.1:1").unwrap(),
    )
    .unwrap();
    proxy.set_secure(true);
    router.insert_proxy(proxy).unwrap();
    router.set_response_headers("reverb", vec![header("Access-Control-Allow-Origin", "*")]);
    let router = Arc::new(tokio::sync::RwLock::new(router));

    let https = yerd_proxy::HttpsBinding {
        listener: https_listener,
        public_port: Arc::new(std::sync::atomic::AtomicU16::new(8443)),
        cert_store: Arc::new(StubCertStore),
    };

    let (tx_shutdown, rx_shutdown) = oneshot::channel::<()>();
    let proxy_task = tokio::spawn(async move {
        let _ = ProxyServer::serve(
            proxy_http_listener,
            Some(https),
            router,
            Arc::new(StaticResolver {
                backend: unreachable_backend(),
            }),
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

    let (status, headers) = client_get_headers(proxy_http_addr, "reverb.test", "/").await;
    assert_eq!(status, 301);
    assert_single_header(&headers, "access-control-allow-origin", "*");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

// ─── Hyper client helpers ───────────────────────────────────────────

async fn client_get(addr: SocketAddr, host: &str, path: &str) -> Vec<u8> {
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
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    body.to_vec()
}

async fn client_get_status_and_location(
    addr: SocketAddr,
    host: &str,
    path: &str,
) -> (u16, Option<String>) {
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
    let location = resp
        .headers()
        .get(hyper::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    (status, location)
}

async fn client_get_response(
    addr: SocketAddr,
    host: &str,
    path: &str,
) -> (u16, Option<String>, Vec<u8>) {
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
    let content_type = resp
        .headers()
        .get(hyper::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let body = resp
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec();
    (status, content_type, body)
}

async fn client_get_status(addr: SocketAddr, host: &str, path: &str) -> u16 {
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
    resp.status().as_u16()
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
    (resp.status().as_u16(), resp.headers().clone())
}

async fn client_post(addr: SocketAddr, host: &str, path: &str) -> (u16, Vec<u8>) {
    let stream = TcpStream::connect(addr).await.unwrap();
    let io = TokioIo::new(stream);
    let (mut sender, conn) = hyper::client::conn::http1::handshake::<_, Empty<Bytes>>(io)
        .await
        .unwrap();
    tokio::spawn(async move {
        let _ = conn.await;
    });
    let req = Request::builder()
        .method("POST")
        .uri(path)
        .header("Host", host)
        .body(Empty::<Bytes>::new())
        .unwrap();
    let resp = sender.send_request(req).await.unwrap();
    let status = resp.status().as_u16();
    let body = resp
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec();
    (status, body)
}

/// Frame-level client: returns the response un-collected so a caller can pull
/// body frames as they arrive. Every other helper here `collect`s, which cannot
/// observe incremental delivery. The `method` parameter lets the HEAD test
/// share it rather than adding a seventh near-identical helper.
async fn client_request_streaming(
    addr: SocketAddr,
    host: &str,
    method: &str,
    path: &str,
) -> hyper::Response<hyper::body::Incoming> {
    let stream = TcpStream::connect(addr).await.unwrap();
    let io = TokioIo::new(stream);
    let (mut sender, conn) = hyper::client::conn::http1::handshake::<_, Empty<Bytes>>(io)
        .await
        .unwrap();
    tokio::spawn(async move {
        let _ = conn.await;
    });
    let req = Request::builder()
        .method(method)
        .uri(path)
        .header("Host", host)
        .body(Empty::<Bytes>::new())
        .unwrap();
    sender.send_request(req).await.unwrap()
}

/// Pull the next data frame, skipping trailers. `None` at end of body.
async fn next_data_frame(body: &mut hyper::body::Incoming) -> Option<Vec<u8>> {
    while let Some(frame) = body.frame().await {
        if let Ok(data) = frame.unwrap().into_data() {
            return Some(data.to_vec());
        }
    }
    None
}

// ─── Streaming pass-through (issue #212) ────────────────────────────

const RECORD_END_REQUEST: u8 = 3;
const RECORD_PARAMS: u8 = 4;
const RECORD_STDIN: u8 = 5;
const RECORD_STDOUT: u8 = 6;
const RECORD_STDERR: u8 = 7;

const END_REQUEST_BODY: [u8; 8] = [0; 8];

/// How long the HEAD test waits to prove the backend socket stays open, once
/// the backend has signalled that it wrote its first record. Waiting on that
/// signal is what stops the assertion passing vacuously while the proxy has yet
/// to connect; past it the wait is a pure absence assertion, so CI load can only
/// make it safer.
const NO_EOF_WINDOW: std::time::Duration = std::time::Duration::from_millis(500);

/// Generous backstop so a regression fails the test instead of hanging it.
const HARNESS_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// Knobs on [`run_fake_fcgi_staged`] beyond its record sequence.
#[derive(Default)]
struct StagedOptions {
    /// Stop reading at the PARAMS terminator and leave STDIN untouched until a
    /// permit arrives, so the proxy's request write has nothing draining it.
    respond_before_stdin: bool,
    /// With `respond_before_stdin`, never drain STDIN at all - the backend
    /// answers and finishes with the upload still wedged in the socket, which
    /// is the shape a 419 on a large POST takes. The connection is then parked
    /// until the gate is dropped rather than closed, because closing a socket
    /// with unread data in its receive buffer sends an RST that would discard
    /// the records just written.
    never_read_stdin: bool,
    /// Fired once the first record is on the wire. Tests that assert the
    /// backend socket is *still open* wait on this first, so the assertion
    /// cannot pass merely because the proxy has yet to connect.
    first_record: Option<oneshot::Sender<()>>,
}

/// A fake FastCGI backend that emits records on cue instead of all at once.
///
/// The first record goes out as soon as the request has been read; each one
/// after it waits for a permit on `gate`, which is what makes delivery-ordering
/// assertions deterministic without calibrated sleeps.
///
/// While waiting for a permit the backend also reads its socket, so a peer
/// close is noticed promptly and the task ends - that is how the disconnect and
/// HEAD tests observe what the proxy did to the connection. The one exception
/// is `respond_before_stdin`, where reading would defeat the point: that mode
/// exists to leave STDIN unread so the proxy's request write wedges against a
/// full kernel buffer, so its gate wait awaits the permit alone and closure is
/// detected by the terminal read phase instead.
///
/// Once the sequence is exhausted every mode reads to EOF and returns, so the
/// `JoinHandle` completing always means the proxy let go of the socket. Dropping
/// the gate before the sequence runs out instead makes the backend vanish
/// mid-response, which is how the truncation test cuts a stream short.
async fn run_fake_fcgi_staged(
    listener: TcpListener,
    records: Vec<(u8, Vec<u8>)>,
    mut gate: tokio::sync::mpsc::Receiver<()>,
    options: StagedOptions,
) {
    let StagedOptions {
        respond_before_stdin,
        never_read_stdin,
        first_record,
    } = options;
    let (mut conn, _) = listener.accept().await.unwrap();
    let stop_at = if respond_before_stdin {
        RECORD_PARAMS
    } else {
        RECORD_STDIN
    };
    read_records_until_empty(&mut conn, stop_at).await;

    let mut records = records.into_iter();
    if let Some((record_type, payload)) = records.next() {
        write_record(&mut conn, record_type, &payload).await;
    }
    if let Some(signal) = first_record {
        let _ = signal.send(());
    }
    for (record_type, payload) in records {
        if !next_staged_permit(&mut conn, &mut gate, respond_before_stdin, never_read_stdin).await {
            return;
        }
        write_record(&mut conn, record_type, &payload).await;
    }
    if never_read_stdin {
        while gate.recv().await.is_some() {}
        return;
    }
    read_to_eof(&mut conn).await;
}

/// The wait before each staged record after the first. `false` when the
/// backend should stop because the gate was dropped or the peer closed.
async fn next_staged_permit(
    conn: &mut TcpStream,
    gate: &mut tokio::sync::mpsc::Receiver<()>,
    respond_before_stdin: bool,
    never_read_stdin: bool,
) -> bool {
    if !respond_before_stdin {
        return wait_for_permit_or_close(conn, gate).await;
    }
    if gate.recv().await.is_none() {
        return false;
    }
    if !never_read_stdin {
        read_records_until_empty(conn, RECORD_STDIN).await;
    }
    true
}

/// Read and discard FCGI records until an empty record of `stop_type` (the
/// PARAMS or STDIN terminator), or the peer goes away.
async fn read_records_until_empty(conn: &mut TcpStream, stop_type: u8) {
    loop {
        let mut header = [0u8; 8];
        if conn.read_exact(&mut header).await.is_err() {
            return;
        }
        let record_type = header[1];
        let content_len = u16::from_be_bytes([header[4], header[5]]) as usize;
        let padding = header[6] as usize;
        if !discard_bytes(conn, content_len).await || !discard_bytes(conn, padding).await {
            return;
        }
        if record_type == stop_type && content_len == 0 {
            return;
        }
    }
}

/// Read and drop `len` bytes. `false` when the peer went away first.
async fn discard_bytes(conn: &mut TcpStream, len: usize) -> bool {
    if len == 0 {
        return true;
    }
    let mut buf = vec![0u8; len];
    conn.read_exact(&mut buf).await.is_ok()
}

/// Wait for the next permit while watching for the peer closing. `true` when a
/// permit arrived, `false` when the socket closed or the gate was dropped.
async fn wait_for_permit_or_close(
    conn: &mut TcpStream,
    gate: &mut tokio::sync::mpsc::Receiver<()>,
) -> bool {
    let mut sink = [0u8; 1024];
    loop {
        tokio::select! {
            permit = gate.recv() => return permit.is_some(),
            read = conn.read(&mut sink) => match read {
                Ok(0) | Err(_) => return false,
                Ok(_) => {}
            },
        }
    }
}

async fn read_to_eof(conn: &mut TcpStream) {
    let mut sink = [0u8; 8192];
    loop {
        match conn.read(&mut sink).await {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
    }
}

/// A router holding one linked site named `app`, rooted at an empty temp dir so
/// nothing on disk can satisfy a request and every one falls through to
/// FastCGI. The caller keeps the `TempDir` alive for the length of the test.
fn streaming_router() -> (SiteRouter, tempfile::TempDir) {
    let docroot = tempfile::tempdir().unwrap();
    let cfg = RouterConfig::with_tld(Tld::new("test").unwrap());
    let mut router = SiteRouter::new(cfg);
    let site = Site::linked("app", docroot.path().to_path_buf(), PhpVersion::new(8, 3)).unwrap();
    router.insert(site).unwrap();
    (router, docroot)
}

/// Issue #212: the head and body frames must reach the client while the backend
/// is still holding the final record, which the store-and-forward forwarder
/// could never do. Doubles as the record-demultiplexing proof: a STDERR record
/// before the head must not reach the head accumulator, and one mid-stream must
/// not become a body frame.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fcgi_response_streams_before_end_request() {
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let (gate_tx, gate_rx) = tokio::sync::mpsc::channel::<()>(8);
    let records = vec![
        (RECORD_STDERR, b"PHP Notice: boot".to_vec()),
        (
            RECORD_STDOUT,
            b"Content-Type: text/event-stream\r\nX-Accel-Buffering: no\r\n\r\nchunk-one".to_vec(),
        ),
        (RECORD_STDERR, b"PHP Notice: midway".to_vec()),
        (RECORD_STDOUT, b"chunk-two".to_vec()),
        (RECORD_END_REQUEST, END_REQUEST_BODY.to_vec()),
    ];
    let fake_task = tokio::spawn(run_fake_fcgi_staged(
        fcgi_listener,
        records,
        gate_rx,
        StagedOptions::default(),
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (router, _docroot) = streaming_router();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    for _ in 0..3 {
        gate_tx.send(()).await.unwrap();
    }

    let resp = tokio::time::timeout(
        HARNESS_TIMEOUT,
        client_request_streaming(proxy_addr, "app.test", "GET", "/stream"),
    )
    .await
    .expect("response head must arrive before END_REQUEST");
    assert_eq!(resp.status().as_u16(), 200);
    assert_eq!(
        resp.headers().get("content-type").unwrap(),
        "text/event-stream"
    );
    assert!(
        resp.headers().get("content-length").is_none(),
        "a streamed response with no PHP Content-Length must be chunked"
    );
    assert!(
        resp.headers().get("x-accel-buffering").is_none(),
        "X-Accel-Buffering is consumed by the proxy, not forwarded"
    );

    let mut body = resp.into_body();
    let first = tokio::time::timeout(HARNESS_TIMEOUT, next_data_frame(&mut body))
        .await
        .expect("first body frame must arrive before END_REQUEST")
        .unwrap();
    assert_eq!(first, b"chunk-one");
    let second = tokio::time::timeout(HARNESS_TIMEOUT, next_data_frame(&mut body))
        .await
        .expect("second body frame must arrive before END_REQUEST")
        .unwrap();
    assert_eq!(second, b"chunk-two");

    gate_tx.send(()).await.unwrap();
    let tail = tokio::time::timeout(HARNESS_TIMEOUT, body.collect())
        .await
        .unwrap()
        .unwrap()
        .to_bytes();
    assert!(tail.is_empty());

    let delivered = [first, second].concat();
    assert!(
        !delivered.windows(4).any(|w| w == b"PHP "),
        "STDERR records must never appear in the response body"
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, proxy_task).await;
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, fake_task).await;
}

/// A `Content-Length` PHP set itself passes through untouched (hyper frames the
/// body by it instead of chunking), and `X-Accel-Buffering` is stripped.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn php_content_length_passes_through_and_x_accel_is_stripped() {
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let payload =
        b"Content-Type: text/plain\r\nContent-Length: 5\r\nX-Accel-Buffering: no\r\n\r\nhello"
            .to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(fcgi_listener, payload, captured));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (router, _docroot) = streaming_router();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let (status, headers) = client_get_headers(proxy_addr, "app.test", "/sized").await;
    assert_eq!(status, 200);
    assert_eq!(headers.get("content-length").unwrap(), "5");
    assert!(headers.get("transfer-encoding").is_none());
    assert!(headers.get("x-accel-buffering").is_none());

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, proxy_task).await;
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, fake_task).await;
}

/// Hyper drops the body of a response it cannot encode one for the moment the
/// head goes out. On the streaming path that drop would read as a client
/// disconnect and close the FCGI socket, killing the PHP script mid-run, so
/// bodyless responses are drained to END_REQUEST instead. The discriminator is
/// a read: the backend must not see EOF while it is still holding END_REQUEST.
///
/// Draining is also where the `Content-Length` comes from. Hyper will not write
/// an implicit one for HEAD, so without totting up the discarded bytes a HEAD
/// on a page that sets no length of its own answers with no length at all.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn head_request_drains_backend_instead_of_killing_the_script() {
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let (gate_tx, gate_rx) = tokio::sync::mpsc::channel::<()>(8);
    let records = vec![
        (
            RECORD_STDOUT,
            b"Content-Type: text/plain\r\n\r\nhello".to_vec(),
        ),
        (RECORD_END_REQUEST, END_REQUEST_BODY.to_vec()),
    ];
    let (responded_tx, responded_rx) = oneshot::channel();
    let mut fake_task = tokio::spawn(run_fake_fcgi_staged(
        fcgi_listener,
        records,
        gate_rx,
        StagedOptions {
            first_record: Some(responded_tx),
            ..StagedOptions::default()
        },
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (router, _docroot) = streaming_router();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let request = tokio::spawn(async move {
        let resp = client_request_streaming(proxy_addr, "app.test", "HEAD", "/").await;
        let status = resp.status().as_u16();
        let headers = resp.headers().clone();
        let mut body = resp.into_body();
        let frame = next_data_frame(&mut body).await;
        (status, headers, frame)
    });

    tokio::time::timeout(HARNESS_TIMEOUT, responded_rx)
        .await
        .expect("the backend must get as far as writing its head record")
        .unwrap();
    assert!(
        tokio::time::timeout(NO_EOF_WINDOW, &mut fake_task)
            .await
            .is_err(),
        "the backend saw EOF while holding END_REQUEST: the proxy closed the FCGI \
         socket after the head and would have killed the PHP script"
    );

    gate_tx.send(()).await.unwrap();
    let (status, headers, frame) = tokio::time::timeout(HARNESS_TIMEOUT, request)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(status, 200);
    assert_eq!(headers.get("content-type").unwrap(), "text/plain");
    assert_eq!(
        headers.get("content-length").unwrap(),
        "5",
        "HEAD must report the length the same GET would have sent; hyper writes \
         no implicit one for HEAD, so the drained byte count has to supply it"
    );
    assert!(frame.is_none(), "a HEAD response carries no body");

    let joined = tokio::time::timeout(HARNESS_TIMEOUT, fake_task)
        .await
        .unwrap();
    assert!(joined.is_ok(), "the fake backend must not panic");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, proxy_task).await;
}

/// A client that vanishes mid-stream must close the FCGI socket even when the
/// backend has gone quiet - the SSE case, where the next record may be minutes
/// away. Without waking the reader on the dropped body, the proxy would sit in
/// its socket read and hold an FPM worker indefinitely.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn client_disconnect_mid_stream_closes_backend_socket() {
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let (_gate_tx, gate_rx) = tokio::sync::mpsc::channel::<()>(8);
    let records = vec![(
        RECORD_STDOUT,
        b"Content-Type: text/event-stream\r\n\r\nfirst".to_vec(),
    )];
    let fake_task = tokio::spawn(run_fake_fcgi_staged(
        fcgi_listener,
        records,
        gate_rx,
        StagedOptions::default(),
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (router, _docroot) = streaming_router();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let stream = TcpStream::connect(proxy_addr).await.unwrap();
    let io = TokioIo::new(stream);
    let (mut sender, conn) = hyper::client::conn::http1::handshake::<_, Empty<Bytes>>(io)
        .await
        .unwrap();
    let conn_task = tokio::spawn(async move {
        let _ = conn.await;
    });
    let req = Request::builder()
        .method("GET")
        .uri("/events")
        .header("Host", "app.test")
        .body(Empty::<Bytes>::new())
        .unwrap();
    let resp = tokio::time::timeout(HARNESS_TIMEOUT, sender.send_request(req))
        .await
        .expect("the response head must arrive before END_REQUEST")
        .unwrap();
    assert_eq!(resp.status().as_u16(), 200);
    let mut body = resp.into_body();
    let first = tokio::time::timeout(HARNESS_TIMEOUT, next_data_frame(&mut body))
        .await
        .expect("the first flush must arrive before the backend goes idle")
        .unwrap();
    assert_eq!(first, b"first");

    drop(body);
    drop(sender);
    conn_task.abort();

    let joined = tokio::time::timeout(HARNESS_TIMEOUT, fake_task)
        .await
        .expect("the backend socket must close once the client is gone");
    assert!(joined.is_ok(), "the fake backend must not panic");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, proxy_task).await;
}

/// The read and write halves run concurrently, so a backend that answers before
/// draining STDIN no longer deadlocks the forwarder. The body is sized well past
/// what an unread loopback link absorbs, so the pre-split code wedges in its
/// request write and the head never arrives.
///
/// Sizing has to clear the *largest* plausible pair of socket buffers, not the
/// one this developer measured: macOS wedges by around 800 KiB, but Linux
/// autotuning defaults (`tcp_wmem` to 4 MiB plus `tcp_rmem` to 6 MiB) can
/// swallow well over 10 MiB, and a body under that would let the old code pass
/// too - a green test guarding nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn large_post_does_not_deadlock_when_backend_responds_first() {
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let (gate_tx, gate_rx) = tokio::sync::mpsc::channel::<()>(8);
    let records = vec![
        (
            RECORD_STDOUT,
            b"Content-Type: text/plain\r\n\r\naccepted".to_vec(),
        ),
        (RECORD_END_REQUEST, END_REQUEST_BODY.to_vec()),
    ];
    let fake_task = tokio::spawn(run_fake_fcgi_staged(
        fcgi_listener,
        records,
        gate_rx,
        StagedOptions {
            respond_before_stdin: true,
            ..StagedOptions::default()
        },
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (router, _docroot) = streaming_router();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let upload = Bytes::from(vec![b'z'; 32 * 1024 * 1024]);
    let exchange = async move {
        let stream = TcpStream::connect(proxy_addr).await.unwrap();
        let io = TokioIo::new(stream);
        let (mut sender, conn) =
            hyper::client::conn::http1::handshake::<_, http_body_util::Full<Bytes>>(io)
                .await
                .unwrap();
        tokio::spawn(async move {
            let _ = conn.await;
        });
        let req = Request::builder()
            .method("POST")
            .uri("/upload")
            .header("Host", "app.test")
            .body(http_body_util::Full::new(upload))
            .unwrap();
        let resp = sender.send_request(req).await.unwrap();
        assert_eq!(resp.status().as_u16(), 200);
        let mut body = resp.into_body();
        assert_eq!(next_data_frame(&mut body).await.unwrap(), b"accepted");
        gate_tx.send(()).await.unwrap();
        body.collect().await.unwrap().to_bytes()
    };

    let rest = tokio::time::timeout(std::time::Duration::from_secs(30), exchange)
        .await
        .expect("the response must arrive while the request body is still being written");
    assert!(rest.is_empty());

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, proxy_task).await;
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, fake_task).await;
}

/// A backend that vanishes mid-body cannot retract a head already on the wire,
/// so the truncation has to surface as a body error rather than a short but
/// apparently complete response. Hyper turns that into an aborted connection,
/// which the client sees as a failed frame.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn backend_dying_mid_stream_fails_the_body_rather_than_truncating_it() {
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let (gate_tx, gate_rx) = tokio::sync::mpsc::channel::<()>(8);
    let records = vec![
        (
            RECORD_STDOUT,
            b"Content-Type: text/event-stream\r\n\r\nfirst".to_vec(),
        ),
        (RECORD_STDOUT, b"never sent".to_vec()),
    ];
    let fake_task = tokio::spawn(run_fake_fcgi_staged(
        fcgi_listener,
        records,
        gate_rx,
        StagedOptions::default(),
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (router, _docroot) = streaming_router();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let resp = tokio::time::timeout(
        HARNESS_TIMEOUT,
        client_request_streaming(proxy_addr, "app.test", "GET", "/events"),
    )
    .await
    .unwrap();
    assert_eq!(resp.status().as_u16(), 200);
    let mut body = resp.into_body();
    assert_eq!(
        tokio::time::timeout(HARNESS_TIMEOUT, next_data_frame(&mut body))
            .await
            .unwrap()
            .unwrap(),
        b"first"
    );

    drop(gate_tx);
    let outcome = tokio::time::timeout(HARNESS_TIMEOUT, body.collect())
        .await
        .expect("the truncated body must resolve, not hang");
    assert!(
        outcome.is_err(),
        "a backend that disappeared mid-stream must not look like a clean end of body"
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, proxy_task).await;
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, fake_task).await;
}

/// 204 takes the same bodyless carve-out as HEAD, and unlike HEAD it must come
/// out with no `Content-Length` at all - hyper refuses one for 204, and adding
/// one anyway would put a length on a response defined to have no body.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_content_response_is_drained_and_carries_no_length() {
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let payload = b"Status: 204 No Content\r\nX-Marker: seen\r\n\r\n".to_vec();
    let fake_task = tokio::spawn(run_fake_fcgi(fcgi_listener, payload, captured));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (router, _docroot) = streaming_router();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let (status, headers) = client_get_headers(proxy_addr, "app.test", "/ping").await;
    assert_eq!(status, 204);
    assert_eq!(headers.get("x-marker").unwrap(), "seen");
    assert!(headers.get("content-length").is_none());
    assert!(headers.get("transfer-encoding").is_none());

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, proxy_task).await;
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, fake_task).await;
}

/// PHP is free to answer before it has read STDIN - a 419 or a 401 on a large
/// upload. Cutting the request writer off at END_REQUEST would leave hyper with
/// a part-read request body, and hyper responds to that by closing the client's
/// read side, which the browser reports as a reset instead of showing the
/// response. The writer therefore keeps draining after END_REQUEST, and the
/// discriminator is that the client can still read its body to completion.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn upload_rejected_before_stdin_is_read_still_reaches_the_client() {
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let (gate_tx, gate_rx) = tokio::sync::mpsc::channel::<()>(8);
    let records = vec![
        (
            RECORD_STDOUT,
            b"Status: 419 Page Expired\r\nContent-Type: text/plain\r\n\r\ntoken expired".to_vec(),
        ),
        (RECORD_END_REQUEST, END_REQUEST_BODY.to_vec()),
    ];
    let fake_task = tokio::spawn(run_fake_fcgi_staged(
        fcgi_listener,
        records,
        gate_rx,
        StagedOptions {
            respond_before_stdin: true,
            never_read_stdin: true,
            ..StagedOptions::default()
        },
    ));

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (router, _docroot) = streaming_router();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(StaticResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
        }),
    );

    let upload = Bytes::from(vec![b'u'; 32 * 1024 * 1024]);
    let exchange = async move {
        let stream = TcpStream::connect(proxy_addr).await.unwrap();
        let io = TokioIo::new(stream);
        let (mut sender, conn) =
            hyper::client::conn::http1::handshake::<_, http_body_util::Full<Bytes>>(io)
                .await
                .unwrap();
        let conn_task = tokio::spawn(async move { conn.await.is_ok() });
        let req = Request::builder()
            .method("POST")
            .uri("/upload")
            .header("Host", "app.test")
            .body(http_body_util::Full::new(upload))
            .unwrap();
        let resp = sender.send_request(req).await.unwrap();
        assert_eq!(resp.status().as_u16(), 419);
        gate_tx.send(()).await.unwrap();
        let body = resp
            .into_body()
            .collect()
            .await
            .map(http_body_util::Collected::to_bytes);
        let alive = tokio::time::timeout(std::time::Duration::from_millis(400), conn_task)
            .await
            .is_err();
        drop(sender);
        (body, alive)
    };

    let (body, reusable) = tokio::time::timeout(std::time::Duration::from_secs(30), exchange)
        .await
        .expect("the exchange must not stall");
    assert_eq!(
        body.expect("the client must be able to read the whole response"),
        Bytes::from_static(b"token expired")
    );
    assert!(
        reusable,
        "the client connection was closed under an upload still in flight: the \
         request writer was cut off at END_REQUEST, leaving hyper with a part-read \
         request body, and hyper answers that by closing the read side"
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, proxy_task).await;
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, fake_task).await;
}

// ─── Site-process admission gate ────────────────────────────────────

type MakeAdmission = Box<dyn Fn() -> yerd_proxy::Admission + Send + Sync>;

/// A resolver whose `admit` answers with whatever `make` builds, recording
/// every [`yerd_proxy::AdmitRequest`] it sees.
struct AdmitResolver {
    backend: Backend,
    make: MakeAdmission,
    seen: std::sync::Mutex<Vec<yerd_proxy::AdmitRequest>>,
}

impl AdmitResolver {
    fn new(backend: Backend, make: MakeAdmission) -> Arc<Self> {
        Arc::new(Self {
            backend,
            make,
            seen: std::sync::Mutex::new(Vec::new()),
        })
    }

    fn seen(&self) -> Vec<yerd_proxy::AdmitRequest> {
        self.seen.lock().unwrap().clone()
    }
}

#[async_trait]
impl BackendResolver for AdmitResolver {
    async fn backend_for(&self, _site: &Site) -> Result<Backend, ProxyError> {
        Ok(self.backend.clone())
    }

    async fn admit(
        &self,
        _site: &Site,
        request: yerd_proxy::AdmitRequest,
    ) -> yerd_proxy::Admission {
        self.seen.lock().unwrap().push(request);
        (self.make)()
    }

    async fn gate_log(&self, _site: &Site) -> Option<Vec<String>> {
        Some(vec!["\u{1b}[32mCompiling\u{1b}[0m app".to_owned()])
    }
}

/// Counts drops, standing in for the daemon's lease guard.
struct DropCounter(Arc<std::sync::atomic::AtomicUsize>);

impl Drop for DropCounter {
    fn drop(&mut self) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

fn warming() -> MakeAdmission {
    Box::new(|| yerd_proxy::Admission::WarmingUp {
        retry_after: std::time::Duration::from_secs(2),
    })
}

fn failed() -> MakeAdmission {
    Box::new(|| yerd_proxy::Admission::Failed {
        process: "vite".to_owned(),
        message: "exited with 1".to_owned(),
        log_tail: vec!["Error: <boom>".to_owned()],
        retry_after: std::time::Duration::from_secs(10),
    })
}

async fn gated_request(
    addr: SocketAddr,
    method: &str,
    host: &str,
    path: &str,
    accept: &str,
) -> (u16, hyper::HeaderMap, String) {
    gated_request_with(addr, method, host, path, accept, &[]).await
}

async fn gated_request_with(
    addr: SocketAddr,
    method: &str,
    host: &str,
    path: &str,
    accept: &str,
    extra: &[(&str, &str)],
) -> (u16, hyper::HeaderMap, String) {
    let stream = TcpStream::connect(addr).await.unwrap();
    let (mut sender, conn) =
        hyper::client::conn::http1::handshake::<_, Empty<Bytes>>(TokioIo::new(stream))
            .await
            .unwrap();
    tokio::spawn(async move {
        let _ = conn.await;
    });
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("Host", host)
        .header("Accept", accept);
    for (name, value) in extra {
        builder = builder.header(*name, *value);
    }
    let req = builder.body(Empty::<Bytes>::new()).unwrap();
    let resp = sender.send_request(req).await.unwrap();
    let status = resp.status().as_u16();
    let headers = resp.headers().clone();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

fn cached_site_router(docroot: &std::path::Path) -> SiteRouter {
    router_with_headers(
        docroot,
        vec![
            header("Cache-Control", "public, max-age=600"),
            header("X-Site", "yes"),
        ],
    )
}

/// A navigation during warm-up gets the self-refreshing loading page as a
/// `503`, with the site's headers applied but `Cache-Control: no-store` winning
/// over the site's own `Cache-Control`. The backend is never reached.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gate_warming_navigation_gets_loading_page_and_no_store() {
    let docroot = tempfile::tempdir().unwrap();
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let resolver = AdmitResolver::new(unreachable_backend(), warming());
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        cached_site_router(docroot.path()),
        resolver.clone(),
    );

    let (status, headers, body) = gated_request(
        proxy_addr,
        "GET",
        "portal.test",
        "/",
        "text/html,application/xhtml+xml",
    )
    .await;
    assert_eq!(status, 503);
    assert_single_header(&headers, "retry-after", "2");
    assert_single_header(&headers, "cache-control", "no-store");
    assert_single_header(&headers, "x-site", "yes");
    assert_single_header(&headers, "content-type", "text/html; charset=utf-8");
    assert!(body.contains("http-equiv=\"refresh\""), "{body}");
    assert!(body.contains("portal.test"), "{body}");
    assert_eq!(
        resolver.seen(),
        vec![yerd_proxy::AdmitRequest {
            origin: yerd_core::site_process::RequestOrigin::Local,
            navigation: true,
        }]
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// The loading page's output fetch is answered by the proxy itself with the
/// resolver's lines, ANSI-stripped and never cached, without asking for
/// admission, and the local loading page offers the output panel.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gate_log_fetch_is_answered_without_admission() {
    let docroot = tempfile::tempdir().unwrap();
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let resolver = AdmitResolver::new(unreachable_backend(), warming());
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        cached_site_router(docroot.path()),
        resolver.clone(),
    );

    let (status, headers, body) = gated_request_with(
        proxy_addr,
        "GET",
        "portal.test",
        "/",
        "*/*",
        &[("X-Yerd-Gate-Log", "1")],
    )
    .await;
    assert_eq!(status, 200);
    assert_single_header(&headers, "cache-control", "no-store");
    assert_single_header(&headers, "content-type", "text/plain; charset=utf-8");
    assert_eq!(body, "Compiling app\n");
    assert!(resolver.seen().is_empty());

    let (_, _, page) = gated_request(proxy_addr, "GET", "portal.test", "/", "text/html").await;
    assert!(page.contains("id=\"output\""), "{page}");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// A non-navigation during warm-up (an API call, a POST) gets a short text
/// `503` with `Retry-After`, never the HTML loading page.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gate_warming_api_request_gets_text_503() {
    let docroot = tempfile::tempdir().unwrap();
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let resolver = AdmitResolver::new(unreachable_backend(), warming());
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        cached_site_router(docroot.path()),
        resolver.clone(),
    );

    for (method, accept) in [("GET", "application/json"), ("POST", "text/html")] {
        let (status, headers, body) =
            gated_request(proxy_addr, method, "portal.test", "/api", accept).await;
        assert_eq!(status, 503, "{method}");
        assert_single_header(&headers, "retry-after", "2");
        assert_single_header(&headers, "cache-control", "no-store");
        assert_single_header(&headers, "content-type", "text/plain; charset=utf-8");
        assert!(!body.contains("<html"), "{body}");
        assert!(body.contains("starting"), "{body}");
    }
    assert!(resolver.seen().iter().all(|r| !r.navigation));

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// A local request to a site whose processes failed sees the process name,
/// message and escaped log tail, as HTML for a navigation and text otherwise,
/// and the failure is never cacheable.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gate_failed_local_request_shows_details_and_no_store() {
    let docroot = tempfile::tempdir().unwrap();
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let resolver = AdmitResolver::new(unreachable_backend(), failed());
    let (tx_shutdown, proxy_task) =
        spawn_route_proxy(proxy_listener, cached_site_router(docroot.path()), resolver);

    let (status, headers, body) =
        gated_request(proxy_addr, "GET", "portal.test", "/", "text/html").await;
    assert_eq!(status, 503);
    assert_single_header(&headers, "retry-after", "10");
    assert_single_header(&headers, "cache-control", "no-store");
    assert!(body.contains("<code>vite</code>"), "{body}");
    assert!(body.contains("Error: &lt;boom&gt;"), "{body}");

    let (status, headers, body) =
        gated_request(proxy_addr, "GET", "portal.test", "/x", "application/json").await;
    assert_eq!(status, 503);
    assert_single_header(&headers, "cache-control", "no-store");
    assert_eq!(
        body,
        "Site process vite failed to start: exited with 1\nError: <boom>\n"
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// A loopback request carrying a forwarding header came through a user-run
/// tunnel agent (`ngrok http 80`), so it is classified as `Tunnel` and its
/// failure response carries neither the process name nor the log tail.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gate_failed_loopback_request_with_forwarding_header_hides_details() {
    let docroot = tempfile::tempdir().unwrap();
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let resolver = AdmitResolver::new(unreachable_backend(), failed());
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        cached_site_router(docroot.path()),
        resolver.clone(),
    );

    for (header, accept) in [
        ("X-Forwarded-For", "text/html"),
        ("X-Forwarded-For", "application/json"),
        ("ngrok-skip-browser-warning", "text/html"),
    ] {
        let (status, headers, body) = gated_request_with(
            proxy_addr,
            "GET",
            "portal.test",
            "/",
            accept,
            &[(header, "203.0.113.9")],
        )
        .await;
        assert_eq!(status, 503, "{header}");
        assert_single_header(&headers, "cache-control", "no-store");
        let markup = body
            .rsplit_once("</style>")
            .map_or(body.as_str(), |(_, rest)| rest);
        for secret in ["vite", "boom", "exited with 1"] {
            assert!(!markup.contains(secret), "{header} {accept}: {markup}");
        }
    }
    assert!(resolver
        .seen()
        .iter()
        .all(|r| r.origin == yerd_core::site_process::RequestOrigin::Tunnel));
    assert_eq!(resolver.seen().len(), 3);

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// `Ready` serves the request normally, and the lease travelling with it is
/// released once the request is done.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gate_ready_reaches_backend_and_releases_lease() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("index.php"), b"<?php").unwrap();
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nwarm".to_vec(),
        Arc::new(tokio::sync::Mutex::new(HashMap::new())),
    ));
    let drops = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counter = drops.clone();
    let resolver = AdmitResolver::new(
        Backend::PhpFpmTcp { addr: fcgi_addr },
        Box::new(move || {
            yerd_proxy::Admission::Ready(Some(yerd_proxy::ActivityLease::new(DropCounter(
                counter.clone(),
            ))))
        }),
    );
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (tx_shutdown, proxy_task) =
        spawn_route_proxy(proxy_listener, cached_site_router(docroot.path()), resolver);

    let (status, headers, body) =
        gated_request(proxy_addr, "GET", "portal.test", "/", "text/html").await;
    assert_eq!(status, 200);
    assert_eq!(body, "warm");
    assert_single_header(&headers, "cache-control", "public, max-age=600");
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        while drops.load(std::sync::atomic::Ordering::SeqCst) == 0 {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the lease is released after the request");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    let _ = fake_task.await;
}

/// The loading page's poll is answered by the proxy itself once the site is
/// ready (`204`, `x-yerd-gate: ready`), so it never reaches the app or the
/// Insights tap, while a poll during warm-up still gets the `503`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gate_poll_is_answered_by_the_proxy_once_ready() {
    let docroot = tempfile::tempdir().unwrap();
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let ready = AdmitResolver::new(
        unreachable_backend(),
        Box::new(|| yerd_proxy::Admission::Ready(None)),
    );
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        cached_site_router(docroot.path()),
        ready.clone(),
    );
    let (status, headers, body) = gated_request_with(
        proxy_addr,
        "HEAD",
        "portal.test",
        "/",
        "*/*",
        &[("X-Yerd-Gate-Poll", "1")],
    )
    .await;
    assert_eq!(status, 204);
    assert_single_header(&headers, "x-yerd-gate", "ready");
    assert_single_header(&headers, "cache-control", "no-store");
    assert!(body.is_empty());
    assert_eq!(ready.seen().len(), 1);
    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;

    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let resolver = AdmitResolver::new(unreachable_backend(), warming());
    let (tx_shutdown, proxy_task) =
        spawn_route_proxy(proxy_listener, cached_site_router(docroot.path()), resolver);
    let (status, headers, _) = gated_request_with(
        proxy_addr,
        "HEAD",
        "portal.test",
        "/",
        "*/*",
        &[("X-Yerd-Gate-Poll", "1")],
    )
    .await;
    assert_eq!(status, 503);
    assert_single_header(&headers, "x-yerd-gate", "starting");
    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// A request matching a path-prefix proxy rule passes the gate too: while the
/// site warms up it gets the `503`, not a forward to the upstream.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gate_applies_to_proxy_rule_requests() {
    let docroot = tempfile::tempdir().unwrap();
    let mut router = router_with_route_rules(docroot.path(), vec![]);
    router.set_proxy_rules(
        "portal",
        vec![yerd_core::ProxyRule::new(
            "/api",
            yerd_core::UpstreamTarget::from_url_str("http://127.0.0.1:1").unwrap(),
        )
        .unwrap()],
    );
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let resolver = AdmitResolver::new(unreachable_backend(), warming());
    let (tx_shutdown, proxy_task) = spawn_route_proxy(proxy_listener, router, resolver.clone());

    let (status, headers, _) = gated_request(
        proxy_addr,
        "GET",
        "portal.test",
        "/api/x",
        "application/json",
    )
    .await;
    assert_eq!(status, 503);
    assert_single_header(&headers, "cache-control", "no-store");
    assert_eq!(resolver.seen().len(), 1);

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

// ─── Insights request tap ───────────────────────────────────────────

/// Resolver that hands the proxy an Insights [`RequestTap`].
struct TapResolver {
    backend: Backend,
    tap: Arc<RequestTap>,
}

#[async_trait]
impl BackendResolver for TapResolver {
    async fn backend_for(&self, _site: &Site) -> Result<Backend, ProxyError> {
        Ok(self.backend.clone())
    }

    fn request_tap(&self) -> Option<&RequestTap> {
        Some(&self.tap)
    }
}

/// How the tap is configured for one test.
struct TapSetup {
    enabled: bool,
    capture: bool,
}

fn configured_tap(setup: &TapSetup) -> (Arc<RequestTap>, tokio::sync::mpsc::Receiver<TapMessage>) {
    let (tap, rx) = RequestTap::new(16, 0xfeed_face_cafe_beef);
    if setup.enabled {
        tap.set_enabled_sites(["app".to_owned()]);
    }
    tap.set_port(9912);
    tap.set_capture(setup.capture);
    tap.set_bound(true);
    tap.set_features("dumps,queries");
    (tap, rx)
}

/// Drive one request for `app.test` through a fake FPM with the tap wired in,
/// returning the response status, the params FPM saw, and the tap receiver.
async fn tapped_request(
    setup: &TapSetup,
    method: &str,
    path: &str,
) -> (
    u16,
    Vec<u8>,
    HashMap<String, String>,
    tokio::sync::mpsc::Receiver<TapMessage>,
) {
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fcgi_addr = fcgi_listener.local_addr().unwrap();
    let captured = Arc::new(tokio::sync::Mutex::new(HashMap::new()));
    let fake_task = tokio::spawn(run_fake_fcgi(
        fcgi_listener,
        b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nhello".to_vec(),
        captured.clone(),
    ));

    let (tap, rx) = configured_tap(setup);
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (router, _docroot) = streaming_router();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(TapResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
            tap,
        }),
    );

    let resp = tokio::time::timeout(
        HARNESS_TIMEOUT,
        client_request_streaming(proxy_addr, "app.test", method, path),
    )
    .await
    .unwrap();
    let status = resp.status().as_u16();
    let body = resp
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec();
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, fake_task).await;
    let params = captured.lock().await.clone();

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, proxy_task).await;
    (status, body, params, rx)
}

fn trace_params_seen(params: &HashMap<String, String>) -> Vec<&str> {
    let mut names: Vec<&str> = params
        .keys()
        .map(String::as_str)
        .filter(|k| k.starts_with("YERD_TRACE_"))
        .collect();
    names.sort_unstable();
    names
}

async fn next_sample(rx: &mut tokio::sync::mpsc::Receiver<TapMessage>) -> ProxySample {
    match tokio::time::timeout(HARNESS_TIMEOUT, rx.recv()).await {
        Ok(Some(TapMessage::Sample(sample))) => sample,
        other => panic!("expected a proxy sample, got {other:?}"),
    }
}

async fn assert_no_message(rx: &mut tokio::sync::mpsc::Receiver<TapMessage>) {
    let next = tokio::time::timeout(NO_EOF_WINDOW, rx.recv()).await;
    assert!(
        matches!(next, Err(_) | Ok(None)),
        "expected no tap message, got {next:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn insights_not_enabled_sends_no_params_and_no_sample() {
    let setup = TapSetup {
        enabled: false,
        capture: true,
    };
    let (status, body, params, mut rx) = tapped_request(&setup, "GET", "/foo").await;
    assert_eq!(status, 200);
    assert_eq!(body, b"hello");
    assert!(params.contains_key("REQUEST_METHOD"));
    assert!(trace_params_seen(&params).is_empty());
    assert_no_message(&mut rx).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn insights_ignores_boost_paths() {
    let setup = TapSetup {
        enabled: true,
        capture: true,
    };
    let (status, body, params, mut rx) =
        tapped_request(&setup, "POST", "/_boost/browser-logs?x=1").await;
    assert_eq!(status, 200);
    assert_eq!(body, b"hello");
    assert!(params.contains_key("REQUEST_METHOD"));
    assert!(trace_params_seen(&params).is_empty());
    assert_no_message(&mut rx).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn insights_records_boost_look_alike() {
    let setup = TapSetup {
        enabled: true,
        capture: true,
    };
    let (status, _body, params, mut rx) = tapped_request(&setup, "GET", "/_boosted").await;
    assert_eq!(status, 200);
    assert!(!trace_params_seen(&params).is_empty());
    let sample = next_sample(&mut rx).await;
    assert_eq!(sample.path, "/_boosted");
    assert!(sample.traced);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn insights_enabled_sends_trace_params_and_one_sample() {
    let setup = TapSetup {
        enabled: true,
        capture: true,
    };
    let (status, body, params, mut rx) = tapped_request(&setup, "GET", "/foo?bar=1").await;
    assert_eq!(status, 200);
    assert_eq!(body, b"hello");
    assert_eq!(
        trace_params_seen(&params),
        [
            "YERD_TRACE_FEATURES",
            "YERD_TRACE_ID",
            "YERD_TRACE_PORT",
            "YERD_TRACE_SITE"
        ]
    );
    let id = params.get("YERD_TRACE_ID").unwrap();
    assert_eq!(id.len(), 32);
    assert!(id.starts_with("feedfacecafebeef"));
    assert_eq!(
        params.get("YERD_TRACE_PORT").map(String::as_str),
        Some("9912")
    );
    assert_eq!(
        params.get("YERD_TRACE_SITE").map(String::as_str),
        Some("app")
    );
    assert_eq!(
        params.get("YERD_TRACE_FEATURES").map(String::as_str),
        Some("dumps,queries")
    );

    let sample = next_sample(&mut rx).await;
    assert_eq!(&sample.id, id);
    assert_eq!(sample.site, "app");
    assert_eq!(sample.php, "8.3");
    assert_eq!(sample.method, "GET");
    assert_eq!(sample.path, "/foo?bar=1");
    assert_eq!(sample.script, None);
    assert_eq!(sample.status, 200);
    assert_eq!(sample.bytes, 5);
    assert_eq!(sample.content_type.as_deref(), Some("text/plain"));
    assert!(sample.duration_us > 0);
    assert!(sample.start_us > 0);
    assert!(sample.traced);
    assert!(!sample.aborted);
    assert!(!sample.proxy_error);
    assert_no_message(&mut rx).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn insights_enabled_with_capture_off_is_timing_only() {
    let setup = TapSetup {
        enabled: true,
        capture: false,
    };
    let (status, _body, params, mut rx) = tapped_request(&setup, "GET", "/foo").await;
    assert_eq!(status, 200);
    assert!(trace_params_seen(&params).is_empty());
    let sample = next_sample(&mut rx).await;
    assert!(!sample.traced);
    assert_eq!(sample.status, 200);
    assert_eq!(sample.bytes, 5);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn insights_head_on_enabled_site_is_a_completed_sample() {
    let setup = TapSetup {
        enabled: true,
        capture: true,
    };
    let (status, body, _params, mut rx) = tapped_request(&setup, "HEAD", "/").await;
    assert_eq!(status, 200);
    assert!(body.is_empty());
    let sample = next_sample(&mut rx).await;
    assert_eq!(sample.method, "HEAD");
    assert_eq!(sample.status, 200);
    assert_eq!(sample.bytes, 0);
    assert!(!sample.aborted);
    assert!(!sample.proxy_error);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn insights_static_file_on_enabled_site_sends_one_static_message() {
    let (router, docroot) = streaming_router();
    std::fs::write(docroot.path().join("app.css"), b"body{}").unwrap();
    let (tap, mut rx) = configured_tap(&TapSetup {
        enabled: true,
        capture: true,
    });
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(TapResolver {
            backend: unreachable_backend(),
            tap,
        }),
    );

    let (status, _content_type, body) =
        client_get_response(proxy_addr, "app.test", "/app.css").await;
    assert_eq!(status, 200);
    assert_eq!(body, b"body{}");
    match tokio::time::timeout(HARNESS_TIMEOUT, rx.recv()).await {
        Ok(Some(TapMessage::Static { site, ts_ms })) => {
            assert_eq!(site, "app");
            assert!(ts_ms > 0);
        }
        other => panic!("expected a static message, got {other:?}"),
    }
    assert_no_message(&mut rx).await;

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, proxy_task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn insights_unreachable_fpm_sends_an_untraced_proxy_error_sample() {
    let (router, _docroot) = streaming_router();
    let (tap, mut rx) = configured_tap(&TapSetup {
        enabled: true,
        capture: true,
    });
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        router,
        Arc::new(TapResolver {
            backend: unreachable_backend(),
            tap,
        }),
    );

    let status = client_get_status(proxy_addr, "app.test", "/checkout").await;
    assert!(status >= 500, "got {status}");
    let sample = next_sample(&mut rx).await;
    assert_eq!(sample.status, 500);
    assert_eq!(sample.path, "/checkout");
    assert!(sample.proxy_error);
    assert!(!sample.traced);
    assert_no_message(&mut rx).await;

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(HARNESS_TIMEOUT, proxy_task).await;
}

// ─── App sites (Laravel Rust): forward to a loopback port ──────────

/// A resolver that reports every site as an app on `port` (or a PHP site when
/// `port` is `None`), with an FPM backend nothing listens on.
struct AppResolver {
    port: Option<u16>,
}

#[async_trait]
impl BackendResolver for AppResolver {
    async fn backend_for(&self, _site: &Site) -> Result<Backend, ProxyError> {
        Ok(unreachable_backend())
    }

    async fn app_port(&self, _site: &Site) -> Option<u16> {
        self.port
    }
}

/// An app on a loopback port that records each request head and answers
/// `200 app`, or `101` and then echoes bytes for an upgrade request.
async fn spawn_app_upstream() -> (u16, Arc<tokio::sync::Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let heads = Arc::new(tokio::sync::Mutex::new(Vec::new()));
    let seen = heads.clone();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            tokio::spawn(serve_app_connection(stream, seen.clone()));
        }
    });
    (port, heads)
}

async fn serve_app_connection(mut stream: TcpStream, seen: Arc<tokio::sync::Mutex<Vec<String>>>) {
    let Some(buf) = read_request_head(&mut stream).await else {
        return;
    };
    let head = String::from_utf8_lossy(&buf).to_ascii_lowercase();
    let upgrade = head.contains("upgrade: websocket");
    seen.lock().await.push(head);
    if upgrade {
        let resp =
            "HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\r\n";
        let _ = stream.write_all(resp.as_bytes()).await;
        echo_until_closed(&mut stream).await;
    } else {
        let resp = "HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\napp";
        let _ = stream.write_all(resp.as_bytes()).await;
        let _ = stream.shutdown().await;
    }
}

async fn read_request_head(stream: &mut TcpStream) -> Option<Vec<u8>> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        match stream.read(&mut chunk).await {
            Ok(0) | Err(_) => return None,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    }
    Some(buf)
}

async fn echo_until_closed(stream: &mut TcpStream) {
    let mut chunk = [0u8; 1024];
    while let Ok(n) = stream.read(&mut chunk).await {
        if n == 0 || stream.write_all(&chunk[..n]).await.is_err() {
            break;
        }
    }
}

/// A loopback port nothing listens on, picked below the OS ephemeral range
/// (Linux 32768+, macOS 49152+). A port from `bind(":0")` is ephemeral, so once
/// its listener drops, another test's listener or outbound connection can take
/// it while this test still expects it closed.
fn closed_port() -> u16 {
    let start = 20_000 + (std::process::id() % 5_000) as u16;
    (start..30_000)
        .find(|port| std::net::TcpListener::bind(("127.0.0.1", *port)).is_ok())
        .unwrap()
}

fn app_router(docroot: &std::path::Path) -> SiteRouter {
    router_with_headers(docroot, vec![header("X-Site", "yes")])
}

/// A request to an app site reaches the app with `Host` intact, Yerd's own
/// `X-Forwarded-*` values, and none of the client's `Forwarded`,
/// `X-Forwarded-Port` or `X-Forwarded-Prefix`. The site's headers still apply.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn app_site_request_reaches_the_app_with_forwarding_headers() {
    let docroot = tempfile::tempdir().unwrap();
    let (port, heads) = spawn_app_upstream().await;
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        app_router(docroot.path()),
        Arc::new(AppResolver { port: Some(port) }),
    );

    let (status, headers, body) = gated_request_with(
        proxy_addr,
        "GET",
        "portal.test",
        "/dashboard",
        "text/html",
        &[
            ("Forwarded", "for=203.0.113.7;proto=https"),
            ("X-Forwarded-Port", "443"),
            ("X-Forwarded-Prefix", "/evil"),
            ("X-Forwarded-For", "203.0.113.7"),
        ],
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body, "app");
    assert_single_header(&headers, "x-site", "yes");
    let heads = heads.lock().await.clone();
    assert_eq!(heads.len(), 1);
    let head = &heads[0];
    assert!(head.starts_with("get /dashboard http/1.1\r\n"), "{head}");
    assert!(head.contains("\r\nhost: portal.test\r\n"), "{head}");
    assert!(head.contains("\r\nx-forwarded-proto: http\r\n"), "{head}");
    assert!(
        head.contains("\r\nx-forwarded-host: portal.test\r\n"),
        "{head}"
    );
    assert!(
        head.contains("\r\nx-forwarded-for: 127.0.0.1\r\n"),
        "{head}"
    );
    assert!(!head.contains("\r\nforwarded:"), "{head}");
    assert!(!head.contains("x-forwarded-port"), "{head}");
    assert!(!head.contains("x-forwarded-prefix"), "{head}");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// A client's `Connection` header can't nominate Yerd's forwarding headers as
/// hop-by-hop and so strip them before the app sees them.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn app_site_keeps_forwarding_headers_a_client_nominates_as_hop_by_hop() {
    let docroot = tempfile::tempdir().unwrap();
    let (port, heads) = spawn_app_upstream().await;
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        app_router(docroot.path()),
        Arc::new(AppResolver { port: Some(port) }),
    );

    let (status, _, _) = gated_request_with(
        proxy_addr,
        "GET",
        "portal.test",
        "/",
        "text/html",
        &[(
            "Connection",
            "x-forwarded-for, x-forwarded-proto, x-forwarded-host",
        )],
    )
    .await;
    assert_eq!(status, 200);
    let heads = heads.lock().await.clone();
    let head = &heads[0];
    assert!(head.contains("\r\nx-forwarded-proto: http\r\n"), "{head}");
    assert!(
        head.contains("\r\nx-forwarded-for: 127.0.0.1\r\n"),
        "{head}"
    );
    assert!(
        head.contains("\r\nx-forwarded-host: portal.test\r\n"),
        "{head}"
    );

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// A WebSocket upgrade to an app site round-trips bytes through the app.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn app_site_websocket_upgrade_round_trips() {
    let docroot = tempfile::tempdir().unwrap();
    let (port, _heads) = spawn_app_upstream().await;
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        app_router(docroot.path()),
        Arc::new(AppResolver { port: Some(port) }),
    );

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
        .uri("/ws")
        .header("Host", "portal.test")
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket")
        .body(Empty::<Bytes>::new())
        .unwrap();
    let resp = sender.send_request(req).await.unwrap();
    assert_eq!(resp.status().as_u16(), 101);
    let upgraded = hyper::upgrade::on(resp).await.unwrap();
    let mut io = TokioIo::new(upgraded);
    io.write_all(b"ping").await.unwrap();
    let mut echoed = [0u8; 4];
    tokio::time::timeout(
        std::time::Duration::from_secs(5),
        io.read_exact(&mut echoed),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(&echoed, b"ping");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// Nothing listening on the app's port gives the loading page to a navigation
/// and a short text `503` to anything else, never a `502`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn app_site_refused_connection_shows_the_loading_page() {
    let docroot = tempfile::tempdir().unwrap();
    let port = closed_port();
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        app_router(docroot.path()),
        Arc::new(AppResolver { port: Some(port) }),
    );

    let (status, headers, body) =
        gated_request(proxy_addr, "GET", "portal.test", "/", "text/html").await;
    assert_eq!(status, 503);
    assert_single_header(&headers, "x-yerd-gate", "starting");
    assert_single_header(&headers, "retry-after", "2");
    assert_single_header(&headers, "cache-control", "no-store");
    assert_single_header(&headers, "content-type", "text/html; charset=utf-8");
    assert!(body.contains("http-equiv=\"refresh\""), "{body}");

    let (status, headers, body) =
        gated_request(proxy_addr, "GET", "portal.test", "/api", "application/json").await;
    assert_eq!(status, 503);
    assert_single_header(&headers, "x-yerd-gate", "starting");
    assert_single_header(&headers, "retry-after", "2");
    assert_single_header(&headers, "content-type", "text/plain; charset=utf-8");
    assert!(!body.contains("<html"), "{body}");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}

/// The loading page's poll probes the app's port: `503 starting` while it is
/// closed, the proxy's own `204` once something listens.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn app_site_gate_poll_follows_the_port() {
    let docroot = tempfile::tempdir().unwrap();
    let closed = closed_port();
    let (open, heads) = spawn_app_upstream().await;
    for (port, want_status, want_gate) in [(closed, 503, "starting"), (open, 204, "ready")] {
        let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let proxy_addr = proxy_listener.local_addr().unwrap();
        let (tx_shutdown, proxy_task) = spawn_route_proxy(
            proxy_listener,
            app_router(docroot.path()),
            Arc::new(AppResolver { port: Some(port) }),
        );
        let (status, headers, _) = gated_request_with(
            proxy_addr,
            "HEAD",
            "portal.test",
            "/",
            "text/html",
            &[("X-Yerd-Gate-Poll", "1")],
        )
        .await;
        assert_eq!(status, want_status, "port {port}");
        assert_single_header(&headers, "x-yerd-gate", want_gate);
        let _ = tx_shutdown.send(());
        let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
    }
    assert!(heads.lock().await.is_empty(), "the poll is never forwarded");
}

/// A resolver reporting no app port keeps serving the site as before: a static
/// file comes straight from disk.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn site_without_app_port_is_served_as_before() {
    let docroot = tempfile::tempdir().unwrap();
    std::fs::write(docroot.path().join("hello.txt"), b"static").unwrap();
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let proxy_addr = proxy_listener.local_addr().unwrap();
    let (tx_shutdown, proxy_task) = spawn_route_proxy(
        proxy_listener,
        app_router(docroot.path()),
        Arc::new(AppResolver { port: None }),
    );

    let (status, _, body) =
        gated_request(proxy_addr, "GET", "portal.test", "/hello.txt", "*/*").await;
    assert_eq!(status, 200);
    assert_eq!(body, "static");

    let _ = tx_shutdown.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), proxy_task).await;
}
