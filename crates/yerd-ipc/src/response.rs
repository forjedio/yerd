//! Daemon → client response envelope and error-code enum.
//!
//! Internally tagged on `type`, `snake_case`. Wire-stability assertions
//! live in `tests/wire_stability.rs`.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use yerd_core::tunnel_provider::TunnelProvider;
use yerd_core::{PhpVersion, Site, SiteFramework, XdebugSettings};

use crate::dump::{DumpCounts, DumpEvent, DumpExtStatus};
use crate::status::{
    AddableServiceType, BucketSummary, CloudflaredStatus, DatabaseSummary, DbSnapshotSummary,
    Diagnosis, FixReport, MailDetail, MailSummary, NamedTunnelMeta, ServiceAvailability,
    ServiceStatus, SiteHostname, StatusReport, ToolStatus, TunnelInfo, TunnelProviderStatus,
    WordPressVersionInfo,
};

// Same rule: no per-field serde renames.
/// A response sent from the daemon to a client.
///
/// Not `Eq`: [`Response::Dumps`] carries [`DumpEvent`]s whose opaque
/// `serde_json::Value` payloads are only `PartialEq`. `PartialEq` is all the
/// wire-stability round-trips need.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Response {
    /// Reply to [`crate::Request::Ping`].
    Pong,
    /// Reply to [`crate::Request::ListSites`].
    Sites {
        /// The sites currently known to the daemon, in lexicographic
        /// name order.
        sites: Vec<SiteEntry>,
    },
    /// Generic success for mutating requests
    /// ([`crate::Request::Park`], [`crate::Request::Link`],
    /// [`crate::Request::Unlink`], [`crate::Request::SetPhp`],
    /// [`crate::Request::SetSecure`]).
    Ok,
    /// Reply to [`crate::Request::ListProxies`] - whole-host proxies and
    /// per-site path-prefix rules.
    Proxies {
        /// Whole-host proxies, in config order.
        proxies: Vec<ProxyEntry>,
        /// Per-site path-prefix rules.
        rules: Vec<ProxyRuleEntry>,
    },
    /// A request failed. `code` is machine-readable; `message` is for
    /// human display.
    Error {
        /// Machine-readable error category.
        code: ErrorCode,
        /// Human-readable error message.
        message: String,
    },
    /// Reply to [`crate::Request::ListParked`] - the registered parked roots,
    /// in lexicographic order (the daemon stores them in a `BTreeSet`).
    Parked {
        /// Canonical parked root paths.
        paths: Vec<String>,
    },
    /// Reply to [`crate::Request::DaemonInfo`] - read-only runtime facts.
    Info {
        /// Address the embedded DNS responder is bound on (`127.0.0.1:<port>`).
        dns_addr: SocketAddr,
        /// The TLD served (e.g. `"test"`).
        tld: String,
        /// Absolute path to the local CA certificate PEM.
        ca_path: PathBuf,
        /// SHA-256 fingerprint of the CA cert, 64 lowercase hex chars.
        ca_fingerprint: String,
        /// The rootless HTTP port the daemon actually bound (e.g. 8080). The
        /// macOS `yerd elevate ports` flow redirects 80 → this. `#[serde(default)]`
        /// keeps older daemons (which omit it) decodable; defaults to 0.
        #[serde(default)]
        http_port: u16,
        /// The rootless HTTPS port the daemon actually bound (e.g. 8443).
        #[serde(default)]
        https_port: u16,
        /// The configured rootless HTTP fallback port (e.g. 8080) - what Settings
        /// edits. Distinct from `http_port`, which is the *bound* port and equals
        /// the desired port when privileged binding succeeds. `#[serde(default)]`
        /// keeps older daemons decodable; defaults to 0.
        #[serde(default)]
        fallback_http: u16,
        /// The configured rootless HTTPS fallback port (e.g. 8443).
        #[serde(default)]
        fallback_https: u16,
        /// The configured DNS responder port (`dns_port`, e.g. 1053) - what
        /// Settings edits. Distinct from `dns_addr`, which is the *bound* address
        /// (and stays the wanted addr when the DNS port couldn't bind).
        /// `#[serde(default)]` keeps older daemons (which omit it) decodable;
        /// defaults to 0.
        #[serde(default)]
        dns_port: u16,
        /// The host's LAN IPv4, present only when LAN mode is on and discovery
        /// succeeded. The macOS `yerd elevate lan` flow reads it (the sudo-side
        /// helper cannot discover it itself). `skip_serializing_if` keeps the
        /// absent-when-`None` bytes unchanged for older daemons/clients.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lan_ip: Option<std::net::Ipv4Addr>,
    },
    /// Reply to [`crate::Request::MintRemoteSetupCode`]: a freshly minted
    /// one-time bootstrap code and everything the CLI prints for the device.
    RemoteSetup {
        /// The one-time code (URL-safe), embedded in `url`.
        code: String,
        /// The plain-HTTP installer URL the remote device fetches
        /// (`http://<lan_ip>:<port>/remote-setup?code=<code>`). The installer is
        /// self-contained (it embeds the CA), and its integrity comes from
        /// `script_sha256`, not the transport.
        url: String,
        /// SHA-256 (64 lowercase hex) of the installer script served at `url`,
        /// which the user copy-pastes to the device so the pasted command can
        /// verify the script out-of-band before running it. This is the trust
        /// anchor.
        script_sha256: String,
        /// Seconds until the code expires.
        expires_in_secs: u64,
    },
    /// Reply to [`crate::Request::ListPhp`] / `CheckPhpUpdates` / `UpdatePhp`.
    PhpVersions {
        /// Installed versions, ascending.
        installed: Vec<PhpVersion>,
        /// The current global default.
        default: PhpVersion,
        /// Installed minors with a newer patch available (from the daemon's
        /// update cache). Empty when none / cache cold. Boxed (transparent on
        /// the wire) to keep `Response` small.
        #[serde(default, skip_serializing_if = "boxed_updates_is_empty")]
        updates: Box<Vec<PhpUpdate>>,
        /// Global PHP ini settings applied to every version's FPM pool
        /// (`"memory_limit" -> "512M"`). Empty when none are set.
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        settings: BTreeMap<String, String>,
        /// Sparse per-version overrides of `settings`, keyed by version. A
        /// version's effective value is its override when present, else the
        /// global value. Empty when no overrides are set; `#[serde(default)]`
        /// keeps older daemons (which omit it) decodable. Boxed so the nested
        /// maps don't bloat every `Response` value (same reason as
        /// [`Self::Status`]); `Box<T>` serializes transparently.
        #[serde(default, skip_serializing_if = "boxed_version_map_is_empty")]
        version_settings: Box<BTreeMap<PhpVersion, BTreeMap<String, String>>>,
        /// Free-form per-version ini directives (`"xdebug.mode" -> "debug"`),
        /// keyed by version. Empty when none are set; `#[serde(default)]`
        /// keeps older daemons (which omit it) decodable. Boxed like
        /// `version_settings`.
        #[serde(default, skip_serializing_if = "boxed_version_map_is_empty")]
        directives: Box<BTreeMap<PhpVersion, BTreeMap<String, String>>>,
        /// Configured per-version FPM pool overrides (`"max_children" ->
        /// "32"`), keyed by version. Only versions with an override appear; a
        /// version that is absent runs the built-in default
        /// ([`yerd_core::php_pool::DEFAULT_MAX_CHILDREN`]). Empty when none
        /// are set; `#[serde(default)]` keeps older daemons (which omit it)
        /// decodable. Boxed like `version_settings`.
        #[serde(default, skip_serializing_if = "boxed_version_map_is_empty")]
        pool: Box<BTreeMap<PhpVersion, BTreeMap<String, String>>>,
        /// Installed versions whose PHP build includes the FFI extension, so
        /// clients only offer the FFI toggle where it can work. Empty when none
        /// do; `#[serde(default)]` keeps older daemons (which omit it) decodable.
        /// Boxed like `version_settings` to keep `Response` small.
        #[serde(default, skip_serializing_if = "boxed_versions_is_empty")]
        ffi_versions: Box<Vec<PhpVersion>>,
        /// Whether the libvips shared library (needed by php-vips) was found on
        /// the host. `None` when the daemon does not check on this OS, or is
        /// older and omits it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        libvips_found: Option<bool>,
        /// Configured per-version Xdebug settings. Only versions whose
        /// settings differ from the default appear; an absent version has
        /// Xdebug off. `#[serde(default)]` keeps older daemons (which omit it)
        /// decodable. Boxed like `version_settings`.
        #[serde(default, skip_serializing_if = "boxed_xdebug_map_is_empty")]
        xdebug: Box<BTreeMap<PhpVersion, XdebugSettings>>,
        /// Installed versions a bundled Xdebug is published for on this host,
        /// so clients only offer the toggle where it can work. Boxed like
        /// `ffi_versions`.
        #[serde(default, skip_serializing_if = "boxed_versions_is_empty")]
        xdebug_versions: Box<Vec<PhpVersion>>,
    },
    /// Reply to [`crate::Request::AvailablePhp`].
    AvailablePhp {
        /// Installable **stable** major.minor versions from `php.json`, ascending.
        available: Vec<PhpVersion>,
        /// Currently installed versions, ascending, so clients can hide (GUI
        /// dropdown) or tag (CLI) them.
        installed: Vec<PhpVersion>,
        /// Installable **legacy** minors (< 8.2) from the separately-signed
        /// `php-legacy.json`, ascending. Empty (and omitted on the wire) when the
        /// legacy manifest is unreachable or a client is talking to an older
        /// daemon, so the wire stays byte-identical for the stable-only case.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        legacy: Vec<PhpVersion>,
    },
    /// Reply to [`crate::Request::ListPhpExtensions`] - registered custom
    /// extensions keyed by PHP version (ascending), each tagged with whether its
    /// `.so` currently exists on disk.
    PhpExtensions {
        /// Version → its registered extensions.
        by_version: BTreeMap<PhpVersion, Vec<PhpExtInfo>>,
    },
    /// Reply to [`crate::Request::Status`] - a runtime health snapshot.
    ///
    /// Boxed so the (large) report does not bloat every `Response` value;
    /// `Box<T>` serializes transparently, so the wire bytes are unchanged.
    Status {
        /// The assembled health report.
        report: Box<StatusReport>,
    },
    /// Reply to [`crate::Request::Diagnose`] - the doctor findings.
    Diagnoses {
        /// One entry per check that produced a finding.
        items: Vec<Diagnosis>,
    },
    /// Reply to [`crate::Request::DoctorFix`] - what was fixed + what remains.
    DoctorFix {
        /// The fix outcome.
        report: FixReport,
    },
    /// Reply to [`crate::Request::ListServices`].
    Services {
        /// One entry per manageable service.
        services: Vec<ServiceStatus>,
    },
    /// Reply to [`crate::Request::AvailableServices`].
    AvailableServices {
        /// Installable vs installed versions, per service.
        services: Vec<ServiceAvailability>,
    },
    /// Reply to [`crate::Request::AddableServiceTypes`].
    AddableServices {
        /// One entry per installable service type.
        types: Vec<AddableServiceType>,
    },
    /// The (possibly new) instance wire id, e.g. after
    /// [`crate::Request::SetServiceSite`] re-keys a per-site instance.
    ServiceInstanceId {
        /// The instance wire id to target in subsequent requests.
        id: String,
    },
    /// Reply to [`crate::Request::AvailableWordpressVersions`].
    WordpressVersions {
        /// One entry per currently-offered `WordPress` core branch.
        versions: Vec<WordPressVersionInfo>,
    },
    /// Reply to [`crate::Request::MintWordpressLoginToken`].
    WordpressLoginToken {
        /// Single-use, short-TTL token to append as `?yerd_login_token=` on
        /// the site's `/wp-admin/` URL.
        token: String,
    },
    /// Reply to [`crate::Request::WordpressAdminUsers`].
    WordpressAdminUsers {
        /// The site's administrator accounts, for the auto-login user picker.
        users: Vec<WordPressAdminUser>,
    },
    /// Reply to [`crate::Request::ServiceOverrides`] - the instance's stored
    /// configuration overrides, empty when it has none.
    ServiceOverrides {
        /// Override name → value, in name order.
        overrides: BTreeMap<String, String>,
    },
    /// Reply to [`crate::Request::ServiceLogs`] - trailing log lines, oldest first.
    ServiceLogs {
        /// The log lines.
        lines: Vec<String>,
    },
    /// Reply to [`crate::Request::PhpLogs`] - trailing log lines, oldest first;
    /// empty when the pool hasn't written anything yet this run.
    PhpLogs {
        /// The log lines.
        lines: Vec<String>,
    },
    /// Reply to [`crate::Request::ListDatabases`] - the user databases in a SQL
    /// service (system schemas filtered out).
    Databases {
        /// One entry per database, sorted by name.
        databases: Vec<DatabaseSummary>,
    },
    /// Reply to [`crate::Request::ListDbSnapshots`]. Additive.
    DbSnapshots {
        /// One entry per snapshot, newest first.
        snapshots: Vec<DbSnapshotSummary>,
        /// The global keep-count for unnamed snapshots.
        keep: u32,
    },
    /// Reply to [`crate::Request::ListBuckets`]. Additive.
    Buckets {
        /// One entry per bucket, sorted by name.
        buckets: Vec<BucketSummary>,
    },
    /// Reply to [`crate::Request::BucketStats`]. Additive.
    BucketStats {
        /// Number of objects in the bucket.
        objects: u64,
        /// Total size of those objects in bytes.
        bytes: u64,
    },
    /// Reply to [`crate::Request::DropBucket`]. Additive.
    BucketDropped {
        /// How many objects were deleted before the bucket itself.
        objects_removed: u64,
    },
    /// Reply to [`crate::Request::S3Credentials`]. Additive.
    S3Credentials {
        /// The gateway endpoint, e.g. `http://127.0.0.1:7070`.
        endpoint: String,
        /// The root access key id.
        access_key: String,
        /// The root secret key, present only when `show_secret` was requested.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        secret_key: Option<String>,
    },
    /// Reply to [`crate::Request::ListDumps`] - events newer than the client's
    /// cursor, the ids removed since then, the per-category counts, and the
    /// newest id currently buffered.
    Dumps {
        /// Events with `id > since_id`, oldest first.
        events: Vec<DumpEvent>,
        /// Ids deleted since the client's cursor, so it can drop stale rows it
        /// still holds. Best-effort (bounded log); `min_live_id` is the
        /// guaranteed lower bound for evicted/cleared rows.
        removed_ids: Vec<u64>,
        /// Current per-category counts of buffered events.
        counts: DumpCounts,
        /// The newest buffered event id (0 when the ring is empty); the client
        /// uses it as the next `since_id`.
        latest_id: u64,
        /// Smallest id still buffered. Clients drop any held id `< min_live_id`
        /// unconditionally - so dropping evicted/cleared rows never depends on
        /// the bounded `removed_ids` log.
        min_live_id: u64,
    },
    /// Reply to [`crate::Request::DumpsStatus`] - dump-server configuration and
    /// liveness.
    DumpsStatus {
        /// Whether dump interception is enabled (the antenna).
        enabled: bool,
        /// The loopback port the dump server listens on.
        port: u16,
        /// Whether the dump server is currently bound and accepting.
        running: bool,
        /// Whether log persistence is on (off = clear on each new request).
        persist: bool,
        /// Per-installed-version extension presence (a yerd-side fact).
        extensions: Vec<DumpExtStatus>,
        /// Current per-category counts of buffered events.
        counts: DumpCounts,
        /// Resolved per-feature capture flags (every key present; absent in
        /// config means on). `BTreeMap` for stable order.
        features: BTreeMap<String, bool>,
    },
    /// Reply to [`crate::Request::InsightsStatus`].
    InsightsStatus {
        /// Lowercased names of the sites with recording on.
        sites: Vec<String>,
        /// The issue-detection thresholds.
        thresholds: crate::InsightsThresholds,
        /// The global extension-capture switch (`[dumps] enabled`).
        capture_enabled: bool,
        /// Open (undismissed) issues across the recording sites in the last 24h.
        open_issues: u32,
    },
    /// Reply to [`crate::Request::InsightsOverview`]. Boxed to keep
    /// `Response` small; `Box<T>` serialises transparently.
    InsightsOverview {
        /// The overview.
        overview: Box<crate::InsightsOverview>,
    },
    /// Reply to [`crate::Request::ListInsightsRequests`].
    InsightsRequests {
        /// The matching requests, in the requested order.
        requests: Vec<crate::InsightsRequestSummary>,
    },
    /// Reply to [`crate::Request::GetInsightsRequest`]. Boxed like
    /// [`Self::InsightsOverview`].
    InsightsRequest {
        /// The request's drill-in.
        request: Box<crate::InsightsRequestDetail>,
    },
    /// Reply to [`crate::Request::ListMails`] - captured email metadata, newest first.
    Mails {
        /// One entry per captured email.
        mails: Vec<MailSummary>,
    },
    /// Reply to [`crate::Request::GetMail`] - one captured email's full content.
    ///
    /// Boxed so the (large) `MailDetail` does not bloat every `Response` value -
    /// the same treatment as [`Self::Status`]. `Box<T>` serializes transparently,
    /// so the wire bytes are unchanged.
    Mail {
        /// The decoded email.
        mail: Box<MailDetail>,
    },
    /// Reply to [`crate::Request::ListTools`] / `CheckToolUpdates` - the installable dev tools.
    Tools {
        /// One entry per tool, with install status.
        tools: Vec<ToolStatus>,
    },
    /// Reply to [`crate::Request::ListNode`] and [`crate::Request::UninstallNode`].
    NodeVersions {
        /// Installed releases, newest first.
        installed: Vec<crate::NodeRelease>,
    },
    /// Reply to [`crate::Request::AvailableNode`].
    AvailableNode {
        /// Published majors, newest first.
        majors: Vec<yerd_core::node::MajorLine>,
    },
    /// Reply to [`crate::Request::NodeSite`]. A lookup failure is carried in
    /// `error` rather than as [`Self::Error`], so clients can render it inline.
    NodeSite {
        /// The site's saved preference.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        preference: Option<String>,
        /// The project file at or above the site root, if any.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        project_file: Option<Box<crate::NodeProjectFile>>,
        /// The exact release that would run.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        effective: Option<String>,
        /// Which source chose `effective`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<yerd_core::node::NodeSource>,
        /// Why the lookup or resolution failed.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<String>,
        /// The selector that was chosen (project file, preference, or default)
        /// but matches no installed release, so a client can offer to install
        /// it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        missing: Option<String>,
    },
    /// Reply to [`crate::Request::NodeSites`]: one entry per routed site, in
    /// router order. Per-site failures are carried in each entry's `error`.
    NodeSites {
        /// Every site's Node resolution.
        sites: Vec<crate::NodeSiteEntry>,
    },
    /// Reply to [`crate::Request::ReleaseNotes`]. `current` is absent when the
    /// running release has no published notes file.
    ReleaseNotes {
        /// The running release's notes.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        current: Option<Box<crate::ReleaseNotesEntry>>,
        /// Earlier stable releases, newest first.
        earlier: Vec<crate::ReleaseNotesEntry>,
    },
    /// Reply to [`crate::Request::Contributors`], in GitHub's order (most
    /// contributions first), bots excluded.
    Contributors {
        /// The human contributors.
        contributors: Vec<crate::Contributor>,
        /// How many contributors are listed.
        total: u32,
    },
    /// Reply to [`crate::Request::GetNetworkSettings`] and
    /// [`crate::Request::SetNetworkSettings`].
    NetworkSettings {
        /// The saved settings (redacted) and the resolved proxy.
        settings: Box<crate::NetworkSettings>,
    },
    /// Reply to [`crate::Request::TestNetwork`].
    NetworkTest {
        /// The test outcome (redacted, scrubbed).
        result: Box<crate::NetworkTestResult>,
    },
    /// Reply to [`crate::Request::CreateSite`] - the background job was started.
    JobStarted {
        /// The job id to poll with [`crate::Request::JobStatus`].
        job_id: crate::JobId,
    },
    /// Reply to [`crate::Request::JobStatus`] - a job's current progress.
    JobProgress {
        /// The job's lifecycle state.
        state: crate::JobState,
        /// A short human label for the current phase (e.g. `"Scaffolding"`).
        phase: String,
        /// Log lines newer than the client's cursor, oldest first.
        log: Vec<String>,
        /// The cursor the client should send on its next poll.
        next_cursor: u64,
        /// Set when `state` is [`crate::JobState::Failed`]: the failure message.
        error: Option<String>,
    },
    /// Reply to [`crate::Request::CheckUpdate`] - the running version, both
    /// channel latests, the active channel preference, and whether an update is
    /// available. Versions are strings (e.g. `"2.0.2-rc.3"`) to keep this crate
    /// free of a semver dependency.
    UpdateStatus {
        /// The running Yerd version.
        current: String,
        /// Highest stable version available, or `None` if none / unknown.
        latest_stable: Option<String>,
        /// Highest edge (pre-release-inclusive) version available, or `None`.
        latest_edge: Option<String>,
        /// The channel this check resolved against (the preference, unless
        /// overridden for this check).
        channel: crate::Channel,
        /// Whether a newer version is available on `channel`.
        available: bool,
        /// The version `channel` would update to (strictly newer than current),
        /// or `None` when already up to date.
        target: Option<String>,
        /// True when the running version is a pre-release ahead of the latest
        /// stable - switching to stable would be a downgrade.
        ahead_of_stable: bool,
        /// Whether these figures are from a live fetch or a cached fallback.
        source: crate::UpdateSource,
        /// Unix epoch (seconds) when this result was obtained, for a "last
        /// checked …" display. `None` when never checked (or an older daemon that
        /// predates the field). `#[serde(default, skip_serializing_if)]` keeps the
        /// wire additive.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        checked_at_epoch: Option<u64>,
    },
    /// Reply to [`crate::Request::StageUpdate`] - the verified update artifact
    /// has been downloaded to `path`. The applier installs it.
    Staged {
        /// Absolute path to the verified, downloaded artifact on disk.
        path: String,
        /// The version that was staged (e.g. `"2.0.5"`).
        version: String,
        /// What kind of artifact it is (drives the applier's install method).
        kind: crate::StagedArtifact,
        /// The directory the daemon's own binaries run from, so a headless
        /// applier can refuse to swap a different install's files. Absent
        /// from older daemons; `skip_serializing_if` keeps their bytes
        /// unchanged.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        install_dir: Option<String>,
    },
    /// Reply to [`crate::Request::StartQuickTunnel`] / [`crate::Request::StopTunnel`]
    /// / [`crate::Request::TunnelStatus`] - the live tunnels plus `cloudflared`
    /// install status.
    Tunnels {
        /// One entry per live tunnel.
        tunnels: Vec<TunnelInfo>,
        /// `cloudflared` install / account status.
        cloudflared: CloudflaredStatus,
    },
    /// Reply to [`crate::Request::ListTunnelProviders`] - every tunnel
    /// provider's readiness and settings, plus the default for new shares.
    TunnelProviders {
        /// One entry per provider, in display order.
        providers: Vec<TunnelProviderStatus>,
        /// The provider new shares use by default.
        default_provider: TunnelProvider,
    },
    /// Reply to [`crate::Request::ListNamedTunnels`] - the account's named
    /// tunnels recorded locally, plus the per-site hostname mappings that are
    /// enabled in the consolidated tunnel.
    NamedTunnels {
        /// One entry per named tunnel.
        tunnels: Vec<NamedTunnelMeta>,
        /// The sites enabled in the named tunnel (site → hostname).
        sites: Vec<SiteHostname>,
        /// The authorized Cloudflare zone (domain) the account cert is scoped to,
        /// e.g. `"example.com"`. `None` when not logged in or unresolvable.
        /// `#[serde(default, skip_serializing_if)]` keeps the wire additive.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zone: Option<String>,
    },
    /// Reply to [`crate::Request::ListGroups`] - the user-defined site groups in
    /// display order and the per-site membership map (site name → group name).
    Groups {
        /// Group display names, in display order.
        order: Vec<String>,
        /// Per-site membership: site name → group name. A site absent from the
        /// map is ungrouped ("Unallocated").
        members: BTreeMap<String, String>,
    },
    /// Reply to [`crate::Request::TrustBrowsers`] - the per-user browser NSS
    /// trust outcome.
    BrowserTrust {
        /// Number of NSS databases attempted (0 when nothing was found or
        /// `certutil` is missing).
        attempted: usize,
        /// Of those attempted, how many succeeded.
        succeeded: usize,
        /// `certutil` (`libnss3-tools`) was not installed, so nothing was
        /// changed - the client should tell the user to install it.
        certutil_missing: bool,
    },
    /// Reply to [`crate::Request::ListRoutes`] - every site's path-prefix
    /// routing rules.
    Routes {
        /// Per-site routing rules.
        rules: Vec<RouteRuleEntry>,
    },
    /// Reply to [`crate::Request::ListResponseHeaders`] - every site's and
    /// whole-host proxy's custom response headers.
    ResponseHeaders {
        /// Custom response headers, in each site's or proxy's configured order.
        headers: Vec<ResponseHeaderEntry>,
    },
    /// Reply to [`crate::Request::ProjectConfigDraft`] and
    /// [`crate::Request::ExportProjectConfig`]: a project file's text.
    ProjectConfig {
        /// The `.yerd.toml` path.
        file: PathBuf,
        /// Whether the file exists on disk (always true after an export).
        exists: bool,
        /// The site at the project directory, if it is one.
        site: Option<String>,
        /// The file's declared `name`, if any.
        name: Option<String>,
        /// The file's TOML text: the existing file, or a rendered draft.
        contents: String,
        /// The file's `[[processes]]`, their digest and whether the site
        /// already trusts them, as flat `processes`, `processes_digest` and
        /// `processes_trusted` keys.
        #[serde(flatten, default)]
        project_processes: Box<crate::ProjectProcesses>,
    },
    /// Reply to [`crate::Request::ListSiteProcesses`] - every site with
    /// processes, with their status.
    SiteProcesses {
        /// One entry per site that has process definitions or overrides.
        sites: Vec<crate::SiteProcessesEntry>,
    },
    /// Reply to [`crate::Request::SiteProcessLogs`] - trailing log lines,
    /// oldest first.
    SiteProcessLogs {
        /// The log lines.
        lines: Vec<String>,
    },
    /// Reply to [`crate::Request::GetSiteProcessDefaults`] and
    /// [`crate::Request::SetSiteProcessDefaults`].
    SiteProcessDefaults {
        /// The defaults in effect.
        defaults: crate::SiteProcessDefaults,
        /// The built-in values, so a client can mark which fields are
        /// customised and what a reset restores.
        built_in: crate::SiteProcessDefaults,
    },
    /// Reply to [`crate::Request::LaravelRustStatus`].
    LaravelRustStatus {
        /// The site's Laravel Rust serving state.
        status: LaravelRustStatus,
    },
    /// Reply to [`crate::Request::LaravelGoStatus`].
    LaravelGoStatus {
        /// The site's Laravel Go serving state.
        status: LaravelGoStatus,
    },
    /// Reply to [`crate::Request::OpenAdminer`]. Additive.
    AdminerUrl {
        /// A single-use login URL, valid for 30 seconds, that lands the
        /// browser in Adminer signed in to the requested service.
        url: String,
    },
    /// Reply to [`crate::Request::SetSiteLan`] when opening a site.
    LanSite {
        /// The site's LAN serving state.
        site: crate::LanSite,
    },
    /// Reply to [`crate::Request::ListLanSites`].
    LanSites {
        /// Whether LAN mode is up in this daemon: it was on at startup and the
        /// LAN IP was found. Sites are only served while it is.
        active: bool,
        /// Whether this daemon is running in LAN mode, even when no LAN IP was
        /// found (so `active` is false). Only a restart changes it.
        running: bool,
        /// The sites opened on the LAN, by name.
        sites: Vec<crate::LanSite>,
    },
    /// Reply to [`crate::Request::MigrationPreview`].
    MigrationPreview {
        /// The `.yerd.toml` path.
        file: PathBuf,
        /// Whether a `.yerd.toml` already exists; it always wins, so no
        /// `contents` are offered.
        project_file_exists: bool,
        /// The site at the project directory, if it is one.
        site: Option<String>,
        /// Every tool that has settings for the folder.
        detected: Vec<crate::MigrationTool>,
        /// The tool translated; `None` when nothing or several were detected
        /// and none was named, or when `.yerd.toml` exists.
        tool: Option<crate::MigrationTool>,
        /// The `.yerd.toml` text, the notes and the processes, flattened
        /// into this reply (boxed to keep `Response` small).
        #[serde(flatten, default)]
        translation: Box<crate::MigrationTranslation>,
    },
    /// Reply to [`crate::Request::MigrationCandidates`].
    MigrationCandidates {
        /// Sites with importable settings.
        candidates: Vec<crate::MigrationCandidate>,
        /// Tools whose registry was found here, so a bulk import is offered.
        bulk_available: Vec<crate::MigrationTool>,
    },
    /// Reply to [`crate::Request::MigrationPlan`].
    MigrationPlan {
        /// The dry run.
        plan: Box<crate::MigrationPlan>,
    },
    /// Reply to [`crate::Request::GetExternalApps`] and
    /// [`crate::Request::SetExternalApp`]: the preferences in effect.
    ExternalApps {
        /// The stored editor and terminal preferences. Boxed to keep
        /// `Response` small; the wire shape is unchanged.
        prefs: Box<yerd_core::ExternalAppPrefs>,
    },
    /// Reply to [`crate::Request::ListWorktrees`].
    Worktrees {
        /// The registered worktrees, in path order.
        worktrees: Vec<crate::WorktreeInfo>,
        /// Databases left behind by removed worktrees.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        kept_databases: Vec<crate::KeptWorktreeDatabase>,
        /// Where new worktrees go.
        location: crate::WorktreeLocation,
    },
    /// Reply to [`crate::Request::WorktreeAdd`] and
    /// [`crate::Request::WorktreeWait`].
    WorktreeProvision {
        /// How far setup got.
        #[serde(flatten)]
        provision: Box<crate::WorktreeProvision>,
    },
    /// Reply to [`crate::Request::WorktreeRemove`].
    WorktreeRemoved {
        /// What happened to its database.
        database: crate::WorktreeDatabaseOutcome,
        /// What went wrong after the worktree was removed.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        warnings: Vec<String>,
    },
}

