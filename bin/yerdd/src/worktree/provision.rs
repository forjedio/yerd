//! Adding, registering and setting up worktrees.
//!
//! [`add`] saves an `adding` entry before git runs and identifies what git
//! made by comparing the worktree list before and after, so a rollback can only
//! ever remove a worktree its own job created and git did not finish. From
//! registration on nothing is rolled back: a failure is stored with the failing
//! phase, and [`setup`] carries on with the stored request.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::{watch, OwnedSemaphorePermit};
use yerd_config::{WorktreeEntry, WorktreeRequest, LOCAL_PROJECT_FILE_NAME, PROJECT_FILE_NAME};
use yerd_core::worktree::git::{
    dashed_folder, dashed_operand, find_path, insert_path, name_from_args, new_worktrees,
    GitWorktree,
};
use yerd_core::worktree::names::branch_label;
use yerd_core::worktree::{WorktreeLocation, WorktreeState};
use yerd_core::{Domain, Language};
use yerd_i18n::tr;
use yerd_ipc::{
    ErrorCode, JobId, JobState, Response, WorktreeAddSpec, WorktreeBuild, WorktreeDbMode,
    WorktreeProvision,
};

use super::ports::{BranchLookup, RemoveMode, StepError, StepJob};
use super::{
    database, deps, edit_entry, edit_registry, env, error, files, git, in_progress, message_of,
    registered, registry_path, resolve, served_at, Checkout, PathClaim, INTERRUPTED,
};
use crate::mutate::{apply_register_worktree, free_worktree_label, RegisterWorktree};
use crate::state::DaemonState;

/// The phase that migrates and seeds, which comes after everything a worktree
/// needs to count as provisioned.
pub(super) const MIGRATING: &str = "Migrating";

/// The phase that builds, the last one.
pub(super) const BUILDING: &str = "Building";

/// What `git worktree add` is asked to create.
struct AddPlan {
    repo: PathBuf,
    target: PathBuf,
    git: GitArgs,
}

enum GitArgs {
    /// A branch, created from the base when it does not exist.
    Branch { name: String, base: Option<String> },
    /// Passed through, with the path in place.
    Raw(Vec<String>),
}

/// What a job does with its worktree.
enum Work {
    /// Create it, then set it up.
    Add(AddPlan),
    /// Set it up.
    Setup,
    /// Set it up because its database was changed, which never starts the
    /// process a stored `worker:` build names: an agent may change a database
    /// but not start a manual process.
    SetupForDatabase,
    /// Only change the database of one that is ready.
    SwitchDatabase,
}

/// Handles `Request::WorktreeAdd`: checks everything that can be known up front,
/// saves the `adding` entry and starts the job. The reply comes at once, with
/// the job and the folder.
pub async fn add(spec: WorktreeAddSpec, state: &Arc<DaemonState>) -> Response {
    let manager = Arc::clone(&state.worktrees);
    let _planning = manager.planning.lock().await;
    let (plan, entry) = match plan_add(&spec, state).await {
        Ok(planned) => planned,
        Err(refusal) => return refusal,
    };
    let (job_id, cancel) = state.jobs.create().await;
    let Some(claim) = manager.claim(&plan.target, Some(job_id.clone()), false) else {
        let refusal = in_progress(state.lang(), &plan.target);
        let message = message_of(refusal.clone());
        finish(state, &job_id, JobState::Failed, Some(message)).await;
        return refusal;
    };
    let key = plan.target.to_string_lossy().into_owned();
    let saved = edit_registry(state, |worktrees| {
        worktrees.insert(key, entry);
    });
    if let Err(message) = saved.await {
        finish(state, &job_id, JobState::Failed, Some(message.clone())).await;
        return error(ErrorCode::Internal, message);
    }
    let path = plan.target.clone();
    spawn(Work::Add(plan), claim, job_id.clone(), cancel, state);
    Response::WorktreeProvision {
        provision: Box::new(WorktreeProvision {
            provisioned: false,
            ready: false,
            state: WorktreeState::Adding,
            job_id: Some(job_id),
            path: Some(path),
            output: Vec::new(),
            note: None,
        }),
    }
}

/// Handles `Request::WorktreeSetup`. What is left out keeps the value of the
/// unfinished request, if there is one.
pub async fn setup(
    path: &Path,
    build: Option<WorktreeBuild>,
    db: Option<WorktreeDbMode>,
    migrate: Option<bool>,
    state: &Arc<DaemonState>,
) -> Response {
    let request = WorktreeRequest {
        db,
        build,
        migrate,
        ..WorktreeRequest::default()
    };
    start(path, request, false, state).await
}

