//! The official Laravel CLI (github.com/laravel/cli, `laravel new --rust` and
//! `laravel new --go`), a managed tool used by New site for Laravel Rust and
//! Laravel Go.
//!
//! It is not the Composer `laravel/installer` ([`super::laravel`]): both call
//! their command `laravel`, and the installer's shim owns that name in
//! `{data}/bin`. So this tool exposes no commands and is never put on `PATH`;
//! the create jobs run it by its full path, [`bin_path`].
//!
//! Install and Update always fetch the latest stable release from
//! `laravel/cli-releases`. The host archive must match **both** the release's
//! published `sha256.sum` entry and its GitHub asset `digest`; either one
//! missing or different fails the install. This trusts whatever that release
//! repository publishes as latest, the same model as Go, zrok, pnpm and Node,
//! in place of the reviewed sha-pinned release Yerd used to ship. Prereleases,
//! drafts and unsafe tags are refused, and the binary must answer `--version`
//! with the release's own version from a scratch dir before it replaces the
//! working copy. The release ships only `.tar.xz` archives, decoded with the
//! pure-Rust `lzma-rs`.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use yerd_core::Language;
use yerd_i18n::tr;
use yerd_php::{current_os_arch, Arch, Downloader, Os};
use yerd_platform::PlatformDirs;

use super::{
    note, sha_for_asset, stage_and_swap, tool_dir, valid_tag, verify_sha256, write_executable,
    ProgressTx, Tool, ToolError,
};
use crate::state::DaemonState;

/// The latest release of the CLI's binary distribution repository.
const LATEST_API: &str = "https://api.github.com/repos/laravel/cli-releases/releases/latest";

/// Where the release archives are published.
const RELEASE_BASE: &str = "https://github.com/laravel/cli-releases/releases/download";

/// The checksum file each release publishes (`<hex> *<asset>` lines).
const SUMS_FILE: &str = "sha256.sum";

/// The executable's name inside the archive and on disk.
const BIN_NAME: &str = "laravel";

/// Budget for the binary's `--version` probe.
const PROBE_TIMEOUT: Duration = Duration::from_secs(15);

/// The oldest CLI that creates Laravel Go apps end to end (`--go` appeared in
/// 0.4.0; 0.5.0 is the first release checked for both Go and Rust).
pub(crate) const MIN_FOR_GO: (u64, u64, u64) = (0, 5, 0);

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Debug, Deserialize)]
struct Asset {
    name: String,
    #[serde(default)]
    digest: Option<String>,
}

/// The release archive for a host. Linux `x86_64` takes the static musl
/// build, so it runs on any glibc; Linux `aarch64` only has a glibc build.
fn asset_name(os: Os, arch: Arch) -> &'static str {
    match (os, arch) {
        (Os::Macos, Arch::Aarch64) => "laravel-cli-aarch64-apple-darwin.tar.xz",
        (Os::Macos, Arch::X86_64) => "laravel-cli-x86_64-apple-darwin.tar.xz",
        (Os::Linux, Arch::Aarch64) => "laravel-cli-aarch64-unknown-linux-gnu.tar.xz",
        (Os::Linux, Arch::X86_64) => "laravel-cli-x86_64-unknown-linux-musl.tar.xz",
    }
}

/// The executable's path inside an archive: `laravel-cli-<target>/laravel`.
fn member(asset: &str) -> String {
    format!("{}/{BIN_NAME}", asset.trim_end_matches(".tar.xz"))
}

/// The bare semver (`0.5.0` for tag `v0.5.0`) of a stable, published release
/// with a safe tag, matching the bare `.version` marker. `None` otherwise.
fn stable_version(release: &Release) -> Option<String> {
    if release.draft || release.prerelease || !valid_tag(&release.tag_name) {
        return None;
    }
    let parsed = yerd_update::parse_tag(&release.tag_name)?;
    parsed.pre.is_empty().then(|| parsed.to_string())
}

/// The lowercase SHA-256 hex GitHub publishes for the asset named exactly
/// `asset`, from its `sha256:<hex>` digest. `None` if the asset or a
/// well-formed SHA-256 digest is missing.
fn asset_digest(release: &Release, asset: &str) -> Option<String> {
    let digest = release
        .assets
        .iter()
        .find(|a| a.name == asset)?
        .digest
        .as_deref()?;
    let hex = digest.strip_prefix("sha256:")?;
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| hex.to_ascii_lowercase())
}

