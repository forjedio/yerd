//! Git worktrees of Laravel sites, each served as its own site.
//!
//! [`provision`] adds, registers and sets a worktree up as a job and
//! [`remove`] takes one away. Both decide with the pure rules in
//! [`yerd_core::worktree`], keep their registry in `yerd.toml` and reach the
//! outside world through the traits in [`ports`]. [`WorktreeManager`] makes
//! sure only one of them works on a worktree at a time. [`watch`] picks up what
//! was done with git alone.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::watch::{channel, Receiver, Sender};
use tokio::sync::Semaphore;
use tokio::time::Instant;
use yerd_ipc::JobId;

mod database;
mod deps;
mod env;
#[cfg(test)]
pub(crate) mod fakes;
mod files;
pub mod git;
pub mod ports;
pub mod provision;
pub mod remove;
pub mod watch;

use ports::{Databases, Git, StepError, StepRunner};
use yerd_config::{Config, WorktreeDatabaseRef, WorktreeEntry};
use yerd_core::worktree::{WorktreeLocation, WorktreeState};
use yerd_core::{Language, Site, SiteKind, SiteRouter};
use yerd_i18n::tr;
use yerd_ipc::{
    ErrorCode, JobState, KeptWorktreeDatabase, Response, SiteWorktree, WorktreeAddSpec,
    WorktreeDatabaseName, WorktreeInfo, WorktreeProvision,
};

use crate::state::DaemonState;

/// What `failure` says when a setup was cancelled or died with the daemon.
pub const INTERRUPTED: &str = "interrupted";

/// How many worktrees found by the watcher are set up at once.
const WATCHER_SLOTS: usize = 2;

/// The shortest and longest a reply is held, in seconds.
const WAIT_LIMITS: (u32, u32) = (1, 1800);

/// Where commands are looked up.
#[derive(Debug, Clone)]
pub enum UserPath {
    /// The `PATH` of the user's login shell.
    LoginShell,
    /// These folders, so tests never start the user's shell.
    Fixed(Vec<PathBuf>),
}

impl UserPath {
    /// The folders on the path.
    pub async fn dirs(&self) -> Vec<PathBuf> {
        match self {
            Self::LoginShell => crate::tools::external::resolve_user_path()
                .await
                .unwrap_or_default(),
            Self::Fixed(dirs) => dirs.clone(),
        }
    }
}

/// Who works on a worktree right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimInfo {
    /// The job that holds it, if a job does.
    pub job_id: Option<JobId>,
    /// Whether that job is still waiting for a watcher slot, so a request from
    /// the user may replace it.
    pub queued: bool,
    token: u64,
}

#[derive(Debug, Default)]
struct Claims {
    paths: BTreeMap<PathBuf, ClaimInfo>,
    repos: BTreeSet<PathBuf>,
    next_token: u64,
}

/// The claims on worktrees and repositories, the watcher's slots, and the
/// side effects worktree jobs use.
pub struct WorktreeManager {
    /// Git.
    pub git: Arc<dyn Git>,
    /// Every other command.
    pub steps: Arc<dyn StepRunner>,
    /// The SQL engines.
    pub databases: Arc<dyn Databases>,
    /// Where commands are looked up.
    pub user_path: UserPath,
    claims: Mutex<Claims>,
    released: Sender<u64>,
    slots: Arc<Semaphore>,
    /// Held while an add picks its folder and stores its entry, so two adds
    /// never pick the same one.
    pub(crate) planning: tokio::sync::Mutex<()>,
    /// What the watcher remembers. Held for a whole sweep.
    scans: tokio::sync::Mutex<watch::Scans>,
}

impl WorktreeManager {
    /// A manager over the given side effects, with nothing claimed.
    #[must_use]
    pub fn new(
        git: Arc<dyn Git>,
        steps: Arc<dyn StepRunner>,
        databases: Arc<dyn Databases>,
        user_path: UserPath,
    ) -> Self {
        Self {
            git,
            steps,
            databases,
            user_path,
            claims: Mutex::default(),
            released: channel(0).0,
            slots: Arc::new(Semaphore::new(WATCHER_SLOTS)),
            planning: tokio::sync::Mutex::new(()),
            scans: tokio::sync::Mutex::default(),
        }
    }