/// Handles `Request::WorktreeSetDatabase`. On a worktree that is not ready the
/// mode becomes part of its unfinished setup, so dependencies still get
/// installed.
pub async fn set_database(
    path: &Path,
    db: WorktreeDbMode,
    migrate: Option<bool>,
    state: &Arc<DaemonState>,
) -> Response {
    let request = WorktreeRequest {
        db: Some(db),
        migrate,
        ..WorktreeRequest::default()
    };
    start(path, request, true, state).await
}

async fn start(
    path: &Path,
    request: WorktreeRequest,
    database_only: bool,
    state: &Arc<DaemonState>,
) -> Response {
    let lang = state.lang();
    let root = registry_path(path);
    let (key, entry) = match registered(state, &root).await {
        Ok(found) => found,
        Err(refusal) => return refusal,
    };
    let claimed = state.worktrees.claim_info(&root);
    if claimed.as_ref().is_some_and(|claim| !claim.queued)
        || (claimed.is_none() && entry.state == WorktreeState::Adding)
    {
        return in_progress(lang, &root);
    }
    if entry.state == WorktreeState::Missing || !root.is_dir() {
        return error(
            ErrorCode::NotFound,
            tr!(lang, "daemon-worktree-folder-missing", path = key.as_str()),
        );
    }
    if let Err(message) = Checkout::load(state, &root).await {
        return error(ErrorCode::NotFound, message);
    }
    if let Some(mode) = &request.db {
        let mode = database::resolve_mode(Path::new(&entry.repo), &root, Some(mode.clone()));
        if let Some(mode) = mode {
            if let Err(refusal) = database::check_request(state, &root, &entry, &mode).await {
                return refusal;
            }
        }
    }

    let (job_id, cancel) = state.jobs.create().await;
    let taken = state
        .worktrees
        .claim_or_replace_queued(&root, job_id.clone());
    let Some((claim, replaced)) = taken else {
        let refusal = in_progress(lang, &root);
        let message = message_of(refusal.clone());
        finish(state, &job_id, JobState::Failed, Some(message)).await;
        return refusal;
    };
    if let Some(replaced) = replaced {
        state.jobs.cancel(&replaced).await;
    }
    let mut switch = false;
    let saved = edit_entry(state, &key, |entry| {
        switch = database_only && entry.state == WorktreeState::Ready;
        entry.request = merged(&entry.request, request);
        if switch {
            entry.request.build = Some(WorktreeBuild::Skip);
        }
        entry.state = if switch {
            WorktreeState::Provisioned
        } else {
            WorktreeState::Pending
        };
        entry.failure = None;
    });
    if let Err(message) = saved.await {
        finish(state, &job_id, JobState::Failed, Some(message.clone())).await;
        return error(ErrorCode::Internal, message);
    }
    let work = if switch {
        Work::SwitchDatabase
    } else if database_only {
        Work::SetupForDatabase
    } else {
        Work::Setup
    };
    spawn(work, claim, job_id.clone(), cancel, state);
    Response::JobStarted { job_id }
}

/// `stored` with every option `given` sets replaced. A new database mode
/// starts the database steps over.
fn merged(stored: &WorktreeRequest, given: WorktreeRequest) -> WorktreeRequest {
    let new_database = given.db.is_some();
    WorktreeRequest {
        db: given.db.or_else(|| stored.db.clone()),
        build: given.build.or_else(|| stored.build.clone()),
        migrate: given.migrate.or(stored.migrate),
        database_done: stored.database_done && !new_database,
        seed_done: stored.seed_done && !new_database,
    }
}

/// Registers a worktree that appeared without Yerd and sets it up without
/// building, once one of the watcher's slots is free. It is served right away.
/// `None` when something else works on the path already.
///
/// # Errors
/// A message when it cannot be registered.
pub async fn start_detected(
    repo: &Path,
    worktree: &GitWorktree,
    state: &Arc<DaemonState>,
) -> Result<Option<JobId>, String> {
    let (job_id, cancel) = state.jobs.create().await;
    let claim = state
        .worktrees
        .claim(&worktree.path, Some(job_id.clone()), true);
    let Some(claim) = claim else {
        finish(state, &job_id, JobState::Cancelled, None).await;
        return Ok(None);
    };
    let request = WorktreeRequest {
        build: Some(WorktreeBuild::Skip),
        ..WorktreeRequest::default()
    };
    if let Err(message) = register(repo, worktree, false, &request, state).await {
        finish(state, &job_id, JobState::Failed, Some(message.clone())).await;
        return Err(message);
    }
    spawn(Work::Setup, claim, job_id.clone(), cancel, state);
    Ok(Some(job_id))
}

