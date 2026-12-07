//! Laravel Go scaffolding (`laravel new <name> --go`), the Laravel Go-specific
//! body of the create-site job.
//!
//! Preflight checks the name, the target folder, Go (>= 1.27, probed on the Go
//! the job will run, see [`tools::go::create_block`]), Node, and the managed
//! Laravel CLI ([`tools::laravel_cli`]), installing it on first use and
//! refusing one older than [`tools::laravel_cli::MIN_FOR_GO`], all without
//! creating anything. Provisioning database, the ownership rules and the
//! Registering phase are shared with [`super::laravel_rust`]. Scaffolding runs
//! the CLI in the parent folder; Configuring sets `DATABASE_URL` (the framework
//! picks its driver from the URL scheme, so `DB_CONNECTION` is never set) and,
//! for anything but `PostgreSQL`, swaps the driver in `bootstrap/app.go` and
//! runs `go mod tidy` with the same Go Preflight checked; Migrating runs
//! `laravel migrate`. Yerd sets no `GOTOOLCHAIN` or `GOFLAGS` for these steps.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::watch;
use yerd_core::laravel_go as lg;
use yerd_core::laravel_rust as lr;
use yerd_i18n::tr;
use yerd_ipc::{CreateSiteSpec, LaravelGoOptions, LaravelRustDatabase};

use super::laravel_rust::{self, Provisioned, BUILD_TIMEOUT};
use super::{Outcome, StreamedOutcome};
use crate::state::DaemonState;
use crate::tools::{self, go::GoCheck, Tool};

/// The Yerd service a database choice provisions (none for `SQLite`), and the
/// framework's driver package name.
fn engine(db: LaravelRustDatabase) -> (Option<&'static str>, &'static str) {
    match db {
        LaravelRustDatabase::Sqlite => (None, "sqlite"),
        LaravelRustDatabase::Postgres => (Some("postgres"), "postgres"),
        LaravelRustDatabase::Mysql => (Some("mysql"), "mysql"),
    }
}

/// The app's `DATABASE_URL`, in the forms the framework's database guide
/// documents. The `SQLite` file is created on first use inside the existing
/// `storage/`. `MySQL` uses the passwordless loopback `root` that Yerd's
/// `MySQL` bootstrap grants.
fn database_url(db: LaravelRustDatabase, port: u16, db_name: &str) -> String {
    match db {
        LaravelRustDatabase::Sqlite => "sqlite:storage/database.sqlite".to_owned(),
        LaravelRustDatabase::Postgres => format!("postgres://postgres@127.0.0.1:{port}/{db_name}"),
        LaravelRustDatabase::Mysql => format!("mysql://root@127.0.0.1:{port}/{db_name}"),
    }
}

/// What Preflight resolved for the owned steps.
struct Ready {
    path_env: OsString,
    go_bin: PathBuf,
    cli: PathBuf,
}

/// Every phase of a Laravel Go create, from Preflight to Registering.
pub(super) async fn run(
    id: &str,
    name: &str,
    spec: &CreateSiteSpec,
    options: &LaravelGoOptions,
    job_dir: &Path,
    state: &Arc<DaemonState>,
    mut cancel_rx: watch::Receiver<bool>,
) -> Outcome {
    let project_dir = spec.parent_dir.join(name);

    state.jobs.set_phase(id, "Preflight").await;
    let ready = match preflight(id, name, spec, &project_dir, job_dir, state).await {
        Ok(ready) => ready,
        Err(msg) => return Outcome::Failed(msg),
    };
    if super::is_cancelled(&cancel_rx) {
        return Outcome::Cancelled;
    }

    let db = match engine(options.database).0 {
        Some(service) => {
            match laravel_rust::provision(id, name, service, state, &cancel_rx).await {
                Ok(db) => Some(db),
                Err(outcome) => return outcome,
            }
        }
        None => None,
    };

    state.jobs.set_phase(id, "Scaffolding").await;
    match std::fs::remove_dir(&project_dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            laravel_rust::drop_created(db.as_ref(), state).await;
            return Outcome::Failed(tr!(
                state.lang(),
                "daemon-create-dir-no-longer-empty",
                path = project_dir.display().to_string(),
                error = e.to_string()
            ));
        }
    }

    let build = Build {
        id,
        name,
        cli: &ready.cli,
        go_bin: &ready.go_bin,
        path_env: &ready.path_env,
        parent_dir: &spec.parent_dir,
        project_dir: &project_dir,
        database: options.database,
        db: db.as_ref(),
    };
    if let Err(outcome) = build.run(state, &mut cancel_rx).await {
        laravel_rust::rollback_owned(&project_dir, db.as_ref(), state).await;
        return outcome;
    }

    laravel_rust::register_app(id, name, spec, &project_dir, "Laravel Go", state).await
}

