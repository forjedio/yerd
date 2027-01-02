//! Worktrees that come and go through git alone, and waiting for them, against
//! real repositories and a daemon answering over its socket. Composer and
//! artisan are replaced by a recorder.

#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use interprocess::local_socket::tokio::Stream as IpcStream;
use interprocess::local_socket::traits::tokio::Stream as _;
use interprocess::local_socket::{GenericFilePath, ToFsName};
use tokio::sync::watch;

use yerd_config::{Config, WorktreeEntry};
use yerd_core::worktree::{WorktreeLocation, WorktreeState};
use yerd_core::{PhpVersion, Site};
use yerd_ipc::{
    read_message, write_message, ErrorCode, FrameDecoder, Request, Response, SiteEntry,
    WorktreeAddSpec, WorktreeBuild, WorktreeInfo, WorktreeProvision, DEFAULT_MAX_FRAME,
};
use yerdd::state::DaemonState;
use yerdd::worktree::git::RealGit;
use yerdd::worktree::ports::{ProcessSteps, Step, StepError, StepJob, StepRunner};
use yerdd::worktree::watch::sweep;
use yerdd::worktree::{UserPath, WorktreeManager};

const COMPOSER: &str = "composer install";

/// What the recorded commands do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mood {
    Succeed,
    Fail,
    Hang,
}

/// Records every command and runs none but copies.
struct Recorder {
    labels: Mutex<Vec<String>>,
    mood: Mutex<Mood>,
}

impl Recorder {
    fn count(&self, label: &str) -> usize {
        let labels = self.labels.lock().unwrap();
        labels.iter().filter(|l| l.contains(label)).count()
    }

    fn set(&self, mood: Mood) {
        *self.mood.lock().unwrap() = mood;
    }
}

#[async_trait]
impl StepRunner for Recorder {
    async fn run(&self, step: Step, job: &mut StepJob) -> Result<(), StepError> {
        self.labels.lock().unwrap().push(step.label.clone());
        if step.label.starts_with("cp ") {
            return ProcessSteps.run(step, job).await;
        }
        let mood = *self.mood.lock().unwrap();
        match mood {
            Mood::Succeed => Ok(()),
            Mood::Fail => Err(StepError::Failed("boom".to_owned())),
            Mood::Hang => {
                job.cancel.wait_for(|cancelled| *cancelled).await.unwrap();
                Err(StepError::Cancelled)
            }
        }
    }
}

/// The git the daemon finds on `PATH` too, by its absolute path.
fn git_program() -> &'static Path {
    use std::os::unix::fs::PermissionsExt as _;
    static GIT: OnceLock<PathBuf> = OnceLock::new();
    GIT.get_or_init(|| {
        let executable = |path: &PathBuf| {
            path.metadata()
                .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        };
        std::env::split_paths(&std::env::var_os("PATH").unwrap())
            .map(|dir| dir.join("git"))
            .find(|git| git.is_absolute() && executable(git))
            .expect("git is not on PATH")
    })
}

/// Runs git in `dir`, ignoring any repository the environment names.
fn git(dir: &Path, args: &[&str]) {
    let mut command = std::process::Command::new(git_program());
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_NAMESPACE",
    ] {
        command.env_remove(name);
    }
    let output = command
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn write(path: &Path, contents: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
}

fn free_ports() -> (u16, u16) {
    let a = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let b = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    (
        a.local_addr().unwrap().port(),
        b.local_addr().unwrap().port(),
    )
}

/// The disk: a Laravel repository `shop`, and Yerd's folders, which outlive a
/// daemon.
struct Disk {
    tmp: tempfile::TempDir,
    repo: PathBuf,
    steps: Arc<Recorder>,
}

