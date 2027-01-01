//! TOML deserialisation, wire mirrors, and cross-field validation.
//!
//! The pipeline uses **raw-typed** wire mirrors and a `TryFrom<Wire>` for
//! [`Config`] conversion. Raw types let `yerd-core` validation failures
//! surface as typed [`ConfigError::Core`] rather than being folded into
//! [`ConfigError::Parse`] via `serde::de::Error::custom`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::str::FromStr;

use serde::Deserialize;

use crate::error::ValidateErrorReason;
use crate::schema::{
    Config, DumpsSection, MailSection, ParkedSection, PhpSection, Ports, ServiceInstance,
    ServicesSection,
};
use crate::ConfigError;

/// Single-instance service type ids (keyed in `[services]` by the type id alone).
///
/// Duplicated here rather than read from the `yerd-services` registry: this crate
/// sits *below* `yerd-services` in the dependency order and must not depend on it.
pub(crate) const KNOWN_SINGLE_SERVICES: &[&str] = &[
    "clickhouse",
    "elasticsearch",
    "mysql",
    "mariadb",
    "meilisearch",
    "mongodb",
    "postgres",
    "redis",
    "versitygw",
];

/// Per-site service type ids (keyed by `"{type}:{site}"`). See
/// [`KNOWN_SINGLE_SERVICES`] for why the list is duplicated here.
pub(crate) const KNOWN_PER_SITE_SERVICES: &[&str] = &["reverb"];

/// Split an instance wire id into `(type_id, site)` on the first `:`. A
/// colon-free id (a single-instance engine) yields `site == None`.
pub(crate) fn split_wire_id(key: &str) -> (&str, Option<&str>) {
    match key.split_once(':') {
        Some((ty, site)) => (ty, Some(site)),
        None => (key, None),
    }
}

/// The per-type default for a missing `enabled`: per-site app servers default
/// off, single-instance (and unknown) types default on. Unknown types are
/// rejected by [`validate_known_services`], so the `true` fallback there is moot.
fn default_autostart_for_key(key: &str) -> bool {
    let (ty, _) = split_wire_id(key);
    !KNOWN_PER_SITE_SERVICES.contains(&ty)
}

/// Whether `s` is a valid site label, matching the `yerd-core` site-name rules
/// (a DNS-style label: non-empty, <= 63 bytes, lowercase ASCII alphanumerics and
/// `-`, no leading/trailing `-`) so the wire-id suffix can only ever name a real
/// site and never carry a path separator or shell metacharacter.
fn is_valid_site_label(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 63
        && !s.starts_with('-')
        && !s.ends_with('-')
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire {
    version: u32,
    #[serde(default = "default_tld_str")]
    tld: String,
    #[serde(default = "default_dns_port")]
    dns_port: u16,
    // v6: self-update channel. `default` is mandatory (Wire is
    // `deny_unknown_fields`) so a v1..v5 file with no `update_channel` key still
    // parses, defaulting to "stable".
    #[serde(default = "default_update_channel")]
    update_channel: String,
    // v12: proxy symlink-escape protection. `default` is mandatory (Wire is
    // `deny_unknown_fields`) so a v1..v11 file with no `symlink_protection` key
    // still parses, defaulting to on.
    #[serde(default = "default_symlink_protection")]
    symlink_protection: bool,
    // v16: the MCP server gate. `default` is mandatory (Wire is
    // `deny_unknown_fields`) so a v1..v15 file with no `mcp_enabled` key still
    // parses, defaulting to the opt-in-off state.
    #[serde(default = "default_mcp_enabled")]
    mcp_enabled: bool,
    // v18: the LAN-exposure gate. `default` is mandatory (Wire is
    // `deny_unknown_fields`) so a v1..v17 file with no `lan_enabled` key still
    // parses, defaulting to the opt-in-off state.
    #[serde(default = "default_lan_enabled")]
    lan_enabled: bool,
    // v18: bootstrap endpoint port. `default` is mandatory for the same reason.
    #[serde(default = "default_lan_setup_port")]
    lan_setup_port: u16,
    // v39: the UI language. Stays absent until the daemon seeds a supported
    // OS locale, or in a hand-edited file (migration pins pre-v39 files to
    // `en`), so it defaults to `None`.
    #[serde(default)]
    language: Option<yerd_core::Language>,
    // v40: the global snapshot keep-count. Absent means the default.
    #[serde(default)]
    db_snapshot_keep: Option<u32>,
    // v46: where new worktrees go, and the repositories already scanned.
    #[serde(default)]
    worktree_location: yerd_core::worktree::WorktreeLocation,
    #[serde(default)]
    scanned_repos: BTreeSet<String>,
    #[serde(default)]
    ports: PortsWire,
    #[serde(default)]
    php: PhpSectionWire,
    #[serde(default)]
    node: NodeSectionWire,
    #[serde(default)]
    parked: ParkedSectionWire,
    #[serde(default)]
    linked: Vec<SiteWire>,
    // `default` is mandatory: `Wire` is `deny_unknown_fields`, so a v1 config
    // written before overrides existed has no `[[overrides]]` table and must
    // still parse. Empty here ↔ omitted on the wire (serializer skips empty).
    #[serde(default)]
    overrides: Vec<OverrideWire>,
    // v3: per-service tables keyed by service id (`[services.redis]`). A v2
    // `enabled = [...]` array is rewritten into this shape by the v2→v3
    // migration before deserialisation, so this never sees the old array.
    #[serde(default)]
    services: BTreeMap<String, ServiceInstanceWire>,
    // v4: built-in mail-capture server. `default` is mandatory (Wire is
    // `deny_unknown_fields`) so a v1/v2/v3 file with no `[mail]` still parses.
    #[serde(default)]
    mail: MailSectionWire,
    // v5: optional `[dumps]` table; absent in v4 and earlier → default
    // (disabled, port 2304, no per-feature overrides).
    #[serde(default)]
    dumps: DumpsSectionWire,
    // v8: optional `[tunnel]` table; absent in v7 and earlier → default (empty).
    #[serde(default)]
    tunnel: TunnelSectionWire,
    // v9: optional `[groups]` table; absent in v8 and earlier → default (empty).
    #[serde(default)]
    groups: GroupsSectionWire,
    // v11: optional `[domains]` table; absent in v10 and earlier → default
    // (empty). Sub-part strings are kept raw here and validated into
    // `yerd_core::Domain` in `TryFrom<Wire>`, so a bad domain surfaces as
    // `ConfigError::Core`.
    #[serde(default)]
    domains: DomainsSectionWire,
    // v14: optional `[[proxies]]` array; absent in v13 and earlier → empty.
    // `target` strings are validated into `yerd_core::UpstreamTarget` in
    // `TryFrom`, so a bad URL surfaces as `ConfigError::Core`.
    #[serde(default)]
    proxies: Vec<ProxyWire>,
    // v14: optional `[proxy_rules]` table; absent in v13 and earlier → empty.
    #[serde(default)]
    proxy_rules: ProxyRulesSectionWire,
    // v20: optional `[route_rules]` table; absent in v19 and earlier → empty.
    #[serde(default)]
    route_rules: RouteRulesSectionWire,
    // v24: optional `[response_headers]` table; absent in v23 and earlier → empty.
    #[serde(default)]
    response_headers: ResponseHeadersSectionWire,
    // v28: optional `[network]` table; absent in v27 and earlier → system mode.
    #[serde(default)]
    network: NetworkSectionWire,
    // v30: optional `[favourites]` table; absent in v29 and earlier → empty.
    #[serde(default)]
    favourites: FavouritesSectionWire,
    // v34: optional `[added]` table; absent in v33 and earlier → empty, then
    // the v33→v34 migration sets `baseline_pending`.
    #[serde(default)]
    added: AddedSectionWire,
    // v35: optional `[insights]` table; absent in v34 and earlier → empty.
    #[serde(default)]
    insights: InsightsSectionWire,
    // v36: optional `[site_processes]` and `[site_process_defaults]` tables;
    // absent in v35 and earlier → empty / built-in defaults.
    #[serde(default)]
    site_processes: SiteProcessesSectionWire,
    #[serde(default)]
    site_process_defaults: SiteProcessDefaultsWire,
    // v37: optional `[laravel_rust]` table; absent in v36 and earlier → empty.
    #[serde(default)]
    laravel_rust: LaravelRustSectionWire,
    // v38: optional `[laravel_go]` table; absent in v37 and earlier → empty.
    #[serde(default)]
    laravel_go: LaravelRustSectionWire,
    // v41: optional `[web_tools]` table; absent in v40 and earlier → empty.
    #[serde(default)]
    web_tools: WebToolsSectionWire,
    // v42: optional `[lan_ports]` table, the same shape; absent in v41 and
    // earlier → empty.
    #[serde(default)]
    lan_ports: LaravelRustSectionWire,
    // v45: optional `[external_apps]` table; absent in v44 and earlier → empty.
    #[serde(default)]
    external_apps: ExternalAppsSectionWire,
    // v46: optional `[worktrees]` table and `[[worktree_databases]]` array;
    // absent in v45 and earlier → empty.
    #[serde(default)]
    worktrees: BTreeMap<String, WorktreeEntryWire>,
    #[serde(default)]
    worktree_databases: Vec<WorktreeDatabaseWire>,
}

/// One `[worktrees."<path>"]` table. The isolated database and the unfinished
/// request are flat keys on disk and grouped in the schema.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorktreeEntryWire {
    repo: String,
    branch: String,
    domain: String,
    #[serde(default)]
    created: bool,
    #[serde(default)]
    added: BTreeSet<yerd_core::worktree::WorktreeAddition>,
    state: yerd_core::worktree::WorktreeState,
    #[serde(default)]
    state_before_missing: Option<yerd_core::worktree::WorktreeState>,
    #[serde(default)]
    failure: Option<String>,
    #[serde(default)]
    service: Option<String>,
    #[serde(default)]
    database: Option<String>,
    #[serde(default)]
    db: Option<String>,
    #[serde(default)]
    build: Option<String>,
    #[serde(default)]
    migrate: Option<bool>,
    #[serde(default)]
    database_done: bool,
    #[serde(default)]
    seed_done: bool,
}

impl TryFrom<WorktreeEntryWire> for crate::schema::WorktreeEntry {
    type Error = ConfigError;

    fn try_from(w: WorktreeEntryWire) -> Result<Self, Self::Error> {
        let database = match (w.service, w.database) {
            (None, None) => None,
            (Some(service), Some(name)) if !service.is_empty() && !name.is_empty() => {
                Some(crate::schema::WorktreeDatabaseRef { service, name })
            }
            _ => return Err(ve(ValidateErrorReason::WorktreeDatabaseIncomplete)),
        };
        Ok(Self {
            repo: w.repo,
            branch: w.branch,
            domain: yerd_core::Domain::parse_subpart(&w.domain)?,
            created: w.created,
            added: w.added,
            state: w.state,
            state_before_missing: w.state_before_missing,
            failure: w.failure,
            database,
            request: crate::schema::WorktreeRequest {
                db: w.db.map(|db| db.parse()).transpose()?,
                build: w.build.map(|build| build.parse()).transpose()?,
                migrate: w.migrate,
                database_done: w.database_done,
                seed_done: w.seed_done,
            },
        })
    }
}

/// One `[[worktree_databases]]` entry. An absent `complete` is `false`, which
/// is the value that never offers or drops the database.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorktreeDatabaseWire {
    service: String,
    name: String,
    repo: String,
    branch: String,
    #[serde(default)]
    complete: bool,
}

impl From<WorktreeDatabaseWire> for crate::schema::WorktreeDatabase {
    fn from(w: WorktreeDatabaseWire) -> Self {
        Self {
            database: crate::schema::WorktreeDatabaseRef {
                service: w.service,
                name: w.name,
            },
            repo: w.repo,
            branch: w.branch,
            complete: w.complete,
        }
    }
}

/// The `[external_apps]` table. Strict, unlike the permissive core
/// [`yerd_core::ExternalAppPrefs`] it converts into, so a typo in a
/// hand-edited file is a parse error rather than a silently ignored key.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExternalAppsSectionWire {
    #[serde(default)]
    editor: Option<AppChoiceWire>,
    #[serde(default)]
    terminal: Option<AppChoiceWire>,
    #[serde(default)]
    site_editors: BTreeMap<String, AppChoiceWire>,
}

/// One `[external_apps.*]` choice. `System` is a struct variant so
/// `deny_unknown_fields` rejects extra keys on it too: an internally tagged
/// unit variant would ignore them.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum AppChoiceWire {
    System {},
    Known { id: String },
    Custom { target: String, name: String },
}

impl From<AppChoiceWire> for yerd_core::AppChoice {
    fn from(w: AppChoiceWire) -> Self {
        match w {
            AppChoiceWire::System {} => Self::System,
            AppChoiceWire::Known { id } => Self::Known { id },
            AppChoiceWire::Custom { target, name } => Self::Custom { target, name },
        }
    }
}

/// Site keys are trimmed and lowercased, and empty keys dropped, like
/// `[favourites]`.
impl From<ExternalAppsSectionWire> for yerd_core::ExternalAppPrefs {
    fn from(w: ExternalAppsSectionWire) -> Self {
        Self {
            editor: w.editor.map(Into::into),
            terminal: w.terminal.map(Into::into),
            site_editors: w
                .site_editors
                .into_iter()
                .map(|(name, choice)| (name.trim().to_ascii_lowercase(), choice.into()))
                .filter(|(name, _)| !name.is_empty())
                .collect(),
        }
    }
}

/// The `[web_tools]` table: one sub-table per web tool.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct WebToolsSectionWire {
    #[serde(default)]
    adminer: WebToolSettingsWire,
}

/// One `[web_tools.<id>]` table. `domain` is the stored sub-part (`db`),
/// validated into a [`yerd_core::Domain`] in `TryFrom<Wire>`.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct WebToolSettingsWire {
    #[serde(default)]
    domain: Option<String>,
}

impl TryFrom<WebToolSettingsWire> for crate::schema::WebToolSettings {
    type Error = ConfigError;

    fn try_from(w: WebToolSettingsWire) -> Result<Self, Self::Error> {
        Ok(Self {
            domain: w
                .domain
                .as_deref()
                .map(yerd_core::Domain::parse_subpart)
                .transpose()?,
        })
    }
}

/// The `[laravel_rust]` (and `[laravel_go]`) table: site key to loopback
/// port. Both maps default to empty, so an absent table parses to
/// [`crate::schema::LaravelRustSection::default`].
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct LaravelRustSectionWire {
    #[serde(default)]
    linked: BTreeMap<String, u16>,
    #[serde(default)]
    parked: BTreeMap<String, u16>,
}

/// The `[site_processes]` table. Both maps default to empty, so an absent
/// table parses to [`crate::schema::SiteProcessesSection::default`].
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteProcessesSectionWire {
    #[serde(default)]
    linked: BTreeMap<String, SiteProcessesEntryWire>,
    #[serde(default)]
    parked: BTreeMap<String, SiteProcessesEntryWire>,
}

/// One `[site_processes.linked.<name>]` / `[site_processes.parked."<docroot>"]`
/// entry: the per-site overrides, the trust digest and the definitions.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteProcessesEntryWire {
    #[serde(default)]
    idle_timeout: Option<u32>,
    #[serde(default)]
    wake_on_shared: Option<bool>,
    #[serde(default)]
    project_trust: Option<String>,
    #[serde(default)]
    processes: Vec<SiteProcessWire>,
}

/// One `[[...processes]]` definition, validated through
/// [`yerd_core::site_process::SiteProcess::new`]. Shared with the project
/// file's `[[processes]]` block.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SiteProcessWire {
    pub(crate) name: String,
    pub(crate) command: String,
    #[serde(default)]
    pub(crate) cwd: Option<String>,
    #[serde(default)]
    pub(crate) kind: yerd_core::site_process::ProcessKind,
    #[serde(default)]
    pub(crate) mode: yerd_core::site_process::ProcessMode,
    #[serde(default)]
    pub(crate) ready: Option<yerd_core::site_process::Readiness>,
    #[serde(default)]
    pub(crate) stop_signal: Option<String>,
    #[serde(default)]
    pub(crate) stop_grace: Option<u32>,
}

impl SiteProcessWire {
    /// Validates the definition. `stop_signal` accepts any spelling
    /// [`yerd_core::site_process::StopSignal`]'s `FromStr` does (`INT`,
    /// `SIGINT`, `int`).
    pub(crate) fn into_process(
        self,
    ) -> Result<yerd_core::site_process::SiteProcess, yerd_core::CoreError> {
        let stop_signal = self
            .stop_signal
            .as_deref()
            .map(str::parse)
            .transpose()?
            .unwrap_or_default();
        yerd_core::site_process::SiteProcess::new(
            &self.name,
            &self.command,
            self.cwd.as_deref(),
            self.kind,
            self.mode,
            self.ready,
            stop_signal,
            self.stop_grace,
        )
    }
}

/// The `[site_process_defaults]` table. Every key is optional; an absent key
/// takes the built-in value.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteProcessDefaultsWire {
    #[serde(default)]
    idle_minutes: Option<u32>,
    #[serde(default)]
    hold_secs: Option<u32>,
    #[serde(default)]
    failure_cooldown_secs: Option<u32>,
    #[serde(default)]
    run_timeout_secs: Option<u32>,
    #[serde(default)]
    alive_secs: Option<u32>,
    #[serde(default)]
    stop_grace_secs: Option<u32>,
    #[serde(default)]
    wake_on_shared: Option<bool>,
    #[serde(default)]
    log_max_mb: Option<u32>,
}

impl From<SiteProcessDefaultsWire> for yerd_core::site_process::SiteProcessDefaults {
    fn from(w: SiteProcessDefaultsWire) -> Self {
        let builtin = Self::default();
        Self {
            idle_minutes: w.idle_minutes.unwrap_or(builtin.idle_minutes),
            hold_secs: w.hold_secs.unwrap_or(builtin.hold_secs),
            failure_cooldown_secs: w
                .failure_cooldown_secs
                .unwrap_or(builtin.failure_cooldown_secs),
            run_timeout_secs: w.run_timeout_secs.unwrap_or(builtin.run_timeout_secs),
            alive_secs: w.alive_secs.unwrap_or(builtin.alive_secs),
            stop_grace_secs: w.stop_grace_secs.unwrap_or(builtin.stop_grace_secs),
            wake_on_shared: w.wake_on_shared.unwrap_or(builtin.wake_on_shared),
            log_max_mb: w.log_max_mb.unwrap_or(builtin.log_max_mb),
        }
    }
}

/// One `[[proxies]]` table: a whole-host proxy's name, upstream, and HTTPS flag.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProxyWire {
    name: String,
    target: String,
    #[serde(default)]
    secure: bool,
}

/// The `[proxy_rules]` table. Both maps default to empty, so an absent table
/// parses to [`crate::schema::ProxyRulesSection::default`].
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProxyRulesSectionWire {
    #[serde(default)]
    linked: BTreeMap<String, Vec<ProxyRuleWire>>,
    #[serde(default)]
    parked: BTreeMap<String, Vec<ProxyRuleWire>>,
}

