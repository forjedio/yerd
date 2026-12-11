//! Reap site processes a previous daemon run left behind.
//!
//! Every spawn writes `{state}/site-processes/<site>/<name>.pid` holding the
//! process-group id and the marker from
//! [`yerd_core::site_process::process_marker`], and a driver removes it only
//! once the whole group is gone. A pidfile found at startup therefore names a
//! group orphaned by a daemon crash. [`reap`] runs before any listener or
//! reconcile, so no process of this run can be mistaken for an orphan.
//!
//! A group is signalled only when its leader's live command line contains the
//! recorded marker: the leader is the outer shell running the launch script,
//! which keeps the marker in its argv for the process's whole life, so a
//! reused PID running anything else is left alone. A group verified at
//! SIGTERM time that is still alive after the grace is SIGKILLed whether or not
//! its leader survived, since a dead leader can no longer be re-checked but
//! the group was owned when it was signalled.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use yerd_platform::{PlatformDirs, ProcessTable};

use super::spawn::{parse_pidfile, root_dir};

/// How long an orphaned group gets to exit after SIGTERM before SIGKILL.
const REAP_GRACE: Duration = Duration::from_secs(5);

/// Poll interval while waiting for signalled groups to exit.
const REAP_POLL: Duration = Duration::from_millis(100);

/// Every `*.pid` under `{state}/site-processes/<site>/`.
fn pidfiles(dirs: &PlatformDirs) -> Vec<PathBuf> {
    let Ok(sites) = std::fs::read_dir(root_dir(dirs)) else {
        return Vec::new();
    };
    sites
        .filter_map(Result::ok)
        .filter_map(|site| std::fs::read_dir(site.path()).ok())
        .flat_map(|entries| entries.filter_map(Result::ok).map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "pid"))
        .collect()
}

/// Wait up to `grace` for every group in `pgids` to go.
fn wait_gone(table: &dyn ProcessTable, pgids: &[u32], grace: Duration) {
    let deadline = Instant::now() + grace;
    while pgids.iter().any(|pgid| table.group_alive(*pgid)) && Instant::now() < deadline {
        std::thread::sleep(REAP_POLL);
    }
}

/// Reap orphans through `table`: SIGTERM every group whose leader still runs
/// the recorded marker, wait up to `grace` for those groups to go, SIGKILL any
/// that remain and wait up to `grace` again. A pidfile is deleted once its
/// group is gone; one whose group is still alive is kept (and logged) for the
/// next startup, whether it survived SIGKILL or its leader is gone so it
/// could not be verified and was left alone. Malformed pidfiles, and those
/// whose PID now runs something else (so the old group is gone), are deleted.
/// Blocking. Returns the signalled process-group ids.
pub fn reap_with(table: &dyn ProcessTable, dirs: &PlatformDirs, grace: Duration) -> Vec<u32> {
    let mut owned = Vec::new();
    let mut records = Vec::new();
    for path in pidfiles(dirs) {
        let Some((pgid, verified)) = inspect_pidfile(table, &path) else {
            continue;
        };
        if verified && !owned.contains(&pgid) {
            owned.push(pgid);
        }
        records.push((pgid, path));
    }
    for pgid in &owned {
        tracing::info!(
            pgid,
            "stopping an orphaned site process from a previous daemon run"
        );
        table.signal_group(*pgid, false);
    }
    wait_gone(table, &owned, grace);
    let stubborn: Vec<u32> = owned
        .iter()
        .copied()
        .filter(|pgid| table.group_alive(*pgid))
        .collect();
    for pgid in &stubborn {
        tracing::warn!(
            pgid,
            "orphaned site process ignored its stop signal; killing it"
        );
        table.signal_group(*pgid, true);
    }
    wait_gone(table, &stubborn, grace);
    remove_gone_pidfiles(table, records, &stubborn);
    owned
}

/// Reads one pidfile: its group id and whether the leader still runs the
/// recorded marker. `None` (after deleting it) for a malformed pidfile, an
/// unsignallable id, or a PID that now runs something else.
fn inspect_pidfile(table: &dyn ProcessTable, path: &std::path::Path) -> Option<(u32, bool)> {
    let parsed = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| parse_pidfile(&text));
    let Some((pgid, marker)) = parsed else {
        let _ = std::fs::remove_file(path);
        return None;
    };
    if yerd_platform::pure::process_signal::signal_target(pgid).is_none() {
        let _ = std::fs::remove_file(path);
        return None;
    }
    match table.command_line(pgid) {
        Some(cmdline) if cmdline.contains(&marker) => Some((pgid, true)),
        Some(_) => {
            let _ = std::fs::remove_file(path);
            None
        }
        None if table.group_alive(pgid) => {
            tracing::warn!(
                pgid,
                path = %path.display(),
                "a site process group from a previous daemon run outlived its leader, so it cannot be verified; leaving it running"
            );
            Some((pgid, false))
        }
        None => Some((pgid, false)),
    }
}

