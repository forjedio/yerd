//! Service supervision wiring: the daemon's `ServiceManager` type, the IPC
//! handlers for the service requests, the `StatusReport.services` builder, and
//! background auto-start.
//!
//! Instances are keyed by their *wire id*: a bare type id (`"redis"`) for a
//! single-instance engine, or `"{type}:{site}"` (`"reverb:blog"`) for a per-site
//! app server. All per-type behaviour is dispatched through the
//! [`ServiceRegistry`]; the manager never sees a closed enum.
//!
//! Lock discipline mirrors the PHP path: the slow `ensure`/download work runs
//! **without** the config lock held, and the config lock and the
//! service-manager lock are never held simultaneously across an `.await`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use yerd_config::{Config, ServiceInstance};
use yerd_core::{service_directives, Language};
use yerd_i18n::tr;
use yerd_ipc::{
    AddableServiceType, ErrorCode, Request, Response, ServiceAvailability, ServiceRunState,
    ServiceStatus,
};
use yerd_platform::{ActivePortBinder, PlatformDirs, PortBinder};
use yerd_services::mongodb::MongoHost;
use yerd_services::{
    available_versions, candidate_ports, credentials, current_os_arch, latest_patches, listing_url,
    newer_patch, version as svc_version, Multiplicity, ReleaseSource, ServiceDefinition,
    ServiceError, ServiceManager, ServiceProbes, ServiceRegistry, ServiceRunState as MgrRunState,
    ServiceVersion,
};
use yerd_supervise::{Downloader, SystemClock, TokioProcessSpawner};

use crate::clickhouse_install::FeedError;
use crate::service_install;
use crate::state::DaemonState;

/// Concrete `ServiceManager` shape the daemon uses.
pub type DaemonServiceManager = ServiceManager<TokioProcessSpawner, SystemClock, ServiceProbes>;

/// Build the daemon's service manager.
#[must_use]
pub fn new_manager(dirs: yerd_platform::PlatformDirs) -> DaemonServiceManager {
    ServiceManager::new(
        TokioProcessSpawner,
        SystemClock,
        ServiceProbes::new(),
        dirs,
        yerd_platform::ActivePortBinder::new(),
    )
}

/// The built-in service-type registry (cheap - a `Vec` of five `Arc`s).
pub(crate) fn registry() -> ServiceRegistry {
    ServiceRegistry::builtin()
}

/// Split an instance wire id into `(type_id, site)`.
pub(crate) fn parse_wire_id(id: &str) -> (String, Option<String>) {
    match id.split_once(':') {
        Some((ty, site)) => (ty.to_owned(), Some(site.to_owned())),
        None => (id.to_owned(), None),
    }
}

/// Format an instance wire id from a type id and optional site.
pub(crate) fn wire_id(type_id: &str, site: Option<&str>) -> String {
    match site {
        Some(s) => format!("{type_id}:{s}"),
        None => type_id.to_owned(),
    }
}

/// Whether a site suffix is a safe DNS-style label: non-empty, <= 63 bytes, no
/// leading/trailing `-`, only `[a-z0-9-]`. Guards against a wire id whose site
/// component carries `..` or a path separator into a derived file path.
fn valid_site_label(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 63
        && !s.starts_with('-')
        && !s.ends_with('-')
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Whether `wire_id` is a well-formed instance id: a known type, and (for a
/// per-site id) a valid site label. Used to reject a malicious or malformed id
/// before it reaches a filesystem path.
fn valid_instance_id(wire_id: &str) -> bool {
    let (type_id, site) = parse_wire_id(wire_id);
    registry().get(&type_id).is_some() && site.as_deref().map_or(true, valid_site_label)
}

// ── handlers ────────────────────────────────────────────────────────────────

/// `list services` - one row per single-instance type plus one per configured
/// per-site instance.
pub async fn list_services(state: &DaemonState) -> Response {
    Response::Services {
        services: service_statuses(state).await,
    }
}

/// How long a listing waits for `MongoDB`'s downloads feed before giving up on
/// it, so a slow `MongoDB` host never stalls the whole services listing.
const MONGODB_FEED_TIMEOUT: Duration = Duration::from_secs(10);

/// How long a listing waits for `ClickHouse`'s releases before falling back to
/// the stale cache or giving up on it. The refill itself keeps running and
/// fills the cache for the next call.
pub(crate) const CLICKHOUSE_FEED_TIMEOUT: Duration = Duration::from_secs(10);

/// How long a listing waits for Elastic's version API and downloadability
/// probes before giving up on them, so a slow Elastic host never stalls the
/// whole services listing.
pub(crate) const ELASTICSEARCH_FEED_TIMEOUT: Duration = Duration::from_secs(10);

/// `available services` - installable vs installed versions per *versioned*
/// engine (version-less app servers are excluded; they have no download).
///
/// Yerd's listing, `MongoDB`'s feed, `ClickHouse`'s releases and Elastic's
/// downloads are fetched concurrently, and any failing only empties its own
/// engines' versions (logged). The response is an error only when all four
/// fail, so an offline CLI still says why.
pub async fn available_services(state: &DaemonState, dl: &Arc<dyn Downloader>) -> Response {
    available_services_for(state, dl, mongo_host(), elastic_host()).await
}

/// [`available_services`] with the `MongoDB` and Elasticsearch hosts given, so
/// tests don't read the machine's `os-release` or architecture.
async fn available_services_for(
    state: &DaemonState,
    dl: &Arc<dyn Downloader>,
    mongo_host: Result<MongoHost, String>,
    elastic_host: ElasticHost,
) -> Response {
    let lang = state.lang();
    let (os, arch) = match current_os_arch() {
        Ok(p) => p,
        Err(e) => return service_error_response(&e),
    };
    let (listing, mongodb, clickhouse, elastic) = tokio::join!(
        fetch_listing(lang, dl.as_ref()),
        mongodb_feed_versions(lang, dl.as_ref(), mongo_host, MONGODB_FEED_TIMEOUT),
        clickhouse_feed_versions(state, dl, CLICKHOUSE_FEED_TIMEOUT),
        elasticsearch_feed_versions(lang, dl.as_ref(), elastic_host, ELASTICSEARCH_FEED_TIMEOUT)
    );
    if let (Err(listing_err), Err(mongodb_err), Err(clickhouse_err), Err(elastic_err)) =
        (&listing, &mongodb, &clickhouse, &elastic)
    {
        return Response::Error {
            code: ErrorCode::Internal,
            message: format!("{listing_err}; {mongodb_err}; {clickhouse_err}; {elastic_err}"),
        };
    }
    let listing = listing_or_empty(listing);
    let mongodb = mongodb_or_empty(mongodb);
    let clickhouse = clickhouse_or_empty(clickhouse);
    let elasticsearch = elasticsearch_or_empty(elastic);
    let reg = registry();
    let services = reg
        .iter()
        .filter(|d| d.requires_version())
        .map(|d| {
            let available = listed_versions(
                d.as_ref(),
                &listing,
                os,
                arch,
                &mongodb,
                &clickhouse,
                &elasticsearch,
            );
            ServiceAvailability {
                service: d.id().to_string(),
                latest: latest_labels(d.as_ref(), &available),
                available,
                installed: installed_versions(d.id(), &state.dirs)
                    .iter()
                    .map(ToString::to_string)
                    .collect(),
            }
        })
        .collect();
    Response::AvailableServices { services }
}

/// Every published version label of `type_id` for this platform, ascending.
///
/// # Errors
/// A message when the platform is unsupported or the listing is unreachable.
pub(crate) async fn available_labels(
    state: &DaemonState,
    type_id: &str,
    dl: &Arc<dyn Downloader>,
) -> Result<Vec<String>, String> {
    available_labels_for(state, type_id, dl, mongo_host(), elastic_host()).await
}

/// [`available_labels`] with the `MongoDB` and Elasticsearch hosts given.
async fn available_labels_for(
    state: &DaemonState,
    type_id: &str,
    dl: &Arc<dyn Downloader>,
    mongo_host: Result<MongoHost, String>,
    elastic_host: ElasticHost,
) -> Result<Vec<String>, String> {
    let lang = state.lang();
    match registry().get(type_id).map(|d| d.release_source()) {
        Some(ReleaseSource::MongoDbFeed) => {
            return mongodb_feed_versions(lang, dl.as_ref(), mongo_host, MONGODB_FEED_TIMEOUT)
                .await;
        }
        Some(ReleaseSource::ClickHouseReleases) => {
            return clickhouse_feed_versions(state, dl, CLICKHOUSE_FEED_TIMEOUT).await;
        }
        Some(ReleaseSource::ElasticArtifacts) => {
            return elasticsearch_feed_versions(
                lang,
                dl.as_ref(),
                elastic_host,
                ELASTICSEARCH_FEED_TIMEOUT,
            )
            .await;
        }
        Some(ReleaseSource::YerdListing) | None => {}
    }
    let (os, arch) = current_os_arch().map_err(|e| e.to_string())?;
    let listing = fetch_listing(lang, dl.as_ref()).await?;
    Ok(available_versions(&listing, type_id, os, arch)
        .iter()
        .map(ToString::to_string)
        .collect())
}

/// `addable-service-types` - the "Add Service" dialog catalog: per-type
/// multiplicity, install state, versions, and a suggested next-free port.
pub async fn addable_service_types(state: &DaemonState, dl: &Arc<dyn Downloader>) -> Response {
    addable_service_types_for(state, dl, mongo_host(), elastic_host()).await
}

/// [`addable_service_types`] with the `MongoDB` and Elasticsearch hosts given.
async fn addable_service_types_for(
    state: &DaemonState,
    dl: &Arc<dyn Downloader>,
    mongo_host: Result<MongoHost, String>,
    elastic_host: ElasticHost,
) -> Response {
    let lang = state.lang();
    let (listing, mongodb, clickhouse, elasticsearch) = match current_os_arch() {
        Ok(_) => {
            let (listing, mongodb, clickhouse, elastic) = tokio::join!(
                fetch_listing(lang, dl.as_ref()),
                mongodb_feed_versions(lang, dl.as_ref(), mongo_host, MONGODB_FEED_TIMEOUT),
                clickhouse_feed_versions(state, dl, CLICKHOUSE_FEED_TIMEOUT),
                elasticsearch_feed_versions(
                    lang,
                    dl.as_ref(),
                    elastic_host,
                    ELASTICSEARCH_FEED_TIMEOUT
                )
            );
            (
                listing_or_empty(listing),
                mongodb_or_empty(mongodb),
                clickhouse_or_empty(clickhouse),
                elasticsearch_or_empty(elastic),
            )
        }
        Err(_) => (String::new(), Vec::new(), Vec::new(), Vec::new()),
    };
    let (os, arch) =
        current_os_arch().unwrap_or((yerd_services::Os::Linux, yerd_services::Arch::X86_64));

    let reserved = {
        let cfg = state.config.lock().await;
        reserved_ports(&cfg)
    };

    let reg = registry();
    let types = reg
        .iter()
        .map(|d| {
            let available_versions: Vec<String> = if d.requires_version() {
                listed_versions(
                    d.as_ref(),
                    &listing,
                    os,
                    arch,
                    &mongodb,
                    &clickhouse,
                    &elasticsearch,
                )
            } else {
                Vec::new()
            };
            let already_installed = matches!(d.multiplicity(), Multiplicity::Single)
                && !installed_versions(d.id(), &state.dirs).is_empty();
            let suggested_port =
                pick_free_port(d.default_port(), &reserved).unwrap_or(d.default_port());
            AddableServiceType {
                type_id: d.id().to_string(),
                display_name: d.display_name().to_string(),
                multiplicity: match d.multiplicity() {
                    Multiplicity::Single => "single".to_string(),
                    Multiplicity::PerSite => "per_site".to_string(),
                },
                requires_site: d.requires_site(),
                requires_version: d.requires_version(),
                already_installed,
                default_port: d.default_port(),
                suggested_port,
                license_notice: d.license_notice_id().map(|id| yerd_i18n::tr(lang, id, &[])),
                latest_versions: latest_labels(d.as_ref(), &available_versions),
                available_versions,
            }
        })
        .collect();
    Response::AddableServices { types }
}

/// Yerd's `services.json`, or a message naming the distribution as unreachable.
async fn fetch_listing(lang: Language, dl: &dyn Downloader) -> Result<String, String> {
    dl.download(&listing_url())
        .await
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|e| {
            tr!(
                lang,
                "daemon-services-listing-unreachable",
                error = e.to_string()
            )
        })
}

fn listing_or_empty(listing: Result<String, String>) -> String {
    listing.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "couldn't list Yerd-hosted service versions");
        String::new()
    })
}

fn mongodb_or_empty(versions: Result<Vec<String>, String>) -> Vec<String> {
    versions.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "couldn't list MongoDB versions");
        Vec::new()
    })
}

fn clickhouse_or_empty(versions: Result<Vec<String>, String>) -> Vec<String> {
    versions.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "couldn't list ClickHouse versions");
        Vec::new()
    })
}

fn elasticsearch_or_empty(versions: Result<Vec<String>, String>) -> Vec<String> {
    versions.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "couldn't list Elasticsearch versions");
        Vec::new()
    })
}

/// The host Elastic's builds are chosen for: `(os, arch)`, or why it can't be
/// read.
type ElasticHost = Result<(yerd_services::Os, yerd_services::Arch), String>;

/// This machine's [`ElasticHost`].
fn elastic_host() -> ElasticHost {
    current_os_arch().map_err(|e| e.to_string())
}

/// Elasticsearch's offered version labels for `host`, waiting at most
/// `timeout` for Elastic's version API and probes. An unsupported host (an
/// Intel Mac) is reported as itself; any other failure says Elastic's
/// downloads couldn't be reached or did not answer in time.
async fn elasticsearch_feed_versions(
    lang: Language,
    dl: &dyn Downloader,
    host: ElasticHost,
    timeout: Duration,
) -> Result<Vec<String>, String> {
    let host = host?;
    match tokio::time::timeout(timeout, crate::elasticsearch_install::available(dl, host)).await {
        Ok(Ok(versions)) => Ok(versions.iter().map(ToString::to_string).collect()),
        Ok(Err(e @ ServiceError::UnsupportedPlatform { .. })) => Err(e.to_string()),
        Ok(Err(e)) => Err(tr!(
            lang,
            "daemon-services-elasticsearch-feed-unreachable",
            error = e.to_string()
        )),
        Err(_) => Err(tr!(
            lang,
            "daemon-services-elasticsearch-feed-timeout",
            seconds = timeout.as_secs().to_string()
        )),
    }
}

/// `ClickHouse`'s offered version labels for this host, waiting at most
/// `timeout` for a refill (the shared cache answers at once while fresh). The
/// message says whether GitHub rate-limited the request, could not be reached
/// or did not answer in time.
async fn clickhouse_feed_versions(
    state: &DaemonState,
    dl: &Arc<dyn Downloader>,
    timeout: Duration,
) -> Result<Vec<String>, String> {
    let lang = state.lang();
    crate::clickhouse_install::available(
        Arc::clone(&state.clickhouse_feed),
        Arc::clone(dl),
        tokio::time::Instant::now().into_std(),
        timeout,
    )
    .await
    .map(|versions| versions.iter().map(ToString::to_string).collect())
    .map_err(|e| match e {
        FeedError::RateLimited => tr!(lang, "daemon-services-clickhouse-feed-rate-limited"),
        FeedError::Unreachable(error) => {
            tr!(
                lang,
                "daemon-services-clickhouse-feed-unreachable",
                error = error
            )
        }
        FeedError::Timeout => tr!(
            lang,
            "daemon-services-clickhouse-feed-timeout",
            seconds = timeout.as_secs().to_string()
        ),
    })
}

/// `MongoDB`'s installable version labels for this host, waiting at most
/// `timeout` for its feed. The message says whether the platform is
/// unsupported or the feed couldn't be reached.
async fn mongodb_feed_versions(
    lang: Language,
    dl: &dyn Downloader,
    host: Result<MongoHost, String>,
    timeout: Duration,
) -> Result<Vec<String>, String> {
    let host = host?;
    match tokio::time::timeout(timeout, crate::mongodb_install::available(dl, &host)).await {
        Ok(Ok(versions)) => Ok(versions.iter().map(ToString::to_string).collect()),
        Ok(Err(e)) => Err(tr!(
            lang,
            "daemon-services-mongodb-feed-unreachable",
            error = e.to_string()
        )),
        Err(_) => Err(tr!(
            lang,
            "daemon-services-mongodb-feed-timeout",
            seconds = timeout.as_secs().to_string()
        )),
    }
}

/// This machine's `MongoDB` build host, or why it has none.
fn mongo_host() -> Result<MongoHost, String> {
    crate::mongodb_install::host().map_err(|e| e.to_string())
}

/// The installable version labels of `def`: from its own release source.
fn listed_versions(
    def: &dyn ServiceDefinition,
    listing: &str,
    os: yerd_services::Os,
    arch: yerd_services::Arch,
    mongodb: &[String],
    clickhouse: &[String],
    elasticsearch: &[String],
) -> Vec<String> {
    match def.release_source() {
        ReleaseSource::YerdListing => available_versions(listing, def.id(), os, arch)
            .iter()
            .map(ToString::to_string)
            .collect(),
        ReleaseSource::MongoDbFeed => mongodb.to_vec(),
        ReleaseSource::ClickHouseReleases => clickhouse.to_vec(),
        ReleaseSource::ElasticArtifacts => elasticsearch.to_vec(),
    }
}

/// The newest label of each patch line and variant in `labels`, per `def`'s datadir scope.
fn latest_labels(def: &dyn ServiceDefinition, labels: &[String]) -> Vec<String> {
    let parsed: Vec<ServiceVersion> = labels
        .iter()
        .filter_map(|l| l.parse::<ServiceVersion>().ok())
        .collect();
    latest_patches(def.datadir_scope(), &parsed)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// `install service <svc> <version>` - download + unpack (no config lock held),
/// then start it. Only valid for a versioned single-instance engine.
pub async fn install_service(
    service_id: &str,
    version: &str,
    state: &DaemonState,
    dl: &dyn Downloader,
) -> Response {
    let lang = state.lang();
    let reg = registry();
    let Some(def) = reg.get(service_id) else {
        return unknown_service(lang, service_id);
    };
    if !def.requires_version() {
        return err(
            ErrorCode::InvalidPath,
            &tr!(
                lang,
                "daemon-services-not-versioned",
                id = format!("{service_id:?}")
            ),
        );
    }
    let version: ServiceVersion = match version.parse() {
        Ok(v) => v,
        Err(e) => return service_error_response(&e),
    };
    if let Err(e) =
        service_install::install(def.id(), def.server_binary(), &version, &state.dirs, dl).await
    {
        return service_error_response(&e);
    }

    let (port, secondary, overrides) = {
        let cfg = state.config.lock().await;
        let inst = cfg.services.instances.get(def.id());
        (
            inst.and_then(|i| i.port).unwrap_or(def.default_port()),
            secondary_port_of(&*def, inst),
            inst.map(|i| i.overrides.clone()).unwrap_or_default(),
        )
    };
    match ensure_and_persist(
        state,
        &def,
        def.id(),
        Some(version),
        port,
        secondary,
        None,
        None,
        overrides,
    )
    .await
    {
        Ok(()) => Response::Ok,
        Err(resp) => resp,
    }
}

/// Ensure the `wire_id` instance is running, then persist it. Shared by the
/// install/start handlers and by any in-daemon caller that installs+starts a
/// service inline (e.g. the WordPress create-site job's DB provisioning).
///
/// `secondary_port` is the instance's effective second port (see
/// [`secondary_port_of`]), persisted beside `port` when the type has one.
///
/// `overrides` is the instance's stored override map, which the manager renders
/// to the service's sidecar config on every start. The persist closure never
/// touches it: a start reports where the instance runs, it does not restate what
/// the user configured.
///
/// Worktree database records are cleared before the start when `version` keeps
/// its databases in another folder (see [`leave_old_data`]).
#[allow(clippy::too_many_arguments)]
pub(crate) async fn ensure_and_persist(
    state: &DaemonState,
    def: &Arc<dyn ServiceDefinition>,
    wire: &str,
    version: Option<ServiceVersion>,
    port: u16,
    secondary_port: Option<u16>,
    program_override: Option<PathBuf>,
    cwd: Option<PathBuf>,
    overrides: BTreeMap<String, String>,
) -> Result<(), Response> {
    let _leaving = match &version {
        Some(version) => leave_old_data(state, &**def, version).await?,
        None => None,
    };
    {
        let mut mgr = state.service_manager.lock().await;
        mgr.ensure(
            Arc::clone(def),
            wire,
            version.clone(),
            port,
            secondary_port,
            program_override,
            cwd,
            overrides,
        )
        .await
        .map_err(|e| start_failure_response(state.lang(), def, wire, &e, &state.dirs))?;
    }
    let (type_id, site) = parse_wire_id(wire);
    let vstr = version.as_ref().map(ToString::to_string);
    persist_instance(state, wire, |inst| {
        record_started(inst, vstr, port, secondary_port, site);
        let _ = &type_id;
    })
    .await
    .map(|_| ())
}

/// Record a started instance's version, port and site. The secondary port it
/// started on is kept only when none is stored: one stored meanwhile (a
/// `set_service_port` during the start) is the user's newer choice.
fn record_started(
    inst: &mut ServiceInstance,
    version: Option<String>,
    port: u16,
    secondary_port: Option<u16>,
    site: Option<String>,
) {
    inst.version = version;
    inst.port = Some(port);
    if inst.secondary_port.is_none() {
        inst.secondary_port = secondary_port;
    }
    inst.site = site;
}

/// Clears the worktree database records of `def` before it starts on `new`, when
/// that version keeps its databases in another folder than the one in use. From
/// then on a database there is never taken for one of Yerd's, even if the start
/// or a later save fails. Fails, and the engine must then be left as it is, when
/// the records cannot be cleared or a database operation is running. No other
/// can start while the returned guard is held.
async fn leave_old_data(
    state: &DaemonState,
    def: &dyn ServiceDefinition,
    new: &ServiceVersion,
) -> Result<Option<crate::db_admin::DbOpGuard>, Response> {
    if def.as_database().is_none() {
        return Ok(None);
    }
    let running = {
        let mut mgr = state.service_manager.lock().await;
        let mut snapshots = mgr.snapshots().into_iter();
        snapshots
            .find(|s| s.service == def.id() && s.state == MgrRunState::Running)
            .and_then(|s| s.version)
    };
    let configured = {
        let cfg = state.config.lock().await;
        let inst = cfg.services.instances.get(def.id());
        inst.and_then(|i| i.version.as_ref()?.parse().ok())
    };
    let others = || {
        installed_versions(def.id(), &state.dirs)
            .into_iter()
            .rfind(|v| v != new)
    };
    let Some(current) = running.or(configured).or_else(others) else {
        return Ok(None);
    };
    if shares_data(def.datadir_scope(), &current, new) {
        return Ok(None);
    }
    disown_databases(state, def).await.map(Some)
}

/// Clears the worktree database records of `def` and saves that, before its
/// data is left or deleted. Fails when they cannot be cleared or a database
/// operation is running. No other can start while the returned guard is held.
async fn disown_databases(
    state: &DaemonState,
    def: &dyn ServiceDefinition,
) -> Result<crate::db_admin::DbOpGuard, Response> {
    let guard = state.db_ops.try_acquire_service(def.id()).ok_or_else(|| {
        err(
            ErrorCode::AlreadyExists,
            &tr!(state.lang(), "daemon-db-busy", name = def.display_name()),
        )
    })?;
    crate::db_clone::forget_service(state, def.id())
        .await
        .map_err(|message| err(ErrorCode::Internal, &message))?;
    Ok(guard)
}

/// Whether two versions of an engine keep their databases in the same folder.
fn shares_data(scope: yerd_services::DatadirScope, a: &ServiceVersion, b: &ServiceVersion) -> bool {
    a == b || !svc_version::versions_sharing_datadir(scope, a, std::slice::from_ref(b)).is_empty()
}

/// `change-version <svc> <new>` - switch a versioned engine's installed version.
/// When the new one keeps its databases in another folder, the worktree database
/// records are cleared before it starts, and stay cleared if it then fails to.
pub async fn change_service_version(
    service_id: &str,
    version: &str,
    state: &DaemonState,
    dl: &dyn Downloader,
) -> Response {
    let lang = state.lang();
    let reg = registry();
    let Some(def) = reg.get(service_id) else {
        return unknown_service(lang, service_id);
    };
    if !def.requires_version() {
        return err(
            ErrorCode::InvalidPath,
            &tr!(
                lang,
                "daemon-services-no-versions",
                id = format!("{service_id:?}")
            ),
        );
    }
    let new_version: ServiceVersion = match version.parse() {
        Ok(v) => v,
        Err(e) => return service_error_response(&e),
    };
    if let Some(refused) = downgrade_refusal(state, &*def, &new_version).await {
        return refused;
    }

    let superseded: Vec<ServiceVersion> = installed_versions(def.id(), &state.dirs)
        .into_iter()
        .filter(|v| v != &new_version)
        .collect();

    if let Err(e) =
        service_install::install(def.id(), def.server_binary(), &new_version, &state.dirs, dl).await
    {
        return service_error_response(&e);
    }

    let (port, secondary, overrides) = {
        let cfg = state.config.lock().await;
        let inst = cfg.services.instances.get(def.id());
        (
            inst.and_then(|i| i.port).unwrap_or(def.default_port()),
            secondary_port_of(&*def, inst),
            inst.map(|i| i.overrides.clone()).unwrap_or_default(),
        )
    };
    let _leaving = match leave_old_data(state, &*def, &new_version).await {
        Ok(guard) => guard,
        Err(resp) => return resp,
    };
    let outcome = {
        let mut mgr = state.service_manager.lock().await;
        mgr.restart(
            Arc::clone(&def),
            def.id(),
            Some(new_version.clone()),
            port,
            secondary,
            None,
            None,
            overrides,
        )
        .await
    };
    if let Err(e) = outcome {
        return start_failure_response(lang, &def, def.id(), &e, &state.dirs);
    }

    if let Err(resp) = persist_instance(state, def.id(), |inst| {
        inst.version = Some(new_version.to_string());
        inst.port = Some(port);
    })
    .await
    {
        return resp;
    }
    for old in superseded {
        if let Err(e) = service_install::uninstall(
            def.id(),
            def.server_binary(),
            def.datadir_scope(),
            &old,
            &state.dirs,
            false,
        ) {
            tracing::warn!(service = def.id(), version = %old, error = %e,
                "couldn't remove superseded service version");
        }
    }
    Response::Ok
}

/// The refusal for changing `def` to `target` when that would move an engine
/// whose datadir refuses older versions back onto data its configured (or
/// newest installed) version wrote; `None` when the change may go ahead.
async fn downgrade_refusal(
    state: &DaemonState,
    def: &dyn ServiceDefinition,
    target: &ServiceVersion,
) -> Option<Response> {
    let configured = {
        let cfg = state.config.lock().await;
        cfg.services
            .instances
            .get(def.id())
            .and_then(|i| i.version.clone())
    };
    let current = yerd_services::client::select_version(
        installed_versions(def.id(), &state.dirs),
        configured.as_deref(),
    )?;
    refuses_downgrade(def, &state.dirs, &current, target).then(|| {
        err(
            ErrorCode::InvalidPath,
            &tr!(
                state.lang(),
                "daemon-services-downgrade-refused",
                name = def.display_name(),
                current = current.to_string(),
                target = target.to_string(),
                major = target.major().to_owned()
            ),
        )
    })
}

/// Whether moving from `current` to `target` would start an engine whose
/// datadir refuses older versions on data a newer version wrote: `target` is
/// older and shares `current`'s datadir.
fn refuses_downgrade(
    def: &dyn ServiceDefinition,
    dirs: &PlatformDirs,
    current: &ServiceVersion,
    target: &ServiceVersion,
) -> bool {
    let scope = def.datadir_scope();
    def.datadir_refuses_older_versions()
        && target < current
        && svc_version::datadir(dirs, def.id(), scope, current)
            == svc_version::datadir(dirs, def.id(), scope, target)
}

/// `service update <svc>` - move an installed engine to the newest patch label
/// on its release line.
///
/// Patch-only: the target comes from a fresh fetch of the engine's own release
/// source and must share the current version's datadir, which is kept. The
/// newer label is installed beside the current one, so a failed download
/// changes nothing; the engine restarts onto it only if it was running.
///
/// Updates are serialised by `DaemonState::service_update_lock`, held from
/// reading the config entry through the restart and cleanup.
pub async fn update_service(
    service_id: &str,
    state: &DaemonState,
    dl: &Arc<dyn Downloader>,
) -> Response {
    let lang = state.lang();
    let reg = registry();
    let Some(def) = reg.get(service_id) else {
        return unknown_service(lang, service_id);
    };
    if !def.requires_version() {
        return err(
            ErrorCode::InvalidPath,
            &tr!(
                lang,
                "daemon-services-no-versions",
                id = format!("{service_id:?}")
            ),
        );
    }
    let _updating = state.service_update_lock.lock().await;
    let seen = entry_version(&*state.config.lock().await, def.id());
    let configured = match &seen {
        EntryVersion::Present(v) => v.clone(),
        EntryVersion::Absent => None,
    };
    let current = match resolve_version(lang, &def, configured.as_deref(), &state.dirs) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let published: Vec<ServiceVersion> = match available_labels(state, def.id(), dl).await {
        Ok(labels) => labels.iter().filter_map(|l| l.parse().ok()).collect(),
        Err(message) => return err(ErrorCode::Internal, &message),
    };
    let scope = def.datadir_scope();
    let Some(target) = newer_patch(scope, &current, &published) else {
        return err(
            ErrorCode::NotFound,
            &tr!(lang, "daemon-services-update-none", id = def.id()),
        );
    };
    if svc_version::datadir(&state.dirs, def.id(), scope, &current)
        != svc_version::datadir(&state.dirs, def.id(), scope, &target)
    {
        return service_error_response(&ServiceError::Unsupported {
            service: def.id().to_owned(),
            detail: format!("{target} would not share the datadir of {current}"),
        });
    }
    switch_patch(state, &def, &seen, &current, &target, dl.as_ref(), runs_now).await
}

/// A service's config entry as seen at one moment: absent, or present with
/// its configured version.
#[derive(Debug, Clone, PartialEq, Eq)]
enum EntryVersion {
    Absent,
    Present(Option<String>),
}

/// What a compare-and-set of an entry's configured version does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VersionWrite {
    /// The entry is as expected: write the new version.
    Write,
    /// There is no entry, as expected: leave it absent.
    Skip,
    /// The entry changed since it was read: write nothing.
    Conflict,
}

