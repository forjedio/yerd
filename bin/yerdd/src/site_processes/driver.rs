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
//! flag when it ends, however it ends.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use tokio::sync::watch;
use yerd_core::site_process::{
    process_marker, readiness_decision, ProcessKind, ReadyCheck, SiteProcess, SiteProcessDefaults,
    StopSignal,
};
use yerd_ipc::ProcessRunState;
use yerd_supervise::{
    transition, Action, ChildHandle, Clock, Elapsed, Event, ExitReason, GracefulSignal, KillSignal,
    PoolState, ProcessSpawner, StopProtocol, SupervisorPolicy,
};

use super::probe::ReadyProbe;
use super::spawn;
use super::{LaunchGate, Shared};

/// How often a starting or stopping process is re-checked.
const POLL: Duration = Duration::from_millis(100);

/// How long to wait for a group to vanish after SIGKILL before giving up on it
/// (the pidfile is then kept for the next startup's orphan reaper).
const KILL_WAIT: Duration = Duration::from_secs(5);

/// The minimum readiness window; raised to cover a long `delay` readiness.
const MIN_READY_WINDOW: Duration = Duration::from_secs(60);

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
    let driver = Driver {
        shared: Arc::clone(shared),
        spec,
        stop: stop_rx,
        snap: snap_tx,
        on_gave_up,
        restarts: 0,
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
        match self.spec.process.kind() {
            ProcessKind::Run => self.run_once().await,
            ProcessKind::Daemon => self.supervise().await,
        }
    }

    fn now(&self) -> Instant {
        self.shared.clock.now()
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

    fn failure_tail(&self) -> Vec<String> {
        self.shared.launch_dirs().map_or_else(Vec::new, |dirs| {
            spawn::read_tail(
                &spawn::log_path(&dirs, &self.spec.site, self.spec.process.name()),
                FAILURE_TAIL_LINES,
            )
        })
    }

    fn pid_path(&self) -> Option<PathBuf> {
        self.shared
            .launch_dirs()
            .map(|dirs| spawn::pid_path(&dirs, &self.spec.site, self.spec.process.name()))
    }

    fn remove_pidfile(&self) {
        if let Some(path) = self.pid_path() {
            let _ = std::fs::remove_file(path);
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

    /// Spawn the child and write its pidfile. `fresh` moves the previous log
    /// to `<name>.log.1` and starts a new one.
    fn spawn_child(&self, fresh: bool) -> Result<S::Child, String> {
        let ctx = self
            .shared
            .launch_ctx()
            .ok_or_else(|| "no launch environment is available yet".to_owned())?;
        let name = self.spec.process.name();
        let marker = process_marker(&self.spec.site, name, &ctx.boot_id);
        let mut cmd = spawn::build_command(
            &ctx.shell,
            &self.spec.root,
            &self.spec.process,
            &marker,
            &ctx.shim_dir,
            &ctx.plan,
        )
        .map_err(|e| format!("could not build the command: {e}"))?;
        spawn::attach_log(
            &mut cmd,
            &spawn::log_path(&ctx.dirs, &self.spec.site, name),
            fresh,
        )
        .map_err(|e| format!("could not open the log file: {e}"))?;
        let child = self
            .shared
            .spawner
            .spawn(cmd)
            .map_err(|e| format!("could not start: {e}"))?;
        let pidfile = spawn::pid_path(&ctx.dirs, &self.spec.site, name);
        if let Err(e) = spawn::write_pidfile(&pidfile, child.id(), &marker) {
            tracing::warn!(path = %pidfile.display(), error = %e, "could not write a site process pidfile");
        }
        Ok(child)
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

    fn give_up(&mut self, message: String) {
        let tail = self.failure_tail();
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
        let mut child = match self.spawn_child(true) {
            Ok(child) => child,
            Err(message) => {
                self.give_up(message);
                return;
            }
        };
        let pgid = child.id();
        self.publish(|s| {
            s.state = ProcessRunState::Starting;
            s.pid = Some(pgid);
        });
        let grace = self.spec.process.effective_stop_grace(&defaults);
        let timeout = defaults.run_timeout();
        let outcome = tokio::select! {
            r = child.wait() => Ok(r.unwrap_or(ExitReason::Unknown)),
            () = tokio::time::sleep(timeout) => Err(true),
            () = stop_signalled(&mut self.stop) => Err(false),
        };
        match outcome {
            Ok(reason) => {
                let gone = self.reap_strays(pgid).await;
                if gone {
                    self.remove_pidfile();
                }
                self.publish(|s| s.exit_code = exit_code(reason));
                if reason == ExitReason::Code(0) {
                    self.publish(|s| {
                        s.state = ProcessRunState::Exited;
                        s.pid = None;
                    });
                } else {
                    self.give_up(format!("{} failed ({reason})", self.spec.process.name()));
                }
            }
            Err(timed_out) => {
                let ended = self.terminate(&mut child, grace).await;
                if ended.gone {
                    self.remove_pidfile();
                }
                if timed_out {
                    self.give_up(format!(
                        "{} did not finish within {} s",
                        self.spec.process.name(),
                        timeout.as_secs()
                    ));
                } else {
                    self.publish_stopped();
                }
            }
        }
    }

    fn policy(&self, defaults: &SiteProcessDefaults) -> SupervisorPolicy {
        let ready_window = match self.spec.process.readiness() {
            Some(yerd_core::site_process::Readiness::Delay(secs)) => {
                Duration::from_secs(u64::from(*secs)) + MIN_READY_WINDOW
            }
            _ => defaults.alive() + MIN_READY_WINDOW,
        };
        SupervisorPolicy {
            health_check_window: ready_window,
            stop_grace: self.spec.process.effective_stop_grace(defaults),
            ..SupervisorPolicy::site_process()
        }
    }

    #[allow(clippy::too_many_lines)]
    async fn supervise(&mut self) {
        let defaults = self.shared.defaults();
        let policy = self.policy(&defaults);
        let mut fsm = PoolState::Stopped;
        let mut action = step(&mut fsm, Event::EnsureRequested, &policy);
        let mut child: Option<S::Child> = None;
        let mut started = self.now();
        let mut spawned_at = self.shared.probe.wall_now();
        let mut first = true;
        loop {
            match action {
                Action::Spawn => {
                    if self.stop_flag() || self.shared.is_shutting_down() {
                        self.publish_stopped();
                        return;
                    }
                    if !first {
                        self.restarts += 1;
                    }
                    let restarts = self.restarts;
                    spawned_at = self.shared.probe.wall_now();
                    let spawned = self.spawn_child(first);
                    first = false;
                    started = self.now();
                    match spawned {
                        Ok(c) => {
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
                    let event = self.health_check(c, started, spawned_at, &defaults).await;
                    if let Event::Crashed { reason } = event {
                        self.on_crash(c.id(), reason).await;
                        child = None;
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
                    if ended.gone {
                        self.remove_pidfile();
                    }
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
                    let reason = ended.reason.unwrap_or(ExitReason::Unknown);
                    let window = policy.health_check_window.as_secs();
                    self.publish(|s| {
                        s.pid = None;
                        s.last_error = Some(format!("not ready within {window} s"));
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
                    let message =
                        self.snap.borrow().last_error.clone().unwrap_or_else(|| {
                            format!("{} kept failing", self.spec.process.name())
                        });
                    self.give_up(message);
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
                        self.on_crash(c.id(), reason).await;
                        child = None;
                    }
                    action = step(&mut fsm, event, &policy);
                }
            }
        }
    }

    /// One readiness step: the event to feed for `child`, racing its exit and
    /// a stop. A readiness file only counts once modified at or after
    /// `spawned_at`, the wall-clock spawn time.
    async fn health_check(
        &mut self,
        child: &mut S::Child,
        started: Instant,
        spawned_at: SystemTime,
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
        let cwd = self.spec.root.join(self.spec.process.cwd().unwrap_or(""));
        let ready = async move {
            match check {
                ReadyCheck::Ready => true,
                ReadyCheck::NotYet => false,
                ReadyCheck::ProbeTcp(port) => probe.probe.tcp(port).await,
                ReadyCheck::ProbeFile(path) => probe.probe.file(&cwd.join(path), spawned_at).await,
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
    /// and record why.
    async fn on_crash(&mut self, pgid: u32, reason: ExitReason) {
        if self.reap_strays(pgid).await {
            self.remove_pidfile();
        }
        let tail = self.failure_tail();
        let name = self.spec.process.name().to_owned();
        self.publish(|s| {
            s.pid = None;
            s.exit_code = exit_code(reason);
            s.last_error = Some(format!("{name} exited ({reason})"));
            s.log_tail = tail;
        });
    }
}

fn step(fsm: &mut PoolState, event: Event, policy: &SupervisorPolicy) -> Action {
    let (next, action) = transition(*fsm, event, policy);
    *fsm = next;
    action
}
