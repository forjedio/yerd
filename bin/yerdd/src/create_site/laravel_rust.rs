//! Laravel Rust scaffolding (`laravel new <name> --rust`), the Laravel
//! Rust-specific body of the create-site job.
//!
//! Preflight checks the name, the target folder, Rust (>= 1.99) and Node, and
//! installs the managed Laravel CLI ([`crate::tools::laravel_cli`]) on first
//! use, without creating anything. Provisioning database creates a per-site `PostgreSQL`/`MySQL`
//! database through the same helpers as WordPress. Scaffolding runs the CLI in
//! the parent folder, Configuring switches the Cargo feature and `.env` to the
//! chosen database, and Migrating runs `laravel migrate`. Registering reuses
//! [`super::registration`]; the Laravel Rust hooks then give the site its port
//! and managed server, and the job syncs `APP_URL` explicitly because a parked
//! site may have been detected before its `.env` existed.
//!
//! The project folder is removed on failure only once the job owns it (after
//! Scaffolding's `remove_dir` of the empty folder Preflight validated), and only
//! up to Migrating. A database is dropped only when this job created it.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use yerd_core::laravel_rust as lr;
use yerd_core::Language;
use yerd_i18n::tr;
use yerd_services::{database, ServiceDefinition, ServiceRegistry};

use yerd_ipc::{CreateSiteSpec, LaravelRustDatabase, LaravelRustOptions};

use super::{wordpress, Outcome, StreamedOutcome};
use crate::public_url::UrlSyncOutcome;
use crate::state::DaemonState;
use crate::tools::{self, Tool};

/// Budget for the `rustc --version` probe.
const RUSTC_PROBE_TIMEOUT: Duration = Duration::from_secs(10);

/// How a database choice maps onto the app: the Yerd service to provision
/// (none for `SQLite`), the `laravel-rust` Cargo feature and `DB_CONNECTION`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Engine {
    service: Option<&'static str>,
    feature: &'static str,
    connection: &'static str,
}

fn engine(db: LaravelRustDatabase) -> Engine {
    match db {
        LaravelRustDatabase::Sqlite => Engine {
            service: None,
            feature: "database-sqlite",
            connection: "sqlite",
        },
        LaravelRustDatabase::Postgres => Engine {
            service: Some("postgres"),
            feature: "database-postgres",
            connection: "postgres",
        },
        LaravelRustDatabase::Mysql => Engine {
            service: Some("mysql"),
            feature: "database-mysql",
            connection: "mysql",
        },
    }
}

/// The app's `DATABASE_URL`. `MySQL` uses the passwordless loopback `root`
/// that Yerd's `MySQL` bootstrap grants (see `yerd_services::config_render`).
fn database_url(db: LaravelRustDatabase, port: u16, db_name: &str) -> String {
    match db {
        LaravelRustDatabase::Sqlite => "sqlite://storage/app/database.sqlite?mode=rwc".to_owned(),
        LaravelRustDatabase::Postgres => format!("postgres://postgres@127.0.0.1:{port}/{db_name}"),
        LaravelRustDatabase::Mysql => format!("mysql://root@127.0.0.1:{port}/{db_name}"),
    }
}

/// Budget for `laravel new` and `laravel migrate` (and Laravel Go's
/// `go mod tidy`): the first includes `npm install` and a cold compile of the
/// whole dependency tree, and the second may rebuild after the database switch.
pub(super) const BUILD_TIMEOUT: Duration = Duration::from_secs(60 * 60);

/// What `rustc --version` reported.
#[derive(Debug, Clone, PartialEq, Eq)]
enum RustProbe {
    /// No `rustc` on the job's `PATH`.
    Missing,
    /// `rustc` ran but failed, typically rustup with no usable toolchain.
    Broken(String),
    /// The parsed version.
    Found(String),
}

