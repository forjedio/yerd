//! On-demand site processes: the per-site runtime registry.
//!
//! Every decision (the phase machine, the request gate, idle expiry, the
//! reconcile diff) is pure and lives in `yerd_core::site_process`; this module
//! wires those decisions to spawned tasks. The registry holds one
//! [`SiteRuntime`] per site with process definitions. A runtime keeps its
//! definitions and phase in a sync mutex (`core`) that is never held across an
//! `.await`, publishes every phase change on a `watch` channel before releasing
//! that mutex (so a waiter never misses one), counts open activity leases for
//! the idle sweep, and keeps one slot per process name. A slot holds the
//! current driver ([`driver`]) plus retired drivers that are still stopping; a
//! new driver for a slot waits for every earlier one to finish, so an old and a
//! new process with the same name never overlap.
//!
//! Lock order, everywhere: `applied` → `state.config` → `state.router` →
//! `sites` → a runtime's `core` → its `last_activity`. Tasks receive only owned
//! data plus `Arc`s. The global [`SiteProcessDefaults`] and the launch context
//! (proxy environment, directories) are refreshed by every reconcile and entry
//! point and read at each decision, so a change applies to the next decision
//! without a restart. The user's shell is resolved once per daemon run, off
//! the async executor, and handed to the registry (see [`resolve_shell`]).

pub mod driver;
pub mod orphans;
pub mod probe;
pub mod spawn;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::{watch, RwLock};
use tokio::task::{JoinHandle, JoinSet};
use yerd_core::network::ChildEnvPlan;
use yerd_core::site_process::{
    gate, idle_expired, in_declared_order, plan_reconcile, wake_allowed, Gate, ProcessKind,
    ProcessMode, ReconcilePlan, SiteAction, SiteEvent, SitePhase, SiteProcess, SiteProcessDefaults,
    SiteProcessSet, LOADING_RETRY_AFTER,
};
use yerd_core::{Language, SiteKind, SiteRouter};
use yerd_i18n::{tr, LanguageCell};
use yerd_ipc::{
    ErrorCode, ProcessRunState, Response, SiteProcessPhase, SiteProcessSpec, SiteProcessStatus,
    SiteProcessesEntry,
};
use yerd_platform::{PlatformDirs, ProcessTable};
use yerd_proxy::{ActivityLease, Admission, AdmitRequest};
use yerd_supervise::{Clock, ProcessSpawner, SystemClock, TokioProcessSpawner};

use crate::state::DaemonState;
use driver::{spawn_driver, DriverHandle, DriverSpec, GaveUpHook, ProcessSnapshot};
use probe::{ReadyProbe, RealReadyProbe};
use spawn::LaunchShell;

/// How long an explicit start waits before replying that it is still going.
const START_WAIT: Duration = Duration::from_secs(120);

/// The least an explicit stop waits for the processes to go before replying.
const STOP_WAIT: Duration = Duration::from_secs(60);

/// Slack an explicit stop allows past the longest stop grace and the SIGKILL
/// wait, for polling and group teardown.
const STOP_MARGIN: Duration = Duration::from_secs(5);

/// How long shutdown waits for every process to stop before SIGKILLing.
const SHUTDOWN_WAIT: Duration = Duration::from_secs(30);

/// How often the idle sweeper runs.
pub const SWEEP_INTERVAL: Duration = Duration::from_secs(15);

/// Lines of each process's output the loading page shows.
pub const GATE_LOG_LINES: usize = 200;

/// The registry the daemon runs.
pub type DaemonSiteProcesses = SiteProcesses<TokioProcessSpawner, SystemClock, RealReadyProbe>;

/// The production registry over the OS process table, launching through
/// `shell`.
#[must_use]
pub fn new_registry(shell: LaunchShell) -> DaemonSiteProcesses {
    SiteProcesses::new(
        TokioProcessSpawner,
        SystemClock,
        RealReadyProbe,
        Arc::new(yerd_platform::ActiveProcessTable::new()),
        Arc::new(crate::tools::go::RuntimePreflight),
        shell,
    )
}

/// The Go check run just before the managed Laravel Go server spawns. It
/// finds the `go` that process would run (Yerd's `{data}/bin/go` first, then
/// the user's login `PATH`) and returns why it must not start: Go is missing
/// or its known version is older than Laravel Go needs. A Go whose version or
/// location can't be determined returns `None`, so the server still starts
/// and any real failure shows in its output. No other process is checked.
#[async_trait::async_trait]
pub trait GoPreflight: Send + Sync {
    /// The message, with its fix, that stops the spawn; `None` to go ahead.
    /// `site_root` is the server's working directory, where the check runs;
    /// the message is rendered in `lang`.
    async fn block_reason(
        &self,
        dirs: &PlatformDirs,
        site_root: &Path,
        lang: Language,
    ) -> Option<String>;
}

/// Resolve the user's shell for site processes on the blocking pool, since
/// resolving may block on a passwd lookup and a `/dev/tty` open. Falls back to
/// a login-only `/bin/sh` if the blocking task fails.
pub async fn resolve_shell() -> LaunchShell {
    tokio::task::spawn_blocking(LaunchShell::resolve)
        .await
        .unwrap_or_else(|_| LaunchShell {
            path: "/bin/sh".to_owned(),
            interactive: false,
        })
}

/// Everything a spawn needs from the daemon, captured with no lock held.
#[derive(Debug, Clone)]
pub struct LaunchCtx {
    /// The outbound proxy environment.
    pub plan: ChildEnvPlan,
    /// The daemon's directories (logs and pidfiles live under `state`).
    pub dirs: PlatformDirs,
    /// This daemon run's id, embedded in every process marker.
    pub boot_id: String,
    /// Yerd's shim directory, put first on `PATH`.
    pub shim_dir: PathBuf,
    /// `~/.cargo/bin` when it exists, appended to `PATH` so Laravel Rust
    /// processes can find `cargo`.
    pub cargo_bin: Option<PathBuf>,
    /// The user's shell, resolved once per daemon run (see [`resolve_shell`]).
    pub shell: LaunchShell,
}

impl LaunchCtx {
    /// Capture the launch context with the registry's `shell`. Must not be
    /// called while holding `state.config`.
    pub async fn build(state: &DaemonState, shell: LaunchShell) -> Self {
        Self {
            plan: crate::network::child_env_plan(state).await,
            dirs: state.dirs.clone(),
            boot_id: state.boot_id.to_string(),
            shim_dir: crate::php_install::shim_dir(&state.dirs),
            cargo_bin: crate::tools::rustup::cargo_bin_if_present(),
            shell,
        }
    }
}

/// When `always` drivers registered by a reconcile may spawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launch {
    /// Spawn at once.
    Now,
    /// Wait for the startup launch gate (the network probe).
    Deferred,
}

/// The startup launch gate deferred drivers wait on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchGate {
    /// The network probe has not finished.
    Closed,
    /// Deferred drivers may spawn.
    Open,
    /// Shutdown came first; deferred drivers end without spawning.
    Cancelled,
}

/// State shared by the registry and every task it spawns.
pub(crate) struct Shared<S, C, P> {
    pub(crate) spawner: S,
    pub(crate) clock: C,
    pub(crate) probe: P,
    pub(crate) table: Arc<dyn ProcessTable + Send + Sync>,
    pub(crate) go_preflight: Arc<dyn GoPreflight>,
    pub(crate) gate: watch::Sender<LaunchGate>,
    shell: LaunchShell,
    launch: Mutex<Option<LaunchCtx>>,
    defaults: Mutex<SiteProcessDefaults>,
    shutting_down: AtomicBool,
    next_id: AtomicU64,
    /// The language failure messages render in, refreshed from the daemon
    /// state whenever a request or reconcile passes through the registry.
    language: LanguageCell,
}

impl<S, C, P> Shared<S, C, P> {
    pub(crate) fn next_id(&self) -> u64 {
        self.next_id.fetch_add(1, Ordering::Relaxed)
    }

    pub(crate) fn launch_ctx(&self) -> Option<LaunchCtx> {
        lock(&self.launch).clone()
    }

    pub(crate) fn launch_dirs(&self) -> Option<PlatformDirs> {
        lock(&self.launch).as_ref().map(|ctx| ctx.dirs.clone())
    }

    pub(crate) fn defaults(&self) -> SiteProcessDefaults {
        *lock(&self.defaults)
    }

    pub(crate) fn is_shutting_down(&self) -> bool {
        self.shutting_down.load(Ordering::SeqCst)
    }

    pub(crate) fn lang(&self) -> Language {
        self.language.get()
    }
}

/// A poisoned lock still holds consistent registry state (no code panics while
/// holding one), so recover the guard.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Why a warm-up failed, shown on the failure page and in `list`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Failure {
    process: String,
    message: String,
    tail: Vec<String>,
}

impl Failure {
    fn from_snapshot(lang: Language, process: &str, snapshot: Option<&ProcessSnapshot>) -> Self {
        let message = snapshot
            .and_then(|s| s.last_error.clone())
            .unwrap_or_else(|| tr!(lang, "daemon-processes-stopped-early", name = process));
        Self {
            process: process.to_owned(),
            message,
            tail: snapshot.map(|s| s.log_tail.clone()).unwrap_or_default(),
        }
    }

