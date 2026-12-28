//! End-to-end driver tests for [`ServiceManager`] with fakes for
//! `ProcessSpawner`, `Clock`, `ReadinessProbe`, and `ChildHandle`. Verifies that
//! `ServiceManager::ensure` drives the shared supervisor through the happy path,
//! crash + recovery, permanent failure, clean stop / shutdown, snapshots, and
//! the port pre-flight, versitygw root-credential injection and the
//! Elasticsearch config-dir layout.
//!
//! Mirrors `yerd_php::tests::supervisor_states`. Stays fakes-only (no real
//! database binaries, no real sockets) so it passes on every CI target. Happy-path
//! coverage uses Redis because it needs no datadir-init binary; the SQL engines'
//! init seam is covered by the in-file unit tests in `manager.rs`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::collections::BTreeMap;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::str::FromStr;
use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use tokio::sync::Mutex;

use yerd_platform::{ActivePortBinder, PlatformDirs};
use yerd_services::version;
use yerd_services::{
    ReadinessKind, ReadinessProbe, ServiceDefinition, ServiceError, ServiceManager,
    ServiceRegistry, ServiceRunState, ServiceVersion,
};
use yerd_supervise::supervisor::{KillSignal, StopProtocol, SupervisorPolicy};
use yerd_supervise::{ChildHandle, Clock, ExitReason, Listen, ProcessSpawner};

// ─── Fakes ──────────────────────────────────────────────────────────

/// Programmable child outcome.
#[derive(Clone)]
enum ChildBehavior {
    /// `wait()` resolves immediately with this exit reason.
    Crashes(ExitReason),
    /// `wait()` blocks forever (until killed); `try_wait()` reports alive.
    Lives,
    /// `wait()` blocks forever; `try_wait()` reports the child already exited.
    LivesButTryWaitDead,
    /// `wait()` blocks forever, but `kill()` flips it to "exited".
    LivesUntilKilled,
}

struct FakeChild {
    pid: u32,
    behavior: Arc<Mutex<ChildBehavior>>,
    kills: Arc<Mutex<Vec<KillSignal>>>,
    killed_notify: Arc<tokio::sync::Notify>,
}

#[async_trait]
impl ChildHandle for FakeChild {
    fn id(&self) -> u32 {
        self.pid
    }

    fn try_wait(&mut self) -> Result<Option<ExitReason>, io::Error> {
        let guard = self.behavior.try_lock().ok();
        match guard.as_deref() {
            Some(ChildBehavior::Crashes(r)) => Ok(Some(*r)),
            Some(ChildBehavior::LivesButTryWaitDead) => Ok(Some(ExitReason::Code(1))),
            _ => Ok(None),
        }
    }

    async fn wait(&mut self) -> Result<ExitReason, io::Error> {
        loop {
            let behavior = self.behavior.lock().await.clone();
            match behavior {
                ChildBehavior::Crashes(r) => return Ok(r),
                ChildBehavior::Lives | ChildBehavior::LivesButTryWaitDead => {
                    std::future::pending::<()>().await;
                }
                ChildBehavior::LivesUntilKilled => {
                    self.killed_notify.notified().await;
                }
            }
        }
    }

    async fn kill(&mut self, signal: KillSignal, _protocol: StopProtocol) -> Result<(), io::Error> {
        self.kills.lock().await.push(signal);
        let mut b = self.behavior.lock().await;
        if matches!(*b, ChildBehavior::LivesUntilKilled) {
            *b = ChildBehavior::Crashes(ExitReason::Signal(15));
            self.killed_notify.notify_waiters();
        }
        Ok(())
    }
}

/// Plan for the n-th spawn (1-indexed).
#[derive(Clone)]
struct SpawnPlan {
    pid: u32,
    behavior: ChildBehavior,
}

/// The explicit environment of one spawned command: `Some(value)` for a set
/// variable, `None` for one removed with `env_remove`.
type SpawnEnv = BTreeMap<String, Option<String>>;

struct FakeSpawner {
    plans: Mutex<std::collections::VecDeque<SpawnPlan>>,
    spawn_count: Mutex<usize>,
    last_kills: Arc<Mutex<Vec<KillSignal>>>,
    spawned_envs: Arc<Mutex<Vec<SpawnEnv>>>,
}

