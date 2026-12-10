//! Go installer - fetch the latest stable Go release into `{data}/tools/go/`
//! and expose `go` and `gofmt`.
//!
//! The source is the official go.dev release tarball for the host
//! (`go<version>.<os>-<arch>.tar.gz`). Integrity uses the `sha256` that go.dev's
//! own JSON feed (`https://go.dev/dl/?mode=json`) publishes for that exact file,
//! and the install fails closed when the feed has no well-formed checksum for
//! it. The tarball's single `go/` root is unpacked as is, so the toolchain lives
//! at `{data}/tools/go/go/bin/{go,gofmt}`, and the `.version` marker stores the
//! bare semver (`1.27.4`) so the generic update check can compare it.
//!
//! One managed version is enough: with Go's default `GOTOOLCHAIN=auto`, a recent
//! `go` fetches whatever newer toolchain a project's `go.mod` asks for. Yerd
//! sets no Go environment (`GOPATH`, `GOMODCACHE`, `GOTOOLCHAIN`, `GOPROXY`), so
//! modules and downloaded toolchains go to `~/go` as usual. The only exception
//! is Yerd's own `go version` probe of a user's Go, which runs with
//! `GOTOOLCHAIN=local` so it reports that binary's version and never downloads.
//!
//! A Go found on the user's `PATH` counts as satisfying the requirement only at
//! [`MIN_VERSION`] or newer (see [`apply_external`]).
//!
//! The managed Laravel Go server runs whichever `go` comes first on its
//! `PATH`: Yerd's `{data}/bin/go`, else the user's. [`runtime_check`] finds
//! and probes that same binary and [`go_verdict`] turns the result into a
//! message with a fix. The process inherits `GOTOOLCHAIN` (Yerd never sets
//! it), but the check compares the local toolchain with [`MIN_VERSION`] and
//! blocks below it, since whether an older Go would auto-switch depends on its
//! packaged default, the network and the checksum database, and can't be
//! predicted without running `go` in the project.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde::Deserialize;

use yerd_core::Language;
use yerd_i18n::tr;
use yerd_ipc::ToolStatus;
use yerd_php::{current_os_arch, Arch, Downloader, Os};
use yerd_platform::PlatformDirs;

#[cfg(unix)]
use super::{extract_root_dir, tool_dir};
use super::{note, stage_and_swap, verify_sha256, ProgressTx, TempDownload, Tool, ToolError};

/// go.dev's JSON list of current stable releases with per-file checksums.
pub(crate) const FEED_URL: &str = "https://go.dev/dl/?mode=json";

/// Where release files are downloaded from (`<DL_BASE>/<filename>`).
const DL_BASE: &str = "https://go.dev/dl";

/// The oldest Go (major, minor) that counts as satisfying the requirement when
/// found on the user's `PATH`. Laravel for Go needs Go 1.27.
pub(crate) const MIN_VERSION: (u64, u64) = (1, 27);

/// Budget for the `go version` probe of an external Go.
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Deserialize)]
struct Release {
    version: String,
    #[serde(default)]
    stable: bool,
    #[serde(default)]
    files: Vec<File>,
}

#[derive(Debug, Deserialize)]
struct File {
    filename: String,
    #[serde(default)]
    os: String,
    #[serde(default)]
    arch: String,
    #[serde(default)]
    sha256: String,
    #[serde(default)]
    kind: String,
}

/// The `(os, arch)` tokens go.dev uses in file names and the feed for a host.
fn host_tokens(os: Os, arch: Arch) -> (&'static str, &'static str) {
    let os = match os {
        Os::Macos => "darwin",
        Os::Linux => "linux",
    };
    let arch = match arch {
        Arch::Aarch64 => "arm64",
        Arch::X86_64 => "amd64",
    };
    (os, arch)
}

/// The numeric `(major, minor, patch)` of a release tag such as `go1.27.4`
/// (`go1.27` is `1.27.0`). `None` unless the tag is `go` followed by two or
/// three dot-separated ASCII-digit parts, so rc, beta and `devel` tags are
/// rejected.
fn semver_parts(tag: &str) -> Option<(u64, u64, u64)> {
    let rest = tag.strip_prefix("go")?;
    let mut parts = rest.split('.');
    let mut next = || -> Option<u64> {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        part.parse().ok()
    };
    let major = next()?;
    let minor = next()?;
    let patch = match parts.next() {
        None => 0,
        Some(p) if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => p.parse().ok()?,
        Some(_) => return None,
    };
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// The bare semver of a release tag (`go1.27.4` gives `1.27.4`, `go1.27` gives
/// `1.27.0`). Digits and dots only, so it is safe as a version marker and a
/// URL part.
fn semver_of(tag: &str) -> Option<String> {
    let (major, minor, patch) = semver_parts(tag)?;
    Some(format!("{major}.{minor}.{patch}"))
}

/// The newest stable release in the feed and its bare semver. The feed's order
/// is not assumed.
fn latest_stable(releases: &[Release]) -> Option<(&Release, String)> {
    releases
        .iter()
        .filter(|r| r.stable)
        .filter_map(|r| semver_parts(&r.version).map(|parts| (r, parts)))
        .max_by_key(|(_, parts)| *parts)
        .and_then(|(r, _)| semver_of(&r.version).map(|v| (r, v)))
}

/// The host's archive in `release` and its lowercase sha256: the file named
/// exactly `<version>.<os>-<arch>.tar.gz` whose `os`, `arch` and `kind`
/// (`archive`) match and whose checksum is 64 hex digits. `None` otherwise.
fn archive_for(release: &Release, os: &str, arch: &str) -> Option<(String, String)> {
    let want = format!("{}.{os}-{arch}.tar.gz", release.version);
    release
        .files
        .iter()
        .find(|f| f.filename == want && f.os == os && f.arch == arch && f.kind == "archive")
        .filter(|f| f.sha256.len() == 64 && f.sha256.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(|f| (f.filename.clone(), f.sha256.to_ascii_lowercase()))
}

/// The version from `go version` output (`go version go1.26.1 darwin/arm64`
/// gives `1.26.1`). Pre-release text is kept (`1.27rc1`). `None` for a `devel`
/// build or unexpected output.
fn version_token(output: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let mut tokens = line.split_whitespace();
        if tokens.next()? != "go" || tokens.next()? != "version" {
            return None;
        }
        let version = tokens.next()?.strip_prefix("go")?;
        let well_formed = version.bytes().next().is_some_and(|b| b.is_ascii_digit())
            && version
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'+');
        well_formed.then(|| version.to_owned())
    })
}

