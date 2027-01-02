//! Public schema types.
//!
//! The public types implement neither `Serialize` nor `Deserialize` directly.
//! Round-trip goes through crate-internal wire mirrors in [`crate::parse`]
//! and [`crate::serialize`]. This keeps the public surface free of an
//! accidental serde contract that downstream consumers might rely on.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use yerd_core::network::{OutboundProxyMode, ProxyUrl};
use yerd_core::site_process::{SiteProcessDefaults, SiteProcessSet};
use yerd_core::tunnel_provider::TunnelProvider;
use yerd_core::worktree::deps::WorktreeBuild;
use yerd_core::worktree::plan::WorktreeDbMode;
use yerd_core::worktree::{WorktreeAddition, WorktreeLocation, WorktreeState};
use yerd_core::ExternalAppPrefs;
use yerd_core::{
    Domain, Language, PhpVersion, ProxyRule, ProxySite, ResponseHeader, RouteRule, Site, SiteKind,
    Tld,
};

/// Top-level on-disk config.
///
/// `version` is private. All `Config` values produced by this build carry
/// `version == crate::CURRENT_VERSION`; there is no public accessor because
/// it would only ever return that constant. Callers wanting the on-disk
/// version should read [`crate::CURRENT_VERSION`] directly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub(crate) version: u32,
    /// TLD served by Yerd's resolver. Default: `"test"`.
    pub tld: Tld,
    /// Loopback UDP/TCP port for the embedded `.test` DNS responder. Default:
    /// [`DEFAULT_DNS_PORT`]. A fixed port (rather than ephemeral) keeps the
    /// resolver config installed by `yerd elevate resolver` valid across daemon
    /// restarts. `0` means "ephemeral" (dev/tests only - not durable).
    pub dns_port: u16,
    /// Self-update release channel: [`DEFAULT_UPDATE_CHANNEL`] (`"stable"`) or
    /// `"edge"`. `stable` tracks the latest non-pre-release; `edge` opts into
    /// pre-releases / release candidates. Read by `yerd update` and the GUI
    /// Settings selector; validated to one of those two values by
    /// [`Config::validate`]. Stored as a `String` (not a typed enum) to avoid a
    /// dependency on the higher-level `yerd-update` crate.
    pub update_channel: String,
    /// Whether the proxy refuses to serve a static asset or execute a script
    /// that is reached via a symlink resolving outside the site's own document
    /// root. Default: `true` (protection on). Set to `false` to allow such
    /// symlinks - e.g. a shared `WordPress` parent theme kept beside the site and
    /// symlinked into `wp-content/themes/`. Read live by `yerd-proxy` via a
    /// shared atomic; toggling it takes effect without a daemon restart. See
    /// [`DEFAULT_SYMLINK_PROTECTION`].
    pub symlink_protection: bool,
    /// Whether `yerd mcp` serves Yerd's tools to local AI agents over MCP.
    /// Default: `false` (opt in from the GUI's Integrations and security settings). The daemon
    /// runs no MCP server itself: it only persists this flag and reports it in
    /// [`yerd_ipc::StatusReport`], which each `yerd mcp` session reads to decide
    /// whether to serve. See [`DEFAULT_MCP_ENABLED`].
    pub mcp_enabled: bool,
    /// Whether Yerd exposes `.test` sites to other devices on the LAN (binds the
    /// web/DNS listeners off loopback and answers `.test` with the host's LAN IP).
    /// Default: `false` - an explicit, security-sensitive opt-in via `yerd lan
    /// enable`. Persisted only; the bind change takes effect on daemon restart.
    /// See [`DEFAULT_LAN_ENABLED`].
    pub lan_enabled: bool,
    /// Port for the LAN remote-device bootstrap endpoint (serves the public CA
    /// and the device installer script; see `yerd remote-setup`). Config-derived
    /// so isolated dev instances don't collide. Default: [`DEFAULT_LAN_SETUP_PORT`].
    pub lan_setup_port: u16,
    /// The user-interface language the daemon, CLI and GUI render in.
    /// `None` until the daemon seeds it from the OS locale on a fresh
    /// install's first start; a migrated pre-v39 config is `en`. Readers
    /// treat `None` as English.
    pub language: Option<Language>,
    /// How many unnamed snapshots to keep per database; older ones are pruned
    /// after each new snapshot. Named snapshots are never pruned. `None` means
    /// [`DEFAULT_DB_SNAPSHOT_KEEP`]; `Some(0)` is rejected by validation.
    pub db_snapshot_keep: Option<u32>,
    /// HTTP / HTTPS listen ports.
    pub ports: Ports,
    /// PHP defaults.
    pub php: PhpSection,
    /// Global and per-project Node selections.
    pub node: NodeSection,
    /// Parked directories.
    pub parked: ParkedSection,
    /// Explicitly linked sites. Order is preserved on round-trip.
    pub linked: Vec<Site>,
    /// Per-site overrides for **parked** sites, keyed by document-root path.
    ///
    /// A parked site is otherwise derived purely from its directory listing, so
    /// it has no persistent record to hold a customised PHP version or HTTPS
    /// flag. Rather than promoting it to a [`Self::linked`] entry (which would
    /// flip its kind), the daemon records the override here and re-applies it
    /// during the directory scan, leaving the site parked. The value struct is
    /// extensible (all-`Option` fields) so future per-site settings slot in
    /// additively.
    ///
    /// The key is the parked site's `document_root` **string, byte-exact and
    /// non-canonical** - see [`SiteOverride`]. `BTreeMap` for stable
    /// serialisation order.
    pub overrides: BTreeMap<String, SiteOverride>,
    /// Optional services.
    pub services: ServicesSection,
    /// Built-in mail-capture SMTP server (Herd-style). Enabled by default.
    pub mail: MailSection,
    /// Extension-capture settings (dumps, queries and other telemetry).
    pub dumps: DumpsSection,
    /// Cloudflare Tunnel persistence (Named Tunnels). Empty by default.
    pub tunnel: TunnelSection,
    /// User-defined site groups and per-site membership. Empty by default.
    pub groups: GroupsSection,
    /// Per-site routable-domain customisations (added/suppressed domains and a
    /// chosen primary), split by site class. Empty by default.
    pub domains: DomainsSection,
    /// Whole-host reverse proxies (`reverb.test` → `http(s)://host:port`). Order
    /// is preserved on round-trip. Empty by default.
    pub proxies: Vec<ProxySite>,
    /// Per-site path-prefix reverse-proxy rules (`app.test/app` → upstream),
    /// split by site class. Empty by default.
    pub proxy_rules: ProxyRulesSection,
    /// Per-site path-prefix routing rules (`app.test/api` → `api/index.php`),
    /// split by site class. Empty by default.
    pub route_rules: RouteRulesSection,
    /// Custom response headers (`Access-Control-Allow-Origin: *`) for sites,
    /// split by site class, and for whole-host proxies. Empty by default.
    pub response_headers: ResponseHeadersSection,
    /// Outbound proxy for Yerd's own downloads and network subprocesses.
    /// Default: system detection.
    pub network: NetworkSection,
    /// Sites the user starred in the GUI. Empty by default.
    pub favourites: FavouritesSection,
    /// When each site was added to Yerd, for the GUI's "Recently added" list.
    /// Empty by default.
    pub added: AddedSection,
    /// Sites with Insights recording on, plus the issue-detection thresholds.
    /// Empty and default by default.
    pub insights: InsightsSection,
    /// Per-site on-demand process definitions (`npm run dev`), split by site
    /// class. Empty by default.
    pub site_processes: SiteProcessesSection,
    /// Global defaults for site processes (idle timeout, hold time, ...).
    /// Built-in values by default, and then the table is not written.
    pub site_process_defaults: SiteProcessDefaults,
    /// Loopback ports assigned to Laravel Rust sites, split by site class.
    /// Empty by default.
    pub laravel_rust: LaravelRustSection,
    /// Loopback ports assigned to Laravel Go sites, split by site class.
    /// Empty by default.
    pub laravel_go: LaravelRustSection,
    /// Settings of the daemon-owned web tools (the Adminer domain). Empty by
    /// default.
    pub web_tools: WebToolsSection,
    /// LAN ports of the sites opened on the LAN (`yerd lan open`), split by
    /// site class. Empty by default.
    pub lan_ports: LanPortsSection,
    /// Preferred editor and terminal, plus per-site editor overrides keyed by
    /// lowercased site name. A GUI overlay like [`FavouritesSection`]: keys are
    /// never validated against live sites. Empty by default.
    pub external_apps: ExternalAppPrefs,
    /// Where Yerd creates a git worktree when no path is given.
    pub worktree_location: WorktreeLocation,
    /// Main checkouts whose worktrees were read successfully at least once.
    /// Worktrees found by a repository's first scan are served but not
    /// provisioned; later ones are provisioned.
    pub scanned_repos: BTreeSet<String>,
    /// The git worktrees Yerd serves, keyed by canonical folder path. Empty by
    /// default.
    pub worktrees: BTreeMap<String, WorktreeEntry>,
    /// The databases Yerd created for worktrees. A record outlives its
    /// worktree, so a kept database can be offered again. Empty by default.
    pub worktree_databases: Vec<WorktreeDatabase>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: crate::CURRENT_VERSION,
            tld: Tld::default(),
            dns_port: DEFAULT_DNS_PORT,
            update_channel: DEFAULT_UPDATE_CHANNEL.to_owned(),
            symlink_protection: DEFAULT_SYMLINK_PROTECTION,
            mcp_enabled: DEFAULT_MCP_ENABLED,
            lan_enabled: DEFAULT_LAN_ENABLED,
            lan_setup_port: DEFAULT_LAN_SETUP_PORT,
            language: None,
            db_snapshot_keep: None,
            ports: Ports::default(),
            php: PhpSection::default(),
            node: NodeSection::default(),
            parked: ParkedSection::default(),
            linked: Vec::new(),
            overrides: BTreeMap::new(),
            services: ServicesSection::default(),
            mail: MailSection::default(),
            dumps: DumpsSection::default(),
            tunnel: TunnelSection::default(),
            groups: GroupsSection::default(),
            domains: DomainsSection::default(),
            proxies: Vec::new(),
            proxy_rules: ProxyRulesSection::default(),
            route_rules: RouteRulesSection::default(),
            response_headers: ResponseHeadersSection::default(),
            network: NetworkSection::default(),
            favourites: FavouritesSection::default(),
            added: AddedSection::default(),
            insights: InsightsSection::default(),
            site_processes: SiteProcessesSection::default(),
            site_process_defaults: SiteProcessDefaults::default(),
            laravel_rust: LaravelRustSection::default(),
            laravel_go: LaravelRustSection::default(),
            web_tools: WebToolsSection::default(),
            lan_ports: LanPortsSection::default(),
            external_apps: ExternalAppPrefs::default(),
            worktree_location: WorktreeLocation::default(),
            scanned_repos: BTreeSet::new(),
            worktrees: BTreeMap::new(),
            worktree_databases: Vec::new(),
        }
    }
}

