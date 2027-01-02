//! In-memory stand-ins for the worktree side effects, and a scratch Laravel
//! repository to run them against.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;

use yerd_config::{Config, ServiceInstance, WorktreeDatabaseRef, WorktreeEntry};
use yerd_core::PhpVersion;
use yerd_ipc::{JobId, JobState, Response, WorktreeAddSpec, WorktreeDbMode};

use super::ports::{Databases, ProcessSteps, Step, StepError, StepJob, StepRunner};
use super::{git::RealGit, provision, UserPath, WorktreeManager};
use crate::db_clone::{self, DatabaseOwner};
use crate::state::DaemonState;
use crate::test_support::{fake_php, state_in, FakePostgres};

/// What a scripted step does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FakeStep {
    /// Succeeds at once.
    Succeed,
    /// Fails with this message.
    Fail(String),
    /// Runs until the job is cancelled, then writes this file, if any, as a
    /// command still winding down would.
    UntilCancelled(Option<PathBuf>),
}

type Script = Arc<dyn Fn(&Step) -> FakeStep + Send + Sync>;

/// A [`StepRunner`] that records every step. Copies run for real; anything
/// else does what the script says, which is to succeed by default.
#[derive(Default)]
pub struct FakeSteps {
    steps: Mutex<Vec<Step>>,
    script: Mutex<Option<Script>>,
}

impl FakeSteps {
    /// Decides what each step from now on does.
    pub fn script(&self, script: impl Fn(&Step) -> FakeStep + Send + Sync + 'static) {
        *self.script.lock().unwrap() = Some(Arc::new(script));
    }

    /// Makes every step succeed again.
    pub fn succeed(&self) {
        *self.script.lock().unwrap() = None;
    }

    /// The steps run so far, oldest first.
    pub fn steps(&self) -> Vec<Step> {
        self.steps.lock().unwrap().clone()
    }

    /// The labels of the steps run so far, without the copies.
    pub fn labels(&self) -> Vec<String> {
        self.steps()
            .into_iter()
            .map(|step| step.label)
            .filter(|label| !label.starts_with("cp "))
            .collect()
    }

    /// Forgets the steps run so far.
    pub fn clear(&self) {
        self.steps.lock().unwrap().clear();
    }
}

#[async_trait]
impl StepRunner for FakeSteps {
    async fn run(&self, step: Step, job: &mut StepJob) -> Result<(), StepError> {
        job.check_cancelled()?;
        self.steps.lock().unwrap().push(step.clone());
        if step.label.starts_with("cp ") {
            return ProcessSteps.run(step, job).await;
        }
        let script = self.script.lock().unwrap().clone();
        match script.map_or(FakeStep::Succeed, |script| script(&step)) {
            FakeStep::Succeed => Ok(()),
            FakeStep::Fail(message) => Err(StepError::Failed(message)),
            FakeStep::UntilCancelled(file) => {
                job.cancel.wait_for(|cancelled| *cancelled).await.unwrap();
                if let Some(file) = file {
                    std::fs::write(file, "late").unwrap();
                }
                Err(StepError::Cancelled)
            }
        }
    }
}

/// A [`Databases`] that keeps names in memory and records ownership in the
/// config the way the real one does.
#[derive(Default)]
pub struct FakeDatabases {
    names: Mutex<BTreeMap<String, BTreeSet<String>>>,
    calls: Mutex<Vec<String>>,
    failure: Mutex<Option<String>>,
}

impl FakeDatabases {
    /// Adds a database Yerd did not create.
    pub fn insert(&self, service: &str, name: &str) {
        let mut names = self.names.lock().unwrap();
        names
            .entry(service.to_owned())
            .or_default()
            .insert(name.to_owned());
    }

    /// Whether `name` exists.
    pub fn has(&self, service: &str, name: &str) -> bool {
        let names = self.names.lock().unwrap();
        names.get(service).is_some_and(|set| set.contains(name))
    }

    /// The creates, copies and drops so far, oldest first.
    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    /// Makes every create, copy and drop fail with `message`, or work again.
    pub fn fail(&self, message: Option<&str>) {
        *self.failure.lock().unwrap() = message.map(str::to_owned);
    }

