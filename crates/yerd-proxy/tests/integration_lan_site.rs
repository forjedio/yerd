//! Per-site LAN listener integration test: drive `ProxyServer::serve_lan_site`
//! against a fake FastCGI listener and a hyper client. Asserts that the one
//! site is served for an IP-literal `Host` or its own name and refused for any
//! other, that the real `Host` reaches PHP and any upstream, that a request is
//! presented as plain HTTP, and that stopping the listener drops idle
//! keep-alive connections.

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
use tokio::sync::{oneshot, Mutex};

use yerd_core::{PhpVersion, RouterConfig, Site, SiteRouter, Tld};
use yerd_proxy::{
    Backend, BackendResolver, LanSiteBinding, ProxyClientTls, ProxyError, ProxyServer,
};

const LAN_HOST: &str = "192.168.1.42:7400";
const PREPEND: &str = "/data/wordpress-public-url-prepend.php";

type Params = Arc<Mutex<HashMap<String, String>>>;

fn test_client_tls() -> Arc<ProxyClientTls> {
    let local = ProxyClientTls::no_verify_config().unwrap();
    let public = ProxyClientTls::no_verify_config().unwrap();
    Arc::new(ProxyClientTls::new(local, public))
}

struct TestResolver {
    backend: Backend,
    wordpress: bool,
    app_port: Option<u16>,
}

#[async_trait]
impl BackendResolver for TestResolver {
    async fn backend_for(&self, _site: &Site) -> Result<Backend, ProxyError> {
        Ok(self.backend.clone())
    }

    async fn allows_direct_script_execution(&self, _site: &Site) -> bool {
        self.wordpress
    }

    async fn is_wordpress(&self, _site: &Site) -> bool {
        self.wordpress
    }

    async fn app_port(&self, _site: &Site) -> Option<u16> {
        self.app_port
    }
}