async fn fetch_latest(dl: &dyn Downloader) -> Result<(Release, String), ToolError> {
    let body = dl
        .download(LATEST_API)
        .await
        .map_err(|e| ToolError::Download(format!("Laravel CLI latest release: {e}")))?;
    let release: Release = serde_json::from_slice(&body)
        .map_err(|e| ToolError::Download(format!("Laravel CLI latest release parse: {e}")))?;
    let version = stable_version(&release).ok_or_else(|| {
        ToolError::Download(format!(
            "Laravel CLI: latest release {:?} is not a stable version",
            release.tag_name
        ))
    })?;
    Ok((release, version))
}

/// The latest stable Laravel CLI version (`0.5.0`), for the update poll.
pub(crate) async fn latest(dl: &dyn Downloader) -> Result<String, ToolError> {
    fetch_latest(dl).await.map(|(_, version)| version)
}

/// `{data}/tools/.laravel-cli-probe`, where a downloaded binary is probed
/// before it replaces the installed one.
fn scratch_dir(dirs: &PlatformDirs) -> PathBuf {
    dirs.data.join("tools").join(".laravel-cli-probe")
}

/// `{data}/laravel-cli`, the pinned download older Yerd releases cached.
fn legacy_dir(dirs: &PlatformDirs) -> PathBuf {
    dirs.data.join("laravel-cli")
}

/// `{data}/tools/laravel-cli/laravel`.
pub(crate) fn bin_path(dirs: &PlatformDirs) -> PathBuf {
    tool_dir(dirs, Tool::LaravelCli).join(BIN_NAME)
}

/// Install the latest Laravel CLI into `{data}/tools/laravel-cli/`, replacing
/// any installed one. A failure at any step leaves the previous install as it
/// was. On success the legacy `{data}/laravel-cli` cache is removed.
pub async fn install(
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
    proxy_env: &yerd_core::network::ChildEnvPlan,
    lang: Language,
    progress: Option<&ProgressTx>,
) -> Result<(), ToolError> {
    let scratch = scratch_dir(dirs);
    remove_dir_if_present(&scratch)?;
    let (os, arch) = current_os_arch().map_err(|_| ToolError::UnsupportedHost("Laravel CLI"))?;
    let asset = asset_name(os, arch);

    note(
        progress,
        tr!(lang, "daemon-tools-fetching-release", tool = "Laravel CLI"),
    );
    let (release, version) = fetch_latest(dl).await?;
    let tag = release.tag_name.as_str();
    let digest = asset_digest(&release, asset).ok_or_else(|| {
        ToolError::Download(format!(
            "Laravel CLI: no sha256 digest published for {asset}"
        ))
    })?;

    note(
        progress,
        tr!(lang, "daemon-tools-downloading", asset = asset),
    );
    let bytes = dl
        .download(&format!("{RELEASE_BASE}/{tag}/{asset}"))
        .await
        .map_err(|e| ToolError::Download(format!("{asset}: {e}")))?;
    let sums = dl
        .download(&format!("{RELEASE_BASE}/{tag}/{SUMS_FILE}"))
        .await
        .map_err(|e| ToolError::Download(format!("{SUMS_FILE}: {e}")))?;
    let summed = sha_for_asset(&String::from_utf8_lossy(&sums), asset).ok_or_else(|| {
        ToolError::Download(format!(
            "Laravel CLI: no {SUMS_FILE} entry published for {asset}"
        ))
    })?;

    let staged = stage_probed(
        &scratch,
        &bytes,
        asset,
        &[&summed, &digest],
        &version,
        proxy_env,
        lang,
    )
    .await
    .and_then(|()| {
        super::go::off_executor(|| {
            stage_and_swap(dirs, Tool::LaravelCli, &version, |staging| {
                std::fs::rename(scratch.join(BIN_NAME), staging.join(BIN_NAME))
                    .map_err(|e| ToolError::Io(format!("{}: {e}", staging.display())))
            })
        })
    });
    let _ = std::fs::remove_dir_all(&scratch);
    staged?;
    let _ = std::fs::remove_dir_all(legacy_dir(dirs));
    note(
        progress,
        tr!(
            lang,
            "daemon-tools-installed-version",
            tool = "Laravel CLI",
            version = version.as_str()
        ),
    );
    tracing::info!(version = %version, "installed the Laravel CLI");
    Ok(())
}

