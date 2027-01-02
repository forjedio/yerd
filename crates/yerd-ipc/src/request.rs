//! Client → daemon request envelope.
//!
//! Internally tagged on `type`, `snake_case`. Treat this enum as a
//! published contract - add variants and fields additively, never
//! rename, and let `tests/wire_stability.rs` pin the byte-exact wire
//! shape.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use yerd_core::tunnel_provider::TunnelProvider;
use yerd_core::{PhpVersion, XdebugMode, XdebugStart};

// IMPORTANT: per-field serde renames are forbidden in this crate. Add
// new variants/fields additively; let rename_all handle casing. See
// README and the verification script's grep gate.
/// A request sent from a client (CLI or GUI) to the daemon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Request {
    /// Liveness check.
    Ping,
    /// Enumerate every parked or linked site.
    ListSites,
    /// Register a parked directory. `path` is opaque to `yerd-ipc`;
    /// the daemon canonicalises before storing. Windows paths arrive
    /// with backslashes - that is fine.
    Park {
        /// The directory to park.
        path: PathBuf,
    },
    /// Link a site by name to a directory.
    Link {
        /// The site name (a single DNS label).
        name: String,
        /// The directory to link.
        path: PathBuf,
    },
    /// Remove a linked or parked site by name.
    Unlink {
        /// The site name to remove.
        name: String,
    },
    /// Enumerate the registered parked directory roots (including empty ones,
    /// which produce no sites and so never appear in [`Self::ListSites`]).
    ListParked,
    /// Un-park a directory root: remove it from the parked set and re-scan.
    /// Its parked sites disappear; linked sites are untouched.
    Unpark {
        /// The parked root to remove. Deliberately a `String`, not a
        /// `PathBuf`: the daemon stores parked roots as canonical
        /// `String`s (`config.parked.paths` is a `BTreeSet<String>`), and
        /// clients echo a value straight from [`super::Response::Parked`].
        /// Keeping it a `String` makes the removal an exact identity match -
        /// a `PathBuf` round-trip risks lossy normalisation. The daemon does
        /// **not** canonicalise it (so a folder deleted from disk is still
        /// removable).
        path: String,
    },
    /// Change a site's PHP version.
    SetPhp {
        /// The site name.
        name: String,
        /// The new PHP version.
        version: PhpVersion,
    },
    /// Clear a site's PHP pin so it follows the global default again.
    ClearPhp {
        /// The site name.
        name: String,
    },
    /// Toggle whether a site is served over HTTPS.
    SetSecure {
        /// The site name.
        name: String,
        /// The desired HTTPS state.
        secure: bool,
    },
    /// Set or clear a site's served web root (the subdirectory served as the
    /// document root, e.g. `public` for Laravel).
    SetWebRoot {
        /// The site name.
        name: String,
        /// The served path. The daemon resolves it against the site's
        /// `document_root` (relative or absolute), validates containment, and
        /// stores the relative remainder. `None` resets the site to
        /// auto-detection.
        path: Option<String>,
    },
    /// Add a routable domain to a site (an exact host or a single-label
    /// wildcard, e.g. `api.foo.test` or `*.foo.test`). The `domain` is the full
    /// FQDN under the configured TLD; the daemon strips the TLD and validates.
    AddDomain {
        /// The site name to add the domain to.
        name: String,
        /// The full domain FQDN (under the configured TLD).
        domain: String,
    },
    /// Remove a routable domain from a site. Removing a site's last exact
    /// (non-wildcard) domain is refused.
    RemoveDomain {
        /// The site name to remove the domain from.
        name: String,
        /// The full domain FQDN to remove.
        domain: String,
    },
    /// Set a site's primary (canonical) domain, the address shown/opened and used
    /// for URL sync. Must be an exact domain; auto-added to the site's set if not
    /// already present.
    SetPrimaryDomain {
        /// The site name.
        name: String,
        /// The full domain FQDN to make primary.
        domain: String,
    },
    /// Reset a site's domains to the default (apex only), clearing any added,
    /// suppressed, or primary customisation.
    ResetDomains {
        /// The site name.
        name: String,
    },
    /// Register a whole-host reverse proxy (`name.test` → `url`).
    AddProxy {
        /// The proxy name (a single DNS label).
        name: String,
        /// The upstream URL, e.g. `http://localhost:8080` (validated by the daemon).
        url: String,
    },
    /// Remove a whole-host reverse proxy by name.
    RemoveProxy {
        /// The proxy name to remove.
        name: String,
    },
    /// Add a path-prefix reverse-proxy rule to an existing site
    /// (`site.test/prefix` → `url`), leaving all other paths served by PHP.
    AddProxyRule {
        /// The site the rule attaches to.
        site: String,
        /// The path prefix, e.g. `/app` (must begin with `/`).
        prefix: String,
        /// The upstream URL (validated by the daemon).
        url: String,
    },
    /// Remove a path-prefix reverse-proxy rule from a site.
    RemoveProxyRule {
        /// The site the rule is on.
        site: String,
        /// The path prefix to remove.
        prefix: String,
    },
    /// Replace a whole-host proxy's upstream in place, keeping its domains and
    /// HTTPS setting. Replies `Ok`.
    UpdateProxy {
        /// The proxy name to update.
        name: String,
        /// The new upstream URL (validated by the daemon).
        url: String,
    },
    /// Replace a site path rule's upstream in place, keeping its site and
    /// prefix. Replies `Ok`.
    UpdateProxyRule {
        /// The site the rule is on.
        site: String,
        /// The path prefix of the rule to update.
        prefix: String,
        /// The new upstream URL (validated by the daemon).
        url: String,
    },
    /// Enumerate whole-host proxies and per-site path-prefix rules.
    ListProxies,
    /// Fetch read-only daemon runtime facts (DNS address, TLD, CA path +
    /// fingerprint). Used by `yerd elevate` to drive the privileged helper.
    DaemonInfo,
    /// Download + install a prebuilt PHP version into yerd's data dir.
    InstallPhp {
        /// The major.minor version to install (resolved to a pinned patch).
        version: PhpVersion,
        /// Explicit opt-in to install an out-of-support legacy minor (< 8.2).
        /// The daemon refuses a legacy install unless this is `true`. Defaults
        /// to `false` so older clients (which omit it) can never trigger a
        /// legacy install; skipped-when-false so the existing stable wire
        /// literal stays byte-identical.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        confirm_legacy: bool,
    },
    /// Install a PHP version as a streamed background job. The daemon replies
    /// [`super::Response::JobStarted`] immediately; phase + byte-count progress is
    /// polled via [`Self::JobStatus`]. The streaming sibling of [`Self::InstallPhp`]
    /// (used by the GUI so a multi-minute download shows progress / can cancel).
    InstallPhpStreamed {
        /// The major.minor version to install (resolved to a pinned patch).
        version: PhpVersion,
        /// Explicit opt-in to install a legacy minor; see the `InstallPhp`
        /// variant's `confirm_legacy` for the full contract.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        confirm_legacy: bool,
    },
    /// Set the global default PHP version (terminal `php` shim + site fallback).
    SetDefaultPhp {
        /// The version to make the default; must already be installed.
        version: PhpVersion,
    },
    /// List installed PHP versions and the current default.
    ListPhp,
    /// Upgrade installed PHP to the latest published patch. `Some` = one minor,
    /// `None` = every installed version.
    UpdatePhp {
        /// The minor to update, or `None` for all installed.
        version: Option<PhpVersion>,
    },
    /// Force a poll of the distribution + refresh the update cache, then return
    /// the (enriched) version list.
    CheckPhpUpdates,
    /// List the major.minor versions installable from the distribution (the GUI
    /// install dropdown / `yerd list php --available`). Fetched on demand.
    AvailablePhp,
    /// Merge global PHP ini settings into the config and apply them to all
    /// installed versions' FPM pools. An empty-string value removes a key
    /// (resets it to PHP's built-in default).
    SetPhpSettings {
        /// Setting name → value (e.g. `"memory_limit" -> "512M"`); `""` removes.
        settings: BTreeMap<String, String>,
    },
    /// Merge per-version overrides of the allowlisted PHP ini settings into the
    /// config and apply them to that version's FPM pool and CLI ini. An
    /// empty-string value removes the override (the global value applies again).
    SetPhpVersionSettings {
        /// The installed PHP version the overrides apply to.
        version: PhpVersion,
        /// Setting name → value (e.g. `"memory_limit" -> "1G"`); `""` removes
        /// the per-version override so the global default falls through.
        settings: BTreeMap<String, String>,
    },
    /// Merge free-form per-version ini directives (e.g. `"xdebug.mode" ->
    /// "debug"`) into the config and apply them to that version's FPM pool and
    /// CLI ini. An empty-string value removes the directive.
    SetPhpDirectives {
        /// The installed PHP version the directives apply to.
        version: PhpVersion,
        /// Directive name → value; `""` removes the directive.
        directives: BTreeMap<String, String>,
    },
    /// Merge per-version FPM pool settings into the config and apply them to
    /// that version's pool. These are pool-block values, not ini directives,
    /// so they never reach the CLI ini. An empty-string value resets the
    /// setting to its built-in default.
    SetPhpPoolSettings {
        /// The installed PHP version the pool settings apply to.
        version: PhpVersion,
        /// Setting name → value; currently only `"max_children"` (`1..=1024`).
        /// `""` resets to the default.
        settings: BTreeMap<String, String>,
    },
    /// Turn the bundled Xdebug on or off for one PHP version, optionally
    /// changing its modes and start trigger. Absent (or `null`)
    /// `enabled`/`modes`/`start` keep the version's current value (or the
    /// default). The reply is [`crate::Response::PhpVersions`].
    SetXdebug {
        /// The installed PHP version; `None` means the daemon's default PHP.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        version: Option<PhpVersion>,
        /// Whether that version's FPM pool loads Xdebug; `None` keeps the
        /// current state, so a settings-only edit can't race a toggle.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        enabled: Option<bool>,
        /// The `xdebug.mode` list; must be non-empty when present.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        modes: Option<Vec<XdebugMode>>,
        /// When a debug session starts.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start: Option<XdebugStart>,
    },
    /// Register a custom PHP extension for a version: the daemon validates and
    /// load-probes the `.so`, persists it, and loads it into that version's FPM
    /// pool and CLI ini.
    AddPhpExtension {
        /// The PHP version the extension is built for and applies to.
        version: PhpVersion,
        /// Absolute path to the `.so`.
        path: String,
        /// Optional display/removal handle; defaults to the `.so` basename.
        name: Option<String>,
        /// Load as a `zend_extension` rather than a plain `extension`.
        zend: bool,
    },
    /// Remove a registered custom extension by name for a version.
    RemovePhpExtension {
        /// The PHP version the extension is registered under.
        version: PhpVersion,
        /// The extension's registered name.
        name: String,
    },
    /// List registered custom extensions across all versions, each tagged with
    /// whether its `.so` currently exists on disk.
    ListPhpExtensions,
    /// Restart one installed version's FPM pool (stop + ensure).
    RestartPhp {
        /// The version whose pool to restart.
        version: PhpVersion,
    },
    /// Fetch the last `lines` lines of a version's PHP-FPM log for the running
    /// daemon: FPM's own messages plus worker output such as fatal errors.
    /// Reply is [`crate::Response::PhpLogs`].
    PhpLogs {
        /// The installed version whose log to read.
        version: PhpVersion,
        /// How many trailing lines to return.
        lines: u32,
    },
    /// Restart every started FPM pool (running or failed).
    RestartAllPhp,
    /// Uninstall an installed PHP version. Blocked when the version is in use by
    /// a site, is the last version while sites remain, or is the current default
    /// while other versions are installed.
    UninstallPhp {
        /// The version to uninstall.
        version: PhpVersion,
    },
    /// Fetch a read-only [`crate::StatusReport`] of daemon/proxy/DNS/PHP health.
    Status,
    /// Run the doctor checks and return the resulting diagnoses.
    Diagnose,
    /// Run the doctor checks, attempt the safe auto-fixes, and report what
    /// happened plus what still needs manual action.
    DoctorFix,
    /// Restart the daemon's own process in place (re-exec). The daemon replies
    /// `Ok` *before* tearing down; the connection then closes as it restarts.
    /// Unix-only.
    RestartDaemon,
    /// List every manageable service with its live status (installed versions,
    /// run state, port, enabled flag).
    ListServices,
    /// List installable vs installed versions per service (the GUI install
    /// dropdown). Fetched on demand from yerd's services distribution.
    AvailableServices,
    /// List `WordPress` core version branches with their PHP compatibility
    /// range (the `WordPress` wizard's core-version dropdown). Sourced from
    /// the hand-maintained `meta/wordpress-versions.json` in the yerd repo,
    /// daemon-side cached; see [`crate::Response::WordpressVersions`].
    AvailableWordpressVersions,
    /// Mint a short-TTL, single-use token for one-click, pre-authenticated
    /// `WordPress` admin login (the "WP Admin" site action). The site must
    /// exist and be detected as `WordPress`; the returned token is consumed by
    /// `yerd-proxy` the moment it's presented on a `/wp-admin` request for
    /// that same site. See [`crate::Response::WordpressLoginToken`].
    MintWordpressLoginToken {
        /// The site name to mint a login token for.
        site: String,
    },
    /// Toggle `WordPress` one-click admin login for a site, and set which
    /// admin user it signs in as.
    SetWordpressAutoLogin {
        /// The site name.
        name: String,
        /// The desired auto-login state.
        enabled: bool,
        /// The `WordPress` login/username to sign in as, or `None` to fall
        /// back to the earliest-created administrator.
        user: Option<String>,
    },
    /// List a `WordPress` site's administrator accounts (the auto-login
    /// user-picker's dropdown). Fetched on demand via `wp user list`.
    WordpressAdminUsers {
        /// The site name.
        site: String,
    },
    /// Download + install a prebuilt service version into yerd's data dir.
    InstallService {
        /// Service id (`"redis"`, `"mysql"`, `"mariadb"`, `"postgres"`, `"mongodb"`,
        /// `"clickhouse"`, `"meilisearch"`, `"elasticsearch"`, `"versitygw"`).
        service: String,
        /// The version to install.
        version: String,
    },
    /// Uninstall a service version. `purge` also deletes the datadir; without
    /// it the data is retained and its path reported.
    UninstallService {
        /// Service id.
        service: String,
        /// The version to remove.
        version: String,
        /// When true, also delete the engine's datadir (destructive).
        purge: bool,
    },
    /// Start a service instance. Keeps its autostart preference, except that a
    /// missing entry is created with it on (see [`Request::SetServiceAutostart`]).
    StartService {
        /// Service id.
        service: String,
    },
    /// Stop a service instance. Does not change its autostart preference (use
    /// [`Request::SetServiceAutostart`] for that).
    StopService {
        /// Service id.
        service: String,
    },
    /// Restart a service instance (stop + start).
    RestartService {
        /// Service id.
        service: String,
    },
    /// Change the port a service listens on. Takes effect on the next start /
    /// restart (no implicit hot restart of a live socket).
    SetServicePort {
        /// Service id.
        service: String,
        /// The new loopback port.
        port: u16,
        /// Set the service's second port instead (`ClickHouse`'s native
        /// protocol port). Refused for a service without one. Additive:
        /// omitted when `false`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        secondary: bool,
    },
    /// Merge free-form configuration overrides into a service instance. An
    /// empty-string value removes a key, exactly like
    /// [`Self::SetPhpDirectives`]. The daemon validates each name/value shape
    /// and refuses a directive it manages itself, with a hint naming the typed
    /// path. Takes effect on the next start/restart (nothing is reloaded or
    /// restarted implicitly), like [`Self::SetServicePort`]. A service that
    /// accepts no overrides (Meilisearch, Reverb) is refused.
    SetServiceOverrides {
        /// Service id.
        service: String,
        /// Override name → value; `""` removes the override.
        overrides: BTreeMap<String, String>,
    },
    /// Read back a service instance's stored configuration overrides. Refused
    /// for a service that accepts none.
    ServiceOverrides {
        /// Service id.
        service: String,
    },
    /// Fetch the last `lines` lines of a service's log file.
    ServiceLogs {
        /// Service id.
        service: String,
        /// How many trailing lines to return.
        lines: u32,
    },
    /// Add a new service instance. For a versioned type (DB/cache) this downloads
    /// the version; for a per-site type (Reverb) it links `site`. Runs as a
    /// background job (reply is [`crate::Response::JobStarted`]) so a slow
    /// download or a failing first start never blocks the daemon.
    AddService {
        /// The service type id (`"redis"`, `"reverb"`, ...).
        type_id: String,
        /// The linked site name, for a per-site type; `None` otherwise.
        site: Option<String>,
        /// An explicit port, or `None` to take the next free one from the type's
        /// default.
        port: Option<u16>,
        /// The version to install, for a versioned type; `None` otherwise.
        version: Option<String>,
        /// Whether the instance starts with Yerd. `None` uses the type's default
        /// (engines start with Yerd; per-site app servers do not).
        autostart: Option<bool>,
    },
    /// Remove a service instance (a per-site instance, or an engine with no
    /// version tracking). `purge` also deletes any on-disk state. Versioned
    /// engines are removed per-version via [`Request::UninstallService`].
    RemoveService {
        /// Instance wire id.
        service: String,
        /// When true, also delete the instance's on-disk state (destructive).
        purge: bool,
    },
    /// Set whether a service instance starts with Yerd (its boot-autostart flag).
    SetServiceAutostart {
        /// Instance wire id.
        service: String,
        /// The desired autostart state.
        enabled: bool,
    },
    /// Re-link a per-site instance (Reverb) to a different site. Changes the
    /// instance's identity; the reply is the new wire id in
    /// [`crate::Response::ServiceInstanceId`].
    SetServiceSite {
        /// Current instance wire id.
        service: String,
        /// The new site to link to.
        site: String,
    },
    /// List the installable service *types* for the "Add Service" dialog (with
    /// per-type multiplicity, install state, versions, and a suggested port). See
    /// [`crate::Response::AddableServices`].
    AddableServiceTypes,
    /// Create a database in a running SQL service (no-op error for caches).
    CreateDatabase {
        /// Service id (must be a SQL engine).
        service: String,
        /// The database name to create (validated as a safe identifier).
        name: String,
    },
    /// List the user databases in a running SQL service (system schemas
    /// filtered out).
    ListDatabases {
        /// Service id (must be a SQL engine).
        service: String,
    },
    /// Drop a database from a running SQL service.
    DropDatabase {
        /// Service id (must be a SQL engine).
        service: String,
        /// The database name to drop (validated; system databases refused).
        name: String,
    },
    /// Back a database up to a SQL file (streamed from the bundled dump tool). The
    /// file is gzip-compressed when the path ends in `.gz`, plain SQL otherwise.
    BackupDatabase {
        /// Service id (must be a SQL engine).
        service: String,
        /// The database name to dump (validated as a safe identifier).
        name: String,
        /// Absolute destination file the daemon writes the dump to. The client
        /// absolutises this against the user's cwd before sending (the daemon's cwd
        /// differs); the path never reaches the dump tool's argv.
        path: PathBuf,
    },
    /// Restore a database from a SQL file (streamed into the bundled client's
    /// stdin); a `.gz` source is gunzipped. With `replace` the target database is
    /// dropped and recreated first, or created when missing; without it the file is
    /// replayed into the existing database as is.
    RestoreDatabase {
        /// Service id (must be a SQL engine).
        service: String,
        /// The database name to restore into (validated; system databases refused).
        name: String,
        /// Absolute source file the daemon reads the dump from. The client
        /// absolutises this before sending; the path never reaches the client's argv.
        path: PathBuf,
        /// Drop and recreate the database before replaying. Additive: absent (older
        /// clients) means `false`, the original replay-into-existing behaviour.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        replace: bool,
        /// With `replace`, skip the unnamed safety snapshot of the database's
        /// current state that is otherwise taken before it is dropped. Additive:
        /// absent means `false`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        skip_snapshot: bool,
    },
    /// Start a gzip snapshot of a database as a job. Additive. Replies
    /// [`crate::Response::JobStarted`]; after a successful snapshot, unnamed
    /// snapshots beyond the configured keep-count are pruned.
    CreateDbSnapshot {
        /// Service id (must be a SQL engine).
        service: String,
        /// The database to snapshot.
        name: String,
        /// Optional snapshot name (`[A-Za-z0-9_-]`, starting alphanumeric). Named
        /// snapshots are never pruned.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        snapshot_name: Option<String>,
    },
    /// List a database's snapshots, newest first. Additive. Replies
    /// [`crate::Response::DbSnapshots`].
    ListDbSnapshots {
        /// Service id (must be a SQL engine).
        service: String,
        /// The database whose snapshots to list.
        name: String,
    },
    /// Restore a snapshot as a job: take an unnamed safety snapshot of the
    /// database's current state when it exists, then drop and recreate it and
    /// replay. Additive. Replies [`crate::Response::JobStarted`].
    RestoreDbSnapshot {
        /// Service id (must be a SQL engine).
        service: String,
        /// The database to restore (system databases refused).
        name: String,
        /// The snapshot id from [`crate::Response::DbSnapshots`].
        id: String,
        /// Skip the safety snapshot. Additive: absent means `false`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        skip_snapshot: bool,
    },
    /// Delete one snapshot. Additive. Replies [`crate::Response::Ok`].
    DeleteDbSnapshot {
        /// Service id (must be a SQL engine).
        service: String,
        /// The database the snapshot belongs to.
        name: String,
        /// The snapshot id from [`crate::Response::DbSnapshots`].
        id: String,
    },
    /// Import a `.sql` or `.sql.gz` file into a database as a job, creating the
    /// database when missing (an existing one is kept). Additive. Replies
    /// [`crate::Response::JobStarted`].
    ImportDatabase {
        /// Service id (must be a SQL engine).
        service: String,
        /// The database to import into (system databases refused).
        name: String,
        /// Absolute source file. The client canonicalises this before sending.
        path: PathBuf,
    },
    /// Set the global keep-count for unnamed database snapshots. Additive.
    /// Replies [`crate::Response::Ok`]; `0` is refused with
    /// [`crate::ErrorCode::InvalidSetting`].
    SetDbSnapshotKeep {
        /// How many unnamed snapshots to keep per database (1 or more).
        keep: u32,
    },
    /// List the buckets in the running S3 gateway (versitygw). Additive. See
    /// [`crate::Response::Buckets`].
    ListBuckets,
    /// Create a bucket in the running S3 gateway. Additive. The name is checked
    /// against the S3 bucket naming rules before anything is sent; replies
    /// [`crate::Response::Ok`].
    CreateBucket {
        /// The bucket name.
        name: String,
    },
    /// Delete a bucket and every object in it from the running S3 gateway.
    /// Additive. See [`crate::Response::BucketDropped`].
    DropBucket {
        /// The bucket name.
        name: String,
    },
    /// Count a bucket's objects and total bytes in the running S3 gateway.
    /// Additive. See [`crate::Response::BucketStats`].
    BucketStats {
        /// The bucket name.
        name: String,
    },
    /// The S3 gateway's endpoint and root credentials (needs it installed, not
    /// running). Additive. See [`crate::Response::S3Credentials`].
    S3Credentials {
        /// Include the secret key in the reply; otherwise it is omitted.
        show_secret: bool,
    },
    /// Switch a service to a different version: install `version`, restart the
    /// running instance onto it, then remove the previously-installed version
    /// (the datadir is retained). A service holds one installed version at a
    /// time; this upgrades or downgrades it.
    ChangeServiceVersion {
        /// Service id.
        service: String,
        /// The version to switch to.
        version: String,
    },
    /// Move an installed engine to the newest patch label on its release line.
    /// Patch-only: never crosses a release line, keeps the datadir, and
    /// restarts the engine only if it was running. Replies [`crate::Response::Ok`].
    UpdateService {
        /// Service id.
        service: String,
    },
    /// Page the buffered dump-telemetry events newer than `since_id` (0 = all),
    /// plus the ids removed since then and the current per-category counts.
    ListDumps {
        /// Return events with `id > since_id`. Clients track the latest id.
        since_id: u64,
    },
    /// Drop every buffered dump event (pinned ones included).
    ClearDumps,
    /// Delete one buffered dump event by id.
    DeleteDump {
        /// The event id to delete.
        id: u64,
    },
    /// Turn dump interception on or off (the "antenna"). Writes the runtime
    /// state file the extension reads; never restarts FPM.
    SetDumpsEnabled {
        /// Desired enabled state.
        enabled: bool,
    },
    /// Set the loopback port the dump server listens on and the extension
    /// connects to.
    SetDumpsPort {
        /// The new loopback port.
        port: u16,
    },
    /// Enable or disable capture of one telemetry feature (e.g. `"queries"`).
    SetDumpFeature {
        /// Feature key (`dumps`/`queries`/`jobs`/`views`/`requests`/`logs`/`cache`).
        feature: String,
        /// Desired enabled state.
        enabled: bool,
    },
    /// Toggle log persistence. `false` (default) clears the buffer on each new
    /// request (latest-request view); `true` accumulates across requests.
    SetDumpsPersist {
        /// Desired persist state.
        persist: bool,
    },
    /// Fetch dump-server status (enabled, port, running, per-version extension
    /// presence, current counts).
    DumpsStatus,
    /// Fetch the Insights settings: recording sites, thresholds, the global
    /// capture switch and the open-issue count.
    InsightsStatus,
    /// Turn Insights recording on or off for one site.
    SetInsightsEnabled {
        /// Site name.
        site: String,
        /// Desired recording state.
        enabled: bool,
    },
    /// Replace the issue-detection thresholds. Applies to new requests only.
    SetInsightsThresholds {
        /// The new thresholds.
        thresholds: crate::InsightsThresholds,
    },
    /// Fetch the Overview tab for one site and range.
    InsightsOverview {
        /// Site name.
        site: String,
        /// The time range.
        range: crate::InsightsRange,
    },
    /// List recorded requests for one site, newest or slowest first.
    ListInsightsRequests {
        /// Site name.
        site: String,
        /// The time range.
        range: crate::InsightsRange,
        /// Case-insensitive substring filter over method, path and route.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        query: Option<String>,
        /// Ordering.
        sort: crate::InsightsSort,
        /// Maximum rows; the daemon clamps it to 500.
        limit: u32,
    },
    /// Fetch one recorded request's drill-in.
    GetInsightsRequest {
        /// Site name.
        site: String,
        /// The request id.
        request_id: String,
        /// The request's start, Unix epoch milliseconds; selects the hour file.
        ts_ms: u64,
    },
    /// Dismiss or restore one detected issue.
    DismissInsightsIssue {
        /// Site name.
        site: String,
        /// The issue key (16 lowercase hex chars).
        key: String,
        /// `true` to dismiss, `false` to restore.
        dismissed: bool,
    },
    /// Delete every recorded request, rollup and dismissal for one site.
    ClearInsights {
        /// Site name.
        site: String,
    },
    /// List captured emails (metadata only), newest first.
    ListMails,
    /// Fetch one captured email's full decoded content by id.
    GetMail {
        /// The email id (from [`super::Response::Mails`]).
        id: String,
    },
    /// Delete every captured email.
    ClearMails,
    /// Delete a specific set of captured emails by id (e.g. all the mail shown
    /// for one application). Unknown ids are ignored.
    DeleteMails {
        /// The email ids to delete.
        ids: Vec<String>,
    },
    /// Mark a set of captured emails as read. Unknown ids are ignored.
    MarkMailsRead {
        /// The email ids to mark read.
        ids: Vec<String>,
    },
    /// Set the mail-capture SMTP port. Takes effect on the next daemon
    /// start/restart (no implicit hot rebind), like [`Self::SetServicePort`].
    SetMailPort {
        /// The new loopback port (must be non-zero).
        port: u16,
    },
    /// Set the rootless HTTP/HTTPS fallback ports (the pair the daemon drops to
    /// when 80/443 can't bind without elevation). Both must be `>= 1024` and
    /// differ. Refused while a privileged-port redirect is active (it is pinned
    /// to the current ports). Takes effect on the next daemon restart.
    SetFallbackPorts {
        /// New rootless HTTP port (`>= 1024`).
        http: u16,
        /// New rootless HTTPS port (`>= 1024`).
        https: u16,
    },
    /// Set the embedded DNS responder port (`dns_port`). Must be non-zero. Takes
    /// effect on the next daemon restart (no implicit hot rebind). Changing it may
    /// require re-running the OS-resolver install so it points at the new port.
    SetDnsPort {
        /// The new loopback DNS port (must be non-zero).
        port: u16,
    },
    /// Enable or disable the mail-capture server. Takes effect on the next
    /// daemon start/restart.
    SetMailEnabled {
        /// The desired enabled state.
        enabled: bool,
    },
    /// List the installable dev tools (Composer, Node, Bun, pnpm) with install status.
    ListTools,
    /// Poll every installed tool for a newer release now (the same poll as the
    /// 12-hour tick), then reply `Response::Tools`. Additive.
    CheckToolUpdates,
    /// Install a Node release selector alongside existing releases.
    InstallNode {
        /// Major, minor, exact numeric selector, `node`, `lts/*`, or
        /// `lts/<codename>`.
        version: String,
    },
    /// Select an installed Node release globally or for a named site.
    SetNodeVersion {
        /// Installed release selector.
        version: String,
        /// Named site; absent selects the global default.
        site: Option<String>,
    },
    /// List installed Node releases with default and uninstall effects.
    /// Returns [`super::Response::NodeVersions`].
    ListNode,
    /// List published Node releases grouped by major.
    /// Returns [`super::Response::AvailableNode`].
    AvailableNode,
    /// Install a Node release as a background job. Returns
    /// [`super::Response::JobStarted`]; progress is polled via [`Self::JobStatus`].
    InstallNodeStreamed {
        /// Major, minor, exact numeric selector, `node`, `lts/*`, or
        /// `lts/<codename>`.
        version: String,
        /// An Update: replace the older installed patches of the new patch's
        /// major, moving the global default and site preferences that named
        /// them to the new patch. A plain install never removes or moves anything.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        update: bool,
    },
    /// Remove one installed Node release. Returns [`super::Response::NodeVersions`].
    UninstallNode {
        /// Exact installed version, with or without a leading `v`.
        version: String,
    },
    /// Clear a site's saved Node preference. Idempotent; returns
    /// [`super::Response::Ok`].
    ClearNodeVersion {
        /// Site name.
        site: String,
    },
    /// Report a site's effective Node version and where it comes from.
    /// Returns [`super::Response::NodeSite`].
    NodeSite {
        /// Site name.
        site: String,
    },
    /// Report every site's effective Node version and its source in one call.
    /// Returns [`super::Response::NodeSites`].
    NodeSites,
    /// Report the running release's notes and a few earlier stable releases.
    /// Returns [`super::Response::ReleaseNotes`].
    ReleaseNotes,
    /// Report the human contributors to the Yerd repository.
    /// Returns [`super::Response::Contributors`].
    Contributors,
    /// Download + install a dev tool's latest release into yerd's data dir and
    /// expose its commands on `PATH`. Idempotent (reinstalls/updates to latest).
    /// For a usable rustup already on the machine this runs
    /// `rustup update stable --no-self-update` instead of `rustup-init`.
    InstallTool {
        /// Tool id (`"composer"`, `"node"`, `"bun"`, `"pnpm"`).
        tool: String,
    },
    /// Remove a dev tool's files and its `PATH` shims.
    UninstallTool {
        /// Tool id.
        tool: String,
    },
    /// Install a dev tool, streaming its output as a background job. Returns
    /// [`super::Response::JobStarted`] immediately; progress (and the install's
    /// stdout/stderr) is polled via [`Self::JobStatus`]. The streaming sibling of
    /// [`Self::InstallTool`], with the same rustup behaviour.
    InstallToolStreamed {
        /// Tool id (`"composer"`, `"node"`, `"bun"`, `"pnpm"`, `"laravel"`).
        tool: String,
    },
    /// Scaffold and register a brand-new site (e.g. `laravel new`). Long-running:
    /// the daemon starts a background job and replies [`super::Response::JobStarted`]
    /// immediately; progress is polled via [`Self::JobStatus`].
    CreateSite {
        /// What to create and where.
        spec: crate::CreateSiteSpec,
    },
    /// Poll a running job's progress. `cursor` is the number of log lines the
    /// client has already seen; the daemon returns only newer lines plus the
    /// next cursor. Returns [`super::Response::JobProgress`].
    JobStatus {
        /// The job to poll.
        job_id: crate::JobId,
        /// How many log lines the client already holds.
        cursor: u64,
    },
    /// Request cancellation of a running job (kills its process tree). Returns
    /// [`super::Response::Ok`].
    JobCancel {
        /// The job to cancel.
        job_id: crate::JobId,
    },
    /// [`Self::JobStatus`] for an AI agent (`yerd mcp`): a private job, such as
    /// a [`Self::RunTinker`] run whose output can hold secrets, is reported as
    /// [`crate::ErrorCode::NotFound`] exactly like an unknown id. A separate
    /// variant rather than a flag, so a daemon that predates it rejects the
    /// request instead of ignoring the restriction.
    AgentJobStatus {
        /// The job to poll.
        job_id: crate::JobId,
        /// How many log lines the client already holds.
        cursor: u64,
    },
    /// Run a PHP snippet once in a Laravel site's application context, through
    /// `php artisan tinker` with the site's PHP version. The code reaches the
    /// child on stdin, never its argv. Returns [`super::Response::JobStarted`];
    /// output and the outcome are polled via [`Self::JobStatus`]. The job is
    /// private: [`Self::AgentJobStatus`] never reports it.
    RunTinker {
        /// Site name.
        site: String,
        /// The PHP code to run, without an opening `<?php` tag.
        code: String,
    },
    /// Check for an available Yerd self-update. Returns
    /// [`super::Response::UpdateStatus`] reporting the latest stable and edge
    /// versions, the active channel preference, and whether an update is
    /// available. Tolerant of network failure (the daemon serves its cache).
    CheckUpdate {
        /// Override the configured channel for this check only. `None` uses the
        /// persisted `update_channel`.
        channel: Option<crate::Channel>,
    },
    /// Return the **last persisted** self-update result without any network
    /// access - used to pre-fill the UI on load. Returns
    /// [`super::Response::UpdateStatus`] with `source = Cached` and
    /// `checked_at_epoch` set (or, if never checked, the running version with
    /// `checked_at_epoch = None`).
    CachedUpdateStatus,
    /// Persist the self-update channel preference. Returns
    /// [`super::Response::Ok`].
    SetUpdateChannel {
        /// The channel to make the new default.
        channel: crate::Channel,
    },
    /// Download + cryptographically verify the latest update artifact for this
    /// platform on `channel` (the configured channel when `None`). Blocking: the
    /// daemon returns [`super::Response::Staged`] with the on-disk path of the
    /// verified artifact (or [`super::Response::Error`]). The privileged
    /// install/swap is then performed by the applier, not the daemon.
    StageUpdate {
        /// Override the configured channel for this stage only.
        channel: Option<crate::Channel>,
    },
    /// Kept for older clients: equivalent to
    /// `InstallToolStreamed { tool: "cloudflared" }`. Replies
    /// [`super::Response::JobStarted`] immediately; progress is polled via
    /// [`Self::JobStatus`].
    InstallCloudflaredStreamed,
    /// Share a site through a tunnel provider: a Cloudflare Quick Tunnel at a
    /// random `*.trycloudflare.com` URL, an ngrok share, or a zrok public
    /// share. Replies [`super::Response::Tunnels`] with the live tunnels
    /// (including this share's URL once captured). Requires the provider to be
    /// installed and set up.
    StartQuickTunnel {
        /// The site name to share.
        site: String,
        /// The provider to share through; absent means the configured default
        /// provider.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        provider: Option<TunnelProvider>,
        /// ngrok only: don't use the configured static domain; the share gets
        /// the URL ngrok assigns to the account instead.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        random_url: bool,
    },
    /// Stop and tear down a site's share. No-op if none is running.
    StopTunnel {
        /// The site whose share to stop.
        site: String,
        /// The provider whose share to stop; absent stops every per-site share
        /// of the site (Cloudflare quick link, ngrok, zrok). The site's
        /// named-tunnel mapping is never touched.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        provider: Option<TunnelProvider>,
    },
    /// Fetch the live tunnel state plus `cloudflared` install status. Returns
    /// [`super::Response::Tunnels`].
    TunnelStatus,
    /// Run the interactive Cloudflare account login (`cloudflared tunnel login`)
    /// as a streamed background job. The job log carries the one-time auth URL
    /// line for the GUI to open. Replies [`super::Response::JobStarted`]. Named
    /// Tunnels (Phase 2).
    CloudflaredLogin,
    /// Create a named tunnel on the logged-in account, recording its UUID.
    /// Replies [`super::Response::Ok`] (or `Error`). Requires a prior login.
    CreateNamedTunnel {
        /// The tunnel name to create.
        name: String,
    },
    /// List the named tunnels recorded locally. Returns
    /// [`super::Response::NamedTunnels`].
    ListNamedTunnels,
    /// Route a DNS hostname to a named tunnel (`cloudflared tunnel route dns`),
    /// creating the proxied CNAME on the user's Cloudflare zone. Account- and
    /// DNS-mutating; replies [`super::Response::Ok`].
    RouteTunnelDns {
        /// The tunnel name (or UUID) to route to.
        tunnel: String,
        /// The public hostname to create.
        hostname: String,
    },
    /// Set or clear a site's persisted public hostname (the named-tunnel
    /// mapping). Setting a hostname enables the site in the named tunnel;
    /// `None` removes (disables) it. Replies [`super::Response::Ok`].
    SetSiteTunnel {
        /// The site name.
        site: String,
        /// The public hostname, or `None` to remove the mapping.
        hostname: Option<String>,
    },
    /// Ensure the single consolidated Named Tunnel serving every enabled site is
    /// running. Idempotent: it starts the connector when none exists and never
    /// restarts a live one. Returns [`super::Response::Tunnels`].
    StartNamedTunnel,
    /// Stop the consolidated Named Tunnel until the next hostname change or
    /// daemon start (the configured hostnames are kept, so it is not a
    /// persistent "off" switch). Returns [`super::Response::Tunnels`].
    StopNamedTunnel,
    /// Delete a named tunnel from the Cloudflare account and forget it locally
    /// (stops the process, removes its credentials, and clears the persisted
    /// tunnel/site mappings). Account-mutating; replies [`super::Response::Ok`].
    DeleteNamedTunnel {
        /// The tunnel name to delete.
        name: String,
    },
    /// Set or clear a site's share password. Tunnelled requests to a protected
    /// site must carry HTTP basic auth with this password (any username).
    /// `None` clears it. Replies [`super::Response::Ok`].
    SetTunnelPassword {
        /// The site name.
        site: String,
        /// The share password, or `None` to remove it.
        password: Option<String>,
    },
    /// List the tunnel providers with their readiness and settings. Returns
    /// [`super::Response::TunnelProviders`].
    ListTunnelProviders,
    /// Save or clear the ngrok authtoken (`None` clears it). The token is
    /// stored in the config and never echoed back. Replies
    /// [`super::Response::Ok`].
    SetNgrokAuthtoken {
        /// The authtoken, or `None` to remove it.
        authtoken: Option<String>,
    },
    /// Save or clear the ngrok static domain (`None` or an empty value clears
    /// it). A scheme and trailing slash are stripped. Replies
    /// [`super::Response::Ok`].
    SetNgrokDomain {
        /// The static domain, or `None` to remove it.
        domain: Option<String>,
    },
    /// Enable this machine with a zrok account token in Yerd's own zrok
    /// environment. The token is handed to zrok and never echoed back.
    /// Replies [`super::Response::Ok`].
    EnableZrok {
        /// The zrok account token.
        token: String,
    },
    /// Disable Yerd's zrok environment, releasing this machine from the zrok
    /// account. Replies [`super::Response::Ok`].
    DisableZrok,
    /// Set the provider new shares use by default. Replies
    /// [`super::Response::Ok`].
    SetDefaultTunnelProvider {
        /// The provider to use.
        provider: TunnelProvider,
    },
    /// List the user-defined site groups (ordered) and per-site membership.
    /// Returns [`super::Response::Groups`]. Groups are a GUI organisational
    /// overlay and do not affect routing.
    ListGroups,
    /// Create a new site group, appended last in display order. Replies
    /// [`super::Response::Ok`]. Rejected if the name is empty, a duplicate
    /// (case-insensitive), or the reserved `Unallocated`.
    CreateGroup {
        /// The group display name to create.
        name: String,
    },
    /// Delete a site group. Its member sites fall back to the synthetic
    /// "Unallocated" bucket (their membership entries are dropped). Replies
    /// [`super::Response::Ok`].
    DeleteGroup {
        /// The group name to delete.
        name: String,
    },
    /// Replace the group display order. `order` must be an exact permutation of
    /// the existing group names. Replies [`super::Response::Ok`].
    SetGroupOrder {
        /// The full set of group names in the desired display order.
        order: Vec<String>,
    },
    /// Set or clear a site's group membership (a site belongs to at most one
    /// group). `Some(group)` must name an existing group; `None` moves the site
    /// to "Unallocated". Replies [`super::Response::Ok`].
    SetSiteGroup {
        /// The site name.
        site: String,
        /// The group to assign, or `None` to unassign.
        group: Option<String>,
    },
    /// Star or unstar a site in the GUI. `favourite: true` marks it, `false`
    /// clears it; both are idempotent. Like [`Request::SetSiteGroup`] the name
    /// is not validated against live sites. Replies [`super::Response::Ok`].
    SetSiteFavourite {
        /// The site name.
        site: String,
        /// Whether the site is a favourite.
        favourite: bool,
    },
    /// Rename a site group, preserving its display position and moving every
    /// member with it. Replies [`super::Response::Ok`]. Rejected if `to` is
    /// empty, the reserved `Unallocated`, or a case-insensitive duplicate of a
    /// different group, or if `from` names no group.
    RenameGroup {
        /// The current group name.
        from: String,
        /// The new group name.
        to: String,
    },
    /// Enable or disable the proxy's symlink-escape protection (the global
    /// `symlink_protection` setting). When disabled, the proxy serves assets
    /// and resolves scripts reached via a symlink that resolves outside a
    /// site's document root. Takes effect immediately (no daemon restart) and
    /// is persisted to config.
    SetSymlinkProtection {
        /// `true` = protection on (block escapes); `false` = allow escapes.
        enabled: bool,
    },
    /// Override a site's front-controller mode. When enabled, every request
    /// funnels through the site-root `index.php`; when disabled, a named `.php`
    /// under the served root is executed directly. Persisted per site and
    /// applied on the next request. See
    /// [`yerd_core::Site::uses_front_controller`].
    SetFrontController {
        /// The site name.
        name: String,
        /// `true` = front-controller mode; `false` = direct script execution.
        enabled: bool,
    },
    /// Enable or disable the MCP server gate (whether `yerd mcp` serves tools
    /// to local AI agents). Persisted to config and reported back through
    /// [`crate::StatusReport::mcp_enabled`]; the daemon itself runs no MCP
    /// server, so this only gates `yerd mcp` sessions.
    SetMcpEnabled {
        /// `true` = agents may call Yerd's MCP tools; `false` = gated off.
        enabled: bool,
    },
    /// Enable or disable LAN exposure (serving `.test` sites to other devices on
    /// the network). Persisted to config; the actual re-bind happens on the
    /// daemon restart the CLI triggers next, so this is persist-only here.
    /// Reported back via [`crate::StatusReport::lan_enabled`].
    SetLanEnabled {
        /// `true` = expose to the LAN; `false` = loopback-only.
        enabled: bool,
    },
    /// Mint a one-time, expiring code for the remote-device bootstrap and return
    /// the setup URL + the CA fingerprint (for out-of-band verification). Only
    /// valid while LAN mode is up; otherwise the daemon returns an error.
    MintRemoteSetupCode,
    /// Install (or remove) the Yerd CA into the per-user **browser** NSS stores
    /// (`~/.pki/nssdb`, Firefox profiles, Snap/Flatpak). Runs unprivileged as
    /// the daemon's user; the CA PEM is read from disk daemon-side, so it is
    /// **not** carried on the wire. Reported back via [`crate::Response::BrowserTrust`].
    TrustBrowsers {
        /// `true` removes the CA from the NSS stores; `false` installs it.
        uninstall: bool,
    },
    /// Add a path-prefix **routing** rule to a site: URIs under `prefix` that
    /// match no real file are handled by `target`, a path relative to the site's
    /// served root. Unlike [`Self::AddProxyRule`], which forwards to an HTTP
    /// upstream, this resolves to a file inside the site's own tree - a nested
    /// front controller (`api/index.php`) or an SPA document (`index.html`).
    AddRouteRule {
        /// The site the rule attaches to.
        site: String,
        /// The path prefix, e.g. `/api` (must begin with `/`).
        prefix: String,
        /// The target path relative to the served root (validated by the
        /// daemon; never absolute and never containing `..`).
        target: String,
    },
    /// Remove a path-prefix routing rule from a site.
    RemoveRouteRule {
        /// The site the rule is on.
        site: String,
        /// The path prefix to remove.
        prefix: String,
    },
    /// Enumerate every site's path-prefix routing rules.
    ListRoutes,
    /// Set a custom response header on a PHP site or whole-host proxy. The
    /// proxy adds it to every response for the site or proxy, replacing any
    /// same-named header. Setting a name it already has (ignoring case)
    /// replaces that entry.
    SetResponseHeader {
        /// The site or whole-host proxy the header attaches to (a site wins
        /// over a same-named proxy, as for domains).
        site: String,
        /// The header name (validated by the daemon).
        name: String,
        /// The header value (validated by the daemon).
        value: String,
    },
    /// Remove a custom response header from a PHP site or whole-host proxy.
    RemoveResponseHeader {
        /// The site or whole-host proxy the header is on.
        site: String,
        /// The header name to remove, matched ignoring case.
        name: String,
    },
    /// Enumerate every site's and whole-host proxy's custom response headers.
    ListResponseHeaders,
    /// Read the outbound-proxy settings and the proxy they resolve to. Replies
    /// [`crate::Response::NetworkSettings`]; every URL is redacted.
    GetNetworkSettings,
    /// Save the outbound-proxy settings, then re-detect (login shell included).
    /// A `None` field keeps the stored value; `Some("")` or `Some(vec![])`
    /// clears it. A URL whose password is the redacted `***` keeps the stored
    /// password only while scheme, user, host and port are unchanged. Replies
    /// [`crate::Response::NetworkSettings`].
    SetNetworkSettings {
        /// The mode to use.
        mode: yerd_core::network::OutboundProxyMode,
        /// Manual proxy for `http://` requests.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        http_proxy: Option<String>,
        /// Manual proxy for `https://` requests; empty falls back to the HTTP
        /// proxy.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        https_proxy: Option<String>,
        /// User bypass entries.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        no_proxy: Option<Vec<String>>,
    },
    /// Re-detect the proxy (login shell included) and fetch Yerd's release
    /// manifest through it. Replies [`crate::Response::NetworkTest`].
    TestNetwork,
    /// Read the `.yerd.toml` in a project directory, or draft one from the
    /// site at that directory (or defaults) when there is none. Replies
    /// [`crate::Response::ProjectConfig`]; an unparseable file is
    /// [`crate::ErrorCode::ProjectFileInvalid`].
    ProjectConfigDraft {
        /// The project directory (canonicalised by the daemon).
        path: PathBuf,
    },
    /// Apply a project directory's `.yerd.toml`, with its `.yerd.local.toml`
    /// overrides on top, as a background job. Replies
    /// [`crate::Response::JobStarted`]; progress is polled via
    /// [`Self::JobStatus`].
    ApplyProjectConfig {
        /// The project directory (canonicalised by the daemon).
        path: PathBuf,
        /// Wizard output to write as `.yerd.toml` first; refused when the
        /// file already exists. `None` applies the existing file. Existing
        /// local overrides are kept and still win.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        contents: Option<String>,
        /// The `[[processes]]` digest the user confirmed (the draft's
        /// `processes_digest`). The file's processes are imported only when
        /// it matches the file being applied or the site's stored trust.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        trust_processes: Option<String>,
    },
    /// Write a site's current settings to `.yerd.toml` in its directory,
    /// keeping the file's `name`, services, extensions and processes, then
    /// delete its `.yerd.local.toml`. Replies
    /// [`crate::Response::ProjectConfig`].
    ExportProjectConfig {
        /// Site name.
        site: String,
        /// The project directory the caller expects the site to serve. When
        /// given, the export is refused unless the site still serves it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dir: Option<PathBuf>,
    },
    /// Enumerate every site's processes with their status. Replies
    /// [`crate::Response::SiteProcesses`]; clients filter by site.
    ListSiteProcesses,
    /// Start a site's processes: one by name, or with `None` warm the site's
    /// `on_request` set (as a first request would) and start its `always`
    /// processes. Replies [`crate::Response::Ok`].
    StartSiteProcesses {
        /// Site name.
        site: String,
        /// The process to start; `None` for the whole site.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// Stop a site's processes: one by name, or with `None` every running
    /// process on the site. Replies [`crate::Response::Ok`].
    StopSiteProcesses {
        /// Site name.
        site: String,
        /// The process to stop; `None` for the whole site.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// Restart one running `daemon` process on its own, without stopping the
    /// rest of the site's set (for a worker such as Horizon that must reload
    /// changed code). A process that is not running is started instead.
    /// Replies [`crate::Response::Ok`] once the new process is ready.
    RestartSiteProcess {
        /// Site name.
        site: String,
        /// Process name.
        name: String,
    },
    /// [`Request::StartSiteProcesses`] for an AI agent (`yerd mcp`): a named
    /// `manual` process is refused with [`crate::ErrorCode::ProcessRefused`],
    /// and with `None` only the `on_request` and `always` processes start. A
    /// `manual` process is an arbitrary user command an agent must not run. A
    /// separate variant rather than a flag, so a daemon that predates it
    /// rejects the request instead of ignoring the restriction.
    AgentStartSiteProcesses {
        /// Site name.
        site: String,
        /// The process to start; `None` for the site's non-`manual` processes.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// [`Request::RestartSiteProcess`] for an AI agent (`yerd mcp`): a `manual`
    /// process is refused with [`crate::ErrorCode::ProcessRefused`], for the
    /// same reason as [`Request::AgentStartSiteProcesses`].
    AgentRestartSiteProcess {
        /// Site name.
        site: String,
        /// Process name.
        name: String,
    },
    /// Read the tail of one process's log. Replies
    /// [`crate::Response::SiteProcessLogs`].
    SiteProcessLogs {
        /// Site name.
        site: String,
        /// Process name.
        name: String,
        /// How many trailing lines to return.
        lines: u32,
    },
    /// Add a process definition to a site. Replies [`crate::Response::Ok`].
    AddSiteProcess {
        /// Site name.
        site: String,
        /// The new definition.
        process: crate::SiteProcessSpec,
    },
    /// Replace a site's process definition, keeping its position; the new
    /// definition may rename it. Replies [`crate::Response::Ok`].
    UpdateSiteProcess {
        /// Site name.
        site: String,
        /// The current process name.
        name: String,
        /// The full replacement definition.
        process: crate::SiteProcessSpec,
    },
    /// Remove a process definition from a site, stopping it first. Replies
    /// [`crate::Response::Ok`].
    RemoveSiteProcess {
        /// Site name.
        site: String,
        /// Process name.
        name: String,
    },
    /// Change a site's process overrides. A `None` value keeps the current
    /// override; a `reset_*` flag clears it so the global default applies
    /// (the flag wins over a value sent with it). Replies
    /// [`crate::Response::Ok`].
    SetSiteProcessSettings {
        /// Site name.
        site: String,
        /// New idle timeout override, in minutes (greater than zero).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        idle_timeout_minutes: Option<u32>,
        /// New `wake_on_shared` override.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wake_on_shared: Option<bool>,
        /// Clear the idle timeout override.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        reset_idle_timeout: bool,
        /// Clear the `wake_on_shared` override.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        reset_wake_on_shared: bool,
    },
    /// Read the global site-process defaults. Replies
    /// [`crate::Response::SiteProcessDefaults`].
    GetSiteProcessDefaults,
    /// Change the global site-process defaults. Fields in `reset` go back to
    /// their built-in values first, then every provided value is applied; a
    /// `None` value keeps the current setting. Numeric values must be greater
    /// than zero. Replies [`crate::Response::SiteProcessDefaults`].
    SetSiteProcessDefaults {
        /// Idle minutes before `on_request` processes stop.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        idle_minutes: Option<u32>,
        /// Seconds a non-navigation request is held during warm-up.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        hold_secs: Option<u32>,
        /// Seconds a failed warm-up shows its error before a retry.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        failure_cooldown_secs: Option<u32>,
        /// Seconds one `run` process may take.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        run_timeout_secs: Option<u32>,
        /// Seconds a `daemon` without a readiness check must stay alive.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        alive_secs: Option<u32>,
        /// Seconds between the stop signal and a group SIGKILL.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stop_grace_secs: Option<u32>,
        /// Whether tunnel and LAN traffic may start processes.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wake_on_shared: Option<bool>,
        /// MiB a process log may reach before it is rotated.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        log_max_mb: Option<u32>,
        /// Fields to restore to their built-in values.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        reset: Vec<crate::SiteProcessDefaultField>,
    },
    /// Turn Yerd-managed serving of a Laravel Rust site on or off. On writes
    /// the site's `laravel-rust` process (`npm run dev` on the site's port,
    /// started on the first request); off removes it. Replies
    /// [`crate::Response::Ok`], or `not_found` for a site that is not a
    /// Laravel Rust site.
    SetLaravelRustServer {
        /// Site name.
        site: String,
        /// Whether Yerd runs the app's dev server.
        enabled: bool,
    },
    /// Read a Laravel Rust site's port, whether Yerd runs it, the manual
    /// command and any `trust_proxies` hint. Replies
    /// [`crate::Response::LaravelRustStatus`].
    LaravelRustStatus {
        /// Site name.
        site: String,
    },
    /// Turn Yerd-managed serving of a Laravel Go site on or off. On writes the
    /// site's `laravel-go` process (`npm run dev` on the site's port, started
    /// on the first request); off removes it. Replies [`crate::Response::Ok`],
    /// or `not_found` for a site that is not a Laravel Go site.
    SetLaravelGoServer {
        /// Site name.
        site: String,
        /// Whether Yerd runs the app's dev server.
        enabled: bool,
    },
    /// Read a Laravel Go site's port, whether Yerd runs it, the manual
    /// command, any `m.Proxies` hint and any Go availability problem. Replies
    /// [`crate::Response::LaravelGoStatus`].
    LaravelGoStatus {
        /// Site name.
        site: String,
    },
    /// Set the user-interface language the daemon, CLI and GUI render in.
    /// Persisted to config and reported back through
    /// [`crate::StatusReport::language`]; replies [`crate::Response::Ok`].
    SetLanguage {
        /// The new language.
        language: yerd_core::Language,
    },
    /// Mint a one-click Adminer login for a running SQL service, optionally
    /// landing in `database`. Additive. Replies
    /// [`crate::Response::AdminerUrl`].
    OpenAdminer {
        /// Service id (must be a running built-in SQL engine).
        service: String,
        /// The database to open, or `None` for the server overview.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        database: Option<String>,
    },
    /// Set the `.test` domain a web tool answers (only `adminer` today).
    /// Additive. Setting the tool's default (`adminer.test`) restores it.
    /// Replies [`crate::Response::Ok`].
    SetWebToolDomain {
        /// The web tool's id (`adminer`).
        tool: String,
        /// The full domain, e.g. `db.test`. Never a wildcard.
        domain: String,
    },
    /// Open a site on its own LAN port, or close it. Opening gives the site a
    /// stable port saved in config (kept if it already has one) and starts
    /// serving it at `http://<lan-ip>:<port>` while LAN mode is up; closing
    /// stops serving it and forgets the port. Opening replies
    /// [`crate::Response::LanSite`]; closing replies [`crate::Response::Ok`].
    SetSiteLan {
        /// Site name.
        site: String,
        /// `true` opens the site on the LAN; `false` closes it.
        open: bool,
    },
    /// List the sites opened on the LAN. Replies
    /// [`crate::Response::LanSites`].
    ListLanSites,
    /// One stage of changing the TLD Yerd serves. The elevated `yerd tld set`
    /// drives the stages around its resolver installs; the GUI sends only
    /// [`TldChangeStage::Check`]. Replies [`crate::Response::Ok`], or an error
    /// with [`crate::ErrorCode::InvalidSetting`],
    /// [`crate::ErrorCode::TldElevationRequired`], or
    /// [`crate::ErrorCode::Internal`] when `Commit` can't save the config or
    /// the daemon's platform can't change the TLD.
    SetTld {
        /// The requested TLD, a single label such as `yerd`.
        tld: String,
        /// Which stage of the change this request runs.
        stage: TldChangeStage,
    },
    /// Detect another tool's settings for a project folder and preview the
    /// `.yerd.toml` they translate to. Replies
    /// [`crate::Response::MigrationPreview`]. Accepting it is
    /// [`Self::ApplyProjectConfig`] with the preview's `contents`.
    MigrationPreview {
        /// The project directory (canonicalised by the daemon).
        path: PathBuf,
        /// The tool to translate; `None` picks the only detected one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tool: Option<crate::MigrationTool>,
    },
    /// List sites without a `.yerd.toml` whose settings another tool can
    /// import. Replies [`crate::Response::MigrationCandidates`].
    MigrationCandidates {
        /// Only sites under this folder; `None` for every site.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        root: Option<PathBuf>,
    },
    /// Dry run of a bulk import of every site a tool knows. Replies
    /// [`crate::Response::MigrationPlan`].
    MigrationPlan {
        /// The tool to import from.
        tool: crate::MigrationTool,
    },
    /// Run a bulk import as a background job. Replies
    /// [`crate::Response::JobStarted`].
    ApplyMigration {
        /// The tool to import from.
        tool: crate::MigrationTool,
        /// Per folder, the `[[processes]]` digest the user confirmed. A site's
        /// processes are imported only when its digest matches.
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        trust_processes: BTreeMap<PathBuf, String>,
    },
    /// Read the preferred editor and terminal and the per-site editor
    /// overrides. Replies [`crate::Response::ExternalApps`].
    GetExternalApps,
    /// Set or clear one external-app preference slot: the global editor or
    /// terminal, or with `site` a per-site editor override. A `None` choice
    /// clears the slot (auto, or the global choice for a site). A terminal
    /// takes no site. Like [`Request::SetSiteFavourite`] the site name is not
    /// validated against live sites. Replies [`crate::Response::ExternalApps`].
    SetExternalApp {
        /// Editor or terminal.
        kind: yerd_core::AppKind,
        /// The site whose editor override to set, or `None` for the global slot.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        site: Option<String>,
        /// The new choice, or `None` to clear the slot.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        choice: Option<yerd_core::AppChoice>,
    },
    /// List the git worktrees Yerd serves, of every site or one. Replies
    /// [`crate::Response::Worktrees`].
    ListWorktrees {
        /// Only this site's worktrees.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        site: Option<String>,
    },
    /// Create a git worktree of a Laravel site and set it up as its own site.
    /// Replies [`crate::Response::WorktreeProvision`], once setup ends or the
    /// timeout passes when `wait` is set.
    WorktreeAdd {
        /// What to create.
        spec: Box<crate::WorktreeAddSpec>,
    },
    /// Wait for a worktree's setup. Replies
    /// [`crate::Response::WorktreeProvision`].
    WorktreeWait {
        /// The worktree's folder.
        path: PathBuf,
        /// The longest to hold the reply, in seconds.
        #[serde(default = "crate::worktree::default_timeout_seconds")]
        timeout_seconds: u32,
    },
    /// Set up a worktree, or resume a setup that failed. An option left out
    /// keeps what the unfinished setup was asked for. Replies
    /// [`crate::Response::JobStarted`].
    WorktreeSetup {
        /// The worktree's folder.
        path: PathBuf,
        /// What to build.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        build: Option<crate::WorktreeBuild>,
        /// The database mode.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        db: Option<crate::WorktreeDbMode>,
        /// Whether to run migrations.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        migrate: Option<bool>,
    },
    /// Switch a worktree's database. Replies [`crate::Response::JobStarted`].
    WorktreeSetDatabase {
        /// The worktree's folder.
        path: PathBuf,
        /// The database mode to switch to.
        db: crate::WorktreeDbMode,
        /// Whether to run migrations.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        migrate: Option<bool>,
    },
    /// Remove a worktree Yerd created, with its site. Its branch is kept.
    /// Replies [`crate::Response::WorktreeRemoved`].
    WorktreeRemove {
        /// The worktree's folder.
        path: PathBuf,
        /// Discard uncommitted changes, which are otherwise refused with
        /// [`crate::ErrorCode::WorktreeDirty`].
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        force: bool,
        /// Also drop the isolated database, if Yerd created it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        drop_database: bool,
    },
    /// Choose where new worktrees go. Replies [`crate::Response::Ok`].
    SetWorktreeLocation {
        /// Inside the project, or beside it.
        location: crate::WorktreeLocation,
    },
}

/// The stages of a [`Request::SetTld`] change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum TldChangeStage {
    /// Validate the change with no side effects.
    Check,
    /// Validate, then make the DNS responder also answer the new TLD.
    Prepare,
    /// Persist the new TLD and restart the daemon onto it. Refused unless the
    /// new TLD's resolver is installed and the old one is gone.
    Commit,
    /// Stop answering the new TLD after a failed change.
    Abort,
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::match_same_arms
)]
mod variant_name_pinning {
    use super::*;
    use std::path::PathBuf;