/// Settles an `adding` entry whose job died with the daemon, by the same rules
/// that job would have used: a complete checkout is carried on with as Yerd's
/// own, with its stored request, and an unfinished one is rolled back. Call
/// it once the worktree has stopped changing. Returns the job that carries on.
///
/// # Errors
/// A message when git cannot be asked, or an unfinished worktree holds files
/// that are not from git and was left in place.
pub async fn settle_adding(path: &Path, state: &Arc<DaemonState>) -> Result<Option<JobId>, String> {
    let (job_id, cancel) = state.jobs.create().await;
    let Some(claim) = state.worktrees.claim(path, Some(job_id.clone()), false) else {
        finish(state, &job_id, JobState::Cancelled, None).await;
        return Ok(None);
    };
    let settled = async {
        let (key, entry) = registered(state, path).await.map_err(message_of)?;
        let repo = PathBuf::from(&entry.repo);
        let listed = state.worktrees.git.list(&repo, state).await?;
        let found = listed.iter().skip(1).find(|w| w.path == path);
        match judge(&repo, path, found, state).await {
            Added::Complete(worktree) => {
                register(&repo, &worktree, true, &entry.request, state).await?;
                Ok(true)
            }
            Added::Gone => {
                drop_entry(state, &key).await?;
                Ok(false)
            }
            Added::Left(message) => {
                drop_entry(state, &key).await?;
                Err(message)
            }
        }
    };
    match settled.await {
        Ok(true) => {
            spawn(Work::Setup, claim, job_id.clone(), cancel, state);
            Ok(Some(job_id))
        }
        Ok(false) => {
            finish(state, &job_id, JobState::Cancelled, None).await;
            Ok(None)
        }
        Err(message) => {
            finish(state, &job_id, JobState::Failed, Some(message.clone())).await;
            Err(message)
        }
    }
}

async fn finish(state: &DaemonState, id: &str, outcome: JobState, message: Option<String>) {
    state.jobs.finish(id, outcome, message).await;
}

fn invalid(message: String) -> Response {
    error(ErrorCode::InvalidPath, message)
}

/// Checks an add request and works out the folder, the git arguments and the
/// entry to store. The caller holds the planning lock until the path is
/// claimed.
async fn plan_add(
    spec: &WorktreeAddSpec,
    state: &DaemonState,
) -> Result<(AddPlan, WorktreeEntry), Response> {
    let lang = state.lang();
    let parent = state.router.read().await.get(&spec.site).cloned();
    let parent = parent.ok_or_else(|| {
        error(
            ErrorCode::NotFound,
            tr!(lang, "daemon-mutate-no-site", name = spec.site.as_str()),
        )
    })?;
    let laravel = state.laravel_sites.read().await.get(parent.name()).copied();
    if laravel != Some(true) {
        return Err(invalid(tr!(
            lang,
            "daemon-worktree-not-laravel",
            site = parent.name()
        )));
    }
    let repo = crate::ipc_server::canonicalize_dir(lang, parent.document_root())?;
    let listed = state.worktrees.git.list(&repo, state).await;
    let listed = listed.map_err(|e| {
        invalid(tr!(
            lang,
            "daemon-worktree-not-a-repository",
            path = repo.display().to_string(),
            error = e
        ))
    })?;
    let is_main = |main: &GitWorktree| main.path == repo && !main.bare;
    if !listed.first().is_some_and(is_main) {
        return Err(invalid(tr!(
            lang,
            "daemon-worktree-not-main-checkout",
            site = parent.name()
        )));
    }

    let (git, name, explicit) = git_args(lang, spec)?;
    let (target, entry) = {
        let cfg = state.config.lock().await;
        let target = match explicit {
            Some(path) => path,
            None => default_target(&cfg.worktrees, cfg.worktree_location, &repo, &name)
                .ok_or_else(|| invalid(tr!(lang, "daemon-worktree-needs-path")))?,
        };
        let key = target.to_string_lossy().into_owned();
        if state.worktrees.claim_info(&target).is_some() {
            return Err(in_progress(lang, &target));
        }
        let router = state.router.read().await;
        let own = crate::mutate::site_at(&cfg, &router, &key);
        let label = free_worktree_label(&cfg, &router, own.as_ref(), &key, parent.name(), &name);
        let domain = Domain::parse_subpart(&format!("{label}.{}", parent.name())).map_err(|e| {
            invalid(tr!(
                lang,
                "daemon-mutate-invalid-domain",
                error = e.to_string()
            ))
        })?;
        let entry = WorktreeEntry {
            repo: repo.to_string_lossy().into_owned(),
            branch: name,
            domain,
            created: true,
            added: std::collections::BTreeSet::new(),
            state: WorktreeState::Adding,
            state_before_missing: None,
            failure: None,
            database: None,
            request: WorktreeRequest {
                db: spec.db.clone(),
                build: Some(spec.build.clone()),
                migrate: Some(spec.migrate),
                ..WorktreeRequest::default()
            },
        };
        if cfg.worktrees.contains_key(&key) {
            return Err(target_exists(lang, &target));
        }
        (target, entry)
    };
    if listed.iter().any(|w| w.path == target) || !is_absent_or_empty(&target) {
        return Err(target_exists(lang, &target));
    }
    if let Some(mode) = &spec.db {
        database::check_request(state, &target, &entry, mode).await?;
    }
    Ok((AddPlan { repo, target, git }, entry))
}

