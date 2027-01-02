//! Git itself: the real [`Git`] implementation, and the ownership marker Yerd
//! keeps in git's admin directory for a worktree.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use async_trait::async_trait;
use tokio::process::Command;
use yerd_core::worktree::git::{normalize, parse_worktree_list, GitWorktree};
use yerd_core::Language;
use yerd_i18n::tr;

use super::ports::{stream, BranchLookup, Git, RemoveMode, StepError, StepJob};
use super::UserPath;
use crate::state::DaemonState;

/// The marker's file name in `.git/worktrees/<id>/`. Git ignores files it does
/// not know there, and deletes the directory with the worktree.
const MARKER: &str = "yerd";

/// Variables that point git at a repository other than the one it runs in.
pub(super) const REPOSITORY_ENV: [&str; 7] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_NAMESPACE",
];

/// Runs the user's own `git`.
pub struct RealGit {
    path: UserPath,
}

impl RealGit {
    /// Finds `git` on `path`.
    #[must_use]
    pub fn new(path: UserPath) -> Self {
        Self { path }
    }

    /// `git <args>` in `cwd`, with a fixed language and no prompts, and without
    /// the variables that would point it at another repository. Git is looked up
    /// here: a bare name together with a changed `PATH` makes the standard
    /// library fork instead of using `posix_spawn`, and on macOS a fork can die
    /// before it starts git while another thread is inside a system library.
    async fn command<S: AsRef<std::ffi::OsStr>>(&self, cwd: &Path, args: &[S]) -> Command {
        let mut dirs = self.path.dirs().await;
        if let Some(inherited) = std::env::var_os("PATH") {
            dirs.extend(std::env::split_paths(&inherited));
        }
        let found = dirs
            .iter()
            .map(|dir| dir.join("git"))
            .find(|git| git.is_absolute() && crate::tools::external::is_executable(git));
        let mut cmd = Command::new(found.unwrap_or_else(|| PathBuf::from("git")));
        if let Ok(path) = std::env::join_paths(dirs) {
            cmd.env("PATH", path);
        }
        cmd.args(args)
            .current_dir(cwd)
            .env("LC_ALL", "C")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .kill_on_drop(true);
        for name in REPOSITORY_ENV {
            cmd.env_remove(name);
        }
        cmd
    }

    async fn output<S: AsRef<std::ffi::OsStr>>(
        &self,
        cwd: &Path,
        args: &[S],
        state: &DaemonState,
    ) -> Result<String, String> {
        let mut cmd = self.command(cwd, args).await;
        cmd.stdin(Stdio::null());
        crate::network::apply_child_env(&mut cmd, state).await;
        let output = cmd.output().await.map_err(|e| {
            tr!(
                state.lang(),
                "daemon-worktree-git-not-run",
                path = cwd.display().to_string(),
                error = e.to_string()
            )
        })?;
        if output.status.success() {
            return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
        }
        let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(if message.is_empty() {
            format!("git: {}", output.status)
        } else {
            message
        })
    }
}

#[async_trait]
impl Git for RealGit {
    async fn list(&self, repo: &Path, state: &DaemonState) -> Result<Vec<GitWorktree>, String> {
        let args = ["worktree", "list", "--porcelain", "-z"];
        let text = self.output(repo, &args, state).await?;
        parse_worktree_list(&text).map_err(|e| e.to_string())
    }

    async fn add(&self, repo: &Path, args: &[String], job: &mut StepJob) -> Result<(), StepError> {
        job.check_cancelled()?;
        let mut cmd = self.command(repo, &["worktree", "add"]).await;
        cmd.args(args);
        stream(cmd, "git worktree add", job).await
    }

    async fn remove(
        &self,
        repo: &Path,
        worktree: &Path,
        mode: RemoveMode,
        state: &DaemonState,
    ) -> Result<(), String> {
        let force: &[&str] = match mode {
            RemoveMode::Clean => &[],
            RemoveMode::Discard => &["--force"],
            RemoveMode::Interrupted => &["--force", "--force"],
        };
        let mut args: Vec<&std::ffi::OsStr> = vec!["worktree".as_ref(), "remove".as_ref()];
        args.extend(force.iter().map(std::ffi::OsStr::new));
        args.push(worktree.as_os_str());
        self.output(repo, &args, state).await.map(|_| ())
    }

