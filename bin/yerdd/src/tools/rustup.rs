//! rustup - the Rust toolchain installer.
//!
//! Unlike the other tools, rustup is detected rather than marker-tracked: it
//! counts as installed whenever a `rustup` is found in `~/.cargo/bin` or on the
//! user's login-shell `PATH`, whoever installed it. When it is missing, Yerd
//! downloads the official `rustup-init` for the host, checks it against the
//! published `.sha256`, and runs it non-interactively. That installs into the
//! standard `~/.cargo` and `~/.rustup` and edits shell profiles the way a normal
//! rustup install does. When a usable rustup is already there, installing it
//! again instead runs `rustup update stable --no-self-update`, so the stable
//! toolchain is brought up to date on request. That update never changes the
//! default toolchain; only `rustup-init`, run over a rustup with no usable
//! default, sets it to stable. Yerd never updates rustup itself, never updates
//! on its own, and never uninstalls it. The latest stable Rust is read from the
//! channel manifest `rustup update` itself uses, for the notify-only update poll.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use yerd_core::Language;
use yerd_i18n::tr;
use yerd_ipc::{ToolComponent, ToolStatus};
use yerd_php::{current_os_arch, Arch, Downloader, Os};
use yerd_platform::PlatformDirs;

use super::{
    drain, external, note, set_mode_755, sha_for_asset, verify_sha256, ProgressTx, Tool, ToolError,
};

/// Where the official `rustup-init` builds are published, one dir per target.
const DIST_BASE: &str = "https://static.rust-lang.org/rustup/dist";

/// The installer's file name, both on the server and in the scratch dir.
const INIT_NAME: &str = "rustup-init";

/// Non-interactive install of the stable toolchain with the default profile.
/// `--no-modify-path` is deliberately absent so terminals pick up `~/.cargo/bin`.
const INIT_ARGS: [&str; 5] = [
    "-y",
    "--default-toolchain",
    "stable",
    "--profile",
    "default",
];

/// Brings the stable toolchain up to date without touching rustup itself,
/// which package-manager builds refuse to self-update anyway.
const UPDATE_ARGS: [&str; 3] = ["update", "stable", "--no-self-update"];

/// The stable channel manifest `rustup update stable` installs from, so the
/// version read from it is always one an update can actually install.
pub(crate) const CHANNEL_URL: &str = "https://static.rust-lang.org/dist/channel-rust-stable.toml";

/// rustup-init downloads a whole toolchain, so a slow link needs a long budget.
const INSTALL_TIMEOUT: Duration = Duration::from_secs(30 * 60);

/// Budget for each `--version` probe.
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

/// The rustup target triple of the official `rustup-init` for a host. Linux
/// assumes glibc, like every other managed tool.
fn host_target(os: Os, arch: Arch) -> &'static str {
    match (os, arch) {
        (Os::Macos, Arch::Aarch64) => "aarch64-apple-darwin",
        (Os::Macos, Arch::X86_64) => "x86_64-apple-darwin",
        (Os::Linux, Arch::X86_64) => "x86_64-unknown-linux-gnu",
        (Os::Linux, Arch::Aarch64) => "aarch64-unknown-linux-gnu",
    }
}

/// The user's home directory from a non-empty `$HOME`, else `None`.
pub(crate) fn user_home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
}

/// `home/.cargo/bin`, where rustup puts `rustup`, `cargo` and `rustc`.
pub(crate) fn cargo_bin_dir(home: &Path) -> PathBuf {
    home.join(".cargo").join("bin")
}

/// The user's `~/.cargo/bin` when it exists, for child `PATH`s.
pub(crate) fn cargo_bin_if_present() -> Option<PathBuf> {
    user_home()
        .map(|h| cargo_bin_dir(&h))
        .filter(|d| d.is_dir())
}

/// The version token from `<program> --version` output: the second
/// whitespace-separated token of the first line whose first token is `program`
/// (`cargo 1.96.0 (30a34c682 2026-05-25)` gives `1.96.0`).
pub(crate) fn parse_version(output: &str, program: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let mut tokens = line.split_whitespace();
        if tokens.next()? != program {
            return None;
        }
        tokens.next().map(str::to_owned)
    })
}

/// The versions read from a detected rustup and its sibling `cargo`/`rustc`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RustupVersions {
    /// `rustup --version`.
    pub rustup: Option<String>,
    /// `cargo --version`.
    pub cargo: Option<String>,
    /// `rustc --version`.
    pub rustc: Option<String>,
    /// The default toolchain name from `rustup default`, such as
    /// `stable-aarch64-apple-darwin` or `1.85.0-x86_64-unknown-linux-gnu`.
    pub default_toolchain: Option<String>,
}

impl RustupVersions {
    /// Whether this rustup has a working default toolchain (its `cargo`
    /// answers). A rustup without one, such as what a failed or cancelled
    /// install leaves behind, is not usable, so Yerd offers the install again.
    pub(crate) fn is_usable(&self) -> bool {
        self.cargo.is_some()
    }

    /// Whether the default toolchain is known and is not a stable channel
    /// (see [`pinned_toolchain`]). `rustup update stable` never moves such a
    /// default, so its update can't be cleared by updating.
    pub(crate) fn pins_non_stable(&self) -> bool {
        self.default_toolchain
            .as_deref()
            .is_some_and(pinned_toolchain)
    }
}

/// Whether `toolchain` is a default that `rustup update stable` won't move:
/// anything that isn't a stable channel (`1.85.0-...`, `nightly-...`). Any
/// `stable-<host>` counts as stable, because rustup resolves `stable` against
/// its own default host, which may differ from the daemon's architecture.
pub(crate) fn pinned_toolchain(toolchain: &str) -> bool {
    !toolchain.starts_with("stable")
}

