//! HTTP/HTTPS reverse proxy for Yerd's `*.test` traffic.
//!
//! Hand-rolled on hyper + tokio-rustls: it terminates TLS using the local CA's
//! cert store and forwards each routed request to its site backend (PHP-FPM
//! over FastCGI).

#![forbid(unsafe_code)]
// Domain shorthand like `FastCGI`, `FrankenPHP`, `BEGIN_REQUEST`, etc. is
// pervasive in proxy docs; backticking every occurrence adds noise.
#![allow(clippy::doc_markdown)]

pub mod admission;
pub mod backend;
pub mod client_tls;
pub mod error;
pub mod forward;
pub mod insights;
pub mod pure;
pub mod server;
pub mod tls;
pub mod traits;

pub use admission::{ActivityLease, Admission, AdmitRequest};
pub use backend::Backend;
pub use client_tls::ProxyClientTls;
pub use error::ProxyError;
pub use insights::{ProxySample, RecordingBody, RequestTap, TapMessage};
pub use server::{
    HttpsBinding, LanSiteBinding, ProxyServer, SharedRouter, SharedTunnelRoutes, TunnelBinding,
    TunnelRoute,
};
pub use traits::{BackendResolver, CertStore, LoginTokenConsumer};

// Compile-time guard: ProxyError must stay Send+Sync+'static so it can
// cross hyper service boundaries and tokio::spawn sites cleanly.
const _: () = {
    const fn assert_send_sync_static<T: Send + Sync + 'static>() {}
    assert_send_sync_static::<ProxyError>();
};