/// One `[[proxy_rules.linked.<name>]]` / `[[proxy_rules.parked."<docroot>"]]`
/// rule: a path prefix plus an upstream (validated into `UpstreamTarget` in
/// `TryFrom`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProxyRuleWire {
    prefix: String,
    target: String,
}

/// The `[route_rules]` table. Both maps default to empty, so an absent table
/// parses to [`crate::schema::RouteRulesSection::default`].
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RouteRulesSectionWire {
    #[serde(default)]
    linked: BTreeMap<String, Vec<RouteRuleWire>>,
    #[serde(default)]
    parked: BTreeMap<String, Vec<RouteRuleWire>>,
}

/// One `[[route_rules.linked.<name>]]` / `[[route_rules.parked."<docroot>"]]`
/// rule: a path prefix plus a target path relative to the site's served root
/// (validated into `yerd_core::RouteRule` in `TryFrom`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RouteRuleWire {
    prefix: String,
    target: String,
}

/// The `[response_headers]` table. Both maps default to empty, so an absent
/// table parses to [`crate::schema::ResponseHeadersSection::default`].
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ResponseHeadersSectionWire {
    #[serde(default)]
    linked: BTreeMap<String, Vec<ResponseHeaderWire>>,
    #[serde(default)]
    parked: BTreeMap<String, Vec<ResponseHeaderWire>>,
    #[serde(default)]
    proxy: BTreeMap<String, Vec<ResponseHeaderWire>>,
}

/// One `[[response_headers.linked.<name>]]` /
/// `[[response_headers.parked."<docroot>"]]` /
/// `[[response_headers.proxy.<name>]]` header (validated into
/// `yerd_core::ResponseHeader` in `TryFrom`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResponseHeaderWire {
    name: String,
    value: String,
}

/// The `[domains]` table. Every map defaults to empty, so an absent table parses
/// to [`crate::schema::DomainsSection::default`].
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct DomainsSectionWire {
    #[serde(default)]
    linked: BTreeMap<String, DomainDeltaWire>,
    #[serde(default)]
    parked: BTreeMap<String, DomainDeltaWire>,
    #[serde(default)]
    proxy: BTreeMap<String, DomainDeltaWire>,
}

/// One `[domains.linked.<name>]` / `[domains.parked."<docroot>"]` /
/// `[domains.proxy.<name>]` delta. Domain
/// sub-parts are raw `String`s here (validated into `Domain` in `TryFrom`).
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct DomainDeltaWire {
    #[serde(default)]
    added: Vec<String>,
    #[serde(default)]
    suppressed: Vec<String>,
    #[serde(default)]
    primary: Option<String>,
}

/// The `[groups]` table. Both fields default to empty, so an absent table parses
/// to [`crate::schema::GroupsSection::default`].
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupsSectionWire {
    #[serde(default)]
    order: Vec<String>,
    #[serde(default)]
    members: BTreeMap<String, String>,
}

/// The `[favourites]` table. `sites` defaults to empty, so an absent table
/// parses to [`crate::schema::FavouritesSection::default`].
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct FavouritesSectionWire {
    #[serde(default)]
    sites: BTreeSet<String>,
}

/// The `[added]` table. Every key defaults, so an absent table parses to
/// [`crate::schema::AddedSection::default`].
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct AddedSectionWire {
    #[serde(default)]
    linked: BTreeMap<String, u64>,
    #[serde(default)]
    parked: BTreeMap<String, u64>,
    #[serde(default)]
    baseline_pending: BTreeSet<String>,
}

/// The `[insights]` table. Every key defaults, so an absent table parses to
/// [`crate::schema::InsightsSection::default`].
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct InsightsSectionWire {
    #[serde(default)]
    sites: BTreeSet<String>,
    #[serde(default)]
    thresholds: InsightsThresholdsWire,
}

/// The `[insights.thresholds]` table. Each key defaults independently to
/// [`crate::schema::InsightsThresholds::default`].
#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
struct InsightsThresholdsWire {
    n_plus_one_min: u32,
    duplicate_min: u32,
    slow_query_ms: u32,
    large_read_rows: u32,
    max_queries: u32,
}

impl Default for InsightsThresholdsWire {
    fn default() -> Self {
        let t = crate::schema::InsightsThresholds::default();
        Self {
            n_plus_one_min: t.n_plus_one_min,
            duplicate_min: t.duplicate_min,
            slow_query_ms: t.slow_query_ms,
            large_read_rows: t.large_read_rows,
            max_queries: t.max_queries,
        }
    }
}

/// The `[tunnel]` table. Every key defaults, so an absent table parses
/// to [`crate::schema::TunnelSection::default`].
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct TunnelSectionWire {
    #[serde(default)]
    named: BTreeMap<String, String>,
    #[serde(default)]
    sites: BTreeMap<String, String>,
    #[serde(default)]
    passwords: BTreeMap<String, String>,
    #[serde(default)]
    default_provider: yerd_core::tunnel_provider::TunnelProvider,
    #[serde(default)]
    ngrok: NgrokWire,
}

/// The `[tunnel.ngrok]` table; both keys are optional.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct NgrokWire {
    #[serde(default)]
    authtoken: Option<String>,
    #[serde(default)]
    domain: Option<String>,
}

/// The `[dumps]` table. All fields default, so an absent table parses to
/// [`DumpsSection::default`].
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DumpsSectionWire {
    #[serde(default = "default_dumps_enabled")]
    enabled: bool,
    #[serde(default = "default_dump_port")]
    port: u16,
    #[serde(default)]
    persist: bool,
    #[serde(default)]
    features: BTreeMap<String, bool>,
}

impl Default for DumpsSectionWire {
    fn default() -> Self {
        Self {
            enabled: default_dumps_enabled(),
            port: crate::schema::DEFAULT_DUMP_PORT,
            persist: false,
            features: BTreeMap::new(),
        }
    }
}

fn default_dumps_enabled() -> bool {
    DumpsSection::default().enabled
}

fn default_dump_port() -> u16 {
    crate::schema::DEFAULT_DUMP_PORT
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PortsWire {
    http: u16,
    https: u16,
    // Additive: configs written before rootless ports were configurable omit
    // these, so each carries a field-level default (8080 / 8443).
    #[serde(default = "default_fallback_http")]
    fallback_http: u16,
    #[serde(default = "default_fallback_https")]
    fallback_https: u16,
}

fn default_fallback_http() -> u16 {
    Ports::default().fallback_http
}

fn default_fallback_https() -> u16 {
    Ports::default().fallback_https
}

impl Default for PortsWire {
    fn default() -> Self {
        let p = Ports::default();
        Self {
            http: p.http,
            https: p.https,
            fallback_http: p.fallback_http,
            fallback_https: p.fallback_https,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PhpSectionWire {
    default: String,
    #[serde(default)]
    settings: BTreeMap<String, String>,
    // v10: custom extensions keyed by version string. `default` is mandatory
    // (`Wire` is `deny_unknown_fields`) so a pre-v10 file with no
    // `[php.extensions]` still parses. Version keys and entry fields are kept
    // raw here and validated in `TryFrom<Wire>` / `validate`.
    #[serde(default)]
    extensions: BTreeMap<String, Vec<ExtEntryWire>>,
    // v16: sparse per-version overrides of the allowlisted settings, keyed by
    // version string like `extensions`. Additive: pre-v16 files omit it.
    #[serde(default)]
    version_settings: BTreeMap<String, BTreeMap<String, String>>,
    // v16: free-form per-version ini directives, keyed by version string.
    #[serde(default)]
    directives: BTreeMap<String, BTreeMap<String, String>>,
    // v20: per-version FPM pool settings, keyed by version string. Additive:
    // pre-v20 files omit it.
    #[serde(default)]
    pool: BTreeMap<String, BTreeMap<String, String>>,
    // v29: per-version bundled Xdebug settings, keyed by version string.
    // Additive: pre-v29 files omit it.
    #[serde(default)]
    xdebug: BTreeMap<String, XdebugWire>,
}

/// One `[php.xdebug."<ver>"]` table, kept as raw strings so a hand-edited typo
/// drops the entry in [`convert_xdebug`] instead of failing the load.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct XdebugWire {
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    modes: Vec<String>,
    #[serde(default)]
    start: String,
}

impl Default for PhpSectionWire {
    fn default() -> Self {
        Self {
            default: PhpSection::default().default.to_string(),
            settings: BTreeMap::new(),
            extensions: BTreeMap::new(),
            version_settings: BTreeMap::new(),
            directives: BTreeMap::new(),
            pool: BTreeMap::new(),
            xdebug: BTreeMap::new(),
        }
    }
}

/// One `[[php.extensions."<ver>"]]` table. `name` is optional on the wire and
/// defaults to the `.so` basename in `TryFrom` when absent (hand-edited configs
/// may omit it).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExtEntryWire {
    #[serde(default)]
    name: Option<String>,
    path: String,
    #[serde(default)]
    zend: bool,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct ParkedSectionWire {
    #[serde(default)]
    paths: BTreeSet<String>,
    // v31: optional `[parked.claims."<docroot>"]` tables; absent → empty.
    #[serde(default)]
    claims: BTreeMap<String, ParkedClaimWire>,
}

/// One `[parked.claims."<docroot>"]` table.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ParkedClaimWire {
    name: String,
    #[serde(default = "default_true")]
    url_synced: bool,
}

/// One `[services.<id>]` table. `enabled` defaults to `true` (a configured
/// instance is on unless explicitly disabled); `version`/`port` are unset until
/// pinned.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ServiceInstanceWire {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    port: Option<u16>,
    /// The optional second port (v44), absent for every older file.
    #[serde(default)]
    secondary_port: Option<u16>,
    #[serde(default)]
    site: Option<String>,
    /// `None` when the key is absent: the per-type default is applied during
    /// `Wire -> Config` conversion (single-instance engines default `true`,
    /// per-site app servers `false`), so an explicit `enabled` is preserved and
    /// a hand-edited reverb table without the field does not auto-start.
    #[serde(default)]
    enabled: Option<bool>,
    /// The optional `[services.<id>.overrides]` table (v22). Absent (empty) for
    /// every file written before it existed, and filtered leniently during
    /// conversion by [`convert_service_overrides`].
    #[serde(default)]
    overrides: BTreeMap<String, String>,
}

/// The `[mail]` table. Both keys default (off / 2525) so a config written before
/// v4 - which has no `[mail]` table at all - still deserialises.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MailSectionWire {
    #[serde(default = "default_mail_enabled")]
    enabled: bool,
    #[serde(default = "default_mail_port")]
    port: u16,
}

impl Default for MailSectionWire {
    fn default() -> Self {
        let m = MailSection::default();
        Self {
            enabled: m.enabled,
            port: m.port,
        }
    }
}

fn default_mail_enabled() -> bool {
    MailSection::default().enabled
}

fn default_mail_port() -> u16 {
    MailSection::default().port
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteWire {
    name: String,
    document_root: PathBuf,
    // Optional; absent in v1 `[[linked]]` tables → empty (serve document root).
    #[serde(default)]
    web_subpath: PathBuf,
    // Optional since v43; absent = the site follows `[php] default`.
    #[serde(default)]
    php: Option<String>,
    secure: bool,
    kind: yerd_core::SiteKind,
    // Optional; absent in configs written before this field existed.
    #[serde(default)]
    wp_auto_login: bool,
    #[serde(default)]
    wp_auto_login_user: Option<String>,
    // Optional per-site front-controller override; absent = auto. `default` is
    // mandatory (Wire is `deny_unknown_fields`): an auto site omits the key, as
    // does any pre-v12 config, so it must fill `None` rather than error.
    #[serde(default)]
    front_controller: Option<bool>,
}

/// One `[[overrides]]` table: a parked site's document-root `path` plus the
/// optional values to pin. `php` is kept raw (`Option<String>`) so a bad
/// version surfaces as [`ConfigError::Core`] via `PhpVersion::from_str` in
/// `TryFrom`, not a serde custom error.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct OverrideWire {
    path: String,
    #[serde(default)]
    php: Option<String>,
    #[serde(default)]
    secure: Option<bool>,
    #[serde(default)]
    web_root: Option<String>,
    #[serde(default)]
    wp_auto_login: Option<bool>,
    #[serde(default)]
    wp_auto_login_user: Option<String>,
    #[serde(default)]
    front_controller: Option<bool>,
}

fn default_tld_str() -> String {
    yerd_core::Tld::default().as_str().to_owned()
}

fn default_dns_port() -> u16 {
    crate::schema::DEFAULT_DNS_PORT
}

fn default_update_channel() -> String {
    crate::schema::DEFAULT_UPDATE_CHANNEL.to_owned()
}

fn default_symlink_protection() -> bool {
    crate::schema::DEFAULT_SYMLINK_PROTECTION
}

fn default_mcp_enabled() -> bool {
    crate::schema::DEFAULT_MCP_ENABLED
}

fn default_lan_enabled() -> bool {
    crate::schema::DEFAULT_LAN_ENABLED
}

fn default_lan_setup_port() -> u16 {
    crate::schema::DEFAULT_LAN_SETUP_PORT
}

pub(crate) fn parse_toml(s: &str) -> Result<Config, ConfigError> {
    let mut value: toml::Value = toml::from_str(s)?;
    let found = crate::migrate::read_version(&value)?;
    if found > crate::CURRENT_VERSION {
        return Err(ConfigError::UnsupportedVersion {
            found,
            current: crate::CURRENT_VERSION,
        });
    }
    if found < crate::CURRENT_VERSION {
        crate::migrate::up(&mut value, found)?;
    }
    let wire: Wire = value.try_into()?;
    let cfg = Config::try_from(wire)?;
    validate(&cfg)?;
    Ok(cfg)
}

impl TryFrom<Wire> for Config {
    type Error = ConfigError;

    #[allow(clippy::too_many_lines)]
    fn try_from(w: Wire) -> Result<Self, ConfigError> {
        if w.version != crate::CURRENT_VERSION {
            return Err(ConfigError::UnsupportedVersion {
                found: w.version,
                current: crate::CURRENT_VERSION,
            });
        }
        let tld = yerd_core::Tld::new(&w.tld)?;
        let php = PhpSection {
            default: yerd_core::PhpVersion::from_str(&w.php.default)?,
            settings: w.php.settings,
            extensions: convert_extensions(w.php.extensions)?,
            version_settings: convert_version_settings(w.php.version_settings)?,
            directives: convert_directives(w.php.directives)?,
            pool: convert_pool(w.php.pool)?,
            xdebug: convert_xdebug(w.php.xdebug)?,
        };
        let ports = Ports {
            http: w.ports.http,
            https: w.ports.https,
            fallback_http: w.ports.fallback_http,
            fallback_https: w.ports.fallback_https,
        };
        let parked = ParkedSection {
            paths: w.parked.paths,
            claims: convert_parked_claims(w.parked.claims),
        };
        let mut overrides = BTreeMap::new();
        for o in w.overrides {
            let php = o
                .php
                .map(|s| yerd_core::PhpVersion::from_str(&s))
                .transpose()?;
            overrides.insert(
                o.path,
                crate::schema::SiteOverride {
                    php,
                    secure: o.secure,
                    web_root: o.web_root,
                    wp_auto_login: o.wp_auto_login,
                    wp_auto_login_user: o.wp_auto_login_user,
                    front_controller: o.front_controller,
                },
            );
        }
        let services = ServicesSection {
            instances: w
                .services
                .into_iter()
                .map(|(name, inst)| {
                    let enabled = inst
                        .enabled
                        .unwrap_or_else(|| default_autostart_for_key(&name));
                    let overrides = convert_service_overrides(&name, inst.overrides);
                    (
                        name,
                        ServiceInstance {
                            version: inst.version,
                            port: inst.port,
                            secondary_port: inst.secondary_port,
                            site: inst.site,
                            enabled,
                            overrides,
                        },
                    )
                })
                .collect(),
        };
        let linked = convert_linked(w.linked, php.default)?;
        let mail = MailSection {
            enabled: w.mail.enabled,
            port: w.mail.port,
        };
        let dumps = DumpsSection {
            enabled: w.dumps.enabled,
            port: w.dumps.port,
            persist: w.dumps.persist,
            features: w.dumps.features,
        };
        let tunnel = crate::schema::TunnelSection {
            named: w.tunnel.named,
            sites: w.tunnel.sites,
            passwords: w.tunnel.passwords,
            default_provider: w.tunnel.default_provider,
            ngrok: crate::schema::NgrokSettings {
                authtoken: w.tunnel.ngrok.authtoken,
                domain: w.tunnel.ngrok.domain,
            },
        };
        let groups = crate::schema::GroupsSection {
            order: w.groups.order,
            members: w.groups.members,
        };
        let domains = crate::schema::DomainsSection {
            linked: convert_domain_deltas(w.domains.linked)?,
            parked: convert_domain_deltas(w.domains.parked)?,
            proxy: convert_domain_deltas(w.domains.proxy)?,
        };
        let proxies = convert_proxies(w.proxies)?;
        let proxy_rules = crate::schema::ProxyRulesSection {
            linked: convert_proxy_rules(w.proxy_rules.linked)?,
            parked: convert_proxy_rules(w.proxy_rules.parked)?,
        };
        let route_rules = crate::schema::RouteRulesSection {
            linked: convert_route_rules(w.route_rules.linked)?,
            parked: convert_route_rules(w.route_rules.parked)?,
        };
        let response_headers = crate::schema::ResponseHeadersSection {
            linked: convert_response_headers(w.response_headers.linked)?,
            parked: convert_response_headers(w.response_headers.parked)?,
            proxy: convert_response_headers(w.response_headers.proxy)?,
        };
        let network = convert_network(w.network)?;
        let site_processes = crate::schema::SiteProcessesSection {
            linked: convert_site_processes(w.site_processes.linked)?,
            parked: convert_site_processes(w.site_processes.parked)?,
        };
        Ok(Config {
            version: crate::CURRENT_VERSION,
            tld,
            dns_port: w.dns_port,
            update_channel: w.update_channel,
            symlink_protection: w.symlink_protection,
            mcp_enabled: w.mcp_enabled,
            lan_enabled: w.lan_enabled,
            lan_setup_port: w.lan_setup_port,
            language: w.language,
            db_snapshot_keep: w.db_snapshot_keep,
            ports,
            php,
            node: crate::NodeSection {
                default: w.node.default,
                sites: w.node.sites,
            },
            parked,
            linked,
            overrides,
            services,
            mail,
            dumps,
            tunnel,
            groups,
            domains,
            proxies,
            proxy_rules,
            route_rules,
            response_headers,
            network,
            favourites: crate::schema::FavouritesSection {
                sites: w
                    .favourites
                    .sites
                    .into_iter()
                    .map(|name| name.trim().to_ascii_lowercase())
                    .filter(|name| !name.is_empty())
                    .collect(),
            },
            added: crate::schema::AddedSection {
                linked: w.added.linked,
                parked: w.added.parked,
                baseline_pending: w.added.baseline_pending,
            },
            insights: crate::schema::InsightsSection {
                sites: w
                    .insights
                    .sites
                    .into_iter()
                    .map(|name| name.trim().to_ascii_lowercase())
                    .filter(|name| !name.is_empty())
                    .collect(),
                thresholds: crate::schema::InsightsThresholds {
                    n_plus_one_min: w.insights.thresholds.n_plus_one_min,
                    duplicate_min: w.insights.thresholds.duplicate_min,
                    slow_query_ms: w.insights.thresholds.slow_query_ms,
                    large_read_rows: w.insights.thresholds.large_read_rows,
                    max_queries: w.insights.thresholds.max_queries,
                },
            },
            site_processes,
            site_process_defaults: w.site_process_defaults.into(),
            laravel_rust: crate::schema::LaravelRustSection {
                linked: w.laravel_rust.linked,
                parked: w.laravel_rust.parked,
            },
            laravel_go: crate::schema::LaravelRustSection {
                linked: w.laravel_go.linked,
                parked: w.laravel_go.parked,
            },
            web_tools: crate::schema::WebToolsSection {
                adminer: w.web_tools.adminer.try_into()?,
            },
            lan_ports: crate::schema::LanPortsSection {
                linked: w.lan_ports.linked,
                parked: w.lan_ports.parked,
            },
            external_apps: w.external_apps.into(),
            worktree_location: w.worktree_location,
            scanned_repos: w.scanned_repos,
            worktrees: w
                .worktrees
                .into_iter()
                .map(|(path, entry)| Ok((path, entry.try_into()?)))
                .collect::<Result<_, ConfigError>>()?,
            worktree_databases: w.worktree_databases.into_iter().map(Into::into).collect(),
        })
    }
}

