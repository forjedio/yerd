//! TOML serialisation via crate-internal borrowed wire mirrors.
//!
//! Public schema types do not derive `Serialize` (see `schema.rs` rustdocs).
//! Serialisation routes through private mirror structs that hold borrowed
//! references into the public types, then [`toml::to_string_pretty`].

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use yerd_core::network::ProxyUrl;
use yerd_core::site_process::{
    ProcessKind, ProcessMode, Readiness, SiteProcess, SiteProcessDefaultField, SiteProcessDefaults,
    StopSignal,
};
use yerd_core::tunnel_provider::TunnelProvider;

use crate::{Config, ConfigError, CURRENT_VERSION};

#[derive(Serialize)]
struct WireSer<'a> {
    // MUST remain first - TOML emits scalars before sub-tables in a parent,
    // and within scalars `to_string_pretty` follows struct field order.
    // Pinned by tests/toml_byte_shape.rs::default_config_starts_with_version_line.
    version: u32,
    tld: &'a yerd_core::Tld,
    // Scalar - must stay above the sub-tables (TOML emits scalars before tables).
    dns_port: u16,
    // v6 scalar - also above the sub-tables. Always emitted (like `tld` /
    // `dns_port`) so the channel is visible/editable in the file.
    update_channel: &'a str,
    // v12 scalar - must stay in the scalar region above the sub-tables. Always
    // emitted so the toggle is visible/editable in the file.
    symlink_protection: bool,
    // v16 scalar - must stay in the scalar region above the sub-tables. Always
    // emitted so the toggle is visible/editable in the file.
    mcp_enabled: bool,
    // v18 scalars - must stay in the scalar region above the sub-tables. Always
    // emitted so the LAN toggle and its port are visible/editable in the file.
    lan_enabled: bool,
    lan_setup_port: u16,
    // v39 scalar - must stay in the scalar region above the sub-tables. Omitted
    // until the daemon seeds it, so an unseeded file stays byte-identical.
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<yerd_core::Language>,
    // v40 scalar - must stay in the scalar region above the sub-tables. Omitted
    // when unset, so a default file stays byte-identical.
    #[serde(skip_serializing_if = "Option::is_none")]
    db_snapshot_keep: Option<u32>,
    // v46 scalar and array - must stay in the scalar region above the
    // sub-tables. Omitted when default, so a default file stays byte-identical.
    #[serde(skip_serializing_if = "Option::is_none")]
    worktree_location: Option<&'static str>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    scanned_repos: &'a BTreeSet<String>,
    ports: PortsSer<'a>,
    php: PhpSectionSer<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    node: Option<NodeSectionSer<'a>>,
    parked: ParkedSectionSer<'a>,
    linked: Vec<LinkedSiteSer<'a>>,
    // Array-of-tables (`[[overrides]]`), a sub-table region like `linked` - any
    // order among the tables is fine for `to_string_pretty`. Skipped when empty
    // so a default config emits no `[[overrides]]` (load-bearing for the
    // byte-shape goldens, which assume no extra tables).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    overrides: Vec<OverrideSer<'a>>,
    // v3: per-service tables (`[services.redis]`). Skipped when empty so a
    // default config emits no `[services]` region (byte-shape goldens assume no
    // extra tables). `BTreeMap` → deterministic lexicographic table order.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    services: BTreeMap<&'a str, ServiceInstanceSer<'a>>,
    // v4: built-in mail-capture server (`[mail]`). A trailing sub-table region,
    // so keeping it after `services` leaves the byte order of every existing
    // table unchanged. `None` (skipped) when the section equals its default, so
    // a default config emits no `[mail]` table (byte-shape goldens assume no
    // extra tables).
    #[serde(skip_serializing_if = "Option::is_none")]
    mail: Option<MailSectionSer>,
    // v5: optional `[dumps]` table - another trailing sub-table region. `None`
    // (skipped) when the section equals its default, so a default config emits
    // no `[dumps]` region, keeping the byte-shape goldens intact.
    #[serde(skip_serializing_if = "Option::is_none")]
    dumps: Option<DumpsSectionSer<'a>>,
    // v8: optional `[tunnel]` table - a trailing sub-table region. `None`
    // (skipped) when both maps are empty, so a default config emits no `[tunnel]`
    // region, keeping the byte-shape goldens intact.
    #[serde(skip_serializing_if = "Option::is_none")]
    tunnel: Option<TunnelSectionSer<'a>>,
    // v9: optional `[groups]` table - a trailing sub-table region. `None`
    // (skipped) when the section is empty, so a default config emits no
    // `[groups]` region, keeping the byte-shape goldens intact.
    #[serde(skip_serializing_if = "Option::is_none")]
    groups: Option<GroupsSectionSer<'a>>,
    // v11: optional `[domains]` table - a trailing sub-table region. `None`
    // (skipped) when the section is empty, so a default config emits no
    // `[domains]` region, keeping the byte-shape goldens intact.
    #[serde(skip_serializing_if = "Option::is_none")]
    domains: Option<DomainsSectionSer<'a>>,
    // v14: optional `[[proxies]]` array - a trailing sub-table region. Skipped
    // when empty so a default config emits no `[[proxies]]`, keeping the
    // byte-shape goldens intact.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    proxies: Vec<ProxySer<'a>>,
    // v14: optional `[proxy_rules]` table - a trailing sub-table region. `None`
    // (skipped) when both maps are empty, so a default config emits no
    // `[proxy_rules]` region.
    #[serde(skip_serializing_if = "Option::is_none")]
    proxy_rules: Option<ProxyRulesSectionSer<'a>>,
    // v20: optional `[route_rules]` table, emitted after `[proxy_rules]` so an
    // existing config's byte shape is untouched. `None` (skipped) when both maps
    // are empty, so a default config emits no `[route_rules]` region.
    #[serde(skip_serializing_if = "Option::is_none")]
    route_rules: Option<RouteRulesSectionSer<'a>>,
    // v24: optional `[response_headers]` table, emitted after `[route_rules]`
    // so an existing config's byte shape is untouched; v33 added the proxy map.
    // `None` (skipped) when every map is empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    response_headers: Option<ResponseHeadersSectionSer<'a>>,
    // v28: optional `[network]` table, emitted last so an existing config's
    // byte shape is untouched. `None` (skipped) when the section is default.
    #[serde(skip_serializing_if = "Option::is_none")]
    network: Option<NetworkSectionSer<'a>>,
    // v30: optional `[favourites]` table, emitted after `[network]` so an
    // existing config's byte shape is untouched. `None` (skipped) when empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    favourites: Option<FavouritesSectionSer<'a>>,
    // v34: optional `[added]` table, emitted after `[favourites]` so an
    // existing config's byte shape is untouched. `None` (skipped) when empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    added: Option<AddedSectionSer<'a>>,
    // v35: optional `[insights]` table, emitted after `[added]` so an existing
    // config's byte shape is untouched. `None` (skipped) when empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    insights: Option<InsightsSectionSer<'a>>,
    // v36: optional `[site_processes]` and `[site_process_defaults]` tables,
    // emitted last so an existing config's byte shape is untouched. Each is
    // `None` (skipped) when empty or all-default.
    #[serde(skip_serializing_if = "Option::is_none")]
    site_processes: Option<SiteProcessesSectionSer<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    site_process_defaults: Option<SiteProcessDefaultsSer>,
    // v37: optional `[laravel_rust]` table, emitted last so an existing
    // config's byte shape is untouched. `None` (skipped) when empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    laravel_rust: Option<LaravelRustSectionSer<'a>>,
    // v38: optional `[laravel_go]` table, emitted after `[laravel_rust]`.
    // `None` (skipped) when empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    laravel_go: Option<LaravelRustSectionSer<'a>>,
    // v41: optional `[web_tools]` table, emitted after `[laravel_go]` so an existing config's
    // byte shape is untouched. `None` (skipped) when every tool is default.
    #[serde(skip_serializing_if = "Option::is_none")]
    web_tools: Option<WebToolsSectionSer<'a>>,
    // v42: optional `[lan_ports]` table, emitted after `[web_tools]`.
    // `None` (skipped) when empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    lan_ports: Option<LaravelRustSectionSer<'a>>,
    // v45: optional `[external_apps]` table, emitted after `[lan_ports]`.
    // `None` (skipped) when empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    external_apps: Option<ExternalAppsSectionSer<'a>>,
    // v46: optional `[worktrees]` table and `[[worktree_databases]]` array,
    // emitted last so an existing config's byte shape is untouched.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    worktrees: BTreeMap<&'a str, WorktreeEntrySer<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    worktree_databases: Vec<WorktreeDatabaseSer<'a>>,
}

