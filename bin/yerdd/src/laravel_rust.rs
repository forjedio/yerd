//! Laravel Rust sites: port assignment, the runtime port map, the status
//! reply and the `APP_URL` sync.
//!
//! A Laravel Rust site stays an ordinary routed site; it just has a stable
//! loopback port (persisted in `[laravel_rust]`) that the proxy forwards its
//! domains to through [`crate::backend_resolver`]'s `app_port`. Ports are
//! assigned at every config commit point ([`reconcile_ports`]) and published to
//! [`DaemonState::laravel_rust_ports`] ([`ports_map`]). The pure decisions live
//! in [`yerd_core::laravel_rust`].
//!
//! The `APP_URL` sync mirrors [`crate::codeigniter_url_sync`]: only an active
//! `APP_URL=` line in the site's `.env` is rewritten; a commented-out or missing
//! line is left alone, and a failed write only logs.

use std::collections::{BTreeSet, HashMap};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

use yerd_config::Config;
use yerd_core::laravel_rust as lr;
use yerd_core::{Site, SiteFramework, SiteRouter};
use yerd_ipc::{ErrorCode, Response};

use crate::codeigniter_url_sync::{advertised_host, replace_file};
use crate::public_url::UrlSyncOutcome;
use crate::startup::FrameworkSites;
use crate::state::DaemonState;

/// How long [`port_is_free`] waits for a connect to `[::1]:port`.
const IPV6_PROBE_TIMEOUT: Duration = Duration::from_millis(200);

/// Whether `port` looks unused right now: it binds on both `0.0.0.0` and
/// `127.0.0.1`, and nothing accepts a connection on `[::1]`. Binding both
/// IPv4 addresses matters because a wildcard bind can succeed next to a
/// loopback listener on macOS.
pub(crate) fn port_is_free(port: u16) -> bool {
    let binds = |ip: Ipv4Addr| TcpListener::bind((ip, port)).is_ok();
    binds(Ipv4Addr::UNSPECIFIED)
        && binds(Ipv4Addr::LOCALHOST)
        && TcpStream::connect_timeout(
            &SocketAddr::from((Ipv6Addr::LOCALHOST, port)),
            IPV6_PROBE_TIMEOUT,
        )
        .is_err()
}

/// Names of the routed sites detected as Laravel Rust, sorted so port
/// assignment is deterministic.
fn laravel_rust_sites<'a>(router: &'a SiteRouter, frameworks: &FrameworkSites) -> Vec<&'a str> {
    let mut names: Vec<&str> = router
        .iter()
        .map(Site::name)
        .filter(|name| frameworks.get(*name) == Some(&SiteFramework::LaravelRust))
        .collect();
    names.sort_unstable();
    names
}

/// The site's port in `cfg`, keyed like every per-site table.
pub(crate) fn configured_port(cfg: &Config, router: &SiteRouter, name_lc: &str) -> Option<u16> {
    let (linked, key) = crate::mutate::site_rule_key(router, name_lc)?;
    let map = if linked {
        &cfg.laravel_rust.linked
    } else {
        &cfg.laravel_rust.parked
    };
    map.get(&key).copied()
}

/// Upstream ports of whole-host proxies and proxy rules that point at this
/// machine (`127.0.0.1`, `localhost` or `::1`).
fn local_proxy_ports(cfg: &Config) -> BTreeSet<u16> {
    let rules = cfg
        .proxy_rules
        .linked
        .values()
        .chain(cfg.proxy_rules.parked.values())
        .flatten()
        .map(yerd_core::ProxyRule::target);
    cfg.proxies
        .iter()
        .map(yerd_core::ProxySite::target)
        .chain(rules)
        .filter(|t| matches!(t.host(), "127.0.0.1" | "localhost" | "::1"))
        .map(yerd_core::UpstreamTarget::port)
        .collect()
}

