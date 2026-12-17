//! Per-operation implementations. Per-OS branches live inside each
//! file behind `#[cfg(target_os)]` so an op can be audited end-to-end
//! in a single file.

pub mod ca;
pub mod daemon_job;
#[cfg(target_os = "macos")]
pub mod forwarder_job;
pub mod lan_port_redirect;
#[cfg(target_os = "macos")]
pub mod legacy_pf;
pub mod port_redirect;
pub mod resolver;
pub mod setcap;

use std::ffi::OsStr;
use std::process::Command;

#[cfg(target_os = "macos")]
use crate::error::ValidationReason;
use crate::error::{CommandReason, HelperError};

/// Pinned `PATH` for every subprocess invocation. Matches
/// `/usr/sbin:/usr/bin:/sbin:/bin` on both Linux and macOS.
const PINNED_PATH: &str = "/usr/sbin:/usr/bin:/sbin:/bin";

/// Spawn `program` with `args`, with `env_clear()` plus the pinned
/// `PATH`. Returns the process output on success; maps every failure
/// mode into a typed [`HelperError::Command`].
pub fn run_command<I, S>(
    tool: &'static str,
    program: &str,
    args: I,
) -> Result<std::process::Output, HelperError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut cmd = Command::new(program);
    cmd.env_clear().env("PATH", PINNED_PATH);
    for a in args {
        cmd.arg(a);
    }
    let output = cmd.output().map_err(|source| HelperError::Command {
        tool,
        reason: if source.kind() == std::io::ErrorKind::NotFound {
            CommandReason::NotFound
        } else {
            CommandReason::Spawn(source)
        },
    })?;
    if output.status.success() {
        return Ok(output);
    }
    let reason = output
        .status
        .code()
        .map_or(CommandReason::Signal, CommandReason::NonZero);
    Err(HelperError::Command { tool, reason })
}

/// Absolute `launchctl`, so the pinned `PATH` is never consulted.
#[cfg(target_os = "macos")]
const LAUNCHCTL: &str = "/bin/launchctl";
#[cfg(target_os = "macos")]
const BOOTSTRAP_ATTEMPTS: u32 = 5;
#[cfg(target_os = "macos")]
const BOOTSTRAP_RETRY_DELAY: std::time::Duration = std::time::Duration::from_millis(200);

/// Shorthand for a [`HelperError::Validation`].
#[cfg(target_os = "macos")]
pub const fn invalid(reason: ValidationReason) -> HelperError {
    HelperError::Validation { reason }
}

/// The passwd entry for `uid`, which must exist and not be root.
#[cfg(target_os = "macos")]
pub fn resolve_user(uid: u32) -> Result<nix::unistd::User, HelperError> {
    use nix::unistd::{Uid, User};
    if uid == 0 {
        return Err(invalid(ValidationReason::UidInvalid));
    }
    match User::from_uid(Uid::from_raw(uid)) {
        Ok(Some(user)) if user.uid.as_raw() == uid && !user.uid.is_root() => Ok(user),
        _ => Err(invalid(ValidationReason::UidInvalid)),
    }
}

/// Load a system-domain launchd job from `plist`.
///
/// `launchctl bootstrap` can briefly fail right after a `bootout` of the same
/// label while launchd finishes tearing the old job down, so retry a few
/// times before giving up.
#[cfg(target_os = "macos")]
pub fn bootstrap_system(plist: &str) -> Result<(), HelperError> {
    let mut attempt = 1;
    loop {
        match run_command("launchctl", LAUNCHCTL, ["bootstrap", "system", plist]) {
            Ok(_) => return Ok(()),
            Err(e) if attempt >= BOOTSTRAP_ATTEMPTS => return Err(e),
            Err(_) => {
                attempt += 1;
                std::thread::sleep(BOOTSTRAP_RETRY_DELAY);
            }
        }
    }
}

/// Unload the system-domain job `label`, ignoring failure. Unloads by service
/// target rather than plist path, so a job whose plist is already gone can
/// still be unloaded.
#[cfg(target_os = "macos")]
pub fn bootout_system(label: &str) {
    ignore_command_failure(run_command(
        "launchctl",
        LAUNCHCTL,
        ["bootout", &format!("system/{label}")],
    ));
}

/// Unload the system-domain job `label`. A job that isn't loaded is success;
/// any other failure (launchctl missing or killed, or the job still loaded
/// after a failed `bootout`) is returned. Absence is only concluded from
/// `launchctl print` exiting non-zero, never from it failing to run.
#[cfg(target_os = "macos")]
pub fn bootout_system_checked(label: &str) -> Result<(), HelperError> {
    let target = format!("system/{label}");
    let Err(bootout) = run_command("launchctl", LAUNCHCTL, ["bootout", &target]) else {
        return Ok(());
    };
    if !matches!(
        bootout,
        HelperError::Command {
            reason: CommandReason::NonZero(_),
            ..
        }
    ) {
        return Err(bootout);
    }
    match run_command("launchctl", LAUNCHCTL, ["print", &target]) {
        Err(HelperError::Command {
            reason: CommandReason::NonZero(_),
            ..
        }) => Ok(()),
        Err(e) => Err(e),
        Ok(_) => Err(bootout),
    }
}

/// Discard the result of a best-effort step, such as a `launchctl bootout` of
/// a job that isn't loaded.
#[cfg(target_os = "macos")]
pub fn ignore_command_failure(result: Result<std::process::Output, HelperError>) {
    let _ = result;
}

/// Delete `path`; already absent is success.
#[cfg(target_os = "macos")]
pub fn remove_if_present(path: &str) -> Result<(), HelperError> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(HelperError::Io {
            path: path.into(),
            source,
        }),
    }
}