/// One registered git worktree (see [`Config::worktrees`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeEntry {
    /// The main checkout's canonical path. The parent site is looked up by it,
    /// so renaming or unlinking that site loses nothing.
    pub repo: String,
    /// The branch checked out at the last scan, or the folder name when
    /// detached.
    pub branch: String,
    /// The domain the worktree answers, without the TLD. Fixed at registration.
    pub domain: Domain,
    /// Whether Yerd ran `git worktree add` for it. Only such a worktree is ever
    /// removed by Yerd.
    pub created: bool,
    /// What Yerd added to the site that serves it.
    pub added: BTreeSet<WorktreeAddition>,
    /// Where it is in its life.
    pub state: WorktreeState,
    /// The state to return to once a [`WorktreeState::Missing`] folder is back.
    pub state_before_missing: Option<WorktreeState>,
    /// Why it is [`WorktreeState::Failed`]: the failing step, or `interrupted`.
    pub failure: Option<String>,
    /// The isolated database it uses. `None` means the parent's, or `SQLite`.
    pub database: Option<WorktreeDatabaseRef>,
    /// The choices of an unfinished provisioning job, cleared once
    /// [`WorktreeState::Ready`].
    pub request: WorktreeRequest,
}

/// A database on one of Yerd's services.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct WorktreeDatabaseRef {
    /// The service instance id (`mysql`).
    pub service: String,
    /// The database name.
    pub name: String,
}

/// What an unfinished provisioning job was asked for and how far it got, so
/// `yerd worktree setup` can resume it. `None` means the default applies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorktreeRequest {
    /// The database mode.
    pub db: Option<WorktreeDbMode>,
    /// The build choice.
    pub build: Option<WorktreeBuild>,
    /// Whether to run migrations.
    pub migrate: Option<bool>,
    /// Whether the database step has finished.
    pub database_done: bool,
    /// Whether the seed step has finished.
    pub seed_done: bool,
}

/// A database Yerd created for a worktree (see [`Config::worktree_databases`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeDatabase {
    /// Where it is.
    pub database: WorktreeDatabaseRef,
    /// The main checkout's canonical path.
    pub repo: String,
    /// The branch it was created for.
    pub branch: String,
    /// Whether it was fully loaded. An incomplete one is never offered again
    /// and never dropped.
    pub complete: bool,
}

/// Settings of the daemon-owned web tools (see [`Config::web_tools`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WebToolsSection {
    /// Adminer's settings (`[web_tools.adminer]`).
    pub adminer: WebToolSettings,
}

impl WebToolsSection {
    /// True when every tool has default settings, matching the serialiser,
    /// which then omits the table.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.adminer.is_default()
    }
}

/// One web tool's settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WebToolSettings {
    /// The domain sub-part the tool answers (`db` for `db.test`). `None`
    /// means the tool's default (`adminer`). Never a wildcard.
    pub domain: Option<Domain>,
}

impl WebToolSettings {
    /// True when nothing is customised, so the table is omitted.
    #[must_use]
    pub fn is_default(&self) -> bool {
        self.domain.is_none()
    }
}

/// The LAN port of each site opened on the LAN (see [`Config::lan_ports`]).
///
/// Keyed like [`LaravelRustSection`]: **linked** entries by site name,
/// **parked** entries by document-root string (byte-exact). A port is assigned
/// once and kept, so the site's LAN URL survives daemon restarts. Only the
/// sites listed here are served on a LAN port.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LanPortsSection {
    /// Linked-site ports, keyed by site name.
    pub linked: BTreeMap<String, u16>,
    /// Parked-site ports, keyed by document-root string.
    pub parked: BTreeMap<String, u16>,
}

impl LanPortsSection {
    /// True when no site is open on the LAN, matching the serialiser, which
    /// then omits the table.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.linked.is_empty() && self.parked.is_empty()
    }

    /// Every assigned port, linked then parked.
    pub fn ports(&self) -> impl Iterator<Item = u16> + '_ {
        self.linked.values().chain(self.parked.values()).copied()
    }
}

