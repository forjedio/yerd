//! Process and executable helpers shared by the Linux and macOS adapters.
//!
//! Both adapters need the same primitives: find an executable file in a list of
//! directories, start a long-lived GUI process while still reporting an
//! immediate failure, and signal or probe a process by PID for the
//! `ProcessTable` impls. Keeping one copy here stops the two edges drifting
//! apart.

use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::PlatformError;

/// How long a freshly spawned launcher is watched before it is treated as
/// running in the background. Long enough to catch "exec succeeded but the
/// program immediately rejected its arguments", short enough not to stall a
/// click.
pub(crate) const DEFAULT_STARTUP_WINDOW: Duration = Duration::from_millis(500);

/// Poll interval inside the startup window.
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Resolve `host` through the system resolver (`getaddrinfo`). `None` when
/// the lookup fails.
pub(crate) fn lookup_host(host: &str) -> Option<Vec<std::net::IpAddr>> {
    use std::net::ToSocketAddrs;
    let addrs = (host, 0).to_socket_addrs().ok()?;
    Some(addrs.map(|a| a.ip()).collect())
}

/// File names in `dir`; names that aren't UTF-8 are skipped. A missing
/// directory is empty, but one that exists and can't be listed is an error, so
/// a resolver scan never mistakes "unreadable" for "nothing installed".
pub(crate) fn file_names_in(dir: &Path) -> Result<Vec<String>, PlatformError> {
    let io_err = |source: std::io::Error| PlatformError::Io {
        path: dir.to_path_buf(),
        source,
    };
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_err(e)),
    };
    let mut names = Vec::new();
    for entry in entries {
        if let Ok(name) = entry.map_err(io_err)?.file_name().into_string() {
            names.push(name);
        }
    }
    Ok(names)
}

/// The text of `path`, or `None` when it doesn't exist. Any other read error
/// is returned.
pub(crate) fn read_optional(path: &Path) -> Result<Option<String>, PlatformError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(PlatformError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// First executable file named `name` in `directories`, or `None`.
pub(crate) fn executable_in_directories<I>(name: &str, directories: I) -> Option<PathBuf>
where
    I: IntoIterator<Item = PathBuf>,
{
    directories
        .into_iter()
        .map(|directory| directory.join(name))
        .find(|candidate| {
            fs::metadata(candidate).is_ok_and(|metadata| {
                metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
            })
        })
}

/// The absolute path of the first `cp` in `path`, a `PATH` value, or `/bin/cp`
/// when there is none. Relative entries are skipped.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn cp_path(path: Option<&std::ffi::OsStr>) -> PathBuf {
    let directories = path.into_iter().flat_map(std::env::split_paths);
    executable_in_directories("cp", directories.filter(|dir| dir.is_absolute()))
        .unwrap_or_else(|| PathBuf::from("/bin/cp"))
}

/// Detach a launched app from the caller: null stdio and a process group of its
/// own, so a `yerd term` started from a shell neither dies with that shell's
/// Ctrl-C or SIGHUP nor writes into it.
pub(crate) fn detached(command: &mut Command) -> &mut Command {
    use std::os::unix::process::CommandExt;
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
}

/// Spawn `command` and report failures observed within `startup_window`.
///
/// A process still alive at the end of the window counts as launched: an IDE
/// runs for as long as the user keeps it open, so waiting for it would pin the
/// calling thread. The child is reaped on a detached thread instead. Standard
/// streams are nulled so the launched program can never keep a pipe (and with
/// it the caller) alive.
pub(crate) fn spawn_and_check(
    command: &mut Command,
    program: &str,
    startup_window: Duration,
) -> std::io::Result<()> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let deadline = Instant::now() + startup_window;
    loop {
        match child.try_wait()? {
            Some(status) if status.success() => return Ok(()),
            Some(status) => {
                return Err(std::io::Error::other(format!(
                    "{program} exited with {status}"
                )));
            }
            None if Instant::now() >= deadline => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                return Ok(());
            }
            None => std::thread::sleep(POLL_INTERVAL),
        }
    }
}