/// Ports that site processes wait on (`Readiness::Tcp`), so a new Laravel
/// Rust site never shares one with a process that is just not running yet.
fn process_ready_ports(cfg: &Config) -> BTreeSet<u16> {
    cfg.site_processes
        .linked
        .values()
        .chain(cfg.site_processes.parked.values())
        .flat_map(|entry| entry.set.processes())
        .filter_map(|p| match p.readiness() {
            Some(yerd_core::site_process::Readiness::Tcp(port)) => Some(*port),
            _ => None,
        })
        .collect()
}

/// Give every routed Laravel Rust site without a port one, avoiding every
/// configured Yerd port, `lan_setup_port`, local proxy upstream ports, ports
/// other sites' processes wait on, ports
/// given out earlier in this pass and ports `is_free` reports busy, and add the
/// managed server to it ([`add_managed_server`]). Existing ports are never
/// changed or pruned, so a server turned off stays off. Returns the names of
/// the sites given a port, for [`sync_new_sites`]; empty means `cfg` is
/// unchanged.
pub(crate) fn reconcile_ports(
    cfg: &mut Config,
    router: &SiteRouter,
    frameworks: &FrameworkSites,
    is_free: impl Fn(u16) -> bool,
) -> Vec<String> {
    let mut taken: BTreeSet<u16> = crate::services::reserved_ports(cfg);
    taken.insert(cfg.lan_setup_port);
    taken.extend(local_proxy_ports(cfg));
    taken.extend(process_ready_ports(cfg));
    let mut added = Vec::new();
    for name in laravel_rust_sites(router, frameworks) {
        let Some((linked, key)) = crate::mutate::site_rule_key(router, name) else {
            continue;
        };
        let map = if linked {
            &mut cfg.laravel_rust.linked
        } else {
            &mut cfg.laravel_rust.parked
        };
        if map.contains_key(&key) {
            continue;
        }
        let Some(port) = lr::allocate_port(&taken, &is_free) else {
            tracing::warn!(site = %name, "no free port left for a Laravel Rust site");
            continue;
        };
        map.insert(key.clone(), port);
        taken.insert(port);
        add_managed_server(cfg, linked, key, port, name);
        added.push(name.to_owned());
    }
    added
}

/// Point each newly detected site's `APP_URL` at its `.test` URL (see
/// [`sync_app_url`]), once the router that serves it is published.
pub(crate) async fn sync_new_sites(state: &DaemonState, names: &[String]) {
    for name in names {
        let site = state.router.read().await.get(name).cloned();
        if let Some(site) = site {
            sync_app_url(&site, state).await;
        }
    }
}

/// Add the managed server process to a newly detected site so it is served
/// without any setup. A site that already defines a process with the reserved
/// name, or one waiting on `port`, is left alone.
fn add_managed_server(cfg: &mut Config, linked: bool, key: String, port: u16, name: &str) {
    let map = if linked {
        &mut cfg.site_processes.linked
    } else {
        &mut cfg.site_processes.parked
    };
    let entry = map.entry(key).or_default();
    let tcp = yerd_core::site_process::Readiness::Tcp(port);
    if entry
        .set
        .processes()
        .iter()
        .any(|p| p.name() == lr::SERVER_PROCESS || p.readiness() == Some(&tcp))
    {
        return;
    }
    let built = lr::server_process(port).and_then(|server| {
        let mut processes = entry.set.processes().to_vec();
        processes.push(server);
        yerd_core::site_process::SiteProcessSet::new(
            entry.set.idle_timeout_minutes(),
            entry.set.wake_on_shared(),
            processes,
        )
    });
    match built {
        Ok(set) => entry.set = set,
        Err(e) => tracing::warn!(site = %name, error = %e, "couldn't add the Laravel Rust server"),
    }
}