/// The Rust floor check on a probed `rustc`.
fn check_rust(lang: Language, probe: &RustProbe) -> Result<(), String> {
    match probe {
        RustProbe::Missing => Err(tr!(lang, "daemon-create-rust-missing")),
        RustProbe::Broken(detail) => Err(tr!(
            lang,
            "daemon-create-rustc-broken",
            detail = detail.as_str()
        )),
        RustProbe::Found(v) if !lr::rust_version_supported(v) => Err(tr!(
            lang,
            "daemon-create-rust-too-old",
            min = format!("{}.{}", lr::MIN_RUST.0, lr::MIN_RUST.1),
            found = v.as_str()
        )),
        RustProbe::Found(_) => Ok(()),
    }
}

/// The user's `PATH` directories with rustup's `~/.cargo/bin` first, so the
/// job builds with the same toolchain the desktop app checks rather than a
/// Homebrew or distro `rustc` listed earlier.
fn rust_first(cargo_bin: Option<PathBuf>, user_dirs: Vec<PathBuf>) -> Vec<PathBuf> {
    cargo_bin.into_iter().chain(user_dirs).collect()
}

/// A database this job provisioned on a Yerd service.
pub(super) struct Provisioned {
    pub(super) def: Arc<dyn ServiceDefinition>,
    pub(super) name: String,
    pub(super) port: u16,
    pub(super) created: bool,
}

/// Every phase of a Laravel Rust create, from Preflight to Registering.
pub(super) async fn run(
    id: &str,
    name: &str,
    spec: &CreateSiteSpec,
    options: &LaravelRustOptions,
    job_dir: &Path,
    state: &Arc<DaemonState>,
    mut cancel_rx: watch::Receiver<bool>,
) -> Outcome {
    let project_dir = spec.parent_dir.join(name);

    state.jobs.set_phase(id, "Preflight").await;
    let path_env = match preflight(id, name, spec, &project_dir, job_dir, state).await {
        Ok(path_env) => path_env,
        Err(msg) => return Outcome::Failed(msg),
    };
    let cli = match tools::laravel_cli::ensure(id, state).await {
        Ok(cli) => cli,
        Err(msg) => return Outcome::Failed(msg),
    };
    if super::is_cancelled(&cancel_rx) {
        return Outcome::Cancelled;
    }

    let db = match engine(options.database).service {
        Some(service) => match provision(id, name, service, state, &cancel_rx).await {
            Ok(db) => Some(db),
            Err(outcome) => return outcome,
        },
        None => None,
    };

    state.jobs.set_phase(id, "Scaffolding").await;
    match std::fs::remove_dir(&project_dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            drop_created(db.as_ref(), state).await;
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
        cli: &cli,
        path_env: &path_env,
        parent_dir: &spec.parent_dir,
        project_dir: &project_dir,
        database: options.database,
        db: db.as_ref(),
    };
    if let Err(outcome) = build.run(state, &mut cancel_rx).await {
        rollback_owned(&project_dir, db.as_ref(), state).await;
        return outcome;
    }

    register_app(id, name, spec, &project_dir, "Laravel Rust", state).await
}

/// The Registering phase shared by the Laravel Rust and Laravel Go bodies:
/// register the site with the default PHP (its own server serves it), sync
/// `APP_URL` explicitly, and log the URL. `label` names the framework in the
/// log's warning.
pub(super) async fn register_app(
    id: &str,
    name: &str,
    spec: &CreateSiteSpec,
    project_dir: &Path,
    label: &str,
    state: &Arc<DaemonState>,
) -> Outcome {
    state.jobs.set_phase(id, "Registering").await;
    let lang = state.lang();
    let default_php = state.config.lock().await.php.default;
    let register_spec = CreateSiteSpec {
        php: default_php,
        ..spec.clone()
    };
    if let Err(msg) =
        super::registration::register(name, &spec.parent_dir, project_dir, &register_spec, state)
            .await
    {
        return Outcome::Failed(tr!(lang, "daemon-create-registration-failed", error = msg));
    }
    let site = state.router.read().await.get(name).cloned();
    if let Some(site) = site {
        if crate::laravel_app::sync_app_url(&site, state).await == UrlSyncOutcome::Failed {
            tracing::warn!(site = %name, "couldn't sync APP_URL for a new {label} site");
            state
                .jobs
                .push_log(
                    id,
                    format!("warning: {}", tr!(lang, "daemon-create-app-url-failed")),
                )
                .await;
        }
    }
    let tld = state.config.lock().await.tld.as_str().to_owned();
    let url = crate::public_url::browser_url(state, &format!("{name}.{tld}"), spec.secure).await;
    state
        .jobs
        .push_log(id, tr!(lang, "daemon-create-serving", url = url))
        .await;
    Outcome::Succeeded
}

