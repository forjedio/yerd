//! `ProcessTable` trait - best-effort process inspection and signalling.
//!
//! Used to reap processes a previous daemon run left behind (for example a
//! `cloudflared` orphaned by a daemon crash). Like [`crate::SystemMetrics`] it
//! is best-effort and infallible at the type level: a process that is gone,
//! unreadable, or on an unsupported OS simply reads as absent. The caller owns
//! the decision of *which* processes to signal; the OS impls only read and
//! signal.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Read and signal processes by PID.
pub trait ProcessTable {
    /// The full command line of `pid`, arguments joined by single spaces.
    ///
    /// `None` when the process is gone, unreadable, or the OS is unsupported.
    fn command_line(&self, pid: u32) -> Option<String>;

    /// Signal the process group led by `pid`: SIGTERM, or SIGKILL when `force`.
    ///
    /// Refuses pid 0, pid 1, and any pid that does not fit an `i32` without
    /// signalling anything. Failures are ignored.
    fn signal_group(&self, pid: u32, force: bool);

    /// Whether `pid` still exists.
    fn is_alive(&self, pid: u32) -> bool;

    /// Whether any member of the process group `pgid` still exists. A group
    /// can outlive its leader, so this is what a graceful stop waits on.
    ///
    /// Refuses the PIDs `signal_group` refuses, reading them as not alive.
    fn group_alive(&self, pgid: u32) -> bool;
}

/// A signal [`FakeProcessTable`] recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordedSignal {
    /// The group leader PID that was signalled.
    pub pid: u32,
    /// Whether the signal was SIGKILL rather than SIGTERM.
    pub force: bool,
}

/// Test fake: a fixed table of command lines. A process stays alive until it
/// is signalled, except for PIDs marked stubborn, which survive SIGTERM and only
/// die on a forced signal.
///
/// Process groups are tracked separately from their leaders: every added
/// process leads a live group that dies with it, and
/// [`Self::set_group_alive`] can keep a group alive after its leader is gone
/// (until a forced signal).
#[derive(Debug, Default)]
pub struct FakeProcessTable {
    inner: Mutex<FakeInner>,
}

#[derive(Debug, Default)]
struct FakeInner {
    commands: BTreeMap<u32, String>,
    stubborn: BTreeSet<u32>,
    groups: BTreeSet<u32>,
    lingering: BTreeSet<u32>,
    signals: Vec<RecordedSignal>,
}

impl FakeProcessTable {
    /// An empty table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a live process with this command line.
    #[must_use]
    pub fn with_process(self, pid: u32, command_line: &str) -> Self {
        {
            let mut inner = self.guard();
            inner.commands.insert(pid, command_line.to_owned());
            inner.groups.insert(pid);
        }
        self
    }

    /// Add a live process that ignores SIGTERM.
    #[must_use]
    pub fn with_stubborn_process(self, pid: u32, command_line: &str) -> Self {
        {
            let mut inner = self.guard();
            inner.commands.insert(pid, command_line.to_owned());
            inner.groups.insert(pid);
            inner.stubborn.insert(pid);
        }
        self
    }

    /// Keep the group `pgid` alive (`true`), surviving SIGTERM and the death
    /// of its leader until a forced signal, or end it (`false`).
    pub fn set_group_alive(&self, pgid: u32, alive: bool) {
        let mut inner = self.guard();
        if alive {
            inner.groups.insert(pgid);
            inner.lingering.insert(pgid);
        } else {
            inner.groups.remove(&pgid);
            inner.lingering.remove(&pgid);
        }
    }

    /// Every signal sent, in order.
    #[must_use]
    pub fn signals(&self) -> Vec<RecordedSignal> {
        self.guard().signals.clone()
    }

    /// A poisoned lock still holds the recorded state, so recover rather than
    /// propagate: this is a test double, not a correctness boundary.
    fn guard(&self) -> MutexGuard<'_, FakeInner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl ProcessTable for FakeProcessTable {
    fn command_line(&self, pid: u32) -> Option<String> {
        self.guard().commands.get(&pid).cloned()
    }

    fn signal_group(&self, pid: u32, force: bool) {
        if crate::pure::process_signal::signal_target(pid).is_none() {
            return;
        }
        let mut inner = self.guard();
        inner.signals.push(RecordedSignal { pid, force });
        if force || !inner.stubborn.contains(&pid) {
            inner.commands.remove(&pid);
        }
        if force {
            inner.groups.remove(&pid);
            inner.lingering.remove(&pid);
        } else if !inner.lingering.contains(&pid) && !inner.commands.contains_key(&pid) {
            inner.groups.remove(&pid);
        }
    }

    fn is_alive(&self, pid: u32) -> bool {
        self.guard().commands.contains_key(&pid)
    }

    fn group_alive(&self, pgid: u32) -> bool {
        crate::pure::process_signal::signal_target(pgid).is_some()
            && self.guard().groups.contains(&pgid)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn fake_kills_on_term_unless_stubborn() {
        let table = FakeProcessTable::new()
            .with_process(10, "a")
            .with_stubborn_process(11, "b");

        table.signal_group(10, false);
        table.signal_group(11, false);

        assert!(!table.is_alive(10));
        assert!(table.is_alive(11));
        table.signal_group(11, true);
        assert!(!table.is_alive(11));
        assert_eq!(table.signals().len(), 3);
    }

    #[test]
    fn fake_group_follows_its_leader_unless_kept_alive() {
        let table = FakeProcessTable::new()
            .with_process(10, "a")
            .with_stubborn_process(11, "b")
            .with_process(12, "c");
        table.set_group_alive(12, true);

        table.signal_group(10, false);
        table.signal_group(11, false);
        table.signal_group(12, false);

        assert!(!table.group_alive(10));
        assert!(table.group_alive(11));
        assert!(!table.is_alive(12));
        assert!(table.group_alive(12));
        table.signal_group(12, true);
        assert!(!table.group_alive(12));
        assert!(!table.group_alive(99));
        table.set_group_alive(99, true);
        assert!(table.group_alive(99));
        table.set_group_alive(99, false);
        assert!(!table.group_alive(99));
        assert!(!table.group_alive(0));
        assert!(!table.group_alive(1));
    }

    #[test]
    fn fake_refuses_reserved_pids() {
        let table = FakeProcessTable::new().with_process(1, "init");

        table.signal_group(1, true);
        table.signal_group(0, true);

        assert!(table.signals().is_empty());
        assert!(table.is_alive(1));
    }
}