/// Loopback ports of Laravel Rust sites (see [`Config::laravel_rust`]). The
/// same shape also holds Laravel Go ports ([`Config::laravel_go`]).
///
/// Keyed exactly like [`SiteProcessesSection`]: **linked** entries by site
/// name, **parked** entries by document-root string (byte-exact). A port is
/// assigned once and kept, so it survives daemon restarts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaravelRustSection {
    /// Linked-site ports, keyed by site name.
    pub linked: BTreeMap<String, u16>,
    /// Parked-site ports, keyed by document-root string.
    pub parked: BTreeMap<String, u16>,
}

impl LaravelRustSection {
    /// True when no site has a port, matching the serialiser, which then omits
    /// the table.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.linked.is_empty() && self.parked.is_empty()
    }
}

/// Per-site process definitions (see [`Config::site_processes`]).
///
/// Keyed exactly like [`RouteRulesSection`]: **linked** entries by site name,
/// **parked** entries by document-root string (byte-exact, never canonicalised -
/// see [`SiteOverride`]). An entry with no processes, no overrides and no trust
/// digest is equivalent to no entry and is not written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SiteProcessesSection {
    /// Linked-site entries, keyed by site name. `BTreeMap` for stable order.
    pub linked: BTreeMap<String, SiteProcessesConfigEntry>,
    /// Parked-site entries, keyed by document-root string. `BTreeMap` for
    /// stable order.
    pub parked: BTreeMap<String, SiteProcessesConfigEntry>,
}

impl SiteProcessesSection {
    /// True when no entry carries anything worth writing, matching the
    /// serialiser, which prunes such entries and then omits the table.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.linked
            .values()
            .chain(self.parked.values())
            .all(SiteProcessesConfigEntry::is_empty)
    }
}

/// One site's process definitions plus the digest of the project-file
/// `[[processes]]` block the user last confirmed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SiteProcessesConfigEntry {
    /// The validated definitions and per-site overrides.
    pub set: SiteProcessSet,
    /// `sha256:<hex>` of the confirmed `.yerd.toml` `[[processes]]` block, if
    /// the definitions came from one.
    pub project_trust: Option<String>,
}

impl SiteProcessesConfigEntry {
    /// True when the entry has no definitions, no overrides and no digest.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.set.is_empty() && self.project_trust.is_none()
    }
}

/// Per-site path-prefix reverse-proxy rules (see [`Config::proxy_rules`]).
///
/// Split by site class exactly like [`DomainsSection`]: **linked** rules key by
/// site name; **parked** rules key by document-root string (byte-exact, never
/// canonicalised - see [`SiteOverride`]). A site with no rules has no entry, so
/// an uncustomised config omits the whole section. The daemon applies these onto
/// [`yerd_core::SiteRouter`] at build time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProxyRulesSection {
    /// Linked-site rules, keyed by site name. `BTreeMap` for stable order.
    pub linked: BTreeMap<String, Vec<ProxyRule>>,
    /// Parked-site rules, keyed by document-root string. `BTreeMap` for stable
    /// order.
    pub parked: BTreeMap<String, Vec<ProxyRule>>,
}

impl ProxyRulesSection {
    /// True when neither side holds any non-empty rule list - matching the
    /// serialiser, which prunes empty-vector entries, so a section whose only
    /// entries are empty rule lists round-trips as absent (the `[proxy_rules]`
    /// table is omitted and a default config stays byte-stable).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.linked
            .values()
            .chain(self.parked.values())
            .all(Vec::is_empty)
    }
}

/// Per-site path-prefix routing rules (see [`Config::route_rules`]).
///
/// Keyed exactly like [`ProxyRulesSection`]: **linked** rules by site name,
/// **parked** rules by document-root string (byte-exact, never canonicalised -
/// see [`SiteOverride`]). A site with no rules has no entry, so an uncustomised
/// config omits the whole section. The daemon applies these onto
/// [`yerd_core::SiteRouter`] at build time.
///
/// Distinct from [`ProxyRulesSection`]: a proxy rule forwards to an HTTP
/// upstream, a routing rule resolves to a file under the site's served root.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouteRulesSection {
    /// Linked-site rules, keyed by site name. `BTreeMap` for stable order.
    pub linked: BTreeMap<String, Vec<RouteRule>>,
    /// Parked-site rules, keyed by document-root string. `BTreeMap` for stable
    /// order.
    pub parked: BTreeMap<String, Vec<RouteRule>>,
}

impl RouteRulesSection {
    /// True when neither side holds any non-empty rule list - matching the
    /// serialiser, which prunes empty-vector entries, so a section whose only
    /// entries are empty rule lists round-trips as absent.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.linked
            .values()
            .chain(self.parked.values())
            .all(Vec::is_empty)
    }
}

/// Custom response headers for sites and whole-host proxies (see
/// [`Config::response_headers`]).
///
/// Keyed exactly like [`RouteRulesSection`]: **linked** headers by site name,
/// **parked** headers by document-root string (byte-exact, never canonicalised -
/// see [`SiteOverride`]), and **proxy** headers by proxy name like
/// [`DomainsSection::proxy`]. A site or proxy with no headers has no entry, so an
/// uncustomised config omits the whole section. The daemon applies these onto
/// [`yerd_core::SiteRouter`] at build time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResponseHeadersSection {
    /// Linked-site headers, keyed by site name. `BTreeMap` for stable order.
    pub linked: BTreeMap<String, Vec<ResponseHeader>>,
    /// Parked-site headers, keyed by document-root string. `BTreeMap` for
    /// stable order.
    pub parked: BTreeMap<String, Vec<ResponseHeader>>,
    /// Whole-host proxy headers, keyed by proxy name (name-stable, like
    /// [`DomainsSection::proxy`]). A key naming no current proxy is inert and
    /// tolerated, as in `[domains.proxy]`. `BTreeMap` for stable order.
    pub proxy: BTreeMap<String, Vec<ResponseHeader>>,
}

/// Per-site routable-domain customisations (see [`Config::domains`]).
///
/// A site answers only its **effective** domain set, computed as
/// `(default apex - suppressed) + added` (see
/// [`yerd_core::effective_domains`]). Only the *delta* from the default is
/// stored, so an uncustomised site has no entry and the whole section is omitted
/// from a default config.
///
/// Split by site class to mirror the existing storage idioms: **linked** sites
/// are name-stable so they key by site name (like [`Config::linked`]); **parked**
/// sites are directory-derived so they key by document-root string (like
/// [`Config::overrides`]), which survives a directory rename without
/// misattributing a routing set. Whole-host proxies are name-stable and
/// config-resident, so they key by proxy name like linked sites.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DomainsSection {
    /// Linked-site deltas, keyed by site name. `BTreeMap` for stable order.
    pub linked: BTreeMap<String, DomainDelta>,
    /// Parked-site deltas, keyed by document-root string (byte-exact, never
    /// canonicalised - see [`SiteOverride`]). `BTreeMap` for stable order.
    pub parked: BTreeMap<String, DomainDelta>,
    /// Whole-host proxy deltas, keyed by proxy name (name-stable, like
    /// [`DomainsSection::linked`]). `BTreeMap` for stable order.
    pub proxy: BTreeMap<String, DomainDelta>,
}

impl DomainsSection {
    /// True when there are no linked, parked, and proxy deltas, letting the
    /// serialiser omit the `[domains]` table so a default config stays
    /// byte-stable.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.linked.is_empty() && self.parked.is_empty() && self.proxy.is_empty()
    }
}

/// One site's routable-domain delta from its default (apex-only) set.
///
/// Extensible/all-defaultable so future per-site domain settings slot in
/// additively. An all-empty delta is equivalent to no entry and should be pruned
/// by the writer (the daemon) rather than persisted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DomainDelta {
    /// Domains added on top of the default apex (exact or single-label wildcard).
    pub added: Vec<Domain>,
    /// Default domains (only ever the apex) the user suppressed.
    pub suppressed: Vec<Domain>,
    /// The chosen primary (canonical) domain, or `None` to derive it. Must be an
    /// exact (non-wildcard) domain when set.
    pub primary: Option<Domain>,
}

