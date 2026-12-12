//! `BackendResolver` impl driving `yerd_php::PhpManager::ensure`.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::{Mutex, RwLock};

use yerd_php::{io::FastCgiProbe, PhpManager, SystemClock, TokioProcessSpawner};
use yerd_proxy::{Backend, BackendResolver, ProxyError, RequestTap};

/// Concrete `PhpManager` shape the daemon uses everywhere.
pub type DaemonPhpManager = PhpManager<TokioProcessSpawner, SystemClock, FastCgiProbe>;

/// Translates a routed `&Site` into a `Backend` by ensuring the matching
/// FPM pool is alive.
pub struct DaemonBackendResolver {
    /// Mutex-wrapped supervisor; the lock is held only for the duration
    /// of `ensure`, which has a fast-path for already-running pools.
    pub php_manager: Arc<Mutex<DaemonPhpManager>>,
    /// Mirrors [`crate::state::DaemonState::wordpress_sites`] - supplies the
    /// runtime `is_wordpress` fact to [`yerd_core::Site::uses_front_controller`]
    /// so a site's front-controller default is resolved correctly (WordPress,
    /// any layout, defaults to direct script execution).
    pub wordpress_sites: Arc<RwLock<HashMap<String, bool>>>,
    /// The daemon state, for the site-process admission gate.
    pub state: Arc<crate::state::DaemonState>,
    /// The Insights request tap (see [`crate::insights::Insights::tap`]),
    /// handed to the proxy through [`BackendResolver::request_tap`].
    pub tap: Arc<RequestTap>,
}

impl DaemonBackendResolver {
    /// Ensure the FPM pool of `php` is running and return its backend.
    /// `label` names the requester in a resolver error.
    async fn fpm_backend(
        &self,
        php: yerd_core::PhpVersion,
        label: &str,
    ) -> Result<Backend, ProxyError> {
        let (listen, master) = {
            let mut mgr = self.php_manager.lock().await;
            let listen = mgr
                .ensure(php)
                .await
                .map_err(|e| ProxyError::BackendResolver {
                    host: label.to_owned(),
                    source: Box::new(e),
                })?;
            (listen, mgr.master_pid(php))
        };
        if let Some(pid) = master {
            self.state
                .insights
                .observe_pool(&php.to_string(), pid)
                .await;
        }
        match listen {
            yerd_php::Listen::UnixSocket(p) => Ok(Backend::PhpFpm { socket: p }),
            yerd_php::Listen::TcpLoopback(a) => Ok(Backend::PhpFpmTcp { addr: a }),
        }
    }
}

#[async_trait]
impl BackendResolver for DaemonBackendResolver {
    async fn backend_for(&self, site: &yerd_core::Site) -> Result<Backend, ProxyError> {
        if let Some(framework) = crate::laravel_app::framework_of(&self.state, site.name()).await {
            return Err(ProxyError::BackendResolver {
                host: site.name().to_owned(),
                source: Box::new(std::io::Error::other(format!(
                    "this {} site has no port assigned yet",
                    framework.label()
                ))),
            });
        }
        self.fpm_backend(site.php(), site.name()).await
    }

    async fn web_tool_backend(&self, php: yerd_core::PhpVersion) -> Result<Backend, ProxyError> {
        self.fpm_backend(php, "web tool").await
    }

    async fn allows_direct_script_execution(&self, site: &yerd_core::Site) -> bool {
        let is_wordpress = self.is_wordpress(site).await;
        !site.uses_front_controller(is_wordpress)
    }

    async fn admit(
        &self,
        site: &yerd_core::Site,
        request: yerd_proxy::AdmitRequest,
    ) -> yerd_proxy::Admission {
        self.state
            .site_processes
            .admit(&self.state, site.name(), request)
            .await
    }

    async fn gate_log(&self, site: &yerd_core::Site) -> Option<Vec<String>> {
        self.state
            .site_processes
            .gate_log(&self.state, site.name())
            .await
    }

    async fn app_port(&self, site: &yerd_core::Site) -> Option<u16> {
        self.state.app_ports.read().await.get(site.name()).copied()
    }

    async fn is_wordpress(&self, site: &yerd_core::Site) -> bool {
        self.wordpress_sites
            .read()
            .await
            .get(site.name())
            .copied()
            .unwrap_or(false)
    }

