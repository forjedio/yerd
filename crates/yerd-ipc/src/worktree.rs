//! Wire types for git worktrees of Laravel sites (see
//! [`crate::Request::ListWorktrees`] and the other `Worktree*` requests). Field
//! order is the contract.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use yerd_core::worktree::deps::WorktreeBuild;
use yerd_core::worktree::plan::WorktreeDbMode;
use yerd_core::worktree::WorktreeState;

/// How long an add or wait holds its reply when the client doesn't say.
pub const DEFAULT_WORKTREE_TIMEOUT_SECONDS: u32 = 300;

const fn default_true() -> bool {
    true
}

pub(crate) const fn default_timeout_seconds() -> u32 {
    DEFAULT_WORKTREE_TIMEOUT_SECONDS
}

fn is_auto(build: &WorktreeBuild) -> bool {
    *build == WorktreeBuild::Auto
}

/// The worktree a site serves, in [`crate::SiteEntry::worktree`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteWorktree {
    /// The main checkout's site. Omitted when that site is gone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// The branch checked out at the last scan, or the folder name when
    /// detached.
    pub branch: String,
    /// Where the worktree is in its life.
    pub state: WorktreeState,
    /// Whether Yerd created it. Only such a worktree can be removed by Yerd.
    pub created_by_yerd: bool,
    /// Its isolated database on one of Yerd's services. Omitted when it shares
    /// the parent's or uses `SQLite`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database: Option<WorktreeDatabaseName>,
}

/// A worktree's database on one of Yerd's services.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeDatabaseName {
    /// The service instance id (`mysql`).
    pub service: String,
    /// The database name.
    pub name: String,
}

/// One worktree in [`crate::Response::Worktrees`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeInfo {
    /// The worktree's folder, which the other worktree requests take.
    pub path: PathBuf,
    /// The site that serves it. Omitted while its folder is missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    /// The worktree's own domain, with the TLD.
    pub domain: String,
    /// The fields the site list also carries.
    #[serde(flatten)]
    pub worktree: SiteWorktree,
    /// Why the last setup failed: the failing step, or `interrupted`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<String>,
}

/// A database Yerd created for a worktree that no worktree uses now, so a new
/// worktree of the same branch can reuse it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptWorktreeDatabase {
    /// The main checkout's site. Omitted when that site is gone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// The branch it was created for.
    pub branch: String,
    /// Where it is.
    pub database: WorktreeDatabaseName,
}

/// What [`crate::Request::WorktreeAdd`] creates. `branch` and `git_args` can't
/// be combined.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeAddSpec {
    /// The main checkout's site.
    pub site: String,
    /// The branch to check out, created when it doesn't exist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// What a new `branch` starts from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    /// Arguments for `git worktree add`, passed through. Relative paths must
    /// already be absolute, since the daemon has its own working directory.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub git_args: Vec<String>,
    /// What to build after installing dependencies.
    #[serde(default, skip_serializing_if = "is_auto")]
    pub build: WorktreeBuild,
    /// The database mode. `None` shares the parent's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub db: Option<WorktreeDbMode>,
    /// Whether to run migrations.
    #[serde(default = "default_true")]
    pub migrate: bool,
    /// Whether to hold the reply until setup ends or `timeout_seconds` passes.
    #[serde(default = "default_true")]
    pub wait: bool,
    /// The longest to hold the reply, in seconds.
    #[serde(default = "default_timeout_seconds")]
    pub timeout_seconds: u32,
}

/// How far a worktree's setup got, in [`crate::Response::WorktreeProvision`].
/// Running out of time is a normal result, not an error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeProvision {
    /// Whether files, `.env`, database and dependencies are in place.
    pub provisioned: bool,
    /// Whether migrations and the build have finished too.
    pub ready: bool,
    /// Where the worktree is in its life.
    pub state: WorktreeState,
    /// The setup job, for [`crate::Request::JobStatus`]. Omitted when none is
    /// known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<crate::JobId>,
    /// The worktree's folder, which [`crate::Request::WorktreeWait`] takes.
    /// Omitted by a daemon that doesn't report it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    /// The job's log so far.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub output: Vec<String>,
    /// What to do next when the worktree isn't ready.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// What [`crate::Request::WorktreeRemove`] did with the worktree's database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum WorktreeDatabaseOutcome {
    /// It had no isolated database on a service.
    None,
    /// The database was left in place.
    Kept {
        /// The database.
        database: WorktreeDatabaseName,
    },
    /// The database was dropped.
    Dropped {
        /// The database.
        database: WorktreeDatabaseName,
    },
}