#[derive(Serialize)]
struct WorktreeEntrySer<'a> {
    repo: &'a str,
    branch: &'a str,
    domain: &'a str,
    created: bool,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    added: &'a BTreeSet<yerd_core::worktree::WorktreeAddition>,
    state: yerd_core::worktree::WorktreeState,
    #[serde(skip_serializing_if = "Option::is_none")]
    state_before_missing: Option<yerd_core::worktree::WorktreeState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    service: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    database: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    db: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    build: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    migrate: Option<bool>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    database_done: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    seed_done: bool,
}

impl<'a> From<&'a crate::WorktreeEntry> for WorktreeEntrySer<'a> {
    fn from(e: &'a crate::WorktreeEntry) -> Self {
        Self {
            repo: &e.repo,
            branch: &e.branch,
            domain: e.domain.as_str(),
            created: e.created,
            added: &e.added,
            state: e.state,
            state_before_missing: e.state_before_missing,
            failure: e.failure.as_deref(),
            service: e.database.as_ref().map(|d| d.service.as_str()),
            database: e.database.as_ref().map(|d| d.name.as_str()),
            db: e.request.db.as_ref().map(ToString::to_string),
            build: e.request.build.as_ref().map(ToString::to_string),
            migrate: e.request.migrate,
            database_done: e.request.database_done,
            seed_done: e.request.seed_done,
        }
    }
}

#[derive(Serialize)]
struct WorktreeDatabaseSer<'a> {
    service: &'a str,
    name: &'a str,
    repo: &'a str,
    branch: &'a str,
    complete: bool,
}

impl<'a> From<&'a crate::WorktreeDatabase> for WorktreeDatabaseSer<'a> {
    fn from(d: &'a crate::WorktreeDatabase) -> Self {
        Self {
            service: &d.database.service,
            name: &d.database.name,
            repo: &d.repo,
            branch: &d.branch,
            complete: d.complete,
        }
    }
}

#[derive(Serialize)]
struct ExternalAppsSectionSer<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    editor: Option<AppChoiceSer<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    terminal: Option<AppChoiceSer<'a>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    site_editors: BTreeMap<&'a str, AppChoiceSer<'a>>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum AppChoiceSer<'a> {
    System,
    Known { id: &'a str },
    Custom { target: &'a str, name: &'a str },
}

impl<'a> From<&'a yerd_core::AppChoice> for AppChoiceSer<'a> {
    fn from(choice: &'a yerd_core::AppChoice) -> Self {
        match choice {
            yerd_core::AppChoice::System => Self::System,
            yerd_core::AppChoice::Known { id } => Self::Known { id },
            yerd_core::AppChoice::Custom { target, name } => Self::Custom { target, name },
        }
    }
}

fn external_apps_ser(c: &Config) -> Option<ExternalAppsSectionSer<'_>> {
    let prefs = &c.external_apps;
    (!prefs.is_empty()).then(|| ExternalAppsSectionSer {
        editor: prefs.editor.as_ref().map(Into::into),
        terminal: prefs.terminal.as_ref().map(Into::into),
        site_editors: prefs
            .site_editors
            .iter()
            .map(|(name, choice)| (name.as_str(), choice.into()))
            .collect(),
    })
}

#[derive(Serialize)]
struct WebToolsSectionSer<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    adminer: Option<WebToolSettingsSer<'a>>,
}

#[derive(Serialize)]
struct WebToolSettingsSer<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    domain: Option<&'a str>,
}

fn web_tool_settings_ser(s: &crate::WebToolSettings) -> Option<WebToolSettingsSer<'_>> {
    (!s.is_default()).then(|| WebToolSettingsSer {
        domain: s.domain.as_ref().map(yerd_core::Domain::as_str),
    })
}

#[derive(Serialize)]
struct LaravelRustSectionSer<'a> {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    linked: &'a BTreeMap<String, u16>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    parked: &'a BTreeMap<String, u16>,
}

#[derive(Serialize)]
struct InsightsSectionSer<'a> {
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    sites: &'a BTreeSet<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    thresholds: Option<InsightsThresholdsSer>,
}

