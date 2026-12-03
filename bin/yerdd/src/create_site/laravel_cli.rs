//! The official Laravel CLI (`laravel new --rust`), fetched on first use for
//! creating Laravel Rust sites.
//!
//! The CLI is pinned to one release whose archives are checked against the
//! sha256 values below, then kept under `{data}/laravel-cli/<version>/`. It is
//! deliberately not a managed [`crate::tools::Tool`]: it never appears on the
//! Tooling page or on `PATH`, and it never touches the Composer-installed
//! `laravel` command. The release ships only `.tar.xz` archives, decoded with
//! the pure-Rust `lzma-rs`.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use yerd_php::{current_os_arch, Arch, Downloader, Os};
use yerd_platform::PlatformDirs;

use crate::state::DaemonState;
use crate::tools::{verify_sha256, write_executable, ToolError};

/// The pinned Laravel CLI release.
const VERSION: &str = "0.3.0";

/// Where the release archives are published.
const RELEASE_BASE: &str = "https://github.com/laravel/cli-releases/releases/download";

/// The executable's name inside the archive and on disk.
const BIN_NAME: &str = "laravel";

/// Budget for the staged binary's `--version` probe.
const PROBE_TIMEOUT: Duration = Duration::from_secs(15);

/// One published release archive: its file name, the path of the executable
/// inside it, and its sha256.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Asset {
    file: &'static str,
    member: &'static str,
    sha256: &'static str,
}

/// The archive for a host. Linux `x86_64` takes the static musl build, so it
/// runs on any glibc; Linux `aarch64` only has a glibc (>= 2.35) build.
fn asset(os: Os, arch: Arch) -> Asset {
    match (os, arch) {
        (Os::Macos, Arch::Aarch64) => Asset {
            file: "laravel-cli-aarch64-apple-darwin.tar.xz",
            member: "laravel-cli-aarch64-apple-darwin/laravel",
            sha256: "5611cc5afbf8270480443ca2820927b683d0f2e656bd87774e8ee987a1dfd24d",
        },
        (Os::Macos, Arch::X86_64) => Asset {
            file: "laravel-cli-x86_64-apple-darwin.tar.xz",
            member: "laravel-cli-x86_64-apple-darwin/laravel",
            sha256: "25bbb13d242587d14ba32525305dd1b5ddf9f8804a6a0605f51676c3a27a6d61",
        },
        (Os::Linux, Arch::Aarch64) => Asset {
            file: "laravel-cli-aarch64-unknown-linux-gnu.tar.xz",
            member: "laravel-cli-aarch64-unknown-linux-gnu/laravel",
            sha256: "005faf367ee41acd30b39bf7e86654fa37474c67ad662ec86392e48932840525",
        },
        (Os::Linux, Arch::X86_64) => Asset {
            file: "laravel-cli-x86_64-unknown-linux-musl.tar.xz",
            member: "laravel-cli-x86_64-unknown-linux-musl/laravel",
            sha256: "6abf1302207c3dfecab6f2c9d22beb142792c2ced6d85f69659b4305a37ded31",
        },
    }
}

fn root_dir(dirs: &PlatformDirs) -> PathBuf {
    dirs.data.join("laravel-cli")
}

fn version_dir(dirs: &PlatformDirs) -> PathBuf {
    root_dir(dirs).join(VERSION)
}

fn partial_dir(dirs: &PlatformDirs) -> PathBuf {
    root_dir(dirs).join(format!("{VERSION}.partial"))
}

/// `{data}/laravel-cli/<version>/laravel`.
pub(super) fn bin_path(dirs: &PlatformDirs) -> PathBuf {
    version_dir(dirs).join(BIN_NAME)
}

/// The pinned CLI, downloading it under the tool-mutation lock when missing.
pub(super) async fn ensure(id: &str, state: &Arc<DaemonState>) -> Result<PathBuf, String> {
    let bin = bin_path(&state.dirs);
    if bin.is_file() {
        return Ok(bin);
    }
    state
        .jobs
        .set_phase(id, "Downloading the Laravel CLI")
        .await;
    let (os, arch) = current_os_arch()
        .map_err(|_| "the Laravel CLI is not available for this platform".to_owned())?;
    let dl = crate::network::downloader(state).await;
    let proxy_plan = crate::network::child_env_plan(state).await;
    let _guard = state.tool_mutate.lock().await;
    if bin.is_file() {
        return Ok(bin);
    }
    install_with(&state.dirs, &dl, asset(os, arch), &proxy_plan)
        .await
        .map_err(|e| format!("couldn't install the Laravel CLI: {e}"))
}