impl Disk {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path().join("code/shop");
        std::fs::create_dir_all(&repo).unwrap();
        let repo = std::fs::canonicalize(repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        for (name, contents) in [
            ("artisan", ""),
            ("public/index.php", ""),
            ("composer.json", "{}"),
            ("composer.lock", "{}"),
            (".gitignore", ".env\nvendor\n"),
        ] {
            write(&repo.join(name), contents);
        }
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "-m", "first"]);
        write(&repo.join(".env"), "APP_URL=http://shop.test\n");
        let disk = Self {
            repo,
            steps: Arc::new(Recorder {
                labels: Mutex::default(),
                mood: Mutex::new(Mood::Succeed),
            }),
            tmp,
        };
        let data = disk.dirs().data;
        write(&data.join("php/php-8.2/sbin/php-fpm"), "");
        write(&data.join("php/php-8.2/bin/php"), "");
        write(&data.join("tools/composer/composer.phar"), "");
        let (http, https) = free_ports();
        let mut cfg = Config::default();
        cfg.ports.http = http;
        cfg.ports.https = https;
        cfg.dns_port = 0;
        cfg.php.default = PhpVersion::new(8, 2);
        cfg.save(&disk.config_path()).unwrap();
        disk
    }

    /// [`Self::new`] with the repository linked as `shop`.
    fn linked() -> Self {
        let disk = Self::new();
        disk.configure(|cfg| {
            let shop = Site::linked("shop", &disk.repo, PhpVersion::new(8, 2));
            cfg.linked.push(shop.unwrap());
        });
        disk
    }

    fn dirs(&self) -> yerd_platform::PlatformDirs {
        let at = |name: &str| self.tmp.path().join(name);
        yerd_platform::PlatformDirs {
            config: at("c"),
            data: at("d"),
            state: at("s"),
            cache: at("ca"),
            runtime: at("r"),
        }
    }

    fn config_path(&self) -> PathBuf {
        self.dirs().config.join("yerd.toml")
    }

    /// Edits the config while no daemon runs.
    fn configure(&self, edit: impl FnOnce(&mut Config)) {
        let mut cfg = Config::load(&self.config_path()).unwrap();
        edit(&mut cfg);
        cfg.save(&self.config_path()).unwrap();
    }

    /// `git worktree add` beside the repository, as a user would run it.
    fn add(&self, branch: &str) -> PathBuf {
        let path = self.repo.with_file_name(format!("wt-{branch}"));
        let shown = path.to_str().unwrap();
        git(&self.repo, &["worktree", "add", "-q", "-b", branch, shown]);
        path
    }

    /// Removes the worktree on `branch` and adds it again at the same path.
    fn readd(&self, branch: &str) {
        let path = self.repo.with_file_name(format!("wt-{branch}"));
        let shown = path.to_str().unwrap();
        git(&self.repo, &["worktree", "remove", "--force", shown]);
        git(&self.repo, &["worktree", "add", "-q", shown, branch]);
    }

    async fn start(&self) -> Daemon<'_> {
        let cfg = Config::load(&self.config_path()).unwrap();
        let path = self.config_path();
        let daemon = yerdd::startup::bring_up_with_dirs(self.dirs(), cfg, path, None).await;
        let mut daemon = daemon.unwrap();
        let user_path = UserPath::Fixed(Vec::new());
        Arc::get_mut(&mut daemon.state).unwrap().worktrees = Arc::new(WorktreeManager::new(
            Arc::new(RealGit::new(user_path.clone())),
            Arc::clone(&self.steps) as Arc<dyn StepRunner>,
            Arc::new(yerdd::db_clone::EngineDatabases),
            user_path,
        ));
        let state = Arc::clone(&daemon.state);
        let (stop, stopped) = watch::channel(false);
        let ipc = yerdd::ipc_server::run(daemon.ipc_listener, Arc::clone(&state), stopped.clone());
        Daemon {
            disk: self,
            state,
            stop,
            stopped,
            ipc: tokio::spawn(ipc),
            _lock: daemon.lock,
        }
    }
}

/// A running daemon whose watcher only looks when told to, unless
/// [`Daemon::watch`] starts the real one.
struct Daemon<'a> {
    disk: &'a Disk,
    state: Arc<DaemonState>,
    stop: watch::Sender<bool>,
    stopped: watch::Receiver<bool>,
    ipc: tokio::task::JoinHandle<()>,
    _lock: yerdd::single_instance::InstanceLock,
}