/// Everything that can fail cheaply, before the job creates anything. Returns
/// the `PATH` the CLI runs with.
async fn preflight(
    id: &str,
    name: &str,
    spec: &CreateSiteSpec,
    project_dir: &Path,
    job_dir: &Path,
    state: &Arc<DaemonState>,
) -> Result<OsString, String> {
    let lang = state.lang();
    if let Some(message) = lr::app_name_error(name) {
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
    let dirs = rust_first(tools::rustup::cargo_bin_if_present(), user_dirs.clone());
    let path_env = super::composed_path(&job_dir.join("bin"), None, &data_bin, &dirs, None);
    check_rust(lang, &rustc_version(&path_env, &spec.parent_dir).await)?;
    super::ensure_tool(id, Tool::Node, &user_dirs, state).await?;
    Ok(path_env)
}

/// `rustc --version` on `path_env`, with rustup told not to install a
/// missing toolchain.
async fn rustc_version(path_env: &OsStr, cwd: &Path) -> RustProbe {
    let mut cmd = tokio::process::Command::new("rustc");
    cmd.arg("--version")
        .current_dir(cwd)
        .env("PATH", path_env)
        .env("RUSTUP_AUTO_INSTALL", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let output = async {
        super::spawn_retrying_busy(&mut cmd)
            .await?
            .wait_with_output()
            .await
    };
    let out = match tokio::time::timeout(RUSTC_PROBE_TIMEOUT, output).await {
        Ok(Ok(out)) => out,
        Ok(Err(e)) if e.kind() == std::io::ErrorKind::NotFound => return RustProbe::Missing,
        Ok(Err(e)) => return RustProbe::Broken(e.to_string()),
        Err(_) => return RustProbe::Broken("timed out".to_owned()),
    };
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let first = stderr.lines().map(str::trim).find(|l| !l.is_empty());
        return RustProbe::Broken(first.unwrap_or("non-zero exit").to_owned());
    }
    tools::rustup::parse_version(&String::from_utf8_lossy(&out.stdout), "rustc").map_or_else(
        || RustProbe::Broken("unrecognised version output".to_owned()),
        RustProbe::Found,
    )
}

/// Ensure the service is running and create the site's database. A failure
/// drops only a database this job created.
pub(super) async fn provision(
    id: &str,
    name: &str,
    service: &str,
    state: &Arc<DaemonState>,
    cancel_rx: &watch::Receiver<bool>,
) -> Result<Provisioned, Outcome> {
    state.jobs.set_phase(id, "Provisioning database").await;
    let lang = state.lang();
    let db_name = wordpress::derive_db_name(name);
    if let Err(e) = database::validate_db_name(&db_name) {
        return Err(Outcome::Failed(tr!(
            lang,
            "daemon-create-invalid-db-name",
            error = e.to_string()
        )));
    }
    let Some(def) = ServiceRegistry::builtin().get(service) else {
        return Err(Outcome::Failed(tr!(
            lang,
            "daemon-create-unknown-db-engine"
        )));
    };
    wordpress::ensure_database_engine(id, &def, state)
        .await
        .map_err(Outcome::Failed)?;
    if super::is_cancelled(cancel_rx) {
        return Err(Outcome::Cancelled);
    }
    match crate::db_admin::create(def.id(), &db_name, state).await {
        yerd_ipc::Response::Ok => {}
        yerd_ipc::Response::Error { message, .. } => return Err(Outcome::Failed(message)),
        other => {
            return Err(Outcome::Failed(tr!(
                lang,
                "daemon-create-unexpected-response",
                response = format!("{other:?}")
            )))
        }
    }
    let port = wordpress::service_port(&def, state).await;
    let db = Provisioned {
        def,
        name: db_name,
        port,
        created: true,
    };
    if super::is_cancelled(cancel_rx) {
        drop_created(Some(&db), state).await;
        return Err(Outcome::Cancelled);
    }
    Ok(db)
}

pub(super) async fn drop_created(db: Option<&Provisioned>, state: &Arc<DaemonState>) {
    if let Some(db) = db.filter(|db| db.created) {
        let _ = crate::db_admin::drop(db.def.id(), &db.name, state).await;
    }
}

/// Undo a failure after the job took ownership of `project_dir`: remove it,
/// and drop the database only if this job created it.
pub(super) async fn rollback_owned(
    project_dir: &Path,
    db: Option<&Provisioned>,
    state: &Arc<DaemonState>,
) {
    match db {
        Some(db) => wordpress::rollback(project_dir, db.created, &db.def, &db.name, state).await,
        None => super::remove_tree(project_dir).await,
    }
}

/// The owned steps: Scaffolding, Configuring and Migrating.
struct Build<'a> {
    id: &'a str,
    name: &'a str,
    cli: &'a Path,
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
        jobs.push_log(self.id, format!("$ laravel new {} --rust", self.name))
            .await;
        jobs.push_log(self.id, tr!(lang, "daemon-create-starter-slow"))
            .await;
        let new = self.cli_command(&["new", self.name, "--rust"], self.parent_dir);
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
            StreamedOutcome::Ok if self.project_dir.join("Cargo.toml").is_file() => {}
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
        self.configure(state).await.map_err(Outcome::Failed)?;

        jobs.set_phase(self.id, "Migrating").await;
        jobs.push_log(self.id, "$ laravel migrate --no-interaction".to_owned())
            .await;
        let migrate = self.cli_command(&["migrate", "--no-interaction"], self.project_dir);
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

    fn cli_command(&self, args: &[&str], cwd: &Path) -> tokio::process::Command {
        let mut cmd = tokio::process::Command::new(self.cli);
        cmd.args(args).current_dir(cwd).env("PATH", self.path_env);
        cmd
    }

    /// Switch the `laravel-rust` Cargo feature and the `.env` database keys
    /// to the chosen database. The `.env` edit holds `state.url_sync`, the
    /// lock the `APP_URL` sync takes.
    async fn configure(&self, state: &Arc<DaemonState>) -> Result<(), String> {
        let engine = engine(self.database);
        let cargo_path = self.project_dir.join("Cargo.toml");
        let cargo = std::fs::read_to_string(&cargo_path)
            .map_err(|e| format!("{}: {e}", cargo_path.display()))?;
        let cargo = lr::set_database_feature(&cargo, engine.feature).ok_or_else(|| {
            tr!(
                state.lang(),
                "daemon-create-unexpected-starter-file",
                file = "Cargo.toml"
            )
        })?;
        std::fs::write(&cargo_path, cargo).map_err(|e| format!("{}: {e}", cargo_path.display()))?;

        let (port, db_name) = self.db.map_or((0, ""), |db| (db.port, db.name.as_str()));
        let url = database_url(self.database, port, db_name);
        let env_path = self.project_dir.join(".env");
        let _serial = state.url_sync.lock().await;
        let env = match std::fs::read_to_string(&env_path) {
            Ok(env) => env,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(format!("{}: {e}", env_path.display())),
        };
        let env = lr::set_env_values(
            &env,
            &[
                ("DB_CONNECTION", engine.connection),
                ("DATABASE_URL", url.as_str()),
            ],
        );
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
    use std::path::PathBuf;
    use yerd_core::{PhpVersion, SiteFramework};
    use yerd_ipc::{Framework, Response};

    const SKELETON_CARGO: &str = "[package]\nname = \"app\"\nrust-version = \"1.99\"\n\n[dependencies]\nlaravel-rust = { version = \"0.1\", features = [\"database-postgres\", \"redis\", \"sqs\"] }\n";
    const SKELETON_ENV: &str = "APP_NAME=app\nAPP_URL=http://localhost:8000\nDB_CONNECTION=postgres\nDATABASE_URL=postgres://postgres@127.0.0.1/laravel\n";

    #[test]
    fn engine_maps_each_database() {
        let cases = [
            (
                LaravelRustDatabase::Sqlite,
                None,
                "database-sqlite",
                "sqlite",
            ),
            (
                LaravelRustDatabase::Postgres,
                Some("postgres"),
                "database-postgres",
                "postgres",
            ),
            (
                LaravelRustDatabase::Mysql,
                Some("mysql"),
                "database-mysql",
                "mysql",
            ),
        ];
        for (db, service, feature, connection) in cases {
            assert_eq!(
                engine(db),
                Engine {
                    service,
                    feature,
                    connection
                },
                "{db:?}"
            );
        }
    }

    #[test]
    fn database_url_per_database() {
        let cases = [
            (
                LaravelRustDatabase::Sqlite,
                "sqlite://storage/app/database.sqlite?mode=rwc",
            ),
            (
                LaravelRustDatabase::Postgres,
                "postgres://postgres@127.0.0.1:5432/blog",
            ),
            (
                LaravelRustDatabase::Mysql,
                "mysql://root@127.0.0.1:5432/blog",
            ),
        ];
        for (db, want) in cases {
            assert_eq!(database_url(db, 5432, "blog"), want, "{db:?}");
        }
    }

    #[test]
    fn check_rust_cases() {
        assert!(check_rust(Language::En, &RustProbe::Found("1.99.0".into())).is_ok());
        assert!(check_rust(Language::En, &RustProbe::Found("1.100.1".into())).is_ok());
        let old = check_rust(Language::En, &RustProbe::Found("1.95.0".into())).unwrap_err();
        assert!(old.contains("found 1.95.0"), "{old}");
        assert!(
            old.contains("if your default toolchain is pinned, run `rustup default stable` first"),
            "{old}"
        );
        assert!(old.contains("Update on the rustup row in Tooling"), "{old}");
        assert!(old.contains("yerd install tool rustup"), "{old}");
        assert!(old.contains("rustup default stable"), "{old}");
        let missing = check_rust(Language::En, &RustProbe::Missing).unwrap_err();
        assert!(missing.contains("Rust isn't installed"), "{missing}");
        let broken = check_rust(
            Language::En,
            &RustProbe::Broken("no default toolchain".into()),
        )
        .unwrap_err();
        assert!(
            broken.contains("rustc didn't run (no default toolchain)"),
            "{broken}"
        );
        assert!(
            broken.contains("set up the stable toolchain with `yerd install tool rustup`"),
            "{broken}"
        );
        assert!(broken.contains("yerd install tool rustup"), "{broken}");
        assert!(
            broken.contains("install the toolchain it names"),
            "{broken}"
        );
        assert!(!broken.contains("isn't installed"), "{broken}");
    }

    #[test]
    fn rust_first_puts_cargo_bin_ahead_of_user_dirs() {
        let user = vec![
            PathBuf::from("/opt/homebrew/bin"),
            PathBuf::from("/usr/bin"),
        ];
        let cargo = PathBuf::from("/home/u/.cargo/bin");
        assert_eq!(
            rust_first(Some(cargo.clone()), user.clone()),
            vec![
                cargo,
                PathBuf::from("/opt/homebrew/bin"),
                PathBuf::from("/usr/bin")
            ]
        );
        assert_eq!(rust_first(None, user.clone()), user);
    }

    #[tokio::test]
    async fn start_accepts_laravel_rust_framework() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(crate::test_support::state_in(tmp.path()));
        let spec = CreateSiteSpec {
            name: "blog".to_owned(),
            parent_dir: tmp.path().to_path_buf(),
            php: PhpVersion::new(8, 4),
            secure: false,
            framework: Framework::LaravelRust {
                options: LaravelRustOptions {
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
    use super::test_fixture::{self, executable, quote};

    /// Scripted behaviour for the fake `rustc` and Laravel CLI. `{parent}` and
    /// `{config}` in a body are replaced by the quoted project parent and
    /// config dir.
    #[derive(Default)]
    struct Script {
        rustc_version: Option<&'static str>,
        rustc_extra: String,
        cli_version: Option<&'static str>,
        new_body: Option<String>,
        migrate_body: Option<String>,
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
            let fill = |body: &str| {
                body.replace("{parent}", &quote(&parent))
                    .replace("{config}", &quote(&state.dirs.config))
            };

            executable(
                &job_dir.join("bin").join("rustc"),
                &format!(
                    "#!/bin/sh\n{}\necho 'rustc {} (x 2026-11-25)'\n",
                    fill(&script.rustc_extra),
                    script.rustc_version.unwrap_or("1.100.1")
                ),
            );
            let new_body = script.new_body.unwrap_or_else(|| {
                format!(
                    "mkdir \"$2\" && printf '%s' {} > \"$2/Cargo.toml\" && printf '%s' {} > \"$2/.env\"",
                    quote(Path::new(SKELETON_CARGO)),
                    quote(Path::new(SKELETON_ENV)),
                )
            });
            let migrate_body = fill(&script.migrate_body.unwrap_or_else(|| {
                "mkdir -p storage/app && touch storage/app/database.sqlite".to_owned()
            }));
            test_fixture::fake_cli(
                &state,
                &calls,
                script.cli_version.unwrap_or(test_fixture::CLI_VERSION),
                &new_body,
                &migrate_body,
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

        fn spec(&self, name: &str) -> CreateSiteSpec {
            CreateSiteSpec {
                name: name.to_owned(),
                parent_dir: self.parent.clone(),
                php: PhpVersion::new(7, 4),
                secure: false,
                framework: Framework::LaravelRust {
                    options: LaravelRustOptions {
                        database: LaravelRustDatabase::Sqlite,
                    },
                },
            }
        }

        async fn run(&self, name: &str) -> Outcome {
            let spec = self.spec(name);
            let options = LaravelRustOptions {
                database: LaravelRustDatabase::Sqlite,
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

        async fn log(&self) -> String {
            test_fixture::job_log(&self.state, &self.job_id).await
        }

        async fn link(&self, name: &str, path: &Path) {
            test_fixture::link(&self.state, name, path).await;
        }
    }

    #[cfg(unix)]
    use super::test_fixture::failed;

    #[cfg(unix)]
    async fn assert_app_url(f: &Fixture, project: &Path, name: &str) {
        test_fixture::assert_app_url(&f.state, project, name).await;
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn sqlite_create_scaffolds_configures_and_registers() {
        let f = Fixture::new(Script::default()).await;
        match f.run("rusty").await {
            Outcome::Succeeded => {}
            Outcome::Failed(msg) => panic!("create failed: {msg}"),
            Outcome::Cancelled => panic!("create was cancelled"),
        }
        let project = f.parent.join("rusty");

        let cargo = std::fs::read_to_string(project.join("Cargo.toml")).unwrap();
        assert!(cargo.contains("[\"database-sqlite\", \"redis\""), "{cargo}");
        let env = std::fs::read_to_string(project.join(".env")).unwrap();
        assert!(env.contains("DB_CONNECTION=sqlite\n"), "{env}");
        assert!(
            env.contains("DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc\n"),
            "{env}"
        );
        assert!(project.join("storage/app/database.sqlite").is_file());
        assert_app_url(&f, &project, "rusty").await;
        assert!(f.cli_calls().contains("new rusty --rust"));
        assert!(f.cli_calls().contains("migrate --no-interaction"));

        let site = f.state.router.read().await.get("rusty").cloned().unwrap();
        assert_eq!(site.kind(), yerd_core::SiteKind::Linked);
        assert_eq!(
            f.state.framework_sites.read().await.get("rusty"),
            Some(&SiteFramework::LaravelRust)
        );
        let cfg = f.state.config.lock().await;
        assert_eq!(site.php(), cfg.php.default);
        assert!(cfg.laravel_rust.linked.contains_key("rusty"));
        let processes = cfg.site_processes.linked.get("rusty").unwrap();
        assert!(processes.set.get(lr::SERVER_PROCESS).is_some());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn app_url_is_synced_even_when_the_port_already_exists() {
        let f = Fixture::new(Script::default()).await;
        f.state
            .config
            .lock()
            .await
            .laravel_rust
            .linked
            .insert("rusty".to_owned(), 8555);
        assert!(matches!(f.run("rusty").await, Outcome::Succeeded));
        assert_app_url(&f, &f.parent.join("rusty"), "rusty").await;
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_taken_name_fails_before_any_work() {
        let f = Fixture::new(Script::default()).await;
        f.link("rusty", &f.tmp.path().join("elsewhere")).await;
        let msg = failed(f.run("rusty").await);
        assert!(
            msg.contains("a site named \"rusty\" already exists"),
            "{msg}"
        );
        assert!(f.cli_calls().is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failed_new_removes_the_project_and_logs_the_cli_output() {
        let f = Fixture::new(Script {
            new_body: Some(
                "mkdir \"$2\"\necho '{\"success\":false,\"error\":\"npm missing\"}'\nexit 1"
                    .to_owned(),
            ),
            ..Script::default()
        })
        .await;
        let msg = failed(f.run("rusty").await);
        assert!(msg.contains("laravel new failed"), "{msg}");
        assert!(!f.parent.join("rusty").exists());
        assert!(f.log().await.contains("\"error\":\"npm missing\""));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_new_without_cargo_toml_fails() {
        let f = Fixture::new(Script {
            new_body: Some("mkdir \"$2\"".to_owned()),
            ..Script::default()
        })
        .await;
        let msg = failed(f.run("rusty").await);
        assert!(msg.contains("laravel new failed"), "{msg}");
        assert!(!f.parent.join("rusty").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_non_empty_target_fails_preflight_untouched() {
        let f = Fixture::new(Script::default()).await;
        let project = f.parent.join("rusty");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(project.join("keep.txt"), "mine").unwrap();
        let msg = failed(f.run("rusty").await);
        assert!(msg.contains("not empty"), "{msg}");
        assert!(project.join("keep.txt").is_file());
        assert!(f.cli_calls().is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_target_filled_after_preflight_is_left_alone() {
        let f = Fixture::new(Script {
            rustc_extra: "mkdir -p {parent}/rusty && echo mine > {parent}/rusty/keep.txt"
                .to_owned(),
            ..Script::default()
        })
        .await;
        let msg = failed(f.run("rusty").await);
        assert!(msg.contains("no longer empty"), "{msg}");
        assert!(f.parent.join("rusty").join("keep.txt").is_file());
        assert!(f.cli_calls().is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failed_migrate_removes_the_project() {
        let f = Fixture::new(Script {
            migrate_body: Some("exit 1".to_owned()),
            ..Script::default()
        })
        .await;
        let msg = failed(f.run("rusty").await);
        assert!(msg.contains("laravel migrate failed"), "{msg}");
        assert!(!f.parent.join("rusty").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_registration_failure_keeps_the_project() {
        use std::os::unix::fs::PermissionsExt as _;
        if nix::unistd::geteuid().is_root() {
            return;
        }
        let f = Fixture::new(Script {
            migrate_body: Some(
                "mkdir -p storage/app && touch storage/app/database.sqlite && chmod 500 {config}"
                    .to_owned(),
            ),
            ..Script::default()
        })
        .await;
        let outcome = f.run("rusty").await;
        std::fs::set_permissions(&f.state.dirs.config, std::fs::Permissions::from_mode(0o755))
            .unwrap();
        let msg = failed(outcome);
        assert!(msg.contains("scaffolded, but registration failed"), "{msg}");
        assert!(f.parent.join("rusty").join("Cargo.toml").is_file());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn old_rust_fails_before_the_cli_runs() {
        let f = Fixture::new(Script {
            rustc_version: Some("1.95.0"),
            ..Script::default()
        })
        .await;
        let msg = failed(f.run("rusty").await);
        assert!(msg.contains("yerd install tool rustup"), "{msg}");
        assert!(f.cli_calls().is_empty());
        assert!(!f.parent.join("rusty").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn an_older_laravel_cli_still_creates_a_rust_app() {
        let f = Fixture::new(Script {
            cli_version: Some("0.4.2"),
            ..Script::default()
        })
        .await;
        assert!(matches!(f.run("rusty").await, Outcome::Succeeded));
        assert!(f.cli_calls().contains("new rusty --rust"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_name_starting_with_a_digit_fails_preflight() {
        let f = Fixture::new(Script::default()).await;
        let msg = failed(f.run("3d-shop").await);
        assert!(msg.contains("must start with a letter"), "{msg}");
        assert!(f.cli_calls().is_empty());
    }
}

/// Fakes shared by the Laravel Rust and Laravel Go job tests.
#[cfg(all(test, unix))]
#[allow(clippy::unwrap_used, clippy::panic)]
pub(super) mod test_fixture {
    use std::path::Path;

    use yerd_ipc::{Request, Response};

    use super::super::Outcome;
    use crate::state::DaemonState;

    /// The version the fake Laravel CLI reports unless a test overrides it.
    pub(crate) const CLI_VERSION: &str = "0.5.0";

    pub(crate) fn quote(p: &Path) -> String {
        super::super::sh_quote(p)
    }

    pub(crate) fn executable(path: &Path, body: &str) {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// A managed Node 22.12.0 set as the default, and the config dir.
    pub(crate) async fn fake_node(state: &DaemonState) {
        let root = yerd_platform::node::versions_dir(&state.dirs).join("22.12.0");
        let node_bin = root.join("node-v22.12.0-test/bin");
        std::fs::create_dir_all(&node_bin).unwrap();
        std::fs::write(root.join(".version"), "22.12.0").unwrap();
        for tool in ["node", "npm", "npx"] {
            std::fs::write(node_bin.join(tool), "fake").unwrap();
        }
        state.config.lock().await.node.default = Some("22.12.0".to_owned());
        std::fs::create_dir_all(&state.dirs.config).unwrap();
    }

    /// A fake managed Laravel CLI: `--version` prints `Laravel CLI <version>`;
    /// every other call is appended to `calls`, then `new` and `migrate` run
    /// their scripted bodies.
    pub(crate) fn fake_cli(
        state: &DaemonState,
        calls: &Path,
        version: &str,
        new_body: &str,
        migrate_body: &str,
    ) {
        executable(
            &crate::tools::laravel_cli::bin_path(&state.dirs),
            &format!(
                "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'Laravel CLI {version}'; exit 0; fi\necho \"$@\" >> {}\ncase \"$1\" in\nnew)\n{new_body}\n;;\nmigrate)\n{migrate_body}\n;;\nesac\n",
                quote(calls)
            ),
        );
    }

    pub(crate) async fn job_log(state: &DaemonState, id: &str) -> String {
        match state.jobs.poll(id, 0).await {
            Response::JobProgress { log, .. } => log.join("\n"),
            other => panic!("expected JobProgress, got {other:?}"),
        }
    }

    pub(crate) async fn link(state: &DaemonState, name: &str, path: &Path) {
        std::fs::create_dir_all(path).unwrap();
        let resp = crate::ipc_server::handle_mutation(
            Request::Link {
                name: name.to_owned(),
                path: path.to_path_buf(),
            },
            state,
        )
        .await;
        assert!(matches!(resp, Response::Ok), "{resp:?}");
    }

    pub(crate) fn failed(outcome: Outcome) -> String {
        match outcome {
            Outcome::Failed(msg) => msg,
            Outcome::Succeeded => panic!("expected failure, got success"),
            Outcome::Cancelled => panic!("expected failure, got cancelled"),
        }
    }

    pub(crate) async fn assert_app_url(
        state: &std::sync::Arc<DaemonState>,
        project: &Path,
        name: &str,
    ) {
        let env = std::fs::read_to_string(project.join(".env")).unwrap();
        let url = crate::public_url::site_url(state, &format!("{name}.test"), false).await;
        assert!(env.contains(&format!("APP_URL={url}\n")), "{env}");
    }
}