    fn describe(&self) -> String {
        if self.tail.is_empty() {
            self.message.clone()
        } else {
            format!("{}\n{}", self.message, self.tail.join("\n"))
        }
    }
}

/// What waiters see of a runtime's phase.
#[derive(Debug, Clone)]
struct PhaseSnapshot {
    phase: SitePhase,
    failure: Option<Failure>,
}

/// A driver of a removed runtime that a same-named slot of its replacement
/// must outwait, and that shutdown may have to force-kill.
#[derive(Clone)]
struct Inherited {
    process: SiteProcess,
    done: watch::Receiver<bool>,
    snapshot: watch::Receiver<ProcessSnapshot>,
    waits_on: Vec<watch::Receiver<bool>>,
    stop_grace: Duration,
}

impl Inherited {
    fn of(handle: &DriverHandle) -> Self {
        Self {
            process: handle.process.clone(),
            done: handle.done.clone(),
            snapshot: handle.snapshot.clone(),
            waits_on: handle.waits_on.clone(),
            stop_grace: handle.stop_grace,
        }
    }

    fn is_done(&self) -> bool {
        *self.done.borrow()
    }
}

/// One process name's drivers. `pending` keeps the unfinished flags that
/// finished drivers were still waiting on (a renamed process's old group),
/// so pruning a driver that stopped before it ever spawned never lets the
/// next one overlap the group it was waiting for.
#[derive(Default)]
struct Slot {
    current: Option<DriverHandle>,
    retired: Vec<DriverHandle>,
    inherited: Vec<Inherited>,
    pending: Vec<watch::Receiver<bool>>,
    manually_stopped: bool,
}

impl Slot {
    /// The `done` flag of every earlier driver of this slot.
    fn predecessors(&self) -> Vec<watch::Receiver<bool>> {
        self.drivers().into_iter().map(|d| d.done).collect()
    }

    /// [`Self::predecessors`] plus every unfinished flag those drivers still
    /// wait on, so a process replacing this slot also outwaits whatever a
    /// driver here was itself waiting for (a chained rename never overlaps
    /// the first name).
    fn chain(&self) -> Vec<watch::Receiver<bool>> {
        let mut chain: Vec<watch::Receiver<bool>> = Vec::new();
        let all = self
            .drivers()
            .into_iter()
            .flat_map(|d| {
                let pending = d.waits_on.into_iter().filter(|w| !*w.borrow());
                std::iter::once(d.done).chain(pending)
            })
            .chain(self.pending.iter().filter(|w| !*w.borrow()).cloned());
        for wait in all {
            if !chain.iter().any(|c| c.same_channel(&wait)) {
                chain.push(wait);
            }
        }
        chain
    }

    /// Every driver of this slot, earlier and inherited ones included.
    fn drivers(&self) -> Vec<Inherited> {
        self.current
            .iter()
            .chain(&self.retired)
            .map(Inherited::of)
            .chain(self.inherited.iter().cloned())
            .collect()
    }

    /// Stop the current driver, keeping it in `retired` until it is done.
    fn retire_current(&mut self) {
        if let Some(handle) = self.current.take() {
            handle.request_stop();
            self.retired.push(handle);
        }
    }

    /// Drop finished drivers, keeping whatever they were still waiting on in
    /// `pending`. Each driver's state is read once, so one that finishes
    /// mid-prune is either kept or has its waits carried over, never neither.
    fn prune(&mut self) {
        let mut carried = Vec::new();
        self.retired.retain(|h| {
            let done = h.is_done();
            if done {
                carried.extend(h.waits_on.iter().cloned());
            }
            !done
        });
        self.inherited.retain(|d| {
            let done = d.is_done();
            if done {
                carried.extend(d.waits_on.iter().cloned());
            }
            !done
        });
        self.add_pending(carried);
    }

    /// Add `waits` to `pending`, dropping finished ones and any already there.
    fn add_pending(&mut self, waits: impl IntoIterator<Item = watch::Receiver<bool>>) {
        for wait in waits {
            if !self.pending.iter().any(|p| p.same_channel(&wait)) {
                self.pending.push(wait);
            }
        }
        self.pending.retain(|w| !*w.borrow());
    }

    /// Whether any driver of this slot, earlier ones included, is still running.
    #[cfg(test)]
    fn is_running(&self) -> bool {
        self.drivers().iter().any(|d| !d.is_done())
    }

    fn is_empty(&self) -> bool {
        self.current.as_ref().map_or(true, DriverHandle::is_done)
            && self.retired.is_empty()
            && self.inherited.is_empty()
            && self.pending.iter().all(|w| *w.borrow())
    }

    fn live(&self) -> Option<&DriverHandle> {
        self.current.as_ref().filter(|h| h.is_live())
    }
}

/// A runtime's mutable state, guarded by `SiteRuntime::core`.
struct Core {
    set: SiteProcessSet,
    root: PathBuf,
    phase: SitePhase,
    generation: u64,
    failed_at: Option<Instant>,
    failure: Option<Failure>,
    warmup: Option<(watch::Sender<bool>, JoinHandle<()>)>,
    slots: BTreeMap<String, Slot>,
    removed: bool,
}

impl Core {
    fn prune(&mut self) {
        let set = &self.set;
        for slot in self.slots.values_mut() {
            slot.prune();
        }
        self.slots
            .retain(|name, slot| set.get(name).is_some() || !slot.is_empty());
    }
}

/// One site's process runtime.
pub struct SiteRuntime {
    name: String,
    core: Mutex<Core>,
    phase_tx: watch::Sender<PhaseSnapshot>,
    active: AtomicU32,
    last_activity: Mutex<Instant>,
}

impl SiteRuntime {
    fn new(
        name: &str,
        set: SiteProcessSet,
        root: PathBuf,
        now: Instant,
        slots: BTreeMap<String, Slot>,
    ) -> Self {
        Self {
            name: name.to_owned(),
            core: Mutex::new(Core {
                set,
                root,
                phase: SitePhase::Cold,
                generation: 0,
                failed_at: None,
                failure: None,
                warmup: None,
                slots,
                removed: false,
            }),
            phase_tx: watch::channel(PhaseSnapshot {
                phase: SitePhase::Cold,
                failure: None,
            })
            .0,
            active: AtomicU32::new(0),
            last_activity: Mutex::new(now),
        }
    }

    #[cfg(test)]
    fn phase(&self) -> SitePhase {
        self.phase_tx.borrow().phase
    }

    fn publish(&self, core: &Core) {
        self.phase_tx.send_replace(PhaseSnapshot {
            phase: core.phase,
            failure: core.failure.clone(),
        });
    }

    /// Record activity at `now`, never moving the time back, so overlapping
    /// releases that sampled the clock out of order keep the latest one.
    fn touch(&self, now: Instant) {
        let mut last = lock(&self.last_activity);
        *last = (*last).max(now);
    }
}

/// Releases an activity lease when the last clone of the request's
/// [`ActivityLease`] drops. The activity time is bumped before the count
/// falls, and [`SiteProcesses::sweep`] reads the count first, so a sweep that
/// sees no open lease always sees the release time too.
struct LeaseGuard<S, C: Clock, P> {
    runtime: Arc<SiteRuntime>,
    shared: Arc<Shared<S, C, P>>,
}

