//! Laravel Rust and Laravel Go sites: port assignment, the runtime port map,
//! the status replies and the `APP_URL` sync.
//!
//! An app site stays an ordinary routed site; it just has a stable loopback
//! port (persisted in `[laravel_rust]` or `[laravel_go]`) that the proxy
//! forwards its domains to through [`crate::backend_resolver`]'s `app_port`.
//! Ports are assigned at every config commit point ([`reconcile_ports`]) and
//! published to [`DaemonState::app_ports`] ([`ports_map`]). That map holds both
//! frameworks; which one a site is comes from `framework_sites`. The pure
//! decisions live in [`yerd_core::laravel_app`], [`yerd_core::laravel_rust`]
//! and [`yerd_core::laravel_go`].
//!
//! The `APP_URL` sync mirrors [`crate::codeigniter_url_sync`]: only an active
//! `APP_URL=` line in the site's `.env` is rewritten; a commented-out or missing
//! line is left alone, and a failed write only logs.

use std::collections::{BTreeSet, HashMap};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::time::Duration;
use yerd_core::Language;
use yerd_i18n::tr;

use yerd_config::{Config, LaravelRustSection};
use yerd_core::laravel_app::{self as app, AppFramework};
use yerd_core::laravel_go as lg;
use yerd_core::laravel_rust as lr;
use yerd_core::{Site, SiteRouter};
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

/// The routed sites detected as an app framework, with that framework,
/// sorted by name so port assignment is deterministic.
fn app_sites<'a>(
    router: &'a SiteRouter,
    frameworks: &FrameworkSites,
) -> Vec<(&'a str, AppFramework)> {
    let mut sites: Vec<(&str, AppFramework)> = router
        .iter()
        .map(Site::name)
        .filter_map(|name| {
            frameworks
                .get(name)
                .and_then(|f| AppFramework::of(*f))
                .map(|fw| (name, fw))
        })
        .collect();
    sites.sort_unstable_by_key(|(name, _)| *name);
    sites
}

fn ports(cfg: &Config, framework: AppFramework) -> &LaravelRustSection {
    match framework {
        AppFramework::Rust => &cfg.laravel_rust,
        AppFramework::Go => &cfg.laravel_go,
    }
}

fn ports_mut(cfg: &mut Config, framework: AppFramework) -> &mut LaravelRustSection {
    match framework {
        AppFramework::Rust => &mut cfg.laravel_rust,
        AppFramework::Go => &mut cfg.laravel_go,
    }
}

/// The site's port in `framework`'s table, keyed like every per-site table.
pub(crate) fn configured_port(
    cfg: &Config,
    router: &SiteRouter,
    name_lc: &str,
    framework: AppFramework,
) -> Option<u16> {
    let (linked, key) = crate::mutate::site_rule_key(router, name_lc)?;
    let section = ports(cfg, framework);
    let map = if linked {
        &section.linked
    } else {
        &section.parked
    };
    map.get(&key).copied()
}

