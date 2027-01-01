//! Pure rules for serving git worktrees of a Laravel site as their own sites.
//!
//! * [`names`]: labels, site names, folders, databases and Redis prefixes
//!   derived from a branch, and where Yerd puts a worktree;
//! * [`git`]: reading `git worktree list` and the arguments of
//!   `git worktree add`;
//! * [`plan`]: reconciling the registry with git, database modes and the
//!   `.env` decisions;
//! * [`deps`]: package managers, dependency seeding and build choices;
//! * [`processes`]: the process definitions a worktree copies from its parent.
//!
//! Nothing here does I/O. Git output, `.env` text, file times and port probes
//! arrive as arguments.

use serde::{Deserialize, Serialize};

pub mod deps;
pub mod git;
pub mod names;
pub mod plan;
pub mod processes;

pub use names::WorktreeLocation;

/// Where a registered worktree is in its life. Stored in `yerd.toml` and
/// reported over IPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeState {
    /// Yerd is running `git worktree add` for it.
    Adding,
    /// Registered and served; its provisioning job is queued or running.
    Pending,
    /// Files, `.env`, database and dependencies are in place; migrations or a
    /// build may still be running.
    Provisioned,
    /// Fully set up.
    Ready,
    /// The last provisioning job failed or was interrupted.
    Failed,
    /// Served, but never provisioned: it already existed when Yerd first
    /// scanned the repository.
    NeedsSetup,
    /// Git still lists it but its folder is gone.
    Missing,
}

/// One thing Yerd added to the site that serves a worktree. Only what is
/// recorded is undone when the worktree goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorktreeAddition {
    /// The site link itself.
    Link,
    /// The worktree's domain.
    Domain,
    /// The worktree's domain as the site's primary one.
    Primary,
    /// The PHP version inherited from the parent.
    Php,
    /// The Node version inherited from the parent.
    Node,
    /// HTTPS inherited from the parent.
    Secure,
    /// The web root inherited from the parent.
    WebRoot,
    /// Process definitions copied from the parent.
    Processes,
}

impl WorktreeState {
    /// The config and wire spelling.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Adding => "adding",
            Self::Pending => "pending",
            Self::Provisioned => "provisioned",
            Self::Ready => "ready",
            Self::Failed => "failed",
            Self::NeedsSetup => "needs_setup",
            Self::Missing => "missing",
        }
    }
}