impl<S, C: Clock, P> Drop for LeaseGuard<S, C, P> {
    fn drop(&mut self) {
        self.runtime.touch(self.shared.clock.now());
        self.runtime.active.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The per-site process registry, generic over its side effects so tests run
/// it on fakes.
pub struct SiteProcesses<S, C, P> {
    shared: Arc<Shared<S, C, P>>,
    sites: RwLock<HashMap<String, Arc<SiteRuntime>>>,
    applied: tokio::sync::Mutex<BTreeMap<String, SiteProcessSet>>,
}

/// The definitions a config asks for, by router site name, with each site's
/// document root. Linked entries key by name, parked entries by document root;
/// sites the router does not know are skipped.
fn desired_sets(
    cfg: &yerd_config::Config,
    router: &SiteRouter,
) -> BTreeMap<String, (SiteProcessSet, PathBuf)> {
    let mut desired = BTreeMap::new();
    for (name, entry) in &cfg.site_processes.linked {
        if entry.set.is_empty() {
            continue;
        }
        if let Some(site) = router.get(name).filter(|s| s.kind() == SiteKind::Linked) {
            desired.insert(
                name.clone(),
                (entry.set.clone(), site.document_root().to_path_buf()),
            );
        }
    }
    for (docroot, entry) in &cfg.site_processes.parked {
        if entry.set.is_empty() {
            continue;
        }
        if let Some(site) = router.iter().find(|s| {
            s.kind() == SiteKind::Parked && s.document_root().to_string_lossy() == docroot.as_str()
        }) {
            desired.insert(
                site.name().to_owned(),
                (entry.set.clone(), site.document_root().to_path_buf()),
            );
        }
    }
    desired
}

/// The wire form of a definition.
#[must_use]
pub fn spec_of(process: &SiteProcess) -> SiteProcessSpec {
    SiteProcessSpec {
        name: process.name().to_owned(),
        command: process.command().to_owned(),
        cwd: process.cwd().map(str::to_owned),
        kind: process.kind(),
        mode: process.mode(),
        readiness: process.readiness().cloned(),
        stop_signal: process.stop_signal(),
        stop_grace_secs: process.stop_grace_secs(),
    }
}

fn wire_phase(phase: SitePhase) -> SiteProcessPhase {
    match phase {
        SitePhase::Cold => SiteProcessPhase::Cold,
        SitePhase::WarmingUp => SiteProcessPhase::WarmingUp,
        SitePhase::Ready => SiteProcessPhase::Ready,
        SitePhase::Failed => SiteProcessPhase::Failed,
        SitePhase::Stopping { .. } => SiteProcessPhase::Stopping,
    }
}

fn start_failed(message: impl Into<String>) -> Response {
    Response::Error {
        code: ErrorCode::ProcessStartFailed,
        message: message.into(),
    }
}

fn not_found(message: String) -> Response {
    Response::Error {
        code: ErrorCode::NotFound,
        message,
    }
}

/// The processes an explicit start targets: one by name, or the whole set.
/// With `refuse_manual`, a named `manual` process is refused and the whole set
/// leaves `manual` processes out, refusing too when that leaves nothing.
fn start_targets(
    set: &SiteProcessSet,
    lang: Language,
    site: &str,
    name: Option<&str>,
    refuse_manual: bool,
) -> Result<Vec<SiteProcess>, Response> {
    let refused = |p: &SiteProcess| refuse_manual && p.mode() == ProcessMode::Manual;
    match name {
        None => {
            let all = set.processes();
            let targets: Vec<SiteProcess> = all.iter().filter(|p| !refused(p)).cloned().collect();
            if targets.is_empty() && !all.is_empty() {
                return Err(Response::Error {
                    code: ErrorCode::ProcessRefused,
                    message: tr!(lang, "daemon-processes-all-manual-refused", site = site),
                });
            }
            Ok(targets)
        }
        Some(n) => match set.get(n) {
            Some(p) if refused(p) => Err(manual_refused(lang, n)),
            Some(p) => Ok(vec![p.clone()]),
            None => Err(not_found(tr!(
                lang,
                "daemon-mutate-no-process",
                name = site,
                process = n
            ))),
        },
    }
}

/// A `manual` process refused to a caller that set `refuse_manual`.
fn manual_refused(lang: Language, process: &str) -> Response {
    Response::Error {
        code: ErrorCode::ProcessRefused,
        message: tr!(lang, "daemon-processes-manual-refused", process = process),
    }
}

/// Resolves once `cancel` is `true` or its sender is gone.
async fn cancelled(cancel: &mut watch::Receiver<bool>) {
    let _ = cancel.wait_for(|c| *c).await;
}

/// Wait for every snapshot to settle, failing fast on the first failure.
/// `Err` names the failing process and its last snapshot.
async fn await_all_settled(
    waits: Vec<(String, watch::Receiver<ProcessSnapshot>)>,
) -> Result<(), (String, Option<ProcessSnapshot>)> {
    let mut set = JoinSet::new();
    for (name, mut rx) in waits {
        set.spawn(async move {
            let snapshot = rx
                .wait_for(ProcessSnapshot::settled)
                .await
                .ok()
                .map(|s| s.clone());
            (name, snapshot)
        });
    }
    while let Some(joined) = set.join_next().await {
        let Ok((name, snapshot)) = joined else {
            continue;
        };
        if !snapshot.as_ref().is_some_and(ProcessSnapshot::succeeded) {
            set.abort_all();
            return Err((name, snapshot));
        }
    }
    Ok(())
}

impl<S, C, P> SiteProcesses<S, C, P>
where
    S: ProcessSpawner,
    C: Clock,
    P: ReadyProbe,
{
    /// A registry over these side effects, launching through `shell`, with
    /// built-in defaults and the launch gate closed.
    pub fn new(
        spawner: S,
        clock: C,
        probe: P,
        table: Arc<dyn ProcessTable + Send + Sync>,
        go_preflight: Arc<dyn GoPreflight>,
        shell: LaunchShell,
    ) -> Self {
        Self {
            shared: Arc::new(Shared {
                spawner,
                clock,
                probe,
                table,
                go_preflight,
                gate: watch::channel(LaunchGate::Closed).0,
                shell,
                launch: Mutex::new(None),
                defaults: Mutex::new(SiteProcessDefaults::default()),
                shutting_down: AtomicBool::new(false),
                next_id: AtomicU64::new(1),
                language: LanguageCell::default(),
            }),
            sites: RwLock::new(HashMap::new()),
            applied: tokio::sync::Mutex::new(BTreeMap::new()),
        }
    }

    fn now(&self) -> Instant {
        self.shared.clock.now()
    }

    async fn refresh_launch(&self, state: &DaemonState) {
        let ctx = LaunchCtx::build(state, self.shared.shell.clone()).await;
        *lock(&self.shared.launch) = Some(ctx);
        self.shared.language.set(state.lang());
    }

    async fn runtime(&self, site: &str) -> Option<Arc<SiteRuntime>> {
        self.sites.read().await.get(site).cloned()
    }

    fn lease(&self, rt: &Arc<SiteRuntime>) -> ActivityLease {
        rt.active.fetch_add(1, Ordering::SeqCst);
        rt.touch(self.now());
        ActivityLease::new(LeaseGuard {
            runtime: Arc::clone(rt),
            shared: Arc::clone(&self.shared),
        })
    }

    /// Feed `event` to `rt`'s phase machine under its `core`, acting on the
    /// result: spawn the warm-up (storing its cancel handle under the same
    /// lock) or the stop task. Nothing starts once the registry is shutting
    /// down or the runtime has been removed.
    fn apply(self: &Arc<Self>, rt: &Arc<SiteRuntime>, core: &mut Core, event: SiteEvent) {
        let blocked = self.shared.is_shutting_down() || core.removed;
        if blocked && event == SiteEvent::Wake {
            return;
        }
        let (mut next, mut action) = yerd_core::site_process::site_transition(core.phase, event);
        if blocked && action == SiteAction::StartWarmup {
            next = SitePhase::Cold;
            action = SiteAction::None;
        }
        if next == SitePhase::Failed && core.phase != SitePhase::Failed {
            core.failed_at = Some(self.now());
        }
        core.phase = next;
        match action {
            SiteAction::StartWarmup => {
                core.generation += 1;
                core.failure = None;
                let (cancel_tx, cancel_rx) = watch::channel(false);
                let handle = tokio::spawn(Arc::clone(self).warmup(
                    Arc::clone(rt),
                    core.generation,
                    cancel_rx,
                ));
                core.warmup = Some((cancel_tx, handle));
            }
            SiteAction::StopProcesses => {
                tokio::spawn(Arc::clone(self).stop_task(Arc::clone(rt)));
            }
            SiteAction::None => {}
        }
        rt.publish(core);
    }

    /// Register a new driver for `process` in its slot, retiring a live
    /// current driver first. The driver waits for every earlier driver of the
    /// slot, whatever those were still waiting on (see [`Slot::chain`]), and
    /// every `after` flag, so a renamed process never overlaps the one it
    /// replaces, however it is started. An `on_request` driver that gives up after the
    /// site is ready moves the site to `Failed`.
    fn start_driver(
        self: &Arc<Self>,
        rt: &Arc<SiteRuntime>,
        core: &mut Core,
        process: &SiteProcess,
        deferred: bool,
        after: Vec<watch::Receiver<bool>>,
    ) -> watch::Receiver<ProcessSnapshot> {
        let root = core.root.clone();
        let slot = core.slots.entry(process.name().to_owned()).or_default();
        slot.prune();
        slot.retire_current();
        let mut predecessors = slot.chain();
        predecessors.extend(after);
        let id = self.shared.next_id();
        let hook: Option<GaveUpHook> = (process.mode() == ProcessMode::OnRequest).then(|| {
            let registry = Arc::clone(self);
            let runtime = Arc::clone(rt);
            let name = process.name().to_owned();
            Box::new(move |snapshot: &ProcessSnapshot| {
                registry.driver_gave_up(&runtime, &name, id, snapshot);
            }) as GaveUpHook
        });
        let handle = spawn_driver(
            &self.shared,
            DriverSpec {
                id,
                site: rt.name.clone(),
                process: process.clone(),
                root,
                predecessors,
                deferred,
            },
            hook,
        );
        let snapshot = handle.snapshot.clone();
        slot.current = Some(handle);
        snapshot
    }

    fn driver_gave_up(
        self: &Arc<Self>,
        rt: &Arc<SiteRuntime>,
        name: &str,
        id: u64,
        snapshot: &ProcessSnapshot,
    ) {
        let mut core = lock(&rt.core);
        let current = core
            .slots
            .get(name)
            .and_then(|s| s.current.as_ref())
            .is_some_and(|h| h.id == id);
        if current && core.phase == SitePhase::Ready {
            core.failure = Some(Failure::from_snapshot(
                self.shared.lang(),
                name,
                Some(snapshot),
            ));
            self.apply(rt, &mut core, SiteEvent::ProcessGaveUp);
        }
    }

    /// Stop every `on_request` driver of `core`, current and retired, and
    /// return their `done` flags.
    fn stop_on_request(core: &mut Core) -> Vec<watch::Receiver<bool>> {
        let mut dones = Vec::new();
        for slot in core.slots.values_mut() {
            if slot
                .current
                .as_ref()
                .is_some_and(|h| h.process.mode() == ProcessMode::OnRequest)
            {
                slot.retire_current();
            }
            for handle in &slot.retired {
                if handle.process.mode() == ProcessMode::OnRequest {
                    handle.request_stop();
                    dones.push(handle.done.clone());
                }
            }
        }
        dones
    }

    /// The warm-up: every `on_request` `run` in order (each must exit 0),
    /// then every `on_request` `daemon` together until all are ready. Fenced
    /// by `generation`; cancellation is seen at every await, and the stop task
    /// that cancelled it stops whatever it started.
    async fn warmup(
        self: Arc<Self>,
        rt: Arc<SiteRuntime>,
        generation: u64,
        mut cancel: watch::Receiver<bool>,
    ) {
        let set = {
            let core = lock(&rt.core);
            if core.generation != generation {
                return;
            }
            core.set.clone()
        };
        let on_request: Vec<&SiteProcess> = set
            .processes()
            .iter()
            .filter(|p| p.mode() == ProcessMode::OnRequest)
            .collect();
        if !self
            .warmup_runs(&rt, generation, &mut cancel, &on_request)
            .await
        {
            return;
        }
        let Some(waits) = self.start_warmup_daemons(&rt, generation, &cancel, &on_request) else {
            return;
        };
        self.await_warmup_daemons(&rt, generation, &mut cancel, &on_request, waits)
            .await;
    }

    /// Runs each `on_request` `run` in order to a clean exit; `false` when the
    /// warm-up ended (fenced off, cancelled, or a run failed).
    async fn warmup_runs(
        self: &Arc<Self>,
        rt: &Arc<SiteRuntime>,
        generation: u64,
        cancel: &mut watch::Receiver<bool>,
        on_request: &[&SiteProcess],
    ) -> bool {
        for process in on_request.iter().filter(|p| p.kind() == ProcessKind::Run) {
            let Some(mut rx) = self.start_warmup_run(rt, generation, cancel, process) else {
                return false;
            };
            let outcome = tokio::select! {
                r = rx.wait_for(ProcessSnapshot::settled) => r.ok().map(|s| s.clone()),
                () = cancelled(cancel) => return false,
            };
            if !outcome.as_ref().is_some_and(ProcessSnapshot::succeeded) {
                let failure =
                    Failure::from_snapshot(self.shared.lang(), process.name(), outcome.as_ref());
                self.warmup_failed(rt, generation, failure);
                return false;
            }
        }
        true
    }

    fn start_warmup_run(
        self: &Arc<Self>,
        rt: &Arc<SiteRuntime>,
        generation: u64,
        cancel: &watch::Receiver<bool>,
        process: &SiteProcess,
    ) -> Option<watch::Receiver<ProcessSnapshot>> {
        let mut core = lock(&rt.core);
        if core.generation != generation || *cancel.borrow() {
            return None;
        }
        Some(self.start_driver(rt, &mut core, process, false, Vec::new()))
    }

    /// Starts (or reuses the live driver of) every `on_request` daemon and
    /// returns their snapshots; `None` when fenced off or cancelled.
    fn start_warmup_daemons(
        self: &Arc<Self>,
        rt: &Arc<SiteRuntime>,
        generation: u64,
        cancel: &watch::Receiver<bool>,
        on_request: &[&SiteProcess],
    ) -> Option<Vec<(String, watch::Receiver<ProcessSnapshot>)>> {
        let mut core = lock(&rt.core);
        if core.generation != generation || *cancel.borrow() {
            return None;
        }
        let mut waits = Vec::new();
        for process in on_request
            .iter()
            .filter(|p| p.kind() == ProcessKind::Daemon)
        {
            let reuse = core
                .slots
                .get(process.name())
                .and_then(Slot::live)
                .filter(|h| h.process == **process)
                .map(|h| h.snapshot.clone());
            let rx = match reuse {
                Some(rx) => rx,
                None => self.start_driver(rt, &mut core, process, false, Vec::new()),
            };
            waits.push((process.name().to_owned(), rx));
        }
        Some(waits)
    }

    /// Waits for the warm-up daemons to settle, re-waiting on any that crashed
    /// after reporting ready, then publishes the warm-up's result.
    async fn await_warmup_daemons(
        self: &Arc<Self>,
        rt: &Arc<SiteRuntime>,
        generation: u64,
        cancel: &mut watch::Receiver<bool>,
        on_request: &[&SiteProcess],
        mut waits: Vec<(String, watch::Receiver<ProcessSnapshot>)>,
    ) {
        loop {
            let result = tokio::select! {
                r = await_all_settled(waits) => r,
                () = cancelled(cancel) => return,
            };
            if let Err((name, snapshot)) = result {
                let failure = Failure::from_snapshot(self.shared.lang(), &name, snapshot.as_ref());
                self.warmup_failed(rt, generation, failure);
                return;
            }
            rt.touch(self.now());
            let mut core = lock(&rt.core);
            if core.generation != generation || core.phase != SitePhase::WarmingUp {
                return;
            }
            match Self::daemons_not_running(self.shared.lang(), &core, on_request) {
                Err(failure) => {
                    self.fail_warmup(rt, &mut core, failure);
                    return;
                }
                Ok(retrying) if retrying.is_empty() => {
                    core.warmup = None;
                    self.apply(rt, &mut core, SiteEvent::WarmupSucceeded);
                    return;
                }
                Ok(retrying) => waits = retrying,
            }
        }
    }

    /// Check every `on_request` daemon's current driver before publishing
    /// `Ready`: `Err` for the first that has given up or ended since it
    /// reported ready (its gave-up hook only acts on a `Ready` site), else the
    /// snapshots of those not `Running` now (crashed after reporting ready
    /// and retrying), which the warm-up waits on again.
    fn daemons_not_running(
        lang: Language,
        core: &Core,
        on_request: &[&SiteProcess],
    ) -> Result<Vec<(String, watch::Receiver<ProcessSnapshot>)>, Failure> {
        let mut retrying = Vec::new();
        for p in on_request
            .iter()
            .filter(|p| p.kind() == ProcessKind::Daemon)
        {
            let Some(h) = core.slots.get(p.name()).and_then(|s| s.current.as_ref()) else {
                return Err(Failure::from_snapshot(lang, p.name(), None));
            };
            let snapshot = h.snapshot.borrow();
            if !h.is_live() || snapshot.state == ProcessRunState::Failed {
                return Err(Failure::from_snapshot(lang, p.name(), Some(&*snapshot)));
            }
            if snapshot.state != ProcessRunState::Running {
                retrying.push((p.name().to_owned(), h.snapshot.clone()));
            }
        }
        Ok(retrying)
    }

    fn warmup_failed(self: &Arc<Self>, rt: &Arc<SiteRuntime>, generation: u64, failure: Failure) {
        let mut core = lock(&rt.core);
        if core.generation != generation || core.phase != SitePhase::WarmingUp {
            return;
        }
        self.fail_warmup(rt, &mut core, failure);
    }

    fn fail_warmup(self: &Arc<Self>, rt: &Arc<SiteRuntime>, core: &mut Core, failure: Failure) {
        let _ = Self::stop_on_request(core);
        core.warmup = None;
        core.failure = Some(failure);
        self.apply(rt, core, SiteEvent::WarmupFailed);
    }

    /// Cancel and await the warm-up, stop every `on_request` driver (retired
    /// ones included, never `always`), wait for their groups to go, then feed
    /// `StopComplete`.
    async fn stop_task(self: Arc<Self>, rt: Arc<SiteRuntime>) {
        let warmup = lock(&rt.core).warmup.take();
        if let Some((cancel, handle)) = warmup {
            cancel.send_replace(true);
            let _ = handle.await;
        }
        let dones = Self::stop_on_request(&mut lock(&rt.core));
        for mut done in dones {
            let _ = done.wait_for(|d| *d).await;
        }
        let mut core = lock(&rt.core);
        core.prune();
        self.apply(&rt, &mut core, SiteEvent::StopComplete);
    }

    /// Decide whether a request for `site` may be served now (see
    /// [`yerd_proxy::BackendResolver::admit`]). The lease is taken and the
    /// phase read under `core`, the lock [`Self::sweep`] holds while it checks
    /// for open leases, so a request is never admitted `Ready` by a site the
    /// sweep is moving to `Stopping`.
    pub async fn admit(
        self: &Arc<Self>,
        state: &DaemonState,
        site: &str,
        request: AdmitRequest,
    ) -> Admission {
        let Some(rt) = self.runtime(site).await else {
            return Admission::Ready(None);
        };
        let (lease, phase) = {
            let core = lock(&rt.core);
            if !core.set.has_on_request() || core.removed {
                return Admission::Ready(None);
            }
            (self.lease(&rt), core.phase)
        };
        if phase == SitePhase::Ready {
            return Admission::Ready(Some(lease));
        }
        self.refresh_launch(state).await;
        let defaults = self.shared.defaults();
        let now = self.now();
        let cooldown = defaults.failure_cooldown();
        let (decision, mut rx, failure, cooldown_left) = {
            let mut core = lock(&rt.core);
            let wake_ok =
                wake_allowed(request.origin, core.set.effective_wake_on_shared(&defaults));
            let since_failure = core.failed_at.map(|at| now.saturating_duration_since(at));
            let cooldown_over = since_failure.map_or(true, |since| since >= cooldown);
            let (decision, event) = gate(core.phase, request.navigation, wake_ok, cooldown_over);
            if let Some(event) = event {
                self.apply(&rt, &mut core, event);
            }
            (
                decision,
                rt.phase_tx.subscribe(),
                core.failure.clone(),
                cooldown.saturating_sub(since_failure.unwrap_or_default()),
            )
        };
        match decision {
            Gate::Pass => Admission::Ready(Some(lease)),
            Gate::Loading => Admission::WarmingUp {
                retry_after: LOADING_RETRY_AFTER,
            },
            Gate::ShowFailure => failed_admission(self.shared.lang(), failure, cooldown_left),
            Gate::Hold => {
                let settled = tokio::time::timeout(
                    defaults.hold(),
                    rx.wait_for(|s| {
                        matches!(
                            s.phase,
                            SitePhase::Ready | SitePhase::Failed | SitePhase::Cold
                        )
                    }),
                )
                .await;
                match settled {
                    Ok(Ok(snapshot)) if snapshot.phase == SitePhase::Ready => {
                        Admission::Ready(Some(lease))
                    }
                    Ok(Ok(snapshot)) if snapshot.phase == SitePhase::Failed => {
                        failed_admission(self.shared.lang(), snapshot.failure.clone(), cooldown)
                    }
                    _ => Admission::WarmingUp {
                        retry_after: LOADING_RETRY_AFTER,
                    },
                }
            }
        }
    }

    /// One idle sweep: every `Ready` or `Failed` site with no open lease that
    /// has been idle for its timeout gets `IdleExpired`.
    pub async fn sweep(self: &Arc<Self>) {
        let defaults = self.shared.defaults();
        let runtimes: Vec<Arc<SiteRuntime>> = self.sites.read().await.values().cloned().collect();
        for rt in runtimes {
            let mut core = lock(&rt.core);
            let active = rt.active.load(Ordering::SeqCst);
            let idle_for = self
                .now()
                .saturating_duration_since(*lock(&rt.last_activity));
            if idle_expired(
                core.phase,
                active,
                idle_for,
                core.set.effective_idle_timeout(&defaults),
            ) {
                self.apply(&rt, &mut core, SiteEvent::IdleExpired);
            }
        }
    }

    /// Rotate every process log past the global `log_max_mb` limit, on the
    /// blocking pool. A no-op until the launch context is known.
    pub async fn rotate_logs(self: &Arc<Self>) {
        let Some(dirs) = self.shared.launch_dirs() else {
            return;
        };
        let max_bytes = self.shared.defaults().log_max_bytes();
        let root = spawn::root_dir(&dirs);
        let _ = tokio::task::spawn_blocking(move || spawn::rotate_logs(&root, max_bytes)).await;
    }

    /// Switch the language driver messages render in, as soon as the user
    /// changes it rather than at the next reconcile.
    pub fn set_language(&self, language: Language) {
        self.shared.language.set(language);
    }

    /// Run [`Self::sweep`] and [`Self::rotate_logs`] every [`SWEEP_INTERVAL`]
    /// until shutdown.
    pub fn spawn_idle_sweeper(
        self: &Arc<Self>,
        mut shutdown: watch::Receiver<bool>,
    ) -> JoinHandle<()> {
        let registry = Arc::clone(self);
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(SWEEP_INTERVAL);
            tick.tick().await;
            loop {
                tokio::select! {
                    _ = tick.tick() => {
                        registry.sweep().await;
                        registry.rotate_logs().await;
                    }
                    _ = shutdown.changed() => break,
                }
            }
        })
    }