/// Whether `version` (as [`version_token`] returns it) is [`MIN_VERSION`] or
/// newer, comparing the leading digits of its major and minor parts. A
/// pre-release of the minimum itself (`1.27rc1`) does not count.
fn meets_minimum(version: &str) -> bool {
    let Some((major, rest)) = version.split_once('.') else {
        return false;
    };
    let minor: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if major.is_empty() || !major.bytes().all(|b| b.is_ascii_digit()) || minor.is_empty() {
        return false;
    }
    let prerelease = rest[minor.len()..]
        .bytes()
        .next()
        .is_some_and(|b| b.is_ascii_alphabetic());
    match (major.parse::<u64>(), minor.parse::<u64>()) {
        (Ok(major), Ok(minor)) if prerelease => (major, minor) > MIN_VERSION,
        (Ok(major), Ok(minor)) => (major, minor) >= MIN_VERSION,
        _ => false,
    }
}

/// Record a Go found on the user's `PATH` at `path`: its location and version
/// are always reported, but it is tagged `external` only when its version is
/// known and meets [`MIN_VERSION`].
fn apply_external(status: &mut ToolStatus, path: &Path, version: Option<&str>) {
    status.external_path = Some(path.display().to_string());
    status.external_version = version.map(str::to_owned);
    status.external = version.is_some_and(meets_minimum);
}

async fn fetch_feed(dl: &dyn Downloader) -> Result<Vec<Release>, ToolError> {
    let body = dl
        .download(FEED_URL)
        .await
        .map_err(|e| ToolError::Download(format!("go release feed: {e}")))?;
    serde_json::from_slice(&body)
        .map_err(|e| ToolError::Download(format!("go release feed parse: {e}")))
}

/// The latest stable Go version (`1.27.4`), for the update poll.
pub(crate) async fn latest(dl: &dyn Downloader) -> Result<String, ToolError> {
    let releases = fetch_feed(dl).await?;
    latest_stable(&releases)
        .map(|(_, version)| version)
        .ok_or_else(|| ToolError::Download("go release feed: no stable release".to_owned()))
}

/// Install the latest stable Go for the host into `{data}/tools/go/`.
pub async fn install(
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
    lang: Language,
    progress: Option<&ProgressTx>,
) -> Result<(), ToolError> {
    let (os, arch) = current_os_arch().map_err(|_| ToolError::UnsupportedHost("Go"))?;
    let (os, arch) = host_tokens(os, arch);
    note(
        progress,
        tr!(lang, "daemon-tools-fetching-release", tool = "Go"),
    );
    let releases = fetch_feed(dl).await?;
    let (release, version) = latest_stable(&releases)
        .ok_or_else(|| ToolError::Download("go release feed: no stable release".to_owned()))?;
    let (filename, want_sha) = archive_for(release, os, arch).ok_or_else(|| {
        ToolError::Download(format!(
            "go: no verified archive published for {}.{os}-{arch}.tar.gz",
            release.version
        ))
    })?;
    note(
        progress,
        tr!(lang, "daemon-tools-downloading", asset = filename.as_str()),
    );
    let archive = crate::download::fetch(
        dl,
        &crate::download::downloads_dir(dirs),
        &format!("{DL_BASE}/{filename}"),
        &crate::download::no_progress,
    )
    .await
    .map_err(|e| ToolError::Download(format!("{filename}: {e}")))?;
    off_executor(|| verify_and_place(dirs, &version, &filename, &archive, &want_sha))?;
    tracing::info!(version = %version, "installed Go");
    Ok(())
}

/// Run blocking `work` without tying up an async worker: through
/// [`tokio::task::block_in_place`] on a multi-thread runtime, inline otherwise.
/// Unlike `spawn_blocking`, the work can't outlive the awaiting task, so it
/// finishes while the caller still holds `tool_mutate` even if the install job
/// is cancelled.
pub(crate) fn off_executor<T>(work: impl FnOnce() -> T) -> T {
    let multi_thread = tokio::runtime::Handle::try_current()
        .is_ok_and(|h| h.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread);
    if multi_thread {
        tokio::task::block_in_place(work)
    } else {
        work()
    }
}

/// Verify the downloaded tarball and stage it into `{data}/tools/go/`.
/// Synchronous so it runs to completion under `tool_mutate`; see
/// [`off_executor`].
fn verify_and_place(
    dirs: &PlatformDirs,
    version: &str,
    filename: &str,
    archive: &TempDownload,
    want_sha: &str,
) -> Result<(), ToolError> {
    verify_sha256(archive, want_sha, filename)?;
    stage_and_swap(dirs, Tool::Go, version, |staging| {
        super::unpack_tar_gz(super::open_archive(archive)?, staging, filename)?;
        let bin = staging.join("go").join("bin");
        for name in ["go", "gofmt"] {
            if !bin.join(name).is_file() {
                return Err(ToolError::Unpack(format!(
                    "go/bin/{name} missing from {filename}"
                )));
            }
        }
        Ok(())
    })
}