    async fn status(&self, worktree: &Path, state: &DaemonState) -> Result<Vec<String>, String> {
        let text = self
            .output(worktree, &["status", "--porcelain"], state)
            .await?;
        Ok(text.lines().map(str::to_owned).collect())
    }

    async fn find_branch(
        &self,
        repo: &Path,
        branch: &str,
        state: &DaemonState,
    ) -> Result<BranchLookup, String> {
        let local = format!("refs/heads/{branch}");
        let remote = format!("refs/remotes/*/{branch}");
        let args = [
            "for-each-ref",
            "--format=%(refname)",
            local.as_str(),
            remote.as_str(),
        ];
        let text = self.output(repo, &args, state).await?;
        if text.lines().any(|name| name == local) {
            return Ok(BranchLookup::Local);
        }
        let on_remote = text.lines().any(|name| {
            name.strip_prefix("refs/remotes/")
                .and_then(|name| name.split_once('/'))
                .is_some_and(|(_, name)| name == branch)
        });
        Ok(if on_remote {
            BranchLookup::Remote
        } else {
            BranchLookup::Missing
        })
    }

    async fn is_tracked(
        &self,
        worktree: &Path,
        file: &str,
        state: &DaemonState,
    ) -> Result<bool, String> {
        let text = self
            .output(worktree, &["ls-files", "-z", "--", file], state)
            .await?;
        Ok(!text.is_empty())
    }

    async fn commit_files(
        &self,
        repo: &Path,
        commit: &str,
        state: &DaemonState,
    ) -> Result<BTreeSet<PathBuf>, String> {
        let args = ["ls-tree", "-r", "-z", "--name-only", "--full-tree", commit];
        let text = self.output(repo, &args, state).await?;
        Ok(text
            .split('\0')
            .filter(|name| !name.is_empty())
            .map(PathBuf::from)
            .collect())
    }

    async fn exclude(&self, repo: &Path, pattern: &str) -> Result<(), String> {
        append_exclude(repo, pattern).map_err(|e| e.to_string())
    }
}

fn append_exclude(repo: &Path, pattern: &str) -> std::io::Result<()> {
    let info = common_dir(repo)?.join("info");
    let file = info.join("exclude");
    let current = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    if current.lines().any(|line| line.trim() == pattern) {
        return Ok(());
    }
    std::fs::create_dir_all(&info)?;
    let separator = if current.is_empty() || current.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    let mut out = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)?;
    out.write_all(format!("{separator}{pattern}\n").as_bytes())
}

/// The `.git` directory of the main checkout `repo`, following the pointer
/// file a submodule or `--separate-git-dir` leaves in its place.
pub(crate) fn common_dir(repo: &Path) -> std::io::Result<PathBuf> {
    let git = repo.join(".git");
    if std::fs::metadata(&git)?.is_dir() {
        return Ok(git);
    }
    let pointer = std::fs::read_to_string(&git)?;
    let target = pointer.trim().strip_prefix("gitdir:").unwrap_or_default();
    Ok(repo.join(target.trim()))
}

/// Whether `root` is the main checkout of a repository. The admin directory a
/// linked worktree points at names the shared one in a `commondir` file.
pub(crate) fn is_main_checkout(root: &Path) -> bool {
    common_dir(root).is_ok_and(|dir| dir.join("HEAD").is_file() && !dir.join("commondir").exists())
}

/// Git's admin directory for `worktree`, found through the back pointers in
/// `.git/worktrees/*/gitdir` so it works while the worktree's folder is gone.
pub(crate) fn admin_dir(repo: &Path, worktree: &Path) -> Option<PathBuf> {
    let wanted = worktree.join(".git");
    let entries = std::fs::read_dir(common_dir(repo).ok()?.join("worktrees")).ok()?;
    entries
        .flatten()
        .map(|entry| entry.path())
        .find(|admin| points_at(admin, &wanted))
}

