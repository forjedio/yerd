//! The service *types* Yerd can manage, expressed as classes behind the
//! [`ServiceDefinition`] trait, plus the [`ServiceRegistry`] that owns them.
//!
//! Pure: no I/O. A `ServiceDefinition` is the compile-time identity and
//! behaviour of one kind of service (its id, default port, server binary, how
//! its datadir is initialised, how its server command is built, how it is
//! stopped, how readiness is probed). The supervisor and daemon read these facts
//! and drive them; the manager keys running instances by their *wire id* string,
//! so a single-instance engine (`"redis"`) and a per-site instance
//! (`"reverb:blog"`) share one code path.
//!
//! The "Redis" slot is served by **Valkey** (the BSD-licensed fork) - Redis 7.4+
//! is SSPL/RSALv2 and not cleanly redistributable. It stays wire-compatible so
//! clients are unaffected.

use std::ffi::OsString;
use std::process::Command as StdCommand;
use std::sync::Arc;

use yerd_core::service_directives::{self, OverrideDialect};
use yerd_supervise::supervisor::{StopProtocol, SupervisorPolicy};

use crate::client::{ClientDefaults, ClientTools};
use crate::config_render;
use crate::credentials::RootCredentials;
use crate::elasticsearch;
use crate::error::ServiceError;
use crate::mongodb;
use crate::snapshot::ArchiveKind;

/// The path versitygw answers its health check on (`--health`).
///
/// It starts with `_`, which no S3 bucket name can, so it never shadows a
/// bucket: on versitygw 1.7.0 a health path equal to `/<bucket>` breaks that
/// bucket's object listing. Shared by [`VersityGw::plan_launch`] and the
/// readiness probe.
pub const VERSITYGW_HEALTH_PATH: &str = "/_yerd/health";

/// The S3 region the local gateway runs as and requests are signed for.
pub const S3_REGION: &str = "us-east-1";

/// Whether a service is a cache, a SQL database, a document database, or a
/// long-running app server - gates the "Create Database" action and the
/// version/site UI affordances.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceKind {
    /// In-memory cache / key-value store (no SQL databases).
    Cache,
    /// SQL database server (supports `CREATE DATABASE`).
    Database,
    /// Search/index server (no SQL databases).
    Search,
    /// A supervised application server (e.g. Laravel Reverb) - no databases, no
    /// downloadable version; runs against a linked site's PHP.
    AppServer,
    /// S3-compatible object storage (versitygw): buckets, no SQL databases.
    ObjectStorage,
    /// Document database (`MongoDB`): no SQL databases.
    Document,
}

/// Where a service type's installable versions and archives come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseSource {
    /// Yerd's own hosted `services.json` listing (see [`crate::release`]).
    YerdListing,
    /// `MongoDB`'s official downloads feeds, read by [`crate::mongodb`]; nothing
    /// is re-hosted by Yerd.
    MongoDbFeed,
    /// `ClickHouse`'s official GitHub Releases, read by [`crate::clickhouse`];
    /// nothing is re-hosted by Yerd.
    ClickHouseReleases,
    /// Elastic's artifacts API and downloads, read by [`crate::elasticsearch`];
    /// nothing is re-hosted by Yerd.
    ElasticArtifacts,
}

/// How a service's mutable data is isolated from installed binary versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatadirScope {
    /// One datadir shared by every installed version.
    Shared,
    /// One datadir per major version.
    Major,
    /// One datadir per exact version.
    Version,
    /// One datadir per `major.minor` release line (`data-8.0`), or per major
    /// when the version has no minor.
    ReleaseLine,
}

/// How many instances of a service type may exist at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Multiplicity {
    /// At most one instance; its wire id equals the type id (`"redis"`).
    Single,
    /// One instance per linked site; wire id is `"{type}:{site}"`.
    PerSite,
}

/// The readiness-probe protocol the manager runs to end a service's `Starting`
/// window. Selected by [`ServiceDefinition::readiness`]; the concrete probes live
/// in [`crate::health`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadinessKind {
    /// Redis/Valkey inline `PING` expecting `+PONG`.
    RedisPing,
    /// `MySQL`/`MariaDB` initial handshake packet.
    MySqlHandshake,
    /// `PostgreSQL` startup-message reply.
    PostgresStartup,
    /// Meilisearch `GET /health` returning 200 and `{ "status": "available" }`.
    MeilisearchHealth,
    /// A bare TCP connect succeeds (the listener is open). Used by app servers
    /// (Reverb) whose readiness is "the socket accepts connections".
    TcpConnect,
    /// versitygw `GET` [`VERSITYGW_HEALTH_PATH`] returning HTTP 200.
    VersityGwHealth,
    /// Elasticsearch `GET /` returning HTTP 200.
    ElasticsearchRoot,
}

/// The SQL dialect of a database-capable service, returned by
/// [`ServiceDefinition::as_database`]. A small closed set: the create/drop/list
/// SQL, identifier quoting, and client/dump/restore argv differ only along these
/// engines. Caches and app servers return `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlEngine {
    /// Oracle `MySQL`.
    MySql,
    /// `MariaDB` (shares `MySQL`'s supervision path; differs in client/dump argv).
    MariaDb,
    /// `PostgreSQL`.
    Postgres,
    /// `ClickHouse`: no dump tool; backups are native `BACKUP`/`RESTORE` zips.
    ClickHouse,
}

impl SqlEngine {
    /// The interactive client executable in the install's `bin/` dir used to run
    /// administrative SQL (and to replay a dump on restore).
    #[must_use]
    pub const fn client_binary(self) -> &'static str {
        match self {
            SqlEngine::MySql => "mysql",
            SqlEngine::MariaDb => "mariadb",
            SqlEngine::Postgres => "psql",
            SqlEngine::ClickHouse => "clickhouse-client",
        }
    }

    /// The `bin/` tool that dumps a database to plain SQL on stdout, or `None`
    /// for an engine without one (`ClickHouse`).
    #[must_use]
    pub const fn dump_binary(self) -> Option<&'static str> {
        match self {
            SqlEngine::MySql => Some("mysqldump"),
            SqlEngine::MariaDb => Some("mariadb-dump"),
            SqlEngine::Postgres => Some("pg_dump"),
            SqlEngine::ClickHouse => None,
        }
    }

    /// The archive format of this engine's snapshots and backups.
    #[must_use]
    pub const fn archive(self) -> ArchiveKind {
        match self {
            SqlEngine::ClickHouse => ArchiveKind::NativeZip,
            SqlEngine::MySql | SqlEngine::MariaDb | SqlEngine::Postgres => ArchiveKind::SqlDump,
        }
    }
}

/// Everything the manager needs to build a service's server command, resolved by
/// the daemon and passed to [`ServiceDefinition::plan_launch`]. Borrowed so the
/// plan stays cheap and I/O-free to construct.
pub struct LaunchContext<'a> {
    /// The chosen loopback port.
    pub port: u16,
    /// The program to exec: the engine's server binary, or (per-site) the linked
    /// site's PHP CLI binary.
    pub program: &'a std::path::Path,
    /// The rendered config-file path (database/cache engines).
    pub config_path: &'a std::path::Path,
    /// The engine datadir (database/cache engines).
    pub datadir: &'a std::path::Path,
    /// The per-instance log-file path.
    pub log_path: &'a std::path::Path,
    /// Extra environment to layer on (e.g. `PostGIS` `PROJ_DATA`/`GDAL_DATA`).
    pub geo_env: &'a [(OsString, OsString)],
    /// Working directory to launch in (per-site services: the site document root).
    pub cwd: Option<&'a std::path::Path>,
    /// The generated root credentials, for types whose
    /// [`ServiceDefinition::uses_root_credentials`] is true. Handed to the server
    /// as environment only, never argv, so they stay out of `ps` output.
    pub credentials: Option<&'a RootCredentials>,
    /// The instance's effective second port, for types with a
    /// [`ServiceDefinition::default_secondary_port`]; `None` otherwise.
    pub secondary_port: Option<u16>,
    /// The engine's snapshot directory (`<data>/snapshots/<id>`), where a
    /// native-backup engine may write archives.
    pub snapshots_root: &'a std::path::Path,
}

/// The concrete launch recipe a [`ServiceDefinition`] produces. The manager
/// applies process-group isolation and - when [`capture_output_to_log`] is set -
/// opens the log file and attaches the child's stdout/stderr, keeping the
/// fallible I/O out of the pure `plan_launch`.
///
/// [`capture_output_to_log`]: LaunchPlan::capture_output_to_log
pub struct LaunchPlan {
    /// The server command (program + args + env + cwd), without stdio or process
    /// group applied yet.
    pub command: StdCommand,
    /// Whether the manager should redirect the child's stdout/stderr into the
    /// log file. True for every supervised engine: those that log to their
    /// stdio throughout (Postgres, Reverb), and those that only use it until
    /// their own logging is configured (`MySQL`/`MariaDB`, Valkey). The latter
    /// abort during option-file parsing *before* opening their configured
    /// destination, so without capture their complaint about a bad override
    /// would land on the daemon's inherited stderr and reach no file at all.
    ///
    /// The manager and the engine then both append to the same path, so neither
    /// truncates the other's lines; a tail can interleave the two.
    pub capture_output_to_log: bool,
}

