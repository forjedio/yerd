//! `MongoDB` install edge: fetch `MongoDB`'s own feeds, pick this host's server
//! and `mongosh` builds, download both archives unmodified from `MongoDB`'s
//! servers, check each against the feed's SHA-256, and unpack them into one
//! versioned install tree (`bin/mongod`, `bin/mongosh`, licence texts).
//!
//! The decisions (feed parsing, build choice, member filtering, digest check)
//! are pure in [`yerd_services::mongodb`]; this module only does the I/O. Every
//! download goes through the caller's [`Downloader`], which the daemon builds
//! with `crate::network::downloader`, so the outbound proxy applies.

use std::path::{Path, PathBuf};

use yerd_php::is_safe_member;
use yerd_platform::PlatformDirs;
use yerd_services::mongodb::{
    self, ArchiveKind, MongoDownload, MongoHost, OsRelease, MONGODB_FEED_URL, MONGOSH_FEED_URL,
};
use yerd_services::{current_os_arch, Os, ServiceError, ServiceVersion};
use yerd_supervise::Downloader;

use crate::download::TempDownload;
use crate::service_install::{
    extract_msg, extract_tar_gz, fs_ctx, place_install, require_file, write_version_marker,
};

const SERVICE_ID: &str = "mongodb";

/// How many `mongosh` releases, newest first, to try before giving up on a
/// digest mismatch.
const SHELL_ATTEMPTS: usize = 3;

/// The host `MongoDB` builds are chosen for: the OS and CPU, plus the parsed
/// `os-release` on Linux.
///
/// # Errors
/// [`ServiceError::UnsupportedPlatform`] off macOS/Linux or on an unknown CPU.
pub(crate) fn host() -> Result<MongoHost, ServiceError> {
    let (os, arch) = current_os_arch()?;
    Ok(match os {
        Os::Macos => MongoHost::Macos(arch),
        Os::Linux => MongoHost::Linux {
            arch,
            os_release: read_os_release(),
        },
    })
}

/// The host's `os-release`, from `/etc/os-release` or else
/// `/usr/lib/os-release`; `None` when neither is readable.
#[cfg(target_os = "linux")]
fn read_os_release() -> Option<OsRelease> {
    ["/etc/os-release", "/usr/lib/os-release"]
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok())
        .map(|text| mongodb::parse_os_release(&text))
}

/// Off Linux there is no `os-release`; [`host`] never asks for one there.
#[cfg(not(target_os = "linux"))]
fn read_os_release() -> Option<OsRelease> {
    None
}

/// Every `MongoDB` version installable on `host`, ascending.
///
/// # Errors
/// The feed download failing.
pub(crate) async fn available(
    dl: &dyn Downloader,
    host: &MongoHost,
) -> Result<Vec<ServiceVersion>, ServiceError> {
    let feed = dl.download(MONGODB_FEED_URL).await?;
    Ok(mongodb::server_versions(&feed, host))
}

/// Install `MongoDB` `version` for `host` into
/// `data/services/mongodb/<version>/`, replacing any previous install of it.
///
/// Both archives are downloaded and verified before anything touches disk; a
/// failure at any step (including `mongosh`) leaves no partial install. On
/// success the install lock is returned still held, so the caller decides when
/// another install may land.
///
/// # Errors
/// [`ServiceError::VersionUnavailable`] when the feed has no build of `version`
/// (or no `mongosh`) for `host`, [`ServiceError::Integrity`] on a digest
/// mismatch, and download or unpack failures.
pub(crate) async fn install(
    version: &ServiceVersion,
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
    host: &MongoHost,
) -> Result<crate::service_install::InstallGuard, ServiceError> {
    let server_feed = dl.download(MONGODB_FEED_URL).await?;
    let server = mongodb::resolve_server(&server_feed, version, host)?;
    let shell_feed = dl.download(MONGOSH_FEED_URL).await?;
    let shells = mongodb::shell_candidates(&shell_feed, host)?;

    let downloads = crate::download::downloads_dir(dirs);
    let server_archive = fetch_verified(dl, &downloads, &server).await?;
    let (shell, shell_archive) = fetch_first_verified(dl, &downloads, &shells).await?;

    let guard = crate::service_install::install_lock().await;
    place_install(&guard, SERVICE_ID, version, dirs, |staging| {
        unpack(
            &server_archive,
            &server,
            staging,
            mongodb::keep_server_member,
        )?;
        unpack(&shell_archive, shell, staging, mongodb::keep_shell_member)?;
        require_file(staging, "bin/mongod", &server.url)?;
        require_file(staging, "bin/mongosh", &shell.url)?;
        write_version_marker(staging)
    })?;
    Ok(guard)
}

