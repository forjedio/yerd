//! Shared daemon runtime state.
//!
//! Holds the authoritative config (behind a mutex that serializes mutations)
//! and the live routing table (a [`yerd_proxy::SharedRouter`] the proxy reads
//! from). The IPC mutation path takes the config mutex, applies a change,
//! validates and persists it, then swaps the router under its write guard.
//! Lock order is **config-mutex → router-write**, only ever in that path; the
//! proxy and `ListSites` take a router *read* guard and never touch the config
//! mutex, so there is no cross-lock cycle.

use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64};
use std::sync::Arc;
use std::time::Instant;

use tokio::sync::{watch, Mutex, Notify, RwLock};

use yerd_core::PhpVersion;
use yerd_ipc::PortStatus;
use yerd_platform::{CaFingerprint, PlatformDirs};
use yerd_proxy::SharedRouter;

use crate::backend_resolver::DaemonPhpManager;
use crate::detect_cache::DetectCache;
use crate::ffi_cache::FfiCache;

/// Mail-capture runtime fact captured at startup: whether the SMTP listener
/// actually bound. `Status` sources `enabled`/`port` from the live config (so a
/// `SetMailPort`/`SetMailEnabled` save is reflected immediately), but whether the
/// server is *actually* bound is a startup property - a config change only takes
/// effect on the next restart - so it lives here.
#[derive(Debug, Clone, Copy)]
pub struct MailRuntime {
    /// Whether the SMTP listener actually bound (and is accepting mail).
    pub listening: bool,
}

/// A minted one-time remote-setup bootstrap code, held in memory only (a daemon
/// restart clears it - fail-closed). See `crate::lan_setup` and the
/// `MintRemoteSetupCode` IPC handler.
pub struct RemoteSetupCode {
    /// The URL-safe code value (compared in constant time by the endpoint).
    pub value: String,
    /// When the code expires.
    pub expires_at: Instant,
    /// Whether the terminal (script) fetch has consumed it (single-use).
    pub used: bool,
}

