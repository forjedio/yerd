//! Web tool integration test: drive `ProxyServer::serve` with a daemon-owned
//! web tool in the router, a fake FastCGI listener, a fake resolver and a fake
//! token consumer. Asserts that a web tool is served only to local browsers,
//! always through its entry script, ahead of the HTTP→HTTPS redirect, and that
//! a one-click login token is consumed once, on `GET`, for its scope only.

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
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicUsize, Ordering};
use std::sync::Arc;

use async_trait::async_trait;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::Request;
use hyper_util::rt::TokioIo;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{oneshot, Mutex};

use yerd_core::{
    Domain, PhpVersion, RouterConfig, Site, SiteRouter, Tld, WebTool, WebToolBackend, WebToolKind,
};
use yerd_proxy::{
    Backend, BackendResolver, HttpsBinding, LoginTokenConsumer, ProxyClientTls, ProxyError,
    ProxyServer,
};

const ENTRY: &str = "/data/web-tools/adminer/index.php";
const SCOPE: &str = "web-tool:adminer";
const PAYLOAD: &str =
    r#"{"driver":"server","server":"127.0.0.1:3306","username":"root","db":"app"}"#;

type Calls = Arc<Mutex<Vec<HashMap<String, String>>>>;

fn test_client_tls() -> Arc<ProxyClientTls> {
    let local = ProxyClientTls::no_verify_config().unwrap();
    let public = ProxyClientTls::no_verify_config().unwrap();
    Arc::new(ProxyClientTls::new(local, public))
}

#[derive(Debug)]
struct StubCertStore;
impl yerd_proxy::CertStore for StubCertStore {
    fn certified_key(&self, _: &str) -> Option<Arc<rustls::sign::CertifiedKey>> {
        None
    }
}

struct FakeResolver {
    fpm: SocketAddr,
    web_tool_fails: bool,
}

#[async_trait]
impl BackendResolver for FakeResolver {
    async fn backend_for(&self, _site: &Site) -> Result<Backend, ProxyError> {
        Ok(Backend::PhpFpmTcp { addr: self.fpm })
    }

    async fn web_tool_backend(&self, php: PhpVersion) -> Result<Backend, ProxyError> {
        if self.web_tool_fails {
            return Err(ProxyError::BackendResolver {
                host: format!("php {php}"),
                source: "php not installed".into(),
            });
        }
        Ok(Backend::PhpFpmTcp { addr: self.fpm })
    }
}

/// Accepts `token` for `scope` once. Counts every presentation, so a test can
/// prove a request never reached the consumer.
struct OneShotToken {
    scope: &'static str,
    calls: AtomicUsize,
    used: AtomicBool,
}

impl OneShotToken {
    fn new(scope: &'static str) -> Self {
        Self {
            scope,
            calls: AtomicUsize::new(0),
            used: AtomicBool::new(false),
        }
    }
}

impl LoginTokenConsumer for OneShotToken {
    fn consume(&self, site: &str, token: &str) -> Option<String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.used.swap(true, Ordering::SeqCst) {
            return None;
        }
        (site == self.scope && token == "tok").then(|| PAYLOAD.to_owned())
    }
}

async fn run_fake_fcgi(listener: TcpListener, calls: Calls) {
    while let Ok((mut conn, _)) = listener.accept().await {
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
            if record_type == 4 {
                params_buf.extend_from_slice(&content);
            } else if record_type == 5 && content.is_empty() {
                break;
            }
        }
        calls.lock().await.push(decode_params(&params_buf));
        let payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom-php";
        write_record(&mut conn, 6, payload).await;
        write_record(&mut conn, 6, &[]).await;
        write_record(&mut conn, 3, &[0, 0, 0, 0, 0, 0, 0, 0]).await;
        let _ = conn.shutdown().await;
    }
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

fn adminer_tool() -> WebTool {
    WebTool::new(
        WebToolKind::Adminer,
        WebToolKind::Adminer.default_domain(),
        WebToolBackend::Php {
            entry: PathBuf::from(ENTRY),
            php: PhpVersion::new(8, 4),
        },
    )
}

/// A running proxy (HTTP listener with an HTTPS binding, so the HTTP→HTTPS
/// redirect is armed) plus its fake FastCGI backend.
struct Harness {
    addr: SocketAddr,
    calls: Calls,
    tokens: Arc<OneShotToken>,
    shutdown: Option<oneshot::Sender<()>>,
    task: tokio::task::JoinHandle<()>,
}

impl Harness {
    async fn stop(mut self) {
        if let Some(tx) = self.shutdown.take() {
            let _ = tx.send(());
        }
        let _ = tokio::time::timeout(std::time::Duration::from_secs(5), &mut self.task).await;
    }