    /// Open the launch gate once the startup network probe finishes (after
    /// refreshing the launch context), or cancel it if shutdown comes first.
    pub fn spawn_launch_gate(
        self: &Arc<Self>,
        state: Arc<DaemonState>,
        mut shutdown: watch::Receiver<bool>,
    ) -> JoinHandle<()> {
        let registry = Arc::clone(self);
        tokio::spawn(async move {
            if state.network.wait_ready_or_shutdown(&mut shutdown).await {
                registry.refresh_launch(&state).await;
                registry.shared.gate.send_if_modified(|g| {
                    let open = *g == LaunchGate::Closed;
                    if open {
                        *g = LaunchGate::Open;
                    }
                    open
                });
            } else {
                registry.shared.gate.send_replace(LaunchGate::Cancelled);
            }
        })
    }

    /// Bring the runtimes in line with the config: create runtimes for new
    /// sites, retire vanished ones, swap changed definitions, stop removed or
    /// changed `always`/`manual` processes, start new or changed `always` ones
    /// (unless manually stopped), and cool sites whose `on_request` set
    /// changed. Registers everything synchronously; the drivers and stops run
    /// as tasks, so this never waits out a stop grace.
    pub async fn reconcile(self: &Arc<Self>, state: &DaemonState, launch: Launch) {
        self.shared.language.set(state.lang());
        let ctx = LaunchCtx::build(state, self.shared.shell.clone()).await;
        let mut applied = self.applied.lock().await;
        let (desired, defaults) = {
            let cfg = state.config.lock().await;
            let router = state.router.read().await;
            (desired_sets(&cfg, &router), cfg.site_process_defaults)
        };
        *lock(&self.shared.launch) = Some(ctx);
        *lock(&self.shared.defaults) = defaults;
        let wanted: BTreeMap<String, SiteProcessSet> = desired
            .iter()
            .map(|(name, (set, _))| (name.clone(), set.clone()))
            .collect();
        let plan = plan_reconcile(&applied, &wanted);
        let deferred = launch == Launch::Deferred;
        let now = self.now();
        let mut sites = self.sites.write().await;
        for name in applied.keys().filter(|n| !wanted.contains_key(*n)) {
            if let Some(rt) = sites.get(name).cloned() {
                self.retire_runtime(&rt);
            }
        }
        for (name, entry) in &desired {
            let rt = runtime_for(&mut sites, name, entry, now);
            self.reconcile_site(&rt, name, entry, &plan, deferred);
        }
        *applied = wanted;
    }

