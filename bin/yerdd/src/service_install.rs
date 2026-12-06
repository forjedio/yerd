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
//! PHP. `MongoDB` is the exception: it comes from `MongoDB`'s own feed via
//! [`crate::mongodb_install`], which verifies each archive's SHA-256 and reuses
//! [`place_install`] and [`extract_tar_gz`] here.

use std::path::{Path, PathBuf};

use yerd_php::{is_safe_link_target, is_safe_member};
use yerd_supervise::Downloader;

use yerd_platform::PlatformDirs;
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
/// Resolves the artifact from yerd's services listing, downloads the `.tar.gz`,
/// safely unpacks it into a staging dir, verifies the server binary is present,
/// then atomically swaps it into place and records the version marker.
/// Idempotent: reinstalling replaces the dir.
///
/// `server_binary` is the expected `bin/<name>` of the type's server; a
/// versioned type that reaches install always has one, so `None` is rejected.
///
/// A type whose [`ReleaseSource`] is `MongoDbFeed` is installed from
/// `MongoDB`'s own feed by [`crate::mongodb_install::install`] instead.
pub async fn install(
    service_id: &str,
    server_binary: Option<&str>,
    version: &ServiceVersion,
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
) -> Result<(), ServiceError> {
    let source = ServiceRegistry::builtin()
        .get(service_id)
        .map(|d| d.release_source());
    if source == Some(ReleaseSource::MongoDbFeed) {
        let host = crate::mongodb_install::host()?;
        return crate::mongodb_install::install(version, dirs, dl, &host).await;
    }

    let server_binary = server_binary.ok_or_else(|| ServiceError::Unsupported {
        service: service_id.to_owned(),
        detail: "type has no server binary".into(),
    })?;

    let (os, arch) = current_os_arch()?;
    let listing = dl.download(&listing_url()).await?;
    let listing = String::from_utf8_lossy(&listing);
    let artifact = resolve_from_listing(&listing, service_id, version, os, arch)?;
    let bytes = dl.download(&artifact.url).await?;

    let guard = install_lock().await;
    place_install(&guard, service_id, version, dirs, |staging| {
        extract_tar_gz(&bytes, staging, &artifact.url, &|name| {
            Some(name.to_path_buf())
        })?;
        require_file(staging, &format!("bin/{server_binary}"), &artifact.url)?;
        write_version_marker(staging)
    })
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
/// (such as `./`) is skipped so it cannot change the root's mode. Everything
/// already under `dest` must come from earlier checked extractions, and
/// nothing else may write to it during extraction.
pub(crate) fn extract_tar_gz(
    gz_bytes: &[u8],
    dest: &Path,
    what: &str,
    map: &dyn Fn(&Path) -> Option<PathBuf>,
) -> Result<(), ServiceError> {
    let decoder = flate2::read::GzDecoder::new(gz_bytes);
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
        if !is_safe_member(&name) {
            return Err(unsafe_member(what, &name, None));
        }
        let Some(mapped) = map(&path) else {
            continue;
        };
        if !is_safe_member(&mapped.to_string_lossy()) {
            return Err(unsafe_member(what, &name, None));
        }
        if !mapped
            .components()
            .any(|c| matches!(c, std::path::Component::Normal(_)))
        {
            continue;
        }
        create_real_parents(dest, &mapped, &name, what)?;
        let out = dest.join(&mapped);
        let kind = entry.header().entry_type();
        if kind.is_symlink() {
            let target = link_target(&entry, &name, what)?;
            if !is_safe_link_target(&mapped, &target) {
                return Err(unsafe_member(
                    what,
                    &name,
                    Some(&format!(
                        "link target {} leaves the archive",
                        target.display()
                    )),
                ));
            }
        } else if kind.is_hard_link() {
            let target = link_target(&entry, &name, what)?;
            let src = hard_link_source(&target, dest, map, &name, what)?;
            fs_ctx(std::fs::hard_link(&src, &out), &out)?;
            continue;
        }
        entry.unpack(&out).map_err(|e| extract_err(what, &e))?;
    }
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

        extract_tar_gz(&bytes, tmp.path(), "a.tgz", &map).unwrap();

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

        let err = extract_tar_gz(&bytes, tmp.path(), "a.tgz", &|_| {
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

        extract_tar_gz(&bytes, tmp.path(), "a.tgz", &map).unwrap();

        assert_eq!(seen.into_inner(), vec![raw.to_vec()]);
    }

    enum Member<'a> {
        File(&'a str, &'a [u8]),
        Dir(&'a str),
        Symlink(&'a str, &'a str),
        Hardlink(&'a str, &'a str),
    }

    fn tar_gz_members(members: &[Member<'_>]) -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        for member in members {
            let mut header = tar::Header::new_gnu();
            let (path, kind, link, body): (&str, tar::EntryType, Option<&str>, &[u8]) = match member
            {
                Member::File(p, b) => (p, tar::EntryType::Regular, None, b),
                Member::Dir(p) => (p, tar::EntryType::Directory, None, b""),
                Member::Symlink(p, t) => (p, tar::EntryType::Symlink, Some(t), b""),
                Member::Hardlink(p, t) => (p, tar::EntryType::Link, Some(t), b""),
            };
            header.set_path(path).unwrap();
            header.set_entry_type(kind);
            if let Some(link) = link {
                header.set_link_name(link).unwrap();
            }
            header.set_size(body.len() as u64);
            header.set_mode(if kind.is_dir() { 0o755 } else { 0o644 });
            header.set_cksum();
            builder.append(&header, body).unwrap();
        }
        let tar = builder.into_inner().unwrap();
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        std::io::Write::write_all(&mut gz, &tar).unwrap();
        gz.finish().unwrap()
    }

    fn nested_dest(tmp: &Path) -> PathBuf {
        let dest = tmp.join("a/b/c/dest");
        std::fs::create_dir_all(&dest).unwrap();
        dest
    }

    #[allow(clippy::unnecessary_wraps)]
    fn identity(p: &Path) -> Option<PathBuf> {
        Some(p.to_path_buf())
    }

    fn assert_unsafe(result: &Result<(), ServiceError>, needle: &str) {
        assert!(
            matches!(result, Err(ServiceError::Extract { detail, .. }) if detail.contains(needle)),
            "{result:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn extract_tar_gz_refuses_the_issue_304_symlink_escape() {
        let tmp = tempfile::tempdir().unwrap();
        let dest = nested_dest(tmp.path());
        let bytes = tar_gz_members(&[
            Member::Symlink("root/bin/x", "../../../../.."),
            Member::File("root/bin/x/marker.txt", b"pwned"),
        ]);

        let result = extract_tar_gz(&bytes, &dest, "a.tgz", &identity);

        assert_unsafe(&result, "unsafe");
        assert!(dest.join("root/bin/x").symlink_metadata().is_err());
        assert!(!tmp.path().join("a/marker.txt").exists());
    }

    #[cfg(unix)]
    #[test]
    fn extract_tar_gz_refuses_an_absolute_symlink_target() {
        let tmp = tempfile::tempdir().unwrap();
        let dest = nested_dest(tmp.path());
        let bytes = tar_gz_members(&[Member::Symlink("root/lib/l", "/etc/hosts")]);

        let result = extract_tar_gz(&bytes, &dest, "a.tgz", &identity);

        assert_unsafe(&result, "leaves the archive");
        assert!(dest.join("root/lib/l").symlink_metadata().is_err());
    }

    #[cfg(unix)]
    #[test]
    fn extract_tar_gz_refuses_writing_through_an_in_tree_symlink() {
        let tmp = tempfile::tempdir().unwrap();
        let dest = nested_dest(tmp.path());
        let bytes = tar_gz_members(&[
            Member::File("root/bin/keep", b"k"),
            Member::Symlink("root/lnk", "bin"),
            Member::File("root/lnk/f", b"f"),
        ]);

        let result = extract_tar_gz(&bytes, &dest, "a.tgz", &identity);

        assert_unsafe(&result, "written through a symlink");
        assert!(!dest.join("root/bin/f").exists());
    }

    #[cfg(unix)]
    #[test]
    fn extract_tar_gz_refuses_a_link_placed_through_a_self_symlink() {
        let tmp = tempfile::tempdir().unwrap();
        let dest = nested_dest(tmp.path());
        let bytes = tar_gz_members(&[
            Member::Symlink("d", "."),
            Member::Symlink("d/d/d/x", "../../.."),
        ]);

        let result = extract_tar_gz(&bytes, &dest, "a.tgz", &identity);

        assert_unsafe(&result, "written through a symlink");
        assert!(dest
            .join("d")
            .symlink_metadata()
            .unwrap()
            .file_type()
            .is_symlink());
    }

    #[test]
    fn extract_tar_gz_refuses_escaping_hard_links() {
        for target in ["/etc/hosts", "../outside", "missing", "root/dir"] {
            let tmp = tempfile::tempdir().unwrap();
            let dest = nested_dest(tmp.path());
            std::fs::write(tmp.path().join("a/b/c/outside"), b"secret").unwrap();
            let bytes =
                tar_gz_members(&[Member::Dir("root/dir/"), Member::Hardlink("root/h", target)]);

            let result = extract_tar_gz(&bytes, &dest, "a.tgz", &identity);

            assert_unsafe(&result, "unsafe");
            assert!(dest.join("root/h").symlink_metadata().is_err(), "{target}");
        }
    }

    #[test]
    fn extract_tar_gz_refuses_a_hard_link_to_a_skipped_member() {
        let tmp = tempfile::tempdir().unwrap();
        let dest = nested_dest(tmp.path());
        let bytes = tar_gz_members(&[
            Member::File("root/skip", b"x"),
            Member::Hardlink("root/h", "root/skip"),
        ]);
        let map = |p: &Path| (p != Path::new("root/skip")).then(|| p.to_path_buf());

        let result = extract_tar_gz(&bytes, &dest, "a.tgz", &map);

        assert_unsafe(&result, "unsafe");
        assert!(dest.join("root/h").symlink_metadata().is_err());
    }

    #[cfg(unix)]
    #[test]
    fn extract_tar_gz_keeps_in_tree_symlinks_and_hard_links() {
        let tmp = tempfile::tempdir().unwrap();
        let dest = nested_dest(tmp.path());
        let bytes = tar_gz_members(&[
            Member::File("root/lib/libfoo.so.1.2", b"so"),
            Member::Symlink("root/lib/libfoo.so", "libfoo.so.1.2"),
            Member::Symlink("root/bin/tool", "../lib/libfoo.so"),
            Member::Hardlink("root/lib/copy", "root/lib/libfoo.so.1.2"),
        ]);
        let map = |p: &Path| p.strip_prefix("root").ok().map(Path::to_path_buf);

        extract_tar_gz(&bytes, &dest, "a.tgz", &map).unwrap();

        assert_eq!(
            std::fs::read_link(dest.join("lib/libfoo.so")).unwrap(),
            Path::new("libfoo.so.1.2")
        );
        assert_eq!(
            std::fs::read_link(dest.join("bin/tool")).unwrap(),
            Path::new("../lib/libfoo.so")
        );
        assert_eq!(std::fs::read(dest.join("bin/tool")).unwrap(), b"so");
        assert_eq!(std::fs::read(dest.join("lib/copy")).unwrap(), b"so");
    }

    #[cfg(unix)]
    #[test]
    fn extract_tar_gz_strips_special_and_group_write_bits_and_skips_the_root() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let dest = nested_dest(tmp.path());
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o7777;
        let before = mode(&dest);
        let mut builder = tar::Builder::new(Vec::new());
        for (path, kind, bits) in [
            ("./", tar::EntryType::Directory, 0o777),
            ("bin/", tar::EntryType::Directory, 0o777),
            ("bin/server", tar::EntryType::Regular, 0o4777),
        ] {
            let mut header = tar::Header::new_gnu();
            header.set_path(path).unwrap();
            header.set_entry_type(kind);
            header.set_mode(bits);
            header.set_size(0);
            header.set_cksum();
            builder.append(&header, std::io::empty()).unwrap();
        }
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        std::io::Write::write_all(&mut gz, &builder.into_inner().unwrap()).unwrap();

        extract_tar_gz(&gz.finish().unwrap(), &dest, "a.tgz", &identity).unwrap();

        assert_eq!(mode(&dest), before);
        assert_eq!(mode(&dest.join("bin")), 0o755);
        assert_eq!(mode(&dest.join("bin/server")), 0o755);
    }

    #[cfg(unix)]
    #[test]
    fn extract_tar_gz_replaces_a_symlink_instead_of_writing_through_it() {
        let tmp = tempfile::tempdir().unwrap();
        let dest = nested_dest(tmp.path());
        let bytes = tar_gz_members(&[
            Member::File("root/t", b"target"),
            Member::Symlink("root/l", "t"),
            Member::File("root/l", b"new"),
        ]);

        extract_tar_gz(&bytes, &dest, "a.tgz", &identity).unwrap();

        assert_eq!(std::fs::read(dest.join("root/t")).unwrap(), b"target");
        let l = dest.join("root/l");
        assert!(l.symlink_metadata().unwrap().file_type().is_file());
        assert_eq!(std::fs::read(l).unwrap(), b"new");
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