    async fn calls(&self) -> Vec<HashMap<String, String>> {
        self.calls.lock().await.clone()
    }
}

struct Setup {
    site: Option<Site>,
    token_scope: &'static str,
    web_tool_fails: bool,
}

impl Setup {
    fn new() -> Self {
        Self {
            site: None,
            token_scope: SCOPE,
            web_tool_fails: false,
        }
    }

    async fn start(self) -> Harness {
        let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let fpm = fcgi_listener.local_addr().unwrap();
        let calls: Calls = Arc::new(Mutex::new(Vec::new()));
        tokio::spawn(run_fake_fcgi(fcgi_listener, calls.clone()));

        let mut router = SiteRouter::new(RouterConfig::with_tld(Tld::new("test").unwrap()));
        if let Some(site) = self.site {
            router.insert(site).unwrap();
        }
        router.set_web_tools(vec![adminer_tool()]);
        let router = Arc::new(tokio::sync::RwLock::new(router));
        let resolver = Arc::new(FakeResolver {
            fpm,
            web_tool_fails: self.web_tool_fails,
        });
        let tokens = Arc::new(OneShotToken::new(self.token_scope));

        let http_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = http_listener.local_addr().unwrap();
        let https = HttpsBinding {
            listener: TcpListener::bind("127.0.0.1:0").await.unwrap(),
            public_port: Arc::new(AtomicU16::new(8443)),
            cert_store: Arc::new(StubCertStore),
        };
        let (tx, rx) = oneshot::channel::<()>();
        let served_tokens = tokens.clone();
        let task = tokio::spawn(async move {
            let _ = ProxyServer::serve(
                http_listener,
                Some(https),
                router,
                resolver,
                served_tokens,
                None,
                Arc::new(AtomicBool::new(true)),
                test_client_tls(),
                false,
                async move {
                    let _ = rx.await;
                },
            )
            .await;
        });
        Harness {
            addr,
            calls,
            tokens,
            shutdown: Some(tx),
            task,
        }
    }
}

struct Reply {
    status: u16,
    body: Vec<u8>,
}

async fn send(
    addr: SocketAddr,
    method: &str,
    host: &str,
    path: &str,
    headers: &[(&str, &str)],
) -> Reply {
    let stream = TcpStream::connect(addr).await.unwrap();
    let (mut sender, conn) =
        hyper::client::conn::http1::handshake::<_, Full<Bytes>>(TokioIo::new(stream))
            .await
            .unwrap();
    tokio::spawn(async move {
        let _ = conn.await;
    });
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("Host", host);
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let resp = sender
        .send_request(builder.body(Full::new(Bytes::new())).unwrap())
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
    Reply { status, body }
}

async fn get(addr: SocketAddr, path: &str) -> Reply {
    send(addr, "GET", "adminer.test", path, &[]).await
}