fn target_exists(lang: Language, target: &Path) -> Response {
    error(
        ErrorCode::AlreadyExists,
        tr!(
            lang,
            "daemon-worktree-target-exists",
            path = target.display().to_string()
        ),
    )
}

/// The git arguments of an add request, the branch or ref to name things
/// after, and the folder when the request gives one.
fn git_args(
    lang: Language,
    spec: &WorktreeAddSpec,
) -> Result<(GitArgs, String, Option<PathBuf>), Response> {
    if let Some(branch) = &spec.branch {
        if !spec.git_args.is_empty() {
            return Err(invalid(tr!(lang, "daemon-worktree-branch-or-args")));
        }
        for name in std::iter::once(branch).chain(&spec.base) {
            if name.is_empty() || name.starts_with('-') {
                return Err(invalid(tr!(
                    lang,
                    "daemon-worktree-invalid-ref",
                    name = name.as_str()
                )));
            }
        }
        let args = GitArgs::Branch {
            name: branch.clone(),
            base: spec.base.clone(),
        };
        return Ok((args, branch.clone(), None));
    }
    if spec.git_args.is_empty() || spec.base.is_some() {
        return Err(invalid(tr!(lang, "daemon-worktree-needs-branch")));
    }
    if let Some(name) = dashed_operand(&spec.git_args) {
        return Err(invalid(tr!(
            lang,
            "daemon-worktree-invalid-ref",
            name = name
        )));
    }
    let Some(at) = find_path(&spec.git_args) else {
        let name = name_from_args(&spec.git_args)
            .ok_or_else(|| invalid(tr!(lang, "daemon-worktree-needs-path")))?;
        let args = GitArgs::Raw(spec.git_args.clone());
        return Ok((args, name.to_owned(), None));
    };
    let mut args = spec.git_args.clone();
    let given = PathBuf::from(args.remove(at));
    let target = Some(&given)
        .filter(|path| path.is_absolute())
        .and_then(|path| resolve(path))
        .ok_or_else(|| {
            invalid(tr!(
                lang,
                "daemon-worktree-path-not-absolute",
                path = given.display().to_string()
            ))
        })?;
    if dashed_folder(&target) {
        return Err(invalid(tr!(
            lang,
            "daemon-worktree-dashed-folder",
            path = target.display().to_string()
        )));
    }
    let folder = target.file_name().unwrap_or_default().to_string_lossy();
    let name = name_from_args(&args).map_or_else(|| folder.into_owned(), str::to_owned);
    Ok((GitArgs::Raw(args), name, Some(target)))
}

/// The folder for `name` at the configured location. A folder registered for
/// another branch gets a suffix, so `feature/a` and `feature-a` do not fight
/// over one; any other existing folder is for the caller to refuse.
fn default_target(
    worktrees: &std::collections::BTreeMap<String, WorktreeEntry>,
    location: WorktreeLocation,
    repo: &Path,
    name: &str,
) -> Option<PathBuf> {
    let label = yerd_core::worktree::names::unique_label(&branch_label(name), |label| {
        location
            .worktree_path(repo, label)
            .and_then(|path| worktrees.get(path.to_str()?))
            .is_some_and(|entry| entry.branch != name)
    });
    location.worktree_path(repo, &label)
}