/// Everything that can fail cheaply, before the job creates anything.
async fn preflight(
    id: &str,
    name: &str,
    spec: &CreateSiteSpec,
    project_dir: &Path,
    job_dir: &Path,
    state: &Arc<DaemonState>,
) -> Result<Ready, String> {
    let lang = state.lang();
    if let Some(message) = lg::app_name_error(name) {
        return Err(message);
    }
    if state.router.read().await.get(name).is_some() {
        return Err(tr!(lang, "daemon-create-site-exists", name = name));
    }
    super::check_target_dir(lang, project_dir)?;
    super::probe_writable(lang, &spec.parent_dir)?;

    let user_dirs = tools::external::resolve_user_path()
        .await
        .unwrap_or_default();
    let data_bin = tools::bin_dir(&state.dirs);
    let path_env = super::composed_path(&job_dir.join("bin"), None, &data_bin, &user_dirs, None);
    let check = tools::go::runtime_check(&data_bin, &state.dirs.data, &spec.parent_dir).await;
    if let Some(message) = tools::go::create_block(&check, state.lang()) {
        return Err(message);
    }
    let go_bin = match check {
        GoCheck::Managed { path, .. } | GoCheck::External { path, .. } => path,
        GoCheck::Missing | GoCheck::PathUnknown => {
            return Err(tr!(lang, "daemon-create-go-missing"))
        }
    };
    super::ensure_tool(id, Tool::Node, &user_dirs, state).await?;

    let cli = tools::laravel_cli::ensure(id, state).await?;
    let proxy_plan = crate::network::child_env_plan(state).await;
    let version = tools::laravel_cli::installed_version(&cli, &proxy_plan).await;
    if let Some(message) = tools::laravel_cli::go_block(version.as_deref(), state.lang()) {
        return Err(message);
    }
    Ok(Ready {
        path_env,
        go_bin,
        cli,
    })
}

/// The owned steps: Scaffolding, Configuring and Migrating.
struct Build<'a> {
    id: &'a str,
    name: &'a str,
    cli: &'a Path,
    go_bin: &'a Path,
    path_env: &'a OsStr,
    parent_dir: &'a Path,
    project_dir: &'a Path,
    database: LaravelRustDatabase,
    db: Option<&'a Provisioned>,
}

