//! Building a site process's command, and its log and pidfile paths.
//!
//! Every process runs through the user's interactive login shell (only to
//! capture its environment) and then a plain `/bin/sh -c` for the command itself,
//! as described on [`yerd_core::site_process::launch_script`]. Files live under
//! `{state}/site-processes/<site>/`: `<name>.log` for its output and
//! `<name>.pid` holding the process-group id and the ownership marker the
//! orphan reaper checks.
//!
//! The child writes its output straight to the log through an `O_APPEND` fd,
//! never through a daemon pipe, so a daemon restart cannot `SIGPIPE` a
//! long-lived worker. Logs are rotated by copy-truncate ([`rotate_log`]): the
//! live file is copied to `<name>.log.1` and truncated in place, and every
//! append-mode writer carries on at the new end of file. Output written
//! between the copy and the truncate is lost, the usual copy-truncate trade.

use std::io;
use std::path::{Path, PathBuf};

use yerd_core::network::ChildEnvPlan;
use yerd_core::site_process::{should_rotate_log, SiteProcess};
use yerd_platform::PlatformDirs;

/// The most a log tail reads from the end of a file.
const TAIL_BYTES: u64 = 64 * 1024;

/// `{state}/site-processes`, the root of every site's logs and pidfiles.
#[must_use]
pub fn root_dir(dirs: &PlatformDirs) -> PathBuf {
    dirs.state.join("site-processes")
}

/// `{state}/site-processes/<site>/<name>.log`.
#[must_use]
pub fn log_path(dirs: &PlatformDirs, site: &str, name: &str) -> PathBuf {
    root_dir(dirs).join(site).join(format!("{name}.log"))
}

/// The single rotated copy beside a log: `<name>.log.1`.
#[must_use]
pub fn rotated_path(log: &Path) -> PathBuf {
    let mut name = log.file_name().unwrap_or_default().to_os_string();
    name.push(".1");
    log.with_file_name(name)
}

/// `{state}/site-processes/<site>/<name>.pid`.
#[must_use]
pub fn pid_path(dirs: &PlatformDirs, site: &str, name: &str) -> PathBuf {
    root_dir(dirs).join(site).join(format!("{name}.pid"))
}

/// The shell a site process's outer layer runs in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchShell {
    /// The user's login shell.
    pub path: String,
    /// Whether to run it interactive as well as login, as the PATH probe in
    /// `tools::external` does, so rc files (where nvm and fnm live) are read.
    /// `false` when the daemon has a controlling terminal: an interactive
    /// shell in its own process group would then stop itself (`SIGTTIN`)
    /// trying to take over that terminal.
    pub interactive: bool,
}

impl LaunchShell {
    /// Resolve the user's shell and whether it may run interactive. Blocking
    /// (a passwd lookup and a `/dev/tty` open), so callers cache the result.
    #[must_use]
    pub fn resolve() -> Self {
        Self {
            path: resolve_user_shell(),
            interactive: !has_controlling_terminal(),
        }
    }
}

#[cfg(unix)]
fn resolve_user_shell() -> String {
    crate::tools::external::user_shell()
}

#[cfg(not(unix))]
fn resolve_user_shell() -> String {
    String::new()
}

/// Whether this process has a controlling terminal: opening `/dev/tty`
/// succeeds only then.
fn has_controlling_terminal() -> bool {
    cfg!(unix) && std::fs::File::open("/dev/tty").is_ok()
}