/// Site name to port for every routed Laravel Rust site that has a port.
pub(crate) fn ports_map(
    cfg: &Config,
    router: &SiteRouter,
    frameworks: &FrameworkSites,
) -> HashMap<String, u16> {
    laravel_rust_sites(router, frameworks)
        .into_iter()
        .filter_map(|name| configured_port(cfg, router, name).map(|p| (name.to_owned(), p)))
        .collect()
}

/// The [`Response::LaravelRustStatus`] reply for `site`. `src/app.rs` is read
/// here, on demand, never on the `ListSites` poll path.
pub(crate) async fn status(state: &DaemonState, site: &str) -> Response {
    let name_lc = site.to_ascii_lowercase();
    let Some(port) = state.laravel_rust_ports.read().await.get(&name_lc).copied() else {
        return not_laravel_rust(&name_lc);
    };
    let (managed, root) = {
        let cfg = state.config.lock().await;
        let router = state.router.read().await;
        let Some(found) = router.get(&name_lc) else {
            return not_laravel_rust(&name_lc);
        };
        let managed = crate::mutate::site_rule_key(&router, &name_lc)
            .and_then(|(linked, key)| {
                if linked {
                    cfg.site_processes.linked.get(&key)
                } else {
                    cfg.site_processes.parked.get(&key)
                }
            })
            .is_some_and(|entry| entry.set.get(lr::SERVER_PROCESS).is_some());
        (managed, found.document_root().to_path_buf())
    };
    let trust_proxies_hint = match tokio::fs::read_to_string(root.join("src").join("app.rs")).await
    {
        Ok(source) if !lr::trust_proxies_configured(&source) => {
            Some(lr::TRUST_PROXIES_SNIPPET.to_owned())
        }
        _ => None,
    };
    Response::LaravelRustStatus {
        status: yerd_ipc::LaravelRustStatus {
            site: name_lc,
            port,
            managed,
            manual_command: lr::server_command(port),
            trust_proxies_hint,
        },
    }
}

/// Whether `cfg` still holds a `[laravel_rust]` port or a `laravel-rust`
/// process for `name_lc`, so the server can be turned off after the site
/// stopped being detected as Laravel Rust.
pub(crate) fn has_leftover_config(cfg: &Config, router: &SiteRouter, name_lc: &str) -> bool {
    let Some((linked, key)) = crate::mutate::site_rule_key(router, name_lc) else {
        return false;
    };
    let (ports, processes) = if linked {
        (&cfg.laravel_rust.linked, &cfg.site_processes.linked)
    } else {
        (&cfg.laravel_rust.parked, &cfg.site_processes.parked)
    };
    ports.contains_key(&key)
        || processes
            .get(&key)
            .is_some_and(|entry| entry.set.get(lr::SERVER_PROCESS).is_some())
}

/// The refusal for a route rule on a Laravel Rust site: its own server does
/// all routing, so a rule would be silently ignored.
pub(crate) fn route_rules_unsupported(name_lc: &str) -> Response {
    Response::Error {
        code: ErrorCode::InvalidSetting,
        message: format!(
            "{name_lc} is a Laravel Rust site; its own server handles routing, so route rules don't apply"
        ),
    }
}

/// The `not_found` reply for a site that is not a Laravel Rust site.
pub(crate) fn not_laravel_rust(name_lc: &str) -> Response {
    Response::Error {
        code: ErrorCode::NotFound,
        message: format!("{name_lc} is not a Laravel Rust site"),
    }
}