/// The toolchain name from `rustup default` output: the first token of the
/// first line marked `(default)` (`stable-aarch64-apple-darwin (default)`
/// gives `stable-aarch64-apple-darwin`).
pub(crate) fn parse_default_toolchain(output: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let mut tokens = line.split_whitespace();
        let name = tokens.next()?;
        (tokens.next()? == "(default)").then(|| name.to_owned())
    })
}

/// Mark the `rustup` entry of `tools` installed with its versions when `found`
/// is a usable rustup (see [`RustupVersions::is_usable`]). Nothing changes
/// otherwise, and other entries are never touched.
pub(crate) fn apply_detection(tools: &mut [ToolStatus], found: Option<&RustupVersions>) {
    let Some(found) = found.filter(|v| v.is_usable()) else {
        return;
    };
    for t in tools.iter_mut().filter(|t| t.id == Tool::Rustup.id()) {
        t.installed = true;
        t.version = found
            .rustup
            .clone()
            .or_else(|| Some("installed".to_owned()));
        t.components = vec![
            ToolComponent {
                name: "cargo".to_owned(),
                version: found.cargo.clone(),
            },
            ToolComponent {
                name: "rustc".to_owned(),
                version: found.rustc.clone(),
            },
        ];
        t.default_toolchain = found
            .pins_non_stable()
            .then(|| found.default_toolchain.clone())
            .flatten();
    }
}

/// The `PATH` for `rustup-init`: the login-shell entries first, so its
/// profile detection sees the user's shells, then the inherited ones.
fn child_path(login: Option<&[PathBuf]>, inherited: Option<&OsStr>) -> Option<OsString> {
    let entries: Vec<PathBuf> = login
        .unwrap_or_default()
        .iter()
        .cloned()
        .chain(inherited.into_iter().flat_map(std::env::split_paths))
        .collect();
    if entries.is_empty() {
        return None;
    }
    std::env::join_paths(entries).ok()
}

/// Find an existing `rustup`: `home/.cargo/bin` first, then `user_path`.
/// Hits in `data_bin` or under `data_root` are ignored, as for other tools.
pub(crate) fn locate(
    home: Option<&Path>,
    user_path: Option<&[PathBuf]>,
    data_bin: &Path,
    data_root: &Path,
) -> Option<PathBuf> {
    let cargo: Vec<PathBuf> = home.map(cargo_bin_dir).into_iter().collect();
    external::find_in_path(&cargo, "rustup", data_bin, data_root).or_else(|| {
        user_path.and_then(|dirs| external::find_in_path(dirs, "rustup", data_bin, data_root))
    })
}

/// Read the versions of a located `rustup` and of the `cargo`/`rustc` beside
/// it, concurrently. Each probe runs from `/` with `RUSTUP_AUTO_INSTALL=0`, so
/// it reports the default toolchain and never triggers a download. Any
/// failure, such as no default toolchain, gives `None` for that command.
pub(crate) async fn probe(rustup: &Path, home: Option<&Path>) -> RustupVersions {
    let standard = in_standard_location(rustup, home);
    let sibling = |name: &str| {
        rustup
            .parent()
            .map(|dir| dir.join(name))
            .filter(|p| p.is_file())
    };
    let (version, cargo, rustc, default) = tokio::join!(
        probe_one(Some(rustup.to_path_buf()), "rustup", standard),
        probe_one(sibling("cargo"), "cargo", standard),
        probe_one(sibling("rustc"), "rustc", standard),
        run_probe(Some(rustup.to_path_buf()), "default", standard),
    );
    RustupVersions {
        rustup: version,
        cargo,
        rustc,
        default_toolchain: default.as_deref().and_then(parse_default_toolchain),
    }
}

/// Whether `rustup` is the standard install in `home/.cargo/bin`, the layout
/// [`install`] creates. Such a rustup is probed without the daemon's own
/// `CARGO_HOME`/`RUSTUP_HOME`, exactly as the installer runs, so a stray value
/// can't hide a toolchain Yerd just installed.
fn in_standard_location(rustup: &Path, home: Option<&Path>) -> bool {
    home.is_some_and(|h| rustup.parent() == Some(cargo_bin_dir(h).as_path()))
}

/// Runs `<bin> --version` from `/` and parses its version.
async fn probe_one(bin: Option<PathBuf>, program: &str, standard: bool) -> Option<String> {
    let out = run_probe(bin, "--version", standard).await?;
    parse_version(&out, program)
}

