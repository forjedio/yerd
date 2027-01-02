//! Pure model and runtime decisions for on-demand site processes.
//!
//! A site can carry commands (`npm run dev`, `php artisan horizon`) that Yerd
//! starts when the site is first requested, holds requests for until they are
//! ready, and stops after an idle period. This module owns everything about
//! that feature that needs no I/O:
//!
//! * the definition model ([`SiteProcess`], [`SiteProcessSet`]) and its
//!   validation, plus the user-tunable global defaults
//!   ([`SiteProcessDefaults`]);
//! * the per-site phase machine ([`site_transition`]), the request gate
//!   ([`gate`]), idle expiry ([`idle_expired`]), the readiness decision
//!   ([`readiness_decision`]) and the reconcile diff ([`plan_reconcile`]);
//! * request-origin classification ([`request_origin`]) and the launch script
//!   the daemon hands the user's shell ([`launch_script`]).
//!
//! Every timing input arrives as an argument (usually taken from
//! [`SiteProcessDefaults`] or a per-site override), never from a constant, so
//! a change to the global defaults applies to the next decision.

use std::collections::BTreeMap;
use std::fmt;
use std::net::IpAddr;
use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, SiteProcessErrorReason};
use crate::site::is_safe_relative;

/// Built-in idle timeout, in minutes, before `on_request` processes stop.
pub const DEFAULT_IDLE_MINUTES: u32 = 15;
/// Built-in time, in seconds, a non-navigation request is held during warm-up.
pub const DEFAULT_HOLD_SECS: u32 = 30;
/// Built-in time, in seconds, a failed warm-up shows its error before a new
/// request may retry it.
pub const DEFAULT_FAILURE_COOLDOWN_SECS: u32 = 10;
/// Built-in limit, in seconds, on one `run` process.
pub const DEFAULT_RUN_TIMEOUT_SECS: u32 = 600;
/// Built-in time, in seconds, a `daemon` process without a readiness check must
/// stay alive to count as ready.
pub const DEFAULT_ALIVE_SECS: u32 = 3;
/// Built-in grace, in seconds, between the stop signal and a group SIGKILL.
pub const DEFAULT_STOP_GRACE_SECS: u32 = 10;
/// Built-in setting for whether tunnel and LAN traffic may start processes.
pub const DEFAULT_WAKE_ON_SHARED: bool = true;
/// Built-in size, in MiB, a process log may reach before it is rotated.
pub const DEFAULT_LOG_MAX_MB: u32 = 10;
/// `Retry-After` the loading page carries; it also drives its meta refresh.
pub const LOADING_RETRY_AFTER: Duration = Duration::from_secs(2);
/// Longest allowed process name, in bytes.
pub const MAX_NAME_LEN: usize = 32;
/// Environment variable carrying the user's command to [`launch_script`].
pub const LAUNCH_COMMAND_ENV: &str = "YERD_PROCESS_COMMAND";
/// Environment variable carrying Yerd's shim directory to [`launch_script`],
/// which puts it first on `PATH`.
pub const LAUNCH_SHIM_ENV: &str = "YERD_SHIM_DIR";
/// Environment variable carrying one directory [`launch_script`] appends to
/// `PATH` (`~/.cargo/bin` when present). The daemon never leaves it empty, so
/// `PATH` never gains a trailing `:` (which would mean the current directory).
pub const LAUNCH_PATH_APPEND_ENV: &str = "YERD_PATH_APPEND";
/// The least time a process gets to become ready.
pub const MIN_READY_WINDOW: Duration = Duration::from_secs(60);
/// Environment variable carrying the process's working directory to
/// [`launch_script`].
pub const LAUNCH_CWD_ENV: &str = "YERD_PROCESS_CWD";

/// Whether a process is a one-shot step or a long-running daemon.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessKind {
    /// Runs to completion and must exit 0 before the site serves.
    Run,
    /// Keeps running while the site is warm.
    #[default]
    Daemon,
}

impl ProcessKind {
    /// The config and wire spelling.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::Daemon => "daemon",
        }
    }
}

/// When a process is started.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessMode {
    /// Started by the first request and stopped after the idle timeout.
    #[default]
    OnRequest,
    /// Started with the daemon (or when defined) and never idle-stopped.
    Always,
    /// Started and stopped only on explicit request.
    Manual,
}

impl ProcessMode {
    /// The config and wire spelling.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OnRequest => "on_request",
            Self::Always => "always",
            Self::Manual => "manual",
        }
    }
}

/// The graceful signal sent to a process group on stop.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopSignal {
    /// SIGTERM.
    #[default]
    Term,
    /// SIGINT.
    Int,
    /// SIGQUIT.
    Quit,
}

impl StopSignal {
    /// The config and wire spelling.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Term => "term",
            Self::Int => "int",
            Self::Quit => "quit",
        }
    }
}

impl FromStr for StopSignal {
    type Err = CoreError;

    /// Accepts `TERM`, `SIGTERM` or `term` (any case), and the same for `INT`
    /// and `QUIT`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let upper = s.trim().to_ascii_uppercase();
        let bare = upper.strip_prefix("SIG").unwrap_or(&upper);
        match bare {
            "TERM" => Ok(Self::Term),
            "INT" => Ok(Self::Int),
            "QUIT" => Ok(Self::Quit),
            _ => Err(CoreError::InvalidSiteProcess {
                input: s.to_owned(),
                reason: SiteProcessErrorReason::UnknownStopSignal,
            }),
        }
    }
}

/// How a `daemon` process proves it is ready. With no readiness check a
/// process is ready once it has stayed alive for the global `alive_secs`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Readiness {
    /// A TCP connection to this loopback port succeeds.
    Tcp(u16),
    /// This file exists, relative to the process's working directory.
    File(String),
    /// A fixed number of seconds has passed since the spawn.
    Delay(u32),
}

/// One validated process definition on a site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteProcess {
    name: String,
    command: String,
    cwd: Option<String>,
    kind: ProcessKind,
    mode: ProcessMode,
    readiness: Option<Readiness>,
    stop_signal: StopSignal,
    stop_grace_secs: Option<u32>,
}

impl SiteProcess {
    /// Validates and builds a definition.
    ///
    /// `name` must be `[a-z0-9][a-z0-9_-]{0,31}` because it becomes a file
    /// name. `command` must be non-empty after trimming, and neither it nor
    /// `cwd` may hold control, tab or invisible formatting characters, so a
    /// confirmation screen always shows exactly what will run. `cwd` is a safe
    /// relative path resolved against the site's document root. Only a
    /// `daemon` may carry a readiness check. `stop_grace_secs` of `None` uses
    /// the global default.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: &str,
        command: &str,
        cwd: Option<&str>,
        kind: ProcessKind,
        mode: ProcessMode,
        readiness: Option<Readiness>,
        stop_signal: StopSignal,
        stop_grace_secs: Option<u32>,
    ) -> Result<Self, CoreError> {
        validate_name(name)?;
        let err = |input: &str, reason| CoreError::InvalidSiteProcess {
            input: input.to_owned(),
            reason,
        };
        if command.trim().is_empty() {
            return Err(err(command, SiteProcessErrorReason::EmptyCommand));
        }
        if command.chars().any(is_hidden_char) {
            return Err(err(command, SiteProcessErrorReason::CommandHiddenCharacter));
        }
        if let Some(dir) = cwd {
            if !is_clean_relative(dir) {
                return Err(err(dir, SiteProcessErrorReason::InvalidCwd));
            }
        }
        if let Some(ready) = &readiness {
            if kind == ProcessKind::Run {
                return Err(err(name, SiteProcessErrorReason::ReadinessOnRun));
            }
            match ready {
                Readiness::Tcp(0) => return Err(err("0", SiteProcessErrorReason::ZeroPort)),
                Readiness::File(path) if !is_clean_relative(path) => {
                    return Err(err(path, SiteProcessErrorReason::InvalidReadyFile));
                }
                Readiness::Delay(0) => return Err(err("0", SiteProcessErrorReason::ZeroDelay)),
                Readiness::Tcp(_) | Readiness::File(_) | Readiness::Delay(_) => {}
            }
        }
        if stop_grace_secs == Some(0) {
            return Err(err("0", SiteProcessErrorReason::ZeroStopGrace));
        }
        Ok(Self {
            name: name.to_owned(),
            command: command.to_owned(),
            cwd: cwd.map(str::to_owned),
            kind,
            mode,
            readiness,
            stop_signal,
            stop_grace_secs,
        })
    }

    /// The process name (unique within its site).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The command line, run through `/bin/sh -c`.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }

    /// The working directory relative to the site's document root; `None`
    /// means the document root itself.
    #[must_use]
    pub fn cwd(&self) -> Option<&str> {
        self.cwd.as_deref()
    }

    /// The process kind.
    #[must_use]
    pub fn kind(&self) -> ProcessKind {
        self.kind
    }

    /// The start mode.
    #[must_use]
    pub fn mode(&self) -> ProcessMode {
        self.mode
    }

    /// The readiness check, if any.
    #[must_use]
    pub fn readiness(&self) -> Option<&Readiness> {
        self.readiness.as_ref()
    }

    /// The graceful stop signal.
    #[must_use]
    pub fn stop_signal(&self) -> StopSignal {
        self.stop_signal
    }

    /// The per-process stop grace override, in seconds.
    #[must_use]
    pub fn stop_grace_secs(&self) -> Option<u32> {
        self.stop_grace_secs
    }

    /// The stop grace in effect: this process's override, else the global
    /// default.
    #[must_use]
    pub fn effective_stop_grace(&self, defaults: &SiteProcessDefaults) -> Duration {
        secs(self.stop_grace_secs.unwrap_or(defaults.stop_grace_secs))
    }
}