/// Runs `cmd` with stdout piped and returns its stdout when it exits
/// successfully within `timeout`; kills and reaps it otherwise. Stdout is
/// drained on a reader thread while the exit is polled, so output larger than
/// the pipe buffer can't stall the child until the timeout.
pub(crate) fn capture_stdout_with_timeout(cmd: &mut Command, timeout: Duration) -> Option<String> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + timeout;
    let (tx, rx) = std::sync::mpsc::channel();
    if let Some(mut stdout) = child.stdout.take() {
        std::thread::spawn(move || {
            let mut out = Vec::new();
            let _ = stdout.read_to_end(&mut out);
            let _ = tx.send(out);
        });
    }
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(POLL_INTERVAL);
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    if !status.success() {
        return None;
    }
    let remaining = deadline.saturating_duration_since(Instant::now());
    let out = rx.recv_timeout(remaining.max(POLL_INTERVAL)).ok()?;
    Some(String::from_utf8_lossy(&out).into_owned())
}

/// Send SIGTERM (or SIGKILL when `force`) to the process group led by `pid`,
/// falling back to the process alone when it leads no group. Refuses the PIDs
/// [`crate::pure::process_signal::signal_target`] rejects. Best-effort: errors
/// are ignored.
pub(crate) fn signal_process_group(pid: u32, force: bool) {
    use nix::sys::signal::{kill, killpg, Signal};
    use nix::unistd::Pid;
    let Some(raw) = crate::pure::process_signal::signal_target(pid) else {
        return;
    };
    let signal = if force {
        Signal::SIGKILL
    } else {
        Signal::SIGTERM
    };
    if killpg(Pid::from_raw(raw), signal).is_err() {
        let _ = kill(Pid::from_raw(raw), signal);
    }
}

/// Whether `pid` exists, probed with signal 0. A permission error still means
/// the process exists. Refused PIDs read as not alive.
pub(crate) fn process_exists(pid: u32) -> bool {
    use nix::errno::Errno;
    use nix::sys::signal::kill;
    use nix::unistd::Pid;
    crate::pure::process_signal::signal_target(pid)
        .is_some_and(|raw| matches!(kill(Pid::from_raw(raw), None), Ok(()) | Err(Errno::EPERM)))
}