/// The entry `wire` has in `cfg`.
fn entry_version(cfg: &Config, wire: &str) -> EntryVersion {
    cfg.services
        .instances
        .get(wire)
        .map_or(EntryVersion::Absent, |i| {
            EntryVersion::Present(i.version.clone())
        })
}

/// Decide a compare-and-set given the entry `expected` when it was read and
/// the entry `now`.
fn version_write(expected: &EntryVersion, now: &EntryVersion) -> VersionWrite {
    match (expected, now) {
        (EntryVersion::Absent, EntryVersion::Absent) => VersionWrite::Skip,
        (e, n) if e == n => VersionWrite::Write,
        _ => VersionWrite::Conflict,
    }
}

/// Whether `wire` has a live, running instance in `snapshots`.
fn runs_now(snapshots: &[yerd_services::ServiceSnapshot], wire: &str) -> bool {
    snapshots
        .iter()
        .any(|s| s.service == wire && s.state == MgrRunState::Running)
}

/// Install `target` beside `current`, record it, restart onto it if
/// `is_running` says the engine runs, then remove `current` (its datadir is
/// kept).
///
/// The configured version is rewritten to `target` before the run state is
/// read, so a start racing the update resolves the new label. It is written
/// only while the entry is still as `seen` when the update began, so an update
/// never creates an entry; if the entry changed meanwhile, nothing is switched
/// and the update fails. The run state is read and acted on under one
/// service-manager lock hold. A failed start restores `current` and its
/// configured version (unless that changed since) and removes `target` unless
/// it was installed before the update or has since been replaced by another
/// install, replying with the target's start failure. If the configured
/// version can't be restored, `target` is kept and the reply says so.
/// `current` is kept when a running instance still uses it. For an engine
/// whose datadir refuses older versions
/// ([`ServiceDefinition::datadir_refuses_older_versions`]), the rollback is
/// the same when `current` restarts; when it doesn't (the target may already
/// have stamped the data), the configured version is left on `target` and
/// `target` stays installed beside `current`, so the user can fix the cause
/// and start it again.
async fn switch_patch(
    state: &DaemonState,
    def: &Arc<dyn ServiceDefinition>,
    seen: &EntryVersion,
    current: &ServiceVersion,
    target: &ServiceVersion,
    dl: &dyn Downloader,
    is_running: fn(&[yerd_services::ServiceSnapshot], &str) -> bool,
) -> Response {
    let preinstalled = {
        let _installing = service_install::install_lock().await;
        installed_versions(def.id(), &state.dirs).contains(target)
    };
    let target_dir = svc_version::install_dir(&state.dirs, def.id(), target);
    let placed = match service_install::install_holding_lock(
        def.id(),
        def.server_binary(),
        target,
        &state.dirs,
        dl,
    )
    .await
    {
        Ok(_installing) => install_identity(&target_dir, target),
        Err(e) => return service_error_response(&e),
    };
    let ours =
        || !preinstalled && placed.is_some() && install_identity(&target_dir, target) == placed;
    let wrote = match compare_and_set_version(state, def.id(), seen, target).await {
        Ok(VersionWrite::Write) => true,
        Ok(VersionWrite::Skip) => false,
        Ok(VersionWrite::Conflict) => {
            remove_target_if_ours(def, target, &state.dirs, ours).await;
            return err(
                ErrorCode::Internal,
                &tr!(
                    state.lang(),
                    "daemon-services-update-config-changed",
                    id = def.id()
                ),
            );
        }
        Err(resp) => return resp,
    };
    let (port, secondary, overrides) = {
        let cfg = state.config.lock().await;
        let inst = cfg.services.instances.get(def.id());
        (
            inst.and_then(|i| i.port).unwrap_or(def.default_port()),
            secondary_port_of(&**def, inst),
            inst.map(|i| i.overrides.clone()).unwrap_or_default(),
        )
    };
    if let Err(RestartFailure {
        response: failure,
        previous_restarted,
    }) = restart_if_running(
        state, def, current, target, port, secondary, overrides, is_running,
    )
    .await
    {
        if def.datadir_refuses_older_versions() && !previous_restarted {
            return failure;
        }
        let updated = EntryVersion::Present(Some(target.to_string()));
        let restored = if wrote {
            compare_and_set_version(state, def.id(), &updated, current)
                .await
                .map(drop)
        } else {
            Ok(())
        };
        if let Err(e) = restored {
            tracing::warn!(service = def.id(), version = %current, error = ?e,
                "couldn't restore the configured service version after a failed update");
            return with_line(
                failure,
                &tr!(
                    state.lang(),
                    "daemon-services-update-restore-failed",
                    version = target.to_string(),
                    previous = current.to_string()
                ),
            );
        }
        remove_target_if_ours(def, target, &state.dirs, ours).await;
        return failure;
    }
    if runs_version(state, def.id(), current).await {
        tracing::warn!(service = def.id(), version = %current,
            "keeping the previous service version: a running instance still uses it");
    } else {
        remove_superseded(def, current, &state.dirs);
    }
    Response::Ok
}

/// Under the install lock, remove `target` when `ours` confirms this update
/// placed the install that is there now; otherwise keep it with a warning.
async fn remove_target_if_ours(
    def: &Arc<dyn ServiceDefinition>,
    target: &ServiceVersion,
    dirs: &PlatformDirs,
    ours: impl Fn() -> bool,
) {
    let _installing = service_install::install_lock().await;
    if ours() {
        remove_superseded(def, target, dirs);
    } else {
        tracing::warn!(service = def.id(), version = %target,
            "keeping a service version this update did not install");
    }
}

/// `failure` with `line` appended to its message; other responses unchanged.
fn with_line(failure: Response, line: &str) -> Response {
    match failure {
        Response::Error { code, message } => Response::Error {
            code,
            message: format!("{message}\n{line}"),
        },
        other => other,
    }
}

/// Whether a running instance of `wire` is on `version`.
async fn runs_version(state: &DaemonState, wire: &str, version: &ServiceVersion) -> bool {
    let mut mgr = state.service_manager.lock().await;
    mgr.snapshots().iter().any(|s| {
        s.service == wire && s.state == MgrRunState::Running && s.version.as_ref() == Some(version)
    })
}

/// Under one service-manager lock hold, restart onto `target` when the engine
/// runs. If that start fails, the target's failure response is built first
/// (it reads the shared instance log), then `current` is restarted; the reply
/// gains a line naming `current` when it can't be restarted either, and
/// [`RestartFailure::previous_restarted`] says which happened.
#[allow(clippy::too_many_arguments)]
async fn restart_if_running(
    state: &DaemonState,
    def: &Arc<dyn ServiceDefinition>,
    current: &ServiceVersion,
    target: &ServiceVersion,
    port: u16,
    secondary: Option<u16>,
    overrides: BTreeMap<String, String>,
    is_running: fn(&[yerd_services::ServiceSnapshot], &str) -> bool,
) -> Result<(), RestartFailure> {
    let mut mgr = state.service_manager.lock().await;
    if !is_running(&mgr.snapshots(), def.id()) {
        return Ok(());
    }
    let Err(e) = mgr
        .restart(
            Arc::clone(def),
            def.id(),
            Some(target.clone()),
            port,
            secondary,
            None,
            None,
            overrides.clone(),
        )
        .await
    else {
        return Ok(());
    };
    let failure = start_failure_response(state.lang(), def, def.id(), &e, &state.dirs);
    let restored = mgr
        .ensure(
            Arc::clone(def),
            def.id(),
            Some(current.clone()),
            port,
            secondary,
            None,
            None,
            overrides,
        )
        .await;
    drop(mgr);
    let Err(e) = restored else {
        return Err(RestartFailure {
            response: failure,
            previous_restarted: true,
        });
    };
    tracing::warn!(service = def.id(), version = %current, error = %e,
        "couldn't restart the previous service version after a failed update");
    Err(RestartFailure {
        response: with_line(
            failure,
            &tr!(
                state.lang(),
                "daemon-services-update-rollback-failed",
                version = current.to_string()
            ),
        ),
        previous_restarted: false,
    })
}

/// A failed restart onto the update target.
struct RestartFailure {
    /// The reply: the target's start failure, plus a line when `current`
    /// couldn't be restarted either.
    response: Response,
    /// Whether the previous version is running again.
    previous_restarted: bool,
}

/// Compare-and-set the configured version of `wire` under one config lock
/// hold: write `version` only when the entry is still `expected` (see
/// [`version_write`]), and report what was decided.
async fn compare_and_set_version(
    state: &DaemonState,
    wire: &str,
    expected: &EntryVersion,
    version: &ServiceVersion,
) -> Result<VersionWrite, Response> {
    let mut cfg = state.config.lock().await;
    let decision = version_write(expected, &entry_version(&cfg, wire));
    if decision != VersionWrite::Write {
        return Ok(decision);
    }
    let mut next = cfg.clone();
    if let Some(inst) = next.services.instances.get_mut(wire) {
        inst.version = Some(version.to_string());
    }
    match save_cfg(&next, state) {
        Response::Ok => {
            *cfg = next;
            Ok(decision)
        }
        other => Err(other),
    }
}

/// Remove an installed label without touching its datadir, warning on failure.
fn remove_superseded(
    def: &Arc<dyn ServiceDefinition>,
    version: &ServiceVersion,
    dirs: &PlatformDirs,
) {
    if let Err(e) = service_install::uninstall(
        def.id(),
        def.server_binary(),
        def.datadir_scope(),
        version,
        dirs,
        false,
    ) {
        tracing::warn!(service = def.id(), version = %version, error = %e,
            "couldn't remove superseded service version");
    }
}

/// `uninstall service <svc> <version> [--purge]` - versioned engines.
///
/// With `purge`, a type that
/// [`uses_root_credentials`](ServiceDefinition::uses_root_credentials) also
/// loses its stored credentials file, so a purged reinstall gets fresh keys. A
/// plain uninstall keeps the file beside the retained datadir. A purge is
/// refused, before anything is stopped or removed, while another installed
/// version still uses the same datadir. The whole uninstall holds the install
/// lock, so no install can land between the purge check, the last-version
/// check and the delete. The running instance is stopped only when it runs the
/// version being removed (or, on a purge, shares its datadir), so uninstalling
/// an idle version leaves the live one serving.
///
/// Uninstalling the last installed version (see [`uninstalls_last_version`])
/// first stops the engine whatever version it runs; if that stop fails the
/// error is returned and nothing is deleted. After the delete its config entry
/// is dropped so it no longer autostarts and can be added again, and a purge
/// also removes its logs and config files. A failed config save there only
/// warns, keeps the entry and leftover files, and still reports success because
/// files were already removed; a retry won't clear the entry (the version is
/// no longer installed), but `yerd service remove <id>` does.
///
/// Uninstalling the last version, or a purge, first clears the engine's worktree
/// database records. It is refused, with nothing stopped or removed, when that
/// cannot be saved or an operation on one of the engine's databases is running.
pub async fn uninstall_service(
    service_id: &str,
    version: &str,
    purge: bool,
    state: &DaemonState,
) -> Response {
    let reg = registry();
    let Some(def) = reg.get(service_id) else {
        return unknown_service(state.lang(), service_id);
    };
    let version: ServiceVersion = match version.parse() {
        Ok(v) => v,
        Err(e) => return service_error_response(&e),
    };
    let _install_guard = service_install::install_lock().await;
    if purge {
        if let Err(e) = service_install::check_purge_exclusive(
            def.id(),
            def.server_binary(),
            def.datadir_scope(),
            &version,
            &state.dirs,
        ) {
            return service_error_response(&e);
        }
    }
    let last = uninstalls_last_version(&*def, &version, &state.dirs);
    let _leaving = if (last || purge) && def.as_database().is_some() {
        match disown_databases(state, &*def).await {
            Ok(guard) => Some(guard),
            Err(resp) => return resp,
        }
    } else {
        None
    };
    let mut mgr = state.service_manager.lock().await;
    let running = running_instance(&mut mgr, &*def, &state.dirs);
    if last && running.is_some() {
        if let Err(e) = mgr.stop(def.id()).await {
            tracing::warn!(service = def.id(), error = %e,
                "couldn't stop the engine before uninstalling its last version");
            return service_error_response(&e);
        }
    } else if uninstall_stops_instance(running.as_ref(), &version, purge) {
        let _ = mgr.stop(def.id()).await;
    }
    let outcome = service_install::uninstall(
        def.id(),
        def.server_binary(),
        def.datadir_scope(),
        &version,
        &state.dirs,
        purge,
    );
    drop(mgr);
    match outcome {
        Ok(retained) => {
            after_uninstall(&*def, retained, purge, &state.dirs);
            if last && forget_instance(&*def, state).await && purge {
                if let Err(e) = service_install::remove_service_leftovers(def.id(), &state.dirs) {
                    tracing::warn!(service = def.id(), error = %e,
                        "uninstalled service; couldn't remove its leftover files");
                }
            }
            Response::Ok
        }
        Err(e) => service_error_response(&e),
    }
}

/// The supervised instance of `def`, as its version and whether that
/// version's server binary is still installed.
fn running_instance(
    mgr: &mut DaemonServiceManager,
    def: &dyn ServiceDefinition,
    dirs: &PlatformDirs,
) -> Option<(Option<ServiceVersion>, bool)> {
    mgr.snapshots()
        .into_iter()
        .find(|s| s.service == def.id())
        .map(|s| {
            let installed = match (&s.version, def.server_binary()) {
                (Some(v), Some(binary)) => {
                    svc_version::server_path(dirs, def.id(), binary, v).is_file()
                }
                _ => false,
            };
            (s.version, installed)
        })
}

fn after_uninstall(
    def: &dyn ServiceDefinition,
    retained: Option<PathBuf>,
    purge: bool,
    dirs: &PlatformDirs,
) {
    if let Some(path) = retained {
        tracing::info!(service = def.id(), datadir = %path.display(),
            "uninstalled service; datadir retained (use --purge to delete)");
    }
    if purge && def.uses_root_credentials() {
        if let Err(e) = credentials::remove(dirs, def.id()) {
            tracing::warn!(service = def.id(), error = %e,
                "uninstalled service; couldn't delete its stored access keys");
        }
    }
}

/// Whether uninstalling `target` must stop the supervised instance. `running` is
/// `None` with no instance, else the instance's version and whether that
/// version is still installed. An instance of unknown version is stopped to be
/// safe. Versions match ignoring ASCII case, because on a case-insensitive
/// filesystem (default macOS) both labels name the same install dir. A purge
/// also stops an instance whose install has gone: the purge check can't see
/// it, so its datadir may be the one being deleted.
fn uninstall_stops_instance(
    running: Option<&(Option<ServiceVersion>, bool)>,
    target: &ServiceVersion,
    purge: bool,
) -> bool {
    match running {
        None => false,
        Some((None, _)) => true,
        Some((Some(version), installed)) => {
            version.as_str().eq_ignore_ascii_case(target.as_str()) || (purge && !installed)
        }
    }
}

/// `add-service` - add a new instance. For a versioned type this installs the
/// version; for a per-site type it links a Laravel site. The instance is
/// persisted *before* the start attempt, so a failed start still renders a row.
/// A type with a [`proxy_path`](yerd_services::ServiceDefinition::proxy_path)
/// (Reverb) also gets its reverse-proxy rule set up on the linked site.
#[allow(clippy::too_many_lines)]
pub async fn add_service(
    type_id: &str,
    site: Option<&str>,
    port: Option<u16>,
    version: Option<&str>,
    autostart: Option<bool>,
    state: &DaemonState,
    dl: &dyn Downloader,
) -> Response {
    let lang = state.lang();
    let reg = registry();
    let Some(def) = reg.get(type_id) else {
        return unknown_service_type(lang, type_id);
    };
    let autostart = autostart.unwrap_or(def.default_autostart());

    let (site_name, program_override, cwd) = match site_target(&*def, site, lang, state).await {
        Ok(target) => target,
        Err(resp) => return resp,
    };

    let wire = wire_id(def.id(), site_name.as_deref());

    if let Err(resp) = check_instance_absent(&*def, &wire, lang, state).await {
        return resp;
    }

    let chosen_port = match choose_port(&*def, port, lang, state).await {
        Ok(p) => p,
        Err(resp) => return resp,
    };
    let chosen_secondary = match choose_secondary_port(&*def, chosen_port, lang, state).await {
        Ok(p) => p,
        Err(resp) => return resp,
    };

    let version_obj = match install_requested_version(&*def, version, state, dl).await {
        Ok(v) => v,
        Err(resp) => return resp,
    };

    if let Err(resp) = persist_instance(state, &wire, |inst| {
        inst.version = version_obj.as_ref().map(ToString::to_string);
        inst.port = Some(chosen_port);
        inst.secondary_port = chosen_secondary;
        inst.site.clone_from(&site_name);
        inst.enabled = autostart;
    })
    .await
    {
        return resp;
    }

    let outcome = ensure_and_persist(
        state,
        &def,
        &wire,
        version_obj,
        chosen_port,
        chosen_secondary,
        program_override,
        cwd,
        BTreeMap::new(),
    )
    .await;

    if let (Some(prefix), Some(site)) = (def.proxy_path(), site_name.as_deref()) {
        set_service_proxy(state, site, prefix, chosen_port).await;
    }

    match outcome {
        Ok(()) => Response::ServiceInstanceId { id: wire },
        Err(resp) => resp,
    }
}