/// Convert a `[site_processes.*]` wire map into validated entries. A bad
/// definition or a duplicate name surfaces as [`ConfigError::Core`].
fn convert_site_processes(
    wire: BTreeMap<String, SiteProcessesEntryWire>,
) -> Result<BTreeMap<String, crate::schema::SiteProcessesConfigEntry>, ConfigError> {
    wire.into_iter()
        .map(|(key, entry)| {
            let processes = entry
                .processes
                .into_iter()
                .map(SiteProcessWire::into_process)
                .collect::<Result<Vec<_>, _>>()?;
            let set = yerd_core::site_process::SiteProcessSet::new(
                entry.idle_timeout,
                entry.wake_on_shared,
                processes,
            )?;
            Ok((
                key,
                crate::schema::SiteProcessesConfigEntry {
                    set,
                    project_trust: entry.project_trust,
                },
            ))
        })
        .collect()
}

/// Convert the `[network]` wire table. A bad proxy URL surfaces as
/// [`ConfigError::Core`] without echoing the URL.
fn convert_network(w: NetworkSectionWire) -> Result<crate::NetworkSection, ConfigError> {
    let parse = |s: Option<String>| {
        s.filter(|v| !v.trim().is_empty())
            .map(|v| yerd_core::network::ProxyUrl::parse(&v))
            .transpose()
    };
    Ok(crate::NetworkSection {
        mode: w.mode,
        http_proxy: parse(w.http_proxy)?,
        https_proxy: parse(w.https_proxy)?,
        no_proxy: yerd_core::network::normalize_bypass_entries(&w.no_proxy),
    })
}

/// Convert `[[proxies]]` wire tables into validated [`yerd_core::ProxySite`]s.
/// A bad name or URL surfaces as [`ConfigError::Core`].
fn convert_proxies(wire: Vec<ProxyWire>) -> Result<Vec<yerd_core::ProxySite>, ConfigError> {
    wire.into_iter()
        .map(|p| {
            let target = yerd_core::UpstreamTarget::from_url_str(&p.target)?;
            let mut proxy = yerd_core::ProxySite::new(&p.name, target)?;
            proxy.set_secure(p.secure);
            Ok(proxy)
        })
        .collect()
}

/// Convert a `[proxy_rules.*]` wire map into validated [`yerd_core::ProxyRule`]
/// lists. A bad prefix or URL surfaces as [`ConfigError::Core`].
fn convert_proxy_rules(
    wire: BTreeMap<String, Vec<ProxyRuleWire>>,
) -> Result<BTreeMap<String, Vec<yerd_core::ProxyRule>>, ConfigError> {
    wire.into_iter()
        .map(|(key, rules)| {
            let rules = rules
                .into_iter()
                .map(|r| {
                    let target = yerd_core::UpstreamTarget::from_url_str(&r.target)?;
                    Ok(yerd_core::ProxyRule::new(&r.prefix, target)?)
                })
                .collect::<Result<Vec<_>, ConfigError>>()?;
            Ok((key, rules))
        })
        .collect()
}

/// Convert a `[route_rules.*]` wire map into validated [`yerd_core::RouteRule`]
/// lists. A bad prefix or target surfaces as [`ConfigError::Core`].
fn convert_route_rules(
    wire: BTreeMap<String, Vec<RouteRuleWire>>,
) -> Result<BTreeMap<String, Vec<yerd_core::RouteRule>>, ConfigError> {
    wire.into_iter()
        .map(|(key, rules)| {
            let rules = rules
                .into_iter()
                .map(|r| Ok(yerd_core::RouteRule::new(&r.prefix, &r.target)?))
                .collect::<Result<Vec<_>, ConfigError>>()?;
            Ok((key, rules))
        })
        .collect()
}

/// Convert a `[response_headers.*]` wire map into validated
/// [`yerd_core::ResponseHeader`] lists. A bad name or value surfaces as
/// [`ConfigError::Core`].
fn convert_response_headers(
    wire: BTreeMap<String, Vec<ResponseHeaderWire>>,
) -> Result<BTreeMap<String, Vec<yerd_core::ResponseHeader>>, ConfigError> {
    wire.into_iter()
        .map(|(key, headers)| {
            let headers = headers
                .into_iter()
                .map(|h| Ok(yerd_core::ResponseHeader::new(&h.name, &h.value)?))
                .collect::<Result<Vec<_>, ConfigError>>()?;
            Ok((key, headers))
        })
        .collect()
}

fn default_true() -> bool {
    true
}

/// Convert the raw `[parked.claims]` map, dropping any entry with an empty key
/// or a name that is not a valid site name. Claims are daemon-maintained state
/// rebuilt after every scan, so a bad entry is discarded rather than failing
/// the whole config.
fn convert_parked_claims(
    wire: BTreeMap<String, ParkedClaimWire>,
) -> BTreeMap<String, crate::schema::ParkedClaim> {
    wire.into_iter()
        .filter(|(doc_root, claim)| {
            !doc_root.is_empty()
                && yerd_core::normalize_site_name(&claim.name).as_deref()
                    == Some(claim.name.as_str())
        })
        .map(|(doc_root, claim)| {
            (
                doc_root,
                crate::schema::ParkedClaim {
                    name: claim.name,
                    url_synced: claim.url_synced,
                },
            )
        })
        .collect()
}

/// Convert a raw `[domains.*]` delta map into typed [`crate::schema::DomainDelta`]
/// values, validating each sub-part into a [`yerd_core::Domain`] (a bad sub-part
/// surfaces as [`ConfigError::Core`]).
fn convert_domain_deltas(
    wire: BTreeMap<String, DomainDeltaWire>,
) -> Result<BTreeMap<String, crate::schema::DomainDelta>, ConfigError> {
    let mut out = BTreeMap::new();
    for (key, delta) in wire {
        let added = parse_domain_list(delta.added)?;
        let suppressed = parse_domain_list(delta.suppressed)?;
        let primary = delta
            .primary
            .map(|s| yerd_core::Domain::parse_subpart(&s))
            .transpose()?;
        out.insert(
            key,
            crate::schema::DomainDelta {
                added,
                suppressed,
                primary,
            },
        );
    }
    Ok(out)
}

fn parse_domain_list(subs: Vec<String>) -> Result<Vec<yerd_core::Domain>, ConfigError> {
    subs.into_iter()
        .map(|s| yerd_core::Domain::parse_subpart(&s).map_err(ConfigError::from))
        .collect()
}

/// Rebuild the `linked` site list from its wire mirror, surfacing a bad
/// `PhpVersion` or `Site` name as [`ConfigError::Core`]. An entry without
/// `php` is unpinned and gets `default_php`.
fn convert_linked(
    wire: Vec<SiteWire>,
    default_php: yerd_core::PhpVersion,
) -> Result<Vec<yerd_core::Site>, ConfigError> {
    let mut linked = Vec::with_capacity(wire.len());
    for sw in wire {
        let php_v = match &sw.php {
            Some(raw) => yerd_core::PhpVersion::from_str(raw)?,
            None => default_php,
        };
        let mut s = match sw.kind {
            yerd_core::SiteKind::Linked => {
                yerd_core::Site::linked(&sw.name, sw.document_root, php_v)?
            }
            yerd_core::SiteKind::Parked => {
                yerd_core::Site::parked(&sw.name, sw.document_root, php_v)?
            }
        };
        s.set_secure(sw.secure);
        s.set_web_subpath(sw.web_subpath);
        s.set_wp_auto_login(sw.wp_auto_login);
        s.set_wp_auto_login_user(sw.wp_auto_login_user);
        s.set_front_controller(sw.front_controller);
        s.set_php_pinned(sw.php.is_some());
        linked.push(s);
    }
    Ok(linked)
}

/// Convert the raw wire extensions map (string version keys, optional names)
/// into the typed [`PhpSection::extensions`] shape. A bad version key surfaces as
/// [`ConfigError::Core`] via `PhpVersion::from_str`; an absent name defaults to
/// the `.so` basename.
fn convert_extensions(
    wire: BTreeMap<String, Vec<ExtEntryWire>>,
) -> Result<BTreeMap<yerd_core::PhpVersion, Vec<crate::schema::ExtEntry>>, ConfigError> {
    let mut out = BTreeMap::new();
    for (ver, entries) in wire {
        let v = yerd_core::PhpVersion::from_str(&ver)?;
        let converted = entries
            .into_iter()
            .map(|e| {
                let name = e
                    .name
                    .or_else(|| yerd_core::php_extensions::default_name_from_path(&e.path))
                    .unwrap_or_default();
                crate::schema::ExtEntry {
                    name,
                    path: e.path,
                    zend: e.zend,
                }
            })
            .collect();
        out.insert(v, converted);
    }
    Ok(out)
}

/// Convert the raw wire per-version settings map into the typed
/// [`PhpSection::version_settings`] shape. A bad version key surfaces as
/// [`ConfigError::Core`] (matching `convert_extensions`), but individual
/// entries are filtered **leniently**: an unsupported name or invalid value -
/// e.g. from a hand-edit - is dropped rather than failing the load, so a bad
/// entry can never stop the daemon. Strictness lives at set time (CLI/daemon).
fn convert_version_settings(
    wire: BTreeMap<String, BTreeMap<String, String>>,
) -> Result<BTreeMap<yerd_core::PhpVersion, BTreeMap<String, String>>, ConfigError> {
    let mut out = BTreeMap::new();
    for (ver, entries) in wire {
        let v = yerd_core::PhpVersion::from_str(&ver)?;
        let kept: BTreeMap<String, String> = entries
            .into_iter()
            .filter(|(k, val)| yerd_core::php_settings::validate_value(k, val).is_ok())
            .collect();
        if !kept.is_empty() {
            out.insert(v, kept);
        }
    }
    Ok(out)
}

/// Convert the raw wire per-version directives map into the typed
/// [`PhpSection::directives`] shape. Same policy as
/// [`convert_version_settings`]: a bad version key errors, while an entry with
/// an invalid or reserved name, or an invalid value, is dropped leniently.
fn convert_directives(
    wire: BTreeMap<String, BTreeMap<String, String>>,
) -> Result<BTreeMap<yerd_core::PhpVersion, BTreeMap<String, String>>, ConfigError> {
    use yerd_core::php_directives;
    let mut out = BTreeMap::new();
    for (ver, entries) in wire {
        let v = yerd_core::PhpVersion::from_str(&ver)?;
        let kept: BTreeMap<String, String> = entries
            .into_iter()
            .filter(|(k, val)| {
                php_directives::validate_name(k).is_ok()
                    && php_directives::validate_value(val).is_ok()
                    && php_directives::reserved(k).is_none()
            })
            .collect();
        if !kept.is_empty() {
            out.insert(v, kept);
        }
    }
    Ok(out)
}

/// Convert the raw wire per-version pool map into the typed
/// [`PhpSection::pool`] shape. Same policy as [`convert_directives`]: a bad
/// version key errors, while an entry whose name is not a pool setting Yerd
/// exposes, or whose value is out of range, is dropped leniently.
fn convert_pool(
    wire: BTreeMap<String, BTreeMap<String, String>>,
) -> Result<BTreeMap<yerd_core::PhpVersion, BTreeMap<String, String>>, ConfigError> {
    use yerd_core::php_pool;
    let mut out = BTreeMap::new();
    for (ver, entries) in wire {
        let v = yerd_core::PhpVersion::from_str(&ver)?;
        let kept: BTreeMap<String, String> = entries
            .into_iter()
            .filter(|(k, val)| {
                php_pool::validate_name(k).is_ok() && php_pool::validate_value(val).is_ok()
            })
            .collect();
        if !kept.is_empty() {
            out.insert(v, kept);
        }
    }
    Ok(out)
}

/// Convert the raw wire per-version Xdebug map into the typed
/// [`PhpSection::xdebug`] shape. A bad version key errors, as in
/// [`convert_pool`]. An entry is dropped leniently when it names a legacy
/// version, when a mode or the start is missing or unparseable, or when the
/// mode list is empty. An entry equal to the default is dropped too, matching
/// the serializer, which never writes one, so the loaded map only ever holds
/// real overrides.
fn convert_xdebug(
    wire: BTreeMap<String, XdebugWire>,
) -> Result<BTreeMap<yerd_core::PhpVersion, yerd_core::XdebugSettings>, ConfigError> {
    use yerd_core::php_xdebug;
    let mut out = BTreeMap::new();
    for (ver, entry) in wire {
        let v = yerd_core::PhpVersion::from_str(&ver)?;
        if v.is_legacy() {
            continue;
        }
        let modes: Result<Vec<yerd_core::XdebugMode>, _> =
            entry.modes.iter().map(|m| m.parse()).collect();
        let (Ok(modes), Ok(start)) = (modes, entry.start.parse::<yerd_core::XdebugStart>()) else {
            continue;
        };
        let mut settings = yerd_core::XdebugSettings {
            enabled: entry.enabled,
            modes,
            start,
        };
        settings.normalize();
        if php_xdebug::validate(&settings).is_ok()
            && settings != yerd_core::XdebugSettings::default()
        {
            out.insert(v, settings);
        }
    }
    Ok(out)
}

/// Filter one instance's raw wire overrides into the typed
/// [`ServiceInstance::overrides`] shape. Same lenient policy as
/// [`convert_directives`], keyed by dialect instead of PHP version: the
/// instance's type part decides the dialect, and an entry with an invalid or
/// reserved name, or an invalid value, is dropped rather than failing the load.
/// A type that accepts no overrides at all (Meilisearch, Reverb, or an unknown
/// id) keeps none, so a hand-edited table there is inert instead of fatal.
///
/// Strictness lives at set time in the daemon, which refuses the same entries
/// with the hint naming the typed path that manages them.
fn convert_service_overrides(
    key: &str,
    wire: BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    use yerd_core::service_directives;
    let (ty, _) = split_wire_id(key);
    let Some(dialect) = service_directives::dialect_for(ty) else {
        return BTreeMap::new();
    };
    wire.into_iter()
        .filter(|(k, val)| {
            service_directives::validate_name(k).is_ok()
                && service_directives::validate_value(dialect, val).is_ok()
                && service_directives::reserved(dialect, k).is_none()
        })
        .collect()
}

pub(crate) fn validate(c: &Config) -> Result<(), ConfigError> {
    let valid_node = |value: &str| yerd_core::node::numeric_selector(value).is_ok();
    if c.node.default.as_deref().is_some_and(|v| !valid_node(v))
        || c.node.sites.iter().any(|(root, version)| {
            !std::path::Path::new(root).is_absolute() || !valid_node(version)
        })
    {
        return Err(ve(ValidateErrorReason::InvalidNodeSelection));
    }
    validate_ports(c)?;
    validate_unique_linked(c)?;
    validate_nonempty_paths(c)?;
    validate_web_roots(c)?;
    validate_known_services(c)?;
    validate_php_settings(c)?;
    validate_php_extensions(c)?;
    validate_update_channel(c)?;
    validate_tunnel(c)?;
    validate_groups(c)?;
    validate_domains(c)?;
    validate_proxies(c)?;
    validate_route_rules(c)?;
    validate_response_headers(c)?;
    if !c.insights.thresholds.is_valid() {
        return Err(ve(ValidateErrorReason::InsightsThresholdInvalid));
    }
    validate_site_processes(c)?;
    validate_laravel_rust(c)?;
    validate_lan_ports(c)?;
    validate_external_apps(c)?;
    validate_worktrees(c)?;
    c.site_process_defaults.validate()?;
    if c.web_tools
        .adminer
        .domain
        .as_ref()
        .is_some_and(yerd_core::Domain::is_wildcard)
    {
        return Err(ve(ValidateErrorReason::WebToolWildcardDomain));
    }
    if c.network.mode == yerd_core::network::OutboundProxyMode::Manual
        && c.network.http_proxy.is_none()
        && c.network.https_proxy.is_none()
    {
        return Err(ve(ValidateErrorReason::ManualProxyMissingUrl));
    }
    Ok(())
}

/// `[[proxies]]` / `[proxy_rules]` invariants visible to this pure crate: proxy
/// names are unique among proxies and don't collide with a linked site; each
/// site's rule prefixes are unique; and no target points at a `.tld` host (a
/// routing loop into Yerd). Name/URL *shape* is already enforced by
/// `ProxySite::new` / `UpstreamTarget::from_url_str` during wire conversion.
///
/// Every `[proxy_rules.linked.<name>]` key must match a `[[linked]]` site by its
/// normalized name (so a typo'd or mis-cased key that would silently never apply
/// is rejected at load). Parked rules key by document-root and can't be checked
/// here (parked sites are directory-derived), matching `[domains]`.
///
/// The `.tld`-host loop guard is enforced here so a hand-edited config can't slip
/// that self-forwarding target past load. The loopback-on-own-*port* loop is the
/// daemon's job (it needs the actively bound port, a runtime fact invisible
/// here), as are collisions with **parked** sites - mirroring `[domains]`/`[tunnel]`.
fn validate_proxies(c: &Config) -> Result<(), ConfigError> {
    let dotted_tld = format!(".{}", c.tld.as_str());
    let targets_loop = |t: &yerd_core::UpstreamTarget| {
        t.host() == c.tld.as_str() || t.host().ends_with(&dotted_tld)
    };

    let linked_names: BTreeSet<&str> = c.linked.iter().map(yerd_core::Site::name).collect();
    let mut seen_proxy: BTreeSet<&str> = BTreeSet::new();
    for p in &c.proxies {
        if linked_names.contains(p.name()) || !seen_proxy.insert(p.name()) {
            return Err(ve(ValidateErrorReason::ProxyNameCollision));
        }
        if targets_loop(p.target()) {
            return Err(ve(ValidateErrorReason::ProxyTargetLoop));
        }
    }

    for (site, rules) in &c.proxy_rules.linked {
        if !linked_names.contains(site.as_str()) {
            return Err(ve(ValidateErrorReason::ProxyRuleUnknownSite));
        }
        validate_rule_set(rules, &targets_loop)?;
    }
    for rules in c.proxy_rules.parked.values() {
        validate_rule_set(rules, &targets_loop)?;
    }
    Ok(())
}

