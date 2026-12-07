//! The per-process driver task.
//!
//! One task owns one child at a time. A `daemon` process is supervised on the
//! `yerd-supervise` state machine (readiness check, restart with backoff,
//! permanent failure after repeated crashes); a `run` process is spawned once
//! and waited on up to the run timeout. Stopping is decided by the process
//! group, not the wrapper shell that leads it: after a graceful signal the
//! driver waits for the whole group to disappear and, once the grace runs out,
//! SIGKILLs the group through the injected [`yerd_platform::ProcessTable`].
//!
//! Before its first spawn a driver waits for every earlier driver of the same
//! slot to finish (`predecessors`), and a deferred driver also waits for the
//! startup launch gate; both waits end early, without spawning, on a stop or
//! a cancelled gate. Every spawn reads the registry's latest launch context.
//! The driver publishes its state on a `watch` channel and sets its `done`
//! flag when it ends, however it ends. A group that survives SIGKILL is never
//! reported as a success or respawned over: the driver fails, keeps the
//! pidfile, and holds `done` back until the group is gone, so a successor in
//! the same slot never overlaps it.
//!
//! A driver also refuses to overwrite a pidfile whose group is still alive:
//! before its first spawn, if the process's pidfile names a live group that
//! is ours or whose ownership cannot be checked (its leader is gone), it waits
//! for that group to go, re-checking every second and ending early on a stop
//! or shutdown, and fails after [`OLD_GROUP_WAIT`] rather than lose track of
//! it. A pidfile whose PID now runs something else is overwritten.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use tokio::sync::watch;
use yerd_core::site_process::{
    process_marker, readiness_decision, ProcessKind, ReadyCheck, SiteProcess, SiteProcessDefaults,
    StopSignal,
};
use yerd_core::Language;
use yerd_i18n::tr;
use yerd_ipc::ProcessRunState;
use yerd_supervise::{
    transition, Action, ChildHandle, Clock, Elapsed, Event, ExitReason, GracefulSignal, KillSignal,
    PoolState, ProcessSpawner, StopProtocol, SupervisorPolicy,
};

use super::probe::{file_ready, ReadyProbe};
use super::spawn;
use super::{LaunchGate, Shared};

/// How often a starting or stopping process is re-checked.
const POLL: Duration = Duration::from_millis(100);

/// How long to wait for a group to vanish after SIGKILL before giving up on it
/// (the pidfile is then kept for the next startup's orphan reaper).
pub(crate) const KILL_WAIT: Duration = Duration::from_secs(5);

/// How often a driver whose group survived SIGKILL re-checks it before
/// reporting itself done.
const LINGER_POLL: Duration = Duration::from_secs(1);

/// How long a driver waits for a live group named by its old pidfile before
/// failing.
pub(crate) const OLD_GROUP_WAIT: Duration = Duration::from_secs(30);

/// Log lines carried with a failure.
pub const FAILURE_TAIL_LINES: usize = 20;

/// A driver's published state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessSnapshot {
    /// The run state.
    pub state: ProcessRunState,
    /// The process-group leader while a child is alive.
    pub pid: Option<u32>,
    /// Respawns since the driver started.
    pub restarts: u32,
    /// The last exit code seen.
    pub exit_code: Option<i32>,
    /// The last failure, if any.
    pub last_error: Option<String>,
    /// The log tail captured with the last failure.
    pub log_tail: Vec<String>,
}

impl ProcessSnapshot {
    fn starting() -> Self {
        Self {
            state: ProcessRunState::Starting,
            pid: None,
            restarts: 0,
            exit_code: None,
            last_error: None,
            log_tail: Vec::new(),
        }
    }

    /// Whether the driver has reached an outcome a waiter can act on.
    #[must_use]
    pub fn settled(&self) -> bool {
        matches!(
            self.state,
            ProcessRunState::Running
                | ProcessRunState::Exited
                | ProcessRunState::Failed
                | ProcessRunState::Stopped
        )
    }

    /// Whether the outcome is a success: a ready `daemon` or a `run` that
    /// exited 0.
    #[must_use]
    pub fn succeeded(&self) -> bool {
        matches!(
            self.state,
            ProcessRunState::Running | ProcessRunState::Exited
        )
    }
}