/// Verify `bytes` against every published checksum, unpack the binary into
/// `scratch` and require it to report `version`.
async fn stage_probed(
    scratch: &Path,
    bytes: &[u8],
    asset: &str,
    checksums: &[&str],
    version: &str,
    proxy_env: &yerd_core::network::ChildEnvPlan,
    lang: Language,
) -> Result<(), ToolError> {
    super::go::off_executor(|| unpack(bytes, asset, checksums, scratch))?;
    let reported = probe(&scratch.join(BIN_NAME), proxy_env).await?;
    if reported == version {
        return Ok(());
    }
    Err(ToolError::Io(tr!(
        lang,
        "daemon-tools-laravel-cli-version-mismatch",
        reported = reported,
        version = version
    )))
}

/// Verify, then decompress the CLI and write it into `scratch`. Synchronous so
/// it finishes under `tool_mutate`, see [`super::go::off_executor`].
fn unpack(bytes: &[u8], asset: &str, checksums: &[&str], scratch: &Path) -> Result<(), ToolError> {
    for want in checksums {
        verify_sha256(bytes, want, asset)?;
    }
    let exe = extract_file_from_tar_xz(bytes, &member(asset), asset)?;
    std::fs::create_dir_all(scratch)
        .map_err(|e| ToolError::Io(format!("{}: {e}", scratch.display())))?;
    write_executable(scratch, BIN_NAME, &exe)
}

/// The version on a `Laravel CLI X.Y.Z` line of `--version` output.
fn parse_version(stdout: &str) -> Option<String> {
    stdout.lines().find_map(|line| {
        let version = line
            .trim()
            .strip_prefix("Laravel CLI ")?
            .split_whitespace()
            .next()?;
        let parsed = yerd_update::parse_tag(version)?;
        Some(parsed.to_string())
    })
}

/// Run `laravel --version` and return the version it reports. Spawned through
/// [`crate::create_site::spawn_retrying_busy`], since the binary may have just
/// been written.
async fn probe(
    bin: &Path,
    proxy_plan: &yerd_core::network::ChildEnvPlan,
) -> Result<String, ToolError> {
    let mut cmd = tokio::process::Command::new(bin);
    cmd.arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    crate::network::apply_plan(&mut cmd, proxy_plan);
    let run = async {
        crate::create_site::spawn_retrying_busy(&mut cmd)
            .await?
            .wait_with_output()
            .await
    };
    let out = match tokio::time::timeout(PROBE_TIMEOUT, run).await {
        Ok(Ok(out)) => out,
        Ok(Err(e)) => return Err(ToolError::Io(format!("the Laravel CLI didn't run: {e}"))),
        Err(_) => {
            return Err(ToolError::Io(
                "the Laravel CLI didn't answer --version in time".to_owned(),
            ))
        }
    };
    let version = out
        .status
        .success()
        .then(|| parse_version(&String::from_utf8_lossy(&out.stdout)))
        .flatten();
    version.ok_or_else(|| {
        let stderr = String::from_utf8_lossy(&out.stderr);
        ToolError::Io(format!(
            "the Laravel CLI failed its --version check: {}",
            stderr.trim()
        ))
    })
}

/// The version the CLI at `bin` reports, from the binary that will actually
/// run rather than the `.version` marker. `None` when it can't be read.
pub(crate) async fn installed_version(
    bin: &Path,
    proxy_plan: &yerd_core::network::ChildEnvPlan,
) -> Option<String> {
    probe(bin, proxy_plan).await.ok()
}