impl Build<'_> {
    async fn run(
        &self,
        state: &Arc<DaemonState>,
        cancel_rx: &mut watch::Receiver<bool>,
    ) -> Result<(), Outcome> {
        let jobs = &state.jobs;
        let lang = state.lang();
        jobs.push_log(self.id, format!("$ laravel new {} --go", self.name))
            .await;
        jobs.push_log(self.id, tr!(lang, "daemon-create-starter-slow"))
            .await;
        let new = self.command(self.cli, &["new", self.name, "--go"], self.parent_dir);
        match super::run_command_streamed(
            self.id,
            new,
            "laravel new",
            None,
            BUILD_TIMEOUT,
            state,
            cancel_rx,
        )
        .await
        {
            StreamedOutcome::Ok if self.project_dir.join("go.mod").is_file() => {}
            StreamedOutcome::Ok => {
                return Err(Outcome::Failed(tr!(
                    lang,
                    "daemon-create-step-failed",
                    step = "laravel new"
                )))
            }
            StreamedOutcome::Failed(msg) => {
                return Err(Outcome::Failed(tr!(
                    lang,
                    "daemon-create-step-failed-detail",
                    step = "laravel new",
                    error = msg
                )))
            }
            StreamedOutcome::Cancelled => return Err(Outcome::Cancelled),
        }

        jobs.set_phase(self.id, "Configuring").await;
        self.configure(state, cancel_rx).await?;

        jobs.set_phase(self.id, "Migrating").await;
        jobs.push_log(self.id, "$ laravel migrate --no-interaction".to_owned())
            .await;
        let migrate = self.command(self.cli, &["migrate", "--no-interaction"], self.project_dir);
        match super::run_command_streamed(
            self.id,
            migrate,
            "laravel migrate",
            None,
            BUILD_TIMEOUT,
            state,
            cancel_rx,
        )
        .await
        {
            StreamedOutcome::Ok => Ok(()),
            StreamedOutcome::Failed(msg) => Err(Outcome::Failed(tr!(
                lang,
                "daemon-create-step-failed-detail",
                step = "laravel migrate",
                error = msg
            ))),
            StreamedOutcome::Cancelled => Err(Outcome::Cancelled),
        }
    }

    fn command(&self, program: &Path, args: &[&str], cwd: &Path) -> tokio::process::Command {
        let mut cmd = tokio::process::Command::new(program);
        cmd.args(args).current_dir(cwd).env("PATH", self.path_env);
        cmd
    }

    /// Point the app at the chosen database: swap the driver in
    /// `bootstrap/app.go` and run `go mod tidy` unless it stays `PostgreSQL`,
    /// and set `DATABASE_URL`. The `.env` edit holds `state.url_sync`, the
    /// lock the `APP_URL` sync takes.
    async fn configure(
        &self,
        state: &Arc<DaemonState>,
        cancel_rx: &mut watch::Receiver<bool>,
    ) -> Result<(), Outcome> {
        let driver = engine(self.database).1;
        let switch = driver != "postgres";
        if switch {
            let app_path = self.project_dir.join(lg::APP_FILE);
            let app_go = std::fs::read_to_string(&app_path)
                .map_err(|e| Outcome::Failed(format!("{}: {e}", app_path.display())))?;
            let app_go = lg::set_database_driver(&app_go, driver).ok_or_else(|| {
                Outcome::Failed(tr!(
                    state.lang(),
                    "daemon-create-unexpected-starter-file",
                    file = "bootstrap/app.go"
                ))
            })?;
            std::fs::write(&app_path, app_go)
                .map_err(|e| Outcome::Failed(format!("{}: {e}", app_path.display())))?;
        }

        self.write_database_url(state)
            .await
            .map_err(Outcome::Failed)?;

        if !switch {
            return Ok(());
        }
        state
            .jobs
            .push_log(self.id, "$ go mod tidy".to_owned())
            .await;
        let tidy = self.command(self.go_bin, &["mod", "tidy"], self.project_dir);
        match super::run_command_streamed(
            self.id,
            tidy,
            "go mod tidy",
            None,
            BUILD_TIMEOUT,
            state,
            cancel_rx,
        )
        .await
        {
            StreamedOutcome::Ok => Ok(()),
            StreamedOutcome::Failed(msg) => Err(Outcome::Failed(tr!(
                state.lang(),
                "daemon-create-step-failed-detail",
                step = "go mod tidy",
                error = msg
            ))),
            StreamedOutcome::Cancelled => Err(Outcome::Cancelled),
        }
    }

    async fn write_database_url(&self, state: &Arc<DaemonState>) -> Result<(), String> {
        let (port, db_name) = self.db.map_or((0, ""), |db| (db.port, db.name.as_str()));
        let url = database_url(self.database, port, db_name);
        let env_path = self.project_dir.join(".env");
        let _serial = state.url_sync.lock().await;
        let env = match std::fs::read_to_string(&env_path) {
            Ok(env) => env,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(format!("{}: {e}", env_path.display())),
        };
        let env = lr::set_env_values(&env, &[("DATABASE_URL", url.as_str())]);
        std::fs::write(&env_path, env).map_err(|e| format!("{}: {e}", env_path.display()))
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use super::*;
    use yerd_core::{PhpVersion, SiteFramework};
    use yerd_ipc::{Framework, Response};

    #[test]
    fn engine_maps_each_database() {
        let cases = [
            (LaravelRustDatabase::Sqlite, None, "sqlite"),
            (LaravelRustDatabase::Postgres, Some("postgres"), "postgres"),
            (LaravelRustDatabase::Mysql, Some("mysql"), "mysql"),
        ];
        for (db, service, driver) in cases {
            assert_eq!(engine(db), (service, driver), "{db:?}");
        }
    }

    #[test]
    fn database_url_per_database() {
        let cases = [
            (
                LaravelRustDatabase::Sqlite,
                "sqlite:storage/database.sqlite",
            ),
            (
                LaravelRustDatabase::Postgres,
                "postgres://postgres@127.0.0.1:5432/blog",
            ),
            (
                LaravelRustDatabase::Mysql,
                "mysql://root@127.0.0.1:3306/blog",
            ),
        ];
        for (db, want) in cases {
            let port = if db == LaravelRustDatabase::Mysql {
                3306
            } else {
                5432
            };
            assert_eq!(database_url(db, port, "blog"), want, "{db:?}");
        }
    }

    #[tokio::test]
    async fn start_accepts_laravel_go_framework() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(crate::test_support::state_in(tmp.path()));
        let spec = CreateSiteSpec {
            name: "blog".to_owned(),
            parent_dir: tmp.path().to_path_buf(),
            php: PhpVersion::new(8, 4),
            secure: false,
            framework: Framework::LaravelGo {
                options: LaravelGoOptions {
                    database: LaravelRustDatabase::Sqlite,
                },
            },
        };
        match super::super::start(spec, state).await {
            Response::JobStarted { .. } => {}
            other => panic!("expected JobStarted, got {other:?}"),
        }
    }

    #[cfg(unix)]
    use super::super::laravel_rust::test_fixture::{self, executable, failed, quote};

    #[cfg(unix)]
    const STARTER_APP_GO: &str = "package bootstrap\n\nimport (\n\tlaravel \"go.laravel.com\"\n\t\"go.laravel.com/db\"\n\t\"go.laravel.com/db/postgres\"\n)\n\nfunc Options() laravel.Options {\n\treturn laravel.Options{\n\t\tDrivers:    []db.Driver{postgres.Driver},\n\t}\n}\n";

    #[cfg(unix)]
    const STARTER_ENV: &str = "APP_NAME=app\nAPP_KEY=base64:x\nAPP_URL=http://localhost:8000\nDATABASE_URL=postgres://postgres@127.0.0.1/laravel\n";

    /// Scripted behaviour for the fake Go and Laravel CLI.
    #[cfg(unix)]
    #[derive(Default)]
    struct Script {
        go_version: Option<&'static str>,
        tidy_body: Option<&'static str>,
        cli_version: Option<&'static str>,
        new_body: Option<String>,
        app_go: Option<&'static str>,
    }

    #[cfg(unix)]
    struct Fixture {
        tmp: tempfile::TempDir,
        state: Arc<DaemonState>,
        parent: PathBuf,
        job_dir: PathBuf,
        calls: PathBuf,
        job_id: String,
    }

    #[cfg(unix)]
    impl Fixture {
        async fn new(script: Script) -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let state = crate::test_support::state_in(tmp.path());
            test_fixture::fake_node(&state).await;

            let parent = tmp.path().join("projects");
            std::fs::create_dir_all(&parent).unwrap();
            let job_dir = tmp.path().join("job");
            let calls = tmp.path().join("cli-calls");

            executable(
                &tools::bin_dir(&state.dirs).join("go"),
                &format!(
                    "#!/bin/sh\ncase \"$1\" in\nversion) echo 'go version go{} linux/arm64' ;;\nmod) {} ;;\nesac\n",
                    script.go_version.unwrap_or("1.27.4"),
                    script.tidy_body.unwrap_or("touch tidy-ran"),
                ),
            );
            let new_body = script.new_body.unwrap_or_else(|| {
                format!(
                    "mkdir -p \"$2/bootstrap\" \"$2/storage\" && printf 'module app\\n\\ngo 1.27\\n\\nrequire go.laravel.com v0.2.0\\n' > \"$2/go.mod\" && printf '%s' {} > \"$2/bootstrap/app.go\" && printf '%s' {} > \"$2/.env\"",
                    quote(Path::new(script.app_go.unwrap_or(STARTER_APP_GO))),
                    quote(Path::new(STARTER_ENV)),
                )
            });
            test_fixture::fake_cli(
                &state,
                &calls,
                script.cli_version.unwrap_or(test_fixture::CLI_VERSION),
                &new_body,
                "touch storage/database.sqlite",
            );
            let job_id = state.jobs.create().await.0;
            Self {
                tmp,
                state: Arc::new(state),
                parent,
                job_dir,
                calls,
                job_id,
            }
        }

        async fn run(&self, name: &str) -> Outcome {
            let options = LaravelGoOptions {
                database: LaravelRustDatabase::Sqlite,
            };
            let spec = CreateSiteSpec {
                name: name.to_owned(),
                parent_dir: self.parent.clone(),
                php: PhpVersion::new(7, 4),
                secure: false,
                framework: Framework::LaravelGo {
                    options: options.clone(),
                },
            };
            let (_tx, rx) = watch::channel(false);
            run(
                &self.job_id,
                name,
                &spec,
                &options,
                &self.job_dir,
                &self.state,
                rx,
            )
            .await
        }

        fn cli_calls(&self) -> String {
            std::fs::read_to_string(&self.calls).unwrap_or_default()
        }

        /// A scaffolded project for the configure-only tests, as `laravel new`
        /// leaves it.
        fn scaffolded(&self, name: &str) -> PathBuf {
            let project = self.parent.join(name);
            std::fs::create_dir_all(project.join("bootstrap")).unwrap();
            std::fs::write(project.join(lg::APP_FILE), STARTER_APP_GO).unwrap();
            std::fs::write(project.join(".env"), STARTER_ENV).unwrap();
            project
        }

        async fn configure(&self, project: &Path, database: LaravelRustDatabase) -> Outcome {
            let service = engine(database).0.unwrap();
            let db = Provisioned {
                def: yerd_services::ServiceRegistry::builtin()
                    .get(service)
                    .unwrap(),
                name: "blog".to_owned(),
                port: 6543,
                created: false,
            };
            let cli = tools::laravel_cli::bin_path(&self.state.dirs);
            let go_bin = tools::bin_dir(&self.state.dirs).join("go");
            let path_env = OsString::from("/usr/bin:/bin");
            let build = Build {
                id: &self.job_id,
                name: "blog",
                cli: &cli,
                go_bin: &go_bin,
                path_env: &path_env,
                parent_dir: &self.parent,
                project_dir: project,
                database,
                db: Some(&db),
            };
            let (_tx, mut rx) = watch::channel(false);
            match build.configure(&self.state, &mut rx).await {
                Ok(()) => Outcome::Succeeded,
                Err(outcome) => outcome,
            }
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn sqlite_create_scaffolds_configures_and_registers() {
        let f = Fixture::new(Script::default()).await;
        match f.run("gopher").await {
            Outcome::Succeeded => {}
            Outcome::Failed(msg) => panic!("create failed: {msg}"),
            Outcome::Cancelled => panic!("create was cancelled"),
        }
        let project = f.parent.join("gopher");

        let app_go = std::fs::read_to_string(project.join(lg::APP_FILE)).unwrap();
        assert!(
            app_go.contains("\t\"go.laravel.com/db/sqlite\"\n"),
            "{app_go}"
        );
        assert!(app_go.contains("[]db.Driver{sqlite.Driver}"), "{app_go}");
        let env = std::fs::read_to_string(project.join(".env")).unwrap();
        assert!(
            env.contains("DATABASE_URL=sqlite:storage/database.sqlite\n"),
            "{env}"
        );
        assert!(!env.contains("DB_CONNECTION"), "{env}");
        assert!(project.join("tidy-ran").is_file());
        assert!(project.join("storage/database.sqlite").is_file());
        test_fixture::assert_app_url(&f.state, &project, "gopher").await;
        assert!(f.cli_calls().contains("new gopher --go"));
        assert!(f.cli_calls().contains("migrate --no-interaction"));

        let site = f.state.router.read().await.get("gopher").cloned().unwrap();
        assert_eq!(site.kind(), yerd_core::SiteKind::Linked);
        assert_eq!(
            f.state.framework_sites.read().await.get("gopher"),
            Some(&SiteFramework::LaravelGo)
        );
        let cfg = f.state.config.lock().await;
        assert_eq!(site.php(), cfg.php.default);
        assert!(cfg.laravel_go.linked.contains_key("gopher"));
        let processes = cfg.site_processes.linked.get("gopher").unwrap();
        assert!(processes.set.get("laravel-go").is_some());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn configure_postgres_keeps_the_starter_driver_and_skips_tidy() {
        let f = Fixture::new(Script::default()).await;
        let project = f.scaffolded("blog");
        assert!(matches!(
            f.configure(&project, LaravelRustDatabase::Postgres).await,
            Outcome::Succeeded
        ));
        assert_eq!(
            std::fs::read_to_string(project.join(lg::APP_FILE)).unwrap(),
            STARTER_APP_GO
        );
        let env = std::fs::read_to_string(project.join(".env")).unwrap();
        assert!(
            env.contains("DATABASE_URL=postgres://postgres@127.0.0.1:6543/blog\n"),
            "{env}"
        );
        assert!(!env.contains("DB_CONNECTION"), "{env}");
        assert!(!project.join("tidy-ran").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn configure_mysql_swaps_the_driver_and_tidies() {
        let f = Fixture::new(Script::default()).await;
        let project = f.scaffolded("blog");
        assert!(matches!(
            f.configure(&project, LaravelRustDatabase::Mysql).await,
            Outcome::Succeeded
        ));
        let app_go = std::fs::read_to_string(project.join(lg::APP_FILE)).unwrap();
        assert!(
            app_go.contains("\t\"go.laravel.com/db/mysql\"\n"),
            "{app_go}"
        );
        assert!(app_go.contains("[]db.Driver{mysql.Driver}"), "{app_go}");
        let env = std::fs::read_to_string(project.join(".env")).unwrap();
        assert!(
            env.contains("DATABASE_URL=mysql://root@127.0.0.1:6543/blog\n"),
            "{env}"
        );
        assert!(project.join("tidy-ran").is_file());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn an_old_laravel_cli_fails_before_anything_is_created() {
        let f = Fixture::new(Script {
            cli_version: Some("0.4.2"),
            ..Script::default()
        })
        .await;
        let msg = failed(f.run("gopher").await);
        assert!(
            msg.contains("Laravel CLI 0.4.2 installed, needs 0.5.0 or newer"),
            "{msg}"
        );
        assert!(msg.contains("yerd install tool laravel-cli"), "{msg}");
        assert!(f.cli_calls().is_empty());
        assert!(!f.parent.join("gopher").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn an_old_go_fails_before_the_cli_runs() {
        let f = Fixture::new(Script {
            go_version: Some("1.26.1"),
            ..Script::default()
        })
        .await;
        let msg = failed(f.run("gopher").await);
        assert!(
            msg.contains("Go 1.26.1 installed, needs 1.27 or newer"),
            "{msg}"
        );
        assert!(msg.contains("Update Go"), "{msg}");
        assert!(f.cli_calls().is_empty());
        assert!(!f.parent.join("gopher").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_taken_name_fails_before_any_work() {
        let f = Fixture::new(Script::default()).await;
        test_fixture::link(&f.state, "gopher", &f.tmp.path().join("elsewhere")).await;
        let msg = failed(f.run("gopher").await);
        assert!(
            msg.contains("a site named \"gopher\" already exists"),
            "{msg}"
        );
        assert!(f.cli_calls().is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_non_empty_target_fails_preflight_untouched() {
        let f = Fixture::new(Script::default()).await;
        let project = f.parent.join("gopher");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(project.join("keep.txt"), "mine").unwrap();
        let msg = failed(f.run("gopher").await);
        assert!(msg.contains("not empty"), "{msg}");
        assert!(project.join("keep.txt").is_file());
        assert!(f.cli_calls().is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_new_without_go_mod_fails_and_removes_the_project() {
        let f = Fixture::new(Script {
            new_body: Some("mkdir \"$2\"".to_owned()),
            ..Script::default()
        })
        .await;
        let msg = failed(f.run("gopher").await);
        assert!(msg.contains("laravel new failed"), "{msg}");
        assert!(!f.parent.join("gopher").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn an_unexpected_app_go_fails_and_removes_the_project() {
        let f = Fixture::new(Script {
            app_go: Some("package bootstrap\n"),
            ..Script::default()
        })
        .await;
        let msg = failed(f.run("gopher").await);
        assert!(msg.contains("unexpected bootstrap/app.go"), "{msg}");
        assert!(!f.parent.join("gopher").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failed_go_mod_tidy_removes_the_project() {
        let f = Fixture::new(Script {
            tidy_body: Some("exit 1"),
            ..Script::default()
        })
        .await;
        let msg = failed(f.run("gopher").await);
        assert!(msg.contains("go mod tidy failed"), "{msg}");
        assert!(!f.parent.join("gopher").exists());
        assert!(!f.cli_calls().contains("migrate"));
    }
}
