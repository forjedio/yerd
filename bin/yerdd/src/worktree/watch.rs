//! Notices worktrees that come and go without Yerd, and brings the registry in
//! step with git.
//!
//! [`run`] watches `.git/worktrees` of every Laravel site served from a main
//! checkout, or `.git` while that folder does not exist, and looks again every
//! [`POLL`], since deleting a worktree's folder touches neither. Each look is a
//! [`sweep`]. It first takes a cheap [`Snapshot`] of every repository and only
//! asks git when that differs from the last one git answered for.
//!
//! What to do is decided by [`plan_reconcile`]. A new worktree is set up once
//! git has stopped changing it, which takes two equal [`Reading`]s
//! [`SETTLE_GAP`] apart, so a sweep never waits.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use notify_debouncer_mini::{new_debouncer, DebounceEventResult};
use tokio::sync::watch;
use yerd_config::{Config, WorktreeEntry, WorktreeRequest};
use yerd_core::worktree::git::GitWorktree;
use yerd_core::worktree::plan::{
    plan_reconcile, ReconcileAction, ReconcileInput, RegisteredWorktree,
};
use yerd_core::worktree::{WorktreeAddition, WorktreeState};
use yerd_core::{SiteKind, SiteRouter};

use super::{git, message_of, provision, INTERRUPTED};
use crate::mutate::{apply_forget_worktree, apply_register_worktree, RegisterWorktree};
use crate::state::DaemonState;

/// How long a burst of file events is collected before a sweep.
const DEBOUNCE: Duration = Duration::from_millis(500);

/// How often to look without an event.
const POLL: Duration = Duration::from_secs(60);

/// How far apart two equal readings have to be for a checkout to count as
/// complete.
pub(super) const SETTLE_GAP: Duration = Duration::from_millis(500);

/// How long an unfinished checkout is looked at every [`SETTLE_GAP`]. After
/// that it has to wait for the next [`POLL`], and one whose job is gone counts
/// as abandoned.
const SETTLE_LIMIT: Duration = Duration::from_secs(60);

/// How often one sweep goes over a repository while its own changes lead to
/// more.
const MAX_ROUNDS: usize = 5;

/// What the sweeps remember of each repository.
#[derive(Default)]
pub(crate) struct Scans(BTreeMap<PathBuf, RepoScan>);

#[derive(Default)]
struct RepoScan {
    /// The last snapshot that needs nothing more done.
    seen: Option<Snapshot>,
    /// The worktrees git may still be working on.
    unsettled: BTreeMap<PathBuf, Unsettled>,
}

/// What can be learned of a repository without running git.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Snapshot {
    /// The names in `.git/worktrees`.
    names: BTreeSet<OsString>,
    registered: Vec<Registered>,
    has_parent: bool,
    repo_busy: bool,
}

/// What can change about a registered worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Registered {
    path: PathBuf,
    folder_present: bool,
    marker_present: bool,
    busy: bool,
    /// Git's `HEAD` for it, which changes when another branch is checked out.
    head: Option<String>,
}

/// The parts of git's admin directory for a worktree that change while git
/// works on it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Reading {
    initializing: bool,
    index_locked: bool,
    head: Option<String>,
    index: Option<(SystemTime, u64)>,
}

impl Reading {
    fn take(repo: &Path, worktree: &Path) -> Option<Self> {
        let admin = git::admin_dir(repo, worktree)?;
        let text = |name: &str| std::fs::read_to_string(admin.join(name)).ok();
        let lock = GitWorktree {
            locked: text("locked").map(|reason| reason.trim().to_owned()),
            ..GitWorktree::default()
        };
        let index = std::fs::metadata(admin.join("index")).ok();
        Some(Self {
            initializing: lock.is_initializing(),
            index_locked: admin.join("index.lock").exists(),
            head: text("HEAD"),
            index: index.and_then(|found| Some((found.modified().ok()?, found.len()))),
        })
    }