/// Runs `<bin> <arg>` from `/`, where no `rust-toolchain.toml` can override
/// the default toolchain, and returns its stdout on success.
async fn run_probe(bin: Option<PathBuf>, arg: &str, standard: bool) -> Option<String> {
    let mut cmd = tokio::process::Command::new(bin?);
    if standard {
        cmd.env_remove("CARGO_HOME").env_remove("RUSTUP_HOME");
    }
    cmd.arg(arg)
        .current_dir("/")
        .env("RUSTUP_AUTO_INSTALL", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let out = tokio::time::timeout(PROBE_TIMEOUT, cmd.output())
        .await
        .ok()?
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// What installing rustup does on this machine.
#[derive(Debug, PartialEq, Eq)]
enum RustupAction {
    /// No usable rustup: run `rustup-init`.
    Init,
    /// A usable rustup at this path: update its stable toolchain.
    Update(PathBuf),
}

/// [`RustupAction::Update`] for a usable rustup, else [`RustupAction::Init`].
/// A rustup without a default toolchain has no working `cargo`, so it is not
/// usable and `rustup-init` (with `--default-toolchain stable`) sets one up.
fn action_for(found: Option<(PathBuf, RustupVersions)>) -> RustupAction {
    match found {
        Some((rustup, versions)) if versions.is_usable() => RustupAction::Update(rustup),
        _ => RustupAction::Init,
    }
}

/// Install rustup with the official `rustup-init` for this host, into the
/// standard `~/.cargo` and `~/.rustup`, or update the stable toolchain of a
/// usable rustup already on this machine. `proxy_env` is applied to the child.
pub async fn install(
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
    proxy_env: &yerd_core::network::ChildEnvPlan,
    lang: Language,
    progress: Option<&ProgressTx>,
) -> Result<(), ToolError> {
    let (os, arch) = current_os_arch().map_err(|_| ToolError::UnsupportedHost("rustup"))?;
    let home =
        user_home().ok_or_else(|| ToolError::Io(tr!(lang, "daemon-tools-rustup-no-home")))?;
    let login = external::resolve_user_path().await;
    install_in(
        host_target(os, arch),
        &home,
        login.as_deref(),
        dirs,
        dl,
        proxy_env,
        lang,
        progress,
    )
    .await
}

/// Injectable core of [`install`] once `home` and the login-shell `PATH` are
/// known: locate and probe an existing rustup, then update or install.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn install_in(
    target: &str,
    home: &Path,
    login: Option<&[PathBuf]>,
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
    proxy_env: &yerd_core::network::ChildEnvPlan,
    lang: Language,
    progress: Option<&ProgressTx>,
) -> Result<(), ToolError> {
    let data_bin = super::bin_dir(dirs);
    let found = match locate(Some(home), login, &data_bin, &dirs.data) {
        Some(rustup) => {
            let versions = probe(&rustup, Some(home)).await;
            Some((rustup, versions))
        }
        None => None,
    };
    match action_for(found) {
        RustupAction::Update(rustup) => {
            update_toolchain(&rustup, Some(home), proxy_env, lang, progress).await
        }
        RustupAction::Init => {
            let path_env = child_path(login, std::env::var_os("PATH").as_deref());
            install_with(
                target,
                home,
                path_env.as_deref(),
                dirs,
                dl,
                proxy_env,
                lang,
                progress,
            )
            .await
        }
    }
}

/// Run `rustup update stable --no-self-update` with `rustup`, from `/` so no
/// `rust-toolchain.toml` applies. Never runs `rustup default`, so a pinned or
/// nightly default stays as the user set it.
pub(crate) async fn update_toolchain(
    rustup: &Path,
    home: Option<&Path>,
    proxy_env: &yerd_core::network::ChildEnvPlan,
    lang: Language,
    progress: Option<&ProgressTx>,
) -> Result<(), ToolError> {
    note(
        progress,
        tr!(
            lang,
            "daemon-tools-rustup-updating",
            rustup = rustup.display().to_string()
        ),
    );
    let mut cmd = tokio::process::Command::new(rustup);
    if in_standard_location(rustup, home) {
        cmd.env_remove("CARGO_HOME").env_remove("RUSTUP_HOME");
    }
    cmd.args(UPDATE_ARGS)
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    crate::network::apply_plan(&mut cmd, proxy_env);
    run_streamed(cmd, "rustup update", progress).await
}

/// Whether a rustup is on this machine, in `~/.cargo/bin` or on the login-shell
/// `PATH` (resolved only when `~/.cargo/bin` has none). Spawns no probes.
pub(crate) async fn present(dirs: &PlatformDirs) -> bool {
    let data_bin = super::bin_dir(dirs);
    let home = user_home();
    if locate(home.as_deref(), None, &data_bin, &dirs.data).is_some() {
        return true;
    }
    let user_path = external::resolve_user_path().await;
    locate(None, user_path.as_deref(), &data_bin, &dirs.data).is_some()
}

/// The stable Rust version in a channel manifest: the first `version` of its
/// `[pkg.rust]` table (`"1.100.1 (20ddd0171 2026-11-25)"` gives `1.100.1`).
/// A line scan, since only this one value is needed from a large file.
pub(crate) fn stable_version(manifest: &str) -> Option<String> {
    let mut lines = manifest.lines().map(str::trim);
    lines.find(|line| *line == "[pkg.rust]")?;
    let (_, value) = lines
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == "version")?;
    let version = value.trim().trim_matches('"').split_whitespace().next()?;
    yerd_update::parse_tag(version).map(|_| version.to_owned())
}

/// The latest stable Rust, from [`CHANNEL_URL`], for the update poll.
pub(crate) async fn latest(dl: &dyn Downloader) -> Result<String, ToolError> {
    let bytes = dl
        .download(CHANNEL_URL)
        .await
        .map_err(|e| ToolError::Download(format!("rust channel manifest: {e}")))?;
    stable_version(&String::from_utf8_lossy(&bytes))
        .ok_or_else(|| ToolError::Download("rust channel manifest: no stable version".to_owned()))
}

/// Injectable core of [`install`]. The scratch dir `{cache}/rustup-init` is
/// reset first (clearing what a cancelled run left) and always removed after.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn install_with(
    target: &str,
    home: &Path,
    path_env: Option<&OsStr>,
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
    proxy_env: &yerd_core::network::ChildEnvPlan,
    lang: Language,
    progress: Option<&ProgressTx>,
) -> Result<(), ToolError> {
    let scratch = dirs.cache.join(INIT_NAME);
    reset_dir(&scratch)?;
    let result = download_and_run(
        target, home, path_env, &scratch, dl, proxy_env, lang, progress,
    )
    .await;
    let _ = std::fs::remove_dir_all(&scratch);
    result?;
    let rustup = cargo_bin_dir(home).join("rustup");
    if rustup.is_file() {
        Ok(())
    } else {
        Err(ToolError::Io(tr!(
            lang,
            "daemon-tools-rustup-init-missing",
            path = rustup.display().to_string()
        )))
    }
}

