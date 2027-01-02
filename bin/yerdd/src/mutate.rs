//! Pure mutation logic for the daemon's IPC mutation handlers.
//!
//! This module decides *how a [`Request`] changes the config* and is
//! deliberately I/O-free: paths arrive already canonicalised, the live router
//! and config are borrowed, and nothing here touches the filesystem, clock, or
//! environment. The thin I/O wrapper that canonicalises paths, validates,
//! persists, and swaps the live router lives in [`crate::ipc_server`].
//!
//! ## Name normalisation
//!
//! The router and `cfg.linked` are keyed by the **lowercased** site name
//! (`scan_sites` normalises discovered directory names - keeping already-valid
//! names and slugifying the rest, both lowercase; the `Site` constructors
//! lowercase too). Unlike the proxy's host path, the IPC mutation
//! path has no `host::normalise`, so [`apply`] lowercases the request `name`
//! itself before every lookup - otherwise `yerd use Blog 8.4` would look up
//! `"Blog"`, miss the stored `"blog"`, and wrongly report "not found".

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use yerd_config::{
    Config, DomainDelta, SiteOverride, SiteProcessesConfigEntry, WorktreeEntry, WorktreeRequest,
};
use yerd_core::laravel_app::AppFramework;
use yerd_core::site_process::{SiteProcess, SiteProcessDefaultField, SiteProcessSet};
use yerd_core::worktree::names::{branch_label, linked_site_name, unique_label};
use yerd_core::worktree::{WorktreeAddition, WorktreeState};
use yerd_core::{AppChoice, AppKind, Language};
use yerd_core::{
    Domain, PhpVersion, ProxyRule, ProxySite, ResponseHeader, RouteRule, Site, SiteKind,
    SiteRouter, UpstreamTarget,
};
use yerd_i18n::tr;
use yerd_ipc::{ErrorCode, Request, SiteProcessSpec};

/// A mutation that could not be applied. The inner string is a
/// human-readable message; [`error_code`] maps the variant to the wire
/// [`ErrorCode`].
#[derive(Debug, thiserror::Error)]
pub enum MutateError {
    /// The named site (or resource) does not exist.
    #[error("{0}")]
    NotFound(String),
    /// A site with that name is already registered.
    #[error("{0}")]
    AlreadyExists(String),
    /// The request was structurally rejected (bad path or bad site name).
    #[error("{0}")]
    Invalid(String),
    /// A setting value failed validation (a site-process definition, its
    /// per-site overrides, or the global site-process defaults).
    #[error("{0}")]
    InvalidSetting(String),
    /// No port is free for the change, such as every LAN port being taken.
    #[error("{0}")]
    NoFreePort(String),
}

/// A successfully applied mutation, carrying a one-line summary for the daemon
/// log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    /// Short description of what changed. Always English, like the rest of the
    /// log, whatever language the user picked.
    pub summary: String,
}

/// The `cfg.overrides` key for a parked site: its `document_root` stringified
/// with `to_string_lossy`. This MUST match the key `startup::scan_sites`
/// computes when it re-applies overrides - both derive from the same
/// `DirEntry::path()` (the router's parked site was built from it, and
/// `Site::document_root` returns it verbatim, uncanonicalised), so the strings
/// are byte-identical. Do not canonicalise one side independently.
fn override_key(site: &Site) -> String {
    site.document_root().to_string_lossy().into_owned()
}

/// The `NotFound` error for a site-only command, naming a whole-host proxy of
/// the same name when there is one so the user is not left wondering why the
/// name they just used with `yerd proxy add` is unknown here.
///
/// `name_lc` must already be lowercased, as every handler lowercases the request
/// name before looking anything up.
pub(crate) fn not_found_site(cfg: &Config, name_lc: &str) -> MutateError {
    let lang = cfg.language.unwrap_or_default();
    if cfg.proxies.iter().any(|p| p.name() == name_lc) {
        MutateError::NotFound(tr!(lang, "daemon-mutate-no-site-is-proxy", name = name_lc))
    } else {
        MutateError::NotFound(tr!(lang, "daemon-mutate-no-site", name = name_lc))
    }
}

/// Apply a mutation [`Request`] to `cfg` in place.
///
/// `router` is the **pre-mutation** live router - read here so a `SetPhp` on a
/// parked site can recover that site's `document_root`. `canonical` is the
/// already-canonicalised directory for `Park`/`Link`. `default_php` is the
/// version a newly linked site gets; the site is unpinned and follows it.
///
/// Pure: no filesystem, clock, or environment access. Only the site-, group- and
/// favourite-mutation variants and the global default-PHP switch are handled;
/// anything else is [`MutateError::Invalid`] (the I/O wrapper never routes
/// `Ping`/`ListSites` here). The group and favourite variants ignore
/// `router`/`canonical`/`default_php`, since both are config-only overlays. The
/// default-PHP switch ignores `router`/`canonical` and only sets
/// `cfg.php.default`; its legacy and installed checks stay in the I/O wrapper.
pub fn apply(
    cfg: &mut Config,
    router: &SiteRouter,
    req: &Request,
    canonical: Option<PathBuf>,
    default_php: PhpVersion,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    match req {
        Request::Park { .. } => apply_park(cfg, canonical),
        Request::Link { name, .. } => apply_link(cfg, name, canonical, default_php),
        Request::Unpark { path } => Ok(apply_unpark(cfg, path)),
        Request::Unlink { name } => apply_unlink(cfg, router, name),
        Request::SetPhp { name, version } => apply_set_php(cfg, router, name, *version),
        Request::ClearPhp { name } => apply_clear_php(cfg, router, name),
        Request::SetSecure { name, secure } => apply_set_secure(cfg, router, name, *secure),
        Request::SetWordpressAutoLogin {
            name,
            enabled,
            user,
        } => apply_set_wordpress_auto_login(cfg, router, name, *enabled, user.clone()),
        Request::SetFrontController { name, enabled } => {
            apply_set_front_controller(cfg, router, name, *enabled)
        }
        Request::AddDomain { name, domain } => apply_add_domain(cfg, router, name, domain),
        Request::RemoveDomain { name, domain } => apply_remove_domain(cfg, router, name, domain),
        Request::SetPrimaryDomain { name, domain } => {
            apply_set_primary_domain(cfg, router, name, domain)
        }
        Request::ResetDomains { name } => apply_reset_domains(cfg, router, name),
        Request::AddProxy { name, url } => apply_add_proxy(cfg, router, name, url),
        Request::RemoveProxy { name } => apply_remove_proxy(cfg, name),
        Request::AddProxyRule { site, prefix, url } => {
            apply_add_proxy_rule(cfg, router, site, prefix, url)
        }
        Request::RemoveProxyRule { site, prefix } => {
            apply_remove_proxy_rule(cfg, router, site, prefix)
        }
        Request::UpdateProxy { name, url } => apply_update_proxy(cfg, name, url),
        Request::UpdateProxyRule { site, prefix, url } => {
            apply_update_proxy_rule(cfg, router, site, prefix, url)
        }
        Request::AddRouteRule {
            site,
            prefix,
            target,
        } => apply_add_route_rule(cfg, router, site, prefix, target),
        Request::RemoveRouteRule { site, prefix } => {
            apply_remove_route_rule(cfg, router, site, prefix)
        }
        Request::SetResponseHeader { site, name, value } => {
            apply_set_response_header(cfg, router, site, name, value)
        }
        Request::RemoveResponseHeader { site, name } => {
            apply_remove_response_header(cfg, router, site, name)
        }
        Request::CreateGroup { name } => apply_create_group(cfg, name),
        Request::DeleteGroup { name } => Ok(apply_delete_group(cfg, name)),
        Request::SetGroupOrder { order } => apply_set_group_order(cfg, order),
        Request::SetSiteGroup { site, group } => apply_set_site_group(cfg, site, group.as_deref()),
        Request::RenameGroup { from, to } => apply_rename_group(cfg, from, to),
        Request::SetSiteFavourite { site, favourite } => {
            apply_set_site_favourite(cfg, site, *favourite)
        }
        Request::SetExternalApp { kind, site, choice } => {
            apply_set_external_app(cfg, *kind, site.as_deref(), choice.as_ref())
        }
        Request::AddSiteProcess { .. }
        | Request::UpdateSiteProcess { .. }
        | Request::RemoveSiteProcess { .. }
        | Request::SetSiteProcessSettings { .. }
        | Request::SetSiteProcessDefaults { .. } => apply_site_process(cfg, router, req),
        Request::SetLaravelRustServer { site, enabled } => {
            apply_set_app_server(cfg, router, site, *enabled, AppFramework::Rust)
        }
        Request::SetLaravelGoServer { site, enabled } => {
            apply_set_app_server(cfg, router, site, *enabled, AppFramework::Go)
        }
        Request::SetDefaultPhp { version } => Ok(apply_set_default_php(cfg, *version)),
        _ => Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-unsupported-request"
        ))),
    }
}

fn apply_set_default_php(cfg: &mut Config, version: PhpVersion) -> Applied {
    cfg.php.default = version;
    Applied {
        summary: format!("default php={version}"),
    }
}

fn apply_park(cfg: &mut Config, canonical: Option<PathBuf>) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let path = canonical
        .ok_or_else(|| MutateError::Invalid(tr!(lang, "daemon-mutate-park-needs-path")))?;
    let stored = path.to_string_lossy().into_owned();
    let added = cfg.parked.paths.insert(stored.clone());
    Ok(Applied {
        summary: if added {
            tr!(
                yerd_core::Language::En,
                "daemon-mutate-parked",
                path = stored
            )
        } else {
            tr!(
                yerd_core::Language::En,
                "daemon-mutate-already-parked",
                path = stored
            )
        },
    })
}

/// Links `name` at `canonical`. A parked-side domain delta for that document
/// root is promoted to the linked side (keyed by name), so a customised parked
/// site keeps its domains when linked; `apply_unlink` reverses this.
fn apply_link(
    cfg: &mut Config,
    name: &str,
    canonical: Option<PathBuf>,
    default_php: PhpVersion,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let path = canonical
        .ok_or_else(|| MutateError::Invalid(tr!(lang, "daemon-mutate-link-needs-path")))?;
    let mut site = Site::linked(name, path, default_php).map_err(|e| {
        MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-invalid-site-name",
            error = e.to_string()
        ))
    })?;
    site.set_php_pinned(false);
    let name_lc = site.name().to_owned();
    if cfg.linked.iter().any(|s| s.name() == name_lc) {
        return Err(MutateError::AlreadyExists(tr!(
            lang,
            "daemon-mutate-already-linked",
            name = name_lc
        )));
    }
    let docroot_key = override_key(&site);
    if let Some(delta) = cfg.domains.parked.remove(&docroot_key) {
        cfg.domains.linked.insert(name_lc.clone(), delta);
    }
    if let Some(rules) = cfg.proxy_rules.parked.remove(&docroot_key) {
        cfg.proxy_rules.linked.insert(name_lc.clone(), rules);
    }
    if let Some(rules) = cfg.route_rules.parked.remove(&docroot_key) {
        cfg.route_rules.linked.insert(name_lc.clone(), rules);
    }
    if let Some(headers) = cfg.response_headers.parked.remove(&docroot_key) {
        cfg.response_headers.linked.insert(name_lc.clone(), headers);
    }
    if let Some(entry) = cfg.site_processes.parked.remove(&docroot_key) {
        cfg.site_processes.linked.insert(name_lc.clone(), entry);
    }
    if let Some(port) = cfg.laravel_rust.parked.remove(&docroot_key) {
        cfg.laravel_rust.linked.insert(name_lc.clone(), port);
    }
    if let Some(port) = cfg.laravel_go.parked.remove(&docroot_key) {
        cfg.laravel_go.linked.insert(name_lc.clone(), port);
    }
    if let Some(port) = cfg.lan_ports.parked.remove(&docroot_key) {
        cfg.lan_ports.linked.insert(name_lc.clone(), port);
    }
    if let Some(at) = cfg.added.parked.get(&docroot_key).copied() {
        cfg.added.linked.insert(name_lc.clone(), at);
    }
    cfg.linked.push(site);
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-linked",
            name = name_lc
        ),
    })
}

/// Operates on the request `path` verbatim (not `canonical`): parked roots are
/// stored as the canonical String produced at park time, so an exact `remove` is
/// an identity match. Deliberately *not* canonicalised by the I/O wrapper, so a
/// root deleted from disk is still removable. Idempotent - an absent path is a
/// successful no-op, mirroring `Park`'s insert. Also drops the parked-side
/// domain deltas, proxy rules, route rules and response headers under this
/// root, so a later re-park does not inherit stale settings. An entry whose
/// directory is still the child of another parked root (nested roots) stays
/// discoverable as a parked site, so it is kept.
fn apply_unpark(cfg: &mut Config, path: &str) -> Applied {
    let removed = cfg.parked.paths.remove(path);
    let remaining = &cfg.parked.paths;
    let keep = |docroot: &str| !is_under_root(docroot, path) || parent_in(remaining, docroot);
    cfg.domains.parked.retain(|docroot, _| keep(docroot));
    cfg.proxy_rules.parked.retain(|docroot, _| keep(docroot));
    cfg.route_rules.parked.retain(|docroot, _| keep(docroot));
    cfg.site_processes.parked.retain(|docroot, _| keep(docroot));
    cfg.laravel_rust.parked.retain(|docroot, _| keep(docroot));
    cfg.laravel_go.parked.retain(|docroot, _| keep(docroot));
    cfg.lan_ports.parked.retain(|docroot, _| keep(docroot));
    cfg.response_headers
        .parked
        .retain(|docroot, _| keep(docroot));
    Applied {
        summary: if removed {
            tr!(
                yerd_core::Language::En,
                "daemon-mutate-unparked",
                path = path
            )
        } else {
            tr!(
                yerd_core::Language::En,
                "daemon-mutate-not-parked",
                path = path
            )
        },
    }
}

/// True when `docroot` is `root` itself or a path beneath it. Compares path
/// components without touching the filesystem, so `/srv-backup/app` is not
/// under `/srv` and everything is under `/`.
fn is_under_root(docroot: &str, root: &str) -> bool {
    docroot == root || std::path::Path::new(docroot).starts_with(root)
}

/// Unlinks `name`. Its linked-side domain delta is migrated back to the parked
/// side (keyed by document-root) when the directory is still an immediate child
/// of a parked root and will thus re-appear as a parked site - the reverse of
/// `apply_link`'s promotion; otherwise the site vanishes and the delta is dropped.
/// Site processes and the Laravel Rust and Laravel Go ports move back the same way, except
/// that an entry the parked site already has (added while a link aliased its
/// folder) is kept rather than overwritten.
fn apply_unlink(cfg: &mut Config, router: &SiteRouter, name: &str) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = name.to_ascii_lowercase();
    let Some(site) = cfg.linked.iter().find(|s| s.name() == name_lc) else {
        return Err(unlink_not_found(cfg, router, lang, &name_lc));
    };
    let docroot_key = override_key(site);
    let reparks = parent_is_parked_root(cfg, &docroot_key);
    cfg.linked.retain(|s| s.name() != name_lc);
    let target = reparks.then_some(docroot_key.as_str());
    repark_replacing(
        &mut cfg.domains.linked,
        &mut cfg.domains.parked,
        &name_lc,
        target,
    );
    repark_replacing(
        &mut cfg.proxy_rules.linked,
        &mut cfg.proxy_rules.parked,
        &name_lc,
        target,
    );
    repark_replacing(
        &mut cfg.route_rules.linked,
        &mut cfg.route_rules.parked,
        &name_lc,
        target,
    );
    repark_replacing(
        &mut cfg.response_headers.linked,
        &mut cfg.response_headers.parked,
        &name_lc,
        target,
    );
    repark_keeping(
        &mut cfg.laravel_rust.linked,
        &mut cfg.laravel_rust.parked,
        &name_lc,
        target,
    );
    repark_keeping(
        &mut cfg.laravel_go.linked,
        &mut cfg.laravel_go.parked,
        &name_lc,
        target,
    );
    repark_keeping(
        &mut cfg.lan_ports.linked,
        &mut cfg.lan_ports.parked,
        &name_lc,
        target,
    );
    repark_site_processes(cfg, lang, &name_lc, target)?;
    let added_at = cfg.added.linked.remove(&name_lc);
    if reparks {
        cfg.added
            .parked
            .entry(docroot_key)
            .or_insert(added_at.unwrap_or(0));
    }
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-unlinked",
            name = name_lc
        ),
    })
}

fn unlink_not_found(
    cfg: &Config,
    router: &SiteRouter,
    lang: Language,
    name_lc: &str,
) -> MutateError {
    if router.get(name_lc).is_some() {
        MutateError::NotFound(tr!(lang, "daemon-mutate-unlink-parked", name = name_lc))
    } else {
        not_found_site(cfg, name_lc)
    }
}

/// Remove `name`'s linked entry and, when it reparks under `docroot_key`, move
/// it to the parked side, overwriting any parked entry.
fn repark_replacing<V>(
    linked: &mut BTreeMap<String, V>,
    parked: &mut BTreeMap<String, V>,
    name: &str,
    docroot_key: Option<&str>,
) {
    if let (Some(value), Some(key)) = (linked.remove(name), docroot_key) {
        parked.insert(key.to_owned(), value);
    }
}

/// Like [`repark_replacing`], but keeps a parked entry that already exists.
fn repark_keeping<V>(
    linked: &mut BTreeMap<String, V>,
    parked: &mut BTreeMap<String, V>,
    name: &str,
    docroot_key: Option<&str>,
) {
    if let (Some(value), Some(key)) = (linked.remove(name), docroot_key) {
        parked.entry(key.to_owned()).or_insert(value);
    }
}

/// Move `name`'s site processes to the parked side unless the parked site
/// already has some, retargeting its app servers at the parked twin's ports.
fn repark_site_processes(
    cfg: &mut Config,
    lang: Language,
    name: &str,
    docroot_key: Option<&str>,
) -> Result<(), MutateError> {
    let Some(entry) = cfg.site_processes.linked.remove(name) else {
        return Ok(());
    };
    let Some(key) = docroot_key else {
        return Ok(());
    };
    if cfg.site_processes.parked.contains_key(key) {
        return Ok(());
    }
    let rust_twin = cfg.laravel_rust.parked.get(key).copied();
    let go_twin = cfg.laravel_go.parked.get(key).copied();
    let entry = retarget_app_server(lang, entry, AppFramework::Rust, rust_twin)?;
    let entry = retarget_app_server(lang, entry, AppFramework::Go, go_twin)?;
    cfg.site_processes.parked.insert(key.to_owned(), entry);
    Ok(())
}

/// Point `framework`'s managed server process carried over by an unlink at
/// the parked twin's own port in that framework's table, so the moved process
/// never waits on the released linked port. Left alone when the twin has no
/// port or the process already matches.
fn retarget_app_server(
    lang: Language,
    mut entry: SiteProcessesConfigEntry,
    framework: AppFramework,
    port: Option<u16>,
) -> Result<SiteProcessesConfigEntry, MutateError> {
    let Some(port) = port else {
        return Ok(entry);
    };
    let tcp = yerd_core::site_process::Readiness::Tcp(port);
    let stale = entry
        .set
        .get(framework.server_process_name())
        .is_some_and(|p| p.readiness() != Some(&tcp));
    if !stale {
        return Ok(entry);
    }
    let wanted = yerd_core::laravel_app::server_process(framework, port)
        .map_err(|e| invalid_process(lang, &e))?;
    let processes = entry
        .set
        .processes()
        .iter()
        .map(|p| {
            if p.name() == framework.server_process_name() {
                wanted.clone()
            } else {
                p.clone()
            }
        })
        .collect();
    replace_processes(lang, &mut entry, processes)?;
    Ok(entry)
}

/// True when `docroot`'s immediate parent is a parked root, so unlinking the
/// directory lets `scan_sites` rediscover it as a parked site (whose delta is
/// keyed by this same `docroot`). Pure string logic over already-canonical
/// paths, matching `scan_sites`' `<root>/<child>` document-root derivation.
fn parent_is_parked_root(cfg: &Config, docroot: &str) -> bool {
    parent_in(&cfg.parked.paths, docroot)
}

fn parent_in(roots: &std::collections::BTreeSet<String>, docroot: &str) -> bool {
    std::path::Path::new(docroot)
        .parent()
        .and_then(std::path::Path::to_str)
        .is_some_and(|parent| roots.contains(parent))
}

fn apply_set_php(
    cfg: &mut Config,
    router: &SiteRouter,
    name: &str,
    version: PhpVersion,
) -> Result<Applied, MutateError> {
    let name_lc = name.to_ascii_lowercase();
    if let Some(site) = cfg.linked.iter_mut().find(|s| s.name() == name_lc) {
        site.set_php(version);
        site.set_php_pinned(true);
        Ok(Applied {
            summary: tr!(
                yerd_core::Language::En,
                "daemon-mutate-uses-php",
                name = name_lc,
                version = version.to_string()
            ),
        })
    } else if let Some(parked) = router.get(&name_lc) {
        let key = override_key(parked);
        cfg.overrides.entry(key).or_default().php = Some(version);
        Ok(Applied {
            summary: tr!(
                yerd_core::Language::En,
                "daemon-mutate-uses-php",
                name = name_lc,
                version = version.to_string()
            ),
        })
    } else {
        Err(not_found_site(cfg, &name_lc))
    }
}

/// Unpins a linked site, or drops `php` from a parked site's override (and the
/// override once it is empty).
fn apply_clear_php(
    cfg: &mut Config,
    router: &SiteRouter,
    name: &str,
) -> Result<Applied, MutateError> {
    let name_lc = name.to_ascii_lowercase();
    if let Some(site) = cfg.linked.iter_mut().find(|s| s.name() == name_lc) {
        site.set_php_pinned(false);
    } else if let Some(parked) = router.get(&name_lc) {
        let key = override_key(parked);
        if let Some(ov) = cfg.overrides.get_mut(&key) {
            ov.php = None;
            if *ov == yerd_config::SiteOverride::default() {
                cfg.overrides.remove(&key);
            }
        }
    } else {
        return Err(not_found_site(cfg, &name_lc));
    }
    Ok(Applied {
        summary: format!("{name_lc} php=default"),
    })
}

fn apply_set_secure(
    cfg: &mut Config,
    router: &SiteRouter,
    name: &str,
    secure: bool,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = name.to_ascii_lowercase();
    if let Some(site) = cfg.linked.iter_mut().find(|s| s.name() == name_lc) {
        site.set_secure(secure);
        Ok(Applied {
            summary: format!("{name_lc} secure={secure}"),
        })
    } else if let Some(parked) = router.get(&name_lc) {
        let key = override_key(parked);
        cfg.overrides.entry(key).or_default().secure = Some(secure);
        Ok(Applied {
            summary: format!("{name_lc} secure={secure}"),
        })
    } else if let Some(proxy) = cfg.proxies.iter_mut().find(|p| p.name() == name_lc) {
        proxy.set_secure(secure);
        Ok(Applied {
            summary: format!("proxy {name_lc} secure={secure}"),
        })
    } else {
        Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-site",
            name = name_lc
        )))
    }
}

/// Reject a proxy/rule target that would loop back into Yerd via a `.tld` host.
///
/// The loopback-on-own-*port* loop (a target like `127.0.0.1:<bound-port>`) is
/// checked separately in [`crate::ipc_server`], where the *actively bound* proxy
/// port is known - a runtime fact this pure layer can't see.
fn reject_loop_target(cfg: &Config, target: &UpstreamTarget) -> Result<(), MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let host = target.host();
    let dotted = format!(".{}", cfg.tld.as_str());
    if host == cfg.tld.as_str() || host.ends_with(&dotted) {
        return Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-proxy-loop",
            tld = cfg.tld.as_str()
        )));
    }
    Ok(())
}

/// Parse and loop-check a proxy upstream, shared by add and update so both
/// accept exactly the same targets.
fn parse_upstream(cfg: &Config, url: &str) -> Result<UpstreamTarget, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let target = UpstreamTarget::from_url_str(url).map_err(|e| {
        MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-invalid-proxy-target",
            error = e.to_string()
        ))
    })?;
    reject_loop_target(cfg, &target)?;
    Ok(target)
}

/// The per-site service that owns a path rule, found by
/// [`managed_rule_service`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ManagedRule<'a> {
    /// The service type's display name, e.g. `Reverb`.
    pub service: &'static str,
    /// The owning instance's wire id, e.g. `reverb:app`.
    pub wire_id: &'a str,
}

/// The service instance that owns `site_lc`'s path rule at `prefix`, if any.
/// A per-site service with a
/// [`proxy_path`](yerd_services::ServiceDefinition::proxy_path) (Reverb's
/// `/app`) re-points that rule at its own loopback port whenever it is added,
/// re-linked, or has its port changed, so a direct edit would be silently
/// undone. `site_lc` is the lowercased site name (not a parked docroot); the
/// match against the instance's site is case-insensitive.
pub(crate) fn managed_rule_service<'a>(
    cfg: &'a Config,
    site_lc: &str,
    prefix: &str,
) -> Option<ManagedRule<'a>> {
    let wanted = normalize_prefix(prefix);
    let registry = crate::services::registry();
    cfg.services.instances.iter().find_map(|(wire, inst)| {
        let site = inst.site.as_deref()?;
        if !site.eq_ignore_ascii_case(site_lc) {
            return None;
        }
        let (type_id, _) = crate::services::parse_wire_id(wire);
        let def = registry.get(&type_id)?;
        (def.proxy_path()? == wanted).then(|| ManagedRule {
            service: def.display_name(),
            wire_id: wire.as_str(),
        })
    })
}