/// Linked `[route_rules]` keys must name a `[[linked]]` site, and each site's
/// prefixes must be unique. Parked rules key by document-root and can't be
/// checked here, exactly as for `[proxy_rules]` and `[domains]`.
///
/// There is no target-loop guard: a routing rule's target is a path under the
/// site's own served root, not a URL, so it cannot forward anywhere. Containment
/// is enforced at construction and re-checked against the real filesystem on
/// every request.
fn validate_route_rules(c: &Config) -> Result<(), ConfigError> {
    let linked_names: BTreeSet<&str> = c.linked.iter().map(yerd_core::Site::name).collect();
    for (site, rules) in &c.route_rules.linked {
        if !linked_names.contains(site.as_str()) {
            return Err(ve(ValidateErrorReason::RouteRuleUnknownSite));
        }
        validate_route_rule_set(rules)?;
    }
    for rules in c.route_rules.parked.values() {
        validate_route_rule_set(rules)?;
    }
    Ok(())
}

/// Linked `[site_processes]` keys must name a `[[linked]]` site. Parked entries
/// key by document-root and can't be checked here, exactly as for
/// `[route_rules]`. Per-definition rules are enforced at construction.
fn validate_site_processes(c: &Config) -> Result<(), ConfigError> {
    let linked_names: BTreeSet<&str> = c.linked.iter().map(yerd_core::Site::name).collect();
    if c.site_processes
        .linked
        .keys()
        .any(|site| !linked_names.contains(site.as_str()))
    {
        return Err(ve(ValidateErrorReason::SiteProcessUnknownSite));
    }
    Ok(())
}

/// `[laravel_rust]` and `[laravel_go]` ports are non-zero and unique across
/// all four maps, and linked keys name a `[[linked]]` site. Parked keys are
/// document roots and can't be checked here, exactly as for
/// `[site_processes]`. The Rust table is checked first, so a Go port that
/// collides with any other app port reports
/// [`ValidateErrorReason::LaravelGoDuplicatePort`].
fn validate_laravel_rust(c: &Config) -> Result<(), ConfigError> {
    let linked_names: BTreeSet<&str> = c.linked.iter().map(yerd_core::Site::name).collect();
    let mut seen: BTreeSet<u16> = BTreeSet::new();
    let tables = [
        (
            &c.laravel_rust,
            ValidateErrorReason::LaravelRustUnknownSite,
            ValidateErrorReason::LaravelRustPortZero,
            ValidateErrorReason::LaravelRustDuplicatePort,
        ),
        (
            &c.laravel_go,
            ValidateErrorReason::LaravelGoUnknownSite,
            ValidateErrorReason::LaravelGoPortZero,
            ValidateErrorReason::LaravelGoDuplicatePort,
        ),
    ];
    for (section, unknown, zero, duplicate) in tables {
        if section
            .linked
            .keys()
            .any(|site| !linked_names.contains(site.as_str()))
        {
            return Err(ve(unknown));
        }
        for port in section.linked.values().chain(section.parked.values()) {
            if *port == 0 {
                return Err(ve(zero));
            }
            if !seen.insert(*port) {
                return Err(ve(duplicate));
            }
        }
    }
    Ok(())
}

/// `[external_apps]`: every stored choice has a valid shape. Site keys are not
/// checked against live sites, matching `[favourites]`. The error names the
/// slot, such as `external_apps.editor` or `external_apps.site_editors.blog`.
fn validate_external_apps(c: &Config) -> Result<(), ConfigError> {
    let prefs = &c.external_apps;
    let globals = [("editor", &prefs.editor), ("terminal", &prefs.terminal)]
        .into_iter()
        .filter_map(|(slot, choice)| Some((format!("external_apps.{slot}"), choice.as_ref()?)));
    let sites = prefs
        .site_editors
        .iter()
        .map(|(site, choice)| (format!("external_apps.site_editors.{site}"), choice));
    globals
        .chain(sites)
        .try_for_each(|(slot, choice)| match choice.validate() {
            Ok(()) => Ok(()),
            Err(yerd_core::CoreError::InvalidAppChoice { reason, .. }) => {
                Err(ConfigError::InvalidExternalApp { slot, reason })
            }
            Err(other) => Err(ConfigError::Core(other)),
        })
}

/// Worktree paths are absolute, a worktree's domain is exact, and each created
/// database is recorded once. Sites and repositories are not checked: a
/// worktree outlives its parent site.
fn validate_worktrees(c: &Config) -> Result<(), ConfigError> {
    let paths = c
        .scanned_repos
        .iter()
        .chain(c.worktrees.iter().flat_map(|(path, e)| [path, &e.repo]))
        .chain(c.worktree_databases.iter().map(|d| &d.repo));
    for path in paths {
        if !std::path::Path::new(path).is_absolute() {
            return Err(ve(ValidateErrorReason::WorktreePathNotAbsolute));
        }
    }
    if c.worktrees.values().any(|e| e.domain.is_wildcard()) {
        return Err(ve(ValidateErrorReason::WorktreeWildcardDomain));
    }
    let mut seen = BTreeSet::new();
    for record in &c.worktree_databases {
        if record.database.service.is_empty() || record.database.name.is_empty() {
            return Err(ve(ValidateErrorReason::WorktreeDatabaseUnnamed));
        }
        if !seen.insert(&record.database) {
            return Err(ve(ValidateErrorReason::WorktreeDatabaseDuplicate));
        }
    }
    Ok(())
}

/// `[lan_ports]`: linked keys name a `[[linked]]` site, every port is
/// unprivileged (the daemon binds it itself, without elevation) and used once,
/// and no port is one Yerd already listens on for something else: the web,
/// DNS, remote-setup, mail and dumps ports, a service's explicit port, or a
/// Laravel Rust or Laravel Go app port. Service default ports live in the
/// daemon's registry, so the daemon's allocator covers those.
fn validate_lan_ports(c: &Config) -> Result<(), ConfigError> {
    let linked_names: BTreeSet<&str> = c.linked.iter().map(yerd_core::Site::name).collect();
    if c.lan_ports
        .linked
        .keys()
        .any(|site| !linked_names.contains(site.as_str()))
    {
        return Err(ve(ValidateErrorReason::LanPortUnknownSite));
    }
    let taken: BTreeSet<u16> = [
        c.ports.http,
        c.ports.https,
        c.ports.fallback_http,
        c.ports.fallback_https,
        c.dns_port,
        c.lan_setup_port,
        c.mail.port,
        c.dumps.port,
    ]
    .into_iter()
    .chain(c.services.instances.values().filter_map(|i| i.port))
    .chain(c.laravel_rust.linked.values().copied())
    .chain(c.laravel_rust.parked.values().copied())
    .chain(c.laravel_go.linked.values().copied())
    .chain(c.laravel_go.parked.values().copied())
    .collect();
    let mut seen: BTreeSet<u16> = BTreeSet::new();
    for port in c.lan_ports.ports() {
        if port < crate::schema::FIRST_UNPRIVILEGED_PORT {
            return Err(ve(ValidateErrorReason::LanPortPrivileged));
        }
        if !seen.insert(port) {
            return Err(ve(ValidateErrorReason::LanPortDuplicate));
        }
        if taken.contains(&port) {
            return Err(ve(ValidateErrorReason::LanPortConflict));
        }
    }
    Ok(())
}

/// Prefix uniqueness within one site's routing rules, so the longest-prefix
/// match can never face a tie.
fn validate_route_rule_set(rules: &[yerd_core::RouteRule]) -> Result<(), ConfigError> {
    let mut seen_prefix: BTreeSet<&str> = BTreeSet::new();
    for r in rules {
        if !seen_prefix.insert(r.prefix()) {
            return Err(ve(ValidateErrorReason::RouteRuleDuplicatePrefix));
        }
    }
    Ok(())
}

/// Linked `[response_headers]` keys must name a `[[linked]]` site, and each
/// site's or proxy's header names must be unique ignoring ASCII case. Parked
/// headers key by document-root and can't be checked here, exactly as for
/// `[route_rules]`. Proxy keys naming no current proxy are tolerated, as
/// `[domains.proxy]` tolerates them: the daemon neither routes nor lists them.
fn validate_response_headers(c: &Config) -> Result<(), ConfigError> {
    let linked_names: BTreeSet<&str> = c.linked.iter().map(yerd_core::Site::name).collect();
    for (site, headers) in &c.response_headers.linked {
        if !linked_names.contains(site.as_str()) {
            return Err(ve(ValidateErrorReason::ResponseHeaderUnknownSite));
        }
        validate_response_header_set(headers)?;
    }
    for headers in c
        .response_headers
        .parked
        .values()
        .chain(c.response_headers.proxy.values())
    {
        validate_response_header_set(headers)?;
    }
    Ok(())
}

fn validate_response_header_set(headers: &[yerd_core::ResponseHeader]) -> Result<(), ConfigError> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for h in headers {
        if !seen.insert(h.name().to_ascii_lowercase()) {
            return Err(ve(ValidateErrorReason::ResponseHeaderDuplicateName));
        }
    }
    Ok(())
}

/// Per-site rule-list invariants shared by linked and parked rules: prefixes are
/// unique within the site, and no target loops back into Yerd.
fn validate_rule_set(
    rules: &[yerd_core::ProxyRule],
    targets_loop: &impl Fn(&yerd_core::UpstreamTarget) -> bool,
) -> Result<(), ConfigError> {
    let mut seen_prefix: BTreeSet<&str> = BTreeSet::new();
    for r in rules {
        if !seen_prefix.insert(r.prefix()) {
            return Err(ve(ValidateErrorReason::ProxyRuleDuplicatePrefix));
        }
        if targets_loop(r.target()) {
            return Err(ve(ValidateErrorReason::ProxyTargetLoop));
        }
    }
    Ok(())
}

/// Every `[php.extensions]` entry must have a name and path that pass the pure
/// `yerd_core::php_extensions` boundary (absolute, `.so`, no ini/`-d` injection
/// characters), and names must be unique within a version (the name is the
/// remove handle).
fn validate_php_extensions(c: &Config) -> Result<(), ConfigError> {
    for entries in c.php.extensions.values() {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for e in entries {
            if yerd_core::php_extensions::validate_entry(&e.name, &e.path, e.zend).is_err() {
                return Err(ve(ValidateErrorReason::InvalidPhpExtension));
            }
            if !seen.insert(e.name.as_str()) {
                return Err(ve(ValidateErrorReason::DuplicateExtensionName));
            }
        }
    }
    Ok(())
}

/// `[domains]` **structural** invariants only. Each delta's `added` has no
/// duplicates, `added ∩ suppressed = ∅`, and any `primary` is exact (not a
/// wildcard). Domain *shape* is already enforced by `Domain::parse_subpart`
/// during wire conversion. Default-relative invariants (`suppressed ⊆ default`,
/// cross-site uniqueness) are **not** checked here: this crate is pure and cannot
/// see parked sites on disk to derive their names/apex, so those are the daemon's
/// job (mirroring how docroot-keyed `[[overrides]]` are not name-validated here).
///
/// Keys naming no current site or proxy are tolerated rather than rejected, as
/// `[domains.linked]` already tolerates them: a stale delta is inert, and the
/// daemon prunes it when the site or proxy goes away.
fn validate_domains(c: &Config) -> Result<(), ConfigError> {
    for delta in c
        .domains
        .linked
        .values()
        .chain(c.domains.parked.values())
        .chain(c.domains.proxy.values())
    {
        validate_domain_delta(delta)?;
    }
    Ok(())
}

fn validate_domain_delta(delta: &crate::schema::DomainDelta) -> Result<(), ConfigError> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for d in &delta.added {
        if !seen.insert(d.as_str()) {
            return Err(ve(ValidateErrorReason::DomainAddedDuplicate));
        }
    }
    if delta.suppressed.iter().any(|s| seen.contains(s.as_str())) {
        return Err(ve(ValidateErrorReason::DomainAddedSuppressedOverlap));
    }
    if delta
        .primary
        .as_ref()
        .is_some_and(yerd_core::Domain::is_wildcard)
    {
        return Err(ve(ValidateErrorReason::DomainPrimaryWildcard));
    }
    Ok(())
}

/// `[groups]` invariants: every group name in `order` is non-empty, not the
/// reserved `Unallocated` (ASCII-case-insensitive - that name is the GUI's
/// synthetic ungrouped bucket), and unique ASCII-case-insensitively; every
/// `members` value references a group present in `order`. Group identity is
/// ASCII-case-insensitive throughout (matching the daemon's create/delete/assign
/// mutations), so the membership check folds case too - otherwise a hand-edited
/// `order = ["Blog"]` with `members.api = "blog"` would fail-closed the whole
/// config load over a purely cosmetic casing mismatch. Group names are arbitrary
/// display strings and never touch the filesystem, so - unlike `[tunnel]` keys -
/// the charset is intentionally unrestricted beyond non-empty. Whether a keyed
/// site actually exists is not checked: parked sites are discovered from disk and
/// have no config record.
fn validate_groups(c: &Config) -> Result<(), ConfigError> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for name in &c.groups.order {
        if name.is_empty() {
            return Err(ve(ValidateErrorReason::GroupNameEmpty));
        }
        if name.eq_ignore_ascii_case(crate::schema::RESERVED_GROUP_NAME) {
            return Err(ve(ValidateErrorReason::GroupNameReserved));
        }
        if !seen.insert(name.to_ascii_lowercase()) {
            return Err(ve(ValidateErrorReason::GroupDuplicate));
        }
    }
    for group in c.groups.members.values() {
        if !seen.contains(&group.to_ascii_lowercase()) {
            return Err(ve(ValidateErrorReason::GroupMemberDangling));
        }
    }
    Ok(())
}

/// `[tunnel]` entries must have non-empty keys/values, the keys (tunnel names,
/// site names) and UUIDs must be free of path-/YAML-unsafe characters, and every
/// per-site hostname must look like a DNS name (no whitespace, contains a dot).
/// Whether the keyed site actually exists is not checked here: parked sites are
/// discovered from disk and have no config record.
///
/// Two cardinality invariants the daemon relies on are also enforced, so a
/// hand-edited config can't load into a state the runtime silently mishandles:
/// at most one `[tunnel.named]` entry (the daemon runs a single consolidated
/// tunnel and starts only the first), and unique `[tunnel.sites]` hostnames,
/// compared case-insensitively (the tunnel listener routes by the lowercased
/// host, so a duplicate would shadow all but the first site).
///
/// `[tunnel.passwords]` keys follow the same safe-key rule as site names, and
/// each password is 1..=128 bytes with no ASCII control characters.
///
/// A `[tunnel.ngrok]` authtoken must have the provider-token shape (visible
/// ASCII, no whitespace, no leading `-`) and a domain must look like a DNS
/// name. Errors never echo either value.
fn validate_tunnel(c: &Config) -> Result<(), ConfigError> {
    validate_tunnel_named(c)?;
    validate_tunnel_sites(c)?;
    validate_tunnel_passwords(c)?;
    validate_tunnel_ngrok(c)
}

fn validate_tunnel_named(c: &Config) -> Result<(), ConfigError> {
    if c.tunnel.named.len() > 1 {
        return Err(ve(ValidateErrorReason::TunnelMultipleNamed));
    }
    for (name, uuid) in &c.tunnel.named {
        if name.is_empty() || uuid.is_empty() {
            return Err(ve(ValidateErrorReason::TunnelEntryEmpty));
        }
        if !is_safe_key(name) || !is_safe_key(uuid) {
            return Err(ve(ValidateErrorReason::TunnelKeyInvalid));
        }
    }
    Ok(())
}

fn validate_tunnel_sites(c: &Config) -> Result<(), ConfigError> {
    let mut seen_hostnames = std::collections::BTreeSet::new();
    for (site, hostname) in &c.tunnel.sites {
        if site.is_empty() || hostname.is_empty() {
            return Err(ve(ValidateErrorReason::TunnelEntryEmpty));
        }
        if !is_safe_key(site) {
            return Err(ve(ValidateErrorReason::TunnelKeyInvalid));
        }
        if !is_plausible_hostname(hostname) {
            return Err(ve(ValidateErrorReason::TunnelHostnameInvalid));
        }
        if !seen_hostnames.insert(hostname.to_ascii_lowercase()) {
            return Err(ve(ValidateErrorReason::TunnelDuplicateHostname));
        }
    }
    Ok(())
}

fn validate_tunnel_passwords(c: &Config) -> Result<(), ConfigError> {
    for (site, password) in &c.tunnel.passwords {
        if !is_safe_key(site) {
            return Err(ve(ValidateErrorReason::TunnelKeyInvalid));
        }
        if !is_valid_tunnel_password(password) {
            return Err(ve(ValidateErrorReason::TunnelPasswordInvalid));
        }
    }
    Ok(())
}

fn validate_tunnel_ngrok(c: &Config) -> Result<(), ConfigError> {
    let ngrok = &c.tunnel.ngrok;
    if ngrok
        .authtoken
        .as_deref()
        .is_some_and(|t| !yerd_core::tunnel_provider::is_valid_provider_token(t))
    {
        return Err(ve(ValidateErrorReason::TunnelNgrokAuthtokenInvalid));
    }
    if ngrok
        .domain
        .as_deref()
        .is_some_and(|d| !is_plausible_hostname(d))
    {
        return Err(ve(ValidateErrorReason::TunnelNgrokDomainInvalid));
    }
    Ok(())
}

/// A share password is 1..=128 bytes with no ASCII control characters, so it
/// stays a single printable TOML line and a sane basic-auth credential.
fn is_valid_tunnel_password(password: &str) -> bool {
    (1..=128).contains(&password.len()) && !password.chars().any(|c| c.is_ascii_control())
}

/// A `[tunnel]` map key or UUID is safe when it is a short token of DNS-label-ish
/// characters: it can never act as a path separator, escape `creds/`, or break
/// out of its line in the generated `config.yml`.
fn is_safe_key(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s != "."
        && s != ".."
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
}