#[derive(Serialize)]
struct InsightsThresholdsSer {
    n_plus_one_min: u32,
    duplicate_min: u32,
    slow_query_ms: u32,
    large_read_rows: u32,
    max_queries: u32,
}

#[derive(Serialize)]
struct SiteProcessesSectionSer<'a> {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    linked: BTreeMap<&'a str, SiteProcessesEntrySer<'a>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    parked: BTreeMap<&'a str, SiteProcessesEntrySer<'a>>,
}

#[derive(Serialize)]
struct SiteProcessesEntrySer<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    idle_timeout: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wake_on_shared: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    project_trust: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    processes: Vec<SiteProcessSer<'a>>,
}

/// One borrowed `[[...processes]]` definition with defaults omitted. Shared
/// with the project file's `[[processes]]` block.
#[derive(Serialize)]
pub(crate) struct SiteProcessSer<'a> {
    name: &'a str,
    command: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    cwd: Option<&'a str>,
    #[serde(skip_serializing_if = "is_default_kind")]
    kind: ProcessKind,
    #[serde(skip_serializing_if = "is_default_mode")]
    mode: ProcessMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    ready: Option<InlineReadiness<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stop_signal: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stop_grace: Option<u32>,
}

impl<'a> SiteProcessSer<'a> {
    pub(crate) fn from_process(p: &'a SiteProcess) -> Self {
        Self {
            name: p.name(),
            command: p.command(),
            cwd: p.cwd(),
            kind: p.kind(),
            mode: p.mode(),
            ready: p.readiness().map(InlineReadiness),
            stop_signal: (p.stop_signal() != StopSignal::default())
                .then(|| p.stop_signal().as_str()),
            stop_grace: p.stop_grace_secs(),
        }
    }
}

/// A readiness check emitted as an inline table (`ready = { tcp = 5173 }`).
struct InlineReadiness<'a>(&'a Readiness);

impl Serialize for InlineReadiness<'_> {
    fn serialize<S: serde::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(ser)
    }
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_default_kind(k: &ProcessKind) -> bool {
    *k == ProcessKind::default()
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_default_mode(m: &ProcessMode) -> bool {
    *m == ProcessMode::default()
}

#[derive(Serialize)]
struct SiteProcessDefaultsSer {
    #[serde(skip_serializing_if = "Option::is_none")]
    idle_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hold_secs: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure_cooldown_secs: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    run_timeout_secs: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    alive_secs: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stop_grace_secs: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wake_on_shared: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    log_max_mb: Option<u32>,
}

impl SiteProcessDefaultsSer {
    fn from_defaults(d: &SiteProcessDefaults) -> Option<Self> {
        if *d == SiteProcessDefaults::default() {
            return None;
        }
        let keep = |field: SiteProcessDefaultField| !d.is_builtin(field);
        Some(Self {
            idle_minutes: keep(SiteProcessDefaultField::IdleMinutes).then_some(d.idle_minutes),
            hold_secs: keep(SiteProcessDefaultField::HoldSecs).then_some(d.hold_secs),
            failure_cooldown_secs: keep(SiteProcessDefaultField::FailureCooldownSecs)
                .then_some(d.failure_cooldown_secs),
            run_timeout_secs: keep(SiteProcessDefaultField::RunTimeoutSecs)
                .then_some(d.run_timeout_secs),
            alive_secs: keep(SiteProcessDefaultField::AliveSecs).then_some(d.alive_secs),
            stop_grace_secs: keep(SiteProcessDefaultField::StopGraceSecs)
                .then_some(d.stop_grace_secs),
            wake_on_shared: keep(SiteProcessDefaultField::WakeOnShared).then_some(d.wake_on_shared),
            log_max_mb: keep(SiteProcessDefaultField::LogMaxMb).then_some(d.log_max_mb),
        })
    }
}

#[derive(Serialize)]
struct AddedSectionSer<'a> {
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    baseline_pending: &'a BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    linked: &'a BTreeMap<String, u64>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    parked: &'a BTreeMap<String, u64>,
}

#[derive(Serialize)]
struct FavouritesSectionSer<'a> {
    sites: &'a BTreeSet<String>,
}

#[derive(Serialize)]
struct NetworkSectionSer<'a> {
    mode: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    http_proxy: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    https_proxy: Option<&'a str>,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    no_proxy: &'a [String],
}

#[derive(Serialize)]
struct ProxySer<'a> {
    name: &'a str,
    target: String,
    // A default (off) `secure` still emits, since every `[[proxies]]` entry
    // already emits a table; keeping the field present makes the flag visible.
    secure: bool,
}

#[derive(Serialize)]
struct ProxyRulesSectionSer<'a> {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    linked: BTreeMap<&'a str, Vec<ProxyRuleSer<'a>>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    parked: BTreeMap<&'a str, Vec<ProxyRuleSer<'a>>>,
}

#[derive(Serialize)]
struct ProxyRuleSer<'a> {
    prefix: &'a str,
    target: String,
}

#[derive(Serialize)]
struct RouteRulesSectionSer<'a> {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    linked: BTreeMap<&'a str, Vec<RouteRuleSer<'a>>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    parked: BTreeMap<&'a str, Vec<RouteRuleSer<'a>>>,
}

#[derive(Serialize)]
struct RouteRuleSer<'a> {
    prefix: &'a str,
    target: &'a str,
}

#[derive(Serialize)]
struct ResponseHeadersSectionSer<'a> {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    linked: BTreeMap<&'a str, Vec<ResponseHeaderSer<'a>>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    parked: BTreeMap<&'a str, Vec<ResponseHeaderSer<'a>>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    proxy: BTreeMap<&'a str, Vec<ResponseHeaderSer<'a>>>,
}

#[derive(Serialize)]
struct ResponseHeaderSer<'a> {
    name: &'a str,
    value: &'a str,
}

#[derive(Serialize)]
struct DomainsSectionSer<'a> {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    linked: BTreeMap<&'a str, DomainDeltaSer<'a>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    parked: BTreeMap<&'a str, DomainDeltaSer<'a>>,
    // v23: emitted after `linked`/`parked` so a config with only site deltas
    // keeps its exact table bytes.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    proxy: BTreeMap<&'a str, DomainDeltaSer<'a>>,
}