/// A site's process definitions plus its per-site overrides.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SiteProcessSet {
    idle_timeout_minutes: Option<u32>,
    wake_on_shared: Option<bool>,
    processes: Vec<SiteProcess>,
}

impl SiteProcessSet {
    /// Validates and builds a set. `None` overrides fall back to the global
    /// defaults. Rejects a zero idle timeout and duplicate process names.
    pub fn new(
        idle_timeout_minutes: Option<u32>,
        wake_on_shared: Option<bool>,
        processes: Vec<SiteProcess>,
    ) -> Result<Self, CoreError> {
        if idle_timeout_minutes == Some(0) {
            return Err(CoreError::InvalidSiteProcess {
                input: "0".to_owned(),
                reason: SiteProcessErrorReason::ZeroIdleTimeout,
            });
        }
        for (i, process) in processes.iter().enumerate() {
            if processes
                .iter()
                .skip(i + 1)
                .any(|other| other.name == process.name)
            {
                return Err(CoreError::InvalidSiteProcess {
                    input: process.name.clone(),
                    reason: SiteProcessErrorReason::DuplicateName,
                });
            }
        }
        Ok(Self {
            idle_timeout_minutes,
            wake_on_shared,
            processes,
        })
    }

    /// The per-site idle timeout override, in minutes.
    #[must_use]
    pub fn idle_timeout_minutes(&self) -> Option<u32> {
        self.idle_timeout_minutes
    }

    /// The per-site override for whether tunnel and LAN traffic may start
    /// processes.
    #[must_use]
    pub fn wake_on_shared(&self) -> Option<bool> {
        self.wake_on_shared
    }

    /// The definitions, in declaration order.
    #[must_use]
    pub fn processes(&self) -> &[SiteProcess] {
        &self.processes
    }

    /// The definition named `name`.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&SiteProcess> {
        self.processes.iter().find(|p| p.name == name)
    }

    /// Whether any definition starts on request.
    #[must_use]
    pub fn has_on_request(&self) -> bool {
        self.processes
            .iter()
            .any(|p| p.mode == ProcessMode::OnRequest)
    }

    /// Whether the set has no definitions and no overrides, so it need not be
    /// stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.processes.is_empty()
            && self.idle_timeout_minutes.is_none()
            && self.wake_on_shared.is_none()
    }

    /// The idle timeout in effect, in minutes: the site override, else the
    /// global default, raised to [`crate::laravel_app::MIN_IDLE_MINUTES`]
    /// when the set runs a managed Laravel Rust or Laravel Go server.
    #[must_use]
    pub fn effective_idle_minutes(&self, defaults: &SiteProcessDefaults) -> u32 {
        self.idle_timeout_minutes.unwrap_or_else(|| {
            if self
                .processes
                .iter()
                .any(|p| crate::laravel_app::managed_server_of(p).is_some())
            {
                defaults
                    .idle_minutes
                    .max(crate::laravel_app::MIN_IDLE_MINUTES)
            } else {
                defaults.idle_minutes
            }
        })
    }

    /// The idle timeout in effect.
    #[must_use]
    pub fn effective_idle_timeout(&self, defaults: &SiteProcessDefaults) -> Duration {
        Duration::from_secs(u64::from(self.effective_idle_minutes(defaults)) * 60)
    }

    /// Whether tunnel and LAN traffic may start processes: the site override,
    /// else the global default.
    #[must_use]
    pub fn effective_wake_on_shared(&self, defaults: &SiteProcessDefaults) -> bool {
        self.wake_on_shared.unwrap_or(defaults.wake_on_shared)
    }

    fn on_request(&self) -> Vec<&SiteProcess> {
        self.processes
            .iter()
            .filter(|p| p.mode == ProcessMode::OnRequest)
            .collect()
    }
}

/// The user-tunable global defaults for site processes. `Default` gives the
/// built-in values. Field order is a wire contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct SiteProcessDefaults {
    /// Idle minutes before `on_request` processes stop.
    pub idle_minutes: u32,
    /// Seconds a non-navigation request is held during warm-up.
    pub hold_secs: u32,
    /// Seconds a failed warm-up shows its error before a retry.
    pub failure_cooldown_secs: u32,
    /// Seconds one `run` process may take.
    pub run_timeout_secs: u32,
    /// Seconds a `daemon` without a readiness check must stay alive.
    pub alive_secs: u32,
    /// Seconds between the stop signal and a group SIGKILL.
    pub stop_grace_secs: u32,
    /// Whether tunnel and LAN traffic may start processes.
    pub wake_on_shared: bool,
    /// MiB a process log may reach before it is rotated to `<name>.log.1`.
    pub log_max_mb: u32,
}

impl Default for SiteProcessDefaults {
    fn default() -> Self {
        Self {
            idle_minutes: DEFAULT_IDLE_MINUTES,
            hold_secs: DEFAULT_HOLD_SECS,
            failure_cooldown_secs: DEFAULT_FAILURE_COOLDOWN_SECS,
            run_timeout_secs: DEFAULT_RUN_TIMEOUT_SECS,
            alive_secs: DEFAULT_ALIVE_SECS,
            stop_grace_secs: DEFAULT_STOP_GRACE_SECS,
            wake_on_shared: DEFAULT_WAKE_ON_SHARED,
            log_max_mb: DEFAULT_LOG_MAX_MB,
        }
    }
}

impl SiteProcessDefaults {
    /// Rejects any numeric value of zero, naming the first offending field.
    pub fn validate(&self) -> Result<(), CoreError> {
        let numeric = [
            (SiteProcessDefaultField::IdleMinutes, self.idle_minutes),
            (SiteProcessDefaultField::HoldSecs, self.hold_secs),
            (
                SiteProcessDefaultField::FailureCooldownSecs,
                self.failure_cooldown_secs,
            ),
            (
                SiteProcessDefaultField::RunTimeoutSecs,
                self.run_timeout_secs,
            ),
            (SiteProcessDefaultField::AliveSecs, self.alive_secs),
            (SiteProcessDefaultField::StopGraceSecs, self.stop_grace_secs),
            (SiteProcessDefaultField::LogMaxMb, self.log_max_mb),
        ];
        match numeric.iter().find(|(_, value)| *value == 0) {
            Some((field, _)) => Err(CoreError::InvalidSiteProcess {
                input: field.as_str().to_owned(),
                reason: SiteProcessErrorReason::ZeroDefault,
            }),
            None => Ok(()),
        }
    }

    /// Restores one field to its built-in value.
    pub fn reset(&mut self, field: SiteProcessDefaultField) {
        let builtin = Self::default();
        match field {
            SiteProcessDefaultField::IdleMinutes => self.idle_minutes = builtin.idle_minutes,
            SiteProcessDefaultField::HoldSecs => self.hold_secs = builtin.hold_secs,
            SiteProcessDefaultField::FailureCooldownSecs => {
                self.failure_cooldown_secs = builtin.failure_cooldown_secs;
            }
            SiteProcessDefaultField::RunTimeoutSecs => {
                self.run_timeout_secs = builtin.run_timeout_secs;
            }
            SiteProcessDefaultField::AliveSecs => self.alive_secs = builtin.alive_secs,
            SiteProcessDefaultField::StopGraceSecs => {
                self.stop_grace_secs = builtin.stop_grace_secs;
            }
            SiteProcessDefaultField::WakeOnShared => self.wake_on_shared = builtin.wake_on_shared,
            SiteProcessDefaultField::LogMaxMb => self.log_max_mb = builtin.log_max_mb,
        }
    }

    /// Whether `field` currently holds its built-in value.
    #[must_use]
    pub fn is_builtin(&self, field: SiteProcessDefaultField) -> bool {
        let mut reset = *self;
        reset.reset(field);
        reset == *self
    }

    /// How long a non-navigation request is held during warm-up.
    #[must_use]
    pub fn hold(&self) -> Duration {
        secs(self.hold_secs)
    }

    /// How long a failed warm-up shows its error before a retry.
    #[must_use]
    pub fn failure_cooldown(&self) -> Duration {
        secs(self.failure_cooldown_secs)
    }

    /// How long one `run` process may take.
    #[must_use]
    pub fn run_timeout(&self) -> Duration {
        secs(self.run_timeout_secs)
    }

    /// How long a `daemon` without a readiness check must stay alive.
    #[must_use]
    pub fn alive(&self) -> Duration {
        secs(self.alive_secs)
    }

    /// The global stop grace.
    #[must_use]
    pub fn stop_grace(&self) -> Duration {
        secs(self.stop_grace_secs)
    }

    /// The log size limit, in bytes.
    #[must_use]
    pub fn log_max_bytes(&self) -> u64 {
        u64::from(self.log_max_mb).saturating_mul(1024 * 1024)
    }
}

/// Whether a process log of `len` bytes has outgrown `max_bytes` and should be
/// rotated. A log exactly at the limit is kept.
#[must_use]
pub fn should_rotate_log(len: u64, max_bytes: u64) -> bool {
    len > max_bytes
}

