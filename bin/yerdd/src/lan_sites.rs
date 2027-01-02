//! Sites opened on the LAN (`yerd lan open`): one listener per site on its own
//! port, so a device that can't resolve `.test` still reaches it at
//! `http://<lan-ip>:<port>`.
//!
//! The ports live in config (`[lan_ports]`); this module keeps the running
//! listeners in step with them. A site is served only while LAN mode is up in
//! this daemon ([`DaemonState::lan_ip`] is set, which needs LAN mode on at
//! startup), and every connection passes the same private-range peer filter
//! as the main listeners. The ports are unprivileged, so the daemon binds them
//! itself on `0.0.0.0` on both macOS and Linux: no forwarder or elevation is
//! involved, and PHP sees the device's real address.
//!
//! [`reconcile`] runs after every config commit that can add, remove or move
//! a site, and once at startup through [`install`].

use std::collections::{BTreeMap, HashMap};
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, Weak};
use std::time::Duration;

use tokio::sync::{oneshot, watch, Mutex};
use yerd_config::Config;
use yerd_core::{Site, SiteRouter};
use yerd_i18n::tr;
use yerd_ipc::{LanSite, LanWarning, Request, Response};

use crate::backend_resolver::DaemonBackendResolver;
use crate::state::DaemonState;

/// How long [`reconcile`] waits for a stopped listener to release its port.
const STOP_TIMEOUT: Duration = Duration::from_secs(2);

/// The Vite config files that mark a site as using Vite.
const VITE_CONFIGS: [&str; 6] = [
    "vite.config.js",
    "vite.config.ts",
    "vite.config.mjs",
    "vite.config.mts",
    "vite.config.cjs",
    "vite.config.cts",
];

/// The running per-site LAN listeners, keyed by site name.
#[derive(Default)]
pub struct LanListeners {
    spawn: OnceLock<SpawnCtx>,
    running: Mutex<HashMap<String, Running>>,
    ports: std::sync::RwLock<BTreeMap<String, u16>>,
}

impl LanListeners {
    /// The LAN port of routed site `name`, as of the last [`reconcile`], so
    /// `ListSites` can report it without taking the config mutex.
    pub(crate) fn port_of(&self, name: &str) -> Option<u16> {
        self.ports
            .read()
            .ok()
            .and_then(|ports| ports.get(name).copied())
    }
}

/// What a listener needs that only exists once the daemon is running, set by
/// [`install`]. The state is held weakly so it doesn't keep itself alive.
struct SpawnCtx {
    state: Weak<DaemonState>,
    client_tls: Arc<yerd_proxy::ProxyClientTls>,
    public_url_prepend: Option<PathBuf>,
    shutdown: watch::Receiver<bool>,
}

struct Running {
    port: u16,
    stop: oneshot::Sender<()>,
    task: tokio::task::JoinHandle<()>,
}

/// Each routed site's LAN port from `cfg`, by site name. A port whose site is
/// not routed right now (a parked folder that is gone) is left out.
pub(crate) fn desired_ports(cfg: &Config, router: &SiteRouter) -> BTreeMap<String, u16> {
    router
        .iter()
        .filter_map(|site| {
            let (linked, key) = crate::mutate::site_rule_key(router, site.name())?;
            let map = if linked {
                &cfg.lan_ports.linked
            } else {
                &cfg.lan_ports.parked
            };
            map.get(&key).map(|port| (site.name().to_owned(), *port))
        })
        .collect()
}

/// Give [`reconcile`] what it needs to start listeners, then start the ones
/// config asks for. Called once the daemon's state is shared.
pub(crate) async fn install(
    state: &Arc<DaemonState>,
    client_tls: Arc<yerd_proxy::ProxyClientTls>,
    public_url_prepend: Option<PathBuf>,
    shutdown: watch::Receiver<bool>,
) {
    let _ = state.lan_listeners.spawn.set(SpawnCtx {
        state: Arc::downgrade(state),
        client_tls,
        public_url_prepend,
        shutdown,
    });
    reconcile(state).await;
}

