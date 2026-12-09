//! `PhpManager` - drives the pure state machine through real I/O.
//!
//! The manager holds one `Pool<S::Child>` per supervised PHP version. Each
//! pool tracks its current [`PoolState`], the wall-clock baseline used to
//! compute [`Elapsed`], the rendered [`PoolConfig`], and the live child
//! (when one exists).
//!
//! ## Driver invariants
//!
//! Inside [`PhpManager::drive`], the events fed into [`transition`] never
//! produce `Action::None` in a non-terminal state. Specifically:
//!
//! - The driver never feeds `Event::EnsureRequested` mid-loop. The
//!   *initial* event is supplied by `ensure`/`stop`; subsequent events
//!   come from completed actions only.
//! - The driver never feeds `Event::StopTick` after a SIGKILL has been
//!   sent (the SIGKILL branch waits unconditionally and feeds
//!   `Event::StopComplete`).
//!
//! Any future refactor that breaks these invariants must replace the
//! `panic!` on the `Action::None` non-terminal arm with a real fallback.
//!
//! ## Unix socket cleanup
//!
//! `ensure` removes any leftover Unix socket file under the planned path
//! before spawning (ignoring `ENOENT`), and `stop` removes it on the way
//! out. These are the only two serialisation points against stale
//! sockets; if you add a third, document it here.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::Command as StdCommand;
use std::time::{Duration, Instant};

use yerd_core::PhpVersion;
use yerd_platform::{ActivePortBinder, PlatformDirs};

use crate::error::{ExitReason, PhpError, SpawnFailureReason};
use crate::io::atomic_write;
use crate::listen::{AllocatedListen, Listen};
use crate::pool::{ExtLoad, PoolConfig, XdebugLoad};
use crate::pure::supervisor::{
    transition, Action, Elapsed, ErrorTag, Event, KillSignal, PoolState, StopProtocol,
    SupervisorPolicy,
};
use crate::pure::{env_scrub, fpm_conf};
use crate::traits::{ChildHandle, Clock, HealthProbe, ProcessSpawner};

/// Number of `AllocatedListen::plan` attempts when the kernel-assigned
/// TCP port is briefly claimed by another process. On Unix this is a
/// no-op (no binding happens), so the planner runs at most once.
const MAX_BIND_ATTEMPTS: usize = 5;
/// Per-attempt `FastCGI` probe timeout.
const HEALTH_PROBE_TIMEOUT: Duration = Duration::from_millis(500);
/// Floor between probe attempts - prevents hot-spin when the listener
/// briefly returns connection-refused.
const HEALTH_PROBE_GAP: Duration = Duration::from_millis(100);

/// Where the pool is in its lifecycle.
struct Pool<Ch: ChildHandle> {
    state: PoolState,
    state_since: Instant,
    cfg: PoolConfig,
    child: Option<Ch>,
}

/// Live run state of a supervised pool, as reported by
/// [`PhpManager::snapshots`].
///
/// The manager only ever *stores* pools that were healthy at insert time, so a
/// snapshot is either `Running` (the master process is still alive) or `Failed`
/// (the master has since exited). "No pool at all" - installed but never started
/// - is not represented here; the daemon fills that in as `Stopped`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolRunState {
    /// The FPM master process is alive.
    Running,
    /// The FPM master process has exited unexpectedly.
    Failed,
}

/// A point-in-time view of one supervised pool, for status reporting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolSnapshot {
    /// The PHP version this pool serves.
    pub version: PhpVersion,
    /// Whether the master is alive or has died.
    pub state: PoolRunState,
    /// The FPM master PID, when running.
    pub pid: Option<u32>,
    /// The address FPM is configured to listen on.
    pub listen: Option<Listen>,
}

/// What [`PhpManager::drive`] returns on success.
struct DriveResult<Ch: ChildHandle> {
    outcome: Outcome<Ch>,
    state_since: Instant,
}

enum Outcome<Ch: ChildHandle> {
    Running { child: Ch, pid: u32 },
    Stopped,
}

/// Daemon-managed dump-extension loading config (see [`PhpManager::set_dump_ext`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DumpExtSettings {
    /// Base dir holding per-version extensions: `so_dir/php-<ver>/yerd-dump.so`.
    pub so_dir: PathBuf,
    /// Extra `-d key=value` defines applied when the extension loads (e.g. the
    /// extension's `yerd_dump.state_path`).
    pub ini_defines: Vec<(String, String)>,
}