/// A Laravel Rust site's serving state (see [`Response::LaravelRustStatus`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaravelRustStatus {
    /// Site name.
    pub site: String,
    /// The loopback port Yerd forwards the site's domains to.
    pub port: u16,
    /// Whether Yerd runs the app's dev server (the site has a `laravel-rust`
    /// process).
    pub managed: bool,
    /// The command to run in the site folder when Yerd does not run it.
    pub manual_command: String,
    /// The line to add to `src/app.rs` when it has no `trust_proxies` call;
    /// `None` when it has one or the file could not be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trust_proxies_hint: Option<String>,
}

/// A Laravel Go site's serving state (see [`Response::LaravelGoStatus`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaravelGoStatus {
    /// Site name.
    pub site: String,
    /// The loopback port Yerd forwards the site's domains to.
    pub port: u16,
    /// Whether Yerd runs the app's dev server (the site has a `laravel-go`
    /// process).
    pub managed: bool,
    /// The command to run in the site folder when Yerd does not run it.
    pub manual_command: String,
    /// The line to add to `bootstrap/app.go` when it sets no `m.Proxies`;
    /// `None` when it does or the file could not be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trust_proxies_hint: Option<String>,
    /// Why the Go the managed server would run is missing, too old or could
    /// not be checked, with the fix to run; `None` when Go is fine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub go_problem: Option<String>,
}