    /// Applies `plan` to one desired site's runtime: swap in its definitions,
    /// stop what the plan stops, start what it starts (unless manually
    /// stopped), and cool the site when its `on_request` set changed.
    fn reconcile_site(
        self: &Arc<Self>,
        rt: &Arc<SiteRuntime>,
        name: &str,
        (set, root): &(SiteProcessSet, PathBuf),
        plan: &ReconcilePlan,
        deferred: bool,
    ) {
        let mut core = lock(&rt.core);
        core.set = set.clone();
        core.root.clone_from(root);
        let stopping = retire_planned_stops(&mut core, plan, name, set);
        for (_, process) in plan.start.iter().filter(|(s, _)| s == name) {
            let Some(definition) = set.get(process) else {
                continue;
            };
            let stopped = core.slots.get(process).is_some_and(|s| s.manually_stopped);
            if !stopped {
                let _ = self.start_driver(rt, &mut core, definition, deferred, stopping.clone());
            }
        }
        if plan.cool.iter().any(|s| s == name) {
            self.apply(rt, &mut core, SiteEvent::Stop { explicit: false });
        }
        core.prune();
    }

    /// Retire a vanished site's runtime: an explicit stop (which never
    /// re-warms), a stop for every other driver, then removal from `sites`
    /// once everything is gone, unless a newer runtime took its name.
    fn retire_runtime(self: &Arc<Self>, rt: &Arc<SiteRuntime>) {
        {
            let mut core = lock(&rt.core);
            if core.removed {
                return;
            }
            self.apply(rt, &mut core, SiteEvent::Stop { explicit: true });
            core.removed = true;
            for slot in core.slots.values_mut() {
                slot.retire_current();
            }
            rt.publish(&core);
        }
        let registry = Arc::clone(self);
        let rt = Arc::clone(rt);
        tokio::spawn(async move {
            let mut rx = rt.phase_tx.subscribe();
            let _ = rx
                .wait_for(|s| !matches!(s.phase, SitePhase::Stopping { .. } | SitePhase::WarmingUp))
                .await;
            let dones: Vec<watch::Receiver<bool>> = lock(&rt.core)
                .slots
                .values()
                .flat_map(Slot::predecessors)
                .collect();
            for mut done in dones {
                let _ = done.wait_for(|d| *d).await;
            }
            let mut sites = registry.sites.write().await;
            if sites.get(&rt.name).is_some_and(|cur| Arc::ptr_eq(cur, &rt)) {
                sites.remove(&rt.name);
            }
        });
    }

    async fn unknown_site(&self, state: &DaemonState, site: &str) -> Response {
        if state.router.read().await.get(site).is_some() {
            return not_found(tr!(state.lang(), "daemon-processes-none", site = site));
        }
        let cfg = state.config.lock().await;
        not_found(crate::mutate::not_found_site(&cfg, site).to_string())
    }