/// The outer program and its arguments for `shell` running `script`. Mirrors
/// the PATH probe in `tools::external`: an interactive login shell for zsh,
/// bash and fish, and interactive-only for POSIX `sh`/`dash` (dash rejects
/// `-l`). Without `interactive` the same shells run login-only (`-c` for
/// POSIX). Any shell that cannot run the POSIX launch script (nu, xonsh,
/// elvish and anything unrecognised) is replaced by `/bin/sh -c`. Stdin is
/// always `/dev/null` (see [`build_command`]), so an interactive shell never
/// waits on input.
#[must_use]
pub fn outer_invocation(shell: &str, interactive: bool, script: &str) -> (String, Vec<String>) {
    use yerd_platform::pure::shell_profile::{detect_shell, Shell};
    let base = Path::new(shell)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let script = script.to_owned();
    let flags: &[&str] = match (detect_shell(base), interactive) {
        (Some(Shell::Fish), true) => &["-il", "-c"],
        (Some(Shell::Fish), false) => &["-l", "-c"],
        (Some(Shell::Zsh | Shell::Bash), true) => &["-ilc"],
        (Some(Shell::Zsh | Shell::Bash), false) => &["-lc"],
        (Some(Shell::Posix), true) => &["-ic"],
        (Some(Shell::Posix), false) => &["-c"],
        (None, _) => return ("/bin/sh".to_owned(), vec!["-c".to_owned(), script]),
    };
    let mut args: Vec<String> = flags.iter().map(|f| (*f).to_owned()).collect();
    args.push(script);
    (shell.to_owned(), args)
}

/// The directory appended to a process's `PATH` (`YERD_PATH_APPEND`):
/// `cargo_bin` when given and usable in a `PATH` (no `:`), otherwise
/// `shim_dir` again, so the appended entry is never empty.
#[must_use]
pub fn path_append<'a>(cargo_bin: Option<&'a Path>, shim_dir: &'a Path) -> &'a Path {
    cargo_bin
        .filter(|p| std::env::join_paths([p]).is_ok())
        .unwrap_or(shim_dir)
}

/// The `PATH` entries put ahead of the login `PATH`: `shim_dir`, then, for the
/// managed Laravel Rust server only, `path_append` (rustup's `~/.cargo/bin`),
/// so the server builds with the same toolchain Yerd checked when creating the
/// app rather than an older Homebrew or distro Rust listed first. Every other
/// process keeps `~/.cargo/bin` after the login `PATH`. That includes the
/// managed Laravel Go server, whose `go` is Yerd's own in `shim_dir` when
/// installed, ahead of any older Go on the login `PATH`.
#[cfg(unix)]
fn front_path(process: &SiteProcess, shim_dir: &Path, path_append: &Path) -> std::ffi::OsString {
    if yerd_core::laravel_rust::is_managed_server(process) && path_append != shim_dir {
        if let Ok(joined) = std::env::join_paths([shim_dir, path_append]) {
            return joined;
        }
    }
    shim_dir.as_os_str().to_owned()
}

/// The command that launches `process` for a site rooted at `site_root`, in its
/// own process group, with stdin from `/dev/null` and the proxy environment
/// from `plan`. The working directory is resolved once and used both as the
/// child's `current_dir` and as `YERD_PROCESS_CWD`, so it must be absolute: a
/// relative one would be applied twice. `path_append` (see [`path_append`]) is
/// appended to the command's `PATH`.
/// Output is attached separately with [`attach_log`].
///
/// # Errors
/// `InvalidInput` when `site_root` is not absolute; the non-Unix twin always
/// reports `Unsupported`.
#[cfg(unix)]
pub fn build_command(
    shell: &LaunchShell,
    site_root: &Path,
    process: &SiteProcess,
    marker: &str,
    shim_dir: &Path,
    path_append: &Path,
    plan: &ChildEnvPlan,
) -> io::Result<std::process::Command> {
    use std::os::unix::process::CommandExt;
    use yerd_core::site_process::{
        launch_script, LAUNCH_COMMAND_ENV, LAUNCH_CWD_ENV, LAUNCH_PATH_APPEND_ENV, LAUNCH_SHIM_ENV,
    };
    if !site_root.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "the site's document root {} is not an absolute path",
                site_root.display()
            ),
        ));
    }
    let (program, args) = outer_invocation(&shell.path, shell.interactive, &launch_script(marker));
    let cwd = site_root.join(process.cwd().unwrap_or(""));
    let front = front_path(process, shim_dir, path_append);
    let mut cmd = std::process::Command::new(program);
    cmd.args(args)
        .current_dir(&cwd)
        .env(LAUNCH_CWD_ENV, &cwd)
        .env(LAUNCH_COMMAND_ENV, process.command())
        .env(LAUNCH_SHIM_ENV, front)
        .env(LAUNCH_PATH_APPEND_ENV, path_append)
        .stdin(std::process::Stdio::null())
        .process_group(0);
    crate::network::apply_plan_std(&mut cmd, plan);
    Ok(cmd)
}