/// One registered custom PHP extension (see [`Response::PhpExtensions`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhpExtInfo {
    /// The removal/display name.
    pub name: String,
    /// Absolute path to the `.so`.
    pub path: String,
    /// Whether it loads as a `zend_extension`.
    pub zend: bool,
    /// Whether the `.so` currently exists on disk (a `false` here flags a
    /// broken registration, e.g. after a Homebrew ABI-dir bump).
    pub present: bool,
}

/// One entry in [`Response::Sites`]: the site plus WordPress-detection
/// metadata.
///
/// This is a wire-only wrapper, not a new field on [`Site`] itself - `Site`'s
/// hand-written `Serialize`/`Deserialize` is shared between the wire and
/// `yerd.toml` persistence (`Config.linked: Vec<Site>`), and `WordPress`
/// detection is a runtime fact (it can change the moment the user runs
/// `wp core update`), not something that belongs baked into persisted config.
/// `#[serde(flatten)]` keeps the JSON shape identical to "just add fields to
/// `Site`" from the wire's perspective without touching `Site`'s own shape.
///
/// `is_wordpress` is served from an in-memory daemon cache refreshed on every
/// router rebuild (a mutation or a filesystem-watcher tick) rather than
/// detected fresh on every request - `ListSites` is polled every few seconds,
/// and re-statting every site's marker files on each poll doesn't scale with
/// site count.
///
/// `php_pinned` is carried beside `site` because `Site`'s serde shape has no
/// pin; decoding copies it back into `site`, so `site.php_pinned()` matches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SiteEntryWire")]
#[allow(clippy::struct_excessive_bools)]
pub struct SiteEntry {
    /// The site itself - unchanged shape, still exactly what `Site`'s own
    /// serde impl produces.
    #[serde(flatten)]
    pub site: Site,
    /// Whether the site's PHP version is pinned. Omitted when it follows the
    /// global default.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub php_pinned: bool,
    /// Whether a `WordPress` marker (`wp-config.php`/`wp-load.php`) was found
    /// at the site's served root.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_wordpress: bool,
    /// The site's primary (canonical) domain FQDN, populated **only** when it
    /// differs from the default apex (`{name}.{tld}`). Omitted for an
    /// effectively-default site so the wire shape stays byte-identical to older
    /// clients, which synthesize `{name}.{tld}` from the TLD they already hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_domain: Option<String>,
    /// The site's full effective routable domain set as FQDNs, in router order
    /// (apex-first-then-added, so a non-apex primary is not necessarily first;
    /// identify the primary via `primary_domain`, not position). Populated
    /// **only** for an effectively-customized site (empty and omitted otherwise).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub domains: Vec<String>,
    /// If another site claims this site's apex label, that other site's name.
    /// Omitted (`None`) when the apex is not shadowed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apex_shadowed_by: Option<String>,
    /// The effective front-controller mode for this site (the daemon resolves
    /// the stored `Site::front_controller` override against the detected
    /// default, which needs the runtime `is_wordpress` fact). Always emitted so
    /// a client can render the toggle without re-deriving the default; defaults
    /// to `false` (direct execution) if an older daemon omits it.
    #[serde(default)]
    pub uses_front_controller: bool,
    /// Whether an `artisan` marker was found at the site's project root
    /// (`document_root`), i.e. it is a Laravel app - eligible to link a Reverb
    /// instance. Served from an in-memory daemon cache refreshed on router
    /// rebuild, exactly like `is_wordpress`. Additive: omitted (false) by older
    /// daemons and when the site is not Laravel.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_laravel: bool,
    /// Whether the user starred this site in the GUI. Omitted when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub favourite: bool,
    /// The framework detected at the site's project root, served from the same
    /// rebuild-refreshed daemon cache as `is_wordpress`. Omitted when none was
    /// recognised.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub framework: Option<SiteFramework>,
    /// When the site was added to Yerd, as Unix seconds: when it was linked or
    /// created, or when the daemon first discovered it in a parked folder.
    /// Omitted when unknown, including sites that predate the record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_at: Option<u64>,
    /// The site's LAN port when it is opened on the LAN (`yerd lan open`).
    /// Omitted when it isn't.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lan_port: Option<u16>,
    /// The git worktree this site serves. Omitted for an ordinary site.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktree: Option<crate::SiteWorktree>,
}