/// Download, verify, extract and probe the CLI in `<version>.partial`, then
/// move it into place. Nothing is left behind on failure, so a broken binary
/// is never reused. Callers hold `state.tool_mutate`.
async fn install_with(
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
    asset: Asset,
    proxy_plan: &yerd_core::network::ChildEnvPlan,
) -> Result<PathBuf, ToolError> {
    let partial = partial_dir(dirs);
    remove_dir_if_present(&partial)?;
    if let Err(e) = stage(&partial, dl, asset, proxy_plan).await {
        let _ = std::fs::remove_dir_all(&partial);
        return Err(e);
    }
    let final_dir = version_dir(dirs);
    let installed = final_dir.join(BIN_NAME);
    if installed.is_file() {
        let _ = std::fs::remove_dir_all(&partial);
        return Ok(installed);
    }
    let placed = remove_dir_if_present(&final_dir).and_then(|()| {
        std::fs::rename(&partial, &final_dir)
            .map_err(|e| ToolError::Io(format!("{}: {e}", final_dir.display())))
    });
    if let Err(e) = placed {
        let _ = std::fs::remove_dir_all(&partial);
        return Err(e);
    }
    Ok(installed)
}

async fn stage(
    partial: &Path,
    dl: &dyn Downloader,
    asset: Asset,
    proxy_plan: &yerd_core::network::ChildEnvPlan,
) -> Result<(), ToolError> {
    let url = format!("{RELEASE_BASE}/v{VERSION}/{}", asset.file);
    let bytes = dl
        .download(&url)
        .await
        .map_err(|e| ToolError::Download(format!("{}: {e}", asset.file)))?;
    let dir = partial.to_path_buf();
    tokio::task::spawn_blocking(move || unpack(&bytes, asset, &dir))
        .await
        .map_err(|e| ToolError::Io(format!("unpacking the Laravel CLI: {e}")))??;
    probe(&partial.join(BIN_NAME), proxy_plan).await
}

/// Verify `bytes` against the pinned sha256, then decompress the CLI and write
/// it into `partial`. CPU and disk bound, so it runs on the blocking pool.
fn unpack(bytes: &[u8], asset: Asset, partial: &Path) -> Result<(), ToolError> {
    verify_sha256(bytes, asset.sha256, asset.file)?;
    let exe = extract_file_from_tar_xz(bytes, asset.member, asset.file)?;
    std::fs::create_dir_all(partial)
        .map_err(|e| ToolError::Io(format!("{}: {e}", partial.display())))?;
    write_executable(partial, BIN_NAME, &exe)
}