/// `(name_in_bin, target)` links for an installed Go: `go` and `gofmt` in the
/// toolchain's `bin`. Empty if the install root can't be resolved.
#[cfg(unix)]
pub(crate) fn shim_links(dirs: &PlatformDirs) -> Vec<(String, PathBuf)> {
    let Ok(root) = extract_root_dir(&tool_dir(dirs, Tool::Go)) else {
        return Vec::new();
    };
    let bin = root.join("bin");
    vec![
        ("go".to_owned(), bin.join("go")),
        ("gofmt".to_owned(), bin.join("gofmt")),
    ]
}

/// Run `<go> version` in `cwd` with `GOTOOLCHAIN=local`, so the binary reports
/// its own version and never downloads a toolchain, and with `user_path` as
/// `PATH` when given. The Tooling check runs from `/`; the Laravel Go check
/// runs from the site root, so a version-manager shim (asdf, mise, goenv)
/// picks the Go the project pins, as it will for the server. Spawned through
/// [`crate::create_site::spawn_retrying_busy`], since Yerd's own `go` may have
/// just been written. `None` on timeout, a non-zero exit or unreadable output.
async fn probe(go: &Path, user_path: Option<&[PathBuf]>, cwd: &Path) -> Option<String> {
    let mut cmd = tokio::process::Command::new(go);
    if let Some(joined) = user_path.and_then(|dirs| std::env::join_paths(dirs).ok()) {
        cmd.env("PATH", joined);
    }
    cmd.arg("version")
        .current_dir(cwd)
        .env("GOTOOLCHAIN", "local")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let child = crate::create_site::spawn_retrying_busy(&mut cmd)
        .await
        .ok()?;
    let out = tokio::time::timeout(PROBE_TIMEOUT, child.wait_with_output())
        .await
        .ok()?
        .ok()?;
    if !out.status.success() {
        return None;
    }
    version_token(&String::from_utf8_lossy(&out.stdout))
}

/// Probe the Go found at `found` and record it on `status` (see
/// [`apply_external`]). `user_path` is the user's login-shell `PATH`, given to
/// the probe so version-manager shims (asdf, goenv, mise) can find their tools.
pub(crate) async fn tag_external(
    status: &mut ToolStatus,
    found: &Path,
    user_path: Option<&[PathBuf]>,
) {
    let version = probe(found, user_path, Path::new("/")).await;
    apply_external(status, found, version.as_deref());
}

/// Which Go the managed Laravel Go server would run, and its version (`None`
/// when the probe failed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GoCheck {
    /// Yerd's own Go in `{data}/bin`, which comes first on the process `PATH`.
    Managed {
        /// The `go` in `{data}/bin`.
        path: PathBuf,
        /// Its version, from `go version`.
        version: Option<String>,
    },
    /// A Go on the user's login `PATH`.
    External {
        /// Where it was found.
        path: PathBuf,
        /// Its version, from `go version`.
        version: Option<String>,
    },
    /// Neither Yerd's Go nor one on the user's `PATH`.
    Missing,
    /// No managed Go, and the user's login `PATH` couldn't be read.
    PathUnknown,
}

/// What [`go_verdict`] makes of a [`GoCheck`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GoVerdict {
    /// Go is new enough.
    Ok,
    /// Go is missing or known to be too old: the managed server won't start.
    Block(String),
    /// Yerd couldn't tell; the server still starts, and the message says why.
    Unsure(String),
}

/// [`MIN_VERSION`] as text (`1.27`).
fn min_version_text() -> String {
    format!("{}.{}", MIN_VERSION.0, MIN_VERSION.1)
}

/// The verdict on the Go the managed Laravel Go server would run, with a fix
/// the user can run in every message that isn't [`GoVerdict::Ok`], rendered
/// in `lang`.
pub(crate) fn go_verdict(check: &GoCheck, lang: Language) -> GoVerdict {
    let min = min_version_text();
    match check {
        GoCheck::Missing => GoVerdict::Block(tr!(lang, "daemon-tools-go-missing", min = min)),
        GoCheck::PathUnknown => {
            GoVerdict::Unsure(tr!(lang, "daemon-tools-go-path-unknown", min = min))
        }
        GoCheck::Managed {
            path,
            version: None,
        }
        | GoCheck::External {
            path,
            version: None,
        } => GoVerdict::Unsure(tr!(
            lang,
            "daemon-tools-go-version-unknown",
            path = path.display().to_string(),
            min = min
        )),
        GoCheck::Managed {
            version: Some(v), ..
        } if !meets_minimum(v) => GoVerdict::Block(tr!(
            lang,
            "daemon-tools-go-managed-too-old",
            version = v,
            min = min
        )),
        GoCheck::External {
            path,
            version: Some(v),
        } if !meets_minimum(v) => GoVerdict::Block(tr!(
            lang,
            "daemon-tools-go-external-too-old",
            version = v,
            path = path.display().to_string(),
            min = min
        )),
        GoCheck::Managed { .. } | GoCheck::External { .. } => GoVerdict::Ok,
    }
}