#[derive(Serialize)]
struct DomainDeltaSer<'a> {
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    added: Vec<&'a str>,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    suppressed: Vec<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    primary: Option<&'a str>,
}

#[derive(Serialize)]
struct TunnelSectionSer<'a> {
    // v32: scalar, so it must stay above the sub-tables.
    #[serde(skip_serializing_if = "is_cloudflare")]
    default_provider: TunnelProvider,
    #[serde(skip_serializing_if = "map_is_empty")]
    named: &'a BTreeMap<String, String>,
    #[serde(skip_serializing_if = "map_is_empty")]
    sites: &'a BTreeMap<String, String>,
    #[serde(skip_serializing_if = "map_is_empty")]
    passwords: &'a BTreeMap<String, String>,
    // v32: `[tunnel.ngrok]`, skipped when neither key is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    ngrok: Option<NgrokSer<'a>>,
}

#[derive(Serialize)]
struct NgrokSer<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    authtoken: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    domain: Option<&'a str>,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_cloudflare(p: &TunnelProvider) -> bool {
    *p == TunnelProvider::Cloudflare
}

#[derive(Serialize)]
struct GroupsSectionSer<'a> {
    // Scalar array - must stay above the `members` sub-table (TOML emits scalars
    // before sub-tables within `[groups]`).
    order: &'a [String],
    // Skipped when empty so a membership-free `[groups]` emits no
    // `[groups.members]` table.
    #[serde(skip_serializing_if = "map_is_empty")]
    members: &'a BTreeMap<String, String>,
}

#[derive(Serialize)]
struct DumpsSectionSer<'a> {
    // Scalars first (TOML emits scalars before sub-tables within `[dumps]`).
    enabled: bool,
    port: u16,
    persist: bool,
    // Skipped when empty so a feature-override-free `[dumps]` emits no
    // `[dumps.features]` table.
    #[serde(skip_serializing_if = "bool_map_is_empty")]
    features: &'a BTreeMap<String, bool>,
}

/// `skip_serializing_if` predicate for the borrowed `features` field.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn bool_map_is_empty(m: &&BTreeMap<String, bool>) -> bool {
    m.is_empty()
}

#[derive(Serialize)]
struct PortsSer<'a> {
    http: &'a u16,
    https: &'a u16,
    fallback_http: &'a u16,
    fallback_https: &'a u16,
}

#[derive(Serialize)]
struct PhpSectionSer<'a> {
    // Scalar - must stay above the `settings`/`extensions` sub-tables (TOML emits
    // scalars before sub-tables within `[php]`).
    default: &'a yerd_core::PhpVersion,
    // Skipped when empty so a settings-free config has no `[php.settings]`
    // table. `skip_serializing_if` receives `&&BTreeMap`, hence `map_is_empty`.
    #[serde(skip_serializing_if = "map_is_empty")]
    settings: &'a BTreeMap<String, String>,
    // Sub-tables keyed by version string (`[php.version_settings."8.3"]`).
    // Skipped when empty so a default config stays byte-identical to pre-v16.
    // Placed after `settings`, before `extensions`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    version_settings: BTreeMap<String, &'a BTreeMap<String, String>>,
    // Sub-tables keyed by version string (`[php.directives."8.3"]`). Skipped
    // when empty for the same byte-stability reason.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    directives: BTreeMap<String, &'a BTreeMap<String, String>>,
    // Sub-tables keyed by version string (`[php.pool."8.4"]`). Skipped when
    // empty for the same byte-stability reason.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pool: BTreeMap<String, &'a BTreeMap<String, String>>,
    // Sub-tables keyed by version string (`[php.xdebug."8.4"]`). Skipped when
    // empty for the same byte-stability reason; entries equal to the default
    // are never written, so a default entry can't leave an empty-looking table.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    xdebug: BTreeMap<String, &'a yerd_core::XdebugSettings>,
    // Array-of-tables keyed by version string (`[[php.extensions."8.5"]]`).
    // Skipped when empty so a default config emits no `[php.extensions]` region
    // (byte-shape goldens assume no extra tables). A trailing sub-table region,
    // so it stays after `settings`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    extensions: BTreeMap<String, Vec<ExtEntrySer<'a>>>,
}

#[derive(Serialize)]
struct ExtEntrySer<'a> {
    name: &'a str,
    path: &'a str,
    zend: bool,
}

/// `skip_serializing_if` predicate for the borrowed `settings` and `overrides`
/// fields. serde dictates the `&&BTreeMap` signature (the field is already
/// `&BTreeMap`).
#[allow(clippy::trivially_copy_pass_by_ref)]
fn map_is_empty(m: &&BTreeMap<String, String>) -> bool {
    m.is_empty()
}

#[derive(Serialize)]
struct ParkedSectionSer<'a> {
    paths: &'a BTreeSet<String>,
    // v31: `[parked.claims."<docroot>"]` sub-tables, skipped when empty so an
    // existing config's byte shape is untouched.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    claims: BTreeMap<&'a str, ParkedClaimSer<'a>>,
}

#[derive(Serialize)]
struct ParkedClaimSer<'a> {
    name: &'a str,
    url_synced: bool,
}

#[derive(Serialize)]
struct ServiceInstanceSer<'a> {
    // Per-field skip so an unpinned instance emits only `enabled`.
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    secondary_port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    site: Option<&'a str>,
    // Emitted unconditionally so the persisted autostart intent round-trips
    // exactly (an omitted key would re-default by type on the next load).
    enabled: bool,
    // Sub-table, so it stays last. Skipped when empty: a config with no
    // overrides emits no `[services.<id>.overrides]` region at all.
    #[serde(skip_serializing_if = "map_is_empty")]
    overrides: &'a BTreeMap<String, String>,
}

/// `[mail]` table. Owned (not borrowed) - the fields are `Copy` scalars, so
/// there's nothing to borrow. Emitted only when the section is non-default.
#[derive(Serialize)]
struct MailSectionSer {
    enabled: bool,
    port: u16,
}

/// One `[[linked]]` table: `Site`'s own serde shape, except that `php` is
/// written only when pinned (v43).
#[derive(Serialize)]
struct LinkedSiteSer<'a> {
    name: &'a str,
    document_root: &'a std::path::Path,
    #[serde(skip_serializing_if = "Option::is_none")]
    web_subpath: Option<&'a std::path::Path>,
    #[serde(skip_serializing_if = "Option::is_none")]
    php: Option<yerd_core::PhpVersion>,
    secure: bool,
    kind: yerd_core::SiteKind,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    wp_auto_login: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    wp_auto_login_user: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    front_controller: Option<bool>,
}