/// One field of [`SiteProcessDefaults`], used to reset it to its built-in
/// value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SiteProcessDefaultField {
    /// [`SiteProcessDefaults::idle_minutes`].
    IdleMinutes,
    /// [`SiteProcessDefaults::hold_secs`].
    HoldSecs,
    /// [`SiteProcessDefaults::failure_cooldown_secs`].
    FailureCooldownSecs,
    /// [`SiteProcessDefaults::run_timeout_secs`].
    RunTimeoutSecs,
    /// [`SiteProcessDefaults::alive_secs`].
    AliveSecs,
    /// [`SiteProcessDefaults::stop_grace_secs`].
    StopGraceSecs,
    /// [`SiteProcessDefaults::wake_on_shared`].
    WakeOnShared,
    /// [`SiteProcessDefaults::log_max_mb`].
    LogMaxMb,
}

impl SiteProcessDefaultField {
    /// Every field, in declaration order.
    pub const ALL: [Self; 8] = [
        Self::IdleMinutes,
        Self::HoldSecs,
        Self::FailureCooldownSecs,
        Self::RunTimeoutSecs,
        Self::AliveSecs,
        Self::StopGraceSecs,
        Self::WakeOnShared,
        Self::LogMaxMb,
    ];

    /// The config and wire spelling.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::IdleMinutes => "idle_minutes",
            Self::HoldSecs => "hold_secs",
            Self::FailureCooldownSecs => "failure_cooldown_secs",
            Self::RunTimeoutSecs => "run_timeout_secs",
            Self::AliveSecs => "alive_secs",
            Self::StopGraceSecs => "stop_grace_secs",
            Self::WakeOnShared => "wake_on_shared",
            Self::LogMaxMb => "log_max_mb",
        }
    }
}

impl FromStr for SiteProcessDefaultField {
    type Err = CoreError;

    /// Accepts the config spelling with `_` or `-` separators, in any case.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let normalized = s.trim().to_ascii_lowercase().replace('-', "_");
        Self::ALL
            .into_iter()
            .find(|field| field.as_str() == normalized)
            .ok_or_else(|| CoreError::InvalidSiteProcess {
                input: s.to_owned(),
                reason: SiteProcessErrorReason::UnknownDefaultField,
            })
    }
}

impl fmt::Display for SiteProcessDefaultField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Where a request came from, for the wake and failure-detail decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequestOrigin {
    /// A loopback peer on this machine.
    Local,
    /// Another device on the network (LAN mode).
    Lan,
    /// A tunnel provider's agent forwarding public traffic.
    Tunnel,
}

/// Request header names that mark a request as relayed by a proxy or tunnel
/// agent (matched case-insensitively). `ngrok-` prefixed headers are matched
/// separately by [`is_forwarding_header`].
pub const FORWARDING_HEADERS: [&str; 5] = [
    "forwarded",
    "x-forwarded-for",
    "x-forwarded-host",
    "x-real-ip",
    "cf-connecting-ip",
];

/// Whether `name` is a header a relaying proxy or tunnel agent adds: one of
/// [`FORWARDING_HEADERS`] or any `ngrok-` prefixed header, ignoring case.
#[must_use]
pub fn is_forwarding_header(name: &str) -> bool {
    FORWARDING_HEADERS
        .iter()
        .any(|h| name.eq_ignore_ascii_case(h))
        || name
            .get(..6)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("ngrok-"))
}

/// Whether any of `names` is a forwarding header (see [`is_forwarding_header`]).
#[must_use]
pub fn has_forwarding_header<'a, I>(names: I) -> bool
where
    I: IntoIterator<Item = &'a str>,
{
    names.into_iter().any(is_forwarding_header)
}

/// Classifies a request: anything through the tunnel listener, or carrying a
/// forwarding header (`forwarded`, see [`has_forwarding_header`]), is
/// `Tunnel`; a loopback peer (IPv4-mapped loopback included) is `Local`; and
/// anything else is `Lan`.
///
/// The forwarding check matters because a user-run tunnel agent (`ngrok http
/// 80`, `cloudflared --url localhost`) connects from loopback, so its public
/// visitors would otherwise be treated as local.
#[must_use]
pub fn request_origin(peer: IpAddr, via_tunnel: bool, forwarded: bool) -> RequestOrigin {
    if via_tunnel || forwarded {
        return RequestOrigin::Tunnel;
    }
    let loopback = match peer {
        IpAddr::V4(v4) => v4.is_loopback(),
        IpAddr::V6(v6) => {
            v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback())
        }
    };
    if loopback {
        RequestOrigin::Local
    } else {
        RequestOrigin::Lan
    }
}

/// Whether a request from `origin` may start processes. Local requests always
/// may; tunnel and LAN requests only when `wake_on_shared` is in effect.
#[must_use]
pub fn wake_allowed(origin: RequestOrigin, wake_on_shared: bool) -> bool {
    origin == RequestOrigin::Local || wake_on_shared
}

/// A site's warm-up phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SitePhase {
    /// No `on_request` process is running.
    Cold,
    /// A warm-up is in flight.
    WarmingUp,
    /// Every `on_request` process is ready.
    Ready,
    /// The last warm-up failed, or a process gave up after `Ready`.
    Failed,
    /// The `on_request` processes are being stopped. `rewarm` starts a new
    /// warm-up once they are gone.
    Stopping {
        /// Whether to warm up again after the stop completes.
        rewarm: bool,
    },
}

/// An input to [`site_transition`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteEvent {
    /// A request (or an explicit start) wants the site warm.
    Wake,
    /// The warm-up finished with every process ready.
    WarmupSucceeded,
    /// The warm-up failed.
    WarmupFailed,
    /// The idle timeout passed with no activity.
    IdleExpired,
    /// Stop the `on_request` set. `explicit` is a user's stop; otherwise it
    /// came from a reconcile, which re-warms a site that was warming up.
    Stop {
        /// Whether a user asked for the stop.
        explicit: bool,
    },
    /// Every `on_request` process group is gone.
    StopComplete,
    /// An `on_request` process gave up after the site was ready.
    ProcessGaveUp,
}

/// What the daemon must do after a [`site_transition`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteAction {
    /// Nothing.
    None,
    /// Spawn a warm-up.
    StartWarmup,
    /// Stop the `on_request` set (cancelling any warm-up first).
    StopProcesses,
}

/// The per-site phase machine.
///
/// A wake starts a warm-up from `Cold` or `Failed` and is absorbed while
/// warming up; while stopping it sets `rewarm`, so the warm-up starts once the
/// stop completes. A reconcile stop of a warming site sets `rewarm` too, while a
/// user's stop always clears it. Every other pair leaves the phase unchanged
/// with [`SiteAction::None`].
#[must_use]
pub fn site_transition(phase: SitePhase, event: SiteEvent) -> (SitePhase, SiteAction) {
    use SiteAction as A;
    use SiteEvent as E;
    use SitePhase as P;
    match (phase, event) {
        (P::Cold | P::Failed, E::Wake) | (P::Stopping { rewarm: true }, E::StopComplete) => {
            (P::WarmingUp, A::StartWarmup)
        }
        (P::WarmingUp, E::WarmupSucceeded) => (P::Ready, A::None),
        (P::WarmingUp, E::WarmupFailed) | (P::Ready, E::ProcessGaveUp) => (P::Failed, A::None),
        (P::WarmingUp, E::Stop { explicit }) => {
            (P::Stopping { rewarm: !explicit }, A::StopProcesses)
        }
        (P::Ready | P::Failed, E::IdleExpired | E::Stop { .. }) => {
            (P::Stopping { rewarm: false }, A::StopProcesses)
        }
        (P::Stopping { .. }, E::Wake) => (P::Stopping { rewarm: true }, A::None),
        (P::Stopping { .. }, E::Stop { explicit: true }) => {
            (P::Stopping { rewarm: false }, A::None)
        }
        (P::Stopping { rewarm: false }, E::StopComplete) => (P::Cold, A::None),
        _ => (phase, A::None),
    }
}

/// What the proxy does with a request for a site that has `on_request`
/// processes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    /// Serve normally.
    Pass,
    /// Answer with the self-refreshing loading page.
    Loading,
    /// Wait for the warm-up to settle, up to the hold time.
    Hold,
    /// Answer with the failure page.
    ShowFailure,
}

/// The request gate. Returns the gate and the event to apply to the site
/// (always [`SiteEvent::Wake`]) when the request should start or join a
/// warm-up. `navigation` is computed for GET and HEAD only, so a POST is
/// never [`Gate::Loading`]. When waking is not allowed, a site that is not
/// ready is passed straight through without starting anything.
#[must_use]
pub fn gate(
    phase: SitePhase,
    navigation: bool,
    wake_allowed: bool,
    failed_cooldown_over: bool,
) -> (Gate, Option<SiteEvent>) {
    let waiting = if navigation {
        Gate::Loading
    } else {
        Gate::Hold
    };
    match phase {
        SitePhase::Ready => (Gate::Pass, None),
        _ if !wake_allowed => (Gate::Pass, None),
        SitePhase::Failed if !failed_cooldown_over => (Gate::ShowFailure, None),
        SitePhase::WarmingUp => (waiting, None),
        SitePhase::Cold | SitePhase::Failed | SitePhase::Stopping { .. } => {
            (waiting, Some(SiteEvent::Wake))
        }
    }
}

/// Whether the idle timeout has passed: only a `Ready` or `Failed` site with
/// no open leases expires, once `idle_for` reaches `timeout`.
#[must_use]
pub fn idle_expired(
    phase: SitePhase,
    active_leases: u32,
    idle_for: Duration,
    timeout: Duration,
) -> bool {
    matches!(phase, SitePhase::Ready | SitePhase::Failed)
        && active_leases == 0
        && idle_for >= timeout
}