/// Whether the admin directory `admin` is the one of the worktree whose `.git`
/// file is `wanted`. With `worktree.useRelativePaths` git stores the path
/// relative to `admin`, and it has to be recognised while the folder is gone.
fn points_at(admin: &Path, wanted: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(admin.join("gitdir")) else {
        return false;
    };
    let admin = std::fs::canonicalize(admin).unwrap_or_else(|_| admin.to_path_buf());
    let target = normalize(&admin.join(text.trim_end_matches(['\n', '\r'])));
    target == wanted
        || std::fs::canonicalize(&target)
            .is_ok_and(|target| std::fs::canonicalize(wanted).is_ok_and(|wanted| wanted == target))
}

/// Git's `HEAD` for `worktree`, which names the branch checked out in it.
pub(crate) fn head(repo: &Path, worktree: &Path) -> Option<String> {
    std::fs::read_to_string(admin_dir(repo, worktree)?.join("HEAD")).ok()
}

/// Marks `worktree` as the one Yerd registered. The marker goes with git's
/// entry, so a worktree removed and added again at the same path lacks it.
pub(crate) fn write_marker(lang: Language, repo: &Path, worktree: &Path) -> Result<(), String> {
    let failed = |error: String| {
        tr!(
            lang,
            "daemon-worktree-marker-failed",
            path = worktree.display().to_string(),
            error = error
        )
    };
    let admin =
        admin_dir(repo, worktree).ok_or_else(|| failed(tr!(lang, "daemon-worktree-not-in-git")))?;
    std::fs::write(admin.join(MARKER), b"1\n").map_err(|e| failed(e.to_string()))
}