/// Why New site can't create a Laravel Go app with the Go in `check`, or
/// `None` when its version is known and meets [`MIN_VERSION`]. Unlike
/// [`go_verdict`], an unknown version or an unreadable login `PATH` blocks too:
/// creating compiles the app straight away, and an unverified toolchain could
/// fail or fetch a newer one. Every message names the fix and is rendered in
/// `lang`.
pub(crate) fn create_block(check: &GoCheck, lang: Language) -> Option<String> {
    let min = min_version_text();
    let install_fix = tr!(lang, "daemon-tools-go-create-fix");
    match check {
        GoCheck::Missing => Some(tr!(lang, "daemon-tools-go-create-missing", min = min)),
        GoCheck::PathUnknown => Some(tr!(
            lang,
            "daemon-tools-go-create-path-unknown",
            min = min,
            fix = install_fix
        )),
        GoCheck::Managed {
            path,
            version: None,
        }
        | GoCheck::External {
            path,
            version: None,
        } => Some(tr!(
            lang,
            "daemon-tools-go-create-version-unknown",
            path = path.display().to_string(),
            min = min,
            fix = install_fix
        )),
        GoCheck::Managed {
            version: Some(v), ..
        } if !meets_minimum(v) => Some(tr!(
            lang,
            "daemon-tools-go-create-managed-too-old",
            version = v,
            min = min
        )),
        GoCheck::External {
            path,
            version: Some(v),
        } if !meets_minimum(v) => Some(tr!(
            lang,
            "daemon-tools-go-create-external-too-old",
            version = v,
            path = path.display().to_string(),
            min = min
        )),
        GoCheck::Managed { .. } | GoCheck::External { .. } => None,
    }
}

/// Find and probe, from the site root `cwd`, the Go the managed Laravel Go
/// server would run: Yerd's `{data}/bin/go` when it exists (probed without the
/// user's `PATH`), else the first Go on the user's login `PATH` (see
/// [`check_with_path`]).
pub(crate) async fn runtime_check(data_bin: &Path, data_root: &Path, cwd: &Path) -> GoCheck {
    let managed = data_bin.join("go");
    if tokio::fs::metadata(&managed)
        .await
        .is_ok_and(|m| m.is_file())
    {
        let version = probe(&managed, None, cwd).await;
        return GoCheck::Managed {
            path: managed,
            version,
        };
    }
    let user_path = super::external::resolve_user_path().await;
    check_with_path(user_path.as_deref(), data_bin, data_root, cwd).await
}

/// The user-`PATH` half of [`runtime_check`]: [`GoCheck::PathUnknown`] when the
/// `PATH` couldn't be read, [`GoCheck::Missing`] when it has no Go, otherwise
/// that Go probed with the user's `PATH`.
async fn check_with_path(
    user_path: Option<&[PathBuf]>,
    data_bin: &Path,
    data_root: &Path,
    cwd: &Path,
) -> GoCheck {
    let Some(dirs) = user_path else {
        return GoCheck::PathUnknown;
    };
    let Some(path) = super::external::external_tool(dirs, Tool::Go, data_bin, data_root) else {
        return GoCheck::Missing;
    };
    let version = probe(&path, Some(dirs), cwd).await;
    GoCheck::External { path, version }
}

/// The real [`crate::site_processes::GoPreflight`]: [`runtime_check`] against
/// `dirs` from the site root, blocking only on a [`GoVerdict::Block`].
pub(crate) struct RuntimePreflight;

#[async_trait::async_trait]
impl crate::site_processes::GoPreflight for RuntimePreflight {
    async fn block_reason(
        &self,
        dirs: &PlatformDirs,
        site_root: &Path,
        lang: Language,
    ) -> Option<String> {
        let check = runtime_check(&super::bin_dir(dirs), &dirs.data, site_root).await;
        match go_verdict(&check, lang) {
            GoVerdict::Block(message) => Some(message),
            GoVerdict::Ok | GoVerdict::Unsure(_) => None,
        }
    }
}