/// Non-Unix twin: site processes need process groups, so they are
/// unsupported.
///
/// # Errors
/// Always `Unsupported`.
#[cfg(not(unix))]
pub fn build_command(
    _shell: &LaunchShell,
    _site_root: &Path,
    _process: &SiteProcess,
    _marker: &str,
    _shim_dir: &Path,
    _path_append: &Path,
    _plan: &ChildEnvPlan,
) -> io::Result<std::process::Command> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "site processes are not supported on this platform",
    ))
}

/// Send `cmd`'s stdout and stderr to the log at `path` (see [`open_log`]).
///
/// # Errors
/// The log directory or file could not be created or opened.
pub fn attach_log(cmd: &mut std::process::Command, path: &Path, fresh: bool) -> io::Result<()> {
    let file = open_log(path, fresh)?;
    let err = file.try_clone()?;
    cmd.stdout(file).stderr(err);
    Ok(())
}

/// Open the log at `path` in append mode, so copy-truncate rotation never
/// leaves the writer at a stale offset. A `fresh` start first moves the
/// previous run's log to `<name>.log.1`; a restart appends.
///
/// # Errors
/// The log directory or file could not be created, moved or opened.
pub fn open_log(path: &Path, fresh: bool) -> io::Result<std::fs::File> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if fresh {
        match std::fs::rename(path, rotated_path(path)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
}

/// Rotate the log at `path` when it has grown past `max_bytes`: copy it to
/// `<name>.log.1` (replacing any earlier copy) and truncate it to zero in
/// place. `Ok(false)` when it is missing or within the limit.
///
/// # Errors
/// The log could not be read, copied or truncated.
pub fn rotate_log(path: &Path, max_bytes: u64) -> io::Result<bool> {
    let len = match std::fs::metadata(path) {
        Ok(meta) => meta.len(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    if !should_rotate_log(len, max_bytes) {
        return Ok(false);
    }
    std::fs::copy(path, rotated_path(path))?;
    std::fs::OpenOptions::new()
        .write(true)
        .open(path)?
        .set_len(0)?;
    Ok(true)
}

/// Rotate every `<site>/<name>.log` under `root` (see [`rotate_log`]),
/// logging failures and carrying on. Returns how many were rotated.
pub fn rotate_logs(root: &Path, max_bytes: u64) -> usize {
    let Ok(sites) = std::fs::read_dir(root) else {
        return 0;
    };
    let logs = sites
        .flatten()
        .filter_map(|site| std::fs::read_dir(site.path()).ok())
        .flat_map(|entries| entries.flatten().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "log") && path.is_file());
    let mut rotated = 0;
    for log in logs {
        match rotate_log(&log, max_bytes) {
            Ok(true) => rotated += 1,
            Ok(false) => {}
            Err(e) => {
                tracing::warn!(path = %log.display(), error = %e, "could not rotate a site process log");
            }
        }
    }
    rotated
}

/// Write the pidfile at `path` atomically: the process-group id, then the
/// ownership marker.
///
/// # Errors
/// The directory or file could not be written.
pub fn write_pidfile(path: &Path, pgid: u32, marker: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    yerd_php::io::atomic_write::write(path, format!("{pgid}\n{marker}\n").as_bytes())
}

/// Parse a pidfile's contents into `(pgid, marker)`; `None` when malformed.
#[must_use]
pub fn parse_pidfile(text: &str) -> Option<(u32, String)> {
    let mut lines = text.lines();
    let pgid = lines.next()?.trim().parse::<u32>().ok()?;
    let marker = lines.next()?.trim();
    (!marker.is_empty()).then(|| (pgid, marker.to_owned()))
}

/// The last `lines` lines of a process log: the live file's tail, topped up
/// from `<name>.log.1` when the live file is short (just after a rotation or
/// a fresh start).
#[must_use]
pub fn read_log_tail(path: &Path, lines: usize) -> Vec<String> {
    let live = read_tail(path, lines);
    let missing = lines.saturating_sub(live.len());
    if missing == 0 {
        return live;
    }
    let mut out = read_tail(&rotated_path(path), missing);
    out.extend(live);
    out
}

/// The last `lines` lines of the file at `path`, as lossy UTF-8, keeping only
/// lines that lie wholly within its final 64 KiB. One extra byte before that
/// window is read so a line starting exactly at the window's edge is kept
/// while a line cut by it is dropped: whenever the file is longer than the
/// window, the first line read starts at or before that extra byte and is
/// discarded. A missing file reads as empty.
#[must_use]
pub fn read_tail(path: &Path, lines: usize) -> Vec<String> {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut file) = std::fs::File::open(path) else {
        return Vec::new();
    };
    let len = file.metadata().map_or(0, |m| m.len());
    let start = len.saturating_sub(TAIL_BYTES + 1);
    if file.seek(SeekFrom::Start(start)).is_err() {
        return Vec::new();
    }
    let mut bytes = Vec::new();
    if file.take(TAIL_BYTES + 1).read_to_end(&mut bytes).is_err() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut all: Vec<&str> = text.lines().collect();
    if len > TAIL_BYTES && !all.is_empty() {
        all.remove(0);
    }
    let skip = all.len().saturating_sub(lines);
    all.into_iter().skip(skip).map(str::to_owned).collect()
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
    use yerd_core::site_process::{ProcessKind, ProcessMode, StopSignal};

    fn vite() -> SiteProcess {
        SiteProcess::new(
            "vite",
            "npm run dev",
            Some("frontend"),
            ProcessKind::Daemon,
            ProcessMode::OnRequest,
            None,
            StopSignal::Term,
            None,
        )
        .unwrap()
    }

    #[test]
    fn outer_invocation_per_shell() {
        let cases: &[(&str, bool, &str, &[&str])] = &[
            ("/bin/zsh", true, "/bin/zsh", &["-ilc"]),
            ("/bin/zsh", false, "/bin/zsh", &["-lc"]),
            ("/usr/bin/bash", true, "/usr/bin/bash", &["-ilc"]),
            ("/usr/bin/bash", false, "/usr/bin/bash", &["-lc"]),
            (
                "/opt/homebrew/bin/fish",
                true,
                "/opt/homebrew/bin/fish",
                &["-il", "-c"],
            ),
            (
                "/opt/homebrew/bin/fish",
                false,
                "/opt/homebrew/bin/fish",
                &["-l", "-c"],
            ),
            ("/bin/dash", true, "/bin/dash", &["-ic"]),
            ("/bin/dash", false, "/bin/dash", &["-c"]),
            ("/bin/sh", true, "/bin/sh", &["-ic"]),
            ("/usr/bin/nu", true, "/bin/sh", &["-c"]),
            ("/usr/bin/nu", false, "/bin/sh", &["-c"]),
            ("", true, "/bin/sh", &["-c"]),
        ];
        for (shell, interactive, program, flags) in cases {
            let (got_program, args) = outer_invocation(shell, *interactive, "SCRIPT");
            assert_eq!(got_program, *program, "{shell} {interactive}");
            assert_eq!(args.len(), flags.len() + 1, "{shell} {interactive}");
            assert_eq!(&args[..flags.len()], *flags, "{shell} {interactive}");
            assert_eq!(
                args.last().map(String::as_str),
                Some("SCRIPT"),
                "{shell} {interactive}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn build_command_table() {
        let plan = ChildEnvPlan {
            set: vec![("HTTPS_PROXY".to_owned(), "http://p:1".to_owned())],
            remove: vec!["all_proxy".to_owned()],
        };
        let cases: &[(&str, bool, &str)] = &[
            ("/bin/zsh", true, "-ilc"),
            ("/bin/zsh", false, "-lc"),
            ("/bin/bash", true, "-ilc"),
            ("/usr/local/bin/fish", true, "-il"),
            ("/usr/local/bin/fish", false, "-l"),
            ("/bin/dash", true, "-ic"),
            ("/bin/dash", false, "-c"),
            ("/usr/bin/nu", true, "-c"),
        ];
        for (path, interactive, first_flag) in cases {
            let shell = LaunchShell {
                path: (*path).to_owned(),
                interactive: *interactive,
            };
            let cmd = build_command(
                &shell,
                Path::new("/srv/app"),
                &vite(),
                "yerd-site-process:app/vite:7",
                Path::new("/d/bin"),
                Path::new("/d/bin"),
                &plan,
            )
            .unwrap();
            let script = cmd
                .get_args()
                .last()
                .unwrap()
                .to_string_lossy()
                .into_owned();
            assert_eq!(
                cmd.get_args()
                    .next()
                    .map(|a| a.to_string_lossy().into_owned()),
                Some((*first_flag).to_owned()),
                "{shell:?}"
            );
            assert!(script.contains("yerd-site-process:app/vite:7"), "{shell:?}");
            assert!(
                script.contains("/bin/sh -c \"$YERD_PROCESS_COMMAND\""),
                "{shell:?}"
            );
            assert!(script.ends_with("; exit"), "{shell:?}");
            assert_eq!(
                cmd.get_current_dir(),
                Some(Path::new("/srv/app/frontend")),
                "{shell:?}"
            );
            let envs: Vec<(String, Option<String>)> = cmd
                .get_envs()
                .map(|(k, v)| {
                    (
                        k.to_string_lossy().into_owned(),
                        v.map(|v| v.to_string_lossy().into_owned()),
                    )
                })
                .collect();
            assert!(envs.contains(&(
                "YERD_PROCESS_COMMAND".to_owned(),
                Some("npm run dev".to_owned())
            )));
            assert!(envs.contains(&("YERD_SHIM_DIR".to_owned(), Some("/d/bin".to_owned()))));
            assert!(envs.contains(&(
                "YERD_PROCESS_CWD".to_owned(),
                Some("/srv/app/frontend".to_owned())
            )));
            assert!(envs.contains(&("HTTPS_PROXY".to_owned(), Some("http://p:1".to_owned()))));
            assert!(envs.contains(&("all_proxy".to_owned(), None)));
        }
        let nu = build_command(
            &LaunchShell {
                path: "/usr/bin/nu".to_owned(),
                interactive: true,
            },
            Path::new("/srv/app"),
            &vite(),
            "m",
            Path::new("/d/bin"),
            Path::new("/d/bin"),
            &plan,
        )
        .unwrap();
        assert_eq!(nu.get_program(), "/bin/sh");
    }

    #[test]
    fn pidfile_round_trips_and_rejects_malformed() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("a").join("vite.pid");
        write_pidfile(&path, 4242, "yerd-site-process:app/vite:1").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            parse_pidfile(&text),
            Some((4242, "yerd-site-process:app/vite:1".to_owned()))
        );
        for bad in ["", "abc\nm\n", "12\n", "12\n \n"] {
            assert_eq!(parse_pidfile(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn read_tail_returns_the_last_lines() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("x.log");
        assert!(read_tail(&path, 5).is_empty());
        std::fs::write(&path, "one\ntwo\nthree\n").unwrap();
        assert_eq!(read_tail(&path, 2), vec!["two", "three"]);
        assert_eq!(read_tail(&path, 10), vec!["one", "two", "three"]);
        let mut big = String::new();
        for i in 0..20_000 {
            big.push_str("line ");
            big.push_str(&i.to_string());
            big.push('\n');
        }
        std::fs::write(&path, big).unwrap();
        assert_eq!(read_tail(&path, 1), vec!["line 19999"]);
        assert!(read_tail(&path, 100_000).len() < 20_000);
    }

    #[test]
    fn read_tail_keeps_a_line_starting_at_the_window_edge() {
        let window = usize::try_from(TAIL_BYTES).unwrap();
        let cases: [(&str, &str, &[&str]); 4] = [
            ("old\n", "keep\n", &["keep"]),
            ("old\n", "\nkeep\n", &["", "keep"]),
            ("old\ncut", "off\nkeep\n", &["keep"]),
            ("", "keep\n", &["keep"]),
        ];
        for (before, head, want) in cases {
            let tmp = tempfile::tempdir().unwrap();
            let path = tmp.path().join("x.log");
            let filler = "z".repeat(window - head.len() - 1);
            std::fs::write(&path, format!("{before}{head}{filler}\n")).unwrap();
            let got = read_tail(&path, usize::MAX);
            assert_eq!(got.last(), Some(&filler), "{before:?} {head:?}");
            assert_eq!(&got[..got.len() - 1], want, "{before:?} {head:?}");
        }
    }

    #[test]
    fn read_tail_drops_a_first_line_that_starts_before_the_window() {
        let window = usize::try_from(TAIL_BYTES).unwrap();
        let cases: [(&str, usize, bool); 6] = [
            ("head\n", 0, true),
            ("head\n", 1, false),
            ("head\n", 2, false),
            ("\nhead\n", 0, true),
            ("\nhead\n", 1, true),
            ("\nhead\n", 2, false),
        ];
        for (head, extra, kept) in cases {
            let tmp = tempfile::tempdir().unwrap();
            let path = tmp.path().join("x.log");
            let filler = "z".repeat(window + extra - head.len() - 1);
            let content = format!("{head}{filler}\n");
            assert_eq!(content.len(), window + extra);
            std::fs::write(&path, content).unwrap();
            let got = read_tail(&path, usize::MAX);
            assert_eq!(got.last(), Some(&filler), "{head:?} +{extra}");
            assert_eq!(got.iter().any(|l| l == "head"), kept, "{head:?} +{extra}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn front_path_puts_cargo_bin_first_only_for_the_managed_server() {
        let shim = Path::new("/d/bin");
        let cargo = Path::new("/home/u/.cargo/bin");
        let server = yerd_core::laravel_rust::server_process(8100).unwrap();
        assert_eq!(
            front_path(&server, shim, cargo),
            "/d/bin:/home/u/.cargo/bin"
        );
        assert_eq!(front_path(&server, shim, shim), "/d/bin");
        assert_eq!(front_path(&vite(), shim, cargo), "/d/bin");
    }

    #[cfg(unix)]
    #[test]
    fn the_laravel_go_server_gets_only_the_shim_dir_in_front() {
        let shim = Path::new("/d/bin");
        let cargo = Path::new("/home/u/.cargo/bin");
        let server =
            yerd_core::laravel_app::server_process(yerd_core::laravel_app::AppFramework::Go, 8100)
                .unwrap();
        assert_eq!(front_path(&server, shim, cargo), "/d/bin");
        let cmd = build_command(
            &LaunchShell {
                path: "/bin/sh".to_owned(),
                interactive: false,
            },
            Path::new("/srv/shop"),
            &server,
            "m",
            shim,
            cargo,
            &ChildEnvPlan::default(),
        )
        .unwrap();
        let got = cmd
            .get_envs()
            .find(|(k, _)| *k == "YERD_SHIM_DIR")
            .and_then(|(_, v)| v)
            .map(|v| v.to_string_lossy().into_owned());
        assert_eq!(got.as_deref(), Some("/d/bin"));
    }

    #[cfg(unix)]
    #[test]
    fn a_go_in_the_shim_dir_wins_over_one_on_the_login_path() {
        use std::os::unix::fs::PermissionsExt as _;
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("app");
        std::fs::create_dir_all(&root).unwrap();
        let shim = tmp.path().join("shims");
        let login = tmp.path().join("login");
        for (dir, says) in [(&shim, "yerd"), (&login, "login")] {
            std::fs::create_dir_all(dir).unwrap();
            let go = dir.join("go");
            std::fs::write(&go, format!("#!/bin/sh\nprintf {says}\n")).unwrap();
            std::fs::set_permissions(&go, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let process = SiteProcess::new(
            "which-go",
            "go version",
            None,
            ProcessKind::Run,
            ProcessMode::OnRequest,
            None,
            StopSignal::Term,
            None,
        )
        .unwrap();
        let mut cmd = build_command(
            &LaunchShell {
                path: "/bin/sh".to_owned(),
                interactive: false,
            },
            &root,
            &process,
            "m",
            &shim,
            &shim,
            &ChildEnvPlan::default(),
        )
        .unwrap();
        cmd.env("PATH", format!("{}:/usr/bin:/bin", login.display()));
        let out = cmd.output().unwrap();
        assert_eq!(String::from_utf8(out.stdout).unwrap(), "yerd");
    }

    #[test]
    fn path_append_table() {
        let shim = Path::new("/d/bin");
        let cases: &[(&str, Option<&str>, &str)] = &[
            (
                "cargo bin given",
                Some("/home/u/.cargo/bin"),
                "/home/u/.cargo/bin",
            ),
            ("no cargo bin", None, "/d/bin"),
            ("home with a colon", Some("/home/a:b/.cargo/bin"), "/d/bin"),
        ];
        for (name, cargo, want) in cases {
            assert_eq!(
                path_append(cargo.map(Path::new), shim),
                Path::new(want),
                "{name}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn build_command_sets_the_path_append_env() {
        let shell = LaunchShell {
            path: "/bin/sh".to_owned(),
            interactive: false,
        };
        let cases: &[(Option<&str>, &str)] = &[
            (Some("/home/u/.cargo/bin"), "/home/u/.cargo/bin"),
            (None, "/d/bin"),
            (Some("/home/a:b/.cargo/bin"), "/d/bin"),
        ];
        for (cargo, want) in cases {
            let shim = Path::new("/d/bin");
            let cmd = build_command(
                &shell,
                Path::new("/srv/app"),
                &vite(),
                "m",
                shim,
                path_append(cargo.map(Path::new), shim),
                &ChildEnvPlan::default(),
            )
            .unwrap();
            let got = cmd
                .get_envs()
                .find(|(k, _)| *k == "YERD_PATH_APPEND")
                .and_then(|(_, v)| v)
                .map(|v| v.to_string_lossy().into_owned());
            assert_eq!(got.as_deref(), Some(*want), "{cargo:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn launched_path_is_shim_then_login_path_then_cargo_bin() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("app");
        std::fs::create_dir_all(&root).unwrap();
        let shim = tmp.path().join("shims");
        let cargo = tmp.path().join("cargo-bin");
        let process = SiteProcess::new(
            "path",
            "printf %s \"$PATH\"",
            None,
            ProcessKind::Run,
            ProcessMode::OnRequest,
            None,
            StopSignal::Term,
            None,
        )
        .unwrap();
        let mut cmd = build_command(
            &LaunchShell {
                path: "/bin/sh".to_owned(),
                interactive: false,
            },
            &root,
            &process,
            "m",
            &shim,
            &cargo,
            &ChildEnvPlan::default(),
        )
        .unwrap();
        cmd.env("PATH", "/usr/bin:/bin");
        let out = cmd.output().unwrap();
        let path = String::from_utf8(out.stdout).unwrap();
        assert_eq!(
            path,
            format!("{}:/usr/bin:/bin:{}", shim.display(), cargo.display())
        );
    }

    #[cfg(unix)]
    #[test]
    fn build_command_rejects_a_relative_site_root() {
        let shell = LaunchShell {
            path: "/bin/sh".to_owned(),
            interactive: false,
        };
        for root in ["srv/app", "", "./app"] {
            let err = build_command(
                &shell,
                Path::new(root),
                &vite(),
                "m",
                Path::new("/d/bin"),
                Path::new("/d/bin"),
                &ChildEnvPlan::default(),
            )
            .unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "{root:?}");
            assert!(err.to_string().contains("not an absolute path"), "{root:?}");
        }
    }

    #[test]
    fn attach_log_appends_or_rotates_on_a_fresh_start() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("s").join("p.log");
        let rotated = tmp.path().join("s").join("p.log.1");
        let mut cmd = std::process::Command::new("true");
        attach_log(&mut cmd, &path, true).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
        assert!(!rotated.exists());
        std::fs::write(&path, "old\n").unwrap();
        attach_log(&mut cmd, &path, false).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "old\n");
        assert!(!rotated.exists());
        attach_log(&mut cmd, &path, true).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
        assert_eq!(std::fs::read_to_string(&rotated).unwrap(), "old\n");
    }

    #[test]
    fn rotated_path_appends_one() {
        let cases = [
            ("/s/app/vite.log", "/s/app/vite.log.1"),
            ("/s/app/queue.default.log", "/s/app/queue.default.log.1"),
        ];
        for (log, want) in cases {
            assert_eq!(rotated_path(Path::new(log)), PathBuf::from(want), "{log}");
        }
    }

    #[test]
    fn rotate_log_table() {
        type Case<'a> = (
            &'a str,
            Option<&'a str>,
            u64,
            bool,
            &'a str,
            Option<&'a str>,
        );
        let cases: [Case; 4] = [
            ("missing", None, 4, false, "", None),
            ("under", Some("abc"), 4, false, "abc", None),
            ("at limit", Some("abcd"), 4, false, "abcd", None),
            ("over", Some("abcde"), 4, true, "", Some("abcde")),
        ];
        for (label, content, max, want, live, old) in cases {
            let tmp = tempfile::tempdir().unwrap();
            let path = tmp.path().join("p.log");
            if let Some(content) = content {
                std::fs::write(&path, content).unwrap();
            }
            assert_eq!(rotate_log(&path, max).unwrap(), want, "{label}");
            assert_eq!(
                std::fs::read_to_string(&path).unwrap_or_default(),
                live,
                "{label}"
            );
            assert_eq!(
                std::fs::read_to_string(rotated_path(&path)).ok().as_deref(),
                old,
                "{label}"
            );
        }
    }

    #[test]
    fn append_writer_keeps_writing_to_the_truncated_live_log() {
        use std::io::Write;
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("app").join("horizon.log");
        let mut writer = open_log(&path, true).unwrap();
        writer.write_all(b"first run output\n").unwrap();
        std::fs::write(rotated_path(&path), "stale\n").unwrap();
        assert!(rotate_log(&path, 4).unwrap());
        writer.write_all(b"after\n").unwrap();
        writer.flush().unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"after\n");
        assert_eq!(
            std::fs::read_to_string(rotated_path(&path)).unwrap(),
            "first run output\n"
        );
        assert!(!rotate_log(&path, 100).unwrap());
    }

    #[test]
    fn rotate_logs_walks_every_site_and_skips_rotated_copies() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        assert_eq!(rotate_logs(&root.join("missing"), 1), 0);
        for (rel, content) in [
            ("app/vite.log", "0123456789"),
            ("app/vite.log.1", "0123456789"),
            ("app/vite.pid", "0123456789"),
            ("app/small.log", "01"),
            ("blog/horizon.log", "0123456789"),
        ] {
            let path = root.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
        }
        std::fs::write(root.join("stray.log"), "0123456789").unwrap();
        assert_eq!(rotate_logs(root, 5), 2);
        let read = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap();
        assert_eq!(read("app/vite.log"), "");
        assert_eq!(read("app/vite.log.1"), "0123456789");
        assert_eq!(read("app/vite.pid"), "0123456789");
        assert_eq!(read("app/small.log"), "01");
        assert_eq!(read("blog/horizon.log"), "");
        assert_eq!(read("blog/horizon.log.1"), "0123456789");
        assert_eq!(read("stray.log"), "0123456789");
        assert!(!root.join("app/vite.log.1.1").exists());
    }

    #[test]
    fn read_log_tail_tops_up_from_the_rotated_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("p.log");
        assert!(read_log_tail(&path, 3).is_empty());
        std::fs::write(rotated_path(&path), "a\nb\nc\n").unwrap();
        assert_eq!(read_log_tail(&path, 2), vec!["b", "c"]);
        std::fs::write(&path, "d\n").unwrap();
        let cases: [(usize, &[&str]); 4] = [
            (0, &[]),
            (1, &["d"]),
            (3, &["b", "c", "d"]),
            (10, &["a", "b", "c", "d"]),
        ];
        for (lines, want) in cases {
            assert_eq!(read_log_tail(&path, lines), want, "{lines}");
        }
    }
}