/// The next step of a `daemon` process's readiness check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadyCheck {
    /// The process is ready.
    Ready,
    /// Not ready yet; check again later.
    NotYet,
    /// Probe this loopback TCP port.
    ProbeTcp(u16),
    /// Probe this file, relative to the working directory.
    ProbeFile(String),
}

/// Decides the readiness step for a process that has been up for `elapsed`.
/// With no readiness check, a process that is still alive is ready once
/// `elapsed` reaches `alive_after` (the global `alive_secs`). A process that is
/// not alive is never ready.
#[must_use]
pub fn readiness_decision(
    readiness: Option<&Readiness>,
    elapsed: Duration,
    alive: bool,
    alive_after: Duration,
) -> ReadyCheck {
    if !alive {
        return ReadyCheck::NotYet;
    }
    match readiness {
        None if elapsed >= alive_after => ReadyCheck::Ready,
        Some(Readiness::Delay(s)) if elapsed >= secs(*s) => ReadyCheck::Ready,
        None | Some(Readiness::Delay(_)) => ReadyCheck::NotYet,
        Some(Readiness::Tcp(port)) => ReadyCheck::ProbeTcp(*port),
        Some(Readiness::File(path)) => ReadyCheck::ProbeFile(path.clone()),
    }
}

/// The work a config change implies for running processes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReconcilePlan {
    /// `(site, name)` of every process to stop if running: all of a vanished
    /// site's processes, and `always` or `manual` processes whose definition
    /// was removed or changed. `on_request` processes on surviving sites are
    /// stopped through [`Self::cool`] instead, as a whole set.
    pub stop: Vec<(String, String)>,
    /// `(site, name)` of every `always` process that is new or changed.
    pub start: Vec<(String, String)>,
    /// Sites whose `on_request` set was added to, removed from, reordered or
    /// changed; the daemon feeds each `Stop { explicit: false }`.
    pub cool: Vec<String>,
}

/// Diffs the applied definitions against the desired ones.
#[must_use]
pub fn plan_reconcile(
    current: &BTreeMap<String, SiteProcessSet>,
    desired: &BTreeMap<String, SiteProcessSet>,
) -> ReconcilePlan {
    let mut plan = ReconcilePlan::default();
    for (site, old) in current {
        let Some(new) = desired.get(site) else {
            plan.stop
                .extend(old.processes.iter().map(|p| (site.clone(), p.name.clone())));
            continue;
        };
        plan.stop.extend(changed(site, old, Some(new), |m| {
            m != ProcessMode::OnRequest
        }));
        if old.on_request() != new.on_request() {
            plan.cool.push(site.clone());
        }
    }
    for (site, new) in desired {
        plan.start
            .extend(changed(site, new, current.get(site), |m| {
                m == ProcessMode::Always
            }));
    }
    plan
}

/// `(site, name)` of each process in `set` whose mode passes `include` and
/// whose definition is absent or different in `other`.
fn changed<'a>(
    site: &'a str,
    set: &'a SiteProcessSet,
    other: Option<&'a SiteProcessSet>,
    include: fn(ProcessMode) -> bool,
) -> impl Iterator<Item = (String, String)> + 'a {
    set.processes
        .iter()
        .filter(move |p| include(p.mode) && other.and_then(|o| o.get(&p.name)) != Some(*p))
        .map(move |p| (site.to_owned(), p.name.clone()))
}