/// Whether `worktree` is still the one Yerd registered.
pub(crate) fn has_marker(repo: &Path, worktree: &Path) -> bool {
    admin_dir(repo, worktree).is_some_and(|admin| admin.join(MARKER).is_file())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::test_support::state_in;
    use crate::worktree::fakes::{git, kill_adds, repo, write};

    struct Fixture {
        _tmp: tempfile::TempDir,
        repo: PathBuf,
        git: RealGit,
        job: StepJob,
    }

    impl Fixture {
        async fn new(files: &[(&str, &str)]) -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let state = Arc::new(state_in(tmp.path()));
            let (id, cancel) = state.jobs.create().await;
            Self {
                repo: repo(&tmp.path().join("shop"), files),
                git: RealGit::new(UserPath::Fixed(Vec::new())),
                job: StepJob { id, state, cancel },
                _tmp: tmp,
            }
        }

        async fn add(&mut self, folder: &str, branch: &str) -> PathBuf {
            let path = self.repo.join(folder);
            let args = ["-b", branch, path.to_str().unwrap()].map(str::to_owned);
            self.git
                .add(&self.repo, &args, &mut self.job)
                .await
                .unwrap();
            path
        }

        async fn list(&self) -> Vec<GitWorktree> {
            self.git.list(&self.repo, &self.job.state).await.unwrap()
        }

        async fn remove(&self, path: &Path, mode: RemoveMode) -> Result<(), String> {
            self.git
                .remove(&self.repo, path, mode, &self.job.state)
                .await
        }
    }

    #[tokio::test]
    async fn adds_lists_and_removes() {
        let mut f = Fixture::new(&[("a.txt", "a"), ("dir/b.txt", "b")]).await;
        let path = f.add("shop-feature-a", "feature/a").await;
        let listed = f.list().await;
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].path, f.repo);
        assert_eq!(listed[1].path, path);
        assert_eq!(listed[1].branch.as_deref(), Some("feature/a"));
        assert_eq!(listed[1].locked, None);
        assert!(is_main_checkout(&f.repo));
        assert!(!is_main_checkout(&path));
        assert!(!is_main_checkout(&f.repo.join("dir")));

        let state = &f.job.state;
        let files = f
            .git
            .commit_files(&f.repo, listed[1].head.as_deref().unwrap(), state)
            .await
            .unwrap();
        assert_eq!(
            files,
            BTreeSet::from([PathBuf::from("a.txt"), PathBuf::from("dir/b.txt")])
        );
        assert!(f.git.is_tracked(&path, "a.txt", state).await.unwrap());
        write(&path.join("new.txt"), "x");
        assert!(!f.git.is_tracked(&path, "new.txt", state).await.unwrap());
        assert_eq!(
            f.git.status(&path, state).await.unwrap(),
            ["?? new.txt".to_owned()]
        );

        assert!(f.remove(&path, RemoveMode::Clean).await.is_err());
        assert!(path.exists());
        f.remove(&path, RemoveMode::Discard).await.unwrap();
        assert!(!path.exists());
        assert_eq!(f.list().await.len(), 1);
    }

    #[tokio::test]
    async fn removes_an_entry_whose_folder_is_gone() {
        let mut f = Fixture::new(&[]).await;
        let path = f.add("gone", "gone").await;
        write_marker(Language::En, &f.repo, &path).unwrap();
        std::fs::remove_dir_all(&path).unwrap();
        assert!(has_marker(&f.repo, &path));
        f.remove(&path, RemoveMode::Clean).await.unwrap();
        assert_eq!(f.list().await.len(), 1);
    }

    #[tokio::test]
    async fn a_relative_back_pointer_is_found_while_the_folder_is_gone() {
        let mut f = Fixture::new(&[]).await;
        let path = f.add("gone", "gone").await;
        write_marker(Language::En, &f.repo, &path).unwrap();
        let pointer = f.repo.join(".git/worktrees/gone/gitdir");
        std::fs::write(pointer, "../../../gone/.git\n").unwrap();
        for _ in 0..2 {
            assert!(has_marker(&f.repo, &path));
            assert!(!has_marker(&f.repo, &f.repo.join("other")));
            let _ = std::fs::remove_dir_all(&path);
        }
    }

    #[tokio::test]
    async fn listing_fails_without_a_repository() {
        let f = Fixture::new(&[]).await;
        let elsewhere = f.repo.join("missing");
        assert!(f.git.list(&elsewhere, &f.job.state).await.is_err());
    }

    #[tokio::test]
    async fn finds_local_and_remote_branches_by_their_full_name() {
        let f = Fixture::new(&[]).await;
        git(&f.repo, &["branch", "feature/a"]);
        git(
            &f.repo,
            &["update-ref", "refs/remotes/origin/feature/b", "HEAD"],
        );
        for (branch, found) in [
            ("feature/a", BranchLookup::Local),
            ("feature/b", BranchLookup::Remote),
            ("feature", BranchLookup::Missing),
            ("b", BranchLookup::Missing),
        ] {
            let lookup = f.git.find_branch(&f.repo, branch, &f.job.state).await;
            assert_eq!(lookup, Ok(found), "{branch}");
        }
    }

    #[tokio::test]
    async fn exclude_is_written_once() {
        let f = Fixture::new(&[]).await;
        let file = f.repo.join(".git/info/exclude");
        write(&file, "*.log");
        for _ in 0..2 {
            f.git.exclude(&f.repo, "/shop-a/").await.unwrap();
        }
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "*.log\n/shop-a/\n");
    }

    #[tokio::test]
    async fn the_marker_goes_with_gits_entry() {
        let mut f = Fixture::new(&[]).await;
        let path = f.add("marked", "marked").await;
        assert!(!has_marker(&f.repo, &path));
        write_marker(Language::En, &f.repo, &path).unwrap();
        f.list().await;
        assert!(has_marker(&f.repo, &path));
        assert!(f.git.status(&path, &f.job.state).await.unwrap().is_empty());

        git(&f.repo, &["worktree", "remove", "marked"]);
        git(&f.repo, &["worktree", "add", "-q", "marked", "marked"]);
        assert!(!has_marker(&f.repo, &path));
    }

    #[tokio::test]
    async fn clears_an_add_that_was_killed_mid_checkout() {
        let mut f = Fixture::new(&[("a.txt", "a")]).await;
        kill_adds(&f.repo, "true");
        let path = f.repo.join("killed");
        let args = ["-b", "killed", path.to_str().unwrap()].map(str::to_owned);
        assert!(f.git.add(&f.repo, &args, &mut f.job).await.is_err());

        let listed = f.list().await;
        assert_eq!(listed.len(), 2);
        assert!(listed[1].is_initializing());
        assert!(f.remove(&path, RemoveMode::Discard).await.is_err());
        f.remove(&path, RemoveMode::Interrupted).await.unwrap();
        assert_eq!(f.list().await.len(), 1);
        assert!(!path.exists());
    }
}
