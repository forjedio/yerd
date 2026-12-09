#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::too_many_lines
)]

use std::collections::HashSet;
use std::io;
use std::path::Path;
use std::time::SystemTime;

use async_trait::async_trait;
use yerd_config::SiteProcessesConfigEntry;
use yerd_core::network::OutboundProxyMode;
use yerd_core::site_process::{ProcessKind, ProcessMode, Readiness, RequestOrigin, StopSignal};
use yerd_core::{PhpVersion, Site};
use yerd_platform::{FakeProcessTable, RecordedSignal};
use yerd_supervise::{ChildHandle, ExitReason, KillSignal, StopProtocol};

use super::*;
use crate::test_support::{state_in, test_shell, UnkillableTable};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Behaviour {
    Forever,
    Stubborn,
    Exit { after: Duration, code: i32 },
    FailSpawn,
}

struct Record {
    pid: u32,
    command: String,
    envs: Vec<(String, Option<String>)>,
    exit: Arc<watch::Sender<Option<ExitReason>>>,
    signals: Arc<Mutex<Vec<(KillSignal, StopProtocol)>>>,
}

#[derive(Default)]
struct SpawnerInner {
    next_pid: u32,
    behaviours: HashMap<String, Behaviour>,
    records: Vec<Record>,
}

#[derive(Clone, Default)]
struct FakeSpawner(Arc<Mutex<SpawnerInner>>);

impl FakeSpawner {
    fn behave(&self, command: &str, behaviour: Behaviour) {
        lock(&self.0)
            .behaviours
            .insert(command.to_owned(), behaviour);
    }

    fn spawned(&self, command: &str) -> usize {
        lock(&self.0)
            .records
            .iter()
            .filter(|r| r.command == command)
            .count()
    }

    fn total(&self) -> usize {
        lock(&self.0).records.len()
    }

    fn live(&self) -> usize {
        lock(&self.0)
            .records
            .iter()
            .filter(|r| r.exit.borrow().is_none())
            .count()
    }

    fn live_of(&self, command: &str) -> usize {
        lock(&self.0)
            .records
            .iter()
            .filter(|r| r.command == command && r.exit.borrow().is_none())
            .count()
    }

    fn pids(&self, command: &str) -> Vec<u32> {
        lock(&self.0)
            .records
            .iter()
            .filter(|r| r.command == command)
            .map(|r| r.pid)
            .collect()
    }

    fn signals(&self, pid: u32) -> Vec<(KillSignal, StopProtocol)> {
        lock(&self.0)
            .records
            .iter()
            .find(|r| r.pid == pid)
            .map(|r| lock(&r.signals).clone())
            .unwrap_or_default()
    }

    fn crash(&self, pid: u32, reason: ExitReason) {
        if let Some(r) = lock(&self.0).records.iter().find(|r| r.pid == pid) {
            r.exit.send_replace(Some(reason));
        }
    }

    fn envs(&self, command: &str) -> Vec<(String, Option<String>)> {
        lock(&self.0)
            .records
            .iter()
            .rev()
            .find(|r| r.command == command)
            .map(|r| r.envs.clone())
            .unwrap_or_default()
    }
}

struct FakeChild {
    pid: u32,
    behaviour: Behaviour,
    deadline: Option<tokio::time::Instant>,
    exit: Arc<watch::Sender<Option<ExitReason>>>,
    rx: watch::Receiver<Option<ExitReason>>,
    signals: Arc<Mutex<Vec<(KillSignal, StopProtocol)>>>,
}

impl FakeChild {
    fn set_exit(&self, reason: ExitReason) {
        self.exit.send_if_modified(|slot| {
            let unset = slot.is_none();
            if unset {
                *slot = Some(reason);
            }
            unset
        });
    }
}

#[async_trait]
impl ChildHandle for FakeChild {
    fn id(&self) -> u32 {
        self.pid
    }

    fn try_wait(&mut self) -> Result<Option<ExitReason>, io::Error> {
        Ok(*self.rx.borrow())
    }

    async fn wait(&mut self) -> Result<ExitReason, io::Error> {
        if let (Some(deadline), Behaviour::Exit { code, .. }) = (self.deadline, self.behaviour) {
            if self.rx.borrow().is_none() {
                let mut rx = self.rx.clone();
                let exited = tokio::select! {
                    () = tokio::time::sleep_until(deadline) => false,
                    _ = rx.wait_for(Option::is_some) => true,
                };
                if !exited {
                    self.set_exit(ExitReason::Code(code));
                }
            }
        }
        let reason = *self
            .rx
            .wait_for(Option::is_some)
            .await
            .map_err(|_| io::Error::other("gone"))?;
        Ok(reason.unwrap_or(ExitReason::Unknown))
    }

    async fn kill(&mut self, signal: KillSignal, protocol: StopProtocol) -> Result<(), io::Error> {
        lock(&self.signals).push((signal, protocol));
        match signal {
            KillSignal::Term if self.behaviour != Behaviour::Stubborn => {
                self.set_exit(ExitReason::Signal(15));
            }
            KillSignal::Term => {}
            KillSignal::Kill => self.set_exit(ExitReason::Signal(9)),
        }
        Ok(())
    }
}

impl ProcessSpawner for FakeSpawner {
    type Child = FakeChild;

    fn spawn(&self, cmd: std::process::Command) -> Result<FakeChild, io::Error> {
        let envs: Vec<(String, Option<String>)> = cmd
            .get_envs()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.map(|v| v.to_string_lossy().into_owned()),
                )
            })
            .collect();
        let command = envs
            .iter()
            .find(|(k, _)| k == "YERD_PROCESS_COMMAND")
            .and_then(|(_, v)| v.clone())
            .unwrap_or_default();
        let mut inner = lock(&self.0);
        let behaviour = inner
            .behaviours
            .get(&command)
            .copied()
            .unwrap_or(Behaviour::Forever);
        if behaviour == Behaviour::FailSpawn {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such program"));
        }
        inner.next_pid += 1;
        let pid = 5000 + inner.next_pid;
        let (tx, rx) = watch::channel(None);
        let exit = Arc::new(tx);
        let signals = Arc::new(Mutex::new(Vec::new()));
        let deadline = match behaviour {
            Behaviour::Exit { after, .. } => Some(tokio::time::Instant::now() + after),
            _ => None,
        };
        inner.records.push(Record {
            pid,
            command,
            envs,
            exit: Arc::clone(&exit),
            signals: Arc::clone(&signals),
        });
        Ok(FakeChild {
            pid,
            behaviour,
            deadline,
            exit,
            rx,
            signals,
        })
    }
}

/// Wall-clock seconds since the epoch the fake readiness files are stamped
/// around.
const WALL_NOW: u64 = 1_000_000;

fn wall(secs: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(secs)
}

#[derive(Clone, Default)]
struct FakeProbe {
    ports: Arc<Mutex<HashSet<u16>>>,
    files: Arc<Mutex<HashMap<PathBuf, u64>>>,
}

#[async_trait]
impl ReadyProbe for FakeProbe {
    async fn tcp(&self, port: u16) -> bool {
        lock(&self.ports).contains(&port)
    }

    async fn file_mtime(&self, path: &Path) -> Option<SystemTime> {
        lock(&self.files).get(path).map(|modified| wall(*modified))
    }
}

/// A clock that follows tokio's (paused) time.
struct TestClock {
    std: Instant,
    tokio: tokio::time::Instant,
}

impl TestClock {
    fn new() -> Self {
        Self {
            std: Instant::now(),
            tokio: tokio::time::Instant::now(),
        }
    }
}

impl Clock for TestClock {
    fn now(&self) -> Instant {
        self.std + (tokio::time::Instant::now() - self.tokio)
    }
}

type Reg = SiteProcesses<FakeSpawner, TestClock, FakeProbe>;

#[derive(Default)]
struct FakeGoPreflight {
    block: Mutex<Option<String>>,
    calls: AtomicU64,
    lang: Mutex<Option<Language>>,
}

impl FakeGoPreflight {
    fn block_with(&self, message: Option<&str>) {
        *lock(&self.block) = message.map(str::to_owned);
    }

    fn calls(&self) -> u64 {
        self.calls.load(Ordering::SeqCst)
    }

    fn last_lang(&self) -> Option<Language> {
        *lock(&self.lang)
    }
}

#[async_trait]
impl GoPreflight for FakeGoPreflight {
    async fn block_reason(
        &self,
        _dirs: &PlatformDirs,
        _site_root: &Path,
        lang: Language,
    ) -> Option<String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        *lock(&self.lang) = Some(lang);
        lock(&self.block).clone()
    }
}

struct Harness {
    reg: Arc<Reg>,
    state: Arc<DaemonState>,
    spawner: FakeSpawner,
    probe: FakeProbe,
    table: Arc<UnkillableTable>,
    preflight: Arc<FakeGoPreflight>,
    tmp: tempfile::TempDir,
}

fn process(name: &str, command: &str, kind: ProcessKind, mode: ProcessMode) -> SiteProcess {
    SiteProcess::new(
        name,
        command,
        None,
        kind,
        mode,
        None,
        StopSignal::Term,
        None,
    )
    .unwrap()
}

fn daemon(name: &str, command: &str) -> SiteProcess {
    process(name, command, ProcessKind::Daemon, ProcessMode::OnRequest)
}

fn always(name: &str, command: &str) -> SiteProcess {
    process(name, command, ProcessKind::Daemon, ProcessMode::Always)
}

fn run(name: &str, command: &str) -> SiteProcess {
    process(name, command, ProcessKind::Run, ProcessMode::OnRequest)
}

fn with_readiness(name: &str, command: &str, readiness: Readiness) -> SiteProcess {
    SiteProcess::new(
        name,
        command,
        None,
        ProcessKind::Daemon,
        ProcessMode::OnRequest,
        Some(readiness),
        StopSignal::Term,
        None,
    )
    .unwrap()
}

fn with_stop(name: &str, command: &str, signal: StopSignal, grace: u32) -> SiteProcess {
    SiteProcess::new(
        name,
        command,
        None,
        ProcessKind::Daemon,
        ProcessMode::OnRequest,
        None,
        signal,
        Some(grace),
    )
    .unwrap()
}

fn entry(processes: Vec<SiteProcess>) -> SiteProcessesConfigEntry {
    SiteProcessesConfigEntry {
        set: SiteProcessSet::new(None, None, processes).unwrap(),
        project_trust: None,
    }
}

async fn harness(processes: Vec<SiteProcess>) -> Harness {
    harness_with(processes, |_| {}).await
}

async fn harness_with(
    processes: Vec<SiteProcess>,
    edit: impl FnOnce(&mut yerd_config::Config),
) -> Harness {
    let tmp = tempfile::tempdir().unwrap();
    let state = state_in(tmp.path());
    let root = tmp.path().join("app");
    std::fs::create_dir_all(&root).unwrap();
    state
        .router
        .write()
        .await
        .insert(Site::linked("app", &root, PhpVersion::new(8, 3)).unwrap())
        .unwrap();
    {
        let mut cfg = state.config.lock().await;
        cfg.network.mode = OutboundProxyMode::Off;
        if !processes.is_empty() {
            cfg.site_processes
                .linked
                .insert("app".to_owned(), entry(processes));
        }
        edit(&mut cfg);
    }
    let spawner = FakeSpawner::default();
    let probe = FakeProbe::default();
    let table = Arc::new(UnkillableTable::wrap(FakeProcessTable::new()));
    let preflight = Arc::new(FakeGoPreflight::default());
    let reg = Arc::new(SiteProcesses::new(
        spawner.clone(),
        TestClock::new(),
        probe.clone(),
        Arc::clone(&table) as Arc<dyn ProcessTable + Send + Sync>,
        Arc::clone(&preflight) as Arc<dyn GoPreflight>,
        test_shell(),
    ));
    let state = Arc::new(state);
    reg.reconcile(&state, Launch::Now).await;
    Harness {
        reg,
        state,
        spawner,
        probe,
        table,
        preflight,
        tmp,
    }
}

