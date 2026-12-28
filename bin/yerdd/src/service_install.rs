//! Service install: download a prebuilt service archive from yerd's own
//! distribution and unpack it into yerd's data dir.
//!
//! Mirrors `php_install` (the I/O edge; version resolution + tar-member safety
//! are pure helpers from `yerd-services` / `yerd-php`). Unlike PHP - a single
//! binary - a service archive is a small tree (`bin/`, `lib/`, …), so the whole
//! archive is unpacked into a staging dir, then atomically renamed into place.
//! Every member stays inside the staging dir: names cannot traverse, nothing is
//! written through a symlink, symlinks must point inside the tree, hard links
//! must name a regular file already inside it, and setuid/setgid bits and
//! group/other write bits are stripped. Integrity is TLS-only (no sha pinning), as for
//! PHP. `MongoDB`, `ClickHouse` and Elasticsearch are the exceptions: they come
//! from the vendor's own downloads via [`crate::mongodb_install`],
//! [`crate::clickhouse_install`] and [`crate::elasticsearch_install`], which
//! verify each download's published SHA-256 (SHA-512 for Elasticsearch) and
//! reuse [`place_install`] and [`extract_tar_gz`] here.

use std::path::{Path, PathBuf};

use yerd_php::{is_safe_link_target, is_safe_member};
use yerd_supervise::Downloader;

use yerd_platform::PlatformDirs;
use yerd_services::elasticsearch;
use yerd_services::version::{self, VERSION_MARKER};
use yerd_services::{
    client, current_os_arch, listing_url, resolve_from_listing, DatadirScope, ReleaseSource,
    ServiceError, ServiceRegistry, ServiceVersion,
};

/// Serialises placing a new install against a purge's check-then-delete, so a
/// version that lands mid-purge can never lose a datadir it shares.
static INSTALL_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Proof that the caller holds the service install lock. [`place_install`]
/// demands one, so no install can land without taking the lock.
#[derive(Debug)]
pub(crate) struct InstallGuard {
    _held: tokio::sync::MutexGuard<'static, ()>,
}

/// Take the service install lock. Every install holds it while placing its
/// files, and a purge holds it from the sharing check through the delete.
pub(crate) async fn install_lock() -> InstallGuard {
    InstallGuard {
        _held: INSTALL_LOCK.lock().await,
    }
}

/// Install `service_id` at `version` into `data/services/<id>/<version>/`.
///
/// Resolves the artifact from yerd's services listing, streams the `.tar.gz` to
/// a temp file, safely unpacks it into a staging dir, verifies the server binary is present,
/// then atomically swaps it into place and records the version marker.
/// Idempotent: reinstalling replaces the dir.
///
/// `server_binary` is the expected `bin/<name>` of the type's server; a
/// versioned type that reaches install always has one, so `None` is rejected.
///
/// A type whose [`ReleaseSource`] is `MongoDbFeed` is installed from
/// `MongoDB`'s own feed by [`crate::mongodb_install::install`] instead, and
/// one whose source is `ClickHouseReleases` from `ClickHouse`'s GitHub
/// releases by [`crate::clickhouse_install::install`], and one whose source is
/// `ElasticArtifacts` from Elastic's downloads by
/// [`crate::elasticsearch_install::install`].
pub async fn install(
    service_id: &str,
    server_binary: Option<&str>,
    version: &ServiceVersion,
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
) -> Result<(), ServiceError> {
    install_holding_lock(service_id, server_binary, version, dirs, dl)
        .await
        .map(drop)
}

/// [`install`], returning the install lock still held, so the caller can
/// inspect the placed install before any other install can replace it.
pub(crate) async fn install_holding_lock(
    service_id: &str,
    server_binary: Option<&str>,
    version: &ServiceVersion,
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
) -> Result<InstallGuard, ServiceError> {
    let source = ServiceRegistry::builtin()
        .get(service_id)
        .map(|d| d.release_source());
    if source == Some(ReleaseSource::MongoDbFeed) {
        let host = crate::mongodb_install::host()?;
        return crate::mongodb_install::install(version, dirs, dl, &host).await;
    }
    if source == Some(ReleaseSource::ClickHouseReleases) {
        return crate::clickhouse_install::install(
            version,
            dirs,
            dl,
            current_os_arch()?,
            &crate::clickhouse_install::RunVersion,
        )
        .await;
    }
    if source == Some(ReleaseSource::ElasticArtifacts) {
        return crate::elasticsearch_install::install(version, dirs, dl, current_os_arch()?).await;
    }

    let server_binary = server_binary.ok_or_else(|| ServiceError::Unsupported {
        service: service_id.to_owned(),
        detail: "type has no server binary".into(),
    })?;

    let (os, arch) = current_os_arch()?;
    let listing = dl.download(&listing_url()).await?;
    let listing = String::from_utf8_lossy(&listing);
    let artifact = resolve_from_listing(&listing, service_id, version, os, arch)?;
    let archive = crate::download::fetch(
        dl,
        &crate::download::downloads_dir(dirs),
        &artifact.url,
        &crate::download::no_progress,
    )
    .await?;

    let guard = install_lock().await;
    place_install(&guard, service_id, version, dirs, |staging| {
        let gz = fs_ctx(archive.open(), archive.path())?;
        extract_tar_gz(gz, staging, &artifact.url, &|name| Some(name.to_path_buf()))?;
        require_file(staging, &format!("bin/{server_binary}"), &artifact.url)?;
        write_version_marker(staging)
    })?;
    Ok(guard)
}