fn reset_dir(dir: &Path) -> Result<(), ToolError> {
    match std::fs::remove_dir_all(dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(ToolError::Io(format!("{}: {e}", dir.display()))),
    }
    std::fs::create_dir_all(dir).map_err(|e| ToolError::Io(format!("{}: {e}", dir.display())))
}

#[allow(clippy::too_many_arguments)]
async fn download_and_run(
    target: &str,
    home: &Path,
    path_env: Option<&OsStr>,
    scratch: &Path,
    dl: &dyn Downloader,
    proxy_env: &yerd_core::network::ChildEnvPlan,
    lang: Language,
    progress: Option<&ProgressTx>,
) -> Result<(), ToolError> {
    note(progress, tr!(lang, "daemon-tools-rustup-downloading-init"));
    let url = format!("{DIST_BASE}/{target}/{INIT_NAME}");
    let sums = dl
        .download(&format!("{url}.sha256"))
        .await
        .map_err(|e| ToolError::Download(format!("{INIT_NAME}.sha256: {e}")))?;
    let init = crate::download::fetch(dl, scratch, &url, &crate::download::no_progress)
        .await
        .map_err(|e| ToolError::Download(format!("{INIT_NAME}: {e}")))?;

    note(progress, tr!(lang, "daemon-tools-rustup-verifying"));
    let want = sha_for_asset(&String::from_utf8_lossy(&sums), "./rustup-init")
        .ok_or_else(|| ToolError::Sha256Mismatch("no checksum for rustup-init".to_owned()))?;
    super::go::off_executor(|| verify_sha256(&init, &want, INIT_NAME))?;
    let exe = scratch.join(INIT_NAME);
    init.persist(&exe)
        .map_err(|e| ToolError::Io(format!("{}: {e}", exe.display())))?;
    set_mode_755(&exe)?;

    note(progress, tr!(lang, "daemon-tools-rustup-running-init"));
    let mut cmd = tokio::process::Command::new(scratch.join(INIT_NAME));
    cmd.args(INIT_ARGS)
        .current_dir(home)
        .env("HOME", home)
        .env_remove("CARGO_HOME")
        .env_remove("RUSTUP_HOME")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    if let Some(path) = path_env {
        cmd.env("PATH", path);
    }
    crate::network::apply_plan(&mut cmd, proxy_env);
    run_streamed(cmd, INIT_NAME, progress).await
}

/// Spawn `cmd` (stdout and stderr piped), stream its output into `progress`,
/// and wait up to [`INSTALL_TIMEOUT`] for a successful exit. `label` names the
/// command in errors. The spawn retries Linux `ETXTBSY`, since `rustup-init`
/// runs straight after it is written.
async fn run_streamed(
    mut cmd: tokio::process::Command,
    label: &str,
    progress: Option<&ProgressTx>,
) -> Result<(), ToolError> {
    let mut child = crate::create_site::spawn_retrying_busy(&mut cmd)
        .await
        .map_err(|e| ToolError::Io(format!("spawn {label}: {e}")))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let joined = tokio::time::timeout(INSTALL_TIMEOUT, async {
        tokio::join!(
            drain(stdout, progress.cloned()),
            drain(stderr, progress.cloned()),
            child.wait(),
        )
    })
    .await;
    let Ok(((), (), status)) = joined else {
        return Err(ToolError::Download(format!("{label} timed out")));
    };
    let status = status.map_err(|e| ToolError::Io(format!("await {label}: {e}")))?;
    if !status.success() {
        return Err(ToolError::Download(format!(
            "{label} failed (exit {status})"
        )));
    }
    Ok(())
}

/// A trimmed channel manifest: `[pkg.cargo]` comes first with its own
/// `version`, as in the real file.
#[cfg(test)]
pub(crate) const CHANNEL_FIXTURE: &str = r#"manifest-version = "2"
date = "2026-11-25"

[pkg.cargo]
version = "0.101.0 (30a34c682 2026-11-20)"

[pkg.cargo.target.aarch64-apple-darwin]
available = true

[pkg.rust]
version = "1.100.1 (20ddd0171 2026-11-25)"

[pkg.rust.target.aarch64-apple-darwin]
available = true