/// Post-mutation hook (also run for a site renamed on upgrade): if `site` is a
/// Laravel Rust site with an active `APP_URL=` line in its `.env`, point it at
/// the site's current URL. `Failed` when the site has no concrete host right
/// now or the write failed; `NotApplicable` when it is not such a site, has no
/// `.env`, or the line is absent or already matches.
pub async fn sync_app_url(site: &Site, state: &DaemonState) -> UrlSyncOutcome {
    if state.framework_sites.read().await.get(site.name()) != Some(&SiteFramework::LaravelRust) {
        return UrlSyncOutcome::NotApplicable;
    }
    let dotenv = site.document_root().join(".env");
    let _serial = state.url_sync.lock().await;
    let current = match tokio::fs::read_to_string(&dotenv).await {
        Ok(current) => current,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return UrlSyncOutcome::NotApplicable;
        }
        Err(e) => {
            tracing::warn!(
                site = %site.name(),
                error = %e,
                "couldn't read Laravel Rust .env to sync APP_URL"
            );
            return UrlSyncOutcome::Failed;
        }
    };
    let Some((host, secure)) = advertised_host(&*state.router.read().await, site.name()) else {
        return UrlSyncOutcome::Failed;
    };
    let url = crate::public_url::site_url(state, &host, secure).await;
    let Some(updated) = rewrite_app_url(&current, &url) else {
        return UrlSyncOutcome::NotApplicable;
    };
    if let Err(e) = replace_file(&dotenv, &updated).await {
        tracing::warn!(
            site = %site.name(),
            error = %e,
            "couldn't sync Laravel Rust APP_URL after a site change"
        );
        return UrlSyncOutcome::Failed;
    }
    UrlSyncOutcome::Done
}

/// Replace the first active `APP_URL=` line with `APP_URL=<url>`, keeping
/// every line ending as it was (CRLF or LF, and a missing final newline).
/// Pure: `None` when there is no active line or it already matches.
fn rewrite_app_url(env: &str, url: &str) -> Option<String> {
    let wanted = format!("APP_URL={url}");
    let mut out = String::with_capacity(env.len() + url.len());
    let mut replaced = false;
    let mut changed = false;
    for segment in env.split_inclusive('\n') {
        let line = segment.trim_end_matches(['\n', '\r']);
        if !replaced && is_active_app_url(line) {
            replaced = true;
            changed = line.trim() != wanted;
            out.push_str(&wanted);
            out.push_str(segment.get(line.len()..).unwrap_or_default());
        } else {
            out.push_str(segment);
        }
    }
    changed.then_some(out)
}