impl Harness {
    async fn rt(&self) -> Arc<SiteRuntime> {
        self.reg.sites.read().await.get("app").cloned().unwrap()
    }

    async fn phase(&self) -> SitePhase {
        self.rt().await.phase()
    }

    async fn set_processes(&self, processes: Vec<SiteProcess>) {
        self.edit(|cfg| {
            cfg.site_processes
                .linked
                .insert("app".to_owned(), entry(processes));
        })
        .await;
    }

    async fn edit(&self, f: impl FnOnce(&mut yerd_config::Config)) {
        f(&mut *self.state.config.lock().await);
        self.reg.reconcile(&self.state, Launch::Now).await;
    }

    async fn admit(&self, origin: RequestOrigin, navigation: bool) -> Admission {
        self.reg
            .admit(&self.state, "app", AdmitRequest { origin, navigation })
            .await
    }

    async fn local(&self) -> Admission {
        self.admit(RequestOrigin::Local, false).await
    }

    fn driver(&self, process: SiteProcess) -> DriverHandle {
        self.driver_with(process, Vec::new(), false)
    }

    fn driver_with(
        &self,
        process: SiteProcess,
        predecessors: Vec<watch::Receiver<bool>>,
        deferred: bool,
    ) -> DriverHandle {
        spawn_driver(
            &self.reg.shared,
            DriverSpec {
                id: self.reg.shared.next_id(),
                site: "app".to_owned(),
                process,
                root: self.tmp.path().join("app"),
                predecessors,
                deferred,
            },
            None,
        )
    }

    fn log(&self, name: &str) -> PathBuf {
        spawn::log_path(&self.state.dirs, "app", name)
    }
}