/// The installed CLI, installing the latest under the tool-mutation lock when
/// it is missing (first use).
pub(crate) async fn ensure(id: &str, state: &Arc<DaemonState>) -> Result<PathBuf, String> {
    let bin = bin_path(&state.dirs);
    if bin.is_file() {
        return Ok(bin);
    }
    let lang = state.lang();
    state
        .jobs
        .set_phase(id, "Downloading the Laravel CLI")
        .await;
    let dl = crate::network::downloader(state).await;
    let proxy_plan = crate::network::child_env_plan(state).await;
    let _guard = state.tool_mutate.lock().await;
    if bin.is_file() {
        return Ok(bin);
    }
    if adopt_legacy(&state.dirs) {
        return Ok(bin);
    }
    install(&state.dirs, &dl, &proxy_plan, lang, None)
        .await
        .map_err(|e| {
            tr!(
                lang,
                "daemon-tools-laravel-cli-install-failed",
                error = e.localized(lang)
            )
        })?;
    Ok(bin)
}

/// The verified version an older Yerd cached under `{data}/laravel-cli/<v>/`,
/// copied into the tool directory with its version as the marker so creates
/// that don't need a newer CLI keep working offline after an upgrade. `true`
/// when one was adopted.
fn adopt_legacy(dirs: &PlatformDirs) -> bool {
    const LEGACY_VERSION: &str = "0.3.0";
    let legacy = legacy_dir(dirs).join(LEGACY_VERSION).join(BIN_NAME);
    if !legacy.is_file() {
        return false;
    }
    let adopted = stage_and_swap(dirs, Tool::LaravelCli, LEGACY_VERSION, |staging| {
        std::fs::copy(&legacy, staging.join(BIN_NAME))
            .map(|_| ())
            .map_err(|e| ToolError::Io(format!("{}: {e}", staging.display())))
    });
    match adopted {
        Ok(()) => {
            let _ = std::fs::remove_dir_all(legacy_dir(dirs));
            tracing::info!("adopted the cached Laravel CLI {LEGACY_VERSION}");
            true
        }
        Err(e) => {
            tracing::warn!(error = %e, "couldn't adopt the cached Laravel CLI");
            false
        }
    }
}