    fn is_complete(&self) -> bool {
        !self.initializing && !self.index_locked && self.head.is_some()
    }
}

/// A worktree git may still be working on.
#[derive(Debug, Clone)]
struct Unsettled {
    reading: Reading,
    /// When the reading was first this one.
    since: Instant,
    /// When to try again after acting on it failed.
    retry_at: Option<Instant>,
}

impl Unsettled {
    fn new(reading: Reading, now: Instant) -> Self {
        Self {
            reading,
            since: now,
            retry_at: None,
        }
    }

    fn reread(&mut self, reading: Reading, now: Instant) {
        if reading != self.reading {
            *self = Self::new(reading, now);
        }
    }

    /// Whether git has stopped. `orphaned` is an add whose job died: git may
    /// have died with it, and then its locks stay forever.
    fn is_settled(&self, now: Instant, orphaned: bool) -> bool {
        let unchanged = now.duration_since(self.since);
        if self.retry_at.is_some_and(|at| now < at) {
            return false;
        }
        if self.reading.is_complete() {
            unchanged >= SETTLE_GAP
        } else {
            orphaned && unchanged >= SETTLE_LIMIT
        }
    }

    /// Whether to look again after [`SETTLE_GAP`] instead of at the next poll.
    fn is_fresh(&self, now: Instant) -> bool {
        self.retry_at.is_none() && now.duration_since(self.since) <= SETTLE_LIMIT + SETTLE_GAP
    }
}

/// What a [`sweep`] leaves to do.
pub struct Swept {
    /// The folders to watch.
    dirs: HashSet<PathBuf>,
    /// How long until the next sweep when no event comes first.
    next: Duration,
    /// The worktrees git knows that are not registered or not settled yet.
    pub(super) unsettled: BTreeSet<PathBuf>,
}

/// Runs the watcher until shutdown. The first sweep also settles what an
/// earlier daemon left behind. Without file events the poll still works.
pub async fn run(state: Arc<DaemonState>, mut shutdown: watch::Receiver<bool>) {
    let (tx, mut events) = tokio::sync::mpsc::unbounded_channel::<()>();
    let mut debouncer = new_debouncer(DEBOUNCE, move |_: DebounceEventResult| {
        let _ = tx.send(());
    })
    .map_err(|e| tracing::warn!(error = %e, "worktree file events unavailable; polling only"))
    .ok();
    let mut watched = HashSet::new();
    while !*shutdown.borrow() {
        let swept = sweep(&state).await;
        if let Some(debouncer) = debouncer.as_mut() {
            crate::fs_watch::reconcile(debouncer.watcher(), &mut watched, &swept.dirs);
        }
        tokio::select! {
            Some(()) = events.recv() => {}
            () = tokio::time::sleep(swept.next) => {}
            _ = shutdown.changed() => {}
        }
    }
}

/// Looks at every repository once and acts on what changed.
pub async fn sweep(state: &Arc<DaemonState>) -> Swept {
    let mut scans = state.worktrees.scans.lock().await;
    let repos = repos(state).await;
    scans.0.retain(|repo, _| repos.contains_key(repo));
    let mut swept = Swept {
        dirs: HashSet::new(),
        next: POLL,
        unsettled: BTreeSet::new(),
    };
    for (repo, parent) in repos {
        let scan = scans.0.entry(repo.clone()).or_default();
        for _ in 0..MAX_ROUNDS {
            match round(&repo, parent.as_deref(), scan, state).await {
                Ok(true) => {}
                Ok(false) => break,
                Err(message) => {
                    tracing::warn!(repo = %repo.display(), error = %message, "worktree scan incomplete; retrying");
                    break;
                }
            }
        }
        if let Ok(common) = git::common_dir(&repo) {
            let worktrees = common.join("worktrees");
            swept.dirs.insert(if worktrees.is_dir() {
                worktrees
            } else {
                common
            });
        }
        let now = Instant::now();
        if scan.unsettled.values().any(|held| held.is_fresh(now)) {
            swept.next = SETTLE_GAP;
        }
        swept.unsettled.extend(scan.unsettled.keys().cloned());
    }
    swept
}