impl FakeSpawner {
    fn new(plans: Vec<SpawnPlan>) -> Self {
        Self {
            plans: Mutex::new(plans.into()),
            spawn_count: Mutex::new(0),
            last_kills: Arc::new(Mutex::new(Vec::new())),
            spawned_envs: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn kills_handle(&self) -> Arc<Mutex<Vec<KillSignal>>> {
        Arc::clone(&self.last_kills)
    }

    fn envs_handle(&self) -> Arc<Mutex<Vec<SpawnEnv>>> {
        Arc::clone(&self.spawned_envs)
    }
}

impl ProcessSpawner for FakeSpawner {
    type Child = FakeChild;

    fn spawn(&self, cmd: std::process::Command) -> Result<FakeChild, io::Error> {
        let mut plans = self
            .plans
            .try_lock()
            .map_err(|_| io::Error::other("spawn: plans lock contended"))?;
        let mut counter = self
            .spawn_count
            .try_lock()
            .map_err(|_| io::Error::other("spawn: count lock contended"))?;
        let plan = plans
            .pop_front()
            .ok_or_else(|| io::Error::other("spawn: no more plans"))?;
        *counter += 1;
        let env: SpawnEnv = cmd
            .get_envs()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.map(|v| v.to_string_lossy().into_owned()),
                )
            })
            .collect();
        self.spawned_envs
            .try_lock()
            .map_err(|_| io::Error::other("spawn: envs lock contended"))?
            .push(env);
        Ok(FakeChild {
            pid: plan.pid,
            behavior: Arc::new(Mutex::new(plan.behavior)),
            kills: Arc::clone(&self.last_kills),
            killed_notify: Arc::new(tokio::sync::Notify::new()),
        })
    }
}

struct FakeClock;
impl Clock for FakeClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

/// Programmable readiness probe. Returns the `tail` outcome, optionally after a
/// delay so a crashing child's immediate `wait()` wins the readiness race.
struct FakeProbe {
    tail: Result<(), io::ErrorKind>,
    delay: std::time::Duration,
}

impl FakeProbe {
    fn always_ok() -> Self {
        Self {
            tail: Ok(()),
            delay: std::time::Duration::ZERO,
        }
    }

    fn delayed_ok() -> Self {
        Self {
            tail: Ok(()),
            delay: std::time::Duration::from_millis(50),
        }
    }

    fn always_refused() -> Self {
        Self {
            tail: Err(io::ErrorKind::ConnectionRefused),
            delay: std::time::Duration::ZERO,
        }
    }
}

#[async_trait]
impl ReadinessProbe for FakeProbe {
    async fn probe(&self, _kind: ReadinessKind, _listen: &Listen) -> Result<(), io::Error> {
        if !self.delay.is_zero() {
            tokio::time::sleep(self.delay).await;
        }
        match self.tail {
            Ok(()) => Ok(()),
            Err(kind) => Err(io::Error::from(kind)),
        }
    }
}

// ─── Helpers ────────────────────────────────────────────────────────

fn dirs_in(tmp: &std::path::Path) -> PlatformDirs {
    PlatformDirs {
        config: tmp.join("config"),
        data: tmp.join("data"),
        state: tmp.join("state"),
        cache: tmp.join("cache"),
        runtime: tmp.join("run"),
    }
}

/// The Redis [`ServiceDefinition`] from the built-in registry.
fn redis_def() -> Arc<dyn ServiceDefinition> {
    ServiceRegistry::builtin().get("redis").unwrap()
}

/// Place a (dummy) Redis server binary on disk so `ensure`'s `is_file()` gate
/// passes. The fake spawner never actually executes it.
fn install_redis_binary(dirs: &PlatformDirs, v: &ServiceVersion) {
    let def = redis_def();
    let path = version::server_path(dirs, def.id(), def.server_binary().unwrap(), v);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"#!/bin/sh\n").unwrap();
}

/// Grab a currently-free loopback port (bind to 0, read it, release it).
fn free_port() -> u16 {
    let l = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    l.local_addr().unwrap().port()
}

fn redis_version() -> ServiceVersion {
    ServiceVersion::from_str("8").unwrap()
}

type Mgr = ServiceManager<FakeSpawner, FakeClock, FakeProbe>;

