//! rustup - the Rust toolchain installer.
//!
//! Unlike the other tools, rustup is detected rather than marker-tracked: it
//! counts as installed whenever a `rustup` is found in `~/.cargo/bin` or on the
//! user's login-shell `PATH`, whoever installed it. When it is missing, Yerd
//! downloads the official `rustup-init` for the host, checks it against the
//! published `.sha256`, and runs it non-interactively. That installs into the
//! standard `~/.cargo` and `~/.rustup` and edits shell profiles the way a normal
//! rustup install does. Yerd never uninstalls or updates rustup; rustup manages
//! itself.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use yerd_ipc::{ToolComponent, ToolStatus};
use yerd_php::{current_os_arch, Arch, Downloader, Os};
use yerd_platform::PlatformDirs;

use super::{
    drain, external, note, sha_for_asset, verify_sha256, write_executable, ProgressTx, Tool,
    ToolError,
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
}

impl RustupVersions {
    /// Whether this rustup has a working default toolchain (its `cargo`
    /// answers). A rustup without one, such as what a failed or cancelled
    /// install leaves behind, is not usable, so Yerd offers the install again.
    pub(crate) fn is_usable(&self) -> bool {
        self.cargo.is_some()
    }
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

/// Locate rustup and probe it. `home/.cargo/bin` is checked first, so the
/// login-shell `PATH` is only resolved when rustup isn't there.
pub(crate) async fn detect(
    home: Option<&Path>,
    data_bin: &Path,
    data_root: &Path,
) -> Option<(PathBuf, RustupVersions)> {
    let rustup = if let Some(found) = locate(home, None, data_bin, data_root) {
        found
    } else {
        let user_path = external::resolve_user_path().await;
        locate(None, user_path.as_deref(), data_bin, data_root)?
    };
    let versions = probe(&rustup, home).await;
    Some((rustup, versions))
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
    let (rustup, cargo, rustc) = tokio::join!(
        probe_one(Some(rustup.to_path_buf()), "rustup", standard),
        probe_one(sibling("cargo"), "cargo", standard),
        probe_one(sibling("rustc"), "rustc", standard),
    );
    RustupVersions {
        rustup,
        cargo,
        rustc,
    }
}

/// Whether `rustup` is the standard install in `home/.cargo/bin`, the layout
/// [`install`] creates. Such a rustup is probed without the daemon's own
/// `CARGO_HOME`/`RUSTUP_HOME`, exactly as the installer runs, so a stray value
/// can't hide a toolchain Yerd just installed.
fn in_standard_location(rustup: &Path, home: Option<&Path>) -> bool {
    home.is_some_and(|h| rustup.parent() == Some(cargo_bin_dir(h).as_path()))
}

/// Runs `<bin> --version` from `/`, where no `rust-toolchain.toml` can
/// override the default toolchain.
async fn probe_one(bin: Option<PathBuf>, program: &str, standard: bool) -> Option<String> {
    let mut cmd = tokio::process::Command::new(bin?);
    if standard {
        cmd.env_remove("CARGO_HOME").env_remove("RUSTUP_HOME");
    }
    cmd.arg("--version")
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
    parse_version(&String::from_utf8_lossy(&out.stdout), program)
}

/// Install rustup with the official `rustup-init` for this host, into the
/// standard `~/.cargo` and `~/.rustup`. `proxy_env` is applied to the child.
pub async fn install(
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
    proxy_env: &yerd_core::network::ChildEnvPlan,
    progress: Option<&ProgressTx>,
) -> Result<(), ToolError> {
    let (os, arch) = current_os_arch().map_err(|_| ToolError::UnsupportedHost("rustup"))?;
    let home = user_home()
        .ok_or_else(|| ToolError::Io("cannot determine your home directory".to_owned()))?;
    let login = external::resolve_user_path().await;
    let path_env = child_path(login.as_deref(), std::env::var_os("PATH").as_deref());
    install_with(
        host_target(os, arch),
        &home,
        path_env.as_deref(),
        dirs,
        dl,
        proxy_env,
        progress,
    )
    .await
}

/// Injectable core of [`install`]. The scratch dir `{cache}/rustup-init` is
/// reset first (clearing what a cancelled run left) and always removed after.
pub(crate) async fn install_with(
    target: &str,
    home: &Path,
    path_env: Option<&OsStr>,
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
    proxy_env: &yerd_core::network::ChildEnvPlan,
    progress: Option<&ProgressTx>,
) -> Result<(), ToolError> {
    let scratch = dirs.cache.join(INIT_NAME);
    reset_dir(&scratch)?;
    let result = download_and_run(target, home, path_env, &scratch, dl, proxy_env, progress).await;
    let _ = std::fs::remove_dir_all(&scratch);
    result?;
    let rustup = cargo_bin_dir(home).join("rustup");
    if rustup.is_file() {
        Ok(())
    } else {
        Err(ToolError::Io(format!(
            "rustup-init finished but {} is missing",
            rustup.display()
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

async fn download_and_run(
    target: &str,
    home: &Path,
    path_env: Option<&OsStr>,
    scratch: &Path,
    dl: &dyn Downloader,
    proxy_env: &yerd_core::network::ChildEnvPlan,
    progress: Option<&ProgressTx>,
) -> Result<(), ToolError> {
    note(progress, "Downloading rustup-init…");
    let url = format!("{DIST_BASE}/{target}/{INIT_NAME}");
    let sums = dl
        .download(&format!("{url}.sha256"))
        .await
        .map_err(|e| ToolError::Download(format!("{INIT_NAME}.sha256: {e}")))?;
    let bytes = dl
        .download(&url)
        .await
        .map_err(|e| ToolError::Download(format!("{INIT_NAME}: {e}")))?;

    note(progress, "Verifying…");
    let want = sha_for_asset(&String::from_utf8_lossy(&sums), "./rustup-init")
        .ok_or_else(|| ToolError::Sha256Mismatch("no checksum for rustup-init".to_owned()))?;
    verify_sha256(&bytes, &want, INIT_NAME)?;
    write_executable(scratch, INIT_NAME, &bytes)?;

    note(progress, "Running rustup-init (stable, default profile)…");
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
    let mut child = cmd
        .spawn()
        .map_err(|e| ToolError::Io(format!("spawn rustup-init: {e}")))?;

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
        return Err(ToolError::Download("rustup-init timed out".to_owned()));
    };
    let status = status.map_err(|e| ToolError::Io(format!("await rustup-init: {e}")))?;
    if !status.success() {
        return Err(ToolError::Download(format!(
            "rustup-init failed (exit {status})"
        )));
    }
    Ok(())
}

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
        };
        let none = RustupVersions::default();
        let cargo_only = RustupVersions {
            rustup: None,
            cargo: Some("1.96.0".into()),
            rustc: None,
        };
        let no_toolchain = RustupVersions {
            rustup: Some("1.29.0".into()),
            cargo: None,
            rustc: None,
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
}