/// Every repository to look at, with the site served from its main checkout:
/// those of Laravel sites, and those in the registry, so a worktree outlives
/// its parent site. Laravel is detected here and not taken from the last
/// rebuild, which may have run while the disk was unplugged.
async fn repos(state: &DaemonState) -> BTreeMap<PathBuf, Option<String>> {
    let mut repos: BTreeMap<PathBuf, Option<String>> = {
        let cfg = state.config.lock().await;
        let entries = cfg.worktrees.values();
        entries
            .map(|entry| (PathBuf::from(&entry.repo), None))
            .collect()
    };
    let router = state.router.read().await;
    for site in router.iter() {
        if !crate::laravel_detect::is_laravel(site.document_root()) {
            continue;
        }
        let Ok(root) = std::fs::canonicalize(site.document_root()) else {
            continue;
        };
        if !git::is_main_checkout(&root) {
            continue;
        }
        let parent = repos.entry(root).or_default();
        if parent.is_none() || site.kind() == SiteKind::Linked {
            *parent = Some(site.name().to_owned());
        }
    }
    repos
}

/// One repository as the registry, the claims and the disk show it.
struct View {
    entries: BTreeMap<String, WorktreeEntry>,
    registered: Vec<RegisteredWorktree>,
    scanned_before: bool,
    snapshot: Snapshot,
}

impl View {
    /// The registry is read before the claims. A job stores its last state
    /// before it lets go, so an entry seen without a claim is either settled or
    /// has changed by the time [`commit`] compares it again.
    async fn take(repo: &Path, has_parent: bool, state: &DaemonState) -> Self {
        let repo_key = repo.to_string_lossy();
        let (entries, scanned_before) = {
            let cfg = state.config.lock().await;
            let own = cfg.worktrees.iter().filter(|(_, e)| e.repo == repo_key);
            let entries: BTreeMap<_, _> = own.map(|(k, e)| (k.clone(), e.clone())).collect();
            (entries, cfg.scanned_repos.contains(repo_key.as_ref()))
        };
        let registered: Vec<RegisteredWorktree> = entries
            .iter()
            .map(|(key, entry)| {
                let path = PathBuf::from(key);
                RegisteredWorktree {
                    branch: entry.branch.clone(),
                    state: entry.state,
                    link_created: entry.added.contains(&WorktreeAddition::Link),
                    folder_present: path.is_dir(),
                    marker_present: git::has_marker(repo, &path),
                    busy: state.worktrees.claim_info(&path).is_some(),
                    path,
                }
            })
            .collect();
        let names = git::common_dir(repo)
            .and_then(|common| std::fs::read_dir(common.join("worktrees")))
            .map(|entries| entries.flatten().map(|entry| entry.file_name()).collect())
            .unwrap_or_default();
        let snapshot = Snapshot {
            names,
            registered: registered
                .iter()
                .map(|w| Registered {
                    path: w.path.clone(),
                    folder_present: w.folder_present,
                    marker_present: w.marker_present,
                    busy: w.busy,
                    head: git::head(repo, &w.path),
                })
                .collect(),
            has_parent,
            repo_busy: state.worktrees.repo_busy(repo),
        };
        Self {
            entries,
            registered,
            scanned_before,
            snapshot,
        }
    }

    fn is_adding(&self, path: &Path) -> bool {
        let found = self.registered.iter().find(|w| w.path == path);
        found.is_some_and(|w| w.state == WorktreeState::Adding)
    }