fn is_active_app_url(line: &str) -> bool {
    let line = line.trim_start();
    !line.starts_with('#')
        && line
            .split_once('=')
            .is_some_and(|(key, _)| key.trim() == "APP_URL")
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
        for name in linked {
            r.insert(Site::linked(name, format!("/srv/{name}"), PhpVersion::new(8, 3)).unwrap())
                .unwrap();
        }
        for name in parked {
            r.insert(Site::parked(name, format!("/parked/{name}"), PhpVersion::new(8, 3)).unwrap())
                .unwrap();
        }
        r
    }

    fn frameworks(lr_sites: &[&str], other: &[&str]) -> FrameworkSites {
        lr_sites
            .iter()
            .map(|n| ((*n).to_owned(), SiteFramework::LaravelRust))
            .chain(
                other
                    .iter()
                    .map(|n| ((*n).to_owned(), SiteFramework::Laravel)),
            )
            .collect()
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn reconcile_ports_table() {
        struct Case {
            label: &'static str,
            linked: &'static [&'static str],
            parked: &'static [&'static str],
            lr: &'static [&'static str],
            other: &'static [&'static str],
            existing_linked: &'static [(&'static str, u16)],
            busy: &'static [u16],
            lan_setup_port: Option<u16>,
            want_linked: &'static [(&'static str, u16)],
            want_parked: &'static [(&'static str, u16)],
            changed: bool,
        }
        let cases = [
            Case {
                label: "new parked site gets the first port",
                linked: &[],
                parked: &["app"],
                lr: &["app"],
                other: &[],
                existing_linked: &[],
                busy: &[],
                lan_setup_port: None,
                want_linked: &[],
                want_parked: &[("/parked/app", 8100)],
                changed: true,
            },
            Case {
                label: "new linked site gets the first port",
                linked: &["api"],
                parked: &[],
                lr: &["api"],
                other: &[],
                existing_linked: &[],
                busy: &[],
                lan_setup_port: None,
                want_linked: &[("api", 8100)],
                want_parked: &[],
                changed: true,
            },
            Case {
                label: "two new sites in one pass get distinct ports",
                linked: &["api"],
                parked: &["app"],
                lr: &["api", "app"],
                other: &[],
                existing_linked: &[],
                busy: &[],
                lan_setup_port: None,
                want_linked: &[("api", 8100)],
                want_parked: &[("/parked/app", 8101)],
                changed: true,
            },
            Case {
                label: "an existing port is kept and skipped",
                linked: &["api"],
                parked: &["app"],
                lr: &["api", "app"],
                other: &[],
                existing_linked: &[("api", 8100)],
                busy: &[],
                lan_setup_port: None,
                want_linked: &[("api", 8100)],
                want_parked: &[("/parked/app", 8101)],
                changed: true,
            },
            Case {
                label: "nothing new leaves the config alone",
                linked: &["api"],
                parked: &[],
                lr: &["api"],
                other: &[],
                existing_linked: &[("api", 8105)],
                busy: &[],
                lan_setup_port: None,
                want_linked: &[("api", 8105)],
                want_parked: &[],
                changed: false,
            },
            Case {
                label: "busy ports and the lan setup port are skipped",
                linked: &[],
                parked: &["app"],
                lr: &["app"],
                other: &[],
                existing_linked: &[],
                busy: &[8100],
                lan_setup_port: Some(8101),
                want_linked: &[],
                want_parked: &[("/parked/app", 8102)],
                changed: true,
            },
            Case {
                label: "non Laravel Rust sites are untouched",
                linked: &["api"],
                parked: &["blog"],
                lr: &[],
                other: &["api"],
                existing_linked: &[],
                busy: &[],
                lan_setup_port: None,
                want_linked: &[],
                want_parked: &[],
                changed: false,
            },
        ];
        for case in cases {
            let r = router(case.linked, case.parked);
            let fw = frameworks(case.lr, case.other);
            let mut cfg = Config::default();
            if let Some(port) = case.lan_setup_port {
                cfg.lan_setup_port = port;
            }
            for (name, port) in case.existing_linked {
                cfg.laravel_rust.linked.insert((*name).to_owned(), *port);
            }
            let changed =
                !reconcile_ports(&mut cfg, &r, &fw, |p| !case.busy.contains(&p)).is_empty();
            assert_eq!(changed, case.changed, "{}", case.label);
            let linked: Vec<(&str, u16)> = cfg
                .laravel_rust
                .linked
                .iter()
                .map(|(k, v)| (k.as_str(), *v))
                .collect();
            let parked: Vec<(&str, u16)> = cfg
                .laravel_rust
                .parked
                .iter()
                .map(|(k, v)| (k.as_str(), *v))
                .collect();
            assert_eq!(linked, case.want_linked, "{}", case.label);
            assert_eq!(parked, case.want_parked, "{}", case.label);
        }
    }

    fn server_of<'a>(
        cfg: &'a Config,
        linked: bool,
        key: &str,
    ) -> Option<&'a yerd_core::site_process::SiteProcess> {
        let map = if linked {
            &cfg.site_processes.linked
        } else {
            &cfg.site_processes.parked
        };
        map.get(key).and_then(|e| e.set.get(lr::SERVER_PROCESS))
    }

    #[test]
    fn reconcile_ports_adds_the_managed_server_to_new_sites() {
        let r = router(&["api"], &["app"]);
        let fw = frameworks(&["api", "app"], &[]);
        let mut cfg = Config::default();
        assert!(!reconcile_ports(&mut cfg, &r, &fw, |_| true).is_empty());
        for (linked, key) in [(true, "api"), (false, "/parked/app")] {
            let server = server_of(&cfg, linked, key).unwrap();
            assert!(lr::is_managed_server(server), "{key}");
        }
    }

    #[test]
    fn reconcile_ports_leaves_a_turned_off_server_off() {
        let r = router(&[], &["app"]);
        let fw = frameworks(&["app"], &[]);
        let mut cfg = Config::default();
        cfg.laravel_rust
            .parked
            .insert("/parked/app".to_owned(), 8100);
        assert!(reconcile_ports(&mut cfg, &r, &fw, |_| true).is_empty());
        assert!(server_of(&cfg, false, "/parked/app").is_none());
        assert!(cfg.site_processes.parked.is_empty());
    }

    #[test]
    fn reconcile_ports_keeps_a_user_process_with_the_reserved_name() {
        let r = router(&["api"], &[]);
        let fw = frameworks(&["api"], &[]);
        let mut cfg = Config::default();
        let mine = yerd_core::site_process::SiteProcess::new(
            lr::SERVER_PROCESS,
            "cargo run",
            None,
            yerd_core::site_process::ProcessKind::Daemon,
            yerd_core::site_process::ProcessMode::OnRequest,
            None,
            yerd_core::site_process::StopSignal::Term,
            None,
        )
        .unwrap();
        cfg.site_processes
            .linked
            .entry("api".to_owned())
            .or_default()
            .set =
            yerd_core::site_process::SiteProcessSet::new(None, None, vec![mine.clone()]).unwrap();
        assert!(!reconcile_ports(&mut cfg, &r, &fw, |_| true).is_empty());
        assert_eq!(server_of(&cfg, true, "api"), Some(&mine));
    }

    #[test]
    fn reconcile_ports_skips_ports_other_processes_wait_on() {
        let r = router(&["api"], &["app"]);
        let fw = frameworks(&["app"], &["api"]);
        let mut cfg = Config::default();
        let reverb = yerd_core::site_process::SiteProcess::new(
            "reverb",
            "php artisan reverb:start",
            None,
            yerd_core::site_process::ProcessKind::Daemon,
            yerd_core::site_process::ProcessMode::OnRequest,
            Some(yerd_core::site_process::Readiness::Tcp(8100)),
            yerd_core::site_process::StopSignal::Term,
            None,
        )
        .unwrap();
        cfg.site_processes
            .linked
            .entry("api".to_owned())
            .or_default()
            .set = yerd_core::site_process::SiteProcessSet::new(None, None, vec![reverb]).unwrap();
        assert!(!reconcile_ports(&mut cfg, &r, &fw, |_| true).is_empty());
        assert_eq!(cfg.laravel_rust.parked.get("/parked/app"), Some(&8101));
    }

    #[test]
    fn reconcile_ports_keeps_ports_across_calls() {
        let r = router(&["api"], &["app"]);
        let fw = frameworks(&["api", "app"], &[]);
        let mut cfg = Config::default();
        assert!(!reconcile_ports(&mut cfg, &r, &fw, |_| true).is_empty());
        let first = cfg.laravel_rust.clone();
        assert!(reconcile_ports(&mut cfg, &r, &fw, |_| false).is_empty());
        assert_eq!(cfg.laravel_rust, first);
    }

    #[test]
    fn reconcile_ports_skips_reserved_service_ports() {
        let r = router(&[], &["app"]);
        let fw = frameworks(&["app"], &[]);
        let mut cfg = Config::default();
        cfg.ports.http = 8100;
        assert!(!reconcile_ports(&mut cfg, &r, &fw, |_| true).is_empty());
        assert_eq!(cfg.laravel_rust.parked.get("/parked/app"), Some(&8101));
    }

    #[test]
    fn reconcile_ports_skips_local_proxy_upstreams() {
        let r = router(&[], &["app"]);
        let fw = frameworks(&["app"], &[]);
        let mut cfg = Config::default();
        let target = |url: &str| yerd_core::UpstreamTarget::from_url_str(url).unwrap();
        cfg.proxies
            .push(yerd_core::ProxySite::new("vite", target("http://127.0.0.1:8100")).unwrap());
        cfg.proxies
            .push(yerd_core::ProxySite::new("remote", target("http://10.0.0.5:8102")).unwrap());
        cfg.proxy_rules.linked.insert(
            "api".to_owned(),
            vec![yerd_core::ProxyRule::new("/ws", target("http://localhost:8101")).unwrap()],
        );
        cfg.proxy_rules.parked.insert(
            "/parked/x".to_owned(),
            vec![yerd_core::ProxyRule::new("/v6", target("http://[::1]:8102")).unwrap()],
        );
        assert!(!reconcile_ports(&mut cfg, &r, &fw, |_| true).is_empty());
        assert_eq!(cfg.laravel_rust.parked.get("/parked/app"), Some(&8103));
    }

    #[test]
    fn port_is_free_sees_a_wildcard_listener() {
        let listener = std::net::TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(!port_is_free(port));
    }

    #[test]
    fn port_is_free_sees_a_loopback_listener() {
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(!port_is_free(port));
    }

    #[test]
    fn port_is_free_sees_an_ipv6_loopback_listener() {
        let Ok(listener) = std::net::TcpListener::bind((Ipv6Addr::LOCALHOST, 0)) else {
            return;
        };
        let port = listener.local_addr().unwrap().port();
        assert!(!port_is_free(port));
    }

    #[test]
    fn ports_map_lists_only_laravel_rust_sites_with_ports() {
        let r = router(&["api", "web"], &["app"]);
        let mut cfg = Config::default();
        cfg.laravel_rust.linked.insert("api".to_owned(), 8100);
        cfg.laravel_rust.linked.insert("web".to_owned(), 8101);
        let fw = frameworks(&["api", "app"], &["web"]);
        let map = ports_map(&cfg, &r, &fw);
        assert_eq!(map.len(), 1);
        assert_eq!(map.get("api"), Some(&8100));
    }

    #[test]
    fn rewrite_app_url_table() {
        let cases: &[(&str, &str, Option<&str>)] = &[
            (
                "active line",
                "APP_NAME=app\nAPP_URL=http://app.test\n",
                Some("APP_NAME=app\nAPP_URL=https://app.test\n"),
            ),
            ("commented line", "# APP_URL=http://app.test\n", None),
            ("missing line", "APP_NAME=app\n", None),
            (
                "quoted value replaced",
                "APP_URL=\"http://app.test\"\n",
                Some("APP_URL=https://app.test\n"),
            ),
            ("unchanged", "APP_URL=https://app.test\n", None),
            (
                "trailing newline kept absent",
                "APP_URL=http://app.test",
                Some("APP_URL=https://app.test"),
            ),
            (
                "only the first active line",
                "APP_URL=http://a.test\nAPP_URL=http://b.test\n",
                Some("APP_URL=https://app.test\nAPP_URL=http://b.test\n"),
            ),
            (
                "similar keys ignored",
                "APP_URL_EXTRA=x\nMY_APP_URL=y\n",
                None,
            ),
            ("empty", "", None),
            (
                "crlf endings kept",
                "APP_NAME=app\r\nAPP_URL=http://app.test\r\nAPP_ENV=local\r\n",
                Some("APP_NAME=app\r\nAPP_URL=https://app.test\r\nAPP_ENV=local\r\n"),
            ),
            (
                "crlf without a final newline",
                "APP_NAME=app\r\nAPP_URL=http://app.test",
                Some("APP_NAME=app\r\nAPP_URL=https://app.test"),
            ),
            ("crlf unchanged", "APP_URL=https://app.test\r\n", None),
        ];
        for (label, env, want) in cases {
            assert_eq!(
                rewrite_app_url(env, "https://app.test").as_deref(),
                *want,
                "{label}"
            );
        }
    }
}