/// One kind of manageable service (a cache, SQL engine, or app server) as a class.
///
/// Implementations are zero-sized and registered in [`ServiceRegistry`]. All
/// methods are pure; side effects (spawning, datadir init, config writes) are
/// performed by the manager using the facts and the [`LaunchPlan`] returned here.
pub trait ServiceDefinition: Send + Sync + 'static {
    /// The stable, lowercase type id (config keys, IPC, on-disk dirs).
    fn id(&self) -> &'static str;

    /// Human-facing label for the GUI/CLI.
    fn display_name(&self) -> &'static str;

    /// Cache / database / app-server classification.
    fn kind(&self) -> ServiceKind;

    /// Single-instance vs one-per-site.
    fn multiplicity(&self) -> Multiplicity;

    /// Whether a fresh instance defaults to starting with Yerd. DB/cache engines
    /// default `true` (installing them is intent to run); app servers `false`.
    fn default_autostart(&self) -> bool;

    /// The default loopback port when the user does not choose one.
    fn default_port(&self) -> u16;

    /// The default of a second loopback port the server binds, or `None` for a
    /// type that binds one port. The instance's `secondary_port` overrides it.
    fn default_secondary_port(&self) -> Option<u16> {
        None
    }

    /// Whether this type installs a downloadable version (DB/cache: yes;
    /// app servers run against a site's PHP: no).
    fn requires_version(&self) -> bool;

    /// Whether an instance must be linked to a site (per-site app servers).
    fn requires_site(&self) -> bool {
        matches!(self.multiplicity(), Multiplicity::PerSite)
    }

    /// The server executable's file name inside the install's `bin/` dir, or
    /// `None` for a type with no installed server binary (app servers).
    fn server_binary(&self) -> Option<&'static str>;

    /// Compatibility scope used to select the service's mutable datadir.
    fn datadir_scope(&self) -> DatadirScope {
        DatadirScope::Shared
    }

    /// The `bin/` tool performing one-time datadir init, or `None` for a type
    /// that needs none (Redis, app servers).
    fn init_binary(&self) -> Option<&'static str> {
        None
    }

    /// Whether this type requires one-time datadir initialisation before first
    /// start. The boolean view of [`init_binary`](Self::init_binary).
    fn needs_init(&self) -> bool {
        self.init_binary().is_some()
    }

    /// The supervisor policy (readiness window, backoff, stop grace) for this
    /// type.
    fn supervisor_policy(&self) -> SupervisorPolicy;

    /// The readiness protocol the manager probes to confirm the server is up.
    fn readiness(&self) -> ReadinessKind;

    /// How this service is gracefully stopped. Defaults to a group SIGTERM;
    /// Postgres overrides to `MasterInterrupt` (SIGINT "fast shutdown").
    fn stop_protocol(&self) -> StopProtocol {
        StopProtocol::GroupTerm
    }

    /// A reverse-proxy path prefix to auto-manage on the instance's linked site
    /// (e.g. Reverb's `/app` WebSocket endpoint), or `None` for a type that needs
    /// no proxy. When `Some`, the daemon adds/moves/removes this path rule in
    /// lockstep with the instance's add / re-link / removal, so browser traffic
    /// reaches the service over the site's domain (and TLS) instead of the raw
    /// loopback port.
    fn proxy_path(&self) -> Option<&'static str> {
        None
    }

    /// The SQL dialect if this type hosts databases, else `None`. Gates
    /// `supports_databases` and the "Manage databases" action.
    fn as_database(&self) -> Option<SqlEngine> {
        None
    }

    /// Whether the manager should probe the install tree for `PostGIS` geo-data
    /// env (`PROJ_DATA`/`GDAL_DATA`). True only for Postgres.
    fn injects_geo_data(&self) -> bool {
        false
    }

    /// Whether the manager should probe the install tree for bundled extensions
    /// that must appear in `shared_preload_libraries` at postmaster start
    /// (`TimescaleDB`). True only for Postgres; the probe (not the label) decides
    /// whether any entry is actually written.
    fn preloads_bundled_extensions(&self) -> bool {
        false
    }

    /// Whether the engine reads an Elasticsearch-style config directory
    /// (`ES_PATH_CONF`), which the manager lays out from the
    /// [`crate::elasticsearch`] constants before every start. True only for
    /// Elasticsearch.
    fn uses_es_path_conf(&self) -> bool {
        false
    }

    /// Whether the engine refuses to open a datadir that a newer version has
    /// written, even within one datadir scope. A failed update then can't fall
    /// back to the previous version: once the new one has touched the shared
    /// datadir the old one won't start on it, so the update keeps the new
    /// version installed and selected instead of rolling back. True only for
    /// Elasticsearch, whose node metadata is stamped with the last version
    /// that ran ("cannot downgrade a node from version").
    fn datadir_refuses_older_versions(&self) -> bool {
        false
    }

    /// One-time init-tool arguments populating the fresh `staging` datadir.
    /// Empty for a type with no init step.
    fn init_args(&self, staging: &std::path::Path) -> Vec<OsString> {
        let _ = staging;
        Vec::new()
    }

    /// Whether `datadir` already holds an initialised instance of this type.
    /// Types with no datadir report `true` (nothing to initialise).
    fn is_initialized(&self, datadir: &std::path::Path) -> bool {
        let _ = datadir;
        true
    }

    /// The bootstrap-SQL run on every start (MySQL/MariaDB passwordless-root
    /// setup), or `None` for a type that needs none.
    fn bootstrap_sql(&self) -> Option<&'static str> {
        None
    }

    /// Render this type's server config text, or `None` for a type with no config
    /// file (app servers). `preload_libraries` is the manager-resolved
    /// `shared_preload_libraries` list (empty except for a Postgres install that
    /// ships a preload-required extension). `snapshots_root` is the engine's
    /// snapshot directory, which `ClickHouse` names as its backups
    /// `allowed_path`.
    #[allow(clippy::too_many_arguments)]
    fn render_config(
        &self,
        port: u16,
        datadir: &std::path::Path,
        socket: &std::path::Path,
        log_path: &std::path::Path,
        init_file: &std::path::Path,
        preload_libraries: &[&str],
        snapshots_root: &std::path::Path,
    ) -> Option<String> {
        let _ = (
            port,
            datadir,
            socket,
            log_path,
            init_file,
            preload_libraries,
            snapshots_root,
        );
        None
    }

    /// The option-file dialect this type accepts free-form configuration
    /// overrides in, or `None` for a type that accepts none (Meilisearch and
    /// Reverb are argv/env driven).
    ///
    /// The dialect is the whole capability descriptor: the sidecar line form
    /// ([`yerd_core::service_directives::render_managed`]), the sidecar file
    /// extension ([`yerd_core::service_directives::file_ext`]) and the native
    /// include directive ([`config_render::render_include_lines`]) are all
    /// functions of it, so `Some` reads as "accepts overrides". The one body
    /// delegates to [`yerd_core::service_directives::dialect_for`], which the
    /// CLI and `yerd-config` also call, so no type can declare a capability
    /// that disagrees with theirs.
    fn override_capability(&self) -> Option<OverrideDialect> {
        service_directives::dialect_for(self.id())
    }

    /// Whether this type opens a Unix socket beside its TCP port (MySQL/MariaDB).
    fn uses_unix_socket(&self) -> bool {
        false
    }

    /// The client binaries this type exposes on the user's `PATH` and how they
    /// default their connection, or `None` when it exposes none. Only client
    /// tools are listed, never server or init binaries.
    fn client_tools(&self) -> Option<ClientTools> {
        None
    }

    /// Whether the manager must load or generate root credentials
    /// ([`crate::credentials`]) and pass them in [`LaunchContext::credentials`].
    fn uses_root_credentials(&self) -> bool {
        false
    }

    /// Where this type's versions are listed and its archives downloaded from.
    fn release_source(&self) -> ReleaseSource {
        ReleaseSource::YerdListing
    }

    /// The message id of a one-line licence notice to show whenever this type
    /// is installed, or `None` when there is nothing to show. Callers render it
    /// through `yerd-i18n` in the user's language.
    fn license_notice_id(&self) -> Option<&'static str> {
        None
    }

    /// Build the server command for this type from the resolved context. Pure:
    /// no stdio or process group is applied here (the manager does that).
    fn plan_launch(&self, ctx: &LaunchContext<'_>) -> Result<LaunchPlan, ServiceError>;
}

/// The set of built-in service types, owned as trait objects.
#[derive(Clone)]
pub struct ServiceRegistry {
    types: Vec<Arc<dyn ServiceDefinition>>,
}

impl ServiceRegistry {
    /// The built-in registry: the database/cache/search engines, `MongoDB`,
    /// `ClickHouse`, Elasticsearch, the versitygw S3 gateway, and the Reverb
    /// per-site app server.
    #[must_use]
    pub fn builtin() -> Self {
        Self {
            types: vec![
                Arc::new(Redis),
                Arc::new(MySql),
                Arc::new(MariaDb),
                Arc::new(Postgres),
                Arc::new(MongoDb),
                Arc::new(ClickHouse),
                Arc::new(Meilisearch),
                Arc::new(Elasticsearch),
                Arc::new(VersityGw),
                Arc::new(Reverb),
            ],
        }
    }

    /// Look up a type by its id (`"redis"`, `"mysql"`, ...). `None` if unknown.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<Arc<dyn ServiceDefinition>> {
        self.types.iter().find(|t| t.id() == id).map(Arc::clone)
    }

    /// Every registered type, in registration order.
    pub fn iter(&self) -> impl Iterator<Item = &Arc<dyn ServiceDefinition>> {
        self.types.iter()
    }

    /// The single-instance types, in registration order (the rows that always
    /// appear in `ListServices`).
    pub fn single_instance(&self) -> impl Iterator<Item = &Arc<dyn ServiceDefinition>> {
        self.types
            .iter()
            .filter(|t| matches!(t.multiplicity(), Multiplicity::Single))
    }
}

impl Default for ServiceRegistry {
    fn default() -> Self {
        Self::builtin()
    }
}

/// Redis (Valkey): in-memory cache, no init, no databases, no config-less stdio
/// (self-logs via `logfile` in its rendered config).
pub struct Redis;
/// Oracle `MySQL`.
pub struct MySql;
/// `MariaDB` - shares `MySQL`'s supervision path.
pub struct MariaDb;
/// `PostgreSQL`.
pub struct Postgres;
/// Meilisearch Community Edition: shared local search infrastructure.
///
/// Its dump and snapshot dirs default to `dumps/` and `snapshots/` *relative to
/// the working directory*, and it creates the dump dir eagerly at startup, so
/// both are pinned under the datadir. Neither unit sets a working directory, and
/// the inherited default differs by OS: launchd gives `/`, the read-only system
/// volume on macOS, so startup died with EROFS before ever binding a port; the
/// systemd *user* manager gives `$HOME`, which is writable, so Linux instead
/// quietly littered `~/dumps`. Pinning fixes both.
///
/// Anchoring under the datadir (rather than beside it) keeps these version-scoped
/// with the store they belong to, so `uninstall --purge` reclaims them with the
/// data. The trade-off is that dumps taken before a version change stay behind
/// with the old version's data, which matches how Yerd already retains the rest
/// of that version's state.
pub struct Meilisearch;