/// Called once when a driver gives up for good (a `daemon` after repeated
/// crashes, or a failed `run`).
pub type GaveUpHook = Box<dyn FnOnce(&ProcessSnapshot) + Send + Sync>;

/// What a new driver runs.
pub struct DriverSpec {
    /// The driver's id, from the registry's counter.
    pub id: u64,
    /// The site name.
    pub site: String,
    /// The definition.
    pub process: SiteProcess,
    /// The site's document root.
    pub root: PathBuf,
    /// `done` flags of every earlier driver of this slot.
    pub predecessors: Vec<watch::Receiver<bool>>,
    /// Wait for the startup launch gate before the first spawn.
    pub deferred: bool,
}

/// The registry's handle on a driver.
pub struct DriverHandle {
    /// Unique per registry.
    pub id: u64,
    /// The definition the driver runs.
    pub process: SiteProcess,
    /// Set to `true` to stop the driver.
    pub stop: watch::Sender<bool>,
    /// The driver's state.
    pub snapshot: watch::Receiver<ProcessSnapshot>,
    /// Turns `true` once the driver has ended and its process group is gone.
    pub done: watch::Receiver<bool>,
    /// The `done` flags this driver waits on before its first spawn.
    pub waits_on: Vec<watch::Receiver<bool>>,
    /// The stop grace captured when the driver started, which it uses for
    /// every stop.
    pub stop_grace: Duration,
}

impl DriverHandle {
    /// Ask the driver to stop.
    pub fn request_stop(&self) {
        self.stop.send_replace(true);
    }

    /// Whether a stop was requested.
    #[must_use]
    pub fn stop_requested(&self) -> bool {
        *self.stop.borrow()
    }

    /// Whether the driver has ended.
    #[must_use]
    pub fn is_done(&self) -> bool {
        *self.done.borrow()
    }

    /// Whether the driver is still in service: not done and not stopping.
    #[must_use]
    pub fn is_live(&self) -> bool {
        !self.is_done() && !self.stop_requested()
    }
}

/// Sets the driver's `done` flag when dropped, so it is set however the task
/// ends (including an abort).
struct DoneGuard(watch::Sender<bool>);

impl Drop for DoneGuard {
    fn drop(&mut self) {
        self.0.send_replace(true);
    }
}

/// Start a driver task.
pub(crate) fn spawn_driver<S, C, P>(
    shared: &Arc<Shared<S, C, P>>,
    spec: DriverSpec,
    on_gave_up: Option<GaveUpHook>,
) -> DriverHandle
where
    S: ProcessSpawner,
    C: Clock,
    P: ReadyProbe,
{
    let id = spec.id;
    let (stop_tx, stop_rx) = watch::channel(false);
    let (snap_tx, snap_rx) = watch::channel(ProcessSnapshot::starting());
    let (done_tx, done_rx) = watch::channel(false);
    let process = spec.process.clone();
    let waits_on = spec.predecessors.clone();
    let stop_grace = process.effective_stop_grace(&shared.defaults());
    let driver = Driver {
        shared: Arc::clone(shared),
        spec,
        stop: stop_rx,
        snap: snap_tx,
        on_gave_up,
        restarts: 0,
        stray: None,
        stop_grace,
    };
    tokio::spawn(async move {
        let _done = DoneGuard(done_tx);
        driver.run().await;
    });
    DriverHandle {
        id,
        process,
        stop: stop_tx,
        snapshot: snap_rx,
        done: done_rx,
        waits_on,
        stop_grace,
    }
}

/// How a group ended after [`Driver::terminate`].
struct Terminated {
    reason: Option<ExitReason>,
    killed: bool,
    gone: bool,
}

struct Driver<S: ProcessSpawner, C: Clock, P: ReadyProbe> {
    shared: Arc<Shared<S, C, P>>,
    spec: DriverSpec,
    stop: watch::Receiver<bool>,
    snap: watch::Sender<ProcessSnapshot>,
    on_gave_up: Option<GaveUpHook>,
    restarts: u32,
    stray: Option<u32>,
    stop_grace: Duration,
}

/// What [`Driver::await_old_group`] found.
enum OldGroup {
    Clear,
    Stopped,
    Stuck(u32),
    Unreadable(String),
}