    /// Whether `worktree` has to settle before anything is done with it.
    fn has_to_settle(&self, worktree: &GitWorktree) -> bool {
        match self.registered.iter().find(|w| w.path == worktree.path) {
            Some(known) => known.state == WorktreeState::Adding && !known.busy,
            None => self.snapshot.has_parent && worktree.path.is_dir(),
        }
    }
}

/// Goes over one repository. `true` when it changed something, so it has to be
/// looked at again; the snapshot is only remembered once it has not.
async fn round(
    repo: &Path,
    parent: Option<&str>,
    scan: &mut RepoScan,
    state: &Arc<DaemonState>,
) -> Result<bool, String> {
    let now = Instant::now();
    let view = View::take(repo, parent.is_some(), state).await;
    for (path, held) in &mut scan.unsettled {
        if let Some(reading) = Reading::take(repo, path) {
            held.reread(reading, now);
        }
    }
    let settled = scan
        .unsettled
        .iter()
        .any(|(path, held)| held.is_settled(now, view.is_adding(path)));
    let waiting = settled && !view.snapshot.repo_busy;
    if scan.seen.as_ref() == Some(&view.snapshot) && !waiting {
        return Ok(false);
    }
    scan.seen = None;
    let listed = match state.worktrees.git.list(repo, state).await {
        Ok(listed) => listed,
        Err(e) => {
            tracing::debug!(repo = %repo.display(), error = %e, "main checkout not reachable");
            return Ok(false);
        }
    };
    if !listed
        .first()
        .is_some_and(|main| main.path == repo && !main.bare)
    {
        scan.unsettled.clear();
        scan.seen = Some(view.snapshot);
        return Ok(false);
    }

    scan.unsettled = listed
        .iter()
        .skip(1)
        .filter(|worktree| view.has_to_settle(worktree))
        .filter_map(|worktree| {
            let path = &worktree.path;
            let held = scan.unsettled.remove(path);
            let held = held.or_else(|| Some(Unsettled::new(Reading::take(repo, path)?, now)))?;
            Some((path.clone(), held))
        })
        .collect();
    let input = ReconcileInput {
        listed: Some(&listed),
        registered: &view.registered,
        scanned_before: view.scanned_before,
        has_parent: parent.is_some(),
        repo_busy: view.snapshot.repo_busy,
    };
    let (settling, edits): (Vec<_>, Vec<_>) = plan_reconcile(&input, Path::is_dir)
        .into_iter()
        .partition(|action| {
            matches!(
                action,
                ReconcileAction::Provision { .. }
                    | ReconcileAction::ResumeAdding { .. }
                    | ReconcileAction::RollBackAdding { .. }
            )
        });
    let first_scan = !view.scanned_before && parent.is_some() && !view.snapshot.repo_busy;
    if first_scan || !edits.is_empty() {
        commit(repo, parent, &view, edits, first_scan, state).await?;
        return Ok(true);
    }

    let changed = act_on_settled(repo, &view, &listed, settling, scan, state).await;
    if !changed {
        scan.seen = Some(view.snapshot);
    }
    Ok(changed)
}

/// Sets up, resumes or rolls back each worktree git has stopped working on.
/// Returns whether there was one. One that fails is tried again at a later poll.
async fn act_on_settled(
    repo: &Path,
    view: &View,
    listed: &[GitWorktree],
    actions: Vec<ReconcileAction>,
    scan: &mut RepoScan,
    state: &Arc<DaemonState>,
) -> bool {
    let now = Instant::now();
    let mut changed = false;
    for action in actions {
        let path = target(&action);
        let orphaned = view.is_adding(path);
        let Some(held) = scan.unsettled.get_mut(path) else {
            continue;
        };
        if !held.is_settled(now, orphaned) {
            continue;
        }
        let worktree = listed.iter().find(|worktree| worktree.path == path);
        let started = match worktree.filter(|_| !orphaned) {
            Some(worktree) => provision::start_detected(repo, worktree, state).await,
            None => provision::settle_adding(path, state).await,
        };
        match started {
            Ok(_) => {
                scan.unsettled.remove(path);
                changed = true;
            }
            Err(message) => {
                tracing::warn!(path = %path.display(), error = %message, "worktree not set up; retrying");
                held.retry_at = Some(now + POLL);
            }
        }
    }
    changed
}