    /// The manager the daemon runs with.
    #[must_use]
    pub fn production() -> Self {
        Self::new(
            Arc::new(git::RealGit::new(UserPath::LoginShell)),
            Arc::new(ports::ProcessSteps),
            Arc::new(crate::db_clone::EngineDatabases),
            UserPath::LoginShell,
        )
    }

    /// Who holds `path`, if anyone.
    pub fn claim_info(&self, path: &Path) -> Option<ClaimInfo> {
        self.lock().paths.get(path).cloned()
    }

    /// Whether an add is running git in `repo`, so an entry git lists there may
    /// not be registered yet.
    pub fn repo_busy(&self, repo: &Path) -> bool {
        self.lock().repos.contains(repo)
    }

    /// Claims `path` until the returned guard is dropped, or `None` while
    /// something else holds it.
    pub fn claim(
        self: &Arc<Self>,
        path: &Path,
        job_id: Option<JobId>,
        queued: bool,
    ) -> Option<PathClaim> {
        let mut claims = self.lock();
        if claims.paths.contains_key(path) {
            return None;
        }
        Some(self.insert(&mut claims, path, job_id, queued))
    }

    /// [`Self::claim`] that also takes `path` over from a queued job, whose id
    /// is returned. That job finds out from [`PathClaim::start`].
    pub fn claim_or_replace_queued(
        self: &Arc<Self>,
        path: &Path,
        job_id: JobId,
    ) -> Option<(PathClaim, Option<JobId>)> {
        let mut claims = self.lock();
        let replaced = match claims.paths.get(path) {
            Some(held) if !held.queued => return None,
            Some(held) => held.job_id.clone(),
            None => None,
        };
        let claim = self.insert(&mut claims, path, Some(job_id), false);
        Some((claim, replaced))
    }

    fn insert(
        self: &Arc<Self>,
        claims: &mut Claims,
        path: &Path,
        job_id: Option<JobId>,
        queued: bool,
    ) -> PathClaim {
        claims.next_token += 1;
        let token = claims.next_token;
        let info = ClaimInfo {
            job_id,
            queued,
            token,
        };
        claims.paths.insert(path.to_path_buf(), info);
        PathClaim {
            manager: Arc::clone(self),
            path: path.to_path_buf(),
            token,
        }
    }

    /// Claims `repo` for running `git worktree add` in it, waiting for another
    /// add to finish with it first.
    pub async fn claim_repo(
        self: &Arc<Self>,
        repo: &Path,
        cancel: &Receiver<bool>,
    ) -> Result<RepoClaim, StepError> {
        let mut released = self.released.subscribe();
        let mut cancel = cancel.clone();
        loop {
            released.borrow_and_update();
            if *cancel.borrow_and_update() {
                return Err(StepError::Cancelled);
            }
            if self.lock().repos.insert(repo.to_path_buf()) {
                return Ok(RepoClaim {
                    manager: Arc::clone(self),
                    repo: repo.to_path_buf(),
                });
            }
            tokio::select! {
                _ = released.changed() => {}
                changed = cancel.changed() => {
                    if changed.is_err() {
                        return Err(StepError::Cancelled);
                    }
                }
            }
        }
    }

    /// Waits until nothing holds `path`.
    pub async fn wait_released(&self, path: &Path) {
        let mut released = self.released.subscribe();
        loop {
            released.borrow_and_update();
            if self.claim_info(path).is_none() || released.changed().await.is_err() {
                return;
            }
        }
    }