/// Resolves once `stop` is `true` or its sender is gone.
async fn stop_signalled(stop: &mut watch::Receiver<bool>) {
    let _ = stop.wait_for(|s| *s).await;
}

/// Resolves once the launch gate is cancelled.
async fn gate_cancelled(gate: &mut watch::Receiver<LaunchGate>) {
    if gate
        .wait_for(|g| *g == LaunchGate::Cancelled)
        .await
        .is_err()
    {
        std::future::pending::<()>().await;
    }
}

fn graceful(signal: StopSignal) -> StopProtocol {
    StopProtocol::GroupSignal(match signal {
        StopSignal::Term => GracefulSignal::Term,
        StopSignal::Int => GracefulSignal::Int,
        StopSignal::Quit => GracefulSignal::Quit,
    })
}

fn exit_code(reason: ExitReason) -> Option<i32> {
    match reason {
        ExitReason::Code(code) => Some(code),
        _ => None,
    }
}

impl<S, C, P> Driver<S, C, P>
where
    S: ProcessSpawner,
    C: Clock,
    P: ReadyProbe,
{
    async fn run(mut self) {
        if !self.pre_spawn_waits().await {
            self.publish_stopped();
            return;
        }
        match self.await_old_group().await {
            OldGroup::Clear => {}
            OldGroup::Stopped => {
                self.publish_stopped();
                return;
            }
            OldGroup::Unreadable(message) => {
                let name = self.spec.process.name().to_owned();
                self.give_up(tr!(
                    self.lang(),
                    "daemon-processes-pidfile-unreadable",
                    name = name,
                    message = message
                ))
                .await;
                return;
            }
            OldGroup::Stuck(pgid) => {
                let name = self.spec.process.name().to_owned();
                self.give_up(tr!(
                    self.lang(),
                    "daemon-processes-old-group-stuck",
                    name = name,
                    pgid = pgid.to_string(),
                    seconds = OLD_GROUP_WAIT.as_secs().to_string()
                ))
                .await;
                return;
            }
        }
        match self.spec.process.kind() {
            ProcessKind::Run => self.run_once().await,
            ProcessKind::Daemon => self.supervise().await,
        }
        self.linger().await;
    }

    /// Hold the driver open while a group that survived SIGKILL is still
    /// alive, then drop its pidfile.
    async fn linger(&self) {
        let Some(pgid) = self.stray else {
            return;
        };
        while self.shared.table.group_alive(pgid) {
            tokio::time::sleep(LINGER_POLL).await;
        }
        self.remove_pidfile().await;
    }

    /// Record how cleaning up `pgid` ended: drop the pidfile once the group is
    /// gone, or remember the group so [`Self::linger`] waits it out.
    async fn cleaned(&mut self, pgid: u32, gone: bool) {
        if gone {
            self.remove_pidfile().await;
        } else {
            self.stray = Some(pgid);
        }
    }

    fn now(&self) -> Instant {
        self.shared.clock.now()
    }

    fn lang(&self) -> Language {
        self.shared.lang()
    }

    fn could_not_read(&self, shown: &str, error: &dyn std::fmt::Display) -> String {
        tr!(
            self.lang(),
            "daemon-processes-read-failed",
            path = shown,
            error = error.to_string()
        )
    }

    fn since(&self, start: Instant) -> Duration {
        self.now().saturating_duration_since(start)
    }

    fn stop_flag(&self) -> bool {
        *self.stop.borrow()
    }

    fn protocol(&self) -> StopProtocol {
        graceful(self.spec.process.stop_signal())
    }

    fn publish(&self, f: impl FnOnce(&mut ProcessSnapshot)) {
        self.snap.send_modify(f);
    }

    fn publish_stopped(&self) {
        self.publish(|s| {
            s.state = ProcessRunState::Stopped;
            s.pid = None;
        });
    }

    async fn failure_tail(&self) -> Vec<String> {
        let Some(dirs) = self.shared.launch_dirs() else {
            return Vec::new();
        };
        let path = spawn::log_path(&dirs, &self.spec.site, self.spec.process.name());
        tokio::task::spawn_blocking(move || spawn::read_tail(&path, FAILURE_TAIL_LINES))
            .await
            .unwrap_or_default()
    }

    fn pid_path(&self) -> Option<PathBuf> {
        self.shared
            .launch_dirs()
            .map(|dirs| spawn::pid_path(&dirs, &self.spec.site, self.spec.process.name()))
    }

    async fn remove_pidfile(&self) {
        if let Some(path) = self.pid_path() {
            let _ = tokio::task::spawn_blocking(move || std::fs::remove_file(path)).await;
        }
    }

    /// Wait for every predecessor's `done` and, when deferred, the launch gate.
    /// `false` when a stop, shutdown or cancelled gate arrived first.
    async fn pre_spawn_waits(&mut self) -> bool {
        let mut gate = self.shared.gate.subscribe();
        let predecessors = std::mem::take(&mut self.spec.predecessors);
        for mut done in predecessors {
            tokio::select! {
                _ = done.wait_for(|d| *d) => {}
                () = stop_signalled(&mut self.stop) => return false,
                () = gate_cancelled(&mut gate) => return false,
            }
        }
        if self.spec.deferred {
            tokio::select! {
                r = gate.wait_for(|g| *g != LaunchGate::Closed) => {
                    if !matches!(r.as_deref(), Ok(LaunchGate::Open)) {
                        return false;
                    }
                }
                () = stop_signalled(&mut self.stop) => return false,
            }
        }
        !self.stop_flag() && !self.shared.is_shutting_down()
    }

    /// The live group an existing pidfile for this process names, when it is
    /// ours (its leader still carries a marker) or cannot be checked (its
    /// leader is gone). `Ok(None)` when there is no pidfile, it is malformed,
    /// the group is gone, or its PID now runs something else. `Err` when the
    /// pidfile exists but cannot be read, so it is never taken for absent and
    /// overwritten.
    async fn old_group(&self) -> Result<Option<u32>, String> {
        let Some(path) = self.pid_path() else {
            return Ok(None);
        };
        let shown = path.display().to_string();
        let read = tokio::task::spawn_blocking(move || std::fs::read_to_string(path))
            .await
            .map_err(|e| self.could_not_read(&shown, &e))?;
        let text = match read {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(self.could_not_read(&shown, &e)),
        };
        let Some((pgid, marker)) = spawn::parse_pidfile(&text) else {
            return Ok(None);
        };
        let owned_or_unknown = self
            .shared
            .table
            .command_line(pgid)
            .map_or(true, |cmdline| cmdline.contains(&marker));
        Ok((owned_or_unknown && self.shared.table.group_alive(pgid)).then_some(pgid))
    }

    /// Wait for a live group named by this process's old pidfile to go
    /// before the first spawn would overwrite that pidfile. An unreadable
    /// pidfile is retried the same way and fails the start if it stays
    /// unreadable, keeping the file.
    async fn await_old_group(&mut self) -> OldGroup {
        let start = self.now();
        loop {
            let pgid = match self.old_group().await {
                Ok(None) => return OldGroup::Clear,
                Ok(Some(pgid)) => Ok(pgid),
                Err(message) => Err(message),
            };
            if self.since(start) >= OLD_GROUP_WAIT {
                return match pgid {
                    Ok(pgid) => OldGroup::Stuck(pgid),
                    Err(message) => OldGroup::Unreadable(message),
                };
            }
            tokio::select! {
                () = tokio::time::sleep(LINGER_POLL) => {}
                () = stop_signalled(&mut self.stop) => return OldGroup::Stopped,
            }
            if self.shared.is_shutting_down() {
                return OldGroup::Stopped;
            }
        }
    }

    /// Spawn the child and write its pidfile, with the log and pidfile work on
    /// the blocking pool. `fresh` moves the previous log to `<name>.log.1` and
    /// starts a new one. `Ok(None)` when a stop or shutdown arrived while the
    /// log was being prepared, so nothing was spawned. The child's group is
    /// published in the snapshot as soon as it exists, before the pidfile is
    /// written, so a forced shutdown can always reach it.
    async fn spawn_child(&self, fresh: bool) -> Result<Option<S::Child>, String> {
        let ctx = self
            .shared
            .launch_ctx()
            .ok_or_else(|| tr!(self.lang(), "daemon-processes-no-launch-env"))?;
        let name = self.spec.process.name();
        let marker = process_marker(&self.spec.site, name, &ctx.boot_id);
        let cmd = spawn::build_command(
            &ctx.shell,
            &self.spec.root,
            &self.spec.process,
            &marker,
            &ctx.shim_dir,
            spawn::path_append(ctx.cargo_bin.as_deref(), &ctx.shim_dir),
            &ctx.plan,
        )
        .map_err(|e| {
            tr!(
                self.lang(),
                "daemon-processes-build-failed",
                error = e.to_string()
            )
        })?;
        let log = spawn::log_path(&ctx.dirs, &self.spec.site, name);
        let cmd = tokio::task::spawn_blocking(move || {
            let mut cmd = cmd;
            spawn::attach_log(&mut cmd, &log, fresh).map(|()| cmd)
        })
        .await
        .map_err(|e| {
            tr!(
                self.lang(),
                "daemon-processes-log-failed",
                error = e.to_string()
            )
        })?
        .map_err(|e| {
            tr!(
                self.lang(),
                "daemon-processes-log-failed",
                error = e.to_string()
            )
        })?;
        if self.stop_flag() || self.shared.is_shutting_down() {
            return Ok(None);
        }
        let child = self.shared.spawner.spawn(cmd).map_err(|e| {
            tr!(
                self.lang(),
                "daemon-processes-spawn-failed",
                error = e.to_string()
            )
        })?;
        let pidfile = spawn::pid_path(&ctx.dirs, &self.spec.site, name);
        let pgid = child.id();
        self.publish(|s| s.pid = Some(pgid));
        let written = {
            let pidfile = pidfile.clone();
            tokio::task::spawn_blocking(move || spawn::write_pidfile(&pidfile, pgid, &marker)).await
        };
        if let Ok(Err(e)) = written {
            tracing::warn!(path = %pidfile.display(), error = %e, "could not write a site process pidfile");
        }
        Ok(Some(child))
    }

    /// Gracefully stop `child`'s group, wait for the whole group to go, and
    /// SIGKILL it once `grace` passes.
    async fn terminate(&self, child: &mut S::Child, grace: Duration) -> Terminated {
        let pgid = child.id();
        let protocol = self.protocol();
        let _ = child.kill(KillSignal::Term, protocol).await;
        let start = self.now();
        let mut reason = None;
        loop {
            if reason.is_some() && !self.shared.table.group_alive(pgid) {
                return Terminated {
                    reason,
                    killed: false,
                    gone: true,
                };
            }
            if self.since(start) >= grace {
                break;
            }
            reason = self.poll_exit(child, reason).await;
        }
        self.shared.table.signal_group(pgid, true);
        let _ = child.kill(KillSignal::Kill, protocol).await;
        let killed_at = self.now();
        loop {
            if reason.is_some() && !self.shared.table.group_alive(pgid) {
                return Terminated {
                    reason,
                    killed: true,
                    gone: true,
                };
            }
            if self.since(killed_at) >= KILL_WAIT {
                tracing::warn!(
                    site = %self.spec.site,
                    process = %self.spec.process.name(),
                    pgid,
                    "site process group survived SIGKILL; leaving its pidfile for the next start"
                );
                return Terminated {
                    reason,
                    killed: true,
                    gone: false,
                };
            }
            reason = self.poll_exit(child, reason).await;
        }
    }

    /// Wait up to one poll interval for the leader to exit, keeping an exit
    /// already seen.
    async fn poll_exit(
        &self,
        child: &mut S::Child,
        seen: Option<ExitReason>,
    ) -> Option<ExitReason> {
        if seen.is_some() {
            tokio::time::sleep(POLL).await;
            return seen;
        }
        tokio::select! {
            r = child.wait() => Some(r.unwrap_or(ExitReason::Unknown)),
            () = tokio::time::sleep(POLL) => None,
        }
    }

    /// SIGKILL whatever is left of `pgid` after its leader exited on its own,
    /// so nothing the process started outlives it.
    async fn reap_strays(&self, pgid: u32) -> bool {
        if !self.shared.table.group_alive(pgid) {
            return true;
        }
        self.shared.table.signal_group(pgid, true);
        let start = self.now();
        while self.shared.table.group_alive(pgid) {
            if self.since(start) >= KILL_WAIT {
                return false;
            }
            tokio::time::sleep(POLL).await;
        }
        true
    }

    async fn give_up(&mut self, message: String) {
        let tail = self.failure_tail().await;
        self.fail(message, tail);
    }

    /// Publish `Failed` with `message` and `tail`, and fire the gave-up hook.
    fn fail(&mut self, message: String, tail: Vec<String>) {
        self.publish(|s| {
            s.state = ProcessRunState::Failed;
            s.pid = None;
            s.last_error = Some(message);
            s.log_tail = tail;
        });
        if let Some(hook) = self.on_gave_up.take() {
            let snapshot = self.snap.borrow().clone();
            hook(&snapshot);
        }
    }

    async fn run_once(&mut self) {
        let defaults = self.shared.defaults();
        if self.stop_flag() || self.shared.is_shutting_down() {
            self.publish_stopped();
            return;
        }
        let mut child = match self.spawn_child(true).await {
            Ok(Some(child)) => child,
            Ok(None) => {
                self.publish_stopped();
                return;
            }
            Err(message) => {
                self.give_up(message).await;
                return;
            }
        };
        let pgid = child.id();
        self.publish(|s| {
            s.state = ProcessRunState::Starting;
            s.pid = Some(pgid);
        });
        let grace = self.stop_grace;
        let timeout = defaults.run_timeout();
        let outcome = tokio::select! {
            r = child.wait() => Ok(r.unwrap_or(ExitReason::Unknown)),
            () = tokio::time::sleep(timeout) => Err(true),
            () = stop_signalled(&mut self.stop) => Err(false),
        };
        match outcome {
            Ok(reason) => {
                let gone = self.reap_strays(pgid).await;
                self.cleaned(pgid, gone).await;
                self.publish(|s| s.exit_code = exit_code(reason));
                let name = self.spec.process.name().to_owned();
                if !gone {
                    self.give_up(tr!(
                        self.lang(),
                        "daemon-processes-strays-survived",
                        name = name.as_str()
                    ))
                    .await;
                } else if reason == ExitReason::Code(0) {
                    self.publish(|s| {
                        s.state = ProcessRunState::Exited;
                        s.pid = None;
                    });
                } else {
                    self.give_up(tr!(
                        self.lang(),
                        "daemon-processes-failed",
                        name = name,
                        reason = reason.to_string()
                    ))
                    .await;
                }
            }
            Err(timed_out) => {
                let ended = self.terminate(&mut child, grace).await;
                self.cleaned(pgid, ended.gone).await;
                if timed_out {
                    self.give_up(tr!(
                        self.lang(),
                        "daemon-processes-run-timeout",
                        name = self.spec.process.name(),
                        seconds = timeout.as_secs().to_string()
                    ))
                    .await;
                } else {
                    self.publish_stopped();
                }
            }
        }
    }

    fn policy(&self, defaults: &SiteProcessDefaults) -> SupervisorPolicy {
        let ready_window =
            yerd_core::site_process::ready_window(&self.spec.process, defaults.alive());
        SupervisorPolicy {
            health_check_window: ready_window,
            stop_grace: self.stop_grace,
            ..SupervisorPolicy::site_process()
        }
    }

    /// Why the managed Laravel Go server must not spawn now (see
    /// [`super::GoPreflight`]); `None` for every other process.
    async fn go_block_reason(&self) -> Option<String> {
        if yerd_core::laravel_app::managed_server_of(&self.spec.process)
            != Some(yerd_core::laravel_app::AppFramework::Go)
        {
            return None;
        }
        let dirs = self.shared.launch_dirs()?;
        self.shared
            .go_preflight
            .block_reason(&dirs, &self.work_dir(), self.lang())
            .await
    }

    #[allow(clippy::too_many_lines)]
    async fn supervise(&mut self) {
        let defaults = self.shared.defaults();
        let policy = self.policy(&defaults);
        let mut fsm = PoolState::Stopped;
        let mut action = step(&mut fsm, Event::EnsureRequested, &policy);
        let mut child: Option<S::Child> = None;
        let mut started = self.now();
        let mut baseline = None;
        let mut first = true;
        loop {
            match action {
                Action::Spawn => {
                    if self.stop_flag() || self.shared.is_shutting_down() {
                        self.publish_stopped();
                        return;
                    }
                    if let Some(message) = self.go_block_reason().await {
                        self.fail(message, Vec::new());
                        return;
                    }
                    if !first {
                        self.restarts += 1;
                    }
                    let restarts = self.restarts;
                    baseline = self.readiness_file_state().await;
                    let spawned = self.spawn_child(first).await;
                    first = false;
                    started = self.now();
                    match spawned {
                        Ok(None) => {
                            self.publish_stopped();
                            return;
                        }
                        Ok(Some(c)) => {
                            let pid = c.id();
                            child = Some(c);
                            self.publish(|s| {
                                s.state = ProcessRunState::Starting;
                                s.pid = Some(pid);
                                s.restarts = restarts;
                            });
                            action = step(&mut fsm, Event::SpawnSucceeded { pid }, &policy);
                        }
                        Err(message) => {
                            self.publish(|s| {
                                s.pid = None;
                                s.restarts = restarts;
                                s.last_error = Some(message);
                            });
                            action = step(
                                &mut fsm,
                                Event::Crashed {
                                    reason: ExitReason::Unknown,
                                },
                                &policy,
                            );
                        }
                    }
                }
                Action::HealthCheck => {
                    let Some(c) = child.as_mut() else {
                        action = step(
                            &mut fsm,
                            Event::Crashed {
                                reason: ExitReason::Unknown,
                            },
                            &policy,
                        );
                        continue;
                    };
                    let event = self.health_check(c, started, baseline, &defaults).await;
                    if let Event::Crashed { reason } = event {
                        let pgid = c.id();
                        child = None;
                        if !self.on_crash(pgid, reason).await {
                            self.give_up_on_stray().await;
                            return;
                        }
                    }
                    action = step(&mut fsm, event, &policy);
                }
                Action::Kill {
                    signal: KillSignal::Term,
                } => {
                    let Some(mut c) = child.take() else {
                        self.publish_stopped();
                        return;
                    };
                    let stopping = matches!(fsm, PoolState::Stopping { .. });
                    if stopping {
                        self.publish(|s| s.state = ProcessRunState::Stopping);
                    }
                    let ended = self.terminate(&mut c, policy.stop_grace).await;
                    self.cleaned(c.id(), ended.gone).await;
                    if stopping {
                        if ended.killed {
                            let _ = step(
                                &mut fsm,
                                Event::StopTick {
                                    elapsed_since_stopping: Elapsed(policy.stop_grace),
                                },
                                &policy,
                            );
                        }
                        let _ = step(&mut fsm, Event::StopComplete, &policy);
                        self.publish(|s| {
                            s.state = ProcessRunState::Stopped;
                            s.pid = None;
                            s.exit_code = ended.reason.and_then(exit_code);
                        });
                        return;
                    }
                    if !ended.gone {
                        self.give_up_on_stray().await;
                        return;
                    }
                    let reason = ended.reason.unwrap_or(ExitReason::Unknown);
                    let message = tr!(
                        self.lang(),
                        "daemon-processes-not-ready",
                        seconds = policy.health_check_window.as_secs().to_string()
                    );
                    self.publish(|s| {
                        s.pid = None;
                        s.last_error = Some(message);
                    });
                    action = step(&mut fsm, Event::Crashed { reason }, &policy);
                }
                Action::Kill {
                    signal: KillSignal::Kill,
                } => {
                    if let Some(c) = child.as_mut() {
                        self.shared.table.signal_group(c.id(), true);
                        let _ = c.kill(KillSignal::Kill, self.protocol()).await;
                    }
                    action = Action::None;
                }
                Action::Backoff { wait } => {
                    self.publish(|s| {
                        s.state = ProcessRunState::Starting;
                        s.pid = None;
                    });
                    action = tokio::select! {
                        () = tokio::time::sleep(wait) => step(&mut fsm, Event::BackoffElapsed, &policy),
                        () = stop_signalled(&mut self.stop) => step(&mut fsm, Event::StopRequested, &policy),
                    };
                }
                Action::EmitError(_) => {
                    let message = self.snap.borrow().last_error.clone().unwrap_or_else(|| {
                        tr!(
                            self.lang(),
                            "daemon-processes-kept-failing",
                            name = self.spec.process.name()
                        )
                    });
                    self.give_up(message).await;
                    return;
                }
                Action::None => {
                    let PoolState::Running { pid } = fsm else {
                        self.publish_stopped();
                        return;
                    };
                    self.publish(|s| {
                        s.state = ProcessRunState::Running;
                        s.pid = Some(pid);
                    });
                    let Some(c) = child.as_mut() else {
                        action = step(
                            &mut fsm,
                            Event::Crashed {
                                reason: ExitReason::Unknown,
                            },
                            &policy,
                        );
                        continue;
                    };
                    let event = tokio::select! {
                        r = c.wait() => Event::Crashed { reason: r.unwrap_or(ExitReason::Unknown) },
                        () = stop_signalled(&mut self.stop) => Event::StopRequested,
                    };
                    if let Event::Crashed { reason } = event {
                        let pgid = c.id();
                        child = None;
                        if !self.on_crash(pgid, reason).await {
                            self.give_up_on_stray().await;
                            return;
                        }
                    }
                    action = step(&mut fsm, event, &policy);
                }
            }
        }
    }

    /// Fail for good because the last group survived SIGKILL: respawning
    /// would run a second copy beside it.
    async fn give_up_on_stray(&mut self) {
        let name = self.spec.process.name().to_owned();
        self.give_up(tr!(
            self.lang(),
            "daemon-processes-restart-strays",
            name = name
        ))
        .await;
    }

    /// The readiness file's modification time just before a spawn, when the
    /// process waits on one. `None` when it has no file readiness or the file
    /// is absent.
    async fn readiness_file_state(&self) -> Option<SystemTime> {
        let yerd_core::site_process::Readiness::File(path) = self.spec.process.readiness()? else {
            return None;
        };
        self.shared
            .probe
            .file_mtime(&self.work_dir().join(path))
            .await
    }

    fn work_dir(&self) -> PathBuf {
        self.spec.root.join(self.spec.process.cwd().unwrap_or(""))
    }

    /// One readiness step: the event to feed for `child`, racing its exit and
    /// a stop. A readiness file only counts once it differs from `baseline`,
    /// its state just before the spawn (see [`super::probe::file_ready`]).
    async fn health_check(
        &mut self,
        child: &mut S::Child,
        started: Instant,
        baseline: Option<SystemTime>,
        defaults: &SiteProcessDefaults,
    ) -> Event {
        let elapsed = self.since(started);
        let check = readiness_decision(
            self.spec.process.readiness(),
            elapsed,
            true,
            defaults.alive(),
        );
        let probe = Arc::clone(&self.shared);
        let cwd = self.work_dir();
        let ready = async move {
            match check {
                ReadyCheck::Ready => true,
                ReadyCheck::NotYet => false,
                ReadyCheck::ProbeTcp(port) => probe.probe.tcp(port).await,
                ReadyCheck::ProbeFile(path) => {
                    file_ready(baseline, probe.probe.file_mtime(&cwd.join(path)).await)
                }
            }
        };
        let ready = tokio::select! {
            ok = ready => ok,
            r = child.wait() => return Event::Crashed { reason: r.unwrap_or(ExitReason::Unknown) },
            () = stop_signalled(&mut self.stop) => return Event::StopRequested,
        };
        if ready {
            return Event::HealthCheckOk;
        }
        tokio::select! {
            r = child.wait() => Event::Crashed { reason: r.unwrap_or(ExitReason::Unknown) },
            () = stop_signalled(&mut self.stop) => Event::StopRequested,
            () = tokio::time::sleep(POLL) => Event::HealthCheckTick {
                elapsed_since_starting: Elapsed(self.since(started)),
            },
        }
    }

    /// An unrequested exit: SIGKILL the rest of the group before any respawn
    /// and record why. `false` when the group survived SIGKILL.
    async fn on_crash(&mut self, pgid: u32, reason: ExitReason) -> bool {
        let gone = self.reap_strays(pgid).await;
        self.cleaned(pgid, gone).await;
        let tail = self.failure_tail().await;
        let message = tr!(
            self.lang(),
            "daemon-processes-exited",
            name = self.spec.process.name(),
            reason = reason.to_string()
        );
        self.publish(|s| {
            s.pid = None;
            s.exit_code = exit_code(reason);
            s.last_error = Some(message);
            s.log_tail = tail;
        });
        gone
    }
}

fn step(fsm: &mut PoolState, event: Event, policy: &SupervisorPolicy) -> Action {
    let (next, action) = transition(*fsm, event, policy);
    *fsm = next;
    action
}