/// Applies `edits` to the registry in one save, together with the note that
/// the repository has been scanned when this is its first scan. An entry that
/// changed since `view`, or that a job has claimed, is left for the next round.
/// A worktree that cannot be marked as Yerd's is not registered, and the first
/// scan then does not count.
async fn commit(
    repo: &Path,
    parent: Option<&str>,
    view: &View,
    edits: Vec<ReconcileAction>,
    first_scan: bool,
    state: &DaemonState,
) -> Result<(), String> {
    for edit in &edits {
        if let ReconcileAction::Register { path, .. } = edit {
            provision::exclude_from_git(repo, path, state).await?;
        }
    }
    let cfg = state.config.lock().await;
    let mut new = cfg.clone();
    let (router, ..) = crate::startup::build_router(&new, &state.dirs, &state.detect_cache)
        .map_err(|e| e.to_string())?;
    let mut failure = None;
    let mut purged = Vec::new();
    let mut reroute = false;
    for edit in edits {
        let path = target(&edit);
        let key = path.to_string_lossy().into_owned();
        let claimed = state.worktrees.claim_info(path).is_some();
        if claimed || cfg.worktrees.get(&key) != view.entries.get(&key) {
            continue;
        }
        reroute |= !matches!(
            edit,
            ReconcileAction::MarkInterrupted { .. } | ReconcileAction::UpdateBranch { .. }
        );
        match edit {
            ReconcileAction::Register { path, branch } => {
                let registered = register(
                    &mut new,
                    &router,
                    repo,
                    parent.unwrap_or_default(),
                    &path,
                    branch.as_deref(),
                );
                if let Err(message) = registered {
                    failure = Some(message);
                }
            }
            ReconcileAction::Forget { purge_site, .. } => {
                let forgotten = apply_forget_worktree(&mut new, &router, &key);
                purged.extend(forgotten.and_then(|(_, name)| name).filter(|_| purge_site));
            }
            edit => {
                if let Some(entry) = new.worktrees.get_mut(&key) {
                    edit_entry(entry, edit);
                }
            }
        }
    }
    if first_scan && failure.is_none() {
        new.scanned_repos
            .insert(repo.to_string_lossy().into_owned());
    }
    save(cfg, new, reroute, state).await?;
    for name in purged {
        let cleared = crate::insights::clear(state, &name).await;
        if let yerd_ipc::Response::Error { message, .. } = cleared {
            tracing::warn!(site = %name, error = %message, "insights of a removed worktree kept");
        }
    }
    failure.map_or(Ok(()), Err)
}

async fn save(
    mut cfg: tokio::sync::MutexGuard<'_, Config>,
    new: Config,
    reroute: bool,
    state: &DaemonState,
) -> Result<(), String> {
    if reroute {
        let committed = crate::ipc_server::commit_config(cfg, new, state, |_| None);
        return Box::pin(committed).await.map_err(message_of);
    }
    if new != *cfg {
        new.save(&state.config_path).map_err(|e| e.to_string())?;
        *cfg = new;
        super::publish_sites(&cfg, state).await;
    }
    Ok(())
}

fn target(action: &ReconcileAction) -> &Path {
    match action {
        ReconcileAction::Register { path, .. }
        | ReconcileAction::Provision { path, .. }
        | ReconcileAction::MarkMissing { path }
        | ReconcileAction::Restore { path }
        | ReconcileAction::Forget { path, .. }
        | ReconcileAction::ResumeAdding { path }
        | ReconcileAction::RollBackAdding { path }
        | ReconcileAction::MarkInterrupted { path }
        | ReconcileAction::UpdateBranch { path, .. } => path,
    }
}