/// Write `data` to `path` atomically with the given mode.
///
/// `mode_public = false` → 0o600 (anchor PEMs).
/// `mode_public = true`  → 0o644 (resolver files, drop-ins).
///
/// Atomicity: writes to a `.tmp` sibling in the same directory, fsyncs
/// it, then `rename(2)`s into place. Mode is set at creation time via
/// `OpenOptionsExt::mode` - no race window between create and chmod.
/// The temp name carries the process id and a timestamp, so a temp file
/// left by a crashed run never blocks a later write and two concurrent
/// runs never share one. A temp file this call created is removed if a
/// later step fails.
#[cfg(unix)]
pub fn atomic_write(
    path: &std::path::Path,
    data: &[u8],
    mode_public: bool,
) -> Result<(), HelperError> {
    use std::os::unix::fs::OpenOptionsExt;

    let parent = path.parent().ok_or_else(|| HelperError::Io {
        path: path.to_path_buf(),
        source: std::io::Error::new(std::io::ErrorKind::InvalidInput, "no parent dir"),
    })?;
    std::fs::create_dir_all(parent).map_err(|source| HelperError::Io {
        path: parent.to_path_buf(),
        source,
    })?;
    let mode = if mode_public { 0o644 } else { 0o600 };
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    let tmp = parent.join(format!(
        ".{}.yerd-tmp.{}.{nanos}",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("file"),
        std::process::id()
    ));
    let f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(&tmp)
        .map_err(|source| HelperError::Io {
            path: tmp.clone(),
            source,
        })?;
    let result = write_and_rename(f, &tmp, path, data);
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

#[cfg(unix)]
fn write_and_rename(
    mut f: std::fs::File,
    tmp: &std::path::Path,
    path: &std::path::Path,
    data: &[u8],
) -> Result<(), HelperError> {
    use std::io::Write;

    f.write_all(data).map_err(|source| HelperError::Io {
        path: tmp.to_path_buf(),
        source,
    })?;
    f.sync_all().map_err(|source| HelperError::Io {
        path: tmp.to_path_buf(),
        source,
    })?;
    drop(f);
    std::fs::rename(tmp, path).map_err(|source| HelperError::Io {
        path: path.to_path_buf(),
        source,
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
    use super::*;

    #[test]
    fn run_command_returns_not_found_for_missing_tool() {
        let err = run_command(
            "yerd-bogus-tool",
            "/usr/bin/this-binary-does-not-exist-xyz",
            ["arg"],
        )
        .unwrap_err();
        assert!(matches!(
            err,
            HelperError::Command {
                reason: CommandReason::NotFound | CommandReason::Spawn(_),
                ..
            }
        ));
    }

    #[test]
    fn run_command_propagates_nonzero_exit() {
        let err = run_command("false", "/usr/bin/false", Vec::<&str>::new()).unwrap_err();
        match err {
            HelperError::Command {
                reason: CommandReason::NonZero(code),
                ..
            } => assert_eq!(code, 1),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn run_command_succeeds_for_true() {
        let out = run_command("true", "/usr/bin/true", Vec::<&str>::new()).unwrap();
        assert!(out.status.success());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn resolve_user_rejects_root_and_unknown_uids() {
        for uid in [0, u32::MAX - 7] {
            assert!(matches!(
                resolve_user(uid),
                Err(HelperError::Validation {
                    reason: ValidationReason::UidInvalid
                })
            ));
        }
    }

    #[test]
    #[cfg(unix)]
    fn atomic_write_writes_and_sets_mode_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("ca.pem");
        atomic_write(&p, b"hello", false).unwrap();
        let contents = std::fs::read(&p).unwrap();
        assert_eq!(contents, b"hello");
        let perms = std::fs::metadata(&p).unwrap().permissions();
        assert_eq!(perms.mode() & 0o777, 0o600);
    }

    #[test]
    #[cfg(unix)]
    fn atomic_write_writes_and_sets_mode_world_readable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("resolver-test");
        atomic_write(&p, b"world readable", true).unwrap();
        let perms = std::fs::metadata(&p).unwrap().permissions();
        assert_eq!(perms.mode() & 0o777, 0o644);
    }

    #[test]
    #[cfg(unix)]
    fn atomic_write_creates_parent_dirs() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a/b/c/file");
        atomic_write(&p, b"x", true).unwrap();
        assert!(p.exists());
    }

    #[test]
    #[cfg(unix)]
    fn atomic_write_replaces_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("file");
        std::fs::write(&p, b"old").unwrap();
        atomic_write(&p, b"new", true).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"new");
    }

    fn leftover_tmps(dir: &std::path::Path) -> Vec<std::ffi::OsString> {
        std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .filter(|n| n.to_string_lossy().contains(".yerd-tmp"))
            .collect()
    }

    #[test]
    #[cfg(unix)]
    fn atomic_write_is_not_blocked_by_a_leftover_tmp() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("file");
        let stale = dir.path().join(".file.yerd-tmp");
        std::fs::write(&stale, b"stale").unwrap();
        atomic_write(&p, b"new", true).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"new");
        assert_eq!(std::fs::read(&stale).unwrap(), b"stale");
    }

    #[test]
    #[cfg(unix)]
    fn atomic_write_removes_tmp_when_rename_fails() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("file");
        std::fs::create_dir(&p).unwrap();
        std::fs::write(p.join("child"), b"x").unwrap();
        assert!(atomic_write(&p, b"new", true).is_err());
        assert!(leftover_tmps(dir.path()).is_empty());
        std::fs::remove_dir_all(&p).unwrap();
        atomic_write(&p, b"new", true).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"new");
        assert!(leftover_tmps(dir.path()).is_empty());
    }
}