async fn run_fake_fcgi(listener: TcpListener, captured: Params) {
    let Ok((mut conn, _)) = listener.accept().await else {
        return;
    };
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
    *captured.lock().await = decode_params(&params_buf);
    let payload = b"Status: 200 OK\r\nContent-Type: text/plain\r\n\r\nfrom-php";
    write_record(&mut conn, 6, payload).await;
    write_record(&mut conn, 6, &[]).await;
    write_record(&mut conn, 3, &[0, 0, 0, 0, 0, 0, 0, 0]).await;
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

struct Harness {
    addr: SocketAddr,
    captured: Params,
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
}

struct Setup {
    site: Site,
    serve: String,
    wordpress: bool,
    prepend: Option<PathBuf>,
    app_port: Option<u16>,
}

impl Setup {
    fn new(site: Site) -> Self {
        let serve = site.name().to_owned();
        Self {
            site,
            serve,
            wordpress: false,
            prepend: Some(PathBuf::from(PREPEND)),
            app_port: None,
        }
    }

    async fn start(self) -> Harness {
        let fcgi_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let fcgi_addr = fcgi_listener.local_addr().unwrap();
        let captured: Params = Arc::new(Mutex::new(HashMap::new()));
        tokio::spawn(run_fake_fcgi(fcgi_listener, captured.clone()));

        let mut router = SiteRouter::new(RouterConfig::with_tld(Tld::new("test").unwrap()));
        router.insert(self.site).unwrap();
        let router = Arc::new(tokio::sync::RwLock::new(router));
        let resolver = Arc::new(TestResolver {
            backend: Backend::PhpFpmTcp { addr: fcgi_addr },
            wordpress: self.wordpress,
            app_port: self.app_port,
        });

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let binding = LanSiteBinding {
            listener,
            site: self.serve,
            public_url_prepend: self.prepend,
        };
        let (tx, rx) = oneshot::channel::<()>();
        let task = tokio::spawn(async move {
            let _ = ProxyServer::serve_lan_site(
                binding,
                router,
                resolver,
                Arc::new(AtomicBool::new(true)),
                test_client_tls(),
                async move {
                    let _ = rx.await;
                },
            )
            .await;
        });
        Harness {
            addr,
            captured,
            shutdown: Some(tx),
            task,
        }
    }
}

fn site(name: &str) -> Site {
    Site::linked(
        name,
        PathBuf::from(format!("/srv/www/{name}")),
        PhpVersion::new(8, 3),
    )
    .unwrap()
}

struct Reply {
    status: u16,
    body: Vec<u8>,
}

async fn get(addr: SocketAddr, host: Option<&str>, path: &str) -> Reply {
    let stream = TcpStream::connect(addr).await.unwrap();
    let (mut sender, conn) =
        hyper::client::conn::http1::handshake::<_, Empty<Bytes>>(TokioIo::new(stream))
            .await
            .unwrap();
    tokio::spawn(async move {
        let _ = conn.await;
    });
    let mut builder = Request::builder().method("GET").uri(path);
    if let Some(host) = host {
        builder = builder.header("Host", host);
    }
    let resp = sender
        .send_request(builder.body(Empty::<Bytes>::new()).unwrap())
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

fn param<'a>(params: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    params.get(name).map(String::as_str)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lan_ip_host_reaches_the_site_as_plain_http_with_the_real_host() {
    let h = Setup::new(site("shop")).start().await;

    let reply = get(h.addr, Some(LAN_HOST), "/cart?x=1").await;

    assert_eq!(reply.status, 200);
    assert_eq!(reply.body, b"from-php");
    let params = h.captured.lock().await.clone();
    assert_eq!(param(&params, "HTTP_HOST"), Some(LAN_HOST));
    assert_eq!(
        param(&params, "SCRIPT_FILENAME").map(|s| s.starts_with("/srv/www/shop")),
        Some(true)
    );
    assert!(param(&params, "HTTPS").is_none());
    assert_eq!(
        param(&params, "SERVER_PORT"),
        Some(h.addr.port().to_string().as_str())
    );
    assert_eq!(param(&params, "REQUEST_URI"), Some("/cart?x=1"));
    assert!(param(&params, "PHP_VALUE").is_none());
    h.stop().await;
}

/// A DNS-rebinding page can only send its own hostname, so a `Host` that is
/// neither an IP literal nor one of the site's names is refused before PHP.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn foreign_host_is_421_and_never_reaches_php() {
    let h = Setup::new(site("shop")).start().await;

    let port = h.addr.port();
    let reply = get(h.addr, Some(&format!("attacker.example:{port}")), "/").await;

    assert_eq!(reply.status, 421);
    assert!(h.captured.lock().await.is_empty(), "PHP is never reached");
    h.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn own_test_name_and_ip_literals_are_served() {
    for host in ["shop.test:7400", "127.0.0.1:7400", "[::1]:7400"] {
        let h = Setup::new(site("shop")).start().await;
        let reply = get(h.addr, Some(host), "/").await;
        assert_eq!(reply.status, 200, "{host}");
        let params = h.captured.lock().await.clone();
        assert_eq!(param(&params, "HTTP_HOST"), Some(host), "{host}");
        h.stop().await;
    }
    let h = Setup::new(site("shop")).start().await;
    let other = get(h.addr, Some("blog.test:7400"), "/").await;
    assert_eq!(other.status, 421, "another site's name");
    h.stop().await;
}

/// Closing the site drops a device's idle keep-alive connection, so it can't
/// keep sending requests after `yerd lan close` returns.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stopping_the_listener_closes_keep_alive_connections() {
    let h = Setup::new(site("shop")).start().await;
    let stream = TcpStream::connect(h.addr).await.unwrap();
    let (mut sender, conn) =
        hyper::client::conn::http1::handshake::<_, Empty<Bytes>>(TokioIo::new(stream))
            .await
            .unwrap();
    let conn = tokio::spawn(conn);
    let request = || {
        Request::builder()
            .method("GET")
            .uri("/")
            .header("Host", LAN_HOST)
            .body(Empty::<Bytes>::new())
            .unwrap()
    };
    let first = sender.send_request(request()).await.unwrap();
    assert_eq!(first.status(), 200);
    let _ = first.into_body().collect().await.unwrap();

    h.stop().await;

    let closed = tokio::time::timeout(std::time::Duration::from_secs(5), conn).await;
    assert!(closed.is_ok(), "the server closed the idle connection");
    assert!(sender.send_request(request()).await.is_err());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_host_is_400() {
    let h = Setup::new(site("shop")).start().await;

    let reply = get(h.addr, None, "/").await;

    assert_eq!(reply.status, 400);
    h.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vanished_site_is_404() {
    let mut setup = Setup::new(site("shop"));
    setup.serve = "gone".to_owned();
    let h = setup.start().await;

    let reply = get(h.addr, Some(LAN_HOST), "/").await;

    assert_eq!(reply.status, 404);
    h.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wordpress_site_gets_its_lan_url_as_the_public_url() {
    let mut setup = Setup::new(site("blog"));
    setup.wordpress = true;
    let h = setup.start().await;

    let reply = get(h.addr, Some(LAN_HOST), "/wp-admin/?yerd_login_token=tok").await;

    assert_eq!(reply.status, 200);
    let params = h.captured.lock().await.clone();
    assert_eq!(
        param(&params, "PHP_VALUE"),
        Some("auto_prepend_file=/data/wordpress-public-url-prepend.php")
    );
    assert_eq!(
        param(&params, "YERD_PUBLIC_URL"),
        Some("http://192.168.1.42:7400")
    );
    assert_eq!(param(&params, "QUERY_STRING"), Some("yerd_login_token=tok"));
    assert!(param(&params, "YERD_LOGIN_USER").is_none());
    h.stop().await;
}

/// An app site (Laravel Rust or Go) is forwarded to its loopback port with the
/// device's `Host` kept and the `X-Forwarded-*` headers describing plain HTTP.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn app_site_is_forwarded_with_the_real_host_and_forwarded_headers() {
    let app = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = app.local_addr().unwrap().port();
    let head: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let seen = head.clone();
    tokio::spawn(async move {
        let Ok((mut stream, _)) = app.accept().await else {
            return;
        };
        let mut buf = Vec::new();
        let mut chunk = [0u8; 1024];
        while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
        }
        *seen.lock().await = String::from_utf8_lossy(&buf).to_ascii_lowercase();
        let resp = "HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\napp";
        let _ = stream.write_all(resp.as_bytes()).await;
        let _ = stream.shutdown().await;
    });
    let mut setup = Setup::new(site("api"));
    setup.app_port = Some(port);
    let h = setup.start().await;

    let reply = get(h.addr, Some(LAN_HOST), "/hello").await;

    assert_eq!(reply.status, 200);
    assert_eq!(reply.body, b"app");
    let head = head.lock().await.clone();
    assert!(head.contains("\r\nhost: 192.168.1.42:7400\r\n"), "{head}");
    assert!(
        head.contains("\r\nx-forwarded-host: 192.168.1.42:7400\r\n"),
        "{head}"
    );
    assert!(head.contains("\r\nx-forwarded-proto: http\r\n"), "{head}");
    assert!(
        head.contains("\r\nx-forwarded-for: 127.0.0.1\r\n"),
        "{head}"
    );
    assert!(h.captured.lock().await.is_empty(), "PHP is never reached");
    h.stop().await;
}