/// Top-level PHP-FPM pool manager.
///
/// Holds one supervised pool per PHP version. Spawns FPM, health-checks it,
/// restarts on crash, and tears down cleanly on shutdown.
pub struct PhpManager<S, C, P>
where
    S: ProcessSpawner,
    C: Clock,
    P: HealthProbe,
{
    spawner: S,
    clock: C,
    probe: P,
    dirs: PlatformDirs,
    binder: ActivePortBinder,
    pools: BTreeMap<PhpVersion, Pool<S::Child>>,
    binaries: BTreeMap<PhpVersion, PathBuf>,
    ini_settings: BTreeMap<String, String>,
    ini_overrides: BTreeMap<PhpVersion, BTreeMap<String, String>>,
    directives: BTreeMap<PhpVersion, BTreeMap<String, String>>,
    pool_overrides: BTreeMap<PhpVersion, BTreeMap<String, String>>,
    dump_ext: Option<DumpExtSettings>,
    extensions: BTreeMap<PhpVersion, Vec<ExtLoad>>,
    xdebug: BTreeMap<PhpVersion, XdebugLoad>,
    ca_bundle: Option<PathBuf>,
    instance_id: u32,
    /// Timing/restart policy fed to the pure state machine. FPM pools use the
    /// fast-start / cheap-retry profile.
    policy: SupervisorPolicy,
}