impl Daemon<'_> {
    async fn stop(self) {
        self.stop.send_replace(true);
        self.ipc.await.unwrap();
    }

    fn watch(&self) -> tokio::task::JoinHandle<()> {
        let state = Arc::clone(&self.state);
        tokio::spawn(yerdd::worktree::watch::run(state, self.stopped.clone()))
    }

    async fn ask(&self, req: Request) -> Response {
        let sock = self.disk.dirs().runtime.join("yerd.sock");
        let name = sock.to_fs_name::<GenericFilePath>().unwrap();
        let stream = IpcStream::connect(name).await.unwrap();
        let (mut reader, mut writer) = stream.split();
        write_message(&mut writer, &req, DEFAULT_MAX_FRAME)
            .await
            .unwrap();
        let mut decoder = FrameDecoder::new();
        let reply = read_message(&mut reader, &mut decoder).await.unwrap();
        reply.unwrap()
    }

    async fn ok(&self, req: Request) {
        let shown = format!("{req:?}");
        let reply = self.ask(req).await;
        assert!(matches!(reply, Response::Ok), "{shown}: {reply:?}");
    }

    async fn entry(&self, path: &Path) -> Option<WorktreeEntry> {
        let cfg = self.state.config.lock().await;
        let saved = Config::load(&self.disk.config_path()).unwrap();
        assert_eq!(saved.worktrees, cfg.worktrees);
        cfg.worktrees.get(path.to_str().unwrap()).cloned()
    }

    async fn state_of(&self, path: &Path) -> Option<WorktreeState> {
        self.entry(path).await.map(|entry| entry.state)
    }

    /// Looks again and again, as the watcher does, until the worktree is in
    /// `state`.
    async fn reaches(&self, path: &Path, state: WorktreeState) {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            sweep(&self.state).await;
            let now = self.state_of(path).await;
            if now == Some(state) {
                return;
            }
            assert!(Instant::now() < deadline, "{now:?} instead of {state:?}");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// Looks often enough for anything noticed to be acted on.
    async fn look(&self) {
        for _ in 0..3 {
            sweep(&self.state).await;
            tokio::time::sleep(Duration::from_millis(550)).await;
        }
        sweep(&self.state).await;
    }

    async fn serves(&self, host: &str) -> Option<String> {
        let router = self.state.router.read().await;
        router.resolve(host).map(|site| site.name().to_owned())
    }

    async fn site(&self, name: &str) -> SiteEntry {
        let Response::Sites { sites } = self.ask(Request::ListSites).await else {
            panic!("no site list");
        };
        let mut found = sites.into_iter().filter(|entry| entry.site.name() == name);
        found.next().unwrap()
    }

    async fn worktrees(&self, site: Option<&str>) -> Vec<WorktreeInfo> {
        let site = site.map(str::to_owned);
        match self.ask(Request::ListWorktrees { site }).await {
            Response::Worktrees { worktrees, .. } => worktrees,
            other => panic!("{other:?}"),
        }
    }

    async fn wait(&self, path: &Path, timeout_seconds: u32) -> Response {
        let path = path.to_path_buf();
        self.ask(Request::WorktreeWait {
            path,
            timeout_seconds,
        })
        .await
    }

    async fn waited(&self, path: &Path, timeout_seconds: u32) -> WorktreeProvision {
        provision(self.wait(path, timeout_seconds).await)
    }
}

fn provision(reply: Response) -> WorktreeProvision {
    match reply {
        Response::WorktreeProvision { provision } => *provision,
        other => panic!("{other:?}"),
    }
}

fn spec(branch: &str) -> WorktreeAddSpec {
    WorktreeAddSpec {
        site: "shop".to_owned(),
        branch: Some(branch.to_owned()),
        base: None,
        git_args: Vec::new(),
        build: WorktreeBuild::Skip,
        db: None,
        migrate: true,
        wait: true,
        timeout_seconds: 60,
    }
}