fn make_manager(dirs: PlatformDirs, spawner: FakeSpawner, probe: FakeProbe) -> Mgr {
    ServiceManager::new(spawner, FakeClock, probe, dirs, ActivePortBinder::new())
}

/// Ensure the Redis instance, threading the new `ensure` arguments (wire id
/// `"redis"`, an explicit version, no program/cwd override).
async fn ensure_redis(mgr: &mut Mgr, v: ServiceVersion, port: u16) -> Result<Listen, ServiceError> {
    mgr.ensure(
        redis_def(),
        "redis",
        Some(v),
        port,
        None,
        None,
        None,
        BTreeMap::new(),
    )
    .await
}

// ─── Tests ──────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn ensure_happy_path_returns_loopback_listen() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = redis_version();
    install_redis_binary(&dirs, &v);
    let port = free_port();

    let spawner = FakeSpawner::new(vec![SpawnPlan {
        pid: 101,
        behavior: ChildBehavior::Lives,
    }]);
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());

    let listen = ensure_redis(&mut mgr, v.clone(), port).await.unwrap();
    match listen {
        Listen::TcpLoopback(addr) => {
            assert_eq!(addr, SocketAddr::new(Ipv4Addr::LOCALHOST.into(), port));
        }
        Listen::UnixSocket(_) => panic!("services always listen on TCP loopback"),
    }

    let again = ensure_redis(&mut mgr, v, port).await.unwrap();
    assert!(matches!(again, Listen::TcpLoopback(_)));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn ensure_unknown_version_errors() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = redis_version();
    let spawner = FakeSpawner::new(vec![]);
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());

    let err = ensure_redis(&mut mgr, v.clone(), free_port())
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            ServiceError::VersionNotInstalled { ref service, ref version }
                if service == "redis" && *version == v
        ),
        "got: {err:?}"
    );
}

/// A delayed-ok probe lets the first child's crash win the readiness race, then
/// reports the second (live) child ready, making recovery deterministic.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn ensure_recovers_after_one_crash() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = redis_version();
    install_redis_binary(&dirs, &v);

    let spawner = FakeSpawner::new(vec![
        SpawnPlan {
            pid: 101,
            behavior: ChildBehavior::Crashes(ExitReason::Code(1)),
        },
        SpawnPlan {
            pid: 102,
            behavior: ChildBehavior::Lives,
        },
    ]);
    let mut mgr = make_manager(dirs, spawner, FakeProbe::delayed_ok());

    let listen = ensure_redis(&mut mgr, v, free_port()).await.unwrap();
    assert!(matches!(listen, Listen::TcpLoopback(_)));

    let snaps = mgr.snapshots();
    assert_eq!(snaps.len(), 1);
    assert_eq!(snaps[0].state, ServiceRunState::Running);
    assert_eq!(snaps[0].pid, Some(102));
}

