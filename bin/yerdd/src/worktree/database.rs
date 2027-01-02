//! The worktree's database: shared with the main checkout, or its own on one
//! of Yerd's engines or in a `SQLite` file.
//!
//! An isolated name goes into `.env` only once its database is ready, and only
//! a database with a complete record that no other worktree uses is ever
//! dropped or offered again.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use yerd_config::{Config, LocalFile, WorktreeDatabaseRef, WorktreeEntry, LOCAL_PROJECT_FILE_NAME};
use yerd_core::dotenv::{env_value, set_env_values};
use yerd_core::worktree::names::{database_name, unique_database_name};
use yerd_core::worktree::plan::{
    guard_database, parent_database, resolve_auto, sqlite_placement, EnvDatabase, ExpectedDatabase,
    SqlConnection, SqlDriver, SqlitePlacement, WorktreeDbMode,
};
use yerd_core::Language;
use yerd_i18n::tr;
use yerd_ipc::{ErrorCode, Response};

use super::files::Staging;
use super::ports::{StepError, StepJob};
use super::{edit_entry, env, error, resolve, resolves_inside, Checkout};
use crate::db_clone::{self, is_owned, DatabaseOwner};
use crate::state::DaemonState;

const DATABASE_KEY: &str = "DB_DATABASE";
/// The files `SQLite` keeps beside a database.
const SQLITE_SIDE_FILES: [&str; 3] = ["-wal", "-shm", "-journal"];

/// The engines a worktree can have its own database on.
const SERVICES: [(&str, SqlDriver); 3] = [
    ("mysql", SqlDriver::MySql),
    ("mariadb", SqlDriver::MariaDb),
    ("postgres", SqlDriver::Postgres),
];

/// Whether `mode` gives the worktree a database other than the one its `.env`
/// would point at anyway.
pub(super) fn is_isolating(mode: Option<&WorktreeDbMode>) -> bool {
    !matches!(mode, None | Some(WorktreeDbMode::Share))
}

fn is_fresh(mode: &WorktreeDbMode) -> bool {
    matches!(
        mode,
        WorktreeDbMode::Empty | WorktreeDbMode::Reset | WorktreeDbMode::Reseed
    )
}

/// One of Yerd's engines that an `.env` connects to.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Engine {
    service: &'static str,
    driver: SqlDriver,
    port: u16,
}

/// The engine `connection` reaches: on this machine, on that port and speaking
/// that protocol.
fn engine_for(cfg: &Config, connection: &SqlConnection) -> Option<Engine> {
    SERVICES
        .iter()
        .filter_map(|(service, driver)| engine(cfg, service, *driver))
        .find(|engine| {
            connection.is_local()
                && connection.port == engine.port
                && connection.driver.is_compatible(engine.driver)
        })
}

fn engine(cfg: &Config, service: &'static str, driver: SqlDriver) -> Option<Engine> {
    let instance = cfg.services.instances.get(service)?;
    let port = instance.port.unwrap_or_else(|| driver.default_port());
    Some(Engine {
        service,
        driver,
        port,
    })
}

/// What has to happen to give a worktree its database on a server.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ServerPlan {
    /// Use the main checkout's database.
    Share,
    /// Point `.env` at a database that is ready.
    Use(String),
    /// Create an empty database, after dropping the one it replaces. Records
    /// in `forget` are left from copies that never finished.
    Create {
        replace: Option<String>,
        forget: Vec<String>,
    },
    /// Copy this database.
    Copy { source: String, forget: Vec<String> },
}

/// Why a mode cannot be carried out.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Refusal {
    /// It would replace this database or file, which the user may want.
    Kept(String),
    /// Another worktree uses this database.
    InUse(String),
    /// There is no kept database for the branch.
    NothingKept,
    /// No worktree is on this branch.
    UnknownBranch(String),
}