/// Fill a fresh staging dir with `fill`, then atomically swap it into
/// `data/services/<id>/<version>/`, replacing any previous install. On any
/// failure the staging dir is removed and an existing install is left as it
/// was (unless the failure is in removing that install). `_installing` ties the
/// placement to the held [`install_lock`].
pub(crate) fn place_install(
    _installing: &InstallGuard,
    service_id: &str,
    version: &ServiceVersion,
    dirs: &PlatformDirs,
    fill: impl FnOnce(&Path) -> Result<(), ServiceError>,
) -> Result<(), ServiceError> {
    let svc_root = version::service_root(dirs, service_id);
    fs_ctx(std::fs::create_dir_all(&svc_root), &svc_root)?;
    let staging = svc_root.join(format!(".staging-{version}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);

    let staged = fs_ctx(std::fs::create_dir_all(&staging), &staging).and_then(|()| fill(&staging));
    if let Err(e) = staged {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(e);
    }

    let final_dir = version::install_dir(dirs, service_id, version);
    if final_dir.exists() {
        if let Err(e) = std::fs::remove_dir_all(&final_dir) {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(fs_err(&final_dir, &e));
        }
    }
    fs_ctx(std::fs::rename(&staging, &final_dir), &final_dir)
}

/// `ServiceError::Extract` naming `what` unless `staging/<rel>` is a file.
pub(crate) fn require_file(staging: &Path, rel: &str, what: &str) -> Result<(), ServiceError> {
    if staging.join(rel).is_file() {
        Ok(())
    } else {
        Err(extract_msg(what, format!("archive missing {rel}")))
    }
}

/// Record the install's version marker in `staging`.
pub(crate) fn write_version_marker(staging: &Path) -> Result<(), ServiceError> {
    let marker = staging.join(VERSION_MARKER);
    fs_ctx(std::fs::write(&marker, b"installed"), &marker)
}

/// Remove an installed version's files. With `purge`, also delete the engine's
/// stored data (destructive). For exact-version-scoped services this removes
/// the target store plus orphaned `data-*` stores, while preserving stores
/// owned by other versions whose expected server binary is still installed.
/// Returns the selected version's retained datadir path when data was kept.
///
/// `datadir_scope` selects the engine's compatibility layout.
pub fn uninstall(
    service_id: &str,
    server_binary: Option<&str>,
    datadir_scope: DatadirScope,
    version: &ServiceVersion,
    dirs: &PlatformDirs,
    purge: bool,
) -> Result<Option<std::path::PathBuf>, ServiceError> {
    let dir = version::install_dir(dirs, service_id, version);
    if dir.exists() {
        fs_ctx(std::fs::remove_dir_all(&dir), &dir)?;
    }
    let datadir = version::datadir(dirs, service_id, datadir_scope, version);
    if purge {
        if matches!(datadir_scope, DatadirScope::Version) {
            purge_version_datadirs(dirs, service_id, server_binary, version)?;
        } else if datadir.exists() {
            fs_ctx(std::fs::remove_dir_all(&datadir), &datadir)?;
        }
        Ok(None)
    } else {
        Ok(datadir.exists().then_some(datadir))
    }
}

/// After a purge of an engine's last installed version, delete its per-service
/// state files (log, rendered config, `conf.d`, init SQL), plus for an engine
/// that [`uses_es_path_conf`](yerd_services::ServiceDefinition::uses_es_path_conf)
/// its `config/` (which holds the keystore), `logs/` and `tmp/` dirs, then
/// remove the engine's state, data and runtime dirs if they are now empty.
///
/// It never removes a datadir or install dir: a datadir the user kept from an
/// earlier plain uninstall keeps the service root alive. It must not
/// `remove_dir_all` the state dir, because on macOS `state == data`, so that
/// dir is also the service root. Credentials are left to the purge's own
/// credentials cleanup. Only called for single-instance versioned engines, so
/// Reverb's per-site logs are out of scope.
pub(crate) fn remove_service_leftovers(
    service_id: &str,
    dirs: &PlatformDirs,
) -> Result<(), ServiceError> {
    let log = version::log_path(dirs, service_id);
    for file in [
        log.clone(),
        version::config_path(dirs, service_id),
        version::init_file_path(dirs, service_id),
    ] {
        remove_if_present(std::fs::remove_file(&file), &file)?;
    }
    let confd = version::confd_dir(dirs, service_id);
    remove_if_present(std::fs::remove_dir_all(&confd), &confd)?;
    let es_path_conf = ServiceRegistry::builtin()
        .get(service_id)
        .is_some_and(|d| d.uses_es_path_conf());
    if es_path_conf {
        let state = version::state_dir(dirs, service_id);
        for dir in [
            elasticsearch::CONFIG_DIR,
            elasticsearch::LOGS_DIR,
            elasticsearch::TMP_DIR,
        ] {
            let path = state.join(dir);
            remove_if_present(std::fs::remove_dir_all(&path), &path)?;
        }
    }
    let socket = version::socket_path(dirs, service_id);
    for dir in [
        log.parent(),
        Some(version::service_root(dirs, service_id).as_path()),
        socket.parent(),
    ]
    .into_iter()
    .flatten()
    {
        let _ = std::fs::remove_dir(dir);
    }
    Ok(())
}

/// Treat a removal of something already gone as success.
fn remove_if_present(r: std::io::Result<()>, path: &Path) -> Result<(), ServiceError> {
    match r {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => fs_ctx(other, path),
    }
}

/// Refuse a purge of `version` while another installed version of `service_id`
/// maps to the same datadir. Only this service's root is scanned, and a scan
/// error is returned as-is, so the check fails closed on this destructive path.
pub fn check_purge_exclusive(
    service_id: &str,
    server_binary: Option<&str>,
    datadir_scope: DatadirScope,
    version: &ServiceVersion,
    dirs: &PlatformDirs,
) -> Result<(), ServiceError> {
    let installed = match server_binary {
        Some(binary) => version::installed_versions(dirs, service_id, binary)?,
        None => Vec::new(),
    };
    let others = version::versions_sharing_datadir(datadir_scope, version, &installed);
    if others.is_empty() {
        return Ok(());
    }
    Err(ServiceError::DatadirShared {
        service: service_id.to_owned(),
        version: version.clone(),
        datadir: version::datadir(dirs, service_id, datadir_scope, version),
        others,
    })
}

/// Delete only exact-version datadirs under this service root. Install dirs,
/// staging dirs, notices, and unrelated entries are deliberately untouched.
fn purge_version_datadirs(
    dirs: &PlatformDirs,
    service_id: &str,
    server_binary: Option<&str>,
    target_version: &ServiceVersion,
) -> Result<(), ServiceError> {
    let root = version::service_root(dirs, service_id);
    let entries = match std::fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(fs_err(&root, &e)),
    };
    for entry in entries {
        let entry = entry.map_err(|e| fs_err(&root, &e))?;
        let name = entry.file_name();
        let Some(suffix) = name.to_str().and_then(|name| name.strip_prefix("data-")) else {
            continue;
        };
        if !entry
            .file_type()
            .map_err(|e| fs_err(&entry.path(), &e))?
            .is_dir()
        {
            continue;
        }
        let owned_by_other_install = suffix != target_version.as_str()
            && server_binary.is_some_and(|binary| {
                suffix
                    .parse::<ServiceVersion>()
                    .is_ok_and(|installed_version| {
                        version::server_path(dirs, service_id, binary, &installed_version).is_file()
                    })
            });
        if !owned_by_other_install {
            let path = entry.path();
            fs_ctx(std::fs::remove_dir_all(&path), &path)?;
        }
    }
    Ok(())
}

/// Unpack a `.tar.gz` into `dest`, preserving Unix permission bits (so the
/// server binary stays executable) minus setuid/setgid/sticky and group/other
/// write. `map` turns each member path into its path
/// under `dest`, or `None` to skip it. Paths stay [`Path`]s so a non-UTF-8
/// member name is unpacked under its own bytes. `what` names the archive in
/// errors.
///
/// Nothing is written outside `dest`, whatever the archive holds (issue #304):
/// member names must pass [`is_safe_member`] before and after mapping, no
/// member is created through a parent component that is a symlink, a symlink
/// member must satisfy [`is_safe_link_target`], and a hard link must name a
/// regular file already under `dest`. A member that maps to `dest` itself
/// (such as `./`) is skipped so it cannot change the root's mode, and a
/// directory member is refused where a symlink already stands, since a
/// trailing `/` would otherwise make `unpack` follow it. Everything
/// already under `dest` must come from earlier checked extractions, and
/// nothing else may write to it during extraction.
pub fn extract_tar_gz(
    gz: impl std::io::Read,
    dest: &Path,
    what: &str,
    map: &dyn Fn(&Path) -> Option<PathBuf>,
) -> Result<(), ServiceError> {
    let decoder = flate2::read::GzDecoder::new(gz);
    let mut archive = tar::Archive::new(decoder);
    archive.set_preserve_permissions(true);
    archive.set_mask(0o7022);
    let entries = archive.entries().map_err(|e| extract_err(what, &e))?;
    for entry in entries {
        let mut entry = entry.map_err(|e| extract_err(what, &e))?;
        let path = entry
            .path()
            .map_err(|e| extract_err(what, &e))?
            .into_owned();
        let name = path.to_string_lossy().into_owned();
        let Some(rel) = member_rel(&path, &name, what, map)? else {
            continue;
        };
        extract_member(&mut entry, dest, &rel, &name, what, map)?;
    }
    Ok(())
}

/// The checked path of member `path` relative to the extraction root, or
/// `None` when `map` skips it or it maps to the root itself.
fn member_rel(
    path: &Path,
    name: &str,
    what: &str,
    map: &dyn Fn(&Path) -> Option<PathBuf>,
) -> Result<Option<PathBuf>, ServiceError> {
    if !is_safe_member(name) {
        return Err(unsafe_member(what, name, None));
    }
    let Some(mapped) = map(path) else {
        return Ok(None);
    };
    if mapped.as_os_str().is_empty() {
        return Ok(None);
    }
    if !is_safe_member(&mapped.to_string_lossy()) {
        return Err(unsafe_member(what, name, None));
    }
    let rel: PathBuf = mapped
        .components()
        .filter(|c| matches!(c, std::path::Component::Normal(_)))
        .collect();
    if rel.as_os_str().is_empty() {
        return Ok(None);
    }
    Ok(Some(rel))
}

/// Write one member at `dest/rel`, enforcing the [`extract_tar_gz`] link and
/// symlink rules.
fn extract_member<R: std::io::Read>(
    entry: &mut tar::Entry<'_, R>,
    dest: &Path,
    rel: &Path,
    name: &str,
    what: &str,
    map: &dyn Fn(&Path) -> Option<PathBuf>,
) -> Result<(), ServiceError> {
    create_real_parents(dest, rel, name, what)?;
    let out = dest.join(rel);
    let kind = entry.header().entry_type();
    if kind.is_dir()
        && out
            .symlink_metadata()
            .is_ok_and(|m| m.file_type().is_symlink())
    {
        return Err(unsafe_member(what, name, Some("directory over a symlink")));
    }
    if kind.is_symlink() {
        let target = link_target(entry, name, what)?;
        if !is_safe_link_target(rel, &target) {
            return Err(unsafe_member(
                what,
                name,
                Some(&format!(
                    "link target {} leaves the archive",
                    target.display()
                )),
            ));
        }
    } else if kind.is_hard_link() {
        let target = link_target(entry, name, what)?;
        let src = hard_link_source(&target, dest, map, name, what)?;
        return fs_ctx(std::fs::hard_link(&src, &out), &out);
    }
    entry.unpack(&out).map_err(|e| extract_err(what, &e))?;
    Ok(())
}

/// Create the missing parent directories of `rel` under `dest` one component at
/// a time, refusing a component that is a symlink or not a directory, so no
/// member can be written through a link planted by an earlier member.
fn create_real_parents(
    dest: &Path,
    rel: &Path,
    name: &str,
    what: &str,
) -> Result<(), ServiceError> {
    let mut cur = dest.to_path_buf();
    let parents = rel.parent().into_iter().flat_map(Path::components);
    for c in parents.filter(|c| matches!(c, std::path::Component::Normal(_))) {
        cur.push(c);
        match std::fs::symlink_metadata(&cur) {
            Ok(m) if m.file_type().is_symlink() => {
                return Err(unsafe_member(what, name, Some("written through a symlink")));
            }
            Ok(m) if m.is_dir() => {}
            Ok(_) => {
                return Err(unsafe_member(what, name, Some("parent is not a directory")));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                fs_ctx(std::fs::create_dir(&cur), &cur)?;
            }
            Err(e) => return Err(fs_err(&cur, &e)),
        }
    }
    Ok(())
}

fn link_target<R: std::io::Read>(
    entry: &tar::Entry<'_, R>,
    name: &str,
    what: &str,
) -> Result<PathBuf, ServiceError> {
    entry
        .link_name()
        .map_err(|e| extract_err(what, &e))?
        .map(std::borrow::Cow::into_owned)
        .ok_or_else(|| unsafe_member(what, name, Some("link without a target")))
}

/// Resolve a hard-link member's target the way member names are resolved (name
/// check, `map`, name check) and accept it only when it is a regular file
/// already extracted under `dest`. `Entry::unpack` would resolve it against the
/// process working directory instead.
fn hard_link_source(
    link: &Path,
    dest: &Path,
    map: &dyn Fn(&Path) -> Option<PathBuf>,
    name: &str,
    what: &str,
) -> Result<PathBuf, ServiceError> {
    let refused = || {
        unsafe_member(
            what,
            name,
            Some(&format!("hard link target {}", link.display())),
        )
    };
    if !is_safe_member(&link.to_string_lossy()) {
        return Err(refused());
    }
    let rel = map(link).ok_or_else(refused)?;
    if !is_safe_member(&rel.to_string_lossy()) {
        return Err(refused());
    }
    let joined = dest.join(&rel);
    let src = joined.canonicalize().map_err(|_| refused())?;
    let root = fs_ctx(dest.canonicalize(), dest)?;
    let is_file = std::fs::symlink_metadata(&src).is_ok_and(|m| m.is_file());
    if !src.starts_with(&root) || !is_file {
        return Err(refused());
    }
    Ok(src)
}

fn unsafe_member(what: &str, name: &str, why: Option<&str>) -> ServiceError {
    let detail = match why {
        Some(why) => format!("unsafe archive member {name:?}: {why}"),
        None => format!("unsafe archive member {name:?}"),
    };
    extract_msg(what, detail)
}

/// Reconcile the service client shims in `{data}/bin` against what's installed:
/// link each installed engine's allowlisted client names that at least one
/// installed build ships to `yerd_bin` (the multi-call binary that resolves the
/// running version at call time) and prune the rest. Prunes by name-ownership
/// and only ever removes symlinks. Callers must hold the shared `shim_reconcile`
/// mutex. Unix-only; no-op elsewhere.
#[cfg(unix)]
pub fn reconcile_client_shims(dirs: &PlatformDirs, yerd_bin: &Path) -> Result<(), ServiceError> {
    let bin = crate::tools::bin_dir(dirs);
    fs_ctx(std::fs::create_dir_all(&bin), &bin)?;
    let registry = ServiceRegistry::builtin();
    let installed = version::discover_installed(dirs, &registry)?;
    let has_client = |id: &str, name: &str| {
        installed.get(id).is_some_and(|versions| {
            versions.iter().any(|v| {
                version::install_dir(dirs, id, v)
                    .join("bin")
                    .join(name)
                    .is_file()
            })
        })
    };
    let plan = client::shim_plan(&registry, &installed, &has_client);
    for name in plan.link {
        let link = bin.join(name);
        crate::php_install::place_symlink(&link, yerd_bin).map_err(|e| ServiceError::Extract {
            what: link.display().to_string(),
            detail: e.to_string(),
        })?;
    }
    for name in plan.prune {
        let _ = crate::php_install::remove_if_symlink(&bin.join(name));
    }
    Ok(())
}

/// Non-Unix: service client shims are not supported, so there is nothing to reconcile.
#[cfg(not(unix))]
pub fn reconcile_client_shims(_dirs: &PlatformDirs, _yerd_bin: &Path) -> Result<(), ServiceError> {
    Ok(())
}

pub(crate) fn fs_ctx<T>(r: std::io::Result<T>, path: &Path) -> Result<T, ServiceError> {
    r.map_err(|e| fs_err(path, &e))
}

fn fs_err(path: &Path, e: &std::io::Error) -> ServiceError {
    ServiceError::Extract {
        what: path.display().to_string(),
        detail: e.to_string(),
    }
}

fn extract_err(what: &str, e: &dyn std::fmt::Display) -> ServiceError {
    extract_msg(what, e.to_string())
}

pub(crate) fn extract_msg(what: &str, detail: String) -> ServiceError {
    ServiceError::Extract {
        what: what.to_owned(),
        detail,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    fn dirs_in(root: &Path) -> PlatformDirs {
        PlatformDirs {
            config: root.join("config"),
            data: root.join("data"),
            state: root.join("state"),
            cache: root.join("cache"),
            runtime: root.join("runtime"),
        }
    }

    #[cfg(unix)]
    fn fake_install(dirs: &PlatformDirs, id: &str, server: &str, version: &str) {
        let bin = version::service_root(dirs, id).join(version).join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join(server), b"binary").unwrap();
        let registry = ServiceRegistry::builtin();
        let tools = registry.get(id).and_then(|d| d.client_tools()).unwrap();
        for name in tools.binaries {
            std::fs::write(bin.join(name), b"client").unwrap();
        }
    }

    #[cfg(unix)]
    fn client_names() -> Vec<&'static str> {
        ServiceRegistry::builtin()
            .iter()
            .filter_map(|d| d.client_tools())
            .flat_map(|t| t.binaries.iter().copied())
            .collect()
    }

    #[cfg(unix)]
    #[test]
    fn reconcile_client_shims_links_installed_engine_clients_to_yerd() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        fake_install(&dirs, "mysql", "mysqld", "8.4.2");
        fake_install(&dirs, "postgres", "postgres", "17.0");
        let yerd = tmp.path().join("yerd");

        reconcile_client_shims(&dirs, &yerd).unwrap();

        let bin = dirs.data.join("bin");
        for name in [
            "mysql",
            "mysqldump",
            "psql",
            "pg_dump",
            "pg_dumpall",
            "pg_restore",
            "createdb",
        ] {
            assert_eq!(std::fs::read_link(bin.join(name)).unwrap(), yerd, "{name}");
        }
        for name in ["mariadb", "mariadb-dump", "valkey-cli"] {
            assert!(bin.join(name).symlink_metadata().is_err(), "{name}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn reconcile_client_shims_skips_clients_the_installed_build_lacks() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        fake_install(&dirs, "postgres", "postgres", "17.0");
        let missing = version::service_root(&dirs, "postgres")
            .join("17.0")
            .join("bin")
            .join("createdb");
        std::fs::remove_file(missing).unwrap();
        let yerd = tmp.path().join("yerd");

        reconcile_client_shims(&dirs, &yerd).unwrap();

        let bin = dirs.data.join("bin");
        assert_eq!(std::fs::read_link(bin.join("psql")).unwrap(), yerd);
        assert!(bin.join("createdb").symlink_metadata().is_err());
    }

    #[cfg(unix)]
    #[test]
    fn reconcile_client_shims_prunes_stale_symlinks_only() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let bin = dirs.data.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::os::unix::fs::symlink(tmp.path().join("yerd"), bin.join("valkey-cli")).unwrap();
        std::fs::write(bin.join("mysql"), b"user file").unwrap();

        reconcile_client_shims(&dirs, &tmp.path().join("yerd")).unwrap();

        assert!(bin.join("valkey-cli").symlink_metadata().is_err());
        assert_eq!(std::fs::read(bin.join("mysql")).unwrap(), b"user file");
    }

    #[cfg(unix)]
    #[test]
    fn reconcile_client_shims_with_nothing_installed_leaves_no_clients() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());

        reconcile_client_shims(&dirs, &tmp.path().join("yerd")).unwrap();

        let bin = dirs.data.join("bin");
        for name in client_names() {
            assert!(bin.join(name).symlink_metadata().is_err(), "{name}");
        }
    }

    fn tar_gz_raw(members: &[(&[u8], &[u8])]) -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        for (name, body) in members {
            let mut header = tar::Header::new_gnu();
            header.as_gnu_mut().unwrap().name[..name.len()].copy_from_slice(name);
            header.set_size(body.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            builder.append(&header, *body).unwrap();
        }
        let tar = builder.into_inner().unwrap();
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        std::io::Write::write_all(&mut gz, &tar).unwrap();
        gz.finish().unwrap()
    }

    #[tokio::test]
    async fn install_streams_the_archive_and_leaves_no_temp_file() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let (os, arch) = current_os_arch().unwrap();
        let version: ServiceVersion = "9.1.0".parse().unwrap();
        let listing = format!(
            r#"{{"schema":1,"services":{{"redis":{{"versions":[{{"version":"9.1.0","platforms":["{}"]}}]}}}}}}"#,
            yerd_services::platform_token(os, arch)
        );
        let mut dl = crate::test_support::UrlDl::default().with(&listing_url(), &listing);
        dl.0.insert(
            yerd_services::artifact_url("redis", &version, os, arch),
            tar_gz_raw(&[(b"bin/redis-server", b"server")]),
        );

        install("redis", Some("redis-server"), &version, &dirs, &dl)
            .await
            .unwrap();

        let root = version::install_dir(&dirs, "redis", &version);
        assert_eq!(
            std::fs::read(root.join("bin/redis-server")).unwrap(),
            b"server"
        );
        let downloads = crate::download::downloads_dir(&dirs);
        assert_eq!(std::fs::read_dir(&downloads).unwrap().count(), 0);
    }

    #[test]
    fn extract_tar_gz_maps_and_skips_members() {
        let tmp = tempfile::tempdir().unwrap();
        let bytes = tar_gz_raw(&[
            (b"root/bin/server", b"server"),
            (b"root/bin/drop-me", b"x"),
            (b"root/LICENSE", b"text"),
        ]);
        let map = |name: &Path| {
            let rel = name.strip_prefix("root").ok()?;
            (rel != Path::new("bin/drop-me")).then(|| rel.to_path_buf())
        };

        extract_tar_gz(bytes.as_slice(), tmp.path(), "a.tgz", &map).unwrap();

        assert_eq!(
            std::fs::read(tmp.path().join("bin/server")).unwrap(),
            b"server"
        );
        assert!(tmp.path().join("LICENSE").is_file());
        assert!(!tmp.path().join("bin/drop-me").exists());
        assert!(!tmp.path().join("root").exists());
    }

    #[test]
    fn extract_tar_gz_rejects_an_unsafe_member_before_mapping() {
        let tmp = tempfile::tempdir().unwrap();
        let bytes = tar_gz_raw(&[(b"root/../../escape", b"x")]);

        let err = extract_tar_gz(bytes.as_slice(), tmp.path(), "a.tgz", &|_| {
            Some(PathBuf::from("safe"))
        });

        assert!(
            matches!(&err, Err(ServiceError::Extract { detail, .. }) if detail.contains("unsafe")),
            "{err:?}"
        );
        assert!(!tmp.path().join("safe").exists());
    }

    /// The mapper sees a non-UTF-8 member name byte for byte, so the identity
    /// mapping of the services.json install path keeps it unchanged.
    #[cfg(unix)]
    #[test]
    fn extract_tar_gz_hands_the_mapper_non_utf8_names_unchanged() {
        use std::os::unix::ffi::OsStrExt;

        let tmp = tempfile::tempdir().unwrap();
        let raw: &[u8] = b"root/caf\xe9.txt";
        let bytes = tar_gz_raw(&[(raw, b"x")]);
        let seen = std::cell::RefCell::new(Vec::new());
        let map = |name: &Path| {
            seen.borrow_mut().push(name.as_os_str().as_bytes().to_vec());
            None
        };

        extract_tar_gz(bytes.as_slice(), tmp.path(), "a.tgz", &map).unwrap();

        assert_eq!(seen.into_inner(), vec![raw.to_vec()]);
    }

    #[tokio::test]
    async fn place_install_removes_staging_when_fill_fails() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let v: ServiceVersion = "8.0".parse().unwrap();
        let guard = install_lock().await;

        let err = place_install(&guard, "mongodb", &v, &dirs, |staging| {
            std::fs::write(staging.join("partial"), b"x").unwrap();
            Err(extract_msg("x", "boom".to_owned()))
        });

        assert!(err.is_err());
        let root = version::service_root(&dirs, "mongodb");
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn purge_check_refuses_postgres_major_shared_with_another_install() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        fake_install(&dirs, "postgres", "postgres", "17.2");
        fake_install(&dirs, "postgres", "postgres", "17.5");
        let root = version::service_root(&dirs, "postgres");
        std::fs::create_dir_all(root.join("data-17")).unwrap();
        std::fs::write(root.join("data-17/PG_VERSION"), b"17").unwrap();

        let res = check_purge_exclusive(
            "postgres",
            Some("postgres"),
            DatadirScope::Major,
            &"17.2".parse().unwrap(),
            &dirs,
        );

        assert!(matches!(
            &res,
            Err(ServiceError::DatadirShared { others, datadir, .. })
                if others.iter().map(ServiceVersion::as_str).eq(["17.5"])
                    && *datadir == root.join("data-17")
        ));
        let msg = res.unwrap_err().to_string();
        assert!(msg.contains("17.5") && msg.contains("uninstall"), "{msg}");
        assert!(root.join("17.2/bin/postgres").is_file());
        assert!(root.join("data-17/PG_VERSION").is_file());
    }

    #[cfg(unix)]
    #[test]
    fn purge_check_allows_postgres_major_no_other_install_uses() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        fake_install(&dirs, "postgres", "postgres", "17.2");
        fake_install(&dirs, "postgres", "postgres", "16.4");

        check_purge_exclusive(
            "postgres",
            Some("postgres"),
            DatadirScope::Major,
            &"17.2".parse().unwrap(),
            &dirs,
        )
        .unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn purge_check_ignores_other_services() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        fake_install(&dirs, "postgres", "postgres", "17.2");
        std::fs::write(version::service_root(&dirs, "mysql"), b"not a directory").unwrap();
        assert!(version::discover_installed(&dirs, &ServiceRegistry::builtin()).is_err());

        check_purge_exclusive(
            "postgres",
            Some("postgres"),
            DatadirScope::Major,
            &"17.2".parse().unwrap(),
            &dirs,
        )
        .unwrap();
    }

    /// A release-line scoped uninstall keeps or purges only its own line's
    /// `data-<major>.<minor>`; other lines' data is never touched.
    #[test]
    fn release_line_scoped_uninstall_touches_only_its_line() {
        for purge in [false, true] {
            let tmp = tempfile::tempdir().unwrap();
            let dirs = dirs_in(tmp.path());
            let root = version::service_root(&dirs, "mongodb");
            for name in ["8.0.38", "data-8.0", "data-8.2", "data-7.0"] {
                std::fs::create_dir_all(root.join(name)).unwrap();
            }

            let kept = uninstall(
                "mongodb",
                Some("mongod"),
                DatadirScope::ReleaseLine,
                &"8.0.38".parse().unwrap(),
                &dirs,
                purge,
            )
            .unwrap();

            assert!(!root.join("8.0.38").exists(), "purge {purge}");
            assert_eq!(root.join("data-8.0").exists(), !purge, "purge {purge}");
            assert_eq!(
                kept,
                (!purge).then(|| root.join("data-8.0")),
                "purge {purge}"
            );
            assert!(root.join("data-8.2").is_dir(), "purge {purge}");
            assert!(root.join("data-7.0").is_dir(), "purge {purge}");
        }
    }

    #[test]
    fn remove_service_leftovers_clears_state_and_empty_dirs() {
        let cases = [
            (false, false, false),
            (false, true, true),
            (true, false, false),
            (true, true, true),
        ];
        for (state_is_data, keep_older_datadir, want_root_exists) in cases {
            let tmp = tempfile::tempdir().unwrap();
            let mut dirs = dirs_in(tmp.path());
            if state_is_data {
                dirs.state = dirs.data.clone();
            }
            let id = "postgres";
            let state_files = [
                version::log_path(&dirs, id),
                version::config_path(&dirs, id),
                version::confd_dir(&dirs, id).join("50-local.cnf"),
                version::init_file_path(&dirs, id),
            ];
            for file in &state_files {
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, b"x").unwrap();
            }
            let runtime = version::socket_path(&dirs, id)
                .parent()
                .unwrap()
                .to_path_buf();
            std::fs::create_dir_all(&runtime).unwrap();
            let root = version::service_root(&dirs, id);
            let kept = root.join("data-16").join("x");
            if keep_older_datadir {
                std::fs::create_dir_all(kept.parent().unwrap()).unwrap();
                std::fs::write(&kept, b"keep").unwrap();
            }

            remove_service_leftovers(id, &dirs).unwrap();

            let case = format!("state_is_data {state_is_data}, kept {keep_older_datadir}");
            for file in &state_files {
                assert!(!file.exists(), "{case}: {} survived", file.display());
            }
            assert!(!version::confd_dir(&dirs, id).exists(), "{case}");
            assert_eq!(root.exists(), want_root_exists, "{case}");
            if want_root_exists {
                assert_eq!(std::fs::read(&kept).unwrap(), b"keep", "{case}");
            }
            assert!(!runtime.exists(), "{case}");
        }
    }

    #[test]
    fn remove_service_leftovers_clears_the_elasticsearch_config_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let mut dirs = dirs_in(tmp.path());
        dirs.state = dirs.data.clone();
        let id = "elasticsearch";
        let state = version::state_dir(&dirs, id);
        let files = [
            state.join("config/elasticsearch.yml"),
            state.join("config/elasticsearch.keystore"),
            state.join("config/jvm.options.d/10-yerd-heap.options"),
            state.join("logs/yerd.json"),
            state.join("tmp/geoip-databases/x"),
            version::log_path(&dirs, id),
            version::confd_dir(&dirs, id).join("50-local.yml"),
        ];
        for file in &files {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, b"x").unwrap();
        }

        remove_service_leftovers(id, &dirs).unwrap();

        for dir in ["config", "logs", "tmp"] {
            assert!(!state.join(dir).exists(), "{dir}");
        }
        assert!(!version::service_root(&dirs, id).exists());
    }

    #[test]
    fn version_scoped_purge_removes_all_retained_datadirs_only() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let root = version::service_root(&dirs, "meilisearch");
        for name in ["data-1.10", "data-1.11", "data-1.12", "1.12", ".staging-x"] {
            std::fs::create_dir_all(root.join(name)).unwrap();
        }
        std::fs::write(root.join("data-not-a-directory"), b"keep").unwrap();

        uninstall(
            "meilisearch",
            Some("meilisearch"),
            DatadirScope::Version,
            &"1.12".parse().unwrap(),
            &dirs,
            true,
        )
        .unwrap();

        for name in ["data-1.10", "data-1.11", "data-1.12", "1.12"] {
            assert!(!root.join(name).exists(), "{name} should be removed");
        }
        assert!(root.join(".staging-x").is_dir());
        assert!(root.join("data-not-a-directory").is_file());
    }

    #[test]
    fn version_scoped_uninstall_without_purge_retains_every_datadir() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let root = version::service_root(&dirs, "meilisearch");
        for name in ["data-1.11", "data-1.12", "1.12"] {
            std::fs::create_dir_all(root.join(name)).unwrap();
        }

        let retained = uninstall(
            "meilisearch",
            Some("meilisearch"),
            DatadirScope::Version,
            &"1.12".parse().unwrap(),
            &dirs,
            false,
        )
        .unwrap();

        assert_eq!(retained, Some(root.join("data-1.12")));
        assert!(root.join("data-1.11").is_dir());
        assert!(root.join("data-1.12").is_dir());
    }

    #[test]
    fn version_scoped_purge_preserves_datadir_owned_by_another_install() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let root = version::service_root(&dirs, "meilisearch");
        for version in ["1.11", "1.12"] {
            std::fs::create_dir_all(root.join(version).join("bin")).unwrap();
            std::fs::write(root.join(version).join("bin/meilisearch"), b"binary").unwrap();
            std::fs::create_dir_all(root.join(format!("data-{version}"))).unwrap();
        }
        std::fs::create_dir_all(root.join("data-1.10")).unwrap();

        uninstall(
            "meilisearch",
            Some("meilisearch"),
            DatadirScope::Version,
            &"1.11".parse().unwrap(),
            &dirs,
            true,
        )
        .unwrap();

        assert!(!root.join("1.11").exists());
        assert!(!root.join("data-1.11").exists());
        assert!(
            !root.join("data-1.10").exists(),
            "orphan should be reclaimed"
        );
        assert!(root.join("1.12/bin/meilisearch").is_file());
        assert!(
            root.join("data-1.12").is_dir(),
            "live version data must survive"
        );
    }
}