/// Provides more crashing children than the restart budget so a counting bug
/// cannot infinite-loop the test, and a refused probe that must not win the race.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn ensure_surfaces_permanent_failure() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = redis_version();
    install_redis_binary(&dirs, &v);

    let max = SupervisorPolicy::database().max_restart_attempts;
    let plans: Vec<SpawnPlan> = (0..=max + 2)
        .map(|i| SpawnPlan {
            pid: 100 + i,
            behavior: ChildBehavior::Crashes(ExitReason::Code(1)),
        })
        .collect();
    let spawner = FakeSpawner::new(plans);
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_refused());

    let err = ensure_redis(&mut mgr, v, free_port()).await.unwrap_err();
    assert!(
        matches!(
            err,
            ServiceError::PermanentFailure { ref service, .. } if service == "redis"
        ),
        "got: {err:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn stop_kills_running_instance() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = redis_version();
    install_redis_binary(&dirs, &v);

    let spawner = FakeSpawner::new(vec![SpawnPlan {
        pid: 101,
        behavior: ChildBehavior::LivesUntilKilled,
    }]);
    let kills = spawner.kills_handle();
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());

    ensure_redis(&mut mgr, v, free_port()).await.unwrap();
    mgr.stop("redis").await.unwrap();

    let kills_now = kills.lock().await;
    assert!(
        kills_now.contains(&KillSignal::Term),
        "expected a SIGTERM, got {kills_now:?}"
    );
    drop(kills_now);
    assert!(mgr.snapshots().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn stop_on_unmanaged_service_is_noop() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let spawner = FakeSpawner::new(vec![]);
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());
    mgr.stop("redis").await.unwrap();
    mgr.shutdown().await.unwrap();
    assert!(mgr.snapshots().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn shutdown_stops_every_instance() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = redis_version();
    install_redis_binary(&dirs, &v);

    let spawner = FakeSpawner::new(vec![SpawnPlan {
        pid: 101,
        behavior: ChildBehavior::LivesUntilKilled,
    }]);
    let kills = spawner.kills_handle();
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());
    ensure_redis(&mut mgr, v, free_port()).await.unwrap();

    mgr.shutdown().await.unwrap();
    assert!(mgr.snapshots().is_empty());
    assert!(kills.lock().await.contains(&KillSignal::Term));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn restart_stops_then_starts_a_fresh_child() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = redis_version();
    install_redis_binary(&dirs, &v);
    let port = free_port();

    let spawner = FakeSpawner::new(vec![
        SpawnPlan {
            pid: 101,
            behavior: ChildBehavior::LivesUntilKilled,
        },
        SpawnPlan {
            pid: 202,
            behavior: ChildBehavior::Lives,
        },
    ]);
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());

    ensure_redis(&mut mgr, v.clone(), port).await.unwrap();
    let listen = mgr
        .restart(
            redis_def(),
            "redis",
            Some(v),
            port,
            None,
            None,
            None,
            BTreeMap::new(),
        )
        .await
        .unwrap();
    assert!(matches!(listen, Listen::TcpLoopback(_)));

    let snaps = mgr.snapshots();
    assert_eq!(snaps.len(), 1);
    assert_eq!(snaps[0].pid, Some(202));
    assert_eq!(snaps[0].state, ServiceRunState::Running);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn snapshots_empty_when_nothing_started() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let spawner = FakeSpawner::new(vec![]);
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());
    assert!(mgr.snapshots().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn snapshots_report_running_with_pid_and_listen() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = redis_version();
    install_redis_binary(&dirs, &v);

    let spawner = FakeSpawner::new(vec![SpawnPlan {
        pid: 101,
        behavior: ChildBehavior::Lives,
    }]);
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());
    ensure_redis(&mut mgr, v.clone(), free_port())
        .await
        .unwrap();

    let snaps = mgr.snapshots();
    assert_eq!(snaps.len(), 1);
    assert_eq!(snaps[0].service, "redis");
    assert_eq!(snaps[0].version, Some(v));
    assert_eq!(snaps[0].state, ServiceRunState::Running);
    assert_eq!(snaps[0].pid, Some(101));
    assert!(snaps[0].listen.is_some());
}