/// A hostname sanity check: a dotted name (at least two labels) where each label
/// is 1..=63 hostname characters and neither starts nor ends with a hyphen, with
/// a total length cap. Cloudflare is the real authority on the name; this catches
/// obvious junk (empty labels like `a..b`, leading-hyphen labels, overlong
/// names) before it reaches `config.yml`.
fn is_plausible_hostname(host: &str) -> bool {
    if host.is_empty() || host.len() > 253 {
        return false;
    }
    let mut labels = 0usize;
    for label in host.split('.') {
        labels += 1;
        if !is_hostname_label(label) {
            return false;
        }
    }
    labels >= 2
}

/// One DNS label: non-empty, at most 63 bytes, only alphanumerics and hyphens,
/// and not hyphen-bounded.
fn is_hostname_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= 63
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Checked last: `update_channel` must be one of [`crate::schema::UPDATE_CHANNELS`]
/// (`"stable"` / `"edge"`). A hand-edited or stale value is rejected here rather
/// than silently coerced.
fn validate_update_channel(c: &Config) -> Result<(), ConfigError> {
    if !crate::schema::UPDATE_CHANNELS.contains(&c.update_channel.as_str()) {
        return Err(ve(ValidateErrorReason::InvalidUpdateChannel));
    }
    Ok(())
}

fn validate_ports(c: &Config) -> Result<(), ConfigError> {
    if c.ports.http == 0 {
        return Err(ve(ValidateErrorReason::HttpPortZero));
    }
    if c.ports.https == 0 {
        return Err(ve(ValidateErrorReason::HttpsPortZero));
    }
    if c.ports.http == c.ports.https {
        return Err(ve(ValidateErrorReason::HttpHttpsPortsEqual));
    }
    if c.ports.fallback_http < crate::schema::FIRST_UNPRIVILEGED_PORT
        || c.ports.fallback_https < crate::schema::FIRST_UNPRIVILEGED_PORT
    {
        return Err(ve(ValidateErrorReason::FallbackPortPrivileged));
    }
    if c.ports.fallback_http == c.ports.fallback_https {
        return Err(ve(ValidateErrorReason::FallbackPortsEqual));
    }
    if c.mail.port == 0 {
        return Err(ve(ValidateErrorReason::MailPortZero));
    }
    if c.dumps.port == 0 {
        return Err(ve(ValidateErrorReason::DumpsPortZero));
    }
    if c.lan_setup_port < crate::schema::FIRST_UNPRIVILEGED_PORT {
        return Err(ve(ValidateErrorReason::LanSetupPortPrivileged));
    }
    if c.db_snapshot_keep == Some(0) {
        return Err(ve(ValidateErrorReason::DbSnapshotKeepZero));
    }
    if c.services
        .instances
        .values()
        .any(|i| i.secondary_port == Some(0))
    {
        return Err(ve(ValidateErrorReason::ServiceSecondaryPortZero));
    }
    if c.services
        .instances
        .values()
        .any(|i| i.secondary_port.is_some() && i.secondary_port == i.port)
    {
        return Err(ve(ValidateErrorReason::ServiceSecondaryPortEqualsPort));
    }
    // dns_port == 0 is allowed: 0 means ephemeral and must round-trip
    // (toml_byte_shape::dns_port_zero_round_trips); the zero-port guard
    // lives in the daemon's set_dns_port handler.
    Ok(())
}

fn validate_unique_linked(c: &Config) -> Result<(), ConfigError> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for s in &c.linked {
        if !seen.insert(s.name()) {
            return Err(ve(ValidateErrorReason::DuplicateLinkedSite));
        }
    }
    Ok(())
}

fn validate_nonempty_paths(c: &Config) -> Result<(), ConfigError> {
    for p in &c.parked.paths {
        if p.is_empty() {
            return Err(ve(ValidateErrorReason::ParkedPathEmpty));
        }
    }
    for key in c.overrides.keys() {
        if key.is_empty() {
            return Err(ve(ValidateErrorReason::OverridePathEmpty));
        }
    }
    Ok(())
}

/// Web roots must be plain relative paths so they can only ever resolve to a
/// descendant of the document root (defence against hand-edited absolute or
/// `..`-bearing values; `Site::served_root` is the runtime backstop).
fn validate_web_roots(c: &Config) -> Result<(), ConfigError> {
    for s in &c.linked {
        if web_root_escapes(s.web_subpath()) {
            return Err(ve(ValidateErrorReason::WebRootEscapes));
        }
    }
    for ov in c.overrides.values() {
        if let Some(w) = &ov.web_root {
            if web_root_escapes(std::path::Path::new(w)) {
                return Err(ve(ValidateErrorReason::WebRootEscapes));
            }
        }
    }
    Ok(())
}

/// Validate every `[services.<wire-id>]` key: the type must be known, a per-site
/// type requires a valid site suffix, a single-instance type forbids one, and the
/// instance's `site` field (when present) must match the key suffix.
fn validate_known_services(c: &Config) -> Result<(), ConfigError> {
    for (key, inst) in &c.services.instances {
        let (ty, site) = split_wire_id(key);
        let site_mismatch = inst.site.as_deref().is_some_and(|f| Some(f) != site);
        if !is_known_wire_id(ty, site) || site_mismatch {
            return Err(ve(ValidateErrorReason::UnknownService));
        }
    }
    Ok(())
}

/// A single-instance type takes no site suffix; a per-site type needs a valid
/// one.
fn is_known_wire_id(ty: &str, site: Option<&str>) -> bool {
    if KNOWN_SINGLE_SERVICES.contains(&ty) {
        return site.is_none();
    }
    if KNOWN_PER_SITE_SERVICES.contains(&ty) {
        return site.is_some_and(is_valid_site_label);
    }
    false
}

/// Checked last (newest invariant): every `php.settings` entry must be a
/// supported directive with a value passing the security/shape validation.
fn validate_php_settings(c: &Config) -> Result<(), ConfigError> {
    for (k, v) in &c.php.settings {
        if yerd_core::php_settings::validate_value(k, v).is_err() {
            return Err(ve(ValidateErrorReason::InvalidPhpSetting));
        }
    }
    Ok(())
}

fn ve(reason: ValidateErrorReason) -> ConfigError {
    ConfigError::Validate { reason }
}

/// True if a web-root subpath could resolve outside its document root: any
/// component that is not a plain name or `.` (i.e. a root, drive/UNC prefix, or
/// `..`). An empty path (serve the document root) is fine.
fn web_root_escapes(p: &std::path::Path) -> bool {
    use std::path::Component;
    p.components()
        .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
}