    // Inline (not in tests/) so the #[non_exhaustive] enum matches
    // exhaustively: a renamed Rust variant fails this match at compile time.
    #[allow(dead_code, clippy::too_many_lines)]
    fn pin(r: Request) {
        match r {
            Request::Ping => {}
            Request::ListSites => {}
            Request::Park { .. } => {}
            Request::Link { .. } => {}
            Request::Unlink { .. } => {}
            Request::ListParked => {}
            Request::Unpark { .. } => {}
            Request::SetPhp { .. } => {}
            Request::ClearPhp { .. } => {}
            Request::SetSecure { .. } => {}
            Request::SetWebRoot { .. } => {}
            Request::AddDomain { .. } => {}
            Request::RemoveDomain { .. } => {}
            Request::SetPrimaryDomain { .. } => {}
            Request::ResetDomains { .. } => {}
            Request::DaemonInfo => {}
            Request::InstallPhp { .. } => {}
            Request::InstallPhpStreamed { .. } => {}
            Request::SetDefaultPhp { .. } => {}
            Request::ListPhp => {}
            Request::UpdatePhp { .. } => {}
            Request::CheckPhpUpdates => {}
            Request::AvailablePhp => {}
            Request::SetPhpSettings { .. } => {}
            Request::SetPhpVersionSettings { .. } => {}
            Request::SetPhpDirectives { .. } => {}
            Request::SetPhpPoolSettings { .. } => {}
            Request::SetXdebug { .. } => {}
            Request::AddPhpExtension { .. } => {}
            Request::RemovePhpExtension { .. } => {}
            Request::ListPhpExtensions => {}
            Request::RestartPhp { .. } => {}
            Request::PhpLogs { .. } => {}
            Request::RestartAllPhp => {}
            Request::UninstallPhp { .. } => {}
            Request::Status => {}
            Request::Diagnose => {}
            Request::DoctorFix => {}
            Request::RestartDaemon => {}
            Request::ListServices => {}
            Request::AvailableServices => {}
            Request::AvailableWordpressVersions => {}
            Request::MintWordpressLoginToken { .. } => {}
            Request::SetWordpressAutoLogin { .. } => {}
            Request::WordpressAdminUsers { .. } => {}
            Request::InstallService { .. } => {}
            Request::UninstallService { .. } => {}
            Request::StartService { .. } => {}
            Request::StopService { .. } => {}
            Request::RestartService { .. } => {}
            Request::SetServicePort { .. } => {}
            Request::SetServiceOverrides { .. } => {}
            Request::ServiceOverrides { .. } => {}
            Request::ServiceLogs { .. } => {}
            Request::AddService { .. } => {}
            Request::RemoveService { .. } => {}
            Request::SetServiceAutostart { .. } => {}
            Request::SetServiceSite { .. } => {}
            Request::AddableServiceTypes => {}
            Request::CreateDatabase { .. } => {}
            Request::ListDatabases { .. } => {}
            Request::DropDatabase { .. } => {}
            Request::BackupDatabase { .. } => {}
            Request::RestoreDatabase { .. } => {}
            Request::CreateDbSnapshot { .. } => {}
            Request::ListDbSnapshots { .. } => {}
            Request::RestoreDbSnapshot { .. } => {}
            Request::DeleteDbSnapshot { .. } => {}
            Request::ImportDatabase { .. } => {}
            Request::SetDbSnapshotKeep { .. } => {}
            Request::ListBuckets => {}
            Request::CreateBucket { .. } => {}
            Request::DropBucket { .. } => {}
            Request::BucketStats { .. } => {}
            Request::S3Credentials { .. } => {}
            Request::ChangeServiceVersion { .. } => {}
            Request::UpdateService { .. } => {}
            Request::ListDumps { .. } => {}
            Request::ClearDumps => {}
            Request::DeleteDump { .. } => {}
            Request::SetDumpsEnabled { .. } => {}
            Request::SetDumpsPort { .. } => {}
            Request::SetDumpFeature { .. } => {}
            Request::SetDumpsPersist { .. } => {}
            Request::DumpsStatus => {}
            Request::InsightsStatus => {}
            Request::SetInsightsEnabled { .. } => {}
            Request::SetInsightsThresholds { .. } => {}
            Request::InsightsOverview { .. } => {}
            Request::ListInsightsRequests { .. } => {}
            Request::GetInsightsRequest { .. } => {}
            Request::DismissInsightsIssue { .. } => {}
            Request::ClearInsights { .. } => {}
            Request::ListMails => {}
            Request::GetMail { .. } => {}
            Request::ClearMails => {}
            Request::DeleteMails { .. } => {}
            Request::MarkMailsRead { .. } => {}
            Request::SetMailPort { .. } => {}
            Request::SetFallbackPorts { .. } => {}
            Request::SetDnsPort { .. } => {}
            Request::SetMailEnabled { .. } => {}
            Request::ListTools => {}
            Request::CheckToolUpdates => {}
            Request::InstallNode { .. } => {}
            Request::SetNodeVersion { .. } => {}
            Request::ListNode => {}
            Request::AvailableNode => {}
            Request::InstallNodeStreamed { .. } => {}
            Request::UninstallNode { .. } => {}
            Request::ClearNodeVersion { .. } => {}
            Request::NodeSite { .. } => {}
            Request::NodeSites => {}
            Request::ReleaseNotes => {}
            Request::Contributors => {}
            Request::InstallTool { .. } => {}
            Request::UninstallTool { .. } => {}
            Request::InstallToolStreamed { .. } => {}
            Request::CreateSite { .. } => {}
            Request::JobStatus { .. } => {}
            Request::JobCancel { .. } => {}
            Request::AgentJobStatus { .. } => {}
            Request::RunTinker { .. } => {}
            Request::CheckUpdate { .. } => {}
            Request::CachedUpdateStatus => {}
            Request::SetUpdateChannel { .. } => {}
            Request::StageUpdate { .. } => {}
            Request::InstallCloudflaredStreamed => {}
            Request::StartQuickTunnel { .. } => {}
            Request::StopTunnel { .. } => {}
            Request::TunnelStatus => {}
            Request::CloudflaredLogin => {}
            Request::CreateNamedTunnel { .. } => {}
            Request::ListNamedTunnels => {}
            Request::RouteTunnelDns { .. } => {}
            Request::SetSiteTunnel { .. } => {}
            Request::StartNamedTunnel => {}
            Request::StopNamedTunnel => {}
            Request::DeleteNamedTunnel { .. } => {}
            Request::SetTunnelPassword { .. } => {}
            Request::ListTunnelProviders => {}
            Request::SetNgrokAuthtoken { .. } => {}
            Request::SetNgrokDomain { .. } => {}
            Request::EnableZrok { .. } => {}
            Request::DisableZrok => {}
            Request::SetDefaultTunnelProvider { .. } => {}
            Request::ListGroups => {}
            Request::CreateGroup { .. } => {}
            Request::DeleteGroup { .. } => {}
            Request::SetGroupOrder { .. } => {}
            Request::SetSiteGroup { .. } => {}
            Request::SetSiteFavourite { .. } => {}
            Request::RenameGroup { .. } => {}
            Request::SetSymlinkProtection { .. } => {}
            Request::SetFrontController { .. } => {}
            Request::AddProxy { .. } => {}
            Request::RemoveProxy { .. } => {}
            Request::AddProxyRule { .. } => {}
            Request::RemoveProxyRule { .. } => {}
            Request::UpdateProxy { .. } => {}
            Request::UpdateProxyRule { .. } => {}
            Request::ListProxies => {}
            Request::SetMcpEnabled { .. } => {}
            Request::GetNetworkSettings => {}
            Request::SetNetworkSettings { .. } => {}
            Request::TestNetwork => {}
            Request::SetLanEnabled { .. } => {}
            Request::MintRemoteSetupCode => {}
            Request::TrustBrowsers { .. } => {}
            Request::AddRouteRule { .. } => {}
            Request::RemoveRouteRule { .. } => {}
            Request::ListRoutes => {}
            Request::SetResponseHeader { .. } => {}
            Request::RemoveResponseHeader { .. } => {}
            Request::ListResponseHeaders => {}
            Request::ProjectConfigDraft { .. } => {}
            Request::ApplyProjectConfig { .. } => {}
            Request::ExportProjectConfig { .. } => {}
            Request::ListSiteProcesses => {}
            Request::StartSiteProcesses { .. } => {}
            Request::StopSiteProcesses { .. } => {}
            Request::RestartSiteProcess { .. } => {}
            Request::AgentStartSiteProcesses { .. } => {}
            Request::AgentRestartSiteProcess { .. } => {}
            Request::SiteProcessLogs { .. } => {}
            Request::AddSiteProcess { .. } => {}
            Request::UpdateSiteProcess { .. } => {}
            Request::RemoveSiteProcess { .. } => {}
            Request::SetSiteProcessSettings { .. } => {}
            Request::GetSiteProcessDefaults => {}
            Request::SetSiteProcessDefaults { .. } => {}
            Request::SetLaravelRustServer { .. } => {}
            Request::LaravelRustStatus { .. } => {}
            Request::SetLaravelGoServer { .. } => {}
            Request::LaravelGoStatus { .. } => {}
            Request::SetLanguage { .. } => {}
            Request::OpenAdminer { .. } => {}
            Request::SetWebToolDomain { .. } => {}
            Request::SetSiteLan { .. } => {}
            Request::ListLanSites => {}
            Request::SetTld { .. } => {}
            Request::MigrationPreview { .. } => {}
            Request::MigrationCandidates { .. } => {}
            Request::MigrationPlan { .. } => {}
            Request::ApplyMigration { .. } => {}
            Request::GetExternalApps => {}
            Request::SetExternalApp { .. } => {}
            Request::ListWorktrees { .. } => {}
            Request::WorktreeAdd { .. } => {}
            Request::WorktreeWait { .. } => {}
            Request::WorktreeSetup { .. } => {}
            Request::WorktreeSetDatabase { .. } => {}
            Request::WorktreeRemove { .. } => {}
            Request::SetWorktreeLocation { .. } => {}
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn touch_every_variant() {
        pin(Request::Ping);
        pin(Request::ListWorktrees { site: None });
        pin(Request::WorktreeWait {
            path: PathBuf::from("/x"),
            timeout_seconds: 300,
        });
        pin(Request::WorktreeSetup {
            path: PathBuf::from("/x"),
            build: None,
            db: None,
            migrate: None,
        });
        pin(Request::WorktreeSetDatabase {
            path: PathBuf::from("/x"),
            db: crate::WorktreeDbMode::Share,
            migrate: None,
        });
        pin(Request::WorktreeRemove {
            path: PathBuf::from("/x"),
            force: false,
            drop_database: false,
        });
        pin(Request::SetWorktreeLocation {
            location: crate::WorktreeLocation::Inside,
        });
        pin(Request::ListSites);
        pin(Request::Park {
            path: PathBuf::from("/x"),
        });
        pin(Request::Link {
            name: "x".into(),
            path: PathBuf::from("/x"),
        });
        pin(Request::Unlink { name: "x".into() });
        pin(Request::ListParked);
        pin(Request::Unpark { path: "/x".into() });
        pin(Request::SetPhp {
            name: "x".into(),
            version: PhpVersion::new(8, 3),
        });
        pin(Request::ClearPhp { name: "x".into() });
        pin(Request::SetSecure {
            name: "x".into(),
            secure: true,
        });
        pin(Request::SetWebRoot {
            name: "x".into(),
            path: Some("public".into()),
        });
        pin(Request::AddDomain {
            name: "foo".into(),
            domain: "api.foo.test".into(),
        });
        pin(Request::RemoveDomain {
            name: "foo".into(),
            domain: "api.foo.test".into(),
        });
        pin(Request::SetPrimaryDomain {
            name: "foo".into(),
            domain: "corp.test".into(),
        });
        pin(Request::ResetDomains { name: "foo".into() });
        pin(Request::DaemonInfo);
        pin(Request::InstallPhp {
            version: PhpVersion::new(8, 5),
            confirm_legacy: false,
        });
        pin(Request::SetDefaultPhp {
            version: PhpVersion::new(8, 5),
        });
        pin(Request::ListPhp);
        pin(Request::UpdatePhp {
            version: Some(PhpVersion::new(8, 5)),
        });
        pin(Request::CheckPhpUpdates);
        pin(Request::AvailablePhp);
        pin(Request::SetPhpSettings {
            settings: BTreeMap::new(),
        });
        pin(Request::AddPhpExtension {
            version: PhpVersion::new(8, 5),
            path: "/a/scrypt.so".into(),
            name: None,
            zend: false,
        });
        pin(Request::RemovePhpExtension {
            version: PhpVersion::new(8, 5),
            name: "scrypt".into(),
        });
        pin(Request::ListPhpExtensions);
        pin(Request::RestartPhp {
            version: PhpVersion::new(8, 5),
        });
        pin(Request::PhpLogs {
            version: PhpVersion::new(8, 5),
            lines: 100,
        });
        pin(Request::RestartAllPhp);
        pin(Request::UninstallPhp {
            version: PhpVersion::new(8, 5),
        });
        pin(Request::Status);
        pin(Request::Diagnose);
        pin(Request::DoctorFix);
        pin(Request::RestartDaemon);
        pin(Request::ListServices);
        pin(Request::AvailableServices);
        pin(Request::AvailableWordpressVersions);
        pin(Request::MintWordpressLoginToken {
            site: "blog".into(),
        });
        pin(Request::SetWordpressAutoLogin {
            name: "blog".into(),
            enabled: true,
            user: Some("admin".into()),
        });
        pin(Request::WordpressAdminUsers {
            site: "blog".into(),
        });
        pin(Request::InstallService {
            service: "redis".into(),
            version: "8".into(),
        });
        pin(Request::UninstallService {
            service: "redis".into(),
            version: "8".into(),
            purge: false,
        });
        pin(Request::StartService {
            service: "redis".into(),
        });
        pin(Request::StopService {
            service: "redis".into(),
        });
        pin(Request::RestartService {
            service: "redis".into(),
        });
        pin(Request::SetServicePort {
            service: "redis".into(),
            port: 6380,
            secondary: false,
        });
        pin(Request::SetServiceOverrides {
            service: "mysql".into(),
            overrides: BTreeMap::new(),
        });
        pin(Request::ServiceOverrides {
            service: "mysql".into(),
        });
        pin(Request::ServiceLogs {
            service: "redis".into(),
            lines: 100,
        });
        pin(Request::CreateDatabase {
            service: "mysql".into(),
            name: "app".into(),
        });
        pin(Request::ListDatabases {
            service: "mysql".into(),
        });
        pin(Request::DropDatabase {
            service: "mysql".into(),
            name: "app".into(),
        });
        pin(Request::BackupDatabase {
            service: "mysql".into(),
            name: "app".into(),
            path: PathBuf::from("/x/app.sql"),
        });
        pin(Request::RestoreDatabase {
            service: "mysql".into(),
            name: "app".into(),
            path: PathBuf::from("/x/app.sql"),
            replace: false,
            skip_snapshot: false,
        });
        pin(Request::CreateDbSnapshot {
            service: "mysql".into(),
            name: "app".into(),
            snapshot_name: Some("before".into()),
        });
        pin(Request::ListDbSnapshots {
            service: "mysql".into(),
            name: "app".into(),
        });
        pin(Request::RestoreDbSnapshot {
            service: "mysql".into(),
            name: "app".into(),
            id: "20261209T143005000Z".into(),
            skip_snapshot: false,
        });
        pin(Request::DeleteDbSnapshot {
            service: "mysql".into(),
            name: "app".into(),
            id: "20261209T143005000Z".into(),
        });
        pin(Request::ImportDatabase {
            service: "mysql".into(),
            name: "app".into(),
            path: PathBuf::from("/x/app.sql.gz"),
        });
        pin(Request::SetDbSnapshotKeep { keep: 10 });
        pin(Request::ListBuckets);
        pin(Request::CreateBucket {
            name: "assets".into(),
        });
        pin(Request::DropBucket {
            name: "assets".into(),
        });
        pin(Request::BucketStats {
            name: "assets".into(),
        });
        pin(Request::S3Credentials { show_secret: false });
        pin(Request::ChangeServiceVersion {
            service: "redis".into(),
            version: "9.1.0".into(),
        });
        pin(Request::UpdateService {
            service: "redis".into(),
        });
        pin(Request::ListDumps { since_id: 0 });
        pin(Request::ClearDumps);
        pin(Request::DeleteDump { id: 1 });
        pin(Request::SetDumpsEnabled { enabled: true });
        pin(Request::SetDumpsPort { port: 2304 });
        pin(Request::SetDumpFeature {
            feature: "queries".into(),
            enabled: true,
        });
        pin(Request::SetDumpsPersist { persist: true });
        pin(Request::DumpsStatus);
        pin(Request::InsightsStatus);
        pin(Request::SetInsightsEnabled {
            site: "blog".into(),
            enabled: true,
        });
        pin(Request::SetInsightsThresholds {
            thresholds: crate::InsightsThresholds::default(),
        });
        pin(Request::InsightsOverview {
            site: "blog".into(),
            range: crate::InsightsRange::OneHour,
        });
        pin(Request::ListInsightsRequests {
            site: "blog".into(),
            range: crate::InsightsRange::FiveMinutes,
            query: None,
            sort: crate::InsightsSort::Slowest,
            limit: 10,
        });
        pin(Request::GetInsightsRequest {
            site: "blog".into(),
            request_id: "0".repeat(32),
            ts_ms: 1,
        });
        pin(Request::DismissInsightsIssue {
            site: "blog".into(),
            key: "00000000000000ff".into(),
            dismissed: true,
        });
        pin(Request::ClearInsights {
            site: "blog".into(),
        });
        pin(Request::ListMails);
        pin(Request::GetMail {
            id: "000001".into(),
        });
        pin(Request::ClearMails);
        pin(Request::DeleteMails {
            ids: vec!["000001".into()],
        });
        pin(Request::MarkMailsRead {
            ids: vec!["000001".into()],
        });
        pin(Request::SetMailPort { port: 2525 });
        pin(Request::SetFallbackPorts {
            http: 8080,
            https: 8443,
        });
        pin(Request::SetMailEnabled { enabled: true });
        pin(Request::ListTools);
        pin(Request::CheckToolUpdates);
        pin(Request::InstallNode {
            version: "22".into(),
        });
        pin(Request::SetNodeVersion {
            version: "22.9.0".into(),
            site: Some("blog".into()),
        });
        pin(Request::ListNode);
        pin(Request::AvailableNode);
        pin(Request::InstallNodeStreamed {
            version: "22".into(),
            update: true,
        });
        pin(Request::UninstallNode {
            version: "22.9.0".into(),
        });
        pin(Request::ClearNodeVersion {
            site: "blog".into(),
        });
        pin(Request::NodeSite {
            site: "blog".into(),
        });
        pin(Request::NodeSites);
        pin(Request::ReleaseNotes);
        pin(Request::Contributors);
        pin(Request::InstallTool {
            tool: "node".into(),
        });
        pin(Request::UninstallTool {
            tool: "node".into(),
        });
        pin(Request::InstallToolStreamed {
            tool: "laravel".into(),
        });
        pin(Request::CreateSite {
            spec: crate::CreateSiteSpec {
                name: "blog".into(),
                parent_dir: PathBuf::from("/srv"),
                php: PhpVersion::new(8, 4),
                secure: true,
                framework: crate::Framework::Laravel {
                    options: laravel_options_fixture(),
                },
            },
        });
        pin(Request::JobStatus {
            job_id: "j1".into(),
            cursor: 0,
        });
        pin(Request::JobCancel {
            job_id: "j1".into(),
        });
        pin(Request::AgentJobStatus {
            job_id: "j1".into(),
            cursor: 0,
        });
        pin(Request::RunTinker {
            site: "app".into(),
            code: "User::count()".into(),
        });
        pin(Request::CheckUpdate {
            channel: Some(crate::Channel::Edge),
        });
        pin(Request::CachedUpdateStatus);
        pin(Request::SetUpdateChannel {
            channel: crate::Channel::Stable,
        });
        pin(Request::StageUpdate { channel: None });
        pin(Request::InstallCloudflaredStreamed);
        pin(Request::StartQuickTunnel {
            site: "app".into(),
            provider: None,
            random_url: false,
        });
        pin(Request::StartQuickTunnel {
            site: "app".into(),
            provider: Some(TunnelProvider::Ngrok),
            random_url: true,
        });
        pin(Request::StopTunnel {
            site: "app".into(),
            provider: None,
        });
        pin(Request::StopTunnel {
            site: "app".into(),
            provider: Some(TunnelProvider::Zrok),
        });
        pin(Request::TunnelStatus);
        pin(Request::CloudflaredLogin);
        pin(Request::CreateNamedTunnel {
            name: "mysite".into(),
        });
        pin(Request::ListNamedTunnels);
        pin(Request::RouteTunnelDns {
            tunnel: "mysite".into(),
            hostname: "app.example.com".into(),
        });
        pin(Request::SetSiteTunnel {
            site: "app".into(),
            hostname: Some("app.example.com".into()),
        });
        pin(Request::StartNamedTunnel);
        pin(Request::StopNamedTunnel);
        pin(Request::DeleteNamedTunnel {
            name: "mysite".into(),
        });
        pin(Request::SetTunnelPassword {
            site: "app".into(),
            password: Some("secret".into()),
        });
        pin(Request::ListTunnelProviders);
        pin(Request::SetNgrokAuthtoken {
            authtoken: Some("tok".into()),
        });
        pin(Request::SetNgrokDomain {
            domain: Some("demo.ngrok-free.app".into()),
        });
        pin(Request::EnableZrok { token: "t".into() });
        pin(Request::DisableZrok);
        pin(Request::SetDefaultTunnelProvider {
            provider: TunnelProvider::Zrok,
        });
        pin(Request::ListGroups);
        pin(Request::CreateGroup {
            name: "Blog".into(),
        });
        pin(Request::DeleteGroup {
            name: "Blog".into(),
        });
        pin(Request::SetGroupOrder {
            order: vec!["Blog".into(), "Shop".into()],
        });
        pin(Request::SetSiteGroup {
            site: "app".into(),
            group: Some("Blog".into()),
        });
        pin(Request::SetSiteFavourite {
            site: "app".into(),
            favourite: true,
        });
        pin(Request::RenameGroup {
            from: "Blog".into(),
            to: "Journal".into(),
        });
        pin(Request::SetSymlinkProtection { enabled: true });
        pin(Request::SetFrontController {
            name: "blog".to_owned(),
            enabled: true,
        });
        pin(Request::AddProxy {
            name: "reverb".to_owned(),
            url: "http://localhost:8080".to_owned(),
        });
        pin(Request::RemoveProxy {
            name: "reverb".to_owned(),
        });
        pin(Request::AddProxyRule {
            site: "app".to_owned(),
            prefix: "/app".to_owned(),
            url: "http://127.0.0.1:8080".to_owned(),
        });
        pin(Request::RemoveProxyRule {
            site: "app".to_owned(),
            prefix: "/app".to_owned(),
        });
        pin(Request::UpdateProxy {
            name: "reverb".to_owned(),
            url: "http://localhost:8081".to_owned(),
        });
        pin(Request::UpdateProxyRule {
            site: "app".to_owned(),
            prefix: "/app".to_owned(),
            url: "http://127.0.0.1:8081".to_owned(),
        });
        pin(Request::ListProxies);
        pin(Request::AddRouteRule {
            site: "portal".to_owned(),
            prefix: "/api".to_owned(),
            target: "api/index.php".to_owned(),
        });
        pin(Request::RemoveRouteRule {
            site: "portal".to_owned(),
            prefix: "/api".to_owned(),
        });
        pin(Request::ListRoutes);
        pin(Request::SetResponseHeader {
            site: "api".to_owned(),
            name: "Access-Control-Allow-Origin".to_owned(),
            value: "https://app.test".to_owned(),
        });
        pin(Request::RemoveResponseHeader {
            site: "api".to_owned(),
            name: "Access-Control-Allow-Origin".to_owned(),
        });
        pin(Request::ListResponseHeaders);
        pin(Request::SetMcpEnabled { enabled: true });
        pin(Request::GetNetworkSettings);
        pin(Request::SetNetworkSettings {
            mode: yerd_core::network::OutboundProxyMode::Manual,
            http_proxy: Some("http://proxy:3128".to_owned()),
            https_proxy: None,
            no_proxy: Some(vec![".corp.com".to_owned()]),
        });
        pin(Request::TestNetwork);
        pin(Request::SetLanEnabled { enabled: true });
        pin(Request::MintRemoteSetupCode);
        pin(Request::ProjectConfigDraft {
            path: PathBuf::from("/p/acme"),
        });
        pin(Request::ApplyProjectConfig {
            path: PathBuf::from("/p/acme"),
            contents: Some("php = \"8.4\"\n".into()),
            trust_processes: Some("sha256:00".into()),
        });
        pin(Request::ExportProjectConfig {
            site: "acme".into(),
            dir: Some("/p/acme".into()),
        });
        let spec = crate::SiteProcessSpec {
            name: "vite".into(),
            command: "npm run dev".into(),
            cwd: None,
            kind: yerd_core::site_process::ProcessKind::Daemon,
            mode: yerd_core::site_process::ProcessMode::OnRequest,
            readiness: None,
            stop_signal: yerd_core::site_process::StopSignal::Term,
            stop_grace_secs: None,
        };
        pin(Request::ListSiteProcesses);
        pin(Request::StartSiteProcesses {
            site: "app".into(),
            name: None,
        });
        pin(Request::StopSiteProcesses {
            site: "app".into(),
            name: Some("vite".into()),
        });
        pin(Request::RestartSiteProcess {
            site: "app".into(),
            name: "horizon".into(),
        });
        pin(Request::AgentStartSiteProcesses {
            site: "app".into(),
            name: None,
        });
        pin(Request::AgentRestartSiteProcess {
            site: "app".into(),
            name: "horizon".into(),
        });
        pin(Request::SiteProcessLogs {
            site: "app".into(),
            name: "vite".into(),
            lines: 50,
        });
        pin(Request::AddSiteProcess {
            site: "app".into(),
            process: spec.clone(),
        });
        pin(Request::UpdateSiteProcess {
            site: "app".into(),
            name: "vite".into(),
            process: spec,
        });
        pin(Request::RemoveSiteProcess {
            site: "app".into(),
            name: "vite".into(),
        });
        pin(Request::SetSiteProcessSettings {
            site: "app".into(),
            idle_timeout_minutes: Some(5),
            wake_on_shared: None,
            reset_idle_timeout: false,
            reset_wake_on_shared: true,
        });
        pin(Request::GetSiteProcessDefaults);
        pin(Request::SetSiteProcessDefaults {
            idle_minutes: Some(20),
            hold_secs: None,
            failure_cooldown_secs: None,
            run_timeout_secs: None,
            alive_secs: None,
            stop_grace_secs: None,
            wake_on_shared: None,
            log_max_mb: None,
            reset: vec![],
        });
        pin(Request::SetLaravelRustServer {
            site: "app".into(),
            enabled: true,
        });
        pin(Request::LaravelRustStatus { site: "app".into() });
        pin(Request::SetLaravelGoServer {
            site: "app".into(),
            enabled: true,
        });
        pin(Request::LaravelGoStatus { site: "app".into() });
        pin(Request::SetLanguage {
            language: yerd_core::Language::Fr,
        });
        pin(Request::OpenAdminer {
            service: "mysql".into(),
            database: Some("app".into()),
        });
        pin(Request::SetWebToolDomain {
            tool: "adminer".into(),
            domain: "db.test".into(),
        });
        pin(Request::SetSiteLan {
            site: "app".into(),
            open: true,
        });
        pin(Request::ListLanSites);
        pin(Request::SetTld {
            tld: "yerd".into(),
            stage: TldChangeStage::Check,
        });
        pin(Request::MigrationPreview {
            path: PathBuf::from("/p/acme"),
            tool: Some(crate::MigrationTool::Herd),
        });
        pin(Request::MigrationCandidates { root: None });
        pin(Request::MigrationPlan {
            tool: crate::MigrationTool::Lerd,
        });
        pin(Request::ApplyMigration {
            tool: crate::MigrationTool::Flock,
            trust_processes: std::collections::BTreeMap::new(),
        });
        pin(Request::GetExternalApps);
        pin(Request::SetExternalApp {
            kind: yerd_core::AppKind::Editor,
            site: Some("blog".into()),
            choice: Some(yerd_core::AppChoice::System),
        });
    }

    fn laravel_options_fixture() -> crate::LaravelOptions {
        crate::LaravelOptions {
            starter_kit: crate::StarterKit::React,
            auth: crate::AuthProvider::Laravel,
            livewire_class_components: false,
            teams: false,
            testing: crate::Testing::Pest,
            database: crate::Database::Sqlite,
            js: crate::JsRuntime::Npm,
            git: true,
            boost: false,
            node: None,
        }
    }
}