impl ServiceDefinition for Redis {
    fn id(&self) -> &'static str {
        "redis"
    }
    fn display_name(&self) -> &'static str {
        "Redis (Valkey)"
    }
    fn kind(&self) -> ServiceKind {
        ServiceKind::Cache
    }
    fn multiplicity(&self) -> Multiplicity {
        Multiplicity::Single
    }
    fn default_autostart(&self) -> bool {
        true
    }
    fn default_port(&self) -> u16 {
        6379
    }
    fn requires_version(&self) -> bool {
        true
    }
    fn server_binary(&self) -> Option<&'static str> {
        Some("valkey-server")
    }
    fn supervisor_policy(&self) -> SupervisorPolicy {
        SupervisorPolicy::database()
    }
    fn readiness(&self) -> ReadinessKind {
        ReadinessKind::RedisPing
    }
    fn render_config(
        &self,
        port: u16,
        datadir: &std::path::Path,
        _socket: &std::path::Path,
        log_path: &std::path::Path,
        _init_file: &std::path::Path,
        _preload_libraries: &[&str],
        _snapshots_root: &std::path::Path,
    ) -> Option<String> {
        Some(config_render::render_redis_conf(port, datadir, log_path))
    }
    fn client_tools(&self) -> Option<ClientTools> {
        Some(ClientTools {
            binaries: &["valkey-cli"],
            defaults: ClientDefaults::Valkey,
        })
    }
    /// Valkey takes its config file as a bare argument, and reports a config
    /// error (an unbalanced quote aborts the whole load) on stderr before it
    /// opens the `logfile` the rendered config names - so the plan captures
    /// output into the same file the engine then appends to.
    fn plan_launch(&self, ctx: &LaunchContext<'_>) -> Result<LaunchPlan, ServiceError> {
        let mut command = base_command(ctx);
        command.arg(ctx.config_path);
        Ok(LaunchPlan {
            command,
            capture_output_to_log: true,
        })
    }
}

impl ServiceDefinition for MySql {
    fn id(&self) -> &'static str {
        "mysql"
    }
    fn display_name(&self) -> &'static str {
        "MySQL"
    }
    fn kind(&self) -> ServiceKind {
        ServiceKind::Database
    }
    fn multiplicity(&self) -> Multiplicity {
        Multiplicity::Single
    }
    fn default_autostart(&self) -> bool {
        true
    }
    fn default_port(&self) -> u16 {
        3306
    }
    fn requires_version(&self) -> bool {
        true
    }
    fn server_binary(&self) -> Option<&'static str> {
        Some("mysqld")
    }
    fn init_binary(&self) -> Option<&'static str> {
        Some("mysqld")
    }
    fn supervisor_policy(&self) -> SupervisorPolicy {
        SupervisorPolicy::database()
    }
    fn readiness(&self) -> ReadinessKind {
        ReadinessKind::MySqlHandshake
    }
    fn as_database(&self) -> Option<SqlEngine> {
        Some(SqlEngine::MySql)
    }
    /// `--no-defaults` must be the first argument: it stops mysqld reading the
    /// host's system option files (`/etc/my.cnf`, ...), whose `log-error` and
    /// `user` directives point at root-owned paths a rootless Yerd can't use and
    /// would abort init. The normal-run path stays isolated via `--defaults-file`.
    fn init_args(&self, staging: &std::path::Path) -> Vec<OsString> {
        vec![
            OsString::from("--no-defaults"),
            OsString::from("--initialize-insecure"),
            OsString::from(format!("--datadir={}", staging.display())),
        ]
    }
    fn is_initialized(&self, datadir: &std::path::Path) -> bool {
        datadir.join("mysql").is_dir()
    }
    fn bootstrap_sql(&self) -> Option<&'static str> {
        Some(config_render::render_my_bootstrap_sql())
    }
    fn uses_unix_socket(&self) -> bool {
        true
    }
    fn render_config(
        &self,
        port: u16,
        datadir: &std::path::Path,
        socket: &std::path::Path,
        log_path: &std::path::Path,
        init_file: &std::path::Path,
        _preload_libraries: &[&str],
        _snapshots_root: &std::path::Path,
    ) -> Option<String> {
        Some(config_render::render_my_cnf(
            port, datadir, socket, log_path, init_file,
        ))
    }
    fn client_tools(&self) -> Option<ClientTools> {
        Some(ClientTools {
            binaries: &["mysql", "mysqldump"],
            defaults: ClientDefaults::MySqlSocket,
        })
    }
    fn plan_launch(&self, ctx: &LaunchContext<'_>) -> Result<LaunchPlan, ServiceError> {
        Ok(my_family_plan(ctx))
    }
}

impl ServiceDefinition for MariaDb {
    fn id(&self) -> &'static str {
        "mariadb"
    }
    fn display_name(&self) -> &'static str {
        "MariaDB"
    }
    fn kind(&self) -> ServiceKind {
        ServiceKind::Database
    }
    fn multiplicity(&self) -> Multiplicity {
        Multiplicity::Single
    }
    fn default_autostart(&self) -> bool {
        true
    }
    fn default_port(&self) -> u16 {
        3306
    }
    fn requires_version(&self) -> bool {
        true
    }
    fn server_binary(&self) -> Option<&'static str> {
        Some("mariadbd")
    }
    fn init_binary(&self) -> Option<&'static str> {
        Some("mariadb-install-db")
    }
    fn supervisor_policy(&self) -> SupervisorPolicy {
        SupervisorPolicy::database()
    }
    fn readiness(&self) -> ReadinessKind {
        ReadinessKind::MySqlHandshake
    }
    fn as_database(&self) -> Option<SqlEngine> {
        Some(SqlEngine::MariaDb)
    }
    /// `--no-defaults` must be the first argument, for the same reason as `MySQL`:
    /// keep `mariadb-install-db` from picking up the host's system option files,
    /// which under a rootless Yerd would abort init.
    fn init_args(&self, staging: &std::path::Path) -> Vec<OsString> {
        vec![
            OsString::from("--no-defaults"),
            OsString::from("--basedir=."),
            OsString::from(format!("--datadir={}", staging.display())),
            OsString::from("--auth-root-authentication-method=normal"),
        ]
    }
    fn is_initialized(&self, datadir: &std::path::Path) -> bool {
        datadir.join("mysql").is_dir()
    }
    fn bootstrap_sql(&self) -> Option<&'static str> {
        Some(config_render::render_my_bootstrap_sql())
    }
    fn uses_unix_socket(&self) -> bool {
        true
    }
    fn render_config(
        &self,
        port: u16,
        datadir: &std::path::Path,
        socket: &std::path::Path,
        log_path: &std::path::Path,
        init_file: &std::path::Path,
        _preload_libraries: &[&str],
        _snapshots_root: &std::path::Path,
    ) -> Option<String> {
        Some(config_render::render_my_cnf(
            port, datadir, socket, log_path, init_file,
        ))
    }
    fn client_tools(&self) -> Option<ClientTools> {
        Some(ClientTools {
            binaries: &["mariadb", "mariadb-dump"],
            defaults: ClientDefaults::MySqlSocket,
        })
    }
    fn plan_launch(&self, ctx: &LaunchContext<'_>) -> Result<LaunchPlan, ServiceError> {
        Ok(my_family_plan(ctx))
    }
}

impl ServiceDefinition for Postgres {
    fn id(&self) -> &'static str {
        "postgres"
    }
    fn display_name(&self) -> &'static str {
        "PostgreSQL"
    }
    fn kind(&self) -> ServiceKind {
        ServiceKind::Database
    }
    fn multiplicity(&self) -> Multiplicity {
        Multiplicity::Single
    }
    fn default_autostart(&self) -> bool {
        true
    }
    fn default_port(&self) -> u16 {
        5432
    }
    fn requires_version(&self) -> bool {
        true
    }
    fn server_binary(&self) -> Option<&'static str> {
        Some("postgres")
    }
    fn datadir_scope(&self) -> DatadirScope {
        DatadirScope::Major
    }
    fn init_binary(&self) -> Option<&'static str> {
        Some("initdb")
    }
    fn supervisor_policy(&self) -> SupervisorPolicy {
        SupervisorPolicy::database()
    }
    fn readiness(&self) -> ReadinessKind {
        ReadinessKind::PostgresStartup
    }
    fn stop_protocol(&self) -> StopProtocol {
        StopProtocol::MasterInterrupt
    }
    fn as_database(&self) -> Option<SqlEngine> {
        Some(SqlEngine::Postgres)
    }
    fn injects_geo_data(&self) -> bool {
        true
    }
    fn preloads_bundled_extensions(&self) -> bool {
        true
    }
    fn init_args(&self, staging: &std::path::Path) -> Vec<OsString> {
        vec![
            OsString::from("-D"),
            staging.as_os_str().to_os_string(),
            OsString::from("--auth=trust"),
            OsString::from("-U"),
            OsString::from("postgres"),
            OsString::from("-E"),
            OsString::from("UTF8"),
        ]
    }
    fn is_initialized(&self, datadir: &std::path::Path) -> bool {
        datadir.join("PG_VERSION").is_file()
    }
    fn render_config(
        &self,
        port: u16,
        datadir: &std::path::Path,
        _socket: &std::path::Path,
        _log_path: &std::path::Path,
        _init_file: &std::path::Path,
        preload_libraries: &[&str],
        _snapshots_root: &std::path::Path,
    ) -> Option<String> {
        Some(config_render::render_postgresql_conf(
            port,
            datadir,
            preload_libraries,
        ))
    }
    fn client_tools(&self) -> Option<ClientTools> {
        Some(ClientTools {
            binaries: &["psql", "pg_dump", "pg_dumpall", "pg_restore", "createdb"],
            defaults: ClientDefaults::Postgres,
        })
    }
    fn plan_launch(&self, ctx: &LaunchContext<'_>) -> Result<LaunchPlan, ServiceError> {
        let mut command = base_command(ctx);
        command
            .arg("-D")
            .arg(ctx.datadir)
            .arg("-c")
            .arg(format!("config_file={}", ctx.config_path.display()));
        Ok(LaunchPlan {
            command,
            capture_output_to_log: true,
        })
    }
}