impl DomainDelta {
    /// True when the delta carries no customisation (equivalent to no entry).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.suppressed.is_empty() && self.primary.is_none()
    }
}

/// User-defined site groups (see [`Config::groups`]).
///
/// Purely an organisational overlay for the GUI's Sites view: groups do not
/// affect routing. Modeled on [`TunnelSection`] - membership is keyed by
/// **site name** (not document-root) so a site's group applies to parked and
/// linked sites alike, without touching the [`Site`] wire shape. Both fields
/// are empty by default, so a config without a `[groups]` table is the common
/// case.
///
/// The synthetic "Unallocated" bucket (sites with no membership) lives only in
/// the GUI and is never stored here; the name `Unallocated` is reserved and
/// rejected by [`Config::validate`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroupsSection {
    /// Group display names in display order; the index is the ordering. Names
    /// are arbitrary display strings (deduplicated ASCII-case-insensitively).
    pub order: Vec<String>,
    /// Per-site group membership, by site name → group name. A site maps to at
    /// most one group; an absent key means "Unallocated". `BTreeMap` for stable
    /// serialisation order.
    pub members: BTreeMap<String, String>,
}

impl GroupsSection {
    /// True when there are no groups and no memberships - lets the serialiser
    /// omit the `[groups]` table entirely so a default config stays byte-stable.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.order.is_empty() && self.members.is_empty()
    }
}

/// Favourite (starred) sites (see [`Config::favourites`]).
///
/// A GUI overlay like [`GroupsSection`]: keyed by lowercased site name and never
/// validated against live sites, so a favourite for a site that later
/// disappears is simply ignored.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FavouritesSection {
    /// Lowercased names of the favourite sites.
    pub sites: BTreeSet<String>,
}

impl FavouritesSection {
    /// True when no site is a favourite, so the serialiser omits the
    /// `[favourites]` table and a default config stays byte-stable.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sites.is_empty()
    }
}

/// Insights recording (see [`Config::insights`]).
///
/// `sites` is a GUI overlay like [`FavouritesSection`]: lowercased site names,
/// never validated against live sites, so an entry for a site that later
/// disappears is simply ignored.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InsightsSection {
    /// Lowercased names of the sites with Insights recording on.
    pub sites: BTreeSet<String>,
    /// Issue-detection thresholds.
    pub thresholds: InsightsThresholds,
}

impl InsightsSection {
    /// True when no site records and the thresholds are the defaults, so the
    /// serialiser omits the `[insights]` table and a default config stays
    /// byte-stable.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sites.is_empty() && self.thresholds == InsightsThresholds::default()
    }
}

/// Persisted Insights issue-detection thresholds. Every value must be at least
/// 1, and `duplicate_min` at least 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InsightsThresholds {
    /// Minimum repeats of one query shape from one call site to flag an N+1.
    pub n_plus_one_min: u32,
    /// Minimum identical queries (same SQL and bindings) to flag a duplicate.
    pub duplicate_min: u32,
    /// A query slower than this many milliseconds is flagged as slow.
    pub slow_query_ms: u32,
    /// A read without `LIMIT` returning at least this many rows is flagged.
    pub large_read_rows: u32,
    /// A request running more than this many queries is flagged.
    pub max_queries: u32,
}

impl Default for InsightsThresholds {
    fn default() -> Self {
        Self {
            n_plus_one_min: 5,
            duplicate_min: 2,
            slow_query_ms: 100,
            large_read_rows: 1000,
            max_queries: 50,
        }
    }
}

impl InsightsThresholds {
    /// True when every value is in range: at least 1, `duplicate_min` at
    /// least 2.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.n_plus_one_min >= 1
            && self.duplicate_min >= 2
            && self.slow_query_ms >= 1
            && self.large_read_rows >= 1
            && self.max_queries >= 1
    }
}

/// When each site was added to Yerd (see [`Config::added`]), as Unix seconds.
///
/// A GUI overlay keyed like [`DomainsSection`]: **linked** sites by site name,
/// **parked** sites by document-root string (byte-exact, never canonicalised,
/// like [`Config::overrides`]), so renaming a parked folder never carries a time
/// across to a different site. A value of `0` means the site was already
/// present before Yerd recorded added times; it is kept so the site is not
/// stamped later, but reported as undated.
///
/// `baseline_pending` is filled by the v33 to v34 migration with the parked
/// roots of the upgraded config. While a root is listed, the daemon records the
/// parked sites it finds under that root as `0` instead of "now", so upgrading
/// does not make existing sites look recently added. A root leaves the list once
/// a scan finds it present with at least one site, so a drive that was
/// unmounted during the upgrade is baselined when it comes back. A fresh config
/// never sets it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AddedSection {
    /// Linked-site added times, keyed by site name. `BTreeMap` for stable order.
    pub linked: BTreeMap<String, u64>,
    /// Parked-site first-seen times, keyed by document-root string. `BTreeMap`
    /// for stable order.
    pub parked: BTreeMap<String, u64>,
    /// Parked roots whose existing sites have not yet been recorded as undated
    /// since a v33 to v34 upgrade. `BTreeSet` for stable order.
    pub baseline_pending: BTreeSet<String>,
}

impl AddedSection {
    /// True when there are no recorded times and no pending baseline, so the
    /// serialiser omits the `[added]` table and a default config stays
    /// byte-stable.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.linked.is_empty() && self.parked.is_empty() && self.baseline_pending.is_empty()
    }

    /// The recorded added time for a site, looked up by `name` when it is
    /// linked and by `doc_root` when it is parked. `None` when absent or `0`
    /// (undated).
    #[must_use]
    pub fn added_at(&self, kind: SiteKind, name: &str, doc_root: &str) -> Option<u64> {
        let recorded = match kind {
            SiteKind::Linked => self.linked.get(name),
            SiteKind::Parked => self.parked.get(doc_root),
        };
        recorded.copied().filter(|t| *t != 0)
    }
}

/// The reserved group name for the GUI's synthetic ungrouped bucket. It is never
/// a real stored group, so [`Config::validate`] (and the daemon's create-group
/// mutation) reject it case-insensitively.
pub const RESERVED_GROUP_NAME: &str = "Unallocated";

/// Site sharing persistence: Cloudflare named tunnels and per-site hostnames,
/// share passwords, the default provider for new shares, and ngrok settings.
///
/// Everything is empty or default by default, so a config without a `[tunnel]`
/// table is the common case. Maps are keyed by **site name** (not
/// document-root) so per-site settings apply to parked and linked sites alike.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TunnelSection {
    /// Named tunnels created locally, by tunnel name → tunnel UUID.
    pub named: BTreeMap<String, String>,
    /// Per-site public hostname mapping, by site name → hostname.
    pub sites: BTreeMap<String, String>,
    /// Per-site share passwords (HTTP basic auth on tunnelled requests), by site
    /// name → password. One password protects every tunnel kind for that site.
    pub passwords: BTreeMap<String, String>,
    /// The provider new shares use unless one is picked explicitly.
    pub default_provider: TunnelProvider,
    /// ngrok account settings (`[tunnel.ngrok]`).
    pub ngrok: NgrokSettings,
}

/// ngrok account settings.
///
/// The authtoken is stored in plain text like the share passwords (the config
/// file is `0600`) and is handed to ngrok in its environment, never on argv.
/// `Debug` redacts it so a logged `Config` never leaks it.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct NgrokSettings {
    /// The ngrok agent authtoken, if saved.
    pub authtoken: Option<String>,
    /// An optional static domain as a bare hostname (`name.ngrok-free.app`).
    pub domain: Option<String>,
}