/// Whether any member of the process group `pgid` exists, probed with
/// `killpg(pgid, 0)`. Only `ESRCH` reads as gone, so a permission error still
/// counts as alive. Refused PIDs read as not alive.
pub(crate) fn group_exists(pgid: u32) -> bool {
    use nix::errno::Errno;
    use nix::sys::signal::killpg;
    use nix::unistd::Pid;
    crate::pure::process_signal::signal_target(pgid)
        .is_some_and(|raw| !matches!(killpg(Pid::from_raw(raw), None), Err(Errno::ESRCH)))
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

    fn shell(script: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        command
    }

    #[test]
    fn cp_is_the_first_executable_one_on_an_absolute_path_entry() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = |name: &str, mode: Option<u32>| {
            let dir = tmp.path().join(name);
            fs::create_dir(&dir).unwrap();
            if let Some(mode) = mode {
                fs::write(dir.join("cp"), "").unwrap();
                fs::set_permissions(dir.join("cp"), fs::Permissions::from_mode(mode)).unwrap();
            }
            dir
        };
        let none = dir("none", None);
        let plain = dir("plain", Some(0o644));
        let nix = dir("nix", Some(0o755));
        let later = dir("later", Some(0o755));
        let up = std::env::current_dir()
            .unwrap()
            .components()
            .skip(1)
            .count();
        let relative: PathBuf = (0..up)
            .map(|_| PathBuf::from(".."))
            .chain([later.strip_prefix("/").unwrap().to_path_buf()])
            .collect();
        assert!(relative.join("cp").is_file());

        let fallback = PathBuf::from("/bin/cp");
        let empty = PathBuf::new();
        for (path, expected) in [
            (vec![&none, &plain, &nix, &later], nix.join("cp")),
            (vec![&relative, &empty, &nix], nix.join("cp")),
            (vec![&relative], fallback.clone()),
            (vec![&none, &plain], fallback.clone()),
            (vec![&empty], fallback.clone()),
        ] {
            let joined = std::env::join_paths(&path).unwrap();
            assert_eq!(cp_path(Some(&joined)), expected, "{path:?}");
        }
        assert_eq!(cp_path(None), fallback);
    }

    #[test]
    fn group_outlives_its_leader_until_killed() {
        use std::os::unix::process::CommandExt;
        let mut command = shell("sleep 30 & exit 0");
        command.process_group(0);
        let mut child = command.spawn().unwrap();
        let pgid = child.id();
        assert!(child.wait().unwrap().success());

        assert!(group_exists(pgid));
        signal_process_group(pgid, true);
        let deadline = Instant::now() + Duration::from_secs(5);
        while group_exists(pgid) && Instant::now() < deadline {
            std::thread::sleep(POLL_INTERVAL);
        }
        assert!(!group_exists(pgid));
        assert!(!group_exists(0));
        assert!(!group_exists(1));
    }

    #[test]
    fn capture_drains_output_larger_than_the_pipe_buffer() {
        let out = capture_stdout_with_timeout(
            &mut shell("head -c 300000 /dev/zero | tr '\\0' a"),
            Duration::from_secs(10),
        )
        .unwrap();
        assert_eq!(out.len(), 300_000);
        assert!(out.bytes().all(|b| b == b'a'));
    }

    #[test]
    fn capture_times_out_kills_and_reports_failure() {
        let started = Instant::now();
        assert!(
            capture_stdout_with_timeout(&mut shell("sleep 5"), Duration::from_millis(100))
                .is_none()
        );
        assert!(started.elapsed() < Duration::from_secs(3));
        assert!(
            capture_stdout_with_timeout(&mut shell("echo hi; exit 3"), Duration::from_secs(5))
                .is_none()
        );
        assert_eq!(
            capture_stdout_with_timeout(&mut shell("echo hi"), Duration::from_secs(5)).as_deref(),
            Some("hi\n")
        );
    }

    #[test]
    fn immediate_success_and_failure_are_reported() {
        assert!(spawn_and_check(&mut shell("exit 0"), "/bin/sh", DEFAULT_STARTUP_WINDOW).is_ok());
        assert!(spawn_and_check(&mut shell("exit 7"), "/bin/sh", DEFAULT_STARTUP_WINDOW).is_err());
    }

    /// A generous window means the sleeping child can never outlive the
    /// deadline and be mistaken for a successfully backgrounded launcher.
    #[test]
    fn failure_after_the_initial_poll_is_reported() {
        assert!(spawn_and_check(
            &mut shell("sleep 0.2; exit 7"),
            "/bin/sh",
            Duration::from_secs(30)
        )
        .is_err());
    }

    #[test]
    fn a_long_running_child_returns_before_it_exits() {
        let started = Instant::now();
        assert!(
            spawn_and_check(&mut shell("sleep 5"), "/bin/sh", Duration::from_millis(100)).is_ok()
        );
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn executable_lookup_accepts_only_executable_files() {
        let directory = tempfile::tempdir().unwrap();
        let executable = directory.path().join("zeditor");
        fs::write(&executable, b"#!/bin/sh\n").unwrap();
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(
            executable_in_directories("zeditor", vec![directory.path().to_path_buf()]),
            Some(executable)
        );

        let plain = directory.path().join("phpstorm");
        fs::write(&plain, b"not executable\n").unwrap();
        fs::set_permissions(&plain, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(
            executable_in_directories("phpstorm", vec![directory.path().to_path_buf()]),
            None
        );
    }

    #[test]
    fn file_names_in_cases() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("yerd-test.conf"), "x").unwrap();
        let mut names = file_names_in(dir.path()).unwrap();
        names.sort();
        assert_eq!(names, vec!["yerd-test.conf".to_owned()]);
        assert_eq!(
            file_names_in(&dir.path().join("missing")).unwrap(),
            Vec::<String>::new()
        );
        assert!(matches!(
            file_names_in(&dir.path().join("yerd-test.conf")),
            Err(PlatformError::Io { .. })
        ));
    }

    #[test]
    fn read_optional_cases() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("yerd-test.conf");
        fs::write(&file, "body").unwrap();
        assert_eq!(read_optional(&file).unwrap().as_deref(), Some("body"));
        assert_eq!(read_optional(&dir.path().join("missing")).unwrap(), None);
        assert!(matches!(
            read_optional(dir.path()),
            Err(PlatformError::Io { .. })
        ));
    }
}