fn param<'a>(params: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    params.get(name).map(String::as_str)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn token_login_is_served_over_http_and_consumed_once() {
    let h = Setup::new().start().await;

    let reply = get(h.addr, "/?yerd_login_token=tok&x=1").await;
    assert_eq!(reply.status, 200, "served, not redirected to HTTPS");
    assert_eq!(reply.body, b"from-php");

    let second = get(h.addr, "/?yerd_login_token=tok&x=1").await;
    assert_eq!(second.status, 200);

    let calls = h.calls().await;
    assert_eq!(calls.len(), 2);
    let first = &calls[0];
    assert_eq!(param(first, "SCRIPT_FILENAME"), Some(ENTRY));
    assert_eq!(param(first, "YERD_WEB_TOOL_LOGIN"), Some(PAYLOAD));
    assert_eq!(param(first, "QUERY_STRING"), Some("x=1"));
    assert!(param(first, "PHP_VALUE").is_none());
    assert!(param(&calls[1], "YERD_WEB_TOOL_LOGIN").is_none());
    h.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn post_never_consumes_a_token() {
    let h = Setup::new().start().await;

    let reply = send(
        h.addr,
        "POST",
        "adminer.test",
        "/?yerd_login_token=tok",
        &[],
    )
    .await;
    assert_eq!(reply.status, 200);
    assert_eq!(h.tokens.calls.load(Ordering::SeqCst), 0);
    let calls = h.calls().await;
    assert!(param(&calls[0], "YERD_WEB_TOOL_LOGIN").is_none());
    h.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_token_for_another_scope_is_not_redeemed() {
    let mut setup = Setup::new();
    setup.token_scope = "adminer";
    let h = setup.start().await;

    let reply = get(h.addr, "/?yerd_login_token=tok").await;
    assert_eq!(reply.status, 200);
    assert_eq!(h.tokens.calls.load(Ordering::SeqCst), 1);
    let calls = h.calls().await;
    assert!(param(&calls[0], "YERD_WEB_TOOL_LOGIN").is_none());
    h.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_site_claiming_the_domain_is_served_instead() {
    let mut setup = Setup::new();
    setup.site = Some(
        Site::linked(
            "adminer",
            PathBuf::from("/srv/www/adminer"),
            PhpVersion::new(8, 3),
        )
        .unwrap(),
    );
    let h = setup.start().await;

    let reply = get(h.addr, "/?yerd_login_token=tok").await;
    assert_eq!(reply.status, 200);
    let calls = h.calls().await;
    assert_eq!(
        param(&calls[0], "SCRIPT_FILENAME"),
        Some("/srv/www/adminer/index.php")
    );
    assert!(param(&calls[0], "YERD_WEB_TOOL_LOGIN").is_none());
    assert_eq!(h.tokens.calls.load(Ordering::SeqCst), 0);
    h.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_resolver_is_a_503_naming_the_php_version() {
    let mut setup = Setup::new();
    setup.web_tool_fails = true;
    let h = setup.start().await;

    let reply = get(h.addr, "/?yerd_login_token=tok").await;
    assert_eq!(reply.status, 503);
    let body = String::from_utf8(reply.body).unwrap();
    assert!(body.contains("yerd install php 8.4"), "{body}");
    assert!(h.calls().await.is_empty());
    assert_eq!(h.tokens.calls.load(Ordering::SeqCst), 0);
    h.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_path_runs_the_entry_script() {
    let h = Setup::new().start().await;

    for path in ["/adminer-plugins.php", "/.env", "/static/app.css"] {
        let reply = get(h.addr, path).await;
        assert_eq!(reply.status, 200, "{path}");
    }
    let calls = h.calls().await;
    assert_eq!(calls.len(), 3);
    for (call, path) in calls
        .iter()
        .zip(["/adminer-plugins.php", "/.env", "/static/app.css"])
    {
        assert_eq!(param(call, "SCRIPT_FILENAME"), Some(ENTRY), "{path}");
        assert_eq!(param(call, "REQUEST_URI"), Some(path));
    }
    h.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_local_requests_without_forwarding_headers_are_served() {
    let cases: &[(&[(&str, &str)], u16)] = &[
        (&[], 200),
        (&[("X-Forwarded-For", "203.0.113.9")], 403),
        (&[("Cf-Connecting-Ip", "203.0.113.9")], 403),
    ];
    for (headers, want) in cases {
        let h = Setup::new().start().await;
        let reply = send(
            h.addr,
            "GET",
            "adminer.test",
            "/?yerd_login_token=tok",
            headers,
        )
        .await;
        assert_eq!(reply.status, *want, "{headers:?}");
        let fpm_calls = h.calls().await.len();
        if *want == 403 {
            assert_eq!(fpm_calls, 0, "{headers:?}");
            assert_eq!(h.tokens.calls.load(Ordering::SeqCst), 0, "{headers:?}");
        } else {
            assert_eq!(fpm_calls, 1, "{headers:?}");
        }
        h.stop().await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_moved_domain_is_the_only_one_served() {
    let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fpm = fcgi_listener.local_addr().unwrap();
    let calls: Calls = Arc::new(Mutex::new(Vec::new()));
    tokio::spawn(run_fake_fcgi(fcgi_listener, calls.clone()));

    let mut router = SiteRouter::new(RouterConfig::with_tld(Tld::new("test").unwrap()));
    router.set_web_tools(vec![WebTool::new(
        WebToolKind::Adminer,
        Domain::parse_subpart("db").unwrap(),
        WebToolBackend::Php {
            entry: PathBuf::from(ENTRY),
            php: PhpVersion::new(8, 4),
        },
    )]);
    let router = Arc::new(tokio::sync::RwLock::new(router));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = oneshot::channel::<()>();
    let task = tokio::spawn(async move {
        let _ = ProxyServer::serve::<_, StubCertStore, _, _>(
            listener,
            None,
            router,
            Arc::new(FakeResolver {
                fpm,
                web_tool_fails: false,
            }),
            Arc::new(OneShotToken::new(SCOPE)),
            None,
            Arc::new(AtomicBool::new(true)),
            test_client_tls(),
            false,
            async move {
                let _ = rx.await;
            },
        )
        .await;
    });

    assert_eq!(send(addr, "GET", "db.test", "/", &[]).await.status, 200);
    assert_eq!(
        send(addr, "GET", "adminer.test", "/", &[]).await.status,
        404
    );
    assert_eq!(calls.lock().await.len(), 1);

    let _ = tx.send(());
    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), task).await;
}