impl ServiceDefinition for Meilisearch {
    fn id(&self) -> &'static str {
        "meilisearch"
    }
    fn display_name(&self) -> &'static str {
        "Meilisearch"
    }
    fn kind(&self) -> ServiceKind {
        ServiceKind::Search
    }
    fn multiplicity(&self) -> Multiplicity {
        Multiplicity::Single
    }
    fn default_autostart(&self) -> bool {
        true
    }
    fn default_port(&self) -> u16 {
        7700
    }
    fn requires_version(&self) -> bool {
        true
    }
    fn server_binary(&self) -> Option<&'static str> {
        Some("meilisearch")
    }
    fn datadir_scope(&self) -> DatadirScope {
        DatadirScope::Version
    }
    fn supervisor_policy(&self) -> SupervisorPolicy {
        SupervisorPolicy::database()
    }
    fn readiness(&self) -> ReadinessKind {
        ReadinessKind::MeilisearchHealth
    }
    fn plan_launch(&self, ctx: &LaunchContext<'_>) -> Result<LaunchPlan, ServiceError> {
        let mut command = base_command(ctx);
        command
            .arg("--http-addr")
            .arg(format!("127.0.0.1:{}", ctx.port))
            .arg("--db-path")
            .arg(ctx.datadir)
            .arg("--dump-dir")
            .arg(ctx.datadir.join("dumps"))
            .arg("--snapshot-dir")
            .arg(ctx.datadir.join("snapshots"))
            .arg("--env")
            .arg("development")
            .arg("--no-analytics");
        Ok(LaunchPlan {
            command,
            capture_output_to_log: true,
        })
    }
}

/// Elasticsearch, installed from Elastic's official, unmodified builds under
/// the Elastic License 2.0 (never re-hosted by Yerd).
///
/// The datadir is [`DatadirScope::Major`]: 9.x minor updates keep one datadir,
/// while 8.19 and 9.x never share data. The server reads a Yerd-owned config
/// directory through `ES_PATH_CONF` ([`ServiceDefinition::uses_es_path_conf`]),
/// holding the rendered `elasticsearch.yml`, the install's JVM and logging
/// files and a 1 GiB heap cap. It runs single-node on loopback with security,
/// machine learning and the `GeoIP` downloader off.
pub struct Elasticsearch;

/// Inherited env the Elasticsearch launcher reads that would swap the bundled
/// JDK (`ES_JAVA_HOME`) or override Yerd's heap cap (`ES_JAVA_OPTS`,
/// `CLI_JAVA_OPTS`). The launcher itself already drops `JAVA_TOOL_OPTIONS`,
/// `_JAVA_OPTIONS` and `JDK_JAVA_OPTIONS`.
const ELASTICSEARCH_STRIPPED_ENV: &[&str] = &["ES_JAVA_HOME", "ES_JAVA_OPTS", "CLI_JAVA_OPTS"];

impl ServiceDefinition for Elasticsearch {
    fn id(&self) -> &'static str {
        "elasticsearch"
    }
    fn display_name(&self) -> &'static str {
        "Elasticsearch"
    }
    fn kind(&self) -> ServiceKind {
        ServiceKind::Search
    }
    fn multiplicity(&self) -> Multiplicity {
        Multiplicity::Single
    }
    fn default_autostart(&self) -> bool {
        true
    }
    fn default_port(&self) -> u16 {
        9200
    }
    fn requires_version(&self) -> bool {
        true
    }
    fn server_binary(&self) -> Option<&'static str> {
        Some("elasticsearch")
    }
    fn datadir_scope(&self) -> DatadirScope {
        DatadirScope::Major
    }
    fn supervisor_policy(&self) -> SupervisorPolicy {
        SupervisorPolicy::database()
    }
    fn readiness(&self) -> ReadinessKind {
        ReadinessKind::ElasticsearchRoot
    }
    fn datadir_refuses_older_versions(&self) -> bool {
        true
    }
    fn uses_es_path_conf(&self) -> bool {
        true
    }
    fn render_config(
        &self,
        port: u16,
        datadir: &std::path::Path,
        _socket: &std::path::Path,
        log_path: &std::path::Path,
        _init_file: &std::path::Path,
        _preload_libraries: &[&str],
        _snapshots_root: &std::path::Path,
    ) -> Option<String> {
        Some(config_render::render_elasticsearch_yml(
            port,
            datadir,
            &elasticsearch::logs_dir(log_path),
        ))
    }
    fn release_source(&self) -> ReleaseSource {
        ReleaseSource::ElasticArtifacts
    }
    fn license_notice_id(&self) -> Option<&'static str> {
        Some(elasticsearch::LICENSE_NOTICE_ID)
    }
    /// Runs `bin/elasticsearch` in the foreground with `ES_PATH_CONF` at the
    /// rendered config's directory and `ES_TMPDIR` beside the instance log.
    /// Output is captured: the console appender is the instance log.
    fn plan_launch(&self, ctx: &LaunchContext<'_>) -> Result<LaunchPlan, ServiceError> {
        let Some(conf_dir) = ctx.config_path.parent() else {
            return Err(ServiceError::Unsupported {
                service: "elasticsearch".to_owned(),
                detail: "Elasticsearch needs a config directory".to_owned(),
            });
        };
        let mut command = base_command(ctx);
        for key in ELASTICSEARCH_STRIPPED_ENV {
            command.env_remove(key);
        }
        command
            .env("ES_PATH_CONF", conf_dir)
            .env("ES_TMPDIR", elasticsearch::tmp_dir(ctx.log_path));
        Ok(LaunchPlan {
            command,
            capture_output_to_log: true,
        })
    }
}

/// `MongoDB` Community Server, installed from `MongoDB`'s own official,
/// unmodified builds (SSPL licensed, never re-hosted by Yerd).
///
/// The plan passes `--nounixsocket` so mongod does not leave a
/// `/tmp/mongodb-<port>.sock` behind, and the datadir is
/// [`DatadirScope::ReleaseLine`]: mongod only opens data whose
/// `featureCompatibilityVersion` its own or the previous release line wrote, so
/// each release line keeps its own data and switching lines never strands it.
pub struct MongoDb;

impl ServiceDefinition for MongoDb {
    fn id(&self) -> &'static str {
        "mongodb"
    }
    fn display_name(&self) -> &'static str {
        "MongoDB"
    }
    fn kind(&self) -> ServiceKind {
        ServiceKind::Document
    }
    fn multiplicity(&self) -> Multiplicity {
        Multiplicity::Single
    }
    fn default_autostart(&self) -> bool {
        true
    }
    fn default_port(&self) -> u16 {
        27017
    }
    fn requires_version(&self) -> bool {
        true
    }
    fn server_binary(&self) -> Option<&'static str> {
        Some("mongod")
    }
    fn datadir_scope(&self) -> DatadirScope {
        DatadirScope::ReleaseLine
    }
    fn supervisor_policy(&self) -> SupervisorPolicy {
        SupervisorPolicy::database()
    }
    fn readiness(&self) -> ReadinessKind {
        ReadinessKind::TcpConnect
    }
    fn client_tools(&self) -> Option<ClientTools> {
        Some(ClientTools {
            binaries: &["mongosh"],
            defaults: ClientDefaults::Mongosh,
        })
    }
    fn release_source(&self) -> ReleaseSource {
        ReleaseSource::MongoDbFeed
    }
    fn license_notice_id(&self) -> Option<&'static str> {
        Some(mongodb::MONGODB_LICENSE_NOTICE_ID)
    }
    /// mongod logs to stdout, so the plan captures output into the instance log.
    fn plan_launch(&self, ctx: &LaunchContext<'_>) -> Result<LaunchPlan, ServiceError> {
        let mut command = base_command(ctx);
        command
            .arg("--dbpath")
            .arg(ctx.datadir)
            .arg("--bind_ip")
            .arg("127.0.0.1")
            .arg("--port")
            .arg(ctx.port.to_string())
            .arg("--nounixsocket");
        Ok(LaunchPlan {
            command,
            capture_output_to_log: true,
        })
    }
}

/// `ClickHouse`, installed from its official, unmodified builds (Apache-2.0,
/// never re-hosted by Yerd).
///
/// The datadir is [`DatadirScope::ReleaseLine`], so each release line keeps its
/// own data. The HTTP port is the instance port; the native protocol port is
/// the instance's secondary port ([`ServiceDefinition::default_secondary_port`]),
/// handed to the server, with the backups directory, through environment the
/// rendered config reads with `from_env`.
pub struct ClickHouse;

impl ServiceDefinition for ClickHouse {
    fn id(&self) -> &'static str {
        "clickhouse"
    }
    fn display_name(&self) -> &'static str {
        "ClickHouse"
    }
    fn kind(&self) -> ServiceKind {
        ServiceKind::Database
    }
    fn multiplicity(&self) -> Multiplicity {
        Multiplicity::Single
    }
    fn default_autostart(&self) -> bool {
        true
    }
    fn default_port(&self) -> u16 {
        8123
    }
    fn default_secondary_port(&self) -> Option<u16> {
        Some(9000)
    }
    fn requires_version(&self) -> bool {
        true
    }
    fn server_binary(&self) -> Option<&'static str> {
        Some("clickhouse")
    }
    fn datadir_scope(&self) -> DatadirScope {
        DatadirScope::ReleaseLine
    }
    fn supervisor_policy(&self) -> SupervisorPolicy {
        SupervisorPolicy::database()
    }
    fn readiness(&self) -> ReadinessKind {
        ReadinessKind::TcpConnect
    }
    fn as_database(&self) -> Option<SqlEngine> {
        Some(SqlEngine::ClickHouse)
    }
    fn render_config(
        &self,
        port: u16,
        datadir: &std::path::Path,
        _socket: &std::path::Path,
        log_path: &std::path::Path,
        _init_file: &std::path::Path,
        _preload_libraries: &[&str],
        snapshots_root: &std::path::Path,
    ) -> Option<String> {
        Some(config_render::render_clickhouse_config(
            port,
            datadir,
            log_path,
            snapshots_root,
        ))
    }
    fn client_tools(&self) -> Option<ClientTools> {
        Some(ClientTools {
            binaries: &["clickhouse-client"],
            defaults: ClientDefaults::ClickHouse,
        })
    }
    fn release_source(&self) -> ReleaseSource {
        ReleaseSource::ClickHouseReleases
    }
    /// Runs the multi-call binary as `clickhouse server` with the watchdog off,
    /// so the supervised process is the server itself. Output is captured
    /// because a config parse error prints to stderr before the logger opens.
    fn plan_launch(&self, ctx: &LaunchContext<'_>) -> Result<LaunchPlan, ServiceError> {
        let Some(native_port) = ctx.secondary_port else {
            return Err(ServiceError::Unsupported {
                service: "clickhouse".to_owned(),
                detail: "ClickHouse needs a native port".to_owned(),
            });
        };
        let mut command = base_command(ctx);
        command
            .env("CLICKHOUSE_WATCHDOG_ENABLE", "0")
            .env(
                config_render::CLICKHOUSE_TCP_PORT_ENV,
                native_port.to_string(),
            )
            .arg("server")
            .arg(format!("--config-file={}", ctx.config_path.display()));
        Ok(LaunchPlan {
            command,
            capture_output_to_log: true,
        })
    }
}