/// Deletes the pidfile of every group that is gone, logging any kept because
/// its group survived SIGKILL.
fn remove_gone_pidfiles(table: &dyn ProcessTable, records: Vec<(u32, PathBuf)>, stubborn: &[u32]) {
    for (pgid, path) in records {
        if table.group_alive(pgid) {
            if stubborn.contains(&pgid) {
                tracing::warn!(pgid, path = %path.display(), "orphaned site process survived SIGKILL; keeping its pidfile");
            }
        } else {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// Reap orphans with the OS process table on the blocking pool.
pub async fn reap(dirs: &PlatformDirs) {
    let dirs = dirs.clone();
    let reaped = tokio::task::spawn_blocking(move || {
        reap_with(&yerd_platform::ActiveProcessTable::new(), &dirs, REAP_GRACE)
    })
    .await;
    if let Err(e) = reaped {
        tracing::warn!(error = %e, "orphaned site process reaping did not complete");
    }
}

/// Delete every pidfile whose group is gone, keeping the rest for the next
/// startup's [`reap`].
pub fn remove_dead_pidfiles(table: &dyn ProcessTable, dirs: &PlatformDirs) {
    for path in pidfiles(dirs) {
        let alive = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| parse_pidfile(&text))
            .is_some_and(|(pgid, _)| table.group_alive(pgid));
        if !alive {
            let _ = std::fs::remove_file(&path);
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::site_processes::spawn::{pid_path, write_pidfile};
    use crate::test_support::{dirs_in, UnkillableTable};
    use yerd_platform::{FakeProcessTable, RecordedSignal};

    const MARKER: &str = "yerd-site-process:app/vite:7";

    fn cmdline() -> String {
        format!(
            "/bin/zsh -lc true {MARKER}; env PATH=... /bin/sh -c \"$YERD_PROCESS_COMMAND\"; exit"
        )
    }

    fn sig(pid: u32, force: bool) -> RecordedSignal {
        RecordedSignal { pid, force }
    }

    #[test]
    fn owned_orphan_gets_term_then_kill_when_stubborn() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        write_pidfile(&pid_path(&dirs, "app", "vite"), 4001, MARKER).unwrap();
        let table = FakeProcessTable::new().with_stubborn_process(4001, &cmdline());

        let reaped = reap_with(&table, &dirs, Duration::from_millis(50));

        assert_eq!(reaped, vec![4001]);
        assert_eq!(table.signals(), vec![sig(4001, false), sig(4001, true)]);
        assert!(pidfiles(&dirs).is_empty());
    }

    #[test]
    fn group_that_outlives_its_leader_gets_a_kill_after_the_grace() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        write_pidfile(&pid_path(&dirs, "app", "vite"), 4002, MARKER).unwrap();
        let table = FakeProcessTable::new().with_process(4002, &cmdline());
        table.set_group_alive(4002, true);

        reap_with(&table, &dirs, Duration::from_millis(50));

        assert_eq!(table.signals(), vec![sig(4002, false), sig(4002, true)]);
        assert!(!table.group_alive(4002));
    }

    #[test]
    fn a_reused_pid_with_another_command_line_is_left_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        write_pidfile(&pid_path(&dirs, "app", "vite"), 4003, MARKER).unwrap();
        let table = FakeProcessTable::new().with_process(4003, "/usr/bin/sleep 60");

        let reaped = reap_with(&table, &dirs, Duration::from_millis(50));

        assert!(reaped.is_empty());
        assert!(table.signals().is_empty());
        assert!(pidfiles(&dirs).is_empty());
    }

    #[test]
    fn malformed_and_reserved_pidfiles_are_removed_without_signals() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let bad = pid_path(&dirs, "app", "bad");
        std::fs::create_dir_all(bad.parent().unwrap()).unwrap();
        std::fs::write(&bad, "not a pid\n").unwrap();
        write_pidfile(&pid_path(&dirs, "app", "init"), 1, MARKER).unwrap();
        let table = FakeProcessTable::new().with_process(1, &cmdline());

        let reaped = reap_with(&table, &dirs, Duration::from_millis(50));

        assert!(reaped.is_empty());
        assert!(table.signals().is_empty());
        assert!(pidfiles(&dirs).is_empty());
    }

    #[test]
    fn a_group_that_survives_sigkill_keeps_its_pidfile() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        write_pidfile(&pid_path(&dirs, "app", "vite"), 4006, MARKER).unwrap();
        let table =
            UnkillableTable::wrap(FakeProcessTable::new().with_stubborn_process(4006, &cmdline()));
        table.set_unkillable(4006, true);

        let reaped = reap_with(&table, &dirs, Duration::from_millis(50));

        assert_eq!(reaped, vec![4006]);
        assert_eq!(table.signals(), vec![sig(4006, false), sig(4006, true)]);
        assert_eq!(pidfiles(&dirs), vec![pid_path(&dirs, "app", "vite")]);
    }

    #[test]
    fn an_unverifiable_group_is_left_alone_and_its_pidfile_kept_while_alive() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        write_pidfile(&pid_path(&dirs, "app", "live"), 4007, MARKER).unwrap();
        write_pidfile(&pid_path(&dirs, "app", "dead"), 4008, MARKER).unwrap();
        let table = FakeProcessTable::new();
        table.set_group_alive(4007, true);

        let reaped = reap_with(&table, &dirs, Duration::from_millis(50));

        assert!(reaped.is_empty());
        assert!(table.signals().is_empty());
        assert_eq!(pidfiles(&dirs), vec![pid_path(&dirs, "app", "live")]);
    }

    #[test]
    fn no_pidfile_directory_is_a_no_op() {
        let tmp = tempfile::tempdir().unwrap();
        let table = FakeProcessTable::new();
        assert!(reap_with(&table, &dirs_in(tmp.path()), Duration::from_millis(10)).is_empty());
    }

    #[test]
    fn remove_dead_pidfiles_keeps_live_groups() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        write_pidfile(&pid_path(&dirs, "app", "live"), 4004, MARKER).unwrap();
        write_pidfile(&pid_path(&dirs, "app", "dead"), 4005, MARKER).unwrap();
        let table = FakeProcessTable::new().with_process(4004, &cmdline());

        remove_dead_pidfiles(&table, &dirs);

        assert_eq!(pidfiles(&dirs), vec![pid_path(&dirs, "app", "live")]);
    }
}
