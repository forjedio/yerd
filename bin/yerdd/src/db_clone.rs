//! Databases Yerd creates for git worktrees: creating one empty or as a copy
//! of another, and the records in `yerd.toml` that say which ones are Yerd's.
//!
//! A record is written only after `CREATE DATABASE` has succeeded, so a
//! database that was already there is never claimed. It is cleared as soon as
//! the database may be someone else's: when it is dropped or created through
//! Yerd, when a running engine no longer lists it, and when its engine is
//! uninstalled, purged or moved to a version with a data folder of its own.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::watch;
use yerd_config::{Config, WorktreeDatabase, WorktreeDatabaseRef};
use yerd_i18n::tr;
use yerd_ipc::{ErrorCode, Response};
use yerd_services::database::{self, SqlFileFormat};
use yerd_services::ServiceRegistry;

use crate::db_admin::{
    drop_on, dump_to, error_message, lock_db, prepare, replay, run_client, DbCtx, PartGuard,
    ReplayMode,
};
use crate::state::DaemonState;
use crate::worktree::ports::{Databases, StepError, StepJob};

/// The worktree a database is created for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseOwner {
    /// The canonical path of the main checkout.
    pub repo: String,
    /// The worktree's branch.
    pub branch: String,
}

/// The folder dumps pass through on their way into a copy. Emptied at startup
/// by [`crate::db_admin::sweep_part_files`].
pub(crate) fn clone_dir(data: &Path) -> PathBuf {
    data.join("worktree-clones")
}

/// The [`Databases`] backed by Yerd's own engines.
pub struct EngineDatabases;

#[async_trait]
impl Databases for EngineDatabases {
    async fn ensure_running(&self, service: &str, job: &StepJob) -> Result<(), String> {
        let def = ServiceRegistry::builtin().get(service).ok_or_else(|| {
            tr!(
                job.state.lang(),
                "daemon-db-unknown-service",
                id = format!("{service:?}")
            )
        })?;
        crate::create_site::wordpress::ensure_database_engine(&job.id, &def, &job.state).await
    }

    async fn list(&self, service: &str, state: &DaemonState) -> Result<Vec<String>, String> {
        match crate::db_admin::list(service, state).await {
            Response::Databases { databases } => {
                Ok(databases.into_iter().map(|d| d.name).collect())
            }
            other => Err(error_message(other)),
        }
    }

    async fn create(
        &self,
        service: &str,
        name: &str,
        owner: &DatabaseOwner,
        state: &DaemonState,
    ) -> Result<(), String> {
        let ctx = prepare(service, state).await.map_err(error_message)?;
        create_owned(&ctx, name, owner, state).await
    }

    async fn copy(
        &self,
        service: &str,
        source: &str,
        target: &str,
        owner: &DatabaseOwner,
        job: &mut StepJob,
    ) -> Result<(), StepError> {
        let state = Arc::clone(&job.state);
        let ctx = prepare(service, &state).await.map_err(error_message)?;
        clone_database(&ctx, source, target, owner, &state, &mut job.cancel).await
    }

    async fn drop_database(
        &self,
        service: &str,
        name: &str,
        state: &DaemonState,
    ) -> Result<(), String> {
        let ctx = prepare(service, state).await.map_err(error_message)?;
        drop_owned(&ctx, name, state).await
    }
}

/// Drops the database `name` if it is still Yerd's own once its operation lock
/// is held, since it may have been replaced by the user's after the caller
/// looked.
async fn drop_owned(ctx: &DbCtx, name: &str, state: &DaemonState) -> Result<(), String> {
    let _guard = lock_db(state, ctx, name).map_err(error_message)?;
    let database = WorktreeDatabaseRef {
        service: ctx.service_id.clone(),
        name: name.to_owned(),
    };
    if !is_owned(&*state.config.lock().await, &database) {
        return Err(tr!(state.lang(), "daemon-worktree-database-not-owned"));
    }
    match drop_on(ctx, name, state).await {
        Response::Ok => Ok(()),
        other => Err(error_message(other)),
    }
}

/// Whether Yerd created the database and finished filling it.
pub(crate) fn is_owned(cfg: &Config, database: &WorktreeDatabaseRef) -> bool {
    cfg.worktree_databases
        .iter()
        .any(|record| record.complete && record.database == *database)
}