fn is_absent_or_empty(target: &Path) -> bool {
    match target.symlink_metadata() {
        Ok(found) => {
            found.is_dir()
                && std::fs::read_dir(target).is_ok_and(|mut entries| entries.next().is_none())
        }
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

/// What a `git worktree add` left behind.
enum Added {
    /// A finished checkout.
    Complete(GitWorktree),
    /// Nothing, or something unfinished that has been removed.
    Gone,
    /// Something unfinished that may hold the user's own files, left in place.
    /// Holds the message to show.
    Left(String),
}

/// Judges the entry git lists for a worktree this or an earlier add created,
/// and removes it when git did not finish it and it holds nothing but files
/// from the commit. Git unlocks a worktree once its checkout is complete, so
/// any other lock, or none, means it is usable.
async fn judge(
    repo: &Path,
    target: &Path,
    found: Option<&GitWorktree>,
    state: &DaemonState,
) -> Added {
    let Some(worktree) = found else {
        return Added::Gone;
    };
    if !worktree.is_initializing() {
        return Added::Complete(worktree.clone());
    }
    let git = &state.worktrees.git;
    let left = |reason: String| {
        Added::Left(tr!(
            state.lang(),
            "daemon-worktree-left-unfinished",
            path = target.display().to_string(),
            reason = reason
        ))
    };
    let Some(head) = &worktree.head else {
        return left(tr!(state.lang(), "daemon-worktree-no-commit"));
    };
    let committed = match git.commit_files(repo, head, state).await {
        Ok(files) => files,
        Err(e) => return left(e),
    };
    match foreign_file(target, target, &committed) {
        Ok(None) => {}
        Ok(Some(file)) => return left(file.display().to_string()),
        Err(e) => return left(e.to_string()),
    }
    match git
        .remove(repo, target, RemoveMode::Interrupted, state)
        .await
    {
        Ok(()) => Added::Gone,
        Err(e) => left(e),
    }
}

/// The first file under `dir` that is not in `committed`, other than git's own
/// pointer file.
fn foreign_file(
    root: &Path,
    dir: &Path,
    committed: &std::collections::BTreeSet<PathBuf>,
) -> std::io::Result<Option<PathBuf>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let relative = path.strip_prefix(root).unwrap_or(&path);
        if entry.file_type()?.is_dir() {
            if let Some(file) = foreign_file(root, &path, committed)? {
                return Ok(Some(file));
            }
        } else if relative != Path::new(".git") && !committed.contains(relative) {
            return Ok(Some(relative.to_path_buf()));
        }
    }
    Ok(None)
}

async fn drop_entry(state: &DaemonState, key: &str) -> Result<(), String> {
    edit_registry(state, |worktrees| {
        worktrees.remove(key);
    })
    .await
}

/// Excludes from git the worktree `root`, when it is inside the main checkout,
/// and what Yerd puts in it, so neither ever counts as an uncommitted change.
pub(super) async fn exclude_from_git(
    repo: &Path,
    root: &Path,
    state: &DaemonState,
) -> Result<(), String> {
    let git = &state.worktrees.git;
    git.exclude(repo, LOCAL_PROJECT_FILE_NAME).await?;
    if let Some(inside) = root.strip_prefix(repo).ok().and_then(Path::to_str) {
        git.exclude(repo, &format!("/{}/", escape_pattern(inside)))
            .await?;
    }
    Ok(())
}

/// Registers `worktree` and starts serving it. The marker is written just
/// before the config is saved.
async fn register(
    repo: &Path,
    worktree: &GitWorktree,
    created: bool,
    request: &WorktreeRequest,
    state: &DaemonState,
) -> Result<(), String> {
    let lang = state.lang();
    let root = &worktree.path;
    let key = root.to_string_lossy();
    let repo_key = repo.to_string_lossy();
    exclude_from_git(repo, root, state).await?;
    let parent = {
        let router = state.router.read().await;
        served_at(&router, repo)
            .ok_or_else(|| tr!(lang, "daemon-worktree-no-parent", path = repo_key.as_ref()))?
    };
    let folder = root.file_name().unwrap_or_default().to_string_lossy();
    let branch = worktree.branch.as_deref().unwrap_or(&folder);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());

    let cfg = state.config.lock().await;
    let mut new = cfg.clone();
    let (router, ..) = crate::startup::build_router(&new, &state.dirs, &state.detect_cache)
        .map_err(|e| e.to_string())?;
    apply_register_worktree(
        &mut new,
        &router,
        &RegisterWorktree {
            path: &key,
            repo: &repo_key,
            parent: parent.name(),
            branch,
            created,
            first_scan: false,
            state: WorktreeState::Pending,
            request,
            now,
        },
    )
    .map_err(|e| e.to_string())?;
    git::write_marker(lang, repo, root)?;
    crate::ipc_server::commit_config(cfg, new, state, |_| None)
        .await
        .map_err(message_of)
}