/// versitygw: a local S3-compatible gateway on its POSIX backend.
///
/// The POSIX backend maps each bucket to a directory under the datadir and each
/// object to a plain file, so the data stays readable without the gateway. The
/// datadir is [`DatadirScope::Shared`] so a version change keeps every bucket.
///
/// versitygw's default `--port :7070` binds every interface, so the plan always
/// passes an explicit `127.0.0.1:<port>`. The explicit flags also override any
/// inherited `VGW_PORT`/`VGW_REGION`/`VGW_HEALTH`, and the inherited env that
/// would open extra listeners (the web UI, admin, website and pprof servers),
/// enable TLS or force read-only mode is removed.
///
/// Root credentials go in as `ROOT_ACCESS_KEY`/`ROOT_SECRET_KEY` environment,
/// never argv. versitygw reads `ROOT_ACCESS_KEY_ID`/`ROOT_SECRET_ACCESS_KEY`
/// first, so those are removed to keep an inherited pair from overriding the
/// generated one.
pub struct VersityGw;

/// Inherited env versitygw 1.7.0 reads that would open listeners beyond the S3
/// port, mount the web UI on the S3 port, switch the S3 port to TLS (which the
/// plain-HTTP readiness probe and admin client cannot speak), make the gateway
/// read-only, or replace the generated root credentials.
const VERSITYGW_STRIPPED_ENV: &[&str] = &[
    "VGW_WEBUI_PORT",
    "VGW_WEBUI_S3_PREFIX",
    "VGW_ADMIN_PORT",
    "VGW_WEBSITE_PORT",
    "VGW_PPROF",
    "VGW_CERT",
    "VGW_KEY",
    "VGW_READ_ONLY",
    "ROOT_ACCESS_KEY_ID",
    "ROOT_SECRET_ACCESS_KEY",
];

impl ServiceDefinition for VersityGw {
    fn id(&self) -> &'static str {
        "versitygw"
    }
    fn display_name(&self) -> &'static str {
        "S3 (versitygw)"
    }
    fn kind(&self) -> ServiceKind {
        ServiceKind::ObjectStorage
    }
    fn multiplicity(&self) -> Multiplicity {
        Multiplicity::Single
    }
    fn default_autostart(&self) -> bool {
        true
    }
    fn default_port(&self) -> u16 {
        7070
    }
    fn requires_version(&self) -> bool {
        true
    }
    fn server_binary(&self) -> Option<&'static str> {
        Some("versitygw")
    }
    fn supervisor_policy(&self) -> SupervisorPolicy {
        SupervisorPolicy::database()
    }
    fn readiness(&self) -> ReadinessKind {
        ReadinessKind::VersityGwHealth
    }
    fn uses_root_credentials(&self) -> bool {
        true
    }
    fn plan_launch(&self, ctx: &LaunchContext<'_>) -> Result<LaunchPlan, ServiceError> {
        let Some(creds) = ctx.credentials else {
            return Err(ServiceError::Unsupported {
                service: "versitygw".to_owned(),
                detail: "versitygw needs root credentials".to_owned(),
            });
        };
        let mut command = base_command(ctx);
        for key in VERSITYGW_STRIPPED_ENV {
            command.env_remove(key);
        }
        command
            .env("ROOT_ACCESS_KEY", &creds.access_key)
            .env("ROOT_SECRET_KEY", &creds.secret_key)
            .arg("--port")
            .arg(format!("127.0.0.1:{}", ctx.port))
            .arg("--region")
            .arg(S3_REGION)
            .arg("--health")
            .arg(VERSITYGW_HEALTH_PATH)
            .arg("posix")
            .arg(ctx.datadir);
        Ok(LaunchPlan {
            command,
            capture_output_to_log: true,
        })
    }
}

/// Laravel Reverb: a per-site WebSocket app server, supervised as
/// `php{ver} artisan reverb:start` on a loopback port. No installed version, no
/// datadir, no config file - it runs against the linked site's PHP and code.
pub struct Reverb;

impl ServiceDefinition for Reverb {
    fn id(&self) -> &'static str {
        "reverb"
    }
    fn display_name(&self) -> &'static str {
        "Reverb"
    }
    fn kind(&self) -> ServiceKind {
        ServiceKind::AppServer
    }
    fn multiplicity(&self) -> Multiplicity {
        Multiplicity::PerSite
    }
    fn default_autostart(&self) -> bool {
        false
    }
    fn default_port(&self) -> u16 {
        8080
    }
    fn requires_version(&self) -> bool {
        false
    }
    fn server_binary(&self) -> Option<&'static str> {
        None
    }
    fn supervisor_policy(&self) -> SupervisorPolicy {
        SupervisorPolicy::reverb()
    }
    fn readiness(&self) -> ReadinessKind {
        ReadinessKind::TcpConnect
    }
    fn proxy_path(&self) -> Option<&'static str> {
        Some("/app")
    }
    fn plan_launch(&self, ctx: &LaunchContext<'_>) -> Result<LaunchPlan, ServiceError> {
        let mut command = StdCommand::new(ctx.program);
        command
            .arg("artisan")
            .arg("reverb:start")
            .arg("--host=127.0.0.1")
            .arg(format!("--port={}", ctx.port));
        if let Some(cwd) = ctx.cwd {
            command.current_dir(cwd);
        }
        Ok(LaunchPlan {
            command,
            capture_output_to_log: true,
        })
    }
}

/// Start a server command from the program + layered geo env. Shared by the
/// database/cache engines (app servers build their own from scratch).
fn base_command(ctx: &LaunchContext<'_>) -> StdCommand {
    let mut cmd = StdCommand::new(ctx.program);
    for (key, value) in ctx.geo_env {
        cmd.env(key, value);
    }
    cmd
}