/// Feed and tarball fixtures shared with the daemon wiring tests.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(crate) mod fixtures {
    use super::{current_os_arch, host_tokens};

    /// The host's archive name for `tag` (`go1.27.4.darwin-arm64.tar.gz`).
    pub(crate) fn host_archive(tag: &str) -> String {
        let (os, arch) = current_os_arch().unwrap();
        let (os, arch) = host_tokens(os, arch);
        format!("{tag}.{os}-{arch}.tar.gz")
    }

    /// A feed whose latest stable is `go1.27.4`, publishing `sha` for the
    /// host's archive, with an unstable newer release, an older stable one and
    /// non-archive decoys.
    pub(crate) fn feed(sha: &str) -> String {
        let (os, arch) = current_os_arch().unwrap();
        let (os, arch) = host_tokens(os, arch);
        let zeros = "0".repeat(64);
        serde_json::json!([
            {
                "version": "go1.28rc1",
                "stable": false,
                "files": [{
                    "filename": host_archive("go1.28rc1"),
                    "os": os, "arch": arch, "version": "go1.28rc1",
                    "sha256": zeros, "size": 1, "kind": "archive"
                }]
            },
            {
                "version": "go1.27.4",
                "stable": true,
                "files": [
                    {
                        "filename": "go1.27.4.src.tar.gz",
                        "os": "", "arch": "", "version": "go1.27.4",
                        "sha256": zeros, "size": 1, "kind": "source"
                    },
                    {
                        "filename": format!("go1.27.4.{os}-{arch}.pkg"),
                        "os": os, "arch": arch, "version": "go1.27.4",
                        "sha256": zeros, "size": 1, "kind": "installer"
                    },
                    {
                        "filename": host_archive("go1.27.4"),
                        "os": os, "arch": arch, "version": "go1.27.4",
                        "sha256": sha, "size": 1, "kind": "archive"
                    }
                ]
            },
            {
                "version": "go1.26.11",
                "stable": true,
                "files": [{
                    "filename": host_archive("go1.26.11"),
                    "os": os, "arch": arch, "version": "go1.26.11",
                    "sha256": zeros, "size": 1, "kind": "archive"
                }]
            }
        ])
        .to_string()
    }

    /// A gzipped tarball with the given `(path, body)` members, each `0o755`.
    pub(crate) fn tarball(members: &[(&str, &[u8])]) -> Vec<u8> {
        let mut b = tar::Builder::new(Vec::new());
        for (path, body) in members {
            let mut h = tar::Header::new_gnu();
            h.set_path(path).unwrap();
            h.set_mode(0o755);
            h.set_size(body.len() as u64);
            h.set_entry_type(tar::EntryType::Regular);
            h.set_cksum();
            b.append(&h, *body).unwrap();
        }
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        std::io::Write::write_all(&mut enc, &b.into_inner().unwrap()).unwrap();
        enc.finish().unwrap()
    }

    /// A tarball shaped like an official Go release.
    pub(crate) fn go_tarball() -> Vec<u8> {
        tarball(&[
            ("go/VERSION", b"go1.27.4\n"),
            ("go/bin/go", b"#!fake-go"),
            ("go/bin/gofmt", b"#!fake-gofmt"),
        ])
    }

    /// A downloader serving [`feed`] (with `sha`) and `tarball` at their go.dev URLs.
    pub(crate) fn online(sha: &str, tarball: Vec<u8>) -> crate::test_support::UrlDl {
        let mut dl = crate::test_support::UrlDl::default().with(super::FEED_URL, &feed(sha));
        dl.0.insert(
            format!("https://go.dev/dl/{}", host_archive("go1.27.4")),
            tarball,
        );
        dl
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::fixtures::{go_tarball, online, tarball};
    use super::*;
    use crate::ext_install::sha256_hex;

    fn release(version: &str, stable: bool) -> Release {
        Release {
            version: version.to_owned(),
            stable,
            files: Vec::new(),
        }
    }

    fn file(filename: &str, os: &str, arch: &str, sha256: &str, kind: &str) -> File {
        File {
            filename: filename.to_owned(),
            os: os.to_owned(),
            arch: arch.to_owned(),
            sha256: sha256.to_owned(),
            kind: kind.to_owned(),
        }
    }

    fn blank_status() -> ToolStatus {
        super::super::status(
            &crate::test_support::dirs_in(Path::new("/nonexistent")),
            Tool::Go,
            None,
        )
    }

    #[test]
    fn host_tokens_cases() {
        let cases = [
            (Os::Macos, Arch::Aarch64, ("darwin", "arm64")),
            (Os::Macos, Arch::X86_64, ("darwin", "amd64")),
            (Os::Linux, Arch::Aarch64, ("linux", "arm64")),
            (Os::Linux, Arch::X86_64, ("linux", "amd64")),
        ];
        for (os, arch, want) in cases {
            assert_eq!(host_tokens(os, arch), want, "{os:?} {arch:?}");
        }
    }

    #[test]
    fn semver_of_cases() {
        let cases: &[(&str, Option<&str>)] = &[
            ("go1.27.4", Some("1.27.4")),
            ("go1.27", Some("1.27.0")),
            ("go1.26.11", Some("1.26.11")),
            ("go1.28rc1", None),
            ("go1.27beta2", None),
            ("devel", None),
            ("go1", None),
            ("go1.27.4.1", None),
            ("go1..4", None),
            ("go1.27/../x", None),
            ("1.27.4", None),
            ("go", None),
            ("", None),
        ];
        for (tag, want) in cases {
            assert_eq!(semver_of(tag).as_deref(), *want, "{tag}");
        }
    }

    #[test]
    fn latest_stable_picks_the_highest_stable_release() {
        let releases = vec![
            release("go1.26.11", true),
            release("go1.28rc1", false),
            release("go1.27.4", true),
            release("go1.27.10", false),
            release("garbage", true),
        ];
        let (r, v) = latest_stable(&releases).unwrap();
        assert_eq!(r.version, "go1.27.4");
        assert_eq!(v, "1.27.4");

        assert!(latest_stable(&[release("go1.28rc1", false)]).is_none());
        assert!(latest_stable(&[]).is_none());
    }

    #[test]
    fn archive_for_picks_the_exact_host_archive() {
        let good = "AB".repeat(32);
        let zeros = "0".repeat(64);
        let mut r = release("go1.27.4", true);
        r.files = vec![
            file("go1.27.4.src.tar.gz", "", "", &zeros, "source"),
            file(
                "go1.27.4.darwin-arm64.pkg",
                "darwin",
                "arm64",
                &zeros,
                "installer",
            ),
            file(
                "go1.27.4.windows-amd64.msi",
                "windows",
                "amd64",
                &zeros,
                "installer",
            ),
            file(
                "go1.27.4.linux-amd64.tar.gz",
                "linux",
                "amd64",
                &good,
                "archive",
            ),
            file(
                "go1.27.4.linux-arm64.tar.gz",
                "linux",
                "arm64",
                "abc",
                "archive",
            ),
            file(
                "go1.27.4.darwin-arm64.tar.gz",
                "darwin",
                "amd64",
                &zeros,
                "archive",
            ),
        ];
        let cases: &[(&str, &str, Option<&str>)] = &[
            ("linux", "amd64", Some("go1.27.4.linux-amd64.tar.gz")),
            ("linux", "arm64", None),
            ("darwin", "arm64", None),
            ("darwin", "amd64", None),
        ];
        for (os, arch, want) in cases {
            let want = want.map(|f| (f.to_owned(), good.to_ascii_lowercase()));
            assert_eq!(archive_for(&r, os, arch), want, "{os} {arch}");
        }
    }

    #[test]
    fn version_token_cases() {
        let cases: &[(&str, Option<&str>)] = &[
            ("go version go1.26.1 darwin/arm64", Some("1.26.1")),
            ("go version go1.27.4 linux/amd64\n", Some("1.27.4")),
            ("go version go1.27rc1 linux/amd64", Some("1.27rc1")),
            (
                "go version go1.22.0 X:boringcrypto linux/amd64",
                Some("1.22.0"),
            ),
            ("go version devel go1.28-abcdef Tue Jan 1 linux/amd64", None),
            ("go version godevel linux/amd64", None),
            (
                "go: downloading go1.28.0\ngo version go1.28.0 linux/amd64",
                Some("1.28.0"),
            ),
            ("version go1.27.4", None),
            ("", None),
            ("go version", None),
        ];
        for (output, want) in cases {
            assert_eq!(version_token(output).as_deref(), *want, "{output:?}");
        }
    }

    #[test]
    fn meets_minimum_cases() {
        let cases = [
            ("1.27.0", true),
            ("1.27", true),
            ("1.27rc1", false),
            ("1.28rc1", true),
            ("1.28.2", true),
            ("2.0", true),
            ("1.26.11", false),
            ("1.9.0", false),
            ("0.99", false),
            ("1", false),
            ("garbage", false),
            ("", false),
            ("1.x", false),
        ];
        for (version, want) in cases {
            assert_eq!(meets_minimum(version), want, "{version}");
        }
    }

    #[test]
    fn apply_external_cases() {
        let path = Path::new("/usr/local/go/bin/go");
        let cases: &[(Option<&str>, bool)] = &[
            (Some("1.27.4"), true),
            (Some("1.26.1"), false),
            (None, false),
        ];
        for (version, external) in cases {
            let mut status = blank_status();
            apply_external(&mut status, path, *version);
            assert_eq!(status.external, *external, "{version:?}");
            assert_eq!(
                status.external_path.as_deref(),
                Some("/usr/local/go/bin/go")
            );
            assert_eq!(status.external_version.as_deref(), *version);
            assert!(!status.installed);
        }
    }

    #[tokio::test]
    async fn latest_reads_the_feed() {
        let dl = online(&"0".repeat(64), Vec::new());
        assert_eq!(latest(&dl).await.unwrap(), "1.27.4");
        assert!(matches!(
            latest(&crate::test_support::UrlDl::default()).await,
            Err(ToolError::Download(_))
        ));
    }

    #[tokio::test]
    async fn install_places_go_and_gofmt_and_shims() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = crate::test_support::dirs_in(tmp.path());
        let tgz = go_tarball();
        install(
            &dirs,
            &online(&sha256_hex(&tgz), tgz),
            yerd_core::Language::En,
            None,
        )
        .await
        .unwrap();

        assert_eq!(
            super::super::installed_version(&dirs, Tool::Go, None).as_deref(),
            Some("1.27.4")
        );
        let bin = tool_dir(&dirs, Tool::Go).join("go").join("bin");
        assert_eq!(std::fs::read(bin.join("go")).unwrap(), b"#!fake-go");
        assert_eq!(std::fs::read(bin.join("gofmt")).unwrap(), b"#!fake-gofmt");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            for name in ["go", "gofmt"] {
                let mode = std::fs::metadata(bin.join(name))
                    .unwrap()
                    .permissions()
                    .mode();
                assert_eq!(mode & 0o111, 0o111, "{name} should be executable");
            }

            let yerd_bin = tmp.path().join("yerd");
            std::fs::write(&yerd_bin, b"#!fake").unwrap();
            let data_bin = super::super::bin_dir(&dirs);
            super::super::reconcile_tool_shims(&dirs, &yerd_bin, None).unwrap();
            assert_eq!(std::fs::read_link(data_bin.join("go")).unwrap(), yerd_bin);
            assert_eq!(
                std::fs::read_link(data_bin.join("gofmt")).unwrap(),
                yerd_bin
            );

            super::super::uninstall(&dirs, Tool::Go).unwrap();
            super::super::reconcile_tool_shims(&dirs, &yerd_bin, None).unwrap();
            assert!(std::fs::symlink_metadata(data_bin.join("go")).is_err());
            assert!(std::fs::symlink_metadata(data_bin.join("gofmt")).is_err());
        }
    }

    #[tokio::test]
    async fn install_rejects_a_wrong_checksum() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = crate::test_support::dirs_in(tmp.path());
        let err = install(
            &dirs,
            &online(&"f".repeat(64), go_tarball()),
            yerd_core::Language::En,
            None,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, ToolError::Sha256Mismatch(_)), "{err:?}");
        assert!(!tool_dir(&dirs, Tool::Go).exists());
    }

    #[tokio::test]
    async fn install_fails_closed_without_a_host_archive() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = crate::test_support::dirs_in(tmp.path());
        let err = install(
            &dirs,
            &online("not-a-sha", go_tarball()),
            yerd_core::Language::En,
            None,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, ToolError::Download(_)), "{err:?}");
        assert!(!tool_dir(&dirs, Tool::Go).exists());

        let feed_only = crate::test_support::UrlDl::default().with(
            FEED_URL,
            r#"[{"version":"go1.27.4","stable":true,"files":[]}]"#,
        );
        let err = install(&dirs, &feed_only, yerd_core::Language::En, None)
            .await
            .unwrap_err();
        assert!(matches!(err, ToolError::Download(_)), "{err:?}");
        assert!(!tool_dir(&dirs, Tool::Go).exists());
    }

    #[tokio::test]
    async fn install_rejects_an_incomplete_tarball() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = crate::test_support::dirs_in(tmp.path());
        let tgz = tarball(&[("go/VERSION", b"go1.27.4\n"), ("go/bin/go", b"#!fake-go")]);
        let err = install(
            &dirs,
            &online(&sha256_hex(&tgz), tgz),
            yerd_core::Language::En,
            None,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, ToolError::Unpack(_)), "{err:?}");
        assert!(!tool_dir(&dirs, Tool::Go).exists());
    }

    #[cfg(unix)]
    fn executable(path: &Path, body: &str) {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn tag_external_probes_with_a_local_toolchain() {
        let tmp = tempfile::tempdir().unwrap();
        let cases: &[(&str, &str, bool, Option<&str>)] = &[
            (
                "new",
                "#!/bin/sh\nif [ \"$GOTOOLCHAIN\" = local ] && [ \"$1\" = version ]; then echo 'go version go1.27.4 linux/amd64'; else exit 3; fi\n",
                true,
                Some("1.27.4"),
            ),
            (
                "old",
                "#!/bin/sh\necho 'go version go1.26.1 darwin/arm64'\n",
                false,
                Some("1.26.1"),
            ),
            ("broken", "#!/bin/sh\nexit 1\n", false, None),
        ];
        for (dir, script, external, version) in cases {
            let go = tmp.path().join(dir).join("go");
            executable(&go, script);
            let mut status = blank_status();
            tag_external(&mut status, &go, None).await;
            assert_eq!(status.external, *external, "{dir}");
            assert_eq!(status.external_version.as_deref(), *version, "{dir}");
            assert_eq!(
                status.external_path.as_deref(),
                Some(go.display().to_string().as_str()),
                "{dir}"
            );
        }
    }

    #[test]
    fn go_verdict_table() {
        let go = PathBuf::from("/usr/local/go/bin/go");
        let managed = PathBuf::from("/data/bin/go");
        let external = |v: Option<&str>| GoCheck::External {
            path: go.clone(),
            version: v.map(str::to_owned),
        };
        let yerds = |v: Option<&str>| GoCheck::Managed {
            path: managed.clone(),
            version: v.map(str::to_owned),
        };
        let block = |m: &str| GoVerdict::Block(m.to_owned());
        let unsure = |m: &str| GoVerdict::Unsure(m.to_owned());
        let cases: Vec<(&str, GoCheck, GoVerdict)> = vec![
            (
                "missing",
                GoCheck::Missing,
                block("Go isn't installed. Laravel Go needs Go 1.27 or newer: run `yerd install tool go`, or click Install on the Go card in Yerd's Tooling."),
            ),
            (
                "external too old",
                external(Some("1.26.1")),
                block("Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. Run `yerd install tool go`, or click Install Go on the Go card in Yerd's Tooling; Yerd's Go goes ahead of it on the PATH."),
            ),
            (
                "external prerelease of the minimum",
                external(Some("1.27rc1")),
                block("Go 1.27rc1 installed at /usr/local/go/bin/go, needs 1.27 or newer. Run `yerd install tool go`, or click Install Go on the Go card in Yerd's Tooling; Yerd's Go goes ahead of it on the PATH."),
            ),
            (
                "managed too old",
                yerds(Some("1.26.1")),
                block("Yerd's Go 1.26.1 is older than 1.27, which Laravel Go needs. Run `yerd install tool go` to update it (or use Update on the Go row in Yerd's Tooling once it shows an update)."),
            ),
            (
                "external unknown version",
                external(None),
                unsure("Yerd couldn't read the version of the Go at /usr/local/go/bin/go. Laravel Go needs 1.27 or newer; if the site doesn't start, run `yerd install tool go`."),
            ),
            (
                "managed unknown version",
                yerds(None),
                unsure("Yerd couldn't read the version of the Go at /data/bin/go. Laravel Go needs 1.27 or newer; if the site doesn't start, run `yerd install tool go`."),
            ),
            (
                "path unknown",
                GoCheck::PathUnknown,
                unsure("Yerd couldn't read your login shell's PATH, so it can't tell which Go the site will use. Laravel Go needs 1.27 or newer; `yerd install tool go` installs one that always comes first."),
            ),
            ("external at the minimum", external(Some("1.27.0")), GoVerdict::Ok),
            ("external newer", external(Some("1.28.2")), GoVerdict::Ok),
            ("managed at the minimum", yerds(Some("1.27.4")), GoVerdict::Ok),
        ];
        for (name, check, want) in cases {
            assert_eq!(go_verdict(&check, yerd_core::Language::En), want, "{name}");
        }
    }

    #[test]
    fn every_block_names_the_fix() {
        let checks = [
            GoCheck::Missing,
            GoCheck::External {
                path: PathBuf::from("/go"),
                version: Some("1.20".to_owned()),
            },
            GoCheck::Managed {
                path: PathBuf::from("/go"),
                version: Some("1.20".to_owned()),
            },
        ];
        for check in checks {
            let GoVerdict::Block(message) = go_verdict(&check, yerd_core::Language::En) else {
                panic!("{check:?} should block");
            };
            assert!(message.contains("`yerd install tool go`"), "{message}");
        }
    }

    #[test]
    fn create_block_table() {
        let go = PathBuf::from("/usr/local/go/bin/go");
        let managed = PathBuf::from("/data/bin/go");
        let external = |v: Option<&str>| GoCheck::External {
            path: go.clone(),
            version: v.map(str::to_owned),
        };
        let yerds = |v: Option<&str>| GoCheck::Managed {
            path: managed.clone(),
            version: v.map(str::to_owned),
        };
        let cases: Vec<(&str, GoCheck, Option<&str>)> = vec![
            (
                "missing",
                GoCheck::Missing,
                Some("Go isn't installed. Laravel Go needs Go 1.27 or newer: click Install Go in New site or on the Go card in Tooling, or run `yerd install tool go`."),
            ),
            (
                "path unknown",
                GoCheck::PathUnknown,
                Some("Yerd couldn't read your login shell's PATH to find Go. Laravel Go needs 1.27 or newer: click Install Go in New site or Tooling, or run `yerd install tool go`."),
            ),
            (
                "managed unknown version",
                yerds(None),
                Some("Yerd couldn't read the version of the Go at /data/bin/go. Laravel Go needs 1.27 or newer: click Install Go in New site or Tooling, or run `yerd install tool go`."),
            ),
            (
                "external unknown version",
                external(None),
                Some("Yerd couldn't read the version of the Go at /usr/local/go/bin/go. Laravel Go needs 1.27 or newer: click Install Go in New site or Tooling, or run `yerd install tool go`."),
            ),
            (
                "managed too old",
                yerds(Some("1.26.1")),
                Some("Go 1.26.1 installed, needs 1.27 or newer: click Update Go in New site, or use Update on the Go row in Yerd's Tooling, or run `yerd install tool go`."),
            ),
            (
                "managed prerelease of the minimum",
                yerds(Some("1.27rc1")),
                Some("Go 1.27rc1 installed, needs 1.27 or newer: click Update Go in New site, or use Update on the Go row in Yerd's Tooling, or run `yerd install tool go`."),
            ),
            (
                "external too old",
                external(Some("1.26.1")),
                Some("Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer: click Install Go in New site or Tooling (Yerd's Go goes ahead of it on the PATH), or run `yerd install tool go`."),
            ),
            ("managed at the minimum", yerds(Some("1.27.0")), None),
            ("managed newer patch", yerds(Some("1.27.4")), None),
            ("external at the minimum", external(Some("1.27.0")), None),
            ("external newer patch", external(Some("1.27.4")), None),
        ];
        for (name, check, want) in cases {
            let got = create_block(&check, yerd_core::Language::En);
            assert_eq!(got.as_deref(), want, "{name}");
            let Some(message) = got else { continue };
            assert!(message.contains("`yerd install tool go`"), "{name}");
            assert!(
                message.contains("Install Go") || message.contains("Update Go"),
                "{name}"
            );
        }
        assert!(
            create_block(&yerds(Some("1.26.1")), yerd_core::Language::En)
                .unwrap()
                .contains("Update on the Go row")
        );
    }

    #[cfg(unix)]
    const PROBE_ENV_CHECK: &str = "#!/bin/sh\nif [ \"$GOTOOLCHAIN\" != local ] || [ \"$(pwd)\" != / ] || [ \"$1\" != version ]; then exit 3; fi\n";

    #[cfg(unix)]
    #[tokio::test]
    async fn runtime_check_probes_yerds_go_first() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let data_bin = data.join("bin");
        executable(
            &data_bin.join("go"),
            &format!("{PROBE_ENV_CHECK}echo 'go version go1.27.4 linux/amd64'\n"),
        );
        assert_eq!(
            runtime_check(&data_bin, &data, Path::new("/")).await,
            GoCheck::Managed {
                path: data_bin.join("go"),
                version: Some("1.27.4".to_owned()),
            }
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn runtime_check_probes_from_the_site_root() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let data_bin = data.join("bin");
        std::fs::create_dir_all(&data_bin).unwrap();
        let site = std::fs::canonicalize(tmp.path()).unwrap().join("site");
        std::fs::create_dir_all(&site).unwrap();
        let shims = tmp.path().join("shims");
        executable(
            &shims.join("go"),
            &format!(
                "#!/bin/sh\nif [ \"$(pwd -P)\" = \"{}\" ]; then echo 'go version go1.27.4 darwin/arm64'; else echo 'go version go1.26.1 darwin/arm64'; fi\n",
                site.display()
            ),
        );
        let check =
            check_with_path(Some(std::slice::from_ref(&shims)), &data_bin, &data, &site).await;
        assert_eq!(
            check,
            GoCheck::External {
                path: shims.join("go"),
                version: Some("1.27.4".to_owned()),
            }
        );
        assert_eq!(go_verdict(&check, yerd_core::Language::En), GoVerdict::Ok);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn check_with_path_table() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let data_bin = data.join("bin");
        std::fs::create_dir_all(&data_bin).unwrap();
        let old = tmp.path().join("old");
        executable(
            &old.join("go"),
            &format!("{PROBE_ENV_CHECK}echo 'go version go1.25.0 darwin/arm64'\n"),
        );
        let failing = tmp.path().join("failing");
        executable(&failing.join("go"), "#!/bin/sh\nexit 1\n");
        let empty = tmp.path().join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        let cases: Vec<(&str, Option<Vec<PathBuf>>, GoCheck)> = vec![
            (
                "external old go",
                Some(vec![empty.clone(), old.clone()]),
                GoCheck::External {
                    path: old.join("go"),
                    version: Some("1.25.0".to_owned()),
                },
            ),
            (
                "failing go",
                Some(vec![failing.clone()]),
                GoCheck::External {
                    path: failing.join("go"),
                    version: None,
                },
            ),
            (
                "no go on the path",
                Some(vec![empty.clone()]),
                GoCheck::Missing,
            ),
            ("empty path", Some(Vec::new()), GoCheck::Missing),
            ("unknown path", None, GoCheck::PathUnknown),
        ];
        for (name, path, want) in cases {
            assert_eq!(
                check_with_path(path.as_deref(), &data_bin, &data, Path::new("/")).await,
                want,
                "{name}"
            );
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn yerds_go_in_the_data_dir_is_never_counted_as_external() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let data_bin = data.join("bin");
        executable(
            &data_bin.join("go"),
            "#!/bin/sh\necho 'go version go1.27.4 linux/amd64'\n",
        );
        assert_eq!(
            check_with_path(
                Some(std::slice::from_ref(&data_bin)),
                &data_bin,
                &data,
                Path::new("/")
            )
            .await,
            GoCheck::Missing
        );
    }
}
