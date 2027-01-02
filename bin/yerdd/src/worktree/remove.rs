//! Removing a worktree Yerd created, with its site and, when asked, its
//! database. This is the only place Yerd runs `git worktree remove` on a
//! finished worktree, whatever client asked.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use yerd_config::WorktreeEntry;
use yerd_core::worktree::WorktreeState;
use yerd_i18n::tr;
use yerd_ipc::{ErrorCode, Response, WorktreeDatabaseName, WorktreeDatabaseOutcome};

use super::ports::RemoveMode;
use super::{database, error, git, in_progress, registered, registry_path, served_at, PathClaim};
use crate::db_clone;
use crate::mutate::{apply_forget_worktree, purge_site_state};
use crate::site_processes::Launch;
use crate::state::DaemonState;

/// Handles `Request::WorktreeRemove`. Nothing is touched until every check has
/// passed, and the checks run again once no job works on the worktree. `force`
/// discards uncommitted changes and bypasses nothing else. The branch is kept.
/// Removing one that is still being added cancels the add, which takes the
/// unfinished worktree away itself.
pub async fn remove(
    path: &Path,
    force: bool,
    drop_database: bool,
    state: &Arc<DaemonState>,
) -> Response {
    let root = registry_path(path);
    let was_adding = match check(state, &root, force).await {
        Ok((_, entry)) => entry.state == WorktreeState::Adding,
        Err(refusal) => return refusal,
    };
    let claim = claim(state, &root).await;
    let (key, entry) = match check(state, &root, force).await {
        Ok((_, entry)) if entry.state == WorktreeState::Adding => {
            return in_progress(state.lang(), &root)
        }
        Ok(checked) => checked,
        Err(Response::Error {
            code: ErrorCode::NotFound,
            ..
        }) if was_adding => {
            return Response::WorktreeRemoved {
                database: WorktreeDatabaseOutcome::None,
                warnings: Vec::new(),
            }
        }
        Err(refusal) => return refusal,
    };
    let response = remove_checked(state, &root, &key, &entry, force, drop_database).await;
    drop(claim);
    response
}

/// Takes the worktree over from whatever job holds it, cancelling that job and
/// waiting for it to end.
async fn claim(state: &Arc<DaemonState>, root: &Path) -> PathClaim {
    loop {
        if let Some(claim) = state.worktrees.claim(root, None, false) {
            return claim;
        }
        let holder = state.worktrees.claim_info(root);
        if let Some(job_id) = holder.and_then(|held| held.job_id) {
            state.jobs.cancel(&job_id).await;
        }
        state.worktrees.wait_released(root).await;
    }
}

/// Every reason not to remove the worktree, in the order they matter: it must
/// be one Yerd created and still the same one, unlocked, and clean unless
/// `force`. The last is not checked for one whose folder is gone.
async fn check(
    state: &DaemonState,
    root: &Path,
    force: bool,
) -> Result<(String, WorktreeEntry), Response> {
    let lang = state.lang();
    let (key, entry) = registered(state, root).await?;
    let repo = PathBuf::from(&entry.repo);
    let manager = &state.worktrees;
    let adding = entry.state == WorktreeState::Adding;
    if !entry.created || (!adding && !git::has_marker(&repo, root)) {
        return Err(error(
            ErrorCode::InvalidPath,
            tr!(
                lang,
                "daemon-worktree-not-created-by-yerd",
                command = format!("git worktree remove {}", shell_quoted(&key))
            ),
        ));
    }
    if adding {
        return Ok((key, entry));
    }
    let failed = |message: String| error(ErrorCode::Internal, message);
    let listed = manager.git.list(&repo, state).await.map_err(failed)?;
    let locked = listed
        .iter()
        .find(|worktree| worktree.path == root)
        .and_then(|worktree| worktree.locked.as_ref());
    if let Some(reason) = locked {
        return Err(error(
            ErrorCode::InvalidPath,
            tr!(
                lang,
                "daemon-worktree-locked",
                path = key.as_str(),
                reason = reason.as_str()
            ),
        ));
    }
    if !force && root.is_dir() {
        let changes = manager.git.status(root, state).await.map_err(failed)?;
        if !changes.is_empty() {
            return Err(error(
                ErrorCode::WorktreeDirty,
                tr!(
                    lang,
                    "daemon-worktree-dirty",
                    path = key.as_str(),
                    count = changes.len()
                ),
            ));
        }
    }
    Ok((key, entry))
}