/// Upstream ports of whole-host proxies and proxy rules that point at this
/// machine (`127.0.0.1`, `localhost` or `::1`).
pub(crate) fn local_proxy_ports(cfg: &Config) -> BTreeSet<u16> {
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

/// Ports that site processes wait on (`Readiness::Tcp`), so a new app site
/// never shares one with a process that is just not running yet.
pub(crate) fn process_ready_ports(cfg: &Config) -> BTreeSet<u16> {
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

/// A LAN site port that `new` also uses as a local proxy target or a site
/// process readiness port, when `old` did not already have that clash. Config
/// validation can't see these ports, so the daemon checks them here.
pub(crate) fn new_lan_port_clash(old: &Config, new: &Config) -> Option<u16> {
    let clashes = |cfg: &Config| -> BTreeSet<u16> {
        let lan: BTreeSet<u16> = cfg.lan_ports.ports().collect();
        local_proxy_ports(cfg)
            .into_iter()
            .chain(process_ready_ports(cfg))
            .filter(|p| lan.contains(p))
            .collect()
    };
    let before = clashes(old);
    clashes(new).into_iter().find(|p| !before.contains(p))
}

/// Give every routed Laravel Rust or Laravel Go site without a port one,
/// avoiding every configured Yerd port (both app tables included),
/// `lan_setup_port`, local proxy upstream ports, ports other sites' processes
/// wait on, ports given out earlier in this pass and ports `is_free` reports
/// busy, and add the managed server to it ([`add_managed_server`]). Existing
/// ports are never changed or pruned, so a server turned off stays off. A site
/// that switched framework drops the other framework's port and managed server
/// first ([`drop_other_framework`]), so one folder never runs two dev servers.
/// Returns the names of the sites given a port, for [`sync_new_sites`]; empty
/// means `cfg` is unchanged.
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
    for (name, framework) in app_sites(router, frameworks) {
        let Some((linked, key)) = crate::mutate::site_rule_key(router, name) else {
            continue;
        };
        let section = ports_mut(cfg, framework);
        let map = if linked {
            &mut section.linked
        } else {
            &mut section.parked
        };
        if map.contains_key(&key) {
            continue;
        }
        let Some(port) = app::allocate_port(&taken, &is_free) else {
            tracing::warn!(site = %name, "no free port left for a {} site", framework.label());
            continue;
        };
        map.insert(key.clone(), port);
        taken.insert(port);
        drop_other_framework(cfg, linked, &key, framework);
        add_managed_server(cfg, linked, key, port, name, framework);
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

/// Forget what the other app framework left on a site that now detects as
/// `framework`: its port in the other framework's table and its managed server
/// process. A process the user defined under the reserved name is kept.
fn drop_other_framework(cfg: &mut Config, linked: bool, key: &str, framework: AppFramework) {
    let other = match framework {
        AppFramework::Rust => AppFramework::Go,
        AppFramework::Go => AppFramework::Rust,
    };
    let section = ports_mut(cfg, other);
    if linked {
        section.linked.remove(key);
    } else {
        section.parked.remove(key);
    }
    let map = if linked {
        &mut cfg.site_processes.linked
    } else {
        &mut cfg.site_processes.parked
    };
    let Some(entry) = map.get_mut(key) else {
        return;
    };
    let kept: Vec<_> = entry
        .set
        .processes()
        .iter()
        .filter(|p| app::managed_server_of(p) != Some(other))
        .cloned()
        .collect();
    if kept.len() == entry.set.processes().len() {
        return;
    }
    match yerd_core::site_process::SiteProcessSet::new(
        entry.set.idle_timeout_minutes(),
        entry.set.wake_on_shared(),
        kept,
    ) {
        Ok(set) => {
            entry.set = set;
            if entry.is_empty() {
                map.remove(key);
            }
        }
        Err(e) => tracing::warn!(
            key = %key,
            error = %e,
            "couldn't remove the {} server",
            other.label()
        ),
    }
}

/// Add the managed server process to a newly detected site so it is served
/// without any setup. A site that already defines a process with the reserved
/// name, or one waiting on `port`, is left alone.
fn add_managed_server(
    cfg: &mut Config,
    linked: bool,
    key: String,
    port: u16,
    name: &str,
    framework: AppFramework,
) {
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
        .any(|p| p.name() == framework.server_process_name() || p.readiness() == Some(&tcp))
    {
        return;
    }
    let built = app::server_process(framework, port).and_then(|server| {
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
        Err(e) => tracing::warn!(
            site = %name,
            error = %e,
            "couldn't add the {} server",
            framework.label()
        ),
    }
}

/// Site name to port for every routed app site that has a port in its
/// framework's table.
pub(crate) fn ports_map(
    cfg: &Config,
    router: &SiteRouter,
    frameworks: &FrameworkSites,
) -> HashMap<String, u16> {
    app_sites(router, frameworks)
        .into_iter()
        .filter_map(|(name, framework)| {
            configured_port(cfg, router, name, framework).map(|p| (name.to_owned(), p))
        })
        .collect()
}

/// The app framework a routed site is, read from `framework_sites`.
pub(crate) async fn framework_of(state: &DaemonState, name_lc: &str) -> Option<AppFramework> {
    state
        .framework_sites
        .read()
        .await
        .get(name_lc)
        .and_then(|f| AppFramework::of(*f))
}

/// The shared part of a status reply: the site's port, whether its managed
/// server is configured, and its document root. `Err` is the `not_found`
/// reply when `site` is not a `framework` site with a port.
async fn app_status_base(
    state: &DaemonState,
    name_lc: &str,
    framework: AppFramework,
) -> Result<(u16, bool, PathBuf), Response> {
    if framework_of(state, name_lc).await != Some(framework) {
        return Err(not_app(state.lang(), name_lc, framework));
    }
    let Some(port) = state.app_ports.read().await.get(name_lc).copied() else {
        return Err(not_app(state.lang(), name_lc, framework));
    };
    let cfg = state.config.lock().await;
    let router = state.router.read().await;
    let Some(found) = router.get(name_lc) else {
        return Err(not_app(state.lang(), name_lc, framework));
    };
    let managed = crate::mutate::site_rule_key(&router, name_lc)
        .and_then(|(linked, key)| {
            if linked {
                cfg.site_processes.linked.get(&key)
            } else {
                cfg.site_processes.parked.get(&key)
            }
        })
        .is_some_and(|entry| entry.set.get(framework.server_process_name()).is_some());
    Ok((port, managed, found.document_root().to_path_buf()))
}

/// The [`Response::LaravelRustStatus`] reply for `site`. `src/app.rs` is read
/// here, on demand, never on the `ListSites` poll path.
pub(crate) async fn laravel_rust_status(state: &DaemonState, site: &str) -> Response {
    let name_lc = site.to_ascii_lowercase();
    let (port, managed, root) = match app_status_base(state, &name_lc, AppFramework::Rust).await {
        Ok(base) => base,
        Err(resp) => return resp,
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

/// The [`Response::LaravelGoStatus`] reply for `site`. `bootstrap/app.go` is
/// read and the Go check ([`crate::tools::go::runtime_check`]) run here, on
/// demand, never on the `ListSites` poll path.
pub(crate) async fn laravel_go_status(state: &DaemonState, site: &str) -> Response {
    let name_lc = site.to_ascii_lowercase();
    let (port, managed, root) = match app_status_base(state, &name_lc, AppFramework::Go).await {
        Ok(base) => base,
        Err(resp) => return resp,
    };
    let trust_proxies_hint = match tokio::fs::read_to_string(root.join(lg::APP_FILE)).await {
        Ok(source) if !lg::proxies_configured(&source) => {
            Some(lg::TRUST_PROXIES_SNIPPET.to_owned())
        }
        _ => None,
    };
    let check = crate::tools::go::runtime_check(
        &crate::tools::bin_dir(&state.dirs),
        &state.dirs.data,
        &root,
    )
    .await;
    let go_problem = match crate::tools::go::go_verdict(&check, state.lang()) {
        crate::tools::go::GoVerdict::Ok => None,
        crate::tools::go::GoVerdict::Block(message)
        | crate::tools::go::GoVerdict::Unsure(message) => Some(message),
    };
    Response::LaravelGoStatus {
        status: yerd_ipc::LaravelGoStatus {
            site: name_lc,
            port,
            managed,
            manual_command: app::server_command(port),
            trust_proxies_hint,
            go_problem,
        },
    }
}

/// Whether `cfg` still holds a port in `framework`'s table or a managed
/// server process for `name_lc`, so the server can be turned off after the
/// site stopped being detected as that framework.
pub(crate) fn has_leftover_config(
    cfg: &Config,
    router: &SiteRouter,
    name_lc: &str,
    framework: AppFramework,
) -> bool {
    let Some((linked, key)) = crate::mutate::site_rule_key(router, name_lc) else {
        return false;
    };
    let section = ports(cfg, framework);
    let (ports, processes) = if linked {
        (&section.linked, &cfg.site_processes.linked)
    } else {
        (&section.parked, &cfg.site_processes.parked)
    };
    ports.contains_key(&key)
        || processes
            .get(&key)
            .is_some_and(|entry| entry.set.get(framework.server_process_name()).is_some())
}

/// The refusal for a route rule on an app site: its own server does all
/// routing, so a rule would be silently ignored.
pub(crate) fn route_rules_unsupported(
    lang: Language,
    name_lc: &str,
    framework: AppFramework,
) -> Response {
    Response::Error {
        code: ErrorCode::InvalidSetting,
        message: tr!(
            lang,
            "daemon-app-route-rules-unsupported",
            name = name_lc,
            framework = framework.label()
        ),
    }
}

/// The `not_found` reply for a site that is not a `framework` site.
pub(crate) fn not_app(lang: Language, name_lc: &str, framework: AppFramework) -> Response {
    Response::Error {
        code: ErrorCode::NotFound,
        message: tr!(
            lang,
            "daemon-mutate-not-framework-site",
            name = name_lc,
            framework = framework.label()
        ),
    }
}

/// Post-mutation hook (also run for a site renamed on upgrade): if `site` is a
/// Laravel Rust or Laravel Go site with an active `APP_URL=` line in its
/// `.env`, point it at the site's current URL. `Failed` when the site has no
/// concrete host right now or the write failed; `NotApplicable` when it is not
/// such a site, has no `.env`, or the line is absent or already matches.
pub async fn sync_app_url(site: &Site, state: &DaemonState) -> UrlSyncOutcome {
    let Some(framework) = framework_of(state, site.name()).await else {
        return UrlSyncOutcome::NotApplicable;
    };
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
                "couldn't read {} .env to sync APP_URL",
                framework.label()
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
            "couldn't sync {} APP_URL after a site change",
            framework.label()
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
    use yerd_core::{PhpVersion, RouterConfig, SiteFramework, Tld};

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
    fn reconcile_ports_replaces_the_other_frameworks_server_on_a_switch() {
        let r = router(&[], &["app"]);
        let mut cfg = Config::default();
        assert!(!reconcile_ports(&mut cfg, &r, &frameworks(&["app"], &[]), |_| true).is_empty());
        let rust_port = cfg.laravel_rust.parked["/parked/app"];
        let entry = cfg.site_processes.parked.get_mut("/parked/app").unwrap();
        entry.set = yerd_core::site_process::SiteProcessSet::new(
            Some(45),
            Some(true),
            entry.set.processes().to_vec(),
        )
        .unwrap();
        entry.project_trust = Some("sha256:abc".to_owned());

        let go: FrameworkSites = [("app".to_owned(), SiteFramework::LaravelGo)]
            .into_iter()
            .collect();
        assert!(!reconcile_ports(&mut cfg, &r, &go, |_| true).is_empty());

        assert!(cfg.laravel_rust.parked.is_empty());
        let go_port = cfg.laravel_go.parked["/parked/app"];
        assert_ne!(go_port, rust_port);
        let entry = &cfg.site_processes.parked["/parked/app"];
        assert_eq!(entry.project_trust.as_deref(), Some("sha256:abc"));
        assert_eq!(entry.set.idle_timeout_minutes(), Some(45));
        assert_eq!(entry.set.wake_on_shared(), Some(true));
        let managed: Vec<_> = entry
            .set
            .processes()
            .iter()
            .filter_map(app::managed_server_of)
            .collect();
        assert_eq!(managed, vec![AppFramework::Go]);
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

    fn with_proxy(port: u16) -> Config {
        let mut cfg = Config::default();
        let target =
            yerd_core::UpstreamTarget::from_url_str(&format!("http://127.0.0.1:{port}")).unwrap();
        cfg.proxies
            .push(yerd_core::ProxySite::new("vite", target).unwrap());
        cfg
    }

    fn with_ready_port(mut cfg: Config, port: u16) -> Config {
        let reverb = yerd_core::site_process::SiteProcess::new(
            "reverb",
            "php artisan reverb:start",
            None,
            yerd_core::site_process::ProcessKind::Daemon,
            yerd_core::site_process::ProcessMode::OnRequest,
            Some(yerd_core::site_process::Readiness::Tcp(port)),
            yerd_core::site_process::StopSignal::Term,
            None,
        )
        .unwrap();
        cfg.site_processes
            .linked
            .entry("api".to_owned())
            .or_default()
            .set = yerd_core::site_process::SiteProcessSet::new(None, None, vec![reverb]).unwrap();
        cfg
    }

    fn with_lan(mut cfg: Config, port: u16) -> Config {
        cfg.lan_ports.parked.insert("/srv/shop".to_owned(), port);
        cfg
    }

    #[test]
    fn new_lan_port_clash_reports_only_new_clashes() {
        let cases = vec![
            (
                "no clash",
                Config::default(),
                with_lan(with_proxy(7401), 7400),
                None,
            ),
            (
                "new proxy clash",
                with_lan(Config::default(), 7400),
                with_lan(with_proxy(7400), 7400),
                Some(7400),
            ),
            (
                "new readiness clash",
                with_lan(Config::default(), 7400),
                with_lan(with_ready_port(Config::default(), 7400), 7400),
                Some(7400),
            ),
            (
                "clash already there",
                with_lan(with_proxy(7400), 7400),
                with_lan(with_ready_port(with_proxy(7400), 7400), 7400),
                None,
            ),
            (
                "lan port closed",
                with_lan(with_proxy(7400), 7400),
                with_proxy(7400),
                None,
            ),
        ];
        for (name, old, new, want) in cases {
            assert_eq!(new_lan_port_clash(&old, &new), want, "{name}");
        }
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

    fn go_frameworks(go: &[&str], rust: &[&str]) -> FrameworkSites {
        go.iter()
            .map(|n| ((*n).to_owned(), SiteFramework::LaravelGo))
            .chain(
                rust.iter()
                    .map(|n| ((*n).to_owned(), SiteFramework::LaravelRust)),
            )
            .collect()
    }

    fn process_of<'a>(
        cfg: &'a Config,
        linked: bool,
        key: &str,
        name: &str,
    ) -> Option<&'a yerd_core::site_process::SiteProcess> {
        let map = if linked {
            &cfg.site_processes.linked
        } else {
            &cfg.site_processes.parked
        };
        map.get(key).and_then(|e| e.set.get(name))
    }

    #[test]
    fn reconcile_ports_gives_a_new_go_site_a_port_and_the_go_server() {
        let r = router(&[], &["shop"]);
        let fw = go_frameworks(&["shop"], &[]);
        let mut cfg = Config::default();
        assert_eq!(
            reconcile_ports(&mut cfg, &r, &fw, |_| true),
            vec!["shop".to_owned()]
        );
        assert_eq!(cfg.laravel_go.parked.get("/parked/shop"), Some(&8100));
        assert!(cfg.laravel_rust.is_empty());
        let server = process_of(&cfg, false, "/parked/shop", "laravel-go").unwrap();
        assert_eq!(app::managed_server_of(server), Some(AppFramework::Go));
        assert!(process_of(&cfg, false, "/parked/shop", "laravel-rust").is_none());
        assert_eq!(ports_map(&cfg, &r, &fw).get("shop"), Some(&8100));
    }

    #[test]
    fn reconcile_ports_shares_one_pool_across_frameworks() {
        let r = router(&[], &["blog", "shop"]);
        let fw = go_frameworks(&["shop"], &["blog"]);
        let mut cfg = Config::default();
        assert_eq!(reconcile_ports(&mut cfg, &r, &fw, |_| true).len(), 2);
        assert_eq!(cfg.laravel_rust.parked.get("/parked/blog"), Some(&8100));
        assert_eq!(cfg.laravel_go.parked.get("/parked/shop"), Some(&8101));
        let map = ports_map(&cfg, &r, &fw);
        assert_eq!(map.get("blog"), Some(&8100));
        assert_eq!(map.get("shop"), Some(&8101));
    }

    #[test]
    fn reconcile_ports_leaves_a_turned_off_go_server_off() {
        let r = router(&["shop"], &[]);
        let fw = go_frameworks(&["shop"], &[]);
        let mut cfg = Config::default();
        cfg.laravel_go.linked.insert("shop".to_owned(), 8100);
        assert!(reconcile_ports(&mut cfg, &r, &fw, |_| true).is_empty());
        assert!(cfg.site_processes.linked.is_empty());
    }

    #[test]
    fn go_ports_skip_rust_ports_and_process_ports() {
        let r = router(&["api"], &["shop"]);
        let fw = go_frameworks(&["shop"], &[]);
        let mut cfg = Config::default();
        cfg.laravel_rust
            .parked
            .insert("/parked/other".to_owned(), 8100);
        let reverb = yerd_core::site_process::SiteProcess::new(
            "reverb",
            "php artisan reverb:start",
            None,
            yerd_core::site_process::ProcessKind::Daemon,
            yerd_core::site_process::ProcessMode::OnRequest,
            Some(yerd_core::site_process::Readiness::Tcp(8101)),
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
        assert_eq!(cfg.laravel_go.parked.get("/parked/shop"), Some(&8102));
    }

    #[test]
    fn rust_ports_skip_persisted_go_ports() {
        let r = router(&[], &["blog"]);
        let fw = go_frameworks(&[], &["blog"]);
        let mut cfg = Config::default();
        cfg.laravel_go
            .parked
            .insert("/parked/gone".to_owned(), 8100);
        assert!(!reconcile_ports(&mut cfg, &r, &fw, |_| true).is_empty());
        assert_eq!(cfg.laravel_rust.parked.get("/parked/blog"), Some(&8101));
    }

    #[test]
    fn has_leftover_config_reads_the_framework_table() {
        let r = router(&["shop"], &[]);
        let mut cfg = Config::default();
        cfg.laravel_go.linked.insert("shop".to_owned(), 8100);
        assert!(has_leftover_config(&cfg, &r, "shop", AppFramework::Go));
        assert!(!has_leftover_config(&cfg, &r, "shop", AppFramework::Rust));
    }

    #[test]
    fn messages_name_the_framework() {
        let cases = [
            (
                not_app(Language::En, "shop", AppFramework::Go),
                "shop is not a Laravel Go site",
            ),
            (
                not_app(Language::En, "blog", AppFramework::Rust),
                "blog is not a Laravel Rust site",
            ),
            (
                route_rules_unsupported(Language::En, "shop", AppFramework::Go),
                "shop is a Laravel Go site; its own server handles routing, so route rules don't apply",
            ),
        ];
        for (resp, want) in cases {
            match resp {
                Response::Error { message, .. } => assert_eq!(message, want),
                other => panic!("unexpected {other:?}"),
            }
        }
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