/// The child passes the readiness probe (so the instance reaches Running), but
/// `try_wait` then reports it has already exited.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn snapshots_report_failed_when_child_has_died() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = redis_version();
    install_redis_binary(&dirs, &v);

    let spawner = FakeSpawner::new(vec![SpawnPlan {
        pid: 101,
        behavior: ChildBehavior::LivesButTryWaitDead,
    }]);
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());
    ensure_redis(&mut mgr, v, free_port()).await.unwrap();

    let snaps = mgr.snapshots();
    assert_eq!(snaps.len(), 1);
    assert_eq!(snaps[0].state, ServiceRunState::Failed);
    assert_eq!(snaps[0].pid, None);
    assert!(snaps[0].listen.is_some());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn ensure_reports_port_conflict_as_port_in_use() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = redis_version();
    install_redis_binary(&dirs, &v);

    let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();

    let spawner = FakeSpawner::new(vec![SpawnPlan {
        pid: 101,
        behavior: ChildBehavior::Lives,
    }]);
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());

    let err = ensure_redis(&mut mgr, v, port).await.unwrap_err();
    assert!(
        matches!(
            err,
            ServiceError::PortInUse { ref service, port: p } if service == "redis" && p == port
        ),
        "got: {err:?}"
    );
    drop(listener);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn clickhouse_ensure_preflights_the_secondary_port_before_spawn() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let def = ServiceRegistry::builtin().get("clickhouse").unwrap();
    let v = ServiceVersion::from_str("26.8.78.4").unwrap();
    let path = version::server_path(&dirs, def.id(), def.server_binary().unwrap(), &v);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"#!/bin/sh\n").unwrap();

    let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let native = listener.local_addr().unwrap().port();
    let http = free_port();

    let spawner = FakeSpawner::new(vec![SpawnPlan {
        pid: 501,
        behavior: ChildBehavior::Lives,
    }]);
    let envs = spawner.envs_handle();
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());

    let err = mgr
        .ensure(
            def,
            "clickhouse",
            Some(v),
            http,
            Some(native),
            None,
            None,
            BTreeMap::new(),
        )
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            ServiceError::PortInUse { ref service, port: p } if service == "clickhouse" && p == native
        ),
        "got: {err:?}"
    );
    assert!(envs.lock().await.is_empty());
    drop(listener);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn clickhouse_ensure_refuses_one_port_for_both_listeners() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let def = ServiceRegistry::builtin().get("clickhouse").unwrap();
    let v = ServiceVersion::from_str("26.8.78.4").unwrap();
    let path = version::server_path(&dirs, def.id(), def.server_binary().unwrap(), &v);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"#!/bin/sh\n").unwrap();
    let port = free_port();

    let spawner = FakeSpawner::new(vec![SpawnPlan {
        pid: 501,
        behavior: ChildBehavior::Lives,
    }]);
    let envs = spawner.envs_handle();
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());

    let err = mgr
        .ensure(
            def,
            "clickhouse",
            Some(v),
            port,
            Some(port),
            None,
            None,
            BTreeMap::new(),
        )
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            ServiceError::PortsEqual { ref service, port: p } if service == "clickhouse" && p == port
        ),
        "got: {err:?}"
    );
    assert!(err.to_string().contains("secondary port"), "{err}");
    assert!(envs.lock().await.is_empty());
}

fn versitygw_def() -> Arc<dyn ServiceDefinition> {
    ServiceRegistry::builtin().get("versitygw").unwrap()
}

fn install_versitygw_binary(dirs: &PlatformDirs, v: &ServiceVersion) {
    let def = versitygw_def();
    let path = version::server_path(dirs, def.id(), def.server_binary().unwrap(), v);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"#!/bin/sh\n").unwrap();
}