impl Refusal {
    fn into_response(self, lang: Language) -> Response {
        match self {
            Self::Kept(name) => error(
                ErrorCode::DatabaseKept,
                tr!(lang, "daemon-worktree-database-kept", name = name),
            ),
            Self::InUse(name) => error(
                ErrorCode::InvalidPath,
                tr!(lang, "daemon-worktree-database-in-use", name = name),
            ),
            Self::NothingKept => error(
                ErrorCode::NotFound,
                tr!(lang, "daemon-worktree-database-none-kept"),
            ),
            Self::UnknownBranch(branch) => error(
                ErrorCode::NotFound,
                tr!(lang, "daemon-worktree-database-no-branch", branch = branch),
            ),
        }
    }
}

/// Whether a worktree other than `key` uses the database.
pub(super) fn used_by_another(cfg: &Config, key: &str, database: &WorktreeDatabaseRef) -> bool {
    cfg.worktrees
        .iter()
        .any(|(path, entry)| path != key && entry.database.as_ref() == Some(database))
}

/// Plans `mode` for the worktree `key` from the registry and the records,
/// which the caller brings in step with the engine first. `parent` is the main
/// checkout's database.
fn plan_server(
    cfg: &Config,
    key: &str,
    entry: &WorktreeEntry,
    service: &str,
    parent: &str,
    mode: &WorktreeDbMode,
) -> Result<ServerPlan, Refusal> {
    let own = entry
        .database
        .as_ref()
        .filter(|database| database.service == service && is_owned(cfg, database));
    let of_branch = |complete: bool| {
        cfg.worktree_databases.iter().filter(move |record| {
            record.database.service == service
                && record.repo == entry.repo
                && record.branch == entry.branch
                && record.complete == complete
        })
    };
    let free = |database: &&WorktreeDatabaseRef| !used_by_another(cfg, key, database);
    let kept = own.or_else(|| of_branch(true).map(|r| &r.database).find(free));
    let busy = of_branch(true).map(|r| &r.database).find(|d| !free(d));
    let forget = || -> Vec<String> {
        of_branch(false)
            .map(|record| record.database.name.clone())
            .collect()
    };
    let existing = |missing: Refusal| match (kept, busy) {
        (Some(database), _) if free(&database) => Ok(database.name.clone()),
        (Some(database), _) | (None, Some(database)) => Err(Refusal::InUse(database.name.clone())),
        (None, None) => Err(missing),
    };
    let refuse_kept = || match kept {
        Some(database) => Err(Refusal::Kept(database.name.clone())),
        None => Ok(()),
    };
    match mode {
        WorktreeDbMode::Share | WorktreeDbMode::Auto => Ok(ServerPlan::Share),
        WorktreeDbMode::Reuse => existing(Refusal::NothingKept).map(ServerPlan::Use),
        WorktreeDbMode::Empty => {
            refuse_kept()?;
            Ok(ServerPlan::Create {
                replace: None,
                forget: forget(),
            })
        }
        WorktreeDbMode::Reset | WorktreeDbMode::Reseed => {
            let replace = match existing(Refusal::NothingKept) {
                Ok(name) => Some(name),
                Err(Refusal::NothingKept) => None,
                Err(refusal) => return Err(refusal),
            };
            Ok(ServerPlan::Create {
                replace,
                forget: forget(),
            })
        }
        WorktreeDbMode::CloneMain => {
            refuse_kept()?;
            Ok(ServerPlan::Copy {
                source: parent.to_owned(),
                forget: forget(),
            })
        }
        WorktreeDbMode::CloneBranch(branch) => {
            let source = source_entry(cfg, key, &entry.repo, branch)?;
            refuse_kept()?;
            let name = source
                .1
                .database
                .as_ref()
                .filter(|database| database.service == service)
                .map_or(parent, |database| &database.name);
            Ok(ServerPlan::Copy {
                source: name.to_owned(),
                forget: forget(),
            })
        }
    }
}