/// The marker that identifies a process group as Yerd's after a daemon
/// restart: `yerd-site-process:<site>/<name>:<boot_id>`. Characters outside
/// `[A-Za-z0-9._/:-]` are replaced with `_`, so the marker is always a single
/// plain shell word.
#[must_use]
pub fn process_marker(site: &str, name: &str, boot_id: &str) -> String {
    let raw = format!("yerd-site-process:{site}/{name}:{boot_id}");
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '/' | ':' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// A site's processes reordered to follow a project file's declaration order:
/// the processes named in `declared` first, in that order, then every other
/// process in its current order. Names in `declared` the site lacks are
/// skipped. `run` processes run in list order, so applying a project file must
/// keep the file's order rather than append its new entries.
#[must_use]
pub fn in_declared_order(current: &[SiteProcess], declared: &[&str]) -> Vec<SiteProcess> {
    let mut ordered: Vec<SiteProcess> = declared
        .iter()
        .filter_map(|name| current.iter().find(|p| p.name() == *name))
        .cloned()
        .collect();
    ordered.extend(
        current
            .iter()
            .filter(|p| !declared.contains(&p.name()))
            .cloned(),
    );
    ordered
}

/// The script the outer shell runs to launch a process.
///
/// The outer shell (the user's login shell, or `/bin/sh`) only captures the
/// login environment. It then changes back to [`LAUNCH_CWD_ENV`], since a
/// profile may `cd` elsewhere, and the user's command, read from
/// [`LAUNCH_COMMAND_ENV`], runs under a plain `/bin/sh -c`, which reads no rc
/// file, with [`LAUNCH_SHIM_ENV`] re-prepended to `PATH` after the profile
/// ran and [`LAUNCH_PATH_APPEND_ENV`] appended, so a tool on the login `PATH`
/// wins over the appended one. The command does not run at all if that directory is gone. The
/// leading `true <marker>` keeps the marker in the outer shell's argv, and the
/// trailing `exit` stops bash, zsh and fish from exec-replacing that shell, so
/// the group leader keeps the marker for the process's whole life. Only syntax
/// shared by bash, zsh, fish 3+ and POSIX sh is used.
#[must_use]
pub fn launch_script(marker: &str) -> String {
    format!(
        "true {marker}; cd \"${LAUNCH_CWD_ENV}\" && env PATH=\"${LAUNCH_SHIM_ENV}:$PATH:${LAUNCH_PATH_APPEND_ENV}\" /bin/sh -c \"${LAUNCH_COMMAND_ENV}\"; exit"
    )
}

/// How long `process` may take to become ready once spawned.
///
/// A `delay` readiness gets its delay plus [`MIN_READY_WINDOW`]; a managed
/// Laravel Rust or Laravel Go server (see
/// [`managed_server_of`](crate::laravel_app::managed_server_of)) gets
/// [`COLD_BUILD_READY_WINDOW`](crate::laravel_app::COLD_BUILD_READY_WINDOW)
/// for a cold build; anything else gets `alive` plus
/// [`MIN_READY_WINDOW`].
#[must_use]
pub fn ready_window(process: &SiteProcess, alive: Duration) -> Duration {
    if let Some(Readiness::Delay(s)) = process.readiness() {
        secs(*s) + MIN_READY_WINDOW
    } else if crate::laravel_app::managed_server_of(process).is_some() {
        crate::laravel_app::COLD_BUILD_READY_WINDOW
    } else {
        alive + MIN_READY_WINDOW
    }
}

fn secs(value: u32) -> Duration {
    Duration::from_secs(u64::from(value))
}

pub(crate) fn validate_name(name: &str) -> Result<(), CoreError> {
    let mut chars = name.chars();
    let first_ok = chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    let rest_ok =
        chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
    if first_ok && rest_ok && name.len() <= MAX_NAME_LEN {
        Ok(())
    } else {
        Err(CoreError::InvalidSiteProcess {
            input: name.to_owned(),
            reason: SiteProcessErrorReason::InvalidName,
        })
    }
}

fn is_clean_relative(path: &str) -> bool {
    !path.trim().is_empty()
        && !path.chars().any(is_hidden_char)
        && is_safe_relative(Path::new(path))
}

/// Control characters (tab included) and the Unicode format (Cf) characters,
/// which render invisibly or reorder text (bidi controls, zero-width marks,
/// the byte-order mark), so a confirmation screen could not show them.
fn is_hidden_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{0600}'..='\u{0605}'
                | '\u{061C}'
                | '\u{06DD}'
                | '\u{070F}'
                | '\u{08E2}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{206F}'
                | '\u{FEFF}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{110BD}'
                | '\u{110CD}'
                | '\u{13430}'..='\u{1343F}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0001}'
                | '\u{E0020}'..='\u{E007F}'
        )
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
    use std::net::{Ipv4Addr, Ipv6Addr};

    fn daemon(name: &str, command: &str, mode: ProcessMode) -> SiteProcess {
        SiteProcess::new(
            name,
            command,
            None,
            ProcessKind::Daemon,
            mode,
            None,
            StopSignal::Term,
            None,
        )
        .unwrap()
    }

    #[test]
    fn in_declared_order_puts_the_file_first_and_keeps_the_rest() {
        let names = |ps: &[SiteProcess]| ps.iter().map(|p| p.name().to_owned()).collect::<Vec<_>>();
        let current: Vec<SiteProcess> = ["seed", "local", "migrate", "vite"]
            .iter()
            .map(|n| daemon(n, "x", ProcessMode::OnRequest))
            .collect();
        let cases: [(&[&str], &[&str]); 5] = [
            (&[], &["seed", "local", "migrate", "vite"]),
            (&["migrate", "seed"], &["migrate", "seed", "local", "vite"]),
            (
                &["seed", "local", "migrate", "vite"],
                &["seed", "local", "migrate", "vite"],
            ),
            (
                &["vite", "gone", "seed"],
                &["vite", "seed", "local", "migrate"],
            ),
            (
                &["migrate", "vite", "seed"],
                &["migrate", "vite", "seed", "local"],
            ),
        ];
        for (declared, want) in cases {
            assert_eq!(
                names(&in_declared_order(&current, declared)),
                want,
                "{declared:?}"
            );
        }
    }

    fn set(processes: Vec<SiteProcess>) -> SiteProcessSet {
        SiteProcessSet::new(None, None, processes).unwrap()
    }

    fn reason(result: Result<SiteProcess, CoreError>) -> Option<SiteProcessErrorReason> {
        match result {
            Ok(_) => None,
            Err(CoreError::InvalidSiteProcess { reason, .. }) => Some(reason),
            Err(other) => panic!("unexpected error {other:?}"),
        }
    }

    #[test]
    fn process_name_rules() {
        let long = "a".repeat(MAX_NAME_LEN);
        let too_long = "a".repeat(MAX_NAME_LEN + 1);
        let cases: [(&str, bool); 12] = [
            ("vite", true),
            ("0queue", true),
            ("horizon_worker-2", true),
            (long.as_str(), true),
            (too_long.as_str(), false),
            ("", false),
            ("-vite", false),
            ("_vite", false),
            ("Vite", false),
            ("vi te", false),
            ("vite.dev", false),
            ("vite/dev", false),
        ];
        for (name, ok) in cases {
            let got = reason(SiteProcess::new(
                name,
                "npm run dev",
                None,
                ProcessKind::Daemon,
                ProcessMode::OnRequest,
                None,
                StopSignal::Term,
                None,
            ));
            let want = if ok {
                None
            } else {
                Some(SiteProcessErrorReason::InvalidName)
            };
            assert_eq!(got, want, "name {name:?}");
        }
    }

    #[test]
    fn command_and_cwd_rules() {
        use SiteProcessErrorReason as R;
        let cases: [(&str, Option<&str>, Option<R>); 22] = [
            ("npm run dev", None, None),
            ("npm run dev", Some("frontend"), None),
            ("npm run dev", Some("./apps/web"), None),
            ("echo \"héllo\" | cat", None, None),
            ("", None, Some(R::EmptyCommand)),
            ("   ", None, Some(R::EmptyCommand)),
            ("npm\trun dev", None, Some(R::CommandHiddenCharacter)),
            ("npm run dev\n", None, Some(R::CommandHiddenCharacter)),
            ("rm -rf \u{202E}fdp.", None, Some(R::CommandHiddenCharacter)),
            ("echo \u{2066}x", None, Some(R::CommandHiddenCharacter)),
            ("echo a\u{200B}b", None, Some(R::CommandHiddenCharacter)),
            ("\u{FEFF}npm run dev", None, Some(R::CommandHiddenCharacter)),
            ("echo \u{0007}", None, Some(R::CommandHiddenCharacter)),
            ("npm run dev", Some(""), Some(R::InvalidCwd)),
            ("npm run dev", Some("/abs"), Some(R::InvalidCwd)),
            ("npm run dev", Some("../up"), Some(R::InvalidCwd)),
            ("npm run dev", Some("a/../../b"), Some(R::InvalidCwd)),
            ("npm run dev", Some("fr\tontend"), Some(R::InvalidCwd)),
            ("npm run dev", Some("front\u{202E}end"), Some(R::InvalidCwd)),
            ("npm run dev", Some("front\u{2066}end"), Some(R::InvalidCwd)),
            ("npm run dev", Some("front\u{200B}end"), Some(R::InvalidCwd)),
            ("npm run dev", Some("\u{FEFF}frontend"), Some(R::InvalidCwd)),
        ];
        for (command, cwd, want) in cases {
            let got = reason(SiteProcess::new(
                "web",
                command,
                cwd,
                ProcessKind::Daemon,
                ProcessMode::OnRequest,
                None,
                StopSignal::Term,
                None,
            ));
            assert_eq!(got, want, "command {command:?} cwd {cwd:?}");
        }
    }

    #[test]
    fn readiness_and_grace_rules() {
        use SiteProcessErrorReason as R;
        type Row = (ProcessKind, Option<Readiness>, Option<u32>, Option<R>);
        let cases: [Row; 12] = [
            (ProcessKind::Daemon, None, None, None),
            (ProcessKind::Daemon, Some(Readiness::Tcp(5173)), None, None),
            (
                ProcessKind::Daemon,
                Some(Readiness::File("storage/ready".into())),
                None,
                None,
            ),
            (
                ProcessKind::Daemon,
                Some(Readiness::Delay(5)),
                Some(30),
                None,
            ),
            (ProcessKind::Run, None, None, None),
            (
                ProcessKind::Run,
                Some(Readiness::Delay(5)),
                None,
                Some(R::ReadinessOnRun),
            ),
            (
                ProcessKind::Daemon,
                Some(Readiness::Tcp(0)),
                None,
                Some(R::ZeroPort),
            ),
            (
                ProcessKind::Daemon,
                Some(Readiness::Delay(0)),
                None,
                Some(R::ZeroDelay),
            ),
            (
                ProcessKind::Daemon,
                Some(Readiness::File(String::new())),
                None,
                Some(R::InvalidReadyFile),
            ),
            (
                ProcessKind::Daemon,
                Some(Readiness::File("/tmp/x".into())),
                None,
                Some(R::InvalidReadyFile),
            ),
            (
                ProcessKind::Daemon,
                Some(Readiness::File("../x".into())),
                None,
                Some(R::InvalidReadyFile),
            ),
            (ProcessKind::Daemon, None, Some(0), Some(R::ZeroStopGrace)),
        ];
        for (kind, readiness, grace, want) in cases {
            let label = format!("{kind:?} {readiness:?} {grace:?}");
            let got = reason(SiteProcess::new(
                "web",
                "npm run dev",
                None,
                kind,
                ProcessMode::OnRequest,
                readiness,
                StopSignal::Term,
                grace,
            ));
            assert_eq!(got, want, "{label}");
        }
    }

    #[test]
    fn site_process_getters_round_trip_inputs() {
        let p = SiteProcess::new(
            "vite",
            "npm run dev",
            Some("frontend"),
            ProcessKind::Daemon,
            ProcessMode::Always,
            Some(Readiness::Tcp(5173)),
            StopSignal::Int,
            Some(20),
        )
        .unwrap();
        assert_eq!(p.name(), "vite");
        assert_eq!(p.command(), "npm run dev");
        assert_eq!(p.cwd(), Some("frontend"));
        assert_eq!(p.kind(), ProcessKind::Daemon);
        assert_eq!(p.mode(), ProcessMode::Always);
        assert_eq!(p.readiness(), Some(&Readiness::Tcp(5173)));
        assert_eq!(p.stop_signal(), StopSignal::Int);
        assert_eq!(p.stop_grace_secs(), Some(20));
    }

    #[test]
    fn set_rejects_duplicates_and_zero_idle() {
        let dup = SiteProcessSet::new(
            None,
            None,
            vec![
                daemon("web", "a", ProcessMode::OnRequest),
                daemon("web", "b", ProcessMode::Always),
            ],
        );
        assert!(matches!(
            dup,
            Err(CoreError::InvalidSiteProcess {
                reason: SiteProcessErrorReason::DuplicateName,
                ..
            })
        ));
        let zero = SiteProcessSet::new(Some(0), None, vec![]);
        assert!(matches!(
            zero,
            Err(CoreError::InvalidSiteProcess {
                reason: SiteProcessErrorReason::ZeroIdleTimeout,
                ..
            })
        ));
        assert!(SiteProcessSet::new(Some(1), Some(false), vec![]).is_ok());
    }

    #[test]
    fn set_helpers() {
        let empty = SiteProcessSet::default();
        assert!(empty.is_empty());
        assert!(!empty.has_on_request());
        let only_override = SiteProcessSet::new(Some(5), None, vec![]).unwrap();
        assert!(!only_override.is_empty());
        let always = set(vec![daemon("queue", "q", ProcessMode::Always)]);
        assert!(!always.has_on_request());
        let mixed = set(vec![
            daemon("queue", "q", ProcessMode::Always),
            daemon("web", "w", ProcessMode::OnRequest),
        ]);
        assert!(mixed.has_on_request());
        assert_eq!(mixed.get("web").map(SiteProcess::command), Some("w"));
        assert!(mixed.get("nope").is_none());
    }

    #[test]
    fn effective_values_override_wins_else_global_default() {
        let custom = SiteProcessDefaults {
            idle_minutes: 30,
            stop_grace_secs: 4,
            wake_on_shared: false,
            ..SiteProcessDefaults::default()
        };
        let p_override = SiteProcess::new(
            "web",
            "x",
            None,
            ProcessKind::Daemon,
            ProcessMode::OnRequest,
            None,
            StopSignal::Term,
            Some(25),
        )
        .unwrap();
        let p_default = daemon("web", "x", ProcessMode::OnRequest);
        let with = SiteProcessSet::new(Some(2), Some(true), vec![]).unwrap();
        let without = SiteProcessSet::default();
        let server = || crate::laravel_rust::server_process(8100).unwrap();
        let rust = SiteProcessSet::new(None, None, vec![server()]).unwrap();
        let rust_override = SiteProcessSet::new(Some(5), None, vec![server()]).unwrap();
        let go = SiteProcessSet::new(
            None,
            None,
            vec![
                crate::laravel_app::server_process(crate::laravel_app::AppFramework::Go, 8100)
                    .unwrap(),
            ],
        )
        .unwrap();
        let long = SiteProcessDefaults {
            idle_minutes: 45,
            ..SiteProcessDefaults::default()
        };
        let cases: [(&str, u64, u64); 10] = [
            (
                "laravel rust server raises the default idle",
                u64::from(rust.effective_idle_minutes(&SiteProcessDefaults::default())),
                u64::from(crate::laravel_rust::MIN_IDLE_MINUTES),
            ),
            (
                "laravel go server raises the default idle",
                u64::from(go.effective_idle_minutes(&SiteProcessDefaults::default())),
                u64::from(crate::laravel_app::MIN_IDLE_MINUTES),
            ),
            (
                "a longer global default still wins for laravel rust",
                u64::from(rust.effective_idle_minutes(&long)),
                45,
            ),
            (
                "a site override wins for laravel rust",
                u64::from(rust_override.effective_idle_minutes(&long)),
                5,
            ),
            (
                "override idle",
                with.effective_idle_timeout(&custom).as_secs(),
                120,
            ),
            (
                "default idle",
                without.effective_idle_timeout(&custom).as_secs(),
                1800,
            ),
            (
                "builtin idle",
                u64::from(without.effective_idle_minutes(&SiteProcessDefaults::default())),
                u64::from(DEFAULT_IDLE_MINUTES),
            ),
            (
                "override grace",
                p_override.effective_stop_grace(&custom).as_secs(),
                25,
            ),
            (
                "default grace",
                p_default.effective_stop_grace(&custom).as_secs(),
                4,
            ),
            (
                "builtin grace",
                p_default
                    .effective_stop_grace(&SiteProcessDefaults::default())
                    .as_secs(),
                u64::from(DEFAULT_STOP_GRACE_SECS),
            ),
        ];
        for (label, got, want) in cases {
            assert_eq!(got, want, "{label}");
        }
        assert!(with.effective_wake_on_shared(&custom));
        assert!(!without.effective_wake_on_shared(&custom));
        assert!(without.effective_wake_on_shared(&SiteProcessDefaults::default()));
    }

    #[test]
    fn builtin_defaults_match_constants() {
        let d = SiteProcessDefaults::default();
        assert_eq!(d.idle_minutes, 15);
        assert_eq!(d.hold(), Duration::from_secs(30));
        assert_eq!(d.failure_cooldown(), Duration::from_secs(10));
        assert_eq!(d.run_timeout(), Duration::from_secs(600));
        assert_eq!(d.alive(), Duration::from_secs(3));
        assert_eq!(d.stop_grace(), Duration::from_secs(10));
        assert!(d.wake_on_shared);
        assert_eq!(d.log_max_mb, 10);
        assert_eq!(d.log_max_bytes(), 10 * 1024 * 1024);
        assert!(d.validate().is_ok());
    }

    #[test]
    fn defaults_validate_rejects_each_zero_field() {
        type Zero = fn(&mut SiteProcessDefaults);
        let cases: [(Zero, &str); 7] = [
            (|d| d.idle_minutes = 0, "idle_minutes"),
            (|d| d.hold_secs = 0, "hold_secs"),
            (|d| d.failure_cooldown_secs = 0, "failure_cooldown_secs"),
            (|d| d.run_timeout_secs = 0, "run_timeout_secs"),
            (|d| d.alive_secs = 0, "alive_secs"),
            (|d| d.stop_grace_secs = 0, "stop_grace_secs"),
            (|d| d.log_max_mb = 0, "log_max_mb"),
        ];
        for (zero, field) in cases {
            let mut d = SiteProcessDefaults::default();
            zero(&mut d);
            assert_eq!(
                d.validate(),
                Err(CoreError::InvalidSiteProcess {
                    input: field.to_owned(),
                    reason: SiteProcessErrorReason::ZeroDefault,
                }),
                "{field}"
            );
        }
    }

    #[test]
    fn defaults_reset_and_is_builtin() {
        let mut d = SiteProcessDefaults {
            idle_minutes: 1,
            hold_secs: 2,
            failure_cooldown_secs: 3,
            run_timeout_secs: 4,
            alive_secs: 5,
            stop_grace_secs: 6,
            wake_on_shared: false,
            log_max_mb: 7,
        };
        for field in SiteProcessDefaultField::ALL {
            assert!(!d.is_builtin(field), "{field}");
            d.reset(field);
            assert!(d.is_builtin(field), "{field}");
        }
        assert_eq!(d, SiteProcessDefaults::default());
    }

    #[test]
    fn should_rotate_log_only_past_the_limit() {
        let mib = 1024 * 1024;
        let cases = [
            ("empty", 0, mib, false),
            ("under", mib - 1, mib, false),
            ("at limit", mib, mib, false),
            ("one over", mib + 1, mib, true),
            ("far over", 50 * mib, mib, true),
            ("saturated limit", u64::MAX, u64::MAX, false),
        ];
        for (label, len, max, want) in cases {
            assert_eq!(should_rotate_log(len, max), want, "{label}");
        }
    }

    #[test]
    fn log_max_bytes_scales_mib() {
        let cases = [(1, 1024 * 1024), (10, 10 * 1024 * 1024)];
        for (mb, want) in cases {
            let d = SiteProcessDefaults {
                log_max_mb: mb,
                ..SiteProcessDefaults::default()
            };
            assert_eq!(d.log_max_bytes(), want, "{mb}");
        }
        let huge = SiteProcessDefaults {
            log_max_mb: u32::MAX,
            ..SiteProcessDefaults::default()
        };
        assert_eq!(huge.log_max_bytes(), u64::from(u32::MAX) * 1024 * 1024);
    }

    #[test]
    fn default_field_from_str() {
        let cases = [
            ("idle_minutes", Some(SiteProcessDefaultField::IdleMinutes)),
            ("idle-minutes", Some(SiteProcessDefaultField::IdleMinutes)),
            ("HOLD-SECS", Some(SiteProcessDefaultField::HoldSecs)),
            (
                "failure-cooldown-secs",
                Some(SiteProcessDefaultField::FailureCooldownSecs),
            ),
            (
                "run_timeout_secs",
                Some(SiteProcessDefaultField::RunTimeoutSecs),
            ),
            ("alive-secs", Some(SiteProcessDefaultField::AliveSecs)),
            (
                "stop-grace-secs",
                Some(SiteProcessDefaultField::StopGraceSecs),
            ),
            (
                "wake-on-shared",
                Some(SiteProcessDefaultField::WakeOnShared),
            ),
            ("log-max-mb", Some(SiteProcessDefaultField::LogMaxMb)),
            ("LOG_MAX_MB", Some(SiteProcessDefaultField::LogMaxMb)),
            ("idle", None),
            ("", None),
        ];
        for (input, want) in cases {
            assert_eq!(
                input.parse::<SiteProcessDefaultField>().ok(),
                want,
                "{input}"
            );
        }
    }

    #[test]
    fn stop_signal_from_str() {
        let cases = [
            ("TERM", Some(StopSignal::Term)),
            ("SIGTERM", Some(StopSignal::Term)),
            ("term", Some(StopSignal::Term)),
            ("INT", Some(StopSignal::Int)),
            ("sigint", Some(StopSignal::Int)),
            ("int", Some(StopSignal::Int)),
            ("QUIT", Some(StopSignal::Quit)),
            ("SIGQUIT", Some(StopSignal::Quit)),
            ("quit", Some(StopSignal::Quit)),
            ("KILL", None),
            ("SIG", None),
            ("", None),
        ];
        for (input, want) in cases {
            assert_eq!(input.parse::<StopSignal>().ok(), want, "{input}");
        }
        assert!(matches!(
            "HUP".parse::<StopSignal>(),
            Err(CoreError::InvalidSiteProcess {
                reason: SiteProcessErrorReason::UnknownStopSignal,
                ..
            })
        ));
    }

    #[test]
    fn enum_spellings_match_serde() {
        for kind in [ProcessKind::Run, ProcessKind::Daemon] {
            assert_eq!(
                serde_json::to_string(&kind).unwrap(),
                format!("\"{}\"", kind.as_str())
            );
        }
        for mode in [
            ProcessMode::OnRequest,
            ProcessMode::Always,
            ProcessMode::Manual,
        ] {
            assert_eq!(
                serde_json::to_string(&mode).unwrap(),
                format!("\"{}\"", mode.as_str())
            );
        }
        for signal in [StopSignal::Term, StopSignal::Int, StopSignal::Quit] {
            assert_eq!(
                serde_json::to_string(&signal).unwrap(),
                format!("\"{}\"", signal.as_str())
            );
        }
        for field in SiteProcessDefaultField::ALL {
            assert_eq!(
                serde_json::to_string(&field).unwrap(),
                format!("\"{}\"", field.as_str())
            );
        }
    }

    #[test]
    fn request_origin_table() {
        let mapped_loopback = IpAddr::V6(Ipv4Addr::LOCALHOST.to_ipv6_mapped());
        let mapped_lan = IpAddr::V6(Ipv4Addr::new(192, 168, 1, 5).to_ipv6_mapped());
        let lo = IpAddr::V4(Ipv4Addr::LOCALHOST);
        let lan = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1));
        let cases = [
            (lo, false, false, RequestOrigin::Local),
            (
                IpAddr::V4(Ipv4Addr::new(127, 0, 0, 2)),
                false,
                false,
                RequestOrigin::Local,
            ),
            (
                IpAddr::V6(Ipv6Addr::LOCALHOST),
                false,
                false,
                RequestOrigin::Local,
            ),
            (mapped_loopback, false, false, RequestOrigin::Local),
            (mapped_lan, false, false, RequestOrigin::Lan),
            (
                IpAddr::V4(Ipv4Addr::new(192, 168, 1, 5)),
                false,
                false,
                RequestOrigin::Lan,
            ),
            (lan, false, false, RequestOrigin::Lan),
            (lo, true, false, RequestOrigin::Tunnel),
            (lan, true, false, RequestOrigin::Tunnel),
            (lo, false, true, RequestOrigin::Tunnel),
            (mapped_loopback, false, true, RequestOrigin::Tunnel),
            (
                IpAddr::V6(Ipv6Addr::LOCALHOST),
                false,
                true,
                RequestOrigin::Tunnel,
            ),
            (lan, false, true, RequestOrigin::Tunnel),
            (lo, true, true, RequestOrigin::Tunnel),
        ];
        for (peer, via_tunnel, forwarded, want) in cases {
            assert_eq!(
                request_origin(peer, via_tunnel, forwarded),
                want,
                "{peer} {via_tunnel} {forwarded}"
            );
        }
    }

    #[test]
    fn forwarding_header_table() {
        let cases = [
            ("forwarded", true),
            ("Forwarded", true),
            ("x-forwarded-for", true),
            ("X-Forwarded-For", true),
            ("x-forwarded-host", true),
            ("X-Real-IP", true),
            ("cf-connecting-ip", true),
            ("CF-Connecting-IP", true),
            ("ngrok-skip-browser-warning", true),
            ("Ngrok-Trace-Id", true),
            ("ngrok-", true),
            ("ngrok", false),
            ("x-forwarded-proto", false),
            ("x-forwarded", false),
            ("host", false),
            ("accept", false),
            ("", false),
            ("cf-ray", false),
        ];
        for (name, want) in cases {
            assert_eq!(is_forwarding_header(name), want, "{name:?}");
        }
    }

    #[test]
    fn has_forwarding_header_table() {
        let cases: [(&[&str], bool); 4] = [
            (&[], false),
            (&["host", "accept"], false),
            (&["host", "X-Forwarded-For"], true),
            (&["ngrok-skip-browser-warning"], true),
        ];
        for (names, want) in cases {
            assert_eq!(
                has_forwarding_header(names.iter().copied()),
                want,
                "{names:?}"
            );
        }
    }

    #[test]
    fn wake_allowed_table() {
        let cases = [
            (RequestOrigin::Local, false, true),
            (RequestOrigin::Local, true, true),
            (RequestOrigin::Lan, true, true),
            (RequestOrigin::Lan, false, false),
            (RequestOrigin::Tunnel, true, true),
            (RequestOrigin::Tunnel, false, false),
        ];
        for (origin, wake_on_shared, want) in cases {
            assert_eq!(
                wake_allowed(origin, wake_on_shared),
                want,
                "{origin:?} {wake_on_shared}"
            );
        }
    }

    #[test]
    fn site_transition_table() {
        use SiteAction as A;
        use SiteEvent as E;
        use SitePhase as P;
        let stop_t = E::Stop { explicit: true };
        let stop_f = E::Stop { explicit: false };
        let st = |rewarm| P::Stopping { rewarm };
        let cases = [
            (P::Cold, E::Wake, P::WarmingUp, A::StartWarmup),
            (P::WarmingUp, E::Wake, P::WarmingUp, A::None),
            (P::WarmingUp, E::WarmupSucceeded, P::Ready, A::None),
            (P::WarmingUp, E::WarmupFailed, P::Failed, A::None),
            (P::WarmingUp, stop_t, st(false), A::StopProcesses),
            (P::WarmingUp, stop_f, st(true), A::StopProcesses),
            (P::WarmingUp, E::IdleExpired, P::WarmingUp, A::None),
            (P::Ready, E::IdleExpired, st(false), A::StopProcesses),
            (P::Ready, stop_t, st(false), A::StopProcesses),
            (P::Ready, stop_f, st(false), A::StopProcesses),
            (P::Ready, E::ProcessGaveUp, P::Failed, A::None),
            (P::Ready, E::Wake, P::Ready, A::None),
            (P::Failed, E::Wake, P::WarmingUp, A::StartWarmup),
            (P::Failed, E::IdleExpired, st(false), A::StopProcesses),
            (P::Failed, stop_t, st(false), A::StopProcesses),
            (P::Failed, stop_f, st(false), A::StopProcesses),
            (st(false), E::Wake, st(true), A::None),
            (st(true), E::Wake, st(true), A::None),
            (st(true), stop_t, st(false), A::None),
            (st(false), stop_t, st(false), A::None),
            (st(true), stop_f, st(true), A::None),
            (st(false), stop_f, st(false), A::None),
            (st(false), E::StopComplete, P::Cold, A::None),
            (st(true), E::StopComplete, P::WarmingUp, A::StartWarmup),
            (P::Cold, stop_t, P::Cold, A::None),
            (P::Cold, E::StopComplete, P::Cold, A::None),
            (P::Cold, E::IdleExpired, P::Cold, A::None),
            (P::Cold, E::WarmupSucceeded, P::Cold, A::None),
        ];
        for (phase, event, want_phase, want_action) in cases {
            assert_eq!(
                site_transition(phase, event),
                (want_phase, want_action),
                "{phase:?} + {event:?}"
            );
        }
    }

    #[test]
    fn gate_table() {
        use Gate as G;
        use SitePhase as P;
        let wake = Some(SiteEvent::Wake);
        let st = P::Stopping { rewarm: false };
        let cases = [
            (P::Ready, true, true, false, G::Pass, None),
            (P::Ready, false, false, false, G::Pass, None),
            (P::Cold, true, true, false, G::Loading, wake),
            (P::Cold, false, true, false, G::Hold, wake),
            (P::WarmingUp, true, true, false, G::Loading, None),
            (P::WarmingUp, false, true, false, G::Hold, None),
            (st, true, true, false, G::Loading, wake),
            (st, false, true, false, G::Hold, wake),
            (P::Failed, true, true, false, G::ShowFailure, None),
            (P::Failed, false, true, false, G::ShowFailure, None),
            (P::Failed, true, true, true, G::Loading, wake),
            (P::Failed, false, true, true, G::Hold, wake),
            (P::Cold, true, false, false, G::Pass, None),
            (P::Cold, false, false, false, G::Pass, None),
            (P::WarmingUp, false, false, false, G::Pass, None),
            (P::Failed, true, false, false, G::Pass, None),
            (P::Failed, true, false, true, G::Pass, None),
            (st, false, false, false, G::Pass, None),
        ];
        for (phase, navigation, wake_ok, cooled, want_gate, want_event) in cases {
            assert_eq!(
                gate(phase, navigation, wake_ok, cooled),
                (want_gate, want_event),
                "{phase:?} nav={navigation} wake={wake_ok} cooled={cooled}"
            );
        }
    }

    #[test]
    fn idle_expired_boundaries() {
        let t = Duration::from_secs(900);
        let just_under = Duration::from_secs(899);
        let cases = [
            (SitePhase::Ready, 0, t, true),
            (SitePhase::Ready, 0, just_under, false),
            (SitePhase::Ready, 0, Duration::from_secs(5000), true),
            (SitePhase::Ready, 1, Duration::from_secs(5000), false),
            (SitePhase::Failed, 0, t, true),
            (SitePhase::Failed, 2, t, false),
            (SitePhase::Cold, 0, t, false),
            (SitePhase::WarmingUp, 0, t, false),
            (SitePhase::Stopping { rewarm: false }, 0, t, false),
        ];
        for (phase, leases, idle_for, want) in cases {
            assert_eq!(
                idle_expired(phase, leases, idle_for, t),
                want,
                "{phase:?} leases={leases} idle={idle_for:?}"
            );
        }
    }

    #[test]
    fn readiness_decision_table() {
        let s = Duration::from_secs;
        let alive_after = s(3);
        let tcp = Readiness::Tcp(5173);
        let file = Readiness::File("ready".into());
        let delay = Readiness::Delay(5);
        let cases = [
            (None, s(0), true, ReadyCheck::NotYet),
            (None, s(2), true, ReadyCheck::NotYet),
            (None, s(3), true, ReadyCheck::Ready),
            (None, s(9), false, ReadyCheck::NotYet),
            (Some(&delay), s(4), true, ReadyCheck::NotYet),
            (Some(&delay), s(5), true, ReadyCheck::Ready),
            (Some(&delay), s(5), false, ReadyCheck::NotYet),
            (Some(&tcp), s(0), true, ReadyCheck::ProbeTcp(5173)),
            (Some(&tcp), s(0), false, ReadyCheck::NotYet),
            (
                Some(&file),
                s(1),
                true,
                ReadyCheck::ProbeFile("ready".into()),
            ),
        ];
        for (readiness, elapsed, alive, want) in cases {
            assert_eq!(
                readiness_decision(readiness, elapsed, alive, alive_after),
                want,
                "{readiness:?} {elapsed:?} alive={alive}"
            );
        }
        assert_eq!(
            readiness_decision(None, s(3), true, s(10)),
            ReadyCheck::NotYet,
            "global alive_secs is an input"
        );
    }

    type Sites = BTreeMap<String, SiteProcessSet>;

    fn sites(entries: Vec<(&str, SiteProcessSet)>) -> BTreeMap<String, SiteProcessSet> {
        entries
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect()
    }

    fn pair(site: &str, name: &str) -> (String, String) {
        (site.to_owned(), name.to_owned())
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn plan_reconcile_cases() {
        let web = daemon("web", "npm run dev", ProcessMode::OnRequest);
        let web2 = daemon("web", "npm run serve", ProcessMode::OnRequest);
        let q = daemon("queue", "php artisan queue:work", ProcessMode::Always);
        let q2 = daemon("queue", "php artisan horizon", ProcessMode::Always);
        let m = daemon("tail", "tail -f log", ProcessMode::Manual);
        let m2 = daemon("tail", "tail -F log", ProcessMode::Manual);
        let h = daemon("hot", "x", ProcessMode::OnRequest);
        let empty: BTreeMap<String, SiteProcessSet> = BTreeMap::new();

        let cases: Vec<(&str, Sites, Sites, ReconcilePlan)> = vec![
            (
                "first reconcile starts always only",
                empty.clone(),
                sites(vec![("app", set(vec![web.clone(), q.clone(), m.clone()]))]),
                ReconcilePlan {
                    start: vec![pair("app", "queue")],
                    ..ReconcilePlan::default()
                },
            ),
            (
                "no-op",
                sites(vec![("app", set(vec![web.clone(), q.clone()]))]),
                sites(vec![("app", set(vec![web.clone(), q.clone()]))]),
                ReconcilePlan::default(),
            ),
            (
                "settings-only change is a no-op",
                sites(vec![("app", set(vec![web.clone()]))]),
                sites(vec![(
                    "app",
                    SiteProcessSet::new(Some(3), Some(false), vec![web.clone()]).unwrap(),
                )]),
                ReconcilePlan::default(),
            ),
            (
                "site vanished stops everything",
                sites(vec![("app", set(vec![web.clone(), q.clone()]))]),
                empty.clone(),
                ReconcilePlan {
                    stop: vec![pair("app", "web"), pair("app", "queue")],
                    ..ReconcilePlan::default()
                },
            ),
            (
                "always changed restarts it",
                sites(vec![("app", set(vec![web.clone(), q.clone()]))]),
                sites(vec![("app", set(vec![web.clone(), q2.clone()]))]),
                ReconcilePlan {
                    stop: vec![pair("app", "queue")],
                    start: vec![pair("app", "queue")],
                    ..ReconcilePlan::default()
                },
            ),
            (
                "always removed stops it, no cool",
                sites(vec![("app", set(vec![web.clone(), q.clone()]))]),
                sites(vec![("app", set(vec![web.clone()]))]),
                ReconcilePlan {
                    stop: vec![pair("app", "queue")],
                    ..ReconcilePlan::default()
                },
            ),
            (
                "always added starts it, no cool",
                sites(vec![("app", set(vec![web.clone()]))]),
                sites(vec![("app", set(vec![web.clone(), q.clone()]))]),
                ReconcilePlan {
                    start: vec![pair("app", "queue")],
                    ..ReconcilePlan::default()
                },
            ),
            (
                "manual changed stops it, never starts",
                sites(vec![("app", set(vec![m.clone()]))]),
                sites(vec![("app", set(vec![m2.clone()]))]),
                ReconcilePlan {
                    stop: vec![pair("app", "tail")],
                    ..ReconcilePlan::default()
                },
            ),
            (
                "on_request changed cools the site",
                sites(vec![("app", set(vec![web.clone(), q.clone()]))]),
                sites(vec![("app", set(vec![web2.clone(), q.clone()]))]),
                ReconcilePlan {
                    cool: vec!["app".to_owned()],
                    ..ReconcilePlan::default()
                },
            ),
            (
                "on_request added cools the site",
                sites(vec![("app", set(vec![web.clone()]))]),
                sites(vec![("app", set(vec![web.clone(), h.clone()]))]),
                ReconcilePlan {
                    cool: vec!["app".to_owned()],
                    ..ReconcilePlan::default()
                },
            ),
            (
                "on_request removed cools the site",
                sites(vec![("app", set(vec![web.clone(), h.clone()]))]),
                sites(vec![("app", set(vec![web.clone()]))]),
                ReconcilePlan {
                    cool: vec!["app".to_owned()],
                    ..ReconcilePlan::default()
                },
            ),
            (
                "on_request reordered cools the site",
                sites(vec![("app", set(vec![web.clone(), h.clone()]))]),
                sites(vec![("app", set(vec![h.clone(), web.clone()]))]),
                ReconcilePlan {
                    cool: vec!["app".to_owned()],
                    ..ReconcilePlan::default()
                },
            ),
            (
                "on_request to always cools and starts",
                sites(vec![("app", set(vec![web.clone()]))]),
                sites(vec![(
                    "app",
                    set(vec![daemon("web", "npm run dev", ProcessMode::Always)]),
                )]),
                ReconcilePlan {
                    start: vec![pair("app", "web")],
                    cool: vec!["app".to_owned()],
                    ..ReconcilePlan::default()
                },
            ),
            (
                "always to on_request stops and cools",
                sites(vec![(
                    "app",
                    set(vec![daemon("web", "npm run dev", ProcessMode::Always)]),
                )]),
                sites(vec![("app", set(vec![web.clone()]))]),
                ReconcilePlan {
                    stop: vec![pair("app", "web")],
                    cool: vec!["app".to_owned()],
                    ..ReconcilePlan::default()
                },
            ),
            (
                "only the changed site is touched",
                sites(vec![
                    ("app", set(vec![web.clone()])),
                    ("blog", set(vec![web.clone()])),
                ]),
                sites(vec![
                    ("app", set(vec![web.clone()])),
                    ("blog", set(vec![web2.clone()])),
                ]),
                ReconcilePlan {
                    cool: vec!["blog".to_owned()],
                    ..ReconcilePlan::default()
                },
            ),
        ];
        for (label, current, desired, want) in cases {
            assert_eq!(plan_reconcile(&current, &desired), want, "{label}");
        }
    }

    #[test]
    fn process_marker_shape_and_sanitising() {
        assert_eq!(
            process_marker("app", "vite", "b00t-1"),
            "yerd-site-process:app/vite:b00t-1"
        );
        assert_eq!(
            process_marker("my app", "vite", "x'y;z"),
            "yerd-site-process:my_app/vite:x_y_z"
        );
    }

    #[test]
    fn ready_window_table() {
        let alive = Duration::from_secs(3);
        let with_command = |name: &str, command: &str, readiness: Option<Readiness>| {
            SiteProcess::new(
                name,
                command,
                None,
                ProcessKind::Daemon,
                ProcessMode::OnRequest,
                readiness,
                StopSignal::Term,
                None,
            )
            .unwrap()
        };
        let with = |name: &str, readiness: Option<Readiness>| with_command(name, "x", readiness);
        let managed = crate::laravel_rust::managed_command(8100);
        let cases: &[(&str, SiteProcess, Duration)] = &[
            ("no readiness", with("vite", None), Duration::from_secs(63)),
            (
                "tcp readiness",
                with("vite", Some(Readiness::Tcp(5173))),
                Duration::from_secs(63),
            ),
            (
                "delay readiness",
                with("vite", Some(Readiness::Delay(120))),
                Duration::from_secs(180),
            ),
            (
                "laravel rust server",
                with_command("laravel-rust", &managed, Some(Readiness::Tcp(8100))),
                crate::laravel_rust::COLD_BUILD_READY_WINDOW,
            ),
            (
                "laravel go server",
                crate::laravel_app::server_process(crate::laravel_app::AppFramework::Go, 8100)
                    .unwrap(),
                crate::laravel_app::COLD_BUILD_READY_WINDOW,
            ),
            (
                "same-named go user process with another command",
                with("laravel-go", Some(Readiness::Tcp(8100))),
                Duration::from_secs(63),
            ),
            (
                "same-named user process with another command",
                with("laravel-rust", Some(Readiness::Tcp(8100))),
                Duration::from_secs(63),
            ),
            (
                "managed command on a different readiness port",
                with_command("laravel-rust", &managed, Some(Readiness::Tcp(8101))),
                Duration::from_secs(63),
            ),
            (
                "managed command without readiness",
                with_command("laravel-rust", &managed, None),
                Duration::from_secs(63),
            ),
            (
                "managed command under another name",
                with_command("server", &managed, Some(Readiness::Tcp(8100))),
                Duration::from_secs(63),
            ),
            (
                "laravel rust name with a delay keeps the delay rule",
                with("laravel-rust", Some(Readiness::Delay(5))),
                Duration::from_secs(65),
            ),
        ];
        for (name, process, want) in cases {
            assert_eq!(ready_window(process, alive), *want, "{name}");
        }
    }

    #[test]
    fn launch_script_shape() {
        let marker = process_marker("app", "vite", "boot");
        let script = launch_script(&marker);
        assert!(script.starts_with(&format!("true {marker}; ")), "{script}");
        assert!(
            script.contains("/bin/sh -c \"$YERD_PROCESS_COMMAND\""),
            "{script}"
        );
        assert!(
            script.contains("env PATH=\"$YERD_SHIM_DIR:$PATH:$YERD_PATH_APPEND\""),
            "{script}"
        );
        assert!(script.contains("cd \"$YERD_PROCESS_CWD\" && "), "{script}");
        assert!(script.ends_with("; exit"), "{script}");
        assert_eq!(
            script,
            "true yerd-site-process:app/vite:boot; cd \"$YERD_PROCESS_CWD\" && env PATH=\"$YERD_SHIM_DIR:$PATH:$YERD_PATH_APPEND\" /bin/sh -c \"$YERD_PROCESS_COMMAND\"; exit"
        );
    }
}