/// Stream `download` into a temp file under `dir` and check it against its
/// published digest; a mismatch drops (and so removes) the file.
async fn fetch_verified(
    dl: &dyn Downloader,
    dir: &Path,
    download: &MongoDownload,
) -> Result<TempDownload, ServiceError> {
    let archive =
        crate::download::fetch(dl, dir, &download.url, &crate::download::no_progress).await?;
    let got = fs_ctx(crate::download::sha256_file(archive.path()), archive.path())?;
    mongodb::verify_sha256_hex(&got, &download.sha256, &download.url)?;
    Ok(archive)
}

/// Download the first of `candidates` (newest first, at most
/// [`SHELL_ATTEMPTS`]) whose archive matches its published digest. A digest
/// mismatch or a failed download moves on to the next candidate; when every
/// attempt fails, the last error is returned.
async fn fetch_first_verified<'a>(
    dl: &dyn Downloader,
    dir: &Path,
    candidates: &'a [MongoDownload],
) -> Result<(&'a MongoDownload, TempDownload), ServiceError> {
    let mut last = None;
    for candidate in candidates.iter().take(SHELL_ATTEMPTS) {
        match fetch_verified(dl, dir, candidate).await {
            Ok(archive) => return Ok((candidate, archive)),
            Err(e) => {
                tracing::warn!(url = %candidate.url, error = %e, "mongosh download failed, trying an older release");
                last = Some(e);
            }
        }
    }
    match last {
        Some(e) => Err(e),
        None => Err(ServiceError::VersionUnavailable {
            service: "mongosh".to_owned(),
            version: "latest".parse()?,
        }),
    }
}

/// Unpack `archive` into `staging` with the archive's top-level dir stripped,
/// keeping only the members `keep` accepts.
fn unpack(
    archive: &TempDownload,
    download: &MongoDownload,
    staging: &Path,
    keep: fn(&str) -> bool,
) -> Result<(), ServiceError> {
    let map = |name: &Path| {
        name.to_str()
            .and_then(mongodb::strip_archive_root)
            .filter(|rel| keep(rel))
            .map(PathBuf::from)
    };
    let file = fs_ctx(archive.open(), archive.path())?;
    match download.kind {
        ArchiveKind::TarGz => extract_tar_gz(file, staging, &download.url, &map),
        ArchiveKind::Zip => extract_zip(file, staging, &download.url, &map),
    }
}