/// Runs `CREATE DATABASE` for `name`, whose operation lock the caller holds,
/// with any older record of that name marked incomplete first, so whatever
/// fails from here on, that record never makes the new database Yerd's to drop.
/// Nothing is created when that mark cannot be saved. It is taken back only when
/// the engine says the database was there all along.
pub(crate) async fn create_unowned(
    ctx: &DbCtx,
    name: &str,
    state: &DaemonState,
) -> Result<(), Response> {
    let database = WorktreeDatabaseRef {
        service: ctx.service_id.clone(),
        name: name.to_owned(),
    };
    let marked = set_complete(state, &database, false)
        .await
        .map_err(crate::db_admin::internal)?;
    let created = run_client(ctx, &database::create_sql(ctx.engine, name)).await;
    let existed = matches!(
        &created,
        Err(Response::Error {
            code: ErrorCode::AlreadyExists,
            ..
        })
    );
    if marked && existed {
        if let Err(error) = set_complete(state, &database, true).await {
            tracing::warn!(error = %error, "couldn't restore a worktree database record");
        }
    }
    created.map(drop)
}

/// Sets whether the record of `database` counts as complete. Returns whether
/// that changed one.
async fn set_complete(
    state: &DaemonState,
    database: &WorktreeDatabaseRef,
    complete: bool,
) -> Result<bool, String> {
    let mut changed = false;
    edit_records(state, |records| {
        for record in records.iter_mut().filter(|r| r.database == *database) {
            changed |= record.complete != complete;
            record.complete = complete;
        }
    })
    .await?;
    Ok(changed)
}

/// Creates the empty database `name` and records it. Fails, recording nothing,
/// when it exists.
async fn create_owned(
    ctx: &DbCtx,
    name: &str,
    owner: &DatabaseOwner,
    state: &DaemonState,
) -> Result<(), String> {
    database::validate_db_name(name).map_err(|e| e.to_string())?;
    let _guard = lock_db(state, ctx, name).map_err(error_message)?;
    create_unowned(ctx, name, state)
        .await
        .map_err(error_message)?;
    if let Err(message) = record(state, &ctx.service_id, name, owner, true).await {
        undo_create(ctx, name, state).await;
        return Err(message);
    }
    Ok(())
}

/// Creates `target` as a copy of `source`, through a compressed dump in the
/// data folder. Both databases are locked for the whole run. Once `target`
/// exists, a failure or a cancel drops it and its record again.
pub(crate) async fn clone_database(
    ctx: &DbCtx,
    source: &str,
    target: &str,
    owner: &DatabaseOwner,
    state: &DaemonState,
    cancel: &mut watch::Receiver<bool>,
) -> Result<(), StepError> {
    database::validate_db_name(target).map_err(|e| StepError::Failed(e.to_string()))?;
    let _source = lock_db(state, ctx, source).map_err(error_message)?;
    let _target = lock_db(state, ctx, target).map_err(error_message)?;
    if *cancel.borrow() {
        return Err(StepError::Cancelled);
    }
    create_unowned(ctx, target, state)
        .await
        .map_err(error_message)?;
    let filled = async {
        record(state, &ctx.service_id, target, owner, false).await?;
        tokio::select! {
            loaded = load(ctx, source, target, state) => loaded.map_err(StepError::Failed)?,
            () = cancelled(cancel) => return Err(StepError::Cancelled),
        }
        record(state, &ctx.service_id, target, owner, true).await?;
        Ok(())
    }
    .await;
    if filled.is_err() {
        undo_create(ctx, target, state).await;
    }
    filled
}

async fn cancelled(cancel: &mut watch::Receiver<bool>) {
    if cancel.wait_for(|cancelled| *cancelled).await.is_err() {
        std::future::pending::<()>().await;
    }
}