async fn until(what: &str, mut done: impl FnMut() -> bool) {
    for _ in 0..100_000 {
        if done() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("never reached: {what}");
}

async fn until_phase(h: &Harness, want: SitePhase) {
    let rt = h.rt().await;
    until(&format!("phase {want:?}"), || rt.phase() == want).await;
}

async fn settled(handle: &DriverHandle) -> ProcessSnapshot {
    let mut rx = handle.snapshot.clone();
    let snapshot = rx.wait_for(ProcessSnapshot::settled).await.unwrap().clone();
    snapshot
}

async fn done(handle: &DriverHandle) {
    let mut rx = handle.done.clone();
    rx.wait_for(|d| *d).await.unwrap();
}

fn is_ready(admission: &Admission) -> bool {
    matches!(admission, Admission::Ready(Some(_)))
}

fn kill(pid: u32) -> RecordedSignal {
    RecordedSignal { pid, force: true }
}

#[tokio::test(start_paused = true)]
async fn driver_reaches_running_on_each_readiness_kind() {
    let h = harness(Vec::new()).await;
    lock(&h.probe.ports).insert(5173);
    let hot = h.tmp.path().join("app").join("public").join("hot");
    for process in [
        daemon("plain", "plain"),
        with_readiness("tcp", "tcp", Readiness::Tcp(5173)),
        with_readiness("file", "file", Readiness::File("public/hot".to_owned())),
        with_readiness("delay", "delay", Readiness::Delay(5)),
    ] {
        let started = tokio::time::Instant::now();
        let handle = h.driver(process.clone());
        if process.name() == "file" {
            until("file spawned", || h.spawner.spawned("file") == 1).await;
            lock(&h.probe.files).insert(hot.clone(), WALL_NOW);
        }
        let snapshot = settled(&handle).await;
        assert_eq!(
            snapshot.state,
            ProcessRunState::Running,
            "{}",
            process.name()
        );
        assert!(snapshot.pid.is_some());
        let waited = tokio::time::Instant::now() - started;
        match process.name() {
            "plain" => assert!(waited >= Duration::from_secs(3)),
            "delay" => assert!(waited >= Duration::from_secs(5)),
            _ => assert!(waited < Duration::from_secs(1), "{}", process.name()),
        }
        handle.request_stop();
        done(&handle).await;
    }
}

#[tokio::test(start_paused = true)]
async fn a_readiness_file_left_from_before_the_spawn_does_not_count() {
    let h = harness(Vec::new()).await;
    let hot = h.tmp.path().join("app").join("public").join("hot");
    lock(&h.probe.files).insert(hot.clone(), WALL_NOW);
    let handle = h.driver(with_readiness(
        "vite",
        "vite",
        Readiness::File("public/hot".to_owned()),
    ));
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(handle.snapshot.borrow().state, ProcessRunState::Starting);

    lock(&h.probe.files).insert(hot, WALL_NOW + 1);
    let snapshot = settled(&handle).await;
    assert_eq!(snapshot.state, ProcessRunState::Running);
    handle.request_stop();
    done(&handle).await;
}

#[tokio::test(start_paused = true)]
async fn a_tcp_check_that_never_opens_times_out_and_retries() {
    let h = harness(Vec::new()).await;
    let handle = h.driver(with_readiness("vite", "vite", Readiness::Tcp(5173)));
    until("second spawn", || h.spawner.spawned("vite") >= 2).await;
    let first = h.spawner.pids("vite")[0];
    assert_eq!(h.spawner.signals(first)[0].0, KillSignal::Term);
    assert!(handle
        .snapshot
        .borrow()
        .last_error
        .as_deref()
        .unwrap()
        .contains("not ready"));
    handle.request_stop();
    done(&handle).await;
}

#[tokio::test(start_paused = true)]
async fn the_laravel_rust_server_gets_the_cold_build_window() {
    let h = harness(Vec::new()).await;
    let command = yerd_core::laravel_rust::managed_command(8100);
    let handle = h.driver(yerd_core::laravel_rust::server_process(8100).unwrap());
    tokio::time::sleep(Duration::from_secs(120)).await;
    assert_eq!(h.spawner.spawned(&command), 1);
    assert_eq!(handle.snapshot.borrow().state, ProcessRunState::Starting);
    assert!(handle.snapshot.borrow().last_error.is_none());

    lock(&h.probe.ports).insert(8100);
    let snapshot = settled(&handle).await;
    assert_eq!(snapshot.state, ProcessRunState::Running);
    assert_eq!(h.spawner.spawned(&command), 1);
    handle.request_stop();
    done(&handle).await;
}

fn go_server(port: u16) -> SiteProcess {
    yerd_core::laravel_app::server_process(yerd_core::laravel_app::AppFramework::Go, port).unwrap()
}

const GO_MISSING: &str = "Go isn't installed. Laravel Go needs Go 1.27 or newer: run `yerd install tool go`, or click Install on the Go card in Yerd's Tooling.";

#[tokio::test(start_paused = true)]
async fn a_blocked_go_preflight_fails_the_go_server_without_spawning() {
    let h = harness(Vec::new()).await;
    h.preflight.block_with(Some(GO_MISSING));
    std::fs::create_dir_all(h.log("laravel-go").parent().unwrap()).unwrap();
    std::fs::write(h.log("laravel-go"), "an earlier run's output\n").unwrap();
    let handle = h.driver(go_server(8100));
    let snapshot = settled(&handle).await;
    assert_eq!(snapshot.state, ProcessRunState::Failed);
    assert_eq!(snapshot.last_error.as_deref(), Some(GO_MISSING));
    assert!(snapshot.log_tail.is_empty(), "{:?}", snapshot.log_tail);
    assert_eq!(h.spawner.total(), 0);
    assert_eq!(h.preflight.calls(), 1);
    done(&handle).await;
}

#[tokio::test(start_paused = true)]
async fn the_go_preflight_renders_in_the_registry_language() {
    let h = harness(Vec::new()).await;
    h.reg.set_language(Language::Fr);
    assert_eq!(h.reg.shared.lang(), Language::Fr);
    h.preflight.block_with(Some(GO_MISSING));
    let handle = h.driver(go_server(8100));
    settled(&handle).await;
    assert_eq!(h.preflight.last_lang(), Some(Language::Fr));
    done(&handle).await;
}

#[tokio::test(start_paused = true)]
async fn the_go_preflight_is_never_asked_about_other_processes() {
    let h = harness(Vec::new()).await;
    h.preflight.block_with(Some(GO_MISSING));
    let rust_command = yerd_core::laravel_rust::managed_command(8100);
    let rust = h.driver(yerd_core::laravel_rust::server_process(8100).unwrap());
    let vite = h.driver(daemon("vite", "vite"));
    until("both spawned", || {
        h.spawner.spawned(&rust_command) == 1 && h.spawner.spawned("vite") == 1
    })
    .await;
    assert_eq!(h.preflight.calls(), 0);
    rust.request_stop();
    vite.request_stop();
    done(&rust).await;
    done(&vite).await;
}

#[tokio::test(start_paused = true)]
async fn the_laravel_go_server_gets_the_cold_build_window_when_go_is_fine() {
    let h = harness(Vec::new()).await;
    let command = yerd_core::laravel_app::managed_command(8100);
    let handle = h.driver(go_server(8100));
    tokio::time::sleep(Duration::from_secs(120)).await;
    assert_eq!(h.spawner.spawned(&command), 1);
    assert_eq!(handle.snapshot.borrow().state, ProcessRunState::Starting);
    assert!(handle.snapshot.borrow().last_error.is_none());
    assert_eq!(h.preflight.calls(), 1);

    lock(&h.probe.ports).insert(8100);
    let snapshot = settled(&handle).await;
    assert_eq!(snapshot.state, ProcessRunState::Running);
    handle.request_stop();
    done(&handle).await;
}

#[tokio::test(start_paused = true)]
async fn a_cold_go_site_blocked_by_the_preflight_serves_the_failure() {
    let h = harness(vec![go_server(8100)]).await;
    h.preflight.block_with(Some(GO_MISSING));
    let reg = Arc::clone(&h.reg);
    let state = Arc::clone(&h.state);
    let held = tokio::spawn(async move {
        reg.admit(
            &state,
            "app",
            AdmitRequest {
                origin: RequestOrigin::Local,
                navigation: false,
            },
        )
        .await
    });
    let Admission::Failed {
        process,
        message,
        log_tail,
        ..
    } = held.await.unwrap()
    else {
        panic!("expected Failed");
    };
    assert_eq!(process, "laravel-go");
    assert_eq!(message, GO_MISSING);
    assert!(log_tail.is_empty());
    assert_eq!(h.spawner.total(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_crash_after_running_restarts_with_backoff_after_killing_the_group() {
    let h = harness(Vec::new()).await;
    let handle = h.driver(daemon("vite", "vite"));
    settled(&handle).await;
    let pid = h.spawner.pids("vite")[0];
    h.table.set_group_alive(pid, true);

    h.spawner.crash(pid, ExitReason::Code(1));
    until("respawn", || h.spawner.spawned("vite") == 2).await;

    assert_eq!(h.table.signals(), vec![kill(pid)]);
    let snapshot = settled(&handle).await;
    assert_eq!(snapshot.state, ProcessRunState::Running);
    assert_eq!(snapshot.restarts, 1);
    handle.request_stop();
    done(&handle).await;
}

#[tokio::test(start_paused = true)]
async fn three_failed_starts_are_a_permanent_failure() {
    let h = harness(Vec::new()).await;
    h.spawner.behave(
        "bad",
        Behaviour::Exit {
            after: Duration::from_millis(100),
            code: 2,
        },
    );
    let handle = h.driver(daemon("bad", "bad"));
    let snapshot = settled(&handle).await;
    assert_eq!(snapshot.state, ProcessRunState::Failed);
    assert_eq!(snapshot.exit_code, Some(2));
    assert_eq!(h.spawner.spawned("bad"), 3);
    done(&handle).await;
}

#[tokio::test(start_paused = true)]
async fn a_spawn_error_is_retried_then_reported() {
    let h = harness(Vec::new()).await;
    h.spawner.behave("missing", Behaviour::FailSpawn);
    let handle = h.driver(daemon("missing", "missing"));
    let snapshot = settled(&handle).await;
    assert_eq!(snapshot.state, ProcessRunState::Failed);
    assert!(snapshot.last_error.unwrap().contains("could not start"));
}

#[tokio::test(start_paused = true)]
async fn stop_sends_the_configured_signal_then_sigkill_after_the_grace() {
    let h = harness(Vec::new()).await;
    h.spawner.behave("stubborn", Behaviour::Stubborn);
    let handle = h.driver(with_stop("worker", "stubborn", StopSignal::Int, 2));
    settled(&handle).await;
    let pid = h.spawner.pids("stubborn")[0];
    let stopped_at = tokio::time::Instant::now();

    handle.request_stop();
    done(&handle).await;

    assert!(tokio::time::Instant::now() - stopped_at >= Duration::from_secs(2));
    let signals = h.spawner.signals(pid);
    assert_eq!(
        signals[0],
        (
            KillSignal::Term,
            StopProtocol::GroupSignal(yerd_supervise::GracefulSignal::Int)
        )
    );
    assert!(signals.iter().any(|(s, _)| *s == KillSignal::Kill));
    assert_eq!(h.table.signals(), vec![kill(pid)]);
    assert_eq!(handle.snapshot.borrow().state, ProcessRunState::Stopped);
}

#[tokio::test(start_paused = true)]
async fn stopping_waits_for_the_group_not_the_leader() {
    let h = harness(Vec::new()).await;
    let handle = h.driver(daemon("vite", "vite"));
    settled(&handle).await;
    let pid = h.spawner.pids("vite")[0];
    h.table.set_group_alive(pid, true);

    handle.request_stop();
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(handle.snapshot.borrow().state, ProcessRunState::Stopping);
    assert!(!handle.is_done());
    assert_eq!(h.spawner.live(), 0);

    h.table.set_group_alive(pid, false);
    done(&handle).await;
    assert!(h.table.signals().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_group_that_outlives_its_leader_gets_a_group_kill_at_the_grace() {
    let h = harness(Vec::new()).await;
    let handle = h.driver(daemon("vite", "vite"));
    settled(&handle).await;
    let pid = h.spawner.pids("vite")[0];
    h.table.set_group_alive(pid, true);
    let stopped_at = tokio::time::Instant::now();

    handle.request_stop();
    done(&handle).await;

    assert!(tokio::time::Instant::now() - stopped_at >= Duration::from_secs(10));
    assert_eq!(h.table.signals(), vec![kill(pid)]);
    assert!(!h.table.group_alive(pid));
}

#[tokio::test(start_paused = true)]
async fn a_run_exiting_non_zero_fails_with_its_log_tail() {
    let h = harness(Vec::new()).await;
    h.spawner.behave(
        "composer install",
        Behaviour::Exit {
            after: Duration::from_secs(1),
            code: 3,
        },
    );
    let handle = h.driver(run("deps", "composer install"));
    until("spawn", || h.spawner.spawned("composer install") == 1).await;
    std::fs::write(h.log("deps"), "resolving\nboom: missing ext\n").unwrap();

    let snapshot = settled(&handle).await;

    assert_eq!(snapshot.state, ProcessRunState::Failed);
    assert_eq!(snapshot.exit_code, Some(3));
    assert_eq!(snapshot.log_tail, vec!["resolving", "boom: missing ext"]);
    assert!(snapshot.last_error.unwrap().contains("deps failed"));
}

#[tokio::test(start_paused = true)]
async fn a_run_that_overruns_its_timeout_is_killed_and_fails() {
    let h = harness_with(Vec::new(), |cfg| {
        cfg.site_process_defaults.run_timeout_secs = 5;
    })
    .await;
    let handle = h.driver(run("migrate", "migrate"));
    let snapshot = settled(&handle).await;
    assert_eq!(snapshot.state, ProcessRunState::Failed);
    assert!(snapshot.last_error.unwrap().contains("within 5 s"));
    assert_eq!(h.spawner.live(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_run_that_exits_zero_kills_its_stray_children() {
    let h = harness(Vec::new()).await;
    h.spawner.behave(
        "build",
        Behaviour::Exit {
            after: Duration::from_millis(200),
            code: 0,
        },
    );
    let handle = h.driver(run("build", "build"));
    until("spawn", || h.spawner.spawned("build") == 1).await;
    let pid = h.spawner.pids("build")[0];
    h.table.set_group_alive(pid, true);
    let snapshot = settled(&handle).await;
    assert_eq!(snapshot.state, ProcessRunState::Exited);
    assert_eq!(snapshot.exit_code, Some(0));
    done(&handle).await;
    assert_eq!(h.table.signals(), vec![kill(pid)]);
    assert!(!spawn::pid_path(&h.state.dirs, "app", "build").exists());
}

#[tokio::test(start_paused = true)]
async fn a_successor_waits_for_its_predecessor_and_a_stop_there_spawns_nothing() {
    let h = harness(Vec::new()).await;
    h.spawner.behave("old", Behaviour::Stubborn);
    let old = h.driver(daemon("vite", "old"));
    settled(&old).await;
    old.request_stop();
    let next = h.driver_with(daemon("vite", "new"), vec![old.done.clone()], false);
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(h.spawner.spawned("new"), 0);

    next.request_stop();
    done(&next).await;

    assert_eq!(h.spawner.spawned("new"), 0);
    assert!(!old.is_done());
    done(&old).await;
}

#[tokio::test(start_paused = true)]
async fn a_successor_spawns_once_its_predecessor_is_done() {
    let h = harness(Vec::new()).await;
    let old = h.driver(daemon("vite", "old"));
    settled(&old).await;
    let pid = h.spawner.pids("old")[0];
    h.table.set_group_alive(pid, true);
    old.request_stop();
    let next = h.driver_with(daemon("vite", "new"), vec![old.done.clone()], false);
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(h.spawner.spawned("new"), 0);
    h.table.set_group_alive(pid, false);
    settled(&next).await;
    assert!(old.is_done());
    assert_eq!(h.spawner.spawned("new"), 1);
    next.request_stop();
    done(&next).await;
}

#[cfg(unix)]
#[tokio::test]
async fn a_real_run_process_logs_its_output_and_exit_code() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = crate::test_support::dirs_in(tmp.path());
    let root = tmp.path().join("app");
    std::fs::create_dir_all(&root).unwrap();
    let reg = Arc::new(new_registry(test_shell()));
    *lock(&reg.shared.launch) = Some(LaunchCtx {
        plan: ChildEnvPlan::default(),
        dirs: dirs.clone(),
        boot_id: "1".to_owned(),
        shim_dir: tmp.path().join("bin"),
        cargo_bin: None,
        shell: spawn::LaunchShell {
            path: "/bin/sh".to_owned(),
            interactive: false,
        },
    });
    let handle = spawn_driver(
        &reg.shared,
        DriverSpec {
            id: 1,
            site: "app".to_owned(),
            process: run("hello", "printf hi; exit 3"),
            root,
            predecessors: Vec::new(),
            deferred: false,
        },
        None,
    );
    let snapshot = tokio::time::timeout(Duration::from_secs(20), settled(&handle))
        .await
        .unwrap();
    assert_eq!(snapshot.state, ProcessRunState::Failed);
    assert_eq!(snapshot.exit_code, Some(3));
    let log = std::fs::read_to_string(spawn::log_path(&dirs, "app", "hello")).unwrap();
    assert_eq!(log, "hi");
    tokio::time::timeout(Duration::from_secs(10), done(&handle))
        .await
        .unwrap();
    assert!(!spawn::pid_path(&dirs, "app", "hello").exists());
}

#[tokio::test(start_paused = true)]
async fn concurrent_requests_on_a_cold_site_share_one_warm_up() {
    let h = harness(vec![daemon("vite", "vite")]).await;
    let mut tasks = Vec::new();
    for _ in 0..20 {
        let reg = Arc::clone(&h.reg);
        let state = Arc::clone(&h.state);
        tasks.push(tokio::spawn(async move {
            reg.admit(
                &state,
                "app",
                AdmitRequest {
                    origin: RequestOrigin::Local,
                    navigation: false,
                },
            )
            .await
        }));
    }
    for task in tasks {
        assert!(is_ready(&task.await.unwrap()));
    }
    assert_eq!(h.spawner.spawned("vite"), 1);
    assert_eq!(h.phase().await, SitePhase::Ready);
    assert!(is_ready(&h.admit(RequestOrigin::Local, true).await));
}

#[tokio::test(start_paused = true)]
async fn a_navigation_during_warm_up_gets_the_loading_page_at_once() {
    let h = harness(vec![daemon("vite", "vite")]).await;
    let started = tokio::time::Instant::now();
    let answer = h.admit(RequestOrigin::Local, true).await;
    assert!(matches!(answer, Admission::WarmingUp { .. }));
    assert!(tokio::time::Instant::now() - started < Duration::from_secs(1));
    assert_eq!(h.phase().await, SitePhase::WarmingUp);
}

#[tokio::test(start_paused = true)]
async fn a_held_request_past_the_hold_time_gets_warming_up() {
    let h = harness_with(
        vec![with_readiness("vite", "vite", Readiness::Tcp(5173))],
        |cfg| cfg.site_process_defaults.hold_secs = 5,
    )
    .await;
    let started = tokio::time::Instant::now();
    let answer = h.local().await;
    assert!(matches!(answer, Admission::WarmingUp { .. }));
    let waited = tokio::time::Instant::now() - started;
    assert!(waited >= Duration::from_secs(5) && waited < Duration::from_secs(6));
}

#[tokio::test(start_paused = true)]
async fn a_failed_run_shows_its_tail_and_only_retries_after_the_cooldown() {
    let h = harness(vec![run("deps", "deps"), daemon("vite", "vite")]).await;
    h.spawner.behave(
        "deps",
        Behaviour::Exit {
            after: Duration::from_secs(1),
            code: 1,
        },
    );
    let reg = Arc::clone(&h.reg);
    let state = Arc::clone(&h.state);
    let held = tokio::spawn(async move {
        reg.admit(
            &state,
            "app",
            AdmitRequest {
                origin: RequestOrigin::Local,
                navigation: false,
            },
        )
        .await
    });
    until("spawn", || h.spawner.spawned("deps") == 1).await;
    std::fs::write(h.log("deps"), "Your lock file is out of date\n").unwrap();
    let Admission::Failed {
        process, log_tail, ..
    } = held.await.unwrap()
    else {
        panic!("expected Failed");
    };
    assert_eq!(process, "deps");
    assert_eq!(log_tail, vec!["Your lock file is out of date"]);
    assert_eq!(h.spawner.spawned("vite"), 0);

    assert!(matches!(h.local().await, Admission::Failed { .. }));
    assert_eq!(h.spawner.spawned("deps"), 1);

    tokio::time::sleep(Duration::from_secs(11)).await;
    h.spawner.behave(
        "deps",
        Behaviour::Exit {
            after: Duration::ZERO,
            code: 0,
        },
    );
    assert!(is_ready(&h.local().await));
    assert_eq!(h.spawner.spawned("deps"), 2);
    assert_eq!(h.spawner.spawned("vite"), 1);
}

#[tokio::test(start_paused = true)]
async fn shared_traffic_that_may_not_wake_passes_through_but_counts_as_activity() {
    let h = harness_with(vec![daemon("vite", "vite")], |cfg| {
        cfg.site_process_defaults.wake_on_shared = false;
    })
    .await;
    let answer = h.admit(RequestOrigin::Tunnel, true).await;
    assert!(is_ready(&answer));
    assert_eq!(h.spawner.total(), 0);
    assert_eq!(h.phase().await, SitePhase::Cold);
    assert_eq!(h.rt().await.active.load(Ordering::SeqCst), 1);
    drop(answer);
    assert_eq!(h.rt().await.active.load(Ordering::SeqCst), 0);
    assert!(is_ready(&h.admit(RequestOrigin::Lan, false).await));
    assert_eq!(h.spawner.total(), 0);
}

#[tokio::test(start_paused = true)]
async fn an_open_lease_blocks_idle_stop_and_its_drop_starts_the_timer() {
    let h = harness_with(
        vec![daemon("vite", "vite"), always("horizon", "horizon")],
        |cfg| cfg.site_process_defaults.idle_minutes = 1,
    )
    .await;
    let lease = h.local().await;
    assert!(is_ready(&lease));
    tokio::time::sleep(Duration::from_secs(120)).await;
    h.reg.sweep().await;
    assert_eq!(h.phase().await, SitePhase::Ready);

    drop(lease);
    tokio::time::sleep(Duration::from_secs(30)).await;
    h.reg.sweep().await;
    assert_eq!(h.phase().await, SitePhase::Ready);
    tokio::time::sleep(Duration::from_secs(31)).await;
    h.reg.sweep().await;
    until_phase(&h, SitePhase::Cold).await;
    assert_eq!(h.spawner.live_of("vite"), 0);
    assert_eq!(h.spawner.live_of("horizon"), 1);
}

#[tokio::test(start_paused = true)]
async fn a_request_while_stopping_re_warms_after_the_stop() {
    let h = harness_with(vec![daemon("vite", "vite")], |cfg| {
        cfg.site_process_defaults.idle_minutes = 1;
    })
    .await;
    h.spawner.behave("vite", Behaviour::Stubborn);
    assert!(is_ready(&h.local().await));
    tokio::time::sleep(Duration::from_secs(61)).await;
    h.reg.sweep().await;
    assert_eq!(h.phase().await, SitePhase::Stopping { rewarm: false });

    let answer = h.local().await;
    assert!(is_ready(&answer));
    assert_eq!(h.spawner.spawned("vite"), 2);
    assert_eq!(h.spawner.live_of("vite"), 1);
}

#[tokio::test(start_paused = true)]
async fn a_warm_up_longer_than_the_idle_timeout_is_not_stopped_at_the_next_sweep() {
    let h = harness_with(
        vec![with_readiness("vite", "vite", Readiness::Delay(90))],
        |cfg| {
            cfg.site_process_defaults.idle_minutes = 1;
            cfg.site_process_defaults.hold_secs = 120;
        },
    )
    .await;
    assert!(is_ready(&h.admit(RequestOrigin::Local, false).await));
    h.reg.sweep().await;
    assert_eq!(h.phase().await, SitePhase::Ready);
}

#[tokio::test(start_paused = true)]
async fn a_stop_during_warm_up_leaves_nothing_running() {
    let h = harness(vec![
        with_readiness("vite", "vite", Readiness::Tcp(5173)),
        with_readiness("api", "api", Readiness::Tcp(8000)),
    ])
    .await;
    assert!(matches!(
        h.admit(RequestOrigin::Local, true).await,
        Admission::WarmingUp { .. }
    ));
    until("both spawned", || h.spawner.total() == 2).await;

    assert_eq!(h.reg.stop(&h.state, "app", None).await, Response::Ok);

    assert_eq!(h.phase().await, SitePhase::Cold);
    assert_eq!(h.spawner.live(), 0);
    let rt = h.rt().await;
    let core = lock(&rt.core);
    assert!(core
        .slots
        .values()
        .all(|s| s.current.is_none() && s.retired.is_empty()));
}

#[tokio::test(start_paused = true)]
async fn nothing_starts_once_shutting_down() {
    let h = harness(vec![daemon("vite", "vite")]).await;
    h.spawner.behave("vite", Behaviour::Stubborn);
    assert!(is_ready(&h.local().await));
    {
        let rt = h.rt().await;
        let mut core = lock(&rt.core);
        h.reg.apply(&rt, &mut core, SiteEvent::IdleExpired);
        h.reg.apply(&rt, &mut core, SiteEvent::Wake);
        assert_eq!(core.phase, SitePhase::Stopping { rewarm: true });
    }
    h.reg.shared.shutting_down.store(true, Ordering::SeqCst);
    until_phase(&h, SitePhase::Cold).await;
    assert_eq!(h.spawner.spawned("vite"), 1);

    assert!(matches!(h.local().await, Admission::WarmingUp { .. }));
    assert_eq!(h.spawner.spawned("vite"), 1);
    assert_eq!(
        h.reg.start(&h.state, "app", None, false).await,
        start_failed("Yerd is shutting down")
    );
}

#[tokio::test(start_paused = true)]
async fn an_always_process_giving_up_leaves_the_site_ready() {
    let h = harness(vec![daemon("vite", "vite"), always("worker", "worker")]).await;
    assert!(is_ready(&h.local().await));
    h.spawner.behave(
        "worker",
        Behaviour::Exit {
            after: Duration::ZERO,
            code: 1,
        },
    );
    for pid in h.spawner.pids("worker") {
        h.spawner.crash(pid, ExitReason::Code(1));
    }
    let rt = h.rt().await;
    let worker = lock(&rt.core).slots["worker"]
        .current
        .as_ref()
        .unwrap()
        .snapshot
        .clone();
    let mut worker = worker;
    worker
        .wait_for(|s| s.state == ProcessRunState::Failed)
        .await
        .unwrap();
    assert_eq!(h.phase().await, SitePhase::Ready);
}

#[tokio::test(start_paused = true)]
async fn an_on_request_process_giving_up_after_ready_fails_the_site() {
    let h = harness(vec![daemon("vite", "vite")]).await;
    assert!(is_ready(&h.local().await));
    h.spawner.behave(
        "vite",
        Behaviour::Exit {
            after: Duration::ZERO,
            code: 1,
        },
    );
    let pid = h.spawner.pids("vite")[0];
    h.spawner.crash(pid, ExitReason::Code(1));
    until_phase(&h, SitePhase::Failed).await;
    assert!(matches!(h.local().await, Admission::Failed { .. }));
}

#[tokio::test(start_paused = true)]
async fn reconcile_starts_always_processes_and_follows_definition_changes() {
    let h = harness(vec![always("horizon", "horizon"), daemon("vite", "vite")]).await;
    until("horizon", || h.spawner.live_of("horizon") == 1).await;
    assert_eq!(h.spawner.spawned("vite"), 0);

    h.set_processes(vec![
        always("horizon", "horizon"),
        always("reverb", "reverb"),
        daemon("vite", "vite"),
    ])
    .await;
    until("reverb", || h.spawner.live_of("reverb") == 1).await;
    assert_eq!(h.spawner.spawned("horizon"), 1);

    h.set_processes(vec![always("horizon", "horizon"), daemon("vite", "vite")])
        .await;
    until("reverb stopped", || h.spawner.live_of("reverb") == 0).await;
    assert_eq!(h.spawner.live_of("horizon"), 1);
}

#[tokio::test(start_paused = true)]
async fn a_removed_site_disappears_only_after_its_drivers_stop() {
    let h = harness(vec![always("horizon", "horizon")]).await;
    h.spawner.behave("horizon", Behaviour::Stubborn);
    until("horizon", || h.spawner.live_of("horizon") == 1).await;
    h.spawner.behave("horizon", Behaviour::Forever);
    let pid = h.spawner.pids("horizon")[0];
    h.table.set_group_alive(pid, true);

    h.edit(|cfg| {
        cfg.site_processes.linked.clear();
    })
    .await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(h.reg.sites.read().await.contains_key("app"));

    h.table.set_group_alive(pid, false);
    let reg = Arc::clone(&h.reg);
    for _ in 0..10_000 {
        if !reg.sites.read().await.contains_key("app") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(!h.reg.sites.read().await.contains_key("app"));
    assert_eq!(h.spawner.live(), 0);
}

#[tokio::test(start_paused = true)]
async fn changing_an_on_request_command_on_a_ready_site_cools_it() {
    let h = harness(vec![daemon("vite", "npm run dev")]).await;
    assert!(is_ready(&h.local().await));
    h.set_processes(vec![daemon("vite", "pnpm dev")]).await;
    until_phase(&h, SitePhase::Cold).await;
    assert_eq!(h.spawner.live(), 0);

    assert!(is_ready(&h.local().await));
    assert_eq!(h.spawner.spawned("pnpm dev"), 1);
    assert_eq!(h.spawner.live_of("npm run dev"), 0);
}

#[tokio::test(start_paused = true)]
async fn changing_the_set_during_warm_up_restarts_it_with_the_new_set() {
    let h = harness(vec![with_readiness("vite", "old", Readiness::Tcp(5173))]).await;
    assert!(matches!(
        h.admit(RequestOrigin::Local, true).await,
        Admission::WarmingUp { .. }
    ));
    until("old spawned", || h.spawner.spawned("old") == 1).await;
    h.set_processes(vec![daemon("vite", "new")]).await;
    until_phase(&h, SitePhase::Ready).await;
    assert_eq!(h.spawner.live_of("old"), 0);
    assert_eq!(h.spawner.live_of("new"), 1);
}

#[tokio::test(start_paused = true)]
async fn a_manually_stopped_always_process_stays_stopped_across_unrelated_changes() {
    let h = harness(vec![always("horizon", "horizon")]).await;
    until("horizon", || h.spawner.live_of("horizon") == 1).await;
    assert_eq!(
        h.reg.stop(&h.state, "app", Some("horizon")).await,
        Response::Ok
    );
    assert_eq!(h.spawner.live(), 0);

    h.set_processes(vec![always("horizon", "horizon"), daemon("vite", "vite")])
        .await;
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!(h.spawner.spawned("horizon"), 1);

    assert_eq!(
        h.reg.start(&h.state, "app", Some("horizon"), false).await,
        Response::Ok
    );
    assert_eq!(h.spawner.live_of("horizon"), 1);
}

#[tokio::test(start_paused = true)]
async fn reconcile_never_waits_out_a_stop_grace() {
    let h = harness(vec![always("horizon", "horizon")]).await;
    h.spawner.behave("horizon", Behaviour::Stubborn);
    h.reg.stop(&h.state, "app", Some("horizon")).await;
    h.reg.start(&h.state, "app", Some("horizon"), false).await;
    until("horizon", || h.spawner.live_of("horizon") == 1).await;
    let pid = *h.spawner.pids("horizon").last().unwrap();
    let started = tokio::time::Instant::now();
    h.set_processes(Vec::new()).await;
    assert!(tokio::time::Instant::now() - started < Duration::from_secs(1));

    until("stop signal", || {
        h.spawner
            .signals(pid)
            .iter()
            .any(|(signal, _)| *signal == KillSignal::Term)
    })
    .await;
    assert!(tokio::time::Instant::now() - started < Duration::from_secs(1));
    assert_eq!(h.spawner.live_of("horizon"), 1);
    until("horizon killed", || h.spawner.live_of("horizon") == 0).await;
    assert!(tokio::time::Instant::now() - started >= Duration::from_secs(10));
}

#[tokio::test(start_paused = true)]
async fn a_changed_always_command_starts_only_after_the_old_group_is_gone() {
    let h = harness(vec![always("horizon", "old")]).await;
    until("old", || h.spawner.live_of("old") == 1).await;
    let pid = h.spawner.pids("old")[0];
    h.table.set_group_alive(pid, true);

    h.set_processes(vec![always("horizon", "new")]).await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(h.spawner.live_of("old"), 0);
    assert_eq!(h.spawner.spawned("new"), 0);

    h.table.set_group_alive(pid, false);
    until("new", || h.spawner.live_of("new") == 1).await;
}

#[tokio::test(start_paused = true)]
async fn a_renamed_always_process_starts_only_after_the_old_name_is_gone() {
    let h = harness(vec![always("reverb", "old")]).await;
    until("old", || h.spawner.live_of("old") == 1).await;
    let pid = h.spawner.pids("old")[0];
    h.table.set_group_alive(pid, true);

    h.set_processes(vec![always("websockets", "new")]).await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(h.spawner.live_of("old"), 0);
    assert_eq!(h.spawner.spawned("new"), 0);

    h.table.set_group_alive(pid, false);
    until("new", || h.spawner.live_of("new") == 1).await;
}

#[tokio::test(start_paused = true)]
async fn renaming_on_a_rewarming_site_stops_the_old_name_first() {
    let h = harness(vec![daemon("vite", "old")]).await;
    assert!(is_ready(&h.local().await));
    let old = h.spawner.pids("old")[0];
    h.table.set_group_alive(old, true);
    {
        let rt = h.rt().await;
        let mut core = lock(&rt.core);
        h.reg.apply(&rt, &mut core, SiteEvent::IdleExpired);
        h.reg.apply(&rt, &mut core, SiteEvent::Wake);
    }
    h.set_processes(vec![daemon("dev", "new")]).await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(h.spawner.spawned("new"), 0);

    h.table.set_group_alive(old, false);
    until_phase(&h, SitePhase::Ready).await;
    assert_eq!(h.spawner.live_of("new"), 1);
    assert_eq!(h.spawner.live_of("old"), 0);
}

#[tokio::test(start_paused = true)]
async fn unlink_then_link_keeps_the_new_runtime() {
    let h = harness(vec![always("horizon", "horizon")]).await;
    until("horizon", || h.spawner.live_of("horizon") == 1).await;
    let pid = h.spawner.pids("horizon")[0];
    h.table.set_group_alive(pid, true);
    let first = h.rt().await;

    h.edit(|cfg| cfg.site_processes.linked.clear()).await;
    h.set_processes(vec![always("horizon", "horizon")]).await;
    let second = h.rt().await;
    assert!(!Arc::ptr_eq(&first, &second));
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(h.spawner.spawned("horizon"), 1);

    h.table.set_group_alive(pid, false);
    until("replacement", || {
        h.spawner.live_of("horizon") == 1 && h.spawner.spawned("horizon") == 2
    })
    .await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(Arc::ptr_eq(&h.rt().await, &second));
}

#[tokio::test(start_paused = true)]
async fn shutdown_force_kills_a_stubborn_driver_inherited_from_a_removed_runtime() {
    let h = harness(Vec::new()).await;
    h.spawner.behave("stubborn", Behaviour::Stubborn);
    let worker = || {
        SiteProcess::new(
            "worker",
            "stubborn",
            None,
            ProcessKind::Daemon,
            ProcessMode::Always,
            None,
            StopSignal::Term,
            Some(600),
        )
        .unwrap()
    };
    h.set_processes(vec![worker()]).await;
    until("worker", || h.spawner.live_of("stubborn") == 1).await;
    let pid = h.spawner.pids("stubborn")[0];

    h.edit(|cfg| cfg.site_processes.linked.clear()).await;
    h.set_processes(vec![worker()]).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(h.spawner.spawned("stubborn"), 1);
    assert!(h.table.signals().is_empty());

    let started = tokio::time::Instant::now();
    h.reg.shutdown().await;
    assert!(tokio::time::Instant::now() - started < Duration::from_secs(60));
    assert!(
        h.table.signals().contains(&kill(pid)),
        "{:?}",
        h.table.signals()
    );
}

#[tokio::test(start_paused = true)]
async fn a_site_removed_mid_warm_up_or_rewarm_never_spawns_again() {
    for rewarm in [false, true] {
        let h = harness(vec![with_readiness("vite", "vite", Readiness::Tcp(5173))]).await;
        h.spawner.behave("vite", Behaviour::Stubborn);
        assert!(matches!(
            h.admit(RequestOrigin::Local, true).await,
            Admission::WarmingUp { .. }
        ));
        until("vite", || h.spawner.spawned("vite") == 1).await;
        if rewarm {
            let rt = h.rt().await;
            let mut core = lock(&rt.core);
            h.reg
                .apply(&rt, &mut core, SiteEvent::Stop { explicit: false });
            assert_eq!(core.phase, SitePhase::Stopping { rewarm: true });
        }
        h.edit(|cfg| cfg.site_processes.linked.clear()).await;
        let reg = Arc::clone(&h.reg);
        for _ in 0..10_000 {
            if !reg.sites.read().await.contains_key("app") {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(
            !h.reg.sites.read().await.contains_key("app"),
            "rewarm {rewarm}"
        );
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert_eq!(h.spawner.spawned("vite"), 1, "rewarm {rewarm}");
        assert_eq!(h.spawner.live(), 0, "rewarm {rewarm}");
    }
}

#[tokio::test(start_paused = true)]
async fn interleaved_reconciles_leave_the_newest_config_applied() {
    let h = harness(vec![daemon("vite", "vite")]).await;
    let applied = h.reg.applied.lock().await;
    let reg = Arc::clone(&h.reg);
    let state = Arc::clone(&h.state);
    let first = tokio::spawn(async move { reg.reconcile(&state, Launch::Now).await });
    tokio::time::sleep(Duration::from_millis(10)).await;
    h.state
        .config
        .lock()
        .await
        .site_processes
        .linked
        .insert("app".to_owned(), entry(vec![daemon("vite", "newer")]));
    let reg = Arc::clone(&h.reg);
    let state = Arc::clone(&h.state);
    let second = tokio::spawn(async move { reg.reconcile(&state, Launch::Now).await });
    tokio::time::sleep(Duration::from_millis(10)).await;
    drop(applied);
    first.await.unwrap();
    second.await.unwrap();
    let applied = h.reg.applied.lock().await;
    assert_eq!(applied["app"].get("vite").unwrap().command(), "newer");
}

#[tokio::test(start_paused = true)]
async fn deferred_always_processes_wait_for_the_gate_and_use_the_refreshed_env() {
    let h = harness(Vec::new()).await;
    h.edit(|cfg| {
        cfg.site_processes
            .linked
            .insert("app".to_owned(), entry(vec![always("horizon", "horizon")]));
    })
    .await;
    let reg = Arc::clone(&h.reg);
    h.state
        .config
        .lock()
        .await
        .site_processes
        .linked
        .insert("app".to_owned(), entry(vec![always("worker", "worker")]));
    reg.reconcile(&h.state, Launch::Deferred).await;
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!(h.spawner.spawned("worker"), 0);

    {
        let mut cfg = h.state.config.lock().await;
        cfg.network.mode = OutboundProxyMode::Manual;
        cfg.network.http_proxy =
            Some(yerd_core::network::ProxyUrl::parse("http://proxy.corp:3128").unwrap());
    }
    h.state.network.invalidate();
    let (_tx, rx) = watch::channel(false);
    let gate = h.reg.spawn_launch_gate(Arc::clone(&h.state), rx);
    h.state.network.mark_ready();
    gate.await.unwrap();
    until("worker", || h.spawner.live_of("worker") == 1).await;
    let envs = h.spawner.envs("worker");
    assert!(envs.contains(&(
        "http_proxy".to_owned(),
        Some("http://proxy.corp:3128".to_owned())
    )));
}

#[tokio::test(start_paused = true)]
async fn shutdown_with_the_gate_never_opened_returns_quickly_with_nothing_spawned() {
    let h = harness(Vec::new()).await;
    h.state
        .config
        .lock()
        .await
        .site_processes
        .linked
        .insert("app".to_owned(), entry(vec![always("worker", "worker")]));
    h.reg.reconcile(&h.state, Launch::Deferred).await;
    let started = tokio::time::Instant::now();
    h.reg.shutdown().await;
    assert!(tokio::time::Instant::now() - started < Duration::from_secs(1));
    assert_eq!(h.spawner.total(), 0);
}

#[tokio::test(start_paused = true)]
async fn shutdown_stops_everything() {
    let h = harness(vec![daemon("vite", "vite"), always("worker", "worker")]).await;
    assert!(is_ready(&h.local().await));
    until("worker", || h.spawner.live_of("worker") == 1).await;
    h.reg.shutdown().await;
    assert_eq!(h.spawner.live(), 0);
    assert!(!spawn::pid_path(&h.state.dirs, "app", "vite").exists());
}

#[tokio::test(start_paused = true)]
async fn list_start_stop_and_logs() {
    let h = harness_with(
        vec![
            daemon("vite", "vite"),
            process("queue", "queue", ProcessKind::Daemon, ProcessMode::Manual),
        ],
        |cfg| {
            cfg.site_processes.linked.get_mut("app").unwrap().set = SiteProcessSet::new(
                Some(5),
                Some(false),
                vec![
                    daemon("vite", "vite"),
                    process("queue", "queue", ProcessKind::Daemon, ProcessMode::Manual),
                ],
            )
            .unwrap();
        },
    )
    .await;
    let Response::SiteProcesses { sites } = h.reg.list().await else {
        panic!("expected SiteProcesses");
    };
    assert_eq!(sites.len(), 1);
    assert_eq!(sites[0].phase, SiteProcessPhase::Cold);
    assert_eq!(sites[0].idle_timeout_minutes, 5);
    assert_eq!(sites[0].idle_timeout_override, Some(5));
    assert!(!sites[0].wake_on_shared);
    assert_eq!(sites[0].processes[0].state, ProcessRunState::Stopped);
    assert_eq!(sites[0].processes[0].stop_grace_secs, 10);

    assert_eq!(
        h.reg.start(&h.state, "app", None, false).await,
        Response::Ok
    );
    let Response::SiteProcesses { sites } = h.reg.list().await else {
        panic!("expected SiteProcesses");
    };
    assert_eq!(sites[0].phase, SiteProcessPhase::Ready);
    assert!(sites[0]
        .processes
        .iter()
        .all(|p| p.state == ProcessRunState::Running && p.pid.is_some()));

    std::fs::write(h.log("vite"), "a\nb\nc\n").unwrap();
    assert_eq!(
        h.reg.logs(&h.state, "app", "vite", 2).await,
        Response::SiteProcessLogs {
            lines: vec!["b".to_owned(), "c".to_owned()]
        }
    );
    assert!(matches!(
        h.reg.logs(&h.state, "app", "nope", 2).await,
        Response::Error {
            code: ErrorCode::NotFound,
            ..
        }
    ));
    assert!(matches!(
        h.reg.logs(&h.state, "ghost", "vite", 2).await,
        Response::Error {
            code: ErrorCode::NotFound,
            ..
        }
    ));

    assert_eq!(h.reg.stop(&h.state, "app", None).await, Response::Ok);
    assert_eq!(h.spawner.live(), 0);
    assert_eq!(h.phase().await, SitePhase::Cold);
}

#[tokio::test(start_paused = true)]
async fn a_failed_start_reports_the_message_and_tail() {
    let h = harness(vec![run("deps", "deps")]).await;
    h.spawner.behave(
        "deps",
        Behaviour::Exit {
            after: Duration::from_secs(1),
            code: 4,
        },
    );
    let reg = Arc::clone(&h.reg);
    let state = Arc::clone(&h.state);
    let start = tokio::spawn(async move { reg.start(&state, "app", None, false).await });
    until("spawn", || h.spawner.spawned("deps") == 1).await;
    std::fs::write(h.log("deps"), "missing php extension\n").unwrap();
    let Response::Error { code, message } = start.await.unwrap() else {
        panic!("expected an error");
    };
    assert_eq!(code, ErrorCode::ProcessStartFailed);
    assert!(message.contains("deps failed"), "{message}");
    assert!(message.contains("missing php extension"), "{message}");
}

#[tokio::test(start_paused = true)]
async fn a_named_on_request_stop_cools_the_whole_set() {
    let h = harness(vec![daemon("vite", "vite"), daemon("api", "api")]).await;
    assert!(is_ready(&h.local().await));
    assert_eq!(h.spawner.live(), 2);
    assert_eq!(
        h.reg.stop(&h.state, "app", Some("vite")).await,
        Response::Ok
    );
    assert_eq!(h.phase().await, SitePhase::Cold);
    assert_eq!(h.spawner.live(), 0);
    assert!(is_ready(&h.local().await));
    assert_eq!(h.spawner.live(), 2);
}

#[tokio::test(start_paused = true)]
async fn a_stop_that_outlasts_the_wait_names_the_processes_still_stopping() {
    let h = harness(vec![
        with_stop("worker", "stubborn", StopSignal::Term, 120),
        daemon("vite", "vite"),
    ])
    .await;
    h.spawner.behave("stubborn", Behaviour::Stubborn);
    assert!(is_ready(&h.local().await));
    assert_eq!(h.spawner.live(), 2);
    let pid = h.spawner.pids("stubborn")[0];
    h.table.set_unkillable(pid, true);

    let started = tokio::time::Instant::now();
    let Response::Error { code, message } = h.reg.stop(&h.state, "app", None).await else {
        panic!("expected an error");
    };
    assert!(tokio::time::Instant::now() - started >= Duration::from_secs(120));
    assert_eq!(code, ErrorCode::Internal);
    assert!(message.contains("still stopping"), "{message}");
    assert!(message.contains("worker"), "{message}");
    assert!(!message.contains("vite"), "{message}");
    assert!(spawn::pid_path(&h.state.dirs, "app", "worker").exists());

    h.table.set_unkillable(pid, false);
    let rt = h.rt().await;
    until("worker done", || {
        !lock(&rt.core).slots.values().any(Slot::is_running)
    })
    .await;
    assert!(!spawn::pid_path(&h.state.dirs, "app", "worker").exists());
}

#[tokio::test(start_paused = true)]
async fn a_stop_waits_out_a_stop_grace_longer_than_a_minute() {
    let h = harness(vec![SiteProcess::new(
        "horizon",
        "stubborn",
        None,
        ProcessKind::Daemon,
        ProcessMode::Always,
        None,
        StopSignal::Term,
        Some(70),
    )
    .unwrap()])
    .await;
    h.spawner.behave("stubborn", Behaviour::Stubborn);
    until("horizon", || h.spawner.live_of("stubborn") == 1).await;
    let started = tokio::time::Instant::now();

    assert_eq!(
        h.reg.stop(&h.state, "app", Some("horizon")).await,
        Response::Ok
    );
    assert!(tokio::time::Instant::now() - started >= Duration::from_secs(70));
    assert_eq!(h.spawner.live_of("stubborn"), 0);
}

#[tokio::test(start_paused = true)]
async fn an_explicit_start_is_not_stopped_by_the_next_sweep() {
    let h = harness_with(vec![daemon("vite", "vite")], |cfg| {
        cfg.site_process_defaults.idle_minutes = 1;
    })
    .await;
    tokio::time::sleep(Duration::from_secs(120)).await;
    assert_eq!(
        h.reg.start(&h.state, "app", None, false).await,
        Response::Ok
    );
    h.reg.sweep().await;
    assert_eq!(h.phase().await, SitePhase::Ready);
    assert_eq!(h.spawner.live(), 1);
}

#[tokio::test(start_paused = true)]
async fn an_explicit_start_bypasses_the_failure_cooldown() {
    let h = harness(vec![run("deps", "deps")]).await;
    h.spawner.behave(
        "deps",
        Behaviour::Exit {
            after: Duration::ZERO,
            code: 1,
        },
    );
    assert!(matches!(h.local().await, Admission::Failed { .. }));
    h.spawner.behave(
        "deps",
        Behaviour::Exit {
            after: Duration::ZERO,
            code: 0,
        },
    );
    assert!(matches!(h.local().await, Admission::Failed { .. }));
    assert_eq!(
        h.reg.start(&h.state, "app", None, false).await,
        Response::Ok
    );
    assert_eq!(h.spawner.spawned("deps"), 2);
    assert_eq!(h.phase().await, SitePhase::Ready);
}

#[tokio::test(start_paused = true)]
async fn an_explicit_stop_on_a_rewarming_site_ends_cold() {
    let h = harness(vec![daemon("vite", "vite")]).await;
    h.spawner.behave("vite", Behaviour::Stubborn);
    assert!(is_ready(&h.local().await));
    {
        let rt = h.rt().await;
        let mut core = lock(&rt.core);
        h.reg.apply(&rt, &mut core, SiteEvent::IdleExpired);
        h.reg.apply(&rt, &mut core, SiteEvent::Wake);
    }
    assert_eq!(h.reg.stop(&h.state, "app", None).await, Response::Ok);
    assert_eq!(h.phase().await, SitePhase::Cold);
    assert_eq!(h.spawner.spawned("vite"), 1);
    assert_eq!(h.spawner.live(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_start_still_running_after_the_limit_says_so_and_finishes_later() {
    let h = harness_with(vec![run("build", "build"), daemon("vite", "vite")], |cfg| {
        cfg.site_process_defaults.run_timeout_secs = 900;
    })
    .await;
    h.spawner.behave(
        "build",
        Behaviour::Exit {
            after: Duration::from_secs(200),
            code: 0,
        },
    );
    let Response::Error { code, message } = h.reg.start(&h.state, "app", None, false).await else {
        panic!("expected an error");
    };
    assert_eq!(code, ErrorCode::ProcessStartFailed);
    assert!(
        message.starts_with("still starting after 120 s (build is running)"),
        "{message}"
    );
    until_phase(&h, SitePhase::Ready).await;
    assert_eq!(h.spawner.live_of("vite"), 1);
}

#[tokio::test(start_paused = true)]
async fn a_changed_default_applies_to_the_next_decision() {
    let h = harness(vec![daemon("vite", "vite")]).await;
    assert!(is_ready(&h.local().await));
    tokio::time::sleep(Duration::from_secs(120)).await;
    h.reg.sweep().await;
    assert_eq!(h.phase().await, SitePhase::Ready);
    h.edit(|cfg| cfg.site_process_defaults.idle_minutes = 1)
        .await;
    assert_eq!(h.spawner.spawned("vite"), 1);
    h.reg.sweep().await;
    until_phase(&h, SitePhase::Cold).await;
}

#[tokio::test(start_paused = true)]
async fn a_site_override_wins_over_the_global_default() {
    let h = harness_with(vec![daemon("vite", "vite")], |cfg| {
        cfg.site_process_defaults.idle_minutes = 1;
        cfg.site_processes.linked.get_mut("app").unwrap().set =
            SiteProcessSet::new(Some(30), None, vec![daemon("vite", "vite")]).unwrap();
    })
    .await;
    assert!(is_ready(&h.local().await));
    tokio::time::sleep(Duration::from_secs(120)).await;
    h.reg.sweep().await;
    assert_eq!(h.phase().await, SitePhase::Ready);
}

#[tokio::test(start_paused = true)]
async fn sites_without_on_request_processes_are_never_gated() {
    let h = harness(vec![always("horizon", "horizon")]).await;
    assert!(matches!(h.local().await, Admission::Ready(None)));
    assert!(matches!(
        h.reg
            .admit(
                &h.state,
                "other",
                AdmitRequest {
                    origin: RequestOrigin::Local,
                    navigation: true
                }
            )
            .await,
        Admission::Ready(None)
    ));
}

#[tokio::test]
async fn rotate_logs_applies_the_global_limit_and_logs_read_through_it() {
    let manual = process(
        "horizon",
        "horizon",
        ProcessKind::Daemon,
        ProcessMode::Manual,
    );
    let h = harness_with(vec![manual], |cfg| {
        cfg.site_process_defaults.log_max_mb = 1;
    })
    .await;
    let log = h.log("horizon");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let mut big = "x".repeat(1024 * 1024);
    big.push_str("\nlast before rotation\n");
    std::fs::write(&log, &big).unwrap();
    h.reg.rotate_logs().await;
    assert_eq!(std::fs::metadata(&log).unwrap().len(), 0);
    assert_eq!(
        std::fs::read_to_string(spawn::rotated_path(&log)).unwrap(),
        big
    );

    std::fs::write(&log, "first after rotation\n").unwrap();
    assert_eq!(
        h.reg.logs(&h.state, "app", "horizon", 2).await,
        Response::SiteProcessLogs {
            lines: vec![
                "last before rotation".to_owned(),
                "first after rotation".to_owned()
            ]
        }
    );

    h.edit(|cfg| cfg.site_process_defaults.log_max_mb = 10)
        .await;
    std::fs::write(&log, &big).unwrap();
    h.reg.rotate_logs().await;
    assert_eq!(std::fs::read_to_string(&log).unwrap(), big);
}

#[tokio::test(start_paused = true)]
async fn restarting_an_on_request_daemon_replaces_only_that_process() {
    let h = harness(vec![daemon("vite", "vite"), daemon("horizon", "horizon")]).await;
    assert!(is_ready(&h.local().await));
    let old = h.spawner.pids("horizon");
    assert_eq!(old.len(), 1);
    assert_eq!(
        h.reg.restart(&h.state, "app", "horizon", false).await,
        Response::Ok
    );
    let pids = h.spawner.pids("horizon");
    assert_eq!(pids.len(), 2);
    assert_eq!(h.spawner.live_of("horizon"), 1);
    assert_eq!(h.spawner.pids("vite").len(), 1);
    assert_eq!(h.spawner.live_of("vite"), 1);
    assert_eq!(h.phase().await, SitePhase::Ready);
}

#[tokio::test(start_paused = true)]
async fn restarting_an_always_process_starts_a_new_one() {
    let h = harness(vec![always("worker", "worker")]).await;
    until("worker", || h.spawner.live_of("worker") == 1).await;
    assert_eq!(
        h.reg.restart(&h.state, "app", "worker", false).await,
        Response::Ok
    );
    assert_eq!(h.spawner.pids("worker").len(), 2);
    assert_eq!(h.spawner.live_of("worker"), 1);
}

#[tokio::test(start_paused = true)]
async fn restarting_a_stopped_process_starts_it() {
    let h = harness(vec![daemon("vite", "vite")]).await;
    assert_eq!(h.phase().await, SitePhase::Cold);
    assert_eq!(
        h.reg.restart(&h.state, "app", "vite", false).await,
        Response::Ok
    );
    assert_eq!(h.phase().await, SitePhase::Ready);
    assert_eq!(h.spawner.live_of("vite"), 1);
}

#[tokio::test(start_paused = true)]
async fn restart_rejects_run_processes_and_unknown_names() {
    let h = harness(vec![run("migrate", "migrate"), daemon("vite", "vite")]).await;
    let cases = [
        ("migrate", ErrorCode::InvalidSetting),
        ("nope", ErrorCode::NotFound),
    ];
    for (name, want) in cases {
        match h.reg.restart(&h.state, "app", name, false).await {
            Response::Error { code, .. } => assert_eq!(code, want, "{name}"),
            other => panic!("{name}: {other:?}"),
        }
    }
    assert!(matches!(
        h.reg.restart(&h.state, "ghost", "vite", false).await,
        Response::Error {
            code: ErrorCode::NotFound,
            ..
        }
    ));
}

#[tokio::test(start_paused = true)]
async fn a_restarted_on_request_process_that_fails_fails_the_site() {
    let h = harness(vec![daemon("vite", "vite")]).await;
    assert!(is_ready(&h.local().await));
    h.spawner.behave(
        "vite",
        Behaviour::Exit {
            after: Duration::ZERO,
            code: 1,
        },
    );
    assert!(matches!(
        h.reg.restart(&h.state, "app", "vite", false).await,
        Response::Error {
            code: ErrorCode::ProcessStartFailed,
            ..
        }
    ));
    until_phase(&h, SitePhase::Failed).await;
}

#[tokio::test(start_paused = true)]
async fn a_daemon_that_gives_up_during_warm_up_fails_it() {
    let h = harness(vec![
        daemon("vite", "vite"),
        with_readiness("api", "api", Readiness::Tcp(8000)),
    ])
    .await;
    assert!(matches!(
        h.admit(RequestOrigin::Local, true).await,
        Admission::WarmingUp { .. }
    ));
    let rt = h.rt().await;
    let vite = || {
        lock(&rt.core)
            .slots
            .get("vite")
            .and_then(|s| s.current.as_ref())
            .map(|h| h.snapshot.borrow().state)
    };
    until("vite ready", || vite() == Some(ProcessRunState::Running)).await;
    h.spawner.behave(
        "vite",
        Behaviour::Exit {
            after: Duration::ZERO,
            code: 1,
        },
    );
    h.spawner
        .crash(h.spawner.pids("vite")[0], ExitReason::Code(1));
    until("vite gave up", || vite() == Some(ProcessRunState::Failed)).await;
    assert_eq!(h.phase().await, SitePhase::WarmingUp);

    lock(&h.probe.ports).insert(8000);
    until("warm-up settled", || {
        matches!(rt.phase(), SitePhase::Failed | SitePhase::Ready)
    })
    .await;
    assert_eq!(rt.phase(), SitePhase::Failed);
    assert!(matches!(h.local().await, Admission::Failed { process, .. } if process == "vite"));
}

#[tokio::test(start_paused = true)]
async fn a_start_racing_a_site_removal_registers_nothing() {
    let h = harness(vec![process(
        "queue",
        "queue",
        ProcessKind::Daemon,
        ProcessMode::Manual,
    )])
    .await;
    let rt = h.rt().await;
    let config = h.state.config.lock().await;
    h.state.network.invalidate();
    let reg = Arc::clone(&h.reg);
    let state = Arc::clone(&h.state);
    let start = tokio::spawn(async move { reg.start(&state, "app", Some("queue"), false).await });
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(!start.is_finished());
    h.reg.retire_runtime(&rt);
    drop(config);

    assert!(matches!(
        start.await.unwrap(),
        Response::Error {
            code: ErrorCode::NotFound,
            ..
        }
    ));
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!(h.spawner.spawned("queue"), 0);
    assert!(lock(&rt.core).slots.values().all(|s| s.current.is_none()));
}

fn always_with_grace(name: &str, command: &str, mode: ProcessMode, grace: u32) -> SiteProcess {
    SiteProcess::new(
        name,
        command,
        None,
        ProcessKind::Daemon,
        mode,
        None,
        StopSignal::Term,
        Some(grace),
    )
    .unwrap()
}

#[tokio::test(start_paused = true)]
async fn a_named_stop_waits_for_a_driver_inherited_from_a_removed_runtime() {
    let h = harness(Vec::new()).await;
    h.spawner.behave("stubborn", Behaviour::Stubborn);
    let worker = || always_with_grace("worker", "stubborn", ProcessMode::Always, 30);
    h.set_processes(vec![worker()]).await;
    until("worker", || h.spawner.live_of("stubborn") == 1).await;

    h.edit(|cfg| cfg.site_processes.linked.clear()).await;
    h.set_processes(vec![worker()]).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(h.spawner.live_of("stubborn"), 1);

    assert_eq!(
        h.reg.stop(&h.state, "app", Some("worker")).await,
        Response::Ok
    );
    assert_eq!(h.spawner.live_of("stubborn"), 0);
    assert_eq!(h.spawner.spawned("stubborn"), 1);
}

#[tokio::test(start_paused = true)]
async fn list_shows_an_inherited_driver_as_stopping() {
    let h = harness(Vec::new()).await;
    h.spawner.behave("stubborn", Behaviour::Stubborn);
    h.set_processes(vec![always_with_grace(
        "worker",
        "stubborn",
        ProcessMode::Always,
        30,
    )])
    .await;
    until("worker", || h.spawner.live_of("stubborn") == 1).await;

    h.edit(|cfg| cfg.site_processes.linked.clear()).await;
    h.set_processes(vec![always_with_grace(
        "worker",
        "stubborn",
        ProcessMode::Manual,
        30,
    )])
    .await;
    let state = || async {
        let Response::SiteProcesses { sites } = h.reg.list().await else {
            panic!("expected SiteProcesses");
        };
        sites[0].processes[0].state
    };
    assert_eq!(state().await, ProcessRunState::Stopping);

    until("old worker killed", || h.spawner.live_of("stubborn") == 0).await;
    let rt = h.rt().await;
    until("inherited done", || {
        !lock(&rt.core).slots.values().any(Slot::is_running)
    })
    .await;
    assert_eq!(state().await, ProcessRunState::Stopped);
}

#[tokio::test(start_paused = true)]
async fn a_run_whose_strays_survive_sigkill_fails_and_holds_its_slot() {
    let h = harness(Vec::new()).await;
    h.spawner.behave(
        "build",
        Behaviour::Exit {
            after: Duration::from_millis(200),
            code: 0,
        },
    );
    let handle = h.driver(run("build", "build"));
    until("spawn", || h.spawner.spawned("build") == 1).await;
    let pid = h.spawner.pids("build")[0];
    h.table.set_unkillable(pid, true);

    let snapshot = settled(&handle).await;
    assert_eq!(snapshot.state, ProcessRunState::Failed);
    assert!(snapshot.last_error.unwrap().contains("survived SIGKILL"));
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert!(!handle.is_done());
    assert!(spawn::pid_path(&h.state.dirs, "app", "build").exists());

    h.table.set_unkillable(pid, false);
    done(&handle).await;
    assert!(!spawn::pid_path(&h.state.dirs, "app", "build").exists());
}

#[tokio::test(start_paused = true)]
async fn a_crashed_daemon_whose_group_survives_sigkill_is_not_respawned() {
    let h = harness(Vec::new()).await;
    let handle = h.driver(daemon("vite", "vite"));
    settled(&handle).await;
    let pid = h.spawner.pids("vite")[0];
    h.table.set_unkillable(pid, true);

    h.spawner.crash(pid, ExitReason::Code(1));
    let mut rx = handle.snapshot.clone();
    let snapshot = rx
        .wait_for(|s| s.state == ProcessRunState::Failed)
        .await
        .unwrap()
        .clone();
    assert!(snapshot.last_error.unwrap().contains("survived SIGKILL"));
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert_eq!(h.spawner.spawned("vite"), 1);
    assert!(!handle.is_done());

    h.table.set_unkillable(pid, false);
    done(&handle).await;
    assert_eq!(h.spawner.spawned("vite"), 1);
}

#[cfg(unix)]
#[tokio::test(start_paused = true)]
async fn a_stop_while_the_log_is_being_opened_spawns_nothing() {
    let h = harness(Vec::new()).await;
    let handle = h.driver(daemon("vite", "vite"));
    settled(&handle).await;
    h.spawner
        .crash(h.spawner.pids("vite")[0], ExitReason::Code(1));
    until("backing off", || {
        let s = handle.snapshot.borrow();
        s.state == ProcessRunState::Starting && s.pid.is_none()
    })
    .await;
    let log = h.log("vite");
    std::fs::remove_file(&log).unwrap();
    assert!(std::process::Command::new("mkfifo")
        .arg(&log)
        .status()
        .unwrap()
        .success());

    tokio::time::advance(Duration::from_secs(30)).await;
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
    std::thread::sleep(Duration::from_millis(200));
    handle.request_stop();
    let reader = std::thread::spawn(move || std::fs::File::open(log));
    done(&handle).await;
    drop(reader.join().unwrap());

    assert_eq!(h.spawner.spawned("vite"), 1);
    assert_eq!(handle.snapshot.borrow().state, ProcessRunState::Stopped);
}

#[tokio::test(start_paused = true)]
async fn an_older_activity_time_never_replaces_a_newer_one() {
    let h = harness(vec![daemon("vite", "vite")]).await;
    let rt = h.rt().await;
    let now = h.reg.now();
    let later = now + Duration::from_secs(5);
    rt.touch(later);
    rt.touch(now);
    assert_eq!(*lock(&rt.last_activity), later);
}

#[tokio::test(start_paused = true)]
async fn a_warm_up_waits_for_a_daemon_retrying_after_it_was_ready() {
    let h = harness(vec![
        daemon("vite", "vite"),
        with_readiness("api", "api", Readiness::Tcp(8000)),
    ])
    .await;
    assert!(matches!(
        h.admit(RequestOrigin::Local, true).await,
        Admission::WarmingUp { .. }
    ));
    let rt = h.rt().await;
    let vite = || {
        lock(&rt.core)
            .slots
            .get("vite")
            .and_then(|s| s.current.as_ref())
            .map(|h| h.snapshot.borrow().clone())
    };
    until("vite ready", || {
        vite().is_some_and(|s| s.state == ProcessRunState::Running)
    })
    .await;
    h.spawner
        .crash(h.spawner.pids("vite")[0], ExitReason::Code(1));
    until("vite retrying", || {
        vite().is_some_and(|s| s.state == ProcessRunState::Starting && s.pid.is_none())
    })
    .await;

    let mut phase = rt.phase_tx.subscribe();
    lock(&h.probe.ports).insert(8000);
    let ready = phase
        .wait_for(|s| matches!(s.phase, SitePhase::Ready | SitePhase::Failed))
        .await
        .unwrap()
        .phase;
    assert_eq!(ready, SitePhase::Ready);
    assert_eq!(vite().unwrap().state, ProcessRunState::Running);
    assert_eq!(h.spawner.spawned("vite"), 2);
}

#[tokio::test(start_paused = true)]
async fn a_chained_rename_waits_for_the_first_name_to_be_gone() {
    let h = harness(vec![always("reverb", "a")]).await;
    until("a", || h.spawner.live_of("a") == 1).await;
    let pid = h.spawner.pids("a")[0];
    h.table.set_group_alive(pid, true);

    h.set_processes(vec![always("websockets", "b")]).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    h.set_processes(vec![always("sockets", "c")]).await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(h.spawner.live_of("a"), 0);
    assert_eq!(h.spawner.spawned("b"), 0);
    assert_eq!(h.spawner.spawned("c"), 0);

    h.table.set_group_alive(pid, false);
    until("c", || h.spawner.live_of("c") == 1).await;
    assert_eq!(h.spawner.spawned("b"), 0);
}

#[test]
fn a_slot_keeps_each_unfinished_wait_once() {
    let (old_tx, old) = watch::channel(false);
    let (done_tx, done) = watch::channel(false);
    let mut slot = Slot::default();
    for _ in 0..3 {
        slot.add_pending([old.clone(), done.clone()]);
    }
    assert_eq!(slot.pending.len(), 2);
    assert_eq!(slot.chain().len(), 2);
    done_tx.send_replace(true);
    slot.add_pending([done.clone()]);
    assert_eq!(slot.pending.len(), 1);
    assert!(slot.pending[0].same_channel(&old));
    assert!(!slot.is_empty());
    old_tx.send_replace(true);
    assert!(slot.is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_stop_with_no_name_waits_for_a_process_renamed_away() {
    let h = harness(vec![always("reverb", "a")]).await;
    until("a", || h.spawner.live_of("a") == 1).await;
    let pid = h.spawner.pids("a")[0];
    h.table.set_unkillable(pid, true);
    h.set_processes(vec![always("websockets", "b")]).await;
    tokio::time::sleep(Duration::from_secs(1)).await;

    let reg = Arc::clone(&h.reg);
    let state = Arc::clone(&h.state);
    let stop = tokio::spawn(async move { reg.stop(&state, "app", None).await });
    tokio::time::sleep(Duration::from_secs(20)).await;
    assert!(!stop.is_finished());

    h.table.set_unkillable(pid, false);
    assert_eq!(stop.await.unwrap(), Response::Ok);
    assert!(!h.table.group_alive(pid));
    assert_eq!(h.spawner.spawned("b"), 0);
}

#[tokio::test(start_paused = true)]
async fn a_renamed_process_stopped_and_started_again_still_waits_for_the_old_name() {
    let h = harness(vec![always("reverb", "a")]).await;
    until("a", || h.spawner.live_of("a") == 1).await;
    let pid = h.spawner.pids("a")[0];
    h.table.set_group_alive(pid, true);

    h.set_processes(vec![always("websockets", "b")]).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(
        h.reg.stop(&h.state, "app", Some("websockets")).await,
        Response::Ok
    );
    let reg = Arc::clone(&h.reg);
    let state = Arc::clone(&h.state);
    let start =
        tokio::spawn(async move { reg.start(&state, "app", Some("websockets"), false).await });
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert_eq!(h.spawner.spawned("b"), 0);

    h.table.set_group_alive(pid, false);
    assert_eq!(start.await.unwrap(), Response::Ok);
    assert_eq!(h.spawner.live_of("b"), 1);
}

#[tokio::test(start_paused = true)]
async fn a_named_on_request_stop_on_a_cold_re_added_site_waits_for_the_old_group() {
    let h = harness(vec![daemon("vite", "vite")]).await;
    assert!(is_ready(&h.local().await));
    let pid = h.spawner.pids("vite")[0];
    h.table.set_unkillable(pid, true);

    h.edit(|cfg| cfg.site_processes.linked.clear()).await;
    h.set_processes(vec![daemon("vite", "vite")]).await;
    assert_eq!(h.phase().await, SitePhase::Cold);

    let reg = Arc::clone(&h.reg);
    let state = Arc::clone(&h.state);
    let stop = tokio::spawn(async move { reg.stop(&state, "app", Some("vite")).await });
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert!(!stop.is_finished());

    h.table.set_unkillable(pid, false);
    assert_eq!(stop.await.unwrap(), Response::Ok);
    assert!(!h.table.group_alive(pid));
}

#[tokio::test(start_paused = true)]
async fn a_stop_waits_for_the_grace_the_driver_started_with() {
    let h = harness_with(vec![always("horizon", "stubborn")], |cfg| {
        cfg.site_process_defaults.stop_grace_secs = 70;
    })
    .await;
    h.spawner.behave("stubborn", Behaviour::Stubborn);
    until("horizon", || h.spawner.live_of("stubborn") == 1).await;
    h.edit(|cfg| cfg.site_process_defaults.stop_grace_secs = 1)
        .await;
    assert_eq!(h.spawner.spawned("stubborn"), 1);
    let started = tokio::time::Instant::now();

    assert_eq!(
        h.reg.stop(&h.state, "app", Some("horizon")).await,
        Response::Ok
    );
    assert!(tokio::time::Instant::now() - started >= Duration::from_secs(70));
    assert_eq!(h.spawner.live_of("stubborn"), 0);
}

fn old_pidfile(h: &Harness, name: &str, pgid: u32) -> PathBuf {
    let path = spawn::pid_path(&h.state.dirs, "app", name);
    spawn::write_pidfile(&path, pgid, &format!("yerd-site-process:app/{name}:old")).unwrap();
    h.table.set_group_alive(pgid, true);
    path
}

#[tokio::test(start_paused = true)]
async fn a_driver_waits_for_a_live_group_named_by_its_old_pidfile() {
    let h = harness(Vec::new()).await;
    old_pidfile(&h, "horizon", 4100);
    let handle = h.driver(always("horizon", "horizon"));
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!(h.spawner.spawned("horizon"), 0);

    h.table.set_group_alive(4100, false);
    until("spawned", || h.spawner.spawned("horizon") == 1).await;
    handle.request_stop();
    done(&handle).await;
}

#[tokio::test(start_paused = true)]
async fn a_driver_gives_up_on_an_old_group_that_never_goes() {
    let h = harness(Vec::new()).await;
    let path = old_pidfile(&h, "horizon", 4101);
    let started = tokio::time::Instant::now();
    let handle = h.driver(always("horizon", "horizon"));

    let snapshot = settled(&handle).await;
    assert_eq!(snapshot.state, ProcessRunState::Failed);
    assert!(
        snapshot
            .last_error
            .as_deref()
            .unwrap()
            .contains("still running"),
        "{snapshot:?}"
    );
    assert!(tokio::time::Instant::now() - started >= driver::OLD_GROUP_WAIT);
    assert_eq!(h.spawner.spawned("horizon"), 0);
    assert!(std::fs::read_to_string(path).unwrap().starts_with("4101\n"));
}

#[tokio::test(start_paused = true)]
async fn an_unreadable_old_pidfile_is_kept_and_fails_the_start() {
    let h = harness(Vec::new()).await;
    let path = spawn::pid_path(&h.state.dirs, "app", "horizon");
    std::fs::create_dir_all(&path).unwrap();
    let handle = h.driver(always("horizon", "horizon"));

    let snapshot = settled(&handle).await;
    assert_eq!(snapshot.state, ProcessRunState::Failed);
    assert!(
        snapshot
            .last_error
            .as_deref()
            .unwrap()
            .contains("unreadable"),
        "{snapshot:?}"
    );
    assert_eq!(h.spawner.spawned("horizon"), 0);
    assert!(path.is_dir());
}

#[tokio::test(start_paused = true)]
async fn a_stop_ends_the_wait_for_an_old_group_without_spawning() {
    let h = harness(Vec::new()).await;
    old_pidfile(&h, "horizon", 4102);
    let handle = h.driver(always("horizon", "horizon"));
    tokio::time::sleep(Duration::from_secs(3)).await;

    handle.request_stop();
    done(&handle).await;
    assert_eq!(handle.snapshot.borrow().state, ProcessRunState::Stopped);
    assert_eq!(h.spawner.spawned("horizon"), 0);
}

#[tokio::test(start_paused = true)]
async fn gate_log_reads_the_current_run_of_on_request_processes() {
    let h = harness(vec![daemon("vite", "vite")]).await;
    std::fs::create_dir_all(h.log("vite").parent().unwrap()).unwrap();
    std::fs::write(h.log("vite"), "compiling\nready\n").unwrap();
    std::fs::write(spawn::rotated_path(&h.log("vite")), "old run\n").unwrap();
    assert_eq!(
        h.reg.gate_log(&h.state, "APP").await,
        Some(vec!["compiling".to_owned(), "ready".to_owned()])
    );
    assert_eq!(h.reg.gate_log(&h.state, "ghost").await, None);
}

#[tokio::test(start_paused = true)]
async fn gate_log_prefixes_several_processes_and_skips_manual_ones() {
    let h = harness(vec![
        daemon("vite", "vite"),
        daemon("server", "server"),
        process("queue", "queue", ProcessKind::Daemon, ProcessMode::Manual),
    ])
    .await;
    std::fs::create_dir_all(h.log("vite").parent().unwrap()).unwrap();
    std::fs::write(h.log("vite"), "v1\n").unwrap();
    std::fs::write(h.log("server"), "s1\n").unwrap();
    std::fs::write(h.log("queue"), "q1\n").unwrap();
    assert_eq!(
        h.reg.gate_log(&h.state, "app").await,
        Some(vec!["[vite] v1".to_owned(), "[server] s1".to_owned()])
    );
}

#[tokio::test(start_paused = true)]
async fn gate_log_is_none_without_on_request_processes() {
    let h = harness(vec![process(
        "queue",
        "queue",
        ProcessKind::Daemon,
        ProcessMode::Manual,
    )])
    .await;
    assert_eq!(h.reg.gate_log(&h.state, "app").await, None);
}

#[tokio::test(start_paused = true)]
async fn refuse_manual_rejects_a_named_manual_process() {
    let h = harness(vec![process(
        "deploy",
        "deploy",
        ProcessKind::Run,
        ProcessMode::Manual,
    )])
    .await;
    let Response::Error { code, message } =
        h.reg.start(&h.state, "app", Some("deploy"), true).await
    else {
        panic!("a manual process was started for a refuse_manual caller");
    };
    assert_eq!(code, ErrorCode::ProcessRefused);
    assert!(message.contains("deploy"), "{message}");
    assert_eq!(h.spawner.spawned("deploy"), 0);
}

#[tokio::test(start_paused = true)]
async fn refuse_manual_start_of_the_whole_site_skips_manual_processes() {
    let h = harness(vec![
        daemon("vite", "vite"),
        process("queue", "queue", ProcessKind::Daemon, ProcessMode::Manual),
    ])
    .await;
    assert_eq!(h.reg.start(&h.state, "app", None, true).await, Response::Ok);
    assert_eq!(h.spawner.live_of("vite"), 1);
    assert_eq!(h.spawner.spawned("queue"), 0);
}

#[tokio::test(start_paused = true)]
async fn refuse_manual_rejects_restarting_a_manual_process() {
    let h = harness(vec![
        always("horizon", "horizon"),
        process("queue", "queue", ProcessKind::Daemon, ProcessMode::Manual),
    ])
    .await;
    assert_eq!(
        h.reg.start(&h.state, "app", None, false).await,
        Response::Ok
    );
    until("queue", || h.spawner.live_of("queue") == 1).await;

    let Response::Error { code, .. } = h.reg.restart(&h.state, "app", "queue", true).await else {
        panic!("a manual process was restarted for a refuse_manual caller");
    };
    assert_eq!(code, ErrorCode::ProcessRefused);
    assert_eq!(h.spawner.spawned("queue"), 1);
    assert_eq!(
        h.reg.restart(&h.state, "app", "horizon", true).await,
        Response::Ok
    );
}

#[tokio::test(start_paused = true)]
async fn refuse_manual_start_of_an_all_manual_site_is_refused() {
    let h = harness(vec![process(
        "queue",
        "queue",
        ProcessKind::Daemon,
        ProcessMode::Manual,
    )])
    .await;
    let Response::Error { code, .. } = h.reg.start(&h.state, "app", None, true).await else {
        panic!("an all-manual site reported a start it did not make");
    };
    assert_eq!(code, ErrorCode::ProcessRefused);
    assert_eq!(h.spawner.spawned("queue"), 0);
}