impl NgrokSettings {
    /// Whether neither a token nor a domain is set.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.authtoken.is_none() && self.domain.is_none()
    }
}

impl fmt::Debug for NgrokSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NgrokSettings")
            .field("authtoken", &self.authtoken.as_ref().map(|_| "***"))
            .field("domain", &self.domain)
            .finish()
    }
}

/// Default loopback port for the dump server (see [`DumpsSection::port`]).
pub const DEFAULT_DUMP_PORT: u16 = 2304;

/// Extension-capture settings.
///
/// The config here is the durable source of truth for the dump server and the
/// extension's capture features. Defaults are on, port [`DEFAULT_DUMP_PORT`],
/// and no per-feature overrides (every feature on when capture is enabled).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DumpsSection {
    /// Global extension-capture switch, on by default; per-site recording is
    /// chosen in Insights.
    pub enabled: bool,
    /// Loopback port the dump server listens on and the extension connects to.
    pub port: u16,
    /// When `false` (default), the dump buffer is cleared each time a new request
    /// arrives, so the viewer shows only the latest request (pinned events
    /// survive). When `true`, events accumulate across requests.
    pub persist: bool,
    /// Per-feature capture toggles, keyed by feature name
    /// (`dumps`/`queries`/`jobs`/`views`/`requests`/`logs`/`cache`). An absent
    /// key means "on". `BTreeMap` for stable serialisation order.
    pub features: BTreeMap<String, bool>,
}

impl Default for DumpsSection {
    fn default() -> Self {
        Self {
            enabled: true,
            port: DEFAULT_DUMP_PORT,
            persist: false,
            features: BTreeMap::new(),
        }
    }
}

impl Config {
    /// Parse a TOML document. Runs schema-version routing → wire-mirror
    /// deserialisation → `TryFrom<Wire>` (which invokes `yerd-core`'s
    /// per-field validators on `Tld`, `PhpVersion`, and `Site`, surfacing
    /// [`crate::ConfigError::Core`] on failure) → [`Self::validate`].
    pub fn from_toml(s: &str) -> Result<Self, crate::ConfigError> {
        crate::parse::parse_toml(s)
    }

    /// Serialise to TOML. Always writes `version = CURRENT_VERSION`.
    pub fn to_toml(&self) -> Result<String, crate::ConfigError> {
        crate::serialize::to_toml(self)
    }

    /// Validate cross-field invariants, plus per-field invariants that the
    /// storage of `parked.paths` and `services.instances` cannot enforce
    /// structurally (empty strings, unknown service ids).
    /// Per-field invariants on typed fields (TLD, `PhpVersion`, `Site`
    /// name) are enforced earlier, during `Wire` → `Config` conversion.
    pub fn validate(&self) -> Result<(), crate::ConfigError> {
        crate::parse::validate(self)
    }

    /// Thin I/O leaf - read + parse a TOML file at `path`.
    pub fn load(path: &std::path::Path) -> Result<Self, crate::ConfigError> {
        crate::io::load(path)
    }

    /// Thin I/O leaf - serialise + save atomically via write-temp-then-rename.
    ///
    /// `save` may create intermediate parent directories
    /// (`fs::create_dir_all`); they are not removed on a later failure. On
    /// Unix the destination ends up with mode 0600 (owner read/write only)
    /// inherited from the temp file - the daemon is the only intended
    /// writer.
    ///
    /// A parent-less path (e.g. `Path::new("config.toml")`) is treated as
    /// relative to the process's current working directory.
    pub fn save(&self, path: &std::path::Path) -> Result<(), crate::ConfigError> {
        crate::io::save(self, path)
    }

    /// A copy of this config retargeted to the TLD `new`.
    ///
    /// Legacy `<host>.<old>` keys in `[tunnel.sites]` and `[tunnel.passwords]`
    /// are rewritten to `<host>.<new>`. Keys are matched after the router's host
    /// normalisation (case, trailing dot, port), since older builds stored them
    /// as typed. A rewritten key replaces a stale `<host>.<new>` entry, which
    /// never resolved under `old`; among legacy spellings of one host, the
    /// already-normal key wins. The result is validated, so a
    /// proxy target that would loop under `new` is refused, and every stored
    /// domain delta, the Adminer domain and each worktree's domain must still form a valid FQDN.
    pub fn with_tld(&self, new: &Tld) -> Result<Self, crate::ConfigError> {
        let mut next = self.clone();
        next.tld = new.clone();
        let old_suffix = format!(".{}", self.tld.as_str());
        next.tunnel.sites = retarget_keys(&self.tunnel.sites, &old_suffix, new);
        next.tunnel.passwords = retarget_keys(&self.tunnel.passwords, &old_suffix, new);
        next.validate()?;
        let deltas = next
            .domains
            .linked
            .values()
            .chain(next.domains.parked.values())
            .chain(next.domains.proxy.values());
        let domains = deltas
            .flat_map(|d| d.added.iter().chain(&d.suppressed).chain(&d.primary))
            .chain(&next.web_tools.adminer.domain)
            .chain(next.worktrees.values().map(|entry| &entry.domain));
        for domain in domains {
            Domain::parse(&domain.to_fqdn(new.as_str()), new.as_str())?;
        }
        Ok(next)
    }
}

fn retarget_keys(
    map: &BTreeMap<String, String>,
    old_suffix: &str,
    new: &Tld,
) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut moved: BTreeMap<String, (bool, &String)> = BTreeMap::new();
    for (key, value) in map {
        let normal = yerd_core::normalise_host(key);
        let host = normal
            .as_deref()
            .and_then(|n| n.strip_suffix(old_suffix))
            .filter(|h| !h.is_empty());
        let Some(host) = host else {
            out.insert(key.clone(), value.clone());
            continue;
        };
        let exact = normal.as_deref() == Some(key.as_str());
        let slot = moved.entry(format!("{host}.{}", new.as_str()));
        match slot {
            std::collections::btree_map::Entry::Vacant(v) => {
                v.insert((exact, value));
            }
            std::collections::btree_map::Entry::Occupied(mut o) if exact && !o.get().0 => {
                o.insert((exact, value));
            }
            std::collections::btree_map::Entry::Occupied(_) => {}
        }
    }
    for (key, (_, value)) in moved {
        out.insert(key, value.clone());
    }
    out
}

/// Default loopback port for the embedded DNS responder (see [`Config::dns_port`]).
pub const DEFAULT_DNS_PORT: u16 = 1053;

/// Default self-update channel (see [`Config::update_channel`]).
pub const DEFAULT_UPDATE_CHANNEL: &str = "stable";

/// The two accepted [`Config::update_channel`] values.
pub const UPDATE_CHANNELS: &[&str] = &["stable", "edge"];

/// Default for [`Config::symlink_protection`] - protection on.
pub const DEFAULT_SYMLINK_PROTECTION: bool = true;

/// Default for [`Config::mcp_enabled`] - off, so exposing Yerd to AI agents is
/// an explicit opt-in.
pub const DEFAULT_MCP_ENABLED: bool = false;

/// Default for [`Config::lan_enabled`] - off, so exposing sites to the LAN is an
/// explicit opt-in.
pub const DEFAULT_LAN_ENABLED: bool = false;

/// Default port for the LAN remote-device bootstrap endpoint (see
/// [`Config::lan_setup_port`]). `7073` matches Lerd's remote-setup port.
pub const DEFAULT_LAN_SETUP_PORT: u16 = 7073;

/// Default for [`Config::db_snapshot_keep`]: the number of unnamed snapshots
/// kept per database when the user has not set one.
pub const DEFAULT_DB_SNAPSHOT_KEEP: u32 = 10;

