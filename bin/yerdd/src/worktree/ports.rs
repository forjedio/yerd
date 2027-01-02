//! The side effects of worktree setup, behind traits so tests can replace them:
//! [`Git`], [`StepRunner`] for every other command, and [`Databases`] for the
//! engines Yerd runs.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::watch;
use yerd_core::worktree::git::GitWorktree;
use yerd_ipc::JobId;

use crate::create_site::{run_command_streamed, StreamedOutcome, STEP_TIMEOUT};
use crate::db_clone::DatabaseOwner;
use crate::state::DaemonState;

/// Why a step did not finish.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StepError {
    /// It failed, with the message to show the user.
    #[error("{0}")]
    Failed(String),
    /// The job was cancelled.
    #[error("cancelled")]
    Cancelled,
}

impl From<String> for StepError {
    fn from(message: String) -> Self {
        Self::Failed(message)
    }
}

/// The job a step runs in.
pub struct StepJob {
    /// The job's id.
    pub id: JobId,
    /// The daemon's state.
    pub state: Arc<DaemonState>,
    /// Turns `true` when the job is cancelled.
    pub cancel: watch::Receiver<bool>,
}

impl StepJob {
    /// Adds a line to the job's log.
    pub async fn log(&self, line: String) {
        self.state.jobs.push_log(&self.id, line).await;
    }

    /// Adds a warning line, which the clients pick out by its prefix.
    pub async fn warn(&self, line: &str) {
        self.log(format!("warning: {line}")).await;
    }

    /// Sets the job's phase.
    pub async fn phase(&self, phase: &str) {
        self.state.jobs.set_phase(&self.id, phase).await;
    }

    /// Fails with [`StepError::Cancelled`] once the job has been cancelled.
    pub fn check_cancelled(&self) -> Result<(), StepError> {
        if *self.cancel.borrow() {
            return Err(StepError::Cancelled);
        }
        Ok(())
    }
}

/// A command run as one step of a job.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Step {
    /// What to call it in messages.
    pub label: String,
    /// The program, looked up on the `PATH` in `env` when it is a bare name.
    pub program: PathBuf,
    /// Its arguments.
    pub args: Vec<OsString>,
    /// The folder it runs in.
    pub cwd: PathBuf,
    /// Variables to set.
    pub env: Vec<(OsString, OsString)>,
    /// Variables the child must not inherit from the daemon.
    pub remove_env: Vec<&'static str>,
}

/// Runs a command, streaming its output to the job's log and killing it when
/// the job is cancelled.
#[async_trait]
pub trait StepRunner: Send + Sync {
    /// Runs `step` to its end.
    async fn run(&self, step: Step, job: &mut StepJob) -> Result<(), StepError>;
}

/// The [`StepRunner`] that starts real processes.
pub struct ProcessSteps;

#[async_trait]
impl StepRunner for ProcessSteps {
    async fn run(&self, step: Step, job: &mut StepJob) -> Result<(), StepError> {
        job.check_cancelled()?;
        let mut cmd = tokio::process::Command::new(&step.program);
        cmd.args(&step.args).current_dir(&step.cwd).envs(step.env);
        for name in step.remove_env {
            cmd.env_remove(name);
        }
        stream(cmd, &step.label, job).await
    }
}

/// Runs `cmd` in `job` with the limits every step has.
pub(super) async fn stream(
    cmd: tokio::process::Command,
    label: &str,
    job: &mut StepJob,
) -> Result<(), StepError> {
    let state = Arc::clone(&job.state);
    let run = run_command_streamed(
        &job.id,
        cmd,
        label,
        None,
        STEP_TIMEOUT,
        &state,
        &mut job.cancel,
    );
    match run.await {
        StreamedOutcome::Ok => Ok(()),
        StreamedOutcome::Failed(message) => Err(StepError::Failed(message)),
        StreamedOutcome::Cancelled => Err(StepError::Cancelled),
    }
}

/// How hard `git worktree remove` tries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoveMode {
    /// Git refuses a worktree with uncommitted changes.
    Clean,
    /// Uncommitted changes are deleted too.
    Discard,
    /// A locked worktree is removed as well. Only for one whose creation was
    /// interrupted.
    Interrupted,
}

/// Where a branch name was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BranchLookup {
    /// A local branch.
    Local,
    /// Only on a remote.
    Remote,
    /// Nowhere.
    Missing,
}

/// What Yerd asks of git. `repo` is always the main checkout. Errors are
/// messages to show the user.
#[async_trait]
pub trait Git: Send + Sync {
    /// Every worktree of the repository, the main checkout first.
    async fn list(&self, repo: &Path, state: &DaemonState) -> Result<Vec<GitWorktree>, String>;

    /// `git worktree add <args>`, streamed to the job's log.
    async fn add(&self, repo: &Path, args: &[String], job: &mut StepJob) -> Result<(), StepError>;

    /// `git worktree remove`, which also clears an entry whose folder is gone.
    async fn remove(
        &self,
        repo: &Path,
        worktree: &Path,
        mode: RemoveMode,
        state: &DaemonState,
    ) -> Result<(), String>;

    /// The uncommitted changes in a worktree, untracked files included.
    async fn status(&self, worktree: &Path, state: &DaemonState) -> Result<Vec<String>, String>;

    /// Looks a branch name up.
    async fn find_branch(
        &self,
        repo: &Path,
        branch: &str,
        state: &DaemonState,
    ) -> Result<BranchLookup, String>;

    /// Whether `file` is committed or staged in the worktree.
    async fn is_tracked(
        &self,
        worktree: &Path,
        file: &str,
        state: &DaemonState,
    ) -> Result<bool, String>;

    /// Every file in `commit`.
    async fn commit_files(
        &self,
        repo: &Path,
        commit: &str,
        state: &DaemonState,
    ) -> Result<BTreeSet<PathBuf>, String>;

    /// Adds `pattern` to the repository's `info/exclude` unless it is there.
    async fn exclude(&self, repo: &Path, pattern: &str) -> Result<(), String>;
}

/// The SQL engines Yerd runs, for a worktree's own database. Errors are
/// messages to show the user.
#[async_trait]
pub trait Databases: Send + Sync {
    /// Starts `service` unless it is running.
    async fn ensure_running(&self, service: &str, job: &StepJob) -> Result<(), String>;

    /// The names of the databases on a running `service`.
    async fn list(&self, service: &str, state: &DaemonState) -> Result<Vec<String>, String>;

    /// Creates an empty database, which must not exist, and records it as
    /// Yerd's own.
    async fn create(
        &self,
        service: &str,
        name: &str,
        owner: &DatabaseOwner,
        state: &DaemonState,
    ) -> Result<(), String>;

    /// Creates `target`, which must not exist, as a copy of `source` and
    /// records it as Yerd's own. Nothing is left behind unless it succeeds.
    async fn copy(
        &self,
        service: &str,
        source: &str,
        target: &str,
        owner: &DatabaseOwner,
        job: &mut StepJob,
    ) -> Result<(), StepError>;

    /// Drops a database Yerd created and finished, and its record. Refuses,
    /// leaving both alone, when there is no complete record of it any more.
    async fn drop_database(
        &self,
        service: &str,
        name: &str,
        state: &DaemonState,
    ) -> Result<(), String>;
}
