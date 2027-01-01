//! Copying into a worktree what git does not check out: installed packages
//! that match the lockfile, and the files the project lists under
//! `[worktrees] include`.

use std::path::{Path, PathBuf};

use yerd_config::{ProjectFile, PROJECT_FILE_NAME};
use yerd_core::worktree::deps::{
    should_seed, PackageManager, COMPOSER_INSTALL_MARKER, COMPOSER_LOCKFILE,
};
use yerd_i18n::tr;

use super::ports::{Step, StepError, StepJob};
use super::{resolve, resolves_inside, Checkout};

/// Copies go to this name first, so a folder under its real name is always
/// complete.
const PARTIAL_SUFFIX: &str = ".yerd-partial";

pub(super) async fn copy(job: &mut StepJob, checkout: &Checkout) -> Result<(), StepError> {
    seed(
        job,
        checkout,
        COMPOSER_LOCKFILE,
        COMPOSER_INSTALL_MARKER,
        "vendor",
    )
    .await?;
    if let Some(manager) = package_manager(&checkout.root) {
        if let Some(lock) = lockfile(&checkout.root, manager) {
            seed(
                job,
                checkout,
                lock,
                manager.install_marker(),
                "node_modules",
            )
            .await?;
        }
    }
    copy_includes(job, checkout).await
}

/// The package manager whose lockfile is in `root`.
pub(super) fn package_manager(root: &Path) -> Option<PackageManager> {
    let yarn_lock = std::fs::read_to_string(root.join("yarn.lock")).ok();
    PackageManager::detect(|name| root.join(name).is_file(), yarn_lock.as_deref())
}

fn lockfile(root: &Path, manager: PackageManager) -> Option<&'static str> {
    let names = manager.lockfiles().iter().copied();
    names.into_iter().find(|name| root.join(name).is_file())
}

/// Whether the worktree already holds exactly the packages the main checkout
/// has installed for the same lockfile.
pub(super) fn has_seeded_packages(checkout: &Checkout, manager: PackageManager) -> bool {
    lockfile(&checkout.root, manager).is_some_and(|lock| {
        checkout.root.join(manager.install_marker()).exists() && same_lock(checkout, lock)
    })
}

fn same_lock(checkout: &Checkout, lock: &str) -> bool {
    let parent = std::fs::read(checkout.repo.join(lock)).ok();
    parent.is_some() && parent == std::fs::read(checkout.root.join(lock)).ok()
}

/// Starts the worktree's `folder` from a copy of the main checkout's when what
/// is installed there matches the worktree's lockfile. Only saves time, so a
/// failed copy is left to the install step.
async fn seed(
    job: &mut StepJob,
    checkout: &Checkout,
    lock: &str,
    marker: &str,
    folder: &str,
) -> Result<(), StepError> {
    let modified = |path: PathBuf| std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let target = checkout.root.join(folder);
    let wanted = should_seed(
        std::fs::read(checkout.repo.join(lock)).ok().as_deref(),
        std::fs::read(checkout.root.join(lock)).ok().as_deref(),
        modified(checkout.repo.join(lock)),
        modified(checkout.repo.join(marker)),
    );
    if !wanted || target.symlink_metadata().is_ok() {
        return Ok(());
    }
    match copy_tree(job, &checkout.repo.join(folder), &target).await {
        Err(StepError::Failed(message)) => {
            job.warn(&tr!(
                job.state.lang(),
                "daemon-worktree-seed-failed",
                folder = folder,
                error = message
            ))
            .await;
            Ok(())
        }
        other => other,
    }
}

/// Copies what the main checkout's `.yerd.toml` lists. Anything already in the
/// worktree is kept.
async fn copy_includes(job: &mut StepJob, checkout: &Checkout) -> Result<(), StepError> {
    let lang = job.state.lang();
    let file = checkout.repo.join(PROJECT_FILE_NAME);
    let include = match ProjectFile::load(&file) {
        Ok(file) => file.unwrap_or_default().worktrees.include,
        Err(e) => return Err(StepError::Failed(e.to_string())),
    };
    for relative in include {
        job.check_cancelled()?;
        let source = checkout.repo.join(&relative);
        let target = checkout.root.join(&relative);
        if target.symlink_metadata().is_ok() {
            continue;
        }
        if !source.exists() {
            job.warn(&tr!(
                lang,
                "daemon-worktree-include-missing",
                path = relative.as_str()
            ))
            .await;
            continue;
        }
        let source = resolve(&source).filter(|source| {
            source.starts_with(&checkout.repo) && !checkout.root.starts_with(source)
        });
        let Some(source) = source.filter(|_| resolves_inside(&checkout.root, &target)) else {
            job.warn(&tr!(
                lang,
                "daemon-worktree-include-outside",
                path = relative.as_str()
            ))
            .await;
            continue;
        };
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| StepError::Failed(e.to_string()))?;
        }
        copy_tree(job, &source, &target).await?;
    }
    Ok(())
}

/// Copies the file or folder `source` to `target` through a partial name that
/// is removed when the copy does not finish.
async fn copy_tree(job: &mut StepJob, source: &Path, target: &Path) -> Result<(), StepError> {
    let failed = |error: std::io::Error| StepError::Failed(error.to_string());
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(PARTIAL_SUFFIX);
    let partial = target.with_file_name(name);
    clear(&partial).await.map_err(failed)?;
    let command = yerd_platform::tree_copy_command(source, &partial)
        .map_err(|e| StepError::Failed(e.to_string()))?;
    let step = Step {
        label: format!("cp {}", source.display()),
        program: PathBuf::from(command.program),
        args: command.args,
        cwd: target.parent().unwrap_or(target).to_path_buf(),
        ..Step::default()
    };
    let steps = std::sync::Arc::clone(&job.state.worktrees.steps);
    let copied = match steps.run(step, job).await {
        Ok(()) => tokio::fs::rename(&partial, target).await.map_err(failed),
        Err(e) => Err(e),
    };
    if copied.is_err() {
        if let Err(e) = clear(&partial).await {
            job.warn(&format!("{}: {e}", partial.display())).await;
        }
    }
    copied
}

async fn clear(path: &Path) -> std::io::Result<()> {
    let Ok(metadata) = path.symlink_metadata() else {
        return Ok(());
    };
    if metadata.is_dir() {
        tokio::fs::remove_dir_all(path).await
    } else {
        tokio::fs::remove_file(path).await
    }
}