/// Normalise a rule prefix's trailing slash the same way
/// [`yerd_core::ProxyRule::new`] does, so removal matches a stored rule.
fn normalize_prefix(prefix: &str) -> String {
    let mut p = prefix.to_owned();
    while p.len() > 1 && p.ends_with('/') {
        p.pop();
    }
    p
}

/// Register a whole-host proxy. Rejects a name that collides with a linked site,
/// a parked site (via the pre-mutation `router`), or an existing proxy, a name
/// whose apex is already a routed domain (a dotted proxy name would otherwise
/// silently shadow it), and a looping target.
fn apply_add_proxy(
    cfg: &mut Config,
    router: &SiteRouter,
    name: &str,
    url: &str,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let target = parse_upstream(cfg, url)?;
    let proxy = ProxySite::new(name, target).map_err(|e| MutateError::Invalid(e.to_string()))?;
    let name_lc = proxy.name().to_owned();
    if router.get(&name_lc).is_some() || cfg.proxies.iter().any(|p| p.name() == name_lc) {
        return Err(MutateError::AlreadyExists(tr!(
            lang,
            "daemon-mutate-name-taken",
            name = name_lc
        )));
    }
    let apex = Domain::apex(&name_lc);
    if let Some(owner) = router.domain_owner(&apex) {
        return Err(MutateError::AlreadyExists(tr!(
            lang,
            "daemon-mutate-domain-routed",
            domain = apex.to_fqdn(cfg.tld.as_str()),
            owner = owner.to_string()
        )));
    }
    cfg.proxies.push(proxy);
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-proxy-added",
            name = name_lc,
            url = url
        ),
    })
}

/// Remove a whole-host proxy by name, pruning its domain delta and response
/// headers so a re-added proxy of the same name starts from the defaults.
fn apply_remove_proxy(cfg: &mut Config, name: &str) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = name.to_ascii_lowercase();
    let before = cfg.proxies.len();
    cfg.proxies.retain(|p| p.name() != name_lc);
    if cfg.proxies.len() == before {
        return Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-proxy",
            name = name_lc
        )));
    }
    cfg.domains.proxy.remove(&name_lc);
    cfg.response_headers.proxy.remove(&name_lc);
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-proxy-removed",
            name = name_lc
        ),
    })
}

/// Replace a whole-host proxy's upstream, leaving its name, HTTPS flag and
/// domain delta untouched.
fn apply_update_proxy(cfg: &mut Config, name: &str, url: &str) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let target = parse_upstream(cfg, url)?;
    let name_lc = name.to_ascii_lowercase();
    let Some(proxy) = cfg.proxies.iter_mut().find(|p| p.name() == name_lc) else {
        return Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-proxy",
            name = name_lc
        )));
    };
    proxy.set_target(target);
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-proxy-updated",
            name = name_lc,
            url = url
        ),
    })
}

/// The per-site storage key, shared by `proxy_rules`, `route_rules` and the
/// site side of `response_headers` (see [`resolve_header_target`]):
/// linked sites key by name, parked sites by document-root (matching
/// `[[overrides]]`). Returns `None` if the site is unknown to the pre-mutation
/// router.
pub(crate) fn site_rule_key(router: &SiteRouter, name_lc: &str) -> Option<(bool, String)> {
    let site = router.get(name_lc)?;
    match site.kind() {
        SiteKind::Linked => Some((true, name_lc.to_owned())),
        SiteKind::Parked => Some((false, override_key(site))),
    }
}

/// Add a path-prefix proxy rule to an existing site.
fn apply_add_proxy_rule(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    prefix: &str,
    url: &str,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = site.to_ascii_lowercase();
    let target = parse_upstream(cfg, url)?;
    let rule = ProxyRule::new(prefix, target).map_err(|e| {
        MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-invalid-rule-prefix",
            error = e.to_string()
        ))
    })?;
    let (linked, key) =
        site_rule_key(router, &name_lc).ok_or_else(|| not_found_site(cfg, &name_lc))?;
    let map = if linked {
        &mut cfg.proxy_rules.linked
    } else {
        &mut cfg.proxy_rules.parked
    };
    let rules = map.entry(key).or_default();
    if rules.iter().any(|r| r.prefix() == rule.prefix()) {
        return Err(MutateError::AlreadyExists(tr!(
            lang,
            "daemon-mutate-proxy-rule-exists",
            name = name_lc.as_str(),
            prefix = rule.prefix()
        )));
    }
    let summary = tr!(
        yerd_core::Language::En,
        "daemon-mutate-proxy-rule-added",
        name = name_lc.as_str(),
        prefix = rule.prefix(),
        url = url
    );
    rules.push(rule);
    Ok(Applied { summary })
}

/// Replace a site path rule's upstream, leaving its site and prefix untouched.
fn apply_update_proxy_rule(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    prefix: &str,
    url: &str,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let target = parse_upstream(cfg, url)?;
    let name_lc = site.to_ascii_lowercase();
    let wanted = normalize_prefix(prefix);
    let managed = managed_rule_service(cfg, &name_lc, &wanted)
        .map(|m| (m.service.to_owned(), m.wire_id.to_owned()));
    let (linked, key) =
        site_rule_key(router, &name_lc).ok_or_else(|| not_found_site(cfg, &name_lc))?;
    let map = if linked {
        &mut cfg.proxy_rules.linked
    } else {
        &mut cfg.proxy_rules.parked
    };
    let Some(rule) = map
        .get_mut(&key)
        .and_then(|rules| rules.iter_mut().find(|r| r.prefix() == wanted))
    else {
        return Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-proxy-rule",
            name = name_lc.as_str(),
            prefix = wanted.as_str()
        )));
    };
    if let Some((service, wire_id)) = managed {
        return Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-rule-managed",
            name = name_lc.as_str(),
            prefix = wanted.as_str(),
            service = service,
            id = wire_id
        )));
    }
    rule.set_target(target);
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-proxy-rule-updated",
            name = name_lc,
            prefix = wanted,
            url = url
        ),
    })
}

/// Remove a path-prefix proxy rule from a site, pruning the site's entry when
/// its last rule goes so the config round-trips to a byte-identical state.
fn apply_remove_proxy_rule(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    prefix: &str,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = site.to_ascii_lowercase();
    let wanted = normalize_prefix(prefix);
    let (linked, key) =
        site_rule_key(router, &name_lc).ok_or_else(|| not_found_site(cfg, &name_lc))?;
    let map = if linked {
        &mut cfg.proxy_rules.linked
    } else {
        &mut cfg.proxy_rules.parked
    };
    let Some(rules) = map.get_mut(&key) else {
        return Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-proxy-rule",
            name = name_lc.as_str(),
            prefix = wanted.as_str()
        )));
    };
    let before = rules.len();
    rules.retain(|r| r.prefix() != wanted);
    if rules.len() == before {
        return Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-proxy-rule",
            name = name_lc.as_str(),
            prefix = wanted.as_str()
        )));
    }
    if rules.is_empty() {
        map.remove(&key);
    }
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-proxy-rule-removed",
            name = name_lc,
            prefix = wanted
        ),
    })
}

/// Add a path-prefix routing rule to an existing site.
///
/// The target's existence is deliberately **not** checked here: this module is
/// pure, the file may legitimately appear later, and request-time containment
/// is the real security boundary anyway.
fn apply_add_route_rule(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    prefix: &str,
    target: &str,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = site.to_ascii_lowercase();
    let rule = RouteRule::new(prefix, target).map_err(|e| {
        MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-invalid-route-rule",
            error = e.to_string()
        ))
    })?;
    let (linked, key) =
        site_rule_key(router, &name_lc).ok_or_else(|| not_found_site(cfg, &name_lc))?;
    let map = if linked {
        &mut cfg.route_rules.linked
    } else {
        &mut cfg.route_rules.parked
    };
    let rules = map.entry(key).or_default();
    if rules.iter().any(|r| r.prefix() == rule.prefix()) {
        return Err(MutateError::AlreadyExists(tr!(
            lang,
            "daemon-mutate-route-rule-exists",
            name = name_lc.as_str(),
            prefix = rule.prefix()
        )));
    }
    let summary = tr!(
        yerd_core::Language::En,
        "daemon-mutate-route-added",
        name = name_lc.as_str(),
        prefix = rule.prefix(),
        target = target
    );
    rules.push(rule);
    Ok(Applied { summary })
}

/// Remove a path-prefix routing rule from a site, pruning the site's entry when
/// its last rule goes so the config round-trips to a byte-identical state.
fn apply_remove_route_rule(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    prefix: &str,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = site.to_ascii_lowercase();
    let wanted = normalize_prefix(prefix);
    let (linked, key) =
        site_rule_key(router, &name_lc).ok_or_else(|| not_found_site(cfg, &name_lc))?;
    let map = if linked {
        &mut cfg.route_rules.linked
    } else {
        &mut cfg.route_rules.parked
    };
    let Some(rules) = map.get_mut(&key) else {
        return Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-route-rule",
            name = name_lc.as_str(),
            prefix = wanted.as_str()
        )));
    };
    let before = rules.len();
    rules.retain(|r| r.prefix() != wanted);
    if rules.len() == before {
        return Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-route-rule",
            name = name_lc.as_str(),
            prefix = wanted.as_str()
        )));
    }
    if rules.is_empty() {
        map.remove(&key);
    }
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-route-removed",
            name = name_lc,
            prefix = wanted
        ),
    })
}

/// The site-process arms of [`apply`].
fn apply_site_process(
    cfg: &mut Config,
    router: &SiteRouter,
    req: &Request,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    match req {
        Request::AddSiteProcess { site, process } => {
            apply_add_site_process(cfg, router, site, process)
        }
        Request::UpdateSiteProcess {
            site,
            name,
            process,
        } => apply_update_site_process(cfg, router, site, name, process),
        Request::RemoveSiteProcess { site, name } => {
            apply_remove_site_process(cfg, router, site, name)
        }
        Request::SetSiteProcessSettings {
            site,
            idle_timeout_minutes,
            wake_on_shared,
            reset_idle_timeout,
            reset_wake_on_shared,
        } => apply_set_site_process_settings(
            cfg,
            router,
            site,
            SettingsPatch {
                idle_timeout_minutes: *idle_timeout_minutes,
                wake_on_shared: *wake_on_shared,
                reset_idle_timeout: *reset_idle_timeout,
                reset_wake_on_shared: *reset_wake_on_shared,
            },
        ),
        Request::SetSiteProcessDefaults {
            idle_minutes,
            hold_secs,
            failure_cooldown_secs,
            run_timeout_secs,
            alive_secs,
            stop_grace_secs,
            wake_on_shared,
            log_max_mb,
            reset,
        } => apply_set_site_process_defaults(
            cfg,
            &DefaultsPatch {
                idle_minutes: *idle_minutes,
                hold_secs: *hold_secs,
                failure_cooldown_secs: *failure_cooldown_secs,
                run_timeout_secs: *run_timeout_secs,
                alive_secs: *alive_secs,
                stop_grace_secs: *stop_grace_secs,
                wake_on_shared: *wake_on_shared,
                log_max_mb: *log_max_mb,
                reset: reset.clone(),
            },
        ),
        _ => Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-unsupported-request"
        ))),
    }
}

/// Build a validated definition from its wire form.
fn site_process_from_spec(
    lang: Language,
    spec: &SiteProcessSpec,
) -> Result<SiteProcess, MutateError> {
    SiteProcess::new(
        &spec.name,
        &spec.command,
        spec.cwd.as_deref(),
        spec.kind,
        spec.mode,
        spec.readiness.clone(),
        spec.stop_signal,
        spec.stop_grace_secs,
    )
    .map_err(|e| invalid_process(lang, &e))
}

/// The `InvalidSetting` error for a process definition that failed validation.
fn invalid_process(lang: Language, error: &dyn std::fmt::Display) -> MutateError {
    MutateError::InvalidSetting(tr!(
        lang,
        "daemon-mutate-invalid-process",
        error = error.to_string()
    ))
}

/// The site's `[site_processes]` entry (created empty when absent), keyed like
/// every per-site table by [`site_rule_key`].
fn site_process_entry<'a>(
    cfg: &'a mut Config,
    router: &SiteRouter,
    name_lc: &str,
) -> Result<&'a mut SiteProcessesConfigEntry, MutateError> {
    let (linked, key) =
        site_rule_key(router, name_lc).ok_or_else(|| not_found_site(cfg, name_lc))?;
    let map = if linked {
        &mut cfg.site_processes.linked
    } else {
        &mut cfg.site_processes.parked
    };
    Ok(map.entry(key).or_default())
}

/// Replace `entry`'s definitions with `processes`, revalidating the set.
fn replace_processes(
    lang: Language,
    entry: &mut SiteProcessesConfigEntry,
    processes: Vec<SiteProcess>,
) -> Result<(), MutateError> {
    entry.set = SiteProcessSet::new(
        entry.set.idle_timeout_minutes(),
        entry.set.wake_on_shared(),
        processes,
    )
    .map_err(|e| {
        MutateError::InvalidSetting(tr!(
            lang,
            "daemon-mutate-invalid-processes",
            error = e.to_string()
        ))
    })?;
    Ok(())
}

/// Drop the site's `[site_processes]` entry when nothing is left in it, so the
/// config round-trips to a byte-identical state.
fn prune_site_process_entry(cfg: &mut Config, router: &SiteRouter, name_lc: &str) {
    if let Some((linked, key)) = site_rule_key(router, name_lc) {
        let map = if linked {
            &mut cfg.site_processes.linked
        } else {
            &mut cfg.site_processes.parked
        };
        if map
            .get(&key)
            .is_some_and(SiteProcessesConfigEntry::is_empty)
        {
            map.remove(&key);
        }
    }
}

/// Add a process definition to a site.
fn apply_add_site_process(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    spec: &SiteProcessSpec,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = site.to_ascii_lowercase();
    let process = site_process_from_spec(lang, spec)?;
    let entry = site_process_entry(cfg, router, &name_lc)?;
    if entry.set.get(process.name()).is_some() {
        return Err(MutateError::AlreadyExists(tr!(
            lang,
            "daemon-mutate-process-exists",
            name = name_lc.as_str(),
            process = process.name()
        )));
    }
    let summary = tr!(
        yerd_core::Language::En,
        "daemon-mutate-process-added",
        process = process.name(),
        name = name_lc.as_str()
    );
    let mut processes = entry.set.processes().to_vec();
    processes.push(process);
    replace_processes(lang, entry, processes)?;
    Ok(Applied { summary })
}

/// Replace a site's process definition in place, keeping its position. The
/// replacement may rename it, but not onto another existing name.
fn apply_update_site_process(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    name: &str,
    spec: &SiteProcessSpec,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = site.to_ascii_lowercase();
    let process = site_process_from_spec(lang, spec)?;
    let entry = site_process_entry(cfg, router, &name_lc)?;
    let mut processes = entry.set.processes().to_vec();
    let Some(index) = processes.iter().position(|p| p.name() == name) else {
        return Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-process",
            name = name_lc.as_str(),
            process = name
        )));
    };
    if process.name() != name && processes.iter().any(|p| p.name() == process.name()) {
        return Err(MutateError::AlreadyExists(tr!(
            lang,
            "daemon-mutate-process-exists",
            name = name_lc.as_str(),
            process = process.name()
        )));
    }
    let summary = tr!(
        yerd_core::Language::En,
        "daemon-mutate-process-updated",
        process = name,
        name = name_lc.as_str()
    );
    if let Some(slot) = processes.get_mut(index) {
        *slot = process;
    }
    replace_processes(lang, entry, processes)?;
    Ok(Applied { summary })
}

/// Remove a process definition from a site, pruning the entry when nothing is
/// left in it.
fn apply_remove_site_process(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    name: &str,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = site.to_ascii_lowercase();
    let entry = site_process_entry(cfg, router, &name_lc)?;
    let mut processes = entry.set.processes().to_vec();
    let before = processes.len();
    processes.retain(|p| p.name() != name);
    let removed = processes.len() != before;
    if removed {
        replace_processes(lang, entry, processes)?;
    }
    prune_site_process_entry(cfg, router, &name_lc);
    if !removed {
        return Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-process",
            name = name_lc.as_str(),
            process = name
        )));
    }
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-process-removed",
            process = name,
            name = name_lc
        ),
    })
}

/// Turn Yerd-managed serving of a `framework` site on (upsert its managed
/// server process for the site's port, keeping its position) or off (remove
/// it). On is refused while a differently named process already waits on the
/// port, so a renamed managed process is never duplicated.
fn apply_set_app_server(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    enabled: bool,
    framework: AppFramework,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = site.to_ascii_lowercase();
    let server = framework.server_process_name();
    let port = crate::laravel_app::configured_port(cfg, router, &name_lc, framework);
    if enabled {
        let port = port.ok_or_else(|| {
            MutateError::NotFound(tr!(
                lang,
                "daemon-mutate-not-framework-site",
                name = name_lc.as_str(),
                framework = framework.label()
            ))
        })?;
        let entry = site_process_entry(cfg, router, &name_lc)?;
        let mut processes = entry.set.processes().to_vec();
        let wanted = yerd_core::laravel_app::server_process(framework, port)
            .map_err(|e| invalid_process(lang, &e))?;
        let tcp = yerd_core::site_process::Readiness::Tcp(port);
        if let Some(other) = processes
            .iter()
            .find(|p| p.name() != server && p.readiness() == Some(&tcp))
        {
            return Err(MutateError::Invalid(tr!(
                lang,
                "daemon-mutate-port-taken-by-process",
                process = other.name(),
                port = port.to_string(),
                server = server
            )));
        }
        match processes.iter_mut().find(|p| p.name() == server) {
            Some(slot) => *slot = wanted,
            None => processes.push(wanted),
        }
        replace_processes(lang, entry, processes)?;
        return Ok(Applied {
            summary: tr!(
                yerd_core::Language::En,
                "daemon-mutate-app-server-on",
                name = name_lc.as_str(),
                port = port.to_string()
            ),
        });
    }
    let entry = site_process_entry(cfg, router, &name_lc)?;
    let mut processes = entry.set.processes().to_vec();
    let before = processes.len();
    processes.retain(|p| p.name() != server);
    if processes.len() != before {
        replace_processes(lang, entry, processes)?;
    }
    prune_site_process_entry(cfg, router, &name_lc);
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-app-server-off",
            name = name_lc
        ),
    })
}

/// A `SetSiteProcessSettings` request's fields.
struct SettingsPatch {
    idle_timeout_minutes: Option<u32>,
    wake_on_shared: Option<bool>,
    reset_idle_timeout: bool,
    reset_wake_on_shared: bool,
}

/// Change a site's process overrides; a reset flag clears an override and
/// wins over a value sent with it.
fn apply_set_site_process_settings(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    patch: SettingsPatch,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = site.to_ascii_lowercase();
    let entry = site_process_entry(cfg, router, &name_lc)?;
    let idle = if patch.reset_idle_timeout {
        None
    } else {
        patch
            .idle_timeout_minutes
            .or(entry.set.idle_timeout_minutes())
    };
    let wake = if patch.reset_wake_on_shared {
        None
    } else {
        patch.wake_on_shared.or(entry.set.wake_on_shared())
    };
    let set = SiteProcessSet::new(idle, wake, entry.set.processes().to_vec()).map_err(|e| {
        MutateError::InvalidSetting(tr!(
            lang,
            "daemon-mutate-invalid-process-settings",
            error = e.to_string()
        ))
    });
    match set {
        Ok(set) => entry.set = set,
        Err(e) => {
            prune_site_process_entry(cfg, router, &name_lc);
            return Err(e);
        }
    }
    prune_site_process_entry(cfg, router, &name_lc);
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-process-settings-updated",
            name = name_lc
        ),
    })
}

/// A `SetSiteProcessDefaults` request's fields.
struct DefaultsPatch {
    idle_minutes: Option<u32>,
    hold_secs: Option<u32>,
    failure_cooldown_secs: Option<u32>,
    run_timeout_secs: Option<u32>,
    alive_secs: Option<u32>,
    stop_grace_secs: Option<u32>,
    wake_on_shared: Option<bool>,
    log_max_mb: Option<u32>,
    reset: Vec<SiteProcessDefaultField>,
}

/// Change the global site-process defaults: listed fields go back to their
/// built-in values first, then every provided value applies.
fn apply_set_site_process_defaults(
    cfg: &mut Config,
    patch: &DefaultsPatch,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let mut next = cfg.site_process_defaults;
    for field in &patch.reset {
        next.reset(*field);
    }
    let numeric = [
        (&mut next.idle_minutes, patch.idle_minutes),
        (&mut next.hold_secs, patch.hold_secs),
        (&mut next.failure_cooldown_secs, patch.failure_cooldown_secs),
        (&mut next.run_timeout_secs, patch.run_timeout_secs),
        (&mut next.alive_secs, patch.alive_secs),
        (&mut next.stop_grace_secs, patch.stop_grace_secs),
        (&mut next.log_max_mb, patch.log_max_mb),
    ];
    for (field, value) in numeric {
        if let Some(value) = value {
            *field = value;
        }
    }
    if let Some(wake) = patch.wake_on_shared {
        next.wake_on_shared = wake;
    }
    next.validate().map_err(|e| {
        MutateError::InvalidSetting(tr!(
            lang,
            "daemon-mutate-invalid-process-defaults",
            error = e.to_string()
        ))
    })?;
    cfg.site_process_defaults = next;
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-process-defaults-updated"
        ),
    })
}

/// Locate the site or whole-host proxy a response-header request names: a
/// site known to the pre-mutation router first (linked by name, parked by
/// document-root, as [`site_rule_key`]), then a configured proxy by name. A
/// site therefore wins over a same-named proxy, matching how routing and
/// [`resolve_domain_target`] treat a name-shadowed proxy.
fn resolve_header_target(
    cfg: &Config,
    router: &SiteRouter,
    name_lc: &str,
) -> Result<DomainTarget, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    if let Some((linked, key)) = site_rule_key(router, name_lc) {
        Ok(if linked {
            DomainTarget::Linked(key)
        } else {
            DomainTarget::Parked(key)
        })
    } else if cfg.proxies.iter().any(|p| p.name() == name_lc) {
        Ok(DomainTarget::Proxy(name_lc.to_owned()))
    } else {
        Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-site-or-proxy",
            name = name_lc
        )))
    }
}

/// The `[response_headers]` map and key a resolved target's headers live in.
fn header_map_mut(
    cfg: &mut Config,
    target: DomainTarget,
) -> (&mut BTreeMap<String, Vec<ResponseHeader>>, String) {
    match target {
        DomainTarget::Linked(key) => (&mut cfg.response_headers.linked, key),
        DomainTarget::Parked(key) => (&mut cfg.response_headers.parked, key),
        DomainTarget::Proxy(key) => (&mut cfg.response_headers.proxy, key),
    }
}

/// Set a custom response header on an existing site or whole-host proxy. A
/// header whose name it already has (ignoring case) is replaced in place,
/// keeping its position and adopting the new casing.
fn apply_set_response_header(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    name: &str,
    value: &str,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = site.to_ascii_lowercase();
    let header = ResponseHeader::new(name, value).map_err(|e| {
        MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-invalid-header",
            error = e.to_string()
        ))
    })?;
    let target = resolve_header_target(cfg, router, &name_lc)?;
    let (map, key) = header_map_mut(cfg, target);
    let headers = map.entry(key).or_default();
    let header_name = header.name().to_owned();
    let summary = if let Some(existing) = headers.iter_mut().find(|h| h.has_name(&header_name)) {
        *existing = header;
        tr!(
            yerd_core::Language::En,
            "daemon-mutate-header-replaced",
            header = header_name,
            name = name_lc
        )
    } else {
        headers.push(header);
        tr!(
            yerd_core::Language::En,
            "daemon-mutate-header-set",
            header = header_name,
            name = name_lc
        )
    };
    Ok(Applied { summary })
}

/// Remove a custom response header (matched ignoring case) from a site or
/// whole-host proxy, pruning its entry when its last header goes so the config
/// round-trips to a byte-identical state.
fn apply_remove_response_header(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    name: &str,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = site.to_ascii_lowercase();
    let target = resolve_header_target(cfg, router, &name_lc)?;
    let (map, key) = header_map_mut(cfg, target);
    let not_found = || {
        MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-header",
            name = name_lc.as_str(),
            header = name
        ))
    };
    let Some(headers) = map.get_mut(&key) else {
        return Err(not_found());
    };
    let before = headers.len();
    headers.retain(|h| !h.has_name(name));
    if headers.len() == before {
        return Err(not_found());
    }
    if headers.is_empty() {
        map.remove(&key);
    }
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-header-removed",
            header = name,
            name = name_lc
        ),
    })
}