/// Everything the IPC dispatch and proxy share at runtime.
pub struct DaemonState {
    /// Authoritative on-disk config, mirrored in memory. The mutex serializes
    /// concurrent mutations so two clients can't race a save.
    pub config: Mutex<yerd_config::Config>,
    /// Live routing table, shared with the proxy. Replaced wholesale on a
    /// successful mutation.
    pub router: SharedRouter,
    /// Resolved per-user directories (used to re-scan parked roots on a
    /// mutation).
    pub dirs: PlatformDirs,
    /// Path the config is loaded from and saved to.
    pub config_path: PathBuf,
    /// Address the embedded DNS responder is bound on (reported by `DaemonInfo`
    /// so `yerd elevate resolver` can route `.test` here).
    pub dns_addr: SocketAddr,
    /// Absolute path to the local CA certificate PEM (reported by `DaemonInfo`).
    pub ca_path: PathBuf,
    /// SHA-256 fingerprint of the CA cert (reported by `DaemonInfo`).
    pub ca_fingerprint: CaFingerprint,
    /// Path to the managed PHP CA bundle (`{data}/cacert.pem` = host public
    /// roots + the Yerd CA) that the bundled PHP verifies TLS against, or
    /// `None` when no host roots were found (PHP keeps its compiled default).
    /// Fed to FPM pools (`set_ca_bundle`) and the CLI `php.ini`.
    pub php_ca_bundle: Option<PathBuf>,
    /// Update cache: installed minor → newest build `(patch, revision)` known
    /// from the last manifest poll. Populated by the periodic checker /
    /// `CheckPhpUpdates` and served (no network) on `ListPhp`.
    pub php_updates: RwLock<HashMap<PhpVersion, (String, u32)>>,
    /// Node update cache: major → newest installable patch from the last
    /// release-index fetch. Populated by the periodic checker / `AvailableNode`
    /// and served (no network) on `ListNode`.
    pub node_updates: RwLock<std::collections::BTreeMap<u32, String>>,
    /// Installed Node releases with a newer patch in `node_updates`, kept by
    /// `node_updates::recount` so `Status` never touches the disk for it.
    pub node_update_count: std::sync::atomic::AtomicU32,
    /// Tool update cache: tool id (or `cloudflared`) to the newest published
    /// version at the last `tool_updates` poll. Served (no network) on
    /// `ListTools` and `TunnelStatus`.
    pub tool_updates: RwLock<std::collections::BTreeMap<String, String>>,
    /// Installed tools (Node excluded) whose `update_available` was set at the
    /// last listing or tick recount, minus any since installed or uninstalled.
    /// Its length is `Status.tool_updates`.
    pub tool_update_ids: RwLock<std::collections::BTreeSet<String>>,
    /// Service update cache: service type id to this platform's published
    /// labels at the last `service_updates` poll. Served (no network) on
    /// `Status` and `ListServices`.
    pub service_releases:
        RwLock<std::collections::BTreeMap<String, Vec<yerd_services::ServiceVersion>>>,
    /// Serialises `UpdateService` requests, so two overlapping updates can't
    /// interleave their install, config write, restart and cleanup. Taken
    /// first by `services::update_service`, never while holding the config,
    /// service-manager or install lock.
    pub service_update_lock: tokio::sync::Mutex<()>,
    /// Unix seconds of the last tool update poll that reached upstream or had
    /// nothing to poll; 0 = never.
    pub tools_checked_at: AtomicU64,
    /// Bumped (under the `tool_update_ids` write lock) each time a tool is
    /// installed or uninstalled, so a listing that started before the change
    /// doesn't publish its stale snapshot over it.
    pub tool_generation: AtomicU64,
    /// Release-notes cache: when it was filled and the reply payload. Served
    /// while fresh, and as a stale fallback when a refresh fails.
    pub release_notes_cache: RwLock<Option<(Instant, crate::about::ReleaseNotesPayload)>>,
    /// Contributors cache: when it was filled and the human contributors.
    /// Served while fresh, and as a stale fallback when a refresh fails.
    pub contributors_cache: RwLock<Option<(Instant, Vec<yerd_ipc::Contributor>)>>,
    /// `ClickHouse` releases cache and its in-flight refill, shared by every
    /// listing path (see [`crate::clickhouse_install`]).
    pub clickhouse_feed: Arc<crate::clickhouse_install::ClickHouseFeedCache>,
    /// Yerd self-update cache: the releases seen at the last GitHub poll. Empty
    /// until the first successful fetch. Populated by the periodic checker /
    /// `CheckUpdate` and served (no network) when a live fetch fails.
    pub yerd_update: RwLock<Vec<yerd_update::ReleaseMeta>>,
    /// The last persisted self-update result (loaded from `{state}/update-check.json`
    /// at boot, refreshed on every successful poll / `CheckUpdate`). Served by
    /// `CachedUpdateStatus` so the UI can pre-fill the Updates section on load and
    /// show a "last checked …" time without a network round-trip.
    pub update_snapshot: RwLock<Option<crate::self_update::UpdateSnapshot>>,
    /// The FPM pool supervisor, shared with the proxy backend resolver and the
    /// update task. `yerd status` / `yerd doctor` read live pool state from it.
    pub php_manager: Arc<Mutex<DaemonPhpManager>>,
    /// The database/cache service supervisor (Redis/Valkey in Phase 1). Holds
    /// one supervised instance per engine; status/doctor read live state from it.
    pub service_manager: Arc<Mutex<crate::services::DaemonServiceManager>>,
    /// The Cloudflare Tunnel supervisor. Holds one supervised `cloudflared`
    /// child per shared site; `TunnelStatus` reads live state from it. Quick
    /// tunnels are ephemeral (not persisted) and torn down on daemon shutdown.
    pub tunnel_manager: Arc<Mutex<crate::tunnel::DaemonTunnelManager>>,
    /// The on-demand site process registry: per-site runtimes, warm-ups and
    /// process drivers. Reconciled after every config or router change.
    pub site_processes: Arc<crate::site_processes::DaemonSiteProcesses>,
    /// Cache of which `cloudflared` binary to use (Yerd-managed or a
    /// `PATH`-found system install) and its version, so the `--version` probe
    /// of a system binary runs once rather than on every tunnel action or
    /// status poll. See `tunnel::resolved_cloudflared`.
    pub cloudflared_resolution: RwLock<Option<crate::tunnel::install::Resolved>>,
    /// The loopback port of the tunnel origin listener `cloudflared` dials, or
    /// `None` when binding it failed at startup (sharing is then unavailable).
    pub tunnel_origin_port: Option<u16>,
    /// The tunnel listener's `public host -> site` route map, rebuilt by
    /// `tunnel::rebuild_routes` and read per request by the listener. Its lock
    /// is a leaf: never held across another lock.
    pub tunnel_routes: yerd_proxy::SharedTunnelRoutes,
    /// Serializes `tunnel::rebuild_routes`, so two concurrent rebuilds can't
    /// swap the route map in an order that loses the newer one.
    pub tunnel_routes_rebuild: Mutex<()>,
    /// Source of a fresh loopback address for a `cloudflared` metrics server,
    /// called on every tunnel spawn (passed as `TUNNEL_METRICS` and probed for
    /// `/ready`). Production uses `tunnel::pick_metrics_addr`; tests replace it
    /// with a listener that answers the probe.
    pub tunnel_metrics_addr: yerd_tunnel::MetricsAddrSource,
    /// Share preflight warnings by site name, computed when a share starts and
    /// read (never recomputed) when tunnel state is reported.
    pub share_warnings: Mutex<HashMap<String, Vec<String>>>,
    /// Bumped under `tunnel_mutate` whenever the named tunnel is stopped, so a
    /// background start queued before the stop sees it is stale and does not
    /// relaunch the connector.
    pub named_stop_epoch: AtomicU64,
    /// Captured-mail store (the built-in SMTP sink writes here; IPC reads/clears
    /// it). Always present even when capture is disabled, so stored mail remains
    /// listable/clearable after the server is turned off.
    pub mail_store: Arc<yerd_mail::Store>,
    /// Mail-capture runtime facts, surfaced in `Status`. `listening` reflects
    /// whether the SMTP port was actually bound (it can be `enabled && !listening`
    /// when the port was busy at startup - a non-fatal condition).
    pub mail: MailRuntime,
    /// HTTP listener: requested vs actually-bound port (reported by `Status`).
    pub http: PortStatus,
    /// HTTPS listener: requested vs actually-bound port (reported by `Status`).
    pub https: PortStatus,
    /// Port the HTTP→HTTPS redirect `Location` header currently advertises.
    /// Starts at `https.bound`; when `https.fell_back`, a background prober
    /// (`redirect_probe_handle` in `lib.rs`) flips it to `https.requested`
    /// once it observes a live privileged-port redirect (the macOS port forwarder, via
    /// `yerd elevate ports`) via `yerd_platform::PortRedirector::is_active`,
    /// and back when that redirect goes away - so the proxy can advertise a
    /// portless `https://site.test` without restarting. Shared with
    /// `yerd_proxy::HttpsBinding::public_port`.
    pub redirect_https_port: Arc<AtomicU16>,
    /// Live mirror of `config.symlink_protection`, shared with `yerd_proxy`'s
    /// static-file/script-resolution path so the `SetSymlinkProtection` IPC
    /// handler can toggle the proxy's symlink-escape guard without a daemon
    /// restart. The config mutex remains the durable source of truth; this
    /// atomic is the hot read the proxy consults per request.
    pub symlink_protection: Arc<AtomicBool>,
    /// Live mirror of `config.language` (`None` reads as English), so request
    /// handlers render user-facing text without taking the config lock. The
    /// `SetLanguage` handler updates it together with the config.
    pub language: yerd_i18n::LanguageCell,
    /// Set when the daemon could bind neither the desired nor the fallback web
    /// ports - it runs degraded (no proxy). Carries the fallback ports it failed
    /// on, surfaced in `Status` (`web_unbound`) so the UI/doctor can name them.
    pub web_unbound: Option<yerd_ipc::UnboundWeb>,
    /// Set when the daemon could not bind its DNS responder port - it runs
    /// degraded (no name resolution). Carries the configured `dns_port` it failed
    /// on, surfaced in `Status` (`dns_unbound`) so the UI/doctor can name it.
    pub dns_unbound: Option<u16>,
    /// Per-process id (see `StatusReport::boot_id`) clients use to detect a
    /// completed restart across the pid-preserving re-exec.
    pub boot_id: u64,
    /// When the daemon finished bringing up (for `Status` uptime).
    pub started_at: Instant,
    /// Broadcast shutdown trigger. Owned by state so the `RestartDaemon` IPC
    /// handler can request a graceful teardown (every task watches a clone of
    /// this channel exactly like it does for SIGTERM).
    pub shutdown_tx: watch::Sender<bool>,
    /// Set by `RestartDaemon` before tripping `shutdown_tx`, so the top level
    /// re-execs in place instead of exiting.
    pub restart_requested: AtomicBool,
    /// Web-root detection cache, shared between the mutation path and the
    /// filesystem watcher so repeated parked-root rescans stay cheap.
    pub detect_cache: Arc<DetectCache>,
    /// Which installed PHP versions include the FFI extension, cached per
    /// version on the CLI binary's freshness stamp.
    pub ffi_cache: Arc<FfiCache>,
    /// Host probe for libvips, reported next to the GUI's FFI toggle.
    pub libvips_probe: Arc<dyn yerd_platform::LibvipsProbe + Send + Sync>,
    /// Read-only access to the OS resolver config: whether the TLD's resolver
    /// is installed, where it points, and the system lookup the doctor probes.
    pub resolver: Arc<dyn yerd_platform::ResolverInstaller + Send + Sync>,
    /// Read-only, capped access to other tools' files for the settings import.
    pub import_fs: Arc<dyn yerd_platform::ImportFs>,
    /// A second TLD the DNS responder also answers while a TLD change is in
    /// flight. Shared with the responder; armed and cleared by `SetTld`.
    pub dns_pending_tld: yerd_dns::PendingTld,
    /// Set while the doctor's probe-name lookup runs on the blocking pool. A
    /// timed-out `getaddrinfo` keeps running, so this keeps repeated
    /// diagnoses from stacking stuck lookups: at most one is in flight.
    pub tld_lookup_in_flight: Arc<AtomicBool>,
    /// Outbound proxy state behind the client factory (`crate::network`).
    pub network: crate::network::NetworkRuntime,
    /// Pinged after a config mutation commits so the filesystem watcher
    /// reconciles its watch set (e.g. a newly-parked root) without waiting for
    /// an unrelated filesystem event.
    pub watch_dirty: Notify,
    /// Set when startup reconciled the config but could not save it. The
    /// filesystem watcher starts dirty from this, so it keeps retrying the save
    /// on each wake until one succeeds.
    pub config_unsaved: std::sync::atomic::AtomicBool,
    /// Dump-telemetry ring buffer + server control, shared with the dump-server
    /// task and the IPC dump handlers.
    pub dumps: Arc<crate::dump_server::DumpStore>,
    /// Insights: the aggregator, on-disk store and proxy request tap, shared
    /// with the proxy resolver, the dump server and the IPC handlers.
    pub insights: Arc<crate::insights::Insights>,
    /// Serializes every `{data}/bin` reconcile: the PHP shims, the dev-tool
    /// shims, and the service client shims (plus the `cloudflared` link). IPC
    /// dispatch is `tokio::spawn`-per-connection, so two clients can reconcile
    /// concurrently; this guard keeps the (sync) scan→prune from interleaving.
    pub shim_reconcile: Mutex<()>,
    /// Serializes dev-tool (`composer`/`node`/`bun`) install/uninstall mutations.
    /// IPC dispatch is `tokio::spawn`-per-connection, so two clients could swap
    /// `{data}/tools/<id>` concurrently; this guard makes commit+reconcile atomic.
    pub tool_mutate: Mutex<()>,
    /// Serializes Cloudflare account and named-tunnel mutations of
    /// `{data}/tunnel` (login, logout, named setup), and gates the `cloudflared`
    /// uninstall so it never runs mid-mutation. The `cloudflared` install itself
    /// runs under `tool_mutate` like every tool.
    pub tunnel_mutate: Mutex<()>,
    /// Serialises zrok environment mutations (`zrok2 enable`/`disable` in
    /// `{data}/tunnel/zrok`). Separate from `tunnel_mutate` so a minute-long
    /// enable never blocks Cloudflare actions.
    pub zrok_mutate: Mutex<()>,
    /// Serializes PHP-version install/update mutations. IPC dispatch is
    /// `tokio::spawn`-per-connection (and the streamed install is its own task),
    /// so two clients could install concurrently; the staging dir is keyed by
    /// version (+ this daemon's pid), so two installs of the *same* version would
    /// otherwise clobber each other's staging + race the final rename.
    pub php_mutate: Mutex<()>,
    /// Serializes PHP ini-settings mutations (`set/unset php`, global and
    /// per-version). The config read-modify-save and the follow-up apply to the
    /// live `PhpManager` release the config lock in between, so without this
    /// guard an overlapping request could replay a stale settings snapshot into
    /// the manager after a newer one was already applied.
    pub php_settings_mutate: Mutex<()>,
    /// Background-job registry. Long-running operations (site creation) run as
    /// jobs whose streamed progress the client polls via `JobStatus`.
    pub jobs: crate::jobs::JobRegistry,
    /// Git worktrees of Laravel sites: who is working on which, and how.
    pub worktrees: Arc<crate::worktree::WorktreeManager>,
    /// The databases with a restore, import or snapshot create in flight, so two
    /// such operations never run against one database at once.
    pub db_ops: crate::db_admin::DbOpLocks,
    /// Site names held by an in-flight `CreateSite` job, so two concurrent
    /// creates can't both scaffold (then fight over registering) the same name.
    pub reserved_names: Mutex<HashSet<String>>,
    /// Serializes work on a project's `.yerd.toml` and `.yerd.local.toml`: the
    /// write-back sync, export, and an apply's reads and first write.
    pub project_file_mutate: Mutex<()>,
    /// Serializes the app-side URL syncs (`WordPress` `siteurl`/`home`,
    /// `CodeIgniter` `app.baseURL`), so a startup rename sync and a
    /// post-mutation sync can't interleave their reads and writes.
    pub url_sync: Mutex<()>,
    /// WordPress core-version availability cache (the WordPress wizard's
    /// version dropdown): the last successful `meta/wordpress-versions.json`
    /// fetch, plus when it happened so a request can decide whether to
    /// re-fetch. `None` until the first successful fetch; served (no
    /// network) when still fresh, or as a stale fallback when a re-fetch
    /// fails. See [`crate::wordpress_versions`].
    pub wordpress_versions: RwLock<Option<(Instant, Vec<yerd_ipc::WordPressVersionInfo>)>>,
    /// One-click login token store, shared with `yerd-proxy` via the
    /// [`yerd_proxy::LoginTokenConsumer`] trait: `WordPress` admin logins keyed
    /// by site name, and Adminer logins keyed by the `web-tool:adminer` scope.
    /// See [`crate::wordpress_login`] and [`crate::web_tools`].
    pub wordpress_login_tokens: Arc<crate::wordpress_login::LoginTokenRegistry>,
    /// Path the `WordPress` auto-login prepend script was written to at
    /// startup (see [`crate::wordpress_login::write_prepend_script`]), or
    /// `None` if writing it failed - one-click login is then unavailable this
    /// boot, but the ordinary, non-authenticated `/wp-admin/` link still
    /// works.
    pub wordpress_login_prepend_script: Option<PathBuf>,
    /// In-memory cache of which sites are `WordPress` (site name → bool),
    /// refreshed on every router rebuild (`startup::build_routing`, run on a
    /// mutation or a filesystem-watcher tick) rather than detected fresh on
    /// every `ListSites` poll - see [`crate::wordpress_detect`].
    pub wordpress_sites: Arc<RwLock<HashMap<String, bool>>>,
    /// In-memory cache of which sites are Laravel (site name → bool), refreshed
    /// on the same router-rebuild hook as `wordpress_sites` rather than detected
    /// on every `ListSites` poll - see [`crate::laravel_detect`].
    pub laravel_sites: Arc<RwLock<HashMap<String, bool>>>,
    /// In-memory cache of each site's detected framework (site name →
    /// framework, recognised sites only), refreshed on the same router-rebuild
    /// hook as `wordpress_sites`.
    pub framework_sites: Arc<RwLock<HashMap<String, yerd_core::SiteFramework>>>,
    /// Loopback port of each routed Laravel Rust or Laravel Go site (site
    /// name → port), published with `framework_sites` from the
    /// `[laravel_rust]` and `[laravel_go]` config tables (see
    /// [`crate::laravel_app`]). Which framework a site is comes from
    /// `framework_sites`.
    pub app_ports: Arc<RwLock<HashMap<String, u16>>>,
    /// Favourite (starred) site names, lowercased: a copy of the config's
    /// `[favourites]` refreshed after each `SetSiteFavourite` save, so
    /// `ListSites` never takes the config mutex.
    pub favourite_sites: RwLock<std::collections::BTreeSet<String>>,
    /// When each site was added: a copy of the config's `[added]` refreshed
    /// after every config commit that can change it (a mutation or a
    /// filesystem-watcher rescan), so `ListSites` never takes the config mutex.
    pub site_added: RwLock<yerd_config::AddedSection>,
    /// What `ListSites` says about each registered worktree, by its folder:
    /// built from the config's `[worktrees]` and the router after every save
    /// that can change either, so `ListSites` never takes the config mutex.
    pub worktree_sites: RwLock<std::collections::BTreeMap<PathBuf, yerd_ipc::SiteWorktree>>,
    /// The host's LAN IPv4 discovered **once at startup** when LAN mode is on
    /// (the same value baked into the bootstrap TLS cert's iPAddress SAN). All
    /// runtime consumers (`DaemonInfo`, status, `remote-setup` URL) read this
    /// rather than re-discovering, so they never disagree with the cert on a
    /// multi-homed host. `None` when LAN is off or discovery failed.
    pub lan_ip: Option<std::net::Ipv4Addr>,
    /// Whether this daemon started in LAN mode (DNS on `0.0.0.0`), read from
    /// config once at startup. Unlike [`Self::lan_ip`] it stays true when no LAN
    /// address was found, and unlike the saved `lan_enabled` it does not change
    /// until the next restart.
    pub lan_mode: bool,
    /// Whether the LAN remote-setup bootstrap listener actually bound this boot.
    /// Read into `StatusReport::lan_setup_bound` for effective-vs-configured
    /// reporting. Only meaningful when LAN mode is on.
    pub lan_setup_bound: Arc<AtomicBool>,
    /// The current minted one-time remote-setup code, if any (in-memory only, so
    /// a restart invalidates it - fail-closed).
    pub remote_setup_code: Mutex<Option<RemoteSetupCode>>,
    /// SHA-256 (64 lowercase hex) of the exact installer script the bootstrap
    /// endpoint serves, computed once when that endpoint binds. This is the trust
    /// anchor `yerd remote-setup` prints for the operator to verify on the device
    /// before running the script. `None` until the endpoint binds this boot.
    pub lan_setup_script_sha256: Mutex<Option<String>>,
    /// The per-site LAN listeners (`yerd lan open`), see [`crate::lan_sites`].
    pub lan_listeners: crate::lan_sites::LanListeners,
}

impl DaemonState {
    /// The user-interface language daemon messages render in.
    pub fn lang(&self) -> yerd_core::Language {
        self.language.get()
    }
}