/// Registers a worktree that was there before Yerd, which is served as it is.
/// On failure `cfg` is unchanged.
fn register(
    cfg: &mut Config,
    router: &SiteRouter,
    repo: &Path,
    parent: &str,
    path: &Path,
    branch: Option<&str>,
) -> Result<(), String> {
    let folder = path.file_name().unwrap_or_default().to_string_lossy();
    let mut registered = cfg.clone();
    apply_register_worktree(
        &mut registered,
        router,
        &RegisterWorktree {
            path: &path.to_string_lossy(),
            repo: &repo.to_string_lossy(),
            parent,
            branch: branch.unwrap_or(&folder),
            created: false,
            first_scan: true,
            state: WorktreeState::NeedsSetup,
            request: &WorktreeRequest::default(),
            now: crate::self_update::now_epoch(),
        },
    )
    .map_err(|e| e.to_string())?;
    git::write_marker(cfg.language.unwrap_or_default(), repo, path)?;
    *cfg = registered;
    Ok(())
}

fn edit_entry(entry: &mut WorktreeEntry, edit: ReconcileAction) {
    match edit {
        ReconcileAction::MarkMissing { .. } => {
            entry.state_before_missing = Some(entry.state);
            entry.state = WorktreeState::Missing;
        }
        ReconcileAction::Restore { .. } => {
            let before = entry.state_before_missing.take();
            entry.state = before.unwrap_or(WorktreeState::NeedsSetup);
        }
        ReconcileAction::MarkInterrupted { .. } => {
            entry.state = WorktreeState::Failed;
            entry.failure = Some(INTERRUPTED.to_owned());
        }
        ReconcileAction::UpdateBranch { branch, .. } => entry.branch = branch,
        _ => {}
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn reading(initializing: bool, index_locked: bool) -> Reading {
        Reading {
            initializing,
            index_locked,
            head: Some("ref: refs/heads/a".to_owned()),
            index: None,
        }
    }

    #[test]
    fn a_checkout_settles_once_it_is_complete_and_unchanged() {
        let start = Instant::now();
        let long = SETTLE_LIMIT * 2;
        for (initializing, index_locked, orphaned, after, settled) in [
            (false, false, false, Duration::ZERO, false),
            (false, false, false, SETTLE_GAP, true),
            (false, false, true, SETTLE_GAP, true),
            (true, false, false, long, false),
            (false, true, false, long, false),
            (true, false, true, SETTLE_GAP, false),
            (true, true, true, SETTLE_LIMIT, true),
        ] {
            let held = Unsettled::new(reading(initializing, index_locked), start);
            assert_eq!(
                held.is_settled(start + after, orphaned),
                settled,
                "{initializing} {index_locked} {orphaned} {after:?}"
            );
        }
    }

    #[test]
    fn a_change_starts_the_wait_again() {
        let start = Instant::now();
        let mut held = Unsettled::new(reading(false, true), start);
        held.reread(reading(false, false), start + SETTLE_GAP);
        assert!(!held.is_settled(start + SETTLE_GAP, false));
        held.reread(reading(false, false), start + SETTLE_GAP * 2);
        assert!(held.is_settled(start + SETTLE_GAP * 2, false));
    }

    #[test]
    fn a_stuck_or_failed_one_waits_for_the_poll() {
        let start = Instant::now();
        let mut held = Unsettled::new(reading(true, false), start);
        assert!(held.is_fresh(start + SETTLE_LIMIT));
        assert!(!held.is_fresh(start + SETTLE_LIMIT * 2));
        held = Unsettled::new(reading(false, false), start);
        held.retry_at = Some(start + POLL);
        assert!(!held.is_fresh(start + SETTLE_GAP));
        assert!(!held.is_settled(start + SETTLE_GAP, false));
        assert!(held.is_settled(start + POLL, false));
    }
}