/// Start, stop or move listeners so exactly the sites with a LAN port are
/// served, each on its port. Does nothing but stop listeners while LAN mode is
/// down. A port that fails to bind is logged and retried on the next call.
///
/// The config is read while the `running` lock is held, so two overlapping
/// calls apply in order and a stale snapshot can't restart a listener that a
/// later call (a `yerd lan close`) has already stopped.
pub(crate) async fn reconcile(state: &DaemonState) {
    let mut running = state.lan_listeners.running.lock().await;
    let configured = {
        let cfg = state.config.lock().await;
        let router = state.router.read().await;
        desired_ports(&cfg, &router)
    };
    if let Ok(mut ports) = state.lan_listeners.ports.write() {
        ports.clone_from(&configured);
    }
    let desired = if state.lan_ip.is_some() {
        configured
    } else {
        BTreeMap::new()
    };
    let outdated: Vec<String> = running
        .iter()
        .filter(|(name, r)| desired.get(*name) != Some(&r.port))
        .map(|(name, _)| name.clone())
        .collect();
    for name in outdated {
        if let Some(r) = running.remove(&name) {
            stop(r).await;
            tracing::info!(site = %name, "stopped serving site on the LAN");
        }
    }
    let Some(ctx) = state.lan_listeners.spawn.get() else {
        return;
    };
    for (name, port) in desired {
        if running.contains_key(&name) {
            continue;
        }
        match start(ctx, &name, port).await {
            Ok(r) => {
                tracing::info!(site = %name, port, "serving site on the LAN");
                running.insert(name, r);
            }
            Err(e) => {
                tracing::warn!(site = %name, port, error = %e, "couldn't bind the site's LAN port");
            }
        }
    }
}

async fn stop(r: Running) {
    let _ = r.stop.send(());
    let _ = tokio::time::timeout(STOP_TIMEOUT, r.task).await;
}

async fn start(ctx: &SpawnCtx, site: &str, port: u16) -> std::io::Result<Running> {
    let Some(state) = ctx.state.upgrade() else {
        return Err(std::io::Error::other("daemon is shutting down"));
    };
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await?;
    let resolver = Arc::new(DaemonBackendResolver {
        php_manager: state.php_manager.clone(),
        wordpress_sites: state.wordpress_sites.clone(),
        state: state.clone(),
        tap: state.insights.tap.clone(),
    });
    let binding = yerd_proxy::LanSiteBinding {
        listener,
        site: site.to_owned(),
        public_url_prepend: ctx.public_url_prepend.clone(),
    };
    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    let mut shutdown = ctx.shutdown.clone();
    let router = state.router.clone();
    let symlink_protection = state.symlink_protection.clone();
    let client_tls = ctx.client_tls.clone();
    let site_name = site.to_owned();
    let task = tokio::spawn(async move {
        let stopped = async move {
            tokio::select! {
                _ = stop_rx => {}
                _ = shutdown.changed() => {}
            }
        };
        if let Err(e) = yerd_proxy::ProxyServer::serve_lan_site(
            binding,
            router,
            resolver,
            symlink_protection,
            client_tls,
            stopped,
        )
        .await
        {
            tracing::warn!(site = %site_name, error = %e, "LAN site listener failed");
        }
    });
    Ok(Running {
        port,
        stop: stop_tx,
        task,
    })
}

/// Reasons `site` may not work from another device: `.env` URL settings that
/// point at a `.{tld}` host, and a Vite config (its dev server stays on the
/// host's loopback). An unreadable `.env` adds nothing.
async fn warnings(root: &Path, tld: &str) -> Vec<LanWarning> {
    let mut out: Vec<LanWarning> = match tokio::fs::read_to_string(root.join(".env")).await {
        Ok(env) => yerd_core::lan::local_url_keys(&env, tld)
            .into_iter()
            .map(|key| LanWarning::LocalEnvUrl {
                key: key.to_owned(),
            })
            .collect(),
        Err(_) => Vec::new(),
    };
    for name in VITE_CONFIGS {
        if tokio::fs::try_exists(root.join(name))
            .await
            .unwrap_or(false)
        {
            out.push(LanWarning::Vite);
            break;
        }
    }
    out
}

