//! Wire types for on-demand site processes (see
//! [`crate::Request::ListSiteProcesses`] and its siblings). The value enums
//! (`ProcessKind`, `ProcessMode`, `StopSignal`, `Readiness`) and the global
//! [`SiteProcessDefaults`] come from `yerd_core::site_process`. Field order is
//! the contract.

use serde::{Deserialize, Serialize};
use yerd_core::site_process::{ProcessKind, ProcessMode, Readiness, StopSignal};

pub use yerd_core::site_process::{SiteProcessDefaultField, SiteProcessDefaults};

/// One process definition as sent by a client or reported by the daemon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteProcessSpec {
    /// The process name, unique within its site.
    pub name: String,
    /// The command line.
    pub command: String,
    /// Working directory relative to the site's document root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// One-shot `run` or long-running `daemon`.
    #[serde(default)]
    pub kind: ProcessKind,
    /// When the process starts.
    #[serde(default)]
    pub mode: ProcessMode,
    /// How a `daemon` proves it is ready.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub readiness: Option<Readiness>,
    /// The graceful stop signal.
    #[serde(default)]
    pub stop_signal: StopSignal,
    /// Per-process stop grace override, in seconds; `None` uses the global
    /// default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_grace_secs: Option<u32>,
}

/// A site's warm-up phase as reported over IPC. Unlike the daemon's internal
/// phase it carries no re-warm flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SiteProcessPhase {
    /// No `on_request` process is running.
    Cold,
    /// A warm-up is in flight.
    WarmingUp,
    /// Every `on_request` process is ready.
    Ready,
    /// The last warm-up failed, or a process gave up.
    Failed,
    /// The `on_request` processes are stopping.
    Stopping,
}

/// One process's run state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessRunState {
    /// Not running.
    Stopped,
    /// Spawned and waiting to become ready.
    Starting,
    /// Running and ready.
    Running,
    /// A `run` process finished.
    Exited,
    /// Gave up after repeated failures, or a `run` process failed.
    Failed,
    /// Stopping.
    Stopping,
}

/// One process's definition plus its live status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteProcessStatus {
    /// The definition.
    pub spec: SiteProcessSpec,
    /// The current run state.
    pub state: ProcessRunState,
    /// The process-group leader's PID while running.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    /// The last exit code, if it exited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    /// Restarts since the last explicit start.
    #[serde(default)]
    pub restarts: u32,
    /// The last failure message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    /// The stop grace in effect, in seconds: the override or the global
    /// default.
    pub stop_grace_secs: u32,
}

/// One site's processes, overrides and phase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteProcessesEntry {
    /// The site name.
    pub site: String,
    /// The idle timeout in effect, in minutes.
    pub idle_timeout_minutes: u32,
    /// The site's idle timeout override; `None` means the global default
    /// applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_timeout_override: Option<u32>,
    /// Whether tunnel and LAN traffic may start processes, in effect.
    pub wake_on_shared: bool,
    /// The site's `wake_on_shared` override; `None` means the global default
    /// applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wake_on_shared_override: Option<bool>,
    /// The warm-up phase.
    pub phase: SiteProcessPhase,
    /// The last warm-up failure message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    /// The processes, in declaration order.
    #[serde(default)]
    pub processes: Vec<SiteProcessStatus>,
}

/// The `[[processes]]` part of a [`crate::Response::ProjectConfig`] reply,
/// flattened into it (boxed only to keep `Response` small). Every field is
/// omitted when empty, so a file without processes keeps the reply's
/// original byte shape.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectProcesses {
    /// The file's process definitions, in declaration order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub processes: Vec<SiteProcessSpec>,
    /// `sha256:<hex>` of the canonical `[[processes]]` block; echo it as
    /// [`crate::Request::ApplyProjectConfig`]'s `trust_processes` once the
    /// user confirms the commands. `None` when there are no processes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub processes_digest: Option<String>,
    /// Whether the site needs no confirmation for this block: it confirmed
    /// exactly this block, or already runs every declared process unchanged.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub processes_trusted: bool,
}