/// Unpack a zip into `dest` through `map` (as [`extract_tar_gz`] does),
/// streaming each entry to disk because the macOS `mongosh` binary is large.
/// Unix mode bits are kept; an entry without them gets `0o755` under `bin/`
/// and `0o644` elsewhere.
fn extract_zip(
    zip: impl std::io::Read + std::io::Seek,
    dest: &Path,
    what: &str,
    map: &dyn Fn(&Path) -> Option<PathBuf>,
) -> Result<(), ServiceError> {
    let mut archive = zip::ZipArchive::new(zip).map_err(|e| extract_msg(what, e.to_string()))?;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| extract_msg(what, e.to_string()))?;
        let Some(enclosed) = entry.enclosed_name() else {
            return Err(extract_msg(
                what,
                format!("unsafe archive member {:?}", entry.name()),
            ));
        };
        let name = enclosed.to_string_lossy().into_owned();
        if !is_safe_member(&name) {
            return Err(extract_msg(what, format!("unsafe archive member {name:?}")));
        }
        let Some(rel) = map(&enclosed) else {
            continue;
        };
        if !is_safe_member(&rel.to_string_lossy()) {
            return Err(extract_msg(what, format!("unsafe archive member {name:?}")));
        }
        let out = dest.join(&rel);
        if entry.is_dir() {
            fs_ctx(std::fs::create_dir_all(&out), &out)?;
            continue;
        }
        if let Some(parent) = out.parent() {
            fs_ctx(std::fs::create_dir_all(parent), parent)?;
        }
        let mut file = fs_ctx(std::fs::File::create(&out), &out)?;
        fs_ctx(std::io::copy(&mut entry, &mut file), &out)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = entry.unix_mode().unwrap_or(if rel.starts_with("bin/") {
                0o755
            } else {
                0o644
            });
            fs_ctx(
                std::fs::set_permissions(&out, std::fs::Permissions::from_mode(mode & 0o7777)),
                &out,
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use std::collections::HashMap;
    use std::io::{Cursor, Write};

    use yerd_services::release::Arch;
    use yerd_services::s3::sigv4::sha256_hex;
    use yerd_services::version;

    use super::*;

    const SERVER_LINUX_URL: &str =
        "https://fastdl.mongodb.org/linux/mongodb-linux-x86_64-ubuntu2204-8.0.38.tgz";
    const SERVER_MAC_URL: &str = "https://fastdl.mongodb.org/osx/mongodb-macos-arm64-8.0.38.tgz";
    const SHELL_LINUX_URL: &str =
        "https://downloads.mongodb.com/compass/mongosh-2.14.3-linux-x64.tgz";
    const SHELL_MAC_URL: &str =
        "https://downloads.mongodb.com/compass/mongosh-2.14.3-darwin-arm64.zip";

    struct UrlDownloader {
        routes: HashMap<String, Vec<u8>>,
    }

    #[async_trait::async_trait]
    impl Downloader for UrlDownloader {
        async fn download(&self, url: &str) -> Result<Vec<u8>, yerd_supervise::DownloadError> {
            self.routes
                .get(url)
                .cloned()
                .ok_or_else(|| yerd_supervise::DownloadError::Transport {
                    url: url.to_owned(),
                    reason: "no route".into(),
                })
        }
    }

    fn dirs_in(root: &Path) -> PlatformDirs {
        PlatformDirs {
            config: root.join("config"),
            data: root.join("data"),
            state: root.join("state"),
            cache: root.join("cache"),
            runtime: root.join("runtime"),
        }
    }

    fn linux_host() -> MongoHost {
        MongoHost::Linux {
            arch: Arch::X86_64,
            os_release: Some(mongodb::parse_os_release(
                "ID=ubuntu\nVERSION_ID=\"22.04\"\n",
            )),
        }
    }

    fn tar_gz(members: &[(&str, &[u8], u32)]) -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        for (name, body, mode) in members {
            let mut header = tar::Header::new_gnu();
            header.set_size(body.len() as u64);
            header.set_mode(*mode);
            header.set_cksum();
            builder.append_data(&mut header, name, *body).unwrap();
        }
        let tar = builder.into_inner().unwrap();
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(&tar).unwrap();
        gz.finish().unwrap()
    }

    fn zip_of(members: &[(&str, &[u8], u32)]) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut w = zip::ZipWriter::new(Cursor::new(&mut buf));
            for (name, body, mode) in members {
                let opts: zip::write::FileOptions<()> =
                    zip::write::FileOptions::default().unix_permissions(*mode);
                w.start_file(*name, opts).unwrap();
                w.write_all(body).unwrap();
            }
            w.finish().unwrap();
        }
        buf
    }

    fn server_tgz() -> Vec<u8> {
        tar_gz(&[
            ("mongodb-linux-x86_64-8.0.38/bin/mongod", b"mongod", 0o755),
            ("mongodb-linux-x86_64-8.0.38/bin/mongos", b"mongos", 0o755),
            (
                "mongodb-linux-x86_64-8.0.38/bin/install_compass",
                b"compass",
                0o755,
            ),
            (
                "mongodb-linux-x86_64-8.0.38/LICENSE-Community.txt",
                b"sspl",
                0o644,
            ),
        ])
    }

    fn shell_tgz() -> Vec<u8> {
        tar_gz(&[
            ("mongosh-2.14.3-linux-x64/bin/mongosh", b"mongosh", 0o755),
            (
                "mongosh-2.14.3-linux-x64/bin/mongosh_crypt_v1.so",
                b"crypt",
                0o755,
            ),
            ("mongosh-2.14.3-linux-x64/LICENSE-mongosh", b"apache", 0o644),
            ("mongosh-2.14.3-linux-x64/README", b"readme", 0o644),
        ])
    }

    fn server_feed(url: &str, sha: &str) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "versions": [{
                "version": "8.0.38",
                "production_release": true,
                "downloads": [
                    {"edition": "targeted", "target": "ubuntu2204", "arch": "x86_64",
                     "archive": {"url": SERVER_LINUX_URL, "sha256": if url == SERVER_LINUX_URL { sha } else { "00" }}},
                    {"edition": "base", "target": "macos", "arch": "arm64",
                     "archive": {"url": SERVER_MAC_URL, "sha256": if url == SERVER_MAC_URL { sha } else { "00" }}}
                ]
            }]
        }))
        .unwrap()
    }

    fn shell_feed(linux_sha: &str, mac_sha: &str) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "versions": [{
                "version": "2.14.3",
                "downloads": [
                    {"arch": "x86_64", "distro": "linux",
                     "archive": {"type": "tgz", "url": SHELL_LINUX_URL, "sha256": linux_sha}},
                    {"arch": "arm64", "distro": "darwin",
                     "archive": {"type": "zip", "url": SHELL_MAC_URL, "sha256": mac_sha}}
                ]
            }]
        }))
        .unwrap()
    }

    fn linux_routes(server: Vec<u8>, shell: Vec<u8>) -> UrlDownloader {
        let server_sha = sha256_hex(&server);
        let shell_sha = sha256_hex(&shell);
        UrlDownloader {
            routes: HashMap::from([
                (
                    MONGODB_FEED_URL.to_owned(),
                    server_feed(SERVER_LINUX_URL, &server_sha),
                ),
                (MONGOSH_FEED_URL.to_owned(), shell_feed(&shell_sha, "00")),
                (SERVER_LINUX_URL.to_owned(), server),
                (SHELL_LINUX_URL.to_owned(), shell),
            ]),
        }
    }

    fn ver(s: &str) -> ServiceVersion {
        s.parse().unwrap()
    }

    fn service_root_entries(dirs: &PlatformDirs) -> Vec<String> {
        match std::fs::read_dir(version::service_root(dirs, SERVICE_ID)) {
            Ok(entries) => entries
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    fn assert_nothing_installed(dirs: &PlatformDirs) {
        let entries = service_root_entries(dirs);
        assert!(entries.is_empty(), "leftover entries: {entries:?}");
    }

    #[tokio::test]
    async fn linux_install_unpacks_server_and_shell_without_mongos() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let dl = linux_routes(server_tgz(), shell_tgz());

        install(&ver("8.0.38"), &dirs, &dl, &linux_host())
            .await
            .unwrap();

        let root = version::install_dir(&dirs, SERVICE_ID, &ver("8.0.38"));
        assert_eq!(std::fs::read(root.join("bin/mongod")).unwrap(), b"mongod");
        assert_eq!(std::fs::read(root.join("bin/mongosh")).unwrap(), b"mongosh");
        assert!(root.join("bin/mongosh_crypt_v1.so").is_file());
        assert!(root.join("LICENSE-Community.txt").is_file());
        assert!(root.join("LICENSE-mongosh").is_file());
        assert!(root.join(yerd_services::version::VERSION_MARKER).is_file());
        assert!(!root.join("bin/mongos").exists());
        assert!(!root.join("bin/install_compass").exists());
        assert!(!root.join("README").exists());
        assert_eq!(service_root_entries(&dirs), vec!["8.0.38".to_owned()]);
    }

    #[tokio::test]
    async fn macos_install_unpacks_the_zip_shell_as_executable() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let server = tar_gz(&[("mongodb-macos-aarch64--8.0.38/bin/mongod", b"mongod", 0o755)]);
        let shell = zip_of(&[
            ("mongosh-2.14.3-darwin-arm64/bin/mongosh", b"mongosh", 0o755),
            (
                "mongosh-2.14.3-darwin-arm64/LICENSE-mongosh",
                b"apache",
                0o644,
            ),
        ]);
        let dl = UrlDownloader {
            routes: HashMap::from([
                (
                    MONGODB_FEED_URL.to_owned(),
                    server_feed(SERVER_MAC_URL, &sha256_hex(&server)),
                ),
                (
                    MONGOSH_FEED_URL.to_owned(),
                    shell_feed("00", &sha256_hex(&shell)),
                ),
                (SERVER_MAC_URL.to_owned(), server),
                (SHELL_MAC_URL.to_owned(), shell),
            ]),
        };

        install(&ver("8.0.38"), &dirs, &dl, &MongoHost::Macos(Arch::Aarch64))
            .await
            .unwrap();

        let root = version::install_dir(&dirs, SERVICE_ID, &ver("8.0.38"));
        let mongosh = root.join("bin/mongosh");
        assert_eq!(std::fs::read(&mongosh).unwrap(), b"mongosh");
        assert!(root.join("LICENSE-mongosh").is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&mongosh).unwrap().permissions().mode();
            assert_eq!(mode & 0o111, 0o111, "mongosh must be executable: {mode:o}");
        }
    }

    #[tokio::test]
    async fn a_checksum_mismatch_on_either_archive_installs_nothing() {
        for corrupt_server in [true, false] {
            let tmp = tempfile::tempdir().unwrap();
            let dirs = dirs_in(tmp.path());
            let mut dl = linux_routes(server_tgz(), shell_tgz());
            let url = if corrupt_server {
                SERVER_LINUX_URL
            } else {
                SHELL_LINUX_URL
            };
            dl.routes.insert(url.to_owned(), b"tampered".to_vec());

            let err = install(&ver("8.0.38"), &dirs, &dl, &linux_host())
                .await
                .unwrap_err();

            assert!(
                matches!(&err, ServiceError::Integrity { what, .. } if what == url),
                "{err:?}"
            );
            assert_nothing_installed(&dirs);
        }
    }

    /// A two-release `mongosh` feed: 2.14.3 at [`SHELL_LINUX_URL`] with
    /// `newest_sha`, then 2.14.2 at [`OLDER_SHELL_URL`] with `older_sha`.
    fn two_shell_feed(newest_sha: &str, older_sha: &str) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "versions": [
                {"version": "2.14.3", "downloads": [
                    {"arch": "x86_64", "distro": "linux",
                     "archive": {"type": "tgz", "url": SHELL_LINUX_URL, "sha256": newest_sha}}
                ]},
                {"version": "2.14.2", "downloads": [
                    {"arch": "x86_64", "distro": "linux",
                     "archive": {"type": "tgz", "url": OLDER_SHELL_URL, "sha256": older_sha}}
                ]}
            ]
        }))
        .unwrap()
    }

    const OLDER_SHELL_URL: &str =
        "https://downloads.mongodb.com/compass/mongosh-2.14.2-linux-x64.tgz";

    /// When the newest `mongosh` fails, by a wrong published digest (as
    /// MongoDB's feed has shipped for 2.14.3) or a failed download, the install
    /// falls back to the next older release that verifies, never skipping the
    /// digest check.
    #[tokio::test]
    async fn a_failing_newest_shell_falls_back_to_an_older_release() {
        let shell = shell_tgz();
        let good = sha256_hex(&shell);
        let cases: &[(&str, &str, bool)] = &[
            ("wrong digest", "00", true),
            ("download error", good.as_str(), false),
        ];
        for (label, newest_sha, newest_served) in cases {
            let tmp = tempfile::tempdir().unwrap();
            let dirs = dirs_in(tmp.path());
            let mut dl = linux_routes(server_tgz(), shell.clone());
            dl.routes.insert(
                MONGOSH_FEED_URL.to_owned(),
                two_shell_feed(newest_sha, &good),
            );
            if !newest_served {
                dl.routes.remove(SHELL_LINUX_URL);
            }
            dl.routes.insert(OLDER_SHELL_URL.to_owned(), shell.clone());

            install(&ver("8.0.38"), &dirs, &dl, &linux_host())
                .await
                .unwrap_or_else(|e| panic!("{label}: {e}"));

            let root = version::install_dir(&dirs, SERVICE_ID, &ver("8.0.38"));
            assert_eq!(
                std::fs::read(root.join("bin/mongosh")).unwrap(),
                b"mongosh",
                "{label}"
            );
            let downloads = crate::download::downloads_dir(&dirs);
            assert_eq!(std::fs::read_dir(&downloads).unwrap().count(), 0, "{label}");
        }
    }

    /// When every `mongosh` candidate fails, the last failure is reported and
    /// nothing is installed.
    #[tokio::test]
    async fn every_shell_failing_returns_the_last_error() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let mut dl = linux_routes(server_tgz(), shell_tgz());
        dl.routes
            .insert(MONGOSH_FEED_URL.to_owned(), two_shell_feed("00", "00"));
        dl.routes.remove(SHELL_LINUX_URL);
        dl.routes.insert(OLDER_SHELL_URL.to_owned(), shell_tgz());

        let err = install(&ver("8.0.38"), &dirs, &dl, &linux_host())
            .await
            .unwrap_err();

        assert!(
            matches!(&err, ServiceError::Integrity { what, .. } if what == OLDER_SHELL_URL),
            "expected the older release's digest error, got {err:?}"
        );
        assert_nothing_installed(&dirs);
    }

    #[tokio::test]
    async fn a_version_missing_from_the_feed_is_unavailable() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let dl = linux_routes(server_tgz(), shell_tgz());

        let err = install(&ver("7.0.45"), &dirs, &dl, &linux_host())
            .await
            .unwrap_err();

        assert!(
            matches!(&err, ServiceError::VersionUnavailable { service, .. } if service == "mongodb"),
            "{err:?}"
        );
        assert_nothing_installed(&dirs);
    }

    #[tokio::test]
    async fn a_shell_archive_without_mongosh_fails_and_cleans_up() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let shell = tar_gz(&[("mongosh-2.14.3-linux-x64/LICENSE-mongosh", b"apache", 0o644)]);
        let dl = linux_routes(server_tgz(), shell);

        let err = install(&ver("8.0.38"), &dirs, &dl, &linux_host())
            .await
            .unwrap_err();

        assert!(
            matches!(&err, ServiceError::Extract { detail, .. } if detail.contains("bin/mongosh")),
            "{err:?}"
        );
        assert_nothing_installed(&dirs);
    }

    #[test]
    fn extract_zip_rejects_a_traversal_member() {
        let tmp = tempfile::tempdir().unwrap();
        let bytes = zip_of(&[("root/bin/../../../escape", b"x", 0o644)]);

        let err = extract_zip(Cursor::new(bytes), tmp.path(), "evil.zip", &|n| {
            Some(n.to_owned())
        });

        assert!(matches!(err, Err(ServiceError::Extract { .. })), "{err:?}");
    }
}