/// The worktree of `repo` on `branch`, other than `key`.
fn source_entry<'a>(
    cfg: &'a Config,
    key: &str,
    repo: &str,
    branch: &str,
) -> Result<(&'a String, &'a WorktreeEntry), Refusal> {
    cfg.worktrees
        .iter()
        .find(|(path, entry)| *path != key && entry.repo == repo && entry.branch == branch)
        .ok_or_else(|| Refusal::UnknownBranch(branch.to_owned()))
}

/// Checks an explicitly requested `mode` before a job starts, so a request
/// that would replace a database or cannot work is refused at once. `entry` is
/// the worktree's, or what it will be for one that is about to be added. Only
/// what is known without starting an engine is checked; the job checks again.
pub(super) async fn check_request(
    state: &DaemonState,
    root: &Path,
    entry: &WorktreeEntry,
    mode: &WorktreeDbMode,
) -> Result<(), Response> {
    let lang = state.lang();
    let key = root.to_string_lossy();
    let repo = Path::new(&entry.repo);
    let Ok(Some(parent_env)) = env::read(repo) else {
        return Ok(());
    };
    match parent_database(&parent_env) {
        EnvDatabase::Sql(connection) => {
            let engine = engine_for(&*state.config.lock().await, &connection);
            let Some(engine) = engine else {
                return Ok(());
            };
            let _ = state.worktrees.databases.list(engine.service, state).await;
            let cfg = state.config.lock().await;
            plan_server(
                &cfg,
                &key,
                entry,
                engine.service,
                &connection.database,
                mode,
            )
            .map(|_| ())
            .map_err(|refusal| refusal.into_response(lang))
        }
        EnvDatabase::Sqlite(parent_value) => {
            if let WorktreeDbMode::CloneBranch(branch) = mode {
                let cfg = state.config.lock().await;
                source_entry(&cfg, &key, &entry.repo, branch)
                    .map_err(|refusal| refusal.into_response(lang))?;
            }
            let own_env = env::read(root).ok().flatten();
            match place_sqlite(own_env.as_deref(), parent_value, repo, root, false) {
                SqlitePlacement::Own { target, .. }
                    if *mode == WorktreeDbMode::Empty && holds_data(&target) =>
                {
                    Err(Refusal::Kept(target.display().to_string()).into_response(lang))
                }
                _ => Ok(()),
            }
        }
        EnvDatabase::Unsupported(_) => Ok(()),
    }
}

/// Where the worktree's `SQLite` file goes: by its own `.env` when that uses
/// `SQLite`, else by the main checkout's `parent_value`. An absolute path is
/// followed through its symlinks first, so it compares with the canonical
/// checkout folders.
fn place_sqlite(
    own_env: Option<&str>,
    parent_value: Option<String>,
    repo: &Path,
    root: &Path,
    tracked: bool,
) -> SqlitePlacement {
    let value = match own_env.map(parent_database) {
        Some(EnvDatabase::Sqlite(value)) => value,
        _ => parent_value,
    };
    let value = value.map(|value| match resolve(Path::new(&value)) {
        Some(path) if Path::new(&value).is_absolute() => path.to_string_lossy().into_owned(),
        _ => value,
    });
    sqlite_placement(value.as_deref(), repo, root, tracked)
}

fn holds_data(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|file| file.len() > 0)
}

/// Replaces `auto` with what it means for this worktree. Only a server
/// database is decided by comparing migrations; `SQLite` always gets a copy.
pub(super) fn resolve_mode(
    repo: &Path,
    root: &Path,
    mode: Option<WorktreeDbMode>,
) -> Option<WorktreeDbMode> {
    let parent_env = env::read(repo).ok().flatten().unwrap_or_default();
    match (mode, parent_database(&parent_env)) {
        (Some(WorktreeDbMode::Auto), EnvDatabase::Sql(_)) => {
            Some(resolve_auto(&migrations(repo), &migrations(root)))
        }
        (mode, _) => mode,
    }
}