    async fn live_runtime(&self, site: &str) -> Option<Arc<SiteRuntime>> {
        self.runtime(site)
            .await
            .filter(|rt| !lock(&rt.core).removed)
    }

    /// Start every `manual`/`always` process in `targets` that is not already
    /// running its current definition, clearing any manual stop, and return
    /// the snapshots to wait on.
    fn start_named(
        self: &Arc<Self>,
        rt: &Arc<SiteRuntime>,
        core: &mut Core,
        targets: &[SiteProcess],
    ) -> Vec<(String, watch::Receiver<ProcessSnapshot>)> {
        let mut waits = Vec::new();
        for process in targets
            .iter()
            .filter(|p| p.mode() != ProcessMode::OnRequest)
        {
            let live = core
                .slots
                .get(process.name())
                .and_then(Slot::live)
                .filter(|h| h.process == *process)
                .map(|h| h.snapshot.clone());
            let rx = match live {
                Some(rx) => rx,
                None => self.start_driver(rt, core, process, false, Vec::new()),
            };
            core.slots
                .entry(process.name().to_owned())
                .or_default()
                .manually_stopped = false;
            waits.push((process.name().to_owned(), rx));
        }
        waits
    }

    /// Start a site's processes (see `Request::StartSiteProcesses`): with no
    /// name, warm the `on_request` set and start every `manual`/`always`
    /// process; a named `on_request` process warms the whole set; a named
    /// `manual`/`always` process starts alone. An explicit start bypasses the
    /// failure cooldown. Waits up to 120 s for the outcome. With
    /// `refuse_manual`, a named `manual` process is refused and the unnamed
    /// start skips `manual` processes.
    pub async fn start(
        self: &Arc<Self>,
        state: &DaemonState,
        site: &str,
        name: Option<&str>,
        refuse_manual: bool,
    ) -> Response {
        let lang = state.lang();
        let site = site.to_ascii_lowercase();
        let Some(rt) = self.live_runtime(&site).await else {
            return self.unknown_site(state, &site).await;
        };
        if self.shared.is_shutting_down() {
            return start_failed(tr!(state.lang(), "daemon-processes-shutting-down"));
        }
        self.refresh_launch(state).await;
        rt.touch(self.now());
        let started = {
            let mut core = lock(&rt.core);
            if self.shared.is_shutting_down() {
                return start_failed(tr!(state.lang(), "daemon-processes-shutting-down"));
            }
            if core.removed {
                None
            } else {
                let targets =
                    match start_targets(&core.set, state.lang(), &site, name, refuse_manual) {
                        Ok(targets) => targets,
                        Err(refusal) => return refusal,
                    };
                let wake = targets.iter().any(|p| p.mode() == ProcessMode::OnRequest);
                let phase_rx = wake.then(|| {
                    if matches!(
                        core.phase,
                        SitePhase::Cold | SitePhase::Failed | SitePhase::Stopping { .. }
                    ) {
                        self.apply(&rt, &mut core, SiteEvent::Wake);
                    }
                    rt.phase_tx.subscribe()
                });
                Some((phase_rx, self.start_named(&rt, &mut core, &targets)))
            }
        };
        let Some((phase_rx, waits)) = started else {
            return self.unknown_site(state, &site).await;
        };
        let outcome = tokio::time::timeout(START_WAIT, async {
            if let Some(mut rx) = phase_rx {
                let snapshot = rx
                    .wait_for(|s| {
                        matches!(
                            s.phase,
                            SitePhase::Ready | SitePhase::Failed | SitePhase::Cold
                        )
                    })
                    .await
                    .ok()
                    .map(|s| s.clone());
                match snapshot {
                    Some(s) if s.phase == SitePhase::Ready => {}
                    Some(s) => {
                        return Err(s.failure.map_or_else(
                            || {
                                tr!(
                                    lang,
                                    "daemon-processes-site-stopped-early",
                                    site = site.as_str()
                                )
                            },
                            |f| f.describe(),
                        ));
                    }
                    None => return Err(tr!(lang, "daemon-processes-gone", site = site.as_str())),
                }
            }
            await_all_settled(waits).await.map_err(|(name, snapshot)| {
                Failure::from_snapshot(lang, &name, snapshot.as_ref()).describe()
            })
        })
        .await;
        rt.touch(self.now());
        match outcome {
            Ok(Ok(())) => Response::Ok,
            Ok(Err(message)) => start_failed(message),
            Err(_) => {
                let running = Self::starting_process(&rt)
                    .unwrap_or_else(|| tr!(lang, "daemon-processes-a-process"));
                start_failed(tr!(
                    lang,
                    "daemon-processes-still-starting",
                    seconds = START_WAIT.as_secs().to_string(),
                    running = running
                ))
            }
        }
    }

    fn starting_process(rt: &SiteRuntime) -> Option<String> {
        let core = lock(&rt.core);
        core.slots.iter().find_map(|(name, slot)| {
            slot.live()
                .filter(|h| h.snapshot.borrow().state == ProcessRunState::Starting)
                .map(|_| name.clone())
        })
    }

    /// Stop a site's processes (see `Request::StopSiteProcesses`): with no
    /// name, everything; a named `on_request` process stops the whole
    /// `on_request` set; a named `manual`/`always` process stops alone, and an
    /// `always` one stays stopped until started again. A stop with no name
    /// also stops and waits for every leftover driver, including ones whose
    /// process is no longer configured (renamed away and still stopping). The
    /// drivers it waits for (current, retired and inherited from a removed
    /// runtime) are captured once, with their names and stop graces, and that same set decides the
    /// deadline (the longest grace plus the SIGKILL wait, at least 60 s) and,
    /// if it passes, which processes the `Internal` error names.
    pub async fn stop(
        self: &Arc<Self>,
        state: &DaemonState,
        site: &str,
        name: Option<&str>,
    ) -> Response {
        let site = site.to_ascii_lowercase();
        let Some(rt) = self.live_runtime(&site).await else {
            return self.unknown_site(state, &site).await;
        };
        let (mut phase_rx, waited, wait) = match self.begin_stop(&rt, state, &site, name) {
            Ok(begun) => begun,
            Err(resp) => return resp,
        };
        let dones: Vec<watch::Receiver<bool>> =
            waited.iter().map(|(_, d)| d.done.clone()).collect();
        let waited_ok = tokio::time::timeout(wait, async {
            let _ = phase_rx
                .wait_for(|s| !matches!(s.phase, SitePhase::Stopping { .. }))
                .await;
            for mut done in dones {
                let _ = done.wait_for(|d| *d).await;
            }
        })
        .await;
        if waited_ok.is_ok() {
            return Response::Ok;
        }
        let still = still_stopping(waited);
        if still.is_empty() {
            return Response::Ok;
        }
        Response::Error {
            code: ErrorCode::Internal,
            message: tr!(
                state.lang(),
                "daemon-processes-still-stopping",
                site = site,
                seconds = wait.as_secs().to_string(),
                names = still.join(", ")
            ),
        }
    }

    /// Under the runtime lock: stop the targets of [`Self::stop`] and capture
    /// the drivers it must wait for, with the phase receiver and the deadline.
    #[allow(clippy::type_complexity)]
    fn begin_stop(
        self: &Arc<Self>,
        rt: &Arc<SiteRuntime>,
        state: &DaemonState,
        site: &str,
        name: Option<&str>,
    ) -> Result<
        (
            watch::Receiver<PhaseSnapshot>,
            Vec<(String, Inherited)>,
            Duration,
        ),
        Response,
    > {
        let mut core = lock(&rt.core);
        let targets = stop_targets(&core, state, site, name)?;
        let stops_set =
            name.is_none() || targets.iter().any(|p| p.mode() == ProcessMode::OnRequest);
        let mut waited: Vec<(String, Inherited)> = Vec::new();
        if stops_set {
            self.apply(rt, &mut core, SiteEvent::Stop { explicit: true });
        }
        if name.is_none() {
            stop_every_slot(&mut core);
        }
        if stops_set {
            waited.extend(set_stop_drivers(&core, name));
        }
        stop_standalone_targets(&mut core, &targets, name, &mut waited);
        let grace = waited
            .iter()
            .map(|(_, d)| d.stop_grace)
            .max()
            .unwrap_or_default();
        let wait = STOP_WAIT.max(grace + driver::KILL_WAIT + STOP_MARGIN);
        Ok((rt.phase_tx.subscribe(), waited, wait))
    }