fn shell_quoted(path: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '-' | '_');
    if path.chars().all(plain) {
        return path.to_owned();
    }
    format!("'{}'", path.replace('\'', "'\\''"))
}

async fn remove_checked(
    state: &Arc<DaemonState>,
    root: &Path,
    key: &str,
    entry: &WorktreeEntry,
    force: bool,
    drop_database: bool,
) -> Response {
    let lang = state.lang();
    let mut warnings = Vec::new();
    let site = served_at(&*state.router.read().await, root);
    if let Some(site) = &site {
        let stopped = state.site_processes.stop(state, site.name(), None).await;
        let unshared = crate::tunnel::stop_tunnel(site.name(), None, state).await;
        for response in [stopped, unshared] {
            match response {
                Response::Error {
                    code: ErrorCode::NotFound,
                    ..
                } => {}
                Response::Error { message, .. } => warnings.push(message),
                _ => {}
            }
        }
    }
    if !root.is_dir() {
        warnings.push(tr!(lang, "daemon-worktree-changes-unchecked", path = key));
    }
    let mode = if force {
        RemoveMode::Discard
    } else {
        RemoveMode::Clean
    };
    let repo = Path::new(&entry.repo);
    if let Err(message) = state.worktrees.git.remove(repo, root, mode, state).await {
        crate::site_processes::reconcile(state, Launch::Now).await;
        return error(
            ErrorCode::Internal,
            tr!(
                lang,
                "daemon-worktree-remove-failed",
                path = key,
                error = message
            ),
        );
    }
    if let Err(response) = forget(state, key).await {
        return response;
    }
    if let Some(site) = &site {
        if let Response::Error { message, .. } = crate::insights::clear(state, site.name()).await {
            warnings.push(message);
        }
    }
    let database = release_database(state, key, entry, drop_database, &mut warnings).await;
    Response::WorktreeRemoved { database, warnings }
}

/// Removes the worktree's entry and its site, with everything stored for the
/// folder, so a later worktree there starts without it.
async fn forget(state: &DaemonState, key: &str) -> Result<(), Response> {
    let cfg = state.config.lock().await;
    let mut new = cfg.clone();
    {
        let router = state.router.read().await;
        if let Some((_, name)) = apply_forget_worktree(&mut new, &router, key) {
            new.linked
                .retain(|site| site.document_root() != Path::new(key));
            purge_site_state(&mut new, name.as_deref(), key);
        }
    }
    crate::ipc_server::commit_config(cfg, new, state, |_| None).await
}

/// Drops the worktree's isolated database when asked to. It must still be
/// there, be one Yerd created and finished, and be used by no other worktree;
/// otherwise it is kept, with a warning.
async fn release_database(
    state: &DaemonState,
    key: &str,
    entry: &WorktreeEntry,
    drop_database: bool,
    warnings: &mut Vec<String>,
) -> WorktreeDatabaseOutcome {
    let Some(own) = &entry.database else {
        return WorktreeDatabaseOutcome::None;
    };
    let lang = state.lang();
    let name = || WorktreeDatabaseName {
        service: own.service.clone(),
        name: own.name.clone(),
    };
    if !drop_database {
        return WorktreeDatabaseOutcome::Kept { database: name() };
    }
    let databases = &state.worktrees.databases;
    let listed = databases.list(&own.service, state).await;
    let refusal = match listed {
        Err(message) => Some(message),
        Ok(listed) => {
            let cfg = state.config.lock().await;
            let droppable = listed.contains(&own.name)
                && db_clone::is_owned(&cfg, own)
                && !database::used_by_another(&cfg, key, own);
            (!droppable).then(|| tr!(lang, "daemon-worktree-database-not-owned"))
        }
    };
    let dropped = match refusal {
        Some(message) => Err(message),
        None => {
            databases
                .drop_database(&own.service, &own.name, state)
                .await
        }
    };
    match dropped {
        Ok(()) => WorktreeDatabaseOutcome::Dropped { database: name() },
        Err(reason) => {
            warnings.push(tr!(
                lang,
                "daemon-worktree-database-not-dropped",
                name = own.name.as_str(),
                reason = reason
            ));
            WorktreeDatabaseOutcome::Kept { database: name() }
        }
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