/// The lowest non-privileged port. Ports below this need elevation on
/// macOS / Linux, which is precisely what the rootless fallback exists to
/// avoid - so `fallback_http`/`fallback_https` are required to be `>=` this.
pub const FIRST_UNPRIVILEGED_PORT: u16 = 1024;

/// HTTP and HTTPS ports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ports {
    /// HTTP listen port. Default: 80.
    pub http: u16,
    /// HTTPS listen port. Default: 443.
    pub https: u16,
    /// Rootless HTTP port the daemon drops to when `http` can't bind without
    /// elevation. Must be `>= FIRST_UNPRIVILEGED_PORT`. Default: 8080.
    pub fallback_http: u16,
    /// Rootless HTTPS port the daemon drops to when `https` can't bind without
    /// elevation. Must be `>= FIRST_UNPRIVILEGED_PORT`. Default: 8443.
    pub fallback_https: u16,
}

impl Ports {
    /// IANA well-known pair, `80 / 443`, with the `8080 / 8443` rootless
    /// fallback. Default. Binding 80/443 may require elevation on macOS /
    /// Linux; Windows does not gate them.
    #[must_use]
    pub const fn well_known() -> Self {
        Self {
            http: 80,
            https: 443,
            fallback_http: 8080,
            fallback_https: 8443,
        }
    }

    /// Unprivileged pair, `8080 / 8443`, used directly for `http`/`https` (the
    /// fallback fields keep their `8080 / 8443` defaults).
    #[must_use]
    pub const fn unprivileged() -> Self {
        Self {
            http: 8080,
            https: 8443,
            fallback_http: 8080,
            fallback_https: 8443,
        }
    }
}

impl Default for Ports {
    fn default() -> Self {
        Self::well_known()
    }
}

/// PHP defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhpSection {
    /// Default PHP version applied to new sites.
    pub default: PhpVersion,
    /// Global PHP ini settings applied to every installed version's FPM pool
    /// (keyed by directive name, e.g. `"memory_limit" -> "512M"`). Validated
    /// against [`yerd_core::php_settings`]; an empty map means "PHP defaults".
    /// `BTreeMap` for stable serialisation order.
    pub settings: BTreeMap<String, String>,
    /// User-registered custom extensions to load, keyed by PHP version and
    /// applied to both that version's FPM pool and its CLI. Empty by default,
    /// so the `[php.extensions]` table is omitted from a default config.
    ///
    /// A native extension's ABI is bound to a PHP *minor*, so an entry only ever
    /// applies to the version it is keyed under. Each entry's path is validated
    /// by [`yerd_core::php_extensions`] (the ini/`-d` injection boundary); the
    /// daemon additionally load-probes it before persisting. `BTreeMap`/`Vec`
    /// keep serialisation order stable.
    pub extensions: BTreeMap<PhpVersion, Vec<ExtEntry>>,
    /// Sparse per-version overrides of the allowlisted [`Self::settings`],
    /// keyed by PHP version then directive name. The effective value for a
    /// version is its override when present, else the global value (see
    /// [`yerd_core::php_settings::merge_effective`]). Empty by default, so
    /// `[php.version_settings.*]` tables are omitted from a default config.
    /// Entries are validated leniently at load time: an invalid or
    /// unsupported entry is dropped rather than failing the load.
    pub version_settings: BTreeMap<PhpVersion, BTreeMap<String, String>>,
    /// Free-form per-version ini directives (e.g. `"xdebug.mode" -> "debug"`),
    /// applied to that version's FPM pool and CLI ini alongside the typed
    /// settings. Shape-validated by [`yerd_core::php_directives`] (the
    /// injection boundary); reserved names are refused at set time and
    /// dropped leniently at load time. Empty by default, so
    /// `[php.directives.*]` tables are omitted from a default config.
    pub directives: BTreeMap<PhpVersion, BTreeMap<String, String>>,
    /// Per-version FPM pool settings (currently only `"max_children"`),
    /// applied to that version's FPM pool but never to its CLI ini, since
    /// these are pool-block settings rather than ini directives. Validated by
    /// [`yerd_core::php_pool`]; the `pm.` prefix is reserved out of
    /// [`Self::directives`] so the two paths cannot collide. Entries are
    /// validated leniently at load time: an invalid or unknown entry is
    /// dropped rather than failing the load. Empty by default, so
    /// `[php.pool.*]` tables are omitted from a default config.
    pub pool: BTreeMap<PhpVersion, BTreeMap<String, String>>,
    /// Per-version bundled Xdebug settings (see [`yerd_core::php_xdebug`]).
    /// Only versions whose settings differ from the default are stored, so a
    /// fresh install has no `[php.xdebug.*]` tables. Entries that fail to parse
    /// or validate, or that name a legacy version, are dropped leniently at
    /// load time.
    pub xdebug: BTreeMap<PhpVersion, yerd_core::XdebugSettings>,
}

/// One registered custom PHP extension (see [`PhpSection::extensions`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtEntry {
    /// Stable handle used to remove the entry and to label it in the GUI;
    /// defaults to the `.so` basename when the user does not supply one.
    pub name: String,
    /// Absolute path to the `.so`, stored byte-exact (a `String` for the same
    /// non-UTF-8/portability reason as [`ParkedSection::paths`]).
    pub path: String,
    /// Load as a `zend_extension` (`true`) rather than a plain `extension`.
    pub zend: bool,
}

impl Default for PhpSection {
    fn default() -> Self {
        Self {
            default: PhpVersion::new(8, 3),
            settings: yerd_core::php_settings::default_settings()
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
            extensions: BTreeMap::new(),
            version_settings: BTreeMap::new(),
            directives: BTreeMap::new(),
            pool: BTreeMap::new(),
            xdebug: BTreeMap::new(),
        }
    }
}

/// Parked directories.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParkedSection {
    /// Set of parked directory paths, stored verbatim as UTF-8 strings.
    ///
    /// `String` (not `PathBuf`) is intentional: this crate does not own
    /// platform-specific path semantics, and `PathBuf::serialize` is lossy
    /// for non-UTF-8 paths on Windows. Callers convert to `PathBuf` at the
    /// point of use.
    ///
    /// Storage is byte-exact - the config layer does not canonicalise.
    /// `"/srv/foo"` and `"/srv/foo/"` are distinct entries. Callers wanting
    /// equality semantics must normalise before insertion.
    ///
    /// `BTreeSet` so the serialiser yields stable lexicographic order and
    /// duplicates are structurally impossible.
    pub paths: BTreeSet<String>,
    /// Suffix-stripped names held by parked folders, keyed by the folder's
    /// document-root string (byte-exact, the same key as [`Config::overrides`]).
    ///
    /// A parked folder named after a domain (`laravel.com`) is served under its
    /// stripped name (`laravel`). Recording that here lets the daemon keep the
    /// name stable when another folder later wants it (a new `laravel` or
    /// `laravel.app` folder), so a site's settings never move to a different
    /// project. The daemon adds and prunes entries after each scan. Empty by
    /// default; `BTreeMap` for stable serialisation order.
    pub claims: BTreeMap<String, ParkedClaim>,
}

/// A parked folder's hold on its suffix-stripped site name (see
/// [`ParkedSection::claims`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParkedClaim {
    /// The site name the folder is served under.
    pub name: String,
    /// Whether the site's app-side URL (`WordPress` `siteurl`/`home`,
    /// `CodeIgniter` `app.baseURL`) has been pointed at `name`. `false` only for
    /// a site renamed on upgrade whose one-time URL sync is still pending.
    pub url_synced: bool,
}