fn add(spec: WorktreeAddSpec) -> Request {
    Request::WorktreeAdd {
        spec: Box::new(spec),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_plain_git_worktree_add_becomes_a_served_site() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let path = disk.add("a");
    daemon.reaches(&path, WorktreeState::Ready).await;

    assert_eq!(disk.steps.count(COMPOSER), 1);
    assert_eq!(daemon.serves("a.shop.test").await.unwrap(), "shop-a");
    let env = std::fs::read_to_string(path.join(".env")).unwrap();
    assert!(env.contains("a.shop.test"), "{env}");
    let worktree = daemon.site("shop-a").await.worktree.unwrap();
    assert_eq!(worktree.parent.as_deref(), Some("shop"));
    assert_eq!(worktree.branch, "a");
    assert_eq!(worktree.state, WorktreeState::Ready);
    assert!(!worktree.created_by_yerd);
    assert_eq!(daemon.site("shop").await.worktree, None);
    daemon.look().await;
    assert_eq!(disk.steps.count(COMPOSER), 1);
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_watcher_notices_a_worktree_and_stops_at_shutdown() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let watcher = daemon.watch();
    tokio::time::sleep(Duration::from_secs(1)).await;
    let path = disk.add("a");
    let deadline = Instant::now() + Duration::from_secs(30);
    while daemon.state_of(&path).await != Some(WorktreeState::Ready) {
        assert!(Instant::now() < deadline, "not noticed");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    daemon.stop().await;
    let stopped = tokio::time::timeout(Duration::from_secs(5), watcher).await;
    stopped.unwrap().unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_add_request_is_set_up_once() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let looking = tokio::spawn({
        let state = Arc::clone(&daemon.state);
        async move {
            loop {
                sweep(&state).await;
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
    });
    let added = provision(daemon.ask(add(spec("a"))).await);
    assert!(added.provisioned && added.ready, "{added:?}");
    assert_eq!(added.note, None);
    assert!(added.job_id.is_some());
    let path = added.path.unwrap();
    daemon.look().await;
    looking.abort();
    assert_eq!(disk.steps.count(COMPOSER), 1);
    let entry = daemon.entry(&path).await.unwrap();
    assert!(entry.created);
    assert_eq!(entry.state, WorktreeState::Ready);
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_deleted_folder_is_unserved_until_it_is_back() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let path = disk.add("a");
    daemon.reaches(&path, WorktreeState::Ready).await;
    daemon
        .ok(Request::AddDomain {
            name: "shop-a".to_owned(),
            domain: "extra.test".to_owned(),
        })
        .await;

    let aside = path.with_file_name("aside");
    std::fs::rename(&path, &aside).unwrap();
    sweep(&daemon.state).await;
    assert_eq!(daemon.state_of(&path).await, Some(WorktreeState::Missing));
    assert_eq!(daemon.serves("a.shop.test").await, None);
    let listed = &daemon.worktrees(None).await[0];
    assert_eq!(listed.site, None);
    assert_eq!(listed.worktree.state, WorktreeState::Missing);
    let missing = daemon.waited(&path, 5).await;
    assert!(!missing.ready && missing.note.is_some());

    std::fs::rename(&aside, &path).unwrap();
    sweep(&daemon.state).await;
    assert_eq!(daemon.state_of(&path).await, Some(WorktreeState::Ready));
    for host in ["a.shop.test", "extra.test"] {
        assert_eq!(daemon.serves(host).await.as_deref(), Some("shop-a"));
    }
    assert_eq!(disk.steps.count(COMPOSER), 1);
    daemon.stop().await;
}

/// Nothing but the worktree's `HEAD` changes when it switches branches.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_branch_switched_in_a_worktree_is_noticed() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let path = disk.add("a");
    daemon.reaches(&path, WorktreeState::Ready).await;
    sweep(&daemon.state).await;
    git(&path, &["switch", "-q", "-c", "feature/b"]);
    sweep(&daemon.state).await;

    let entry = daemon.entry(&path).await.unwrap();
    assert_eq!(entry.branch, "feature/b");
    assert_eq!(entry.state, WorktreeState::Ready);
    let listed = &daemon.worktrees(None).await[0];
    assert_eq!(listed.worktree.branch, "feature/b");
    let site = daemon.site("shop-a").await.worktree.unwrap();
    assert_eq!(site.branch, "feature/b");
    assert_eq!(
        daemon.serves("a.shop.test").await.as_deref(),
        Some("shop-a")
    );
    daemon.stop().await;
}

/// Whether the installed git can store relative worktree paths (2.48).
fn git_has_relative_paths(repo: &Path) -> bool {
    let help = std::process::Command::new(git_program())
        .args(["worktree", "add", "-h"])
        .current_dir(repo)
        .output()
        .unwrap();
    let shown = [help.stdout, help.stderr].concat();
    String::from_utf8_lossy(&shown).contains("relative-paths")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_relative_path_worktree_keeps_its_settings_while_missing() {
    let disk = Disk::linked();
    if !git_has_relative_paths(&disk.repo) {
        eprintln!("skipped: this git has no --relative-paths");
        return;
    }
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let path = disk.repo.with_file_name("wt-a");
    let shown = path.to_str().unwrap();
    let add = [
        "worktree",
        "add",
        "-q",
        "--relative-paths",
        "-b",
        "a",
        shown,
    ];
    git(&disk.repo, &add);
    let pointer = std::fs::read_to_string(disk.repo.join(".git/worktrees/wt-a/gitdir")).unwrap();
    assert!(pointer.starts_with(".."), "{pointer}");
    daemon.reaches(&path, WorktreeState::Ready).await;
    let linked = daemon.state.config.lock().await.linked.clone();

    std::fs::remove_dir_all(&path).unwrap();
    sweep(&daemon.state).await;
    assert_eq!(daemon.state_of(&path).await, Some(WorktreeState::Missing));
    let cfg = daemon.state.config.lock().await;
    assert_eq!(cfg.linked, linked);
    assert!(cfg.domains.linked.contains_key("shop-a"));
    drop(cfg);
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_worktree_removed_with_git_goes_with_its_site() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let path = disk.add("a");
    daemon.reaches(&path, WorktreeState::Ready).await;
    let shown = path.to_str().unwrap();
    git(&disk.repo, &["worktree", "remove", "--force", shown]);
    sweep(&daemon.state).await;
    assert_eq!(daemon.entry(&path).await, None);
    let cfg = daemon.state.config.lock().await;
    assert_eq!(cfg.linked.len(), 1);
    assert!(cfg.domains.linked.is_empty());
    drop(cfg);
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nothing_changes_while_git_cannot_list() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let path = disk.add("a");
    daemon.reaches(&path, WorktreeState::Ready).await;
    let before = daemon.state.config.lock().await.clone();

    let (git_dir, aside) = (disk.repo.join(".git"), disk.repo.join("aside"));
    std::fs::rename(&git_dir, &aside).unwrap();
    std::fs::rename(&path, path.with_file_name("moved")).unwrap();
    daemon.look().await;
    assert_eq!(*daemon.state.config.lock().await, before);
    assert!(daemon.serves("a.shop.test").await.is_some());

    std::fs::rename(&aside, &git_dir).unwrap();
    sweep(&daemon.state).await;
    assert_eq!(daemon.state_of(&path).await, Some(WorktreeState::Missing));
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unstable_head_is_tried_again_later() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let path = disk.add("a");
    let lock = disk.repo.join(".git/worktrees/wt-a/index.lock");
    write(&lock, "");
    daemon.look().await;
    assert_eq!(daemon.entry(&path).await, None);
    let waited = daemon.waited(&path, 1).await;
    assert!(!waited.provisioned && !waited.ready);
    assert_eq!(waited.state, WorktreeState::Adding);
    assert_eq!(disk.steps.count(COMPOSER), 0);

    std::fs::remove_file(&lock).unwrap();
    daemon.reaches(&path, WorktreeState::Ready).await;
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_worktree_outlives_its_parent_site() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let first = disk.add("a");
    daemon.reaches(&first, WorktreeState::Ready).await;

    let name = "shop".to_owned();
    daemon.ok(Request::Unlink { name }).await;
    let second = disk.add("b");
    daemon.look().await;
    assert!(daemon.serves("a.shop.test").await.is_some());
    assert_eq!(daemon.site("shop-a").await.worktree.unwrap().parent, None);
    assert_eq!(daemon.entry(&second).await, None);
    assert!(matches!(
        daemon.wait(&second, 5).await,
        Response::Error {
            code: ErrorCode::NotFound,
            ..
        }
    ));

    daemon
        .ok(Request::Link {
            name: "store".to_owned(),
            path: disk.repo.clone(),
        })
        .await;
    daemon.reaches(&second, WorktreeState::Ready).await;
    assert!(daemon.serves("a.shop.test").await.is_some());
    assert!(daemon.serves("b.store.test").await.is_some());
    let parent = daemon.site("shop-a").await.worktree.unwrap().parent;
    assert_eq!(parent.as_deref(), Some("store"));
    assert_eq!(daemon.worktrees(Some("store")).await.len(), 2);
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn worktrees_from_before_the_first_scan_are_only_served() {
    let disk = Disk::linked();
    let old = disk.add("old");
    write(&old.join(".env"), "APP_URL=http://mine.test\n");
    let daemon = disk.start().await;
    daemon.look().await;
    assert_eq!(daemon.state_of(&old).await, Some(WorktreeState::NeedsSetup));
    assert!(daemon.serves("old.shop.test").await.is_some());
    assert!(disk.steps.labels.lock().unwrap().is_empty());
    let env = std::fs::read_to_string(old.join(".env")).unwrap();
    assert_eq!(env, "APP_URL=http://mine.test\n");
    let waited = daemon.waited(&old, 30).await;
    assert_eq!(waited.state, WorktreeState::NeedsSetup);
    assert!(waited.note.unwrap().contains("yerd worktree setup"));
    daemon.stop().await;

    let new = disk.add("new");
    let daemon = disk.start().await;
    daemon.reaches(&new, WorktreeState::Ready).await;
    assert_eq!(daemon.state_of(&old).await, Some(WorktreeState::NeedsSetup));
    assert_eq!(disk.steps.count(COMPOSER), 1);
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_first_scan_rule_holds_for_a_project_linked_later() {
    let disk = Disk::new();
    let old = disk.add("old");
    let daemon = disk.start().await;
    daemon.look().await;
    assert_eq!(daemon.entry(&old).await, None);
    daemon
        .ok(Request::Link {
            name: "shop".to_owned(),
            path: disk.repo.clone(),
        })
        .await;
    daemon.look().await;
    assert_eq!(daemon.state_of(&old).await, Some(WorktreeState::NeedsSetup));
    let new = disk.add("new");
    daemon.reaches(&new, WorktreeState::Ready).await;
    assert_eq!(disk.steps.count(COMPOSER), 1);
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_first_scan_rule_holds_for_a_disk_that_was_unplugged() {
    let disk = Disk::linked();
    let old = disk.add("old");
    let code = disk.repo.parent().unwrap().to_path_buf();
    let aside = code.with_file_name("unplugged");
    std::fs::rename(&code, &aside).unwrap();
    let daemon = disk.start().await;
    daemon.look().await;
    assert!(daemon.state.config.lock().await.scanned_repos.is_empty());

    std::fs::rename(&aside, &code).unwrap();
    daemon.look().await;
    assert_eq!(daemon.state_of(&old).await, Some(WorktreeState::NeedsSetup));
    assert_eq!(disk.steps.count(COMPOSER), 0);
    let new = disk.add("new");
    daemon.reaches(&new, WorktreeState::Ready).await;
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_worktree_added_again_at_the_same_path_is_a_new_one() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let mut request = spec("a");
    let path = disk.repo.with_file_name("wt-a");
    let shown = path.to_str().unwrap().to_owned();
    request.branch = None;
    request.git_args = vec!["-b".to_owned(), "a".to_owned(), shown];
    assert!(provision(daemon.ask(add(request)).await).ready);
    assert!(daemon.entry(&path).await.unwrap().created);

    disk.readd("a");
    sweep(&daemon.state).await;
    daemon.reaches(&path, WorktreeState::Ready).await;
    assert!(!daemon.entry(&path).await.unwrap().created);
    assert_eq!(disk.steps.count(COMPOSER), 2);
    daemon.stop().await;

    disk.readd("a");
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    daemon.reaches(&path, WorktreeState::Ready).await;
    assert_eq!(disk.steps.count(COMPOSER), 3);
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_setup_that_died_with_the_daemon_is_marked_interrupted() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let (a, b) = (disk.add("a"), disk.add("b"));
    daemon.reaches(&a, WorktreeState::Ready).await;
    daemon.reaches(&b, WorktreeState::Ready).await;
    daemon.stop().await;
    disk.configure(|cfg| {
        for (path, state) in [
            (&a, WorktreeState::Pending),
            (&b, WorktreeState::Provisioned),
        ] {
            let key = path.to_str().unwrap();
            cfg.worktrees.get_mut(key).unwrap().state = state;
        }
    });

    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    for path in [&a, &b] {
        let entry = daemon.entry(path).await.unwrap();
        assert_eq!(entry.state, WorktreeState::Failed);
        assert_eq!(entry.failure.as_deref(), Some("interrupted"));
    }
    let waited = daemon.waited(&a, 30).await;
    assert!(waited.note.unwrap().contains("interrupted"));
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_add_that_died_with_the_daemon_is_carried_on_with() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let path = disk.add("a");
    daemon.reaches(&path, WorktreeState::Ready).await;
    daemon.stop().await;
    disk.configure(|cfg| {
        cfg.linked.truncate(1);
        cfg.domains.linked.clear();
        let entry = cfg.worktrees.get_mut(path.to_str().unwrap()).unwrap();
        entry.state = WorktreeState::Adding;
        entry.created = true;
        entry.added.clear();
    });

    let daemon = disk.start().await;
    daemon.reaches(&path, WorktreeState::Ready).await;
    assert!(daemon.entry(&path).await.unwrap().created);
    assert_eq!(disk.steps.count(COMPOSER), 2);
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn waiting_right_after_git_finds_the_worktree() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    let path = disk.add("a");
    let waited = daemon.waited(&path, 30).await;
    assert!(waited.ready && waited.provisioned, "{waited:?}");
    assert_eq!(waited.path.as_deref(), Some(path.as_path()));
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn waiting_reports_running_out_of_time_and_failure() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    sweep(&daemon.state).await;
    disk.steps.set(Mood::Hang);
    let mut request = spec("a");
    request.timeout_seconds = 0;
    let added = provision(daemon.ask(add(request)).await);
    assert!(!added.provisioned && !added.ready, "{added:?}");
    assert!(added.note.unwrap().contains("yerd worktree wait"));
    let path = added.path.unwrap();
    let job_id = added.job_id.unwrap();
    let waited = daemon.waited(&path, 1).await;
    assert_eq!(waited.state, WorktreeState::Pending);
    assert_eq!(waited.job_id.as_ref(), Some(&job_id));

    daemon.ok(Request::JobCancel { job_id }).await;
    let cancelled = daemon.waited(&path, 30).await;
    assert_eq!(cancelled.state, WorktreeState::Failed);

    disk.steps.set(Mood::Fail);
    let failed = provision(daemon.ask(add(spec("b"))).await);
    assert_eq!(failed.state, WorktreeState::Failed);
    assert!(!failed.provisioned && !failed.ready);
    let note = failed.note.unwrap();
    assert!(
        note.contains("Installing dependencies") && note.contains("boom"),
        "{note}"
    );
    let failed = daemon.waited(&failed.path.unwrap(), 30).await;
    assert!(failed.note.unwrap().contains("Installing dependencies"));
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn waiting_refuses_what_is_not_a_worktree_of_a_site() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    for path in [disk.repo.clone(), disk.tmp.path().join("nowhere")] {
        let started = Instant::now();
        let reply = daemon.wait(&path, 30).await;
        assert!(
            matches!(
                reply,
                Response::Error {
                    code: ErrorCode::NotFound,
                    ..
                }
            ),
            "{reply:?}"
        );
        assert!(started.elapsed() < Duration::from_secs(10));
    }
    daemon.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_location_is_kept_and_used_by_the_next_add() {
    let disk = Disk::linked();
    let daemon = disk.start().await;
    let location = WorktreeLocation::Sibling;
    daemon.ok(Request::SetWorktreeLocation { location }).await;
    daemon.stop().await;

    let daemon = disk.start().await;
    match daemon.ask(Request::ListWorktrees { site: None }).await {
        Response::Worktrees { location, .. } => assert_eq!(location, WorktreeLocation::Sibling),
        other => panic!("{other:?}"),
    }
    let added = provision(daemon.ask(add(spec("feature/a"))).await);
    assert_eq!(
        added.path.unwrap(),
        disk.repo.with_file_name("shop-feature-a")
    );
    let listed = daemon.worktrees(Some("shop")).await;
    assert_eq!(listed[0].domain, "feature-a.shop.test");
    assert_eq!(listed[0].site.as_deref(), Some("shop-feature-a"));
    let site = Some("nope".to_owned());
    assert!(matches!(
        daemon.ask(Request::ListWorktrees { site }).await,
        Response::Error {
            code: ErrorCode::NotFound,
            ..
        }
    ));
    daemon.stop().await;
}