/// The shared MySQL/MariaDB launch plan: `--defaults-file=<config>`, group
/// SIGTERM to stop, output captured into the instance log.
///
/// The rendered `my.cnf` points `log-error` at that same file, so once the
/// server is up it is logging there itself. Capture covers the window before
/// that: `mysqld` aborts on an unknown or malformed option while still parsing
/// the option file, and prints that to stderr only.
fn my_family_plan(ctx: &LaunchContext<'_>) -> LaunchPlan {
    let mut command = base_command(ctx);
    command.arg(format!("--defaults-file={}", ctx.config_path.display()));
    LaunchPlan {
        command,
        capture_output_to_log: true,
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

    fn reg() -> ServiceRegistry {
        ServiceRegistry::builtin()
    }

    #[test]
    fn registry_lookup_round_trips_every_type() {
        let r = reg();
        for id in [
            "redis",
            "mysql",
            "mariadb",
            "postgres",
            "mongodb",
            "clickhouse",
            "meilisearch",
            "elasticsearch",
            "versitygw",
            "reverb",
        ] {
            assert_eq!(r.get(id).map(|d| d.id()), Some(id));
        }
        assert!(r.get("nope").is_none());
    }

    #[test]
    fn registry_has_nine_single_and_one_per_site() {
        let r = reg();
        assert_eq!(r.iter().count(), 10);
        assert_eq!(r.single_instance().count(), 9);
        for id in [
            "redis",
            "mysql",
            "mariadb",
            "postgres",
            "mongodb",
            "clickhouse",
            "meilisearch",
            "elasticsearch",
            "versitygw",
        ] {
            assert!(matches!(
                r.get(id).unwrap().multiplicity(),
                Multiplicity::Single
            ));
        }
    }

    #[test]
    fn client_tools_never_list_server_or_init_binaries() {
        let r = reg();
        let servers: Vec<&str> = r
            .iter()
            .flat_map(|d| [d.server_binary(), d.init_binary()])
            .flatten()
            .collect();
        for d in r.iter() {
            for name in d.client_tools().map_or(&[][..], |t| t.binaries) {
                assert!(!servers.contains(name), "{} lists {name}", d.id());
            }
        }
    }

    #[test]
    fn client_names_are_unique_across_the_registry() {
        let mut names: Vec<&str> = reg()
            .iter()
            .filter_map(|d| d.client_tools())
            .flat_map(|t| t.binaries.iter().copied())
            .collect();
        let total = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), total);
    }

    #[test]
    fn sql_engines_expose_their_client_and_dump_binaries() {
        for d in reg().iter() {
            let Some(sql) = d.as_database() else {
                continue;
            };
            let tools = d.client_tools().unwrap();
            assert!(tools.binaries.contains(&sql.client_binary()), "{}", d.id());
            if let Some(dump) = sql.dump_binary() {
                assert!(tools.binaries.contains(&dump), "{}", d.id());
            }
        }
    }

    #[test]
    fn only_clickhouse_uses_native_archives_and_has_no_dump_tool() {
        for d in reg().iter() {
            let Some(sql) = d.as_database() else {
                continue;
            };
            let native = d.id() == "clickhouse";
            assert_eq!(
                sql.archive() == ArchiveKind::NativeZip,
                native,
                "{}",
                d.id()
            );
            assert_eq!(sql.dump_binary().is_none(), native, "{}", d.id());
        }
    }

    #[test]
    fn only_clickhouse_has_a_default_secondary_port() {
        let primaries: Vec<u16> = reg().iter().map(|d| d.default_port()).collect();
        for d in reg().iter() {
            match d.id() {
                "clickhouse" => {
                    assert_eq!(d.default_secondary_port(), Some(9000));
                    assert!(!primaries.contains(&9000));
                }
                id => assert_eq!(d.default_secondary_port(), None, "{id}"),
            }
        }
    }

    #[test]
    fn clickhouse_metadata() {
        let d = reg().get("clickhouse").unwrap();
        assert_eq!(d.display_name(), "ClickHouse");
        assert_eq!(d.kind(), ServiceKind::Database);
        assert!(matches!(d.multiplicity(), Multiplicity::Single));
        assert!(d.default_autostart());
        assert_eq!(d.default_port(), 8123);
        assert!(d.requires_version());
        assert_eq!(d.server_binary(), Some("clickhouse"));
        assert_eq!(d.init_binary(), None);
        assert_eq!(d.datadir_scope(), DatadirScope::ReleaseLine);
        assert_eq!(d.readiness(), ReadinessKind::TcpConnect);
        assert_eq!(d.as_database(), Some(SqlEngine::ClickHouse));
        assert_eq!(
            d.client_tools(),
            Some(ClientTools {
                binaries: &["clickhouse-client"],
                defaults: ClientDefaults::ClickHouse,
            })
        );
        assert_eq!(d.release_source(), ReleaseSource::ClickHouseReleases);
        assert_eq!(d.license_notice_id(), None);
        assert_eq!(d.stop_protocol(), StopProtocol::GroupTerm);
        assert!(!d.uses_unix_socket());
        assert!(!d.uses_root_credentials());
        assert_eq!(SqlEngine::ClickHouse.client_binary(), "clickhouse-client");
    }

    #[test]
    fn clickhouse_launch_runs_server_with_config_file() {
        let program = std::path::Path::new("/b/clickhouse");
        let mut ctx = LaunchContext {
            port: 8123,
            program,
            config_path: std::path::Path::new("/c/clickhouse.conf"),
            datadir: std::path::Path::new("/d"),
            log_path: std::path::Path::new("/l/clickhouse.log"),
            geo_env: &[],
            cwd: None,
            credentials: None,
            secondary_port: Some(9000),
            snapshots_root: std::path::Path::new("/data/snapshots/clickhouse"),
        };
        let plan = ClickHouse.plan_launch(&ctx).unwrap();
        assert_eq!(plan.command.get_program(), program.as_os_str());
        let args: Vec<_> = plan.command.get_args().collect();
        assert_eq!(args, vec!["server", "--config-file=/c/clickhouse.conf"]);
        let env: Vec<(String, Option<String>)> = plan
            .command
            .get_envs()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.map(|v| v.to_string_lossy().into_owned()),
                )
            })
            .collect();
        for (key, value) in [
            ("CLICKHOUSE_WATCHDOG_ENABLE", "0"),
            ("YERD_CLICKHOUSE_TCP_PORT", "9000"),
        ] {
            assert!(
                env.contains(&(key.to_owned(), Some(value.to_owned()))),
                "{key}: {env:?}"
            );
        }
        assert!(
            env.iter().all(|(k, _)| k != "YERD_CLICKHOUSE_BACKUPS_DIR"),
            "{env:?}"
        );
        assert!(plan.capture_output_to_log);

        ctx.secondary_port = None;
        assert!(matches!(
            ClickHouse.plan_launch(&ctx),
            Err(ServiceError::Unsupported { .. })
        ));
    }

    #[test]
    fn meilisearch_versitygw_and_reverb_expose_no_clients() {
        for id in ["meilisearch", "elasticsearch", "versitygw", "reverb"] {
            assert!(reg().get(id).unwrap().client_tools().is_none(), "{id}");
        }
    }

    #[test]
    fn reverb_is_a_per_site_versionless_app_server() {
        let d = reg().get("reverb").unwrap();
        assert!(matches!(d.multiplicity(), Multiplicity::PerSite));
        assert!(d.requires_site());
        assert!(!d.requires_version());
        assert!(!d.default_autostart());
        assert_eq!(d.kind(), ServiceKind::AppServer);
        assert_eq!(d.default_port(), 8080);
        assert!(d.server_binary().is_none());
        assert!(d.as_database().is_none());
        assert!(!d.needs_init());
        assert_eq!(d.readiness(), ReadinessKind::TcpConnect);
    }

    #[test]
    fn reverb_plan_launch_runs_artisan_reverb_start_in_cwd() {
        let php = std::path::Path::new("/php/bin/php");
        let docroot = std::path::Path::new("/sites/blog");
        let ctx = LaunchContext {
            port: 8081,
            program: php,
            config_path: std::path::Path::new(""),
            datadir: std::path::Path::new(""),
            log_path: std::path::Path::new("/l/reverb.log"),
            geo_env: &[],
            cwd: Some(docroot),
            credentials: None,
            secondary_port: None,
            snapshots_root: std::path::Path::new("/snapshots"),
        };
        let plan = Reverb.plan_launch(&ctx).unwrap();
        assert_eq!(plan.command.get_program(), php.as_os_str());
        let args: Vec<String> = plan
            .command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            vec!["artisan", "reverb:start", "--host=127.0.0.1", "--port=8081"]
        );
        assert_eq!(plan.command.get_current_dir(), Some(docroot));
        assert!(plan.capture_output_to_log);
    }

    #[test]
    fn default_ports_are_unprivileged() {
        for d in reg().iter() {
            assert!(d.default_port() > 1024, "{} port privileged", d.id());
        }
    }

    #[test]
    fn redis_is_cache_and_needs_no_init() {
        let d = reg().get("redis").unwrap();
        assert_eq!(d.kind(), ServiceKind::Cache);
        assert!(!d.needs_init());
        assert_eq!(d.server_binary(), Some("valkey-server"));
        assert!(d.as_database().is_none());
    }

    #[test]
    fn meilisearch_metadata_and_launch_are_safe_for_local_development() {
        let d = reg().get("meilisearch").unwrap();
        assert_eq!(d.kind(), ServiceKind::Search);
        assert_eq!(d.default_port(), 7700);
        assert!(d.default_autostart());
        assert_eq!(d.readiness(), ReadinessKind::MeilisearchHealth);
        let ctx = LaunchContext {
            port: 7701,
            program: std::path::Path::new("/bin/meilisearch"),
            config_path: std::path::Path::new(""),
            datadir: std::path::Path::new("/data/meili"),
            log_path: std::path::Path::new("/logs/meili.log"),
            geo_env: &[],
            cwd: None,
            credentials: None,
            secondary_port: None,
            snapshots_root: std::path::Path::new("/snapshots"),
        };
        let plan = d.plan_launch(&ctx).unwrap();
        let args: Vec<_> = plan
            .command
            .get_args()
            .map(|a| a.to_string_lossy())
            .collect();
        assert_eq!(
            args,
            [
                "--http-addr",
                "127.0.0.1:7701",
                "--db-path",
                "/data/meili",
                "--dump-dir",
                "/data/meili/dumps",
                "--snapshot-dir",
                "/data/meili/snapshots",
                "--env",
                "development",
                "--no-analytics"
            ]
        );
        assert!(plan.capture_output_to_log);
    }

    /// Regression: both dirs default to cwd-relative, and the daemon's cwd is the
    /// read-only `/` on macOS, so neither may be left to Meilisearch's default.
    #[test]
    fn meilisearch_pins_dump_and_snapshot_dirs_under_the_datadir() {
        let ctx = LaunchContext {
            port: 7700,
            program: std::path::Path::new("/bin/meilisearch"),
            config_path: std::path::Path::new(""),
            datadir: std::path::Path::new("/data/meili"),
            log_path: std::path::Path::new("/logs/meili.log"),
            geo_env: &[],
            cwd: None,
            credentials: None,
            secondary_port: None,
            snapshots_root: std::path::Path::new("/snapshots"),
        };
        let plan = reg().get("meilisearch").unwrap().plan_launch(&ctx).unwrap();
        let args: Vec<_> = plan
            .command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();

        for (flag, expected) in [
            ("--dump-dir", "/data/meili/dumps"),
            ("--snapshot-dir", "/data/meili/snapshots"),
        ] {
            let Some(at) = args.iter().position(|a| a == flag) else {
                panic!("{flag} must be passed explicitly")
            };
            assert_eq!(args.get(at + 1).map(String::as_str), Some(expected));
        }
    }

    fn versitygw_ctx(creds: Option<&RootCredentials>) -> LaunchContext<'_> {
        LaunchContext {
            port: 7071,
            program: std::path::Path::new("/bin/versitygw"),
            config_path: std::path::Path::new("/c/versitygw.conf"),
            datadir: std::path::Path::new("/data/versitygw/data"),
            log_path: std::path::Path::new("/logs/versitygw.log"),
            geo_env: &[],
            cwd: None,
            credentials: creds,
            secondary_port: None,
            snapshots_root: std::path::Path::new("/snapshots"),
        }
    }

    fn sample_creds() -> RootCredentials {
        RootCredentials {
            access_key: "yerd_7Kq2XH9PmA".to_owned(),
            secret_key: "Zx9SecretValueThatMustNeverReachArgv0001".to_owned(),
        }
    }

    #[test]
    fn versitygw_metadata() {
        let d = reg().get("versitygw").unwrap();
        assert_eq!(d.id(), "versitygw");
        assert_eq!(d.display_name(), "S3 (versitygw)");
        assert_eq!(d.kind(), ServiceKind::ObjectStorage);
        assert!(matches!(d.multiplicity(), Multiplicity::Single));
        assert!(!d.requires_site());
        assert!(d.default_autostart());
        assert_eq!(d.default_port(), 7070);
        assert!(d.requires_version());
        assert_eq!(d.server_binary(), Some("versitygw"));
        assert_eq!(d.datadir_scope(), DatadirScope::Shared);
        assert_eq!(d.readiness(), ReadinessKind::VersityGwHealth);
        assert_eq!(d.stop_protocol(), StopProtocol::GroupTerm);
        assert!(d.override_capability().is_none());
        assert!(d.as_database().is_none());
        assert!(!d.needs_init());
        assert!(d.uses_root_credentials());
        assert!(d.proxy_path().is_none());
        assert!(!d.uses_unix_socket());
    }

    #[test]
    fn only_versitygw_uses_root_credentials() {
        for d in reg().iter() {
            assert_eq!(
                d.uses_root_credentials(),
                d.id() == "versitygw",
                "{}",
                d.id()
            );
        }
    }

    #[test]
    fn versitygw_launch_pins_loopback_region_health_and_posix_datadir() {
        let creds = sample_creds();
        let plan = VersityGw.plan_launch(&versitygw_ctx(Some(&creds))).unwrap();
        assert_eq!(plan.command.get_program(), "/bin/versitygw");
        let args: Vec<String> = plan
            .command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            [
                "--port",
                "127.0.0.1:7071",
                "--region",
                "us-east-1",
                "--health",
                "/_yerd/health",
                "posix",
                "/data/versitygw/data",
            ]
        );
        assert!(plan.capture_output_to_log);
    }

    #[test]
    fn versitygw_launch_passes_credentials_as_env_only() {
        let creds = sample_creds();
        let plan = VersityGw.plan_launch(&versitygw_ctx(Some(&creds))).unwrap();
        let envs: std::collections::BTreeMap<String, Option<String>> = plan
            .command
            .get_envs()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.map(|v| v.to_string_lossy().into_owned()),
                )
            })
            .collect();
        for removed in [
            "VGW_WEBUI_PORT",
            "VGW_WEBUI_S3_PREFIX",
            "VGW_ADMIN_PORT",
            "VGW_WEBSITE_PORT",
            "VGW_PPROF",
            "VGW_CERT",
            "VGW_KEY",
            "VGW_READ_ONLY",
            "ROOT_ACCESS_KEY_ID",
            "ROOT_SECRET_ACCESS_KEY",
        ] {
            assert_eq!(envs.get(removed), Some(&None), "{removed}");
        }
        assert_eq!(
            envs.get("ROOT_ACCESS_KEY"),
            Some(&Some(creds.access_key.clone()))
        );
        assert_eq!(
            envs.get("ROOT_SECRET_KEY"),
            Some(&Some(creds.secret_key.clone()))
        );
        for arg in plan.command.get_args() {
            let arg = arg.to_string_lossy();
            assert!(!arg.contains(&creds.secret_key), "{arg}");
            assert!(!arg.contains(&creds.access_key), "{arg}");
        }
    }

    #[test]
    fn versitygw_launch_without_credentials_errors() {
        match VersityGw.plan_launch(&versitygw_ctx(None)) {
            Err(ServiceError::Unsupported { service, detail }) => {
                assert_eq!(service, "versitygw");
                assert_eq!(detail, "versitygw needs root credentials");
            }
            Err(other) => panic!("unexpected error {other:?}"),
            Ok(_) => panic!("expected an error without credentials"),
        }
    }

    #[test]
    fn versitygw_health_path_cannot_be_a_bucket() {
        let first = VERSITYGW_HEALTH_PATH.trim_start_matches('/').chars().next();
        assert_eq!(first, Some('_'));
        assert_eq!(S3_REGION, "us-east-1");
    }

    #[test]
    fn sql_engines_are_databases_and_need_init() {
        for id in ["mysql", "mariadb", "postgres"] {
            let d = reg().get(id).unwrap();
            assert_eq!(d.kind(), ServiceKind::Database);
            assert!(d.needs_init(), "{id} should need init");
            assert!(d.as_database().is_some());
        }
    }

    #[test]
    fn init_binary_matches_needs_init() {
        assert_eq!(reg().get("redis").unwrap().init_binary(), None);
        assert_eq!(reg().get("mysql").unwrap().init_binary(), Some("mysqld"));
        assert_eq!(
            reg().get("mariadb").unwrap().init_binary(),
            Some("mariadb-install-db")
        );
        assert_eq!(reg().get("postgres").unwrap().init_binary(), Some("initdb"));
        for d in reg().iter() {
            assert_eq!(d.needs_init(), d.init_binary().is_some(), "{}", d.id());
        }
    }

    #[test]
    fn datadir_scopes_per_engine() {
        assert_eq!(
            reg().get("postgres").unwrap().datadir_scope(),
            DatadirScope::Major
        );
        assert_eq!(
            reg().get("mongodb").unwrap().datadir_scope(),
            DatadirScope::ReleaseLine
        );
        assert_eq!(
            reg().get("meilisearch").unwrap().datadir_scope(),
            DatadirScope::Version
        );
        assert_eq!(
            reg().get("clickhouse").unwrap().datadir_scope(),
            DatadirScope::ReleaseLine
        );
        assert_eq!(
            reg().get("elasticsearch").unwrap().datadir_scope(),
            DatadirScope::Major
        );
        for id in ["redis", "mysql", "mariadb", "versitygw"] {
            assert_eq!(reg().get(id).unwrap().datadir_scope(), DatadirScope::Shared);
        }
    }

    #[test]
    fn mongodb_metadata() {
        let d = reg().get("mongodb").unwrap();
        assert_eq!(d.id(), "mongodb");
        assert_eq!(d.display_name(), "MongoDB");
        assert_eq!(d.kind(), ServiceKind::Document);
        assert!(matches!(d.multiplicity(), Multiplicity::Single));
        assert!(!d.requires_site());
        assert!(d.default_autostart());
        assert_eq!(d.default_port(), 27017);
        assert!(d.requires_version());
        assert_eq!(d.server_binary(), Some("mongod"));
        assert_eq!(d.datadir_scope(), DatadirScope::ReleaseLine);
        assert_eq!(d.readiness(), ReadinessKind::TcpConnect);
        assert_eq!(d.stop_protocol(), StopProtocol::GroupTerm);
        assert_eq!(
            d.client_tools(),
            Some(ClientTools {
                binaries: &["mongosh"],
                defaults: ClientDefaults::Mongosh,
            })
        );
        assert_eq!(d.release_source(), ReleaseSource::MongoDbFeed);
        assert_eq!(
            d.license_notice_id(),
            Some(mongodb::MONGODB_LICENSE_NOTICE_ID)
        );
        assert!(d.init_binary().is_none());
        assert!(!d.needs_init());
        assert!(d.as_database().is_none());
        assert!(d.override_capability().is_none());
        assert!(!d.uses_root_credentials());
        assert!(!d.uses_unix_socket());
        assert!(d.proxy_path().is_none());
        assert!(d
            .render_config(
                27017,
                std::path::Path::new("/d"),
                std::path::Path::new("/s"),
                std::path::Path::new("/l"),
                std::path::Path::new("/i"),
                &[],
                std::path::Path::new("/snapshots")
            )
            .is_none());
    }

    #[test]
    fn mongodb_launch_binds_loopback_with_no_unix_socket() {
        let ctx = LaunchContext {
            port: 27018,
            program: std::path::Path::new("/b/mongod"),
            config_path: std::path::Path::new(""),
            datadir: std::path::Path::new("/d/data-8"),
            log_path: std::path::Path::new("/l/mongodb.log"),
            geo_env: &[],
            cwd: None,
            credentials: None,
            secondary_port: None,
            snapshots_root: std::path::Path::new("/snapshots"),
        };
        let plan = MongoDb.plan_launch(&ctx).unwrap();
        assert_eq!(plan.command.get_program(), "/b/mongod");
        let args: Vec<String> = plan
            .command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            [
                "--dbpath",
                "/d/data-8",
                "--bind_ip",
                "127.0.0.1",
                "--port",
                "27018",
                "--nounixsocket"
            ]
        );
        assert!(plan.capture_output_to_log);
        assert_eq!(MongoDb.stop_protocol(), StopProtocol::GroupTerm);
    }

    #[test]
    fn license_notices_per_engine() {
        for d in reg().iter() {
            let want = match d.id() {
                "mongodb" => Some(mongodb::MONGODB_LICENSE_NOTICE_ID),
                "elasticsearch" => Some(elasticsearch::LICENSE_NOTICE_ID),
                _ => None,
            };
            assert_eq!(d.license_notice_id(), want, "{}", d.id());
        }
    }

    #[test]
    fn only_elasticsearch_uses_es_path_conf() {
        for d in reg().iter() {
            assert_eq!(
                d.uses_es_path_conf(),
                d.id() == "elasticsearch",
                "{}",
                d.id()
            );
        }
    }

    #[test]
    fn only_elasticsearch_refuses_older_versions_on_its_datadir() {
        for d in reg().iter() {
            assert_eq!(
                d.datadir_refuses_older_versions(),
                d.id() == "elasticsearch",
                "{}",
                d.id()
            );
        }
    }

    #[test]
    fn elasticsearch_metadata() {
        let d = reg().get("elasticsearch").unwrap();
        assert_eq!(d.id(), "elasticsearch");
        assert_eq!(d.display_name(), "Elasticsearch");
        assert_eq!(d.kind(), ServiceKind::Search);
        assert!(matches!(d.multiplicity(), Multiplicity::Single));
        assert!(!d.requires_site());
        assert!(d.default_autostart());
        assert_eq!(d.default_port(), 9200);
        assert!(d.default_secondary_port().is_none());
        assert!(d.requires_version());
        assert_eq!(d.server_binary(), Some("elasticsearch"));
        assert_eq!(d.datadir_scope(), DatadirScope::Major);
        assert_eq!(d.readiness(), ReadinessKind::ElasticsearchRoot);
        assert_eq!(d.stop_protocol(), StopProtocol::GroupTerm);
        assert_eq!(d.release_source(), ReleaseSource::ElasticArtifacts);
        assert_eq!(
            d.license_notice_id(),
            Some("common-elasticsearch-license-notice")
        );
        assert!(d.uses_es_path_conf());
        assert_eq!(
            d.override_capability(),
            Some(OverrideDialect::ElasticsearchYml)
        );
        assert!(d.client_tools().is_none());
        assert!(d.init_binary().is_none());
        assert!(d.as_database().is_none());
        assert!(!d.uses_root_credentials());
        assert!(!d.uses_unix_socket());
        assert!(d.proxy_path().is_none());
        let yml = d
            .render_config(
                9201,
                std::path::Path::new("/d/data-9"),
                std::path::Path::new("/s"),
                std::path::Path::new("/st/elasticsearch.log"),
                std::path::Path::new("/i"),
                &[],
                std::path::Path::new("/snapshots"),
            )
            .unwrap();
        assert!(yml.contains("http.port: 9201\n"), "{yml}");
        assert!(yml.contains("path.data: \"/d/data-9\"\n"), "{yml}");
        assert!(yml.contains("path.logs: \"/st/logs\"\n"), "{yml}");
    }

    #[test]
    fn elasticsearch_launch_sets_conf_and_tmp_and_strips_java_env() {
        let ctx = LaunchContext {
            port: 9200,
            program: std::path::Path::new("/b/elasticsearch"),
            config_path: std::path::Path::new("/st/config/elasticsearch.yml"),
            datadir: std::path::Path::new("/d/data-9"),
            log_path: std::path::Path::new("/st/elasticsearch.log"),
            geo_env: &[],
            cwd: None,
            credentials: None,
            secondary_port: None,
            snapshots_root: std::path::Path::new("/snapshots"),
        };
        let plan = Elasticsearch.plan_launch(&ctx).unwrap();
        assert_eq!(plan.command.get_program(), "/b/elasticsearch");
        assert_eq!(plan.command.get_args().count(), 0);
        let env: std::collections::BTreeMap<String, Option<String>> = plan
            .command
            .get_envs()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.map(|v| v.to_string_lossy().into_owned()),
                )
            })
            .collect();
        assert_eq!(
            env.get("ES_PATH_CONF"),
            Some(&Some("/st/config".to_owned()))
        );
        assert_eq!(env.get("ES_TMPDIR"), Some(&Some("/st/tmp".to_owned())));
        for key in ["ES_JAVA_HOME", "ES_JAVA_OPTS", "CLI_JAVA_OPTS"] {
            assert_eq!(env.get(key), Some(&None), "{key}");
        }
        assert!(plan.capture_output_to_log);

        let rootless = LaunchContext {
            config_path: std::path::Path::new(""),
            ..ctx
        };
        assert!(matches!(
            Elasticsearch.plan_launch(&rootless),
            Err(ServiceError::Unsupported { .. })
        ));
    }

    #[test]
    fn release_sources_per_engine() {
        for d in reg().iter() {
            let want = match d.id() {
                "mongodb" => ReleaseSource::MongoDbFeed,
                "clickhouse" => ReleaseSource::ClickHouseReleases,
                "elasticsearch" => ReleaseSource::ElasticArtifacts,
                _ => ReleaseSource::YerdListing,
            };
            assert_eq!(d.release_source(), want, "{}", d.id());
        }
    }

    #[test]
    fn only_postgres_injects_geo_data() {
        assert!(reg().get("postgres").unwrap().injects_geo_data());
        for id in ["redis", "mysql", "mariadb"] {
            assert!(!reg().get(id).unwrap().injects_geo_data());
        }
    }

    #[test]
    fn only_postgres_preloads_bundled_extensions() {
        assert!(reg().get("postgres").unwrap().preloads_bundled_extensions());
        for id in ["redis", "mysql", "mariadb"] {
            assert!(!reg().get(id).unwrap().preloads_bundled_extensions());
        }
    }

    #[test]
    fn plan_launch_redis_passes_only_the_config_path() {
        let program = std::path::Path::new("/b/valkey-server");
        let config = std::path::Path::new("/c/redis.conf");
        let datadir = std::path::Path::new("/d");
        let log = std::path::Path::new("/l/redis.log");
        let ctx = LaunchContext {
            port: 6379,
            program,
            config_path: config,
            datadir,
            log_path: log,
            geo_env: &[],
            cwd: None,
            credentials: None,
            secondary_port: None,
            snapshots_root: std::path::Path::new("/snapshots"),
        };
        let plan = Redis.plan_launch(&ctx).unwrap();
        assert_eq!(plan.command.get_program(), program.as_os_str());
        let args: Vec<_> = plan.command.get_args().collect();
        assert_eq!(args, vec![config.as_os_str()]);
        assert!(plan.capture_output_to_log);
        assert_eq!(Redis.stop_protocol(), StopProtocol::GroupTerm);
    }

    /// Every override-capable engine must capture its stdio: an invalid
    /// directive is reported while the option file is still being parsed, so
    /// the instance log is the only place a start failure can be attributed
    /// from.
    #[test]
    fn override_capable_engines_capture_output_to_the_instance_log() {
        let ctx = LaunchContext {
            port: 3306,
            program: std::path::Path::new("/b/server"),
            config_path: std::path::Path::new("/c/service.conf"),
            datadir: std::path::Path::new("/d"),
            log_path: std::path::Path::new("/l/service.log"),
            geo_env: &[],
            cwd: None,
            credentials: None,
            secondary_port: None,
            snapshots_root: std::path::Path::new("/snapshots"),
        };
        for id in ["redis", "mysql", "mariadb", "postgres"] {
            let def = reg().get(id).unwrap();
            assert!(def.override_capability().is_some(), "{id} capability");
            assert!(
                def.plan_launch(&ctx).unwrap().capture_output_to_log,
                "{id} must capture output"
            );
        }
    }

    #[test]
    fn plan_launch_mysql_passes_defaults_file_first() {
        let ctx = LaunchContext {
            port: 3306,
            program: std::path::Path::new("/b/mysqld"),
            config_path: std::path::Path::new("/c/my.cnf"),
            datadir: std::path::Path::new("/d"),
            log_path: std::path::Path::new("/l/mysql.log"),
            geo_env: &[],
            cwd: None,
            credentials: None,
            secondary_port: None,
            snapshots_root: std::path::Path::new("/snapshots"),
        };
        let plan = MySql.plan_launch(&ctx).unwrap();
        let args: Vec<_> = plan
            .command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args.len(), 1);
        assert!(args[0].starts_with("--defaults-file="), "got: {args:?}");
        assert!(args[0].contains("my.cnf"));
    }

    #[test]
    fn plan_launch_postgres_sets_datadir_and_captures_output() {
        let ctx = LaunchContext {
            port: 5432,
            program: std::path::Path::new("/b/postgres"),
            config_path: std::path::Path::new("/c/postgresql.conf"),
            datadir: std::path::Path::new("/d/data-16"),
            log_path: std::path::Path::new("/l/pg.log"),
            geo_env: &[],
            cwd: None,
            credentials: None,
            secondary_port: None,
            snapshots_root: std::path::Path::new("/snapshots"),
        };
        let plan = Postgres.plan_launch(&ctx).unwrap();
        let args: Vec<_> = plan
            .command
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args[0], "-D");
        assert_eq!(args[1], "/d/data-16");
        assert_eq!(args[2], "-c");
        assert!(args[3].starts_with("config_file="));
        assert!(plan.capture_output_to_log);
        assert_eq!(Postgres.stop_protocol(), StopProtocol::MasterInterrupt);
    }

    #[test]
    fn plan_launch_layers_geo_env() {
        let env = vec![
            (OsString::from("PROJ_DATA"), OsString::from("/i/share/proj")),
            (OsString::from("GDAL_DATA"), OsString::from("/i/share/gdal")),
        ];
        let ctx = LaunchContext {
            port: 5432,
            program: std::path::Path::new("/b/postgres"),
            config_path: std::path::Path::new("/c/postgresql.conf"),
            datadir: std::path::Path::new("/d"),
            log_path: std::path::Path::new("/l/pg.log"),
            geo_env: &env,
            cwd: None,
            credentials: None,
            secondary_port: None,
            snapshots_root: std::path::Path::new("/snapshots"),
        };
        let plan = Postgres.plan_launch(&ctx).unwrap();
        let got: std::collections::BTreeMap<_, _> = plan
            .command
            .get_envs()
            .filter_map(|(k, v)| v.map(|v| (k.to_owned(), v.to_owned())))
            .collect();
        assert_eq!(
            got.get(std::ffi::OsStr::new("PROJ_DATA"))
                .map(std::ffi::OsString::as_os_str),
            Some(std::ffi::OsStr::new("/i/share/proj"))
        );
    }

    #[test]
    fn init_args_and_is_initialized_match_engine_layout() {
        let staging = std::path::Path::new("/x/staging");
        let mysql = reg().get("mysql").unwrap();
        let m_args: Vec<String> = mysql
            .init_args(staging)
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            m_args,
            vec![
                "--no-defaults",
                "--initialize-insecure",
                "--datadir=/x/staging"
            ]
        );

        let maria = reg().get("mariadb").unwrap();
        let ma_args: Vec<String> = maria
            .init_args(staging)
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(ma_args[0], "--no-defaults");
        assert_eq!(ma_args[1], "--basedir=.");

        let pg = reg().get("postgres").unwrap();
        let pg_args: Vec<String> = pg
            .init_args(staging)
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(pg_args[0], "-D");
        assert_eq!(pg_args[1], "/x/staging");

        assert!(reg().get("redis").unwrap().init_args(staging).is_empty());
    }

    #[test]
    fn render_config_embeds_port_for_config_backed_engines() {
        let datadir = std::path::Path::new("/d");
        let socket = std::path::Path::new("/s/x.sock");
        let log = std::path::Path::new("/l/x.log");
        let init = std::path::Path::new("/i/x-init.sql");
        let snaps = std::path::Path::new("/snapshots");
        for id in ["redis", "mysql", "mariadb", "postgres"] {
            let d = reg().get(id).unwrap();
            let rendered = d
                .render_config(6543, datadir, socket, log, init, &[], snaps)
                .unwrap();
            assert!(rendered.contains("6543"), "{id} config missing port");
        }
    }

    /// The capability must track "has a config file" exactly: an engine with no
    /// rendered config has nowhere to include a sidecar from, and one with a
    /// config that declared no capability would silently drop the user's
    /// overrides.
    #[test]
    fn override_capability_is_some_exactly_for_the_config_backed_types() {
        let capable = [
            "redis",
            "mysql",
            "mariadb",
            "postgres",
            "clickhouse",
            "elasticsearch",
        ];
        let datadir = std::path::Path::new("/d");
        let socket = std::path::Path::new("/s/x.sock");
        let log = std::path::Path::new("/l/x.log");
        let init = std::path::Path::new("/i/x-init.sql");
        let snaps = std::path::Path::new("/snapshots");
        for d in reg().iter() {
            let want = capable.contains(&d.id());
            assert_eq!(d.override_capability().is_some(), want, "{}", d.id());
            assert_eq!(
                d.render_config(6543, datadir, socket, log, init, &[], snaps)
                    .is_some(),
                want,
                "{}",
                d.id()
            );
        }
    }

    #[test]
    fn override_capability_reports_each_engine_dialect() {
        let cases = [
            ("mysql", OverrideDialect::MyCnf),
            ("mariadb", OverrideDialect::MyCnf),
            ("postgres", OverrideDialect::PostgresConf),
            ("redis", OverrideDialect::RedisConf),
            ("clickhouse", OverrideDialect::ClickHouseXml),
            ("elasticsearch", OverrideDialect::ElasticsearchYml),
        ];
        for (id, dialect) in cases {
            assert_eq!(
                reg().get(id).unwrap().override_capability(),
                Some(dialect),
                "{id}"
            );
        }
        assert!(reg().get("reverb").unwrap().override_capability().is_none());
    }
}
