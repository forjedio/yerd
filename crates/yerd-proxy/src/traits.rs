//! Trait seams injected by the daemon.
//!
//! `CertStore` is consulted per TLS handshake (synchronously, as rustls
//! requires). `BackendResolver` is consulted per request to map a routed
//! `&Site` to a concrete `Backend`. `LoginTokenConsumer` is consulted per
//! request to check a one-click login token (`WordPress` or a web tool). All
//! three keep
//! `yerd-proxy` free of direct dependencies on `yerd-tls`, `yerd-php`, and
//! `yerdd`'s concrete daemon state.

use std::sync::Arc;

use async_trait::async_trait;

use crate::admission::{Admission, AdmitRequest};
use crate::backend::Backend;
use crate::error::ProxyError;
use crate::insights::RequestTap;

/// SNI-keyed lookup of a rustls keypair.
///
/// Synchronous because rustls's [`rustls::server::ResolvesServerCert::resolve`]
/// is synchronous. Daemon impls are expected to hold the active cert
/// material in an in-memory map and refresh it out-of-band.
pub trait CertStore: std::fmt::Debug + Send + Sync + 'static {
    /// Return a usable [`rustls::sign::CertifiedKey`] for the given SNI
    /// host, or `None` to refuse the handshake.
    fn certified_key(&self, sni_host: &str) -> Option<Arc<rustls::sign::CertifiedKey>>;
}

/// Map a routed `&Site` to a concrete [`Backend`].
///
/// The daemon's impl typically calls
/// `yerd_php::PhpManager::ensure(site.php())` and translates the
/// returned `Listen` into a [`Backend`].
///
/// Implementer note: copy out the `Site` fields you need before any
/// `.await`, so the per-request closure doesn't have to hold the
/// `Arc<SiteRouter>` across an `.await` point.
#[async_trait]
pub trait BackendResolver: Send + Sync + 'static {
    /// Resolve. May return any [`ProxyError`] variant; the
    /// recommended one for foreign errors is
    /// [`ProxyError::BackendResolver`].
    async fn backend_for(&self, site: &yerd_core::Site) -> Result<Backend, ProxyError>;

    /// The FPM backend of PHP version `php`, for a daemon-owned web tool
    /// (see [`yerd_core::WebTool`]). Defaults to an error, so a resolver that
    /// does not override it never serves web tools.
    async fn web_tool_backend(&self, php: yerd_core::PhpVersion) -> Result<Backend, ProxyError> {
        Err(ProxyError::BackendResolver {
            host: format!("php {php}"),
            source: "web tools are not supported by this resolver".into(),
        })
    }

    /// Whether `site` allows [`crate::forward::script_file::resolve_script`]'s
    /// direct-real-file-execution policy - i.e. whether a request may execute
    /// any real, on-disk `.php` script it names (`wp-login.php`,
    /// `wp-admin/index.php`, ...) rather than always funnelling through the
    /// site root's `index.php`.
    ///
    /// `WordPress` needs this for its multiple front controllers; a framework
    /// with a single front controller (Laravel, plain PHP) does not, and
    /// leaving it enabled for those would make any stray script under the
    /// document root (a debug `phpinfo.php`, an old admin tool) directly
    /// URL-executable where it previously wasn't. Defaults to `false` so a
    /// resolver that doesn't override this stays on the safe, single-front-
    /// controller behavior.
    async fn allows_direct_script_execution(&self, site: &yerd_core::Site) -> bool {
        let _ = site;
        false
    }

    /// Whether `site` is a `WordPress` site. The tunnel listener uses this to
    /// add the public-URL `auto_prepend_file` override so `WordPress` builds
    /// links against the public host rather than the local one. Defaults to
    /// `false`.
    async fn is_wordpress(&self, site: &yerd_core::Site) -> bool {
        let _ = site;
        false
    }

    /// Whether `site` may be served now. Called before
    /// [`Self::backend_for`] and before a path-rule forward, on every
    /// listener (main, LAN and tunnel). The implementation does any waiting,
    /// such as holding a non-navigation request while the site's processes
    /// warm up, so the proxy itself applies no timeout. Defaults to
    /// [`Admission::Ready`] with no lease, for sites without processes.
    async fn admit(&self, site: &yerd_core::Site, request: AdmitRequest) -> Admission {
        let _ = (site, request);
        Admission::Ready(None)
    }

    /// The output of `site`'s processes from their current run, for the
    /// loading page's "Show output" panel. Only asked for local requests.
    /// `None` when the site has no processes. Defaults to `None`.
    async fn gate_log(&self, site: &yerd_core::Site) -> Option<Vec<String>> {
        let _ = site;
        None
    }

    /// The loopback port of the app that serves `site` itself, or `None` for
    /// a PHP site. A site with a port (a Laravel Rust site) is reverse-proxied
    /// to `127.0.0.1:<port>` and never reaches PHP. Defaults to `None`.
    async fn app_port(&self, site: &yerd_core::Site) -> Option<u16> {
        let _ = site;
        None
    }

    /// The Insights request tap, or `None` to record nothing. Synchronous
    /// and called once per site request, so an impl should return a stored
    /// reference. Defaults to `None`.
    fn request_tap(&self) -> Option<&RequestTap> {
        None
    }
}

/// Check and invalidate a one-click login token: a `WordPress` site's (the
/// "WP Admin" site action) or a web tool's (Adminer's "Open in Adminer").
///
/// Implementer note: `consume` must check and invalidate atomically (e.g. a
/// single locked remove-and-compare), so a token can never be consumed twice
/// even under concurrent requests for the same token.
pub trait LoginTokenConsumer: Send + Sync + 'static {
    /// `Some(payload)` if `token` is currently valid for the scope `site` -
    /// unexpired, matching, and not already consumed. `site` is the token's
    /// scope: a site name, or a web tool's
    /// [`token_scope`](yerd_core::WebToolKind::token_scope). `payload` is the
    /// opaque value chosen at mint time, since the daemon's config isn't
    /// reachable from here: for `WordPress` the configured admin's login to
    /// sign in as, or `""` if none was configured (see
    /// `mint_wordpress_login_token`), and for a web tool its login payload.
    /// `None` on any invalid/expired/wrong-scope presentation. Always consumes
    /// the token (removes it from the pending set) regardless of outcome, so
    /// a token is never checked more than once.
    fn consume(&self, site: &str, token: &str) -> Option<String>;
}