/// For a per-site type, the linked Laravel site's name, its PHP CLI and its
/// document root; all `None` for any other type.
async fn site_target(
    def: &dyn ServiceDefinition,
    site: Option<&str>,
    lang: Language,
    state: &DaemonState,
) -> Result<(Option<String>, Option<PathBuf>, Option<PathBuf>), Response> {
    if !def.requires_site() {
        return Ok((None, None, None));
    }
    let Some(site_name) = site else {
        return Err(err(
            ErrorCode::SiteNotFound,
            &tr!(lang, "daemon-services-requires-site"),
        ));
    };
    let (doc_root, php) = {
        let router = state.router.read().await;
        match router.get(site_name) {
            Some(s) => (s.document_root().to_path_buf(), s.php()),
            None => return Err(unknown_site(lang, site_name)),
        }
    };
    if !crate::laravel_detect::is_laravel(&doc_root) {
        return Err(err(
            ErrorCode::SiteNotLaravel,
            &tr!(
                lang,
                "daemon-services-site-not-laravel-artisan",
                site = format!("{site_name:?}")
            ),
        ));
    }
    let php_cli = crate::php_install::cli_binary_path(&state.dirs, php);
    Ok((Some(site_name.to_owned()), Some(php_cli), Some(doc_root)))
}

/// Refuses a `wire` instance that already exists, or a second instance of a
/// single-instance type that has a version installed.
///
/// A single-instance engine whose config entry outlived its last installed
/// version (see [`is_stale_entry`]) gets its own message pointing at Doctor and
/// `yerd doctor fix`, which clear the entry. Both refusals carry
/// [`ErrorCode::InstanceAlreadyExists`]. A failed install scan never reads as
/// stale, so it keeps the generic message.
async fn check_instance_absent(
    def: &dyn ServiceDefinition,
    wire: &str,
    lang: Language,
    state: &DaemonState,
) -> Result<(), Response> {
    let cfg = state.config.lock().await;
    let has_entry = cfg.services.instances.contains_key(wire);
    let single = matches!(def.multiplicity(), Multiplicity::Single);
    if entry_is_stale(def, has_entry, &state.dirs) {
        return Err(err(
            ErrorCode::InstanceAlreadyExists,
            &tr!(
                lang,
                "daemon-services-instance-stale",
                name = def.display_name(),
                id = wire
            ),
        ));
    }
    let exists = has_entry || (single && !installed_versions(def.id(), &state.dirs).is_empty());
    if exists {
        return Err(err(
            ErrorCode::InstanceAlreadyExists,
            &tr!(lang, "daemon-services-instance-exists", id = wire),
        ));
    }
    Ok(())
}

/// The requested port unless reserved, else the first free one from the
/// type's default.
async fn choose_port(
    def: &dyn ServiceDefinition,
    port: Option<u16>,
    lang: Language,
    state: &DaemonState,
) -> Result<u16, Response> {
    let reserved = {
        let cfg = state.config.lock().await;
        reserved_ports(&cfg)
    };
    match port {
        Some(p) if reserved.contains(&p) => Err(err(
            ErrorCode::PortReserved,
            &tr!(lang, "daemon-services-port-reserved", port = p.to_string()),
        )),
        Some(p) => Ok(p),
        None => pick_free_port(def.default_port(), &reserved).ok_or_else(|| {
            err(
                ErrorCode::Internal,
                &tr!(lang, "daemon-services-no-free-port"),
            )
        }),
    }
}

/// For a type with a second port, the first free one from its default,
/// skipping reserved ports and `primary`; `None` for every other type.
async fn choose_secondary_port(
    def: &dyn ServiceDefinition,
    primary: u16,
    lang: Language,
    state: &DaemonState,
) -> Result<Option<u16>, Response> {
    let Some(default) = def.default_secondary_port() else {
        return Ok(None);
    };
    let mut reserved = {
        let cfg = state.config.lock().await;
        reserved_ports(&cfg)
    };
    reserved.insert(primary);
    pick_free_port(default, &reserved).map(Some).ok_or_else(|| {
        err(
            ErrorCode::Internal,
            &tr!(lang, "daemon-services-no-free-port"),
        )
    })
}

/// For a versioned type, parse and install `version`; `None` otherwise.
async fn install_requested_version(
    def: &dyn ServiceDefinition,
    version: Option<&str>,
    state: &DaemonState,
    dl: &dyn Downloader,
) -> Result<Option<ServiceVersion>, Response> {
    if !def.requires_version() {
        return Ok(None);
    }
    let v: ServiceVersion = version
        .unwrap_or_default()
        .parse()
        .map_err(|e| service_error_response(&e))?;
    service_install::install(def.id(), def.server_binary(), &v, &state.dirs, dl)
        .await
        .map_err(|e| service_error_response(&e))?;
    Ok(Some(v))
}

/// `remove-service <wire-id> [--purge]` - remove a per-site (or version-less)
/// instance: stop it and drop its config entry.
pub async fn remove_service(service_id: &str, _purge: bool, state: &DaemonState) -> Response {
    {
        let mut mgr = state.service_manager.lock().await;
        let _ = mgr.stop(service_id).await;
    }
    let resp = {
        let mut cfg = state.config.lock().await;
        cfg.services.instances.remove(service_id);
        save_cfg(&cfg, state)
    };
    // Tear down the auto-managed proxy rule (best-effort, config lock released).
    let (type_id, site) = parse_wire_id(service_id);
    if let (Some(def), Some(site)) = (registry().get(&type_id), site) {
        if let Some(prefix) = def.proxy_path() {
            clear_service_proxy(state, &site, prefix).await;
        }
    }
    resp
}

/// `set-autostart <wire-id> <on|off>`.
pub async fn set_service_autostart(
    service_id: &str,
    enabled: bool,
    state: &DaemonState,
) -> Response {
    let (type_id, _) = parse_wire_id(service_id);
    if let Some(def) = registry().get(&type_id) {
        if let Err(resp) = require_installed(&def, state.lang(), &state.dirs) {
            return resp;
        }
    }
    persist_instance(state, service_id, |inst| inst.enabled = enabled)
        .await
        .unwrap_or_else(|resp| resp)
}

/// `set-site <wire-id> <new-site>` - re-link a per-site instance. Stops the
/// instance, moves its config entry under the new wire id, and returns the new
/// id so the client can re-target.
pub async fn set_service_site(service_id: &str, new_site: &str, state: &DaemonState) -> Response {
    let lang = state.lang();
    let (type_id, old_site) = parse_wire_id(service_id);
    let reg = registry();
    let Some(def) = reg.get(&type_id) else {
        return unknown_service_type(lang, &type_id);
    };
    if old_site.is_none() || !def.requires_site() {
        return err(
            ErrorCode::InvalidPath,
            &tr!(
                lang,
                "daemon-services-not-per-site",
                id = format!("{service_id:?}")
            ),
        );
    }
    // Validate the new site: exists + Laravel.
    let doc_root = {
        let router = state.router.read().await;
        match router.get(new_site) {
            Some(s) => s.document_root().to_path_buf(),
            None => return unknown_site(lang, new_site),
        }
    };
    if !crate::laravel_detect::is_laravel(&doc_root) {
        return err(
            ErrorCode::SiteNotLaravel,
            &tr!(
                lang,
                "daemon-services-site-not-laravel",
                site = format!("{new_site:?}")
            ),
        );
    }
    let new_wire = wire_id(&type_id, Some(new_site));
    {
        let cfg = state.config.lock().await;
        if cfg.services.instances.contains_key(&new_wire) {
            return err(
                ErrorCode::InstanceAlreadyExists,
                &tr!(
                    lang,
                    "daemon-services-instance-exists",
                    id = new_wire.as_str()
                ),
            );
        }
    }
    {
        let mut mgr = state.service_manager.lock().await;
        let _ = mgr.stop(service_id).await;
    }
    {
        let mut cfg = state.config.lock().await;
        if let Some(mut inst) = cfg.services.instances.remove(service_id) {
            inst.site = Some(new_site.to_owned());
            cfg.services.instances.insert(new_wire.clone(), inst);
        }
        if let Response::Error { .. } = save_cfg(&cfg, state) {
            return err(
                ErrorCode::Internal,
                &tr!(lang, "daemon-services-relink-persist-failed"),
            );
        }
    }
    // Move the auto-managed proxy rule from the old site to the new one.
    if let Some(prefix) = def.proxy_path() {
        let port = {
            let cfg = state.config.lock().await;
            cfg.services
                .instances
                .get(&new_wire)
                .and_then(|i| i.port)
                .unwrap_or(def.default_port())
        };
        if let Some(old) = old_site.as_deref() {
            clear_service_proxy(state, old, prefix).await;
        }
        set_service_proxy(state, new_site, prefix, port).await;
    }
    Response::ServiceInstanceId { id: new_wire }
}

/// `start service <wire-id>` - ensure it's running. Keeps the autostart flag,
/// except that a missing entry is created with it on.
pub async fn start_service(service_id: &str, state: &DaemonState) -> Response {
    start_service_at(service_id, None, state).await
}

/// Starts a service like [`start_service`], but at installed `version` when
/// given rather than the configured or newest one. Per-site services ignore it.
pub(crate) async fn start_service_at(
    service_id: &str,
    version: Option<&str>,
    state: &DaemonState,
) -> Response {
    let (type_id, site) = parse_wire_id(service_id);
    let reg = registry();
    let Some(def) = reg.get(&type_id) else {
        return unknown_service(state.lang(), service_id);
    };

    if def.requires_site() {
        return start_per_site(&def, service_id, site.as_deref(), state).await;
    }

    let (configured_version, port, secondary, overrides) = {
        let cfg = state.config.lock().await;
        let inst = cfg.services.instances.get(service_id);
        (
            inst.and_then(|i| i.version.clone()),
            inst.and_then(|i| i.port).unwrap_or(def.default_port()),
            secondary_port_of(&*def, inst),
            inst.map(|i| i.overrides.clone()).unwrap_or_default(),
        )
    };
    let wanted = version.or(configured_version.as_deref());
    let version = match resolve_version(state.lang(), &def, wanted, &state.dirs) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    match ensure_and_persist(
        state,
        &def,
        service_id,
        Some(version),
        port,
        secondary,
        None,
        None,
        overrides,
    )
    .await
    {
        Ok(()) => Response::Ok,
        Err(resp) => resp,
    }
}

/// Start a per-site instance (Reverb): resolve its linked site's PHP + docroot.
async fn start_per_site(
    def: &Arc<dyn ServiceDefinition>,
    wire: &str,
    site: Option<&str>,
    state: &DaemonState,
) -> Response {
    let lang = state.lang();
    let Some(site_name) = site else {
        return err(
            ErrorCode::SiteNotFound,
            &tr!(lang, "daemon-services-no-linked-site"),
        );
    };
    let (doc_root, php) = {
        let router = state.router.read().await;
        match router.get(site_name) {
            Some(s) => (s.document_root().to_path_buf(), s.php()),
            None => return unknown_site(lang, site_name),
        }
    };
    let (port, secondary) = {
        let cfg = state.config.lock().await;
        let inst = cfg.services.instances.get(wire);
        (
            inst.and_then(|i| i.port).unwrap_or(def.default_port()),
            secondary_port_of(&**def, inst),
        )
    };
    let php_cli = crate::php_install::cli_binary_path(&state.dirs, php);
    match ensure_and_persist(
        state,
        def,
        wire,
        None,
        port,
        secondary,
        Some(php_cli),
        Some(doc_root),
        BTreeMap::new(),
    )
    .await
    {
        Ok(()) => Response::Ok,
        Err(resp) => resp,
    }
}

/// `stop service <wire-id>` - stop it. Does NOT change its autostart preference.
pub async fn stop_service(service_id: &str, state: &DaemonState) -> Response {
    let (type_id, _) = parse_wire_id(service_id);
    if registry().get(&type_id).is_none() {
        return unknown_service(state.lang(), service_id);
    }
    let mut mgr = state.service_manager.lock().await;
    match mgr.stop(service_id).await {
        Ok(()) => Response::Ok,
        Err(e) => service_error_response(&e),
    }
}

/// `restart service <wire-id>` - stop + ensure with the configured version.
pub async fn restart_service(service_id: &str, state: &DaemonState) -> Response {
    let lang = state.lang();
    let (type_id, site) = parse_wire_id(service_id);
    let reg = registry();
    let Some(def) = reg.get(&type_id) else {
        return unknown_service(lang, service_id);
    };
    {
        let mut mgr = state.service_manager.lock().await;
        let _ = mgr.stop(service_id).await;
    }
    if def.requires_site() {
        return start_per_site(&def, service_id, site.as_deref(), state).await;
    }
    let (configured_version, port, secondary, overrides) = {
        let cfg = state.config.lock().await;
        let inst = cfg.services.instances.get(service_id);
        (
            inst.and_then(|i| i.version.clone()),
            inst.and_then(|i| i.port).unwrap_or(def.default_port()),
            secondary_port_of(&*def, inst),
            inst.map(|i| i.overrides.clone()).unwrap_or_default(),
        )
    };
    let version = match resolve_version(lang, &def, configured_version.as_deref(), &state.dirs) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let outcome = {
        let mut mgr = state.service_manager.lock().await;
        mgr.ensure(
            Arc::clone(&def),
            service_id,
            Some(version),
            port,
            secondary,
            None,
            None,
            overrides,
        )
        .await
    };
    match outcome {
        Ok(_) => Response::Ok,
        Err(e) => start_failure_response(lang, &def, service_id, &e, &state.dirs),
    }
}

/// `set-port <wire-id> <port>` - validate against reserved ports, then persist.
///
/// With `secondary`, sets the instance's second port (`ClickHouse`'s native
/// port) instead; a type without one refuses it, and so does port 0. The
/// instance's own ports are not counted as reserved, but the two may never be
/// equal.
pub async fn set_service_port(
    service_id: &str,
    port: u16,
    secondary: bool,
    state: &DaemonState,
) -> Response {
    let lang = state.lang();
    let (type_id, site) = parse_wire_id(service_id);
    let Some(def) = registry().get(&type_id) else {
        return unknown_service(lang, service_id);
    };
    if secondary && def.default_secondary_port().is_none() {
        return err(
            ErrorCode::InvalidPath,
            &tr!(
                lang,
                "daemon-services-no-secondary-port",
                id = format!("{service_id:?}")
            ),
        );
    }
    if secondary && port == 0 {
        return err(
            ErrorCode::InvalidPath,
            &tr!(lang, "daemon-services-native-port-zero"),
        );
    }
    if let Err(resp) = require_installed(&def, lang, &state.dirs) {
        return resp;
    }
    let resp = try_persist_instance(state, service_id, |cfg, inst| {
        let current = cfg.services.instances.get(service_id);
        let primary = current.and_then(|i| i.port).unwrap_or(def.default_port());
        let second = secondary_port_of(&*def, current);
        let mut reserved = reserved_ports(cfg);
        if current.is_some() {
            reserved.remove(&primary);
            if let Some(p) = second {
                reserved.remove(&p);
            }
        }
        let other = if secondary { Some(primary) } else { second };
        if reserved.contains(&port) || other == Some(port) {
            return Err(err(
                ErrorCode::PortInUse,
                &tr!(lang, "daemon-services-port-in-use", port = port.to_string()),
            ));
        }
        if secondary {
            inst.secondary_port = Some(port);
        } else {
            inst.port = Some(port);
        }
        Ok(())
    })
    .await
    .unwrap_or_else(|resp| resp);
    if !secondary && matches!(resp, Response::Ok) {
        if let (Some(prefix), Some(site)) = (def.proxy_path(), site.as_deref()) {
            set_service_proxy(state, site, prefix, port).await;
        }
    }
    resp
}

/// `service set/unset <wire-id> <key> [<value>]` - merge free-form config
/// overrides into the instance and persist them. Values are trimmed first, so a
/// blank or whitespace-only value removes the key exactly as an empty one does
/// (removing one that isn't there is a no-op) and can never be stored as an
/// empty directive that would render as a valueless line. Names and values are
/// shape-checked against the service's dialect and refused when Yerd manages
/// the directive itself; the whole map is validated before anything is stored,
/// so a bad entry leaves the config untouched.
///
/// Nothing is restarted: the overrides reach the engine the next time it starts,
/// the same contract as [`set_service_port`].
pub async fn set_service_overrides(
    service_id: &str,
    overrides: BTreeMap<String, String>,
    state: &DaemonState,
) -> Response {
    let lang = state.lang();
    let (type_id, _) = parse_wire_id(service_id);
    let Some(def) = registry().get(&type_id) else {
        return unknown_service(lang, service_id);
    };
    let Some(dialect) = def.override_capability() else {
        return no_override_support(lang, &def);
    };
    for (key, value) in &overrides {
        if let Err(e) = service_directives::validate_name(key) {
            return err(ErrorCode::InvalidPath, &e.to_string());
        }
        if let Some(hint) = service_directives::reserved(dialect, key) {
            return err(
                ErrorCode::InvalidPath,
                &tr!(
                    lang,
                    "daemon-services-managed-directive",
                    key = key.as_str(),
                    hint = hint.to_string()
                ),
            );
        }
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        if let Err(e) = service_directives::validate_value(dialect, value) {
            return err(ErrorCode::InvalidPath, &e.to_string());
        }
    }
    if let Err(resp) = require_installed(&def, lang, &state.dirs) {
        return resp;
    }
    persist_instance(state, service_id, |inst| {
        for (key, value) in overrides {
            let value = value.trim();
            if value.is_empty() {
                inst.overrides.remove(&key);
            } else {
                inst.overrides.insert(key, value.to_owned());
            }
        }
    })
    .await
    .unwrap_or_else(|resp| resp)
}

/// `service overrides <wire-id>` - the instance's stored config overrides.
/// Empty for an instance that has never been configured.
pub async fn service_overrides(service_id: &str, state: &DaemonState) -> Response {
    let lang = state.lang();
    let (type_id, _) = parse_wire_id(service_id);
    let Some(def) = registry().get(&type_id) else {
        return unknown_service(lang, service_id);
    };
    if def.override_capability().is_none() {
        return no_override_support(lang, &def);
    }
    let cfg = state.config.lock().await;
    Response::ServiceOverrides {
        overrides: cfg
            .services
            .instances
            .get(service_id)
            .map(|i| i.overrides.clone())
            .unwrap_or_default(),
    }
}

/// `service logs <wire-id>` - the last `lines` lines of the instance log file.
pub fn service_logs(service_id: &str, lines: u32, state: &DaemonState) -> Response {
    let lang = state.lang();
    if !valid_instance_id(service_id) {
        return unknown_service(lang, service_id);
    }
    let all = match read_log_lines(&state.dirs, service_id) {
        Ok(l) => l,
        Err(e) => {
            return Response::Error {
                code: ErrorCode::Internal,
                message: tr!(
                    lang,
                    "daemon-services-read-log-failed",
                    id = service_id,
                    error = e.to_string()
                ),
            }
        }
    };
    let start = all.len().saturating_sub(lines as usize);
    Response::ServiceLogs {
        lines: all.get(start..).unwrap_or(&[]).to_vec(),
    }
}

/// Every override-capable service's hand-edited `50-local.<ext>` file, as the
/// `(service_id, path, content)` triples `yerd_doctor::diagnose` scans.
///
/// The doctor is pure, so the daemon does the reads. A file that is missing (the
/// common case: the service was never started, or the stub was deleted) or
/// unreadable yields no entry, leaving the check silent rather than inventing a
/// finding about a file nobody has.
#[must_use]
pub fn local_override_files(dirs: &PlatformDirs) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for def in registry().iter() {
        let Some(dialect) = def.override_capability() else {
            continue;
        };
        let path =
            svc_version::local_override_path(dirs, def.id(), service_directives::file_ext(dialect));
        if let Ok(content) = std::fs::read_to_string(&path) {
            out.push((def.id().to_owned(), path.display().to_string(), content));
        }
    }
    out
}

/// Every line of an instance's log file. A log that has never been written
/// reads as no lines; any other read error is the caller's to report.
fn read_log_lines(dirs: &PlatformDirs, service_id: &str) -> Result<Vec<String>, std::io::Error> {
    let path = svc_version::instance_log_path(dirs, service_id);
    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    Ok(content.lines().map(ToOwned::to_owned).collect())
}

// ── status + auto-start ───────────────────────────────────────────────────

/// Build the per-service status list: one row per single-instance type
/// (unconditionally, so uninstalled engines still appear) plus one row per
/// configured per-site instance.
pub async fn service_statuses(state: &DaemonState) -> Vec<ServiceStatus> {
    let snapshots = {
        let mut mgr = state.service_manager.lock().await;
        mgr.snapshots()
    };
    let instances = {
        let cfg = state.config.lock().await;
        cfg.services.instances.clone()
    };
    let lang = state.lang();
    let reg = registry();
    let installed = svc_version::discover_installed(&state.dirs, &reg).unwrap_or_default();
    let versions_of = |id: &str| installed.get(id).map_or(&[][..], Vec::as_slice);
    let mut out = Vec::new();

    for def in reg.single_instance() {
        let inst = instances.get(def.id());
        let versions = versions_of(def.id());
        let mut row = build_status(lang, def, def.id(), None, inst, &snapshots, versions);
        row.stale_entry = entry_is_stale(&**def, inst.is_some(), &state.dirs);
        if def.requires_version() {
            let selected = inst.and_then(|i| i.version.as_deref());
            row.update_available =
                crate::service_updates::pending(state, def.as_ref(), versions, selected)
                    .await
                    .map(|v| v.to_string());
        }
        out.push(row);
    }
    for (wire, inst) in &instances {
        let (type_id, site) = parse_wire_id(wire);
        let Some(def) = reg.get(&type_id) else {
            continue;
        };
        if !matches!(def.multiplicity(), Multiplicity::PerSite) {
            continue;
        }
        out.push(build_status(
            lang,
            &def,
            wire,
            site,
            Some(inst),
            &snapshots,
            versions_of(def.id()),
        ));
    }
    out
}

/// Assemble one [`ServiceStatus`] row for `wire`, given the type's already-scanned
/// installed versions (the caller scans once for the whole list).
fn build_status(
    lang: Language,
    def: &Arc<dyn ServiceDefinition>,
    wire: &str,
    site: Option<String>,
    inst: Option<&ServiceInstance>,
    snapshots: &[yerd_services::ServiceSnapshot],
    versions: &[ServiceVersion],
) -> ServiceStatus {
    let snap = snapshots.iter().find(|s| s.service == wire);
    let (run_state, pid, listen) = match snap {
        Some(s) => (
            map_run_state(s.state),
            s.pid,
            s.listen.as_ref().map(ToString::to_string),
        ),
        None => (ServiceRunState::Stopped, None, None),
    };
    let error = if run_state == ServiceRunState::Failed {
        Some(tr!(lang, "daemon-services-exited-unexpectedly"))
    } else {
        None
    };
    ServiceStatus {
        service: wire.to_string(),
        display_name: def.display_name().to_string(),
        installed_versions: versions.iter().map(ToString::to_string).collect(),
        selected_version: inst.and_then(|i| i.version.clone()),
        state: run_state,
        pid,
        listen,
        port: inst.and_then(|i| i.port).unwrap_or(def.default_port()),
        enabled: inst.is_some_and(|i| i.enabled),
        supports_databases: def.as_database().is_some(),
        type_id: def.id().to_string(),
        site,
        error,
        supports_overrides: def.override_capability().is_some(),
        update_available: None,
        stale_entry: false,
        secondary_port: secondary_port_of(&**def, inst),
    }
}

/// Auto-start every instance whose `enabled` flag is set. Runs as a background
/// task so a slow/failing cold-boot never blocks the proxy/DNS listeners.
///
/// Boot autostart **honours `enabled`**, which `stop` never changes.
/// `set-autostart` and `add` set it explicitly, and `persist_instance` creates
/// a missing entry with `enabled = true` the first time any setting is saved
/// (start, restart, change-version, port, overrides). The setters only do so
/// once the engine is installed. An installed engine with no entry is not
/// boot-started.
pub async fn auto_start_installed(state: Arc<DaemonState>) {
    let enabled: Vec<String> = {
        let cfg = state.config.lock().await;
        cfg.services
            .instances
            .iter()
            .filter(|(_, inst)| inst.enabled)
            .map(|(wire, _)| wire.clone())
            .collect()
    };
    let mut shutdown = state.shutdown_tx.subscribe();
    run_auto_start(enabled, &mut shutdown, |wire| {
        let state = state.clone();
        async move { start_one(&wire, &state).await }
    })
    .await;
}