fn apply_set_wordpress_auto_login(
    cfg: &mut Config,
    router: &SiteRouter,
    name: &str,
    enabled: bool,
    user: Option<String>,
) -> Result<Applied, MutateError> {
    let name_lc = name.to_ascii_lowercase();
    if let Some(site) = cfg.linked.iter_mut().find(|s| s.name() == name_lc) {
        site.set_wp_auto_login(enabled);
        site.set_wp_auto_login_user(user);
        Ok(Applied {
            summary: format!("{name_lc} wp_auto_login={enabled}"),
        })
    } else if let Some(parked) = router.get(&name_lc) {
        let key = override_key(parked);
        let ov = cfg.overrides.entry(key).or_default();
        ov.wp_auto_login = Some(enabled);
        ov.wp_auto_login_user = user;
        Ok(Applied {
            summary: format!("{name_lc} wp_auto_login={enabled}"),
        })
    } else {
        Err(not_found_site(cfg, &name_lc))
    }
}

/// Override a site's front-controller mode: `true` funnels every request through
/// the site-root `index.php`, `false` executes named `.php` directly. Stored on
/// a linked site in place, or as a parked-site override.
fn apply_set_front_controller(
    cfg: &mut Config,
    router: &SiteRouter,
    name: &str,
    enabled: bool,
) -> Result<Applied, MutateError> {
    let name_lc = name.to_ascii_lowercase();
    if let Some(site) = cfg.linked.iter_mut().find(|s| s.name() == name_lc) {
        site.set_front_controller(Some(enabled));
        Ok(Applied {
            summary: format!("{name_lc} front_controller={enabled}"),
        })
    } else if let Some(parked) = router.get(&name_lc) {
        let key = override_key(parked);
        cfg.overrides.entry(key).or_default().front_controller = Some(enabled);
        Ok(Applied {
            summary: format!("{name_lc} front_controller={enabled}"),
        })
    } else {
        Err(not_found_site(cfg, &name_lc))
    }
}

/// Which `[domains]` (or `[response_headers]`) map and key a claimant's entry
/// lives in: linked sites key by name, parked sites by document-root (mirroring
/// `overrides`), whole-host proxies by proxy name (which may itself be dotted).
enum DomainTarget {
    Linked(String),
    Parked(String),
    Proxy(String),
}

/// Locate a domain claimant (linked site first, then parked site via the router,
/// then a whole-host proxy) and return where its domain delta is stored.
/// `NotFound` when nothing of that name exists.
fn resolve_domain_target(
    cfg: &Config,
    router: &SiteRouter,
    name_lc: &str,
) -> Result<DomainTarget, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    if cfg.linked.iter().any(|s| s.name() == name_lc) {
        Ok(DomainTarget::Linked(name_lc.to_owned()))
    } else if let Some(parked) = router.get(name_lc) {
        Ok(DomainTarget::Parked(override_key(parked)))
    } else if cfg.proxies.iter().any(|p| p.name() == name_lc) {
        Ok(DomainTarget::Proxy(name_lc.to_owned()))
    } else {
        Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-site",
            name = name_lc
        )))
    }
}

fn delta_mut<'a>(cfg: &'a mut Config, target: &DomainTarget) -> &'a mut DomainDelta {
    match target {
        DomainTarget::Linked(name) => cfg.domains.linked.entry(name.clone()).or_default(),
        DomainTarget::Parked(key) => cfg.domains.parked.entry(key.clone()).or_default(),
        DomainTarget::Proxy(name) => cfg.domains.proxy.entry(name.clone()).or_default(),
    }
}

/// Drop the delta entry entirely if it carries no customisation, so an
/// effectively-default site or whole-host proxy leaves no `[domains]` record.
fn prune_delta(cfg: &mut Config, target: &DomainTarget) {
    match target {
        DomainTarget::Linked(name) => {
            if cfg
                .domains
                .linked
                .get(name)
                .is_some_and(DomainDelta::is_empty)
            {
                cfg.domains.linked.remove(name);
            }
        }
        DomainTarget::Parked(key) => {
            if cfg
                .domains
                .parked
                .get(key)
                .is_some_and(DomainDelta::is_empty)
            {
                cfg.domains.parked.remove(key);
            }
        }
        DomainTarget::Proxy(name) => {
            if cfg
                .domains
                .proxy
                .get(name)
                .is_some_and(DomainDelta::is_empty)
            {
                cfg.domains.proxy.remove(name);
            }
        }
    }
}

/// Parse a full-FQDN domain under the config TLD, mapping failures to `Invalid`.
fn parse_domain(cfg: &Config, domain: &str) -> Result<Domain, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    Domain::parse(domain, cfg.tld.as_str()).map_err(|e| {
        MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-invalid-domain",
            error = e.to_string()
        ))
    })
}

/// Reject a domain already routed to a **different** site (the pre-mutation
/// router is authoritative). Same-site ownership is fine (idempotent).
fn reject_if_claimed_elsewhere(
    lang: Language,
    router: &SiteRouter,
    name_lc: &str,
    dom: &Domain,
    tld: &str,
) -> Result<(), MutateError> {
    if let Some(owner) = router.domain_owner(dom) {
        if owner != name_lc {
            return Err(MutateError::AlreadyExists(tr!(
                lang,
                "daemon-mutate-domain-routed",
                domain = dom.to_fqdn(tld),
                owner = owner.to_string()
            )));
        }
    }
    Ok(())
}

/// Number of exact (non-wildcard) domains a delta yields, ignoring
/// zero-exact normalization (used to enforce the "keep >= 1 exact" rule at
/// mutation time). The apex counts unless suppressed.
fn exact_count(name_lc: &str, added: &[Domain], suppressed: &[Domain]) -> usize {
    let apex = Domain::apex(name_lc);
    let has_apex = usize::from(!suppressed.contains(&apex));
    has_apex + added.iter().filter(|d| !d.is_wildcard()).count()
}

fn apply_add_domain(
    cfg: &mut Config,
    router: &SiteRouter,
    name: &str,
    domain: &str,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = name.to_ascii_lowercase();
    let target = resolve_domain_target(cfg, router, &name_lc)?;
    let dom = parse_domain(cfg, domain)?;
    let tld = cfg.tld.as_str().to_owned();
    reject_if_claimed_elsewhere(lang, router, &name_lc, &dom, &tld)?;

    let apex = Domain::apex(&name_lc);
    let fqdn = dom.to_fqdn(&tld);
    let delta = delta_mut(cfg, &target);
    if dom == apex {
        delta.suppressed.retain(|d| d != &apex);
    } else if !delta.added.contains(&dom) {
        delta.added.push(dom);
    }
    prune_delta(cfg, &target);
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-domain-added",
            domain = fqdn,
            name = name_lc
        ),
    })
}

fn apply_remove_domain(
    cfg: &mut Config,
    router: &SiteRouter,
    name: &str,
    domain: &str,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = name.to_ascii_lowercase();
    let target = resolve_domain_target(cfg, router, &name_lc)?;
    let dom = parse_domain(cfg, domain)?;
    let tld = cfg.tld.as_str().to_owned();
    let apex = Domain::apex(&name_lc);
    let fqdn = dom.to_fqdn(&tld);

    let delta = delta_mut(cfg, &target);
    let mut added = delta.added.clone();
    let mut suppressed = delta.suppressed.clone();
    if added.contains(&dom) {
        added.retain(|d| d != &dom);
    } else if dom == apex {
        if !suppressed.contains(&apex) {
            suppressed.push(apex.clone());
        }
    } else {
        return Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-not-a-domain",
            domain = fqdn.as_str(),
            name = name_lc.as_str()
        )));
    }
    if exact_count(&name_lc, &added, &suppressed) == 0 {
        return Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-keep-one-domain",
            name = name_lc.as_str()
        )));
    }

    delta.added = added;
    delta.suppressed = suppressed;
    if delta.primary.as_ref() == Some(&dom) {
        delta.primary = None;
    }
    prune_delta(cfg, &target);
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-domain-removed",
            domain = fqdn,
            name = name_lc
        ),
    })
}

/// Sets a site's primary domain. Setting it to the apex just un-suppresses the
/// apex and clears any stored primary, since `choose_primary` already prefers the
/// apex; any other exact domain is added (if absent) and recorded as the primary.
fn apply_set_primary_domain(
    cfg: &mut Config,
    router: &SiteRouter,
    name: &str,
    domain: &str,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name_lc = name.to_ascii_lowercase();
    let target = resolve_domain_target(cfg, router, &name_lc)?;
    let dom = parse_domain(cfg, domain)?;
    if dom.is_wildcard() {
        return Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-primary-wildcard"
        )));
    }
    let tld = cfg.tld.as_str().to_owned();
    reject_if_claimed_elsewhere(lang, router, &name_lc, &dom, &tld)?;

    let apex = Domain::apex(&name_lc);
    let fqdn = dom.to_fqdn(&tld);
    let delta = delta_mut(cfg, &target);
    if dom == apex {
        delta.suppressed.retain(|d| d != &apex);
        delta.primary = None;
    } else {
        if !delta.added.contains(&dom) {
            delta.added.push(dom.clone());
        }
        delta.primary = Some(dom);
    }
    prune_delta(cfg, &target);
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-primary-set",
            name = name_lc,
            domain = fqdn
        ),
    })
}

fn apply_reset_domains(
    cfg: &mut Config,
    router: &SiteRouter,
    name: &str,
) -> Result<Applied, MutateError> {
    let name_lc = name.to_ascii_lowercase();
    let target = resolve_domain_target(cfg, router, &name_lc)?;
    match target {
        DomainTarget::Linked(n) => {
            cfg.domains.linked.remove(&n);
        }
        DomainTarget::Parked(k) => {
            cfg.domains.parked.remove(&k);
        }
        DomainTarget::Proxy(n) => {
            cfg.domains.proxy.remove(&n);
        }
    }
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-domains-reset",
            name = name_lc
        ),
    })
}

/// Create a site group, appended last in display order. Rejects an empty name,
/// the reserved `Unallocated` (case-insensitive), and a case-insensitive
/// duplicate of an existing group. The entered case is preserved. Group names
/// are display strings (validated cross-field by `Config::validate` too).
fn apply_create_group(cfg: &mut Config, name: &str) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let name = name.trim();
    if name.is_empty() {
        return Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-group-name-empty"
        )));
    }
    if name.eq_ignore_ascii_case(yerd_config::RESERVED_GROUP_NAME) {
        return Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-group-reserved",
            name = yerd_config::RESERVED_GROUP_NAME
        )));
    }
    if cfg
        .groups
        .order
        .iter()
        .any(|g| g.eq_ignore_ascii_case(name))
    {
        return Err(MutateError::AlreadyExists(tr!(
            lang,
            "daemon-mutate-group-exists",
            name = name
        )));
    }
    cfg.groups.order.push(name.to_owned());
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-group-created",
            name = name
        ),
    })
}

/// Delete a site group (matched ASCII-case-insensitively, like create/assign) and
/// drop every membership pointing at it, so its sites fall back to the synthetic
/// "Unallocated" bucket. Idempotent - an absent group is a successful no-op.
fn apply_delete_group(cfg: &mut Config, name: &str) -> Applied {
    let existed = cfg
        .groups
        .order
        .iter()
        .any(|g| g.eq_ignore_ascii_case(name));
    cfg.groups.order.retain(|g| !g.eq_ignore_ascii_case(name));
    cfg.groups
        .members
        .retain(|_, g| !g.eq_ignore_ascii_case(name));
    Applied {
        summary: if existed {
            tr!(
                yerd_core::Language::En,
                "daemon-mutate-group-deleted",
                name = name
            )
        } else {
            tr!(
                yerd_core::Language::En,
                "daemon-mutate-not-a-group",
                name = name
            )
        },
    }
}

/// Replace the group display order. `order` must be an exact permutation of the
/// current group names (same multiset), so it can only reorder - never add,
/// drop, or rename a group.
fn apply_set_group_order(cfg: &mut Config, order: &[String]) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let mut want: Vec<&str> = order.iter().map(String::as_str).collect();
    let mut have: Vec<&str> = cfg.groups.order.iter().map(String::as_str).collect();
    want.sort_unstable();
    have.sort_unstable();
    if want != have {
        return Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-group-order-invalid"
        )));
    }
    cfg.groups.order = order.to_vec();
    Ok(Applied {
        summary: tr!(yerd_core::Language::En, "daemon-mutate-groups-reordered"),
    })
}

/// Set or clear a site's group membership (a site belongs to at most one group).
/// `Some(group)` must name an existing group (matched ASCII-case-insensitively);
/// the **canonical stored casing** from `order` is what's recorded, so a member
/// value always exactly equals its `order` entry (the GUI keys sections off that
/// exact string). `None` moves the site to "Unallocated". The `site` key is
/// lowercased to match the router's lowercased site identities. Membership is
/// intentionally not validated against live sites (a transiently-unscanned parked
/// site keeps its group), mirroring `overrides`.
fn apply_set_site_group(
    cfg: &mut Config,
    site: &str,
    group: Option<&str>,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let site_lc = site.to_ascii_lowercase();
    if let Some(g) = group {
        let canonical = match cfg
            .groups
            .order
            .iter()
            .find(|existing| existing.eq_ignore_ascii_case(g))
        {
            Some(c) => c.clone(),
            None => {
                return Err(MutateError::NotFound(tr!(
                    lang,
                    "daemon-mutate-no-group",
                    name = g
                )))
            }
        };
        cfg.groups
            .members
            .insert(site_lc.clone(), canonical.clone());
        Ok(Applied {
            summary: tr!(
                yerd_core::Language::En,
                "daemon-mutate-site-grouped",
                site = site_lc.as_str(),
                group = canonical
            ),
        })
    } else {
        cfg.groups.members.remove(&site_lc);
        Ok(Applied {
            summary: tr!(
                yerd_core::Language::En,
                "daemon-mutate-site-ungrouped",
                site = site_lc
            ),
        })
    }
}

/// Set (`Some`) or clear (`None`) one external-app preference slot: the global
/// editor or terminal, or with `site` a per-site editor override. The choice's
/// shape is validated; a terminal takes no site. Like
/// [`apply_set_site_favourite`] the site name is trimmed and lowercased and is
/// not validated against live sites.
fn apply_set_external_app(
    cfg: &mut Config,
    kind: AppKind,
    site: Option<&str>,
    choice: Option<&AppChoice>,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    if let Some(choice) = choice {
        choice.validate().map_err(|e| {
            MutateError::Invalid(tr!(
                lang,
                "daemon-mutate-external-app-invalid",
                error = e.to_string()
            ))
        })?;
    }
    let prefs = &mut cfg.external_apps;
    let slot = match (kind, site) {
        (AppKind::Terminal, Some(_)) => {
            return Err(MutateError::Invalid(tr!(
                lang,
                "daemon-mutate-external-app-terminal-global"
            )));
        }
        (AppKind::Terminal, None) => {
            prefs.terminal = choice.cloned();
            "global".to_owned()
        }
        (AppKind::Editor, None) => {
            prefs.editor = choice.cloned();
            "global".to_owned()
        }
        (AppKind::Editor, Some(site)) => {
            let site_lc = site.trim().to_ascii_lowercase();
            if site_lc.is_empty() {
                return Err(MutateError::Invalid(tr!(
                    lang,
                    "daemon-mutate-site-name-empty"
                )));
            }
            match choice {
                Some(choice) => prefs.site_editors.insert(site_lc.clone(), choice.clone()),
                None => prefs.site_editors.remove(&site_lc),
            };
            site_lc
        }
    };
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-external-app-set",
            kind = kind.as_str(),
            slot = slot
        ),
    })
}

/// Star (`true`) or unstar (`false`) a site. The name is trimmed and
/// lowercased to match the router's site identities, and an empty name is
/// rejected; both directions are idempotent and, like
/// [`apply_set_site_group`], the name is not validated against live sites.
fn apply_set_site_favourite(
    cfg: &mut Config,
    site: &str,
    favourite: bool,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let site_lc = site.trim().to_ascii_lowercase();
    if site_lc.is_empty() {
        return Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-site-name-empty"
        )));
    }
    if favourite {
        cfg.favourites.sites.insert(site_lc.clone());
        Ok(Applied {
            summary: tr!(
                yerd_core::Language::En,
                "daemon-mutate-site-starred",
                site = site_lc
            ),
        })
    } else {
        cfg.favourites.sites.remove(&site_lc);
        Ok(Applied {
            summary: tr!(
                yerd_core::Language::En,
                "daemon-mutate-site-unstarred",
                site = site_lc
            ),
        })
    }
}

/// Rename a site group in place, keeping its display position and moving every
/// member with it. The new name is validated like `apply_create_group` (trimmed,
/// non-empty, not the reserved `Unallocated`), except a case-insensitive
/// collision is only rejected against a *different* group, so a case-only rename
/// (`blog` -> `Blog`) is allowed. `NotFound` if `from` names no group. The
/// entered case of `to` becomes the canonical casing in both `order` and every
/// matching `members` value (so members keep exactly equalling their `order`
/// entry, as `apply_set_site_group` documents).
fn apply_rename_group(cfg: &mut Config, from: &str, to: &str) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let to = to.trim();
    if to.is_empty() {
        return Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-group-name-empty"
        )));
    }
    if to.eq_ignore_ascii_case(yerd_config::RESERVED_GROUP_NAME) {
        return Err(MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-group-reserved",
            name = yerd_config::RESERVED_GROUP_NAME
        )));
    }
    let idx = cfg
        .groups
        .order
        .iter()
        .position(|g| g.eq_ignore_ascii_case(from))
        .ok_or_else(|| MutateError::NotFound(tr!(lang, "daemon-mutate-no-group", name = from)))?;
    if cfg
        .groups
        .order
        .iter()
        .enumerate()
        .any(|(i, g)| i != idx && g.eq_ignore_ascii_case(to))
    {
        return Err(MutateError::AlreadyExists(tr!(
            lang,
            "daemon-mutate-group-exists",
            name = to
        )));
    }
    let Some(slot) = cfg.groups.order.get_mut(idx) else {
        return Err(MutateError::NotFound(tr!(
            lang,
            "daemon-mutate-no-group",
            name = from
        )));
    };
    to.clone_into(slot);
    for g in cfg.groups.members.values_mut() {
        if g.eq_ignore_ascii_case(from) {
            to.clone_into(g);
        }
    }
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-group-renamed",
            from = from,
            to = to
        ),
    })
}

/// Map a [`MutateError`] to the wire [`ErrorCode`]. `Invalid` collapses to
/// `InvalidPath` (the frozen `ErrorCode` set has no `InvalidName`; the CLI
/// validates names client-side so users get a precise message), and
/// `InvalidSetting` maps to `InvalidSetting`.
#[must_use]
pub fn error_code(e: &MutateError) -> ErrorCode {
    match e {
        MutateError::NotFound(_) => ErrorCode::NotFound,
        MutateError::AlreadyExists(_) => ErrorCode::AlreadyExists,
        MutateError::Invalid(_) => ErrorCode::InvalidPath,
        MutateError::InvalidSetting(_) => ErrorCode::InvalidSetting,
        MutateError::NoFreePort(_) => ErrorCode::PortInUse,
    }
}

/// The routed site `site` names: a site name or one of its hosts (`app.test`),
/// in any case.
pub(crate) fn routed_site_name(router: &SiteRouter, site: &str) -> Option<String> {
    let lc = site.to_ascii_lowercase();
    router
        .get(&lc)
        .or_else(|| router.resolve(&lc))
        .map(|s| s.name().to_owned())
}

/// Open the routed site `site` on the LAN, or close it. Opening keeps the
/// site's port when it already has one and otherwise takes the first port of
/// [`yerd_core::lan::PORT_RANGE`] that no other Yerd setting claims (site
/// process readiness ports and local proxy upstreams included, so a stopped
/// app's port isn't taken) and `is_free` reports unused. Closing a site that isn't open is a no-op.
pub(crate) fn apply_set_site_lan(
    cfg: &mut Config,
    router: &SiteRouter,
    site: &str,
    open: bool,
    is_free: impl Fn(u16) -> bool,
) -> Result<Applied, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let Some(name_lc) = routed_site_name(router, site) else {
        return Err(not_found_site(cfg, &site.to_ascii_lowercase()));
    };
    let Some((linked, key)) = site_rule_key(router, &name_lc) else {
        return Err(not_found_site(cfg, &name_lc));
    };
    if !open {
        let section = &mut cfg.lan_ports;
        let map = if linked {
            &mut section.linked
        } else {
            &mut section.parked
        };
        map.remove(&key);
        return Ok(Applied {
            summary: tr!(
                yerd_core::Language::En,
                "daemon-mutate-lan-closed",
                name = name_lc
            ),
        });
    }
    let existing = if linked {
        cfg.lan_ports.linked.get(&key)
    } else {
        cfg.lan_ports.parked.get(&key)
    };
    if let Some(port) = existing {
        return Ok(Applied {
            summary: tr!(
                yerd_core::Language::En,
                "daemon-mutate-lan-opened",
                name = name_lc,
                port = port.to_string()
            ),
        });
    }
    let mut taken = crate::services::reserved_ports(cfg);
    taken.insert(cfg.lan_setup_port);
    taken.extend(crate::laravel_app::local_proxy_ports(cfg));
    taken.extend(crate::laravel_app::process_ready_ports(cfg));
    let port = yerd_core::lan::allocate_port(&taken, is_free)
        .ok_or_else(|| MutateError::NoFreePort(tr!(lang, "daemon-mutate-lan-no-free-port")))?;
    let map = if linked {
        &mut cfg.lan_ports.linked
    } else {
        &mut cfg.lan_ports.parked
    };
    map.insert(key, port);
    Ok(Applied {
        summary: tr!(
            yerd_core::Language::En,
            "daemon-mutate-lan-opened",
            name = name_lc,
            port = port.to_string()
        ),
    })
}

/// A worktree to register with [`apply_register_worktree`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct RegisterWorktree<'a> {
    /// The canonical folder path, the registry key.
    pub(crate) path: &'a str,
    /// The canonical path of the main checkout.
    pub(crate) repo: &'a str,
    /// The site served from the main checkout.
    pub(crate) parent: &'a str,
    /// The checked-out branch, or the folder name when detached.
    pub(crate) branch: &'a str,
    /// Whether Yerd ran the `git worktree add`.
    pub(crate) created: bool,
    /// Whether the worktree was already there at the repository's first scan,
    /// so a parked folder is the user's own site.
    pub(crate) first_scan: bool,
    /// The state to store.
    pub(crate) state: WorktreeState,
    /// The setup still to do.
    pub(crate) request: &'a WorktreeRequest,
    /// When a link made for it was added, in seconds since the epoch.
    pub(crate) now: u64,
}

/// Registers a worktree: stores its entry and gives the site that serves it
/// the domain `<label>.<parent>`. `router` is a fresh scan that includes any
/// parked site for the folder.
///
/// A folder no site serves is linked as `<parent>-<label>`. That link, and a
/// parked site that only just appeared and has no stored settings, get the
/// domain as their primary one and the parent's PHP, Node, HTTPS and web root.
/// Any other site is adopted: it gains the domain and nothing else changes.
/// What was added is recorded, and [`apply_forget_worktree`] undoes only that.
///
/// Returns the name of the site that serves the worktree.
pub(crate) fn apply_register_worktree(
    cfg: &mut Config,
    router: &SiteRouter,
    worktree: &RegisterWorktree<'_>,
) -> Result<String, MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let parent = router
        .get(worktree.parent)
        .cloned()
        .ok_or_else(|| not_found_site(cfg, worktree.parent))?;
    let own = site_at(cfg, router, worktree.path);
    let label = free_worktree_label(
        cfg,
        router,
        own.as_ref(),
        worktree.path,
        parent.name(),
        worktree.branch,
    );
    let domain = Domain::parse_subpart(&format!("{label}.{}", parent.name())).map_err(|e| {
        MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-invalid-domain",
            error = e.to_string()
        ))
    })?;

    let mut added = BTreeSet::new();
    let name = match own {
        None => {
            let name = linked_site_name(parent.name(), &label);
            link_worktree(cfg, &name, worktree, &parent, &domain)?;
            added.extend([
                WorktreeAddition::Link,
                WorktreeAddition::Domain,
                WorktreeAddition::Primary,
            ]);
            inherit_node(cfg, worktree, &mut added);
            name
        }
        Some(site) => {
            let fresh = site.kind() == SiteKind::Parked
                && !worktree.first_scan
                && !has_site_settings(cfg, site.name(), worktree.path);
            let target = match site.kind() {
                SiteKind::Linked => DomainTarget::Linked(site.name().to_owned()),
                SiteKind::Parked => DomainTarget::Parked(override_key(&site)),
            };
            let delta = delta_mut(cfg, &target);
            if !delta.added.contains(&domain) {
                delta.added.push(domain.clone());
                added.insert(WorktreeAddition::Domain);
            }
            if fresh {
                delta.primary = Some(domain.clone());
                added.insert(WorktreeAddition::Primary);
                inherit_overrides(cfg, &site, &parent, &mut added);
                inherit_node(cfg, worktree, &mut added);
            }
            site.name().to_owned()
        }
    };

    cfg.worktrees.insert(
        worktree.path.to_owned(),
        WorktreeEntry {
            repo: worktree.repo.to_owned(),
            branch: worktree.branch.to_owned(),
            domain,
            created: worktree.created,
            added,
            state: worktree.state,
            state_before_missing: None,
            failure: None,
            database: None,
            request: worktree.request.clone(),
        },
    );
    Ok(name)
}