    /// Restart one `daemon` process (see `Request::RestartSiteProcess`) by
    /// giving its slot a new driver: the old process is stopped and the new
    /// one starts once it has exited, while the rest of the site keeps
    /// running. Only the slot's current driver can fail the site, so the old
    /// one exiting never does. A process that is not running is started as
    /// [`Self::start`] would. An `on_request` process restarts only while the
    /// site is ready, so a restart never races a warm-up or a stop. Waits up
    /// to 120 s for the new process to be ready. With `refuse_manual`, a
    /// `manual` process is refused.
    pub async fn restart(
        self: &Arc<Self>,
        state: &DaemonState,
        site: &str,
        name: &str,
        refuse_manual: bool,
    ) -> Response {
        let site = site.to_ascii_lowercase();
        let Some(rt) = self.live_runtime(&site).await else {
            return self.unknown_site(state, &site).await;
        };
        if self.shared.is_shutting_down() {
            return start_failed(tr!(state.lang(), "daemon-processes-shutting-down"));
        }
        self.refresh_launch(state).await;
        rt.touch(self.now());
        let rx = {
            let mut core = lock(&rt.core);
            let Some(process) = core.set.get(name).cloned() else {
                return not_found(tr!(
                    state.lang(),
                    "daemon-mutate-no-process",
                    name = site.as_str(),
                    process = name
                ));
            };
            if refuse_manual && process.mode() == ProcessMode::Manual {
                return manual_refused(state.lang(), name);
            }
            if process.kind() == ProcessKind::Run {
                return Response::Error {
                    code: ErrorCode::InvalidSetting,
                    message: tr!(state.lang(), "daemon-processes-runs-once", name = name),
                };
            }
            if core.removed || core.slots.get(name).and_then(Slot::live).is_none() {
                None
            } else if process.mode() == ProcessMode::OnRequest && core.phase != SitePhase::Ready {
                return start_failed(tr!(
                    state.lang(),
                    "daemon-processes-busy",
                    site = site.as_str(),
                    name = name
                ));
            } else {
                core.slots
                    .entry(name.to_owned())
                    .or_default()
                    .manually_stopped = false;
                Some(self.start_driver(&rt, &mut core, &process, false, Vec::new()))
            }
        };
        let Some(rx) = rx else {
            return self.start(state, &site, Some(name), refuse_manual).await;
        };
        let outcome =
            tokio::time::timeout(START_WAIT, await_all_settled(vec![(name.to_owned(), rx)])).await;
        rt.touch(self.now());
        match outcome {
            Ok(Ok(())) => Response::Ok,
            Ok(Err((name, snapshot))) => start_failed(
                Failure::from_snapshot(state.lang(), &name, snapshot.as_ref()).describe(),
            ),
            Err(_) => start_failed(tr!(
                state.lang(),
                "daemon-processes-name-still-starting",
                name = name,
                seconds = START_WAIT.as_secs().to_string()
            )),
        }
    }

    /// Every site's processes with their status, by site name.
    pub async fn list(&self) -> Response {
        let defaults = self.shared.defaults();
        let mut runtimes: Vec<Arc<SiteRuntime>> = self
            .sites
            .read()
            .await
            .values()
            .filter(|rt| !lock(&rt.core).removed)
            .cloned()
            .collect();
        runtimes.sort_by(|a, b| a.name.cmp(&b.name));
        let sites = runtimes
            .iter()
            .map(|rt| {
                let core = lock(&rt.core);
                let processes = core
                    .set
                    .processes()
                    .iter()
                    .map(|p| process_status(p, core.slots.get(p.name()), &defaults))
                    .collect();
                SiteProcessesEntry {
                    site: rt.name.clone(),
                    idle_timeout_minutes: core.set.effective_idle_minutes(&defaults),
                    idle_timeout_override: core.set.idle_timeout_minutes(),
                    wake_on_shared: core.set.effective_wake_on_shared(&defaults),
                    wake_on_shared_override: core.set.wake_on_shared(),
                    phase: wire_phase(core.phase),
                    last_error: core.failure.as_ref().map(Failure::describe),
                    processes,
                }
            })
            .collect();
        Response::SiteProcesses { sites }
    }

    /// The last `lines` lines of one process's log, read on the blocking pool.
    pub async fn logs(&self, state: &DaemonState, site: &str, name: &str, lines: u32) -> Response {
        let site = site.to_ascii_lowercase();
        let Some(rt) = self.live_runtime(&site).await else {
            return self.unknown_site(state, &site).await;
        };
        let known = {
            let core = lock(&rt.core);
            core.set.get(name).is_some() || core.slots.contains_key(name)
        };
        if !known {
            return not_found(tr!(
                state.lang(),
                "daemon-mutate-no-process",
                name = site.as_str(),
                process = name
            ));
        }
        let path = spawn::log_path(&state.dirs, &site, name);
        let lines = usize::try_from(lines).unwrap_or(usize::MAX);
        let lines = tokio::task::spawn_blocking(move || spawn::read_log_tail(&path, lines))
            .await
            .unwrap_or_default();
        Response::SiteProcessLogs { lines }
    }

    /// The current run's output of `site`'s on-request processes, for the
    /// loading page: the last [`GATE_LOG_LINES`] lines of each live log (a
    /// fresh start moves the previous run's log aside), prefixed with the
    /// process name when the site has more than one. `None` when the site has
    /// no on-request processes.
    pub async fn gate_log(&self, state: &DaemonState, site: &str) -> Option<Vec<String>> {
        let rt = self.live_runtime(&site.to_ascii_lowercase()).await?;
        let names: Vec<String> = lock(&rt.core)
            .set
            .processes()
            .iter()
            .filter(|p| p.mode() == ProcessMode::OnRequest)
            .map(|p| p.name().to_owned())
            .collect();
        if names.is_empty() {
            return None;
        }
        let paths: Vec<(String, PathBuf)> = names
            .into_iter()
            .map(|name| {
                let path = spawn::log_path(&state.dirs, &rt.name, &name);
                (name, path)
            })
            .collect();
        tokio::task::spawn_blocking(move || {
            let prefixed = paths.len() > 1;
            paths
                .iter()
                .flat_map(|(name, path)| {
                    spawn::read_tail(path, GATE_LOG_LINES)
                        .into_iter()
                        .map(move |line| {
                            if prefixed {
                                format!("[{name}] {line}")
                            } else {
                                line
                            }
                        })
                })
                .collect()
        })
        .await
        .ok()
    }

    /// SIGKILLs the group of every driver across `runtimes` not yet done.
    fn kill_remaining(&self, runtimes: &[Arc<SiteRuntime>]) {
        for rt in runtimes {
            let core = lock(&rt.core);
            for driver in core.slots.values().flat_map(Slot::drivers) {
                if driver.is_done() {
                    continue;
                }
                if let Some(pid) = driver.snapshot.borrow().pid {
                    self.shared.table.signal_group(pid, true);
                }
            }
        }
    }

    /// Stop everything for daemon shutdown: block new starts, cancel the
    /// launch gate and every warm-up, stop every driver with its grace, and
    /// after [`SHUTDOWN_WAIT`] SIGKILL whatever is left. Pidfiles of groups
    /// that are gone are removed.
    pub async fn shutdown(self: &Arc<Self>) {
        self.shared.shutting_down.store(true, Ordering::SeqCst);
        self.shared.gate.send_replace(LaunchGate::Cancelled);
        let runtimes: Vec<Arc<SiteRuntime>> = self.sites.read().await.values().cloned().collect();
        let wait = stop_all_and_wait(runtimes.clone());
        if tokio::time::timeout(SHUTDOWN_WAIT, wait).await.is_err() {
            self.kill_remaining(&runtimes);
        }
        if let Some(dirs) = self.shared.launch_dirs() {
            orphans::remove_dead_pidfiles(self.shared.table.as_ref(), &dirs);
        }
    }
}

/// The live runtime for `name`, or a fresh one registered in `sites` that
/// inherits a removed runtime's drivers.
fn runtime_for(
    sites: &mut HashMap<String, Arc<SiteRuntime>>,
    name: &str,
    (set, root): &(SiteProcessSet, PathBuf),
    now: Instant,
) -> Arc<SiteRuntime> {
    match sites.get(name) {
        Some(rt) if !lock(&rt.core).removed => Arc::clone(rt),
        old => {
            let inherited = old.map(|rt| inherited_drivers(rt)).unwrap_or_default();
            let rt = Arc::new(SiteRuntime::new(
                name,
                set.clone(),
                root.clone(),
                now,
                inherited,
            ));
            sites.insert(name.to_owned(), Arc::clone(&rt));
            rt
        }
    }
}

/// Retires the planned stops of `site`'s non-`on_request` processes and
/// returns the `done` flags of every driver being stopped.
fn retire_planned_stops(
    core: &mut Core,
    plan: &ReconcilePlan,
    site: &str,
    set: &SiteProcessSet,
) -> Vec<watch::Receiver<bool>> {
    let mut stopping = Vec::new();
    for (_, process) in plan.stop.iter().filter(|(s, _)| s == site) {
        let Some(slot) = core.slots.get_mut(process) else {
            continue;
        };
        if slot
            .current
            .as_ref()
            .is_some_and(|h| h.process.mode() != ProcessMode::OnRequest)
        {
            slot.retire_current();
        }
        if set.get(process).is_none() {
            slot.manually_stopped = false;
        }
        stopping.extend(slot.chain());
    }
    stopping
}

/// The processes a [`SiteProcesses::stop`] names: all of them, or the one
/// named, which must exist.
fn stop_targets(
    core: &Core,
    state: &DaemonState,
    site: &str,
    name: Option<&str>,
) -> Result<Vec<SiteProcess>, Response> {
    let Some(n) = name else {
        return Ok(core.set.processes().to_vec());
    };
    match core.set.get(n) {
        Some(p) => Ok(vec![p.clone()]),
        None => Err(not_found(tr!(
            state.lang(),
            "daemon-mutate-no-process",
            name = site,
            process = n
        ))),
    }
}