fn env_value(env: &SpawnEnv, key: &str) -> Option<String> {
    env.get(key).cloned().flatten()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn versitygw_ensure_and_restart_inject_the_stored_credentials() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = ServiceVersion::from_str("1.7.0").unwrap();
    install_versitygw_binary(&dirs, &v);
    let port = free_port();

    let spawner = FakeSpawner::new(vec![
        SpawnPlan {
            pid: 301,
            behavior: ChildBehavior::LivesUntilKilled,
        },
        SpawnPlan {
            pid: 302,
            behavior: ChildBehavior::Lives,
        },
    ]);
    let envs = spawner.envs_handle();
    let mut mgr = make_manager(dirs.clone(), spawner, FakeProbe::always_ok());

    mgr.ensure(
        versitygw_def(),
        "versitygw",
        Some(v.clone()),
        port,
        None,
        None,
        None,
        BTreeMap::new(),
    )
    .await
    .unwrap();

    let path = version::credentials_path(&dirs, "versitygw");
    assert!(path.is_file());
    let stored = yerd_services::credentials::load(&dirs, "versitygw")
        .unwrap()
        .unwrap();

    mgr.restart(
        versitygw_def(),
        "versitygw",
        Some(v),
        port,
        None,
        None,
        None,
        BTreeMap::new(),
    )
    .await
    .unwrap();

    let envs = envs.lock().await;
    assert_eq!(envs.len(), 2);
    for env in envs.iter() {
        assert_eq!(
            env_value(env, "ROOT_ACCESS_KEY"),
            Some(stored.access_key.clone())
        );
        assert_eq!(
            env_value(env, "ROOT_SECRET_KEY"),
            Some(stored.secret_key.clone())
        );
    }
    drop(envs);
    assert_eq!(
        yerd_services::credentials::load(&dirs, "versitygw").unwrap(),
        Some(stored)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn versitygw_ensure_refuses_a_corrupt_credentials_file() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = ServiceVersion::from_str("1.7.0").unwrap();
    install_versitygw_binary(&dirs, &v);
    let path = version::credentials_path(&dirs, "versitygw");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "nonsense").unwrap();

    let spawner = FakeSpawner::new(vec![SpawnPlan {
        pid: 401,
        behavior: ChildBehavior::Lives,
    }]);
    let envs = spawner.envs_handle();
    let mut mgr = make_manager(dirs, spawner, FakeProbe::always_ok());

    let err = mgr
        .ensure(
            versitygw_def(),
            "versitygw",
            Some(v),
            free_port(),
            None,
            None,
            None,
            BTreeMap::new(),
        )
        .await
        .unwrap_err();
    assert!(
        matches!(err, ServiceError::Credentials { path: ref p, .. } if *p == path),
        "got: {err:?}"
    );
    assert!(envs.lock().await.is_empty());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "nonsense");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn redis_ensure_creates_no_credentials() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let v = redis_version();
    install_redis_binary(&dirs, &v);

    let spawner = FakeSpawner::new(vec![SpawnPlan {
        pid: 501,
        behavior: ChildBehavior::Lives,
    }]);
    let envs = spawner.envs_handle();
    let mut mgr = make_manager(dirs.clone(), spawner, FakeProbe::always_ok());
    ensure_redis(&mut mgr, v, free_port()).await.unwrap();

    assert!(!version::credentials_path(&dirs, "redis").exists());
    let envs = envs.lock().await;
    assert_eq!(envs.len(), 1);
    assert!(!envs[0].contains_key("ROOT_SECRET_KEY"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn elasticsearch_ensure_lays_out_its_config_dir() {
    let tmp = tempfile::tempdir().unwrap();
    let dirs = dirs_in(tmp.path());
    let def = ServiceRegistry::builtin().get("elasticsearch").unwrap();
    let v = ServiceVersion::from_str("9.6.0").unwrap();
    let install = version::install_dir(&dirs, "elasticsearch", &v);
    std::fs::create_dir_all(install.join("bin")).unwrap();
    std::fs::create_dir_all(install.join("config")).unwrap();
    std::fs::write(install.join("bin/elasticsearch"), b"#!/bin/sh\n").unwrap();
    std::fs::write(install.join("config/jvm.options"), b"-XX:+UseG1GC\n").unwrap();
    std::fs::write(
        install.join("config/log4j2.properties"),
        b"status = error\n",
    )
    .unwrap();
    let port = free_port();

    let spawner = FakeSpawner::new(vec![SpawnPlan {
        pid: 501,
        behavior: ChildBehavior::Lives,
    }]);
    let envs = spawner.envs_handle();
    let mut mgr = make_manager(dirs.clone(), spawner, FakeProbe::always_ok());
    let overrides = BTreeMap::from([(
        "indices.memory.index_buffer_size".to_owned(),
        "20%".to_owned(),
    )]);

    mgr.ensure(
        def,
        "elasticsearch",
        Some(v),
        port,
        None,
        None,
        None,
        overrides,
    )
    .await
    .unwrap();

    let state = version::state_dir(&dirs, "elasticsearch");
    let config = state.join("config");
    for file in [
        "elasticsearch.yml",
        "jvm.options",
        "log4j2.properties",
        "jvm.options.d/10-yerd-heap.options",
    ] {
        assert!(config.join(file).is_file(), "{file}");
    }
    assert!(state.join("logs").is_dir());
    assert!(state.join("tmp").is_dir());
    assert!(version::service_root(&dirs, "elasticsearch")
        .join("data-9")
        .is_dir());

    let yml = std::fs::read_to_string(config.join("elasticsearch.yml")).unwrap();
    assert!(yml.contains(&format!("http.port: {port}\n")), "{yml}");
    assert!(
        yml.contains(&format!(
            "path.logs: \"{}\"\n",
            state.join("logs").display()
        )),
        "{yml}"
    );
    assert!(
        yml.contains("indices.memory.index_buffer_size: \"20%\"\n"),
        "{yml}"
    );

    let envs = envs.lock().await;
    let env = envs.first().unwrap();
    assert_eq!(
        env_value(env, "ES_PATH_CONF"),
        Some(config.display().to_string())
    );
    assert_eq!(
        env_value(env, "ES_TMPDIR"),
        Some(state.join("tmp").display().to_string())
    );
}