fn migrations(root: &Path) -> BTreeSet<String> {
    std::fs::read_dir(root.join("database/migrations"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|file| file.file_name().into_string().ok())
        .filter(|name| Path::new(name).extension().is_some_and(|ext| ext == "php"))
        .collect()
}

/// Gives the worktree the database `mode` asks for and points its `.env` at
/// it. `changed` is set once an existing database has been dropped or emptied
/// or the worktree's entry or `.env` names another one, after which a failure
/// can no longer leave things as they were.
pub(super) async fn prepare(
    job: &mut StepJob,
    checkout: &Checkout,
    mode: Option<&WorktreeDbMode>,
    changed: &mut bool,
) -> Result<(), StepError> {
    let lang = job.state.lang();
    if mode.is_some() {
        refuse_cached_config(lang, &checkout.root)?;
    }
    let Some(parent_env) = env::read(&checkout.repo)? else {
        return match mode {
            Some(mode) if is_isolating(Some(mode)) => {
                Err(tr!(lang, "daemon-worktree-env-missing").into())
            }
            _ => Ok(()),
        };
    };
    match parent_database(&parent_env) {
        EnvDatabase::Sqlite(parent_value) => {
            sqlite(job, checkout, mode, parent_value, changed).await
        }
        EnvDatabase::Sql(connection) => match mode {
            None => Ok(()),
            Some(mode) => server(job, checkout, mode, &connection, changed).await,
        },
        EnvDatabase::Unsupported(reason) => match mode {
            None => Ok(()),
            Some(WorktreeDbMode::Share) => {
                let value = env_value(&parent_env, DATABASE_KEY).unwrap_or_default();
                share(job, checkout, &value, changed).await
            }
            Some(_) => Err(tr!(
                lang,
                "daemon-worktree-database-unsupported",
                reason = reason.to_string()
            )
            .into()),
        },
    }
}

/// Points the worktree back at the main checkout's database `value`. Its own
/// one is kept, so it can be used again.
async fn share(
    job: &StepJob,
    checkout: &Checkout,
    value: &str,
    changed: &mut bool,
) -> Result<(), StepError> {
    if env::is_tracked(job, checkout).await? {
        job.warn(&tr!(job.state.lang(), "daemon-worktree-env-tracked"))
            .await;
    } else if env::read(&checkout.root)?.is_some() {
        env::set(job, checkout, &[(DATABASE_KEY, value)]).await?;
        *changed = true;
    }
    edit_entry(&job.state, &checkout.key, |entry| entry.database = None).await?;
    set_isolated(job, checkout, false).await;
    Ok(())
}

async fn server(
    job: &mut StepJob,
    checkout: &Checkout,
    mode: &WorktreeDbMode,
    connection: &SqlConnection,
    changed: &mut bool,
) -> Result<(), StepError> {
    let state = Arc::clone(&job.state);
    let lang = state.lang();
    if *mode == WorktreeDbMode::Share {
        return share(job, checkout, &connection.database, changed).await;
    }
    if env::is_tracked(job, checkout).await? {
        return Err(tr!(lang, "daemon-worktree-database-env-tracked").into());
    }
    let engine = engine_for(&*state.config.lock().await, connection).ok_or_else(|| {
        tr!(
            lang,
            "daemon-worktree-database-no-service",
            database = connection.to_string()
        )
    })?;
    refuse_other_engine(lang, checkout, &engine)?;
    let databases = &state.worktrees.databases;
    databases.ensure_running(engine.service, job).await?;
    job.check_cancelled()?;
    let listed = databases.list(engine.service, &state).await?;

    let Checkout { key, entry, .. } = checkout;
    let owner = DatabaseOwner {
        repo: entry.repo.clone(),
        branch: entry.branch.clone(),
    };
    let interrupted = entry
        .database
        .as_ref()
        .filter(|own| own.service == engine.service && listed.contains(&own.name))
        .filter(|_| {
            matches!(
                mode,
                WorktreeDbMode::Empty | WorktreeDbMode::CloneMain | WorktreeDbMode::CloneBranch(_)
            )
        });
    let plan = {
        let cfg = state.config.lock().await;
        match interrupted.filter(|own| is_owned(&cfg, own)) {
            Some(own) => ServerPlan::Use(own.name.clone()),
            None => plan_server(&cfg, key, entry, engine.service, &connection.database, mode)
                .map_err(|refusal| super::message_of(refusal.into_response(lang)))?,
        }
    };
    let forget = match &plan {
        ServerPlan::Share => {
            return share(job, checkout, &connection.database, changed).await;
        }
        ServerPlan::Use(name) => {
            return adopt(job, checkout, engine.service, name, changed).await;
        }
        ServerPlan::Create { forget, .. } | ServerPlan::Copy { forget, .. } => forget,
    };
    for name in forget {
        db_clone::forget_database(&state, engine.service, name).await?;
    }
    let new_name = |taken: &[String]| {
        let base = database_name(&connection.database, &entry.branch);
        unique_database_name(&base, |name| taken.iter().any(|other| other == name))
    };
    let name = match &plan {
        ServerPlan::Create {
            replace: Some(name),
            ..
        } => {
            databases
                .drop_database(engine.service, name, &state)
                .await?;
            *changed = true;
            name.clone()
        }
        _ => new_name(&listed),
    };
    if let ServerPlan::Copy { source, .. } = &plan {
        databases
            .copy(engine.service, source, &name, &owner, job)
            .await?;
    } else {
        databases
            .create(engine.service, &name, &owner, &state)
            .await?;
    }
    adopt(job, checkout, engine.service, &name, changed).await
}

fn unexpected(lang: Language, found: &str) -> StepError {
    StepError::Failed(tr!(
        lang,
        "daemon-worktree-database-unexpected",
        found = found
    ))
}

/// Refuses when the worktree's own `.env` would not reach `engine` even with a
/// new `DB_DATABASE`, because it or an override names another host, port or
/// driver. The database would be created where the worktree never looks.
fn refuse_other_engine(
    lang: Language,
    checkout: &Checkout,
    engine: &Engine,
) -> Result<(), StepError> {
    const NEW: &str = "worktree";
    let own = env::read(&checkout.root)?.unwrap_or_default();
    let own = set_env_values(&own, &[(DATABASE_KEY, NEW)]);
    let expected = ExpectedDatabase::Sql {
        driver: engine.driver,
        port: engine.port,
        database: NEW,
    };
    guard_database(&own, expected, &checkout.root)
        .map_err(|e| unexpected(lang, &e.found.to_string()))
}

/// Records `name` as the worktree's database and writes it into `.env`, which
/// needs nothing else to be ready.
async fn adopt(
    job: &StepJob,
    checkout: &Checkout,
    service: &str,
    name: &str,
    changed: &mut bool,
) -> Result<(), StepError> {
    let database = WorktreeDatabaseRef {
        service: service.to_owned(),
        name: name.to_owned(),
    };
    edit_entry(&job.state, &checkout.key, |entry| {
        entry.database = Some(database);
    })
    .await?;
    *changed = true;
    env::set(job, checkout, &[(DATABASE_KEY, name)]).await?;
    set_isolated(job, checkout, true).await;
    Ok(())
}

async fn sqlite(
    job: &StepJob,
    checkout: &Checkout,
    mode: Option<&WorktreeDbMode>,
    parent_value: Option<String>,
    changed: &mut bool,
) -> Result<(), StepError> {
    let lang = job.state.lang();
    let tracked = env::is_tracked(job, checkout).await?;
    if mode == Some(&WorktreeDbMode::Share) {
        let value = parent_value.unwrap_or_else(|| "database/database.sqlite".to_owned());
        let file = checkout.repo.join(value);
        return share(job, checkout, &file.to_string_lossy(), changed).await;
    }
    let fresh = mode.is_some_and(is_fresh);
    if fresh && tracked {
        return Err(tr!(lang, "daemon-worktree-database-env-tracked").into());
    }
    let own_env = env::read(&checkout.root)?;
    if let (Some(_), Some(own)) = (mode, &own_env) {
        let found = parent_database(own);
        if !matches!(found, EnvDatabase::Sqlite(_)) {
            return Err(unexpected(lang, &found.to_string()));
        }
    }
    let placement = place_sqlite(
        own_env.as_deref(),
        parent_value,
        &checkout.repo,
        &checkout.root,
        tracked,
    );
    let outside = |path: &Path| {
        let path = path.display().to_string();
        tr!(lang, "daemon-worktree-sqlite-outside", path = path)
    };
    let (source, target, rewrite) = match placement {
        SqlitePlacement::Own {
            source,
            target,
            rewrite_env,
        } if resolves_inside(&checkout.root, &target) => (source, target, rewrite_env),
        SqlitePlacement::Own { target: path, .. } | SqlitePlacement::Shared { path } => {
            if fresh {
                return Err(StepError::Failed(outside(&path)));
            }
            job.warn(&outside(&path)).await;
            return Ok(());
        }
    };
    if fresh {
        if mode == Some(&WorktreeDbMode::Empty) && holds_data(&target) {
            let kept = Refusal::Kept(target.display().to_string());
            return Err(super::message_of(kept.into_response(lang)).into());
        }
        *changed = holds_data(&target);
        empty_sqlite(&target).map_err(|e| sqlite_failed(&target, &e))?;
    } else if target.symlink_metadata().is_err() {
        let source = match mode {
            Some(WorktreeDbMode::CloneBranch(branch)) => {
                let cfg = job.state.config.lock().await;
                let (root, _) = source_entry(&cfg, &checkout.key, &checkout.entry.repo, branch)
                    .map_err(|refusal| super::message_of(refusal.into_response(lang)))?;
                let inside = target.strip_prefix(&checkout.root).unwrap_or(&target);
                Path::new(root).join(inside)
            }
            _ => source,
        };
        if !source.is_file() {
            job.warn(&tr!(
                lang,
                "daemon-worktree-sqlite-missing",
                path = source.display().to_string()
            ))
            .await;
            return Ok(());
        }
        copy_sqlite(&source, &target)
            .await
            .map_err(|e| sqlite_failed(&target, &e))?;
    }
    if rewrite {
        env::set(job, checkout, &[(DATABASE_KEY, &target.to_string_lossy())]).await?;
    }
    set_isolated(job, checkout, true).await;
    Ok(())
}

fn sqlite_failed(target: &Path, error: &std::io::Error) -> StepError {
    StepError::Failed(format!("{}: {error}", target.display()))
}

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// Replaces `target` with an empty database.
fn empty_sqlite(target: &Path) -> std::io::Result<()> {
    if let Some(folder) = target.parent() {
        std::fs::create_dir_all(folder)?;
    }
    for suffix in SQLITE_SIDE_FILES {
        match std::fs::remove_file(beside(target, suffix)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    std::fs::write(target, "")
}

/// Copies a database and the changes still in its write-ahead log, through a
/// [`Staging`] folder. The database gets its real name last, so an interrupted
/// copy is never used, and a log left by one is not mistaken for this copy's.
async fn copy_sqlite(source: &Path, target: &Path) -> std::io::Result<()> {
    if let Some(folder) = target.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let staging = Staging::beside(target).await?;
    let copied = copy_sqlite_through(source, target, &staging);
    let _ = staging.clear().await;
    copied
}

fn copy_sqlite_through(source: &Path, target: &Path, staging: &Staging) -> std::io::Result<()> {
    let database = staging.path("database");
    let log = staging.path("log");
    std::fs::copy(source, &database)?;
    let target_log = beside(target, "-wal");
    match std::fs::copy(beside(source, "-wal"), &log) {
        Ok(_) => std::fs::rename(&log, &target_log)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let _ = std::fs::remove_file(&target_log);
        }
        Err(e) => return Err(e),
    }
    std::fs::rename(&database, target).inspect_err(|_| {
        let _ = std::fs::remove_file(&target_log);
    })
}

/// Notes in the worktree's `.yerd.local.toml` whether its database is its own.
/// Only informs the user, so a file Yerd cannot use is reported and left.
async fn set_isolated(job: &StepJob, checkout: &Checkout, isolated: bool) {
    let path = checkout.root.join(LOCAL_PROJECT_FILE_NAME);
    let _guard = job.state.project_file_mutate.lock().await;
    let saved = LocalFile::load(&path).and_then(|file| {
        let mut file = file.unwrap_or_default();
        if file.db_isolated == isolated {
            return Ok(());
        }
        file.db_isolated = isolated;
        if file == LocalFile::default() {
            LocalFile::remove(&path)
        } else {
            file.save(&path)
        }
    });
    if let Err(e) = saved {
        job.warn(&e.to_string()).await;
    }
}

/// Refuses while Laravel has a cached config, which it uses instead of `.env`.
pub(super) fn refuse_cached_config(lang: Language, root: &Path) -> Result<(), String> {
    let cached = root.join("bootstrap/cache/config.php");
    if cached.symlink_metadata().is_err() {
        return Ok(());
    }
    Err(tr!(
        lang,
        "daemon-worktree-config-cached",
        path = cached.display().to_string()
    ))
}

/// Whether setup runs migrations in `mode`: a copy on a server may be behind
/// the branch and a new database is empty, while a shared or reused one is left
/// as it is. A `SQLite` copy is not migrated either.
pub(super) fn wants_migrations(repo: &Path, mode: Option<&WorktreeDbMode>) -> bool {
    let parent_env = env::read(repo).ok().flatten().unwrap_or_default();
    let on_server = matches!(parent_database(&parent_env), EnvDatabase::Sql(_));
    match mode {
        Some(WorktreeDbMode::CloneMain | WorktreeDbMode::CloneBranch(_)) => on_server,
        Some(mode) => is_fresh(mode),
        None => false,
    }
}

/// Checks, from what is on disk right now, that artisan would work on the
/// worktree's own database: no cached config, and an `.env` that Yerd may edit
/// and that points at the recorded database or at a `SQLite` file inside the
/// worktree.
pub(super) async fn guard(job: &StepJob, checkout: &Checkout) -> Result<(), StepError> {
    let state = &job.state;
    let lang = state.lang();
    refuse_cached_config(lang, &checkout.root)?;
    if env::is_tracked(job, checkout).await? {
        return Err(tr!(lang, "daemon-worktree-database-env-tracked").into());
    }
    let mut text = env::read(&checkout.root)?.unwrap_or_default();
    if let EnvDatabase::Sqlite(value) = parent_database(&text) {
        let value = value.unwrap_or_else(|| "database/database.sqlite".to_owned());
        let file = checkout.root.join(value);
        let resolved =
            resolve(&file).ok_or_else(|| unexpected(lang, &file.display().to_string()))?;
        text = set_env_values(&text, &[(DATABASE_KEY, &resolved.to_string_lossy())]);
    }
    let found = parent_database(&text).to_string();
    let cfg = state.config.lock().await;
    let expected = match &checkout.entry.database {
        None => ExpectedDatabase::Sqlite,
        Some(database) => SERVICES
            .iter()
            .filter(|(service, _)| *service == database.service)
            .find_map(|(service, driver)| engine(&cfg, service, *driver))
            .map(|engine| ExpectedDatabase::Sql {
                driver: engine.driver,
                port: engine.port,
                database: &database.name,
            })
            .ok_or_else(|| unexpected(lang, &found))?,
    };
    guard_database(&text, expected, &checkout.root)
        .map_err(|e| unexpected(lang, &e.found.to_string()))
}

#[cfg(all(test, unix))]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests;