#[derive(Deserialize)]
#[allow(clippy::struct_excessive_bools)]
struct SiteEntryWire {
    #[serde(flatten)]
    site: Site,
    #[serde(default)]
    php_pinned: bool,
    #[serde(default)]
    is_wordpress: bool,
    #[serde(default)]
    primary_domain: Option<String>,
    #[serde(default)]
    domains: Vec<String>,
    #[serde(default)]
    apex_shadowed_by: Option<String>,
    #[serde(default)]
    uses_front_controller: bool,
    #[serde(default)]
    is_laravel: bool,
    #[serde(default)]
    favourite: bool,
    #[serde(default)]
    framework: Option<SiteFramework>,
    #[serde(default)]
    added_at: Option<u64>,
    #[serde(default)]
    lan_port: Option<u16>,
    #[serde(default)]
    worktree: Option<crate::SiteWorktree>,
}

impl From<SiteEntryWire> for SiteEntry {
    fn from(w: SiteEntryWire) -> Self {
        let mut site = w.site;
        site.set_php_pinned(w.php_pinned);
        Self {
            site,
            php_pinned: w.php_pinned,
            is_wordpress: w.is_wordpress,
            primary_domain: w.primary_domain,
            domains: w.domains,
            apex_shadowed_by: w.apex_shadowed_by,
            uses_front_controller: w.uses_front_controller,
            is_laravel: w.is_laravel,
            favourite: w.favourite,
            framework: w.framework,
            added_at: w.added_at,
            lan_port: w.lan_port,
            worktree: w.worktree,
        }
    }
}

