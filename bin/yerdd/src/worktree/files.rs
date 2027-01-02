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

/// The start of a [`Staging`] folder's name, before its random digits.
const STAGING_PREFIX: &str = ".yerd-partial-";
const STAGING_DIGITS: usize = 16;
/// How many random names to try before giving up.
const STAGING_ATTEMPTS: usize = 8;

/// A new, private folder beside a file or folder that is being built, so that
/// what has its real name is always complete. It never takes a name that
/// exists, so nothing the project holds is overwritten, followed or deleted.
pub(super) struct Staging(PathBuf);

impl Staging {
    /// Creates the folder beside `target`. A folder an interrupted run left
    /// there is kept, since its name does not prove that Yerd made it.
    pub(super) fn beside(target: &Path) -> std::io::Result<Self> {
        Self::create_in(target.parent().unwrap_or(target), rand::random)
    }

    /// Creates a folder in `parent` named after the first of `numbers` that is
    /// not taken.
    fn create_in(parent: &Path, mut numbers: impl FnMut() -> u64) -> std::io::Result<Self> {
        let mut attempt = || {
            let digits = numbers();
            let folder = parent.join(format!("{STAGING_PREFIX}{digits:0STAGING_DIGITS$x}"));
            create_private_folder(&folder).map(|()| Self(folder))
        };
        for _ in 1..STAGING_ATTEMPTS {
            match attempt() {
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                created => return created,
            }
        }
        attempt()
    }

    /// Where to build `name` before it is moved into place.
    pub(super) fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// Deletes the folder and what is still in it.
    pub(super) async fn clear(self) -> std::io::Result<()> {
        clear(&self.0).await
    }
}

fn create_private_folder(path: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(path)
}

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
        if let Some(lock) = shared_lockfile(checkout, manager) {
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

/// The lockfile `manager` uses in both checkouts. `None` when it uses a
/// different one in each.
fn shared_lockfile(checkout: &Checkout, manager: PackageManager) -> Option<&'static str> {
    lockfile(&checkout.root, manager)
        .filter(|lock| lockfile(&checkout.repo, manager) == Some(*lock))
}

/// Whether the worktree already holds exactly the packages the main checkout
/// has installed for the same lockfile, going by the manager's own record of
/// what it installed.
pub(super) fn has_seeded_packages(checkout: &Checkout, manager: PackageManager) -> bool {
    let marker = manager.install_marker();
    let installed = |root: &Path| std::fs::read(root.join(marker)).ok();
    shared_lockfile(checkout, manager).is_some_and(|lock| {
        matches_installed(checkout, lock, marker)
            && installed(&checkout.root).is_some()
            && installed(&checkout.root) == installed(&checkout.repo)
    })
}

/// Whether what the main checkout has installed matches the worktree's `lock`.
fn matches_installed(checkout: &Checkout, lock: &str, marker: &str) -> bool {
    let modified = |path: PathBuf| std::fs::metadata(path).and_then(|m| m.modified()).ok();
    should_seed(
        std::fs::read(checkout.repo.join(lock)).ok().as_deref(),
        std::fs::read(checkout.root.join(lock)).ok().as_deref(),
        modified(checkout.repo.join(lock)),
        modified(checkout.repo.join(marker)),
    )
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
    let target = checkout.root.join(folder);
    if !matches_installed(checkout, lock, marker) || target.symlink_metadata().is_ok() {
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

/// Copies the file or folder `source` to `target` through a [`Staging`] folder,
/// which is removed again even when the copy does not finish.
async fn copy_tree(job: &mut StepJob, source: &Path, target: &Path) -> Result<(), StepError> {
    let failed = |error: std::io::Error| StepError::Failed(error.to_string());
    let staging = Staging::beside(target).map_err(failed)?;
    let copied = copy_through(job, source, target, &staging).await;
    if let Err(e) = staging.clear().await {
        job.warn(&format!("{}: {e}", target.display())).await;
    }
    copied
}

async fn copy_through(
    job: &mut StepJob,
    source: &Path,
    target: &Path,
    staging: &Staging,
) -> Result<(), StepError> {
    let partial = staging.path("copy");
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
    steps.run(step, job).await?;
    tokio::fs::rename(&partial, target)
        .await
        .map_err(|e| StepError::Failed(e.to_string()))
}

async fn clear(path: &Path) -> std::io::Result<()> {
    let Ok(metadata) = path.symlink_metadata() else {
        return Ok(());
    };
    if !metadata.is_dir() {
        return tokio::fs::remove_file(path).await;
    }
    if tokio::fs::remove_dir_all(path).await.is_ok() {
        return Ok(());
    }
    let owned = path.to_path_buf();
    tokio::task::spawn_blocking(move || {
        open_folders(&owned);
        std::fs::remove_dir_all(&owned)
    })
    .await
    .map_err(std::io::Error::other)?
}

/// Makes every folder under `path` readable and writable by its owner. `cp`
/// keeps a source folder's mode, so a copy that stopped at an unreadable
/// folder leaves one that cannot be listed, and so cannot be removed.
fn open_folders(path: &Path) {
    let Ok(metadata) = path.symlink_metadata() else {
        return;
    };
    if !metadata.is_dir() {
        return;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mut permissions = metadata.permissions();
        permissions.set_mode(permissions.mode() | 0o700);
        let _ = std::fs::set_permissions(path, permissions);
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        open_folders(&entry.path());
    }
}

#[cfg(all(test, unix))]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn staging_deletes_only_the_folder_it_created() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let taken = root.join(".yerd-partial-0123456789abcdef");
        let linked = root.join(".yerd-partial-fedcba9876543210");
        std::fs::create_dir(&taken).unwrap();
        std::fs::write(taken.join("a"), "a").unwrap();
        std::os::unix::fs::symlink(&taken, &linked).unwrap();

        let staging = Staging::beside(&root.join("vendor")).unwrap();
        std::fs::write(staging.path("copy"), "b").unwrap();
        let folder = staging.0.clone();
        staging.clear().await.unwrap();
        assert!(!folder.exists());

        let mut numbers = [0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210, 7].into_iter();
        let staging = Staging::create_in(root, || numbers.next().unwrap()).unwrap();
        assert_eq!(staging.0, root.join(".yerd-partial-0000000000000007"));
        staging.clear().await.unwrap();

        assert!(Staging::create_in(root, || 0x0123_4567_89ab_cdef).is_err());
        assert!(taken.join("a").is_file());
        assert!(linked.symlink_metadata().is_ok());
    }
}