    /// The slots setups started by the watcher share.
    pub(crate) fn slots(&self) -> Arc<Semaphore> {
        Arc::clone(&self.slots)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Claims> {
        self.claims.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn announce_release(&self) {
        self.released.send_modify(|count| *count += 1);
    }
}

/// A claim on one worktree, released on drop.
pub struct PathClaim {
    manager: Arc<WorktreeManager>,
    path: PathBuf,
    token: u64,
}

impl PathClaim {
    /// Marks a queued claim as running. `false` when a request from the user
    /// has taken the worktree over, and the job must stop.
    pub fn start(&self) -> bool {
        let mut claims = self.manager.lock();
        match claims.paths.get_mut(&self.path) {
            Some(held) if held.token == self.token => {
                held.queued = false;
                true
            }
            _ => false,
        }
    }
}

impl Drop for PathClaim {
    fn drop(&mut self) {
        let mut claims = self.manager.lock();
        if claims
            .paths
            .get(&self.path)
            .is_some_and(|held| held.token == self.token)
        {
            claims.paths.remove(&self.path);
        }
        drop(claims);
        self.manager.announce_release();
    }
}

/// A claim on a repository from [`WorktreeManager::claim_repo`], released on
/// drop.
pub struct RepoClaim {
    manager: Arc<WorktreeManager>,
    repo: PathBuf,
}

impl Drop for RepoClaim {
    fn drop(&mut self) {
        self.manager.lock().repos.remove(&self.repo);
        self.manager.announce_release();
    }
}

/// Handles `Request::WorktreeAdd`, holding the reply until setup ends or the
/// timeout passes when the request says to wait.
pub async fn add(spec: WorktreeAddSpec, state: &Arc<DaemonState>) -> Response {
    let (wait, timeout_seconds) = (spec.wait, spec.timeout_seconds);
    let started = provision::add(spec, state).await;
    if !wait {
        return started;
    }
    match started {
        Response::WorktreeProvision { provision } => match provision.path {
            Some(path) => follow(&path, provision.job_id, timeout_seconds, state).await,
            None => Response::WorktreeProvision { provision },
        },
        refusal => refusal,
    }
}

/// Handles `Request::WorktreeWait`. A worktree Yerd has not noticed yet is
/// looked for first, so this works right after a plain `git worktree add`.
pub async fn wait(path: &Path, timeout_seconds: u32, state: &Arc<DaemonState>) -> Response {
    follow(&registry_path(path), None, timeout_seconds, state).await
}

/// Waits until no job works on the worktree at `root` and its state is final.
/// `job` is the one that set it up, if known. The entry is read after the claim
/// is gone, because a job stores its outcome first.
async fn follow(
    root: &Path,
    mut job: Option<JobId>,
    timeout_seconds: u32,
    state: &Arc<DaemonState>,
) -> Response {
    let (shortest, longest) = WAIT_LIMITS;
    let limit = Duration::from_secs(timeout_seconds.clamp(shortest, longest).into());
    let deadline = Instant::now() + limit;
    loop {
        if let Some(held) = state.worktrees.claim_info(root) {
            job = held.job_id.or(job);
            let released = state.worktrees.wait_released(root);
            if tokio::time::timeout_at(deadline, released).await.is_err() {
                return timed_out(root, job, state).await;
            }
            continue;
        }
        let refusal = match registered(state, root).await {
            Ok((_, entry)) if is_final(entry.state) => {
                return settled(root, &entry, job, state).await;
            }
            Ok(_) => None,
            Err(refusal) => Some(refusal),
        };
        if let (Some(refusal), Some(job)) = (&refusal, &job) {
            return match outcome(job, state).await {
                (Some(message), output) => {
                    provision_reply(root, WorktreeState::Failed, Some(job), output, message)
                }
                (None, _) => refusal.clone(),
            };
        }
        let swept = watch::sweep(state).await;
        if let Some(refusal) = refusal {
            let known = registered(state, root).await.is_ok() || swept.unsettled.contains(root);
            if !known {
                return refusal;
            }
        }
        if Instant::now() >= deadline {
            return timed_out(root, job, state).await;
        }
        tokio::time::sleep_until(deadline.min(Instant::now() + watch::SETTLE_GAP)).await;
    }
}

fn is_final(state: WorktreeState) -> bool {
    !matches!(
        state,
        WorktreeState::Adding | WorktreeState::Pending | WorktreeState::Provisioned
    )
}

/// A job's error, if it failed, and its log.
async fn outcome(job: &str, state: &DaemonState) -> (Option<String>, Vec<String>) {
    match state.jobs.poll(job, 0).await {
        Response::JobProgress {
            state: JobState::Failed,
            error,
            log,
            ..
        } => (Some(error.unwrap_or_default()), log),
        Response::JobProgress { log, .. } => (None, log),
        _ => (None, Vec::new()),
    }
}

/// The reply for a worktree no job works on, with what to do next unless it is
/// ready.
async fn settled(
    root: &Path,
    entry: &WorktreeEntry,
    job: Option<JobId>,
    state: &DaemonState,
) -> Response {
    let lang = state.lang();
    let path = root.display().to_string();
    let (error, output) = match &job {
        Some(job) => outcome(job, state).await,
        None => (None, Vec::new()),
    };
    let step = entry.failure.as_deref().unwrap_or(INTERRUPTED);
    let note = match entry.state {
        WorktreeState::Ready => String::new(),
        WorktreeState::NeedsSetup => tr!(lang, "daemon-worktree-note-needs-setup", path = path),
        WorktreeState::Missing => tr!(lang, "daemon-worktree-folder-missing", path = path),
        _ if step == INTERRUPTED => tr!(lang, "daemon-worktree-note-interrupted", path = path),
        _ => match error {
            Some(error) => tr!(
                lang,
                "daemon-worktree-note-failed-with",
                step = step,
                path = path,
                error = error
            ),
            None => tr!(
                lang,
                "daemon-worktree-note-failed",
                step = step,
                path = path
            ),
        },
    };
    let mut reply = provision_of(root, entry.state, job.as_ref(), output, note);
    reply.provisioned |= entry.state == WorktreeState::Failed
        && matches!(
            entry.failure.as_deref(),
            Some(provision::MIGRATING | provision::BUILDING)
        );
    Response::WorktreeProvision {
        provision: Box::new(reply),
    }
}

/// The reply once the time is up while setup is still going on.
async fn timed_out(root: &Path, job: Option<JobId>, state: &DaemonState) -> Response {
    let entry = registered(state, root).await.ok();
    let stored = entry.map_or(WorktreeState::Adding, |(_, entry)| entry.state);
    let output = match &job {
        Some(job) => outcome(job, state).await.1,
        None => Vec::new(),
    };
    let note = tr!(
        state.lang(),
        "daemon-worktree-note-running",
        path = root.display().to_string()
    );
    provision_reply(root, stored, job.as_ref(), output, note)
}

fn provision_reply(
    root: &Path,
    state: WorktreeState,
    job: Option<&JobId>,
    output: Vec<String>,
    note: String,
) -> Response {
    Response::WorktreeProvision {
        provision: Box::new(provision_of(root, state, job, output, note)),
    }
}

fn provision_of(
    root: &Path,
    state: WorktreeState,
    job: Option<&JobId>,
    output: Vec<String>,
    note: String,
) -> WorktreeProvision {
    WorktreeProvision {
        provisioned: matches!(state, WorktreeState::Provisioned | WorktreeState::Ready),
        ready: state == WorktreeState::Ready,
        state,
        job_id: job.cloned(),
        path: Some(root.to_path_buf()),
        output,
        note: Some(note).filter(|note| !note.is_empty()),
    }
}

/// Handles `Request::ListWorktrees` from the registry alone; git is not run.
pub async fn list(site: Option<&str>, state: &DaemonState) -> Response {
    let cfg = state.config.lock().await;
    let router = state.router.read().await;
    let repo = match site {
        None => None,
        Some(site) => match router.get(site) {
            Some(parent) => Some(registry_path(parent.document_root())),
            None => {
                return error(
                    ErrorCode::NotFound,
                    tr!(state.lang(), "daemon-mutate-no-site", name = site),
                )
            }
        },
    };
    let wanted = |of: &str| repo.as_ref().map_or(true, |repo| repo == Path::new(of));
    let parents = Parents::new(&cfg, &router);
    let worktrees = cfg
        .worktrees
        .iter()
        .filter(|(_, entry)| wanted(&entry.repo))
        .map(|(key, entry)| WorktreeInfo {
            path: PathBuf::from(key),
            site: Some(Path::new(key))
                .filter(|_| entry.state != WorktreeState::Missing)
                .and_then(|root| served_at(&router, root))
                .map(|site| site.name().to_owned()),
            domain: entry.domain.to_fqdn(router.config().tld()),
            worktree: parents.describe(entry),
            failure: entry.failure.clone(),
        })
        .collect();
    let in_use = |database: &WorktreeDatabaseRef| {
        let mut entries = cfg.worktrees.values();
        entries.any(|entry| entry.database.as_ref() == Some(database))
    };
    let kept_databases = cfg
        .worktree_databases
        .iter()
        .filter(|record| record.complete && wanted(&record.repo) && !in_use(&record.database))
        .map(|record| KeptWorktreeDatabase {
            parent: parents.of(&record.repo),
            branch: record.branch.clone(),
            database: database_wire(&record.database),
        })
        .collect();
    Response::Worktrees {
        worktrees,
        kept_databases,
        location: cfg.worktree_location,
    }
}

/// What the site list says about each registered worktree, by its folder.
pub(crate) fn describe_all(cfg: &Config, router: &SiteRouter) -> BTreeMap<PathBuf, SiteWorktree> {
    let parents = Parents::new(cfg, router);
    cfg.worktrees
        .iter()
        .map(|(key, entry)| (PathBuf::from(key), parents.describe(entry)))
        .collect()
}

/// Refreshes `worktree_sites` from `cfg`. Called with the config lock held,
/// after every save that changed the registry or the routing.
pub(crate) async fn publish_sites(cfg: &Config, state: &DaemonState) {
    let described = describe_all(cfg, &*state.router.read().await);
    *state.worktree_sites.write().await = described;
}

/// The names of the sites served from the main checkouts in the registry.
struct Parents(BTreeMap<String, String>);

impl Parents {
    /// Looks every repository up once. Document roots are compared as they are
    /// before any symlink is followed, since the site list is polled.
    fn new(cfg: &Config, router: &SiteRouter) -> Self {
        let worktrees = cfg.worktrees.values().map(|entry| &entry.repo);
        let databases = cfg.worktree_databases.iter().map(|record| &record.repo);
        let repos: BTreeSet<&String> = worktrees.chain(databases).collect();
        let named = |repo: &String| {
            let root = Path::new(repo);
            let site = crate::mutate::site_at(cfg, router, repo)
                .filter(|site| router.get(site.name()).is_some())
                .or_else(|| served_at(router, root))?;
            Some((repo.clone(), site.name().to_owned()))
        };
        Self(repos.into_iter().filter_map(named).collect())
    }

    fn of(&self, repo: &str) -> Option<String> {
        self.0.get(repo).cloned()
    }

    /// What the clients are told about a registered worktree.
    fn describe(&self, entry: &WorktreeEntry) -> SiteWorktree {
        SiteWorktree {
            parent: self.of(&entry.repo),
            branch: entry.branch.clone(),
            state: entry.state,
            created_by_yerd: entry.created,
            database: entry.database.as_ref().map(database_wire),
        }
    }
}

fn database_wire(database: &WorktreeDatabaseRef) -> WorktreeDatabaseName {
    WorktreeDatabaseName {
        service: database.service.clone(),
        name: database.name.clone(),
    }
}

/// Handles `Request::SetWorktreeLocation`. Only later adds are affected.
pub async fn set_location(location: WorktreeLocation, state: &DaemonState) -> Response {
    let mut cfg = state.config.lock().await;
    let mut new = cfg.clone();
    new.worktree_location = location;
    if let Err(e) = new.save(&state.config_path) {
        return error(
            ErrorCode::Internal,
            tr!(
                state.lang(),
                "daemon-ipc-config-save-failed",
                error = e.to_string()
            ),
        );
    }
    *cfg = new;
    tracing::info!(?location, "set worktree location");
    Response::Ok
}

/// A registered worktree with the sites around it, as they are right now.
struct Checkout {
    /// The registry key: the worktree's canonical folder.
    key: String,
    /// [`Self::key`] as a path.
    root: PathBuf,
    /// The main checkout.
    repo: PathBuf,
    /// The site that serves the worktree.
    site: Site,
    /// The main checkout's site.
    parent: Site,
    /// The worktree's own domain with the TLD.
    host: String,
    /// The registry entry.
    entry: WorktreeEntry,
}

impl Checkout {
    async fn load(state: &DaemonState, path: &Path) -> Result<Self, String> {
        let lang = state.lang();
        let (key, entry) = registered(state, path).await.map_err(message_of)?;
        let router = state.router.read().await;
        let site = served_at(&router, path)
            .ok_or_else(|| tr!(lang, "daemon-worktree-not-served", path = key.as_str()))?;
        let repo = PathBuf::from(&entry.repo);
        let parent = served_at(&router, &repo).ok_or_else(|| {
            tr!(
                lang,
                "daemon-worktree-no-parent",
                path = entry.repo.as_str()
            )
        })?;
        Ok(Self {
            key,
            root: path.to_path_buf(),
            repo,
            site,
            parent,
            host: entry.domain.to_fqdn(router.config().tld()),
            entry,
        })
    }
}

/// The site served from the folder `root`, the linked one when there are two.
pub(crate) fn served_at(router: &SiteRouter, root: &Path) -> Option<Site> {
    let mut sites: Vec<&Site> = router
        .iter()
        .filter(|site| {
            site.document_root() == root
                || std::fs::canonicalize(site.document_root()).is_ok_and(|path| path == root)
        })
        .collect();
    sites.sort_by_key(|site| site.kind() != SiteKind::Linked);
    sites.first().copied().cloned()
}

/// `path` as the registry spells it: canonical while it exists, as given once
/// the folder is gone.
pub(crate) fn registry_path(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// The registry key and entry of the worktree at `path`, or the `NotFound`
/// reply.
pub(crate) async fn registered(
    state: &DaemonState,
    path: &Path,
) -> Result<(String, WorktreeEntry), Response> {
    let key = path.to_string_lossy().into_owned();
    let entry = state.config.lock().await.worktrees.get(&key).cloned();
    match entry {
        Some(entry) => Ok((key, entry)),
        None => Err(error(
            ErrorCode::NotFound,
            tr!(
                state.lang(),
                "daemon-worktree-not-registered",
                path = key.as_str()
            ),
        )),
    }
}

/// Edits the registry entry of `key` and saves the config. Does nothing when
/// the worktree is not registered. Only for what routing does not depend on:
/// the site list is not rebuilt.
pub(crate) async fn edit_entry(
    state: &DaemonState,
    key: &str,
    edit: impl FnOnce(&mut WorktreeEntry),
) -> Result<(), String> {
    edit_registry(state, |worktrees| {
        if let Some(entry) = worktrees.get_mut(key) {
            edit(entry);
        }
    })
    .await
}

/// Edits the registry and saves the config, with the limits of
/// [`edit_entry`].
pub(crate) async fn edit_registry(
    state: &DaemonState,
    edit: impl FnOnce(&mut BTreeMap<String, WorktreeEntry>),
) -> Result<(), String> {
    let mut cfg = state.config.lock().await;
    let mut new = cfg.clone();
    edit(&mut new.worktrees);
    if new.worktrees == cfg.worktrees {
        return Ok(());
    }
    new.save(&state.config_path).map_err(|e| {
        tr!(
            state.lang(),
            "daemon-ipc-config-save-failed",
            error = e.to_string()
        )
    })?;
    *cfg = new;
    publish_sites(&cfg, state).await;
    Ok(())
}

fn error(code: ErrorCode, message: String) -> Response {
    Response::Error { code, message }
}

fn message_of(response: Response) -> String {
    crate::db_admin::error_message(response)
}

/// The refusal for a worktree another job works on.
fn in_progress(lang: Language, path: &Path) -> Response {
    error(
        ErrorCode::AlreadyExists,
        tr!(
            lang,
            "daemon-worktree-in-progress",
            path = path.display().to_string()
        ),
    )
}

/// Whether `path` stays inside `root` once every symlink in it is followed.
/// The last parts may not exist yet. `root` must be canonical.
fn resolves_inside(root: &Path, path: &Path) -> bool {
    resolve(path).is_some_and(|resolved| resolved.starts_with(root))
}

/// `path` with its longest existing part canonicalised. `None` when the rest
/// holds a `..` or a dangling symlink, which cannot be resolved.
fn resolve(path: &Path) -> Option<PathBuf> {
    let existing = path
        .ancestors()
        .find(|part| part.symlink_metadata().is_ok())?;
    let rest = path.strip_prefix(existing).ok()?;
    let plain = rest
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)));
    let base = std::fs::canonicalize(existing).ok()?;
    if rest.as_os_str().is_empty() {
        return Some(base);
    }
    plain.then(|| base.join(rest))
}