/// One whole-host reverse proxy (reply element of [`Response::Proxies`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProxyEntry {
    /// The proxy name (its `{name}.{tld}` host).
    pub name: String,
    /// The upstream URL (`http[s]://host:port`).
    pub target: String,
    /// Whether the proxy is served over HTTPS.
    pub secure: bool,
    /// The proxy's primary (canonical) domain FQDN, populated **only** when it
    /// differs from the default apex (`{name}.{tld}`). Omitted for an
    /// effectively-default proxy so the wire shape stays byte-identical to
    /// older clients, which synthesize `{name}.{tld}` from the TLD they already
    /// hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_domain: Option<String>,
    /// The proxy's full effective routable domain set as FQDNs, in router order
    /// (apex-first-then-added, so a non-apex primary is not necessarily first;
    /// identify the primary via `primary_domain`, not position). Populated
    /// **only** for an effectively-customized proxy (empty and omitted
    /// otherwise).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub domains: Vec<String>,
}

/// One per-site path-prefix reverse-proxy rule (reply element of
/// [`Response::Proxies`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProxyRuleEntry {
    /// The site the rule attaches to (a linked site name or a parked
    /// document-root display label).
    pub site: String,
    /// The path prefix (e.g. `/app`).
    pub prefix: String,
    /// The upstream URL (`http[s]://host:port`).
    pub target: String,
    /// The display name of the per-site service that owns this rule (e.g.
    /// `Reverb` for its `/app` rule). The service re-points the rule at its own
    /// port, so the daemon refuses a direct edit. Omitted for an ordinary
    /// rule so its wire shape stays byte-identical to older daemons.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub managed_by: Option<String>,
}

/// One per-site path-prefix routing rule (reply element of
/// [`Response::Routes`]).
///
/// Deliberately separate from [`ProxyRuleEntry`] despite the identical field
/// shape: `yerd-ipc` is a byte-pinned contract, and coupling two features'
/// wire evolution to one struct would make either one hard to change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteRuleEntry {
    /// The site the rule attaches to (a linked site name or a parked
    /// document-root display label).
    pub site: String,
    /// The path prefix (e.g. `/api`).
    pub prefix: String,
    /// The target path, relative to the site's served root (e.g.
    /// `api/index.php`).
    pub target: String,
}

/// One site's or whole-host proxy's custom response header (reply element of
/// [`Response::ResponseHeaders`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResponseHeaderEntry {
    /// The site or proxy the header attaches to (a linked site name, a parked
    /// document-root display label, or a whole-host proxy name).
    pub site: String,
    /// The header name, in the casing it was set with.
    pub name: String,
    /// The header value.
    pub value: String,
}

/// One `WordPress` administrator account, for the auto-login user picker -
/// see [`Response::WordpressAdminUsers`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordPressAdminUser {
    /// The `WordPress` login/username (what `wp_set_auth_cookie` and the
    /// auto-login prepend script's `get_user_by('login', ...)` key on).
    pub login: String,
    /// The account's display name, shown in the picker.
    pub display_name: String,
}

/// `skip_serializing_if` predicate for [`Response::PhpVersions`]'s boxed
/// per-version maps (the `&Box<_>` field reference deref-coerces here).
fn boxed_version_map_is_empty(m: &BTreeMap<PhpVersion, BTreeMap<String, String>>) -> bool {
    m.is_empty()
}

/// `skip_serializing_if` predicate for [`Response::PhpVersions`]'s boxed
/// `ffi_versions` list.
fn boxed_versions_is_empty(v: &[PhpVersion]) -> bool {
    v.is_empty()
}

/// `skip_serializing_if` predicate for [`Response::PhpVersions`]'s boxed
/// `updates` list.
fn boxed_updates_is_empty(v: &[PhpUpdate]) -> bool {
    v.is_empty()
}

/// `skip_serializing_if` predicate for [`Response::PhpVersions`]'s boxed
/// `xdebug` map.
fn boxed_xdebug_map_is_empty(m: &BTreeMap<PhpVersion, XdebugSettings>) -> bool {
    m.is_empty()
}

/// An available newer patch for an installed PHP minor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhpUpdate {
    /// The installed minor (e.g. `8.5`).
    pub version: PhpVersion,
    /// The installed patch (e.g. `"8.5.6"`).
    pub installed: String,
    /// The newest published patch (e.g. `"8.5.7"`).
    pub latest: String,
}