/// Start each enabled instance in order, stopping the moment `shutdown` trips.
async fn run_auto_start<F, Fut>(
    instances: Vec<String>,
    shutdown: &mut watch::Receiver<bool>,
    mut start_one: F,
) where
    F: FnMut(String) -> Fut,
    Fut: std::future::Future<Output = Result<(), ServiceError>>,
{
    if *shutdown.borrow() {
        return;
    }
    for wire in instances {
        tokio::select! {
            biased;
            _ = shutdown.changed() => return,
            res = start_one(wire.clone()) => match res {
                Ok(()) => tracing::info!(service = %wire, "auto-started service"),
                Err(e) => tracing::warn!(service = %wire, error = %e, "service auto-start failed"),
            },
        }
    }
}

/// Ensure one enabled instance is running (used by auto-start).
async fn start_one(wire: &str, state: &DaemonState) -> Result<(), ServiceError> {
    let (type_id, site) = parse_wire_id(wire);
    let reg = registry();
    let Some(def) = reg.get(&type_id) else {
        return Ok(());
    };

    if def.requires_site() {
        let Some(site_name) = site else {
            return Ok(());
        };
        let resolved = {
            let router = state.router.read().await;
            router
                .get(&site_name)
                .map(|s| (s.document_root().to_path_buf(), s.php()))
        };
        let Some((doc_root, php)) = resolved else {
            return Ok(());
        };
        let (port, secondary) = {
            let cfg = state.config.lock().await;
            let inst = cfg.services.instances.get(wire);
            (
                inst.and_then(|i| i.port).unwrap_or(def.default_port()),
                secondary_port_of(&*def, inst),
            )
        };
        let php_cli = crate::php_install::cli_binary_path(&state.dirs, php);
        let mut mgr = state.service_manager.lock().await;
        return mgr
            .ensure(
                def,
                wire,
                None,
                port,
                secondary,
                Some(php_cli),
                Some(doc_root),
                BTreeMap::new(),
            )
            .await
            .map(|_| ());
    }

    let (configured_version, port, secondary, overrides) = {
        let cfg = state.config.lock().await;
        let inst = cfg.services.instances.get(wire);
        (
            inst.and_then(|i| i.version.clone()),
            inst.and_then(|i| i.port).unwrap_or(def.default_port()),
            secondary_port_of(&*def, inst),
            inst.map(|i| i.overrides.clone()).unwrap_or_default(),
        )
    };
    let version =
        match configured_version {
            Some(v) => v.parse::<ServiceVersion>()?,
            None => installed_versions(def.id(), &state.dirs).pop().ok_or(
                ServiceError::Unsupported {
                    service: wire.to_owned(),
                    detail: "no installed version to auto-start".to_owned(),
                },
            )?,
        };
    let mut mgr = state.service_manager.lock().await;
    mgr.ensure(
        def,
        wire,
        Some(version),
        port,
        secondary,
        None,
        None,
        overrides,
    )
    .await
    .map(|_| ())
}

// ── helpers ─────────────────────────────────────────────────────────────────

/// Every port already spoken for by config: each service instance's configured
/// or default port (and second port, for a type with one), plus mail / dumps / DNS / HTTP(S) and their fallbacks,
/// every Laravel Rust and Laravel Go site's port, and every LAN site port.
pub(crate) fn reserved_ports(cfg: &Config) -> BTreeSet<u16> {
    let reg = registry();
    let mut r = BTreeSet::new();
    for (wire, inst) in &cfg.services.instances {
        let (ty, _) = parse_wire_id(wire);
        let def = reg.get(&ty);
        let default = def.as_ref().map_or(0, |d| d.default_port());
        r.insert(inst.port.unwrap_or(default));
        if let Some(secondary) = def.and_then(|d| secondary_port_of(&*d, Some(inst))) {
            r.insert(secondary);
        }
    }
    r.insert(cfg.mail.port);
    r.insert(cfg.dumps.port);
    r.insert(cfg.dns_port);
    r.insert(cfg.ports.http);
    r.insert(cfg.ports.https);
    r.insert(cfg.ports.fallback_http);
    r.insert(cfg.ports.fallback_https);
    r.extend(cfg.laravel_rust.linked.values());
    r.extend(cfg.laravel_rust.parked.values());
    r.extend(cfg.laravel_go.linked.values());
    r.extend(cfg.laravel_go.parked.values());
    r.extend(cfg.lan_ports.ports());
    r.remove(&0);
    r
}

/// The effective second port of an instance of `def`: the instance's
/// `secondary_port`, else the type's default. `None` for a type without one.
pub(crate) fn secondary_port_of(
    def: &dyn ServiceDefinition,
    inst: Option<&ServiceInstance>,
) -> Option<u16> {
    def.default_secondary_port()
        .map(|d| inst.and_then(|i| i.secondary_port).unwrap_or(d))
}

/// Walk candidate ports from `start`, skipping `reserved`, returning the first
/// that binds on loopback.
fn pick_free_port(start: u16, reserved: &BTreeSet<u16>) -> Option<u16> {
    let binder = ActivePortBinder::new();
    candidate_ports(start, reserved).find(|p| binder.bind(*p).map(drop).is_ok())
}

/// Add or re-target the auto-managed reverse-proxy rule for a per-site service
/// (e.g. Reverb's `/app` -> the instance's loopback port) on `site`. Removes any
/// existing rule for the same prefix first, so a re-target/move takes effect
/// cleanly. Best-effort: a proxy failure is logged, never fails the service op.
/// The caller must NOT hold the config or service-manager lock (this re-enters
/// the mutation path, which locks config and rebuilds the router).
async fn set_service_proxy(state: &DaemonState, site: &str, prefix: &str, port: u16) {
    let _ = crate::ipc_server::handle_mutation(
        Request::RemoveProxyRule {
            site: site.to_owned(),
            prefix: prefix.to_owned(),
        },
        state,
    )
    .await;
    let resp = crate::ipc_server::handle_mutation(
        Request::AddProxyRule {
            site: site.to_owned(),
            prefix: prefix.to_owned(),
            url: format!("http://127.0.0.1:{port}"),
        },
        state,
    )
    .await;
    if let Response::Error { message, .. } = resp {
        tracing::warn!(site, prefix, port, %message, "couldn't set the service's proxy rule");
    }
}

/// Remove the auto-managed proxy rule for a per-site service from `site`.
/// Best-effort; the caller must not hold the config/manager lock.
async fn clear_service_proxy(state: &DaemonState, site: &str, prefix: &str) {
    let _ = crate::ipc_server::handle_mutation(
        Request::RemoveProxyRule {
            site: site.to_owned(),
            prefix: prefix.to_owned(),
        },
        state,
    )
    .await;
}

/// Installed versions of `type_id`, ascending.
fn installed_versions(type_id: &str, dirs: &PlatformDirs) -> Vec<ServiceVersion> {
    svc_version::discover_installed(dirs, &registry())
        .ok()
        .and_then(|mut m| m.remove(type_id))
        .unwrap_or_default()
}

/// Whether a single-instance engine's config entry outlived its last installed
/// version: a versioned engine with a server binary, an entry, and a clean
/// install scan (`installed`) that found nothing. A failed scan (`None`) is
/// never stale, so a transient I/O error can't get an installed engine's entry
/// cleared by the doctor's auto-fix.
fn is_stale_entry(
    def: &dyn ServiceDefinition,
    has_entry: bool,
    installed: Option<&[ServiceVersion]>,
) -> bool {
    matches!(def.multiplicity(), Multiplicity::Single)
        && def.requires_version()
        && def.server_binary().is_some()
        && has_entry
        && installed.is_some_and(<[ServiceVersion]>::is_empty)
}

/// [`is_stale_entry`] against a fresh scan of this engine alone. Detection
/// (`service_statuses`), the Add Service message and the doctor's fix all go
/// through here, so they agree, and another engine's unreadable install dir
/// can't hide this one's stale entry. A scan error on this engine is not
/// stale (fails closed); see [`engine_installed_versions`].
fn entry_is_stale(def: &dyn ServiceDefinition, has_entry: bool, dirs: &PlatformDirs) -> bool {
    if !has_entry || !matches!(def.multiplicity(), Multiplicity::Single) || !def.requires_version()
    {
        return false;
    }
    let scan = engine_installed_versions(def, dirs);
    is_stale_entry(def, has_entry, scan.as_deref())
}

/// Installed versions of this one engine, or `None` when that can't be known.
///
/// Stricter than [`svc_version::installed_versions`], which counts a server
/// binary it can't stat as absent: here only a `NotFound` on the service root,
/// a version entry or its binary means "not installed", and any other I/O
/// error gives `None`, so a permission problem never makes an installed engine
/// look absent to the stale-entry check or the setter guard.
///
/// Only version-named directories count (symlinks are followed), so the config,
/// log and init-SQL files that share the service root on macOS, where `state`
/// and `data` are the same dir, are skipped rather than read as installs.
fn engine_installed_versions(
    def: &dyn ServiceDefinition,
    dirs: &PlatformDirs,
) -> Option<Vec<ServiceVersion>> {
    let binary = def.server_binary()?;
    let entries = match std::fs::read_dir(svc_version::service_root(dirs, def.id())) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Vec::new()),
        Err(_) => return None,
    };
    let mut versions = Vec::new();
    for entry in entries {
        let entry = entry.ok()?;
        let name = entry.file_name();
        let Some(version) = name.to_str().and_then(|n| n.parse::<ServiceVersion>().ok()) else {
            continue;
        };
        match std::fs::metadata(entry.path()) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => continue,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return None,
        }
        match std::fs::metadata(svc_version::server_path(dirs, def.id(), binary, &version)) {
            Ok(meta) if meta.is_file() => versions.push(version),
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
    }
    versions.sort();
    Some(versions)
}

/// Refuses a setter on a single-instance versioned engine with nothing
/// installed, so a setting can't create a version-less entry that then blocks
/// Add Service. Only this engine is scanned, so another engine's unreadable
/// install dir can't block it; a failed scan of this engine reads as not
/// installed (fails closed). Any other type passes.
fn require_installed(
    def: &Arc<dyn ServiceDefinition>,
    lang: Language,
    dirs: &PlatformDirs,
) -> Result<(), Response> {
    if !matches!(def.multiplicity(), Multiplicity::Single) || !def.requires_version() {
        return Ok(());
    }
    match engine_installed_versions(&**def, dirs) {
        Some(versions) if !versions.is_empty() => Ok(()),
        _ => Err(version_not_installed(lang, def)),
    }
}

/// Doctor's auto-fix for [`DiagnosisCode::StaleServiceEntry`](yerd_ipc::DiagnosisCode):
/// drop a single-instance engine's leftover config entry. Returns `None` when
/// there is nothing to clear, else whether the entry is gone.
///
/// The status report the doctor planned from may be stale by the time this
/// runs, so it re-checks under the service install lock (no install can land
/// mid-check) with a fresh scan, and skips on a scan error or any installed
/// version. The engine is stopped first; if that fails the entry is kept and
/// `Some(false)` is returned. The datadir, credentials, logs and `conf.d` files
/// are never touched.
pub(crate) async fn clear_stale_entry(type_id: &str, state: &DaemonState) -> Option<bool> {
    let reg = registry();
    let def = reg.get(type_id)?;
    let _installing = service_install::install_lock().await;
    let has_entry = state
        .config
        .lock()
        .await
        .services
        .instances
        .contains_key(def.id());
    if !entry_is_stale(&*def, has_entry, &state.dirs) {
        return None;
    }
    let stopped = state.service_manager.lock().await.stop(def.id()).await;
    if let Err(e) = stopped {
        tracing::warn!(service = def.id(), error = %e,
            "couldn't stop the engine before clearing its stale config entry");
        return Some(false);
    }
    Some(forget_instance(&*def, state).await)
}

/// Resolve the version to run: the configured one if installed, else the latest
/// installed; error if nothing is installed.
pub(crate) fn resolve_version(
    lang: Language,
    def: &Arc<dyn ServiceDefinition>,
    configured: Option<&str>,
    dirs: &PlatformDirs,
) -> Result<ServiceVersion, Response> {
    yerd_services::client::select_version(installed_versions(def.id(), dirs), configured)
        .ok_or_else(|| version_not_installed(lang, def))
}

fn version_not_installed(lang: Language, def: &Arc<dyn ServiceDefinition>) -> Response {
    Response::Error {
        code: ErrorCode::NotFound,
        message: tr!(
            lang,
            "daemon-services-version-not-installed",
            name = def.display_name(),
            id = def.id()
        ),
    }
}

/// Apply a mutation to a service instance's config, validate, and persist.
async fn persist_instance(
    state: &DaemonState,
    wire: &str,
    f: impl FnOnce(&mut ServiceInstance),
) -> Result<Response, Response> {
    try_persist_instance(state, wire, |_, inst| {
        f(inst);
        Ok(())
    })
    .await
}

/// Whether `next` has `wire` on a version that keeps its databases in another
/// folder than the version `cfg` has, so none of the recorded ones are there.
fn moves_to_other_data(cfg: &Config, next: &Config, wire: &str) -> bool {
    let version = |cfg: &Config| -> Option<ServiceVersion> {
        let instance = cfg.services.instances.get(wire)?;
        instance.version.as_ref()?.parse().ok()
    };
    let scope = registry().get(wire).map(|def| def.datadir_scope());
    match (version(cfg), version(next), scope) {
        (Some(old), Some(new), Some(scope)) => !shares_data(scope, &old, &new),
        _ => false,
    }
}

/// Like [`persist_instance`], but `f` also sees the current config and may
/// refuse with a response; its check and the save happen under one config
/// lock, so two concurrent calls can never both pass a check on stale state.
/// Worktree database records are cleared when the new version has its own data.
async fn try_persist_instance(
    state: &DaemonState,
    wire: &str,
    f: impl FnOnce(&Config, &mut ServiceInstance) -> Result<(), Response>,
) -> Result<Response, Response> {
    let mut cfg = state.config.lock().await;
    let (_, site) = parse_wire_id(wire);
    let mut next = cfg.clone();
    let inst = next
        .services
        .instances
        .entry(wire.to_string())
        .or_insert_with(|| ServiceInstance {
            site: site.clone(),
            ..ServiceInstance::default()
        });
    f(&cfg, inst)?;
    if moves_to_other_data(&cfg, &next, wire) {
        next.worktree_databases
            .retain(|record| record.database.service != wire);
    }
    match save_cfg(&next, state) {
        Response::Ok => {
            *cfg = next;
            Ok(Response::Ok)
        }
        other => Err(other),
    }
}

/// Whether uninstalling `target` leaves no installed version of `def`. Only
/// single-instance versioned engines qualify; per-site and version-less types
/// never do. Runs before anything is deleted, under the install lock, so the
/// one scan can't race an install. Installs are compared by directory identity
/// (see [`install_identity`]), so a label that differs only in case but names
/// the same directory on a case-insensitive filesystem is the same install. A
/// scan error fails closed: a warning, and the uninstall proceeds as a
/// non-last one.
fn uninstalls_last_version(
    def: &dyn ServiceDefinition,
    target: &ServiceVersion,
    dirs: &PlatformDirs,
) -> bool {
    if !def.requires_version() || !matches!(def.multiplicity(), Multiplicity::Single) {
        return false;
    }
    let Some(binary) = def.server_binary() else {
        return false;
    };
    let identity =
        |v: &ServiceVersion| install_identity(&svc_version::install_dir(dirs, def.id(), v), v);
    let target_identity = identity(target);
    let scanned = match svc_version::installed_versions(dirs, def.id(), binary) {
        Ok(versions) => Some(versions.iter().map(identity).collect::<Vec<_>>()),
        Err(e) => {
            tracing::warn!(service = def.id(), error = %e,
                "couldn't scan installed versions; uninstalling as a non-last version");
            None
        }
    };
    is_last_install(target_identity.as_ref(), scanned.as_deref())
}

/// Whether the target install (`None` when its directory is missing) is the
/// only one a scan found (`None` on a scan error; an entry is `None` when its
/// identity couldn't be read). An empty clean scan with the target directory
/// present, such as a partial install with no server binary, counts as last.
fn is_last_install<T: PartialEq>(target: Option<&T>, scanned: Option<&[Option<T>]>) -> bool {
    match (target, scanned) {
        (Some(target), Some(scanned)) => scanned.iter().all(|v| v.as_ref() == Some(target)),
        _ => false,
    }
}

/// Identity of an install directory, `None` if it isn't a readable directory:
/// its device and inode, so differently spelled paths to one directory match.
/// Symlinks aren't followed, so a linked version dir never counts as the same
/// install as its target (uninstalling it removes only the link).
#[cfg(unix)]
fn install_identity(dir: &std::path::Path, _version: &ServiceVersion) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt as _;
    std::fs::symlink_metadata(dir)
        .ok()
        .filter(std::fs::Metadata::is_dir)
        .map(|m| (m.dev(), m.ino()))
}

/// Identity of an install directory, `None` if it isn't a directory: its
/// version label folded to ASCII lowercase, matching the case-insensitive
/// comparison in [`uninstall_stops_instance`].
#[cfg(not(unix))]
fn install_identity(dir: &std::path::Path, version: &ServiceVersion) -> Option<String> {
    dir.is_dir().then(|| version.as_str().to_ascii_lowercase())
}

/// Drop the engine's config entry (clone, validate, save, commit), reporting
/// whether it is gone. A failed save warns and keeps the entry. Used after
/// uninstalling the last version and by [`clear_stale_entry`].
async fn forget_instance(def: &dyn ServiceDefinition, state: &DaemonState) -> bool {
    let mut cfg = state.config.lock().await;
    if !cfg.services.instances.contains_key(def.id()) {
        return true;
    }
    let mut next = cfg.clone();
    next.services.instances.remove(def.id());
    match save_cfg(&next, state) {
        Response::Ok => {
            *cfg = next;
            true
        }
        other => {
            tracing::warn!(service = def.id(), response = ?other,
                "couldn't save the config; keeping its config entry");
            false
        }
    }
}

/// Validate + save the config, mapping failures to a `Response::Error`.
fn save_cfg(cfg: &Config, state: &DaemonState) -> Response {
    if let Err(e) = cfg.validate() {
        return Response::Error {
            code: ErrorCode::Internal,
            message: tr!(
                state.lang(),
                "daemon-services-config-invalid",
                error = e.to_string()
            ),
        };
    }
    if let Err(e) = cfg.save(&state.config_path) {
        return Response::Error {
            code: ErrorCode::Internal,
            message: tr!(
                state.lang(),
                "daemon-services-config-persist-failed",
                error = e.to_string()
            ),
        };
    }
    Response::Ok
}

fn map_run_state(s: MgrRunState) -> ServiceRunState {
    match s {
        MgrRunState::Running => ServiceRunState::Running,
        MgrRunState::Failed => ServiceRunState::Failed,
    }
}

fn err(code: ErrorCode, message: &str) -> Response {
    Response::Error {
        code,
        message: message.to_string(),
    }
}

fn unknown_service(lang: Language, id: &str) -> Response {
    err(
        ErrorCode::NotFound,
        &tr!(
            lang,
            "daemon-services-unknown-service",
            id = format!("{id:?}")
        ),
    )
}

fn unknown_service_type(lang: Language, id: &str) -> Response {
    err(
        ErrorCode::UnknownServiceType,
        &tr!(lang, "daemon-services-unknown-type", id = format!("{id:?}")),
    )
}

fn unknown_site(lang: Language, site: &str) -> Response {
    err(
        ErrorCode::SiteNotFound,
        &tr!(
            lang,
            "daemon-services-unknown-site",
            site = format!("{site:?}")
        ),
    )
}

/// Refusal for a service that declares no override capability: Meilisearch and
/// Reverb are argv/env driven, so there is no config file to override.
fn no_override_support(lang: Language, def: &Arc<dyn ServiceDefinition>) -> Response {
    err(
        ErrorCode::InvalidPath,
        &tr!(
            lang,
            "daemon-services-no-overrides",
            name = def.display_name()
        ),
    )
}

fn service_error_response(e: &ServiceError) -> Response {
    Response::Error {
        code: service_error_code(e),
        message: e.to_string(),
    }
}

/// How many trailing non-empty log lines a start-failure message carries.
const START_FAILURE_LOG_LINES: usize = 5;

/// [`service_error_response`] plus, for an override-capable engine that gave up
/// starting, the tail of its instance log and a pointer at the hand-edited
/// override file.
///
/// A bad directive is otherwise a mystery crash-loop: the engine names the
/// offending option on stderr while it is still parsing its option file, which
/// the manager captures into the instance log, and this is the only place that
/// text reaches the caller. The lines are appended verbatim - the engine's own
/// wording is the diagnosis, and Yerd holds no table of per-engine error
/// phrasings to improve on it. Two writers append to that log (the captured
/// stderr and the engine's own logging), so the tail is labelled as a tail and
/// points at `yerd service logs` for the full picture.
///
/// Only the two give-up errors are enriched; the rest (port in use, version not
/// installed) already say what went wrong.
fn start_failure_response(
    lang: Language,
    def: &Arc<dyn ServiceDefinition>,
    wire: &str,
    e: &ServiceError,
    dirs: &PlatformDirs,
) -> Response {
    let gave_up = matches!(
        e,
        ServiceError::PermanentFailure { .. } | ServiceError::HealthCheckTimedOut { .. }
    );
    let Some(dialect) = def.override_capability().filter(|_| gave_up) else {
        return service_error_response(e);
    };
    let mut tail: Vec<String> = read_log_lines(dirs, wire)
        .unwrap_or_default()
        .into_iter()
        .filter(|l| !l.trim().is_empty())
        .rev()
        .take(START_FAILURE_LOG_LINES)
        .collect();
    tail.reverse();
    let log_block = if tail.is_empty() {
        String::new()
    } else {
        format!(
            "\n{}\n{}",
            tr!(lang, "daemon-services-log-tail"),
            tail.join("\n")
        )
    };
    let local =
        svc_version::local_override_path(dirs, def.id(), service_directives::file_ext(dialect));
    let check = tr!(
        lang,
        "daemon-services-check-override",
        path = local.display().to_string(),
        id = wire
    );
    Response::Error {
        code: service_error_code(e),
        message: format!("{e}{log_block}\n{check}"),
    }
}