/// A per-site override applied to a **parked** site (see [`Config::overrides`]).
///
/// Every field is `Option`: `None` means "inherit" (global default PHP, or
/// HTTPS off), `Some(v)` pins that value. This keeps the type extensible -
/// future per-site settings (e.g. a `FrankenPHP` toggle) are added as more
/// `Option` fields without a wire break.
///
/// ## Keying
///
/// In [`Config::overrides`] the key is the parked site's `document_root`
/// **string, stored byte-exact and never canonicalised** - exactly the form
/// produced by `Site::document_root().to_string_lossy()`, which is in turn the
/// `std::fs::DirEntry::path()` the daemon's scan yields. Because both the writer
/// (the IPC mutation handler) and the reader (the directory scan) derive the key
/// from that same `DirEntry::path()` lineage, the strings match without any
/// normalisation. Do **not** canonicalise one side independently.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SiteOverride {
    /// Pinned PHP version, or `None` to inherit the global default.
    pub php: Option<PhpVersion>,
    /// Pinned HTTPS flag, or `None` to inherit (off).
    pub secure: Option<bool>,
    /// Pinned web root, **relative to** the site's `document_root`, or `None`
    /// to auto-detect each scan. Stored as a string for the same byte-stability
    /// reason as the override key. Must be a plain relative path (no leading
    /// `/`, no `..`); enforced by [`Config::validate`].
    pub web_root: Option<String>,
    /// Pinned `WordPress` one-click admin login flag, or `None` to inherit
    /// (off).
    pub wp_auto_login: Option<bool>,
    /// Pinned `WordPress` login/username to sign in as, or `None` to inherit
    /// (fall back to the earliest-created administrator). Distinct from
    /// `wp_auto_login` being absent - the two are independent overrides, but
    /// only meaningful together (a chosen user has no effect while
    /// `wp_auto_login` is off).
    pub wp_auto_login_user: Option<String>,
    /// Pinned front-controller flag (`true` = funnel through `index.php`,
    /// `false` = execute scripts directly), or `None` to auto-derive each scan
    /// from detection. See [`yerd_core::Site::uses_front_controller`].
    pub front_controller: Option<bool>,
}

/// Configured services, keyed by service id.
///
/// **v3 shape.** Earlier versions stored only an `enabled = ["redis"]` array of
/// names; that could not carry a per-service version or port. v3 promotes each
/// to a [`ServiceInstance`] table (`[services.redis]`); the v2→v3 migration in
/// `crate::migrate` rewrites the old array into the new tables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServicesSection {
    /// Per-instance configuration, keyed by the instance *wire id*: a type id
    /// (`"redis"`, `"mysql"`, ...) for a single-instance engine, or
    /// `"{type}:{site}"` (`"reverb:blog"`) for a per-site instance. Keys are
    /// validated in `parse.rs` (`validate_known_services`): the type must be
    /// known, a per-site type requires a site suffix, and a single-instance type
    /// forbids one.
    ///
    /// `BTreeMap` so the serialiser yields stable lexicographic table order.
    /// Strings as keys (rather than a typed enum) keep the canonical typed
    /// registry in `yerd-services` (downstream of this crate) and allow
    /// forward-compatibility with experimental services without a release.
    pub instances: BTreeMap<String, ServiceInstance>,
}

/// Per-service configuration (one supervised instance).
///
/// Keyed in [`ServicesSection::instances`] by the instance *wire id*: the type id
/// for a single-instance engine (`"redis"`) or `"{type}:{site}"` for a per-site
/// instance (`"reverb:blog"`). Every settable field is `Option` (so the table
/// stays forward-extensible and omits unset keys on the wire) except `enabled`,
/// which always has a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceInstance {
    /// The selected installed version (e.g. `"8"` for Valkey). `None` =
    /// "use whatever is installed" (the daemon resolves a concrete version).
    /// Always `None` for a version-less type (app servers like Reverb).
    pub version: Option<String>,
    /// Port override. `None` = the type's default port.
    pub port: Option<u16>,
    /// A second loopback port, for engines that bind two (`ClickHouse`'s
    /// native protocol port). `None` = the type's default second port.
    pub secondary_port: Option<u16>,
    /// The linked site name, for a per-site instance (`Some("blog")` for a
    /// `"reverb:blog"` key); `None` for a single-instance engine.
    pub site: Option<String>,
    /// Whether this instance starts with Yerd. The daemon honours this at boot
    /// (see `yerdd::services::auto_start_installed`): single-instance engines
    /// default `true`, per-site app servers default `false`.
    pub enabled: bool,
    /// Free-form service configuration overrides, rendered into the engine's
    /// sidecar `conf.d/10-yerd.<ext>` on every start. Shape-validated by
    /// `yerd_core::service_directives`: strictly at set time in the daemon,
    /// leniently here at load (a bad or reserved entry is dropped rather than
    /// failing the whole config). Empty for a service that accepts no
    /// overrides.
    pub overrides: BTreeMap<String, String>,
}

impl Default for ServiceInstance {
    fn default() -> Self {
        Self {
            version: None,
            port: None,
            secondary_port: None,
            site: None,
            enabled: true,
            overrides: BTreeMap::new(),
        }
    }
}

/// Default loopback port for the built-in mail-capture SMTP server.
pub const DEFAULT_MAIL_PORT: u16 = 2525;

/// Built-in mail-capture SMTP server settings (see [`Config::mail`]).
///
/// A Herd-style capture sink: it accepts mail on a loopback port and stores it
/// for inspection in the GUI. Enabled by default; when enabled the daemon binds
/// [`Self::port`] on `127.0.0.1` (a busy port is non-fatal - the daemon logs and
/// runs with capture not listening).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MailSection {
    /// Whether the daemon starts the capture SMTP server on boot.
    pub enabled: bool,
    /// Loopback port the capture server listens on. Default:
    /// [`DEFAULT_MAIL_PORT`].
    pub port: u16,
}

impl Default for MailSection {
    fn default() -> Self {
        Self {
            enabled: true,
            port: DEFAULT_MAIL_PORT,
        }
    }
}

/// Outbound proxy settings (see [`Config::network`]).
///
/// `Debug` stays derived: [`ProxyUrl`] redacts its own password.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NetworkSection {
    /// How the proxy is chosen.
    pub mode: OutboundProxyMode,
    /// Manual proxy for `http://` requests.
    pub http_proxy: Option<ProxyUrl>,
    /// Manual proxy for `https://` requests; falls back to
    /// [`Self::http_proxy`] when unset.
    pub https_proxy: Option<ProxyUrl>,
    /// User bypass entries, normalised to `.domain` / IP / CIDR form.
    pub no_proxy: Vec<String>,
}