/// Run `laravel --version` and require a line starting with `Laravel CLI`.
async fn probe(bin: &Path, proxy_plan: &yerd_core::network::ChildEnvPlan) -> Result<(), ToolError> {
    let mut cmd = tokio::process::Command::new(bin);
    cmd.arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    crate::network::apply_plan(&mut cmd, proxy_plan);
    let run = async {
        spawn_retrying_busy(&mut cmd)
            .await?
            .wait_with_output()
            .await
    };
    let out = match tokio::time::timeout(PROBE_TIMEOUT, run).await {
        Ok(Ok(out)) => out,
        Ok(Err(e)) => {
            return Err(ToolError::Io(format!(
                "the downloaded Laravel CLI didn't run: {e}"
            )))
        }
        Err(_) => {
            return Err(ToolError::Io(
                "the downloaded Laravel CLI didn't answer --version in time".to_owned(),
            ))
        }
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    if out.status.success() && stdout.lines().any(|l| l.trim().starts_with("Laravel CLI")) {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    Err(ToolError::Io(format!(
        "the downloaded Laravel CLI failed its --version check: {}",
        stderr.trim()
    )))
}

/// Spawn `cmd`, retrying while Linux reports `ETXTBSY`. The CLI is run
/// straight after it is written, and a fork on another daemon thread can
/// briefly inherit the writer's fd until that child execs; the same race
/// `yerd_supervise` handles for site processes. `rustup-init` is run the same
/// way, see [`crate::tools::rustup`].
pub(crate) async fn spawn_retrying_busy(
    cmd: &mut tokio::process::Command,
) -> std::io::Result<tokio::process::Child> {
    const ATTEMPTS: u32 = 20;
    let mut attempt = 1;
    loop {
        match cmd.spawn() {
            Err(e) if is_text_file_busy(&e) && attempt < ATTEMPTS => {
                attempt += 1;
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            result => return result,
        }
    }
}

/// Whether `e` is `ETXTBSY`, matched on the raw errno to stay within the
/// MSRV clippy checks against (`ErrorKind::ExecutableFileBusy` is 1.83).
#[cfg(unix)]
fn is_text_file_busy(e: &std::io::Error) -> bool {
    e.raw_os_error() == Some(nix::libc::ETXTBSY)
}

#[cfg(not(unix))]
fn is_text_file_busy(_e: &std::io::Error) -> bool {
    false
}

fn remove_dir_if_present(dir: &Path) -> Result<(), ToolError> {
    match std::fs::remove_dir_all(dir) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(ToolError::Io(format!("{}: {e}", dir.display()))),
    }
}

/// The bytes of the regular file whose path inside a `.tar.xz` is exactly
/// `member`, such as the nested `laravel-cli-<target>/laravel`. Symlinks,
/// directories and other paths are skipped. `label` names the archive for
/// errors.
fn extract_file_from_tar_xz(xz: &[u8], member: &str, label: &str) -> Result<Vec<u8>, ToolError> {
    use std::io::Read as _;
    let mut tar_bytes = Vec::new();
    lzma_rs::xz_decompress(&mut std::io::BufReader::new(xz), &mut tar_bytes)
        .map_err(|e| ToolError::Unpack(format!("{label}: {e}")))?;
    let mut archive = tar::Archive::new(tar_bytes.as_slice());
    let entries = archive
        .entries()
        .map_err(|e| ToolError::Unpack(format!("{label}: {e}")))?;
    for entry in entries {
        let mut entry = entry.map_err(|e| ToolError::Unpack(format!("{label}: {e}")))?;
        let is_member = entry
            .path()
            .map_err(|e| ToolError::Unpack(format!("{label}: {e}")))?
            .as_os_str()
            == member;
        if is_member && entry.header().entry_type().is_file() {
            let mut buf = Vec::new();
            entry
                .read_to_end(&mut buf)
                .map_err(|e| ToolError::Unpack(format!("{label}: {e}")))?;
            return Ok(buf);
        }
    }
    Err(ToolError::Unpack(format!("no {member} in {label}")))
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

    const GOOD_SCRIPT: &str = "#!/bin/sh\necho 'Laravel CLI 0.3.0'\n";

    #[test]
    fn asset_per_host() {
        let cases = [
            (
                Os::Macos,
                Arch::Aarch64,
                "laravel-cli-aarch64-apple-darwin",
                "5611cc5a",
            ),
            (
                Os::Macos,
                Arch::X86_64,
                "laravel-cli-x86_64-apple-darwin",
                "25bbb13d",
            ),
            (
                Os::Linux,
                Arch::Aarch64,
                "laravel-cli-aarch64-unknown-linux-gnu",
                "005faf36",
            ),
            (
                Os::Linux,
                Arch::X86_64,
                "laravel-cli-x86_64-unknown-linux-musl",
                "6abf1302",
            ),
        ];
        for (os, arch, stem, sha_prefix) in cases {
            let a = asset(os, arch);
            assert_eq!(a.file, format!("{stem}.tar.xz"), "{os:?} {arch:?}");
            assert_eq!(a.member, format!("{stem}/laravel"), "{os:?} {arch:?}");
            assert!(a.sha256.starts_with(sha_prefix), "{os:?} {arch:?}");
            assert_eq!(a.sha256.len(), 64, "{os:?} {arch:?}");
        }
    }

    fn tar_xz(members: &[(&str, &[u8])]) -> Vec<u8> {
        let mut b = tar::Builder::new(Vec::new());
        for (path, body) in members {
            let mut h = tar::Header::new_gnu();
            h.set_size(body.len() as u64);
            h.set_mode(0o755);
            h.set_entry_type(tar::EntryType::Regular);
            h.set_cksum();
            b.append_data(&mut h, path, *body).unwrap();
        }
        let tar = b.into_inner().unwrap();
        let mut out = Vec::new();
        lzma_rs::xz_compress(&mut std::io::BufReader::new(tar.as_slice()), &mut out).unwrap();
        out
    }

    fn host_member() -> &'static str {
        asset(Os::Macos, Arch::Aarch64).member
    }

    struct Install {
        _tmp: tempfile::TempDir,
        dirs: PlatformDirs,
    }

    impl Install {
        fn new() -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let dirs = crate::test_support::dirs_in(tmp.path());
            Self { _tmp: tmp, dirs }
        }

        async fn run(&self, archive: Vec<u8>, sha: Option<String>) -> Result<PathBuf, ToolError> {
            let sha = sha.unwrap_or_else(|| crate::ext_install::sha256_hex(&archive));
            let mut a = asset(Os::Macos, Arch::Aarch64);
            a.sha256 = Box::leak(sha.into_boxed_str());
            let url = format!("{RELEASE_BASE}/v{VERSION}/{}", a.file);
            let dl = crate::test_support::UrlDl([(url, archive)].into_iter().collect());
            install_with(
                &self.dirs,
                &dl,
                a,
                &yerd_core::network::ChildEnvPlan::default(),
            )
            .await
        }

        fn nothing_left(&self) {
            assert!(!bin_path(&self.dirs).exists());
            assert!(!partial_dir(&self.dirs).exists());
        }
    }

    #[test]
    fn extract_finds_only_the_exact_member() {
        let archive = tar_xz(&[
            ("laravel", b"root decoy"),
            ("laravel-cli-aarch64-apple-darwin/LICENSE.md", b"license"),
            (host_member(), b"the binary"),
        ]);
        assert_eq!(
            extract_file_from_tar_xz(&archive, host_member(), "a").unwrap(),
            b"the binary"
        );
        let missing = tar_xz(&[("laravel", b"root decoy")]);
        assert!(extract_file_from_tar_xz(&missing, host_member(), "a").is_err());
        assert!(extract_file_from_tar_xz(b"not xz", host_member(), "a").is_err());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_with_installs_to_bin_path() {
        let t = Install::new();
        let got = t
            .run(tar_xz(&[(host_member(), GOOD_SCRIPT.as_bytes())]), None)
            .await
            .unwrap();
        assert_eq!(got, bin_path(&t.dirs));
        assert!(bin_path(&t.dirs).is_file());
        assert!(!partial_dir(&t.dirs).exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_with_rejects_a_wrong_sha() {
        let t = Install::new();
        let err = t
            .run(
                tar_xz(&[(host_member(), GOOD_SCRIPT.as_bytes())]),
                Some("0".repeat(64)),
            )
            .await
            .unwrap_err();
        assert!(matches!(err, ToolError::Sha256Mismatch(_)), "{err}");
        t.nothing_left();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_with_rejects_an_archive_without_the_member() {
        let t = Install::new();
        let err = t
            .run(tar_xz(&[("laravel", GOOD_SCRIPT.as_bytes())]), None)
            .await
            .unwrap_err();
        assert!(matches!(err, ToolError::Unpack(_)), "{err}");
        t.nothing_left();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn spawn_retrying_busy_waits_for_a_writer_to_close() {
        use std::os::unix::fs::OpenOptionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join("busy");
        let mut writer = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o755)
            .open(&bin)
            .unwrap();
        std::io::Write::write_all(&mut writer, b"#!/bin/sh\nexit 0\n").unwrap();
        let closer = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            drop(writer);
        });
        let mut cmd = tokio::process::Command::new(&bin);
        let status = spawn_retrying_busy(&mut cmd)
            .await
            .unwrap()
            .wait()
            .await
            .unwrap();
        assert!(status.success());
        closer.await.unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_with_failed_probe_leaves_nothing_and_repeats() {
        let t = Install::new();
        let bad = "#!/bin/sh\necho 'something else'\necho broken >&2\n";
        for _ in 0..2 {
            let err = t
                .run(tar_xz(&[(host_member(), bad.as_bytes())]), None)
                .await
                .unwrap_err();
            assert!(err.to_string().contains("--version check"), "{err}");
            assert!(err.to_string().contains("broken"), "{err}");
            t.nothing_left();
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_with_replaces_a_stale_partial_dir() {
        let t = Install::new();
        let partial = partial_dir(&t.dirs);
        std::fs::create_dir_all(&partial).unwrap();
        std::fs::write(partial.join("junk"), "left over").unwrap();
        t.run(tar_xz(&[(host_member(), GOOD_SCRIPT.as_bytes())]), None)
            .await
            .unwrap();
        assert!(bin_path(&t.dirs).is_file());
        assert!(!partial.exists());
        assert!(!version_dir(&t.dirs).join("junk").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_with_replaces_a_version_dir_without_the_binary() {
        let t = Install::new();
        let version = version_dir(&t.dirs);
        std::fs::create_dir_all(&version).unwrap();
        std::fs::write(version.join("junk"), "interrupted").unwrap();
        t.run(tar_xz(&[(host_member(), GOOD_SCRIPT.as_bytes())]), None)
            .await
            .unwrap();
        assert!(bin_path(&t.dirs).is_file());
        assert!(!version.join("junk").exists());
    }
}