/// The wire view of `site` open on `port`.
async fn describe(state: &DaemonState, site: &Site, port: u16, tld: &str) -> LanSite {
    let listening = state
        .lan_listeners
        .running
        .lock()
        .await
        .get(site.name())
        .is_some_and(|r| r.port == port);
    LanSite {
        site: site.name().to_owned(),
        port,
        url: state.lan_ip.map(|ip| yerd_core::lan::site_url(ip, port)),
        listening,
        warnings: warnings(site.document_root(), tld).await,
    }
}

/// `SetSiteLan`: save the change through the shared mutation path, bring the
/// listeners in step, and describe the site when it was opened.
pub(crate) async fn set_site_lan(req: Request, state: &DaemonState) -> Response {
    let (asked, open) = match &req {
        Request::SetSiteLan { site, open } => (site.clone(), *open),
        _ => {
            return Response::Error {
                code: yerd_ipc::ErrorCode::Internal,
                message: tr!(state.lang(), "daemon-mutate-unsupported-request"),
            }
        }
    };
    let site = crate::mutate::routed_site_name(&*state.router.read().await, &asked)
        .unwrap_or_else(|| asked.to_ascii_lowercase());
    match crate::ipc_server::handle_mutation(req, state).await {
        Response::Ok => {}
        other => return other,
    }
    if !open {
        return Response::Ok;
    }
    let (port, tld) = {
        let cfg = state.config.lock().await;
        let router = state.router.read().await;
        (
            desired_ports(&cfg, &router).get(&site).copied(),
            cfg.tld.as_str().to_owned(),
        )
    };
    let routed = state.router.read().await.get(&site).cloned();
    match (routed, port) {
        (Some(routed), Some(port)) => Response::LanSite {
            site: describe(state, &routed, port, &tld).await,
        },
        _ => Response::Error {
            code: yerd_ipc::ErrorCode::NotFound,
            message: tr!(state.lang(), "daemon-mutate-no-site", name = site),
        },
    }
}