async fn load(ctx: &DbCtx, source: &str, target: &str, state: &DaemonState) -> Result<(), String> {
    let dir = clone_dir(&ctx.data);
    let path = dir.join(format!("{}-{target}.sql.gz", ctx.service_id));
    let failed = |e: std::io::Error| {
        tr!(
            ctx.lang,
            "daemon-db-create-file-failed",
            path = path.display().to_string(),
            error = e.to_string()
        )
    };
    crate::secure_fs::create_private_dir(&dir).map_err(failed)?;
    let _part = PartGuard::new(path.clone());
    let file = tokio::fs::File::create(&path).await.map_err(failed)?;
    dump_to(ctx, source, file, &path, SqlFileFormat::Gzip, None)
        .await
        .map_err(error_message)?;
    replay(
        ctx,
        target,
        &path,
        ReplayMode::IntoExisting,
        None,
        None,
        state,
    )
    .await
    .map_err(|e| error_message(e.into_response()))
}

/// Drops a database this module created moments ago, and its record. When the
/// drop fails the record stays, marked incomplete, so the database is never
/// offered again or dropped.
async fn undo_create(ctx: &DbCtx, name: &str, state: &DaemonState) {
    match run_client(ctx, &database::drop_if_exists_sql(ctx.engine, name)).await {
        Ok(_) => {
            if let Err(error) = forget_database(state, &ctx.service_id, name).await {
                warn_kept(&error);
            }
        }
        Err(e) => tracing::warn!(
            service = %ctx.service_id,
            database = %name,
            error = %error_message(e),
            "couldn't drop an unfinished worktree database"
        ),
    }
}

/// Records `name` as created by Yerd for `owner`, replacing its earlier record.
pub(crate) async fn record(
    state: &DaemonState,
    service: &str,
    name: &str,
    owner: &DatabaseOwner,
    complete: bool,
) -> Result<(), String> {
    let entry = WorktreeDatabase {
        database: WorktreeDatabaseRef {
            service: service.to_owned(),
            name: name.to_owned(),
        },
        repo: owner.repo.clone(),
        branch: owner.branch.clone(),
        complete,
    };
    edit_records(state, |records| {
        records.retain(|old| old.database != entry.database);
        records.push(entry);
    })
    .await
}

/// Clears the record of `name`, if there is one. On an error the record is
/// still there, so a database the user now has under that name would pass for
/// Yerd's.
pub(crate) async fn forget_database(
    state: &DaemonState,
    service: &str,
    name: &str,
) -> Result<(), String> {
    forget_where(state, |database| {
        database.service == service && database.name == name
    })
    .await
}

/// Clears the records of databases a running `service` no longer has.
pub(crate) async fn forget_unlisted(state: &DaemonState, service: &str, listed: &[String]) {
    let cleared = forget_where(state, |database| {
        database.service == service && !listed.contains(&database.name)
    });
    if let Err(error) = cleared.await {
        warn_kept(&error);
    }
}

/// Clears every record on `service`. On an error they are all still there.
pub(crate) async fn forget_service(state: &DaemonState, service: &str) -> Result<(), String> {
    forget_where(state, |database| database.service == service).await
}

async fn forget_where(
    state: &DaemonState,
    matches: impl Fn(&WorktreeDatabaseRef) -> bool,
) -> Result<(), String> {
    edit_records(state, |records| {
        records.retain(|record| !matches(&record.database));
    })
    .await
}

pub(crate) fn warn_kept(error: &str) {
    tracing::warn!(error = %error, "couldn't clear a worktree database record");
}

/// Edits the records and saves the config when that changed anything.
async fn edit_records(
    state: &DaemonState,
    edit: impl FnOnce(&mut Vec<WorktreeDatabase>),
) -> Result<(), String> {
    let mut cfg = state.config.lock().await;
    let mut new: Config = cfg.clone();
    edit(&mut new.worktree_databases);
    if new.worktree_databases == cfg.worktree_databases {
        return Ok(());
    }
    new.save(&state.config_path).map_err(|e| {
        tr!(
            state.lang(),
            "daemon-ipc-config-save-failed",
            error = e.to_string()
        )
    })?;
    *cfg = new;
    Ok(())
}