    fn start(&self, call: String) -> Result<(), String> {
        self.calls.lock().unwrap().push(call);
        self.failure.lock().unwrap().clone().map_or(Ok(()), Err)
    }

    fn add_new(&self, service: &str, name: &str) -> Result<(), String> {
        if self.has(service, name) {
            return Err(format!("database {name} exists"));
        }
        self.insert(service, name);
        Ok(())
    }
}

#[async_trait]
impl Databases for FakeDatabases {
    async fn ensure_running(&self, _: &str, _: &StepJob) -> Result<(), String> {
        Ok(())
    }

    async fn list(&self, service: &str, state: &DaemonState) -> Result<Vec<String>, String> {
        let names: Vec<String> = {
            let names = self.names.lock().unwrap();
            names.get(service).into_iter().flatten().cloned().collect()
        };
        db_clone::forget_unlisted(state, service, &names).await;
        Ok(names)
    }

    async fn create(
        &self,
        service: &str,
        name: &str,
        owner: &DatabaseOwner,
        state: &DaemonState,
    ) -> Result<(), String> {
        self.start(format!("create {name}"))?;
        self.add_new(service, name)?;
        db_clone::record(state, service, name, owner, true).await
    }

    async fn copy(
        &self,
        service: &str,
        source: &str,
        target: &str,
        owner: &DatabaseOwner,
        job: &mut StepJob,
    ) -> Result<(), StepError> {
        self.start(format!("copy {source} {target}"))?;
        self.add_new(service, target)?;
        db_clone::record(&job.state, service, target, owner, true).await?;
        Ok(())
    }

    async fn drop_database(
        &self,
        service: &str,
        name: &str,
        state: &DaemonState,
    ) -> Result<(), String> {
        let database = WorktreeDatabaseRef {
            service: service.to_owned(),
            name: name.to_owned(),
        };
        if !db_clone::is_owned(&*state.config.lock().await, &database) {
            return Err(format!("{name} is not one of Yerd's"));
        }
        self.start(format!("drop {name}"))?;
        let existed = {
            let mut names = self.names.lock().unwrap();
            names.entry(service.to_owned()).or_default().remove(name)
        };
        if !existed {
            return Err(format!("no database {name}"));
        }
        db_clone::forget_database(state, service, name).await
    }
}

/// A manager over real git, `steps` and `databases` that never starts the
/// user's shell.
pub fn manager(steps: Arc<FakeSteps>, databases: Arc<FakeDatabases>) -> Arc<WorktreeManager> {
    let path = UserPath::Fixed(Vec::new());
    Arc::new(WorktreeManager::new(
        Arc::new(RealGit::new(path.clone())),
        steps,
        databases,
        path,
    ))
}

/// Runs git in `dir` with a fixed identity, none of the user's config and no
/// repository taken from the environment.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let mut command = std::process::Command::new("git");
    for name in super::git::REPOSITORY_ENV {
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
    String::from_utf8(output.stdout).unwrap()
}

/// Commits `files` to a new repository at `dir` and returns its canonical path.
pub fn repo(dir: &Path, files: &[(&str, &str)]) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let dir = std::fs::canonicalize(dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    for (name, contents) in files {
        write(&dir.join(name), contents);
    }
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "first", "--allow-empty"]);
    dir
}

/// Writes `contents` to `path`, creating its folder.
pub fn write(path: &Path, contents: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
}

/// Makes every `git worktree add` in `repo` run `before`, in the new worktree,
/// and then die halfway through the checkout. The filter kills the add it runs
/// under and the checkout child between the two.
pub fn kill_adds(repo: &Path, before: &str) {
    write(&repo.join(".gitattributes"), "*.slow filter=kill\n");
    write(&repo.join("z.slow"), "z");
    git(repo, &["add", ".gitattributes", "z.slow"]);
    git(repo, &["commit", "-q", "-m", "slow"]);
    let smudge = format!(
        "add=$(ps -o ppid= -p $PPID); case \"$(ps -o command= -p $add)\" in \
         *'worktree add'*) {before}; kill -9 $add $PPID;; esac; cat"
    );
    git(repo, &["config", "filter.kill.smudge", &smudge]);
    git(repo, &["config", "filter.kill.required", "true"]);
}