fn linked_ser(s: &yerd_core::Site) -> LinkedSiteSer<'_> {
    LinkedSiteSer {
        name: s.name(),
        document_root: s.document_root(),
        web_subpath: Some(s.web_subpath()).filter(|p| !p.as_os_str().is_empty()),
        php: s.php_pinned().then(|| s.php()),
        secure: s.secure(),
        kind: s.kind(),
        wp_auto_login: s.wp_auto_login(),
        wp_auto_login_user: s.wp_auto_login_user(),
        front_controller: s.front_controller(),
    }
}

#[derive(Serialize)]
struct OverrideSer<'a> {
    path: &'a str,
    // Per-field skip so an override that pins only one value emits only that
    // key (no `php = ""` / `secure = false` noise).
    #[serde(skip_serializing_if = "Option::is_none")]
    php: Option<&'a yerd_core::PhpVersion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    secure: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    web_root: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wp_auto_login: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wp_auto_login_user: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    front_controller: Option<bool>,
}

#[allow(clippy::too_many_lines)]
pub(crate) fn to_toml(c: &Config) -> Result<String, ConfigError> {
    let w = WireSer {
        version: CURRENT_VERSION,
        tld: &c.tld,
        dns_port: c.dns_port,
        update_channel: &c.update_channel,
        symlink_protection: c.symlink_protection,
        mcp_enabled: c.mcp_enabled,
        lan_enabled: c.lan_enabled,
        lan_setup_port: c.lan_setup_port,
        language: c.language,
        db_snapshot_keep: c.db_snapshot_keep,
        worktree_location: (c.worktree_location
            != yerd_core::worktree::WorktreeLocation::default())
        .then(|| c.worktree_location.as_str()),
        scanned_repos: &c.scanned_repos,
        ports: PortsSer {
            http: &c.ports.http,
            https: &c.ports.https,
            fallback_http: &c.ports.fallback_http,
            fallback_https: &c.ports.fallback_https,
        },
        php: PhpSectionSer {
            default: &c.php.default,
            settings: &c.php.settings,
            version_settings: c
                .php
                .version_settings
                .iter()
                .map(|(v, m)| (v.to_string(), m))
                .collect(),
            directives: c
                .php
                .directives
                .iter()
                .map(|(v, m)| (v.to_string(), m))
                .collect(),
            pool: c.php.pool.iter().map(|(v, m)| (v.to_string(), m)).collect(),
            xdebug: c
                .php
                .xdebug
                .iter()
                .filter(|(_, s)| **s != yerd_core::XdebugSettings::default())
                .map(|(v, s)| (v.to_string(), s))
                .collect(),
            extensions: c
                .php
                .extensions
                .iter()
                .map(|(v, entries)| {
                    (
                        v.to_string(),
                        entries
                            .iter()
                            .map(|e| ExtEntrySer {
                                name: &e.name,
                                path: &e.path,
                                zend: e.zend,
                            })
                            .collect(),
                    )
                })
                .collect(),
        },
        parked: ParkedSectionSer {
            paths: &c.parked.paths,
            claims: c
                .parked
                .claims
                .iter()
                .map(|(doc_root, claim)| {
                    (
                        doc_root.as_str(),
                        ParkedClaimSer {
                            name: &claim.name,
                            url_synced: claim.url_synced,
                        },
                    )
                })
                .collect(),
        },
        linked: c.linked.iter().map(linked_ser).collect(),
        overrides: c
            .overrides
            .iter()
            .map(|(path, ov)| OverrideSer {
                path,
                php: ov.php.as_ref(),
                secure: ov.secure,
                web_root: ov.web_root.as_deref(),
                wp_auto_login: ov.wp_auto_login,
                wp_auto_login_user: ov.wp_auto_login_user.as_deref(),
                front_controller: ov.front_controller,
            })
            .collect(),
        services: c
            .services
            .instances
            .iter()
            .map(|(name, inst)| {
                (
                    name.as_str(),
                    ServiceInstanceSer {
                        version: inst.version.as_deref(),
                        port: inst.port,
                        secondary_port: inst.secondary_port,
                        site: inst.site.as_deref(),
                        enabled: inst.enabled,
                        overrides: &inst.overrides,
                    },
                )
            })
            .collect(),
        mail: mail_ser(c),
        dumps: dumps_ser(c),
        tunnel: tunnel_ser(c),
        groups: groups_ser(c),
        domains: domains_ser(c),
        proxies: c
            .proxies
            .iter()
            .map(|p| ProxySer {
                name: p.name(),
                target: p.target().to_string(),
                secure: p.secure(),
            })
            .collect(),
        proxy_rules: proxy_rules_ser(c),
        node: node_ser(c),
        route_rules: route_rules_ser(c),
        response_headers: response_headers_ser(c),
        network: network_ser(c),
        favourites: favourites_ser(c),
        added: added_ser(c),
        insights: insights_ser(c),
        site_processes: site_processes_ser(c),
        site_process_defaults: SiteProcessDefaultsSer::from_defaults(&c.site_process_defaults),
        laravel_rust: (!c.laravel_rust.is_empty()).then_some(LaravelRustSectionSer {
            linked: &c.laravel_rust.linked,
            parked: &c.laravel_rust.parked,
        }),
        laravel_go: (!c.laravel_go.is_empty()).then_some(LaravelRustSectionSer {
            linked: &c.laravel_go.linked,
            parked: &c.laravel_go.parked,
        }),
        web_tools: (!c.web_tools.is_empty()).then(|| WebToolsSectionSer {
            adminer: web_tool_settings_ser(&c.web_tools.adminer),
        }),
        lan_ports: (!c.lan_ports.is_empty()).then_some(LaravelRustSectionSer {
            linked: &c.lan_ports.linked,
            parked: &c.lan_ports.parked,
        }),
        external_apps: external_apps_ser(c),
        worktrees: c
            .worktrees
            .iter()
            .map(|(path, entry)| (path.as_str(), entry.into()))
            .collect(),
        worktree_databases: c.worktree_databases.iter().map(Into::into).collect(),
    };
    toml::to_string_pretty(&w).map_err(Into::into)
}