/// `ListLanSites`: every routed site with a LAN port, by name.
pub(crate) async fn list(state: &DaemonState) -> Response {
    let (ports, tld) = {
        let cfg = state.config.lock().await;
        let router = state.router.read().await;
        (desired_ports(&cfg, &router), cfg.tld.as_str().to_owned())
    };
    let mut sites = Vec::with_capacity(ports.len());
    for (name, port) in ports {
        let routed = state.router.read().await.get(&name).cloned();
        if let Some(routed) = routed {
            sites.push(describe(state, &routed, port, &tld).await);
        }
    }
    Response::LanSites {
        active: state.lan_ip.is_some(),
        running: state.lan_mode,
        sites,
    }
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
    use yerd_core::{PhpVersion, RouterConfig, Tld};

    fn router(linked: &[&str], parked: &[&str]) -> SiteRouter {
        let mut r = SiteRouter::new(RouterConfig::with_tld(Tld::new("test").unwrap()));
        for &name in linked {
            r.insert(Site::linked(name, format!("/linked/{name}"), PhpVersion::new(8, 3)).unwrap())
                .unwrap();
        }
        for &name in parked {
            r.insert(Site::parked(name, format!("/parked/{name}"), PhpVersion::new(8, 3)).unwrap())
                .unwrap();
        }
        r
    }

    #[test]
    fn desired_ports_maps_linked_and_parked_entries_to_routed_sites() {
        let r = router(&["api"], &["shop"]);
        let mut cfg = Config::default();
        cfg.lan_ports.linked.insert("api".to_owned(), 7400);
        cfg.lan_ports.parked.insert("/parked/shop".to_owned(), 7401);
        cfg.lan_ports.parked.insert("/parked/gone".to_owned(), 7402);
        let want: BTreeMap<String, u16> =
            [("api".to_owned(), 7400), ("shop".to_owned(), 7401)].into();
        assert_eq!(desired_ports(&cfg, &r), want);
    }

    #[test]
    fn desired_ports_ignores_a_parked_key_for_a_linked_site() {
        let r = router(&["api"], &[]);
        let mut cfg = Config::default();
        cfg.lan_ports.parked.insert("/linked/api".to_owned(), 7400);
        assert!(desired_ports(&cfg, &r).is_empty());
    }

    #[tokio::test]
    async fn warnings_flag_local_env_urls_and_vite() {
        let dir = tempfile::tempdir().unwrap();
        tokio::fs::write(
            dir.path().join(".env"),
            "APP_URL=http://shop.test\nASSET_URL=http://192.168.1.4:7400\n",
        )
        .await
        .unwrap();
        tokio::fs::write(dir.path().join("vite.config.ts"), "")
            .await
            .unwrap();
        assert_eq!(
            warnings(dir.path(), "test").await,
            vec![
                LanWarning::LocalEnvUrl {
                    key: "APP_URL".to_owned()
                },
                LanWarning::Vite
            ]
        );
    }

    #[tokio::test]
    async fn warnings_are_empty_without_env_or_vite() {
        let dir = tempfile::tempdir().unwrap();
        assert!(warnings(dir.path(), "test").await.is_empty());
    }

    async fn linked_state(lan_ip: Option<Ipv4Addr>) -> (tempfile::TempDir, Arc<DaemonState>) {
        let tmp = tempfile::tempdir().unwrap();
        let mut state = crate::test_support::state_in(tmp.path());
        state.lan_ip = lan_ip;
        let state = Arc::new(state);
        let root = tmp.path().join("shop");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(".env"), "APP_URL=http://shop.test\n").unwrap();
        let linked = crate::ipc_server::respond(
            Request::Link {
                name: "shop".into(),
                path: root,
            },
            &state,
        )
        .await;
        assert_eq!(linked, Response::Ok);
        (tmp, state)
    }

    async fn open(state: &Arc<DaemonState>) -> LanSite {
        let req = Request::SetSiteLan {
            site: "Shop.test".into(),
            open: true,
        };
        match crate::ipc_server::respond(req, state).await {
            Response::LanSite { site } => site,
            other => panic!("expected LanSite, got {other:?}"),
        }
    }

    async fn listed(state: &Arc<DaemonState>) -> (bool, Vec<LanSite>) {
        match crate::ipc_server::respond(Request::ListLanSites, state).await {
            Response::LanSites { active, sites, .. } => (active, sites),
            other => panic!("expected LanSites, got {other:?}"),
        }
    }

    async fn site_entry_port(state: &Arc<DaemonState>) -> Option<u16> {
        match crate::ipc_server::respond(Request::ListSites, state).await {
            Response::Sites { sites } => sites
                .into_iter()
                .find_map(|s| (s.site.name() == "shop").then_some(s.lan_port).flatten()),
            other => panic!("expected Sites, got {other:?}"),
        }
    }

    /// Allocates without the real free-port probe. That probe briefly binds the
    /// first LAN port, which a parallel test that expects the port to be closed
    /// would see as open.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_worktree_site_opens_on_its_own_port() {
        let world = crate::worktree::fakes::World::new().await;
        world.add("a", None).await;
        let mut cfg = world.state.config.lock().await.clone();
        let router = world.state.router.read().await;
        for site in ["shop", "a.shop.test"] {
            crate::mutate::apply_set_site_lan(&mut cfg, &router, site, true, |_| true).unwrap();
        }
        let ports = desired_ports(&cfg, &router);
        assert_eq!(ports.keys().collect::<Vec<_>>(), ["shop", "shop-a"]);
        assert_ne!(ports["shop"], ports["shop-a"]);
    }

    #[tokio::test]
    async fn open_list_and_close_round_trip_while_lan_mode_is_off() {
        let (_tmp, state) = linked_state(None).await;

        let site = open(&state).await;
        assert_eq!(site.site, "shop");
        assert!(yerd_core::lan::PORT_RANGE.contains(&site.port));
        assert_eq!(site.url, None);
        assert!(!site.listening);
        assert_eq!(
            site.warnings,
            vec![LanWarning::LocalEnvUrl {
                key: "APP_URL".into()
            }]
        );
        let saved = Config::load(&state.config_path).unwrap();
        assert_eq!(saved.lan_ports.linked.get("shop"), Some(&site.port));
        assert_eq!(site_entry_port(&state).await, Some(site.port));
        assert_eq!(
            open(&state).await.port,
            site.port,
            "reopening keeps the port"
        );

        let (active, sites) = listed(&state).await;
        assert!(!active);
        assert_eq!(sites, vec![site.clone()]);

        let close = Request::SetSiteLan {
            site: "shop".into(),
            open: false,
        };
        assert_eq!(
            crate::ipc_server::respond(close, &state).await,
            Response::Ok
        );
        assert!(listed(&state).await.1.is_empty());
        assert_eq!(site_entry_port(&state).await, None);
        assert!(Config::load(&state.config_path)
            .unwrap()
            .lan_ports
            .is_empty());
    }

    #[tokio::test]
    async fn list_reports_lan_mode_running_without_an_address() {
        let tmp = tempfile::tempdir().unwrap();
        let mut state = crate::test_support::state_in(tmp.path());
        state.lan_mode = true;
        let state = Arc::new(state);
        match crate::ipc_server::respond(Request::ListLanSites, &state).await {
            Response::LanSites {
                active, running, ..
            } => {
                assert!(!active);
                assert!(running);
            }
            other => panic!("expected LanSites, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn opening_an_unknown_site_is_not_found() {
        let (_tmp, state) = linked_state(None).await;
        let req = Request::SetSiteLan {
            site: "ghost".into(),
            open: true,
        };
        match crate::ipc_server::respond(req, &state).await {
            Response::Error { code, .. } => assert_eq!(code, yerd_ipc::ErrorCode::NotFound),
            other => panic!("expected NotFound, got {other:?}"),
        }
    }

    fn client_tls() -> Arc<yerd_proxy::ProxyClientTls> {
        let local = yerd_proxy::ProxyClientTls::no_verify_config().unwrap();
        let public = yerd_proxy::ProxyClientTls::no_verify_config().unwrap();
        Arc::new(yerd_proxy::ProxyClientTls::new(local, public))
    }

    async fn reachable(port: u16) -> bool {
        tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
            .await
            .is_ok()
    }

    /// Waits for `port` to stop accepting. A child process forked by a parallel
    /// test can hold a copy of the closed listener for a moment.
    async fn closes(port: u16) -> bool {
        for _ in 0..100 {
            if !reachable(port).await {
                return true;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        false
    }

    /// Gives `shop` a LAN port no other test touches. Parallel tests probe the
    /// first port of the range by binding it, and a child process they spawn
    /// can keep a copy of that probe socket, so the first port may look busy.
    async fn pin_port(state: &Arc<DaemonState>, port: u16) {
        let mut cfg = state.config.lock().await;
        cfg.lan_ports.linked.insert("shop".to_owned(), port);
    }

    #[tokio::test]
    async fn listener_follows_open_and_close_while_lan_mode_is_up() {
        let (_tmp, state) = linked_state(Some(Ipv4Addr::LOCALHOST)).await;
        install(&state, client_tls(), None, state.shutdown_tx.subscribe()).await;
        pin_port(&state, *yerd_core::lan::PORT_RANGE.end()).await;

        let site = open(&state).await;
        assert!(site.listening);
        assert_eq!(
            site.url.as_deref(),
            Some(format!("http://127.0.0.1:{}", site.port).as_str())
        );
        assert!(reachable(site.port).await);
        assert!(listed(&state).await.0);

        let close = Request::SetSiteLan {
            site: "shop".into(),
            open: false,
        };
        assert_eq!(
            crate::ipc_server::respond(close, &state).await,
            Response::Ok
        );
        assert!(closes(site.port).await);
        let _ = state.shutdown_tx.send_replace(true);
    }
}