/// `path` with the characters that mean something in a gitignore pattern
/// escaped.
fn escape_pattern(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for ch in path.chars() {
        if matches!(ch, '\\' | '*' | '?' | '[') {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

/// Starts the job that does `work`, holding `claim` until it has finished.
fn spawn(
    work: Work,
    claim: PathClaim,
    id: JobId,
    cancel: watch::Receiver<bool>,
    state: &Arc<DaemonState>,
) {
    let job = StepJob {
        id,
        state: Arc::clone(state),
        cancel,
    };
    tokio::spawn(async move {
        run(work, claim, job).await;
    });
}

async fn run(work: Work, claim: PathClaim, mut job: StepJob) {
    let state = Arc::clone(&job.state);
    let path = claim.path.clone();
    let queued = state
        .worktrees
        .claim_info(&path)
        .is_some_and(|held| held.queued);
    let slot = if queued {
        wait_for_slot(&mut job).await
    } else {
        Ok(None)
    };
    if !claim.start() {
        finish(&state, &job.id, JobState::Cancelled, None).await;
        return;
    }
    let mut phases = Phases {
        job,
        path,
        phase: "Registering",
    };
    let outcome = match slot {
        Ok(_slot) => phases.run(work).await,
        Err(e) => Err(e),
    };
    phases.conclude(outcome).await;
    drop(claim);
}

/// Waits for one of the watcher's slots, which is held until the returned
/// permit is dropped.
async fn wait_for_slot(job: &mut StepJob) -> Result<Option<OwnedSemaphorePermit>, StepError> {
    let slots = job.state.worktrees.slots();
    tokio::select! {
        permit = slots.acquire_owned() => Ok(permit.ok()),
        _ = job.cancel.wait_for(|cancelled| *cancelled) => Err(StepError::Cancelled),
    }
}

/// A running job and the phase it is in. Phases are English on purpose: they
/// are stored, and clients match on them.
struct Phases {
    job: StepJob,
    path: PathBuf,
    phase: &'static str,
}

impl Phases {
    async fn enter(&mut self, phase: &'static str) -> Result<(), StepError> {
        self.phase = phase;
        self.job.phase(phase).await;
        self.job.check_cancelled()
    }

    fn state(&self) -> &Arc<DaemonState> {
        &self.job.state
    }

    async fn edit(&self, edit: impl FnOnce(&mut WorktreeEntry)) -> Result<(), StepError> {
        edit_entry(self.state(), &self.path.to_string_lossy(), edit).await?;
        Ok(())
    }

    async fn checkout(&self) -> Result<Checkout, StepError> {
        Ok(Checkout::load(self.state(), &self.path).await?)
    }

    async fn run(&mut self, work: Work) -> Result<(), StepError> {
        match work {
            Work::Add(plan) => {
                self.create(&plan).await?;
                self.set_up(true).await
            }
            Work::Setup => self.set_up(true).await,
            Work::SetupForDatabase => self.set_up(false).await,
            Work::SwitchDatabase => self.switch_database().await,
        }
    }

    /// Stores how the job ended and finishes it. A worktree whose add was
    /// rolled back has no entry left to update.
    async fn conclude(&mut self, outcome: Result<(), StepError>) {
        let (failure, job_state, message) = match outcome {
            Ok(()) => {
                self.job.phase("Done").await;
                finish(self.state(), &self.job.id, JobState::Succeeded, None).await;
                return;
            }
            Err(StepError::Cancelled) => (INTERRUPTED, JobState::Cancelled, None),
            Err(StepError::Failed(message)) => (self.phase, JobState::Failed, Some(message)),
        };
        let stored = self.edit(|entry| {
            if !matches!(entry.state, WorktreeState::Adding | WorktreeState::Ready) {
                entry.state = WorktreeState::Failed;
                entry.failure = Some(failure.to_owned());
            }
        });
        if let Err(e) = stored.await {
            self.job.warn(&e.to_string()).await;
        }
        let line = message.as_ref().map_or_else(
            || tr!(self.state().lang(), "daemon-create-cancelled"),
            |message| format!("error: {message}"),
        );
        self.job.log(line).await;
        finish(self.state(), &self.job.id, job_state, message).await;
    }

    /// Runs `git worktree add` and registers what it made.
    async fn create(&mut self, plan: &AddPlan) -> Result<(), StepError> {
        let state = Arc::clone(self.state());
        let lang = state.lang();
        let key = self.path.to_string_lossy().into_owned();
        let entered = self.enter("Creating worktree").await;
        let repo_claim = match entered {
            Ok(()) => {
                state
                    .worktrees
                    .claim_repo(&plan.repo, &self.job.cancel)
                    .await
            }
            Err(e) => Err(e),
        };
        let git = Arc::clone(&state.worktrees.git);
        let before = match &repo_claim {
            Ok(_) => git.list(&plan.repo, &state).await.map_err(StepError::from),
            Err(e) => Err(e.clone()),
        };
        let before = match before {
            Ok(before)
                if before.iter().any(|w| w.path == plan.target)
                    || !is_absent_or_empty(&plan.target) =>
            {
                Err(message_of(target_exists(lang, &plan.target)).into())
            }
            other => other,
        };
        let args = match &before {
            Ok(_) => self.add_args(plan).await,
            Err(e) => Err(e.clone()),
        };
        let (before, args) = match (before, args) {
            (Ok(before), Ok(args)) => (before, args),
            (Err(e), _) | (_, Err(e)) => {
                drop_entry(&state, &key).await?;
                return Err(e);
            }
        };
        let added = git.add(&plan.repo, &args, &mut self.job).await;
        let after = git.list(&plan.repo, &state).await?;
        let new = new_worktrees(&before, &after);
        let found = new.iter().find(|w| w.path == plan.target).copied();
        let worktree = match judge(&plan.repo, &plan.target, found, &state).await {
            Added::Complete(worktree) => worktree,
            Added::Gone => {
                drop_entry(&state, &key).await?;
                return Err(added.err().unwrap_or_else(|| {
                    let path = key.as_str();
                    StepError::Failed(tr!(lang, "daemon-worktree-not-created", path = path))
                }));
            }
            Added::Left(message) => {
                drop_entry(&state, &key).await?;
                return Err(StepError::Failed(message));
            }
        };
        self.phase = "Registering";
        self.job.phase(self.phase).await;
        let request = registered(&state, &plan.target)
            .await
            .map_err(message_of)?
            .1
            .request;
        let registered = register(&plan.repo, &worktree, true, &request, &state).await;
        drop(repo_claim);
        registered?;
        match added {
            Err(StepError::Failed(message)) => {
                self.job.warn(&message).await;
                Ok(())
            }
            other => other,
        }
    }

    /// The `git worktree add` arguments: an existing branch is checked out, and
    /// any other is created.
    async fn add_args(&self, plan: &AddPlan) -> Result<Vec<String>, StepError> {
        let path = plan.target.to_string_lossy();
        match &plan.git {
            GitArgs::Raw(args) => Ok(insert_path(args, &path)),
            GitArgs::Branch { name, base } => {
                let state = self.state();
                let git = &state.worktrees.git;
                let found = git.find_branch(&plan.repo, name, state).await?;
                let mut args = Vec::new();
                if found == BranchLookup::Missing {
                    args.extend(["-b".to_owned(), name.clone(), path.into_owned()]);
                    args.extend(base.clone());
                } else {
                    args.extend([path.into_owned(), name.clone()]);
                }
                Ok(args)
            }
        }
    }

    /// Everything after registration, in order. Without `start_worker` a
    /// `worker:` build is skipped.
    async fn set_up(&mut self, start_worker: bool) -> Result<(), StepError> {
        let state = Arc::clone(self.state());
        self.enter("Registering").await?;
        self.apply_project_file().await?;
        self.resolve_auto_mode().await?;

        self.enter("Copying files").await?;
        let checkout = self.checkout().await?;
        files::copy(&mut self.job, &checkout).await?;

        self.enter("Configuring").await?;
        let isolating = database::is_isolating(checkout.entry.request.db.as_ref());
        env::configure(&self.job, &checkout, isolating).await?;

        self.prepare_database(&mut false).await?;

        self.enter("Installing dependencies").await?;
        let checkout = self.checkout().await?;
        let scratch = Scratch(state.dirs.cache.join(format!("worktree-{}", self.job.id)));
        let tools = deps::Toolchain::resolve(&self.job, &checkout, &scratch.0).await?;
        deps::install(&mut self.job, &checkout, &tools).await?;
        deps::copy_processes(&self.job, &checkout).await?;
        self.edit(|entry| entry.state = WorktreeState::Provisioned)
            .await?;

        self.migrate(&tools).await?;

        self.enter(BUILDING).await?;
        let checkout = self.checkout().await?;
        let build = checkout.entry.request.build.clone().unwrap_or_default();
        match &build {
            WorktreeBuild::Worker(name) if !start_worker => {
                let line = tr!(
                    state.lang(),
                    "daemon-worktree-worker-not-started",
                    name = name.as_str()
                );
                self.job.log(line).await;
            }
            _ => deps::build(&mut self.job, &checkout, &tools, &build).await?,
        }
        self.ready().await
    }

    async fn ready(&self) -> Result<(), StepError> {
        self.edit(|entry| {
            entry.state = WorktreeState::Ready;
            entry.failure = None;
            entry.request = WorktreeRequest::default();
        })
        .await
    }

    /// Applies the branch's own `.yerd.toml`, without the keys that belong to
    /// the main checkout's site.
    async fn apply_project_file(&mut self) -> Result<(), StepError> {
        let file = self.path.join(PROJECT_FILE_NAME);
        if file.symlink_metadata().is_err() {
            return Ok(());
        }
        let state = Arc::clone(self.state());
        let prepared = crate::project_file::prepare(&self.path, None, None, &state)
            .await
            .map_err(message_of)?;
        let downloader: Arc<dyn yerd_php::Downloader> =
            Arc::new(crate::network::downloader(&state).await);
        let applied = crate::project_file::apply_in_job(
            &self.job.id,
            prepared,
            &state,
            &downloader,
            &self.job.cancel,
            None,
        );
        match applied.await {
            crate::project_file::Outcome::Done { failed: 0 } => Ok(()),
            crate::project_file::Outcome::Done { failed } => {
                Err(tr!(state.lang(), "daemon-project-items-failed", count = failed).into())
            }
            crate::project_file::Outcome::Cancelled => Err(StepError::Cancelled),
            crate::project_file::Outcome::Fatal(message) => Err(StepError::Failed(message)),
        }
    }

    /// Stores what `auto` means for this worktree, so a resumed job does not
    /// decide differently.
    async fn resolve_auto_mode(&self) -> Result<(), StepError> {
        let checkout = self.checkout().await?;
        let request = &checkout.entry.request;
        if request.db != Some(WorktreeDbMode::Auto) {
            return Ok(());
        }
        let mode = database::resolve_mode(&checkout.repo, &checkout.root, request.db.clone());
        if mode == request.db {
            return Ok(());
        }
        let shown = mode.as_ref().map(ToString::to_string).unwrap_or_default();
        let line = tr!(
            self.state().lang(),
            "daemon-worktree-auto-mode",
            mode = shown
        );
        self.job.log(line).await;
        self.edit(|entry| entry.request.db = mode).await
    }

    /// Gives the worktree its database, unless an earlier run already did.
    async fn prepare_database(&mut self, changed: &mut bool) -> Result<(), StepError> {
        self.enter("Preparing database").await?;
        let checkout = self.checkout().await?;
        let request = &checkout.entry.request;
        if request.database_done {
            return Ok(());
        }
        database::prepare(&mut self.job, &checkout, request.db.as_ref(), changed).await?;
        self.edit(|entry| entry.request.database_done = true).await
    }

    /// Migrates and seeds the worktree's own database where its mode calls for
    /// it. Each artisan command only runs after a fresh look at where `.env`
    /// points.
    async fn migrate(&mut self, tools: &deps::Toolchain) -> Result<(), StepError> {
        let checkout = self.checkout().await?;
        let request = &checkout.entry.request;
        let wanted = request.migrate.unwrap_or(true)
            && database::wants_migrations(&checkout.repo, request.db.as_ref());
        if !wanted {
            return Ok(());
        }
        self.enter(MIGRATING).await?;
        database::guard(&self.job, &checkout).await?;
        let args = ["migrate", "--force", "--no-interaction"];
        tools.artisan(&mut self.job, &checkout.root, &args).await?;
        if request.db == Some(WorktreeDbMode::Reseed) && !request.seed_done {
            database::guard(&self.job, &checkout).await?;
            let args = ["db:seed", "--force", "--no-interaction"];
            tools.artisan(&mut self.job, &checkout.root, &args).await?;
            self.edit(|entry| entry.request.seed_done = true).await?;
        }
        Ok(())
    }

    /// Changes the database of a ready worktree. A switch that fails before it
    /// changed anything leaves the worktree ready with the database it had; a
    /// later failure keeps the request, so setup can finish it.
    async fn switch_database(&mut self) -> Result<(), StepError> {
        let mut changed = false;
        let switched = match self.resolve_auto_mode().await {
            Ok(()) => self.prepare_database(&mut changed).await,
            Err(e) => Err(e),
        };
        if let Err(e) = switched {
            if !changed {
                self.ready().await?;
            }
            return Err(e);
        }
        let checkout = self.checkout().await?;
        let job_dir = format!("worktree-{}", self.job.id);
        let scratch = Scratch(self.state().dirs.cache.join(job_dir));
        let request = &checkout.entry.request;
        if request.migrate.unwrap_or(true)
            && database::wants_migrations(&checkout.repo, request.db.as_ref())
        {
            self.phase = MIGRATING;
            let tools = deps::Toolchain::resolve(&self.job, &checkout, &scratch.0).await?;
            self.migrate(&tools).await?;
        }
        self.ready().await
    }
}

/// A job's temporary folder, deleted when the job is done with it.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(all(test, unix))]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests;