[pkg.rust-src]
version = "1.100.1 (20ddd0171 2026-11-25)"
"#;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn host_target_cases() {
        let cases = [
            (Os::Macos, Arch::Aarch64, "aarch64-apple-darwin"),
            (Os::Macos, Arch::X86_64, "x86_64-apple-darwin"),
            (Os::Linux, Arch::X86_64, "x86_64-unknown-linux-gnu"),
            (Os::Linux, Arch::Aarch64, "aarch64-unknown-linux-gnu"),
        ];
        for (os, arch, want) in cases {
            assert_eq!(host_target(os, arch), want, "{os:?} {arch:?}");
        }
    }

    #[test]
    fn parse_default_toolchain_cases() {
        let cases = [
            (
                "stable-aarch64-apple-darwin (default)\n",
                Some("stable-aarch64-apple-darwin"),
            ),
            (
                "1.85.0-x86_64-unknown-linux-gnu (default)\n",
                Some("1.85.0-x86_64-unknown-linux-gnu"),
            ),
            (
                "info: syncing channel updates\nnightly-aarch64-apple-darwin (default)\n",
                Some("nightly-aarch64-apple-darwin"),
            ),
            ("rustup 1.29.0 (28d1352db 2026-03-05)\n", None),
            ("no default toolchain is configured\n", None),
            ("", None),
        ];
        for (output, want) in cases {
            assert_eq!(
                parse_default_toolchain(output).as_deref(),
                want,
                "{output:?}"
            );
        }
    }

    #[test]
    fn pinned_toolchain_cases() {
        let cases = [
            ("stable", false),
            ("stable-aarch64-apple-darwin", false),
            ("stable-x86_64-apple-darwin", false),
            ("stable-x86_64-unknown-linux-gnu", false),
            ("1.85.0-aarch64-apple-darwin", true),
            ("nightly-x86_64-unknown-linux-gnu", true),
            ("beta", true),
        ];
        for (toolchain, want) in cases {
            assert_eq!(pinned_toolchain(toolchain), want, "{toolchain}");
        }
    }

    #[test]
    fn pins_non_stable_cases() {
        let cases = [
            (Some("stable-aarch64-apple-darwin"), false),
            (Some("stable-x86_64-apple-darwin"), false),
            (Some("stable"), false),
            (Some("1.85.0-aarch64-apple-darwin"), true),
            (Some("nightly-aarch64-apple-darwin"), true),
            (None, false),
        ];
        for (default, want) in cases {
            let v = RustupVersions {
                default_toolchain: default.map(str::to_owned),
                ..RustupVersions::default()
            };
            assert_eq!(v.pins_non_stable(), want, "{default:?}");
        }
    }

    #[test]
    fn parse_version_cases() {
        let cases: &[(&str, &str, Option<&str>)] = &[
            (
                "rustup 1.29.0 (28d1352db 2026-03-05)\n",
                "rustup",
                Some("1.29.0"),
            ),
            (
                "cargo 1.96.0 (30a34c682 2026-05-25)\n",
                "cargo",
                Some("1.96.0"),
            ),
            (
                "rustc 1.96.0 (ac68faa20 2026-05-25)\n",
                "rustc",
                Some("1.96.0"),
            ),
            (
                "info: banner\nrustc 1.99.0-nightly (abc 2026-06-01)\n",
                "rustc",
                Some("1.99.0-nightly"),
            ),
            ("", "cargo", None),
            ("garbage output\n", "cargo", None),
            ("cargo\n", "cargo", None),
            ("rustc 1.96.0\n", "cargo", None),
        ];
        for (output, program, want) in cases {
            assert_eq!(
                parse_version(output, program).as_deref(),
                *want,
                "{output:?}"
            );
        }
    }

    fn entry(id: &str) -> ToolStatus {
        ToolStatus {
            id: id.to_owned(),
            display_name: id.to_owned(),
            installed: false,
            version: None,
            binaries: vec![id.to_owned()],
            external: false,
            external_path: None,
            update_available: None,
            components: Vec::new(),
            external_version: None,
            web_tool: None,
            default_toolchain: None,
        }
    }

    fn component(name: &str, version: Option<&str>) -> ToolComponent {
        ToolComponent {
            name: name.to_owned(),
            version: version.map(str::to_owned),
        }
    }

    type DetectionCase<'a> = (
        Option<&'a RustupVersions>,
        bool,
        Option<&'static str>,
        Vec<ToolComponent>,
    );

    type ChildPathCase<'a> = (
        Option<&'a [PathBuf]>,
        Option<&'static str>,
        Option<&'static str>,
    );

    #[test]
    fn apply_detection_cases() {
        let all = RustupVersions {
            rustup: Some("1.29.0".into()),
            cargo: Some("1.96.0".into()),
            rustc: Some("1.96.0".into()),
            default_toolchain: Some("1.85.0-aarch64-apple-darwin".into()),
        };
        let none = RustupVersions::default();
        let cargo_only = RustupVersions {
            rustup: None,
            cargo: Some("1.96.0".into()),
            rustc: None,
            default_toolchain: None,
        };
        let no_toolchain = RustupVersions {
            rustup: Some("1.29.0".into()),
            cargo: None,
            rustc: None,
            default_toolchain: None,
        };
        let cases: &[DetectionCase] = &[
            (
                Some(&all),
                true,
                Some("1.29.0"),
                vec![
                    component("cargo", Some("1.96.0")),
                    component("rustc", Some("1.96.0")),
                ],
            ),
            (
                Some(&cargo_only),
                true,
                Some("installed"),
                vec![component("cargo", Some("1.96.0")), component("rustc", None)],
            ),
            (Some(&no_toolchain), false, None, Vec::new()),
            (Some(&none), false, None, Vec::new()),
            (None, false, None, Vec::new()),
        ];
        for (found, installed, version, components) in cases {
            let mut tools = vec![entry("composer"), entry("rustup")];
            apply_detection(&mut tools, *found);
            assert_eq!(tools[0], entry("composer"), "{found:?}");
            assert_eq!(tools[1].installed, *installed, "{found:?}");
            assert_eq!(tools[1].version.as_deref(), *version, "{found:?}");
            assert_eq!(&tools[1].components, components, "{found:?}");
        }
        let host_stable = RustupVersions {
            default_toolchain: Some(format!("stable-{}-apple-darwin", std::env::consts::ARCH)),
            ..all.clone()
        };
        let defaults: [(Option<&RustupVersions>, Option<&str>); 5] = [
            (Some(&all), Some("1.85.0-aarch64-apple-darwin")),
            (Some(&host_stable), None),
            (Some(&cargo_only), None),
            (Some(&no_toolchain), None),
            (None, None),
        ];
        for (found, want) in defaults {
            let mut tools = vec![entry("composer"), entry("rustup")];
            apply_detection(&mut tools, found);
            assert_eq!(tools[1].default_toolchain.as_deref(), want, "{found:?}");
            assert_eq!(tools[0].default_toolchain, None, "{found:?}");
        }
    }

    #[test]
    fn child_path_cases() {
        let login = vec![PathBuf::from("/login/a"), PathBuf::from("/login/b")];
        let cases: &[ChildPathCase] = &[
            (
                Some(&login),
                Some("/usr/bin:/bin"),
                Some("/login/a:/login/b:/usr/bin:/bin"),
            ),
            (Some(&login), None, Some("/login/a:/login/b")),
            (None, Some("/usr/bin"), Some("/usr/bin")),
            (None, None, None),
        ];
        for (login, inherited, want) in cases {
            let got = child_path(*login, inherited.map(OsStr::new));
            assert_eq!(
                got.as_deref(),
                want.map(OsStr::new),
                "{login:?} {inherited:?}"
            );
        }
    }

    #[test]
    fn in_standard_location_cases() {
        let home = Path::new("/home/u");
        let cases: &[(&str, Option<&Path>, bool)] = &[
            ("/home/u/.cargo/bin/rustup", Some(home), true),
            ("/usr/bin/rustup", Some(home), false),
            ("/home/u/.cargo/bin/sub/rustup", Some(home), false),
            ("/home/u/.cargo/bin/rustup", None, false),
        ];
        for (rustup, home, want) in cases {
            assert_eq!(
                in_standard_location(Path::new(rustup), *home),
                *want,
                "{rustup}"
            );
        }
    }

    #[test]
    fn sha_for_asset_reads_the_published_checksum_format() {
        let hex = "c".repeat(64);
        let body = format!("{hex} *./rustup-init\n");
        assert_eq!(
            sha_for_asset(&body, "./rustup-init").as_deref(),
            Some(hex.as_str())
        );
    }

    #[cfg(unix)]
    fn executable(path: &Path, body: &str) {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn locate_cases() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let login = tmp.path().join("login");
        let data = tmp.path().join("data");
        let data_bin = data.join("bin");
        executable(&login.join("rustup"), "#!/bin/sh\n");
        let user_path = vec![login.clone()];

        assert_eq!(
            locate(Some(&home), Some(&user_path), &data_bin, &data),
            Some(login.join("rustup"))
        );

        let cargo_rustup = cargo_bin_dir(&home).join("rustup");
        std::fs::create_dir_all(cargo_bin_dir(&home)).unwrap();
        std::fs::write(&cargo_rustup, "not executable").unwrap();
        assert_eq!(
            locate(Some(&home), Some(&user_path), &data_bin, &data),
            Some(login.join("rustup"))
        );
        assert_eq!(locate(Some(&home), None, &data_bin, &data), None);

        executable(&cargo_rustup, "#!/bin/sh\n");
        assert_eq!(
            locate(Some(&home), Some(&user_path), &data_bin, &data),
            Some(cargo_rustup)
        );

        let managed = data.join("tools").join("bin");
        executable(&managed.join("rustup"), "#!/bin/sh\n");
        assert_eq!(locate(None, Some(&[managed]), &data_bin, &data), None);
        assert_eq!(locate(None, None, &data_bin, &data), None);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn probe_cases() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let bin = cargo_bin_dir(&home);
        executable(
            &bin.join("rustup"),
            "#!/bin/sh\necho 'rustup 1.29.0 (28d1352db 2026-03-05)'\n",
        );
        executable(
            &bin.join("cargo"),
            "#!/bin/sh\necho 'cargo 1.96.0 (30a34c682 2026-05-25)'\n",
        );
        executable(
            &bin.join("rustc"),
            "#!/bin/sh\necho 'rustc 1.96.0 (ac68faa20 2026-05-25)'\n",
        );
        assert_eq!(
            probe(&bin.join("rustup"), Some(&home)).await,
            RustupVersions {
                rustup: Some("1.29.0".into()),
                cargo: Some("1.96.0".into()),
                rustc: Some("1.96.0".into()),
                default_toolchain: None,
            }
        );

        executable(
            &bin.join("cargo"),
            "#!/bin/sh\necho 'cargo 1.96.0 (30a34c682 2026-05-25)'\nexit 1\n",
        );
        std::fs::remove_file(bin.join("rustc")).unwrap();
        assert_eq!(
            probe(&bin.join("rustup"), None).await,
            RustupVersions {
                rustup: Some("1.29.0".into()),
                cargo: None,
                rustc: None,
                default_toolchain: None,
            }
        );
    }

    #[cfg(unix)]
    const FAKE_INIT: &str = r#"#!/bin/sh