fn service_error_code(e: &ServiceError) -> ErrorCode {
    match e {
        ServiceError::PortInUse { .. } | ServiceError::PortsEqual { .. } => ErrorCode::PortInUse,
        ServiceError::VersionNotInstalled { .. } => ErrorCode::NotFound,
        ServiceError::VersionUnavailable { .. }
        | ServiceError::UnsupportedPlatform { .. }
        | ServiceError::Unsupported { .. }
        | ServiceError::DatadirShared { .. } => ErrorCode::InvalidPath,
        _ => ErrorCode::Internal,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use yerd_platform::PlatformDirs;

    #[cfg(unix)]
    use crate::test_support::FakePostgres;
    use crate::test_support::{dirs_in, seed_macos_service_files, state_in};

    fn shared(dl: impl Downloader) -> Arc<dyn Downloader> {
        Arc::new(dl)
    }

    struct FakeDownloader {
        body: Option<Vec<u8>>,
    }

    #[async_trait::async_trait]
    impl Downloader for FakeDownloader {
        async fn download(&self, url: &str) -> Result<Vec<u8>, yerd_supervise::DownloadError> {
            match &self.body {
                Some(b) => Ok(b.clone()),
                None => Err(yerd_supervise::DownloadError::Transport {
                    url: url.to_owned(),
                    reason: "offline".into(),
                }),
            }
        }
    }

    fn def_of(id: &str) -> Arc<dyn ServiceDefinition> {
        registry().get(id).unwrap()
    }

    fn install_fake(dirs: &PlatformDirs, type_id: &str, version: &str) {
        let def = def_of(type_id);
        let ver: ServiceVersion = version.parse().unwrap();
        let bin = svc_version::install_dir(dirs, def.id(), &ver).join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join(def.server_binary().unwrap()), b"#!fake").unwrap();
    }

    /// Lay down a *runnable* server binary that fails the way an engine fails on
    /// a bad directive: one line on stderr, then a non-zero exit. Unlike
    /// [`install_fake`] this is really executed, so a test using it exercises
    /// the whole spawn -> attached-log -> tail path.
    #[cfg(unix)]
    fn install_failing_binary(
        dirs: &PlatformDirs,
        type_id: &str,
        version: &str,
        stderr_line: &str,
    ) {
        use std::os::unix::fs::PermissionsExt as _;
        let def = def_of(type_id);
        let path =
            svc_version::server_path(dirs, def.id(), def.server_binary().unwrap(), &ver(version));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            format!("#!/bin/sh\nprintf '%s\\n' '{stderr_line}' >&2\nexit 1\n"),
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Grab a currently-free loopback port so `ensure`'s port pre-flight passes
    /// on a machine that may already run the real service.
    fn free_port() -> u16 {
        let l = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        l.local_addr().unwrap().port()
    }

    fn ver(s: &str) -> ServiceVersion {
        s.parse().unwrap()
    }

    fn err_parts(r: Response) -> (ErrorCode, String) {
        match r {
            Response::Error { code, message } => (code, message),
            other => panic!("expected Response::Error, got {other:?}"),
        }
    }

    #[test]
    fn wire_id_round_trips() {
        assert_eq!(wire_id("redis", None), "redis");
        assert_eq!(wire_id("reverb", Some("blog")), "reverb:blog");
        assert_eq!(parse_wire_id("redis"), ("redis".to_owned(), None));
        assert_eq!(
            parse_wire_id("reverb:blog"),
            ("reverb".to_owned(), Some("blog".to_owned()))
        );
    }

    #[test]
    fn map_run_state_maps_both_variants() {
        assert_eq!(
            map_run_state(MgrRunState::Running),
            ServiceRunState::Running
        );
        assert_eq!(map_run_state(MgrRunState::Failed), ServiceRunState::Failed);
    }

    #[test]
    fn installed_versions_discovers_laid_down_binary() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        install_fake(&dirs, "mariadb", "11.4");
        assert_eq!(installed_versions("mariadb", &dirs), vec![ver("11.4")]);
        assert!(installed_versions("mysql", &dirs).is_empty());
    }

    #[test]
    fn resolve_version_errors_when_nothing_installed() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        match resolve_version(Language::En, &def_of("redis"), None, &dirs) {
            Err(Response::Error { code, message }) => {
                assert_eq!(code, ErrorCode::NotFound);
                assert!(message.contains("redis"));
                assert!(
                    message.contains("`yerd service install redis <version>`"),
                    "{message}"
                );
                assert!(message.contains("`yerd service available`"), "{message}");
            }
            other => panic!("expected NotFound error, got {other:?}"),
        }
    }

    #[test]
    fn resolve_version_prefers_configured_then_latest() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        install_fake(&dirs, "postgres", "16.2");
        install_fake(&dirs, "postgres", "17.0");
        assert_eq!(
            resolve_version(Language::En, &def_of("postgres"), Some("16.2"), &dirs).unwrap(),
            ver("16.2")
        );
        assert_eq!(
            resolve_version(Language::En, &def_of("postgres"), Some("99.0"), &dirs).unwrap(),
            ver("17.0")
        );
    }

    #[test]
    fn reserved_ports_includes_defaults_and_infra() {
        let mut cfg = Config::default();
        cfg.services
            .instances
            .insert("redis".to_string(), ServiceInstance::default());
        let r = reserved_ports(&cfg);
        assert!(r.contains(&6379), "redis default port reserved: {r:?}");
        assert!(r.contains(&cfg.dns_port));
        assert!(r.contains(&cfg.ports.http));
    }

    #[test]
    fn reserved_ports_includes_laravel_rust_ports() {
        let mut cfg = Config::default();
        cfg.laravel_rust.parked.insert("/srv/app".to_string(), 8100);
        cfg.laravel_rust.linked.insert("api".to_string(), 8101);
        let r = reserved_ports(&cfg);
        assert!(r.contains(&8100), "{r:?}");
        assert!(r.contains(&8101), "{r:?}");
    }

    #[test]
    fn reserved_ports_includes_laravel_go_ports() {
        let mut cfg = Config::default();
        cfg.laravel_go.parked.insert("/srv/shop".to_string(), 8102);
        cfg.laravel_go.linked.insert("api".to_string(), 8103);
        let r = reserved_ports(&cfg);
        assert!(r.contains(&8102), "{r:?}");
        assert!(r.contains(&8103), "{r:?}");
    }

    #[test]
    fn pick_free_port_skips_reserved() {
        let mut reserved = BTreeSet::new();
        reserved.insert(8080);
        let p = pick_free_port(8080, &reserved).unwrap();
        assert_ne!(p, 8080);
        assert!(p >= 8081);
    }

    #[tokio::test]
    async fn service_statuses_lists_single_instance_types_always() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let statuses = service_statuses(&state).await;
        assert_eq!(statuses.len(), registry().single_instance().count());
        for s in &statuses {
            assert_eq!(s.state, ServiceRunState::Stopped);
            assert!(!s.enabled);
        }
        let mysql = statuses.iter().find(|s| s.service == "mysql").unwrap();
        assert!(mysql.supports_databases);
        assert_eq!(mysql.type_id, "mysql");
        let redis = statuses.iter().find(|s| s.service == "redis").unwrap();
        assert!(!redis.supports_databases);
    }

    #[tokio::test]
    async fn service_statuses_includes_configured_per_site_instances() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        {
            let mut cfg = state.config.lock().await;
            cfg.services.instances.insert(
                "reverb:blog".to_string(),
                ServiceInstance {
                    site: Some("blog".to_string()),
                    port: Some(8081),
                    enabled: false,
                    ..ServiceInstance::default()
                },
            );
        }
        let statuses = service_statuses(&state).await;
        let reverb = statuses
            .iter()
            .find(|s| s.service == "reverb:blog")
            .unwrap();
        assert_eq!(reverb.type_id, "reverb");
        assert_eq!(reverb.site.as_deref(), Some("blog"));
        assert_eq!(reverb.port, 8081);
    }

    #[tokio::test]
    async fn available_services_excludes_versionless_types() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = FakeDownloader {
            body: Some(b"{\"schema\":1,\"services\":{}}".to_vec()),
        };
        match available_services_for(&state, &shared(dl), Ok(test_host()), Ok(ES_HOST)).await {
            Response::AvailableServices { services } => {
                assert!(services.iter().all(|s| s.service != "reverb"));
                let mongodb = services.iter().find(|s| s.service == "mongodb").unwrap();
                assert!(mongodb.available.is_empty());
                assert_eq!(
                    services.len(),
                    registry().iter().filter(|d| d.requires_version()).count()
                );
            }
            other => panic!("expected AvailableServices, got {other:?}"),
        }
    }

    /// Serves `MongoDB`'s feed from a fixture and an empty `services.json` for
    /// every other URL.
    /// A fixed Ubuntu 22.04 host, so the MongoDB listing tests never depend on
    /// the machine's own `os-release`.
    /// A host Elastic publishes builds for, so the Elasticsearch feed tests
    /// don't depend on the machine running them.
    const ES_HOST: (yerd_services::Os, yerd_services::Arch) =
        (yerd_services::Os::Linux, yerd_services::Arch::X86_64);

    fn test_host() -> MongoHost {
        MongoHost::Linux {
            arch: yerd_services::Arch::X86_64,
            os_release: Some(yerd_services::mongodb::parse_os_release(
                "ID=ubuntu\nVERSION_ID=\"22.04\"\n",
            )),
        }
    }

    struct MongoFeedDownloader;

    #[async_trait::async_trait]
    impl Downloader for MongoFeedDownloader {
        async fn download(&self, url: &str) -> Result<Vec<u8>, yerd_supervise::DownloadError> {
            if url == yerd_services::mongodb::MONGODB_FEED_URL {
                Ok(mongodb_feed_fixture())
            } else {
                Ok(b"{\"schema\":1,\"services\":{}}".to_vec())
            }
        }
    }

    /// A feed whose builds fit every CI host: macOS on both CPUs directly, and
    /// Linux (Ubuntu 22.04+, Debian 12+ or an unrecognised distro) through the
    /// `ubuntu2204` fallback.
    fn mongodb_feed_fixture() -> Vec<u8> {
        let builds = |v: &str| {
            let mut out = Vec::new();
            for arch in ["arm64", "x86_64"] {
                out.push(serde_json::json!({
                    "edition": "base", "target": "macos", "arch": arch,
                    "archive": {"url": format!("https://fastdl.mongodb.org/osx/m-{arch}-{v}.tgz"), "sha256": "ab"}
                }));
            }
            for arch in ["aarch64", "x86_64"] {
                out.push(serde_json::json!({
                    "edition": "targeted", "target": "ubuntu2204", "arch": arch,
                    "archive": {"url": format!("https://fastdl.mongodb.org/linux/m-{arch}-{v}.tgz"), "sha256": "ab"}
                }));
            }
            out
        };
        serde_json::to_vec(&serde_json::json!({
            "versions": [
                {"version": "8.0.38", "production_release": true, "downloads": builds("8.0.38")},
                {"version": "8.3.0-rc1", "production_release": false, "downloads": builds("8.3.0-rc1")},
                {"version": "7.0.48", "production_release": true, "downloads": builds("7.0.48")}
            ]
        }))
        .unwrap()
    }

    #[tokio::test]
    async fn available_labels_lists_mongodb_from_its_own_feed() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let labels = available_labels_for(
            &state,
            "mongodb",
            &shared(MongoFeedDownloader),
            Ok(test_host()),
            Ok(ES_HOST),
        )
        .await
        .unwrap();
        assert_eq!(labels, vec!["7.0.48".to_owned(), "8.0.38".to_owned()]);
    }

    #[tokio::test]
    async fn available_labels_reports_an_unreachable_mongodb_feed() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = FakeDownloader { body: None };
        let err =
            available_labels_for(&state, "mongodb", &shared(dl), Ok(test_host()), Ok(ES_HOST))
                .await
                .unwrap_err();
        assert!(err.contains("MongoDB's downloads feed"), "{err}");
    }

    #[tokio::test]
    async fn addable_service_types_carries_mongodb_versions_and_notice() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        match addable_service_types_for(
            &state,
            &shared(MongoFeedDownloader),
            Ok(test_host()),
            Ok(ES_HOST),
        )
        .await
        {
            Response::AddableServices { types } => {
                for t in &types {
                    match t.type_id.as_str() {
                        "mongodb" => {
                            assert_eq!(t.available_versions, vec!["7.0.48", "8.0.38"]);
                            assert_eq!(
                                t.license_notice.as_deref(),
                                Some(tr!(Language::En, "common-mongodb-license-notice").as_str())
                            );
                        }
                        "elasticsearch" => assert_eq!(
                            t.license_notice.as_deref(),
                            Some(tr!(Language::En, "common-elasticsearch-license-notice").as_str())
                        ),
                        _ => assert_eq!(t.license_notice, None, "{}", t.type_id),
                    }
                }
                assert!(types.iter().any(|t| t.type_id == "mongodb"));
            }
            other => panic!("expected AddableServices, got {other:?}"),
        }
    }

    fn postgres_listing(versions: &[&str]) -> Vec<u8> {
        let (os, arch) = current_os_arch().unwrap();
        let token = yerd_services::platform_token(os, arch);
        let rows: Vec<String> = versions
            .iter()
            .map(|ver| format!(r#"{{"version":"{ver}","platforms":["{token}"]}}"#))
            .collect();
        format!(
            r#"{{"schema":1,"services":{{"postgres":{{"versions":[{}]}}}}}}"#,
            rows.join(",")
        )
        .into_bytes()
    }

    const POSTGRES_PATCHES: &[&str] = &[
        "17.10",
        "17.10-full",
        "17.12",
        "17.12-full",
        "18.4",
        "18.4-full",
        "18.7",
        "18.7-full",
    ];

    const POSTGRES_LATEST: &[&str] = &["17.12-full", "17.12", "18.7-full", "18.7"];

    #[tokio::test]
    async fn available_services_offers_the_newest_patch_of_each_line() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = FakeDownloader {
            body: Some(postgres_listing(POSTGRES_PATCHES)),
        };
        match available_services_for(&state, &shared(dl), Ok(test_host()), Ok(ES_HOST)).await {
            Response::AvailableServices { services } => {
                let postgres = services.iter().find(|s| s.service == "postgres").unwrap();
                assert_eq!(postgres.available.len(), POSTGRES_PATCHES.len());
                assert_eq!(postgres.latest, POSTGRES_LATEST);
            }
            other => panic!("expected AvailableServices, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn addable_service_types_offers_the_newest_patch_of_each_line() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = FakeDownloader {
            body: Some(postgres_listing(POSTGRES_PATCHES)),
        };
        match addable_service_types_for(&state, &shared(dl), Ok(test_host()), Ok(ES_HOST)).await {
            Response::AddableServices { types } => {
                let postgres = types.iter().find(|t| t.type_id == "postgres").unwrap();
                assert_eq!(postgres.available_versions.len(), POSTGRES_PATCHES.len());
                assert_eq!(postgres.latest_versions, POSTGRES_LATEST);
                let reverb = types.iter().find(|t| t.type_id == "reverb").unwrap();
                assert!(reverb.latest_versions.is_empty());
            }
            other => panic!("expected AddableServices, got {other:?}"),
        }
    }

    /// How a [`SplitDownloader`] answers one URL.
    #[derive(Clone)]
    enum Reply {
        Body(Vec<u8>),
        Offline,
        Hang,
    }

    /// Answers `MongoDB`'s feed URL with `mongodb_feed` and every other URL
    /// (Yerd's listing) with `other`.
    struct SplitDownloader {
        mongodb_feed: Reply,
        other: Reply,
    }

    #[async_trait::async_trait]
    impl Downloader for SplitDownloader {
        async fn download(&self, url: &str) -> Result<Vec<u8>, yerd_supervise::DownloadError> {
            let reply = if url == yerd_services::mongodb::MONGODB_FEED_URL {
                &self.mongodb_feed
            } else {
                &self.other
            };
            match reply {
                Reply::Body(body) => Ok(body.clone()),
                Reply::Offline => Err(yerd_supervise::DownloadError::Transport {
                    url: url.to_owned(),
                    reason: "offline".into(),
                }),
                Reply::Hang => std::future::pending().await,
            }
        }
    }

    fn empty_listing() -> Reply {
        Reply::Body(b"{\"schema\":1,\"services\":{}}".to_vec())
    }

    /// Each source failing (or hanging past the timeout) only empties its own
    /// engines; both failing is an error naming both.
    #[tokio::test(start_paused = true)]
    async fn available_services_keeps_each_source_independent() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let feed = || Reply::Body(mongodb_feed_fixture());
        let cases: Vec<(&str, SplitDownloader, Option<Vec<&str>>)> = vec![
            (
                "both reachable",
                SplitDownloader {
                    mongodb_feed: feed(),
                    other: empty_listing(),
                },
                Some(vec!["7.0.48", "8.0.38"]),
            ),
            (
                "listing offline",
                SplitDownloader {
                    mongodb_feed: feed(),
                    other: Reply::Offline,
                },
                Some(vec!["7.0.48", "8.0.38"]),
            ),
            (
                "mongodb offline",
                SplitDownloader {
                    mongodb_feed: Reply::Offline,
                    other: empty_listing(),
                },
                Some(vec![]),
            ),
            (
                "mongodb hangs",
                SplitDownloader {
                    mongodb_feed: Reply::Hang,
                    other: empty_listing(),
                },
                Some(vec![]),
            ),
            (
                "both offline",
                SplitDownloader {
                    mongodb_feed: Reply::Offline,
                    other: Reply::Offline,
                },
                None,
            ),
        ];
        for (label, dl, want) in cases {
            match (
                available_services_for(&state, &shared(dl), Ok(test_host()), Ok(ES_HOST)).await,
                want,
            ) {
                (Response::AvailableServices { services }, Some(want)) => {
                    let mongodb = services.iter().find(|s| s.service == "mongodb").unwrap();
                    assert_eq!(mongodb.available, want, "{label}");
                    assert!(
                        services
                            .iter()
                            .filter(|s| s.service != "mongodb")
                            .all(|s| s.available.is_empty()),
                        "{label}"
                    );
                }
                (Response::Error { message, .. }, None) => {
                    assert!(
                        message.contains("services distribution"),
                        "{label}: {message}"
                    );
                    assert!(
                        message.contains("MongoDB's downloads feed"),
                        "{label}: {message}"
                    );
                }
                (other, want) => panic!("{label}: got {other:?}, wanted {want:?}"),
            }
        }
    }

    #[tokio::test(start_paused = true)]
    async fn mongodb_feed_versions_gives_up_after_the_timeout() {
        let dl = SplitDownloader {
            mongodb_feed: Reply::Hang,
            other: empty_listing(),
        };
        let started = tokio::time::Instant::now();
        let err = mongodb_feed_versions(Language::En, &dl, Ok(test_host()), MONGODB_FEED_TIMEOUT)
            .await
            .unwrap_err();
        assert!(err.contains("no answer within 10s"), "{err}");
        assert_eq!(started.elapsed(), MONGODB_FEED_TIMEOUT);
    }

    #[tokio::test(start_paused = true)]
    async fn addable_service_types_survives_a_hanging_mongodb_feed() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = SplitDownloader {
            mongodb_feed: Reply::Hang,
            other: empty_listing(),
        };
        match addable_service_types_for(&state, &shared(dl), Ok(test_host()), Ok(ES_HOST)).await {
            Response::AddableServices { types } => {
                let mongodb = types.iter().find(|t| t.type_id == "mongodb").unwrap();
                assert!(mongodb.available_versions.is_empty());
            }
            other => panic!("expected AddableServices, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn addable_service_types_survives_an_unreachable_mongodb_feed() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = FakeDownloader { body: None };
        match addable_service_types_for(&state, &shared(dl), Ok(test_host()), Ok(ES_HOST)).await {
            Response::AddableServices { types } => {
                let mongodb = types.iter().find(|t| t.type_id == "mongodb").unwrap();
                assert!(mongodb.available_versions.is_empty());
            }
            other => panic!("expected AddableServices, got {other:?}"),
        }
    }

    fn stage_versitygw(dirs: &PlatformDirs) -> (PathBuf, PathBuf, PathBuf) {
        let def = def_of("versitygw");
        let v: ServiceVersion = "1.7.0".parse().unwrap();
        let bin = svc_version::server_path(dirs, def.id(), def.server_binary().unwrap(), &v);
        std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
        std::fs::write(&bin, b"#!/bin/sh\n").unwrap();
        let datadir = svc_version::datadir(dirs, def.id(), def.datadir_scope(), &v);
        std::fs::create_dir_all(datadir.join("media")).unwrap();
        credentials::load_or_create(dirs, def.id()).unwrap();
        let creds = svc_version::credentials_path(dirs, def.id());
        (svc_version::install_dir(dirs, def.id(), &v), datadir, creds)
    }

    #[tokio::test]
    async fn uninstall_versitygw_without_purge_keeps_datadir_and_credentials() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (install, datadir, creds) = stage_versitygw(&state.dirs);
        let log = svc_version::log_path(&state.dirs, "versitygw");
        std::fs::write(&log, b"started\n").unwrap();
        let before = std::fs::read_to_string(&creds).unwrap();
        assert!(matches!(
            uninstall_service("versitygw", "1.7.0", false, &state).await,
            Response::Ok
        ));
        assert!(!install.exists());
        assert!(datadir.join("media").is_dir());
        assert_eq!(std::fs::read_to_string(&creds).unwrap(), before);
        assert!(log.is_file());
    }

    #[tokio::test]
    async fn uninstall_versitygw_with_purge_removes_datadir_and_credentials() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (install, datadir, creds) = stage_versitygw(&state.dirs);
        assert!(matches!(
            uninstall_service("versitygw", "1.7.0", true, &state).await,
            Response::Ok
        ));
        assert!(!install.exists());
        assert!(!datadir.exists());
        assert!(!creds.exists());
    }

    #[tokio::test]
    async fn uninstall_versitygw_purge_is_refused_while_another_version_is_installed() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (install, datadir, creds) = stage_versitygw(&state.dirs);
        install_fake(&state.dirs, "versitygw", "1.8.0");
        seed_instance(&state, "versitygw", "1.7.0").await;
        match uninstall_service("versitygw", "1.7.0", true, &state).await {
            Response::Error { code, message } => {
                assert_eq!(code, ErrorCode::InvalidPath);
                assert!(message.contains("1.8.0"), "{message}");
                assert!(message.contains("without deleting its data"), "{message}");
            }
            other => panic!("expected refusal, got {other:?}"),
        }
        assert!(install.is_dir());
        assert!(datadir.join("media").is_dir());
        assert!(creds.is_file());
        assert!(state
            .config
            .lock()
            .await
            .services
            .instances
            .contains_key("versitygw"));
    }

    async fn seed_instance(state: &DaemonState, service: &str, version: &str) {
        state.config.lock().await.services.instances.insert(
            service.to_owned(),
            ServiceInstance {
                version: Some(version.to_owned()),
                enabled: true,
                ..ServiceInstance::default()
            },
        );
    }

    type ForgetCase<'a> = (&'a str, &'a [&'a str], &'a str, bool, bool);

    #[tokio::test]
    async fn uninstall_forgets_the_instance_only_with_its_last_version() {
        let cases: [ForgetCase<'_>; 4] = [
            ("versitygw", &["1.7.0"], "1.7.0", false, false),
            ("versitygw", &["1.7.0"], "1.7.0", true, false),
            ("versitygw", &["1.7.0", "1.8.0"], "1.7.0", false, true),
            ("meilisearch", &["1.10.0", "1.11.0"], "1.10.0", true, true),
        ];
        for (service, installed, target, purge, want_entry) in cases {
            let tmp = tempfile::tempdir().unwrap();
            let state = state_in(tmp.path());
            for version in installed {
                install_fake(&state.dirs, service, version);
            }
            seed_instance(&state, service, target).await;
            let resp = uninstall_service(service, target, purge, &state).await;
            assert!(matches!(resp, Response::Ok), "{service} {target}: {resp:?}");
            let cfg = state.config.lock().await;
            let entry = cfg.services.instances.get(service);
            assert_eq!(entry.is_some(), want_entry, "{service} {installed:?}");
            if let Some(entry) = entry {
                assert_eq!(entry.version.as_deref(), Some(target));
                assert!(entry.enabled);
            } else {
                let saved = yerd_config::Config::load(&state.config_path).unwrap();
                assert!(!saved.services.instances.contains_key(service));
            }
        }
    }

    #[tokio::test]
    async fn uninstalling_the_last_version_or_purging_forgets_worktree_databases() {
        let owner = crate::db_clone::DatabaseOwner {
            repo: "/code/shop".to_owned(),
            branch: "a".to_owned(),
        };
        let cases: [(&str, &[&str], bool, bool); 3] = [
            ("mysql", &["8.4.0"], false, false),
            ("mysql", &["8.4.0", "9.0.0"], false, true),
            ("postgres", &["16.0", "17.0"], true, false),
        ];
        for (service, installed, purge, kept) in cases {
            let tmp = tempfile::tempdir().unwrap();
            let state = state_in(tmp.path());
            for version in installed {
                install_fake(&state.dirs, service, version);
            }
            for recorded in [service, "mariadb"] {
                crate::db_clone::record(&state, recorded, "shop_a", &owner, true)
                    .await
                    .unwrap();
            }
            let first = installed.first().unwrap();
            let resp = uninstall_service(service, first, purge, &state).await;
            assert!(matches!(resp, Response::Ok), "{installed:?}: {resp:?}");
            let cfg = state.config.lock().await;
            let left = |service: &str| {
                let mut records = cfg.worktree_databases.iter();
                records.any(|record| record.database.service == service)
            };
            assert_eq!(left(service), kept, "{installed:?} {purge}");
            assert!(left("mariadb"));
        }
    }

    #[tokio::test]
    async fn uninstall_succeeds_and_keeps_the_entry_when_the_config_save_fails() {
        for purge in [false, true] {
            let tmp = tempfile::tempdir().unwrap();
            let state = state_in(tmp.path());
            stage_versitygw(&state.dirs);
            let log = svc_version::log_path(&state.dirs, "versitygw");
            std::fs::write(&log, b"started\n").unwrap();
            seed_instance(&state, "versitygw", "1.7.0").await;
            std::fs::create_dir_all(&state.config_path).unwrap();
            let resp = uninstall_service("versitygw", "1.7.0", purge, &state).await;
            assert!(matches!(resp, Response::Ok), "purge {purge}: {resp:?}");
            assert!(
                state
                    .config
                    .lock()
                    .await
                    .services
                    .instances
                    .contains_key("versitygw"),
                "purge {purge}"
            );
            assert!(log.is_file(), "purge {purge}");
        }
    }

    type LastInstallCase = (&'static str, Option<u32>, Option<Vec<Option<u32>>>, bool);

    #[test]
    fn is_last_install_only_when_every_scanned_install_is_the_target_dir() {
        let cases: [LastInstallCase; 7] = [
            ("only the target dir", Some(1), Some(vec![Some(1)]), true),
            (
                "case-variant label, same dir",
                Some(1),
                Some(vec![Some(1), Some(1)]),
                true,
            ),
            (
                "another distinct dir",
                Some(1),
                Some(vec![Some(1), Some(2)]),
                false,
            ),
            (
                "unreadable other install",
                Some(1),
                Some(vec![Some(1), None]),
                false,
            ),
            ("scan error", Some(1), None, false),
            ("target dir missing", None, Some(vec![]), false),
            (
                "empty scan, target dir present",
                Some(1),
                Some(vec![]),
                true,
            ),
        ];
        for (label, target, scanned, want) in cases {
            assert_eq!(
                is_last_install(target.as_ref(), scanned.as_deref()),
                want,
                "{label}"
            );
        }
    }

    #[tokio::test]
    async fn add_is_unblocked_after_uninstalling_the_last_version() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "versitygw", "1.7.0");
        seed_instance(&state, "versitygw", "1.7.0").await;
        let def = def_of("versitygw");
        match check_instance_absent(&*def, "versitygw", state.lang(), &state).await {
            Err(Response::Error { code, .. }) => {
                assert_eq!(code, ErrorCode::InstanceAlreadyExists);
            }
            other => panic!("expected InstanceAlreadyExists, got {other:?}"),
        }
        assert!(matches!(
            uninstall_service("versitygw", "1.7.0", false, &state).await,
            Response::Ok
        ));
        assert!(
            check_instance_absent(&*def, "versitygw", state.lang(), &state)
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn purge_of_the_last_version_leaves_no_service_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        stage_versitygw(&state.dirs);
        let log = svc_version::log_path(&state.dirs, "versitygw");
        std::fs::write(&log, b"started\n").unwrap();
        std::fs::write(svc_version::config_path(&state.dirs, "versitygw"), b"conf").unwrap();
        assert!(matches!(
            uninstall_service("versitygw", "1.7.0", true, &state).await,
            Response::Ok
        ));
        assert!(!svc_version::service_root(&state.dirs, "versitygw").exists());
        assert!(!log.parent().unwrap().exists());
    }

    #[tokio::test]
    async fn purge_of_the_last_version_keeps_data_retained_for_another_version() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let def = def_of("postgres");
        install_fake(&state.dirs, "postgres", "17.2");
        let older: ServiceVersion = "16.4".parse().unwrap();
        let kept = svc_version::datadir(&state.dirs, "postgres", def.datadir_scope(), &older)
            .join("PG_VERSION");
        std::fs::create_dir_all(kept.parent().unwrap()).unwrap();
        std::fs::write(&kept, b"16").unwrap();
        let log = svc_version::log_path(&state.dirs, "postgres");
        std::fs::create_dir_all(log.parent().unwrap()).unwrap();
        std::fs::write(&log, b"started\n").unwrap();
        seed_instance(&state, "postgres", "17.2").await;
        assert!(matches!(
            uninstall_service("postgres", "17.2", true, &state).await,
            Response::Ok
        ));
        assert!(kept.is_file());
        assert!(!log.exists());
        assert!(!state
            .config
            .lock()
            .await
            .services
            .instances
            .contains_key("postgres"));
    }

    type StopCase<'a> = (Option<(Option<&'a str>, bool)>, &'a str, bool, bool);

    #[test]
    fn uninstall_stops_only_the_instance_running_the_target() {
        let v = |s: &str| s.parse::<ServiceVersion>().unwrap();
        let cases: &[StopCase] = &[
            (None, "17.2", false, false),
            (None, "17.2", true, false),
            (Some((None, true)), "17.2", false, true),
            (Some((Some("17.2"), true)), "17.2", false, true),
            (Some((Some("17-full"), true)), "17-FULL", false, true),
            (Some((Some("17.5"), true)), "17.2", false, false),
            (Some((Some("17.5"), true)), "17.2", true, false),
            (Some((Some("17-full"), true)), "17", false, false),
            (Some((Some("17.5"), false)), "17.2", false, false),
            (Some((Some("17.5"), false)), "17.2", true, true),
        ];
        for (running, target, purge, want) in cases {
            let running = running.map(|(r, installed)| (r.map(v), installed));
            assert_eq!(
                uninstall_stops_instance(running.as_ref(), &v(target), *purge),
                *want,
                "{running:?} {target} purge {purge}"
            );
        }
    }

    #[tokio::test]
    async fn purge_waits_for_an_install_in_progress() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (install, datadir, _) = stage_versitygw(&state.dirs);
        let guard = service_install::install_lock().await;
        let uninstall = uninstall_service("versitygw", "1.7.0", true, &state);
        tokio::pin!(uninstall);
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(50), &mut uninstall)
                .await
                .is_err()
        );
        assert!(install.is_dir());
        install_fake(&state.dirs, "versitygw", "1.8.0");
        drop(guard);
        match uninstall.await {
            Response::Error { code, message } => {
                assert_eq!(code, ErrorCode::InvalidPath);
                assert!(message.contains("1.8.0"), "{message}");
            }
            other => panic!("expected refusal, got {other:?}"),
        }
        assert!(install.is_dir());
        assert!(datadir.join("media").is_dir());
    }

    #[tokio::test]
    async fn stop_service_does_not_change_autostart() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        {
            let mut cfg = state.config.lock().await;
            cfg.services.instances.insert(
                "redis".to_string(),
                ServiceInstance {
                    enabled: true,
                    ..ServiceInstance::default()
                },
            );
        }
        assert!(matches!(stop_service("redis", &state).await, Response::Ok));
        let cfg = state.config.lock().await;
        assert!(
            cfg.services.instances.get("redis").unwrap().enabled,
            "stop must not clear the autostart flag"
        );
    }

    #[tokio::test]
    async fn set_service_autostart_persists() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "redis", "8");
        assert!(matches!(
            set_service_autostart("redis", false, &state).await,
            Response::Ok
        ));
        let cfg = state.config.lock().await;
        assert!(!cfg.services.instances.get("redis").unwrap().enabled);
    }

    #[tokio::test]
    async fn unknown_service_type_is_reported() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = FakeDownloader { body: None };
        let (code, _) =
            err_parts(add_service("nope", None, None, None, Some(true), &state, &dl).await);
        assert_eq!(code, ErrorCode::UnknownServiceType);
    }

    /// Errors render in the state's configured language: an unknown type and a
    /// version-less install both come back in French when the cell is `Fr`.
    #[tokio::test]
    async fn errors_render_in_the_configured_language() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        state.language.set(Language::Fr);
        let dl = FakeDownloader { body: None };
        let (code, message) =
            err_parts(add_service("nope", None, None, None, Some(true), &state, &dl).await);
        assert_eq!(code, ErrorCode::UnknownServiceType);
        assert_eq!(message, "type de service inconnu \"nope\"");
        let (_, message) = err_parts(start_service("redis", &state).await);
        assert!(message.starts_with("aucune version de "), "{message}");
        assert!(
            message.ends_with(
                "exécutez `yerd service install redis <version>` (voir `yerd service available`)"
            ),
            "{message}"
        );
    }

    #[tokio::test]
    async fn set_service_port_persists_port() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "mysql", "9.7");
        assert!(matches!(
            set_service_port("mysql", 13306, false, &state).await,
            Response::Ok
        ));
        let cfg = state.config.lock().await;
        assert_eq!(
            cfg.services.instances.get("mysql").unwrap().port,
            Some(13306)
        );
    }

    #[tokio::test]
    async fn persist_instance_leaves_config_unchanged_when_validation_fails() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let before = {
            let mut cfg = state.config.lock().await;
            cfg.lan_ports.parked.insert("/srv/shop".to_owned(), 13306);
            cfg.clone()
        };

        let result = persist_instance(&state, "mysql", |inst| inst.port = Some(13306)).await;

        assert!(matches!(result, Err(Response::Error { .. })));
        assert_eq!(*state.config.lock().await, before);
        assert!(!state.config_path.exists());
    }

    #[tokio::test]
    async fn a_version_with_its_own_data_clears_the_worktree_database_records() {
        for (wire, from, to, kept) in [
            ("postgres", "16.4", "17.2", false),
            ("postgres", "17.2", "17.5", true),
            ("mysql", "8.4", "9.7", true),
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let state = state_in(tmp.path());
            let owner = crate::db_clone::DatabaseOwner {
                repo: "/code/shop".to_owned(),
                branch: "a".to_owned(),
            };
            let set = |version: &'static str| {
                persist_instance(&state, wire, move |inst| {
                    inst.version = Some(version.to_owned());
                })
            };
            set(from).await.unwrap();
            for service in [wire, "mariadb"] {
                crate::db_clone::record(&state, service, "shop_a", &owner, true)
                    .await
                    .unwrap();
            }
            set(to).await.unwrap();
            let cfg = state.config.lock().await;
            let services: Vec<&str> = cfg
                .worktree_databases
                .iter()
                .map(|record| record.database.service.as_str())
                .collect();
            let want: &[&str] = if kept {
                &[wire, "mariadb"]
            } else {
                &["mariadb"]
            };
            assert_eq!(services, want, "{wire} {from} to {to}");
        }
    }

    /// A `PostgreSQL` 16.4 with the complete record `shop_a`.
    #[cfg(unix)]
    async fn postgres_with_a_record(state: &DaemonState) -> FakePostgres {
        let postgres = FakePostgres::configure(state, "16.4").await;
        let owner = crate::db_clone::DatabaseOwner {
            repo: "/code/shop".to_owned(),
            branch: "a".to_owned(),
        };
        crate::db_clone::record(state, "postgres", "shop_a", &owner, true)
            .await
            .unwrap();
        postgres
    }

    #[cfg(unix)]
    async fn records(state: &DaemonState) -> usize {
        state.config.lock().await.worktree_databases.len()
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn records_are_cleared_before_an_engine_starts_on_other_data() {
        for (to, kept) in [("16.9", 1), ("17.2", 0)] {
            let tmp = tempfile::tempdir().unwrap();
            let state = state_in(tmp.path());
            let postgres = postgres_with_a_record(&state).await;
            let busy = state.db_ops.try_acquire("postgres", "other").unwrap();
            if kept == 0 {
                let (code, message) = err_parts(postgres.change_to(&state, to, "true").await);
                assert_eq!(code, ErrorCode::AlreadyExists, "{message}");
                assert!(!postgres.started());
                assert_eq!(records(&state).await, 1);
                drop(busy);
            }
            let changed = postgres.change_to(&state, to, "true").await;
            assert!(matches!(changed, Response::Ok), "{changed:?}");
            assert!(postgres.started());
            assert_eq!(records(&state).await, kept, "{to}");
            assert_eq!(entry(&state, "postgres").await.version.as_deref(), Some(to));
            stop_service("postgres", &state).await;
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn an_engine_never_starts_on_other_data_while_records_cannot_be_cleared() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let postgres = postgres_with_a_record(&state).await;
        install_fake(&state.dirs, "postgres", "17.2");
        std::fs::remove_file(&state.config_path).unwrap();
        std::fs::create_dir_all(state.config_path.join("blocked")).unwrap();

        let started = start_service_at("postgres", Some("17.2"), &state).await;
        assert!(matches!(started, Response::Error { .. }), "{started:?}");
        let changed = postgres.change_to(&state, "17.2", "true").await;
        assert!(matches!(changed, Response::Error { .. }), "{changed:?}");
        assert!(!postgres.started());
        assert!(state.service_manager.lock().await.snapshots().is_empty());
        assert_eq!(records(&state).await, 1);
        let version = entry(&state, "postgres").await.version;
        assert_eq!(version.as_deref(), Some("16.4"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_version_that_runs_but_cannot_be_saved_leaves_no_record() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let postgres = postgres_with_a_record(&state).await;
        let config = state.config_path.display();
        let block = format!("rm -f '{config}'; mkdir -p '{config}/blocked'");
        let changed = postgres.change_to(&state, "17.2", &block).await;
        assert!(matches!(changed, Response::Error { .. }), "{changed:?}");
        assert!(runs_version(&state, "postgres", &ver("17.2")).await);
        assert_eq!(records(&state).await, 0);
        stop_service("postgres", &state).await;
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_purge_is_refused_untouched_until_the_records_are_cleared() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        postgres_with_a_record(&state).await;
        install_fake(&state.dirs, "postgres", "16.4");
        let scope = def_of("postgres").datadir_scope();
        let data = svc_version::datadir(&state.dirs, "postgres", scope, &ver("16.4"));
        std::fs::create_dir_all(&data).unwrap();
        let untouched =
            || data.is_dir() && installed_versions("postgres", &state.dirs) == vec![ver("16.4")];

        let busy = state.db_ops.try_acquire("postgres", "other").unwrap();
        for purge in [true, false] {
            let (code, _) = err_parts(uninstall_service("postgres", "16.4", purge, &state).await);
            assert_eq!(code, ErrorCode::AlreadyExists);
            assert!(untouched());
        }
        drop(busy);

        let saved = std::fs::read(&state.config_path).unwrap();
        std::fs::remove_file(&state.config_path).unwrap();
        std::fs::create_dir_all(state.config_path.join("blocked")).unwrap();
        for purge in [true, false] {
            let (code, _) = err_parts(uninstall_service("postgres", "16.4", purge, &state).await);
            assert_eq!(code, ErrorCode::Internal);
            assert!(untouched());
            assert_eq!(records(&state).await, 1);
        }
        std::fs::remove_dir_all(&state.config_path).unwrap();
        std::fs::write(&state.config_path, saved).unwrap();

        let purged = uninstall_service("postgres", "16.4", true, &state).await;
        assert!(matches!(purged, Response::Ok), "{purged:?}");
        assert!(!data.exists());
        let postgres = FakePostgres::configure(&state, "16.4").await;
        let installed = postgres.change_to(&state, "16.4", "true").await;
        assert!(matches!(installed, Response::Ok), "{installed:?}");
        assert_eq!(records(&state).await, 0);
        let saved = Config::load(&state.config_path).unwrap();
        assert!(saved.worktree_databases.is_empty());
        stop_service("postgres", &state).await;
    }

    fn overrides_of(r: Response) -> BTreeMap<String, String> {
        match r {
            Response::ServiceOverrides { overrides } => overrides,
            other => panic!("expected Response::ServiceOverrides, got {other:?}"),
        }
    }

    fn one_override(key: &str, value: &str) -> BTreeMap<String, String> {
        BTreeMap::from([(key.to_string(), value.to_string())])
    }

    #[tokio::test]
    async fn set_service_overrides_persists_and_reads_back() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "mysql", "9.7");
        assert!(matches!(
            set_service_overrides("mysql", one_override("max_connections", " 500 "), &state).await,
            Response::Ok
        ));
        assert_eq!(
            overrides_of(service_overrides("mysql", &state).await),
            one_override("max_connections", "500")
        );
    }

    #[tokio::test]
    async fn service_overrides_is_empty_for_an_unconfigured_instance() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        assert!(overrides_of(service_overrides("postgres", &state).await).is_empty());
    }

    #[tokio::test]
    async fn set_service_overrides_refuses_a_reserved_key_with_its_hint() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (code, message) = err_parts(
            set_service_overrides("mysql", one_override("bind_address", "0.0.0.0"), &state).await,
        );
        assert_eq!(code, ErrorCode::InvalidPath);
        assert!(
            message.contains("bind_address is managed by Yerd: Yerd pins this service to loopback"),
            "{message}"
        );
        let cfg = state.config.lock().await;
        assert!(!cfg.services.instances.contains_key("mysql"));
    }

    #[tokio::test]
    async fn set_service_overrides_refuses_a_bad_shape() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (name_code, _) =
            err_parts(set_service_overrides("redis", one_override("!bad", "1"), &state).await);
        assert_eq!(name_code, ErrorCode::InvalidPath);
        let (value_code, _) = err_parts(
            set_service_overrides("redis", one_override("maxmemory", "64mb # nope"), &state).await,
        );
        assert_eq!(value_code, ErrorCode::InvalidPath);
    }

    #[tokio::test]
    async fn set_service_overrides_removes_on_an_empty_value() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "mysql", "9.7");
        assert!(matches!(
            set_service_overrides("mysql", one_override("max_connections", "500"), &state).await,
            Response::Ok
        ));
        assert!(matches!(
            set_service_overrides("mysql", one_override("max_connections", ""), &state).await,
            Response::Ok
        ));
        assert!(overrides_of(service_overrides("mysql", &state).await).is_empty());
        assert!(
            matches!(
                set_service_overrides("mysql", one_override("max_connections", ""), &state).await,
                Response::Ok
            ),
            "removing an absent key is a no-op"
        );
    }

    /// A whitespace-only value is trimmed before the empty check, so it removes
    /// the key like `""` does instead of being stored as a valueless directive
    /// that would render as a bare `name =` line.
    #[tokio::test]
    async fn set_service_overrides_treats_a_blank_value_as_a_removal() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "mysql", "9.7");
        assert!(matches!(
            set_service_overrides("mysql", one_override("max_connections", "500"), &state).await,
            Response::Ok
        ));
        assert!(matches!(
            set_service_overrides("mysql", one_override("max_connections", "   "), &state).await,
            Response::Ok
        ));
        assert!(overrides_of(service_overrides("mysql", &state).await).is_empty());
    }

    #[tokio::test]
    async fn set_service_overrides_stores_a_trimmed_value() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "mysql", "9.7");
        assert!(matches!(
            set_service_overrides("mysql", one_override("max_connections", "  500  "), &state)
                .await,
            Response::Ok
        ));
        assert_eq!(
            overrides_of(service_overrides("mysql", &state).await).get("max_connections"),
            Some(&"500".to_owned())
        );
    }

    #[tokio::test]
    async fn overrides_are_refused_for_services_without_the_capability() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        for wire in ["meilisearch", "reverb:blog"] {
            let (set_code, set_message) = err_parts(
                set_service_overrides(wire, one_override("max_connections", "500"), &state).await,
            );
            assert_eq!(set_code, ErrorCode::InvalidPath, "{wire}");
            assert!(
                set_message.contains("does not support configuration overrides"),
                "{set_message}"
            );
            let (read_code, _) = err_parts(service_overrides(wire, &state).await);
            assert_eq!(read_code, ErrorCode::InvalidPath, "{wire}");
        }
    }

    #[tokio::test]
    async fn set_service_overrides_does_not_change_the_run_state() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "mysql", "9.7");
        {
            let mut cfg = state.config.lock().await;
            cfg.services.instances.insert(
                "mysql".to_string(),
                ServiceInstance {
                    enabled: true,
                    version: Some("9.7".to_string()),
                    ..ServiceInstance::default()
                },
            );
        }
        let before = service_statuses(&state).await;
        assert!(matches!(
            set_service_overrides("mysql", one_override("max_connections", "500"), &state).await,
            Response::Ok
        ));
        let after = service_statuses(&state).await;
        assert_eq!(before, after);
        let cfg = state.config.lock().await;
        let inst = cfg.services.instances.get("mysql").unwrap();
        assert!(inst.enabled);
        assert_eq!(inst.version.as_deref(), Some("9.7"));
    }

    async fn seed_entry(state: &DaemonState, wire: &str) {
        let mut cfg = state.config.lock().await;
        cfg.services
            .instances
            .insert(wire.to_owned(), ServiceInstance::default());
    }

    async fn has_entry(state: &DaemonState, wire: &str) -> bool {
        state
            .config
            .lock()
            .await
            .services
            .instances
            .contains_key(wire)
    }

    #[test]
    fn is_stale_entry_needs_an_entry_and_a_clean_empty_scan() {
        let installed = [ver("11.4")];
        let cases: [(&str, bool, Option<&[ServiceVersion]>, bool); 5] = [
            ("mariadb", true, Some(&[]), true),
            ("mariadb", true, Some(&installed), false),
            ("mariadb", true, None, false),
            ("mariadb", false, Some(&[]), false),
            ("reverb", true, Some(&[]), false),
        ];
        for (id, entry, scan, expected) in cases {
            assert_eq!(
                is_stale_entry(&*def_of(id), entry, scan),
                expected,
                "{id} entry={entry} scan={scan:?}"
            );
        }
    }

    #[tokio::test]
    async fn check_instance_absent_points_a_stale_entry_at_doctor() {
        let old = tr!(
            Language::En,
            "daemon-services-instance-exists",
            id = "mysql"
        );
        let cases: [(bool, bool, Option<&str>); 4] = [
            (true, false, Some("yerd doctor fix")),
            (true, true, Some(old.as_str())),
            (false, true, Some(old.as_str())),
            (false, false, None),
        ];
        for (entry, installed, expected) in cases {
            let tmp = tempfile::tempdir().unwrap();
            let state = state_in(tmp.path());
            if entry {
                seed_entry(&state, "mysql").await;
            }
            if installed {
                install_fake(&state.dirs, "mysql", "9.7");
            }
            let result =
                check_instance_absent(&*def_of("mysql"), "mysql", Language::En, &state).await;
            match (result, expected) {
                (Ok(()), None) => {}
                (Err(resp), Some(text)) => {
                    let (code, message) = err_parts(resp);
                    assert_eq!(code, ErrorCode::InstanceAlreadyExists);
                    assert!(message.contains(text), "{message}");
                    assert_eq!(message == old, text == old, "{message}");
                }
                (other, _) => panic!("entry={entry} installed={installed}: {other:?}"),
            }
        }
    }

    #[tokio::test]
    async fn service_statuses_flags_only_a_stale_entry() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        seed_entry(&state, "mariadb").await;
        seed_entry(&state, "versitygw").await;
        install_fake(&state.dirs, "versitygw", "1.0.0");
        let statuses = service_statuses(&state).await;
        let is_flagged = |id: &str| {
            statuses
                .iter()
                .find(|s| s.service == id)
                .unwrap()
                .stale_entry
        };
        assert!(is_flagged("mariadb"));
        assert!(!is_flagged("versitygw"));
        assert!(!is_flagged("redis"));
    }

    #[tokio::test]
    async fn another_engines_unreadable_install_dir_does_not_hide_a_stale_entry() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        seed_entry(&state, "mariadb").await;
        let blocker = svc_version::service_root(&state.dirs, "postgres");
        std::fs::create_dir_all(blocker.parent().unwrap()).unwrap();
        std::fs::write(&blocker, b"not a directory").unwrap();
        assert!(svc_version::discover_installed(&state.dirs, &registry()).is_err());

        let mariadb = service_statuses(&state)
            .await
            .into_iter()
            .find(|s| s.service == "mariadb")
            .unwrap();
        assert!(mariadb.stale_entry);
        let (_, message) = err_parts(
            check_instance_absent(&*def_of("mariadb"), "mariadb", Language::En, &state)
                .await
                .unwrap_err(),
        );
        assert!(message.contains("yerd doctor fix"), "{message}");
        assert_eq!(clear_stale_entry("mariadb", &state).await, Some(true));
        assert!(!has_entry(&state, "mariadb").await);
    }

    #[cfg(unix)]
    #[test]
    fn entry_is_stale_fails_closed_when_a_binary_cannot_be_checked() {
        use std::os::unix::fs::PermissionsExt as _;
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        install_fake(&dirs, "mariadb", "11.4");
        let def = def_of("mariadb");
        let version_dir = svc_version::install_dir(&dirs, "mariadb", &ver("11.4"));
        std::fs::set_permissions(&version_dir, std::fs::Permissions::from_mode(0o000)).unwrap();
        let binary =
            svc_version::server_path(&dirs, "mariadb", def.server_binary().unwrap(), &ver("11.4"));
        let blocked = std::fs::metadata(&binary).is_err();
        let stale = entry_is_stale(&*def, true, &dirs);
        let scan = engine_installed_versions(&*def, &dirs);
        std::fs::set_permissions(&version_dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        if blocked {
            assert!(!stale);
            assert_eq!(scan, None);
        }
    }

    #[tokio::test]
    async fn another_engines_unreadable_install_dir_does_not_block_a_setter() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "mysql", "9.7");
        let blocker = svc_version::service_root(&state.dirs, "postgres");
        std::fs::create_dir_all(blocker.parent().unwrap()).unwrap();
        std::fs::write(&blocker, b"not a directory").unwrap();
        assert!(svc_version::discover_installed(&state.dirs, &registry()).is_err());
        assert!(matches!(
            set_service_port("mysql", 13306, false, &state).await,
            Response::Ok
        ));
        let (code, _) = err_parts(set_service_port("mariadb", 13307, false, &state).await);
        assert_eq!(code, ErrorCode::NotFound);
    }

    #[test]
    fn entry_is_stale_fails_closed_on_this_engines_scan_error() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let def = def_of("mariadb");
        assert!(entry_is_stale(&*def, true, &dirs));
        assert!(!entry_is_stale(&*def, false, &dirs));
        let root = svc_version::service_root(&dirs, "mariadb");
        std::fs::create_dir_all(root.parent().unwrap()).unwrap();
        std::fs::write(&root, b"not a directory").unwrap();
        assert!(!entry_is_stale(&*def, true, &dirs));
        std::fs::remove_file(&root).unwrap();
        install_fake(&dirs, "mariadb", "11.4");
        assert!(!entry_is_stale(&*def, true, &dirs));
        assert!(!entry_is_stale(&*def_of("reverb"), true, &dirs));
    }

    #[tokio::test]
    async fn clear_stale_entry_drops_the_entry_and_keeps_data() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        seed_entry(&state, "mariadb").await;
        let data = svc_version::service_root(&state.dirs, "mariadb")
            .join("data")
            .join("ibdata1");
        std::fs::create_dir_all(data.parent().unwrap()).unwrap();
        std::fs::write(&data, b"rows").unwrap();
        assert_eq!(clear_stale_entry("mariadb", &state).await, Some(true));
        assert!(!has_entry(&state, "mariadb").await);
        assert!(data.is_file());

        seed_entry(&state, "versitygw").await;
        let creds = svc_version::credentials_path(&state.dirs, "versitygw");
        std::fs::create_dir_all(creds.parent().unwrap()).unwrap();
        std::fs::write(&creds, b"keys").unwrap();
        assert_eq!(clear_stale_entry("versitygw", &state).await, Some(true));
        assert!(!has_entry(&state, "versitygw").await);
        assert!(creds.is_file());
    }

    #[tokio::test]
    async fn clear_stale_entry_skips_what_is_not_stale() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        seed_entry(&state, "mysql").await;
        install_fake(&state.dirs, "mysql", "9.7");
        assert_eq!(clear_stale_entry("mysql", &state).await, None);
        assert!(has_entry(&state, "mysql").await);

        assert_eq!(clear_stale_entry("mariadb", &state).await, None);

        seed_entry(&state, "reverb:blog").await;
        assert_eq!(clear_stale_entry("reverb:blog", &state).await, None);
        assert!(has_entry(&state, "reverb:blog").await);
    }

    #[tokio::test]
    async fn a_cleared_stale_entry_unblocks_add_service() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        seed_entry(&state, "mariadb").await;
        let dl = FakeDownloader { body: None };
        let (code, message) = err_parts(
            add_service("mariadb", None, None, Some("11.4"), Some(true), &state, &dl).await,
        );
        assert_eq!(code, ErrorCode::InstanceAlreadyExists);
        assert!(message.contains("yerd doctor fix"), "{message}");
        assert_eq!(clear_stale_entry("mariadb", &state).await, Some(true));
        assert!(
            check_instance_absent(&*def_of("mariadb"), "mariadb", Language::En, &state)
                .await
                .is_ok()
        );
    }

    fn macos_files(dirs: &PlatformDirs, id: &str) -> [PathBuf; 3] {
        let mac = PlatformDirs {
            state: dirs.data.clone(),
            ..dirs.clone()
        };
        [
            svc_version::config_path(&mac, id),
            svc_version::log_path(&mac, id),
            svc_version::init_file_path(&mac, id),
        ]
    }

    #[tokio::test]
    async fn a_stale_entry_beside_macos_config_files_is_cleared() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        seed_entry(&state, "mariadb").await;
        let data = seed_macos_service_files(&state.dirs, "mariadb");
        let def = def_of("mariadb");
        assert_eq!(engine_installed_versions(&*def, &state.dirs), Some(vec![]));
        assert!(entry_is_stale(&*def, true, &state.dirs));
        let row = service_statuses(&state)
            .await
            .into_iter()
            .find(|s| s.service == "mariadb")
            .unwrap();
        assert!(row.stale_entry);
        let (code, message) = err_parts(
            check_instance_absent(&*def, "mariadb", Language::En, &state)
                .await
                .unwrap_err(),
        );
        assert_eq!(code, ErrorCode::InstanceAlreadyExists);
        assert!(message.contains("yerd doctor fix"), "{message}");
        assert_eq!(clear_stale_entry("mariadb", &state).await, Some(true));
        assert!(!has_entry(&state, "mariadb").await);
        assert!(data.is_file());
        for file in macos_files(&state.dirs, "mariadb") {
            assert!(file.is_file(), "{}", file.display());
        }
        assert!(
            check_instance_absent(&*def, "mariadb", Language::En, &state)
                .await
                .is_ok()
        );
    }

    /// Elasticsearch's `config/`, `logs/` and `tmp/` dirs sit in the macOS
    /// service root beside the version dirs, and are never read as installs.
    #[tokio::test]
    async fn an_entry_beside_only_elasticsearch_state_dirs_is_stale() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        seed_entry(&state, "elasticsearch").await;
        let mac = PlatformDirs {
            state: state.dirs.data.clone(),
            ..state.dirs.clone()
        };
        let root = svc_version::state_dir(&mac, "elasticsearch");
        for file in [
            "config/elasticsearch.yml",
            "config/elasticsearch.keystore",
            "logs/yerd.json",
            "tmp/x",
        ] {
            let path = root.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, b"x").unwrap();
        }
        let def = def_of("elasticsearch");
        assert_eq!(engine_installed_versions(&*def, &state.dirs), Some(vec![]));
        assert!(entry_is_stale(&*def, true, &state.dirs));
    }

    #[tokio::test]
    async fn an_installed_version_beside_macos_config_files_is_not_stale() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        seed_entry(&state, "mariadb").await;
        seed_macos_service_files(&state.dirs, "mariadb");
        install_fake(&state.dirs, "mariadb", "11.8.8");
        let def = def_of("mariadb");
        assert_eq!(
            engine_installed_versions(&*def, &state.dirs),
            Some(vec![ver("11.8.8")])
        );
        assert!(!entry_is_stale(&*def, true, &state.dirs));
        assert_eq!(clear_stale_entry("mariadb", &state).await, None);
        assert!(has_entry(&state, "mariadb").await);
    }

    #[tokio::test]
    async fn setters_follow_the_install_beside_macos_config_files() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        seed_macos_service_files(&state.dirs, "mariadb");
        let (code, _) = err_parts(set_service_port("mariadb", 13307, false, &state).await);
        assert_eq!(code, ErrorCode::NotFound);
        assert!(!has_entry(&state, "mariadb").await);
        install_fake(&state.dirs, "mariadb", "11.8.8");
        assert!(matches!(
            set_service_port("mariadb", 13307, false, &state).await,
            Response::Ok
        ));
    }

    #[tokio::test]
    async fn setters_refuse_an_engine_with_nothing_installed() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let responses = [
            set_service_port("mariadb", 13307, false, &state).await,
            set_service_overrides("mariadb", one_override("max_connections", "500"), &state).await,
            set_service_autostart("mariadb", true, &state).await,
        ];
        for resp in responses {
            let (code, _) = err_parts(resp);
            assert_eq!(code, ErrorCode::NotFound);
        }
        assert!(!has_entry(&state, "mariadb").await);
    }

    #[tokio::test]
    async fn service_logs_tails_last_lines() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let path = svc_version::log_path(&state.dirs, "mysql");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"l1\nl2\nl3\nl4\nl5\n").unwrap();
        match service_logs("mysql", 2, &state) {
            Response::ServiceLogs { lines } => assert_eq!(lines, vec!["l4", "l5"]),
            other => panic!("expected ServiceLogs, got {other:?}"),
        }
    }

    /// The R13 end-to-end: a real spawn of a program that prints one line to
    /// stderr and exits non-zero, driven through the supervisor until it gives
    /// up, must put that line in the caller's error message. Nothing is planted
    /// in the log file - the line only arrives if `capture_output_to_log` and
    /// `attach_log` really route the child's stderr there.
    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn start_failure_surfaces_the_engines_own_stderr_line() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let complaint = "FATAL CONFIG FILE ERROR (Redis 8.0): Bad directive max_clients";
        install_failing_binary(&state.dirs, "redis", "8", complaint);
        {
            let mut cfg = state.config.lock().await;
            cfg.services.instances.insert(
                "redis".to_owned(),
                ServiceInstance {
                    version: Some("8".to_owned()),
                    port: Some(free_port()),
                    ..ServiceInstance::default()
                },
            );
        }

        let (_, message) = err_parts(start_service("redis", &state).await);
        assert!(
            message.contains(complaint),
            "engine's own line missing from: {message}"
        );
        assert!(
            message.contains("conf.d/50-local.conf"),
            "override-file pointer missing from: {message}"
        );
        assert!(
            message.contains("`yerd service logs redis`"),
            "log-command pointer missing from: {message}"
        );
    }

    #[tokio::test]
    async fn auto_start_installed_is_noop_with_nothing_enabled() {
        let tmp = tempfile::tempdir().unwrap();
        let state = std::sync::Arc::new(state_in(tmp.path()));
        auto_start_installed(state).await;
    }

    fn listing_of(service: &str, versions: &[&str]) -> String {
        let (os, arch) = current_os_arch().unwrap();
        let token = yerd_services::platform_token(os, arch);
        let rows: Vec<String> = versions
            .iter()
            .map(|v| format!(r#"{{"version":"{v}","platforms":["{token}"]}}"#))
            .collect();
        format!(
            r#"{{"schema":1,"services":{{"{service}":{{"versions":[{}]}}}}}}"#,
            rows.join(",")
        )
    }

    fn tar_gz_with_mode(name: &str, body: &[u8], mode: u32) -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        let mut header = tar::Header::new_gnu();
        header.set_path(name).unwrap();
        header.set_size(body.len() as u64);
        header.set_mode(mode);
        header.set_cksum();
        builder.append(&header, body).unwrap();
        let tar = builder.into_inner().unwrap();
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        std::io::Write::write_all(&mut gz, &tar).unwrap();
        gz.finish().unwrap()
    }

    fn redis_update_dl(server: Option<(&[u8], u32)>) -> crate::test_support::UrlDl {
        let (os, arch) = current_os_arch().unwrap();
        let mut dl = crate::test_support::UrlDl::default()
            .with(&listing_url(), &listing_of("redis", &["9.1.0", "9.1.1"]));
        if let Some((body, mode)) = server {
            dl.0.insert(
                yerd_services::artifact_url("redis", &ver("9.1.1"), os, arch),
                tar_gz_with_mode("bin/valkey-server", body, mode),
            );
        }
        dl
    }

    async fn set_redis_entry(state: &DaemonState, inst: ServiceInstance) {
        state
            .config
            .lock()
            .await
            .services
            .instances
            .insert("redis".to_owned(), inst);
    }

    async fn redis_entry(state: &DaemonState) -> Option<ServiceInstance> {
        state
            .config
            .lock()
            .await
            .services
            .instances
            .get("redis")
            .cloned()
    }

    fn redis_installed(state: &DaemonState, version: &str) -> bool {
        svc_version::install_dir(&state.dirs, "redis", &ver(version)).exists()
    }

    #[tokio::test]
    async fn update_service_switches_a_stopped_engine_and_keeps_its_data() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "redis", "9.1.0");
        let datadir = svc_version::datadir(
            &state.dirs,
            "redis",
            yerd_services::DatadirScope::Shared,
            &ver("9.1.0"),
        );
        std::fs::create_dir_all(&datadir).unwrap();
        std::fs::write(datadir.join("sentinel"), b"keep").unwrap();
        set_redis_entry(
            &state,
            ServiceInstance {
                version: Some("9.1.0".to_owned()),
                ..ServiceInstance::default()
            },
        )
        .await;
        let dl = redis_update_dl(Some((b"server", 0o755)));

        let resp = update_service("redis", &state, &shared(dl)).await;

        assert!(matches!(resp, Response::Ok), "{resp:?}");
        assert!(redis_installed(&state, "9.1.1"));
        assert!(!redis_installed(&state, "9.1.0"));
        assert_eq!(std::fs::read(datadir.join("sentinel")).unwrap(), b"keep");
        assert_eq!(
            redis_entry(&state).await.unwrap().version.as_deref(),
            Some("9.1.1")
        );
        assert!(state.service_manager.lock().await.snapshots().is_empty());
    }

    #[tokio::test]
    async fn update_service_never_creates_a_config_entry() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "redis", "9.1.0");
        let dl = redis_update_dl(Some((b"server", 0o755)));

        let resp = update_service("redis", &state, &shared(dl)).await;

        assert!(matches!(resp, Response::Ok), "{resp:?}");
        assert!(redis_installed(&state, "9.1.1"));
        assert!(redis_entry(&state).await.is_none());
    }

    #[tokio::test]
    async fn update_service_keeps_an_existing_entrys_autostart() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "redis", "9.1.0");
        set_redis_entry(
            &state,
            ServiceInstance {
                version: Some("9.1.0".to_owned()),
                enabled: false,
                ..ServiceInstance::default()
            },
        )
        .await;
        let dl = redis_update_dl(Some((b"server", 0o755)));

        let resp = update_service("redis", &state, &shared(dl)).await;

        assert!(matches!(resp, Response::Ok), "{resp:?}");
        let entry = redis_entry(&state).await.unwrap();
        assert_eq!(entry.version.as_deref(), Some("9.1.1"));
        assert!(!entry.enabled);
    }

    #[tokio::test]
    async fn update_service_download_failure_leaves_the_current_version() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "redis", "9.1.0");
        set_redis_entry(
            &state,
            ServiceInstance {
                version: Some("9.1.0".to_owned()),
                ..ServiceInstance::default()
            },
        )
        .await;
        let dl = redis_update_dl(None);

        let resp = update_service("redis", &state, &shared(dl)).await;

        assert!(matches!(resp, Response::Error { .. }), "{resp:?}");
        assert!(redis_installed(&state, "9.1.0"));
        assert!(!redis_installed(&state, "9.1.1"));
        assert_eq!(
            redis_entry(&state).await.unwrap().version.as_deref(),
            Some("9.1.0")
        );
    }

    #[tokio::test]
    async fn update_service_up_to_date_is_not_found() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "redis", "9.1.1");
        let dl = redis_update_dl(None);

        let (code, message) = err_parts(update_service("redis", &state, &shared(dl)).await);

        assert_eq!(code, ErrorCode::NotFound);
        assert!(message.contains("newest patch"), "{message}");
    }

    #[tokio::test]
    async fn update_service_never_offers_meilisearch_patches() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "meilisearch", "1.49.0");
        let dl = crate::test_support::UrlDl::default().with(
            &listing_url(),
            &listing_of("meilisearch", &["1.49.0", "1.49.1"]),
        );

        let (code, _) = err_parts(update_service("meilisearch", &state, &shared(dl)).await);

        assert_eq!(code, ErrorCode::NotFound);
        assert!(svc_version::install_dir(&state.dirs, "meilisearch", &ver("1.49.0")).exists());
    }

    #[tokio::test]
    async fn update_service_with_nothing_installed_is_not_found() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());

        let (code, _) =
            err_parts(update_service("redis", &state, &shared(redis_update_dl(None))).await);

        assert_eq!(code, ErrorCode::NotFound);
    }

    #[cfg(unix)]
    const FAILING_COMPLAINT: &str = "FATAL CONFIG FILE ERROR (Valkey 9.1.1): broken build";

    /// Run a running-engine switch from 9.1.0 to a 9.1.1 build that fails to
    /// start, optionally with 9.1.1 already installed beforehand.
    #[cfg(unix)]
    async fn failing_switch(state: &DaemonState, preinstall_target: bool) -> Response {
        failing_switch_of(state, &def_of("redis"), preinstall_target).await
    }

    #[cfg(unix)]
    async fn failing_switch_of(
        state: &DaemonState,
        def: &Arc<dyn ServiceDefinition>,
        preinstall_target: bool,
    ) -> Response {
        install_fake(&state.dirs, "redis", "9.1.0");
        if preinstall_target {
            install_fake(&state.dirs, "redis", "9.1.1");
        }
        set_redis_entry(
            state,
            ServiceInstance {
                version: Some("9.1.0".to_owned()),
                port: Some(free_port()),
                ..ServiceInstance::default()
            },
        )
        .await;
        let script = format!("#!/bin/sh\nprintf '%s\\n' '{FAILING_COMPLAINT}' >&2\nexit 1\n");
        let dl = redis_update_dl(Some((script.as_bytes(), 0o755)));
        switch_patch(
            state,
            def,
            &EntryVersion::Present(Some("9.1.0".to_owned())),
            &ver("9.1.0"),
            &ver("9.1.1"),
            &dl,
            |_, _| true,
        )
        .await
    }

    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn update_service_rolls_back_when_the_new_label_fails_to_start() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());

        let (_, message) = err_parts(failing_switch(&state, false).await);

        assert!(message.contains(FAILING_COMPLAINT), "{message}");
        assert!(
            message.contains("The previous version 9.1.0 could not be restarted either"),
            "{message}"
        );
        assert!(!redis_installed(&state, "9.1.1"));
        assert!(redis_installed(&state, "9.1.0"));
        assert_eq!(
            redis_entry(&state).await.unwrap().version.as_deref(),
            Some("9.1.0")
        );
    }

    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn update_rollback_keeps_a_target_installed_before_the_update() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());

        let (_, message) = err_parts(failing_switch(&state, true).await);

        assert!(message.contains(FAILING_COMPLAINT), "{message}");
        assert!(redis_installed(&state, "9.1.1"));
        assert!(redis_installed(&state, "9.1.0"));
        assert_eq!(
            redis_entry(&state).await.unwrap().version.as_deref(),
            Some("9.1.0")
        );
    }

    /// Redis with `datadir_refuses_older_versions` set, so the update
    /// rollback path for such engines runs against Redis's fake installs.
    #[cfg(unix)]
    struct RefusesOlder(yerd_services::Redis, yerd_services::ReadinessKind);

    #[cfg(unix)]
    impl ServiceDefinition for RefusesOlder {
        fn id(&self) -> &'static str {
            self.0.id()
        }
        fn display_name(&self) -> &'static str {
            self.0.display_name()
        }
        fn kind(&self) -> yerd_services::ServiceKind {
            self.0.kind()
        }
        fn multiplicity(&self) -> yerd_services::Multiplicity {
            self.0.multiplicity()
        }
        fn default_autostart(&self) -> bool {
            self.0.default_autostart()
        }
        fn default_port(&self) -> u16 {
            self.0.default_port()
        }
        fn requires_version(&self) -> bool {
            self.0.requires_version()
        }
        fn server_binary(&self) -> Option<&'static str> {
            self.0.server_binary()
        }
        fn supervisor_policy(&self) -> yerd_supervise::supervisor::SupervisorPolicy {
            self.0.supervisor_policy()
        }
        fn readiness(&self) -> yerd_services::ReadinessKind {
            self.1
        }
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
            self.0.render_config(
                port,
                datadir,
                socket,
                log_path,
                init_file,
                preload_libraries,
                snapshots_root,
            )
        }
        fn client_tools(&self) -> Option<yerd_services::ClientTools> {
            self.0.client_tools()
        }
        fn plan_launch(
            &self,
            ctx: &yerd_services::LaunchContext<'_>,
        ) -> Result<yerd_services::LaunchPlan, ServiceError> {
            self.0.plan_launch(ctx)
        }
        fn datadir_refuses_older_versions(&self) -> bool {
            true
        }
    }

    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_failed_update_of_an_engine_refusing_older_data_keeps_the_target() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let def: Arc<dyn ServiceDefinition> = Arc::new(RefusesOlder(
            yerd_services::Redis,
            yerd_services::ReadinessKind::RedisPing,
        ));

        let (_, message) = err_parts(failing_switch_of(&state, &def, false).await);

        assert!(message.contains(FAILING_COMPLAINT), "{message}");
        assert!(
            message.contains("The previous version 9.1.0 could not be restarted either"),
            "{message}"
        );
        assert!(redis_installed(&state, "9.1.1"));
        assert!(redis_installed(&state, "9.1.0"));
        assert_eq!(
            redis_entry(&state).await.unwrap().version.as_deref(),
            Some("9.1.1")
        );
        assert!(!runs_version(&state, "redis", &ver("9.1.0")).await);
    }

    /// The previous version here is a `perl` loopback listener, so it passes a
    /// TCP readiness check and the rollback start succeeds.
    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_failed_update_of_an_engine_refusing_older_data_rolls_back_when_the_previous_starts()
    {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let def: Arc<dyn ServiceDefinition> = Arc::new(RefusesOlder(
            yerd_services::Redis,
            yerd_services::ReadinessKind::TcpConnect,
        ));
        let port = free_port();
        let previous_bin =
            svc_version::install_dir(&state.dirs, "redis", &ver("9.1.0")).join("bin");
        std::fs::create_dir_all(&previous_bin).unwrap();
        let listener = format!(
            "#!/bin/sh\nexec perl -MIO::Socket::INET -e '$s = IO::Socket::INET->new(LocalAddr => \"127.0.0.1\", LocalPort => {port}, Listen => 5, ReuseAddr => 1) or die; while ($c = $s->accept) {{ close $c }}'\n"
        );
        let server = previous_bin.join("valkey-server");
        std::fs::write(&server, listener).unwrap();
        std::fs::set_permissions(&server, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .unwrap();
        set_redis_entry(
            &state,
            ServiceInstance {
                version: Some("9.1.0".to_owned()),
                port: Some(port),
                ..ServiceInstance::default()
            },
        )
        .await;
        let script = format!("#!/bin/sh\nprintf '%s\\n' '{FAILING_COMPLAINT}' >&2\nexit 1\n");
        let dl = redis_update_dl(Some((script.as_bytes(), 0o755)));

        let response = switch_patch(
            &state,
            &def,
            &EntryVersion::Present(Some("9.1.0".to_owned())),
            &ver("9.1.0"),
            &ver("9.1.1"),
            &dl,
            |_, _| true,
        )
        .await;
        let previous_running = runs_version(&state, "redis", &ver("9.1.0")).await;
        state.service_manager.lock().await.shutdown().await.unwrap();

        let (_, message) = err_parts(response);
        assert!(message.contains(FAILING_COMPLAINT), "{message}");
        assert!(
            !message.contains("could not be restarted either"),
            "{message}"
        );
        assert!(previous_running);
        assert!(!redis_installed(&state, "9.1.1"));
        assert!(redis_installed(&state, "9.1.0"));
        assert_eq!(
            redis_entry(&state).await.unwrap().version.as_deref(),
            Some("9.1.0")
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn overlapping_updates_run_one_after_the_other() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "redis", "9.1.0");
        set_redis_entry(
            &state,
            ServiceInstance {
                version: Some("9.1.0".to_owned()),
                ..ServiceInstance::default()
            },
        )
        .await;
        let dl = shared(redis_update_dl(Some((b"server", 0o755))));

        let (first, second) = tokio::join!(
            update_service("redis", &state, &dl),
            update_service("redis", &state, &dl)
        );

        let outcomes = [first, second];
        assert_eq!(
            outcomes
                .iter()
                .filter(|r| matches!(r, Response::Ok))
                .count(),
            1,
            "{outcomes:?}"
        );
        assert!(
            outcomes.iter().any(|r| matches!(
                r,
                Response::Error {
                    code: ErrorCode::NotFound,
                    ..
                }
            )),
            "{outcomes:?}"
        );
        assert!(redis_installed(&state, "9.1.1"));
        assert!(!redis_installed(&state, "9.1.0"));
        assert_eq!(
            redis_entry(&state).await.unwrap().version.as_deref(),
            Some("9.1.1")
        );
    }

    #[test]
    fn version_write_needs_the_entry_it_read() {
        let present = |v: Option<&str>| EntryVersion::Present(v.map(str::to_owned));
        let cases = [
            (
                EntryVersion::Absent,
                EntryVersion::Absent,
                VersionWrite::Skip,
            ),
            (
                EntryVersion::Absent,
                present(Some("9.1.0")),
                VersionWrite::Conflict,
            ),
            (
                present(Some("9.1.0")),
                EntryVersion::Absent,
                VersionWrite::Conflict,
            ),
            (
                present(Some("9.1.0")),
                present(Some("9.1.0")),
                VersionWrite::Write,
            ),
            (
                present(Some("9.1.0")),
                present(Some("8.1.0")),
                VersionWrite::Conflict,
            ),
            (present(None), present(None), VersionWrite::Write),
            (
                present(None),
                present(Some("9.1.0")),
                VersionWrite::Conflict,
            ),
        ];
        for (expected, now, want) in cases {
            assert_eq!(
                version_write(&expected, &now),
                want,
                "{expected:?} -> {now:?}"
            );
        }
    }

    #[tokio::test]
    async fn status_report_counts_pending_service_updates() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "redis", "9.1.0");
        state
            .service_releases
            .write()
            .await
            .insert("redis".to_owned(), vec![ver("9.1.0"), ver("9.1.1")]);

        let report = crate::ipc_server::build_status_report(&state).await;
        let redis = report
            .services
            .iter()
            .find(|s| s.service == "redis")
            .unwrap();
        assert_eq!(report.service_updates, 1);
        assert_eq!(redis.update_available.as_deref(), Some("9.1.1"));

        install_fake(&state.dirs, "redis", "9.1.1");
        std::fs::remove_dir_all(svc_version::install_dir(
            &state.dirs,
            "redis",
            &ver("9.1.0"),
        ))
        .unwrap();

        let report = crate::ipc_server::build_status_report(&state).await;
        let redis = report
            .services
            .iter()
            .find(|s| s.service == "redis")
            .unwrap();
        assert_eq!(report.service_updates, 0);
        assert_eq!(redis.update_available, None);
    }
    const CH_LTS: &str = "26.8.78.4";
    const CH_STABLE: &str = "26.11.2.5";

    fn clickhouse_page() -> Vec<u8> {
        let release = |version: &str, channel: &str| {
            let tag = format!("v{version}-{channel}");
            let assets: Vec<serde_json::Value> = [
                "clickhouse-macos".to_owned(),
                "clickhouse-macos-aarch64".to_owned(),
                format!("clickhouse-common-static-{version}-amd64.tgz"),
                format!("clickhouse-common-static-{version}-arm64.tgz"),
            ]
            .iter()
            .map(|name| {
                serde_json::json!({
                    "name": name,
                    "browser_download_url": format!("{}{tag}/{name}", yerd_services::clickhouse::DOWNLOAD_PREFIX),
                    "digest": format!("sha256:{}", "a".repeat(64)),
                })
            })
            .collect();
            serde_json::json!({"tag_name": tag, "assets": assets})
        };
        serde_json::to_vec(&serde_json::json!([
            release(CH_STABLE, "stable"),
            release(CH_LTS, "lts"),
            release("26.8.70.13", "lts"),
        ]))
        .unwrap()
    }

    /// Routes Yerd's listing, `MongoDB`'s feed and `ClickHouse`'s releases page
    /// to their own replies.
    struct SourcesDl {
        listing: Reply,
        mongodb: Reply,
        clickhouse: Reply,
    }

    #[async_trait::async_trait]
    impl Downloader for SourcesDl {
        async fn download(&self, url: &str) -> Result<Vec<u8>, yerd_supervise::DownloadError> {
            let reply = if url == yerd_services::mongodb::MONGODB_FEED_URL {
                &self.mongodb
            } else if url == yerd_services::clickhouse::RELEASES_URL {
                &self.clickhouse
            } else {
                &self.listing
            };
            match reply {
                Reply::Body(body) => Ok(body.clone()),
                Reply::Offline => Err(yerd_supervise::DownloadError::Transport {
                    url: url.to_owned(),
                    reason: "offline".into(),
                }),
                Reply::Hang => std::future::pending().await,
            }
        }
    }

    fn sources(listing: Reply, mongodb: Reply, clickhouse: Reply) -> Arc<dyn Downloader> {
        shared(SourcesDl {
            listing,
            mongodb,
            clickhouse,
        })
    }

    fn clickhouse_labels() -> Vec<String> {
        vec![CH_LTS.to_owned(), CH_STABLE.to_owned()]
    }

    #[tokio::test]
    async fn available_labels_lists_clickhouse_from_its_releases() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = sources(
            Reply::Offline,
            Reply::Offline,
            Reply::Body(clickhouse_page()),
        );
        let labels = available_labels_for(&state, "clickhouse", &dl, Ok(test_host()), Ok(ES_HOST))
            .await
            .unwrap();
        assert_eq!(labels, clickhouse_labels());
    }

    #[tokio::test]
    async fn listings_carry_clickhouse_versions() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = sources(
            empty_listing(),
            Reply::Offline,
            Reply::Body(clickhouse_page()),
        );
        match available_services_for(&state, &dl, Ok(test_host()), Ok(ES_HOST)).await {
            Response::AvailableServices { services } => {
                let ch = services.iter().find(|s| s.service == "clickhouse").unwrap();
                assert_eq!(ch.available, clickhouse_labels());
                assert_eq!(ch.latest.len(), 2, "{:?}", ch.latest);
            }
            other => panic!("expected AvailableServices, got {other:?}"),
        }
        match addable_service_types_for(&state, &dl, Ok(test_host()), Ok(ES_HOST)).await {
            Response::AddableServices { types } => {
                let ch = types.iter().find(|t| t.type_id == "clickhouse").unwrap();
                assert_eq!(ch.available_versions, clickhouse_labels());
                assert_eq!(ch.default_port, 8123);
            }
            other => panic!("expected AddableServices, got {other:?}"),
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_hanging_clickhouse_feed_gives_up_and_leaves_other_engines() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = sources(
            empty_listing(),
            Reply::Body(mongodb_feed_fixture()),
            Reply::Hang,
        );
        let started = tokio::time::Instant::now();
        match available_services_for(&state, &dl, Ok(test_host()), Ok(ES_HOST)).await {
            Response::AvailableServices { services } => {
                let ch = services.iter().find(|s| s.service == "clickhouse").unwrap();
                assert!(ch.available.is_empty());
                let mongodb = services.iter().find(|s| s.service == "mongodb").unwrap();
                assert_eq!(mongodb.available, vec!["7.0.48", "8.0.38"]);
            }
            other => panic!("expected AvailableServices, got {other:?}"),
        }
        assert_eq!(started.elapsed(), CLICKHOUSE_FEED_TIMEOUT);
        let err = clickhouse_feed_versions(&state, &dl, CLICKHOUSE_FEED_TIMEOUT)
            .await
            .unwrap_err();
        assert!(err.contains("no answer within 10s"), "{err}");
    }

    #[tokio::test(start_paused = true)]
    async fn an_expired_clickhouse_cache_with_a_failing_feed_lists_the_stale_labels() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let online = sources(
            Reply::Offline,
            Reply::Offline,
            Reply::Body(clickhouse_page()),
        );
        assert_eq!(
            available_labels_for(&state, "clickhouse", &online, Ok(test_host()), Ok(ES_HOST))
                .await
                .unwrap(),
            clickhouse_labels()
        );
        tokio::time::advance(crate::clickhouse_install::RELEASES_TTL * 2).await;
        let offline = sources(Reply::Offline, Reply::Offline, Reply::Offline);
        assert_eq!(
            available_labels_for(&state, "clickhouse", &offline, Ok(test_host()), Ok(ES_HOST))
                .await
                .unwrap(),
            clickhouse_labels()
        );
    }

    #[tokio::test]
    async fn available_services_fails_only_when_every_source_fails() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let all_down = sources(Reply::Offline, Reply::Offline, Reply::Offline);
        match available_services_for(&state, &all_down, Ok(test_host()), Ok(ES_HOST)).await {
            Response::Error { message, .. } => {
                assert!(message.contains("services distribution"), "{message}");
                assert!(message.contains("MongoDB's downloads feed"), "{message}");
                assert!(message.contains("ClickHouse's releases"), "{message}");
                assert!(message.contains("Elastic"), "{message}");
            }
            other => panic!("expected Error, got {other:?}"),
        }
        let clickhouse_up = sources(
            Reply::Offline,
            Reply::Offline,
            Reply::Body(clickhouse_page()),
        );
        assert!(matches!(
            available_services_for(&state, &clickhouse_up, Ok(test_host()), Ok(ES_HOST)).await,
            Response::AvailableServices { .. }
        ));
    }

    /// Answers Elastic's version API from a fixture and every `.sha512` probe
    /// on every host except the listed-but-unpublished `9.6.1` (404), or hangs
    /// on all of Elastic's URLs; every other URL gets the empty listing, and
    /// `MongoDB`'s feed its fixture.
    struct ElasticDl {
        hang: bool,
    }

    #[async_trait::async_trait]
    impl Downloader for ElasticDl {
        async fn download(&self, url: &str) -> Result<Vec<u8>, yerd_supervise::DownloadError> {
            let elastic = url == yerd_services::elasticsearch::VERSIONS_URL
                || url.starts_with(yerd_services::elasticsearch::DOWNLOAD_BASE);
            if elastic && self.hang {
                return std::future::pending().await;
            }
            if url == yerd_services::mongodb::MONGODB_FEED_URL {
                return Ok(mongodb_feed_fixture());
            }
            if url == yerd_services::elasticsearch::VERSIONS_URL {
                return Ok(br#"{"versions":["8.19.26","8.19.27","9.5.9","9.6.0","9.6.1","9.7.0-SNAPSHOT"]}"#.to_vec());
            }
            if url.starts_with(yerd_services::elasticsearch::DOWNLOAD_BASE) {
                if url.contains("-9.6.1-") {
                    return Err(yerd_supervise::DownloadError::Transport {
                        url: url.to_owned(),
                        reason: format!("HTTP status client error (404 Not Found) for url ({url})"),
                    });
                }
                return Ok(b"digest".to_vec());
            }
            Ok(b"{\"schema\":1,\"services\":{}}".to_vec())
        }
    }

    fn elastic_labels() -> Vec<String> {
        vec!["8.19.27".to_owned(), "9.6.0".to_owned()]
    }

    #[tokio::test]
    async fn listings_carry_elasticsearch_versions_and_notice() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = shared(ElasticDl { hang: false });
        match available_services_for(&state, &dl, Ok(test_host()), Ok(ES_HOST)).await {
            Response::AvailableServices { services } => {
                let es = services
                    .iter()
                    .find(|s| s.service == "elasticsearch")
                    .unwrap();
                assert_eq!(es.available, elastic_labels());
                assert_eq!(es.latest, elastic_labels());
            }
            other => panic!("expected AvailableServices, got {other:?}"),
        }
        match addable_service_types_for(&state, &dl, Ok(test_host()), Ok(ES_HOST)).await {
            Response::AddableServices { types } => {
                let es = types.iter().find(|t| t.type_id == "elasticsearch").unwrap();
                assert_eq!(es.available_versions, elastic_labels());
                assert_eq!(es.latest_versions, elastic_labels());
                assert_eq!(es.default_port, 9200);
                assert_eq!(
                    es.license_notice.as_deref(),
                    Some(tr!(Language::En, "common-elasticsearch-license-notice").as_str())
                );
            }
            other => panic!("expected AddableServices, got {other:?}"),
        }
        assert_eq!(
            available_labels_for(&state, "elasticsearch", &dl, Ok(test_host()), Ok(ES_HOST))
                .await
                .unwrap(),
            elastic_labels()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_hanging_elasticsearch_feed_gives_up_and_leaves_other_engines() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = shared(ElasticDl { hang: true });
        let started = tokio::time::Instant::now();
        match available_services_for(&state, &dl, Ok(test_host()), Ok(ES_HOST)).await {
            Response::AvailableServices { services } => {
                let es = services
                    .iter()
                    .find(|s| s.service == "elasticsearch")
                    .unwrap();
                assert!(es.available.is_empty());
                let mongodb = services.iter().find(|s| s.service == "mongodb").unwrap();
                assert_eq!(mongodb.available, vec!["7.0.48", "8.0.38"]);
            }
            other => panic!("expected AvailableServices, got {other:?}"),
        }
        assert_eq!(started.elapsed(), ELASTICSEARCH_FEED_TIMEOUT);
        let err = elasticsearch_feed_versions(
            Language::En,
            dl.as_ref(),
            Ok(ES_HOST),
            ELASTICSEARCH_FEED_TIMEOUT,
        )
        .await
        .unwrap_err();
        assert!(err.contains("no answer within 10s"), "{err}");
    }

    #[tokio::test]
    async fn an_intel_mac_host_gets_no_elasticsearch_versions() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = shared(ElasticDl { hang: false });
        let intel_mac = Ok((yerd_services::Os::Macos, yerd_services::Arch::X86_64));
        let err = elasticsearch_feed_versions(
            Language::En,
            dl.as_ref(),
            intel_mac.clone(),
            ELASTICSEARCH_FEED_TIMEOUT,
        )
        .await
        .unwrap_err();
        assert!(err.contains("Intel Macs"), "{err}");
        match available_services_for(&state, &dl, Ok(test_host()), intel_mac).await {
            Response::AvailableServices { services } => {
                let es = services
                    .iter()
                    .find(|s| s.service == "elasticsearch")
                    .unwrap();
                assert!(es.available.is_empty());
            }
            other => panic!("expected AvailableServices, got {other:?}"),
        }
    }

    #[test]
    fn refuses_downgrade_only_onto_a_shared_datadir_for_engines_refusing_older_data() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let cases: &[(&str, &str, &str, bool)] = &[
            ("elasticsearch", "9.6.0", "9.5.9", true),
            ("elasticsearch", "9.6.1", "9.6.0", true),
            ("elasticsearch", "9.6.0", "8.19.27", false),
            ("elasticsearch", "8.19.27", "9.6.0", false),
            ("elasticsearch", "9.5.9", "9.6.0", false),
            ("elasticsearch", "9.6.0", "9.6.0", false),
            ("redis", "9.1.1", "9.1.0", false),
            ("postgres", "17.6", "17.4", false),
        ];
        for (id, current, target, want) in cases {
            assert_eq!(
                refuses_downgrade(&*def_of(id), &dirs, &ver(current), &ver(target)),
                *want,
                "{id} {current} -> {target}"
            );
        }
    }

    #[tokio::test]
    async fn change_version_refuses_an_elasticsearch_downgrade_on_the_same_major() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "elasticsearch", "9.6.0");
        let inst = ServiceInstance {
            version: Some("9.6.0".to_owned()),
            port: Some(9200),
            ..ServiceInstance::default()
        };
        set_entry(&state, "elasticsearch", inst.clone()).await;
        let dl = crate::test_support::UrlDl::default();

        let (_, message) =
            err_parts(change_service_version("elasticsearch", "9.5.9", &state, &dl).await);

        assert!(
            message.contains("can't move back from 9.6.0 to 9.5.9"),
            "{message}"
        );
        assert_eq!(entry(&state, "elasticsearch").await, inst);
        assert_eq!(
            installed_versions("elasticsearch", &state.dirs),
            vec![ver("9.6.0")]
        );
        assert!(state.service_manager.lock().await.snapshots().is_empty());
    }

    #[tokio::test]
    async fn change_version_lets_elasticsearch_switch_major_and_redis_downgrade() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "elasticsearch", "9.6.0");
        install_fake(&state.dirs, "redis", "9.1.1");
        for (id, version) in [("elasticsearch", "9.6.0"), ("redis", "9.1.1")] {
            set_entry(
                &state,
                id,
                ServiceInstance {
                    version: Some(version.to_owned()),
                    ..ServiceInstance::default()
                },
            )
            .await;
        }
        let dl = crate::test_support::UrlDl::default();

        for (id, target) in [("elasticsearch", "8.19.27"), ("redis", "9.1.0")] {
            let (_, message) = err_parts(change_service_version(id, target, &state, &dl).await);
            assert!(!message.contains("can't move back"), "{id}: {message}");
        }
    }

    async fn set_entry(state: &DaemonState, id: &str, inst: ServiceInstance) {
        state
            .config
            .lock()
            .await
            .services
            .instances
            .insert(id.to_owned(), inst);
    }

    async fn entry(state: &DaemonState, id: &str) -> ServiceInstance {
        state
            .config
            .lock()
            .await
            .services
            .instances
            .get(id)
            .cloned()
            .unwrap()
    }

    #[test]
    fn secondary_port_of_reads_the_instance_or_the_default() {
        let ch = def_of("clickhouse");
        let redis = def_of("redis");
        let set = ServiceInstance {
            secondary_port: Some(9100),
            ..ServiceInstance::default()
        };
        assert_eq!(secondary_port_of(&*ch, None), Some(9000));
        assert_eq!(
            secondary_port_of(&*ch, Some(&ServiceInstance::default())),
            Some(9000)
        );
        assert_eq!(secondary_port_of(&*ch, Some(&set)), Some(9100));
        assert_eq!(secondary_port_of(&*redis, Some(&set)), None);
    }

    #[test]
    fn reserved_ports_include_both_clickhouse_ports() {
        let mut cfg = Config::default();
        cfg.services
            .instances
            .insert("clickhouse".to_owned(), ServiceInstance::default());
        let r = reserved_ports(&cfg);
        assert!(r.contains(&8123), "{r:?}");
        assert!(r.contains(&9000), "{r:?}");
    }

    #[tokio::test]
    async fn service_status_reports_the_secondary_port() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        set_entry(
            &state,
            "clickhouse",
            ServiceInstance {
                secondary_port: Some(9100),
                ..ServiceInstance::default()
            },
        )
        .await;
        let statuses = service_statuses(&state).await;
        let ch = statuses.iter().find(|s| s.service == "clickhouse").unwrap();
        assert_eq!(ch.secondary_port, Some(9100));
        let redis = statuses.iter().find(|s| s.service == "redis").unwrap();
        assert_eq!(redis.secondary_port, None);
    }

    #[tokio::test]
    async fn set_port_respects_the_clickhouse_native_port() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "clickhouse", CH_LTS);
        install_fake(&state.dirs, "redis", "8");
        set_entry(&state, "clickhouse", ServiceInstance::default()).await;

        let (code, _) = err_parts(set_service_port("redis", 9000, false, &state).await);
        assert_eq!(code, ErrorCode::PortInUse);

        let (code, _) = err_parts(set_service_port("redis", 9001, true, &state).await);
        assert_eq!(code, ErrorCode::InvalidPath);

        let (code, _) = err_parts(set_service_port("clickhouse", 8123, true, &state).await);
        assert_eq!(code, ErrorCode::PortInUse);

        assert!(matches!(
            set_service_port("clickhouse", 9000, true, &state).await,
            Response::Ok
        ));
        assert!(matches!(
            set_service_port("clickhouse", 9001, true, &state).await,
            Response::Ok
        ));
        let ch = entry(&state, "clickhouse").await;
        assert_eq!(ch.secondary_port, Some(9001));
        assert_eq!(ch.port, None);
    }

    #[test]
    fn record_started_keeps_a_secondary_port_stored_during_the_start() {
        let mut inst = ServiceInstance {
            secondary_port: Some(9100),
            ..ServiceInstance::default()
        };
        record_started(&mut inst, Some("26.8".to_owned()), 8123, Some(9000), None);
        assert_eq!(inst.secondary_port, Some(9100));
        assert_eq!(inst.port, Some(8123));
        assert_eq!(inst.version.as_deref(), Some("26.8"));

        let mut fresh = ServiceInstance::default();
        record_started(&mut fresh, None, 8123, Some(9000), None);
        assert_eq!(fresh.secondary_port, Some(9000));

        let mut redis = ServiceInstance::default();
        record_started(&mut redis, None, 6379, None, None);
        assert_eq!(redis.secondary_port, None);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn concurrent_port_sets_never_store_one_port_twice() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        install_fake(&state.dirs, "clickhouse", CH_LTS);
        set_entry(&state, "clickhouse", ServiceInstance::default()).await;
        for round in 0..20_u16 {
            let port = 20_000 + round * 2;
            let primary = {
                let state = Arc::clone(&state);
                tokio::spawn(
                    async move { set_service_port("clickhouse", port, false, &state).await },
                )
            };
            let native = {
                let state = Arc::clone(&state);
                tokio::spawn(
                    async move { set_service_port("clickhouse", port, true, &state).await },
                )
            };
            let results = [primary.await.unwrap(), native.await.unwrap()];
            let ok = results.iter().filter(|r| matches!(r, Response::Ok)).count();
            assert_eq!(ok, 1, "round {round}: {results:?}");
            let ch = entry(&state, "clickhouse").await;
            assert_ne!(ch.port, ch.secondary_port, "round {round}");
            set_entry(&state, "clickhouse", ServiceInstance::default()).await;
        }
    }

    #[tokio::test]
    async fn set_port_refuses_a_zero_native_port() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "clickhouse", CH_LTS);
        set_entry(&state, "clickhouse", ServiceInstance::default()).await;
        let (code, message) = err_parts(set_service_port("clickhouse", 0, true, &state).await);
        assert_eq!(code, ErrorCode::InvalidPath);
        assert!(message.contains("non-zero"), "{message}");
        assert_eq!(entry(&state, "clickhouse").await.secondary_port, None);
    }

    #[tokio::test]
    async fn set_port_frees_nothing_without_an_instance_entry() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state.dirs, "clickhouse", CH_LTS);
        set_entry(
            &state,
            "redis",
            ServiceInstance {
                port: Some(9000),
                ..ServiceInstance::default()
            },
        )
        .await;
        let (code, _) = err_parts(set_service_port("clickhouse", 9000, true, &state).await);
        assert_eq!(code, ErrorCode::PortInUse);
    }

    #[tokio::test]
    async fn the_add_flow_moves_the_native_port_past_a_reserved_one() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        set_entry(
            &state,
            "redis",
            ServiceInstance {
                port: Some(9000),
                ..ServiceInstance::default()
            },
        )
        .await;
        let picked = choose_secondary_port(&*def_of("clickhouse"), 8123, Language::En, &state)
            .await
            .unwrap()
            .unwrap();
        assert!(picked > 9000, "{picked}");
        assert_eq!(
            choose_secondary_port(&*def_of("redis"), 6379, Language::En, &state)
                .await
                .unwrap(),
            None
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn starting_clickhouse_preflights_its_native_port() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_failing_binary(&state.dirs, "clickhouse", CH_LTS, "never runs");
        let busy = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let native = busy.local_addr().unwrap().port();
        set_entry(
            &state,
            "clickhouse",
            ServiceInstance {
                port: Some(free_port()),
                ..ServiceInstance::default()
            },
        )
        .await;
        assert!(matches!(
            set_service_port("clickhouse", native, true, &state).await,
            Response::Ok
        ));

        let (code, message) = err_parts(start_service("clickhouse", &state).await);
        assert_eq!(code, ErrorCode::PortInUse, "{message}");
        assert!(message.contains(&native.to_string()), "{message}");

        let (code, message) = err_parts(restart_service("clickhouse", &state).await);
        assert_eq!(code, ErrorCode::PortInUse, "{message}");
        drop(busy);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod auto_start_tests {
    use std::sync::Mutex;

    use super::{run_auto_start, watch, Arc, ServiceError};

    #[tokio::test]
    async fn skips_everything_when_shutdown_already_requested() {
        let (_tx, mut rx) = watch::channel(true);
        let started: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let rec = started.clone();
        run_auto_start(
            vec!["redis".to_string(), "mysql".to_string()],
            &mut rx,
            move |w| {
                let rec = rec.clone();
                async move {
                    rec.lock().unwrap().push(w);
                    Ok::<(), ServiceError>(())
                }
            },
        )
        .await;
        assert!(started.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn stops_after_shutdown_trips_mid_loop() {
        let (tx, mut rx) = watch::channel(false);
        let tx = Arc::new(tx);
        let started: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let rec = started.clone();
        run_auto_start(
            vec!["redis".to_string(), "mysql".to_string()],
            &mut rx,
            move |w| {
                let rec = rec.clone();
                let tx = tx.clone();
                async move {
                    rec.lock().unwrap().push(w);
                    let _ = tx.send(true);
                    Ok::<(), ServiceError>(())
                }
            },
        )
        .await;
        let started = started.lock().unwrap();
        assert_eq!(started.len(), 1, "only the first instance should start");
        assert_eq!(started[0], "redis");
    }
}