fn stop_every_slot(core: &mut Core) {
    for slot in core.slots.values_mut() {
        slot.retire_current();
        for handle in &slot.retired {
            handle.request_stop();
        }
    }
}

/// The drivers a set-wide stop waits for: every driver with no name given,
/// else only the `on_request` ones.
fn set_stop_drivers(core: &Core, name: Option<&str>) -> Vec<(String, Inherited)> {
    let mut waited = Vec::new();
    for (slot_name, slot) in &core.slots {
        waited.extend(
            slot.drivers()
                .into_iter()
                .filter(|d| name.is_none() || d.process.mode() == ProcessMode::OnRequest)
                .map(|d| (slot_name.clone(), d)),
        );
    }
    waited
}

/// Stops each non-`on_request` target alone, keeping an `always` one stopped,
/// and with a name given adds its drivers to `waited`.
fn stop_standalone_targets(
    core: &mut Core,
    targets: &[SiteProcess],
    name: Option<&str>,
    waited: &mut Vec<(String, Inherited)>,
) {
    for process in targets
        .iter()
        .filter(|p| p.mode() != ProcessMode::OnRequest)
    {
        let Some(slot) = core.slots.get_mut(process.name()) else {
            continue;
        };
        slot.retire_current();
        slot.manually_stopped = process.mode() == ProcessMode::Always;
        if name.is_some() {
            waited.extend(
                slot.drivers()
                    .into_iter()
                    .map(|d| (process.name().to_owned(), d)),
            );
        }
    }
}

/// The sorted, de-duplicated names of the waited drivers not yet done.
fn still_stopping(waited: Vec<(String, Inherited)>) -> Vec<String> {
    let mut still: Vec<String> = waited
        .into_iter()
        .filter(|(_, d)| !d.is_done())
        .map(|(name, _)| name)
        .collect();
    still.sort();
    still.dedup();
    still
}

/// Shutdown's graceful phase: cancel and await every warm-up, then stop every
/// driver and wait for all of them to finish.
async fn stop_all_and_wait(stopping: Vec<Arc<SiteRuntime>>) {
    let warmups: Vec<JoinHandle<()>> = stopping
        .iter()
        .filter_map(|rt| {
            lock(&rt.core).warmup.take().map(|(cancel, handle)| {
                cancel.send_replace(true);
                handle
            })
        })
        .collect();
    for handle in warmups {
        let _ = handle.await;
    }
    let dones: Vec<watch::Receiver<bool>> = stopping
        .iter()
        .flat_map(|rt| {
            let mut core = lock(&rt.core);
            stop_every_slot(&mut core);
            core.slots
                .values()
                .flat_map(Slot::predecessors)
                .collect::<Vec<_>>()
        })
        .collect();
    for mut done in dones {
        let _ = done.wait_for(|d| *d).await;
    }
}

/// A removed runtime's drivers, and the unfinished waits its slots still
/// carry, handed to the runtime that replaces it so a same-named process never
/// overlaps its predecessor (or a renamed process it was waiting on) and
/// shutdown can still reach them.
fn inherited_drivers(rt: &SiteRuntime) -> BTreeMap<String, Slot> {
    lock(&rt.core)
        .slots
        .iter()
        .map(|(name, slot)| {
            let mut inherited = Slot {
                inherited: slot.drivers(),
                ..Slot::default()
            };
            inherited.add_pending(slot.pending.iter().cloned());
            (name.clone(), inherited)
        })
        .filter(|(_, slot)| !slot.inherited.is_empty() || !slot.pending.is_empty())
        .collect()
}

fn failed_admission(lang: Language, failure: Option<Failure>, retry_after: Duration) -> Admission {
    let failure = failure.unwrap_or_else(|| Failure {
        process: String::new(),
        message: tr!(lang, "daemon-processes-failed-to-start"),
        tail: Vec::new(),
    });
    Admission::Failed {
        process: failure.process,
        message: failure.message,
        log_tail: failure.tail,
        retry_after,
    }
}

fn process_status(
    process: &SiteProcess,
    slot: Option<&Slot>,
    defaults: &SiteProcessDefaults,
) -> SiteProcessStatus {
    let snapshot = slot.and_then(|s| s.current.as_ref()).map(|h| {
        let mut snapshot = h.snapshot.borrow().clone();
        if h.stop_requested() && !h.is_done() {
            snapshot.state = ProcessRunState::Stopping;
        }
        snapshot
    });
    let stopping = slot.is_some_and(|s| {
        s.retired.iter().any(|h| !h.is_done()) || s.inherited.iter().any(|d| !d.is_done())
    });
    let state = match &snapshot {
        Some(s) => s.state,
        None if stopping => ProcessRunState::Stopping,
        None => ProcessRunState::Stopped,
    };
    SiteProcessStatus {
        spec: spec_of(process),
        state,
        pid: snapshot.as_ref().and_then(|s| s.pid),
        exit_code: snapshot.as_ref().and_then(|s| s.exit_code),
        restarts: snapshot.as_ref().map_or(0, |s| s.restarts),
        last_error: snapshot.as_ref().and_then(|s| s.last_error.clone()),
        stop_grace_secs: process
            .stop_grace_secs()
            .unwrap_or(defaults.stop_grace_secs),
    }
}

/// Reconcile the daemon's registry with the current config and router. Call
/// after every config or router change, with no lock held.
pub async fn reconcile(state: &DaemonState, launch: Launch) {
    state.site_processes.reconcile(state, launch).await;
}

/// Reorder `site`'s processes to follow a project file's `declared` order
/// (see [`in_declared_order`]), save the config and reconcile. Returns whether
/// the order changed.
///
/// # Errors
/// A message when the site is unknown, the reordered set fails validation, or
/// the config cannot be saved.
pub async fn order_like_project(
    state: &DaemonState,
    site: &str,
    declared: &[&str],
) -> Result<bool, String> {
    let name_lc = site.to_ascii_lowercase();
    {
        let mut cfg_guard = state.config.lock().await;
        let mut new = cfg_guard.clone();
        let (linked, key) = crate::mutate::site_rule_key(&*state.router.read().await, &name_lc)
            .ok_or_else(|| {
                tr!(
                    state.lang(),
                    "daemon-project-no-site-named",
                    name = name_lc.as_str()
                )
            })?;
        let map = if linked {
            &mut new.site_processes.linked
        } else {
            &mut new.site_processes.parked
        };
        let Some(entry) = map.get_mut(&key) else {
            return Ok(false);
        };
        let ordered = in_declared_order(entry.set.processes(), declared);
        if ordered.as_slice() == entry.set.processes() {
            return Ok(false);
        }
        entry.set = SiteProcessSet::new(
            entry.set.idle_timeout_minutes(),
            entry.set.wake_on_shared(),
            ordered,
        )
        .map_err(|e| {
            tr!(
                state.lang(),
                "daemon-mutate-invalid-processes",
                error = e.to_string()
            )
        })?;
        new.validate().map_err(|e| {
            tr!(
                state.lang(),
                "daemon-processes-config-invalid",
                error = e.to_string()
            )
        })?;
        save_off_executor(state.lang(), &new, &state.config_path).await?;
        *cfg_guard = new;
    }
    reconcile(state, Launch::Now).await;
    Ok(true)
}

/// Save `cfg` to `path` on the blocking pool, so a slow disk never stalls the
/// async executor while the caller holds the config lock.
async fn save_off_executor(
    lang: Language,
    cfg: &yerd_config::Config,
    path: &std::path::Path,
) -> Result<(), String> {
    let cfg = cfg.clone();
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || cfg.save(&path))
        .await
        .map_err(|e| {
            tr!(
                lang,
                "daemon-processes-config-save-failed",
                error = e.to_string()
            )
        })?
        .map_err(|e| {
            tr!(
                lang,
                "daemon-processes-config-save-failed",
                error = e.to_string()
            )
        })
}

/// Record `digest` as the `.yerd.toml` `[[processes]]` block the user
/// confirmed for `site`, keyed by [`crate::mutate::site_rule_key`] exactly like
/// the process mutations, so a parked site stores it under its docroot.
///
/// # Errors
/// A message when the site is unknown or the config cannot be validated or
/// saved.
pub async fn record_project_trust(
    state: &DaemonState,
    site: &str,
    digest: &str,
) -> Result<(), String> {
    let name_lc = site.to_ascii_lowercase();
    let mut cfg_guard = state.config.lock().await;
    let mut new = cfg_guard.clone();
    let (linked, key) = crate::mutate::site_rule_key(&*state.router.read().await, &name_lc)
        .ok_or_else(|| {
            tr!(
                state.lang(),
                "daemon-project-no-site-named",
                name = name_lc.as_str()
            )
        })?;
    let map = if linked {
        &mut new.site_processes.linked
    } else {
        &mut new.site_processes.parked
    };
    let entry = map.entry(key).or_default();
    if entry.project_trust.as_deref() == Some(digest) {
        return Ok(());
    }
    entry.project_trust = Some(digest.to_owned());
    new.validate().map_err(|e| {
        tr!(
            state.lang(),
            "daemon-processes-config-invalid",
            error = e.to_string()
        )
    })?;
    save_off_executor(state.lang(), &new, &state.config_path).await?;
    *cfg_guard = new;
    Ok(())
}