/// The `.env` of the `shop` project in [`World`].
pub const SHOP_ENV: &str = "APP_URL=http://shop.test\nDB_CONNECTION=mysql\n\
    DB_HOST=127.0.0.1\nDB_PORT=3306\nDB_DATABASE=shop\n";

/// A daemon serving the Laravel project `shop` from a real repository, with
/// PHP 8.2 pinned, a `MySQL` service that has the database `shop`, and fakes
/// for every command and engine.
pub struct World {
    pub tmp: tempfile::TempDir,
    pub repo: PathBuf,
    pub state: Arc<DaemonState>,
    pub steps: Arc<FakeSteps>,
    pub databases: Arc<FakeDatabases>,
}

impl World {
    pub async fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let steps = Arc::new(FakeSteps::default());
        let databases = Arc::new(FakeDatabases::default());
        databases.insert("mysql", "shop");
        let mut state = state_in(tmp.path());
        state.worktrees = manager(Arc::clone(&steps), Arc::clone(&databases));
        for version in ["8.2", "8.3"] {
            fake_php(&state.dirs, version);
            write(
                &state.dirs.data.join(format!("php/php-{version}/bin/php")),
                "",
            );
        }
        write(&crate::tools::composer::phar_path(&state.dirs), "");
        let repo = repo(
            &tmp.path().join("code/shop"),
            &[
                ("artisan", ""),
                ("public/index.php", ""),
                ("composer.json", "{}"),
                ("composer.lock", "{}"),
                (
                    "package.json",
                    r#"{"scripts":{"build":"vite build","dev":"vite"}}"#,
                ),
                ("package-lock.json", "{}"),
                ("database/migrations/1_users.php", ""),
                (".gitignore", ".env\n*.sqlite*\nvendor\nnode_modules\n"),
            ],
        );
        write(&repo.join(".env"), SHOP_ENV);
        let world = Self {
            tmp,
            repo,
            state: Arc::new(state),
            steps,
            databases,
        };
        crate::project_file::link(&world.state, "shop", &world.repo)
            .await
            .unwrap();
        world
            .configure(|cfg| {
                let shop = cfg.linked.first_mut().unwrap();
                shop.set_php(PhpVersion::new(8, 2));
                shop.set_php_pinned(true);
                cfg.services
                    .instances
                    .insert("mysql".to_owned(), ServiceInstance::default());
            })
            .await;
        world
    }

    /// Moves the project to a `PostgreSQL` 16 that has the database `shop`.
    pub async fn use_postgres(&self) -> FakePostgres {
        let postgres = FakePostgres::configure(&self.state, "16.4").await;
        self.databases.insert("postgres", "shop");
        let env = SHOP_ENV
            .replace("mysql", "pgsql")
            .replace("3306", &postgres.port.to_string());
        write(&self.repo.join(".env"), &env);
        postgres
    }

    /// Changes the config the way a request would.
    pub async fn configure(&self, edit: impl FnOnce(&mut Config)) {
        let cfg = self.state.config.lock().await;
        let mut new = cfg.clone();
        edit(&mut new);
        crate::ipc_server::commit_config(cfg, new, &self.state, |_| None)
            .await
            .map_err(super::message_of)
            .unwrap();
    }

    /// Writes files to the main checkout and commits them on `branch`, which
    /// is created for the purpose, without leaving `main`.
    pub fn commit_on(&self, branch: &str, files: &[(&str, &str)]) {
        git(&self.repo, &["checkout", "-q", "-b", branch]);
        for (name, contents) in files {
            write(&self.repo.join(name), contents);
            git(&self.repo, &["add", "-f", name]);
        }
        git(&self.repo, &["commit", "-q", "-m", "change"]);
        git(&self.repo, &["checkout", "-q", "main"]);
    }

    /// A request for a worktree of `shop` on `branch`.
    pub fn spec(branch: &str, db: Option<WorktreeDbMode>) -> WorktreeAddSpec {
        WorktreeAddSpec {
            site: "shop".to_owned(),
            branch: Some(branch.to_owned()),
            base: None,
            git_args: Vec::new(),
            build: yerd_ipc::WorktreeBuild::Auto,
            db,
            migrate: true,
            wait: false,
            timeout_seconds: 300,
        }
    }

    /// Starts an add and returns its folder and job.
    pub async fn start_add(&self, spec: WorktreeAddSpec) -> (PathBuf, JobId) {
        match provision::add(spec, &self.state).await {
            Response::WorktreeProvision { provision } => {
                (provision.path.unwrap(), provision.job_id.unwrap())
            }
            other => panic!("the add was refused: {other:?}"),
        }
    }

    /// Adds a worktree on `branch` and waits until its job succeeded.
    pub async fn add(&self, branch: &str, db: Option<WorktreeDbMode>) -> PathBuf {
        let (path, job) = self.start_add(Self::spec(branch, db)).await;
        self.succeeds(&job).await;
        path
    }

    /// Waits for a job to end, and returns how it did, its error and its log.
    pub async fn wait(&self, job: &str) -> (JobState, Option<String>, Vec<String>) {
        let ended = async {
            loop {
                let Response::JobProgress {
                    state, error, log, ..
                } = self.state.jobs.poll(job, 0).await
                else {
                    panic!("no job {job}");
                };
                if state != JobState::Running {
                    return (state, error, log);
                }
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
        };
        let limit = std::time::Duration::from_secs(60);
        let ended = tokio::time::timeout(limit, ended).await.unwrap();
        self.released().await;
        ended
    }

    /// Waits until no finished job still holds its claim.
    async fn released(&self) {
        for _ in 0..200 {
            let mut busy = false;
            for path in self.state.config.lock().await.worktrees.keys() {
                let held = self.state.worktrees.claim_info(Path::new(path));
                if let Some(job) = held.and_then(|held| held.job_id) {
                    let polled = self.state.jobs.poll(&job, 0).await;
                    busy |= !matches!(
                        polled,
                        Response::JobProgress {
                            state: JobState::Running,
                            ..
                        }
                    );
                }
            }
            if !busy {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    }

    /// Waits for a job that has to succeed and returns its log.
    pub async fn succeeds(&self, job: &str) -> Vec<String> {
        let (state, error, log) = self.wait(job).await;
        assert_eq!(state, JobState::Succeeded, "{error:?}\n{log:#?}");
        log
    }

    /// Waits for a job that has to fail and returns its error.
    pub async fn fails(&self, job: &str) -> String {
        let (state, error, log) = self.wait(job).await;
        assert_eq!(state, JobState::Failed, "{log:#?}");
        error.unwrap()
    }

    /// The job a setup or a database switch started.
    pub fn job(response: Response) -> JobId {
        match response {
            Response::JobStarted { job_id } => job_id,
            other => panic!("no job was started: {other:?}"),
        }
    }

    /// Waits for `reached` while `job` runs, and shows how the job is doing when
    /// it takes too long.
    pub async fn until(&self, job: &str, reached: impl Fn() -> bool) {
        for _ in 0..12_000 {
            if reached() {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        panic!("never reached: {:#?}", self.state.jobs.poll(job, 0).await);
    }

    /// Waits until the steps run so far include `label`.
    pub async fn reaches(&self, label: &str) {
        let limit = std::time::Duration::from_secs(60);
        let reached = async {
            while !self.steps.labels().iter().any(|l| l.contains(label)) {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
        };
        tokio::time::timeout(limit, reached).await.unwrap();
    }

    /// The registry entry of the worktree at `path`.
    pub async fn entry(&self, path: &Path) -> Option<WorktreeEntry> {
        let cfg = self.state.config.lock().await;
        let entry = cfg.worktrees.get(path.to_str().unwrap()).cloned();
        let saved = Config::load(&self.state.config_path).unwrap();
        assert_eq!(saved.worktrees, cfg.worktrees);
        entry
    }

    /// The paths git lists, without the main checkout.
    pub fn listed(&self) -> Vec<PathBuf> {
        git(&self.repo, &["worktree", "list", "--porcelain"])
            .lines()
            .filter_map(|line| line.strip_prefix("worktree "))
            .skip(1)
            .map(PathBuf::from)
            .collect()
    }

    /// The value of `key` in the `.env` of `root`.
    pub fn env(root: &Path, key: &str) -> Option<String> {
        let text = std::fs::read_to_string(root.join(".env")).unwrap();
        yerd_core::dotenv::env_value(&text, key).map(std::borrow::Cow::into_owned)
    }
}