fn mail_ser(c: &Config) -> Option<MailSectionSer> {
    if c.mail == crate::MailSection::default() {
        None
    } else {
        Some(MailSectionSer {
            enabled: c.mail.enabled,
            port: c.mail.port,
        })
    }
}

fn dumps_ser(c: &Config) -> Option<DumpsSectionSer<'_>> {
    if c.dumps == crate::schema::DumpsSection::default() {
        None
    } else {
        Some(DumpsSectionSer {
            enabled: c.dumps.enabled,
            port: c.dumps.port,
            persist: c.dumps.persist,
            features: &c.dumps.features,
        })
    }
}

fn tunnel_ser(c: &Config) -> Option<TunnelSectionSer<'_>> {
    if c.tunnel == crate::schema::TunnelSection::default() {
        None
    } else {
        Some(TunnelSectionSer {
            default_provider: c.tunnel.default_provider,
            named: &c.tunnel.named,
            sites: &c.tunnel.sites,
            passwords: &c.tunnel.passwords,
            ngrok: if c.tunnel.ngrok.is_empty() {
                None
            } else {
                Some(NgrokSer {
                    authtoken: c.tunnel.ngrok.authtoken.as_deref(),
                    domain: c.tunnel.ngrok.domain.as_deref(),
                })
            },
        })
    }
}

fn groups_ser(c: &Config) -> Option<GroupsSectionSer<'_>> {
    if c.groups.is_empty() {
        None
    } else {
        Some(GroupsSectionSer {
            order: &c.groups.order,
            members: &c.groups.members,
        })
    }
}

fn domains_ser(c: &Config) -> Option<DomainsSectionSer<'_>> {
    if c.domains
        .linked
        .values()
        .chain(c.domains.parked.values())
        .chain(c.domains.proxy.values())
        .all(crate::schema::DomainDelta::is_empty)
    {
        None
    } else {
        Some(DomainsSectionSer {
            linked: domain_delta_map(&c.domains.linked),
            parked: domain_delta_map(&c.domains.parked),
            proxy: domain_delta_map(&c.domains.proxy),
        })
    }
}

fn proxy_rules_ser(c: &Config) -> Option<ProxyRulesSectionSer<'_>> {
    {
        let linked = proxy_rule_map(&c.proxy_rules.linked);
        let parked = proxy_rule_map(&c.proxy_rules.parked);
        if linked.is_empty() && parked.is_empty() {
            None
        } else {
            Some(ProxyRulesSectionSer { linked, parked })
        }
    }
}

fn node_ser(c: &Config) -> Option<NodeSectionSer<'_>> {
    if c.node == crate::NodeSection::default() {
        None
    } else {
        Some(NodeSectionSer {
            default: c.node.default.as_deref(),
            sites: &c.node.sites,
        })
    }
}

fn route_rules_ser(c: &Config) -> Option<RouteRulesSectionSer<'_>> {
    {
        let linked = route_rule_map(&c.route_rules.linked);
        let parked = route_rule_map(&c.route_rules.parked);
        if linked.is_empty() && parked.is_empty() {
            None
        } else {
            Some(RouteRulesSectionSer { linked, parked })
        }
    }
}

fn response_headers_ser(c: &Config) -> Option<ResponseHeadersSectionSer<'_>> {
    {
        let linked = response_header_map(&c.response_headers.linked);
        let parked = response_header_map(&c.response_headers.parked);
        let proxy = response_header_map(&c.response_headers.proxy);
        if linked.is_empty() && parked.is_empty() && proxy.is_empty() {
            None
        } else {
            Some(ResponseHeadersSectionSer {
                linked,
                parked,
                proxy,
            })
        }
    }
}

fn network_ser(c: &Config) -> Option<NetworkSectionSer<'_>> {
    if c.network == crate::NetworkSection::default() {
        None
    } else {
        Some(NetworkSectionSer {
            mode: c.network.mode.as_str(),
            http_proxy: c.network.http_proxy.as_ref().map(ProxyUrl::as_str),
            https_proxy: c.network.https_proxy.as_ref().map(ProxyUrl::as_str),
            no_proxy: &c.network.no_proxy,
        })
    }
}

fn favourites_ser(c: &Config) -> Option<FavouritesSectionSer<'_>> {
    if c.favourites.is_empty() {
        None
    } else {
        Some(FavouritesSectionSer {
            sites: &c.favourites.sites,
        })
    }
}

fn added_ser(c: &Config) -> Option<AddedSectionSer<'_>> {
    if c.added.is_empty() {
        None
    } else {
        Some(AddedSectionSer {
            baseline_pending: &c.added.baseline_pending,
            linked: &c.added.linked,
            parked: &c.added.parked,
        })
    }
}

fn insights_ser(c: &Config) -> Option<InsightsSectionSer<'_>> {
    if c.insights.is_empty() {
        None
    } else {
        let t = c.insights.thresholds;
        Some(InsightsSectionSer {
            sites: &c.insights.sites,
            thresholds: (t != crate::InsightsThresholds::default()).then_some(
                InsightsThresholdsSer {
                    n_plus_one_min: t.n_plus_one_min,
                    duplicate_min: t.duplicate_min,
                    slow_query_ms: t.slow_query_ms,
                    large_read_rows: t.large_read_rows,
                    max_queries: t.max_queries,
                },
            ),
        })
    }
}

fn site_processes_ser(c: &Config) -> Option<SiteProcessesSectionSer<'_>> {
    {
        let linked = site_process_map(&c.site_processes.linked);
        let parked = site_process_map(&c.site_processes.parked);
        if linked.is_empty() && parked.is_empty() {
            None
        } else {
            Some(SiteProcessesSectionSer { linked, parked })
        }
    }
}

/// Build a borrowed `[response_headers.*]` map, pruning any site whose header
/// list is empty, for the same round-trip reason as [`proxy_rule_map`].
fn response_header_map(
    src: &BTreeMap<String, Vec<yerd_core::ResponseHeader>>,
) -> BTreeMap<&str, Vec<ResponseHeaderSer<'_>>> {
    src.iter()
        .filter(|(_, headers)| !headers.is_empty())
        .map(|(k, headers)| {
            (
                k.as_str(),
                headers
                    .iter()
                    .map(|h| ResponseHeaderSer {
                        name: h.name(),
                        value: h.value(),
                    })
                    .collect(),
            )
        })
        .collect()
}