impl<S, C, P> PhpManager<S, C, P>
where
    S: ProcessSpawner,
    C: Clock,
    P: HealthProbe,
{
    /// Construct a new manager.
    ///
    /// `binaries` is the map of bundled PHP installs, built by the daemon
    /// during startup. `instance_id` is the daemon's `std::process::id()`;
    /// it disambiguates Unix socket paths across concurrent Yerd
    /// instances on the same host.
    pub fn new(
        spawner: S,
        clock: C,
        probe: P,
        dirs: PlatformDirs,
        binder: ActivePortBinder,
        instance_id: u32,
        binaries: BTreeMap<PhpVersion, PathBuf>,
    ) -> Self {
        Self {
            spawner,
            clock,
            probe,
            dirs,
            binder,
            pools: BTreeMap::new(),
            binaries,
            ini_settings: BTreeMap::new(),
            ini_overrides: BTreeMap::new(),
            directives: BTreeMap::new(),
            pool_overrides: BTreeMap::new(),
            dump_ext: None,
            extensions: BTreeMap::new(),
            xdebug: BTreeMap::new(),
            ca_bundle: None,
            instance_id,
            policy: SupervisorPolicy::fpm(),
        }
    }

    /// Replace the set of known PHP binaries.
    ///
    /// The map is otherwise a startup snapshot, so a PHP version installed at
    /// runtime (`yerd install php`) is invisible to a long-running manager until
    /// this is called. The daemon refreshes it after a successful install so the
    /// next `ensure` can find the new binary. Existing running pools are
    /// untouched; only future lookups change.
    pub fn set_binaries(&mut self, binaries: BTreeMap<PhpVersion, PathBuf>) {
        self.binaries = binaries;
    }

    /// Replace the global PHP ini settings applied to every pool.
    ///
    /// Injected into each pool's rendered FPM config on the next `ensure` (a
    /// running pool keeps its current config until restarted - the daemon
    /// restarts live pools after calling this).
    pub fn set_ini_settings(&mut self, settings: BTreeMap<String, String>) {
        self.ini_settings = settings;
    }

    /// Replace the sparse per-version overrides of the global ini settings,
    /// keyed by PHP version. Merged over [`Self::set_ini_settings`]'s map via
    /// [`yerd_core::php_settings::merge_effective`] when a pool's config is
    /// rendered. Takes effect on the next `ensure` / restart of a pool, like
    /// `set_extensions`.
    pub fn set_ini_overrides(&mut self, overrides: BTreeMap<PhpVersion, BTreeMap<String, String>>) {
        self.ini_overrides = overrides;
    }

    /// Replace the free-form per-version ini directives applied to each pool,
    /// keyed by PHP version. Rendered as `php_value[...]` lines after the
    /// typed settings. Takes effect on the next `ensure` / restart of a pool,
    /// like `set_extensions`.
    pub fn set_directives(&mut self, directives: BTreeMap<PhpVersion, BTreeMap<String, String>>) {
        self.directives = directives;
    }

    /// Replace the per-version FPM pool settings, keyed by PHP version. These
    /// are pool-block values rather than ini directives, so they never reach a
    /// CLI `php.ini`; a version with no valid override keeps
    /// [`PoolConfig::dev_defaults`]'s value. Takes effect on the next `ensure`
    /// / restart of a pool, like `set_directives`.
    pub fn set_pool_overrides(
        &mut self,
        overrides: BTreeMap<PhpVersion, BTreeMap<String, String>>,
    ) {
        self.pool_overrides = overrides;
    }

    /// Configure daemon-managed dump-extension loading. When set, each pool that
    /// has a matching `yerd-dump.so` under `so_dir/php-<ver>/` (re)starts with
    /// `-d zend_extension=<so>` plus the provided `-d key=value` defines (e.g.
    /// the extension's state-file path). Takes effect on the next `ensure` /
    /// restart of a pool. `None` disables extension loading.
    pub fn set_dump_ext(&mut self, settings: Option<DumpExtSettings>) {
        self.dump_ext = settings;
    }

    /// Replace the user-registered custom extensions applied to each pool, keyed
    /// by PHP version. Each pool loads its version's entries via
    /// `-d [zend_]extension=<path>` on the next `ensure` / restart (a running
    /// pool keeps its current config until restarted). A `.so` missing on disk at
    /// spawn time is skipped with a warning, so a stale entry never blocks start.
    pub fn set_extensions(&mut self, extensions: BTreeMap<PhpVersion, Vec<ExtLoad>>) {
        self.extensions = extensions;
    }

    /// Replace the daemon-managed Xdebug loads, keyed by PHP version. A pool
    /// whose version is in the map loads its `xdebug.so` and managed `-d`
    /// defines on the next `ensure` / restart (a running pool keeps its current
    /// command line until restarted), like `set_extensions`. A `.so` missing on
    /// disk at spawn time is skipped with a warning.
    pub fn set_xdebug(&mut self, xdebug: BTreeMap<PhpVersion, XdebugLoad>) {
        self.xdebug = xdebug;
    }

    /// The managed Xdebug load for `v`, or `None` when it is off for `v` or
    /// its `.so` is missing on disk (with a warning, so a vanished file never
    /// blocks pool start).
    fn resolve_xdebug(&self, v: PhpVersion) -> Option<XdebugLoad> {
        let load = self.xdebug.get(&v)?;
        if load.path.is_file() {
            return Some(load.clone());
        }
        tracing::warn!(
            version = %v,
            path = %load.path.display(),
            "skipping managed Xdebug: file not found"
        );
        None
    }

    /// The user extensions to load for `v`, dropping any whose `.so` is missing
    /// on disk (a stale path from a Homebrew ABI-dir bump) with a warning, so a
    /// vanished file never blocks pool start.
    fn resolve_user_extensions(&self, v: PhpVersion) -> Vec<ExtLoad> {
        let Some(exts) = self.extensions.get(&v) else {
            return Vec::new();
        };
        exts.iter()
            .filter(|e| {
                let present = e.path.is_file();
                if !present {
                    tracing::warn!(
                        version = %v,
                        path = %e.path.display(),
                        "skipping registered PHP extension: file not found"
                    );
                }
                present
            })
            .cloned()
            .collect()
    }

    /// Set the managed CA bundle every pool points PHP at (`openssl.cafile` /
    /// `curl.cainfo`), so PHP trusts the Yerd CA on `.test` HTTPS. `None`
    /// leaves PHP's compiled-in default untouched. Takes effect on the next
    /// `ensure` / restart of a pool.
    pub fn set_ca_bundle(&mut self, path: Option<PathBuf>) {
        self.ca_bundle = path;
    }

    /// Ensure FPM is running for `v` and return its listen address.
    ///
    /// Idempotent: if the pool is already `Running` and the child is
    /// still alive, returns the cached listen address immediately. Else
    /// plans an address, renders the config, spawns FPM, and waits for
    /// a healthy probe before returning.
    pub async fn ensure(&mut self, v: PhpVersion) -> Result<Listen, PhpError> {
        let binary = self
            .binaries
            .get(&v)
            .cloned()
            .ok_or(PhpError::VersionNotInstalled { version: v })?;

        if let Some(listen) = self.running_listen(v)? {
            return Ok(listen);
        }

        let listen = self.plan_listen(v)?;

        if let Listen::UnixSocket(ref path) = listen {
            let _ = fs::remove_file(path);
        }

        let mut cfg = PoolConfig::dev_defaults(v, listen, &self.dirs, self.instance_id);
        let no_overrides = BTreeMap::new();
        let overrides = self.ini_overrides.get(&v).unwrap_or(&no_overrides);
        cfg.ini = yerd_core::php_settings::merge_effective(&self.ini_settings, overrides)
            .into_iter()
            .collect();
        cfg.directives = self
            .directives
            .get(&v)
            .map(|m| m.iter().map(|(k, val)| (k.clone(), val.clone())).collect())
            .unwrap_or_default();
        if let Some(n) = yerd_core::php_pool::override_max_children(self.pool_overrides.get(&v)) {
            cfg.max_children = n;
        }
        cfg.ca_bundle = self.ca_bundle.clone();

        if let Some(ext) = &self.dump_ext {
            let so = ext.so_dir.join(format!("php-{v}")).join("yerd-dump.so");
            if so.is_file() {
                cfg.extension = Some(so);
                cfg.ini_defines = ext.ini_defines.clone();
            }
        }

        cfg.user_extensions = self.resolve_user_extensions(v);
        cfg.xdebug = self.resolve_xdebug(v);

        for path in [&cfg.config_path, &cfg.pid_file, &cfg.error_log] {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|source| PhpError::ConfigWrite {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
        }

        let rendered = fpm_conf::render_fpm_conf(&cfg);
        atomic_write::write(&cfg.config_path, rendered.as_bytes()).map_err(|source| {
            PhpError::ConfigWrite {
                path: cfg.config_path.clone(),
                source,
            }
        })?;

        let env = env_scrub::pool_env(&std::env::vars().collect::<Vec<_>>(), cfg.xdebug.is_some());
        let cmd_builder = || {
            build_cmd(
                &binary,
                &cfg.config_path,
                &env,
                cfg.extension.as_deref(),
                &cfg.ini_defines,
                &cfg.user_extensions,
                cfg.xdebug.as_ref(),
            )
        };

        let initial_state = PoolState::Stopped;
        let initial_since = self.clock.now();
        let result = self
            .drive(
                v,
                initial_state,
                initial_since,
                None,
                Event::EnsureRequested,
                &cfg,
                Some(&cmd_builder),
            )
            .await?;

        match result.outcome {
            Outcome::Running { child, pid } => {
                let listen = cfg.listen.clone();
                self.pools.insert(
                    v,
                    Pool {
                        state: PoolState::Running { pid },
                        state_since: result.state_since,
                        cfg,
                        child: Some(child),
                    },
                );
                Ok(listen)
            }
            Outcome::Stopped => Err(PhpError::Spawn {
                version: v,
                reason: SpawnFailureReason::Other,
                source: io::Error::other("ensure: drive returned Stopped"),
            }),
        }
    }

    /// Fast path for [`Self::ensure`]: if pool `v` is `Running` with a still-live
    /// child, return its cached listen address; otherwise `None`.
    fn running_listen(&mut self, v: PhpVersion) -> Result<Option<Listen>, PhpError> {
        let Some(pool) = self.pools.get_mut(&v) else {
            return Ok(None);
        };
        if !matches!(pool.state, PoolState::Running { .. }) {
            return Ok(None);
        }
        let still_alive = match pool.child.as_mut() {
            Some(ch) => ch
                .try_wait()
                .map_err(|source| PhpError::Spawn {
                    version: v,
                    reason: SpawnFailureReason::WaitFailed,
                    source,
                })?
                .is_none(),
            None => false,
        };
        Ok(still_alive.then(|| pool.cfg.listen.clone()))
    }

    /// Plan a listen address, retrying up to `MAX_BIND_ATTEMPTS` to absorb the
    /// Windows port-pair race.
    fn plan_listen(&self, v: PhpVersion) -> Result<Listen, PhpError> {
        let mut last_err: Option<PhpError> = None;
        for _ in 0..MAX_BIND_ATTEMPTS {
            match AllocatedListen::plan(v, &self.dirs, self.instance_id, &self.binder) {
                Ok(p) => return Ok(p.listen),
                Err(e) => last_err = Some(e),
            }
        }
        Err(last_err.unwrap_or(PhpError::Bind {
            source: yerd_platform::PlatformError::Unsupported {
                operation: "AllocatedListen::plan",
            },
        }))
    }

    /// Restart the pool: stop it cleanly, then `ensure` again.
    pub async fn restart(&mut self, v: PhpVersion) -> Result<Listen, PhpError> {
        let _ = self.stop(v).await;
        self.ensure(v).await
    }

    /// Stop the pool for `v`. No-op if there is no pool.
    pub async fn stop(&mut self, v: PhpVersion) -> Result<(), PhpError> {
        let Some(mut pool) = self.pools.remove(&v) else {
            return Ok(());
        };

        let child = pool.child.take();
        let cfg = pool.cfg.clone();
        let result = self
            .drive(
                v,
                pool.state,
                pool.state_since,
                child,
                Event::StopRequested,
                &cfg,
                None,
            )
            .await;

        if let Listen::UnixSocket(ref path) = cfg.listen {
            let _ = fs::remove_file(path);
        }

        result.map(|_| ())
    }

    /// Stop every supervised pool in deterministic order.
    pub async fn shutdown(&mut self) -> Result<(), PhpError> {
        let versions: Vec<PhpVersion> = self.pools.keys().copied().collect();
        let mut first_err: Option<PhpError> = None;
        for v in versions {
            if let Err(e) = self.stop(v).await {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
        }
        match first_err {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    /// The FPM master pid of the pool for `v`, if it is running. A new pid
    /// after a previous one means the pool was restarted.
    #[must_use]
    pub fn master_pid(&self, v: PhpVersion) -> Option<u32> {
        match self.pools.get(&v)?.state {
            PoolState::Running { pid } => Some(pid),
            _ => None,
        }
    }

    /// Where `v`'s FPM pool writes its log during this daemon run. The file
    /// only exists once the pool has started.
    ///
    /// # Errors
    /// [`PhpError::VersionNotInstalled`] when `v` isn't installed.
    pub fn error_log_path(&self, v: PhpVersion) -> Result<PathBuf, PhpError> {
        if self.binaries.contains_key(&v) {
            Ok(PoolConfig::error_log_path(&self.dirs, v, self.instance_id))
        } else {
            Err(PhpError::VersionNotInstalled { version: v })
        }
    }

    /// Report a live snapshot of every supervised pool.
    ///
    /// Read-only intent, but takes `&mut self` because liveness uses
    /// [`ChildHandle::try_wait`] (which needs `&mut` on the handle). A pool whose
    /// child has exited - or whose stored state is somehow non-`Running` - is
    /// reported as [`PoolRunState::Failed`]; an alive child is `Running` with its
    /// PID. This does **not** reconcile the pool set (no insert/remove); the next
    /// `ensure`/`restart` does that.
    pub fn snapshots(&mut self) -> Vec<PoolSnapshot> {
        let mut out = Vec::with_capacity(self.pools.len());
        for (version, pool) in &mut self.pools {
            let listen = Some(pool.cfg.listen.clone());
            let (state, pid) = match (&pool.state, pool.child.as_mut()) {
                (PoolState::Running { pid }, Some(child)) => match child.try_wait() {
                    Ok(None) => (PoolRunState::Running, Some(*pid)),
                    _ => (PoolRunState::Failed, None),
                },
                _ => (PoolRunState::Failed, None),
            };
            out.push(PoolSnapshot {
                version: *version,
                state,
                pid,
                listen,
            });
        }
        out
    }

    /// Pump the pure state machine to a terminal state, doing the I/O
    /// each `Action` requires.
    #[allow(clippy::too_many_arguments)]
    async fn drive(
        &mut self,
        v: PhpVersion,
        mut state: PoolState,
        mut state_since: Instant,
        mut child: Option<S::Child>,
        initial: Event,
        cfg: &PoolConfig,
        cmd_builder: Option<&(dyn Fn() -> StdCommand + Sync)>,
    ) -> Result<DriveResult<S::Child>, PhpError> {
        let mut pending = initial;
        loop {
            let (next, action) = transition(state, pending, &self.policy);
            if next != state {
                state = next;
                state_since = self.clock.now();
            }

            match action {
                Action::None => {
                    return Self::finish_terminal(state, &mut child, v, state_since);
                }

                Action::Spawn => {
                    pending = self.spawn_child(v, cmd_builder, &mut child)?;
                }

                Action::HealthCheck => {
                    pending = self.health_check(v, cfg, state_since, &mut child).await?;
                }

                Action::Backoff { wait } => {
                    tokio::time::sleep(wait).await;
                    pending = Event::BackoffElapsed;
                }

                Action::Kill { signal } => {
                    if let Some(ch) = child.as_mut() {
                        ch.kill(signal, StopProtocol::GroupTerm)
                            .await
                            .map_err(|source| PhpError::Kill { version: v, source })?;
                    }
                    pending = wait_after_kill(&mut child, state, signal, v, self.policy.stop_grace)
                        .await?;
                }

                Action::EmitError(ErrorTag::HealthCheckTimedOut) => {
                    return Err(PhpError::HealthCheckTimedOut {
                        version: v,
                        attempts: starting_attempts(state),
                    });
                }
                Action::EmitError(ErrorTag::PermanentFailure) => {
                    let (reason, _) = failed_reason(state);
                    return Err(PhpError::PermanentFailure { version: v, reason });
                }
            }
        }
    }

    /// Handle `Action::None`: a terminal state yields a [`DriveResult`]; any
    /// other state is a driver-invariant violation (see module docs) and panics.
    fn finish_terminal(
        state: PoolState,
        child: &mut Option<S::Child>,
        v: PhpVersion,
        state_since: Instant,
    ) -> Result<DriveResult<S::Child>, PhpError> {
        match state {
            PoolState::Running { pid } => {
                let ch = child.take().ok_or_else(|| PhpError::Spawn {
                    version: v,
                    reason: SpawnFailureReason::Other,
                    source: io::Error::other("drive: Running with no child handle"),
                })?;
                Ok(DriveResult {
                    outcome: Outcome::Running { child: ch, pid },
                    state_since,
                })
            }
            PoolState::Stopped => Ok(DriveResult {
                outcome: Outcome::Stopped,
                state_since,
            }),
            other => {
                #[allow(clippy::panic)]
                {
                    panic!(
                        "supervisor: Action::None in non-terminal state {other:?}; \
                         driver invariant violated"
                    );
                }
            }
        }
    }

    /// Handle `Action::Spawn`: build + spawn the command, record the child, and
    /// return the follow-up event.
    fn spawn_child(
        &mut self,
        v: PhpVersion,
        cmd_builder: Option<&(dyn Fn() -> StdCommand + Sync)>,
        child: &mut Option<S::Child>,
    ) -> Result<Event, PhpError> {
        let builder = cmd_builder.ok_or_else(|| PhpError::Spawn {
            version: v,
            reason: SpawnFailureReason::Other,
            source: io::Error::other("drive: Spawn without cmd_builder (entry point bug)"),
        })?;
        let cmd = builder();
        match self.spawner.spawn(cmd) {
            Ok(ch) => {
                let pid = ch.id();
                *child = Some(ch);
                Ok(Event::SpawnSucceeded { pid })
            }
            Err(source) => Err(PhpError::Spawn {
                version: v,
                reason: SpawnFailureReason::from_kind(source.kind()),
                source,
            }),
        }
    }

    /// Handle `Action::HealthCheck`: probe readiness, racing the child's exit,
    /// and return the follow-up event. The cadence floor skips the gap on the
    /// first probe of a `Starting` window but sleeps on every retry so
    /// connection-refused failures don't hot-spin.
    async fn health_check(
        &mut self,
        v: PhpVersion,
        cfg: &PoolConfig,
        state_since: Instant,
        child: &mut Option<S::Child>,
    ) -> Result<Event, PhpError> {
        let elapsed_now = self.clock.now().saturating_duration_since(state_since);
        if elapsed_now > Duration::from_millis(0) {
            tokio::time::sleep(HEALTH_PROBE_GAP).await;
        }

        let ch = child.as_mut().ok_or_else(|| PhpError::Spawn {
            version: v,
            reason: SpawnFailureReason::Other,
            source: io::Error::other("HealthCheck with no child handle"),
        })?;

        let probe_fut = tokio::time::timeout(HEALTH_PROBE_TIMEOUT, self.probe.probe(&cfg.listen));
        let probe_outcome;
        let wait_outcome;
        tokio::select! {
            probe = probe_fut => { probe_outcome = Some(probe); wait_outcome = None; }
            exit = ch.wait() => { probe_outcome = None; wait_outcome = Some(exit); }
        }

        if let Some(p) = probe_outcome {
            if matches!(p, Ok(Ok(()))) {
                Ok(Event::HealthCheckOk)
            } else {
                let elapsed = Elapsed(self.clock.now().saturating_duration_since(state_since));
                Ok(Event::HealthCheckTick {
                    elapsed_since_starting: elapsed,
                })
            }
        } else if let Some(exit) = wait_outcome {
            let reason = exit.map_err(|source| PhpError::Spawn {
                version: v,
                reason: SpawnFailureReason::WaitFailed,
                source,
            })?;
            *child = None;
            Ok(Event::Crashed { reason })
        } else {
            Err(PhpError::Spawn {
                version: v,
                reason: SpawnFailureReason::Other,
                source: io::Error::other("HealthCheck: select resolved neither arm"),
            })
        }
    }
}

/// Post-kill follow-up: wait for the child to exit (with or without a grace
/// budget) and return the synthetic event the supervisor expects next.
async fn wait_after_kill<Ch: ChildHandle>(
    child: &mut Option<Ch>,
    state: PoolState,
    signal: KillSignal,
    v: PhpVersion,
    stop_grace: std::time::Duration,
) -> Result<Event, PhpError> {
    match (state, signal) {
        (PoolState::Stopping { sigkilled: false }, KillSignal::Term) => {
            let Some(mut owned) = child.take() else {
                return Ok(Event::StopComplete);
            };
            let event = tokio::select! {
                exit = owned.wait() => {
                    exit.map_err(|source| PhpError::Spawn {
                        version: v,
                        reason: SpawnFailureReason::WaitFailed,
                        source,
                    })?;
                    Event::StopComplete
                }
                () = tokio::time::sleep(stop_grace) => {
                    *child = Some(owned);
                    return Ok(Event::StopTick {
                        elapsed_since_stopping: Elapsed(stop_grace),
                    });
                }
            };
            Ok(event)
        }
        (PoolState::Stopping { sigkilled: true }, _) => {
            if let Some(ch) = child.as_mut() {
                ch.wait().await.map_err(|source| PhpError::Spawn {
                    version: v,
                    reason: SpawnFailureReason::WaitFailed,
                    source,
                })?;
            }
            *child = None;
            Ok(Event::StopComplete)
        }
        (PoolState::Starting { .. }, KillSignal::Term) => {
            if let Some(ch) = child.as_mut() {
                ch.wait().await.map_err(|source| PhpError::Spawn {
                    version: v,
                    reason: SpawnFailureReason::WaitFailed,
                    source,
                })?;
            }
            *child = None;
            Ok(Event::Crashed {
                reason: ExitReason::Unknown,
            })
        }
        _ => Ok(Event::StopComplete),
    }
}

fn build_cmd(
    binary: &PathBuf,
    config_path: &PathBuf,
    env: &[(String, String)],
    extension: Option<&std::path::Path>,
    ini_defines: &[(String, String)],
    user_extensions: &[ExtLoad],
    xdebug: Option<&XdebugLoad>,
) -> StdCommand {
    let mut cmd = StdCommand::new(binary);
    if let Some(so) = extension {
        cmd.arg("-d").arg(format!("extension={}", so.display()));
        for (k, val) in ini_defines {
            cmd.arg("-d").arg(format!("{k}={val}"));
        }
    }
    for ext in user_extensions {
        let directive = if ext.zend {
            "zend_extension"
        } else {
            "extension"
        };
        cmd.arg("-d")
            .arg(format!("{directive}={}", ext.path.display()));
    }
    if let Some(xd) = xdebug {
        cmd.arg("-d")
            .arg(format!("zend_extension={}", xd.path.display()));
        for (k, val) in &xd.defines {
            cmd.arg("-d").arg(format!("{k}={val}"));
        }
    }
    cmd.arg("--fpm-config").arg(config_path);
    cmd.env_clear();
    for (k, val) in env {
        cmd.env(k, val);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd
}

fn starting_attempts(s: PoolState) -> u32 {
    match s {
        PoolState::Starting { attempts, .. } => attempts,
        _ => 0,
    }
}

fn failed_reason(s: PoolState) -> (ExitReason, u32) {
    match s {
        PoolState::Failed {
            last_exit,
            attempts,
        } => (last_exit, attempts),
        _ => (ExitReason::Unknown, 0),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod pure_helper_tests {
    use super::*;
    use std::ffi::OsStr;
    use std::path::Path;

    fn args_of(cmd: &StdCommand) -> Vec<String> {
        cmd.get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn build_cmd_without_extension_only_passes_fpm_config() {
        let binary = PathBuf::from("/opt/php/bin/php");
        let config = PathBuf::from("/run/yerd/fpm-8.3.conf");
        let env = vec![("PATH".to_owned(), "/usr/bin".to_owned())];
        let cmd = build_cmd(&binary, &config, &env, None, &[], &[], None);

        assert_eq!(cmd.get_program(), OsStr::new("/opt/php/bin/php"));
        let args = args_of(&cmd);
        assert_eq!(args, vec!["--fpm-config", "/run/yerd/fpm-8.3.conf"]);
        assert!(!args.iter().any(|a| a == "-d"));

        let envs: Vec<_> = cmd
            .get_envs()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.map(|val| val.to_string_lossy().into_owned()),
                )
            })
            .collect();
        assert!(envs.contains(&("PATH".to_owned(), Some("/usr/bin".to_owned()))));
    }

    #[test]
    fn build_cmd_with_extension_emits_defines_before_fpm_config() {
        let binary = PathBuf::from("/opt/php/bin/php");
        let config = PathBuf::from("/run/yerd/fpm-8.3.conf");
        let env: Vec<(String, String)> = vec![];
        let so = Path::new("/lib/yerd-dump.so");
        let defines = vec![
            ("yerd_dump.state_path".to_owned(), "/var/state".to_owned()),
            ("yerd_dump.protocol".to_owned(), "2".to_owned()),
        ];
        let cmd = build_cmd(&binary, &config, &env, Some(so), &defines, &[], None);

        let args = args_of(&cmd);
        assert_eq!(
            args,
            vec![
                "-d",
                "extension=/lib/yerd-dump.so",
                "-d",
                "yerd_dump.state_path=/var/state",
                "-d",
                "yerd_dump.protocol=2",
                "--fpm-config",
                "/run/yerd/fpm-8.3.conf",
            ]
        );
        let ext_pos = args
            .iter()
            .position(|a| a.starts_with("extension="))
            .unwrap();
        let conf_pos = args.iter().position(|a| a == "--fpm-config").unwrap();
        assert!(ext_pos < conf_pos);
    }

    #[test]
    fn build_cmd_emits_user_extensions_with_and_without_dump_ext() {
        let binary = PathBuf::from("/opt/php/bin/php");
        let config = PathBuf::from("/run/yerd/fpm-8.5.conf");
        let env: Vec<(String, String)> = vec![];
        let user = vec![
            ExtLoad {
                path: PathBuf::from("/lib/scrypt.so"),
                zend: false,
            },
            ExtLoad {
                path: PathBuf::from("/lib/xdebug.so"),
                zend: true,
            },
        ];
        let cmd = build_cmd(&binary, &config, &env, None, &[], &user, None);
        let args = args_of(&cmd);
        assert_eq!(
            args,
            vec![
                "-d",
                "extension=/lib/scrypt.so",
                "-d",
                "zend_extension=/lib/xdebug.so",
                "--fpm-config",
                "/run/yerd/fpm-8.5.conf",
            ]
        );

        let so = Path::new("/lib/yerd-dump.so");
        let cmd = build_cmd(&binary, &config, &env, Some(so), &[], &user, None);
        let args = args_of(&cmd);
        assert_eq!(
            args,
            vec![
                "-d",
                "extension=/lib/yerd-dump.so",
                "-d",
                "extension=/lib/scrypt.so",
                "-d",
                "zend_extension=/lib/xdebug.so",
                "--fpm-config",
                "/run/yerd/fpm-8.5.conf",
            ]
        );
    }

    #[test]
    fn build_cmd_emits_managed_xdebug_after_user_extensions() {
        let binary = PathBuf::from("/opt/php/bin/php");
        let config = PathBuf::from("/run/yerd/fpm-8.4.conf");
        let env: Vec<(String, String)> = vec![];
        let user = vec![ExtLoad {
            path: PathBuf::from("/lib/scrypt.so"),
            zend: false,
        }];
        let xdebug = XdebugLoad {
            path: PathBuf::from("/data/php-ext/php-8.4/xdebug.so"),
            defines: vec![
                ("xdebug.mode".to_owned(), "debug".to_owned()),
                ("opcache.jit".to_owned(), "disable".to_owned()),
            ],
        };
        let so = Path::new("/lib/yerd-dump.so");
        let cmd = build_cmd(&binary, &config, &env, Some(so), &[], &user, Some(&xdebug));
        assert_eq!(
            args_of(&cmd),
            vec![
                "-d",
                "extension=/lib/yerd-dump.so",
                "-d",
                "extension=/lib/scrypt.so",
                "-d",
                "zend_extension=/data/php-ext/php-8.4/xdebug.so",
                "-d",
                "xdebug.mode=debug",
                "-d",
                "opcache.jit=disable",
                "--fpm-config",
                "/run/yerd/fpm-8.4.conf",
            ]
        );
        let without = build_cmd(&binary, &config, &env, Some(so), &[], &user, None);
        assert_eq!(
            args_of(&without),
            vec![
                "-d",
                "extension=/lib/yerd-dump.so",
                "-d",
                "extension=/lib/scrypt.so",
                "--fpm-config",
                "/run/yerd/fpm-8.4.conf",
            ]
        );
    }

    #[test]
    fn starting_attempts_reads_attempts_from_starting_else_zero() {
        assert_eq!(
            starting_attempts(PoolState::Starting {
                attempts: 4,
                pid: Some(9),
            }),
            4
        );
        assert_eq!(starting_attempts(PoolState::Running { pid: 1 }), 0);
        assert_eq!(starting_attempts(PoolState::Stopped), 0);
    }

    #[test]
    fn failed_reason_extracts_exit_and_attempts_else_default() {
        let (reason, attempts) = failed_reason(PoolState::Failed {
            last_exit: ExitReason::Code(7),
            attempts: 3,
        });
        assert_eq!(reason, ExitReason::Code(7));
        assert_eq!(attempts, 3);

        let (reason, attempts) = failed_reason(PoolState::Running { pid: 1 });
        assert_eq!(reason, ExitReason::Unknown);
        assert_eq!(attempts, 0);
    }
}