#[cfg(all(test, unix))]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::db_admin::tests::{calls, fake_engine_with, write_script, DUMP_OK, EXISTS};
    use crate::db_admin::{create_on, drop_on, list_on};
    use crate::test_support::state_in;

    const SHOP_A: &str = "echo 73686f705f61";

    fn owner() -> DatabaseOwner {
        DatabaseOwner {
            repo: "/code/shop".to_owned(),
            branch: "a".to_owned(),
        }
    }

    struct Fixture {
        tmp: tempfile::TempDir,
        state: DaemonState,
        ctx: DbCtx,
    }

    impl Fixture {
        fn new(on_list: &str, on_dump: &str) -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let state = state_in(tmp.path());
            let ctx = fake_engine_with(tmp.path(), on_list, on_dump, "true");
            Self { tmp, state, ctx }
        }

        /// Makes the client run `on_create` for a create and `on_restore` for
        /// the restored dump.
        fn client(&self, on_create: &str, on_restore: &str) {
            let calls = self.tmp.path().join("calls");
            write_script(
                &self.tmp.path().join("bin/fake-client"),
                &format!(
                    "log() {{ echo $1 >> '{}'; }}\ncase \"$*\" in\n*SCHEMATA*) log list; {SHOP_A};;\n*DROP*) log drop;;\n\
                     *CREATE*) log create; {on_create};;\n*) log restore; {on_restore};;\nesac",
                    calls.display()
                ),
            );
        }

        async fn clone(&self, cancel: &mut watch::Receiver<bool>) -> Result<(), StepError> {
            clone_database(&self.ctx, "shop", "shop_a", &owner(), &self.state, cancel).await
        }

        async fn records(&self) -> Vec<(String, bool)> {
            let saved = Config::load(&self.state.config_path).unwrap_or_default();
            let cfg = self.state.config.lock().await;
            assert_eq!(saved.worktree_databases, cfg.worktree_databases);
            let records = cfg.worktree_databases.iter();
            records
                .map(|record| (record.database.name.clone(), record.complete))
                .collect()
        }

        fn dumps(&self) -> usize {
            std::fs::read_dir(clone_dir(&self.ctx.data)).map_or(0, Iterator::count)
        }
    }

    #[tokio::test]
    async fn a_copy_is_recorded_as_complete() {
        let f = Fixture::new(EXISTS, DUMP_OK);
        f.client("true", "cat > /dev/null");
        f.clone(&mut watch::channel(false).1).await.unwrap();
        assert_eq!(calls(f.tmp.path()), ["create", "dump", "list", "restore"]);
        assert_eq!(f.records().await, [("shop_a".to_owned(), true)]);
        assert_eq!(f.dumps(), 0);
    }

    #[tokio::test]
    async fn a_busy_source_or_target_is_refused_untouched() {
        for busy in ["shop", "shop_a"] {
            let f = Fixture::new(EXISTS, DUMP_OK);
            let _held = lock_db(&f.state, &f.ctx, busy).ok().unwrap();
            let result = f.clone(&mut watch::channel(false).1).await;
            assert!(matches!(result, Err(StepError::Failed(_))), "{busy}");
            assert!(calls(f.tmp.path()).is_empty());
            assert!(f.records().await.is_empty());
        }
    }

    #[tokio::test]
    async fn an_existing_target_is_neither_recorded_nor_dropped() {
        let f = Fixture::new(EXISTS, DUMP_OK);
        f.client("echo 'ERROR 1007: exists' >&2; exit 1", "true");
        assert!(f.clone(&mut watch::channel(false).1).await.is_err());
        let created = create_owned(&f.ctx, "shop_a", &owner(), &f.state).await;
        assert!(created.is_err());
        assert_eq!(calls(f.tmp.path()), ["create", "create"]);
        assert!(f.records().await.is_empty());
    }

    #[tokio::test]
    async fn a_failed_dump_or_restore_leaves_no_target_and_no_record() {
        let bad_dump = "echo 'mysqldump: refused' >&2; exit 2";
        let bad_restore = "cat > /dev/null; echo 'ERROR 1064: syntax' >&2; exit 1";
        for (on_dump, on_restore, expected) in [
            (bad_dump, "true", &["create", "dump", "drop"][..]),
            (
                DUMP_OK,
                bad_restore,
                &["create", "dump", "list", "restore", "drop"],
            ),
        ] {
            let f = Fixture::new(EXISTS, on_dump);
            f.client("true", on_restore);
            let result = f.clone(&mut watch::channel(false).1).await;
            assert!(matches!(result, Err(StepError::Failed(_))));
            assert_eq!(calls(f.tmp.path()), expected);
            assert!(f.records().await.is_empty());
            assert_eq!(f.dumps(), 0);
        }
    }

    #[tokio::test]
    async fn a_cancel_during_the_dump_leaves_no_target_and_no_record() {
        let f = Fixture::new(EXISTS, "exec sleep 30");
        f.client("true", "true");
        let (cancel, mut cancelled) = watch::channel(false);
        let dumping = async {
            while !calls(f.tmp.path()).contains(&"dump".to_owned()) {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            assert_eq!(f.records().await, [("shop_a".to_owned(), false)]);
            cancel.send(true).unwrap();
        };
        let (result, ()) = tokio::join!(f.clone(&mut cancelled), dumping);
        assert_eq!(result, Err(StepError::Cancelled));
        assert_eq!(calls(f.tmp.path()), ["create", "dump", "drop"]);
        assert!(f.records().await.is_empty());
        assert_eq!(f.dumps(), 0);
    }

    #[tokio::test]
    async fn creating_or_dropping_a_database_through_yerd_clears_its_record() {
        for create in [true, false] {
            let f = Fixture::new(EXISTS, DUMP_OK);
            for name in ["shop_a", "shop_b"] {
                record(&f.state, "mysql", name, &owner(), true)
                    .await
                    .unwrap();
            }
            let response = if create {
                create_on(&f.ctx, "shop_a", &f.state).await
            } else {
                drop_on(&f.ctx, "shop_a", &f.state).await
            };
            assert!(matches!(response, Response::Ok), "{response:?}");
            assert_eq!(f.records().await, [("shop_b".to_owned(), true)]);
        }
    }

    /// Makes every save of the config fail.
    fn block_saves(f: &Fixture) {
        let _ = std::fs::remove_file(&f.state.config_path);
        std::fs::create_dir_all(f.state.config_path.join("blocked")).unwrap();
    }

    #[tokio::test]
    async fn nothing_is_created_while_an_old_record_cannot_be_marked() {
        let f = Fixture::new(EXISTS, DUMP_OK);
        f.client("true", "true");
        record(&f.state, "mysql", "shop_a", &owner(), true)
            .await
            .unwrap();
        block_saves(&f);
        let response = create_on(&f.ctx, "shop_a", &f.state).await;
        assert!(matches!(response, Response::Error { .. }), "{response:?}");
        let created = create_owned(&f.ctx, "shop_a", &owner(), &f.state).await;
        assert!(created.is_err());
        assert!(f.clone(&mut watch::channel(false).1).await.is_err());
        assert!(calls(f.tmp.path()).is_empty());
    }

    /// Saving fails from the moment the engine has created the database, and so
    /// does dropping it again.
    #[tokio::test]
    async fn a_failed_save_and_a_failed_drop_leave_a_new_database_unowned() {
        for users in [true, false] {
            let f = Fixture::new(EXISTS, DUMP_OK);
            let config = f.state.config_path.display().to_string();
            write_script(
                &f.tmp.path().join("bin/fake-client"),
                &format!(
                    "case \"$*\" in\n*DROP*) echo drop >> '{calls}'; echo refused >&2; exit 1;;\n\
                     *CREATE*) echo create >> '{calls}'; rm -f '{config}'; mkdir -p '{config}/blocked';;\nesac",
                    calls = f.tmp.path().join("calls").display()
                ),
            );
            record(&f.state, "mysql", "shop_a", &owner(), true)
                .await
                .unwrap();
            if users {
                let response = create_on(&f.ctx, "shop_a", &f.state).await;
                assert!(matches!(response, Response::Ok), "{response:?}");
                assert_eq!(calls(f.tmp.path()), ["create"]);
            } else {
                let created = create_owned(&f.ctx, "shop_a", &owner(), &f.state).await;
                assert!(created.is_err());
                assert_eq!(calls(f.tmp.path()), ["create", "drop"]);
            }
            let before = calls(f.tmp.path());
            assert!(drop_owned(&f.ctx, "shop_a", &f.state).await.is_err());
            assert_eq!(calls(f.tmp.path()), before);
            let cfg = f.state.config.lock().await;
            assert!(cfg.worktree_databases.iter().all(|r| !r.complete));
        }
    }

    #[tokio::test]
    async fn only_an_existing_database_keeps_its_record_when_a_create_fails() {
        for (stderr, kept) in [
            ("ERROR 1007: database exists", true),
            ("ERROR 2013: Lost connection", false),
        ] {
            let f = Fixture::new(EXISTS, DUMP_OK);
            f.client(&format!("echo '{stderr}' >&2; exit 1"), "true");
            record(&f.state, "mysql", "shop_a", &owner(), true)
                .await
                .unwrap();
            let response = create_on(&f.ctx, "shop_a", &f.state).await;
            assert!(matches!(response, Response::Error { .. }), "{response:?}");
            assert_eq!(f.records().await, [("shop_a".to_owned(), kept)], "{stderr}");
        }
    }

    #[tokio::test]
    async fn replaying_a_file_into_a_missing_database_clears_its_record() {
        for (listed, mode, kept) in [
            ("true", ReplayMode::CreateIfMissing, false),
            ("true", ReplayMode::Replace, false),
            (SHOP_A, ReplayMode::CreateIfMissing, true),
            (SHOP_A, ReplayMode::Replace, true),
        ] {
            let f = Fixture::new(listed, DUMP_OK);
            let source = f.tmp.path().join("dump.sql");
            std::fs::write(&source, "SELECT 1;").unwrap();
            record(&f.state, "mysql", "shop_a", &owner(), true)
                .await
                .unwrap();
            let replayed = replay(&f.ctx, "shop_a", &source, mode, None, None, &f.state).await;
            assert!(replayed.is_ok());
            assert_eq!(!f.records().await.is_empty(), kept, "{mode:?} {listed}");
        }
    }

    #[tokio::test]
    async fn an_import_creates_nothing_while_an_old_record_cannot_be_marked() {
        let f = Fixture::new("true", DUMP_OK);
        let source = f.tmp.path().join("dump.sql");
        std::fs::write(&source, "SELECT 1;").unwrap();
        record(&f.state, "mysql", "shop_a", &owner(), true)
            .await
            .unwrap();
        block_saves(&f);
        let mode = ReplayMode::CreateIfMissing;
        let replayed = replay(&f.ctx, "shop_a", &source, mode, None, None, &f.state).await;
        assert!(replayed.is_err());
        assert_eq!(calls(f.tmp.path()), ["list"]);
    }

    #[tokio::test]
    async fn only_a_free_database_with_a_complete_record_is_dropped_as_yerds_own() {
        let f = Fixture::new(EXISTS, DUMP_OK);
        f.client("true", "true");
        assert!(drop_owned(&f.ctx, "shop_a", &f.state).await.is_err());
        for complete in [false, true] {
            record(&f.state, "mysql", "shop_a", &owner(), complete)
                .await
                .unwrap();
            let held = lock_db(&f.state, &f.ctx, "shop_a").ok().unwrap();
            assert!(drop_owned(&f.ctx, "shop_a", &f.state).await.is_err());
            drop(held);
            let dropped = drop_owned(&f.ctx, "shop_a", &f.state).await;
            assert_eq!(dropped.is_ok(), complete, "{dropped:?}");
        }
        assert_eq!(calls(f.tmp.path()), ["drop"]);
        assert!(f.records().await.is_empty());
    }

    #[tokio::test]
    async fn a_listing_clears_only_the_records_of_its_own_missing_databases() {
        let f = Fixture::new(SHOP_A, DUMP_OK);
        for (service, name) in [
            ("mysql", "shop_a"),
            ("mysql", "gone"),
            ("postgres", "other"),
        ] {
            record(&f.state, service, name, &owner(), true)
                .await
                .unwrap();
        }
        let response = list_on(&f.ctx, &f.state).await;
        assert!(matches!(response, Response::Databases { .. }));
        assert_eq!(
            f.records().await,
            [("shop_a".to_owned(), true), ("other".to_owned(), true)]
        );
    }

    #[tokio::test]
    async fn an_engine_that_does_not_answer_clears_nothing() {
        let f = Fixture::new("echo 'ERROR 2002: no server' >&2; exit 1", DUMP_OK);
        record(&f.state, "mysql", "shop_a", &owner(), true)
            .await
            .unwrap();
        assert!(EngineDatabases.list("mysql", &f.state).await.is_err());
        assert!(matches!(
            list_on(&f.ctx, &f.state).await,
            Response::Error { .. }
        ));
        assert_eq!(f.records().await, [("shop_a".to_owned(), true)]);
    }
}