/// Build a borrowed `[site_processes.*]` map, pruning empty entries so removing
/// a site's last process round-trips to a byte-identical config. Processes keep
/// declaration order.
fn site_process_map(
    src: &BTreeMap<String, crate::SiteProcessesConfigEntry>,
) -> BTreeMap<&str, SiteProcessesEntrySer<'_>> {
    src.iter()
        .filter(|(_, entry)| !entry.is_empty())
        .map(|(k, entry)| {
            (
                k.as_str(),
                SiteProcessesEntrySer {
                    idle_timeout: entry.set.idle_timeout_minutes(),
                    wake_on_shared: entry.set.wake_on_shared(),
                    project_trust: entry.project_trust.as_deref(),
                    processes: entry
                        .set
                        .processes()
                        .iter()
                        .map(SiteProcessSer::from_process)
                        .collect(),
                },
            )
        })
        .collect()
}

/// Build a borrowed `[route_rules.*]` map, pruning any site whose rule list is
/// empty, for the same round-trip reason as [`proxy_rule_map`].
fn route_rule_map(
    src: &BTreeMap<String, Vec<yerd_core::RouteRule>>,
) -> BTreeMap<&str, Vec<RouteRuleSer<'_>>> {
    src.iter()
        .filter(|(_, rules)| !rules.is_empty())
        .map(|(k, rules)| {
            (
                k.as_str(),
                rules
                    .iter()
                    .map(|r| RouteRuleSer {
                        prefix: r.prefix(),
                        target: r.target(),
                    })
                    .collect(),
            )
        })
        .collect()
}

/// Build a borrowed `[proxy_rules.*]` map, pruning any site whose rule list is
/// empty (an empty list is equivalent to no entry and must not emit `key = []`,
/// so removing a site's last rule round-trips to a byte-identical config).
fn proxy_rule_map(
    src: &BTreeMap<String, Vec<yerd_core::ProxyRule>>,
) -> BTreeMap<&str, Vec<ProxyRuleSer<'_>>> {
    src.iter()
        .filter(|(_, rules)| !rules.is_empty())
        .map(|(k, rules)| {
            (
                k.as_str(),
                rules
                    .iter()
                    .map(|r| ProxyRuleSer {
                        prefix: r.prefix(),
                        target: r.target().to_string(),
                    })
                    .collect(),
            )
        })
        .collect()
}

/// Build a borrowed `[domains.*]` delta map, pruning any all-empty delta (an
/// all-empty entry is equivalent to no customisation and must not emit a table).
fn domain_delta_map(
    src: &BTreeMap<String, crate::schema::DomainDelta>,
) -> BTreeMap<&str, DomainDeltaSer<'_>> {
    src.iter()
        .filter(|(_, d)| !d.is_empty())
        .map(|(k, d)| {
            (
                k.as_str(),
                DomainDeltaSer {
                    added: d.added.iter().map(yerd_core::Domain::as_str).collect(),
                    suppressed: d.suppressed.iter().map(yerd_core::Domain::as_str).collect(),
                    primary: d.primary.as_ref().map(yerd_core::Domain::as_str),
                },
            )
        })
        .collect()
}