/// The `[network]` table. Every key defaults, so an absent table parses to
/// system mode with no manual URLs.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct NetworkSectionWire {
    #[serde(default)]
    mode: yerd_core::network::OutboundProxyMode,
    #[serde(default)]
    http_proxy: Option<String>,
    #[serde(default)]
    https_proxy: Option<String>,
    #[serde(default)]
    no_proxy: Vec<String>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct NodeSectionWire {
    default: Option<String>,
    #[serde(default)]
    sites: BTreeMap<String, String>,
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
    use crate::error::MigrationErrorReason;

    // ------------------ parse_toml tests ------------------

    #[test]
    fn parse_default_toml_round_trips() {
        let s = Config::default().to_toml().unwrap();
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(back, Config::default());
    }

    #[test]
    fn parse_rejects_missing_version() {
        match Config::from_toml("tld = \"test\"\n") {
            Err(ConfigError::Migration {
                reason: MigrationErrorReason::MissingVersion,
            }) => {}
            other => panic!("expected MissingVersion, got {other:?}"),
        }
    }

    #[test]
    fn parse_rejects_non_integer_version() {
        match Config::from_toml("version = \"1\"\n") {
            Err(ConfigError::Migration {
                reason: MigrationErrorReason::NonIntegerVersion,
            }) => {}
            other => panic!("expected NonIntegerVersion, got {other:?}"),
        }
    }

    #[test]
    fn parse_rejects_negative_version() {
        match Config::from_toml("version = -1\n") {
            Err(ConfigError::Migration {
                reason: MigrationErrorReason::NonIntegerVersion,
            }) => {}
            other => panic!("expected NonIntegerVersion for negative, got {other:?}"),
        }
    }

    #[test]
    fn parse_rejects_future_version() {
        match Config::from_toml("version = 99\n") {
            Err(ConfigError::UnsupportedVersion {
                found: 99,
                current: 46,
            }) => {}
            other => panic!("expected UnsupportedVersion, got {other:?}"),
        }
    }

    #[test]
    fn parse_rejects_unknown_top_level_key() {
        let s = "version = 1\nbogus = true\n";
        assert!(matches!(Config::from_toml(s), Err(ConfigError::Parse(_))));
    }

    #[test]
    fn tunnel_section_parses_and_validates() {
        let s = "version = 8\n[tunnel.named]\nmysite = \"uuid-1\"\n\
                 [tunnel.sites]\napp = \"app.example.com\"\n";
        let c = Config::from_toml(s).unwrap();
        assert_eq!(
            c.tunnel.named.get("mysite").map(String::as_str),
            Some("uuid-1")
        );
        assert_eq!(
            c.tunnel.sites.get("app").map(String::as_str),
            Some("app.example.com")
        );
    }

    #[test]
    fn tunnel_rejects_non_hostname_and_empty_entries() {
        assert!(Config::from_toml("version = 8\n[tunnel.sites]\napp = \"nodot\"\n").is_err());
        assert!(Config::from_toml("version = 8\n[tunnel.sites]\napp = \"\"\n").is_err());
        assert!(Config::from_toml("version = 8\n[tunnel.named]\nmysite = \"\"\n").is_err());
    }

    #[test]
    fn tunnel_rejects_unsafe_keys_and_uuids() {
        let bad_site = "version = 8\n[tunnel.sites]\n\"../escape\" = \"app.example.com\"\n";
        assert!(matches!(
            Config::from_toml(bad_site),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::TunnelKeyInvalid,
            })
        ));
        let bad_uuid = "version = 8\n[tunnel.named]\nmysite = \"../../etc\"\n";
        assert!(matches!(
            Config::from_toml(bad_uuid),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::TunnelKeyInvalid,
            })
        ));
        let bad_name = "version = 8\n[tunnel.named]\n\"a/b\" = \"uuid-1\"\n";
        assert!(matches!(
            Config::from_toml(bad_name),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::TunnelKeyInvalid,
            })
        ));
    }

    #[test]
    fn tunnel_rejects_more_than_one_named_tunnel() {
        let two = "version = 8\n[tunnel.named]\none = \"uuid-1\"\ntwo = \"uuid-2\"\n";
        assert!(matches!(
            Config::from_toml(two),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::TunnelMultipleNamed,
            })
        ));
        let one = "version = 8\n[tunnel.named]\none = \"uuid-1\"\n";
        assert!(Config::from_toml(one).is_ok());
    }

    #[test]
    fn tunnel_rejects_duplicate_site_hostnames() {
        let dup = "version = 8\n[tunnel.sites]\n\
                   app = \"shared.example.com\"\nblog = \"shared.example.com\"\n";
        assert!(matches!(
            Config::from_toml(dup),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::TunnelDuplicateHostname,
            })
        ));
        let unique = "version = 8\n[tunnel.sites]\n\
                      app = \"app.example.com\"\nblog = \"blog.example.com\"\n";
        assert!(Config::from_toml(unique).is_ok());

        let differs_by_case = "version = 8\n[tunnel.sites]\n\
                               app = \"Shared.Example.com\"\nblog = \"shared.example.COM\"\n";
        assert!(matches!(
            Config::from_toml(differs_by_case),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::TunnelDuplicateHostname,
            })
        ));
    }

    #[test]
    fn groups_section_parses_and_round_trips() {
        let s = "version = 10\n[groups]\norder = [\"Blog\", \"Shop\"]\n\
                 [groups.members]\napi = \"Blog\"\n";
        let c = Config::from_toml(s).unwrap();
        assert_eq!(c.groups.order, vec!["Blog".to_string(), "Shop".to_string()]);
        assert_eq!(
            c.groups.members.get("api").map(String::as_str),
            Some("Blog")
        );
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn groups_absent_table_is_empty_and_migrates() {
        let c = Config::from_toml("version = 8\n").unwrap();
        assert!(c.groups.is_empty());
    }

    #[test]
    fn parked_claims_absent_is_empty_and_v30_migrates() {
        let c = Config::from_toml("version = 30\n[parked]\npaths = [\"/srv\"]\n").unwrap();
        assert!(c.parked.claims.is_empty());
    }

    #[test]
    fn parked_claims_parse_and_round_trip() {
        let s = "version = 31\n[parked]\npaths = [\"/srv\"]\n\n[parked.claims.\"/srv/laravel.com\"]\nname = \"laravel\"\nurl_synced = false\n";
        let c = Config::from_toml(s).unwrap();
        let claim = c.parked.claims.get("/srv/laravel.com").unwrap();
        assert_eq!(claim.name, "laravel");
        assert!(!claim.url_synced);
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn parked_claims_drop_invalid_entries() {
        let s = "version = 31\n[parked.claims.\"/srv/a.com\"]\nname = \"Not Valid\"\n\n[parked.claims.\"\"]\nname = \"x\"\n\n[parked.claims.\"/srv/b.com\"]\nname = \"b\"\n";
        let c = Config::from_toml(s).unwrap();
        let keys: Vec<&str> = c.parked.claims.keys().map(String::as_str).collect();
        assert_eq!(keys, ["/srv/b.com"]);
        assert!(c.parked.claims.get("/srv/b.com").unwrap().url_synced);
    }

    #[test]
    fn favourites_absent_table_is_empty_and_v29_migrates() {
        let c = Config::from_toml("version = 29\n").unwrap();
        assert!(c.favourites.is_empty());
    }

    #[test]
    fn favourites_section_parses_and_round_trips() {
        let s = "version = 30\n[favourites]\nsites = [\"api\", \"blog\"]\n";
        let c = Config::from_toml(s).unwrap();
        assert_eq!(
            c.favourites
                .sites
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            vec!["api", "blog"]
        );
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn dumps_capture_is_on_by_default() {
        assert!(Config::default().dumps.enabled);
        assert!(Config::from_toml("version = 35\n").unwrap().dumps.enabled);
        assert!(
            !Config::from_toml("version = 35\n[dumps]\nenabled = false\n")
                .unwrap()
                .dumps
                .enabled
        );
    }

    #[test]
    fn v34_config_upgrades_to_dumps_enabled() {
        let cases = [
            "version = 34\n",
            "version = 34\n[dumps]\nenabled = false\n",
            "version = 34\n[dumps]\nenabled = true\n",
        ];
        for src in cases {
            assert!(Config::from_toml(src).unwrap().dumps.enabled, "{src}");
        }
    }

    #[test]
    fn insights_absent_table_is_empty() {
        let c = Config::from_toml("version = 35\n").unwrap();
        assert!(c.insights.is_empty());
        assert_eq!(c.insights, crate::InsightsSection::default());
    }

    #[test]
    fn insights_section_parses_and_round_trips() {
        let s = "version = 35\n[insights]\nsites = [\" Blog \", \"api\", \"\"]\n\n[insights.thresholds]\nn_plus_one_min = 8\nslow_query_ms = 250\n";
        let c = Config::from_toml(s).unwrap();
        assert_eq!(
            c.insights
                .sites
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["api", "blog"]
        );
        let t = c.insights.thresholds;
        assert_eq!(t.n_plus_one_min, 8);
        assert_eq!(t.slow_query_ms, 250);
        assert_eq!(t.duplicate_min, 2);
        assert_eq!(t.large_read_rows, 1000);
        assert_eq!(t.max_queries, 50);
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn insights_thresholds_are_validated() {
        let cases: &[(&str, bool)] = &[
            ("duplicate_min = 1", false),
            ("duplicate_min = 2", true),
            ("n_plus_one_min = 0", false),
            ("n_plus_one_min = 1", true),
            ("slow_query_ms = 0", false),
            ("large_read_rows = 0", false),
            ("max_queries = 0", false),
            ("max_queries = 1", true),
        ];
        for (line, ok) in cases {
            let src = format!("version = 35\n[insights.thresholds]\n{line}\n");
            match Config::from_toml(&src) {
                Ok(_) => assert!(ok, "{line} should be rejected"),
                Err(ConfigError::Validate {
                    reason: ValidateErrorReason::InsightsThresholdInvalid,
                }) => assert!(!ok, "{line} should be accepted"),
                Err(other) => panic!("{line}: unexpected {other:?}"),
            }
        }
    }

    #[test]
    fn added_absent_table_is_empty() {
        let c = Config::from_toml("version = 34\n").unwrap();
        assert!(c.added.is_empty());
    }

    #[test]
    fn added_section_parses_and_round_trips() {
        let s = "version = 34\n[added]\nbaseline_pending = [\"/srv\"]\n\n[added.linked]\nblog = 1764100000\n\n[added.parked]\n\"/srv/api\" = 1764100500\n\"/srv/old\" = 0\n";
        let c = Config::from_toml(s).unwrap();
        assert!(c.added.baseline_pending.contains("/srv"));
        assert_eq!(c.added.linked.get("blog"), Some(&1_764_100_000));
        assert_eq!(c.added.parked.get("/srv/api"), Some(&1_764_100_500));
        assert_eq!(c.added.parked.get("/srv/old"), Some(&0));
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn v33_config_gets_a_baseline_for_its_parked_roots() {
        let c = Config::from_toml("version = 33\n[parked]\npaths = [\"/srv\"]\n").unwrap();
        assert_eq!(
            c.added.baseline_pending.iter().collect::<Vec<_>>(),
            ["/srv"]
        );
        assert!(Config::from_toml("version = 33\n")
            .unwrap()
            .added
            .is_empty());
        assert!(Config::default().added.baseline_pending.is_empty());
    }

    #[test]
    fn favourites_are_canonicalised_on_load() {
        let s = "version = 30\n[favourites]\nsites = [\"Blog\", \" api \", \"blog\", \" \", \"gone\"]\n";
        let c = Config::from_toml(s).unwrap();
        assert_eq!(
            c.favourites
                .sites
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            vec!["api", "blog", "gone"]
        );
    }

    #[test]
    fn symlink_protection_absent_defaults_on_and_migrates() {
        let c = Config::from_toml("version = 10\n").unwrap();
        assert!(c.symlink_protection);
    }

    #[test]
    fn symlink_protection_false_parses_and_round_trips() {
        let s = "version = 12\nsymlink_protection = false\n";
        let c = Config::from_toml(s).unwrap();
        assert!(!c.symlink_protection);
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn mcp_enabled_absent_defaults_off_and_migrates() {
        let c = Config::from_toml("version = 15\n").unwrap();
        assert!(!c.mcp_enabled);
    }

    #[test]
    fn mcp_enabled_true_parses_and_round_trips() {
        let s = "version = 16\nmcp_enabled = true\n";
        let c = Config::from_toml(s).unwrap();
        assert!(c.mcp_enabled);
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn lan_enabled_absent_defaults_off_and_migrates() {
        let c = Config::from_toml("version = 17\n").unwrap();
        assert!(!c.lan_enabled);
        assert_eq!(c.lan_setup_port, crate::schema::DEFAULT_LAN_SETUP_PORT);
    }

    #[test]
    fn lan_enabled_true_parses_and_round_trips() {
        let s = "version = 17\nlan_enabled = true\nlan_setup_port = 9099\n";
        let c = Config::from_toml(s).unwrap();
        assert!(c.lan_enabled);
        assert_eq!(c.lan_setup_port, 9099);
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn lan_setup_port_privileged_is_rejected() {
        let s = "version = 17\nlan_setup_port = 80\n";
        assert!(Config::from_toml(s).is_err());
    }

    #[test]
    fn domains_absent_table_is_empty_and_migrates() {
        let c = Config::from_toml("version = 10\n").unwrap();
        assert!(c.domains.is_empty());
    }

    #[test]
    fn domains_section_parses_subparts_and_round_trips() {
        let s = "version = 11\n[domains.linked.blog]\n\
                 added = [\"corp\", \"*.blog\"]\nsuppressed = [\"blog\"]\nprimary = \"corp\"\n";
        let c = Config::from_toml(s).unwrap();
        let delta = c.domains.linked.get("blog").unwrap();
        assert_eq!(delta.added.len(), 2);
        assert_eq!(delta.suppressed[0].as_str(), "blog");
        assert_eq!(delta.primary.as_ref().unwrap().as_str(), "corp");
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn domains_proxy_deltas_parse_and_round_trip_with_a_dotted_key() {
        let s = "version = 22\n[domains.proxy.\"api.account\"]\n\
                 added = [\"corp\", \"*.api.account\"]\nprimary = \"corp\"\n";
        let c = Config::from_toml(s).unwrap();
        let delta = c.domains.proxy.get("api.account").unwrap();
        assert_eq!(delta.added.len(), 2);
        assert_eq!(delta.primary.as_ref().unwrap().as_str(), "corp");
        let emitted = c.to_toml().unwrap();
        assert!(
            emitted.contains("[domains.proxy.\"api.account\"]"),
            "dotted proxy key must be quoted: {emitted}"
        );
        let back = Config::from_toml(&emitted).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn domains_proxy_rejects_structural_violations() {
        let dup = "version = 22\n[domains.proxy.reverb]\nadded = [\"corp\", \"corp\"]\n";
        assert!(matches!(
            Config::from_toml(dup),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::DomainAddedDuplicate,
            })
        ));
        let wild = "version = 22\n[domains.proxy.reverb]\nadded = [\"*.reverb\"]\n\
                    primary = \"*.reverb\"\n";
        assert!(matches!(
            Config::from_toml(wild),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::DomainPrimaryWildcard,
            })
        ));
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn v22_config_migrates_to_current_changing_only_the_version_line() {
        let mut c = Config::default();
        c.domains.linked.insert(
            "blog".to_owned(),
            crate::DomainDelta {
                added: vec![yerd_core::Domain::parse_subpart("corp").unwrap()],
                suppressed: vec![],
                primary: None,
            },
        );
        c.language = Some(yerd_core::Language::En);
        let current = c.to_toml().unwrap();
        let v22 = current.replacen(
            &format!("version = {}\n", crate::CURRENT_VERSION),
            "version = 22\n",
            1,
        );
        assert_ne!(
            v22, current,
            "the replace must actually downgrade the version line"
        );
        let migrated = Config::from_toml(&v22).unwrap();
        assert_eq!(migrated, c);
        assert_eq!(migrated.to_toml().unwrap(), current);
    }

    #[test]
    fn v25_config_with_ffi_enable_migrates_to_current_keeping_it() {
        let mut c = Config::default();
        c.php
            .settings
            .insert("ffi.enable".to_owned(), "On".to_owned());
        c.language = Some(yerd_core::Language::En);
        let current = c.to_toml().unwrap();
        let v25 = current.replacen(
            &format!("version = {}\n", crate::CURRENT_VERSION),
            "version = 25\n",
            1,
        );
        assert_ne!(v25, current);
        let migrated = Config::from_toml(&v25).unwrap();
        assert_eq!(migrated, c);
        assert_eq!(migrated.to_toml().unwrap(), current);
    }

    #[test]
    fn v23_tunnel_config_migrates_to_current_keeping_both_maps() {
        let s = "version = 23\n[tunnel.named]\nmysite = \"uuid-1\"\n\
                 [tunnel.sites]\napp = \"app.example.com\"\n";
        let c = Config::from_toml(s).unwrap();
        assert_eq!(c.version, crate::CURRENT_VERSION);
        assert_eq!(
            c.tunnel.named.get("mysite").map(String::as_str),
            Some("uuid-1")
        );
        assert_eq!(
            c.tunnel.sites.get("app").map(String::as_str),
            Some("app.example.com")
        );
        assert!(c.tunnel.passwords.is_empty());
        let emitted = c.to_toml().unwrap();
        assert!(!emitted.contains("[tunnel.passwords]"), "got: {emitted}");
    }

    #[test]
    fn tunnel_passwords_accept_valid_values() {
        for password in ["s", "secret with spaces", "p\u{e9}ss", &"x".repeat(128)] {
            let mut c = Config::default();
            c.tunnel
                .passwords
                .insert("app".to_owned(), password.to_owned());
            c.validate().unwrap();
            let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
            assert_eq!(back.tunnel.passwords, c.tunnel.passwords);
        }
    }

    #[test]
    fn tunnel_passwords_reject_invalid_values() {
        for password in ["", "tab\there", "nl\nhere", "del\u{7f}", &"x".repeat(129)] {
            let mut c = Config::default();
            c.tunnel
                .passwords
                .insert("app".to_owned(), password.to_owned());
            assert!(
                matches!(
                    c.validate(),
                    Err(ConfigError::Validate {
                        reason: ValidateErrorReason::TunnelPasswordInvalid,
                    })
                ),
                "password {password:?} must be rejected"
            );
        }
    }

    #[test]
    fn tunnel_passwords_reject_unsafe_site_keys() {
        let mut c = Config::default();
        c.tunnel
            .passwords
            .insert("../escape".to_owned(), "secret".to_owned());
        assert!(matches!(
            c.validate(),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::TunnelKeyInvalid,
            })
        ));
    }

    #[test]
    fn tunnel_ngrok_v32_file_parses() {
        let c = Config::from_toml(
            "version = 32\n[tunnel]\ndefault_provider = \"zrok\"\n\n[tunnel.ngrok]\nauthtoken = \"tok_1\"\ndomain = \"demo.ngrok-free.app\"\n",
        )
        .unwrap();
        assert_eq!(
            c.tunnel.default_provider,
            yerd_core::tunnel_provider::TunnelProvider::Zrok
        );
        assert_eq!(c.tunnel.ngrok.authtoken.as_deref(), Some("tok_1"));
        assert_eq!(
            c.tunnel.ngrok.domain.as_deref(),
            Some("demo.ngrok-free.app")
        );
    }

    #[test]
    fn tunnel_ngrok_rejects_invalid_values() {
        for (body, reason) in [
            (
                "[tunnel.ngrok]\nauthtoken = \"a b\"\n",
                ValidateErrorReason::TunnelNgrokAuthtokenInvalid,
            ),
            (
                "[tunnel.ngrok]\nauthtoken = \"-x\"\n",
                ValidateErrorReason::TunnelNgrokAuthtokenInvalid,
            ),
            (
                "[tunnel.ngrok]\ndomain = \"nodot\"\n",
                ValidateErrorReason::TunnelNgrokDomainInvalid,
            ),
        ] {
            let err = Config::from_toml(&format!("version = 32\n{body}")).unwrap_err();
            assert!(
                matches!(err, ConfigError::Validate { reason: r } if r == reason),
                "{body:?} gave {err:?}"
            );
            assert!(!err.to_string().contains("a b"), "{err}");
        }
    }

    #[test]
    fn tunnel_rejects_unknown_default_provider() {
        assert!(
            Config::from_toml("version = 32\n[tunnel]\ndefault_provider = \"other\"\n").is_err()
        );
        assert!(Config::from_toml("version = 32\n[tunnel.ngrok]\nextra = \"x\"\n").is_err());
    }

    #[test]
    fn ngrok_settings_debug_redacts_the_token() {
        let settings = crate::NgrokSettings {
            authtoken: Some("supersecrettoken".to_owned()),
            domain: Some("demo.ngrok-free.app".to_owned()),
        };
        let debug = format!("{settings:?}");
        assert!(debug.contains("***"), "{debug}");
        assert!(!debug.contains("supersecrettoken"), "{debug}");
        assert!(debug.contains("demo.ngrok-free.app"), "{debug}");
    }

    #[test]
    fn front_controller_override_round_trips_both_values() {
        for value in [Some(true), Some(false)] {
            let mut c = Config::default();
            c.overrides.insert(
                "/srv/app".to_owned(),
                crate::schema::SiteOverride {
                    front_controller: value,
                    ..Default::default()
                },
            );
            let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
            assert_eq!(back, c, "round-trip for {value:?}");
            assert_eq!(
                back.overrides
                    .get("/srv/app")
                    .and_then(|o| o.front_controller),
                value
            );
        }
    }

    #[test]
    fn v12_override_without_front_controller_migrates_to_none() {
        let migrated = Config::from_toml(
            "version = 12\n\n[[overrides]]\npath = \"/srv/blog\"\nsecure = true\n",
        )
        .unwrap();
        assert_eq!(
            migrated
                .overrides
                .get("/srv/blog")
                .and_then(|o| o.front_controller),
            None
        );
    }

    #[test]
    fn domains_rejects_bad_subpart_as_core_error() {
        let s = "version = 11\n[domains.linked.blog]\nadded = [\"*.*.bad\"]\n";
        assert!(matches!(Config::from_toml(s), Err(ConfigError::Core(_))));
    }

    #[test]
    fn domains_rejects_structural_violations() {
        // Duplicate in added.
        let dup = "version = 11\n[domains.linked.blog]\nadded = [\"corp\", \"corp\"]\n";
        assert!(matches!(
            Config::from_toml(dup),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::DomainAddedDuplicate,
            })
        ));
        // added ∩ suppressed.
        let overlap =
            "version = 11\n[domains.linked.blog]\nadded = [\"corp\"]\nsuppressed = [\"corp\"]\n";
        assert!(matches!(
            Config::from_toml(overlap),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::DomainAddedSuppressedOverlap,
            })
        ));
        // wildcard primary.
        let wild =
            "version = 11\n[domains.linked.blog]\nadded = [\"*.blog\"]\nprimary = \"*.blog\"\n";
        assert!(matches!(
            Config::from_toml(wild),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::DomainPrimaryWildcard,
            })
        ));
    }

    #[test]
    fn validate_rejects_empty_group_name() {
        let mut c = Config::default();
        c.groups.order.push(String::new());
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::GroupNameEmpty,
            }) => {}
            other => panic!("expected GroupNameEmpty, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_reserved_group_name() {
        for name in ["Unallocated", "unallocated", "UNALLOCATED"] {
            let mut c = Config::default();
            c.groups.order.push(name.to_string());
            match c.validate() {
                Err(ConfigError::Validate {
                    reason: ValidateErrorReason::GroupNameReserved,
                }) => {}
                other => panic!("expected GroupNameReserved for {name}, got {other:?}"),
            }
        }
    }

    #[test]
    fn validate_rejects_case_insensitive_duplicate_group() {
        let mut c = Config::default();
        c.groups.order.push("Blog".to_string());
        c.groups.order.push("blog".to_string());
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::GroupDuplicate,
            }) => {}
            other => panic!("expected GroupDuplicate, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_dangling_group_membership() {
        let mut c = Config::default();
        c.groups.order.push("Blog".to_string());
        c.groups
            .members
            .insert("api".to_string(), "Nope".to_string());
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::GroupMemberDangling,
            }) => {}
            other => panic!("expected GroupMemberDangling, got {other:?}"),
        }
    }

    #[test]
    fn validate_accepts_valid_groups() {
        let mut c = Config::default();
        c.groups.order.push("Blog".to_string());
        c.groups.order.push("Shop".to_string());
        c.groups
            .members
            .insert("api".to_string(), "Blog".to_string());
        c.validate().unwrap();
    }

    #[test]
    fn validate_accepts_case_insensitive_group_membership() {
        // A hand-edited casing mismatch between order and members must not
        // fail-closed the whole config load; group identity is case-insensitive.
        let mut c = Config::default();
        c.groups.order.push("Blog".to_string());
        c.groups
            .members
            .insert("api".to_string(), "blog".to_string());
        c.validate().unwrap();
    }

    #[test]
    fn is_plausible_hostname_checks() {
        assert!(is_plausible_hostname("app.example.com"));
        assert!(is_plausible_hostname("a.b"));
        assert!(is_plausible_hostname("a-b.example.com"));
        assert!(!is_plausible_hostname("nodot"));
        assert!(!is_plausible_hostname(".leading"));
        assert!(!is_plausible_hostname("trailing."));
        assert!(!is_plausible_hostname("has space.com"));
        assert!(!is_plausible_hostname("a..b"));
        assert!(!is_plausible_hostname("-app.com"));
        assert!(!is_plausible_hostname("app-.com"));
        assert!(!is_plausible_hostname(&format!("{}.com", "a".repeat(64))));
        assert!(!is_plausible_hostname(&format!("{}.com", "a".repeat(252))));
    }

    #[test]
    fn parse_rejects_unknown_key_under_ports() {
        let s = "version = 1\n[ports]\nhttp = 80\nhttps = 443\nbogus = 0\n";
        assert!(matches!(Config::from_toml(s), Err(ConfigError::Parse(_))));
    }

    #[test]
    fn parse_rejects_unknown_key_under_php() {
        let s = "version = 1\n[php]\ndefault = \"8.3\"\nbogus = 0\n";
        assert!(matches!(Config::from_toml(s), Err(ConfigError::Parse(_))));
    }

    #[test]
    fn parse_rejects_unknown_key_under_parked() {
        let s = "version = 1\n[parked]\npaths = []\nbogus = 0\n";
        assert!(matches!(Config::from_toml(s), Err(ConfigError::Parse(_))));
    }

    #[test]
    fn parse_rejects_unknown_key_under_services() {
        let s = "version = 1\n[services]\nenabled = []\nbogus = 0\n";
        assert!(matches!(Config::from_toml(s), Err(ConfigError::Parse(_))));
    }

    #[test]
    fn parse_rejects_unknown_key_under_linked_site() {
        let s = r#"
version = 1
[[linked]]
name = "api"
document_root = "docroot"
php = "8.3"
secure = false
kind = "linked"
bogus = 0
"#;
        assert!(matches!(Config::from_toml(s), Err(ConfigError::Parse(_))));
    }

    #[test]
    fn parse_rejects_php_as_bare_scalar() {
        let s = "version = 1\nphp = \"8.3\"\n";
        assert!(matches!(Config::from_toml(s), Err(ConfigError::Parse(_))));
    }

    #[test]
    fn parse_accepts_inline_array_of_tables_for_linked_by_value_equality() {
        let inline = r#"
version = 1
linked = [{ name = "api", document_root = "docroot", php = "8.3", secure = false, kind = "linked" }]
"#;
        let header = r#"
version = 1
[[linked]]
name = "api"
document_root = "docroot"
php = "8.3"
secure = false
kind = "linked"
"#;
        let a = Config::from_toml(inline).unwrap();
        let b = Config::from_toml(header).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn parse_propagates_php_version_minor_out_of_range() {
        let s = "version = 1\n[php]\ndefault = \"9.999\"\n";
        match Config::from_toml(s) {
            Err(ConfigError::Core(yerd_core::CoreError::InvalidPhpVersion {
                reason: yerd_core::PhpVersionErrorReason::MinorOutOfRange,
                ..
            })) => {}
            other => panic!("expected MinorOutOfRange, got {other:?}"),
        }
    }

    #[test]
    fn parse_propagates_php_version_non_numeric_overflow() {
        let s = "version = 1\n[php]\ndefault = \"8.99999\"\n";
        match Config::from_toml(s) {
            Err(ConfigError::Core(yerd_core::CoreError::InvalidPhpVersion {
                reason: yerd_core::PhpVersionErrorReason::NonNumeric,
                ..
            })) => {}
            other => panic!("expected NonNumeric overflow, got {other:?}"),
        }
    }

    #[test]
    fn parse_propagates_invalid_tld() {
        let s = "version = 1\ntld = \"te st\"\n";
        match Config::from_toml(s) {
            Err(ConfigError::Core(yerd_core::CoreError::InvalidTld {
                reason: yerd_core::TldErrorReason::ContainsWhitespace,
                ..
            })) => {}
            other => panic!("expected ContainsWhitespace, got {other:?}"),
        }
    }

    #[test]
    fn parse_propagates_invalid_site_name() {
        let s = r#"
version = 1
[[linked]]
name = "FOO.BAR"
document_root = "docroot"
php = "8.3"
secure = false
kind = "linked"
"#;
        match Config::from_toml(s) {
            Err(ConfigError::Core(yerd_core::CoreError::InvalidSiteName { .. })) => {}
            other => panic!("expected InvalidSiteName, got {other:?}"),
        }
    }

    #[test]
    fn parse_strips_trailing_dot_from_tld_silently() {
        let s = "version = 1\ntld = \"test.\"\n";
        let c = Config::from_toml(s).unwrap();
        assert_eq!(c.tld.as_str(), "test");
    }

    #[test]
    fn parse_treats_absent_parked_block_as_empty() {
        let c = Config::from_toml("version = 1\n").unwrap();
        assert!(c.parked.paths.is_empty());
    }

    #[test]
    fn parse_treats_absent_services_block_as_empty() {
        let c = Config::from_toml("version = 1\n").unwrap();
        assert!(c.services.instances.is_empty());
    }

    #[test]
    fn parse_treats_absent_overrides_block_as_empty() {
        let c = Config::from_toml("version = 1\n").unwrap();
        assert!(c.overrides.is_empty());
    }

    #[test]
    fn parse_rejects_unknown_key_under_override() {
        let s = r#"
version = 1
[[overrides]]
path = "/srv/blog"
php = "8.4"
bogus = 0
"#;
        assert!(matches!(Config::from_toml(s), Err(ConfigError::Parse(_))));
    }

    #[test]
    fn parse_overrides_round_trip() {
        let s = r#"
version = 1
[[overrides]]
path = "/srv/blog"
php = "8.4"
secure = true

[[overrides]]
path = "/srv/wiki"
secure = false
"#;
        let c = Config::from_toml(s).unwrap();
        let blog = c.overrides.get("/srv/blog").unwrap();
        assert_eq!(blog.php, Some(yerd_core::PhpVersion::new(8, 4)));
        assert_eq!(blog.secure, Some(true));
        let wiki = c.overrides.get("/srv/wiki").unwrap();
        assert_eq!(wiki.php, None);
        assert_eq!(wiki.secure, Some(false));
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn parse_propagates_invalid_override_php_version() {
        let s = r#"
version = 1
[[overrides]]
path = "/srv/blog"
php = "not-a-version"
"#;
        assert!(matches!(Config::from_toml(s), Err(ConfigError::Core(_))));
    }

    #[test]
    fn parse_absent_update_channel_defaults_to_stable() {
        let c = Config::from_toml("version = 5\n").unwrap();
        assert_eq!(c.update_channel, "stable");
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn update_channel_round_trips() {
        let mut c = Config::default();
        c.update_channel = "edge".to_string();
        let s = c.to_toml().unwrap();
        assert!(
            s.contains("update_channel = \"edge\""),
            "expected update_channel scalar; got: {s}"
        );
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(back.update_channel, "edge");
        assert_eq!(back, c);
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn validate_rejects_unknown_update_channel() {
        let mut c = Config::default();
        c.update_channel = "nightly".to_string();
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::InvalidUpdateChannel,
            }) => {}
            other => panic!("expected InvalidUpdateChannel, got {other:?}"),
        }
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn validate_accepts_each_known_update_channel() {
        for ch in crate::schema::UPDATE_CHANNELS {
            let mut c = Config::default();
            c.update_channel = (*ch).to_string();
            c.validate()
                .unwrap_or_else(|e| panic!("rejected {ch}: {e}"));
        }
    }

    #[test]
    fn validate_rejects_empty_override_path() {
        let mut c = Config::default();
        c.overrides
            .insert(String::new(), crate::SiteOverride::default());
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::OverridePathEmpty,
            }) => {}
            other => panic!("expected OverridePathEmpty, got {other:?}"),
        }
    }

    // ------------------ validate tests ------------------

    #[test]
    fn validate_accepts_default() {
        Config::default().validate().unwrap();
    }

    fn upstream(url: &str) -> yerd_core::UpstreamTarget {
        yerd_core::UpstreamTarget::from_url_str(url).unwrap()
    }

    fn linked_site(name: &str, root: &str) -> yerd_core::Site {
        yerd_core::Site::linked(name, root, yerd_core::PhpVersion::new(8, 3)).unwrap()
    }

    #[test]
    fn proxies_and_rules_round_trip() {
        let mut c = Config::default();
        c.linked.push(linked_site("app", "/srv/app"));
        let mut p = yerd_core::ProxySite::new("reverb", upstream("http://127.0.0.1:3000")).unwrap();
        p.set_secure(true);
        c.proxies.push(p);
        c.proxy_rules.linked.insert(
            "app".to_owned(),
            vec![yerd_core::ProxyRule::new("/ws", upstream("https://127.0.0.1:3443")).unwrap()],
        );
        c.proxy_rules.parked.insert(
            "/srv/blog".to_owned(),
            vec![yerd_core::ProxyRule::new("/api", upstream("http://127.0.0.1:9000")).unwrap()],
        );
        let toml = c.to_toml().unwrap();
        let back = Config::from_toml(&toml).unwrap();
        assert_eq!(c, back);
        assert_eq!(back.to_toml().unwrap(), toml);
    }

    #[test]
    fn removing_last_proxy_rule_returns_to_byte_identical_default() {
        let mut c = Config::default();
        c.proxy_rules.linked.insert("app".to_owned(), Vec::new());
        assert_eq!(c.to_toml().unwrap(), Config::default().to_toml().unwrap());
    }

    #[test]
    fn default_config_emits_no_proxy_tables() {
        let s = Config::default().to_toml().unwrap();
        assert!(!s.contains("[[proxies]]"), "got: {s}");
        assert!(!s.contains("[proxy_rules"), "got: {s}");
    }

    #[test]
    fn route_rules_round_trip() {
        let mut c = Config::default();
        c.linked.push(linked_site("app", "/srv/app"));
        c.route_rules.linked.insert(
            "app".to_owned(),
            vec![
                yerd_core::RouteRule::new("/api", "api/index.php").unwrap(),
                yerd_core::RouteRule::new("/", "index.html").unwrap(),
            ],
        );
        c.route_rules.parked.insert(
            "/srv/blog".to_owned(),
            vec![yerd_core::RouteRule::new("/admin", "admin/index.php").unwrap()],
        );
        let toml = c.to_toml().unwrap();
        let back = Config::from_toml(&toml).unwrap();
        assert_eq!(c, back);
        assert_eq!(back.to_toml().unwrap(), toml);
    }

    #[test]
    fn removing_last_route_rule_returns_to_byte_identical_default() {
        let mut c = Config::default();
        c.route_rules.linked.insert("app".to_owned(), Vec::new());
        assert_eq!(c.to_toml().unwrap(), Config::default().to_toml().unwrap());
    }

    #[test]
    fn validate_rejects_unknown_route_rule_site() {
        let mut c = Config::default();
        c.route_rules.linked.insert(
            "ghost".to_owned(),
            vec![yerd_core::RouteRule::new("/api", "api/index.php").unwrap()],
        );
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::RouteRuleUnknownSite,
            }) => {}
            other => panic!("expected RouteRuleUnknownSite, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_duplicate_route_rule_prefix() {
        let mut c = Config::default();
        c.linked.push(linked_site("app", "/srv/app"));
        c.route_rules.linked.insert(
            "app".to_owned(),
            vec![
                yerd_core::RouteRule::new("/api", "api/index.php").unwrap(),
                yerd_core::RouteRule::new("/api/", "other/index.php").unwrap(),
            ],
        );
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::RouteRuleDuplicatePrefix,
            }) => {}
            other => panic!("expected RouteRuleDuplicatePrefix, got {other:?}"),
        }
    }

    #[test]
    fn parse_rejects_bad_route_rule_target() {
        let s = "version = 21\n\
[[route_rules.linked.app]]\n\
prefix = \"/api\"\n\
target = \"../../etc/passwd\"\n";
        assert!(
            matches!(Config::from_toml(s), Err(ConfigError::Core(_))),
            "a hand-edited escaping target must fail at load"
        );
    }

    #[test]
    fn response_headers_round_trip() {
        let mut c = Config::default();
        c.linked.push(linked_site("app", "/srv/app"));
        c.response_headers.linked.insert(
            "app".to_owned(),
            vec![
                yerd_core::ResponseHeader::new("Access-Control-Allow-Origin", "*").unwrap(),
                yerd_core::ResponseHeader::new("X-Frame-Options", "DENY").unwrap(),
            ],
        );
        c.response_headers.parked.insert(
            "/srv/blog".to_owned(),
            vec![yerd_core::ResponseHeader::new("Cache-Control", "no-store").unwrap()],
        );
        let toml = c.to_toml().unwrap();
        let back = Config::from_toml(&toml).unwrap();
        assert_eq!(c, back);
        assert_eq!(back.to_toml().unwrap(), toml);
    }

    #[test]
    fn removing_last_response_header_returns_to_byte_identical_default() {
        let mut c = Config::default();
        c.response_headers
            .linked
            .insert("app".to_owned(), Vec::new());
        c.response_headers
            .proxy
            .insert("reverb".to_owned(), Vec::new());
        assert_eq!(c.to_toml().unwrap(), Config::default().to_toml().unwrap());
    }

    #[test]
    fn response_headers_proxy_round_trip() {
        let mut c = Config::default();
        for name in ["reverb", "api.account"] {
            c.proxies
                .push(yerd_core::ProxySite::new(name, upstream("http://127.0.0.1:3000")).unwrap());
        }
        c.response_headers.proxy.insert(
            "reverb".to_owned(),
            vec![
                yerd_core::ResponseHeader::new("Access-Control-Allow-Origin", "*").unwrap(),
                yerd_core::ResponseHeader::new("X-Frame-Options", "DENY").unwrap(),
            ],
        );
        c.response_headers.proxy.insert(
            "api.account".to_owned(),
            vec![yerd_core::ResponseHeader::new("Cache-Control", "no-store").unwrap()],
        );
        let toml = c.to_toml().unwrap();
        assert!(
            toml.contains("[[response_headers.proxy.reverb]]"),
            "got: {toml}"
        );
        assert!(
            toml.contains("[[response_headers.proxy.\"api.account\"]]"),
            "got: {toml}"
        );
        let back = Config::from_toml(&toml).unwrap();
        assert_eq!(back.response_headers, c.response_headers);
        assert_eq!(back.to_toml().unwrap(), toml);
    }

    #[test]
    fn response_headers_proxy_orphan_key_is_tolerated() {
        let mut c = Config::default();
        c.response_headers.proxy.insert(
            "ghost".to_owned(),
            vec![yerd_core::ResponseHeader::new("X-A", "1").unwrap()],
        );
        assert!(c.validate().is_ok());
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back.response_headers.proxy.len(), 1);
    }

    #[test]
    fn validate_rejects_unknown_response_header_site() {
        let mut c = Config::default();
        c.response_headers.linked.insert(
            "ghost".to_owned(),
            vec![yerd_core::ResponseHeader::new("X-A", "1").unwrap()],
        );
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::ResponseHeaderUnknownSite,
            }) => {}
            other => panic!("expected ResponseHeaderUnknownSite, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_duplicate_response_header_name_ignoring_case() {
        let mut c = Config::default();
        c.linked.push(linked_site("app", "/srv/app"));
        c.response_headers.parked.insert(
            "/srv/blog".to_owned(),
            vec![
                yerd_core::ResponseHeader::new("X-A", "1").unwrap(),
                yerd_core::ResponseHeader::new("x-a", "2").unwrap(),
            ],
        );
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::ResponseHeaderDuplicateName,
            }) => {}
            other => panic!("expected ResponseHeaderDuplicateName, got {other:?}"),
        }
        c.response_headers.parked.clear();
        c.response_headers.proxy.insert(
            "reverb".to_owned(),
            vec![
                yerd_core::ResponseHeader::new("X-A", "1").unwrap(),
                yerd_core::ResponseHeader::new("X-a", "2").unwrap(),
            ],
        );
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::ResponseHeaderDuplicateName,
            }) => {}
            other => panic!("expected ResponseHeaderDuplicateName, got {other:?}"),
        }
        c.response_headers.proxy.clear();
        c.response_headers.linked.insert(
            "app".to_owned(),
            vec![
                yerd_core::ResponseHeader::new("Access-Control-Allow-Origin", "*").unwrap(),
                yerd_core::ResponseHeader::new("ACCESS-CONTROL-ALLOW-ORIGIN", "x").unwrap(),
            ],
        );
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::ResponseHeaderDuplicateName,
            }) => {}
            other => panic!("expected ResponseHeaderDuplicateName, got {other:?}"),
        }
    }

    #[test]
    fn parse_rejects_bad_response_headers() {
        for entry in [
            "name = \"Content-Length\"\nvalue = \"5\"\n",
            "name = \"X-A\"\nvalue = \"a\\u0001b\"\n",
        ] {
            let s = format!("version = 25\n[[response_headers.linked.app]]\n{entry}");
            assert!(
                matches!(Config::from_toml(&s), Err(ConfigError::Core(_))),
                "a hand-edited invalid header must fail at load: {entry}"
            );
        }
    }

    #[test]
    fn validate_rejects_proxy_name_collision_with_linked() {
        let mut c = Config::default();
        c.linked.push(
            yerd_core::Site::linked("reverb", "/srv/reverb", yerd_core::PhpVersion::new(8, 3))
                .unwrap(),
        );
        c.proxies
            .push(yerd_core::ProxySite::new("reverb", upstream("http://127.0.0.1:3000")).unwrap());
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::ProxyNameCollision,
            }) => {}
            other => panic!("expected ProxyNameCollision, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_duplicate_rule_prefix() {
        let mut c = Config::default();
        c.linked.push(linked_site("app", "/srv/app"));
        c.proxy_rules.linked.insert(
            "app".to_owned(),
            vec![
                yerd_core::ProxyRule::new("/ws", upstream("http://127.0.0.1:3000")).unwrap(),
                yerd_core::ProxyRule::new("/ws/", upstream("http://127.0.0.1:3001")).unwrap(),
            ],
        );
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::ProxyRuleDuplicatePrefix,
            }) => {}
            other => panic!("expected ProxyRuleDuplicatePrefix, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_proxy_rule_dangling_linked_site() {
        let mut c = Config::default();
        c.proxy_rules.linked.insert(
            "ghost".to_owned(),
            vec![yerd_core::ProxyRule::new("/ws", upstream("http://127.0.0.1:3000")).unwrap()],
        );
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::ProxyRuleUnknownSite,
            }) => {}
            other => panic!("expected ProxyRuleUnknownSite, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_proxy_rule_miscased_linked_site() {
        let mut c = Config::default();
        c.linked.push(linked_site("myapp", "/srv/myapp"));
        c.proxy_rules.linked.insert(
            "MyApp".to_owned(),
            vec![yerd_core::ProxyRule::new("/ws", upstream("http://127.0.0.1:3000")).unwrap()],
        );
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::ProxyRuleUnknownSite,
            }) => {}
            other => panic!("expected ProxyRuleUnknownSite, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_tld_target() {
        let mut c = Config::default();
        c.proxies
            .push(yerd_core::ProxySite::new("loop", upstream("http://other.test")).unwrap());
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::ProxyTargetLoop,
            }) => {}
            other => panic!("expected ProxyTargetLoop, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_http_zero() {
        let mut c = Config::default();
        c.ports.http = 0;
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::HttpPortZero,
            }) => {}
            other => panic!("expected HttpPortZero, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_https_zero() {
        let mut c = Config::default();
        c.ports.https = 0;
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::HttpsPortZero,
            }) => {}
            other => panic!("expected HttpsPortZero, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_privileged_fallback_port() {
        let mut c = Config::default();
        c.ports.fallback_http = 80;
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::FallbackPortPrivileged,
            }) => {}
            other => panic!("expected FallbackPortPrivileged, got {other:?}"),
        }
        let mut c = Config::default();
        c.ports.fallback_https = 443;
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::FallbackPortPrivileged,
            }) => {}
            other => panic!("expected FallbackPortPrivileged, got {other:?}"),
        }
    }

    #[test]
    fn validate_accepts_1024_fallback_boundary() {
        let mut c = Config::default();
        c.ports.fallback_http = 1024;
        c.ports.fallback_https = 1025;
        c.validate().unwrap();
    }

    #[test]
    fn validate_rejects_equal_fallback_ports() {
        let mut c = Config::default();
        c.ports.fallback_http = 9000;
        c.ports.fallback_https = 9000;
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::FallbackPortsEqual,
            }) => {}
            other => panic!("expected FallbackPortsEqual, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_zero_mail_port() {
        let mut c = Config::default();
        c.mail.port = 0;
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::MailPortZero,
            }) => {}
            other => panic!("expected MailPortZero, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_zero_dumps_port() {
        let mut c = Config::default();
        c.dumps.port = 0;
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::DumpsPortZero,
            }) => {}
            other => panic!("expected DumpsPortZero, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_equal_http_https() {
        let mut c = Config::default();
        c.ports.http = 8000;
        c.ports.https = 8000;
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::HttpHttpsPortsEqual,
            }) => {}
            other => panic!("expected HttpHttpsPortsEqual, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_duplicate_linked_name() {
        let mut c = Config::default();
        let s1 = yerd_core::Site::linked("api", "/a", yerd_core::PhpVersion::new(8, 3)).unwrap();
        let s2 = yerd_core::Site::linked("api", "/b", yerd_core::PhpVersion::new(8, 3)).unwrap();
        c.linked.push(s1);
        c.linked.push(s2);
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::DuplicateLinkedSite,
            }) => {}
            other => panic!("expected DuplicateLinkedSite, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_empty_parked_path() {
        let mut c = Config::default();
        c.parked.paths.insert(String::new());
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::ParkedPathEmpty,
            }) => {}
            other => panic!("expected ParkedPathEmpty, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_unknown_service() {
        let mut c = Config::default();
        c.services
            .instances
            .insert("sqlserver".to_string(), ServiceInstance::default());
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::UnknownService,
            }) => {}
            other => panic!("expected UnknownService, got {other:?}"),
        }
    }

    #[test]
    fn validate_accepts_each_known_single_service() {
        for s in KNOWN_SINGLE_SERVICES {
            let mut c = Config::default();
            c.services
                .instances
                .insert((*s).to_string(), ServiceInstance::default());
            c.validate().unwrap_or_else(|e| panic!("rejected {s}: {e}"));
        }
    }

    #[test]
    fn clickhouse_is_a_known_single_service() {
        assert!(KNOWN_SINGLE_SERVICES.contains(&"clickhouse"));
    }

    #[test]
    fn elasticsearch_is_a_known_single_service() {
        assert!(KNOWN_SINGLE_SERVICES.contains(&"elasticsearch"));
    }

    #[test]
    fn validate_accepts_per_site_wire_id() {
        let mut c = Config::default();
        c.services.instances.insert(
            "reverb:blog".to_string(),
            ServiceInstance {
                site: Some("blog".to_string()),
                enabled: false,
                ..ServiceInstance::default()
            },
        );
        c.validate().expect("reverb:blog should validate");
    }

    #[test]
    fn validate_rejects_per_site_type_without_suffix() {
        let mut c = Config::default();
        c.services
            .instances
            .insert("reverb".to_string(), ServiceInstance::default());
        assert!(matches!(
            c.validate(),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::UnknownService,
            })
        ));
    }

    #[test]
    fn validate_rejects_single_type_with_suffix() {
        let mut c = Config::default();
        c.services
            .instances
            .insert("mysql:x".to_string(), ServiceInstance::default());
        assert!(matches!(
            c.validate(),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::UnknownService,
            })
        ));
    }

    #[test]
    fn validate_rejects_site_field_mismatching_key() {
        let mut c = Config::default();
        c.services.instances.insert(
            "reverb:blog".to_string(),
            ServiceInstance {
                site: Some("shop".to_string()),
                ..ServiceInstance::default()
            },
        );
        assert!(matches!(
            c.validate(),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::UnknownService,
            })
        ));
    }

    #[test]
    fn reverb_wire_default_enabled_is_false_when_absent() {
        let toml = "version = 14\n[services.\"reverb:blog\"]\nsite = \"blog\"\n";
        let c = Config::from_toml(toml).expect("parses");
        let inst = c.services.instances.get("reverb:blog").expect("present");
        assert!(
            !inst.enabled,
            "reverb autostart must default off when absent"
        );
    }

    #[test]
    fn engine_wire_default_enabled_is_true_when_absent() {
        let toml = "version = 14\n[services.redis]\n";
        let c = Config::from_toml(toml).expect("parses");
        let inst = c.services.instances.get("redis").expect("present");
        assert!(inst.enabled, "engine autostart must default on when absent");
    }

    #[test]
    fn explicit_enabled_is_preserved_across_roundtrip() {
        let toml = "version = 14\n[services.\"reverb:blog\"]\nsite = \"blog\"\nenabled = true\n";
        let c = Config::from_toml(toml).expect("parses");
        assert!(c.services.instances.get("reverb:blog").unwrap().enabled);
        let back = c.to_toml().expect("serialises");
        let c2 = Config::from_toml(&back).expect("reparses");
        assert!(c2.services.instances.get("reverb:blog").unwrap().enabled);
    }

    /// Load-time leniency, matching the per-version directives tables: a
    /// reserved directive, a malformed name, and a value carrying a control
    /// character are each dropped without failing the load, and a service type
    /// with no dialect keeps none at all.
    #[test]
    fn invalid_service_overrides_are_dropped_leniently() {
        let toml = "version = 22\n[services.mysql.overrides]\n\
                    max_connections = \"500\"\n\
                    \"bind-address\" = \"0.0.0.0\"\n\
                    \"1bad\" = \"x\"\n\
                    sql_mode = \"a\\nb\"\n\
                    [services.meilisearch.overrides]\n\
                    max_connections = \"500\"\n";
        let c = Config::from_toml(toml).expect("parses");
        let mysql = c.services.instances.get("mysql").expect("present");
        assert_eq!(mysql.overrides.len(), 1);
        assert_eq!(
            mysql.overrides.get("max_connections").map(String::as_str),
            Some("500")
        );
        let meili = c.services.instances.get("meilisearch").expect("present");
        assert!(meili.overrides.is_empty());
    }

    /// The `-`/`_` spellings `mysqld` treats interchangeably are both reserved,
    /// so neither can smuggle a Yerd-managed directive past the load filter.
    #[test]
    fn reserved_service_overrides_are_dropped_in_either_spelling() {
        let toml = "version = 22\n[services.mariadb.overrides]\n\
                    bind_address = \"0.0.0.0\"\n\
                    \"log-error\" = \"/tmp/x.log\"\n";
        let c = Config::from_toml(toml).expect("parses");
        assert!(c
            .services
            .instances
            .get("mariadb")
            .expect("present")
            .overrides
            .is_empty());
    }

    #[test]
    fn validate_returns_first_failure_in_documented_order() {
        let mut c = Config::default();
        c.ports.http = 0;
        let s1 = yerd_core::Site::linked("api", "/a", yerd_core::PhpVersion::new(8, 3)).unwrap();
        let s2 = yerd_core::Site::linked("api", "/b", yerd_core::PhpVersion::new(8, 3)).unwrap();
        c.linked.push(s1);
        c.linked.push(s2);
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::HttpPortZero,
            }) => {}
            other => panic!("(a) expected HttpPortZero, got {other:?}"),
        }

        let mut c = Config::default();
        c.ports.http = 9000;
        c.ports.https = 9000;
        let s1 = yerd_core::Site::linked("api", "/a", yerd_core::PhpVersion::new(8, 3)).unwrap();
        let s2 = yerd_core::Site::linked("api", "/b", yerd_core::PhpVersion::new(8, 3)).unwrap();
        c.linked.push(s1);
        c.linked.push(s2);
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::HttpHttpsPortsEqual,
            }) => {}
            other => panic!("(b) expected HttpHttpsPortsEqual, got {other:?}"),
        }

        let mut c = Config::default();
        let s1 = yerd_core::Site::linked("api", "/a", yerd_core::PhpVersion::new(8, 3)).unwrap();
        let s2 = yerd_core::Site::linked("api", "/b", yerd_core::PhpVersion::new(8, 3)).unwrap();
        c.linked.push(s1);
        c.linked.push(s2);
        c.parked.paths.insert(String::new());
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::DuplicateLinkedSite,
            }) => {}
            other => panic!("(c) expected DuplicateLinkedSite, got {other:?}"),
        }

        let mut c = Config::default();
        c.parked.paths.insert(String::new());
        c.overrides
            .insert(String::new(), crate::SiteOverride::default());
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::ParkedPathEmpty,
            }) => {}
            other => panic!("(d) expected ParkedPathEmpty, got {other:?}"),
        }

        let mut c = Config::default();
        c.overrides
            .insert(String::new(), crate::SiteOverride::default());
        c.services
            .instances
            .insert("sqlserver".to_string(), ServiceInstance::default());
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::OverridePathEmpty,
            }) => {}
            other => panic!("(f) expected OverridePathEmpty, got {other:?}"),
        }

        let mut c = Config::default();
        c.services
            .instances
            .insert("sqlserver".to_string(), ServiceInstance::default());
        c.php
            .settings
            .insert("memory_limit".to_string(), "bogus".to_string());
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::UnknownService,
            }) => {}
            other => panic!("(e) expected UnknownService, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_unsupported_and_bad_php_setting() {
        let mut c = Config::default();
        c.php
            .settings
            .insert("allow_url_fopen".to_string(), "1".to_string());
        assert!(matches!(
            c.validate(),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::InvalidPhpSetting,
            })
        ));

        let mut c = Config::default();
        c.php
            .settings
            .insert("memory_limit".to_string(), "256M; evil".to_string());
        assert!(matches!(
            c.validate(),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::InvalidPhpSetting,
            })
        ));

        let mut c = Config::default();
        c.php
            .settings
            .insert("ffi.enable".to_string(), "preload".to_string());
        assert!(matches!(
            c.validate(),
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::InvalidPhpSetting,
            })
        ));
    }

    #[test]
    fn default_config_omits_dumps_table() {
        let s = Config::default().to_toml().unwrap();
        assert!(
            !s.contains("[dumps]"),
            "default config must omit the dumps table; got: {s}"
        );
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(back.dumps, crate::DumpsSection::default());
    }

    #[test]
    fn dumps_section_round_trips_through_toml() {
        let mut c = Config::default();
        c.dumps.enabled = true;
        c.dumps.port = 2400;
        c.dumps.features.insert("queries".to_string(), false);
        let s = c.to_toml().unwrap();
        assert!(s.contains("[dumps]"), "expected [dumps] table; got: {s}");
        let back = Config::from_toml(&s).unwrap();
        assert_eq!(back, c);
        assert_eq!(back.dumps.port, 2400);
        assert!(back.dumps.enabled);
        assert_eq!(back.dumps.features.get("queries"), Some(&false));
    }

    #[test]
    fn v3_config_without_dumps_migrates_to_default_dumps() {
        let c = Config::from_toml("version = 3\n").unwrap();
        assert_eq!(c.dumps, crate::DumpsSection::default());
    }

    #[test]
    fn php_extensions_round_trip_and_default_name() {
        let s = "version = 10\n[php]\ndefault = \"8.3\"\n\
                 [[php.extensions.\"8.5\"]]\n\
                 path = \"/opt/php/pecl/scrypt.so\"\nzend = false\n";
        let c = Config::from_toml(s).unwrap();
        let v = c
            .php
            .extensions
            .get(&yerd_core::PhpVersion::new(8, 5))
            .unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].name, "scrypt");
        assert_eq!(v[0].path, "/opt/php/pecl/scrypt.so");
        assert!(!v[0].zend);
    }

    #[test]
    fn version_settings_and_directives_round_trip() {
        let s = "version = 18\n[php]\ndefault = \"8.3\"\n\
                 [php.version_settings.\"8.3\"]\nmemory_limit = \"1G\"\n\
                 [php.directives.\"8.3\"]\n\"xdebug.mode\" = \"debug\"\n";
        let c = Config::from_toml(s).unwrap();
        let v83 = yerd_core::PhpVersion::new(8, 3);
        assert_eq!(
            c.php
                .version_settings
                .get(&v83)
                .and_then(|m| m.get("memory_limit"))
                .map(String::as_str),
            Some("1G")
        );
        assert_eq!(
            c.php
                .directives
                .get(&v83)
                .and_then(|m| m.get("xdebug.mode"))
                .map(String::as_str),
            Some("debug")
        );
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    /// Load-time leniency: invalid or reserved entries inside the per-version
    /// tables are dropped without failing the load, while valid siblings
    /// survive. Strictness lives at set time (CLI/daemon), not here - a bad
    /// hand-edit must never stop the daemon.
    #[test]
    fn invalid_version_settings_and_directives_entries_are_dropped_leniently() {
        let s = "version = 16\n[php]\ndefault = \"8.3\"\n\
                 [php.version_settings.\"8.3\"]\n\
                 memory_limit = \"1G\"\n\
                 allow_url_fopen = \"1\"\n\
                 max_execution_time = \"bogus\"\n\
                 \"ffi.enable\" = \"preload\"\n\
                 [php.directives.\"8.3\"]\n\
                 \"xdebug.mode\" = \"debug\"\n\
                 \"1bad\" = \"x\"\n\
                 \"opcache.bad\" = \"a;b\"\n\
                 extension = \"/evil.so\"\n\
                 memory_limit = \"2G\"\n\
                 \"ffi.enable\" = \"true\"\n";
        let c = Config::from_toml(s).unwrap();
        let v83 = yerd_core::PhpVersion::new(8, 3);
        let vs = c.php.version_settings.get(&v83).unwrap();
        assert_eq!(vs.len(), 1);
        assert_eq!(vs.get("memory_limit").map(String::as_str), Some("1G"));
        let dirs = c.php.directives.get(&v83).unwrap();
        assert_eq!(dirs.len(), 1);
        assert_eq!(dirs.get("xdebug.mode").map(String::as_str), Some("debug"));
    }

    /// A table whose entries are all dropped disappears entirely, and a bad
    /// version key still errors (matching `convert_extensions`).
    #[test]
    fn fully_invalid_version_tables_vanish_and_bad_version_key_errors() {
        let s = "version = 16\n[php]\ndefault = \"8.3\"\n\
                 [php.version_settings.\"8.3\"]\nallow_url_fopen = \"1\"\n\
                 [php.directives.\"8.3\"]\nextension = \"/evil.so\"\n";
        let c = Config::from_toml(s).unwrap();
        assert!(c.php.version_settings.is_empty());
        assert!(c.php.directives.is_empty());

        let bad = "version = 16\n[php]\ndefault = \"8.3\"\n\
                   [php.version_settings.\"eight\"]\nmemory_limit = \"1G\"\n";
        assert!(Config::from_toml(bad).is_err());
        let bad2 = "version = 16\n[php]\ndefault = \"8.3\"\n\
                    [php.directives.\"eight\"]\n\"xdebug.mode\" = \"debug\"\n";
        assert!(Config::from_toml(bad2).is_err());
    }

    #[test]
    fn pool_settings_round_trip() {
        let s = "version = 20\n[php]\ndefault = \"8.3\"\n\
                 [php.pool.\"8.3\"]\nmax_children = \"32\"\n";
        let c = Config::from_toml(s).unwrap();
        let v83 = yerd_core::PhpVersion::new(8, 3);
        assert_eq!(
            c.php
                .pool
                .get(&v83)
                .and_then(|m| m.get("max_children"))
                .map(String::as_str),
            Some("32")
        );
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    /// Same load-time leniency as the directives tables: an out-of-range or
    /// unparseable value, or a pool setting Yerd does not expose, is dropped
    /// rather than failing the load.
    #[test]
    fn invalid_pool_entries_are_dropped_leniently() {
        let s = "version = 20\n[php]\ndefault = \"8.3\"\n\
                 [php.pool.\"8.3\"]\n\
                 max_children = \"32\"\n\
                 start_servers = \"4\"\n\
                 [php.pool.\"8.4\"]\n\
                 max_children = \"0\"\n\
                 [php.pool.\"8.5\"]\n\
                 max_children = \"2000\"\n\
                 [php.pool.\"8.2\"]\n\
                 max_children = \"abc\"\n";
        let c = Config::from_toml(s).unwrap();
        let v83 = yerd_core::PhpVersion::new(8, 3);
        let pool = c.php.pool.get(&v83).unwrap();
        assert_eq!(pool.len(), 1);
        assert_eq!(pool.get("max_children").map(String::as_str), Some("32"));
        for (major, minor) in [(8, 4), (8, 5), (8, 2)] {
            assert!(
                !c.php
                    .pool
                    .contains_key(&yerd_core::PhpVersion::new(major, minor)),
                "{major}.{minor}"
            );
        }
    }

    #[test]
    fn bad_pool_version_key_errors() {
        let bad = "version = 20\n[php]\ndefault = \"8.3\"\n\
                   [php.pool.\"eight\"]\nmax_children = \"32\"\n";
        assert!(Config::from_toml(bad).is_err());
    }

    #[test]
    fn xdebug_round_trip() {
        let s = "version = 29\n[php]\ndefault = \"8.3\"\n\
                 [php.xdebug.\"8.4\"]\nenabled = true\n\
                 modes = [\"trace\", \"debug\", \"trace\"]\nstart = \"trigger\"\n";
        let c = Config::from_toml(s).unwrap();
        let got = c.php.xdebug.get(&yerd_core::PhpVersion::new(8, 4)).unwrap();
        assert_eq!(
            *got,
            yerd_core::XdebugSettings {
                enabled: true,
                modes: vec![yerd_core::XdebugMode::Debug, yerd_core::XdebugMode::Trace],
                start: yerd_core::XdebugStart::Trigger,
            }
        );
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    /// A hand-edited typo in a `[php.xdebug]` entry drops that entry rather
    /// than failing the load, while valid siblings survive.
    #[test]
    fn invalid_xdebug_entries_are_dropped_leniently() {
        let s = "version = 29\n[php]\ndefault = \"8.3\"\n\
                 [php.xdebug.\"8.2\"]\nenabled = true\nmodes = []\nstart = \"always\"\n\
                 [php.xdebug.\"8.3\"]\nenabled = true\nmodes = [\"off\"]\nstart = \"always\"\n\
                 [php.xdebug.\"8.4\"]\nenabled = true\nmodes = [\"debug\"]\nstart = \"always\"\n\
                 [php.xdebug.\"8.5\"]\nenabled = true\nmodes = [\"debug\"]\nstart = \"sometimes\"\n\
                 [php.xdebug.\"8.1\"]\nenabled = true\nmodes = [\"debug\"]\nstart = \"always\"\n\
                 [php.xdebug.\"8.6\"]\nenabled = true\nmodes = [\"debug\"]\n";
        let c = Config::from_toml(s).unwrap();
        let kept: Vec<_> = c.php.xdebug.keys().copied().collect();
        assert_eq!(kept, vec![yerd_core::PhpVersion::new(8, 4)]);
    }

    #[test]
    fn xdebug_entries_equal_to_the_default_are_dropped_at_load() {
        let s = "version = 29\n[php]\ndefault = \"8.3\"\n\
                 [php.xdebug.\"8.3\"]\nenabled = false\nmodes = [\"debug\"]\nstart = \"always\"\n\
                 [php.xdebug.\"8.4\"]\nenabled = false\nmodes = [\"debug\", \"debug\"]\nstart = \"always\"\n\
                 [php.xdebug.\"8.5\"]\nenabled = false\nmodes = [\"profile\"]\nstart = \"always\"\n";
        let c = Config::from_toml(s).unwrap();
        let kept: Vec<_> = c.php.xdebug.keys().copied().collect();
        assert_eq!(kept, vec![yerd_core::PhpVersion::new(8, 5)]);
    }

    #[test]
    fn bad_xdebug_version_key_errors() {
        let bad = "version = 29\n[php]\ndefault = \"8.3\"\n\
                   [php.xdebug.\"eight\"]\nenabled = true\nmodes = [\"debug\"]\nstart = \"always\"\n";
        assert!(Config::from_toml(bad).is_err());
    }

    #[test]
    fn unknown_xdebug_field_fails_the_load() {
        let bad = "version = 29\n[php]\ndefault = \"8.3\"\n\
                   [php.xdebug.\"8.4\"]\nenabled = true\nmodes = [\"debug\"]\nstart = \"always\"\nport = 9000\n";
        assert!(Config::from_toml(bad).is_err());
    }

    #[test]
    fn validate_rejects_invalid_extension_path() {
        let mut c = Config::default();
        c.php.extensions.insert(
            yerd_core::PhpVersion::new(8, 5),
            vec![crate::ExtEntry {
                name: "scrypt".to_string(),
                path: "relative/scrypt.so".to_string(),
                zend: false,
            }],
        );
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::InvalidPhpExtension,
            }) => {}
            other => panic!("expected InvalidPhpExtension, got {other:?}"),
        }
    }

    #[test]
    fn validate_rejects_duplicate_extension_name_within_version() {
        let mut c = Config::default();
        c.php.extensions.insert(
            yerd_core::PhpVersion::new(8, 5),
            vec![
                crate::ExtEntry {
                    name: "dup".to_string(),
                    path: "/a/one.so".to_string(),
                    zend: false,
                },
                crate::ExtEntry {
                    name: "dup".to_string(),
                    path: "/a/two.so".to_string(),
                    zend: false,
                },
            ],
        );
        match c.validate() {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::DuplicateExtensionName,
            }) => {}
            other => panic!("expected DuplicateExtensionName, got {other:?}"),
        }
    }

    #[test]
    fn php_settings_round_trip_through_toml() {
        let mut c = Config::default();
        c.php
            .settings
            .insert("memory_limit".to_string(), "512M".to_string());
        c.php
            .settings
            .insert("max_execution_time".to_string(), "300".to_string());
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }
    #[test]
    fn network_section_absent_loads_default() {
        let c = Config::from_toml("version = 28\n").unwrap();
        assert_eq!(c.network, crate::NetworkSection::default());
    }

    #[test]
    fn manual_network_section_round_trips() {
        let toml = "version = 28\n[network]\nmode = \"manual\"\nhttp_proxy = \"proxy:3128\"\nhttps_proxy = \"https://u:p@s:8443\"\nno_proxy = [\"*.corp.com\", \"<local>\"]\n";
        let c = Config::from_toml(toml).unwrap();
        assert_eq!(
            c.network.mode,
            yerd_core::network::OutboundProxyMode::Manual
        );
        assert_eq!(
            c.network
                .http_proxy
                .as_ref()
                .map(yerd_core::network::ProxyUrl::as_str),
            Some("http://proxy:3128")
        );
        assert_eq!(c.network.no_proxy, vec![".corp.com".to_string()]);
        let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn bad_proxy_url_is_rejected_without_echo() {
        let toml =
            "version = 28\n[network]\nmode = \"manual\"\nhttp_proxy = \"socks5://u:hunter2@x:1\"\n";
        let err = Config::from_toml(toml).unwrap_err();
        assert!(matches!(err, ConfigError::Core(_)), "{err:?}");
        assert!(!err.to_string().contains("hunter2"));
    }

    #[test]
    fn manual_network_without_url_is_rejected() {
        let toml = "version = 28\n[network]\nmode = \"manual\"\n";
        match Config::from_toml(toml) {
            Err(ConfigError::Validate {
                reason: ValidateErrorReason::ManualProxyMissingUrl,
            }) => {}
            other => panic!("expected ManualProxyMissingUrl, got {other:?}"),
        }
    }

    #[test]
    fn network_debug_hides_password() {
        let toml =
            "version = 28\n[network]\nmode = \"manual\"\nhttp_proxy = \"http://u:hunter2@x:1\"\n";
        let c = Config::from_toml(toml).unwrap();
        let dbg = format!("{c:?}");
        assert!(!dbg.contains("hunter2"));
        assert!(dbg.contains("u:***@x:1"));
    }
}