echo "$@" > "$HOME/args"
echo "${https_proxy-unset}" > "$HOME/proxy"
echo "${CARGO_HOME-unset}" > "$HOME/cargo_home"
echo "$PATH" > "$HOME/path"
echo "installing stable toolchain"
mkdir -p "$HOME/.cargo/bin"
printf '#!/bin/sh\n' > "$HOME/.cargo/bin/rustup"
"#;

    #[cfg(unix)]
    struct InstallRun {
        result: Result<(), ToolError>,
        home: PathBuf,
        scratch: PathBuf,
        lines: Vec<String>,
        path_env: String,
    }

    #[cfg(unix)]
    async fn run_install(script: &str, sums: Option<String>) -> (tempfile::TempDir, InstallRun) {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = crate::test_support::dirs_in(tmp.path());
        let home = tmp.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let scratch = dirs.cache.join(INIT_NAME);
        std::fs::create_dir_all(&scratch).unwrap();
        std::fs::write(scratch.join("junk"), "left over").unwrap();
        let url = format!("{DIST_BASE}/x86_64-unknown-linux-gnu/{INIT_NAME}");
        let sums = sums.unwrap_or_else(|| {
            format!(
                "{} *./rustup-init\n",
                crate::ext_install::sha256_hex(script.as_bytes())
            )
        });
        let dl = crate::test_support::UrlDl::default()
            .with(&url, script)
            .with(&format!("{url}.sha256"), &sums);
        let proxy_env = yerd_core::network::ChildEnvPlan {
            set: vec![(
                "https_proxy".to_owned(),
                "http://proxy.test:3128".to_owned(),
            )],
            remove: Vec::new(),
        };
        let path_env = format!("{}:/usr/bin:/bin", tmp.path().join("login").display());
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let result = install_with(
            "x86_64-unknown-linux-gnu",
            &home,
            Some(OsStr::new(&path_env)),
            &dirs,
            &dl,
            &proxy_env,
            yerd_core::Language::En,
            Some(&tx),
        )
        .await;
        drop(tx);
        let mut lines = Vec::new();
        while let Some(line) = rx.recv().await {
            lines.push(line);
        }
        let run = InstallRun {
            result,
            home,
            scratch,
            lines,
            path_env,
        };
        (tmp, run)
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_with_runs_rustup_init_non_interactively() {
        let (_tmp, run) = run_install(FAKE_INIT, None).await;
        run.result.unwrap();
        let read = |name: &str| std::fs::read_to_string(run.home.join(name)).unwrap();
        assert_eq!(
            read("args").trim(),
            "-y --default-toolchain stable --profile default"
        );
        assert!(!read("args").contains("--no-modify-path"));
        assert_eq!(read("proxy").trim(), "http://proxy.test:3128");
        assert_eq!(read("cargo_home").trim(), "unset");
        assert_eq!(read("path").trim(), run.path_env);
        assert!(!run.scratch.exists());
        for want in [
            "Downloading rustup-init…",
            "Verifying…",
            "Running rustup-init (stable, default profile)…",
            "installing stable toolchain",
        ] {
            assert!(
                run.lines.iter().any(|l| l == want),
                "{want}: {:?}",
                run.lines
            );
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_with_failure_cases() {
        let wrong = format!("{} *./rustup-init\n", "0".repeat(64));
        let missing = format!("{} *./rustup-other\n", "0".repeat(64));
        let (_tmp, run) = run_install(FAKE_INIT, Some(wrong)).await;
        assert!(
            matches!(run.result, Err(ToolError::Sha256Mismatch(_))),
            "{:?}",
            run.result
        );
        assert!(!run.home.join("args").exists());

        let (_tmp, run) = run_install(FAKE_INIT, Some(missing)).await;
        assert!(
            matches!(run.result, Err(ToolError::Sha256Mismatch(_))),
            "{:?}",
            run.result
        );

        let (_tmp, run) = run_install("#!/bin/sh\necho boom >&2\nexit 1\n", None).await;
        assert!(
            matches!(run.result, Err(ToolError::Download(_))),
            "{:?}",
            run.result
        );
        assert!(!run.scratch.exists());
        assert!(run.lines.iter().any(|l| l == "boom"), "{:?}", run.lines);

        let (_tmp, run) = run_install("#!/bin/sh\nexit 0\n", None).await;
        assert!(
            matches!(run.result, Err(ToolError::Io(_))),
            "{:?}",
            run.result
        );
    }

    #[test]
    fn action_for_cases() {
        let rustup = PathBuf::from("/home/u/.cargo/bin/rustup");
        let versions = |cargo: Option<&str>, rustc: Option<&str>| RustupVersions {
            rustup: Some("1.29.0".into()),
            cargo: cargo.map(str::to_owned),
            rustc: rustc.map(str::to_owned),
            default_toolchain: None,
        };
        let cases = [
            (None, RustupAction::Init),
            (
                Some((rustup.clone(), versions(None, None))),
                RustupAction::Init,
            ),
            (
                Some((rustup.clone(), versions(Some("1.95.0"), Some("1.95.0")))),
                RustupAction::Update(rustup.clone()),
            ),
            (
                Some((rustup.clone(), versions(Some("1.95.0"), None))),
                RustupAction::Update(rustup.clone()),
            ),
        ];
        for (found, want) in cases {
            let label = format!("{found:?}");
            assert_eq!(action_for(found), want, "{label}");
        }
    }

    #[test]
    fn stable_version_cases() {
        let crlf = CHANNEL_FIXTURE.replace('\n', "\r\n");
        let cases: &[(&str, Option<&str>)] = &[
            (CHANNEL_FIXTURE, Some("1.100.1")),
            (&crlf, Some("1.100.1")),
            ("[pkg.cargo]\nversion = \"0.101.0\"\n", None),
            (
                "[pkg.rust]\navailable = true\n[pkg.rust-src]\nversion = \"1.100.1\"\n",
                None,
            ),
            ("[pkg.rust]\nversion = \"not a version\"\n", None),
            (
                "[pkg.rust-src]\nversion = \"1.100.1 (x 2026-11-25)\"\n",
                None,
            ),
            ("[pkg.rust]\nversion = \"1.100.1\"\n", Some("1.100.1")),
            ("", None),
        ];
        for (manifest, want) in cases {
            assert_eq!(stable_version(manifest).as_deref(), *want, "{manifest:?}");
        }
    }

    #[tokio::test]
    async fn latest_reads_the_channel() {
        let dl = crate::test_support::UrlDl::default().with(CHANNEL_URL, CHANNEL_FIXTURE);
        assert_eq!(latest(&dl).await.unwrap(), "1.100.1");
        assert!(matches!(
            latest(&crate::test_support::UrlDl::default()).await,
            Err(ToolError::Download(_))
        ));
    }

    /// A fake rustup that answers `--version` and records every other call
    /// (args, proxy, `CARGO_HOME` and working dir) under `log`.
    #[cfg(unix)]
    fn recording_rustup(log: &Path, exit: u8) -> String {
        let log = log.display();
        format!(
            "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo 'rustup 1.29.0 (28d1352db 2026-03-05)'; exit 0; fi\nif [ \"$1\" = \"default\" ]; then echo 'stable-x86_64-unknown-linux-gnu (default)'; exit 0; fi\necho \"$@\" >> '{log}/args'\necho \"${{https_proxy-unset}}\" > '{log}/proxy'\necho \"${{CARGO_HOME-unset}}\" > '{log}/cargo_home'\npwd > '{log}/pwd'\necho 'info: syncing channel updates for stable'\necho 'update note' >&2\nexit {exit}\n"
        )
    }

    #[cfg(unix)]
    fn proxy_plan() -> yerd_core::network::ChildEnvPlan {
        yerd_core::network::ChildEnvPlan {
            set: vec![(
                "https_proxy".to_owned(),
                "http://proxy.test:3128".to_owned(),
            )],
            remove: Vec::new(),
        }
    }

    #[cfg(unix)]
    async fn collect(mut rx: tokio::sync::mpsc::UnboundedReceiver<String>) -> Vec<String> {
        let mut lines = Vec::new();
        while let Some(line) = rx.recv().await {
            lines.push(line);
        }
        lines
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn update_toolchain_runs_rustup_update() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let log = tmp.path().join("log");
        std::fs::create_dir_all(&log).unwrap();
        let rustup = cargo_bin_dir(&home).join("rustup");
        executable(&rustup, &recording_rustup(&log, 0));
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        update_toolchain(
            &rustup,
            Some(&home),
            &proxy_plan(),
            yerd_core::Language::En,
            Some(&tx),
        )
        .await
        .unwrap();
        drop(tx);
        let lines = collect(rx).await;
        let read = |name: &str| std::fs::read_to_string(log.join(name)).unwrap();
        assert_eq!(read("args"), "update stable --no-self-update\n");
        assert_eq!(read("proxy").trim(), "http://proxy.test:3128");
        assert_eq!(read("cargo_home").trim(), "unset");
        assert_eq!(read("pwd").trim(), "/");
        for want in [
            format!(
                "Updating the stable Rust toolchain with {}…",
                rustup.display()
            ),
            "info: syncing channel updates for stable".to_owned(),
            "update note".to_owned(),
        ] {
            assert!(lines.contains(&want), "{want}: {lines:?}");
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn update_toolchain_failure() {
        let tmp = tempfile::tempdir().unwrap();
        let log = tmp.path().join("log");
        std::fs::create_dir_all(&log).unwrap();
        let rustup = tmp.path().join("bin").join("rustup");
        executable(&rustup, &recording_rustup(&log, 1));
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let result = update_toolchain(
            &rustup,
            None,
            &proxy_plan(),
            yerd_core::Language::En,
            Some(&tx),
        )
        .await;
        drop(tx);
        assert!(matches!(result, Err(ToolError::Download(_))), "{result:?}");
        let lines = collect(rx).await;
        assert!(lines.iter().any(|l| l == "update note"), "{lines:?}");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_in_updates_an_existing_rustup() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = crate::test_support::dirs_in(tmp.path());
        let home = tmp.path().join("home");
        let log = tmp.path().join("log");
        std::fs::create_dir_all(&log).unwrap();
        let bin = cargo_bin_dir(&home);
        executable(&bin.join("rustup"), &recording_rustup(&log, 0));
        executable(
            &bin.join("cargo"),
            "#!/bin/sh\necho 'cargo 1.95.0 (30a34c682 2026-03-25)'\n",
        );
        executable(
            &bin.join("rustc"),
            "#!/bin/sh\necho 'rustc 1.95.0 (ac68faa20 2026-03-25)'\n",
        );
        install_in(
            "x86_64-unknown-linux-gnu",
            &home,
            None,
            &dirs,
            &crate::test_support::UrlDl::default(),
            &proxy_plan(),
            yerd_core::Language::En,
            None,
        )
        .await
        .unwrap();
        assert_eq!(
            std::fs::read_to_string(log.join("args")).unwrap(),
            "update stable --no-self-update\n"
        );
        assert!(!dirs.cache.join(INIT_NAME).exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn install_in_runs_rustup_init_without_a_usable_rustup() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = crate::test_support::dirs_in(tmp.path());
        let home = tmp.path().join("home");
        let log = tmp.path().join("log");
        std::fs::create_dir_all(&log).unwrap();
        executable(
            &cargo_bin_dir(&home).join("rustup"),
            &recording_rustup(&log, 0),
        );
        let result = install_in(
            "x86_64-unknown-linux-gnu",
            &home,
            None,
            &dirs,
            &crate::test_support::UrlDl::default(),
            &proxy_plan(),
            yerd_core::Language::En,
            None,
        )
        .await;
        assert!(matches!(result, Err(ToolError::Download(_))), "{result:?}");
        assert!(!log.join("args").exists());
    }
}