/// The site whose document root is `path`. A linked one comes first, so a
/// folder that is both linked and parked is adopted where its settings are.
/// Config is asked before the router, which leaves out a missing worktree.
pub(crate) fn site_at(cfg: &Config, router: &SiteRouter, path: &str) -> Option<Site> {
    let at_path = |site: &&Site| site.document_root().to_str() == Some(path);
    cfg.linked
        .iter()
        .find(at_path)
        .or_else(|| router.iter().find(at_path))
        .cloned()
}

/// The label for `branch` whose domain, and link name when a link is needed,
/// nothing else holds: linked sites, parked sites, proxies and the other
/// registered worktrees, missing ones included.
pub(crate) fn free_worktree_label(
    cfg: &Config,
    router: &SiteRouter,
    own: Option<&Site>,
    path: &str,
    parent: &str,
    branch: &str,
) -> String {
    let own_name = own.map(Site::name);
    let domain_taken = |label: &str| {
        let Ok(domain) = Domain::parse_subpart(&format!("{label}.{parent}")) else {
            return false;
        };
        router
            .domain_owner(&domain)
            .is_some_and(|owner| Some(owner) != own_name)
            || cfg.web_tools.adminer.domain.as_ref() == Some(&domain)
            || cfg
                .worktrees
                .iter()
                .any(|(key, entry)| key != path && entry.domain == domain)
    };
    let name_taken = |label: &str| {
        let name = linked_site_name(parent, label);
        cfg.linked.iter().any(|site| site.name() == name)
            || cfg.proxies.iter().any(|proxy| proxy.name() == name)
            || router.get(&name).is_some()
            || router.domain_owner(&Domain::apex(&name)).is_some()
    };
    unique_label(&branch_label(branch), |label| {
        domain_taken(label) || (own.is_none() && name_taken(label))
    })
}

fn link_worktree(
    cfg: &mut Config,
    name: &str,
    worktree: &RegisterWorktree<'_>,
    parent: &Site,
    domain: &Domain,
) -> Result<(), MutateError> {
    let lang = cfg.language.unwrap_or_default();
    let mut site = Site::linked(name, worktree.path, parent.php()).map_err(|e| {
        MutateError::Invalid(tr!(
            lang,
            "daemon-mutate-invalid-site-name",
            error = e.to_string()
        ))
    })?;
    site.set_php_pinned(parent.php_pinned());
    site.set_secure(parent.secure());
    site.set_web_subpath(parent.web_subpath());
    cfg.linked.push(site);
    cfg.domains.linked.insert(
        name.to_owned(),
        DomainDelta {
            added: vec![domain.clone()],
            suppressed: Vec::new(),
            primary: Some(domain.clone()),
        },
    );
    cfg.added.linked.insert(name.to_owned(), worktree.now);
    Ok(())
}

/// Gives the parked `site` the parent's PHP, HTTPS and web root where they
/// differ, noting each in `added`.
fn inherit_overrides(
    cfg: &mut Config,
    site: &Site,
    parent: &Site,
    added: &mut BTreeSet<WorktreeAddition>,
) {
    let mut wanted = SiteOverride::default();
    if parent.php_pinned() {
        wanted.php = Some(parent.php());
        added.insert(WorktreeAddition::Php);
    }
    if parent.secure() {
        wanted.secure = Some(true);
        added.insert(WorktreeAddition::Secure);
    }
    if parent.web_subpath() != site.web_subpath() {
        if let Some(web_root) = parent.web_subpath().to_str() {
            wanted.web_root = Some(web_root.to_owned());
            added.insert(WorktreeAddition::WebRoot);
        }
    }
    if wanted != SiteOverride::default() {
        cfg.overrides.insert(override_key(site), wanted);
    }
}

fn inherit_node(
    cfg: &mut Config,
    worktree: &RegisterWorktree<'_>,
    added: &mut BTreeSet<WorktreeAddition>,
) {
    if cfg.node.sites.contains_key(worktree.path) {
        return;
    }
    if let Some(version) = cfg.node.sites.get(worktree.repo).cloned() {
        cfg.node.sites.insert(worktree.path.to_owned(), version);
        added.insert(WorktreeAddition::Node);
    }
}

/// Gives the site that serves the registered worktree `path` the process
/// definitions in `processes`, unless it already has some or was adopted.
/// Returns whether anything was stored.
pub(crate) fn apply_worktree_processes(
    cfg: &mut Config,
    router: &SiteRouter,
    path: &str,
    processes: SiteProcessSet,
) -> bool {
    let Some(site) = site_at(cfg, router, path) else {
        return false;
    };
    let Some(entry) = cfg.worktrees.get_mut(path) else {
        return false;
    };
    let map = match site.kind() {
        SiteKind::Linked => &mut cfg.site_processes.linked,
        SiteKind::Parked => &mut cfg.site_processes.parked,
    };
    let key = match site.kind() {
        SiteKind::Linked => site.name().to_owned(),
        SiteKind::Parked => path.to_owned(),
    };
    if processes.is_empty()
        || !entry.added.contains(&WorktreeAddition::Primary)
        || entry.added.contains(&WorktreeAddition::Processes)
        || map.get(&key).is_some_and(|existing| !existing.is_empty())
    {
        return false;
    }
    map.insert(
        key,
        SiteProcessesConfigEntry {
            set: processes,
            project_trust: None,
        },
    );
    entry.added.insert(WorktreeAddition::Processes);
    true
}

/// Whether `site` has the name Yerd gave the link for `entry`, which follows
/// from the domain they were registered with.
fn is_own_link(entry: &WorktreeEntry, site: &Site) -> bool {
    entry
        .domain
        .as_str()
        .split_once('.')
        .is_some_and(|(label, parent)| linked_site_name(parent, label) == site.name())
}

/// Removes the worktree at `path` from the registry and undoes what
/// [`apply_register_worktree`] added to its site, and nothing else. A link Yerd
/// made goes with all its settings, but one the user has since put in its place
/// under another name stays. Returns the entry and the name of the site
/// that served it, when there is one.
pub(crate) fn apply_forget_worktree(
    cfg: &mut Config,
    router: &SiteRouter,
    path: &str,
) -> Option<(WorktreeEntry, Option<String>)> {
    let entry = cfg.worktrees.remove(path)?;
    let site = site_at(cfg, router, path);
    let name = site.as_ref().map(|site| site.name().to_owned());
    let linked = site.filter(|site| site.kind() == SiteKind::Linked);
    if let Some(site) = linked
        .as_ref()
        .filter(|site| entry.added.contains(&WorktreeAddition::Link) && is_own_link(&entry, site))
    {
        purge_site_state(cfg, Some(site.name()), path);
        cfg.linked.retain(|other| other.name() != site.name());
        return Some((entry, name));
    }

    let target = match &linked {
        Some(site) => DomainTarget::Linked(site.name().to_owned()),
        None => DomainTarget::Parked(path.to_owned()),
    };
    let delta = delta_mut(cfg, &target);
    if entry.added.contains(&WorktreeAddition::Domain) {
        delta.added.retain(|domain| *domain != entry.domain);
    }
    if entry.added.contains(&WorktreeAddition::Primary)
        && delta.primary.as_ref() == Some(&entry.domain)
    {
        delta.primary = None;
    }
    prune_delta(cfg, &target);
    if let Some(stored) = cfg.overrides.get_mut(path) {
        for addition in &entry.added {
            match addition {
                WorktreeAddition::Php => stored.php = None,
                WorktreeAddition::Secure => stored.secure = None,
                WorktreeAddition::WebRoot => stored.web_root = None,
                _ => {}
            }
        }
        if *stored == SiteOverride::default() {
            cfg.overrides.remove(path);
        }
    }
    if entry.added.contains(&WorktreeAddition::Node) {
        cfg.node.sites.remove(path);
    }
    if entry.added.contains(&WorktreeAddition::Processes) {
        match &linked {
            Some(site) => cfg.site_processes.linked.remove(site.name()),
            None => cfg.site_processes.parked.remove(path),
        };
    }
    Some((entry, name))
}

/// Clears everything stored for the site `name` served from `doc_root`, so
/// nothing is inherited by a later site of that name or folder. Parked settings
/// are keyed by folder, linked ones by name, and some maps use the name for
/// both. `name` is `None` when no site serves the folder any more. The link
/// itself is left to the caller.
pub(crate) fn purge_site_state(cfg: &mut Config, name: Option<&str>, doc_root: &str) {
    clear_site_settings(cfg, name, doc_root);
    cfg.parked.claims.remove(doc_root);
    cfg.added.parked.remove(doc_root);
    cfg.added.baseline_pending.remove(doc_root);
    if let Some(name) = name {
        cfg.added.linked.remove(name);
    }
}

/// Whether anything the user can set is stored for the site.
fn has_site_settings(cfg: &Config, name: &str, doc_root: &str) -> bool {
    let mut cleared = cfg.clone();
    clear_site_settings(&mut cleared, Some(name), doc_root);
    cleared != *cfg
}