/// Machine-readable error category for [`Response::Error`].
///
/// Fail-closed on unknown variants from a newer daemon (no
/// `#[serde(other)]` catch-all) - an unknown code surfaces as
/// [`crate::IpcError::Decode`], which is the broader "version mismatch
/// signal" until a `Hello`/`Welcome` handshake lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ErrorCode {
    /// The requested site or resource does not exist.
    NotFound,
    /// A site with that name is already registered.
    AlreadyExists,
    /// The supplied path was rejected (does not exist, not a
    /// directory, outside an allowed root, etc.).
    InvalidPath,
    /// A service's configured port is already in use by another listener.
    PortInUse,
    /// A well-formed extension path was rejected because the `.so` failed its
    /// load-probe (wrong PHP version / ABI, a missing dependency, or a Zend
    /// extension registered without the Zend flag). Distinct from [`Self::InvalidPath`],
    /// which means the path itself was malformed.
    ExtensionLoadFailed,
    /// A requested port is already configured for another service instance
    /// (reserved, even if that instance is stopped). Distinct from
    /// [`Self::PortInUse`], which is a live bind conflict. Returned only on new
    /// requests (`AddService`), never on pre-existing ones, so older clients
    /// cannot receive it.
    PortReserved,
    /// The named site does not exist.
    SiteNotFound,
    /// The named site is not a Laravel app (no `artisan` marker), so it cannot
    /// host a per-site service like Reverb.
    SiteNotLaravel,
    /// The requested service type id is not known to the daemon.
    UnknownServiceType,
    /// A single-instance service type already has its one instance, or a per-site
    /// instance already exists for the chosen site.
    InstanceAlreadyExists,
    /// A LAN-only operation (e.g. `remote-setup`) was requested while LAN mode is
    /// off or its bootstrap listener isn't up. Returned only on LAN requests, so
    /// older clients never receive it.
    LanNotReady,
    /// A legacy (< 8.2) PHP version was used where it is not allowed: as the
    /// global default, or installed without the explicit `confirm_legacy`
    /// opt-in. Reachable from the pre-existing `InstallPhp` / `SetDefaultPhp`
    /// requests, so a pre-legacy client that names a legacy version can still
    /// provoke it and, lacking the variant, will surface it as an
    /// `IpcError::Decode` rather than a typed error.
    LegacyRestricted,
    /// The bundled Xdebug can't be used for the requested version: none is
    /// published for that PHP version and host platform, or it could not be
    /// downloaded. Returned only for `SetXdebug`, so older clients never
    /// receive it.
    XdebugUnavailable,
    /// A setting value was rejected by validation (for example an empty
    /// Xdebug mode list). Distinct from [`Self::InvalidPath`], which is about
    /// filesystem paths. Returned only for `SetXdebug`, `SetDbSnapshotKeep`,
    /// `SetTld` and the site-process mutations (definitions, per-site settings
    /// and global defaults), so older clients never receive it.
    InvalidSetting,
    /// A `.yerd.toml` (or wizard contents) or `.yerd.local.toml` could not be
    /// used: it failed to parse or validate, or is not a regular file; the
    /// message carries the parser's explanation. Returned only for the
    /// project-file requests, so older clients never receive it.
    ProjectFileInvalid,
    /// A site process could not be started (a failed `run` step, a spawn
    /// error, or the daemon shutting down); the message carries the reason.
    /// Returned only for the site-process requests, so older clients never
    /// receive it.
    ProcessStartFailed,
    /// An agent site-process request ([`crate::Request::AgentStartSiteProcesses`]
    /// or [`crate::Request::AgentRestartSiteProcess`]) named a `manual` process,
    /// or a site whose processes are all `manual`. Returned only for those
    /// requests, so older clients never receive it.
    ProcessRefused,
    /// A TLD change needs elevation that has not happened: the resolver for the
    /// current `.test` TLD is not installed yet, or at commit no matching
    /// `Prepare` is armed (it never ran, or an `Abort` cleared it), the new
    /// TLD's resolver is missing or the old one is still present. Returned
    /// only for [`crate::Request::SetTld`], so older clients never receive it.
    TldElevationRequired,
    /// A worktree has uncommitted changes. Returned only for
    /// [`crate::Request::WorktreeRemove`] without `force`, so older clients
    /// never receive it.
    WorktreeDirty,
    /// The requested database mode would replace an existing isolated database;
    /// the message names the modes that don't. Returned only for the worktree
    /// requests, so older clients never receive it.
    DatabaseKept,
    /// Catch-all for daemon-side failures that don't fit a typed code.
    /// Expand this enum rather than overloading `Internal`.
    Internal,
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    // The rename-trap match arms are deliberately all `{}`; merging
    // them would collapse the per-variant check that catches Rust
    // variant renames.
    clippy::match_same_arms
)]
mod variant_name_pinning {
    use super::*;

    #[allow(dead_code)]
    fn pin_response(r: Response) {
        match r {
            Response::Pong => {}
            Response::Sites { .. } => {}
            Response::Ok => {}
            Response::Error { .. } => {}
            Response::Parked { .. } => {}
            Response::Info { .. } => {}
            Response::RemoteSetup { .. } => {}
            Response::PhpVersions { .. } => {}
            Response::AvailablePhp { .. } => {}
            Response::PhpExtensions { .. } => {}
            Response::Status { .. } => {}
            Response::Diagnoses { .. } => {}
            Response::DoctorFix { .. } => {}
            Response::Services { .. } => {}
            Response::AvailableServices { .. } => {}
            Response::AddableServices { .. } => {}
            Response::ServiceInstanceId { .. } => {}
            Response::WordpressVersions { .. } => {}
            Response::WordpressLoginToken { .. } => {}
            Response::WordpressAdminUsers { .. } => {}
            Response::ServiceOverrides { .. } => {}
            Response::ServiceLogs { .. } => {}
            Response::PhpLogs { .. } => {}
            Response::Databases { .. } => {}
            Response::DbSnapshots { .. } => {}
            Response::Buckets { .. } => {}
            Response::BucketStats { .. } => {}
            Response::BucketDropped { .. } => {}
            Response::S3Credentials { .. } => {}
            Response::Dumps { .. } => {}
            Response::DumpsStatus { .. } => {}
            Response::InsightsStatus { .. } => {}
            Response::InsightsOverview { .. } => {}
            Response::InsightsRequests { .. } => {}
            Response::InsightsRequest { .. } => {}
            Response::Mails { .. } => {}
            Response::Mail { .. } => {}
            Response::Tools { .. } => {}
            Response::NodeVersions { .. } => {}
            Response::AvailableNode { .. } => {}
            Response::NodeSite { .. } => {}
            Response::NodeSites { .. } => {}
            Response::ReleaseNotes { .. } => {}
            Response::Contributors { .. } => {}
            Response::NetworkSettings { .. } => {}
            Response::NetworkTest { .. } => {}
            Response::JobStarted { .. } => {}
            Response::JobProgress { .. } => {}
            Response::UpdateStatus { .. } => {}
            Response::Staged { .. } => {}
            Response::Tunnels { .. } => {}
            Response::NamedTunnels { .. } => {}
            Response::TunnelProviders { .. } => {}
            Response::Groups { .. } => {}
            Response::BrowserTrust { .. } => {}
            Response::Proxies { .. } => {}
            Response::Routes { .. } => {}
            Response::ResponseHeaders { .. } => {}
            Response::ProjectConfig { .. } => {}
            Response::SiteProcesses { .. } => {}
            Response::SiteProcessLogs { .. } => {}
            Response::SiteProcessDefaults { .. } => {}
            Response::LaravelRustStatus { .. } => {}
            Response::LaravelGoStatus { .. } => {}
            Response::AdminerUrl { .. } => {}
            Response::LanSite { .. } => {}
            Response::LanSites { .. } => {}
            Response::MigrationPreview { .. } => {}
            Response::MigrationCandidates { .. } => {}
            Response::MigrationPlan { .. } => {}
            Response::ExternalApps { .. } => {}
            Response::Worktrees { .. } => {}
            Response::WorktreeProvision { .. } => {}
            Response::WorktreeRemoved { .. } => {}
        }
    }