    fn request_tap(&self) -> Option<&RequestTap> {
        Some(&self.tap)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use yerd_core::{PhpVersion, Site};

    fn resolver(wordpress_sites: HashMap<String, bool>) -> DaemonBackendResolver {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(crate::test_support::state_in(tmp.path()));
        DaemonBackendResolver {
            php_manager: state.php_manager.clone(),
            wordpress_sites: Arc::new(RwLock::new(wordpress_sites)),
            tap: state.insights.tap.clone(),
            state,
        }
    }

    fn site(name: &str, subpath: &str, front_controller: Option<bool>) -> Site {
        let mut s = Site::parked(name, "/srv/site", PhpVersion::new(8, 3)).unwrap();
        s.set_web_subpath(subpath);
        s.set_front_controller(front_controller);
        s
    }

    #[tokio::test]
    async fn subdir_framework_funnels_but_root_served_executes_directly() {
        let r = resolver(HashMap::new());
        assert!(
            !r.allows_direct_script_execution(&site("app", "public", None))
                .await
        );
        assert!(
            r.allows_direct_script_execution(&site("plain", "", None))
                .await
        );
    }

    #[tokio::test]
    async fn wordpress_in_subdir_still_executes_directly() {
        let wp = resolver(HashMap::from([("blog".to_owned(), true)]));
        assert!(
            wp.allows_direct_script_execution(&site("blog", "web", None))
                .await
        );
    }

    #[tokio::test]
    async fn is_wordpress_reflects_the_cached_detection() {
        let r = resolver(HashMap::from([
            ("blog".to_owned(), true),
            ("shop".to_owned(), false),
        ]));
        assert!(r.is_wordpress(&site("blog", "", None)).await);
        assert!(!r.is_wordpress(&site("shop", "", None)).await);
        assert!(!r.is_wordpress(&site("other", "", None)).await);
    }

    #[tokio::test]
    async fn app_port_reads_the_app_port_map() {
        let r = resolver(HashMap::new());
        r.state
            .app_ports
            .write()
            .await
            .insert("rusty".to_owned(), 8100);
        r.state
            .app_ports
            .write()
            .await
            .insert("shop".to_owned(), 8101);
        assert_eq!(r.app_port(&site("rusty", "", None)).await, Some(8100));
        assert_eq!(r.app_port(&site("shop", "", None)).await, Some(8101));
        assert_eq!(r.app_port(&site("plain", "", None)).await, None);
    }

    #[tokio::test]
    async fn a_laravel_rust_site_without_a_port_never_reaches_fpm() {
        let r = resolver(HashMap::new());
        r.state
            .framework_sites
            .write()
            .await
            .insert("rusty".to_owned(), yerd_core::SiteFramework::LaravelRust);
        let err = r.backend_for(&site("rusty", "", None)).await.unwrap_err();
        assert!(
            format!("{err} {:?}", std::error::Error::source(&err)).contains("no port assigned"),
            "{err:?}"
        );
        assert!(r
            .state
            .php_manager
            .lock()
            .await
            .master_pid(PhpVersion::new(8, 3))
            .is_none());
    }

    #[tokio::test]
    async fn a_laravel_go_site_without_a_port_never_reaches_fpm() {
        let r = resolver(HashMap::new());
        r.state
            .framework_sites
            .write()
            .await
            .insert("shop".to_owned(), yerd_core::SiteFramework::LaravelGo);
        let err = r.backend_for(&site("shop", "", None)).await.unwrap_err();
        let text = format!("{err} {:?}", std::error::Error::source(&err));
        assert!(
            text.contains("this Laravel Go site has no port assigned"),
            "{err:?}"
        );
        assert!(r
            .state
            .php_manager
            .lock()
            .await
            .master_pid(PhpVersion::new(8, 3))
            .is_none());
    }

    #[tokio::test]
    async fn explicit_override_beats_the_detected_default() {
        let r = resolver(HashMap::new());
        assert!(
            !r.allows_direct_script_execution(&site("a", "", Some(true)))
                .await
        );
        assert!(
            r.allows_direct_script_execution(&site("b", "public", Some(false)))
                .await
        );
    }
}