/// The part of [`purge_site_state`] that leaves out what the daemon itself
/// records for every parked folder.
fn clear_site_settings(cfg: &mut Config, name: Option<&str>, doc_root: &str) {
    let tld = cfg.tld.as_str().to_owned();
    let mut hosts: Vec<String> = cfg
        .domains
        .parked
        .get(doc_root)
        .into_iter()
        .chain(name.and_then(|name| cfg.domains.linked.get(name)))
        .flat_map(|delta| delta.added.iter().map(|domain| domain.to_fqdn(&tld)))
        .collect();
    cfg.overrides.remove(doc_root);
    cfg.node.sites.remove(doc_root);
    cfg.domains.parked.remove(doc_root);
    cfg.proxy_rules.parked.remove(doc_root);
    cfg.route_rules.parked.remove(doc_root);
    cfg.response_headers.parked.remove(doc_root);
    cfg.site_processes.parked.remove(doc_root);
    cfg.laravel_rust.parked.remove(doc_root);
    cfg.laravel_go.parked.remove(doc_root);
    cfg.lan_ports.parked.remove(doc_root);
    if let Some(name) = name {
        cfg.domains.linked.remove(name);
        cfg.proxy_rules.linked.remove(name);
        cfg.route_rules.linked.remove(name);
        cfg.response_headers.linked.remove(name);
        cfg.site_processes.linked.remove(name);
        cfg.laravel_rust.linked.remove(name);
        cfg.laravel_go.linked.remove(name);
        cfg.lan_ports.linked.remove(name);
        cfg.favourites.sites.remove(name);
        cfg.insights.sites.remove(name);
        cfg.groups.members.remove(name);
        cfg.external_apps.site_editors.remove(name);
        cfg.services
            .instances
            .retain(|key, _| crate::services::parse_wire_id(key).1.as_deref() != Some(name));
        hosts.extend([name.to_owned(), format!("{name}.{tld}")]);
    }
    for host in hosts {
        cfg.tunnel.sites.remove(&host);
        cfg.tunnel.passwords.remove(&host);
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
    use std::path::Path;
    use yerd_core::{RouterConfig, Tld};

    fn v(major: u8, minor: u8) -> PhpVersion {
        PhpVersion::new(major, minor)
    }

    fn empty_router() -> SiteRouter {
        SiteRouter::new(RouterConfig::with_tld(Tld::new("test").unwrap()))
    }

    /// The name and folder of each parked site in a worktree test.
    type Parked<'a> = [(&'a str, &'a str)];

    /// The `shop` site at `/code/shop`, with PHP 8.2 pinned, HTTPS on and the
    /// web root `public`.
    fn shop_config() -> Config {
        let mut cfg = Config::default();
        let mut shop = Site::linked("shop", "/code/shop", v(8, 2)).unwrap();
        shop.set_secure(true);
        shop.set_web_subpath("public");
        cfg.linked.push(shop);
        cfg.node.sites.insert("/code/shop".into(), "20".into());
        cfg
    }

    fn worktree_router(cfg: &Config, parked: &Parked<'_>) -> SiteRouter {
        let mut sites = cfg.linked.clone();
        for (name, path) in parked {
            let mut site = Site::parked(name, *path, cfg.php.default).unwrap();
            if let Some(stored) = cfg.overrides.get(*path) {
                site.set_secure(stored.secure.unwrap_or(false));
            }
            sites.push(site);
        }
        crate::site_domains::build(cfg, sites, Vec::new())
    }

    fn worktree_at<'a>(
        path: &'a str,
        branch: &'a str,
        request: &'a WorktreeRequest,
    ) -> RegisterWorktree<'a> {
        RegisterWorktree {
            path,
            repo: "/code/shop",
            parent: "shop",
            branch,
            created: true,
            first_scan: false,
            state: WorktreeState::Pending,
            request,
            now: 7,
        }
    }

    fn register(
        cfg: &mut Config,
        parked: &Parked<'_>,
        path: &str,
        branch: &str,
        first_scan: bool,
    ) -> String {
        let router = worktree_router(cfg, parked);
        let request = WorktreeRequest::default();
        let worktree = RegisterWorktree {
            first_scan,
            ..worktree_at(path, branch, &request)
        };
        let name = apply_register_worktree(cfg, &router, &worktree).unwrap();
        cfg.validate().unwrap();
        name
    }

    fn forget(cfg: &mut Config, parked: &Parked<'_>, path: &str) {
        let router = worktree_router(cfg, parked);
        assert!(apply_forget_worktree(cfg, &router, path).is_some());
        cfg.validate().unwrap();
    }

    fn sub(domain: &str) -> Domain {
        Domain::parse_subpart(domain).unwrap()
    }

    fn one_process() -> SiteProcessSet {
        let process = yerd_core::site_process::SiteProcess::new(
            "queue",
            "php artisan queue:work",
            None,
            yerd_core::site_process::ProcessKind::Daemon,
            yerd_core::site_process::ProcessMode::Manual,
            None,
            yerd_core::site_process::StopSignal::default(),
            None,
        )
        .unwrap();
        SiteProcessSet::new(None, None, vec![process]).unwrap()
    }

    #[test]
    fn an_unserved_worktree_is_linked_with_the_parents_settings() {
        let mut cfg = shop_config();
        let before = cfg.clone();
        let path = "/code/shop/.worktrees/a";
        assert_eq!(
            register(&mut cfg, &[], path, "feature/a", false),
            "shop-feature-a"
        );

        let site = cfg.linked.last().unwrap();
        assert_eq!(site.name(), "shop-feature-a");
        assert_eq!(site.document_root(), Path::new(path));
        assert_eq!(site.php(), v(8, 2));
        assert!(site.php_pinned());
        assert!(site.secure());
        assert_eq!(site.web_subpath(), Path::new("public"));
        assert_eq!(cfg.node.sites.get(path).map(String::as_str), Some("20"));
        assert_eq!(cfg.added.linked.get("shop-feature-a"), Some(&7));
        let delta = &cfg.domains.linked["shop-feature-a"];
        assert_eq!(delta.primary, Some(sub("feature-a.shop")));
        let entry = &cfg.worktrees[path];
        assert_eq!(entry.domain, sub("feature-a.shop"));
        assert_eq!(
            entry.added,
            BTreeSet::from([
                WorktreeAddition::Link,
                WorktreeAddition::Domain,
                WorktreeAddition::Primary,
                WorktreeAddition::Node,
            ])
        );
        let router = worktree_router(&cfg, &[]);
        assert_eq!(router.primary_fqdn("shop-feature-a"), "feature-a.shop.test");

        forget(&mut cfg, &[], path);
        assert_eq!(cfg, before);
    }

    #[test]
    fn a_link_the_user_made_in_place_of_yerds_is_kept() {
        let mut cfg = shop_config();
        let path = "/code/shop/.worktrees/a";
        register(&mut cfg, &[], path, "a", false);
        let router = worktree_router(&cfg, &[]);
        apply_unlink(&mut cfg, &router, "shop-a").unwrap();
        cfg.linked
            .push(Site::linked("mine", path, v(8, 4)).unwrap());
        cfg.response_headers
            .linked
            .insert("mine".into(), Vec::new());
        forget(&mut cfg, &[], path);
        assert!(cfg.worktrees.is_empty());
        assert!(cfg.linked.iter().any(|site| site.name() == "mine"));
        assert!(cfg.response_headers.linked.contains_key("mine"));
    }

    #[test]
    fn a_parked_worktree_gets_a_parents_web_root_at_the_project_folder() {
        let mut cfg = shop_config();
        cfg.linked.first_mut().unwrap().set_web_subpath("");
        let parked = [("shop-a", "/code/shop-a")];
        let mut router_sites = cfg.linked.clone();
        let mut own = Site::parked("shop-a", "/code/shop-a", v(8, 4)).unwrap();
        own.set_web_subpath("public");
        router_sites.push(own);
        let router = crate::site_domains::build(&cfg, router_sites, Vec::new());
        let request = WorktreeRequest::default();
        let worktree = worktree_at("/code/shop-a", "a", &request);
        let before = cfg.clone();
        apply_register_worktree(&mut cfg, &router, &worktree).unwrap();
        cfg.validate().unwrap();
        let stored = &cfg.overrides["/code/shop-a"];
        assert_eq!(stored.web_root.as_deref(), Some(""));
        forget(&mut cfg, &parked, "/code/shop-a");
        assert_eq!(cfg, before);
    }

    #[test]
    fn a_new_parked_worktree_keeps_its_name_and_gets_the_parents_settings() {
        let mut cfg = shop_config();
        cfg.parked.paths.insert("/code".into());
        let before = cfg.clone();
        let parked = [("shop-a", "/code/shop-a")];
        assert_eq!(
            register(&mut cfg, &parked, "/code/shop-a", "a", false),
            "shop-a"
        );

        assert_eq!(cfg.linked, before.linked);
        let stored = &cfg.overrides["/code/shop-a"];
        assert_eq!(stored.php, Some(v(8, 2)));
        assert_eq!(stored.secure, Some(true));
        assert_eq!(stored.web_root.as_deref(), Some("public"));
        assert_eq!(
            cfg.domains.parked["/code/shop-a"].primary,
            Some(sub("a.shop"))
        );
        assert_eq!(
            cfg.node.sites.get("/code/shop-a").map(String::as_str),
            Some("20")
        );

        forget(&mut cfg, &parked, "/code/shop-a");
        assert_eq!(cfg, before);
    }

    #[test]
    fn a_parked_site_from_the_first_scan_or_with_settings_is_adopted() {
        let parked = [("shop-a", "/code/shop-a")];
        for first_scan in [true, false] {
            let mut cfg = shop_config();
            if !first_scan {
                cfg.overrides.insert(
                    "/code/shop-a".into(),
                    SiteOverride {
                        secure: Some(false),
                        ..SiteOverride::default()
                    },
                );
            }
            let before = cfg.clone();
            register(&mut cfg, &parked, "/code/shop-a", "a", first_scan);
            assert_eq!(cfg.overrides, before.overrides);
            assert_eq!(cfg.node, before.node);
            let delta = &cfg.domains.parked["/code/shop-a"];
            assert_eq!(delta.added, [sub("a.shop")]);
            assert_eq!(delta.primary, None);
            assert_eq!(
                cfg.worktrees["/code/shop-a"].added,
                BTreeSet::from([WorktreeAddition::Domain])
            );
            forget(&mut cfg, &parked, "/code/shop-a");
            assert_eq!(cfg, before);
        }
    }

    #[test]
    fn what_yerd_records_itself_does_not_make_a_parked_site_the_users() {
        let mut cfg = shop_config();
        cfg.added.parked.insert("/code/shop-a".into(), 3);
        cfg.parked.claims.insert(
            "/code/shop-a".into(),
            yerd_config::ParkedClaim {
                name: "shop-a".into(),
                url_synced: true,
            },
        );
        let parked = [("shop-a", "/code/shop-a")];
        register(&mut cfg, &parked, "/code/shop-a", "a", false);
        assert!(cfg.worktrees["/code/shop-a"]
            .added
            .contains(&WorktreeAddition::Primary));
    }

    #[test]
    fn an_adopted_site_keeps_its_own_settings_through_register_and_forget() {
        let mut cfg = shop_config();
        cfg.linked
            .push(Site::linked("mine", "/elsewhere/a", v(8, 4)).unwrap());
        cfg.domains.linked.insert(
            "mine".into(),
            DomainDelta {
                added: vec![sub("own.mine")],
                suppressed: Vec::new(),
                primary: Some(sub("own.mine")),
            },
        );
        cfg.site_processes.linked.insert(
            "mine".into(),
            SiteProcessesConfigEntry {
                set: one_process(),
                project_trust: None,
            },
        );
        let before = cfg.clone();
        assert_eq!(register(&mut cfg, &[], "/elsewhere/a", "a", false), "mine");
        let router = worktree_router(&cfg, &[]);
        assert!(!apply_worktree_processes(
            &mut cfg,
            &router,
            "/elsewhere/a",
            SiteProcessSet::new(None, None, Vec::new()).unwrap()
        ));
        assert_eq!(cfg.linked, before.linked);
        assert_eq!(cfg.site_processes, before.site_processes);
        assert_eq!(cfg.node, before.node);
        assert_eq!(cfg.domains.linked["mine"].primary, Some(sub("own.mine")));
        assert_eq!(router.resolve("a.shop.test").unwrap().name(), "mine");

        forget(&mut cfg, &[], "/elsewhere/a");
        assert_eq!(cfg, before);
    }

    #[test]
    fn a_taken_name_gets_a_suffix_and_its_owner_keeps_its_settings() {
        let parked = [("shop-a", "/code/other")];
        for taken_by in ["linked", "parked", "proxy"] {
            let mut cfg = shop_config();
            let mut sites: &Parked<'_> = &[];
            match taken_by {
                "linked" => {
                    cfg.linked
                        .push(Site::linked("shop-a", "/code/other", v(8, 4)).unwrap());
                    cfg.favourites.sites.insert("shop-a".into());
                }
                "parked" => {
                    sites = &parked;
                    cfg.overrides.insert(
                        "/code/other".into(),
                        SiteOverride {
                            php: Some(v(8, 4)),
                            ..SiteOverride::default()
                        },
                    );
                }
                _ => cfg.proxies.push(
                    yerd_core::ProxySite::new(
                        "shop-a",
                        yerd_core::UpstreamTarget::from_url_str("http://127.0.0.1:9000").unwrap(),
                    )
                    .unwrap(),
                ),
            }
            let before = cfg.clone();
            let path = "/code/shop/.worktrees/a";
            assert_eq!(register(&mut cfg, sites, path, "a", false), "shop-a-2");
            assert_eq!(cfg.worktrees[path].domain, sub("a-2.shop"), "{taken_by}");
            forget(&mut cfg, sites, path);
            assert_eq!(cfg, before, "{taken_by}");
        }
    }

    #[test]
    fn a_taken_domain_or_a_missing_worktrees_gets_a_suffix() {
        let mut cfg = shop_config();
        cfg.domains.linked.insert(
            "shop".into(),
            DomainDelta {
                added: vec![sub("a.shop")],
                ..DomainDelta::default()
            },
        );
        register(&mut cfg, &[], "/wt/one", "a", false);
        assert_eq!(cfg.worktrees["/wt/one"].domain, sub("a-2.shop"));
        cfg.worktrees.get_mut("/wt/one").unwrap().state = WorktreeState::Missing;
        let without_link = {
            let mut served = cfg.clone();
            served.linked.retain(|site| site.name() == "shop");
            worktree_router(&served, &[])
        };
        let request = WorktreeRequest::default();
        let second = worktree_at("/wt/two", "a", &request);
        let name = apply_register_worktree(&mut cfg, &without_link, &second).unwrap();
        assert_eq!(name, "shop-a-3");
        assert!(cfg.linked.iter().any(|site| site.name() == "shop-a-2"));
    }

    #[test]
    fn worktree_processes_are_stored_once_and_undone() {
        let mut cfg = shop_config();
        let before = cfg.clone();
        register(&mut cfg, &[], "/wt/a", "a", false);
        let router = worktree_router(&cfg, &[]);
        assert!(apply_worktree_processes(
            &mut cfg,
            &router,
            "/wt/a",
            one_process()
        ));
        assert!(!apply_worktree_processes(
            &mut cfg,
            &router,
            "/wt/a",
            one_process()
        ));
        assert!(cfg.site_processes.linked.contains_key("shop-a"));
        forget(&mut cfg, &[], "/wt/a");
        assert_eq!(cfg, before);
    }

    #[test]
    fn purge_clears_every_map_a_site_is_keyed_in() {
        let mut cfg = shop_config();
        let keep = cfg.clone();
        let (name, path) = ("shop-a", "/wt/a");
        for key in [name, path] {
            let linked = key == name;
            macro_rules! fill {
                ($($section:ident = $value:expr),* $(,)?) => {
                    $(if linked {
                        cfg.$section.linked.insert(key.into(), $value);
                    } else {
                        cfg.$section.parked.insert(key.into(), $value);
                    })*
                };
            }
            fill! {
                domains = DomainDelta {
                    added: vec![sub(if linked { "x.a" } else { "y.a" })],
                    ..DomainDelta::default()
                },
                proxy_rules = Vec::new(),
                route_rules = Vec::new(),
                response_headers = Vec::new(),
                site_processes = SiteProcessesConfigEntry {
                    set: one_process(),
                    project_trust: None,
                },
                laravel_rust = 4000,
                laravel_go = 4001,
                lan_ports = 4002,
                added = 1,
            }
        }
        cfg.overrides.insert(path.into(), SiteOverride::default());
        cfg.node.sites.insert(path.into(), "22".into());
        cfg.added.baseline_pending.insert(path.into());
        cfg.parked.claims.insert(
            path.into(),
            yerd_config::ParkedClaim {
                name: name.into(),
                url_synced: false,
            },
        );
        cfg.favourites.sites.insert(name.into());
        cfg.insights.sites.insert(name.into());
        cfg.groups.members.insert(name.into(), "work".into());
        cfg.external_apps
            .site_editors
            .insert(name.into(), AppChoice::System);
        cfg.services.instances.insert(
            "reverb:shop-a".into(),
            yerd_config::ServiceInstance::default(),
        );
        for host in [name, "shop-a.test", "x.a.test", "y.a.test"] {
            cfg.tunnel.sites.insert(host.into(), "t".into());
            cfg.tunnel.passwords.insert(host.into(), "p".into());
        }
        purge_site_state(&mut cfg, Some(name), path);
        assert_eq!(cfg, keep);
    }

    #[test]
    fn set_default_php_sets_default_and_leaves_pins_alone() {
        let mut cfg = Config::default();
        cfg.overrides
            .entry("/srv/blog".to_string())
            .or_default()
            .php = Some(v(8, 4));
        cfg.linked
            .push(Site::linked("app", "/srv/app", v(8, 4)).unwrap());
        let applied = apply(
            &mut cfg,
            &empty_router(),
            &Request::SetDefaultPhp { version: v(8, 5) },
            None,
            v(8, 3),
        );
        assert!(applied.is_ok());
        assert_eq!(cfg.php.default, v(8, 5));
        assert_eq!(cfg.overrides.get("/srv/blog").unwrap().php, Some(v(8, 4)));
        assert_eq!(cfg.linked.first().unwrap().php(), v(8, 4));
    }

    fn router_with_parked(name: &str, root: &str) -> SiteRouter {
        let mut r = empty_router();
        r.insert(Site::parked(name, root, v(8, 3)).unwrap())
            .unwrap();
        r
    }

    #[test]
    fn add_proxy_registers_rejects_dup_and_loops() {
        let mut cfg = Config::default();
        let r = empty_router();
        apply(
            &mut cfg,
            &r,
            &Request::AddProxy {
                name: "Reverb".into(),
                url: "http://localhost:3000".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.proxies.len(), 1);
        assert_eq!(cfg.proxies[0].name(), "reverb");

        let dup = apply(
            &mut cfg,
            &r,
            &Request::AddProxy {
                name: "reverb".into(),
                url: "http://localhost:3001".into(),
            },
            None,
            v(8, 3),
        );
        assert!(matches!(dup, Err(MutateError::AlreadyExists(_))));

        let tld_loop = apply(
            &mut cfg,
            &r,
            &Request::AddProxy {
                name: "x".into(),
                url: "http://foo.test".into(),
            },
            None,
            v(8, 3),
        );
        assert!(matches!(tld_loop, Err(MutateError::Invalid(_))));
    }

    #[test]
    fn add_proxy_rejects_site_name_collision() {
        let mut cfg = Config::default();
        let r = router_with_parked("blog", "/srv/blog");
        let res = apply(
            &mut cfg,
            &r,
            &Request::AddProxy {
                name: "blog".into(),
                url: "http://localhost:3000".into(),
            },
            None,
            v(8, 3),
        );
        assert!(matches!(res, Err(MutateError::AlreadyExists(_))));
    }

    #[test]
    fn remove_proxy_reports_not_found() {
        let mut cfg = Config::default();
        let r = empty_router();
        assert!(matches!(
            apply(
                &mut cfg,
                &r,
                &Request::RemoveProxy {
                    name: "nope".into()
                },
                None,
                v(8, 3),
            ),
            Err(MutateError::NotFound(_))
        ));
    }

    #[test]
    fn add_and_remove_parked_proxy_rule_prunes_key() {
        let mut cfg = Config::default();
        let r = router_with_parked("blog", "/srv/blog");
        apply(
            &mut cfg,
            &r,
            &Request::AddProxyRule {
                site: "blog".into(),
                prefix: "/ws".into(),
                url: "http://127.0.0.1:3000".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.proxy_rules.parked.get("/srv/blog").unwrap().len(), 1);

        let dup = apply(
            &mut cfg,
            &r,
            &Request::AddProxyRule {
                site: "blog".into(),
                prefix: "/ws/".into(),
                url: "http://127.0.0.1:3001".into(),
            },
            None,
            v(8, 3),
        );
        assert!(matches!(dup, Err(MutateError::AlreadyExists(_))));

        apply(
            &mut cfg,
            &r,
            &Request::RemoveProxyRule {
                site: "blog".into(),
                prefix: "/ws".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(!cfg.proxy_rules.parked.contains_key("/srv/blog"));

        let unknown = apply(
            &mut cfg,
            &r,
            &Request::AddProxyRule {
                site: "nope".into(),
                prefix: "/x".into(),
                url: "http://127.0.0.1:3000".into(),
            },
            None,
            v(8, 3),
        );
        assert!(matches!(unknown, Err(MutateError::NotFound(_))));
    }

    fn add_grafana(cfg: &mut Config) {
        apply(
            cfg,
            &empty_router(),
            &Request::AddProxy {
                name: "grafana".into(),
                url: "http://localhost:3000".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
    }

    fn add_rule(cfg: &mut Config, router: &SiteRouter, site: &str, prefix: &str) {
        apply(
            cfg,
            router,
            &Request::AddProxyRule {
                site: site.into(),
                prefix: prefix.into(),
                url: "http://127.0.0.1:3000".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
    }

    fn update_rule(
        cfg: &mut Config,
        router: &SiteRouter,
        site: &str,
        prefix: &str,
        url: &str,
    ) -> Result<Applied, MutateError> {
        apply(
            cfg,
            router,
            &Request::UpdateProxyRule {
                site: site.into(),
                prefix: prefix.into(),
                url: url.into(),
            },
            None,
            v(8, 3),
        )
    }

    #[test]
    fn update_proxy_replaces_target_keeping_secure_and_domains() {
        let mut cfg = Config::default();
        add_grafana(&mut cfg);
        cfg.proxies[0].set_secure(true);
        cfg.domains.proxy.insert(
            "grafana".into(),
            DomainDelta {
                added: vec![
                    Domain::parse_subpart("custom").unwrap(),
                    Domain::parse_subpart("*.grafana").unwrap(),
                ],
                ..DomainDelta::default()
            },
        );
        let domains_before = cfg.domains.proxy.clone();

        apply(
            &mut cfg,
            &empty_router(),
            &Request::UpdateProxy {
                name: "Grafana".into(),
                url: "http://localhost:3001".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();

        assert_eq!(cfg.proxies.len(), 1);
        assert_eq!(
            cfg.proxies[0].target(),
            &UpstreamTarget::from_url_str("http://localhost:3001").unwrap()
        );
        assert_eq!(cfg.proxies[0].name(), "grafana");
        assert!(cfg.proxies[0].secure());
        assert_eq!(cfg.domains.proxy, domains_before);
    }

    #[test]
    fn update_proxy_reports_not_found() {
        let mut cfg = Config::default();
        add_grafana(&mut cfg);
        let before = cfg.clone();
        let res = apply(
            &mut cfg,
            &empty_router(),
            &Request::UpdateProxy {
                name: "nope".into(),
                url: "http://localhost:3001".into(),
            },
            None,
            v(8, 3),
        );
        assert!(matches!(res, Err(MutateError::NotFound(_))));
        assert_eq!(cfg, before);
    }

    #[test]
    fn update_proxy_invalid_targets_leave_proxy_unchanged() {
        for url in ["ftp://x", "not a url", "http://foo.test"] {
            let mut cfg = Config::default();
            add_grafana(&mut cfg);
            let before = cfg.clone();
            let res = apply(
                &mut cfg,
                &empty_router(),
                &Request::UpdateProxy {
                    name: "grafana".into(),
                    url: url.into(),
                },
                None,
                v(8, 3),
            );
            assert!(matches!(res, Err(MutateError::Invalid(_))), "url {url:?}");
            assert_eq!(cfg, before, "url {url:?}");
        }
    }

    #[test]
    fn update_parked_and_linked_proxy_rule_keeps_site_and_prefix() {
        let new_target = UpstreamTarget::from_url_str("http://127.0.0.1:8082").unwrap();

        let mut cfg = Config::default();
        let parked = router_with_parked("blog", "/srv/blog");
        add_rule(&mut cfg, &parked, "blog", "/ws");
        update_rule(&mut cfg, &parked, "Blog", "/ws/", "http://127.0.0.1:8082").unwrap();
        let rules = cfg.proxy_rules.parked.get("/srv/blog").unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].prefix(), "/ws");
        assert_eq!(rules[0].target(), &new_target);
        assert!(cfg.proxy_rules.linked.is_empty());

        let mut cfg = Config::default();
        let mut linked = empty_router();
        linked
            .insert(Site::linked("app", "/srv/app", v(8, 3)).unwrap())
            .unwrap();
        add_rule(&mut cfg, &linked, "app", "/live");
        update_rule(&mut cfg, &linked, "app", "/live", "http://127.0.0.1:8082").unwrap();
        let rules = cfg.proxy_rules.linked.get("app").unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].prefix(), "/live");
        assert_eq!(rules[0].target(), &new_target);
        assert!(cfg.proxy_rules.parked.is_empty());
    }

    #[test]
    fn update_proxy_rule_reports_not_found() {
        let mut router = router_with_parked("blog", "/srv/blog");
        router
            .insert(Site::parked("empty", "/srv/empty", v(8, 3)).unwrap())
            .unwrap();
        let mut cfg = Config::default();
        add_rule(&mut cfg, &router, "blog", "/ws");
        let cases = [("nope", "/ws"), ("empty", "/ws"), ("blog", "/other")];
        for (site, prefix) in cases {
            let before = cfg.clone();
            let res = update_rule(&mut cfg, &router, site, prefix, "http://127.0.0.1:8082");
            assert!(
                matches!(res, Err(MutateError::NotFound(_))),
                "case {site} {prefix}: {res:?}"
            );
            assert_eq!(cfg, before, "case {site} {prefix}");
        }
    }

    fn with_reverb(cfg: &mut Config, site: &str) {
        cfg.services.instances.insert(
            format!("reverb:{site}"),
            yerd_config::ServiceInstance {
                port: Some(8080),
                site: Some(site.into()),
                enabled: false,
                ..yerd_config::ServiceInstance::default()
            },
        );
    }

    #[test]
    fn update_proxy_rule_refuses_a_service_managed_rule() {
        let mut router = router_with_parked("blog", "/srv/blog");
        router
            .insert(Site::linked("app", "/srv/app", v(8, 3)).unwrap())
            .unwrap();
        let cases = [
            ("app", "app", "/app", true),
            ("app", "App", "/app/", true),
            ("blog", "blog", "/app", true),
            ("app", "app", "/live", false),
            ("other", "app", "/app", false),
            ("", "app", "/app", false),
        ];
        for (reverb_site, site, prefix, refused) in cases {
            let mut cfg = Config::default();
            if !reverb_site.is_empty() {
                with_reverb(&mut cfg, reverb_site);
            }
            let rule_site = site.to_ascii_lowercase();
            add_rule(&mut cfg, &router, &rule_site, prefix);
            let before = cfg.clone();
            let res = update_rule(&mut cfg, &router, site, prefix, "http://127.0.0.1:8082");
            let case = format!("reverb on {reverb_site:?}, edit {site}{prefix}");
            if refused {
                let Err(MutateError::Invalid(msg)) = res else {
                    panic!("{case}: expected Invalid, got {res:?}");
                };
                assert!(
                    msg.contains("managed by the Reverb service"),
                    "{case}: {msg}"
                );
                assert!(
                    msg.contains("yerd service set-port reverb:"),
                    "{case}: {msg}"
                );
                assert_eq!(cfg, before, "{case}");
            } else {
                assert!(res.is_ok(), "{case}: {res:?}");
                assert_ne!(cfg, before, "{case}");
            }
        }
    }

    #[test]
    fn update_proxy_rule_reports_missing_managed_rule_as_not_found() {
        let router = router_with_parked("blog", "/srv/blog");
        let mut cfg = Config::default();
        with_reverb(&mut cfg, "blog");
        let res = update_rule(&mut cfg, &router, "blog", "/app", "http://127.0.0.1:8082");
        assert!(matches!(res, Err(MutateError::NotFound(_))), "{res:?}");
    }

    #[test]
    fn managed_rule_service_matches_site_and_prefix() {
        let mut cfg = Config::default();
        with_reverb(&mut cfg, "Blog");
        let found = ManagedRule {
            service: "Reverb",
            wire_id: "reverb:Blog",
        };
        let cases = [
            ("blog", "/app", Some(found)),
            ("blog", "/app/", Some(found)),
            ("blog", "/ws", None),
            ("shop", "/app", None),
        ];
        for (site, prefix, want) in cases {
            assert_eq!(
                managed_rule_service(&cfg, site, prefix),
                want,
                "{site}{prefix}"
            );
        }
    }

    #[test]
    fn link_and_unlink_migrate_proxy_rules() {
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".to_string());
        let rule = yerd_core::ProxyRule::new(
            "/ws",
            yerd_core::UpstreamTarget::from_url_str("http://127.0.0.1:3000").unwrap(),
        )
        .unwrap();
        cfg.proxy_rules
            .parked
            .insert("/srv/app".to_string(), vec![rule]);

        apply(
            &mut cfg,
            &empty_router(),
            &Request::Link {
                name: "app".into(),
                path: PathBuf::from("/ignored"),
            },
            Some(PathBuf::from("/srv/app")),
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.proxy_rules.parked.is_empty());
        assert_eq!(cfg.proxy_rules.linked.get("app").unwrap().len(), 1);

        let mut router = empty_router();
        router
            .insert(Site::linked("app", "/srv/app", v(8, 3)).unwrap())
            .unwrap();
        apply(
            &mut cfg,
            &router,
            &Request::Unlink { name: "app".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.proxy_rules.linked.is_empty());
        assert_eq!(cfg.proxy_rules.parked.get("/srv/app").unwrap().len(), 1);
    }

    #[test]
    fn is_under_root_compares_whole_components() {
        let cases = [
            ("/srv", "/srv", true),
            ("/srv/blog", "/srv", true),
            ("/srv/a/b", "/srv", true),
            ("/srv-backup/app", "/srv", false),
            ("/workspace", "/", true),
            ("/other/blog", "/srv", false),
        ];
        for (docroot, root, want) in cases {
            assert_eq!(is_under_root(docroot, root), want, "{docroot} under {root}");
        }
    }

    #[test]
    fn unpark_drops_proxy_rules_under_root() {
        let mut cfg = Config::default();
        let rule = yerd_core::ProxyRule::new(
            "/ws",
            yerd_core::UpstreamTarget::from_url_str("http://127.0.0.1:3000").unwrap(),
        )
        .unwrap();
        cfg.parked.paths.insert("/srv".to_string());
        cfg.proxy_rules
            .parked
            .insert("/srv/app".to_string(), vec![rule]);
        apply(
            &mut cfg,
            &empty_router(),
            &Request::Unpark {
                path: "/srv".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.proxy_rules.parked.is_empty());
    }

    #[test]
    fn route_rule_add_and_remove_on_a_linked_site() {
        let mut cfg = Config::default();
        let mut router = empty_router();
        router
            .insert(Site::linked("portal", "/srv/portal", v(8, 3)).unwrap())
            .unwrap();

        apply(
            &mut cfg,
            &router,
            &Request::AddRouteRule {
                site: "Portal".into(),
                prefix: "/api/".into(),
                target: "api/index.php".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        let rules = cfg.route_rules.linked.get("portal").unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].prefix(), "/api");
        assert_eq!(rules[0].target(), "api/index.php");

        apply(
            &mut cfg,
            &router,
            &Request::RemoveRouteRule {
                site: "portal".into(),
                prefix: "/api/".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(
            cfg.route_rules.linked.is_empty(),
            "removing the last rule must prune the site's entry"
        );
    }

    #[test]
    fn route_rule_add_and_remove_on_a_parked_site() {
        let mut cfg = Config::default();
        let mut router = empty_router();
        router
            .insert(Site::parked("blog", "/srv/blog", v(8, 3)).unwrap())
            .unwrap();

        apply(
            &mut cfg,
            &router,
            &Request::AddRouteRule {
                site: "blog".into(),
                prefix: "/".into(),
                target: "index.html".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.route_rules.parked.get("/srv/blog").unwrap().len(), 1);

        apply(
            &mut cfg,
            &router,
            &Request::RemoveRouteRule {
                site: "blog".into(),
                prefix: "/".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.route_rules.parked.is_empty());
    }

    #[test]
    fn route_rule_rejects_duplicate_unknown_site_and_bad_input() {
        let mut cfg = Config::default();
        let mut router = empty_router();
        router
            .insert(Site::linked("portal", "/srv/portal", v(8, 3)).unwrap())
            .unwrap();
        let add = |cfg: &mut Config, prefix: &str, target: &str, site: &str| {
            apply(
                cfg,
                &router,
                &Request::AddRouteRule {
                    site: site.into(),
                    prefix: prefix.into(),
                    target: target.into(),
                },
                None,
                v(8, 3),
            )
        };

        add(&mut cfg, "/api", "api/index.php", "portal").unwrap();
        assert!(matches!(
            add(&mut cfg, "/api/", "other/index.php", "portal"),
            Err(MutateError::AlreadyExists(_))
        ));
        assert!(matches!(
            add(&mut cfg, "/api", "api/index.php", "ghost"),
            Err(MutateError::NotFound(_))
        ));
        assert!(matches!(
            add(&mut cfg, "api", "api/index.php", "portal"),
            Err(MutateError::Invalid(_))
        ));
        assert!(matches!(
            add(&mut cfg, "/x", "../escape.php", "portal"),
            Err(MutateError::Invalid(_))
        ));
    }

    #[test]
    fn removing_an_absent_route_rule_is_not_found() {
        let mut cfg = Config::default();
        let mut router = empty_router();
        router
            .insert(Site::linked("portal", "/srv/portal", v(8, 3)).unwrap())
            .unwrap();
        assert!(matches!(
            apply(
                &mut cfg,
                &router,
                &Request::RemoveRouteRule {
                    site: "portal".into(),
                    prefix: "/api".into(),
                },
                None,
                v(8, 3),
            ),
            Err(MutateError::NotFound(_))
        ));
    }

    #[test]
    fn link_and_unlink_migrate_route_rules() {
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".to_string());
        let rule = yerd_core::RouteRule::new("/api", "api/index.php").unwrap();
        cfg.route_rules
            .parked
            .insert("/srv/app".to_string(), vec![rule]);

        apply(
            &mut cfg,
            &empty_router(),
            &Request::Link {
                name: "app".into(),
                path: PathBuf::from("/ignored"),
            },
            Some(PathBuf::from("/srv/app")),
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.route_rules.parked.is_empty());
        assert_eq!(cfg.route_rules.linked.get("app").unwrap().len(), 1);

        let mut router = empty_router();
        router
            .insert(Site::linked("app", "/srv/app", v(8, 3)).unwrap())
            .unwrap();
        apply(
            &mut cfg,
            &router,
            &Request::Unlink { name: "app".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.route_rules.linked.is_empty());
        assert_eq!(cfg.route_rules.parked.get("/srv/app").unwrap().len(), 1);
    }

    #[test]
    fn unpark_drops_route_rules_under_root() {
        let mut cfg = Config::default();
        let rule = yerd_core::RouteRule::new("/api", "api/index.php").unwrap();
        cfg.parked.paths.insert("/srv".to_string());
        cfg.route_rules
            .parked
            .insert("/srv/app".to_string(), vec![rule]);
        apply(
            &mut cfg,
            &empty_router(),
            &Request::Unpark {
                path: "/srv".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.route_rules.parked.is_empty());
    }

    fn spec(name: &str, command: &str) -> SiteProcessSpec {
        SiteProcessSpec {
            name: name.into(),
            command: command.into(),
            cwd: None,
            kind: yerd_core::site_process::ProcessKind::Daemon,
            mode: yerd_core::site_process::ProcessMode::OnRequest,
            readiness: None,
            stop_signal: yerd_core::site_process::StopSignal::Term,
            stop_grace_secs: None,
        }
    }

    fn process_mutation(
        cfg: &mut Config,
        router: &SiteRouter,
        req: Request,
    ) -> Result<Applied, MutateError> {
        apply(cfg, router, &req, None, v(8, 3))
    }

    fn names(entry: &SiteProcessesConfigEntry) -> Vec<&str> {
        entry
            .set
            .processes()
            .iter()
            .map(SiteProcess::name)
            .collect()
    }

    #[allow(clippy::too_many_lines)]
    #[test]
    fn site_process_add_update_remove_on_linked_and_parked_sites() {
        for (router, linked, key) in [
            (linked_portal_router(), true, "portal"),
            (
                router_with_parked("portal", "/srv/portal"),
                false,
                "/srv/portal",
            ),
        ] {
            let mut cfg = Config::default();
            let entry = |cfg: &Config| {
                let map = if linked {
                    &cfg.site_processes.linked
                } else {
                    &cfg.site_processes.parked
                };
                map.get(key).cloned()
            };
            for (name, command) in [("vite", "npm run dev"), ("horizon", "php artisan horizon")] {
                process_mutation(
                    &mut cfg,
                    &router,
                    Request::AddSiteProcess {
                        site: "Portal".into(),
                        process: spec(name, command),
                    },
                )
                .unwrap();
            }
            assert_eq!(names(&entry(&cfg).unwrap()), vec!["vite", "horizon"]);
            assert!(matches!(
                process_mutation(
                    &mut cfg,
                    &router,
                    Request::AddSiteProcess {
                        site: "portal".into(),
                        process: spec("vite", "other"),
                    },
                ),
                Err(MutateError::AlreadyExists(_))
            ));

            process_mutation(
                &mut cfg,
                &router,
                Request::UpdateSiteProcess {
                    site: "portal".into(),
                    name: "vite".into(),
                    process: spec("dev", "pnpm dev"),
                },
            )
            .unwrap();
            let updated = entry(&cfg).unwrap();
            assert_eq!(names(&updated), vec!["dev", "horizon"]);
            assert_eq!(updated.set.get("dev").unwrap().command(), "pnpm dev");
            assert!(matches!(
                process_mutation(
                    &mut cfg,
                    &router,
                    Request::UpdateSiteProcess {
                        site: "portal".into(),
                        name: "dev".into(),
                        process: spec("horizon", "x"),
                    },
                ),
                Err(MutateError::AlreadyExists(_))
            ));
            assert!(matches!(
                process_mutation(
                    &mut cfg,
                    &router,
                    Request::UpdateSiteProcess {
                        site: "portal".into(),
                        name: "ghost".into(),
                        process: spec("ghost", "x"),
                    },
                ),
                Err(MutateError::NotFound(_))
            ));

            for name in ["dev", "horizon"] {
                process_mutation(
                    &mut cfg,
                    &router,
                    Request::RemoveSiteProcess {
                        site: "portal".into(),
                        name: name.into(),
                    },
                )
                .unwrap();
            }
            assert!(entry(&cfg).is_none(), "the last removal prunes the entry");
            assert!(matches!(
                process_mutation(
                    &mut cfg,
                    &router,
                    Request::RemoveSiteProcess {
                        site: "portal".into(),
                        name: "dev".into(),
                    },
                ),
                Err(MutateError::NotFound(_))
            ));
        }
    }

    #[test]
    fn site_process_rejects_unknown_sites_and_invalid_definitions() {
        let mut cfg = Config::default();
        let router = linked_portal_router();
        assert!(matches!(
            process_mutation(
                &mut cfg,
                &router,
                Request::AddSiteProcess {
                    site: "ghost".into(),
                    process: spec("vite", "npm run dev"),
                },
            ),
            Err(MutateError::NotFound(_))
        ));
        for bad in [
            spec("Bad Name", "x"),
            spec("vite", "  "),
            spec("vite", "a\u{202e}b"),
        ] {
            assert!(matches!(
                process_mutation(
                    &mut cfg,
                    &router,
                    Request::AddSiteProcess {
                        site: "portal".into(),
                        process: bad,
                    },
                ),
                Err(MutateError::InvalidSetting(_))
            ));
        }
    }

    #[test]
    fn site_process_settings_set_reset_and_prune() {
        let mut cfg = Config::default();
        let router = linked_portal_router();
        let settings =
            |idle: Option<u32>, wake: Option<bool>, reset_idle: bool, reset_wake: bool| {
                Request::SetSiteProcessSettings {
                    site: "portal".into(),
                    idle_timeout_minutes: idle,
                    wake_on_shared: wake,
                    reset_idle_timeout: reset_idle,
                    reset_wake_on_shared: reset_wake,
                }
            };
        process_mutation(
            &mut cfg,
            &router,
            settings(Some(5), Some(false), false, false),
        )
        .unwrap();
        let set = &cfg.site_processes.linked["portal"].set;
        assert_eq!(set.idle_timeout_minutes(), Some(5));
        assert_eq!(set.wake_on_shared(), Some(false));

        process_mutation(&mut cfg, &router, settings(None, None, true, false)).unwrap();
        let set = &cfg.site_processes.linked["portal"].set;
        assert_eq!(set.idle_timeout_minutes(), None);
        assert_eq!(set.wake_on_shared(), Some(false));

        assert!(matches!(
            process_mutation(&mut cfg, &router, settings(Some(0), None, false, false)),
            Err(MutateError::InvalidSetting(_))
        ));
        process_mutation(&mut cfg, &router, settings(Some(9), None, false, true)).unwrap();
        process_mutation(&mut cfg, &router, settings(None, None, true, true)).unwrap();
        assert!(cfg.site_processes.linked.is_empty());
    }

    #[test]
    fn site_process_defaults_reset_then_apply_and_validate() {
        use yerd_core::site_process::{SiteProcessDefaultField, SiteProcessDefaults};
        let mut cfg = Config::default();
        let router = empty_router();
        let set_full = |reset: Vec<SiteProcessDefaultField>,
                        idle: Option<u32>,
                        hold: Option<u32>,
                        log_max_mb: Option<u32>| {
            Request::SetSiteProcessDefaults {
                idle_minutes: idle,
                hold_secs: hold,
                failure_cooldown_secs: None,
                run_timeout_secs: None,
                alive_secs: None,
                stop_grace_secs: None,
                wake_on_shared: Some(false),
                log_max_mb,
                reset,
            }
        };
        let set = |reset: Vec<SiteProcessDefaultField>, idle: Option<u32>, hold: Option<u32>| {
            set_full(reset, idle, hold, None)
        };
        process_mutation(&mut cfg, &router, set(Vec::new(), Some(20), Some(45))).unwrap();
        assert_eq!(cfg.site_process_defaults.idle_minutes, 20);
        assert_eq!(cfg.site_process_defaults.hold_secs, 45);
        assert!(!cfg.site_process_defaults.wake_on_shared);

        process_mutation(
            &mut cfg,
            &router,
            set(vec![SiteProcessDefaultField::IdleMinutes], None, None),
        )
        .unwrap();
        assert_eq!(
            cfg.site_process_defaults.idle_minutes,
            SiteProcessDefaults::default().idle_minutes
        );
        assert_eq!(cfg.site_process_defaults.hold_secs, 45);

        assert!(matches!(
            process_mutation(&mut cfg, &router, set(Vec::new(), None, Some(0))),
            Err(MutateError::InvalidSetting(_))
        ));
        assert_eq!(cfg.site_process_defaults.hold_secs, 45);

        process_mutation(
            &mut cfg,
            &router,
            set_full(Vec::new(), None, None, Some(25)),
        )
        .unwrap();
        assert_eq!(cfg.site_process_defaults.log_max_mb, 25);
        assert!(matches!(
            process_mutation(&mut cfg, &router, set_full(Vec::new(), None, None, Some(0))),
            Err(MutateError::InvalidSetting(_))
        ));
        process_mutation(
            &mut cfg,
            &router,
            set(vec![SiteProcessDefaultField::LogMaxMb], None, None),
        )
        .unwrap();
        assert_eq!(
            cfg.site_process_defaults.log_max_mb,
            SiteProcessDefaults::default().log_max_mb
        );
    }

    #[test]
    fn unlinking_an_alias_keeps_the_parked_sites_own_processes() {
        let process = |name: &str| SiteProcessesConfigEntry {
            set: SiteProcessSet::new(
                None,
                None,
                vec![SiteProcess::new(
                    name,
                    "x",
                    None,
                    yerd_core::site_process::ProcessKind::Daemon,
                    yerd_core::site_process::ProcessMode::OnRequest,
                    None,
                    yerd_core::site_process::StopSignal::Term,
                    None,
                )
                .unwrap()],
            )
            .unwrap(),
            project_trust: None,
        };
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".to_string());
        cfg.linked
            .push(Site::linked("alias", "/srv/blog", v(8, 3)).unwrap());
        cfg.site_processes
            .linked
            .insert("alias".to_string(), process("alias-proc"));
        cfg.site_processes
            .parked
            .insert("/srv/blog".to_string(), process("blog-proc"));
        let mut router = empty_router();
        router
            .insert(Site::linked("alias", "/srv/blog", v(8, 3)).unwrap())
            .unwrap();
        apply(
            &mut cfg,
            &router,
            &Request::Unlink {
                name: "alias".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.site_processes.linked.is_empty());
        assert_eq!(
            cfg.site_processes.parked.get("/srv/blog"),
            Some(&process("blog-proc"))
        );
    }

    #[test]
    fn link_unlink_and_unpark_migrate_site_processes() {
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".to_string());
        let entry = SiteProcessesConfigEntry {
            set: SiteProcessSet::new(
                Some(5),
                None,
                vec![SiteProcess::new(
                    "vite",
                    "npm run dev",
                    None,
                    yerd_core::site_process::ProcessKind::Daemon,
                    yerd_core::site_process::ProcessMode::OnRequest,
                    None,
                    yerd_core::site_process::StopSignal::Term,
                    None,
                )
                .unwrap()],
            )
            .unwrap(),
            project_trust: None,
        };
        cfg.site_processes
            .parked
            .insert("/srv/app".to_string(), entry.clone());

        apply(
            &mut cfg,
            &empty_router(),
            &Request::Link {
                name: "app".into(),
                path: PathBuf::from("/ignored"),
            },
            Some(PathBuf::from("/srv/app")),
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.site_processes.parked.is_empty());
        assert_eq!(cfg.site_processes.linked.get("app"), Some(&entry));

        let mut router = empty_router();
        router
            .insert(Site::linked("app", "/srv/app", v(8, 3)).unwrap())
            .unwrap();
        apply(
            &mut cfg,
            &router,
            &Request::Unlink { name: "app".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.site_processes.linked.is_empty());
        assert_eq!(cfg.site_processes.parked.get("/srv/app"), Some(&entry));

        apply(
            &mut cfg,
            &empty_router(),
            &Request::Unpark {
                path: "/srv".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.site_processes.parked.is_empty());
    }

    #[test]
    fn link_unlink_and_unpark_migrate_laravel_rust_ports() {
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".to_string());
        cfg.laravel_rust.parked.insert("/srv/app".to_string(), 8100);

        apply(
            &mut cfg,
            &empty_router(),
            &Request::Link {
                name: "app".into(),
                path: PathBuf::from("/ignored"),
            },
            Some(PathBuf::from("/srv/app")),
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.laravel_rust.parked.is_empty());
        assert_eq!(cfg.laravel_rust.linked.get("app"), Some(&8100));

        let mut router = empty_router();
        router
            .insert(Site::linked("app", "/srv/app", v(8, 3)).unwrap())
            .unwrap();
        cfg.laravel_rust.parked.insert("/srv/app".to_string(), 8105);
        apply(
            &mut cfg,
            &router,
            &Request::Unlink { name: "app".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.laravel_rust.linked.is_empty());
        assert_eq!(
            cfg.laravel_rust.parked.get("/srv/app"),
            Some(&8105),
            "a parked twin's own port wins"
        );

        cfg.laravel_rust
            .parked
            .insert("/elsewhere/x".to_string(), 8106);
        apply(
            &mut cfg,
            &empty_router(),
            &Request::Unpark {
                path: "/srv".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.laravel_rust.parked.len(), 1);
        assert_eq!(cfg.laravel_rust.parked.get("/elsewhere/x"), Some(&8106));
    }

    #[test]
    fn set_site_lan_opens_closes_and_keeps_the_port() {
        let mut cfg = Config::default();
        let r = router_with_parked("shop", "/srv/shop");
        let busy = |p: u16| p != 7400;

        apply_set_site_lan(&mut cfg, &r, "Shop", true, busy).unwrap();
        assert_eq!(cfg.lan_ports.parked.get("/srv/shop"), Some(&7401));

        apply_set_site_lan(&mut cfg, &r, "shop", true, |_| false).unwrap();
        assert_eq!(
            cfg.lan_ports.parked.get("/srv/shop"),
            Some(&7401),
            "an open site keeps its port without probing"
        );

        apply_set_site_lan(&mut cfg, &r, "shop", false, |_| true).unwrap();
        assert!(cfg.lan_ports.is_empty());
        apply_set_site_lan(&mut cfg, &r, "shop", false, |_| true).unwrap();
        assert!(cfg.lan_ports.is_empty(), "closing twice is a no-op");
    }

    #[test]
    fn set_site_lan_skips_ports_other_settings_claim() {
        let mut cfg = Config::default();
        cfg.lan_setup_port = 7400;
        cfg.mail.port = 7401;
        cfg.lan_ports.parked.insert("/srv/other".to_string(), 7402);
        let mut r = router_with_parked("shop", "/srv/shop");
        r.insert(Site::linked("api", "/srv/api", v(8, 3)).unwrap())
            .unwrap();
        apply_set_site_lan(&mut cfg, &r, "api", true, |_| true).unwrap();
        assert_eq!(cfg.lan_ports.linked.get("api"), Some(&7403));
    }

    #[test]
    fn set_site_lan_skips_process_and_local_proxy_ports() {
        let mut cfg = Config::default();
        let worker = yerd_core::site_process::SiteProcess::new(
            "app",
            "npm run serve",
            None,
            yerd_core::site_process::ProcessKind::Daemon,
            yerd_core::site_process::ProcessMode::OnRequest,
            Some(yerd_core::site_process::Readiness::Tcp(7400)),
            yerd_core::site_process::StopSignal::Term,
            None,
        )
        .unwrap();
        cfg.site_processes
            .parked
            .entry("/srv/other".to_owned())
            .or_default()
            .set = yerd_core::site_process::SiteProcessSet::new(None, None, vec![worker]).unwrap();
        let target = yerd_core::UpstreamTarget::from_url_str("http://127.0.0.1:7401").unwrap();
        cfg.proxies
            .push(yerd_core::ProxySite::new("vite", target).unwrap());
        let r = router_with_parked("shop", "/srv/shop");
        apply_set_site_lan(&mut cfg, &r, "shop", true, |_| true).unwrap();
        assert_eq!(cfg.lan_ports.parked.get("/srv/shop"), Some(&7402));
    }

    #[test]
    fn set_site_lan_rejects_unknown_sites_and_a_full_range() {
        let mut cfg = Config::default();
        let r = router_with_parked("shop", "/srv/shop");
        assert!(matches!(
            apply_set_site_lan(&mut cfg, &r, "ghost", true, |_| true),
            Err(MutateError::NotFound(_))
        ));
        let err = apply_set_site_lan(&mut cfg, &r, "shop", true, |_| false).unwrap_err();
        assert!(matches!(err, MutateError::NoFreePort(_)));
        assert_eq!(error_code(&err), ErrorCode::PortInUse);
        assert!(cfg.lan_ports.is_empty());
    }

    #[test]
    fn link_unlink_and_unpark_migrate_lan_ports() {
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".to_string());
        cfg.lan_ports.parked.insert("/srv/app".to_string(), 7400);

        apply(
            &mut cfg,
            &empty_router(),
            &Request::Link {
                name: "app".into(),
                path: PathBuf::from("/ignored"),
            },
            Some(PathBuf::from("/srv/app")),
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.lan_ports.parked.is_empty());
        assert_eq!(cfg.lan_ports.linked.get("app"), Some(&7400));

        let mut router = empty_router();
        router
            .insert(Site::linked("app", "/srv/app", v(8, 3)).unwrap())
            .unwrap();
        apply(
            &mut cfg,
            &router,
            &Request::Unlink { name: "app".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.lan_ports.linked.is_empty());
        assert_eq!(cfg.lan_ports.parked.get("/srv/app"), Some(&7400));

        cfg.lan_ports
            .parked
            .insert("/elsewhere/x".to_string(), 7401);
        apply(
            &mut cfg,
            &empty_router(),
            &Request::Unpark {
                path: "/srv".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.lan_ports.parked.len(), 1);
        assert_eq!(cfg.lan_ports.parked.get("/elsewhere/x"), Some(&7401));
    }

    #[test]
    fn unlink_outside_a_parked_root_drops_the_lan_port() {
        let mut cfg = Config::default();
        let mut router = empty_router();
        router
            .insert(Site::linked("app", "/elsewhere/app", v(8, 3)).unwrap())
            .unwrap();
        cfg.linked
            .push(Site::linked("app", "/elsewhere/app", v(8, 3)).unwrap());
        cfg.lan_ports.linked.insert("app".to_string(), 7400);
        apply(
            &mut cfg,
            &router,
            &Request::Unlink { name: "app".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.lan_ports.is_empty());
    }

    #[test]
    fn unlink_retargets_the_moved_laravel_rust_server_to_the_twin_port() {
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".to_string());
        cfg.laravel_rust.parked.insert("/srv/app".to_string(), 8100);
        apply(
            &mut cfg,
            &empty_router(),
            &Request::Link {
                name: "app".into(),
                path: PathBuf::from("/ignored"),
            },
            Some(PathBuf::from("/srv/app")),
            v(8, 3),
        )
        .unwrap();
        let mut router = empty_router();
        router
            .insert(Site::linked("app", "/srv/app", v(8, 3)).unwrap())
            .unwrap();
        apply(
            &mut cfg,
            &router,
            &Request::SetLaravelRustServer {
                site: "app".into(),
                enabled: true,
            },
            None,
            v(8, 3),
        )
        .unwrap();
        cfg.laravel_rust.parked.insert("/srv/app".to_string(), 8105);
        apply(
            &mut cfg,
            &router,
            &Request::Unlink { name: "app".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.laravel_rust.linked.is_empty());
        assert!(cfg.site_processes.linked.is_empty());
        assert_eq!(cfg.laravel_rust.parked.get("/srv/app"), Some(&8105));
        let moved = cfg
            .site_processes
            .parked
            .get("/srv/app")
            .and_then(|e| e.set.get(yerd_core::laravel_rust::SERVER_PROCESS))
            .unwrap();
        assert_eq!(
            moved,
            &yerd_core::laravel_rust::server_process(8105).unwrap()
        );
    }

    #[test]
    fn unlink_keeps_the_moved_laravel_rust_server_when_the_port_moves_too() {
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".to_string());
        let mut router = empty_router();
        router
            .insert(Site::linked("app", "/srv/app", v(8, 3)).unwrap())
            .unwrap();
        cfg.linked
            .push(Site::linked("app", "/srv/app", v(8, 3)).unwrap());
        cfg.laravel_rust.linked.insert("app".to_string(), 8100);
        apply(
            &mut cfg,
            &router,
            &Request::SetLaravelRustServer {
                site: "app".into(),
                enabled: true,
            },
            None,
            v(8, 3),
        )
        .unwrap();
        apply(
            &mut cfg,
            &router,
            &Request::Unlink { name: "app".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.laravel_rust.parked.get("/srv/app"), Some(&8100));
        let moved = cfg
            .site_processes
            .parked
            .get("/srv/app")
            .and_then(|e| e.set.get(yerd_core::laravel_rust::SERVER_PROCESS))
            .unwrap();
        assert_eq!(
            moved,
            &yerd_core::laravel_rust::server_process(8100).unwrap()
        );
    }

    #[test]
    fn unlink_outside_a_parked_root_drops_the_laravel_rust_port() {
        let mut cfg = Config::default();
        cfg.linked
            .push(Site::linked("app", "/opt/app", v(8, 3)).unwrap());
        cfg.laravel_rust.linked.insert("app".to_string(), 8100);
        let mut router = empty_router();
        router
            .insert(Site::linked("app", "/opt/app", v(8, 3)).unwrap())
            .unwrap();
        apply(
            &mut cfg,
            &router,
            &Request::Unlink { name: "app".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.laravel_rust.is_empty());
    }

    fn go_server(port: u16) -> SiteProcess {
        yerd_core::laravel_app::server_process(AppFramework::Go, port).unwrap()
    }

    fn set_go(
        cfg: &mut Config,
        router: &SiteRouter,
        enabled: bool,
    ) -> Result<Applied, MutateError> {
        apply(
            cfg,
            router,
            &Request::SetLaravelGoServer {
                site: "shop".into(),
                enabled,
            },
            None,
            v(8, 3),
        )
    }

    fn linked_shop_router() -> SiteRouter {
        let mut router = empty_router();
        router
            .insert(Site::linked("shop", "/srv/shop", v(8, 3)).unwrap())
            .unwrap();
        router
    }

    #[test]
    fn link_unlink_and_unpark_migrate_laravel_go_ports() {
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".to_string());
        cfg.laravel_go.parked.insert("/srv/shop".to_string(), 8100);
        apply(
            &mut cfg,
            &empty_router(),
            &Request::Link {
                name: "shop".into(),
                path: PathBuf::from("/ignored"),
            },
            Some(PathBuf::from("/srv/shop")),
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.laravel_go.parked.is_empty());
        assert_eq!(cfg.laravel_go.linked.get("shop"), Some(&8100));
        assert!(cfg.laravel_rust.is_empty());

        apply(
            &mut cfg,
            &linked_shop_router(),
            &Request::Unlink {
                name: "shop".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.laravel_go.linked.is_empty());
        assert_eq!(cfg.laravel_go.parked.get("/srv/shop"), Some(&8100));

        cfg.laravel_go
            .parked
            .insert("/elsewhere/x".to_string(), 8106);
        apply(
            &mut cfg,
            &empty_router(),
            &Request::Unpark {
                path: "/srv".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.laravel_go.parked.len(), 1);
        assert_eq!(cfg.laravel_go.parked.get("/elsewhere/x"), Some(&8106));
    }

    #[test]
    fn unlink_retargets_the_moved_laravel_go_server_to_the_twin_port() {
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".to_string());
        cfg.linked
            .push(Site::linked("shop", "/srv/shop", v(8, 3)).unwrap());
        cfg.laravel_go.linked.insert("shop".to_string(), 8100);
        let router = linked_shop_router();
        set_go(&mut cfg, &router, true).unwrap();
        cfg.laravel_go.parked.insert("/srv/shop".to_string(), 8105);
        apply(
            &mut cfg,
            &router,
            &Request::Unlink {
                name: "shop".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.laravel_go.linked.is_empty());
        assert_eq!(cfg.laravel_go.parked.get("/srv/shop"), Some(&8105));
        let moved = cfg
            .site_processes
            .parked
            .get("/srv/shop")
            .and_then(|e| e.set.get("laravel-go"))
            .unwrap();
        assert_eq!(moved, &go_server(8105));
    }

    #[test]
    fn set_laravel_go_server_adds_and_removes_the_go_process() {
        let mut cfg = Config::default();
        cfg.linked
            .push(Site::linked("shop", "/srv/shop", v(8, 3)).unwrap());
        cfg.laravel_go.linked.insert("shop".to_string(), 8101);
        let router = linked_shop_router();
        set_go(&mut cfg, &router, true).unwrap();
        let entry = cfg.site_processes.linked.get("shop").unwrap();
        assert_eq!(entry.set.get("laravel-go"), Some(&go_server(8101)));
        assert!(entry.set.get("laravel-rust").is_none());

        set_go(&mut cfg, &router, false).unwrap();
        assert!(!cfg.site_processes.linked.contains_key("shop"));
    }

    #[test]
    fn set_laravel_go_server_refuses_a_port_another_process_waits_on() {
        let mut cfg = Config::default();
        cfg.linked
            .push(Site::linked("shop", "/srv/shop", v(8, 3)).unwrap());
        cfg.laravel_go.linked.insert("shop".to_string(), 8101);
        let other = SiteProcess::new(
            "renamed",
            "npm run dev",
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
            .entry("shop".to_owned())
            .or_default()
            .set = SiteProcessSet::new(None, None, vec![other]).unwrap();
        let err = set_go(&mut cfg, &linked_shop_router(), true).unwrap_err();
        assert!(
            err.to_string()
                .contains("process renamed already waits on port 8101"),
            "{err}"
        );
    }

    #[test]
    fn set_laravel_go_server_without_a_go_port_is_not_found() {
        let mut cfg = Config::default();
        cfg.linked
            .push(Site::linked("shop", "/srv/shop", v(8, 3)).unwrap());
        cfg.laravel_rust.linked.insert("shop".to_string(), 8101);
        let err = set_go(&mut cfg, &linked_shop_router(), true).unwrap_err();
        assert!(
            err.to_string().contains("shop is not a Laravel Go site"),
            "{err}"
        );
    }

    fn set_header(
        cfg: &mut Config,
        router: &SiteRouter,
        site: &str,
        name: &str,
        value: &str,
    ) -> Result<Applied, MutateError> {
        apply(
            cfg,
            router,
            &Request::SetResponseHeader {
                site: site.into(),
                name: name.into(),
                value: value.into(),
            },
            None,
            v(8, 3),
        )
    }

    fn remove_header(
        cfg: &mut Config,
        router: &SiteRouter,
        site: &str,
        name: &str,
    ) -> Result<Applied, MutateError> {
        apply(
            cfg,
            router,
            &Request::RemoveResponseHeader {
                site: site.into(),
                name: name.into(),
            },
            None,
            v(8, 3),
        )
    }

    fn linked_portal_router() -> SiteRouter {
        let mut router = empty_router();
        router
            .insert(Site::linked("portal", "/srv/portal", v(8, 3)).unwrap())
            .unwrap();
        router
    }

    #[test]
    fn response_header_set_and_remove_on_a_linked_site() {
        let mut cfg = Config::default();
        let router = linked_portal_router();
        set_header(
            &mut cfg,
            &router,
            "Portal",
            "Access-Control-Allow-Origin",
            "*",
        )
        .unwrap();
        let headers = cfg.response_headers.linked.get("portal").unwrap();
        assert_eq!(headers.len(), 1);
        assert_eq!(headers[0].name(), "Access-Control-Allow-Origin");
        assert_eq!(headers[0].value(), "*");

        remove_header(&mut cfg, &router, "portal", "access-control-allow-origin").unwrap();
        assert!(
            cfg.response_headers.linked.is_empty(),
            "removing the last header must prune the site's entry"
        );
    }

    #[test]
    fn response_header_set_and_remove_on_a_parked_site() {
        let mut cfg = Config::default();
        let mut router = empty_router();
        router
            .insert(Site::parked("blog", "/srv/blog", v(8, 3)).unwrap())
            .unwrap();
        set_header(&mut cfg, &router, "blog", "X-Frame-Options", "DENY").unwrap();
        assert_eq!(
            cfg.response_headers.parked.get("/srv/blog").unwrap().len(),
            1
        );

        remove_header(&mut cfg, &router, "blog", "X-FRAME-OPTIONS").unwrap();
        assert!(cfg.response_headers.parked.is_empty());
    }

    #[test]
    fn response_header_reset_replaces_in_place_ignoring_case() {
        let mut cfg = Config::default();
        let router = linked_portal_router();
        set_header(
            &mut cfg,
            &router,
            "portal",
            "Access-Control-Allow-Origin",
            "*",
        )
        .unwrap();
        set_header(&mut cfg, &router, "portal", "X-Frame-Options", "DENY").unwrap();
        let applied = set_header(
            &mut cfg,
            &router,
            "portal",
            "access-control-allow-origin",
            "https://app.test",
        )
        .unwrap();
        assert!(
            applied.summary.starts_with("replaced"),
            "{}",
            applied.summary
        );
        let headers = cfg.response_headers.linked.get("portal").unwrap();
        assert_eq!(headers.len(), 2);
        assert_eq!(headers[0].name(), "access-control-allow-origin");
        assert_eq!(headers[0].value(), "https://app.test");
        assert_eq!(headers[1].name(), "X-Frame-Options");
    }

    #[test]
    fn response_header_rejects_unknown_site_absent_header_and_bad_input() {
        let mut cfg = Config::default();
        let router = linked_portal_router();
        assert!(matches!(
            set_header(&mut cfg, &router, "ghost", "X-A", "1"),
            Err(MutateError::NotFound(_))
        ));
        assert!(matches!(
            remove_header(&mut cfg, &router, "portal", "X-A"),
            Err(MutateError::NotFound(_))
        ));
        set_header(&mut cfg, &router, "portal", "X-B", "1").unwrap();
        assert!(matches!(
            remove_header(&mut cfg, &router, "portal", "X-A"),
            Err(MutateError::NotFound(_))
        ));
        for (name, value) in [
            ("X Bad", "1"),
            ("Transfer-Encoding", "chunked"),
            ("Proxy-Foo", "1"),
            ("Host", "evil.test"),
            ("X-A", "a\r\nSet-Cookie: x=1"),
        ] {
            assert!(
                matches!(
                    set_header(&mut cfg, &router, "portal", name, value),
                    Err(MutateError::Invalid(_))
                ),
                "{name}: {value:?} must be rejected"
            );
        }
    }

    #[test]
    fn response_header_set_replace_and_remove_on_a_proxy() {
        let mut cfg = cfg_with_proxy("reverb");
        let router = empty_router();
        set_header(&mut cfg, &router, "Reverb", "X-Powered-By", "yerd").unwrap();
        set_header(&mut cfg, &router, "reverb", "X-Frame-Options", "DENY").unwrap();
        let applied = set_header(&mut cfg, &router, "reverb", "x-powered-by", "dev").unwrap();
        assert!(
            applied.summary.starts_with("replaced"),
            "{}",
            applied.summary
        );
        let headers = cfg.response_headers.proxy.get("reverb").unwrap();
        assert_eq!(headers.len(), 2);
        assert_eq!(headers[0].name(), "x-powered-by");
        assert_eq!(headers[0].value(), "dev");
        assert!(cfg.response_headers.linked.is_empty());
        assert!(cfg.response_headers.parked.is_empty());

        remove_header(&mut cfg, &router, "reverb", "X-POWERED-BY").unwrap();
        remove_header(&mut cfg, &router, "reverb", "x-frame-options").unwrap();
        assert!(
            cfg.response_headers.proxy.is_empty(),
            "removing the last header must prune the proxy's entry"
        );
        assert!(matches!(
            remove_header(&mut cfg, &router, "reverb", "X-A"),
            Err(MutateError::NotFound(_))
        ));
    }

    #[test]
    fn response_header_on_a_dotted_proxy_name() {
        let mut cfg = cfg_with_proxy("api.account");
        set_header(
            &mut cfg,
            &empty_router(),
            "API.Account",
            "Access-Control-Allow-Origin",
            "*",
        )
        .unwrap();
        assert_eq!(
            cfg.response_headers.proxy.get("api.account").unwrap().len(),
            1
        );
    }

    #[test]
    fn response_header_unknown_name_says_site_or_proxy() {
        let mut cfg = Config::default();
        match set_header(&mut cfg, &empty_router(), "ghost", "X-A", "1") {
            Err(MutateError::NotFound(msg)) => {
                assert_eq!(msg, "no site or proxy named ghost");
            }
            other => panic!("expected NotFound, got {other:?}"),
        }
    }

    #[test]
    fn response_header_prefers_a_parked_site_over_a_same_named_proxy() {
        let mut cfg = cfg_with_proxy("blog");
        let mut router = empty_router();
        router
            .insert(Site::parked("blog", "/srv/blog", v(8, 3)).unwrap())
            .unwrap();
        set_header(&mut cfg, &router, "blog", "X-A", "1").unwrap();
        assert!(cfg.response_headers.proxy.is_empty());
        assert_eq!(
            cfg.response_headers.parked.get("/srv/blog").unwrap().len(),
            1
        );
    }

    #[test]
    fn link_and_unlink_migrate_response_headers() {
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".to_string());
        let header = ResponseHeader::new("X-A", "1").unwrap();
        cfg.response_headers
            .parked
            .insert("/srv/app".to_string(), vec![header]);

        apply(
            &mut cfg,
            &empty_router(),
            &Request::Link {
                name: "app".into(),
                path: PathBuf::from("/ignored"),
            },
            Some(PathBuf::from("/srv/app")),
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.response_headers.parked.is_empty());
        assert_eq!(cfg.response_headers.linked.get("app").unwrap().len(), 1);

        let mut router = empty_router();
        router
            .insert(Site::linked("app", "/srv/app", v(8, 3)).unwrap())
            .unwrap();
        apply(
            &mut cfg,
            &router,
            &Request::Unlink { name: "app".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.response_headers.linked.is_empty());
        assert_eq!(
            cfg.response_headers.parked.get("/srv/app").unwrap().len(),
            1
        );
    }

    #[test]
    fn unlink_drops_or_moves_the_added_time() {
        type Case = (&'static str, Option<u64>, Option<u64>, Option<u64>);
        let cases: &[Case] = &[
            ("/other", Some(100), None, None),
            ("/srv", Some(100), None, Some(100)),
            ("/srv", None, None, Some(0)),
            ("/srv", Some(100), Some(5), Some(5)),
        ];
        for (parent, linked_at, parked_at, want_parked) in cases {
            let mut cfg = Config::default();
            cfg.parked.paths.insert("/srv".to_string());
            let root = format!("{parent}/app");
            cfg.linked
                .push(Site::linked("app", root.as_str(), v(8, 3)).unwrap());
            if let Some(t) = linked_at {
                cfg.added.linked.insert("app".to_string(), *t);
            }
            if let Some(t) = parked_at {
                cfg.added.parked.insert(root.clone(), *t);
            }
            apply(
                &mut cfg,
                &empty_router(),
                &Request::Unlink { name: "app".into() },
                None,
                v(8, 3),
            )
            .unwrap();
            assert!(cfg.added.linked.is_empty(), "{parent} {linked_at:?}");
            assert_eq!(
                cfg.added.parked.get(&root).copied(),
                *want_parked,
                "{parent} {linked_at:?}"
            );
            assert_eq!(cfg.added.parked.len(), usize::from(want_parked.is_some()));
        }
    }

    #[test]
    fn link_carries_over_a_parked_folder_s_added_time() {
        let cases: &[(Option<u64>, Option<u64>)] =
            &[(Some(5), Some(5)), (Some(0), Some(0)), (None, None)];
        for (parked_at, want_linked) in cases {
            let key = "/srv/app".to_string();
            let mut cfg = Config::default();
            cfg.parked.paths.insert("/srv".to_string());
            if let Some(t) = parked_at {
                cfg.added.parked.insert(key.clone(), *t);
            }
            apply_link(&mut cfg, "app", Some(PathBuf::from(&key)), v(8, 3)).unwrap();
            assert_eq!(
                cfg.added.linked.get("app").copied(),
                *want_linked,
                "{parked_at:?}"
            );
            assert_eq!(
                cfg.added.parked.get(&key).copied(),
                *parked_at,
                "{parked_at:?}"
            );
        }
    }

    #[test]
    fn unpark_keeps_entries_still_discoverable_under_a_nested_root() {
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".to_string());
        cfg.parked.paths.insert("/srv/client".to_string());
        for docroot in ["/srv/app", "/srv/client/site"] {
            cfg.domains
                .parked
                .insert(docroot.to_string(), DomainDelta::default());
            cfg.proxy_rules.parked.insert(
                docroot.to_string(),
                vec![yerd_core::ProxyRule::new(
                    "/ws",
                    yerd_core::UpstreamTarget::from_url_str("http://127.0.0.1:3000").unwrap(),
                )
                .unwrap()],
            );
            cfg.route_rules.parked.insert(
                docroot.to_string(),
                vec![yerd_core::RouteRule::new("/api", "api/index.php").unwrap()],
            );
            cfg.response_headers.parked.insert(
                docroot.to_string(),
                vec![ResponseHeader::new("X-A", "1").unwrap()],
            );
        }
        apply(
            &mut cfg,
            &empty_router(),
            &Request::Unpark {
                path: "/srv".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        let kept = vec!["/srv/client/site"];
        assert_eq!(cfg.domains.parked.keys().collect::<Vec<_>>(), kept);
        assert_eq!(cfg.proxy_rules.parked.keys().collect::<Vec<_>>(), kept);
        assert_eq!(cfg.route_rules.parked.keys().collect::<Vec<_>>(), kept);
        assert_eq!(cfg.response_headers.parked.keys().collect::<Vec<_>>(), kept);
    }

    #[test]
    fn unpark_drops_response_headers_under_root() {
        let mut cfg = Config::default();
        let header = ResponseHeader::new("X-A", "1").unwrap();
        cfg.parked.paths.insert("/srv".to_string());
        cfg.response_headers
            .parked
            .insert("/srv/app".to_string(), vec![header]);
        apply(
            &mut cfg,
            &empty_router(),
            &Request::Unpark {
                path: "/srv".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.response_headers.parked.is_empty());
    }

    #[test]
    fn secure_toggles_whole_host_proxy() {
        let mut cfg = Config::default();
        let r = empty_router();
        apply(
            &mut cfg,
            &r,
            &Request::AddProxy {
                name: "reverb".into(),
                url: "http://localhost:3000".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        apply(
            &mut cfg,
            &r,
            &Request::SetSecure {
                name: "reverb".into(),
                secure: true,
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.proxies[0].secure());
    }

    #[test]
    fn park_adds_path_and_is_idempotent() {
        let mut cfg = Config::default();
        let r = empty_router();
        let req = Request::Park {
            path: PathBuf::from("/ignored"),
        };
        let a = apply(
            &mut cfg,
            &r,
            &req,
            Some(PathBuf::from("/srv/sites")),
            v(8, 3),
        )
        .unwrap();
        assert!(a.summary.starts_with("parked"));
        assert!(cfg.parked.paths.contains("/srv/sites"));
        let a2 = apply(
            &mut cfg,
            &r,
            &req,
            Some(PathBuf::from("/srv/sites")),
            v(8, 3),
        )
        .unwrap();
        assert!(a2.summary.starts_with("already parked"));
        assert_eq!(cfg.parked.paths.len(), 1);
    }

    #[test]
    fn unpark_removes_path_and_is_idempotent() {
        let mut cfg = Config::default();
        let r = empty_router();
        cfg.parked.paths.insert("/srv/sites".to_string());
        cfg.parked.paths.insert("/srv/other".to_string());

        let a = apply(
            &mut cfg,
            &r,
            &Request::Unpark {
                path: "/srv/sites".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(a.summary.starts_with("un-parked"));
        assert!(!cfg.parked.paths.contains("/srv/sites"));
        assert!(cfg.parked.paths.contains("/srv/other"));

        let a2 = apply(
            &mut cfg,
            &r,
            &Request::Unpark {
                path: "/srv/sites".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(a2.summary.contains("was not parked"));
        assert_eq!(cfg.parked.paths.len(), 1);
    }

    #[test]
    fn link_adds_then_rejects_duplicate() {
        let mut cfg = Config::default();
        let r = empty_router();
        let req = Request::Link {
            name: "foo".into(),
            path: PathBuf::from("/ignored"),
        };
        apply(&mut cfg, &r, &req, Some(PathBuf::from("/srv/foo")), v(8, 3)).unwrap();
        assert_eq!(cfg.linked.len(), 1);
        assert_eq!(cfg.linked[0].name(), "foo");
        assert_eq!(cfg.linked[0].document_root(), Path::new("/srv/foo"));
        match apply(&mut cfg, &r, &req, Some(PathBuf::from("/srv/foo")), v(8, 3)) {
            Err(MutateError::AlreadyExists(_)) => {}
            other => panic!("expected AlreadyExists, got {other:?}"),
        }
    }

    #[test]
    fn link_rejects_bad_name() {
        let mut cfg = Config::default();
        let r = empty_router();
        let req = Request::Link {
            name: "bad name".into(),
            path: PathBuf::from("/ignored"),
        };
        match apply(&mut cfg, &r, &req, Some(PathBuf::from("/srv/x")), v(8, 3)) {
            Err(MutateError::Invalid(_)) => {}
            other => panic!("expected Invalid, got {other:?}"),
        }
    }

    #[test]
    fn unlink_linked_removes_it() {
        let mut cfg = Config::default();
        let r = empty_router();
        cfg.linked
            .push(Site::linked("foo", "/srv/foo", v(8, 3)).unwrap());
        let a = apply(
            &mut cfg,
            &r,
            &Request::Unlink { name: "foo".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(a.summary.contains("unlinked"));
        assert!(cfg.linked.is_empty());
    }

    #[test]
    fn unlink_parked_is_not_found_with_hint() {
        let mut cfg = Config::default();
        let r = router_with_parked("blog", "/srv/blog");
        match apply(
            &mut cfg,
            &r,
            &Request::Unlink {
                name: "blog".into(),
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::NotFound(msg)) => assert!(msg.contains("parked")),
            other => panic!("expected NotFound, got {other:?}"),
        }
    }

    #[test]
    fn unlink_unknown_is_not_found() {
        let mut cfg = Config::default();
        let r = empty_router();
        match apply(
            &mut cfg,
            &r,
            &Request::Unlink {
                name: "nope".into(),
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::NotFound(_)) => {}
            other => panic!("expected NotFound, got {other:?}"),
        }
    }

    #[test]
    fn setphp_updates_linked_in_place() {
        let mut cfg = Config::default();
        let r = empty_router();
        cfg.linked
            .push(Site::linked("foo", "/srv/foo", v(8, 3)).unwrap());
        apply(
            &mut cfg,
            &r,
            &Request::SetPhp {
                name: "foo".into(),
                version: v(8, 4),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.linked.len(), 1);
        assert_eq!(cfg.linked[0].php(), v(8, 4));
    }

    #[test]
    fn link_is_unpinned_and_setphp_pins_it() {
        let mut cfg = Config::default();
        let r = empty_router();
        apply(
            &mut cfg,
            &r,
            &Request::Link {
                name: "app".into(),
                path: PathBuf::from("/ignored"),
            },
            Some(PathBuf::from("/srv/app")),
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.linked[0].php(), v(8, 3));
        assert!(!cfg.linked[0].php_pinned());
        apply(
            &mut cfg,
            &r,
            &Request::SetPhp {
                name: "app".into(),
                version: v(8, 3),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.linked[0].php_pinned());
    }

    #[test]
    fn clear_php_unpins_or_drops_the_override() {
        let other = yerd_config::SiteOverride {
            secure: Some(true),
            ..yerd_config::SiteOverride::default()
        };
        let php_only = yerd_config::SiteOverride {
            php: Some(v(8, 4)),
            ..yerd_config::SiteOverride::default()
        };
        let php_and_other = yerd_config::SiteOverride {
            php: Some(v(8, 4)),
            ..other.clone()
        };
        let cases: &[(
            Option<yerd_config::SiteOverride>,
            Option<yerd_config::SiteOverride>,
        )] = &[
            (Some(php_only), None),
            (Some(php_and_other), Some(other.clone())),
            (Some(other.clone()), Some(other)),
            (None, None),
        ];
        for (before, after) in cases {
            let mut cfg = Config::default();
            if let Some(ov) = before {
                cfg.overrides.insert("/srv/blog".into(), ov.clone());
            }
            let r = router_with_parked("blog", "/srv/blog");
            apply(
                &mut cfg,
                &r,
                &Request::ClearPhp {
                    name: "Blog".into(),
                },
                None,
                v(8, 3),
            )
            .unwrap();
            assert_eq!(cfg.overrides.get("/srv/blog"), after.as_ref(), "{before:?}");
        }

        let mut cfg = Config::default();
        cfg.linked
            .push(Site::linked("foo", "/srv/foo", v(8, 4)).unwrap());
        apply(
            &mut cfg,
            &empty_router(),
            &Request::ClearPhp { name: "foo".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(!cfg.linked[0].php_pinned());

        let missing = apply(
            &mut cfg,
            &empty_router(),
            &Request::ClearPhp {
                name: "nope".into(),
            },
            None,
            v(8, 3),
        );
        assert!(
            matches!(missing, Err(MutateError::NotFound(_))),
            "{missing:?}"
        );
    }

    #[test]
    fn setphp_records_override_keeping_parked() {
        let mut cfg = Config::default();
        let r = router_with_parked("blog", "/srv/blog");
        let a = apply(
            &mut cfg,
            &r,
            &Request::SetPhp {
                name: "blog".into(),
                version: v(8, 4),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(!a.summary.contains("linked"));
        assert!(cfg.linked.is_empty());
        let ov = cfg.overrides.get("/srv/blog").expect("override stored");
        assert_eq!(ov.php, Some(v(8, 4)));
        assert_eq!(ov.secure, None);
    }

    #[test]
    fn upsert_merges_php_and_secure() {
        let mut cfg = Config::default();
        let r = router_with_parked("blog", "/srv/blog");
        apply(
            &mut cfg,
            &r,
            &Request::SetPhp {
                name: "blog".into(),
                version: v(8, 4),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        apply(
            &mut cfg,
            &r,
            &Request::SetSecure {
                name: "blog".into(),
                secure: true,
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.overrides.len(), 1);
        let ov = cfg.overrides.get("/srv/blog").unwrap();
        assert_eq!(ov.php, Some(v(8, 4)));
        assert_eq!(ov.secure, Some(true));
    }

    #[test]
    fn setphp_unknown_is_not_found() {
        let mut cfg = Config::default();
        let r = empty_router();
        match apply(
            &mut cfg,
            &r,
            &Request::SetPhp {
                name: "ghost".into(),
                version: v(8, 4),
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::NotFound(_)) => {}
            other => panic!("expected NotFound, got {other:?}"),
        }
    }

    #[test]
    fn setsecure_updates_linked_in_place() {
        let mut cfg = Config::default();
        let r = empty_router();
        cfg.linked
            .push(Site::linked("foo", "/srv/foo", v(8, 3)).unwrap());
        apply(
            &mut cfg,
            &r,
            &Request::SetSecure {
                name: "foo".into(),
                secure: true,
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.linked.len(), 1);
        assert!(cfg.linked[0].secure());

        apply(
            &mut cfg,
            &r,
            &Request::SetSecure {
                name: "foo".into(),
                secure: false,
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.linked.len(), 1);
        assert!(!cfg.linked[0].secure());
    }

    #[test]
    fn setsecure_records_override_keeping_parked() {
        let mut cfg = Config::default();
        let r = router_with_parked("blog", "/srv/blog");
        let a = apply(
            &mut cfg,
            &r,
            &Request::SetSecure {
                name: "blog".into(),
                secure: true,
            },
            None,
            v(8, 4),
        )
        .unwrap();
        assert!(!a.summary.contains("linked"));
        assert!(cfg.linked.is_empty());
        let ov = cfg.overrides.get("/srv/blog").expect("override stored");
        assert_eq!(ov.secure, Some(true));
        assert_eq!(ov.php, None);
    }

    #[test]
    fn setsecure_false_is_stored_verbatim() {
        let mut cfg = Config::default();
        let r = router_with_parked("blog", "/srv/blog");
        apply(
            &mut cfg,
            &r,
            &Request::SetSecure {
                name: "blog".into(),
                secure: false,
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.overrides.get("/srv/blog").unwrap().secure, Some(false));
    }

    #[test]
    fn setsecure_unknown_is_not_found() {
        let mut cfg = Config::default();
        let r = empty_router();
        match apply(
            &mut cfg,
            &r,
            &Request::SetSecure {
                name: "ghost".into(),
                secure: true,
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::NotFound(_)) => {}
            other => panic!("expected NotFound, got {other:?}"),
        }
    }

    #[test]
    fn set_wordpress_auto_login_updates_linked_in_place() {
        let mut cfg = Config::default();
        let r = empty_router();
        cfg.linked
            .push(Site::linked("blog", "/srv/blog", v(8, 3)).unwrap());
        apply(
            &mut cfg,
            &r,
            &Request::SetWordpressAutoLogin {
                name: "blog".into(),
                enabled: true,
                user: Some("editor".into()),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.linked.len(), 1);
        assert!(cfg.linked[0].wp_auto_login());
        assert_eq!(cfg.linked[0].wp_auto_login_user(), Some("editor"));

        apply(
            &mut cfg,
            &r,
            &Request::SetWordpressAutoLogin {
                name: "blog".into(),
                enabled: false,
                user: None,
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(!cfg.linked[0].wp_auto_login());
        assert_eq!(cfg.linked[0].wp_auto_login_user(), None);
    }

    #[test]
    fn set_wordpress_auto_login_records_override_keeping_parked() {
        let mut cfg = Config::default();
        let r = router_with_parked("blog", "/srv/blog");
        let a = apply(
            &mut cfg,
            &r,
            &Request::SetWordpressAutoLogin {
                name: "blog".into(),
                enabled: true,
                user: Some("editor".into()),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(!a.summary.contains("linked"));
        assert!(cfg.linked.is_empty());
        let ov = cfg.overrides.get("/srv/blog").expect("override stored");
        assert_eq!(ov.wp_auto_login, Some(true));
        assert_eq!(ov.wp_auto_login_user.as_deref(), Some("editor"));
    }

    #[test]
    fn set_wordpress_auto_login_unknown_is_not_found() {
        let mut cfg = Config::default();
        let r = empty_router();
        match apply(
            &mut cfg,
            &r,
            &Request::SetWordpressAutoLogin {
                name: "ghost".into(),
                enabled: true,
                user: None,
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::NotFound(_)) => {}
            other => panic!("expected NotFound, got {other:?}"),
        }
    }

    #[test]
    fn set_front_controller_updates_linked_in_place() {
        let mut cfg = Config::default();
        let r = empty_router();
        cfg.linked
            .push(Site::linked("app", "/srv/app", v(8, 3)).unwrap());
        apply(
            &mut cfg,
            &r,
            &Request::SetFrontController {
                name: "app".into(),
                enabled: true,
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.linked[0].front_controller(), Some(true));

        apply(
            &mut cfg,
            &r,
            &Request::SetFrontController {
                name: "app".into(),
                enabled: false,
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(cfg.linked[0].front_controller(), Some(false));
    }

    #[test]
    fn set_front_controller_records_override_keeping_parked() {
        let mut cfg = Config::default();
        let r = router_with_parked("app", "/srv/app");
        let a = apply(
            &mut cfg,
            &r,
            &Request::SetFrontController {
                name: "app".into(),
                enabled: false,
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(!a.summary.contains("linked"));
        assert!(cfg.linked.is_empty());
        assert_eq!(
            cfg.overrides
                .get("/srv/app")
                .and_then(|o| o.front_controller),
            Some(false)
        );
    }

    #[test]
    fn set_front_controller_unknown_is_not_found() {
        let mut cfg = Config::default();
        let r = empty_router();
        match apply(
            &mut cfg,
            &r,
            &Request::SetFrontController {
                name: "ghost".into(),
                enabled: true,
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::NotFound(_)) => {}
            other => panic!("expected NotFound, got {other:?}"),
        }
    }

    #[test]
    fn mixed_case_name_resolves_lowercased_site() {
        let mut cfg = Config::default();
        let r = router_with_parked("blog", "/srv/blog");
        apply(
            &mut cfg,
            &r,
            &Request::SetPhp {
                name: "Blog".into(),
                version: v(8, 4),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.linked.is_empty());
        assert_eq!(cfg.overrides.get("/srv/blog").unwrap().php, Some(v(8, 4)));

        cfg.linked
            .push(Site::linked("foo", "/srv/foo", v(8, 3)).unwrap());
        apply(
            &mut cfg,
            &r,
            &Request::Unlink { name: "FOO".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.linked.iter().all(|s| s.name() != "foo"));
    }

    // ------------------ groups ------------------

    fn create_group(cfg: &mut Config, name: &str) -> Result<Applied, MutateError> {
        let r = empty_router();
        apply(
            cfg,
            &r,
            &Request::CreateGroup { name: name.into() },
            None,
            v(8, 3),
        )
    }

    #[test]
    fn create_group_appends_in_order() {
        let mut cfg = Config::default();
        create_group(&mut cfg, "Blog").unwrap();
        create_group(&mut cfg, "Shop").unwrap();
        assert_eq!(
            cfg.groups.order,
            vec!["Blog".to_string(), "Shop".to_string()]
        );
    }

    #[test]
    fn create_group_rejects_empty_reserved_and_duplicate() {
        let mut cfg = Config::default();
        assert!(matches!(
            create_group(&mut cfg, "   "),
            Err(MutateError::Invalid(_))
        ));
        assert!(matches!(
            create_group(&mut cfg, "unallocated"),
            Err(MutateError::Invalid(_))
        ));
        create_group(&mut cfg, "Blog").unwrap();
        assert!(matches!(
            create_group(&mut cfg, "blog"),
            Err(MutateError::AlreadyExists(_))
        ));
        assert_eq!(cfg.groups.order, vec!["Blog".to_string()]);
    }

    #[test]
    fn create_group_trims_name() {
        let mut cfg = Config::default();
        create_group(&mut cfg, "  Blog  ").unwrap();
        assert_eq!(cfg.groups.order, vec!["Blog".to_string()]);
    }

    #[test]
    fn delete_group_moves_members_to_unallocated_and_is_idempotent() {
        let mut cfg = Config::default();
        create_group(&mut cfg, "Blog").unwrap();
        cfg.groups.members.insert("api".into(), "Blog".into());
        cfg.groups.members.insert("shop".into(), "Blog".into());
        let r = empty_router();
        let a = apply(
            &mut cfg,
            &r,
            &Request::DeleteGroup {
                name: "Blog".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(a.summary.contains("deleted"));
        assert!(cfg.groups.order.is_empty());
        assert!(cfg.groups.members.is_empty());
        let a2 = apply(
            &mut cfg,
            &r,
            &Request::DeleteGroup {
                name: "Blog".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(a2.summary.contains("was not a group"));
    }

    #[test]
    fn set_group_order_requires_permutation() {
        let mut cfg = Config::default();
        create_group(&mut cfg, "Blog").unwrap();
        create_group(&mut cfg, "Shop").unwrap();
        let r = empty_router();
        apply(
            &mut cfg,
            &r,
            &Request::SetGroupOrder {
                order: vec!["Shop".into(), "Blog".into()],
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(
            cfg.groups.order,
            vec!["Shop".to_string(), "Blog".to_string()]
        );

        for bad in [
            vec!["Shop".to_string()],
            vec!["Blog".to_string(), "Nope".to_string()],
            vec!["Blog".to_string(), "Shop".to_string(), "Extra".to_string()],
        ] {
            assert!(
                matches!(
                    apply(
                        &mut cfg,
                        &r,
                        &Request::SetGroupOrder { order: bad.clone() },
                        None,
                        v(8, 3),
                    ),
                    Err(MutateError::Invalid(_))
                ),
                "expected Invalid for {bad:?}"
            );
        }
    }

    fn set_external_app(
        cfg: &mut Config,
        kind: AppKind,
        site: Option<&str>,
        choice: Option<AppChoice>,
    ) -> Result<Applied, MutateError> {
        apply(
            cfg,
            &empty_router(),
            &Request::SetExternalApp {
                kind,
                site: site.map(str::to_owned),
                choice,
            },
            None,
            v(8, 3),
        )
    }

    #[test]
    fn set_external_app_sets_and_clears_each_slot() {
        let mut cfg = Config::default();
        let zed = AppChoice::Known { id: "zed".into() };
        let nova = AppChoice::Custom {
            target: "/Applications/Nova.app".into(),
            name: "Nova".into(),
        };

        set_external_app(&mut cfg, AppKind::Editor, None, Some(zed.clone())).unwrap();
        set_external_app(&mut cfg, AppKind::Terminal, None, Some(AppChoice::System)).unwrap();
        set_external_app(
            &mut cfg,
            AppKind::Editor,
            Some(" Blog "),
            Some(nova.clone()),
        )
        .unwrap();
        assert_eq!(cfg.external_apps.editor, Some(zed));
        assert_eq!(cfg.external_apps.terminal, Some(AppChoice::System));
        assert_eq!(cfg.external_apps.site_editors.get("blog"), Some(&nova));

        set_external_app(&mut cfg, AppKind::Editor, None, None).unwrap();
        set_external_app(&mut cfg, AppKind::Terminal, None, None).unwrap();
        set_external_app(&mut cfg, AppKind::Editor, Some("BLOG"), None).unwrap();
        assert!(cfg.external_apps.is_empty());

        set_external_app(&mut cfg, AppKind::Editor, Some("gone"), None).unwrap();
        assert!(cfg.external_apps.is_empty());
    }

    #[test]
    fn set_external_app_rejects_bad_requests() {
        let cases: [(&str, AppKind, Option<&str>, Option<AppChoice>); 4] = [
            (
                "terminal with a site",
                AppKind::Terminal,
                Some("blog"),
                Some(AppChoice::System),
            ),
            (
                "invalid custom target",
                AppKind::Editor,
                None,
                Some(AppChoice::Custom {
                    target: "Nova.app".into(),
                    name: "Nova".into(),
                }),
            ),
            (
                "empty known id",
                AppKind::Terminal,
                None,
                Some(AppChoice::Known { id: String::new() }),
            ),
            ("empty site name", AppKind::Editor, Some("  "), None),
        ];
        for (name, kind, site, choice) in cases {
            let mut cfg = Config::default();
            let result = set_external_app(&mut cfg, kind, site, choice);
            assert!(matches!(result, Err(MutateError::Invalid(_))), "{name}");
            assert!(cfg.external_apps.is_empty(), "{name}");
        }
    }

    #[test]
    fn set_site_favourite_table() {
        struct Case {
            name: &'static str,
            start: &'static [&'static str],
            site: &'static str,
            favourite: bool,
            want: Option<&'static [&'static str]>,
        }
        let cases = [
            Case {
                name: "set inserts",
                start: &[],
                site: "blog",
                favourite: true,
                want: Some(&["blog"]),
            },
            Case {
                name: "set twice is a no-op",
                start: &["blog"],
                site: "blog",
                favourite: true,
                want: Some(&["blog"]),
            },
            Case {
                name: "clear removes",
                start: &["blog", "shop"],
                site: "blog",
                favourite: false,
                want: Some(&["shop"]),
            },
            Case {
                name: "clear when absent is a no-op",
                start: &["shop"],
                site: "blog",
                favourite: false,
                want: Some(&["shop"]),
            },
            Case {
                name: "mixed case is stored lowercased",
                start: &[],
                site: "BlOg",
                favourite: true,
                want: Some(&["blog"]),
            },
            Case {
                name: "mixed case clear matches lowercased entry",
                start: &["blog"],
                site: "BLOG",
                favourite: false,
                want: Some(&[]),
            },
            Case {
                name: "surrounding whitespace is trimmed",
                start: &[],
                site: "  blog \t",
                favourite: true,
                want: Some(&["blog"]),
            },
            Case {
                name: "empty name is rejected",
                start: &["blog"],
                site: "",
                favourite: true,
                want: None,
            },
            Case {
                name: "whitespace-only name is rejected",
                start: &["blog"],
                site: "   ",
                favourite: false,
                want: None,
            },
        ];
        let r = empty_router();
        for c in cases {
            let mut cfg = Config::default();
            cfg.favourites.sites = c.start.iter().map(|s| (*s).to_owned()).collect();
            let result = apply(
                &mut cfg,
                &r,
                &Request::SetSiteFavourite {
                    site: c.site.into(),
                    favourite: c.favourite,
                },
                None,
                v(8, 3),
            );
            let got: Vec<&str> = cfg.favourites.sites.iter().map(String::as_str).collect();
            if let Some(want) = c.want {
                assert!(result.is_ok(), "{}", c.name);
                assert_eq!(got, want, "{}", c.name);
            } else {
                assert!(matches!(result, Err(MutateError::Invalid(_))), "{}", c.name);
                assert_eq!(got, c.start, "{}", c.name);
            }
        }
    }

    #[test]
    fn set_site_group_assigns_clears_and_lowercases() {
        let mut cfg = Config::default();
        create_group(&mut cfg, "Blog").unwrap();
        let r = empty_router();
        apply(
            &mut cfg,
            &r,
            &Request::SetSiteGroup {
                site: "API".into(),
                group: Some("Blog".into()),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(
            cfg.groups.members.get("api").map(String::as_str),
            Some("Blog")
        );

        apply(
            &mut cfg,
            &r,
            &Request::SetSiteGroup {
                site: "api".into(),
                group: None,
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.groups.members.is_empty());
    }

    #[test]
    fn group_matching_is_case_insensitive_and_canonicalises() {
        let mut cfg = Config::default();
        create_group(&mut cfg, "Blog").unwrap();
        let r = empty_router();
        // Assign with a different casing: the canonical order casing is stored, so
        // the member value always matches its order entry exactly.
        apply(
            &mut cfg,
            &r,
            &Request::SetSiteGroup {
                site: "api".into(),
                group: Some("BLOG".into()),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert_eq!(
            cfg.groups.members.get("api").map(String::as_str),
            Some("Blog")
        );

        // Delete with yet another casing removes the group and its members.
        apply(
            &mut cfg,
            &r,
            &Request::DeleteGroup {
                name: "blog".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.groups.order.is_empty());
        assert!(cfg.groups.members.is_empty());
    }

    #[test]
    fn set_site_group_unknown_group_is_not_found() {
        let mut cfg = Config::default();
        let r = empty_router();
        match apply(
            &mut cfg,
            &r,
            &Request::SetSiteGroup {
                site: "api".into(),
                group: Some("Ghost".into()),
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::NotFound(_)) => {}
            other => panic!("expected NotFound, got {other:?}"),
        }
    }

    fn rename_group(cfg: &mut Config, from: &str, to: &str) -> Result<Applied, MutateError> {
        let r = empty_router();
        apply(
            cfg,
            &r,
            &Request::RenameGroup {
                from: from.into(),
                to: to.into(),
            },
            None,
            v(8, 3),
        )
    }

    #[test]
    fn rename_group_keeps_position_and_moves_members() {
        let mut cfg = Config::default();
        create_group(&mut cfg, "Blog").unwrap();
        create_group(&mut cfg, "Shop").unwrap();
        cfg.groups.members.insert("api".into(), "Blog".into());
        cfg.groups.members.insert("cart".into(), "Shop".into());
        let a = rename_group(&mut cfg, "Blog", "Journal").unwrap();
        assert!(a.summary.contains("renamed group Blog to Journal"));
        assert_eq!(
            cfg.groups.order,
            vec!["Journal".to_string(), "Shop".to_string()]
        );
        assert_eq!(
            cfg.groups.members.get("api").map(String::as_str),
            Some("Journal")
        );
        assert_eq!(
            cfg.groups.members.get("cart").map(String::as_str),
            Some("Shop")
        );
    }

    #[test]
    fn rename_group_is_case_insensitive_and_canonicalises_members() {
        let mut cfg = Config::default();
        create_group(&mut cfg, "Blog").unwrap();
        cfg.groups.members.insert("api".into(), "Blog".into());
        // Match `from` in a different casing; the entered `to` casing becomes
        // canonical in both order and members.
        rename_group(&mut cfg, "blog", "jOURNAL").unwrap();
        assert_eq!(cfg.groups.order, vec!["jOURNAL".to_string()]);
        assert_eq!(
            cfg.groups.members.get("api").map(String::as_str),
            Some("jOURNAL")
        );
    }

    #[test]
    fn rename_group_allows_case_only_change() {
        let mut cfg = Config::default();
        create_group(&mut cfg, "blog").unwrap();
        cfg.groups.members.insert("api".into(), "blog".into());
        rename_group(&mut cfg, "blog", "Blog").unwrap();
        assert_eq!(cfg.groups.order, vec!["Blog".to_string()]);
        assert_eq!(
            cfg.groups.members.get("api").map(String::as_str),
            Some("Blog")
        );
    }

    #[test]
    fn rename_group_trims_new_name() {
        let mut cfg = Config::default();
        create_group(&mut cfg, "Blog").unwrap();
        rename_group(&mut cfg, "Blog", "  Journal  ").unwrap();
        assert_eq!(cfg.groups.order, vec!["Journal".to_string()]);
    }

    #[test]
    fn rename_group_rejects_collision_with_other_group() {
        let mut cfg = Config::default();
        create_group(&mut cfg, "Blog").unwrap();
        create_group(&mut cfg, "Shop").unwrap();
        assert!(matches!(
            rename_group(&mut cfg, "Blog", "shop"),
            Err(MutateError::AlreadyExists(_))
        ));
        assert_eq!(
            cfg.groups.order,
            vec!["Blog".to_string(), "Shop".to_string()]
        );
    }

    #[test]
    fn rename_group_rejects_empty_and_reserved() {
        let mut cfg = Config::default();
        create_group(&mut cfg, "Blog").unwrap();
        assert!(matches!(
            rename_group(&mut cfg, "Blog", "   "),
            Err(MutateError::Invalid(_))
        ));
        assert!(matches!(
            rename_group(&mut cfg, "Blog", "unallocated"),
            Err(MutateError::Invalid(_))
        ));
        assert_eq!(cfg.groups.order, vec!["Blog".to_string()]);
    }

    #[test]
    fn rename_group_unknown_from_is_not_found() {
        let mut cfg = Config::default();
        assert!(matches!(
            rename_group(&mut cfg, "Ghost", "Journal"),
            Err(MutateError::NotFound(_))
        ));
    }

    // ------------------ domains ------------------

    fn router_with_domains(sites: &[(&str, &str, &[&str])]) -> SiteRouter {
        let mut r = empty_router();
        for (name, root, subs) in sites {
            let effective: Vec<Domain> = subs
                .iter()
                .map(|s| Domain::parse_subpart(s).unwrap())
                .collect();
            let primary = effective
                .iter()
                .find(|d| !d.is_wildcard())
                .cloned()
                .unwrap_or_else(|| Domain::apex(name));
            r.insert_with_domains(
                Site::parked(name, root, v(8, 3)).unwrap(),
                effective,
                primary,
            )
            .unwrap();
        }
        r
    }

    fn add_domain(
        cfg: &mut Config,
        r: &SiteRouter,
        name: &str,
        domain: &str,
    ) -> Result<Applied, MutateError> {
        apply(
            cfg,
            r,
            &Request::AddDomain {
                name: name.into(),
                domain: domain.into(),
            },
            None,
            v(8, 3),
        )
    }

    #[test]
    fn add_domain_records_delta_for_linked() {
        let mut cfg = Config::default();
        cfg.linked
            .push(Site::linked("foo", "/srv/foo", v(8, 3)).unwrap());
        let r = router_with_domains(&[("foo", "/srv/foo", &["foo"])]);
        add_domain(&mut cfg, &r, "foo", "corp.test").unwrap();
        add_domain(&mut cfg, &r, "foo", "*.foo.test").unwrap();
        let delta = cfg.domains.linked.get("foo").unwrap();
        assert_eq!(delta.added.len(), 2);
        assert_eq!(delta.added[0].as_str(), "corp");
        assert_eq!(delta.added[1].as_str(), "*.foo");
    }

    #[test]
    fn add_domain_parked_keys_by_docroot() {
        let mut cfg = Config::default();
        let r = router_with_domains(&[("blog", "/srv/blog", &["blog"])]);
        add_domain(&mut cfg, &r, "blog", "corp.test").unwrap();
        assert!(cfg.domains.linked.is_empty());
        assert!(cfg.domains.parked.contains_key("/srv/blog"));
    }

    #[test]
    fn add_domain_rejects_claim_by_other_site() {
        let mut cfg = Config::default();
        let r =
            router_with_domains(&[("foo", "/srv/foo", &["foo"]), ("bar", "/srv/bar", &["bar"])]);
        match add_domain(&mut cfg, &r, "bar", "foo.test") {
            Err(MutateError::AlreadyExists(_)) => {}
            other => panic!("expected AlreadyExists, got {other:?}"),
        }
    }

    #[test]
    fn add_domain_rejects_not_under_tld() {
        let mut cfg = Config::default();
        let r = router_with_domains(&[("foo", "/srv/foo", &["foo"])]);
        match add_domain(&mut cfg, &r, "foo", "foo.example") {
            Err(MutateError::Invalid(_)) => {}
            other => panic!("expected Invalid, got {other:?}"),
        }
    }

    #[test]
    fn remove_added_domain_and_reject_last_exact() {
        let mut cfg = Config::default();
        let r = router_with_domains(&[("foo", "/srv/foo", &["foo"])]);
        add_domain(&mut cfg, &r, "foo", "corp.test").unwrap();
        // Remove the added exact: fine, apex remains.
        apply(
            &mut cfg,
            &r,
            &Request::RemoveDomain {
                name: "foo".into(),
                domain: "corp.test".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(!cfg.domains.parked.contains_key("/srv/foo"));
        // Removing the apex when it is the only exact is rejected.
        match apply(
            &mut cfg,
            &r,
            &Request::RemoveDomain {
                name: "foo".into(),
                domain: "foo.test".into(),
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::Invalid(_)) => {}
            other => panic!("expected Invalid keeping an exact, got {other:?}"),
        }
    }

    #[test]
    fn change_primary_and_suppress_apex() {
        let mut cfg = Config::default();
        let r = router_with_domains(&[("foo", "/srv/foo", &["foo"])]);
        apply(
            &mut cfg,
            &r,
            &Request::SetPrimaryDomain {
                name: "foo".into(),
                domain: "corp.test".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        apply(
            &mut cfg,
            &r,
            &Request::RemoveDomain {
                name: "foo".into(),
                domain: "foo.test".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        let delta = cfg.domains.parked.get("/srv/foo").unwrap();
        assert_eq!(delta.added, vec![Domain::parse_subpart("corp").unwrap()]);
        assert_eq!(delta.suppressed, vec![Domain::apex("foo")]);
        assert_eq!(delta.primary, Some(Domain::parse_subpart("corp").unwrap()));
    }

    #[test]
    fn set_primary_rejects_wildcard() {
        let mut cfg = Config::default();
        let r = router_with_domains(&[("foo", "/srv/foo", &["foo"])]);
        match apply(
            &mut cfg,
            &r,
            &Request::SetPrimaryDomain {
                name: "foo".into(),
                domain: "*.foo.test".into(),
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::Invalid(_)) => {}
            other => panic!("expected Invalid for wildcard primary, got {other:?}"),
        }
    }

    #[test]
    fn reset_domains_clears_delta() {
        let mut cfg = Config::default();
        let r = router_with_domains(&[("foo", "/srv/foo", &["foo"])]);
        add_domain(&mut cfg, &r, "foo", "corp.test").unwrap();
        apply(
            &mut cfg,
            &r,
            &Request::ResetDomains { name: "foo".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.domains.is_empty());
    }

    #[test]
    fn add_domain_unknown_site_is_not_found() {
        let mut cfg = Config::default();
        let r = empty_router();
        match add_domain(&mut cfg, &r, "ghost", "corp.test") {
            Err(MutateError::NotFound(_)) => {}
            other => panic!("expected NotFound, got {other:?}"),
        }
    }

    // ------------------ proxy domains ------------------

    /// A config holding one whole-host proxy, registered through the real
    /// `AddProxy` path so the stored name is the validated, lowercased one.
    fn cfg_with_proxy(name: &str) -> Config {
        let mut cfg = Config::default();
        apply(
            &mut cfg,
            &empty_router(),
            &Request::AddProxy {
                name: name.into(),
                url: "http://127.0.0.1:48087".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        cfg
    }

    #[test]
    fn add_domain_to_proxy_records_a_proxy_delta() {
        let mut cfg = cfg_with_proxy("account-dev");
        let r = empty_router();
        add_domain(&mut cfg, &r, "account-dev", "custom-domain.test").unwrap();
        let delta = cfg.domains.proxy.get("account-dev").unwrap();
        assert_eq!(
            delta.added,
            vec![Domain::parse_subpart("custom-domain").unwrap()]
        );
        assert!(cfg.domains.linked.is_empty());
        assert!(cfg.domains.parked.is_empty());
    }

    #[test]
    fn remove_primary_and_reset_domains_work_on_a_proxy() {
        let mut cfg = cfg_with_proxy("reverb");
        let r = empty_router();
        apply(
            &mut cfg,
            &r,
            &Request::SetPrimaryDomain {
                name: "reverb".into(),
                domain: "corp.test".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        let delta = cfg.domains.proxy.get("reverb").unwrap();
        assert_eq!(delta.added, vec![Domain::parse_subpart("corp").unwrap()]);
        assert_eq!(delta.primary, Some(Domain::parse_subpart("corp").unwrap()));

        apply(
            &mut cfg,
            &r,
            &Request::RemoveDomain {
                name: "reverb".into(),
                domain: "corp.test".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.domains.proxy.is_empty());

        add_domain(&mut cfg, &r, "reverb", "corp.test").unwrap();
        apply(
            &mut cfg,
            &r,
            &Request::ResetDomains {
                name: "reverb".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.domains.is_empty());
    }

    #[test]
    fn remove_last_exact_domain_of_a_proxy_is_refused() {
        let mut cfg = cfg_with_proxy("reverb");
        let r = empty_router();
        match apply(
            &mut cfg,
            &r,
            &Request::RemoveDomain {
                name: "reverb".into(),
                domain: "reverb.test".into(),
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::Invalid(msg)) => {
                assert_eq!(msg, "reverb must keep at least one exact domain");
            }
            other => panic!("expected Invalid keeping an exact, got {other:?}"),
        }
    }

    #[test]
    fn add_domain_to_proxy_rejects_a_domain_owned_by_a_site() {
        let mut cfg = cfg_with_proxy("reverb");
        let r = router_with_domains(&[("foo", "/srv/foo", &["foo"])]);
        match add_domain(&mut cfg, &r, "reverb", "foo.test") {
            Err(MutateError::AlreadyExists(msg)) => {
                assert_eq!(msg, "foo.test already routes to foo");
            }
            other => panic!("expected AlreadyExists, got {other:?}"),
        }
    }

    #[test]
    fn remove_proxy_prunes_its_domain_delta() {
        let mut cfg = cfg_with_proxy("reverb");
        let r = empty_router();
        add_domain(&mut cfg, &r, "reverb", "corp.test").unwrap();
        assert!(cfg.domains.proxy.contains_key("reverb"));
        apply(
            &mut cfg,
            &r,
            &Request::RemoveProxy {
                name: "Reverb".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.proxies.is_empty());
        assert!(cfg.domains.is_empty());
    }

    #[test]
    fn remove_proxy_drops_its_response_headers() {
        let mut cfg = cfg_with_proxy("reverb");
        let r = empty_router();
        set_header(&mut cfg, &r, "reverb", "X-A", "1").unwrap();
        apply(
            &mut cfg,
            &r,
            &Request::RemoveProxy {
                name: "reverb".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.response_headers.proxy.is_empty());
        apply(
            &mut cfg,
            &r,
            &Request::AddProxy {
                name: "reverb".into(),
                url: "http://127.0.0.1:48087".into(),
            },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(matches!(
            remove_header(&mut cfg, &r, "reverb", "X-A"),
            Err(MutateError::NotFound(_))
        ));
    }

    #[test]
    fn set_php_on_a_proxy_name_says_it_is_a_proxy() {
        let mut cfg = cfg_with_proxy("reverb");
        let r = empty_router();
        match apply(
            &mut cfg,
            &r,
            &Request::SetPhp {
                name: "Reverb".into(),
                version: v(8, 4),
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::NotFound(msg)) => assert_eq!(
                msg,
                "no site named reverb (reverb is a proxy - this command applies only to sites)"
            ),
            other => panic!("expected NotFound, got {other:?}"),
        }
        assert!(matches!(
            not_found_site(&Config::default(), "ghost"),
            MutateError::NotFound(ref m) if m == "no site named ghost"
        ));
    }

    #[test]
    fn add_proxy_rejects_an_apex_already_routed_to_a_site() {
        let mut cfg = Config::default();
        let r = router_with_domains(&[("foo", "/srv/foo", &["foo", "api.foo"])]);
        match apply(
            &mut cfg,
            &r,
            &Request::AddProxy {
                name: "api.foo".into(),
                url: "http://127.0.0.1:9011".into(),
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::AlreadyExists(msg)) => {
                assert_eq!(msg, "api.foo.test already routes to foo");
            }
            other => panic!("expected AlreadyExists, got {other:?}"),
        }
        assert!(cfg.proxies.is_empty());
    }

    #[test]
    fn add_proxy_invalid_name_renders_the_core_message_once() {
        let mut cfg = Config::default();
        let r = empty_router();
        match apply(
            &mut cfg,
            &r,
            &Request::AddProxy {
                name: "api..foo".into(),
                url: "http://127.0.0.1:9011".into(),
            },
            None,
            v(8, 3),
        ) {
            Err(MutateError::Invalid(msg)) => assert_eq!(
                msg,
                "proxy name \"api..foo\" is invalid: domain must not contain an empty label"
            ),
            other => panic!("expected Invalid, got {other:?}"),
        }
    }

    #[test]
    fn link_migrates_parked_domain_delta() {
        let mut cfg = Config::default();
        cfg.domains.parked.insert(
            "/srv/foo".into(),
            DomainDelta {
                added: vec![Domain::parse_subpart("corp").unwrap()],
                suppressed: vec![],
                primary: None,
            },
        );
        let r = empty_router();
        apply(
            &mut cfg,
            &r,
            &Request::Link {
                name: "foo".into(),
                path: PathBuf::from("/ignored"),
            },
            Some(PathBuf::from("/srv/foo")),
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.domains.parked.is_empty());
        assert!(cfg.domains.linked.contains_key("foo"));
    }

    #[test]
    fn unlink_reparks_migrates_domain_delta_to_parked() {
        let mut cfg = Config::default();
        cfg.parked.paths.insert("/srv".into());
        cfg.linked
            .push(Site::linked("foo", "/srv/foo", v(8, 3)).unwrap());
        cfg.domains.linked.insert(
            "foo".into(),
            DomainDelta {
                added: vec![Domain::parse_subpart("corp").unwrap()],
                suppressed: vec![],
                primary: Some(Domain::parse_subpart("corp").unwrap()),
            },
        );
        let r = empty_router();
        apply(
            &mut cfg,
            &r,
            &Request::Unlink { name: "foo".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.domains.linked.is_empty());
        let delta = cfg.domains.parked.get("/srv/foo").unwrap();
        assert_eq!(delta.added, vec![Domain::parse_subpart("corp").unwrap()]);
        assert_eq!(delta.primary, Some(Domain::parse_subpart("corp").unwrap()));
    }

    #[test]
    fn unlink_without_parked_parent_drops_domain_delta() {
        let mut cfg = Config::default();
        cfg.linked
            .push(Site::linked("foo", "/srv/foo", v(8, 3)).unwrap());
        cfg.domains.linked.insert(
            "foo".into(),
            DomainDelta {
                added: vec![Domain::parse_subpart("corp").unwrap()],
                suppressed: vec![],
                primary: None,
            },
        );
        let r = empty_router();
        apply(
            &mut cfg,
            &r,
            &Request::Unlink { name: "foo".into() },
            None,
            v(8, 3),
        )
        .unwrap();
        assert!(cfg.domains.is_empty());
    }

    #[test]
    fn error_code_mapping() {
        assert_eq!(
            error_code(&MutateError::NotFound("x".into())),
            ErrorCode::NotFound
        );
        assert_eq!(
            error_code(&MutateError::AlreadyExists("x".into())),
            ErrorCode::AlreadyExists
        );
        assert_eq!(
            error_code(&MutateError::Invalid("x".into())),
            ErrorCode::InvalidPath
        );
        assert_eq!(
            error_code(&MutateError::InvalidSetting("x".into())),
            ErrorCode::InvalidSetting
        );
    }
}