/// Why Laravel Go creation can't use the CLI that reported `version` (`None`
/// when it couldn't be read), or `None` when it is [`MIN_FOR_GO`] or newer.
/// The always-available fixes come first: Tooling's Update stays disabled
/// until the update poll has seen a newer release. Rendered in `lang`.
pub(crate) fn go_block(version: Option<&str>, lang: Language) -> Option<String> {
    let (major, minor, patch) = MIN_FOR_GO;
    let min = semver::Version::new(major, minor, patch);
    let fix = tr!(lang, "daemon-tools-laravel-cli-go-fix");
    match version {
        Some(v) => {
            let parsed = yerd_update::parse_tag(v);
            if parsed.is_some_and(|p| p >= min) {
                return None;
            }
            Some(tr!(
                lang,
                "daemon-tools-laravel-cli-too-old",
                version = v,
                min = min.to_string(),
                fix = fix
            ))
        }
        None => Some(tr!(
            lang,
            "daemon-tools-laravel-cli-version-unknown",
            min = min.to_string(),
            fix = fix
        )),
    }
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

/// Release fixtures shared with the `tools`, `tool_updates` and `ipc_server`
/// tests.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(crate) mod fixtures {
    use super::{asset_name, current_os_arch, member, LATEST_API, RELEASE_BASE, SUMS_FILE};

    /// The `releases/latest` URL the fixtures answer.
    pub(crate) const LATEST_URL: &str = LATEST_API;

    /// The host's release archive name.
    pub(crate) fn host_asset() -> &'static str {
        let (os, arch) = current_os_arch().unwrap();
        asset_name(os, arch)
    }

    /// A `releases/latest` body for `tag`, publishing `digest` (when given)
    /// for the host's archive beside a decoy asset.
    pub(crate) fn release(tag: &str, digest: Option<&str>) -> String {
        let mut host = serde_json::json!({ "name": host_asset() });
        if let (Some(d), Some(map)) = (digest, host.as_object_mut()) {
            map.insert("digest".into(), serde_json::json!(format!("sha256:{d}")));
        }
        serde_json::json!({
            "tag_name": tag,
            "draft": false,
            "prerelease": false,
            "assets": [
                {
                    "name": "laravel-cli-x86_64-pc-windows-msvc.zip",
                    "digest": format!("sha256:{}", "0".repeat(64))
                },
                host
            ]
        })
        .to_string()
    }

    /// A `.tar.xz` holding `members` as executable regular files.
    pub(crate) fn tar_xz(members: &[(&str, &[u8])]) -> Vec<u8> {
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

    /// The host's archive with `script` as its `laravel` binary.
    pub(crate) fn archive(script: &str) -> Vec<u8> {
        tar_xz(&[(member(host_asset()).as_str(), script.as_bytes())])
    }

    /// A downloader serving release `v0.5.0` with `archive` as the host asset,
    /// and `sums` / `digest` (when given) as its published checksums.
    pub(crate) fn serve(
        archive: Vec<u8>,
        sums: Option<&str>,
        digest: Option<&str>,
    ) -> crate::test_support::UrlDl {
        let asset = host_asset();
        let sums_body = format!(
            "{} *laravel-cli-x86_64-pc-windows-msvc.zip\n{}",
            "0".repeat(64),
            sums.map(|s| format!("{s} *{asset}\n")).unwrap_or_default()
        );
        let mut dl = crate::test_support::UrlDl::default()
            .with(LATEST_URL, &release("v0.5.0", digest))
            .with(&format!("{RELEASE_BASE}/v0.5.0/{SUMS_FILE}"), &sums_body);
        dl.0.insert(format!("{RELEASE_BASE}/v0.5.0/{asset}"), archive);
        dl
    }

    /// A downloader serving a well-formed `v0.5.0` whose binary is `script`.
    pub(crate) fn online(script: &str) -> crate::test_support::UrlDl {
        let archive = archive(script);
        let sha = crate::ext_install::sha256_hex(&archive);
        serve(archive, Some(&sha), Some(&sha))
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

    const GOOD_SCRIPT: &str = "#!/bin/sh\necho 'Laravel CLI 0.5.0'\n";

    #[test]
    fn asset_name_per_host() {
        let cases = [
            (Os::Macos, Arch::Aarch64, "laravel-cli-aarch64-apple-darwin"),
            (Os::Macos, Arch::X86_64, "laravel-cli-x86_64-apple-darwin"),
            (
                Os::Linux,
                Arch::Aarch64,
                "laravel-cli-aarch64-unknown-linux-gnu",
            ),
            (
                Os::Linux,
                Arch::X86_64,
                "laravel-cli-x86_64-unknown-linux-musl",
            ),
        ];
        for (os, arch, stem) in cases {
            let a = asset_name(os, arch);
            assert_eq!(a, format!("{stem}.tar.xz"), "{os:?} {arch:?}");
            assert_eq!(member(a), format!("{stem}/laravel"), "{os:?} {arch:?}");
        }
    }

    #[tokio::test]
    async fn latest_returns_the_bare_version_of_a_stable_release() {
        let dl = crate::test_support::UrlDl::default()
            .with(fixtures::LATEST_URL, &fixtures::release("v0.5.0", None));
        assert_eq!(latest(&dl).await.unwrap(), "0.5.0");
    }

    #[tokio::test]
    async fn latest_rejects_prereleases_drafts_and_bad_tags() {
        let bodies = [
            r#"{"tag_name":"v0.6.0","prerelease":true,"assets":[]}"#,
            r#"{"tag_name":"v0.6.0","draft":true,"assets":[]}"#,
            r#"{"tag_name":"v0.6.0/../x","assets":[]}"#,
            r#"{"tag_name":"0.6.0","assets":[]}"#,
            r#"{"tag_name":"v0.6.0-rc.1","assets":[]}"#,
            "not json",
        ];
        for body in bodies {
            let dl = crate::test_support::UrlDl::default().with(fixtures::LATEST_URL, body);
            assert!(latest(&dl).await.is_err(), "{body}");
        }
    }

    #[test]
    fn parse_version_cases() {
        let cases = [
            ("Laravel CLI 0.5.0\n", Some("0.5.0")),
            ("banner\n  Laravel CLI 0.10.2 (abc)\n", Some("0.10.2")),
            ("Laravel CLI\n", None),
            ("Laravel Installer 5.1.0\n", None),
            ("Laravel CLI garbage\n", None),
        ];
        for (out, want) in cases {
            assert_eq!(parse_version(out).as_deref(), want, "{out:?}");
        }
    }

    #[test]
    fn go_block_cases() {
        let cases: &[(Option<&str>, bool)] = &[
            (Some("0.4.2"), true),
            (Some("0.5.0"), false),
            (Some("0.5.1"), false),
            (Some("1.0.0"), false),
            (Some("0.10.0"), false),
            (None, true),
        ];
        for (version, blocked) in cases {
            let got = go_block(*version, yerd_core::Language::En);
            assert_eq!(got.is_some(), *blocked, "{version:?}: {got:?}");
            let Some(msg) = got else { continue };
            let button = msg.find("Update Laravel CLI").unwrap();
            let command = msg.find("yerd install tool laravel-cli").unwrap();
            let tooling = msg.find("Tooling").unwrap();
            assert!(button < tooling && command < tooling, "{msg}");
            assert!(msg.contains("once it shows an update"), "{msg}");
        }
        assert!(go_block(Some("0.4.2"), yerd_core::Language::En)
            .unwrap()
            .starts_with("Laravel CLI 0.4.2 installed, needs 0.5.0 or newer"));
        assert!(go_block(None, yerd_core::Language::En)
            .unwrap()
            .starts_with("Yerd couldn't read the Laravel CLI's version"));
    }

    use fixtures::tar_xz;

    fn host_member() -> String {
        member(fixtures::host_asset())
    }

    /// A checksum the fake release publishes.
    #[derive(Clone)]
    enum Sha {
        Real,
        Missing,
        Wrong,
    }

    impl Sha {
        fn value(&self, real: &str) -> Option<String> {
            match self {
                Sha::Real => Some(real.to_owned()),
                Sha::Missing => None,
                Sha::Wrong => Some("0".repeat(64)),
            }
        }
    }

    /// What the fake release serves: the archive, and the checksums the
    /// `sha256.sum` file and the GitHub digest publish.
    struct Served {
        archive: Vec<u8>,
        sums: Sha,
        digest: Sha,
    }

    impl Served {
        fn good(script: &str) -> Self {
            Self {
                archive: fixtures::archive(script),
                sums: Sha::Real,
                digest: Sha::Real,
            }
        }

        fn dl(&self) -> crate::test_support::UrlDl {
            let sha = crate::ext_install::sha256_hex(&self.archive);
            let sums = self.sums.value(&sha);
            let digest = self.digest.value(&sha);
            fixtures::serve(self.archive.clone(), sums.as_deref(), digest.as_deref())
        }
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

        async fn run(&self, served: &Served) -> Result<(), ToolError> {
            install(
                &self.dirs,
                &served.dl(),
                &yerd_core::network::ChildEnvPlan::default(),
                yerd_core::Language::En,
                None,
            )
            .await
        }

        fn marker(&self) -> Option<String> {
            super::super::installed_version(&self.dirs, Tool::LaravelCli, None)
        }

        fn no_scratch(&self) {
            assert!(!scratch_dir(&self.dirs).exists());
        }
    }

    #[test]
    fn extract_finds_only_the_exact_member() {
        let member = host_member();
        let archive = tar_xz(&[
            ("laravel", b"root decoy"),
            ("laravel-cli-aarch64-apple-darwin/LICENSE.md", b"license"),
            (member.as_str(), b"the binary"),
        ]);
        assert_eq!(
            extract_file_from_tar_xz(&archive, &member, "a").unwrap(),
            b"the binary"
        );
        let missing = tar_xz(&[("laravel", b"root decoy")]);
        assert!(extract_file_from_tar_xz(&missing, &member, "a").is_err());
        assert!(extract_file_from_tar_xz(b"not xz", &member, "a").is_err());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_places_the_binary_and_writes_the_marker() {
        let t = Install::new();
        t.run(&Served::good(GOOD_SCRIPT)).await.unwrap();
        assert!(bin_path(&t.dirs).is_file());
        assert_eq!(t.marker().as_deref(), Some("0.5.0"));
        t.no_scratch();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_fails_closed_on_any_bad_or_missing_checksum() {
        let cases = [
            ("wrong sums entry", Sha::Wrong, Sha::Real, true),
            ("missing sums entry", Sha::Missing, Sha::Real, false),
            ("wrong digest", Sha::Real, Sha::Wrong, true),
            ("missing digest", Sha::Real, Sha::Missing, false),
        ];
        for (label, sums, digest, mismatch) in cases {
            let t = Install::new();
            let served = Served {
                sums,
                digest,
                ..Served::good(GOOD_SCRIPT)
            };
            let err = t.run(&served).await.unwrap_err();
            if mismatch {
                assert!(
                    matches!(err, ToolError::Sha256Mismatch(_)),
                    "{label}: {err}"
                );
            } else {
                assert!(matches!(err, ToolError::Download(_)), "{label}: {err}");
            }
            assert!(!bin_path(&t.dirs).exists(), "{label}");
            assert_eq!(t.marker(), None, "{label}");
            t.no_scratch();
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_rejects_an_archive_without_the_member() {
        let t = Install::new();
        let served = Served {
            archive: tar_xz(&[("laravel", GOOD_SCRIPT.as_bytes())]),
            sums: Sha::Real,
            digest: Sha::Real,
        };
        let err = t.run(&served).await.unwrap_err();
        assert!(matches!(err, ToolError::Unpack(_)), "{err}");
        assert!(!bin_path(&t.dirs).exists());
        t.no_scratch();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failed_probe_leaves_the_existing_install_intact() {
        let t = Install::new();
        t.run(&Served::good(GOOD_SCRIPT)).await.unwrap();
        let before = std::fs::read(bin_path(&t.dirs)).unwrap();
        for bad in [
            "#!/bin/sh\necho 'something else'\necho broken >&2\n",
            "#!/bin/sh\necho 'Laravel CLI 0.4.2'\n",
        ] {
            let err = t.run(&Served::good(bad)).await.unwrap_err();
            assert!(
                err.to_string().contains("--version check") || err.to_string().contains("0.4.2"),
                "{err}"
            );
            assert_eq!(std::fs::read(bin_path(&t.dirs)).unwrap(), before);
            assert_eq!(t.marker().as_deref(), Some("0.5.0"));
            t.no_scratch();
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_clears_a_stale_scratch_dir() {
        let t = Install::new();
        let scratch = scratch_dir(&t.dirs);
        std::fs::create_dir_all(&scratch).unwrap();
        std::fs::write(scratch.join("junk"), "left over").unwrap();
        t.run(&Served::good(GOOD_SCRIPT)).await.unwrap();
        assert!(bin_path(&t.dirs).is_file());
        t.no_scratch();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_removes_the_legacy_cache_and_reinstalls_in_place() {
        let t = Install::new();
        let legacy = legacy_dir(&t.dirs).join("0.3.0");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join("laravel"), "old").unwrap();
        t.run(&Served::good(GOOD_SCRIPT)).await.unwrap();
        assert!(!legacy_dir(&t.dirs).exists());
        let second = "#!/bin/sh\necho 'Laravel CLI 0.5.0'\necho again >/dev/null\n";
        t.run(&Served::good(second)).await.unwrap();
        assert_eq!(std::fs::read_to_string(bin_path(&t.dirs)).unwrap(), second);
        assert_eq!(t.marker().as_deref(), Some("0.5.0"));
    }

    #[test]
    fn adopt_legacy_moves_the_cached_cli_into_the_tool_dir() {
        let t = Install::new();
        assert!(!adopt_legacy(&t.dirs));
        let legacy = legacy_dir(&t.dirs).join("0.3.0");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join(BIN_NAME), "old").unwrap();
        assert!(adopt_legacy(&t.dirs));
        assert_eq!(std::fs::read_to_string(bin_path(&t.dirs)).unwrap(), "old");
        assert_eq!(t.marker().as_deref(), Some("0.3.0"));
        assert!(!legacy_dir(&t.dirs).exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn installed_version_probes_the_binary() {
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join("laravel");
        write_executable(
            tmp.path(),
            "laravel",
            b"#!/bin/sh\necho 'Laravel CLI 0.4.2'\n",
        )
        .unwrap();
        let plan = yerd_core::network::ChildEnvPlan::default();
        assert_eq!(
            installed_version(&bin, &plan).await.as_deref(),
            Some("0.4.2")
        );
        write_executable(tmp.path(), "laravel", b"#!/bin/sh\nexit 1\n").unwrap();
        assert_eq!(installed_version(&bin, &plan).await, None);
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
        let status = crate::create_site::spawn_retrying_busy(&mut cmd)
            .await
            .unwrap()
            .wait()
            .await
            .unwrap();
        assert!(status.success());
        closer.await.unwrap();
    }
}