/// Node defaults and project preferences, keyed by canonical project root.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NodeSection {
    /// Exact global version. `None` preserves legacy installation discovery.
    pub default: Option<String>,
    /// Exact versions for linked and parked projects.
    pub sites: BTreeMap<String, String>,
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
    fn default_config_carries_current_version() {
        assert_eq!(Config::default().version, crate::CURRENT_VERSION);
    }

    #[test]
    fn default_ports_is_well_known() {
        assert_eq!(Ports::default(), Ports::well_known());
        assert_eq!(Ports::well_known().http, 80);
        assert_eq!(Ports::well_known().https, 443);
    }

    #[test]
    fn unprivileged_ports_match_documented_fallback() {
        assert_eq!(Ports::unprivileged().http, 8080);
        assert_eq!(Ports::unprivileged().https, 8443);
    }

    #[test]
    fn default_php_section_is_8_3() {
        assert_eq!(PhpSection::default().default, PhpVersion::new(8, 3));
    }

    #[test]
    fn default_parked_and_services_empty() {
        assert!(ParkedSection::default().paths.is_empty());
        assert!(ServicesSection::default().instances.is_empty());
    }

    #[test]
    fn default_service_instance_is_enabled_and_unpinned() {
        let inst = ServiceInstance::default();
        assert!(inst.enabled);
        assert_eq!(inst.version, None);
        assert_eq!(inst.port, None);
        assert!(inst.overrides.is_empty());
    }

    #[test]
    fn default_groups_empty() {
        let g = &Config::default().groups;
        assert!(g.is_empty());
        assert!(g.order.is_empty());
        assert!(g.members.is_empty());
    }

    #[test]
    fn default_overrides_empty() {
        assert!(Config::default().overrides.is_empty());
        assert_eq!(
            SiteOverride::default(),
            SiteOverride {
                php: None,
                secure: None,
                web_root: None,
                wp_auto_login: None,
                wp_auto_login_user: None,
                front_controller: None,
            }
        );
    }

    fn tld(s: &str) -> Tld {
        Tld::new(s).unwrap()
    }

    #[test]
    fn with_tld_rewrites_legacy_tunnel_keys() {
        let mut c = Config::default();
        c.tunnel.sites = BTreeMap::from([
            ("blog.test".to_owned(), "blog.example.com".to_owned()),
            ("shop".to_owned(), "shop.example.com".to_owned()),
        ]);
        c.tunnel.passwords = BTreeMap::from([
            ("blog.test".to_owned(), "secret-one".to_owned()),
            ("blog".to_owned(), "secret-two".to_owned()),
        ]);
        let next = c.with_tld(&tld("yerd")).unwrap();
        assert_eq!(next.tld.as_str(), "yerd");
        assert_eq!(
            next.tunnel.sites,
            BTreeMap::from([
                ("blog.yerd".to_owned(), "blog.example.com".to_owned()),
                ("shop".to_owned(), "shop.example.com".to_owned()),
            ])
        );
        assert_eq!(
            next.tunnel.passwords,
            BTreeMap::from([
                ("blog".to_owned(), "secret-two".to_owned()),
                ("blog.yerd".to_owned(), "secret-one".to_owned()),
            ])
        );
        assert_eq!(c.tld.as_str(), "test");
    }

    #[test]
    fn with_tld_retargets_keys_by_normalised_host() {
        type Pairs = &'static [(&'static str, &'static str)];
        let cases: &[(Pairs, Pairs)] = &[
            (
                &[("blog.test", "legacy-pass"), ("blog.yerd", "stale-pass")],
                &[("blog.yerd", "legacy-pass")],
            ),
            (&[("Blog.test", "upper")], &[("blog.yerd", "upper")]),
            (&[("blog.test.", "dotted")], &[("blog.yerd", "dotted")]),
            (&[("blog.TEST:8443", "ported")], &[("blog.yerd", "ported")]),
            (
                &[("Blog.test", "upper"), ("blog.test", "normal")],
                &[("blog.yerd", "normal")],
            ),
            (
                &[("blog", "bare"), ("api.lan", "other")],
                &[("api.lan", "other"), ("blog", "bare")],
            ),
            (&[(".test", "empty-host")], &[(".test", "empty-host")]),
        ];
        for (input, want) in cases {
            let mut c = Config::default();
            c.tunnel.passwords = input
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect();
            let next = c.with_tld(&tld("yerd")).unwrap();
            let want: BTreeMap<String, String> = want
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect();
            assert_eq!(next.tunnel.passwords, want, "{input:?}");
        }
    }

    #[test]
    fn with_tld_refuses_proxy_target_that_would_loop() {
        let mut c = Config::default();
        c.proxies.push(
            ProxySite::new(
                "api",
                yerd_core::UpstreamTarget::from_url_str("http://api.yerd:8080").unwrap(),
            )
            .unwrap(),
        );
        assert!(c.with_tld(&tld("lan")).is_ok());
        match c.with_tld(&tld("yerd")) {
            Err(crate::ConfigError::Validate {
                reason: crate::ValidateErrorReason::ProxyTargetLoop,
            }) => {}
            other => panic!("expected ProxyTargetLoop, got {other:?}"),
        }
    }

    #[test]
    fn with_tld_refuses_over_long_fqdn_in_every_delta_slot() {
        let sub = format!(
            "{}.{}.{}.{}",
            "a".repeat(63),
            "b".repeat(63),
            "c".repeat(63),
            "d".repeat(55)
        );
        let long = Domain::parse_subpart(&sub).unwrap();
        assert!(Domain::parse(&long.to_fqdn("test"), "test").is_ok());
        let longer_tld = tld("internal");
        let slots: [fn(&mut DomainDelta, Domain); 3] = [
            |d, x| d.added.push(x),
            |d, x| d.suppressed.push(x),
            |d, x| d.primary = Some(x),
        ];
        for (i, put) in slots.iter().enumerate() {
            let mut c = Config::default();
            let mut delta = DomainDelta::default();
            put(&mut delta, long.clone());
            c.domains.linked.insert("blog".to_owned(), delta);
            assert!(c.with_tld(&tld("lan")).is_ok(), "slot {i}");
            assert!(
                matches!(
                    c.with_tld(&longer_tld),
                    Err(crate::ConfigError::Core(
                        yerd_core::CoreError::InvalidDomain { .. }
                    ))
                ),
                "slot {i}"
            );
        }
    }

    #[test]
    fn with_tld_refuses_over_long_adminer_domain() {
        let sub = format!(
            "{}.{}.{}.{}",
            "a".repeat(63),
            "b".repeat(63),
            "c".repeat(63),
            "d".repeat(55)
        );
        let mut c = Config::default();
        c.web_tools.adminer.domain = Some(Domain::parse_subpart(&sub).unwrap());
        assert!(c.with_tld(&tld("test")).is_ok());
        assert!(c.with_tld(&tld("internal")).is_err());
    }

    #[test]
    fn with_tld_refuses_over_long_worktree_domain() {
        let domain = format!(
            "{}.{}.{}.{}",
            "a".repeat(63),
            "b".repeat(63),
            "c".repeat(63),
            "d".repeat(55)
        );
        let entry = WorktreeEntry {
            repo: "/code/shop".to_owned(),
            branch: "a".to_owned(),
            domain: Domain::parse_subpart(&domain).unwrap(),
            created: false,
            added: BTreeSet::new(),
            state: WorktreeState::Ready,
            state_before_missing: None,
            failure: None,
            database: None,
            request: WorktreeRequest::default(),
        };
        let mut c = Config::default();
        c.worktrees.insert("/code/shop-a".to_owned(), entry);
        assert!(c.with_tld(&tld("test")).is_ok());
        assert!(c.with_tld(&tld("internal")).is_err());
    }

    #[test]
    fn added_at_lookup_by_kind() {
        let added = AddedSection {
            linked: BTreeMap::from([("blog".to_owned(), 1_700_000_000)]),
            parked: BTreeMap::from([
                ("/p/api".to_owned(), 1_700_000_500),
                ("/p/old".to_owned(), 0),
            ]),
            baseline_pending: BTreeSet::new(),
        };
        let cases: &[(SiteKind, &str, &str, Option<u64>)] = &[
            (SiteKind::Linked, "blog", "/x/blog", Some(1_700_000_000)),
            (SiteKind::Parked, "api", "/p/api", Some(1_700_000_500)),
            (SiteKind::Parked, "old", "/p/old", None),
            (SiteKind::Parked, "blog", "/x/blog", None),
            (SiteKind::Linked, "api", "/p/api", None),
            (SiteKind::Linked, "missing", "/p/missing", None),
        ];
        for (kind, name, root, want) in cases {
            assert_eq!(added.added_at(*kind, name, root), *want, "{kind:?} {name}");
        }
    }
}
