//! Elasticsearch install edge: read Elastic's version API, confirm which
//! candidates are actually published for this host, download the unmodified
//! tarball from Elastic's servers, check it against the SHA-512 Elastic
//! publishes beside it, and unpack it into a versioned install tree.
//!
//! The decisions (version parsing, which lines are offered, URLs, the
//! `.sha512` shape, the digest check) are pure in
//! [`yerd_services::elasticsearch`]; this module only does the I/O. Every
//! request goes through the caller's [`Downloader`], which the daemon builds
//! with `crate::network::downloader`, so the outbound proxy applies.

use std::path::{Path, PathBuf};

use yerd_platform::PlatformDirs;
use yerd_services::elasticsearch::{self, VERSIONS_URL};
use yerd_services::mongodb::strip_archive_root;
use yerd_services::{Arch, Os, ServiceError, ServiceVersion};
use yerd_supervise::{DownloadError, Downloader};

use crate::download::TempDownload;
use crate::service_install::{
    extract_msg, extract_tar_gz, fs_ctx, place_install, require_file, write_version_marker,
    InstallGuard,
};

const SERVICE_ID: &str = "elasticsearch";

/// Elastic's tarball platform token for this host.
///
/// # Errors
/// [`ServiceError::UnsupportedPlatform`] on an Intel Mac, for which Elastic
/// no longer publishes builds of current releases.
fn platform(os: Os, arch: Arch) -> Result<&'static str, ServiceError> {
    elasticsearch::platform(os, arch).ok_or_else(|| ServiceError::UnsupportedPlatform {
        detail: "Elastic no longer publishes Elasticsearch builds for Intel Macs".to_owned(),
    })
}

/// Whether a download failed with HTTP 404. [`DownloadError`] carries no
/// status code, but the daemon's downloader fails on a non-success status
/// with reqwest's text, `HTTP status client error (404 Not Found) for url
/// (...)`.
fn is_not_found(e: &DownloadError) -> bool {
    matches!(e, DownloadError::Transport { reason, .. } if reason.contains("(404 "))
}

/// The newest published version of each offered line (newest 9.x, newest
/// 8.19.x) for this host, ascending.
///
/// Each line's candidates ([`elasticsearch::probe_order`]) are tried newest
/// first by fetching their `.sha512`; a 404 moves on to the next older one, and
/// a line whose candidates all 404 is left out.
///
/// # Errors
/// An unsupported host, the version API failing or not parsing, or any probe
/// failing with something other than a 404.
pub(crate) async fn available(
    dl: &dyn Downloader,
    (os, arch): (Os, Arch),
) -> Result<Vec<ServiceVersion>, ServiceError> {
    let platform = platform(os, arch)?;
    let body = dl.download(VERSIONS_URL).await?;
    let versions = elasticsearch::parse_versions(&body)?;
    let mut groups = elasticsearch::probe_order(&versions).into_iter();
    let nine = groups.next().unwrap_or_default();
    let eight = groups.next().unwrap_or_default();
    let (nine, eight) = tokio::join!(
        first_published(dl, &nine, platform),
        first_published(dl, &eight, platform)
    );
    let mut out: Vec<ServiceVersion> = [nine?, eight?].into_iter().flatten().collect();
    out.sort();
    Ok(out)
}