    #[allow(dead_code)]
    fn pin_code(c: ErrorCode) {
        match c {
            ErrorCode::NotFound => {}
            ErrorCode::AlreadyExists => {}
            ErrorCode::InvalidPath => {}
            ErrorCode::PortInUse => {}
            ErrorCode::ExtensionLoadFailed => {}
            ErrorCode::PortReserved => {}
            ErrorCode::SiteNotFound => {}
            ErrorCode::SiteNotLaravel => {}
            ErrorCode::UnknownServiceType => {}
            ErrorCode::InstanceAlreadyExists => {}
            ErrorCode::LanNotReady => {}
            ErrorCode::LegacyRestricted => {}
            ErrorCode::XdebugUnavailable => {}
            ErrorCode::InvalidSetting => {}
            ErrorCode::ProjectFileInvalid => {}
            ErrorCode::ProcessStartFailed => {}
            ErrorCode::ProcessRefused => {}
            ErrorCode::TldElevationRequired => {}
            ErrorCode::WorktreeDirty => {}
            ErrorCode::DatabaseKept => {}
            ErrorCode::Internal => {}
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn touch_every_variant() {
        pin_response(Response::Pong);
        pin_response(Response::Worktrees {
            worktrees: vec![],
            kept_databases: vec![],
            location: crate::WorktreeLocation::Inside,
        });
        pin_response(Response::WorktreeRemoved {
            database: crate::WorktreeDatabaseOutcome::None,
            warnings: vec![],
        });
        pin_response(Response::Sites { sites: vec![] });
        pin_response(Response::Ok);
        pin_response(Response::Error {
            code: ErrorCode::Internal,
            message: "x".into(),
        });
        pin_response(Response::Parked {
            paths: vec!["/x".into()],
        });
        pin_response(Response::Info {
            dns_addr: "127.0.0.1:1053".parse().unwrap(),
            tld: "test".into(),
            ca_path: PathBuf::from("/x/ca.cert.pem"),
            ca_fingerprint: "ab".repeat(32),
            http_port: 8080,
            https_port: 8443,
            fallback_http: 8080,
            fallback_https: 8443,
            dns_port: 1053,
            lan_ip: None,
        });
        pin_response(Response::RemoteSetup {
            code: "abc123".into(),
            url: "http://192.168.1.42:7073/remote-setup?code=abc123".into(),
            script_sha256: "ab".repeat(32),
            expires_in_secs: 900,
        });
        pin_response(Response::PhpVersions {
            installed: vec![PhpVersion::new(8, 5)],
            default: PhpVersion::new(8, 5),
            updates: Box::default(),
            settings: BTreeMap::new(),
            version_settings: Box::new(BTreeMap::new()),
            directives: Box::new(BTreeMap::new()),
            ffi_versions: Box::new(vec![]),
            libvips_found: None,
            xdebug: Box::default(),
            xdebug_versions: Box::default(),
            pool: Box::new(BTreeMap::new()),
        });
        pin_response(Response::AvailablePhp {
            available: vec![PhpVersion::new(8, 4), PhpVersion::new(8, 5)],
            installed: vec![PhpVersion::new(8, 5)],
            legacy: vec![],
        });
        pin_response(Response::PhpExtensions {
            by_version: BTreeMap::from([(
                PhpVersion::new(8, 5),
                vec![PhpExtInfo {
                    name: "scrypt".into(),
                    path: "/a/scrypt.so".into(),
                    zend: false,
                    present: true,
                }],
            )]),
        });
        pin_response(Response::Status {
            report: Box::new(crate::status::StatusReport {
                daemon_pid: 1,
                uptime_secs: 0,
                daemon_rss_bytes: None,
                tld: "test".into(),
                http: crate::status::PortStatus {
                    requested: 80,
                    bound: 8080,
                    fell_back: true,
                },
                https: crate::status::PortStatus {
                    requested: 443,
                    bound: 8443,
                    fell_back: true,
                },
                dns_addr: "127.0.0.1:1053".parse().unwrap(),
                ca: crate::status::CaStatus {
                    path: PathBuf::from("/x/ca.cert.pem"),
                    fingerprint: "ab".repeat(32),
                    trusted_system: Some(false),
                    php_trusts_ca: None,
                    browser_trust: None,
                },
                resolver_installed: None,
                resolver_points_to: None,
                port_redirect: None,
                foreign_web_listener: None,
                resolver_backup: None,
                default_php: PhpVersion::new(8, 5),
                php: vec![],
                sites: crate::status::SiteCounts::default(),
                load_avg: Some([100, 50, 25]),
                daemon_version: "9.9.9".into(),
                services: vec![],
                mail: None,
                web_unbound: None,
                dns_unbound: None,
                boot_id: None,
                shared_sites: 0,
                symlink_protection: true,
                shadows: vec![],
                mcp_enabled: false,
                lan_enabled: false,
                lan_ip: None,
                lan_setup_bound: None,
                port_redirect_targets: None,
                lan_redirect_targets: None,
                legacy_pf_redirect: None,
                node_updates: 0,
                tool_updates: 0,
                service_updates: 0,
                tools_checked_at: None,
                language: Some(yerd_core::Language::En),
            }),
        });
        pin_response(Response::Diagnoses {
            items: vec![crate::status::Diagnosis {
                code: crate::status::DiagnosisCode::AllGood,
                severity: crate::status::Severity::Ok,
                title: "x".into(),
                detail: "x".into(),
                remedy: None,
            }],
        });
        pin_response(Response::DoctorFix {
            report: crate::status::FixReport {
                performed: vec![],
                manual: vec![],
            },
        });
        pin_response(Response::Services { services: vec![] });
        pin_response(Response::AvailableServices { services: vec![] });
        pin_response(Response::AddableServices { types: vec![] });
        pin_response(Response::ServiceInstanceId {
            id: "reverb:blog".into(),
        });
        pin_response(Response::WordpressVersions {
            versions: vec![WordPressVersionInfo {
                branch: "6.7".into(),
                latest: "6.7.5".into(),
                min_php: PhpVersion::new(7, 3),
                max_php: PhpVersion::new(8, 4),
            }],
        });
        pin_response(Response::WordpressLoginToken {
            token: "deadbeef".into(),
        });
        pin_response(Response::WordpressAdminUsers {
            users: vec![WordPressAdminUser {
                login: "admin".into(),
                display_name: "Admin".into(),
            }],
        });
        pin_response(Response::ServiceOverrides {
            overrides: BTreeMap::new(),
        });
        pin_response(Response::ServiceLogs { lines: vec![] });
        pin_response(Response::PhpLogs { lines: vec![] });
        pin_response(Response::Databases {
            databases: vec![DatabaseSummary { name: "app".into() }],
        });
        pin_response(Response::DbSnapshots {
            snapshots: vec![DbSnapshotSummary {
                id: "20261209T143005000Z".into(),
                name: None,
                created_at: 1_796_826_605,
                size_bytes: 1024,
            }],
            keep: 10,
        });
        pin_response(Response::Buckets {
            buckets: vec![BucketSummary {
                name: "assets".into(),
            }],
        });
        pin_response(Response::BucketStats {
            objects: 1,
            bytes: 2,
        });
        pin_response(Response::BucketDropped { objects_removed: 3 });
        pin_response(Response::S3Credentials {
            endpoint: "http://127.0.0.1:7070".into(),
            access_key: "yerd_x".into(),
            secret_key: None,
        });
        pin_response(Response::Dumps {
            events: vec![],
            removed_ids: vec![],
            counts: DumpCounts::default(),
            latest_id: 0,
            min_live_id: 0,
        });
        pin_response(Response::DumpsStatus {
            enabled: true,
            port: 2304,
            running: true,
            persist: false,
            extensions: vec![],
            counts: DumpCounts::default(),
            features: BTreeMap::new(),
        });
        pin_response(Response::InsightsStatus {
            sites: vec!["blog".into()],
            thresholds: crate::InsightsThresholds::default(),
            capture_enabled: true,
            open_issues: 0,
        });
        pin_response(Response::InsightsOverview {
            overview: Box::new(crate::InsightsOverview::empty(
                crate::InsightsRange::OneHour,
            )),
        });
        pin_response(Response::InsightsRequests { requests: vec![] });
        pin_response(Response::InsightsRequest {
            request: Box::new(crate::InsightsRequestDetail {
                summary: crate::InsightsRequestSummary {
                    id: "0".repeat(32),
                    ts_ms: 1,
                    method: "GET".into(),
                    path: "/".into(),
                    route_label: "/".into(),
                    route_name: None,
                    route_action: None,
                    status: 200,
                    duration_ms: 1.0,
                    ext_duration_ms: None,
                    bytes: 0,
                    content_type: None,
                    cold: false,
                    aborted: false,
                    traced: false,
                    queries: 0,
                    dumps: 0,
                    logs: 0,
                    issue_kinds: vec![],
                    db_ms: None,
                    http_ms: None,
                    wait_ms: None,
                    app_ms: None,
                },
                events: vec![],
                issues: vec![],
                truncated: false,
                lifecycle: None,
            }),
        });
        pin_response(Response::Mails {
            mails: vec![crate::status::MailSummary {
                id: "000001".into(),
                from: "Example <hello@example.com>".into(),
                to: vec!["test@test.com".into()],
                subject: "Hi".into(),
                date_epoch: 1_700_000_000,
                read: false,
                site: None,
            }],
        });
        pin_response(Response::Mail {
            mail: Box::new(crate::status::MailDetail {
                id: "000001".into(),
                from: "Example <hello@example.com>".into(),
                to: vec!["test@test.com".into()],
                subject: "Hi".into(),
                date_epoch: 1_700_000_000,
                headers: vec![crate::status::MailHeader {
                    name: "Subject".into(),
                    value: "Hi".into(),
                }],
                html_body: Some("<p>Hi</p>".into()),
                text_body: Some("Hi".into()),
                attachments: vec![],
            }),
        });
        pin_response(Response::Tools {
            tools: vec![crate::status::ToolStatus {
                id: "node".into(),
                display_name: "Node.js".into(),
                installed: true,
                version: Some("v24.17.0".into()),
                binaries: vec!["node".into(), "npm".into(), "npx".into()],
                external: false,
                external_path: None,
                update_available: None,
                components: Vec::new(),
                external_version: None,
                web_tool: None,
                default_toolchain: None,
            }],
        });
        pin_response(Response::NodeVersions {
            installed: vec![crate::NodeRelease {
                version: "22.9.0".into(),
                lts: true,
                codename: Some("Jod".into()),
                default: true,
                uninstall_blocked: false,
                clears_preferences: vec![crate::NodePreferenceRef {
                    root: "/srv/blog".into(),
                    site: Some("blog".into()),
                }],
                update: None,
            }],
        });
        pin_response(Response::AvailableNode {
            majors: vec![yerd_core::node::MajorLine {
                major: 22,
                latest: "22.12.0".into(),
                codename: Some("Jod".into()),
                eol: Some(false),
                installed_latest: Some("22.9.0".into()),
                update_available: true,
            }],
        });
        pin_response(Response::NodeSite {
            preference: None,
            project_file: Some(Box::new(crate::NodeProjectFile {
                kind: yerd_core::node::NodeSource::Nvmrc,
                selector: "22".into(),
            })),
            effective: Some("22.9.0".into()),
            source: Some(yerd_core::node::NodeSource::Nvmrc),
            error: None,
            missing: None,
        });
        pin_response(Response::NodeSites { sites: vec![] });
        pin_response(Response::ReleaseNotes {
            current: None,
            earlier: vec![],
        });
        pin_response(Response::Contributors {
            contributors: vec![],
            total: 0,
        });
        pin_response(Response::NetworkSettings {
            settings: Box::new(crate::NetworkSettings {
                mode: yerd_core::network::OutboundProxyMode::System,
                http_proxy: None,
                https_proxy: None,
                no_proxy: vec![],
                effective: None,
            }),
        });
        pin_response(Response::NetworkTest {
            result: Box::new(crate::NetworkTestResult {
                ok: true,
                url: "https://files.yerd.app/latest.json".into(),
                status: Some(200),
                error: None,
                via: None,
                source: yerd_core::network::ProxySource::None,
            }),
        });
        pin_response(Response::JobStarted {
            job_id: "j1".into(),
        });
        pin_response(Response::JobProgress {
            state: crate::JobState::Running,
            phase: "Scaffolding".into(),
            log: vec!["line".into()],
            next_cursor: 1,
            error: None,
        });
        pin_response(Response::UpdateStatus {
            current: "2.0.2-rc.3".into(),
            latest_stable: Some("2.0.1".into()),
            latest_edge: Some("2.0.2-rc.3".into()),
            channel: crate::Channel::Stable,
            available: false,
            target: None,
            ahead_of_stable: true,
            source: crate::UpdateSource::Live,
            checked_at_epoch: Some(1_719_445_200),
        });
        pin_response(Response::Staged {
            path: "/x/Yerd.app.tar.gz".into(),
            version: "2.0.5".into(),
            kind: crate::StagedArtifact::AppTarGz,
            install_dir: None,
        });
        pin_response(Response::Tunnels {
            tunnels: vec![crate::status::TunnelInfo {
                site: "app".into(),
                kind: crate::status::TunnelKind::Quick,
                state: crate::status::TunnelRunState::Running,
                url: Some("https://calm-river-1234.trycloudflare.com".into()),
                hostname: None,
                last_error: None,
                protected: false,
                warnings: Vec::new(),
                provider: yerd_core::tunnel_provider::TunnelProvider::Cloudflare,
                static_domain: false,
            }],
            cloudflared: crate::status::CloudflaredStatus {
                installed: true,
                version: Some("2026.6.1".into()),
                source: Some(crate::status::CloudflaredSource::Managed),
                logged_in: false,
                update_available: None,
            },
        });
        pin_response(Response::TunnelProviders {
            providers: vec![crate::status::TunnelProviderStatus {
                provider: TunnelProvider::Ngrok,
                readiness: yerd_core::tunnel_provider::ProviderReadiness::Ready,
                version: Some("3.18.4".into()),
                source: Some(crate::status::CloudflaredSource::Managed),
                path: None,
                update_available: None,
                configured: true,
                authtoken_hint: Some("2fXk••••••••Qa".into()),
                domain: None,
            }],
            default_provider: TunnelProvider::Cloudflare,
        });
        pin_response(Response::NamedTunnels {
            tunnels: vec![crate::status::NamedTunnelMeta {
                name: "mysite".into(),
                uuid: "uuid-123".into(),
            }],
            sites: vec![crate::status::SiteHostname {
                site: "app".into(),
                hostname: "app.example.com".into(),
                protected: false,
            }],
            zone: None,
        });
        pin_response(Response::Groups {
            order: vec!["Blog".into(), "Shop".into()],
            members: BTreeMap::from([("app".into(), "Blog".into())]),
        });
        pin_response(Response::Proxies {
            proxies: vec![ProxyEntry {
                name: "reverb".into(),
                target: "http://127.0.0.1:8080".into(),
                secure: false,
                primary_domain: None,
                domains: vec![],
            }],
            rules: vec![ProxyRuleEntry {
                site: "app".into(),
                prefix: "/app".into(),
                target: "http://127.0.0.1:8080".into(),
                managed_by: None,
            }],
        });
        pin_response(Response::Routes {
            rules: vec![RouteRuleEntry {
                site: "portal".into(),
                prefix: "/api".into(),
                target: "api/index.php".into(),
            }],
        });
        pin_response(Response::ResponseHeaders {
            headers: vec![ResponseHeaderEntry {
                site: "api".into(),
                name: "Access-Control-Allow-Origin".into(),
                value: "https://app.test".into(),
            }],
        });
        pin_response(Response::ProjectConfig {
            file: PathBuf::from("/p/acme/.yerd.toml"),
            exists: true,
            site: Some("acme".into()),
            name: Some("acme".into()),
            contents: "name = \"acme\"\n".into(),
            project_processes: Box::new(crate::ProjectProcesses {
                processes: vec![],
                processes_digest: Some("sha256:00".into()),
                processes_trusted: true,
            }),
        });
        pin_response(Response::SiteProcesses { sites: vec![] });
        pin_response(Response::SiteProcessLogs { lines: vec![] });
        pin_response(Response::SiteProcessDefaults {
            defaults: crate::SiteProcessDefaults::default(),
            built_in: crate::SiteProcessDefaults::default(),
        });
        pin_response(Response::LaravelRustStatus {
            status: LaravelRustStatus {
                site: "app".into(),
                port: 8100,
                managed: false,
                manual_command: "npm run dev".into(),
                trust_proxies_hint: None,
            },
        });
        pin_response(Response::LaravelGoStatus {
            status: LaravelGoStatus {
                site: "app".into(),
                port: 8100,
                managed: false,
                manual_command: "npm run dev".into(),
                trust_proxies_hint: None,
                go_problem: None,
            },
        });
        pin_response(Response::AdminerUrl {
            url: "http://adminer.test/?yerd_login_token=t".into(),
        });
        pin_response(Response::LanSite {
            site: crate::LanSite {
                site: "app".into(),
                port: 7400,
                url: None,
                listening: false,
                warnings: vec![crate::LanWarning::Vite],
            },
        });
        pin_response(Response::LanSites {
            active: false,
            running: false,
            sites: vec![],
        });
        pin_response(Response::MigrationPreview {
            file: PathBuf::from("/p/acme/.yerd.toml"),
            project_file_exists: false,
            site: None,
            detected: vec![crate::MigrationTool::Herd],
            tool: Some(crate::MigrationTool::Herd),
            translation: Box::default(),
        });
        pin_response(Response::MigrationCandidates {
            candidates: vec![],
            bulk_available: vec![],
        });
        pin_response(Response::MigrationPlan {
            plan: Box::new(crate::MigrationPlan {
                tool: crate::MigrationTool::Lerd,
                source_found: false,
                parked: vec![],
                sites: vec![],
                proxies: vec![],
                unmapped: vec![],
            }),
        });
        pin_response(Response::ExternalApps {
            prefs: Box::default(),
        });
        for c in [
            ErrorCode::NotFound,
            ErrorCode::AlreadyExists,
            ErrorCode::InvalidPath,
            ErrorCode::PortInUse,
            ErrorCode::ExtensionLoadFailed,
            ErrorCode::PortReserved,
            ErrorCode::SiteNotFound,
            ErrorCode::SiteNotLaravel,
            ErrorCode::UnknownServiceType,
            ErrorCode::InstanceAlreadyExists,
            ErrorCode::LanNotReady,
            ErrorCode::LegacyRestricted,
            ErrorCode::XdebugUnavailable,
            ErrorCode::InvalidSetting,
            ErrorCode::ProjectFileInvalid,
            ErrorCode::ProcessStartFailed,
            ErrorCode::ProcessRefused,
            ErrorCode::TldElevationRequired,
            ErrorCode::WorktreeDirty,
            ErrorCode::DatabaseKept,
            ErrorCode::Internal,
        ] {
            pin_code(c);
        }
    }
}