#[derive(Serialize)]
struct NodeSectionSer<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    default: Option<&'a str>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    sites: &'a BTreeMap<String, String>,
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

    #[test]
    fn default_to_toml_starts_with_version_line() {
        let s = to_toml(&Config::default()).unwrap();
        assert!(
            s.starts_with("version = 46\n"),
            "expected `version = 46` first line; got: {s}"
        );
    }

    #[test]
    fn default_config_emits_no_mail_table() {
        let s = to_toml(&Config::default()).unwrap();
        assert!(
            !s.contains("[mail]"),
            "default config must omit the mail table; got: {s}"
        );
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn non_default_mail_section_round_trips() {
        let mut c = Config::default();
        c.mail = crate::MailSection {
            enabled: true,
            port: 3030,
        };
        let s = to_toml(&c).unwrap();
        assert!(s.contains("[mail]"), "enabled mail must emit a table: {s}");
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn default_to_toml_parses_back_to_default() {
        let s = to_toml(&Config::default()).unwrap();
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(back, Config::default());
    }

    #[test]
    fn default_config_emits_no_tunnel_table() {
        let s = to_toml(&Config::default()).unwrap();
        assert!(
            !s.contains("[tunnel]"),
            "default config must omit the tunnel table; got: {s}"
        );
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn non_default_tunnel_section_round_trips() {
        let mut c = Config::default();
        c.tunnel = crate::TunnelSection {
            named: BTreeMap::from([("mysite".to_owned(), "uuid-123".to_owned())]),
            sites: BTreeMap::from([("app".to_owned(), "app.example.com".to_owned())]),
            passwords: BTreeMap::from([("app".to_owned(), "secret".to_owned())]),
            default_provider: TunnelProvider::Zrok,
            ngrok: crate::NgrokSettings {
                authtoken: Some("tok_123".to_owned()),
                domain: Some("demo.ngrok-free.app".to_owned()),
            },
        };
        let s = to_toml(&c).unwrap();
        assert!(s.contains("[tunnel.named]"), "must emit named table: {s}");
        assert!(s.contains("[tunnel.ngrok]"), "must emit ngrok table: {s}");
        assert!(s.contains("[tunnel.sites]"), "must emit sites table: {s}");
        assert!(
            s.contains("[tunnel.passwords]"),
            "must emit passwords table: {s}"
        );
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn only_default_provider_emits_a_bare_tunnel_table() {
        let mut c = Config::default();
        c.tunnel.default_provider = TunnelProvider::Ngrok;
        let s = to_toml(&c).unwrap();
        assert!(
            s.contains("[tunnel]\ndefault_provider = \"ngrok\"\n"),
            "must emit the scalar under [tunnel]: {s}"
        );
        assert!(!s.contains("[tunnel.ngrok]"), "no ngrok table: {s}");
        assert_eq!(Config::from_toml(&s).unwrap(), c);
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn ngrok_settings_round_trip() {
        let mut c = Config::default();
        c.tunnel.ngrok.authtoken = Some("tok_123".to_owned());
        let s = to_toml(&c).unwrap();
        assert!(
            s.contains("[tunnel.ngrok]\nauthtoken = \"tok_123\"\n"),
            "must emit the ngrok table: {s}"
        );
        assert!(
            !s.contains("default_provider"),
            "cloudflare is omitted: {s}"
        );
        assert_eq!(Config::from_toml(&s).unwrap(), c);
    }

    #[test]
    fn default_config_emits_no_groups_table() {
        let s = to_toml(&Config::default()).unwrap();
        assert!(
            !s.contains("[groups]"),
            "default config must omit the groups table; got: {s}"
        );
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn non_default_groups_section_round_trips() {
        let mut c = Config::default();
        c.groups = crate::GroupsSection {
            order: vec!["Blog".to_owned(), "Shop".to_owned()],
            members: BTreeMap::from([("api".to_owned(), "Blog".to_owned())]),
        };
        let s = to_toml(&c).unwrap();
        assert!(s.contains("[groups]"), "must emit groups table: {s}");
        assert!(
            s.contains("[groups.members]"),
            "must emit members table: {s}"
        );
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn default_config_emits_no_domains_table() {
        let s = to_toml(&Config::default()).unwrap();
        assert!(
            !s.contains("[domains"),
            "default config must omit the domains table; got: {s}"
        );
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn populated_domains_section_round_trips() {
        use yerd_core::Domain;
        let mut c = Config::default();
        c.domains.linked.insert(
            "blog".to_owned(),
            crate::DomainDelta {
                added: vec![
                    Domain::parse_subpart("corp").unwrap(),
                    Domain::parse_subpart("*.blog").unwrap(),
                ],
                suppressed: vec![Domain::parse_subpart("blog").unwrap()],
                primary: Some(Domain::parse_subpart("corp").unwrap()),
            },
        );
        c.domains.parked.insert(
            "/srv/shop".to_owned(),
            crate::DomainDelta {
                added: vec![Domain::parse_subpart("shop-alias").unwrap()],
                suppressed: vec![],
                primary: None,
            },
        );
        let s = to_toml(&c).unwrap();
        assert!(
            s.contains("[domains.linked.blog]"),
            "must emit linked delta: {s}"
        );
        assert!(
            s.contains("[domains.parked.\"/srv/shop\"]"),
            "must emit parked delta keyed by docroot: {s}"
        );
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn all_empty_domain_delta_omits_table_and_is_not_round_tripped() {
        // An all-empty delta is equivalent to no customisation: the serialiser
        // prunes it, so the emitted config is byte-identical to the default.
        let baseline = to_toml(&Config::default()).unwrap();
        let mut c = Config::default();
        c.domains
            .linked
            .insert("blog".to_owned(), crate::DomainDelta::default());
        assert_eq!(to_toml(&c).unwrap(), baseline);
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn populated_proxy_domain_delta_round_trips_with_a_quoted_dotted_key() {
        use yerd_core::Domain;
        let mut c = Config::default();
        c.domains.proxy.insert(
            "api.account".to_owned(),
            crate::DomainDelta {
                added: vec![
                    Domain::parse_subpart("corp").unwrap(),
                    Domain::parse_subpart("*.api.account").unwrap(),
                ],
                suppressed: vec![],
                primary: Some(Domain::parse_subpart("corp").unwrap()),
            },
        );
        let s = to_toml(&c).unwrap();
        assert!(
            s.contains("[domains.proxy.\"api.account\"]"),
            "must emit the proxy delta keyed by a quoted dotted name: {s}"
        );
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn all_empty_proxy_domain_delta_is_pruned() {
        let baseline = to_toml(&Config::default()).unwrap();
        let mut c = Config::default();
        c.domains
            .proxy
            .insert("reverb".to_owned(), crate::DomainDelta::default());
        assert_eq!(to_toml(&c).unwrap(), baseline);
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn linked_deltas_without_proxy_deltas_emit_no_proxy_sub_table() {
        use yerd_core::Domain;
        let mut c = Config::default();
        c.domains.linked.insert(
            "blog".to_owned(),
            crate::DomainDelta {
                added: vec![Domain::parse_subpart("corp").unwrap()],
                suppressed: vec![],
                primary: None,
            },
        );
        let s = to_toml(&c).unwrap();
        assert!(
            s.contains("[domains.linked.blog]"),
            "must emit the linked delta: {s}"
        );
        assert!(
            !s.contains("[domains.proxy"),
            "a config with no proxy deltas must emit no proxy sub-table: {s}"
        );
    }

    #[test]
    fn default_config_emits_no_php_extensions_table() {
        let s = to_toml(&Config::default()).unwrap();
        assert!(
            !s.contains("[php.extensions"),
            "default config must omit the php.extensions table; got: {s}"
        );
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn php_extensions_emit_array_of_tables_and_round_trip() {
        use yerd_core::PhpVersion;
        let mut c = Config::default();
        c.php.extensions.insert(
            PhpVersion::new(8, 5),
            vec![
                crate::ExtEntry {
                    name: "scrypt".to_owned(),
                    path: "/opt/homebrew/lib/php/pecl/20250925/scrypt.so".to_owned(),
                    zend: false,
                },
                crate::ExtEntry {
                    name: "xdebug".to_owned(),
                    path: "/opt/homebrew/lib/php/pecl/20250925/xdebug.so".to_owned(),
                    zend: true,
                },
            ],
        );
        let s = to_toml(&c).unwrap();
        assert!(
            s.contains("[[php.extensions.\"8.5\"]]"),
            "expected array-of-tables under the version key; got: {s}"
        );
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn removing_last_extension_returns_to_byte_identical_default() {
        use yerd_core::PhpVersion;
        let baseline = to_toml(&Config::default()).unwrap();
        let mut c = Config::default();
        c.php.extensions.insert(
            PhpVersion::new(8, 5),
            vec![crate::ExtEntry {
                name: "scrypt".to_owned(),
                path: "/a/scrypt.so".to_owned(),
                zend: false,
            }],
        );
        c.php.extensions.clear();
        assert_eq!(to_toml(&c).unwrap(), baseline);
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn empty_members_groups_omits_members_table() {
        let mut c = Config::default();
        c.groups = crate::GroupsSection {
            order: vec!["Blog".to_owned()],
            members: BTreeMap::new(),
        };
        let s = to_toml(&c).unwrap();
        assert!(s.contains("[groups]"), "must emit groups table: {s}");
        assert!(
            !s.contains("[groups.members]"),
            "membership-free groups must omit members table; got: {s}"
        );
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(back, c);
    }
}