/// The first of `candidates` whose `.sha512` is published, or `None` when
/// every one answers 404.
async fn first_published(
    dl: &dyn Downloader,
    candidates: &[ServiceVersion],
    platform: &str,
) -> Result<Option<ServiceVersion>, ServiceError> {
    for candidate in candidates {
        match dl
            .download(&elasticsearch::sha512_url(candidate, platform))
            .await
        {
            Ok(_) => return Ok(Some(candidate.clone())),
            Err(e) if is_not_found(&e) => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(None)
}

/// Install Elasticsearch `version` into
/// `data/services/elasticsearch/<version>/`, replacing any previous install of
/// it.
///
/// Any listed `9.x.y` or `8.19.y` installs, not only the newest, so a picker
/// that went stale between listing and click still works. The tarball is
/// downloaded and verified before anything is unpacked; on success the install
/// lock is returned still held, so the caller decides when another install may
/// land.
///
/// # Errors
/// [`ServiceError::VersionUnavailable`] for a label that is not a listed
/// version of an offered line or whose `.sha512` is not published,
/// [`ServiceError::Integrity`] on a malformed `.sha512` or a digest mismatch,
/// and download or unpack failures.
pub(crate) async fn install(
    version: &ServiceVersion,
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
    (os, arch): (Os, Arch),
) -> Result<InstallGuard, ServiceError> {
    let platform = platform(os, arch)?;
    let unavailable = || ServiceError::VersionUnavailable {
        service: SERVICE_ID.to_owned(),
        version: version.clone(),
    };
    if !elasticsearch::is_numeric_triple(version.as_str())
        || !elasticsearch::is_offered_line(version)
    {
        return Err(unavailable());
    }
    let listed = elasticsearch::parse_versions(&dl.download(VERSIONS_URL).await?)?;
    if !listed.contains(version) {
        return Err(unavailable());
    }

    let name = elasticsearch::tarball_name(version, platform);
    let url = elasticsearch::tarball_url(version, platform);
    let sha_body = match dl
        .download(&elasticsearch::sha512_url(version, platform))
        .await
    {
        Ok(body) => body,
        Err(e) if is_not_found(&e) => return Err(unavailable()),
        Err(e) => return Err(e.into()),
    };
    let want = elasticsearch::parse_sha512(&String::from_utf8_lossy(&sha_body), &name)?;

    let downloads = crate::download::downloads_dir(dirs);
    let archive =
        crate::download::fetch(dl, &downloads, &url, &crate::download::no_progress).await?;
    let path = archive.path().to_path_buf();
    let got =
        tokio::task::spawn_blocking(move || fs_ctx(crate::download::sha512_file(&path), &path))
            .await
            .map_err(|e| extract_msg(&url, e.to_string()))??;
    elasticsearch::verify_sha512_hex(&got, &want, &url)?;

    let guard = crate::service_install::install_lock().await;
    let version = version.clone();
    let dirs = dirs.clone();
    let task_url = url.clone();
    tokio::task::spawn_blocking(move || {
        place(&guard, &version, &dirs, &archive, &task_url)?;
        drop(archive);
        Ok(guard)
    })
    .await
    .map_err(|e| extract_msg(&url, e.to_string()))?
}

/// Unpack the verified `archive` as the install of `version`, holding
/// `guard`. Runs on a blocking thread: unpacking is synchronous file work.
fn place(
    guard: &InstallGuard,
    version: &ServiceVersion,
    dirs: &PlatformDirs,
    archive: &TempDownload,
    url: &str,
) -> Result<(), ServiceError> {
    place_install(guard, SERVICE_ID, version, dirs, |staging| {
        let map = |member: &Path| {
            member
                .to_str()
                .and_then(strip_archive_root)
                .map(PathBuf::from)
        };
        let file = fs_ctx(archive.open(), archive.path())?;
        extract_tar_gz(file, staging, url, &map)?;
        require_file(staging, "bin/elasticsearch", url)?;
        for rel in elasticsearch::INSTALL_CONFIG_FILES {
            require_file(staging, rel, url)?;
        }
        write_version_marker(staging)
    })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use std::collections::{HashMap, HashSet};
    use std::io::Write;
    use std::sync::Mutex;

    use sha2::{Digest, Sha512};
    use yerd_services::version;

    use super::*;

    const MAC: (Os, Arch) = (Os::Macos, Arch::Aarch64);
    const LINUX: (Os, Arch) = (Os::Linux, Arch::X86_64);

    const VERSIONS: &str = r#"{"versions":["8.18.8","8.19.25","8.19.26","8.19.27-SNAPSHOT","8.19.27","9.4.11","9.5.9","9.6.0","9.6.1-SNAPSHOT","9.6.1"]}"#;

    #[derive(Default)]
    struct UrlDownloader {
        routes: HashMap<String, Vec<u8>>,
        not_found: HashSet<String>,
        broken: HashSet<String>,
        requests: Mutex<Vec<String>>,
    }

    #[async_trait::async_trait]
    impl Downloader for UrlDownloader {
        async fn download(&self, url: &str) -> Result<Vec<u8>, DownloadError> {
            self.requests.lock().unwrap().push(url.to_owned());
            let fail = |reason: String| DownloadError::Transport {
                url: url.to_owned(),
                reason,
            };
            if self.not_found.contains(url) {
                return Err(fail(format!(
                    "HTTP status client error (404 Not Found) for url ({url})"
                )));
            }
            if self.broken.contains(url) {
                return Err(fail(format!(
                    "HTTP status server error (503 Service Unavailable) for url ({url})"
                )));
            }
            self.routes
                .get(url)
                .cloned()
                .ok_or_else(|| fail("no route".into()))
        }
    }

    fn ver(s: &str) -> ServiceVersion {
        s.parse().unwrap()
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

    fn sha_url(v: &str, host: (Os, Arch)) -> String {
        elasticsearch::sha512_url(&ver(v), elasticsearch::platform(host.0, host.1).unwrap())
    }

    fn tar_url(v: &str, host: (Os, Arch)) -> String {
        elasticsearch::tarball_url(&ver(v), elasticsearch::platform(host.0, host.1).unwrap())
    }

    /// A listing fake: every 9.x and 8.19.x `.sha512` answers except the
    /// listed-but-unpublished `9.6.1`, on every host.
    fn listing_routes(host: (Os, Arch)) -> UrlDownloader {
        let mut dl = UrlDownloader::default();
        dl.routes
            .insert(VERSIONS_URL.to_owned(), VERSIONS.as_bytes().to_vec());
        for v in ["8.19.25", "8.19.26", "8.19.27", "9.4.11", "9.5.9", "9.6.0"] {
            dl.routes.insert(sha_url(v, host), b"x".to_vec());
        }
        dl.not_found.insert(sha_url("9.6.1", host));
        dl
    }

    #[tokio::test]
    async fn available_skips_an_unpublished_newest_and_offers_one_per_line() {
        for host in [MAC, LINUX, (Os::Linux, Arch::Aarch64)] {
            let dl = listing_routes(host);
            let got = available(&dl, host).await.unwrap();
            assert_eq!(got, vec![ver("8.19.27"), ver("9.6.0")], "{host:?}");
        }
    }

    #[tokio::test]
    async fn a_line_with_nothing_published_is_left_out() {
        let mut dl = listing_routes(MAC);
        for v in ["8.19.25", "8.19.26", "8.19.27"] {
            dl.routes.remove(&sha_url(v, MAC));
            dl.not_found.insert(sha_url(v, MAC));
        }
        assert_eq!(available(&dl, MAC).await.unwrap(), vec![ver("9.6.0")]);
    }

    #[tokio::test]
    async fn a_non_404_probe_error_fails_the_listing() {
        let mut dl = listing_routes(MAC);
        dl.routes.remove(&sha_url("8.19.27", MAC));
        dl.broken.insert(sha_url("8.19.27", MAC));
        assert!(matches!(
            available(&dl, MAC).await,
            Err(ServiceError::Download(_))
        ));
    }

    #[tokio::test]
    async fn an_intel_mac_is_unsupported_without_a_request() {
        let dl = listing_routes(MAC);
        let host = (Os::Macos, Arch::X86_64);
        assert!(matches!(
            available(&dl, host).await,
            Err(ServiceError::UnsupportedPlatform { .. })
        ));
        let tmp = tempfile::tempdir().unwrap();
        assert!(matches!(
            install(&ver("9.6.0"), &dirs_in(tmp.path()), &dl, host).await,
            Err(ServiceError::UnsupportedPlatform { .. })
        ));
        assert!(dl.requests.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_services_json_body_is_a_listing_parse_error() {
        let mut dl = UrlDownloader::default();
        dl.routes.insert(
            VERSIONS_URL.to_owned(),
            br#"{"schema":1,"services":{}}"#.to_vec(),
        );
        assert!(matches!(
            available(&dl, MAC).await,
            Err(ServiceError::ListingParse { .. })
        ));
    }

    fn tar_gz(root: &str) -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        let files: [(&str, &[u8], u32); 4] = [
            ("bin/elasticsearch", b"#!/bin/sh\n", 0o755),
            ("config/jvm.options", b"-XX:+UseG1GC\n", 0o644),
            ("config/log4j2.properties", b"status = error\n", 0o644),
            ("jdk/legal/b/LICENSE", b"gpl", 0o644),
        ];
        for (name, body, mode) in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(body.len() as u64);
            header.set_mode(mode);
            header.set_cksum();
            builder
                .append_data(&mut header, format!("{root}/{name}"), body)
                .unwrap();
        }
        let mut link = tar::Header::new_gnu();
        link.set_entry_type(tar::EntryType::Symlink);
        link.set_size(0);
        link.set_mode(0o777);
        builder
            .append_link(
                &mut link,
                format!("{root}/jdk/legal/a/LICENSE"),
                "../b/LICENSE",
            )
            .unwrap();
        let tar = builder.into_inner().unwrap();
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(&tar).unwrap();
        gz.finish().unwrap()
    }

    fn sha512_body(bytes: &[u8], name: &str) -> Vec<u8> {
        format!("{}  {name}\n", hex::encode(Sha512::digest(bytes))).into_bytes()
    }

    /// A full install fake for `v` on `host` serving `tarball`.
    fn install_routes(v: &str, host: (Os, Arch), tarball: Vec<u8>) -> UrlDownloader {
        let mut dl = listing_routes(host);
        let name =
            elasticsearch::tarball_name(&ver(v), elasticsearch::platform(host.0, host.1).unwrap());
        dl.routes
            .insert(sha_url(v, host), sha512_body(&tarball, &name));
        dl.routes.insert(tar_url(v, host), tarball);
        dl
    }

    fn assert_no_leftovers(dirs: &PlatformDirs) {
        let downloads = crate::download::downloads_dir(dirs);
        if downloads.is_dir() {
            assert_eq!(std::fs::read_dir(&downloads).unwrap().count(), 0);
        }
        let root = version::service_root(dirs, SERVICE_ID);
        if root.is_dir() {
            for entry in std::fs::read_dir(&root).unwrap() {
                let name = entry.unwrap().file_name().to_string_lossy().into_owned();
                assert!(!name.starts_with(".staging-"), "{name}");
            }
        }
    }

    fn assert_nothing_installed(dirs: &PlatformDirs) {
        assert_no_leftovers(dirs);
        let root = version::service_root(dirs, SERVICE_ID);
        let entries = std::fs::read_dir(&root).map_or(0, Iterator::count);
        assert_eq!(entries, 0, "{root:?}");
    }

    #[tokio::test]
    async fn install_places_the_tree_with_its_symlinks() {
        for host in [MAC, LINUX] {
            let tmp = tempfile::tempdir().unwrap();
            let dirs = dirs_in(tmp.path());
            let dl = install_routes("9.6.0", host, tar_gz("elasticsearch-9.6.0"));

            install(&ver("9.6.0"), &dirs, &dl, host).await.unwrap();

            let root = version::install_dir(&dirs, SERVICE_ID, &ver("9.6.0"));
            let bin = root.join("bin/elasticsearch");
            assert!(bin.is_file(), "{host:?}");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = std::fs::metadata(&bin).unwrap().permissions().mode();
                assert_eq!(mode & 0o111, 0o111, "{mode:o}");
            }
            assert!(root.join("config/jvm.options").is_file());
            assert!(root.join("config/log4j2.properties").is_file());
            let link = root.join("jdk/legal/a/LICENSE");
            assert_eq!(
                std::fs::read_link(&link).unwrap(),
                PathBuf::from("../b/LICENSE")
            );
            assert_eq!(std::fs::read(&link).unwrap(), b"gpl");
            assert!(root.join(version::VERSION_MARKER).is_file());
            assert_no_leftovers(&dirs);
        }
    }

    #[tokio::test]
    async fn a_listed_older_version_of_an_offered_line_installs() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let dl = install_routes("9.4.11", MAC, tar_gz("elasticsearch-9.4.11"));
        install(&ver("9.4.11"), &dirs, &dl, MAC).await.unwrap();
        assert!(version::install_dir(&dirs, SERVICE_ID, &ver("9.4.11"))
            .join("bin/elasticsearch")
            .is_file());
    }

    #[tokio::test]
    async fn a_digest_mismatch_installs_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let mut dl = install_routes("9.6.0", MAC, tar_gz("elasticsearch-9.6.0"));
        dl.routes
            .insert(tar_url("9.6.0", MAC), b"tampered".to_vec());

        let err = install(&ver("9.6.0"), &dirs, &dl, MAC).await.unwrap_err();

        assert!(
            matches!(&err, ServiceError::Integrity { what, .. } if *what == tar_url("9.6.0", MAC)),
            "{err:?}"
        );
        assert_nothing_installed(&dirs);
    }

    #[tokio::test]
    async fn a_sha512_naming_another_file_installs_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let tarball = tar_gz("elasticsearch-9.6.0");
        let mut dl = install_routes("9.6.0", MAC, tarball.clone());
        dl.routes.insert(
            sha_url("9.6.0", MAC),
            sha512_body(&tarball, "elasticsearch-9.6.0-linux-x86_64.tar.gz"),
        );

        let err = install(&ver("9.6.0"), &dirs, &dl, MAC).await.unwrap_err();

        assert!(matches!(err, ServiceError::Integrity { .. }), "{err:?}");
        assert_nothing_installed(&dirs);
        assert!(!dl.requests.lock().unwrap().contains(&tar_url("9.6.0", MAC)));
    }

    #[tokio::test]
    async fn unlisted_unoffered_and_unpublished_versions_are_unavailable() {
        for label in ["9.9.9", "8.18.8", "9.6.0-SNAPSHOT", "9.6", "9.6.1"] {
            let tmp = tempfile::tempdir().unwrap();
            let dirs = dirs_in(tmp.path());
            let dl = install_routes("9.6.0", MAC, tar_gz("elasticsearch-9.6.0"));
            let err = install(&ver(label), &dirs, &dl, MAC).await.unwrap_err();
            assert!(
                matches!(err, ServiceError::VersionUnavailable { .. }),
                "{label}: {err:?}"
            );
            assert_nothing_installed(&dirs);
        }
    }

    #[tokio::test]
    async fn a_member_escaping_the_root_is_refused() {
        let mut builder = tar::Builder::new(Vec::new());
        let mut header = tar::Header::new_gnu();
        header.set_size(1);
        header.set_mode(0o644);
        header.set_entry_type(tar::EntryType::Regular);
        let name = b"elasticsearch-9.6.0/../../evil";
        header.as_gnu_mut().unwrap().name[..name.len()].copy_from_slice(name);
        header.set_cksum();
        builder.append(&header, &b"x"[..]).unwrap();
        let tar = builder.into_inner().unwrap();
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(&tar).unwrap();
        let tarball = gz.finish().unwrap();

        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let dl = install_routes("9.6.0", MAC, tarball);

        let err = install(&ver("9.6.0"), &dirs, &dl, MAC).await.unwrap_err();

        assert!(matches!(err, ServiceError::Extract { .. }), "{err:?}");
        assert_nothing_installed(&dirs);
        assert!(!tmp.path().join("evil").exists());
        assert!(!dirs.data.join("evil").exists());
    }

    #[test]
    fn not_found_is_read_from_the_reqwest_status_text() {
        let transport = |reason: &str| DownloadError::Transport {
            url: "https://x".to_owned(),
            reason: reason.to_owned(),
        };
        let cases = [
            (
                transport("HTTP status client error (404 Not Found) for url (https://x)"),
                true,
            ),
            (
                transport("HTTP status client error (403 Forbidden) for url (https://x)"),
                false,
            ),
            (
                transport(
                    "HTTP status server error (500 Internal Server Error) for url (https://x)",
                ),
                false,
            ),
            (
                transport("error sending request for url (https://x): connection refused"),
                false,
            ),
            (
                DownloadError::Write {
                    url: "https://x".to_owned(),
                    reason: "(404 ".to_owned(),
                },
                false,
            ),
        ];
        for (error, want) in cases {
            assert_eq!(is_not_found(&error), want, "{error}");
        }
    }
}
