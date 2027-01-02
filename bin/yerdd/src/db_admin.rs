//! Database administration ("Manage DBs"): list / create / drop databases in a
//! running SQL service, back them up and restore them (`.sql` or `.sql.gz`), and
//! take, list, restore and delete gzip snapshots. Snapshot create, snapshot
//! restore and import run as jobs with progress and cancel.
//!
//! This is the I/O edge - it shells out to the **bundled client** for each
//! engine (`mysql`/`mariadb` over the Unix socket; `psql` over TCP loopback) and
//! captures its output. All the decision logic - name validation, SQL and `argv`
//! construction, output parsing - is pure and unit-tested in
//! `yerd_services::database`. SQL is passed as a single `argv` element and existing
//! identifiers are quoted for their engine (never a shell), so there is no injection
//! surface. Existing names use the engine-compatible validator; the strict creation
//! allowlist is only applied when Yerd creates a database.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use flate2::write::{GzEncoder, MultiGzDecoder};
use flate2::Compression;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncSeekExt, AsyncWrite, AsyncWriteExt};
use tokio::process::Command;

use yerd_config::DEFAULT_DB_SNAPSHOT_KEEP;
use yerd_core::Language;
use yerd_i18n::tr;
use yerd_ipc::{DatabaseSummary, DbSnapshotSummary, ErrorCode, JobId, JobState, Response};
use yerd_services::database::{SourceFormatError, SqlFileFormat};
use yerd_services::snapshot::{self, ArchiveKind, SnapshotEntry, SnapshotError};
use yerd_services::{database, version, ServiceRegistry, ServiceRunState, SqlEngine};

use crate::php_install::{ProgressTx, PROGRESS_STEP};
use crate::services::resolve_version;
use crate::state::DaemonState;

/// `list databases <svc>` - the user databases (system schemas filtered out).
/// A native restore's leftover moved-aside copy is listed, so it can be found
/// and dropped. Clears the worktree records of databases that are gone.
pub async fn list(service_id: &str, state: &DaemonState) -> Response {
    match prepare(service_id, state).await {
        Ok(ctx) => list_on(&ctx, state).await,
        Err(r) => r,
    }
}

pub(crate) async fn list_on(ctx: &DbCtx, state: &DaemonState) -> Response {
    match run_client(ctx, database::list_sql(ctx.engine)).await {
        Ok(stdout) => match database::parse_db_list(ctx.engine, &stdout) {
            Ok(names) => {
                crate::db_clone::forget_unlisted(state, &ctx.service_id, &names).await;
                Response::Databases {
                    databases: names
                        .into_iter()
                        .map(|name| DatabaseSummary { name })
                        .collect(),
                }
            }
            Err(e) => internal(e),
        },
        Err(r) => r,
    }
}

/// `create database <svc> <name>`. Holds the database's operation lock, so a
/// create cannot land while a restore of the same name is running. The new
/// database is the user's, so a worktree record left under its name is cleared,
/// and it is never created while that record could pass it for one of Yerd's.
pub async fn create(service_id: &str, name: &str, state: &DaemonState) -> Response {
    match prepare(service_id, state).await {
        Ok(ctx) => create_on(&ctx, name, state).await,
        Err(r) => r,
    }
}

pub(crate) async fn create_on(ctx: &DbCtx, name: &str, state: &DaemonState) -> Response {
    if let Err(e) = database::validate_db_name(name) {
        return invalid_name(&e.to_string());
    }
    if database::is_reserved_database(ctx.engine, name) {
        return refuse_reserved(ctx, name);
    }
    let _guard = match lock_db(state, ctx, name) {
        Ok(g) => g,
        Err(r) => return r,
    };
    if let Err(r) = crate::db_clone::create_unowned(ctx, name, state).await {
        return r;
    }
    if let Err(error) = crate::db_clone::forget_database(state, &ctx.service_id, name).await {
        tracing::warn!(error = %error, "couldn't clear a worktree database record");
    }
    Response::Ok
}

/// `drop database <svc> <name>` - refuses system databases. Also clears the
/// database's worktree record.
pub async fn drop(service_id: &str, name: &str, state: &DaemonState) -> Response {
    match prepare(service_id, state).await {
        Ok(ctx) => drop_on(&ctx, name, state).await,
        Err(r) => r,
    }
}

pub(crate) async fn drop_on(ctx: &DbCtx, name: &str, state: &DaemonState) -> Response {
    if let Err(e) = database::validate_existing_db_name(name) {
        return invalid_name(&e.to_string());
    }
    if database::is_system_database(ctx.engine, name) {
        return Response::Error {
            code: ErrorCode::InvalidPath,
            message: tr!(
                ctx.lang,
                "daemon-db-refuse-drop-system",
                name = format!("{name:?}")
            ),
        };
    }
    if database::is_protected_database(ctx.engine, name) {
        return refuse_default(ctx, name);
    }
    match run_client(ctx, &database::drop_sql(ctx.engine, name)).await {
        Ok(_) => {
            if let Err(error) = crate::db_clone::forget_database(state, &ctx.service_id, name).await
            {
                tracing::warn!(error = %error, "couldn't clear a worktree database record");
            }
            Response::Ok
        }
        Err(r) => r,
    }
}

/// `backup database <svc> <name> <path>` - stream a SQL dump to `path`, gzip-compressed
/// when `path` ends in `.gz` and plain SQL otherwise.
///
/// The dump tool writes to stdout; we stream that to a temp sibling of `path` and
/// atomically rename on success, so a failed dump never truncates an existing target.
/// The destination path is never passed to the dump tool - there is no path-injection
/// surface.
pub async fn backup(service_id: &str, name: &str, path: &Path, state: &DaemonState) -> Response {
    let ctx = match prepare(service_id, state).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if let Err(e) = database::validate_existing_db_name(name) {
        return invalid_name(&e.to_string());
    }
    if ctx.engine.archive() == ArchiveKind::NativeZip {
        return backup_native(&ctx, name, path).await;
    }
    if let Err(r) = dump_tool(&ctx) {
        return r;
    }
    let lang = ctx.lang;
    let tmp = tmp_sibling(path);
    let file = match tokio::fs::File::create(&tmp).await {
        Ok(f) => f,
        Err(e) => {
            return internal(tr!(
                lang,
                "daemon-db-create-file-failed",
                path = tmp.display().to_string(),
                error = e.to_string()
            ))
        }
    };
    let format = database::format_for_path(path);
    if let Err(r) = dump_to(&ctx, name, file, &tmp, format, None).await {
        let _ = tokio::fs::remove_file(&tmp).await;
        return r;
    }
    if let Err(e) = tokio::fs::rename(&tmp, path).await {
        let _ = tokio::fs::remove_file(&tmp).await;
        return internal(tr!(
            lang,
            "daemon-db-finalise-failed",
            path = path.display().to_string(),
            error = e.to_string()
        ));
    }
    Response::Ok
}

/// [`backup`] for a native-archive engine: the server writes the archive to a
/// transfer file under its allowed path, which is then copied to a temp
/// sibling of `path` and renamed over it, so a failure never truncates an
/// existing target. Any destination name is accepted.
async fn backup_native(ctx: &DbCtx, name: &str, path: &Path) -> Response {
    let lang = ctx.lang;
    let transfer = match crate::db_native::new_transfer(ctx) {
        Ok(t) => t,
        Err(r) => return r,
    };
    if let Err(r) = crate::db_native::backup_to(ctx, name, transfer.path()).await {
        return r;
    }
    let tmp = tmp_sibling(path);
    if let Err(e) = tokio::fs::copy(transfer.path(), &tmp).await {
        let _ = tokio::fs::remove_file(&tmp).await;
        return internal(tr!(
            lang,
            "daemon-db-write-failed",
            path = tmp.display().to_string(),
            error = e.to_string()
        ));
    }
    if let Err(e) = tokio::fs::rename(&tmp, path).await {
        let _ = tokio::fs::remove_file(&tmp).await;
        return internal(tr!(
            lang,
            "daemon-db-finalise-failed",
            path = path.display().to_string(),
            error = e.to_string()
        ));
    }
    Response::Ok
}

/// `restore database <svc> <name> <path>` - replay the dump in `path` into `name`.
///
/// With `replace` the database is dropped and recreated (or created when missing)
/// first; without it (older clients) the file is replayed into the existing
/// database with no drop or create. The file, gunzipped when it ends in `.gz`, is
/// streamed into the restore client's stdin (the source path never reaches its
/// argv). The file's format and content are checked first, so a misnamed or
/// non-SQL file is refused before anything is dropped. With `replace`, an existing
/// database's current state is first saved as an unnamed snapshot unless
/// `skip_snapshot`; if that fails nothing is dropped. A source that is one of the
/// database's own snapshots is protected from that snapshot's prune. A failure
/// after the database was touched carries the partial-restore warning.
pub async fn restore(
    service_id: &str,
    name: &str,
    path: &Path,
    replace: bool,
    skip_snapshot: bool,
    state: &DaemonState,
) -> Response {
    let ctx = match prepare(service_id, state).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if let Err(e) = database::validate_existing_db_name(name) {
        return invalid_name(&e.to_string());
    }
    if database::is_system_database(ctx.engine, name) {
        return refuse_restore_system(ctx.lang, name);
    }
    if database::is_protected_database(ctx.engine, name) {
        return refuse_default(&ctx, name);
    }
    if database::is_reserved_database(ctx.engine, name) {
        return refuse_reserved(&ctx, name);
    }
    let _guard = match lock_db(state, &ctx, name) {
        Ok(g) => g,
        Err(r) => return r,
    };
    let mode = if replace {
        ReplayMode::Replace
    } else {
        ReplayMode::IntoExisting
    };
    let safety = if replace && !skip_snapshot {
        let source_id = snapshot_source_id(
            &state.dirs.data,
            &ctx.service_id,
            name,
            path,
            ctx.engine.archive(),
        )
        .await;
        Some(SafetyPlan::new(state, source_id).await)
    } else {
        None
    };
    match replay(&ctx, name, path, mode, safety.as_ref(), None, state).await {
        Ok(()) => Response::Ok,
        Err(e) if e.touched => with_partial_warning(ctx.lang, name, e.response),
        Err(e) => e.response,
    }
}

/// `db snapshot create` - validate, reserve the snapshot's part file, then dump the
/// database into it as a job. Unnamed snapshots beyond the keep-count, never the
/// new one, are pruned after a successful dump; a prune failure is logged and does
/// not fail the job. A cancel before finalisation removes the part file; once
/// finalisation starts the job ignores cancel and completes.
pub async fn create_snapshot(
    service_id: &str,
    name: &str,
    snapshot_name: Option<&str>,
    state: Arc<DaemonState>,
) -> Response {
    let ctx = match prepare(service_id, &state).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let lang = ctx.lang;
    if let Err(e) = database::validate_existing_db_name(name) {
        return invalid_name(&e.to_string());
    }
    let dir = match snapshot::snapshot_dir(&state.dirs.data, &ctx.service_id, name) {
        Ok(d) => d,
        Err(e) => return snapshot_error(lang, &e, name),
    };
    if let Some(n) = snapshot_name {
        if let Err(e) = snapshot::validate_snapshot_name(n) {
            return snapshot_error(lang, &e, name);
        }
    }
    let kind = ctx.engine.archive();
    if kind == ArchiveKind::SqlDump {
        if let Err(r) = dump_tool(&ctx) {
            return r;
        }
    }
    let guard = match lock_db(&state, &ctx, name) {
        Ok(g) => g,
        Err(r) => return r,
    };
    let id = snapshot::snapshot_id(unix_now_ms(), snapshot_name);
    if let Err(e) = prepare_snapshot_dirs(&state.dirs.data, &ctx.service_id, name) {
        return internal(tr!(
            lang,
            "daemon-db-snapshot-dir-failed",
            path = dir.display().to_string(),
            error = e.to_string()
        ));
    }
    let final_path = dir.join(snapshot::snapshot_file_name(&id, kind));
    if final_path.exists() {
        return snapshot_exists(lang, &id);
    }
    if kind == ArchiveKind::NativeZip {
        return create_native_snapshot(ctx, guard, name, dir, id, final_path, state).await;
    }
    let (file, part) = match open_part_file(&final_path, &id, lang).await {
        Ok(v) => v,
        Err(r) => return r,
    };
    let db = name.to_owned();
    spawn_db_job(
        state,
        guard,
        "Dumping",
        OnCancel::RemovePart(part.clone()),
        move |job| async move {
            let dumped = dump_to(&ctx, &db, file, &part, SqlFileFormat::Gzip, Some(&job)).await;
            if let Err(r) = dumped {
                let _ = tokio::fs::remove_file(&part).await;
                return Err(error_message(r));
            }
            job.committed.store(true, Ordering::Relaxed);
            commit_snapshot(&job, &part, &final_path, &dir, &id, lang, kind).await
        },
    )
    .await
}

/// The job half of [`create_snapshot`] for a native-archive engine: the server
/// writes `<id>.yerd-part.zip`, which then gets its final name and the usual
/// prune, as a dumped snapshot does.
async fn create_native_snapshot(
    ctx: DbCtx,
    guard: DbOpGuard,
    name: &str,
    dir: PathBuf,
    id: String,
    final_path: PathBuf,
    state: Arc<DaemonState>,
) -> Response {
    let lang = ctx.lang;
    let part = crate::db_native::part_path(&dir, &id);
    if part.exists() {
        return snapshot_exists(lang, &id);
    }
    let db = name.to_owned();
    spawn_db_job(
        state,
        guard,
        "Dumping",
        OnCancel::RemovePart(part.clone()),
        move |job| async move {
            if let Err(r) = crate::db_native::backup_to(&ctx, &db, &part).await {
                let _ = tokio::fs::remove_file(&part).await;
                return Err(error_message(r));
            }
            job.committed.store(true, Ordering::Relaxed);
            commit_snapshot(
                &job,
                &part,
                &final_path,
                &dir,
                &id,
                lang,
                ArchiveKind::NativeZip,
            )
            .await
        },
    )
    .await
}

/// Finalise a dumped snapshot: give the part file its final name (fatal on
/// failure), remove the part name (a warning on failure), then prune unnamed
/// snapshots beyond the keep-count, never `id` itself.
async fn commit_snapshot(
    job: &JobCtx,
    part: &Path,
    final_path: &Path,
    dir: &Path,
    id: &str,
    lang: Language,
    kind: ArchiveKind,
) -> Result<(), String> {
    if let Err(e) = finalise_part(part, final_path).await {
        let _ = tokio::fs::remove_file(part).await;
        return Err(tr!(
            lang,
            "daemon-db-finalise-failed",
            path = final_path.display().to_string(),
            error = e.to_string()
        ));
    }
    if let Err(e) = tokio::fs::remove_file(part).await {
        job.log(format!(
            "warning: {}",
            tr!(
                lang,
                "daemon-db-part-cleanup-failed",
                path = part.display().to_string(),
                error = e.to_string()
            )
        ));
    }
    let size = tokio::fs::metadata(final_path).await.map_or(0, |m| m.len());
    job.log(tr!(
        lang,
        "daemon-db-snapshot-saved",
        id = id,
        size = mb(size)
    ));
    job.phase("Pruning").await;
    let keep = snapshot_keep(&job.state).await;
    match prune_dir(dir, keep, &[id], kind).await {
        Ok(count) => job.log(tr!(lang, "daemon-db-snapshot-pruned", count = count)),
        Err(e) => job.log(format!(
            "warning: {}",
            tr!(
                lang,
                "daemon-db-snapshot-prune-failed",
                error = e.to_string()
            )
        )),
    }
    Ok(())
}

/// `db snapshot list` - the database's snapshots, newest first, with the keep-count.
pub async fn list_snapshots(service_id: &str, name: &str, state: &DaemonState) -> Response {
    let ctx = match prepare(service_id, state).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let lang = ctx.lang;
    if let Err(e) = database::validate_existing_db_name(name) {
        return invalid_name(&e.to_string());
    }
    let dir = match snapshot::snapshot_dir(&state.dirs.data, &ctx.service_id, name) {
        Ok(d) => d,
        Err(e) => return snapshot_error(lang, &e, name),
    };
    let entries = match list_dir(&dir, ctx.engine.archive()).await {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => {
            return internal(tr!(
                lang,
                "daemon-db-snapshot-list-failed",
                path = dir.display().to_string(),
                error = e.to_string()
            ))
        }
    };
    let keep = state
        .config
        .lock()
        .await
        .db_snapshot_keep
        .unwrap_or(DEFAULT_DB_SNAPSHOT_KEEP);
    Response::DbSnapshots {
        snapshots: entries
            .into_iter()
            .map(|(e, size_bytes)| DbSnapshotSummary {
                id: e.id,
                name: e.name,
                created_at: e.created_at,
                size_bytes,
            })
            .collect(),
        keep,
    }
}

/// `db snapshot delete` - remove one snapshot file, then the database's
/// snapshot directory when that was its last snapshot.
pub async fn delete_snapshot(
    service_id: &str,
    name: &str,
    id: &str,
    state: &DaemonState,
) -> Response {
    let ctx = match prepare(service_id, state).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if let Err(e) = database::validate_existing_db_name(name) {
        return invalid_name(&e.to_string());
    }
    let dir = match snapshot::snapshot_dir(&state.dirs.data, &ctx.service_id, name) {
        Ok(d) => d,
        Err(e) => return snapshot_error(ctx.lang, &e, name),
    };
    match delete_in_dir(&dir, id, ctx.lang, ctx.engine.archive()).await {
        Ok(()) => {
            remove_empty_snapshot_dir(&dir).await;
            Response::Ok
        }
        Err(r) => r,
    }
}

/// Remove a database's snapshot directory when it no longer holds anything, so
/// a database without snapshots leaves no folder behind. A directory that still
/// holds files, such as a snapshot being written, is left alone (`remove_dir`
/// only removes empty ones). It takes no [`DbOpLocks`] claim: a writer that
/// prepared the directory just before it was removed recreates it when opening
/// its part file (see [`open_part_file`]). Returns whether it was removed.
async fn remove_empty_snapshot_dir(dir: &Path) -> bool {
    tokio::fs::remove_dir(dir).await.is_ok()
}

/// `db snapshot restore` - save the database's current state as an unnamed
/// snapshot (unless `skip_snapshot`, or the database is missing), then drop and
/// recreate it and replay the snapshot, as a job. The source snapshot is never
/// pruned by that safety snapshot. System databases are refused.
pub async fn restore_snapshot(
    service_id: &str,
    name: &str,
    id: &str,
    skip_snapshot: bool,
    state: Arc<DaemonState>,
) -> Response {
    let ctx = match prepare(service_id, &state).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let lang = ctx.lang;
    if let Err(e) = database::validate_existing_db_name(name) {
        return invalid_name(&e.to_string());
    }
    if database::is_system_database(ctx.engine, name) {
        return refuse_restore_system(lang, name);
    }
    if database::is_protected_database(ctx.engine, name) {
        return refuse_default(&ctx, name);
    }
    if database::is_reserved_database(ctx.engine, name) {
        return refuse_reserved(&ctx, name);
    }
    let dir = match snapshot::snapshot_dir(&state.dirs.data, &ctx.service_id, name) {
        Ok(d) => d,
        Err(e) => return snapshot_error(lang, &e, name),
    };
    let entry = match snapshot::parse_snapshot_id(id) {
        Ok(e) => e,
        Err(e) => return snapshot_error(lang, &e, name),
    };
    let source = dir.join(snapshot::snapshot_file_name(
        &entry.id,
        ctx.engine.archive(),
    ));
    if !source.is_file() {
        return snapshot_not_found(lang, &entry.id);
    }
    let guard = match lock_db(&state, &ctx, name) {
        Ok(g) => g,
        Err(r) => return r,
    };
    let safety = if skip_snapshot {
        None
    } else {
        Some(SafetyPlan::new(&state, Some(entry.id)).await)
    };
    start_replay_job(ctx, guard, name, source, ReplayMode::Replace, safety, state).await
}

/// `db import` - replay a `.sql` or `.sql.gz` file into a database as a job,
/// creating the database when it is missing. An existing database is never
/// dropped, though the file's own statements still run against it.
pub async fn import(
    service_id: &str,
    name: &str,
    path: &Path,
    state: Arc<DaemonState>,
) -> Response {
    let ctx = match prepare(service_id, &state).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    let lang = ctx.lang;
    if let Err(e) = database::validate_existing_db_name(name) {
        return invalid_name(&e.to_string());
    }
    if database::is_system_database(ctx.engine, name) {
        return invalid_path(tr!(
            lang,
            "daemon-db-refuse-import-system",
            name = format!("{name:?}")
        ));
    }
    if ctx.engine.archive() == ArchiveKind::NativeZip {
        return invalid_path(no_import_message(&ctx));
    }
    if !path.is_file() {
        return invalid_path(tr!(
            lang,
            "daemon-db-source-not-file",
            path = path.display().to_string()
        ));
    }
    let guard = match lock_db(&state, &ctx, name) {
        Ok(g) => g,
        Err(r) => return r,
    };
    start_replay_job(
        ctx,
        guard,
        name,
        path.to_path_buf(),
        ReplayMode::CreateIfMissing,
        None,
        state,
    )
    .await
}

/// Run [`replay`] as a job, logging a partial-restore warning when a failure or a
/// cancel happens after the database was dropped, created or streamed into.
async fn start_replay_job(
    ctx: DbCtx,
    guard: DbOpGuard,
    name: &str,
    source: PathBuf,
    mode: ReplayMode,
    safety: Option<SafetyPlan>,
    state: Arc<DaemonState>,
) -> Response {
    let db = name.to_owned();
    let on_cancel = OnCancel::WarnPartial(db.clone());
    spawn_db_job(
        Arc::clone(&state),
        guard,
        "Preparing",
        on_cancel,
        move |job| async move {
            match replay(
                &ctx,
                &db,
                &source,
                mode,
                safety.as_ref(),
                Some(&job),
                &state,
            )
            .await
            {
                Ok(()) => Ok(()),
                Err(e) => {
                    if e.touched {
                        job.log(partial_warning(ctx.lang, &db));
                    }
                    Err(error_message(e.response))
                }
            }
        },
    )
    .await
}

/// Delete the files under `<data>/snapshots/*/` and `<data>/snapshots/*/*/`
/// that a snapshot, backup or restore job left behind when the daemon stopped
/// mid-way (see [`snapshot::is_leftover`]): SQL and native part files at the
/// database level, and native transfer files at the engine level. Runs at
/// startup, before any job can start. A missing directory is a no-op and every
/// other error is logged, never fatal. Returns how many files were removed.
/// Only transfer files are swept at the engine level, where no part file is
/// ever written. The dumps of interrupted worktree database copies go too.
pub fn sweep_part_files(data: &Path) -> usize {
    let mut removed = sweep_leftovers_in(&crate::db_clone::clone_dir(data), |_| true);
    for engine_dir in subdirs(&data.join("snapshots")) {
        removed += sweep_leftovers_in(&engine_dir, |name| {
            name.starts_with(".yerd-transfer-") && snapshot::is_leftover(name)
        });
        for db_dir in subdirs(&engine_dir) {
            removed += sweep_leftovers_in(&db_dir, snapshot::is_leftover);
        }
    }
    removed
}

fn sweep_leftovers_in(dir: &Path, leftover: impl Fn(&str) -> bool) -> usize {
    let mut removed = 0;
    for path in dir_entries(dir) {
        let leftover = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(&leftover);
        if !leftover || !file_type(&path).is_some_and(|t| t.is_file()) {
            continue;
        }
        match std::fs::remove_file(&path) {
            Ok(()) => removed += 1,
            Err(e) => tracing::warn!(
                path = %path.display(),
                error = %e,
                "could not remove a leftover snapshot part file"
            ),
        }
    }
    removed
}

/// Remove the empty database directories under `<data>/snapshots/*/`, left by
/// databases whose snapshots were all deleted before empty directories were
/// cleaned up, or by a snapshot job that stopped before writing a file. Runs at
/// startup after [`sweep_part_files`], before any job can start. Directories
/// that hold anything are left alone. Returns how many were removed.
pub fn sweep_empty_snapshot_dirs(data: &Path) -> usize {
    let mut removed = 0;
    for engine_dir in subdirs(&data.join("snapshots")) {
        for db_dir in subdirs(&engine_dir) {
            if std::fs::remove_dir(&db_dir).is_ok() {
                removed += 1;
            }
        }
    }
    removed
}

/// The real subdirectories of `dir`; symlinks are skipped.
fn subdirs(dir: &Path) -> Vec<PathBuf> {
    dir_entries(dir)
        .into_iter()
        .filter(|p| file_type(p).is_some_and(|t| t.is_dir()))
        .collect()
}

/// The entries of `dir`; empty when it is missing. Unreadable directories and
/// entries are logged and skipped.
fn dir_entries(dir: &Path) -> Vec<PathBuf> {
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(e) => {
            tracing::warn!(
                path = %dir.display(),
                error = %e,
                "could not read a snapshot directory"
            );
            return Vec::new();
        }
    };
    let mut paths = Vec::new();
    for entry in rd {
        match entry {
            Ok(entry) => paths.push(entry.path()),
            Err(e) => tracing::warn!(
                path = %dir.display(),
                error = %e,
                "could not read a snapshot directory entry"
            ),
        }
    }
    paths
}

/// The file type of `path` without following a symlink. `None` when it is gone
/// (silently) or unreadable (logged).
fn file_type(path: &Path) -> Option<std::fs::FileType> {
    match std::fs::symlink_metadata(path) {
        Ok(m) => Some(m.file_type()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            tracing::warn!(
                path = %path.display(),
                error = %e,
                "could not inspect a snapshot path"
            );
            None
        }
    }
}

/// The databases with a restore, import or snapshot create in flight, keyed by
/// (service id, database name), so two such operations never overlap on one
/// database. A conflicting request is refused at once rather than queued. An
/// empty name stands for the whole service.
#[derive(Debug, Default)]
pub struct DbOpLocks {
    held: Arc<std::sync::Mutex<HashSet<(String, String)>>>,
}

impl DbOpLocks {
    /// Claim `(service, db)`, or `None` when an operation already holds it. The
    /// claim lasts until the returned guard is dropped.
    pub fn try_acquire(&self, service: &str, db: &str) -> Option<DbOpGuard> {
        let key = (service.to_owned(), db.to_owned());
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if held.contains(&(service.to_owned(), String::new())) || !held.insert(key.clone()) {
            return None;
        }
        Some(DbOpGuard {
            held: self.held.clone(),
            key,
        })
    }

    /// Claim every database of `service`, or `None` when an operation holds any
    /// of them. Until the guard is dropped, no operation on one can start.
    pub fn try_acquire_service(&self, service: &str) -> Option<DbOpGuard> {
        let key = (service.to_owned(), String::new());
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if held.iter().any(|(held, _)| held == service) {
            return None;
        }
        held.insert(key.clone());
        Some(DbOpGuard {
            held: self.held.clone(),
            key,
        })
    }
}

/// A claim from [`DbOpLocks`], released on drop.
#[derive(Debug)]
pub struct DbOpGuard {
    held: Arc<std::sync::Mutex<HashSet<(String, String)>>>,
    key: (String, String),
}

impl Drop for DbOpGuard {
    fn drop(&mut self) {
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.key);
    }
}

/// Claim `db` for one operation, or the translated busy error when another
/// operation on it is running.
pub(crate) fn lock_db(state: &DaemonState, ctx: &DbCtx, db: &str) -> Result<DbOpGuard, Response> {
    state
        .db_ops
        .try_acquire(&ctx.service_id, db)
        .ok_or_else(|| Response::Error {
            code: ErrorCode::AlreadyExists,
            message: tr!(ctx.lang, "daemon-db-busy", name = format!("{db:?}")),
        })
}

// ── internals ────────────────────────────────────────────────────────────────

/// Everything `run_client` needs, resolved once per request. All fields are owned,
/// so a job can move it into its `'static` task.
pub(crate) struct DbCtx {
    pub(crate) engine: SqlEngine,
    /// The service id, which is also the engine's snapshot directory name.
    pub(crate) service_id: String,
    /// The language error messages render in.
    pub(crate) lang: Language,
    /// The service's human-facing label, for error messages.
    pub(crate) display_name: String,
    /// The data dir, whose `snapshots/` holds every snapshot.
    pub(crate) data: PathBuf,
    /// The install's `bin/` dir, so backup can also resolve the dump binary.
    bin_dir: PathBuf,
    client_path: PathBuf,
    socket: PathBuf,
    pub(crate) port: u16,
    /// The port the client connects to: the native port for `ClickHouse`,
    /// else `port`.
    pub(crate) client_port: u16,
}

/// Resolve the service, verify it's a running SQL engine with a usable client
/// binary, and gather the connection details. Holds the config / service-manager
/// locks only briefly and never across the (later) client spawn.
pub(crate) async fn prepare(service_id: &str, state: &DaemonState) -> Result<DbCtx, Response> {
    let lang = state.lang();
    let Some(def) = ServiceRegistry::builtin().get(service_id) else {
        return Err(Response::Error {
            code: ErrorCode::NotFound,
            message: tr!(
                lang,
                "daemon-db-unknown-service",
                id = format!("{service_id:?}")
            ),
        });
    };
    let Some(engine) = def.as_database() else {
        return Err(Response::Error {
            code: ErrorCode::InvalidPath,
            message: tr!(lang, "daemon-db-not-sql", service = def.display_name()),
        });
    };
    let client = engine.client_binary();

    let configured = {
        let cfg = state.config.lock().await;
        cfg.services
            .instances
            .get(def.id())
            .and_then(|i| i.version.clone())
    };
    let ver = resolve_version(lang, &def, configured.as_deref(), &state.dirs)?;
    let bin_dir = version::install_dir(&state.dirs, def.id(), &ver).join("bin");
    let client_path = bin_dir.join(client);
    if !client_path.is_file() {
        return Err(Response::Error {
            code: ErrorCode::Internal,
            message: tr!(
                lang,
                "daemon-db-missing-tool",
                service = def.display_name(),
                tool = client
            ),
        });
    }

    let running = {
        let mut mgr = state.service_manager.lock().await;
        mgr.snapshots()
            .into_iter()
            .any(|s| s.service == def.id() && s.state == ServiceRunState::Running)
    };
    if !running {
        return Err(Response::Error {
            code: ErrorCode::Internal,
            message: tr!(lang, "daemon-db-start-first", id = def.id()),
        });
    }

    let (port, client_port) = {
        let cfg = state.config.lock().await;
        let inst = cfg.services.instances.get(def.id());
        let port = inst.and_then(|i| i.port).unwrap_or(def.default_port());
        (
            port,
            crate::services::secondary_port_of(&*def, inst).unwrap_or(port),
        )
    };
    Ok(DbCtx {
        engine,
        service_id: def.id().to_owned(),
        lang,
        display_name: def.display_name().to_owned(),
        data: state.dirs.data.clone(),
        bin_dir,
        client_path,
        socket: version::socket_path(&state.dirs, def.id()),
        port,
        client_port,
    })
}

/// Run one SQL statement through the bundled client, returning stdout on a clean
/// exit or a mapped [`Response::Error`] otherwise.
pub(crate) async fn run_client(ctx: &DbCtx, sql: &str) -> Result<String, Response> {
    run_client_with(ctx, &[], sql).await
}

/// [`run_client`] with `leading` arguments placed before the connection ones.
pub(crate) async fn run_client_with(
    ctx: &DbCtx,
    leading: &[&str],
    sql: &str,
) -> Result<String, Response> {
    let args = database::client_args(ctx.engine, &ctx.socket, ctx.client_port, sql);
    let output = Command::new(&ctx.client_path)
        .args(leading)
        .args(&args)
        .kill_on_drop(true)
        .output()
        .await
        .map_err(|e| internal(run_failed(ctx.lang, &ctx.client_path, &e)))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    Err(map_stderr(ctx.lang, &output.stderr))
}

/// The dump binary's path, or an error when this build does not ship it or the
/// engine has none.
fn dump_tool(ctx: &DbCtx) -> Result<PathBuf, Response> {
    let dump_bin = ctx.engine.dump_binary().ok_or_else(|| no_dump_tool(ctx))?;
    let dump_path = ctx.bin_dir.join(dump_bin);
    if dump_path.is_file() {
        return Ok(dump_path);
    }
    Err(internal(tr!(
        ctx.lang,
        "daemon-db-missing-tool",
        service = ctx.display_name.as_str(),
        tool = dump_bin
    )))
}

/// Whether `name` exists in the engine (system databases always read as absent).
pub(crate) async fn database_exists(ctx: &DbCtx, name: &str) -> Result<bool, Response> {
    let stdout = run_client(ctx, database::list_sql(ctx.engine)).await?;
    let names = database::parse_db_list(ctx.engine, &stdout).map_err(internal)?;
    Ok(names.iter().any(|n| n == name))
}

/// Read chunk size for [`pump`]. Small enough that compressing one chunk keeps a
/// tokio worker busy only briefly.
const CHUNK: usize = 64 * 1024;

/// Read chunk size for [`sniff_prefix`].
const SNIFF_CHUNK: usize = 1024;

/// The most raw bytes [`sniff_prefix`] buffers while looking for SQL text.
const SNIFF_RAW_BUDGET: usize = 1024 * 1024;

/// A streaming transform between a source and a destination. The gzip codecs are
/// flate2's in-memory write-side encoders, drained after every chunk, so the pump
/// needs no async-compression crate and never blocks on file I/O.
enum Codec {
    Plain,
    Gzip(GzEncoder<Vec<u8>>),
    Gunzip(MultiGzDecoder<Vec<u8>>),
}

impl Codec {
    fn encoder(format: SqlFileFormat) -> Self {
        match format {
            SqlFileFormat::Plain => Self::Plain,
            SqlFileFormat::Gzip => Self::Gzip(GzEncoder::new(Vec::new(), Compression::default())),
        }
    }

    fn decoder(format: SqlFileFormat) -> Self {
        match format {
            SqlFileFormat::Plain => Self::Plain,
            SqlFileFormat::Gzip => Self::Gunzip(MultiGzDecoder::new(Vec::new())),
        }
    }

    fn feed(&mut self, chunk: &[u8]) -> std::io::Result<Vec<u8>> {
        match self {
            Self::Plain => Ok(chunk.to_vec()),
            Self::Gzip(enc) => {
                enc.write_all(chunk)?;
                Ok(std::mem::take(enc.get_mut()))
            }
            Self::Gunzip(dec) => {
                dec.write_all(chunk)?;
                Ok(std::mem::take(dec.get_mut()))
            }
        }
    }

    /// Push out whatever the codec still buffers internally, mid-stream.
    fn flush(&mut self) -> std::io::Result<Vec<u8>> {
        match self {
            Self::Plain => Ok(Vec::new()),
            Self::Gzip(enc) => {
                enc.flush()?;
                Ok(std::mem::take(enc.get_mut()))
            }
            Self::Gunzip(dec) => {
                dec.flush()?;
                Ok(std::mem::take(dec.get_mut()))
            }
        }
    }

    fn finish(self) -> std::io::Result<Vec<u8>> {
        match self {
            Self::Plain => Ok(Vec::new()),
            Self::Gzip(enc) => enc.finish(),
            Self::Gunzip(dec) => dec.finish(),
        }
    }
}

/// Where a [`pump`] failed.
#[derive(Debug)]
enum PumpError {
    Read(std::io::Error),
    Write(std::io::Error),
    Codec(std::io::Error),
}

/// Stream `src` through `codec` into `dst`, then finish the codec and shut `dst`
/// down. `on_progress` gets the running (source, destination) byte counts after each
/// chunk; the same totals are returned.
async fn pump<R, W>(
    mut src: R,
    mut dst: W,
    mut codec: Codec,
    mut on_progress: impl FnMut(u64, u64),
) -> Result<(u64, u64), PumpError>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut buf = vec![0u8; CHUNK];
    let mut read_total = 0u64;
    let mut written = 0u64;
    loop {
        let n = src.read(&mut buf).await.map_err(PumpError::Read)?;
        let Some(chunk) = buf.get(..n).filter(|c| !c.is_empty()) else {
            break;
        };
        read_total += n as u64;
        let out = codec.feed(chunk).map_err(PumpError::Codec)?;
        dst.write_all(&out).await.map_err(PumpError::Write)?;
        written += out.len() as u64;
        on_progress(read_total, written);
    }
    let tail = codec.finish().map_err(PumpError::Codec)?;
    dst.write_all(&tail).await.map_err(PumpError::Write)?;
    written += tail.len() as u64;
    dst.shutdown().await.map_err(PumpError::Write)?;
    on_progress(read_total, written);
    Ok((read_total, written))
}

/// Throttles progress lines to one per [`PROGRESS_STEP`] bytes.
#[derive(Default)]
struct Throttle {
    last: u64,
}

impl Throttle {
    fn due(&mut self, done: u64) -> bool {
        if done >= self.last.saturating_add(PROGRESS_STEP) {
            self.last = done;
            return true;
        }
        false
    }
}

/// Bytes as `12.3 MB`, in integer tenths to avoid a float cast.
fn mb(bytes: u64) -> String {
    let tenths = bytes.saturating_mul(10) / (1024 * 1024);
    format!("{}.{} MB", tenths / 10, tenths % 10)
}

/// Run the dump tool for `db` and stream its stdout through `format`'s encoder into
/// `dst` (whose path, `dst_path`, is only used in error messages). The child's stderr
/// is read concurrently, so a chatty dump tool cannot fill its pipe and deadlock.
/// Returns the bytes written.
pub(crate) async fn dump_to(
    ctx: &DbCtx,
    db: &str,
    dst: tokio::fs::File,
    dst_path: &Path,
    format: SqlFileFormat,
    job: Option<&JobCtx>,
) -> Result<u64, Response> {
    let lang = ctx.lang;
    let dump_bin = ctx.engine.dump_binary().ok_or_else(|| no_dump_tool(ctx))?;
    let dump_path = ctx.bin_dir.join(dump_bin);
    let args = database::dump_args(ctx.engine, &ctx.socket, ctx.port, db)
        .ok_or_else(|| no_dump_tool(ctx))?;
    let mut child = Command::new(&dump_path)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| internal(run_failed(lang, &dump_path, &e)))?;
    let (Some(stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) else {
        return Err(internal(tr!(lang, "daemon-db-dump-no-pipes")));
    };
    let mut throttle = Throttle::default();
    let pumped = pump(stdout, dst, Codec::encoder(format), |_, written| {
        if let Some(job) = job {
            if throttle.due(written) {
                job.log(tr!(lang, "daemon-db-progress-written", done = mb(written)));
            }
        }
    });
    let (pump_res, stderr_buf, wait_res) =
        tokio::join!(pumped, read_all(&mut stderr), child.wait());
    let status = wait_res.map_err(|e| {
        internal(tr!(
            lang,
            "daemon-db-await-failed",
            tool = dump_bin,
            error = e.to_string()
        ))
    })?;
    let written = match pump_res {
        Ok((_, written)) => written,
        Err(PumpError::Read(e)) => {
            return Err(internal(tr!(
                lang,
                "daemon-db-dump-read-failed",
                tool = dump_bin,
                error = e.to_string()
            )))
        }
        Err(PumpError::Write(e) | PumpError::Codec(e)) => {
            return Err(internal(tr!(
                lang,
                "daemon-db-write-failed",
                path = dst_path.display().to_string(),
                error = e.to_string()
            )))
        }
    };
    if !status.success() {
        return Err(map_stderr(lang, &stderr_buf));
    }
    if let Some(job) = job {
        job.log(tr!(lang, "daemon-db-progress-written", done = mb(written)));
    }
    Ok(written)
}

/// How [`replay`] treats the target database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReplayMode {
    /// Drop and recreate an existing database; create a missing one.
    Replace,
    /// Create a missing database; never drop an existing one.
    CreateIfMissing,
    /// Neither drop nor create: replay into the existing database, as
    /// `RestoreDatabase` did before `replace` existed.
    IntoExisting,
}

/// A [`replay`] failure. `touched` is true once a drop or create statement has
/// been sent or the replay has started, so the database may now be partially
/// restored.
pub(crate) struct ReplayError {
    response: Response,
    touched: bool,
}

impl ReplayError {
    pub(crate) fn before(response: Response) -> Self {
        Self {
            response,
            touched: false,
        }
    }

    pub(crate) fn after(response: Response) -> Self {
        Self {
            response,
            touched: true,
        }
    }

    /// The reply for the failure.
    pub(crate) fn into_response(self) -> Response {
        self.response
    }

    /// Note in the error that the state before the restore is saved as `id`.
    pub(crate) fn with_saved(self, lang: Language, id: Option<&str>) -> Self {
        let Some(id) = id else {
            return self;
        };
        let response = match self.response {
            Response::Error { code, message } => Response::Error {
                code,
                message: format!(
                    "{message}\n{}",
                    tr!(lang, "daemon-db-safety-snapshot-kept", id = id)
                ),
            },
            other => other,
        };
        Self { response, ..self }
    }
}

/// Replay `source` into `db`. The source's format (by extension) is checked against
/// its first bytes, its first decoded bytes must look like SQL text (and, in
/// `Replace` mode, not be empty), and the database's existence is read, all before
/// anything destructive runs. `IntoExisting` refuses a missing database and never
/// drops or creates. Otherwise a missing database is created under the strict
/// creation allowlist, and in `Replace` mode an existing one is dropped and
/// recreated as two separate client calls, because Postgres refuses
/// `DROP DATABASE` inside the implicit transaction of a multi-statement `psql -c`.
/// The job's touched flag is raised before the DROP or CREATE is sent and again
/// before the dump is streamed in, so a cancel from then on warns; a failed CREATE
/// of a database that did not exist touched nothing. With a `safety` plan, an
/// existing database is saved as a snapshot before the DROP, and a failure there
/// returns before anything is touched; a later failure names that snapshot. The
/// source is then streamed (gunzipped when `.gz`) into the restore client's stdin
/// while its stderr is drained, starting with the raw bytes already read for the
/// content check.
pub(crate) async fn replay(
    ctx: &DbCtx,
    db: &str,
    source: &Path,
    mode: ReplayMode,
    safety: Option<&SafetyPlan>,
    job: Option<&JobCtx>,
    state: &DaemonState,
) -> Result<(), ReplayError> {
    if ctx.engine.archive() == ArchiveKind::NativeZip {
        return crate::db_native::replay_native(ctx, db, source, mode, safety, job).await;
    }
    let lang = ctx.lang;
    let (src, format, total) = open_checked_source(source, mode, lang).await?;

    if let Some(job) = job {
        job.phase("Preparing").await;
    }
    let exists = check_replay_target(ctx, db, mode).await?;
    let saved = match safety {
        Some(plan) if exists && mode == ReplayMode::Replace => Some(
            take_safety_snapshot(ctx, db, plan, job)
                .await
                .map_err(|r| ReplayError::before(safety_failed(lang, db, r)))?,
        ),
        _ => None,
    };
    let applied = async {
        recreate_replay_target(ctx, db, exists, mode, job, state).await?;
        if let Some(job) = job {
            job.phase(match mode {
                ReplayMode::Replace | ReplayMode::IntoExisting => "Restoring",
                ReplayMode::CreateIfMissing => "Importing",
            })
            .await;
        }
        mark_touched(job);
        stream_into_client(ctx, db, src, source, format, total, job)
            .await
            .map_err(ReplayError::after)
    }
    .await;
    applied.map_err(|e| e.with_saved(lang, saved.as_deref()))
}

/// Whether the [`replay`] target exists, refusing a missing one in
/// `IntoExisting` mode and an invalid name for one that would be created.
pub(crate) async fn check_replay_target(
    ctx: &DbCtx,
    db: &str,
    mode: ReplayMode,
) -> Result<bool, ReplayError> {
    let exists = database_exists(ctx, db)
        .await
        .map_err(ReplayError::before)?;
    if !exists && mode == ReplayMode::IntoExisting {
        return Err(ReplayError::before(Response::Error {
            code: ErrorCode::NotFound,
            message: tr!(ctx.lang, "daemon-db-not-found", name = format!("{db:?}")),
        }));
    }
    if !exists {
        database::validate_db_name(db)
            .map_err(|e| ReplayError::before(invalid_name(&e.to_string())))?;
    }
    Ok(exists)
}

/// Drop and recreate an existing target in `Replace` mode, or create a missing
/// one. A failed CREATE of a database that did not exist touched nothing. A
/// missing one that is created is the user's, so an old worktree record of its
/// name is cleared; one that is replaced stays whoever's it was.
async fn recreate_replay_target(
    ctx: &DbCtx,
    db: &str,
    exists: bool,
    mode: ReplayMode,
    job: Option<&JobCtx>,
    state: &DaemonState,
) -> Result<(), ReplayError> {
    if !exists {
        mark_touched(job);
        crate::db_clone::create_unowned(ctx, db, state)
            .await
            .map_err(ReplayError::before)?;
        if let Err(error) = crate::db_clone::forget_database(state, &ctx.service_id, db).await {
            crate::db_clone::warn_kept(&error);
        }
    } else if mode == ReplayMode::Replace {
        mark_touched(job);
        for sql in [
            database::drop_sql(ctx.engine, db),
            database::create_sql(ctx.engine, db),
        ] {
            run_client(ctx, &sql).await.map_err(ReplayError::after)?;
        }
    }
    Ok(())
}

/// Open `source` for [`replay`] and check it before anything is touched: its
/// format against its first bytes, and its first decoded bytes as SQL text (not
/// empty in `Replace` mode). Returns a reader that replays the bytes already read
/// ahead of the rest, the format, and the file's size.
async fn open_checked_source(
    source: &Path,
    mode: ReplayMode,
    lang: Language,
) -> Result<(impl AsyncRead + Unpin, SqlFileFormat, u64), ReplayError> {
    let open_failed = |e: std::io::Error| {
        ReplayError::before(invalid_path(tr!(
            lang,
            "daemon-db-open-failed",
            path = source.display().to_string(),
            error = e.to_string()
        )))
    };
    let mut file = tokio::fs::File::open(source).await.map_err(open_failed)?;
    let total = file.metadata().await.map_err(open_failed)?.len();
    let mut head = Vec::with_capacity(2);
    (&mut file)
        .take(2)
        .read_to_end(&mut head)
        .await
        .map_err(open_failed)?;
    let format = database::format_for_path(source);
    database::check_source_format(format, &head)
        .map_err(|e| ReplayError::before(source_format_error(lang, e, source)))?;
    file.rewind().await.map_err(open_failed)?;
    let sniffed = sniff_prefix(&mut file, format, database::SQL_SNIFF_LEN, SNIFF_RAW_BUDGET).await;
    let (raw, decoded) = match sniffed {
        Ok(Some(v)) => v,
        Ok(None) => {
            return Err(ReplayError::before(invalid_path(tr!(
                lang,
                "daemon-db-source-sniff-budget",
                path = source.display().to_string()
            ))))
        }
        Err(PumpError::Codec(e)) => {
            return Err(ReplayError::before(decompress_failed(lang, source, &e)))
        }
        Err(PumpError::Read(e) | PumpError::Write(e)) => return Err(open_failed(e)),
    };
    if !database::looks_like_sql_text(&decoded, mode != ReplayMode::Replace) {
        return Err(ReplayError::before(invalid_path(tr!(
            lang,
            "daemon-db-source-not-sql",
            path = source.display().to_string()
        ))));
    }
    Ok((std::io::Cursor::new(raw).chain(file), format, total))
}

/// Read raw bytes from `src` until `limit` decoded bytes are seen or the source
/// ends. Returns the raw bytes read, which the caller replays ahead of the rest of
/// the source, and up to `limit` decoded bytes for the content check. Reads are
/// small so a highly compressed source cannot balloon the decoded buffer, and at
/// most `raw_budget` raw bytes are buffered: `Ok(None)` when that budget runs out
/// first (for example a long run of empty gzip members).
async fn sniff_prefix<R: AsyncRead + Unpin>(
    src: &mut R,
    format: SqlFileFormat,
    limit: usize,
    raw_budget: usize,
) -> Result<Option<(Vec<u8>, Vec<u8>)>, PumpError> {
    let mut codec = Codec::decoder(format);
    let mut raw = Vec::new();
    let mut decoded = Vec::new();
    let mut buf = vec![0u8; SNIFF_CHUNK];
    while decoded.len() < limit {
        if raw.len() >= raw_budget {
            return Ok(None);
        }
        let n = src.read(&mut buf).await.map_err(PumpError::Read)?;
        let Some(chunk) = buf.get(..n).filter(|c| !c.is_empty()) else {
            break;
        };
        raw.extend_from_slice(chunk);
        decoded.extend(codec.feed(chunk).map_err(PumpError::Codec)?);
        decoded.extend(codec.flush().map_err(PumpError::Codec)?);
    }
    decoded.truncate(limit);
    Ok(Some((raw, decoded)))
}

pub(crate) fn mark_touched(job: Option<&JobCtx>) {
    if let Some(job) = job {
        job.touched.store(true, Ordering::Relaxed);
    }
}

/// The streaming half of [`replay`]. A `BrokenPipe` while feeding means the client
/// exited early (for example on a SQL error), so its stderr is the real cause.
async fn stream_into_client<R: AsyncRead + Unpin>(
    ctx: &DbCtx,
    db: &str,
    src: R,
    source: &Path,
    format: SqlFileFormat,
    total: u64,
    job: Option<&JobCtx>,
) -> Result<(), Response> {
    let lang = ctx.lang;
    let args = database::restore_args(ctx.engine, &ctx.socket, ctx.port, db)
        .ok_or_else(|| no_dump_tool(ctx))?;
    let mut child = Command::new(&ctx.client_path)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| internal(run_failed(lang, &ctx.client_path, &e)))?;
    let (Some(stdin), Some(mut stderr)) = (child.stdin.take(), child.stderr.take()) else {
        return Err(internal(tr!(lang, "daemon-db-restore-no-pipes")));
    };
    let mut throttle = Throttle::default();
    let progress_line = |read: u64| {
        tr!(
            lang,
            "daemon-db-progress-read",
            done = mb(read),
            total = mb(total)
        )
    };
    let pumped = pump(src, stdin, Codec::decoder(format), |read, _| {
        if let Some(job) = job {
            if throttle.due(read) {
                job.log(progress_line(read));
            }
        }
    });
    let (pump_res, stderr_buf, wait_res) =
        tokio::join!(pumped, read_all(&mut stderr), child.wait());
    let status = wait_res.map_err(|e| {
        internal(tr!(
            lang,
            "daemon-db-await-restore-failed",
            error = e.to_string()
        ))
    })?;
    let feed_failed = |e: std::io::Error| {
        internal(tr!(
            lang,
            "daemon-db-feed-failed",
            path = source.display().to_string(),
            error = e.to_string()
        ))
    };
    match pump_res {
        Err(PumpError::Codec(e)) => return Err(decompress_failed(lang, source, &e)),
        Err(PumpError::Write(e)) if e.kind() == std::io::ErrorKind::BrokenPipe => {
            return Err(map_stderr(lang, &stderr_buf));
        }
        Err(PumpError::Read(e) | PumpError::Write(e)) => return Err(feed_failed(e)),
        Ok((read, _)) => {
            if !status.success() {
                return Err(map_stderr(lang, &stderr_buf));
            }
            if let Some(job) = job {
                job.log(progress_line(read));
            }
        }
    }
    Ok(())
}

/// What a job's runner does when the job is cancelled.
enum OnCancel {
    /// Delete a snapshot's part file, so no partial snapshot is left behind.
    RemovePart(PathBuf),
    /// Warn that the named database may be partially restored, when the job had
    /// already dropped, created or started streaming into it.
    WarnPartial(String),
}

/// A running database job's handles: its log channel, phase setter, the flag
/// [`replay`] raises once it has touched the database, the flag a snapshot
/// raises once finalisation starts, after which cancel is no longer honoured,
/// and the id of a restore's safety snapshot once it is saved, so a cancel can
/// name it.
pub(crate) struct JobCtx {
    state: Arc<DaemonState>,
    id: JobId,
    tx: ProgressTx,
    touched: Arc<AtomicBool>,
    committed: Arc<AtomicBool>,
    saved: Arc<std::sync::Mutex<Option<String>>>,
    aside: Arc<std::sync::Mutex<Option<String>>>,
}

impl JobCtx {
    fn remember_saved(&self, id: &str) {
        *self.saved.lock().unwrap_or_else(PoisonError::into_inner) = Some(id.to_owned());
    }

    /// Record the name a native restore moved the previous database to, so a
    /// cancel can say where that data is.
    pub(crate) fn remember_aside(&self, name: &str) {
        *self.aside.lock().unwrap_or_else(PoisonError::into_inner) = Some(name.to_owned());
    }

    /// Undo [`Self::remember_aside`] and the touched mark after a rename that
    /// was refused, so nothing changed.
    pub(crate) fn forget_aside(&self) {
        *self.aside.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.touched.store(false, Ordering::Relaxed);
    }

    /// Add `line` to the job's log as a `warning:` line.
    pub(crate) fn warn(&self, line: String) {
        self.log(format!("warning: {line}"));
    }

    pub(crate) async fn phase(&self, phase: &'static str) {
        self.state.jobs.set_phase(&self.id, phase).await;
    }

    fn log(&self, line: String) {
        let _ = self.tx.send(line);
    }
}

/// Start `work` as a job and reply [`Response::JobStarted`]. Follows
/// `install_php_streamed`: log lines go through a channel drained into the job, the
/// work races the job's cancel signal, and the channel is drained before the job is
/// finished. Dropping the work future on cancel kills its child (`kill_on_drop`).
/// A cancel that arrives once the work has raised `committed` is ignored and the
/// work runs to completion. On an earlier cancel the work future is dropped (its
/// child killed, its files closed) before the cancel cleanup runs and the log is
/// drained. `guard` holds the database's operation lock until the job finishes.
async fn spawn_db_job<F, Fut>(
    state: Arc<DaemonState>,
    guard: DbOpGuard,
    phase: &'static str,
    on_cancel: OnCancel,
    work: F,
) -> Response
where
    F: FnOnce(JobCtx) -> Fut + Send + 'static,
    Fut: Future<Output = Result<(), String>> + Send + 'static,
{
    let (job_id, mut cancel) = state.jobs.create().await;
    state.jobs.set_phase(&job_id, phase).await;
    let id = job_id.clone();
    tokio::spawn(async move {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
        let drain = {
            let state = state.clone();
            let id = id.clone();
            tokio::spawn(async move {
                while let Some(line) = rx.recv().await {
                    state.jobs.push_log(&id, line).await;
                }
            })
        };
        let touched = Arc::new(AtomicBool::new(false));
        let committed = Arc::new(AtomicBool::new(false));
        let saved = Arc::new(std::sync::Mutex::new(None));
        let aside = Arc::new(std::sync::Mutex::new(None));
        let job = JobCtx {
            state: state.clone(),
            id: id.clone(),
            tx: tx.clone(),
            touched: touched.clone(),
            committed: committed.clone(),
            saved: saved.clone(),
            aside: aside.clone(),
        };
        let outcome = {
            let work = work(job);
            tokio::pin!(work);
            tokio::select! {
                r = &mut work => Some(r),
                _ = cancel.changed() => {
                    if committed.load(Ordering::Relaxed) {
                        Some(work.await)
                    } else {
                        None
                    }
                }
            }
        };
        let (final_state, error) = match outcome {
            Some(Ok(())) => (JobState::Succeeded, None),
            Some(Err(message)) => (JobState::Failed, Some(message)),
            None => {
                match on_cancel {
                    OnCancel::RemovePart(part) => {
                        let _ = tokio::fs::remove_file(&part).await;
                    }
                    OnCancel::WarnPartial(name) => {
                        if touched.load(Ordering::Relaxed) {
                            let saved =
                                saved.lock().unwrap_or_else(PoisonError::into_inner).clone();
                            let aside =
                                aside.lock().unwrap_or_else(PoisonError::into_inner).clone();
                            let _ = tx.send(cancel_warning(
                                state.lang(),
                                &name,
                                saved.as_deref(),
                                aside.as_deref(),
                            ));
                        }
                    }
                }
                (JobState::Cancelled, None)
            }
        };
        std::mem::drop(tx);
        let _ = drain.await;
        state.jobs.finish(&id, final_state, error).await;
        std::mem::drop(guard);
    });
    Response::JobStarted { job_id }
}

/// How many next-millisecond ids a safety snapshot tries before giving up on a
/// clash with an existing snapshot or part file.
const SAFETY_ID_ATTEMPTS: u64 = 8;

/// What a replacing restore needs to save the database's current state first.
pub(crate) struct SafetyPlan {
    data: PathBuf,
    keep: usize,
    /// The snapshot being restored, protected from the prune.
    source_id: Option<String>,
}

impl SafetyPlan {
    async fn new(state: &DaemonState, source_id: Option<String>) -> Self {
        Self {
            data: state.dirs.data.clone(),
            keep: snapshot_keep(state).await,
            source_id,
        }
    }
}

/// Removes a part file when dropped, unless disarmed: covers errors and a cancel
/// that drops the work future mid-dump.
pub(crate) struct PartGuard(Option<PathBuf>);

impl PartGuard {
    /// A guard for the part file at `path`.
    pub(crate) fn new(path: PathBuf) -> Self {
        Self(Some(path))
    }

    fn disarm(&mut self) {
        self.0 = None;
    }
}

impl Drop for PartGuard {
    fn drop(&mut self) {
        if let Some(part) = self.0.take() {
            let _ = std::fs::remove_file(part);
        }
    }
}

/// Save `db`'s current state as an unnamed snapshot before a replacing restore,
/// returning its id. An id clash (same millisecond) moves to the next
/// millisecond, a bounded number of times. The dump is fsynced before it gets
/// its final name, and the directory after. Prunes afterwards, never the new
/// snapshot or the restore's source; a prune failure only logs a warning.
pub(crate) async fn take_safety_snapshot(
    ctx: &DbCtx,
    db: &str,
    plan: &SafetyPlan,
    job: Option<&JobCtx>,
) -> Result<String, Response> {
    let lang = ctx.lang;
    let kind = ctx.engine.archive();
    if kind == ArchiveKind::SqlDump {
        dump_tool(ctx)?;
    }
    if let Some(job) = job {
        job.phase("Snapshotting").await;
    }
    let dir = prepare_snapshot_dirs(&plan.data, &ctx.service_id, db).map_err(|e| {
        internal(tr!(
            lang,
            "daemon-db-snapshot-dir-failed",
            path = snapshot::snapshot_dir(&plan.data, &ctx.service_id, db).map_or_else(
                |_| plan.data.display().to_string(),
                |d| d.display().to_string()
            ),
            error = e.to_string()
        ))
    })?;
    let (file, part, reserved) = open_safety_part(&dir, unix_now_ms(), lang, kind).await?;
    let mut guard = PartGuard(Some(part.clone()));
    match file {
        Some(file) => {
            dump_to(ctx, db, file, &part, SqlFileFormat::Gzip, job).await?;
        }
        None => crate::db_native::backup_to(ctx, db, &part).await?,
    }
    sync_file(&part).await.map_err(|e| {
        internal(tr!(
            lang,
            "daemon-db-write-failed",
            path = part.display().to_string(),
            error = e.to_string()
        ))
    })?;
    let id = link_safety_part(&dir, &part, reserved, lang, kind).await?;
    if let Some(job) = job {
        job.remember_saved(&id);
    }
    let saved = tr!(
        lang,
        "daemon-db-safety-snapshot-saved",
        name = format!("{db:?}"),
        id = id.as_str()
    );
    if let Some(job) = job {
        job.log(saved);
    } else {
        tracing::info!("{saved}");
    }
    sync_dir(&dir).await;
    let removed = tokio::fs::remove_file(&part).await;
    guard.disarm();
    if let Err(e) = removed {
        log_warning(
            job,
            tr!(
                lang,
                "daemon-db-part-cleanup-failed",
                path = part.display().to_string(),
                error = e.to_string()
            ),
        );
    }
    let protect: Vec<&str> = std::iter::once(id.as_str())
        .chain(plan.source_id.as_deref())
        .collect();
    match prune_dir(&dir, plan.keep, &protect, kind).await {
        Ok(count) => {
            if let Some(job) = job {
                job.log(tr!(lang, "daemon-db-snapshot-pruned", count = count));
            }
        }
        Err(e) => log_warning(
            job,
            tr!(
                lang,
                "daemon-db-snapshot-prune-failed",
                error = e.to_string()
            ),
        ),
    }
    Ok(id)
}

/// Reserve a part file for a safety snapshot, moving to the next millisecond
/// when the id's final file or part file already exists. Returns the file, its
/// path and the reserved millisecond. A native archive's part is only checked
/// to be absent, never created (the server refuses an existing target), so no
/// file is returned for it.
async fn open_safety_part(
    dir: &Path,
    start: u64,
    lang: Language,
    kind: ArchiveKind,
) -> Result<(Option<tokio::fs::File>, PathBuf, u64), Response> {
    let mut last = None;
    for ms in (0..SAFETY_ID_ATTEMPTS).map(|i| start.saturating_add(i)) {
        let id = snapshot::snapshot_id(ms, None);
        let final_path = dir.join(snapshot::snapshot_file_name(&id, kind));
        if final_path.exists() {
            last = Some(snapshot_exists(lang, &id));
            continue;
        }
        if kind == ArchiveKind::NativeZip {
            let part = crate::db_native::part_path(dir, &id);
            if part.exists() {
                last = Some(snapshot_exists(lang, &id));
                continue;
            }
            return Ok((None, part, ms));
        }
        match open_part_file(&final_path, &id, lang).await {
            Ok((file, part)) => return Ok((Some(file), part, ms)),
            Err(
                r @ Response::Error {
                    code: ErrorCode::AlreadyExists,
                    ..
                },
            ) => last = Some(r),
            Err(r) => return Err(r),
        }
    }
    Err(last.unwrap_or_else(|| snapshot_exists(lang, &snapshot::snapshot_id(start, None))))
}

/// Give a dumped safety part file the final name of its `reserved` millisecond,
/// moving forward only when that name was taken meanwhile. Returns the id used.
async fn link_safety_part(
    dir: &Path,
    part: &Path,
    reserved: u64,
    lang: Language,
    kind: ArchiveKind,
) -> Result<String, Response> {
    let mut last = None;
    for ms in (0..SAFETY_ID_ATTEMPTS).map(|i| reserved.saturating_add(i)) {
        let id = snapshot::snapshot_id(ms, None);
        let final_path = dir.join(snapshot::snapshot_file_name(&id, kind));
        match finalise_part(part, &final_path).await {
            Ok(()) => return Ok(id),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                last = Some(snapshot_exists(lang, &id));
            }
            Err(e) => {
                return Err(internal(tr!(
                    lang,
                    "daemon-db-finalise-failed",
                    path = final_path.display().to_string(),
                    error = e.to_string()
                )))
            }
        }
    }
    Err(last.unwrap_or_else(|| snapshot_exists(lang, &snapshot::snapshot_id(reserved, None))))
}

fn log_warning(job: Option<&JobCtx>, message: String) {
    if let Some(job) = job {
        job.log(format!("warning: {message}"));
    } else {
        tracing::warn!("{message}");
    }
}

/// Flush a written file to disk. The file is reopened for writing (without
/// truncating it), since Windows refuses to flush a read-only handle.
async fn sync_file(path: &Path) -> std::io::Result<()> {
    tokio::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .await?
        .sync_all()
        .await
}

/// Best-effort fsync of a directory, so a new link in it survives a crash.
/// Directories can only be fsynced this way on Unix.
async fn sync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(handle) = tokio::fs::File::open(dir).await {
        let _ = handle.sync_all().await;
    }
    #[cfg(not(unix))]
    let _ = dir;
}

/// The id of `path` when it is one of `db`'s own snapshots (its canonical
/// parent is the database's snapshot directory and its name parses as a
/// snapshot), so a file restore from it protects it from the prune.
async fn snapshot_source_id(
    data: &Path,
    service_id: &str,
    db: &str,
    path: &Path,
    kind: ArchiveKind,
) -> Option<String> {
    let dir = snapshot::snapshot_dir(data, service_id, db).ok()?;
    let dir = tokio::fs::canonicalize(dir).await.ok()?;
    let source = tokio::fs::canonicalize(path).await.ok()?;
    if source.parent()? != dir {
        return None;
    }
    let entry = snapshot::parse_snapshot_file(source.file_name()?.to_str()?, kind)?;
    Some(entry.id)
}

/// A safety snapshot failure as the restore's error: the cause's code, with a
/// message saying nothing was changed.
pub(crate) fn safety_failed(lang: Language, db: &str, cause: Response) -> Response {
    let code = match &cause {
        Response::Error { code, .. } => *code,
        _ => ErrorCode::Internal,
    };
    Response::Error {
        code,
        message: tr!(
            lang,
            "daemon-db-safety-snapshot-failed",
            name = format!("{db:?}"),
            error = error_message(cause)
        ),
    }
}

/// Create `<data>/snapshots` and the database's snapshot directory, both `0o700`,
/// since dumps hold application data.
fn prepare_snapshot_dirs(data: &Path, service_id: &str, db: &str) -> std::io::Result<PathBuf> {
    let dir = snapshot::snapshot_dir(data, service_id, db)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e.to_string()))?;
    let root = data.join("snapshots");
    crate::secure_fs::create_private_dir(&root)?;
    if let Some(engine_dir) = dir.parent() {
        crate::secure_fs::create_private_dir(engine_dir)?;
    }
    crate::secure_fs::create_private_dir(&dir)?;
    Ok(dir)
}

/// Create the part file beside `final_path` with `create_new`, so two snapshots
/// with the same id cannot both own it: the second gets `AlreadyExists`.
///
/// A `snapshot delete` removes the database's directory once it is empty, which
/// can land between the writer preparing the directory and opening this file.
/// The file's directory is then missing (`NotFound`), so it is recreated
/// (private, as in `prepare_snapshot_dirs`) and the open is tried once more.
async fn open_part_file(
    final_path: &Path,
    id: &str,
    lang: Language,
) -> Result<(tokio::fs::File, PathBuf), Response> {
    let part = tmp_sibling(final_path);
    let mut opened = create_part(&part).await;
    if let (Err(e), Some(dir)) = (&opened, final_path.parent()) {
        if e.kind() == std::io::ErrorKind::NotFound
            && crate::secure_fs::create_private_dir(dir).is_ok()
        {
            opened = create_part(&part).await;
        }
    }
    match opened {
        Ok(f) => Ok((f, part)),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(snapshot_exists(lang, id)),
        Err(e) => Err(internal(tr!(
            lang,
            "daemon-db-create-file-failed",
            path = part.display().to_string(),
            error = e.to_string()
        ))),
    }
}

/// Create `part` for writing, failing if it already exists.
async fn create_part(part: &Path) -> std::io::Result<tokio::fs::File> {
    tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(part)
        .await
}

/// Give a finished part file its final name without overwriting: `hard_link`
/// fails if the target exists. The caller removes the part name afterwards; a
/// failure there leaves a stray part file but a complete snapshot.
async fn finalise_part(part: &Path, final_path: &Path) -> std::io::Result<()> {
    tokio::fs::hard_link(part, final_path).await
}

/// The finished snapshots in `dir`, newest first, with their sizes. Part files,
/// stray files, non-regular files and entries removed while listing are skipped;
/// any other metadata error fails the whole listing, so a prune never acts on an
/// incomplete list.
async fn list_dir(dir: &Path, kind: ArchiveKind) -> std::io::Result<Vec<(SnapshotEntry, u64)>> {
    let mut entries = Vec::new();
    let mut sizes = HashMap::new();
    let mut rd = tokio::fs::read_dir(dir).await?;
    while let Some(entry) = rd.next_entry().await? {
        let Some(parsed) = entry
            .file_name()
            .to_str()
            .and_then(|name| snapshot::parse_snapshot_file(name, kind))
        else {
            continue;
        };
        let meta = match entry.metadata().await {
            Ok(m) if m.is_file() => m,
            Ok(_) => continue,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        sizes.insert(parsed.id.clone(), meta.len());
        entries.push(parsed);
    }
    snapshot::sort_newest_first(&mut entries);
    Ok(entries
        .into_iter()
        .map(|e| {
            let size = sizes.get(&e.id).copied().unwrap_or(0);
            (e, size)
        })
        .collect())
}

/// Delete the unnamed snapshots in `dir` beyond the `keep` newest, never one in
/// `protect`, returning how many were removed. A file already gone is not an error.
async fn prune_dir(
    dir: &Path,
    keep: usize,
    protect: &[&str],
    kind: ArchiveKind,
) -> std::io::Result<usize> {
    let entries: Vec<SnapshotEntry> = list_dir(dir, kind)
        .await?
        .into_iter()
        .map(|(e, _)| e)
        .collect();
    let mut removed = 0;
    for id in snapshot::prune_victims(&entries, keep, protect) {
        match tokio::fs::remove_file(dir.join(snapshot::snapshot_file_name(&id, kind))).await {
            Ok(()) => removed += 1,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(removed)
}

/// Delete one snapshot from `dir`. The id is validated first, so it cannot name a
/// file outside `dir`.
async fn delete_in_dir(
    dir: &Path,
    id: &str,
    lang: Language,
    kind: ArchiveKind,
) -> Result<(), Response> {
    let entry = snapshot::parse_snapshot_id(id).map_err(|e| snapshot_error(lang, &e, id))?;
    let path = dir.join(snapshot::snapshot_file_name(&entry.id, kind));
    match tokio::fs::remove_file(&path).await {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(snapshot_not_found(lang, id)),
        Err(e) => Err(internal(tr!(
            lang,
            "daemon-db-snapshot-delete-failed",
            path = path.display().to_string(),
            error = e.to_string()
        ))),
    }
}

/// The configured keep-count, read without holding the lock across any I/O.
async fn snapshot_keep(state: &DaemonState) -> usize {
    let keep = state
        .config
        .lock()
        .await
        .db_snapshot_keep
        .unwrap_or(DEFAULT_DB_SNAPSHOT_KEEP);
    usize::try_from(keep).unwrap_or(usize::MAX)
}

fn unix_now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// A snapshot name, id or path error, translated. `db` names the database for
/// the path-safety message.
fn snapshot_error(lang: Language, e: &SnapshotError, db: &str) -> Response {
    let message = match e {
        SnapshotError::NameEmpty => tr!(lang, "daemon-db-snapshot-name-empty"),
        SnapshotError::NameTooLong => tr!(lang, "daemon-db-snapshot-name-too-long"),
        SnapshotError::NameBadStart => tr!(lang, "daemon-db-snapshot-name-bad-start"),
        SnapshotError::NameBadChar(c) => tr!(
            lang,
            "daemon-db-snapshot-name-bad-char",
            char = format!("{c:?}")
        ),
        SnapshotError::DbNotPathSafe => tr!(
            lang,
            "daemon-db-snapshot-db-unsafe",
            name = format!("{db:?}")
        ),
        SnapshotError::InvalidId => tr!(lang, "daemon-db-snapshot-invalid-id"),
    };
    invalid_path(message)
}

fn source_format_error(lang: Language, e: SourceFormatError, path: &Path) -> Response {
    let path = path.display().to_string();
    invalid_path(match e {
        SourceFormatError::NotGzip => tr!(lang, "daemon-db-source-not-gzip", path = path),
        SourceFormatError::UnexpectedGzip => {
            tr!(lang, "daemon-db-source-unexpected-gzip", path = path)
        }
    })
}

fn decompress_failed(lang: Language, path: &Path, e: &std::io::Error) -> Response {
    internal(tr!(
        lang,
        "daemon-db-decompress-failed",
        path = path.display().to_string(),
        error = e.to_string()
    ))
}

fn snapshot_exists(lang: Language, id: &str) -> Response {
    Response::Error {
        code: ErrorCode::AlreadyExists,
        message: tr!(lang, "daemon-db-snapshot-exists", id = id),
    }
}

fn snapshot_not_found(lang: Language, id: &str) -> Response {
    Response::Error {
        code: ErrorCode::NotFound,
        message: tr!(lang, "daemon-db-snapshot-not-found", id = id),
    }
}

fn refuse_default(ctx: &DbCtx, name: &str) -> Response {
    invalid_path(tr!(
        ctx.lang,
        "daemon-db-refuse-default",
        name = format!("{name:?}"),
        service = ctx.display_name.as_str()
    ))
}

fn refuse_reserved(ctx: &DbCtx, name: &str) -> Response {
    invalid_path(tr!(
        ctx.lang,
        "daemon-db-reserved-name",
        name = format!("{name:?}"),
        service = ctx.display_name.as_str()
    ))
}

fn no_import_message(ctx: &DbCtx) -> String {
    tr!(
        ctx.lang,
        "daemon-db-no-import",
        service = ctx.display_name.as_str()
    )
}

/// An engine without a dump tool can't produce or replay SQL dumps.
fn no_dump_tool(ctx: &DbCtx) -> Response {
    invalid_path(no_import_message(ctx))
}

fn refuse_restore_system(lang: Language, name: &str) -> Response {
    invalid_path(tr!(
        lang,
        "daemon-db-refuse-restore-system",
        name = format!("{name:?}")
    ))
}

/// The partial-restore warning a cancelled restore logs, naming any safety
/// snapshot saved and the database a native restore moved the previous data to.
fn cancel_warning(lang: Language, name: &str, saved: Option<&str>, aside: Option<&str>) -> String {
    let mut warning = partial_warning(lang, name);
    if let Some(id) = saved {
        warning.push_str("; ");
        warning.push_str(&tr!(lang, "daemon-db-safety-snapshot-kept", id = id));
    }
    if let Some(aside) = aside {
        warning.push_str("; ");
        warning.push_str(&tr!(
            lang,
            "daemon-db-restore-old-kept",
            name = format!("{aside:?}")
        ));
    }
    warning
}

/// The job-log warning for a database a failed or cancelled job may have left
/// partially restored. The `warning:` prefix is a wire token, so it stays outside
/// the catalog.
fn partial_warning(lang: Language, name: &str) -> String {
    format!(
        "warning: {}",
        tr!(
            lang,
            "daemon-db-partial-restore",
            name = format!("{name:?}")
        )
    )
}

/// `response` with the partial-restore warning for `name` appended to its message,
/// for a synchronous restore that failed after touching the database.
fn with_partial_warning(lang: Language, name: &str, response: Response) -> Response {
    match response {
        Response::Error { code, message } => Response::Error {
            code,
            message: format!("{message}\n{}", partial_warning(lang, name)),
        },
        other => other,
    }
}

/// The message a failed job reports for an error response.
pub(crate) fn error_message(r: Response) -> String {
    match r {
        Response::Error { message, .. } => message,
        other => format!("{other:?}"),
    }
}

/// The message for a client or dump binary that could not be spawned.
fn run_failed(lang: Language, path: &Path, e: &std::io::Error) -> String {
    tr!(
        lang,
        "daemon-db-run-failed",
        path = path.display().to_string(),
        error = e.to_string()
    )
}

/// Read an async reader fully into a buffer, ignoring read errors (best-effort
/// capture of a child's stderr for diagnostics).
async fn read_all<R: AsyncReadExt + Unpin>(reader: &mut R) -> Vec<u8> {
    let mut buf = Vec::new();
    let _ = reader.read_to_end(&mut buf).await;
    buf
}

/// A sibling temp path for atomic backup writes (`<name>.yerd-part`).
fn tmp_sibling(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(std::ffi::OsStr::to_os_string)
        .unwrap_or_default();
    name.push(".yerd-part");
    path.with_file_name(name)
}

/// Map a child's stderr bytes to a typed [`Response::Error`], keying the code off the
/// first non-empty line (the message preserves the engine's exact wording).
fn map_stderr(lang: Language, stderr: &[u8]) -> Response {
    let stderr = String::from_utf8_lossy(stderr);
    let lines = || stderr.lines().map(str::trim).filter(|l| !l.is_empty());
    let detail = lines()
        .find(|l| is_clickhouse_exception(l))
        .or_else(|| lines().next())
        .map_or_else(|| tr!(lang, "daemon-db-client-failed"), str::to_owned);
    Response::Error {
        code: classify(&detail),
        message: detail,
    }
}

/// Whether `line` is the line of `clickhouse-client`'s stderr that carries
/// the error (`Code: N. DB::Exception: ...`). The client prints a header such
/// as `Received exception from server (version X):` before it and a
/// `(query: ...)` line after it.
fn is_clickhouse_exception(line: &str) -> bool {
    line.contains("DB::Exception")
        || line
            .strip_prefix("Code: ")
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// A daemon-side failure that doesn't fit a typed code.
pub(crate) fn internal(message: impl Into<String>) -> Response {
    Response::Error {
        code: ErrorCode::Internal,
        message: message.into(),
    }
}

/// A rejected path / unsupported operation.
pub(crate) fn invalid_path(message: impl Into<String>) -> Response {
    Response::Error {
        code: ErrorCode::InvalidPath,
        message: message.into(),
    }
}

/// Best-effort mapping of a client error line to a typed code (the message still
/// carries the engine's exact wording).
fn classify(detail: &str) -> ErrorCode {
    let d = detail.to_ascii_lowercase();
    if d.contains("already exists")
        || d.contains("database exists")
        || d.contains("database_already_exists")
    {
        ErrorCode::AlreadyExists
    } else if d.contains("does not exist")
        || d.contains("doesn't exist")
        || d.contains("unknown database")
        || d.contains("unknown_database")
    {
        ErrorCode::NotFound
    } else {
        ErrorCode::Internal
    }
}

/// A name that failed the validator appropriate to its operation.
fn invalid_name(detail: &str) -> Response {
    Response::Error {
        code: ErrorCode::InvalidPath,
        message: detail.to_owned(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
pub(crate) mod tests {
    use super::*;
    use crate::test_support::state_in;

    /// Pull `(code, message)` out of a `Response::Error`, panicking otherwise.
    fn err_parts(r: Response) -> (ErrorCode, String) {
        match r {
            Response::Error { code, message } => (code, message),
            other => panic!("expected Response::Error, got {other:?}"),
        }
    }

    /// [`super::replay`] with a daemon that has no worktree records.
    async fn replay(
        ctx: &DbCtx,
        db: &str,
        source: &Path,
        mode: ReplayMode,
        safety: Option<&SafetyPlan>,
        job: Option<&JobCtx>,
    ) -> Result<(), ReplayError> {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        super::replay(ctx, db, source, mode, safety, job, &state).await
    }

    #[tokio::test]
    async fn prepare_rejects_unknown_service() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (code, msg) = err_parts(list("nonsense", &state).await);
        assert_eq!(code, ErrorCode::NotFound);
        assert!(msg.contains("nonsense"));
    }

    #[tokio::test]
    async fn prepare_rejects_non_sql_engine() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (code, msg) = err_parts(list("redis", &state).await);
        assert_eq!(code, ErrorCode::InvalidPath);
        assert!(msg.contains("does not host SQL databases"));
    }

    #[tokio::test]
    async fn prepare_errors_when_engine_not_installed() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (code, _) = err_parts(list("mysql", &state).await);
        assert_eq!(code, ErrorCode::NotFound);
    }

    #[tokio::test]
    async fn every_db_op_propagates_prepare_error() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let p = std::path::Path::new("/tmp/x.sql");
        assert_eq!(
            err_parts(create("mysql", "blog", &state).await).0,
            ErrorCode::NotFound
        );
        assert_eq!(
            err_parts(drop("mysql", "blog", &state).await).0,
            ErrorCode::NotFound
        );
        assert_eq!(
            err_parts(backup("mysql", "blog", p, &state).await).0,
            ErrorCode::NotFound
        );
        assert_eq!(
            err_parts(restore("mysql", "blog", p, true, false, &state).await).0,
            ErrorCode::NotFound
        );
    }

    #[tokio::test]
    async fn snapshot_jobs_propagate_prepare_error_synchronously() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let p = Path::new("/tmp/x.sql");
        assert_eq!(
            err_parts(create_snapshot("mysql", "blog", None, state.clone()).await).0,
            ErrorCode::NotFound
        );
        assert_eq!(
            err_parts(
                restore_snapshot("mysql", "blog", "20261209T143005000Z", false, state.clone())
                    .await
            )
            .0,
            ErrorCode::NotFound
        );
        assert_eq!(
            err_parts(import("mysql", "blog", p, state.clone()).await).0,
            ErrorCode::NotFound
        );
        assert_eq!(
            err_parts(list_snapshots("mysql", "blog", &state).await).0,
            ErrorCode::NotFound
        );
        assert_eq!(
            err_parts(delete_snapshot("mysql", "blog", "20261209T143005000Z", &state).await).0,
            ErrorCode::NotFound
        );
        assert_eq!(
            err_parts(list_snapshots("redis", "blog", &state).await).0,
            ErrorCode::InvalidPath
        );
    }

    fn fake_ctx(dir: &Path) -> DbCtx {
        DbCtx {
            engine: SqlEngine::MySql,
            service_id: "mysql".to_owned(),
            lang: Language::En,
            display_name: "MySQL".to_owned(),
            data: dir.join("data"),
            bin_dir: dir.join("bin"),
            client_path: dir.join("bin").join("missing-client"),
            socket: dir.join("mysql.sock"),
            port: 3306,
            client_port: 3306,
        }
    }

    fn gzip(data: &[u8]) -> Vec<u8> {
        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
        enc.write_all(data).unwrap();
        enc.finish().unwrap()
    }

    fn sample_sql() -> Vec<u8> {
        (0..20_000)
            .flat_map(|i| format!("INSERT INTO t VALUES ({i});\n").into_bytes())
            .collect()
    }

    #[tokio::test]
    async fn pump_plain_copies_bytes() {
        let data = sample_sql();
        let mut out = Vec::new();
        let (read, written) = pump(data.as_slice(), &mut out, Codec::Plain, |_, _| {})
            .await
            .unwrap();
        assert_eq!(out, data);
        assert_eq!((read, written), (data.len() as u64, data.len() as u64));
    }

    #[tokio::test]
    async fn pump_gzip_then_gunzip_round_trips() {
        let data = sample_sql();
        let mut packed = Vec::new();
        let (_, packed_len) = pump(
            data.as_slice(),
            &mut packed,
            Codec::encoder(SqlFileFormat::Gzip),
            |_, _| {},
        )
        .await
        .unwrap();
        assert_eq!(packed_len, packed.len() as u64);
        assert!(packed.starts_with(&[0x1f, 0x8b]));
        assert!(packed.len() < data.len());

        let mut unpacked = Vec::new();
        pump(
            packed.as_slice(),
            &mut unpacked,
            Codec::decoder(SqlFileFormat::Gzip),
            |_, _| {},
        )
        .await
        .unwrap();
        assert_eq!(unpacked, data);
    }

    #[tokio::test]
    async fn pump_gunzips_concatenated_members() {
        let mut packed = gzip(b"CREATE TABLE a (x INT);\n");
        packed.extend(gzip(b"CREATE TABLE b (y INT);\n"));
        let mut out = Vec::new();
        pump(
            packed.as_slice(),
            &mut out,
            Codec::decoder(SqlFileFormat::Gzip),
            |_, _| {},
        )
        .await
        .unwrap();
        assert_eq!(out, b"CREATE TABLE a (x INT);\nCREATE TABLE b (y INT);\n");
    }

    #[tokio::test]
    async fn pump_reports_truncated_gzip_as_codec_error() {
        let packed = gzip(&sample_sql());
        let truncated = packed.get(..packed.len() / 2).unwrap();
        let mut out = Vec::new();
        let err = pump(
            truncated,
            &mut out,
            Codec::decoder(SqlFileFormat::Gzip),
            |_, _| {},
        )
        .await
        .unwrap_err();
        assert!(matches!(err, PumpError::Codec(_)), "got {err:?}");
    }

    #[tokio::test]
    async fn pump_progress_is_monotonic_and_ends_at_totals() {
        let data = sample_sql();
        let mut out = Vec::new();
        let mut seen: Vec<(u64, u64)> = Vec::new();
        let totals = pump(
            data.as_slice(),
            &mut out,
            Codec::encoder(SqlFileFormat::Gzip),
            |r, w| seen.push((r, w)),
        )
        .await
        .unwrap();
        assert!(seen.len() > 1);
        assert!(seen.windows(2).all(|p| match p {
            [a, b] => a.0 <= b.0 && a.1 <= b.1,
            _ => true,
        }));
        assert_eq!(seen.last().copied(), Some(totals));
        assert_eq!(totals.0, data.len() as u64);
    }

    #[tokio::test]
    async fn replay_checks_the_source_format_before_touching_the_database() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_ctx(tmp.path());
        let misnamed_gzip = tmp.path().join("dump.sql");
        std::fs::write(&misnamed_gzip, gzip(b"SELECT 1;")).unwrap();
        let fake_gzip = tmp.path().join("dump.sql.gz");
        std::fs::write(&fake_gzip, b"SELECT 1;").unwrap();
        for source in [&misnamed_gzip, &fake_gzip] {
            for mode in [ReplayMode::Replace, ReplayMode::CreateIfMissing] {
                let err = replay(&ctx, "app", source, mode, None, None)
                    .await
                    .err()
                    .unwrap();
                assert!(!err.touched);
                let (code, msg) = err_parts(err.response);
                assert_eq!(code, ErrorCode::InvalidPath);
                assert!(msg.contains("gzip"), "{msg}");
                assert!(!msg.contains("missing-client"), "{msg}");
            }
        }

        let empty = tmp.path().join("empty.sql");
        std::fs::write(&empty, b"").unwrap();
        let binary = tmp.path().join("archive.sql");
        std::fs::write(&binary, b"PK\x03\x04\x14\x00\x00\x00\x08\x00dump.sql").unwrap();
        let binary_gz = tmp.path().join("archive.sql.gz");
        let mut tar = b"dump.sql".to_vec();
        tar.extend([0u8; 504]);
        std::fs::write(&binary_gz, gzip(&tar)).unwrap();
        for (source, mode, refused) in [
            (&empty, ReplayMode::Replace, true),
            (&empty, ReplayMode::CreateIfMissing, false),
            (&empty, ReplayMode::IntoExisting, false),
            (&binary, ReplayMode::Replace, true),
            (&binary, ReplayMode::CreateIfMissing, true),
            (&binary, ReplayMode::IntoExisting, true),
            (&binary_gz, ReplayMode::Replace, true),
            (&binary_gz, ReplayMode::CreateIfMissing, true),
            (&binary_gz, ReplayMode::IntoExisting, true),
        ] {
            let err = replay(&ctx, "app", source, mode, None, None)
                .await
                .err()
                .unwrap();
            assert!(!err.touched);
            let (code, msg) = err_parts(err.response);
            if refused {
                assert_eq!(code, ErrorCode::InvalidPath, "{mode:?} {msg}");
                assert!(msg.contains("SQL text"), "{msg}");
                assert!(!msg.contains("missing-client"), "{msg}");
            } else {
                assert!(msg.contains("missing-client"), "{mode:?} {msg}");
            }
        }
    }

    #[tokio::test]
    async fn sniff_prefix_keeps_the_raw_bytes_and_decodes_the_start() {
        let data = sample_sql();
        let packed = gzip(&data);
        let mut src = packed.as_slice();
        let (raw, decoded) = sniff_prefix(&mut src, SqlFileFormat::Gzip, 100, 1 << 20)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(decoded.as_slice(), data.get(..100).unwrap());
        let mut replayed = raw.clone();
        replayed.extend_from_slice(src);
        assert_eq!(replayed, packed);

        let small = gzip(b"SELECT 1;");
        let (raw, decoded) =
            sniff_prefix(&mut small.as_slice(), SqlFileFormat::Gzip, 8192, 1 << 20)
                .await
                .unwrap()
                .unwrap();
        assert_eq!(decoded, b"SELECT 1;");
        assert_eq!(raw, small);
    }

    #[tokio::test]
    async fn sniff_prefix_stops_at_the_raw_budget() {
        let empty_member = gzip(b"");
        let mut padded: Vec<u8> = (0..4096).flat_map(|_| empty_member.clone()).collect();
        padded.extend(gzip(&sample_sql()));
        let budget = 16 * 1024;
        assert!(padded.len() > budget);
        let got = sniff_prefix(&mut padded.as_slice(), SqlFileFormat::Gzip, 8192, budget)
            .await
            .unwrap();
        assert!(got.is_none());

        let mut few: Vec<u8> = (0..10).flat_map(|_| empty_member.clone()).collect();
        few.extend(gzip(&sample_sql()));
        let (raw, decoded) = sniff_prefix(&mut few.as_slice(), SqlFileFormat::Gzip, 8192, budget)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(decoded.as_slice(), sample_sql().get(..8192).unwrap());
        assert!(few.starts_with(&raw));

        let plain = sample_sql();
        let (_, decoded) = sniff_prefix(&mut plain.as_slice(), SqlFileFormat::Plain, 8192, budget)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(decoded.len(), 8192);
    }

    #[tokio::test]
    async fn replay_refuses_a_source_whose_prefix_exhausts_the_budget() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_ctx(tmp.path());
        let source = tmp.path().join("padded.sql.gz");
        let empty_member = gzip(b"");
        let count = SNIFF_RAW_BUDGET / empty_member.len() + 10;
        let mut padded: Vec<u8> = (0..count).flat_map(|_| empty_member.clone()).collect();
        padded.extend(gzip(&sample_sql()));
        std::fs::write(&source, padded).unwrap();
        let err = replay(&ctx, "app", &source, ReplayMode::Replace, None, None)
            .await
            .err()
            .unwrap();
        assert!(!err.touched);
        let (code, msg) = err_parts(err.response);
        assert_eq!(code, ErrorCode::InvalidPath);
        assert!(msg.contains("1 MiB"), "{msg}");
        assert!(!msg.contains("missing-client"), "{msg}");
    }

    #[test]
    fn db_op_locks_refuse_a_second_claim_on_the_same_database() {
        let locks = DbOpLocks::default();
        let first = locks.try_acquire("mysql", "app").unwrap();
        assert!(locks.try_acquire("mysql", "app").is_none());
        let other_db = locks.try_acquire("mysql", "shop");
        assert!(other_db.is_some());
        let other_service = locks.try_acquire("postgres", "app");
        assert!(other_service.is_some());
        std::mem::drop(first);
        assert!(locks.try_acquire("mysql", "app").is_some());
    }

    #[test]
    fn a_service_claim_excludes_its_databases_and_no_others() {
        let locks = DbOpLocks::default();
        let database = locks.try_acquire("mysql", "app").unwrap();
        assert!(locks.try_acquire_service("mysql").is_none());
        std::mem::drop(database);
        let service = locks.try_acquire_service("mysql").unwrap();
        assert!(locks.try_acquire_service("mysql").is_none());
        assert!(locks.try_acquire("mysql", "app").is_none());
        assert!(locks.try_acquire("postgres", "app").is_some());
        std::mem::drop(service);
        assert!(locks.try_acquire("mysql", "app").is_some());
    }

    #[tokio::test]
    async fn prune_dir_leaves_sibling_databases_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let app = tmp.path().join("snapshots/mysql/app");
        let shop = tmp.path().join("snapshots/mysql/shop");
        seed_snapshot_dir(&app);
        seed_snapshot_dir(&shop);
        let before = file_names(&shop);
        assert_eq!(
            prune_dir(&app, 1, &[], ArchiveKind::SqlDump).await.unwrap(),
            11
        );
        assert_eq!(file_names(&shop), before);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn list_dir_skips_non_regular_entries() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("snapshots/mysql/app");
        seed_snapshot_dir(&dir);
        std::fs::create_dir(dir.join("20261209T150001000Z.sql.gz")).unwrap();
        assert_eq!(
            list_dir(&dir, ArchiveKind::SqlDump).await.unwrap().len(),
            14
        );
    }

    #[cfg(unix)]
    fn fake_client(dir: &Path, on_list: &str, on_drop: &str, on_create: &str) -> DbCtx {
        use std::os::unix::fs::PermissionsExt as _;
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let path = bin.join("fake-client");
        std::fs::write(
            &path,
            format!(
                "#!/bin/sh\ncase \"$*\" in\n*SCHEMATA*) {on_list};;\n*DROP*) {on_drop};;\n*CREATE*) {on_create};;\nesac\nexit 0\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        DbCtx {
            client_path: path,
            ..fake_ctx(dir)
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn replay_marks_touched_once_an_existing_database_is_dropped() {
        let fail = "echo 'ERROR 1: refused' >&2; exit 1";
        let app = "echo 617070; exit 0";
        let none = "exit 0";
        let ok = "exit 0";
        for (mode, on_list, on_drop, on_create, touched) in [
            (ReplayMode::Replace, fail, ok, ok, false),
            (ReplayMode::Replace, app, fail, ok, true),
            (ReplayMode::Replace, app, ok, fail, true),
            (ReplayMode::Replace, none, ok, fail, false),
            (ReplayMode::CreateIfMissing, none, ok, fail, false),
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let ctx = fake_client(tmp.path(), on_list, on_drop, on_create);
            let source = tmp.path().join("dump.sql");
            std::fs::write(&source, b"SELECT 1;").unwrap();
            let err = replay(&ctx, "app", &source, mode, None, None)
                .await
                .err()
                .unwrap();
            let case = format!("{mode:?} list {on_list:?} drop {on_drop:?}");
            assert_eq!(err.touched, touched, "{case}");
            assert!(err_parts(err.response).1.contains("refused"), "{case}");
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn replay_marks_the_job_touched_before_streaming_into_an_existing_database() {
        for mode in [ReplayMode::CreateIfMissing, ReplayMode::IntoExisting] {
            let tmp = tempfile::tempdir().unwrap();
            let ctx = fake_client(tmp.path(), "echo 617070; exit 0", "exit 0", "exit 0");
            let source = tmp.path().join("dump.sql");
            std::fs::write(&source, b"SELECT 1;").unwrap();
            let state = Arc::new(state_in(tmp.path()));
            let (id, _cancel) = state.jobs.create().await;
            let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
            let job = JobCtx {
                state,
                id,
                tx,
                touched: Arc::new(AtomicBool::new(false)),
                committed: Arc::new(AtomicBool::new(false)),
                saved: Arc::new(std::sync::Mutex::new(None)),
                aside: Arc::new(std::sync::Mutex::new(None)),
            };
            let _ = replay(&ctx, "app", &source, mode, None, Some(&job)).await;
            assert!(job.touched.load(Ordering::Relaxed), "{mode:?}");
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn replay_into_existing_refuses_a_missing_database_untouched() {
        let fail = "echo 'ERROR 1: refused' >&2; exit 1";
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_client(tmp.path(), "exit 0", fail, fail);
        let source = tmp.path().join("dump.sql");
        std::fs::write(&source, b"SELECT 1;").unwrap();
        let err = replay(&ctx, "app", &source, ReplayMode::IntoExisting, None, None)
            .await
            .err()
            .unwrap();
        assert!(!err.touched);
        let (code, msg) = err_parts(err.response);
        assert_eq!(code, ErrorCode::NotFound);
        assert!(msg.contains("does not exist"), "{msg}");
    }

    #[test]
    fn with_partial_warning_appends_the_warning() {
        let (code, msg) = err_parts(with_partial_warning(
            Language::En,
            "app",
            internal("ERROR 1: boom"),
        ));
        assert_eq!(code, ErrorCode::Internal);
        assert!(msg.starts_with("ERROR 1: boom\n"), "{msg}");
        assert!(msg.contains("may be partially restored"), "{msg}");
    }

    #[tokio::test]
    async fn cancel_after_commit_lets_the_job_succeed() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let (committed_tx, committed_rx) = tokio::sync::oneshot::channel::<()>();
        let (go_tx, go_rx) = tokio::sync::oneshot::channel::<()>();
        let part = tmp.path().join("a.sql.gz.yerd-part");
        let guard = state.db_ops.try_acquire("mysql", "app").unwrap();
        let resp = spawn_db_job(
            state.clone(),
            guard,
            "Dumping",
            OnCancel::RemovePart(part),
            move |job| async move {
                job.committed.store(true, Ordering::Relaxed);
                let _ = committed_tx.send(());
                let _ = go_rx.await;
                Ok(())
            },
        )
        .await;
        let Response::JobStarted { job_id } = resp else {
            panic!("expected JobStarted, got {resp:?}");
        };
        committed_rx.await.unwrap();
        state.jobs.cancel(&job_id).await;
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        go_tx.send(()).unwrap();
        let mut final_state = JobState::Running;
        for _ in 0..200 {
            if let Response::JobProgress { state: s, .. } = state.jobs.poll(&job_id, 0).await {
                final_state = s;
            }
            if final_state != JobState::Running {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert_eq!(final_state, JobState::Succeeded);
        assert!(state.db_ops.try_acquire("mysql", "app").is_some());
    }

    #[tokio::test]
    async fn a_cancelled_restore_names_the_saved_safety_snapshot() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let (ready_tx, ready_rx) = tokio::sync::oneshot::channel::<()>();
        let guard = state.db_ops.try_acquire("mysql", "app").unwrap();
        let resp = spawn_db_job(
            state.clone(),
            guard,
            "Restoring",
            OnCancel::WarnPartial("app".to_owned()),
            move |job| async move {
                job.remember_saved("20261209T143005123Z");
                mark_touched(Some(&job));
                let _ = ready_tx.send(());
                std::future::pending::<()>().await;
                Ok(())
            },
        )
        .await;
        let Response::JobStarted { job_id } = resp else {
            panic!("expected JobStarted, got {resp:?}");
        };
        ready_rx.await.unwrap();
        state.jobs.cancel(&job_id).await;
        let mut log = Vec::new();
        let mut final_state = JobState::Running;
        for _ in 0..200 {
            if let Response::JobProgress {
                state: s, log: l, ..
            } = state.jobs.poll(&job_id, 0).await
            {
                final_state = s;
                log = l;
            }
            if final_state != JobState::Running {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert_eq!(final_state, JobState::Cancelled);
        let warning = log
            .iter()
            .find(|l| l.contains("may be partially restored"))
            .unwrap();
        assert!(
            warning.contains("the previous state is saved as snapshot 20261209T143005123Z"),
            "{warning}"
        );
    }

    #[test]
    fn cancel_warning_names_the_snapshot_only_when_saved() {
        let plain = cancel_warning(Language::En, "app", None, None);
        assert_eq!(plain, partial_warning(Language::En, "app"));
        let named = cancel_warning(Language::En, "app", Some("20261209T143005123Z"), None);
        assert!(named.starts_with(&plain), "{named}");
        assert!(
            named.ends_with("the previous state is saved as snapshot 20261209T143005123Z"),
            "{named}"
        );
        let both = cancel_warning(
            Language::En,
            "app",
            Some("20261209T143005123Z"),
            Some("app__yerd_old"),
        );
        assert_eq!(
            both,
            format!("{named}; the previous data may be in the database \"app__yerd_old\"")
        );
    }

    #[test]
    fn sweep_part_files_removes_only_snapshot_parts() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(sweep_part_files(tmp.path()), 0);
        let db = tmp.path().join("snapshots/mysql/app");
        std::fs::create_dir_all(&db).unwrap();
        for name in [
            "20261209T143005000Z.sql.gz.yerd-part",
            "20261209T143006000Z-named.sql.gz.yerd-part",
            "20261209T143005000Z.sql.gz",
            "notes.yerd-part",
        ] {
            std::fs::write(db.join(name), b"x").unwrap();
        }
        let other = tmp.path().join("snapshots/postgres/x-417070");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("20261209T143007000Z.sql.gz.yerd-part"), b"x").unwrap();
        std::fs::write(
            tmp.path()
                .join("snapshots/mysql/20261209T143008000Z.sql.gz.yerd-part"),
            b"x",
        )
        .unwrap();

        assert_eq!(sweep_part_files(tmp.path()), 3);
        assert_eq!(
            file_names(&db),
            ["20261209T143005000Z.sql.gz", "notes.yerd-part"]
        );
        assert!(file_names(&other).is_empty());
        assert!(tmp
            .path()
            .join("snapshots/mysql/20261209T143008000Z.sql.gz.yerd-part")
            .exists());
    }

    #[test]
    fn sweep_part_files_removes_native_parts_and_transfer_files() {
        let tmp = tempfile::tempdir().unwrap();
        let engine = tmp.path().join("snapshots/clickhouse");
        let db = engine.join("app");
        std::fs::create_dir_all(&db).unwrap();
        for name in [
            "20261209T143005000Z.yerd-part.zip",
            "20261209T143005000Z.yerd-part.zip.lock",
            "20261209T143006000Z.zip",
            "20261209T143007000Z-kept.zip",
        ] {
            std::fs::write(db.join(name), b"x").unwrap();
        }
        for name in [
            ".yerd-transfer-42-0.zip",
            ".yerd-transfer-42-0.zip.lock",
            "20261209T143008000Z.yerd-part.zip",
        ] {
            std::fs::write(engine.join(name), b"x").unwrap();
        }

        assert_eq!(sweep_part_files(tmp.path()), 4);
        assert_eq!(
            file_names(&db),
            ["20261209T143006000Z.zip", "20261209T143007000Z-kept.zip"]
        );
        assert_eq!(
            file_names(&engine),
            ["20261209T143008000Z.yerd-part.zip", "app"]
        );
    }

    #[test]
    fn sweep_empty_snapshot_dirs_removes_only_empty_database_dirs() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(sweep_empty_snapshot_dirs(tmp.path()), 0);
        let empty = tmp.path().join("snapshots/mysql/old_db");
        let kept = tmp.path().join("snapshots/mysql/app");
        let empty_pg = tmp.path().join("snapshots/postgres/x-417070");
        for dir in [&empty, &kept, &empty_pg] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(kept.join("20261209T143005000Z.sql.gz"), b"x").unwrap();

        assert_eq!(sweep_empty_snapshot_dirs(tmp.path()), 2);
        assert!(!empty.exists());
        assert!(!empty_pg.exists());
        assert_eq!(file_names(&kept), ["20261209T143005000Z.sql.gz"]);
        assert!(tmp.path().join("snapshots/postgres").exists());
        assert_eq!(sweep_empty_snapshot_dirs(tmp.path()), 0);
    }

    #[tokio::test]
    async fn empty_snapshot_dir_is_removed_only_when_empty() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("snapshots/mysql/app");
        std::fs::create_dir_all(&dir).unwrap();
        for id in ["20261209T143005000Z", "20261209T143006000Z-before"] {
            std::fs::write(
                dir.join(snapshot::snapshot_file_name(id, ArchiveKind::SqlDump)),
                b"x",
            )
            .unwrap();
        }

        delete_in_dir(
            &dir,
            "20261209T143005000Z",
            Language::En,
            ArchiveKind::SqlDump,
        )
        .await
        .unwrap();
        assert!(!remove_empty_snapshot_dir(&dir).await);
        assert_eq!(file_names(&dir), ["20261209T143006000Z-before.sql.gz"]);

        delete_in_dir(
            &dir,
            "20261209T143006000Z-before",
            Language::En,
            ArchiveKind::SqlDump,
        )
        .await
        .unwrap();
        assert!(remove_empty_snapshot_dir(&dir).await);
        assert!(!dir.exists());
        assert!(tmp.path().join("snapshots/mysql").exists());
        assert!(!remove_empty_snapshot_dir(&dir).await);
    }

    /// A delete that removes the empty directory after a writer prepared it
    /// must not fail the writer: opening the part file recreates it.
    #[tokio::test]
    async fn open_part_file_recreates_a_removed_snapshot_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = prepare_snapshot_dirs(tmp.path(), "mysql", "app").unwrap();
        assert!(remove_empty_snapshot_dir(&dir).await);

        let final_path = dir.join("20261209T143005000Z.sql.gz");
        let (_, part) = open_part_file(&final_path, "20261209T143005000Z", Language::En)
            .await
            .unwrap();
        assert!(part.exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700);
        }

        assert!(
            !remove_empty_snapshot_dir(&dir).await,
            "holds the part file"
        );

        std::fs::remove_file(&part).unwrap();
        assert!(remove_empty_snapshot_dir(&dir).await);
        let (_, safety_part, _) =
            open_safety_part(&dir, STAMP_BASE, Language::En, ArchiveKind::SqlDump)
                .await
                .unwrap();
        assert!(safety_part.exists());
    }

    #[tokio::test]
    async fn replay_reaches_the_client_once_the_format_matches() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_ctx(tmp.path());
        let source = tmp.path().join("dump.sql.gz");
        std::fs::write(&source, gzip(b"SELECT 1;")).unwrap();
        let err = replay(&ctx, "app", &source, ReplayMode::Replace, None, None)
            .await
            .err()
            .unwrap();
        assert!(!err.touched);
        let (_, msg) = err_parts(err.response);
        assert!(msg.contains("missing-client"), "{msg}");
    }

    const STAMP_BASE: u64 = 1_796_826_605_000;

    fn seed_snapshot_dir(dir: &Path) {
        std::fs::create_dir_all(dir).unwrap();
        for i in 0..12 {
            let id = snapshot::snapshot_id(STAMP_BASE + i * 1000, None);
            std::fs::write(
                dir.join(snapshot::snapshot_file_name(&id, ArchiveKind::SqlDump)),
                b"x",
            )
            .unwrap();
        }
        for (i, name) in [(0, "before"), (100, "seed")] {
            let id = snapshot::snapshot_id(STAMP_BASE + i * 1000, Some(name));
            std::fs::write(
                dir.join(snapshot::snapshot_file_name(&id, ArchiveKind::SqlDump)),
                b"xy",
            )
            .unwrap();
        }
        std::fs::write(dir.join("20261209T150000000Z.sql.gz.yerd-part"), b"p").unwrap();
        std::fs::write(dir.join("notes.txt"), b"n").unwrap();
    }

    fn file_names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[tokio::test]
    async fn list_dir_returns_finished_snapshots_newest_first() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dir = state.dirs.data.join("snapshots/mysql/app");
        seed_snapshot_dir(&dir);
        let entries = list_dir(&dir, ArchiveKind::SqlDump).await.unwrap();
        assert_eq!(entries.len(), 14);
        let ids: Vec<&str> = entries.iter().map(|(e, _)| e.id.as_str()).collect();
        assert_eq!(ids.first().copied(), Some("20261209T143145000Z-seed"));
        assert!(entries
            .windows(2)
            .all(|p| matches!(p, [a, b] if a.0.created_at >= b.0.created_at)));
        let named_size = entries
            .iter()
            .find(|(e, _)| e.name.as_deref() == Some("before"))
            .map(|(_, size)| *size);
        assert_eq!(named_size, Some(2));
    }

    #[tokio::test]
    async fn prune_dir_keeps_newest_unnamed_named_and_stray_files() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dir = state.dirs.data.join("snapshots/mysql/app");
        seed_snapshot_dir(&dir);
        assert_eq!(
            prune_dir(&dir, 10, &[], ArchiveKind::SqlDump)
                .await
                .unwrap(),
            2
        );
        let names = file_names(&dir);
        assert_eq!(names.len(), 14);
        for gone in ["20261209T143005000Z.sql.gz", "20261209T143006000Z.sql.gz"] {
            assert!(!names.iter().any(|n| n == gone), "{gone} should be pruned");
        }
        for kept in [
            "20261209T143007000Z.sql.gz",
            "20261209T143016000Z.sql.gz",
            "20261209T143005000Z-before.sql.gz",
            "20261209T143145000Z-seed.sql.gz",
            "20261209T150000000Z.sql.gz.yerd-part",
            "notes.txt",
        ] {
            assert!(names.iter().any(|n| n == kept), "{kept} should be kept");
        }
        assert_eq!(
            prune_dir(&dir, 10, &[], ArchiveKind::SqlDump)
                .await
                .unwrap(),
            0
        );
        assert_eq!(
            prune_dir(&dir, 8, &["20261209T143007000Z"], ArchiveKind::SqlDump)
                .await
                .unwrap(),
            1
        );
        let names = file_names(&dir);
        assert!(names.iter().any(|n| n == "20261209T143007000Z.sql.gz"));
        assert!(!names.iter().any(|n| n == "20261209T143008000Z.sql.gz"));
    }

    #[tokio::test]
    async fn delete_in_dir_removes_and_validates() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("snapshots/mysql/app");
        seed_snapshot_dir(&dir);
        delete_in_dir(
            &dir,
            "20261209T143005000Z-before",
            Language::En,
            ArchiveKind::SqlDump,
        )
        .await
        .unwrap();
        assert!(!dir.join("20261209T143005000Z-before.sql.gz").exists());
        assert_eq!(
            err_parts(
                delete_in_dir(
                    &dir,
                    "20261209T143005000Z-before",
                    Language::En,
                    ArchiveKind::SqlDump
                )
                .await
                .unwrap_err()
            )
            .0,
            ErrorCode::NotFound
        );
        assert_eq!(
            err_parts(
                delete_in_dir(&dir, "../x", Language::En, ArchiveKind::SqlDump)
                    .await
                    .unwrap_err()
            )
            .0,
            ErrorCode::InvalidPath
        );
        assert!(tmp.path().join("snapshots/mysql").exists());
    }

    #[tokio::test]
    async fn open_part_file_refuses_an_existing_part() {
        let tmp = tempfile::tempdir().unwrap();
        let final_path = tmp.path().join("20261209T143005000Z.sql.gz");
        let part = tmp.path().join("20261209T143005000Z.sql.gz.yerd-part");
        std::fs::write(&part, b"in progress").unwrap();
        let err = open_part_file(&final_path, "20261209T143005000Z", Language::En)
            .await
            .err()
            .unwrap();
        let (code, msg) = err_parts(err);
        assert_eq!(code, ErrorCode::AlreadyExists);
        assert!(msg.contains("20261209T143005000Z"));
        assert_eq!(std::fs::read(&part).unwrap(), b"in progress");

        let other = tmp.path().join("20261209T143006000Z.sql.gz");
        let (_, created) = open_part_file(&other, "20261209T143006000Z", Language::En)
            .await
            .unwrap();
        assert_eq!(created, tmp_sibling(&other));
        assert!(created.exists());
    }

    #[tokio::test]
    async fn finalise_part_never_overwrites() {
        let tmp = tempfile::tempdir().unwrap();
        let part = tmp.path().join("a.sql.gz.yerd-part");
        let final_path = tmp.path().join("a.sql.gz");
        std::fs::write(&part, b"new").unwrap();
        std::fs::write(&final_path, b"old").unwrap();
        assert!(finalise_part(&part, &final_path).await.is_err());
        assert_eq!(std::fs::read(&final_path).unwrap(), b"old");
        std::fs::remove_file(&final_path).unwrap();
        finalise_part(&part, &final_path).await.unwrap();
        assert_eq!(std::fs::read(&final_path).unwrap(), b"new");
        assert!(part.exists());
    }

    #[cfg(unix)]
    #[test]
    fn snapshot_dirs_are_private() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let dir = prepare_snapshot_dirs(tmp.path(), "mysql", "app").unwrap();
        assert_eq!(dir, tmp.path().join("snapshots/mysql/app"));
        for path in [
            tmp.path().join("snapshots"),
            tmp.path().join("snapshots/mysql"),
            dir,
        ] {
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700, "{}", path.display());
        }
        assert_eq!(
            prepare_snapshot_dirs(tmp.path(), "mysql", "..").unwrap(),
            tmp.path().join("snapshots/mysql/x-2e2e")
        );
        assert!(prepare_snapshot_dirs(tmp.path(), "mysql", "").is_err());
    }

    #[test]
    fn throttle_emits_once_per_step() {
        let mut t = Throttle::default();
        assert!(!t.due(1));
        assert!(t.due(PROGRESS_STEP));
        assert!(!t.due(PROGRESS_STEP + 1));
        assert!(t.due(PROGRESS_STEP * 2));
        assert_eq!(mb(0), "0.0 MB");
        assert_eq!(mb(5 * 1024 * 1024 + 300 * 1024), "5.2 MB");
    }

    #[test]
    fn classify_maps_already_exists() {
        assert_eq!(
            classify("ERROR 1007: Can't create database 'x'; database exists"),
            ErrorCode::AlreadyExists,
            "MySQL's duplicate-database phrasing maps to AlreadyExists"
        );
        assert_eq!(
            classify("database \"foo\" already exists"),
            ErrorCode::AlreadyExists
        );
        assert_eq!(classify("Already Exists"), ErrorCode::AlreadyExists);
    }

    #[test]
    fn classify_maps_not_found_variants() {
        assert_eq!(
            classify("database \"foo\" does not exist"),
            ErrorCode::NotFound
        );
        assert_eq!(
            classify("ERROR 1008: Can't drop database 'x'; doesn't exist"),
            ErrorCode::NotFound
        );
        assert_eq!(classify("Unknown database 'bar'"), ErrorCode::NotFound);
    }

    #[test]
    fn classify_defaults_to_internal() {
        assert_eq!(classify("some other failure"), ErrorCode::Internal);
        assert_eq!(classify(""), ErrorCode::Internal);
    }

    #[test]
    fn tmp_sibling_appends_part_suffix() {
        let p = Path::new("/tmp/dumps/blog.sql");
        let sib = tmp_sibling(p);
        assert_eq!(sib, Path::new("/tmp/dumps/blog.sql.yerd-part"));
        assert_eq!(sib.parent(), p.parent());
    }

    #[test]
    fn tmp_sibling_handles_pathless_name() {
        let sib = tmp_sibling(Path::new("/"));
        assert!(sib.to_string_lossy().ends_with(".yerd-part"));
    }

    #[test]
    fn map_stderr_uses_first_non_empty_trimmed_line() {
        let (code, msg) = err_parts(map_stderr(
            Language::En,
            b"\n   \n  ERROR: database \"x\" already exists  \nignored second line\n",
        ));
        assert_eq!(msg, "ERROR: database \"x\" already exists");
        assert_eq!(code, ErrorCode::AlreadyExists);
    }

    #[test]
    fn map_stderr_empty_falls_back_to_default_message() {
        let (code, msg) = err_parts(map_stderr(Language::En, b""));
        assert_eq!(msg, "the database client exited with an error");
        assert_eq!(code, ErrorCode::Internal);
    }

    #[test]
    fn map_stderr_default_message_follows_the_language() {
        let (_, msg) = err_parts(map_stderr(Language::Fr, b""));
        assert_eq!(
            msg,
            "le client de base de données s'est terminé avec une erreur"
        );
        let (_, msg) = err_parts(map_stderr(Language::Es, b""));
        assert_eq!(msg, "el cliente de base de datos terminó con un error");
    }

    #[test]
    fn map_stderr_lossy_decodes_invalid_utf8() {
        let (_code, msg) = err_parts(map_stderr(Language::En, &[0xff, 0xfe, b'\n']));
        assert!(!msg.is_empty());
    }

    #[test]
    fn constructors_set_expected_codes() {
        assert_eq!(err_parts(internal("boom")).0, ErrorCode::Internal);
        assert_eq!(err_parts(invalid_path("nope")).0, ErrorCode::InvalidPath);
        let (code, msg) = err_parts(invalid_name("bad name"));
        assert_eq!(code, ErrorCode::InvalidPath);
        assert_eq!(msg, "bad name");
    }

    #[cfg(unix)]
    pub(crate) fn write_script(path: &Path, body: &str) {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// A fake engine whose client and `mysqldump` append each call to `calls`.
    #[cfg(unix)]
    fn fake_engine(dir: &Path, on_list: &str, on_dump: &str) -> DbCtx {
        fake_engine_with(dir, on_list, on_dump, "true")
    }

    #[cfg(unix)]
    pub(crate) fn fake_engine_with(
        dir: &Path,
        on_list: &str,
        on_dump: &str,
        on_drop: &str,
    ) -> DbCtx {
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let calls = dir.join("calls");
        let log = |what: &str| format!("echo {what} >> '{}'", calls.display());
        write_script(
            &bin.join("fake-client"),
            &format!(
                "case \"$*\" in\n*SCHEMATA*) {};{on_list};;\n*DROP*) {};{on_drop};;\n*CREATE*) {};;\n*) {}; cat > /dev/null;;\nesac\nexit 0",
                log("list"),
                log("drop"),
                log("create"),
                log("restore")
            ),
        );
        write_script(
            &bin.join(SqlEngine::MySql.dump_binary().unwrap()),
            &format!("{}; {on_dump}", log("dump")),
        );
        DbCtx {
            client_path: bin.join("fake-client"),
            ..fake_ctx(dir)
        }
    }

    #[cfg(unix)]
    pub(crate) fn calls(dir: &Path) -> Vec<String> {
        std::fs::read_to_string(dir.join("calls"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    #[cfg(unix)]
    fn sql_source(dir: &Path) -> PathBuf {
        let source = dir.join("dump.sql");
        std::fs::write(&source, b"CREATE TABLE t (x INT);\n").unwrap();
        source
    }

    #[cfg(unix)]
    fn safety_plan(dir: &Path, keep: usize, source_id: Option<&str>) -> SafetyPlan {
        SafetyPlan {
            data: dir.join("data"),
            keep,
            source_id: source_id.map(str::to_owned),
        }
    }

    fn snapshot_files(dir: &Path) -> Vec<String> {
        if !dir.exists() {
            return Vec::new();
        }
        file_names(dir)
    }

    pub(crate) const EXISTS: &str = "echo 617070";
    const JAN_1_2000_MS: u64 = 946_684_800_000;
    pub(crate) const DUMP_OK: &str = "echo 'CREATE TABLE saved (x INT);'";

    #[cfg(unix)]
    #[tokio::test]
    async fn replace_takes_a_safety_snapshot_before_the_drop() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_engine(tmp.path(), EXISTS, DUMP_OK);
        let plan = safety_plan(tmp.path(), 10, None);
        let source = sql_source(tmp.path());
        let replayed = replay(&ctx, "app", &source, ReplayMode::Replace, Some(&plan), None).await;
        assert!(replayed.is_ok());
        assert_eq!(
            calls(tmp.path()),
            ["list", "dump", "drop", "create", "restore"]
        );
        let dir = plan.data.join("snapshots/mysql/app");
        let names = snapshot_files(&dir);
        assert_eq!(names.len(), 1, "{names:?}");
        let name = names.first().unwrap();
        let id = name.strip_suffix(ArchiveKind::SqlDump.ext()).unwrap();
        assert_eq!(snapshot::parse_snapshot_id(id).unwrap().name, None);
        let mut saved = String::new();
        std::io::Read::read_to_string(
            &mut flate2::read::MultiGzDecoder::new(std::fs::File::open(dir.join(name)).unwrap()),
            &mut saved,
        )
        .unwrap();
        assert_eq!(saved, "CREATE TABLE saved (x INT);\n");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failed_safety_snapshot_aborts_with_the_database_untouched() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_engine(
            tmp.path(),
            EXISTS,
            "echo 'mysqldump: Got error: 1044' >&2; exit 2",
        );
        let plan = safety_plan(tmp.path(), 10, None);
        let source = sql_source(tmp.path());
        let err = replay(&ctx, "app", &source, ReplayMode::Replace, Some(&plan), None)
            .await
            .err()
            .unwrap();
        assert!(!err.touched);
        let (_, msg) = err_parts(err.response);
        assert!(msg.contains("nothing was changed"), "{msg}");
        assert!(msg.contains("1044"), "{msg}");
        assert_eq!(calls(tmp.path()), ["list", "dump"]);
        assert!(snapshot_files(&plan.data.join("snapshots/mysql/app")).is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn no_safety_plan_skips_the_snapshot() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_engine(tmp.path(), EXISTS, DUMP_OK);
        let source = sql_source(tmp.path());
        let replayed = replay(&ctx, "app", &source, ReplayMode::Replace, None, None).await;
        assert!(replayed.is_ok());
        assert_eq!(calls(tmp.path()), ["list", "drop", "create", "restore"]);
        assert!(!tmp.path().join("data/snapshots").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_missing_database_takes_no_safety_snapshot() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_engine(tmp.path(), "exit 0", DUMP_OK);
        let plan = safety_plan(tmp.path(), 10, None);
        let source = sql_source(tmp.path());
        let replayed = replay(&ctx, "app", &source, ReplayMode::Replace, Some(&plan), None).await;
        assert!(replayed.is_ok());
        assert_eq!(calls(tmp.path()), ["list", "create", "restore"]);
        assert!(!plan.data.join("snapshots").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn safety_snapshot_prune_never_removes_the_restore_source() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_engine(tmp.path(), EXISTS, DUMP_OK);
        let source_id = snapshot::snapshot_id(JAN_1_2000_MS, None);
        let plan = safety_plan(tmp.path(), 3, Some(&source_id));
        let dir = plan.data.join("snapshots/mysql/app");
        std::fs::create_dir_all(&dir).unwrap();
        let seeded: Vec<String> = (0..4)
            .map(|i| snapshot::snapshot_id(JAN_1_2000_MS + i * 60_000, None))
            .collect();
        for id in &seeded {
            std::fs::write(
                dir.join(snapshot::snapshot_file_name(id, ArchiveKind::SqlDump)),
                gzip(b"CREATE TABLE t (x INT);\n"),
            )
            .unwrap();
        }
        let source = dir.join(snapshot::snapshot_file_name(
            &source_id,
            ArchiveKind::SqlDump,
        ));
        let replayed = replay(&ctx, "app", &source, ReplayMode::Replace, Some(&plan), None).await;
        assert!(replayed.is_ok());
        let names = snapshot_files(&dir);
        assert_eq!(names.len(), 4, "{names:?}");
        assert!(source.exists());
        assert!(!names.contains(&snapshot::snapshot_file_name(
            seeded.get(1).unwrap(),
            ArchiveKind::SqlDump
        )));
        for kept in seeded.iter().skip(2) {
            assert!(
                names.contains(&snapshot::snapshot_file_name(kept, ArchiveKind::SqlDump)),
                "{kept}"
            );
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_dropped_safety_snapshot_removes_its_part_file() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_engine(tmp.path(), EXISTS, "echo partial; exec sleep 5");
        let plan = safety_plan(tmp.path(), 10, None);
        let timed_out = tokio::time::timeout(
            std::time::Duration::from_millis(300),
            take_safety_snapshot(&ctx, "app", &plan, None),
        )
        .await;
        assert!(timed_out.is_err());
        let dir = plan.data.join("snapshots/mysql/app");
        assert!(dir.exists());
        assert!(snapshot_files(&dir).is_empty());
    }

    #[tokio::test]
    async fn safety_part_moves_to_the_next_millisecond_on_a_clash() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let taken = snapshot::snapshot_id(STAMP_BASE, None);
        std::fs::write(
            dir.join(snapshot::snapshot_file_name(&taken, ArchiveKind::SqlDump)),
            b"x",
        )
        .unwrap();
        let next = snapshot::snapshot_id(STAMP_BASE + 1, None);
        std::fs::write(
            tmp_sibling(&dir.join(snapshot::snapshot_file_name(&next, ArchiveKind::SqlDump))),
            b"p",
        )
        .unwrap();
        let (_, part, reserved) =
            open_safety_part(dir, STAMP_BASE, Language::En, ArchiveKind::SqlDump)
                .await
                .unwrap();
        assert_eq!(reserved, STAMP_BASE + 2);
        let want = snapshot::snapshot_id(reserved, None);
        assert_eq!(
            part,
            tmp_sibling(&dir.join(snapshot::snapshot_file_name(&want, ArchiveKind::SqlDump)))
        );

        let id = link_safety_part(dir, &part, reserved, Language::En, ArchiveKind::SqlDump)
            .await
            .unwrap();
        assert_eq!(id, want);
    }

    #[tokio::test]
    async fn safety_link_moves_forward_only_when_the_reserved_name_was_taken() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let part = dir.join("reserved.yerd-part");
        std::fs::write(&part, b"p").unwrap();
        let reserved = snapshot::snapshot_id(STAMP_BASE + 5, None);
        std::fs::write(
            dir.join(snapshot::snapshot_file_name(
                &reserved,
                ArchiveKind::SqlDump,
            )),
            b"x",
        )
        .unwrap();
        let id = link_safety_part(
            dir,
            &part,
            STAMP_BASE + 5,
            Language::En,
            ArchiveKind::SqlDump,
        )
        .await
        .unwrap();
        assert_eq!(id, snapshot::snapshot_id(STAMP_BASE + 6, None));
    }

    #[tokio::test]
    async fn safety_part_gives_up_after_bounded_clashes() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        for i in 0..SAFETY_ID_ATTEMPTS {
            let id = snapshot::snapshot_id(STAMP_BASE + i, None);
            std::fs::write(
                dir.join(snapshot::snapshot_file_name(&id, ArchiveKind::SqlDump)),
                b"x",
            )
            .unwrap();
        }
        let err = open_safety_part(dir, STAMP_BASE, Language::En, ArchiveKind::SqlDump)
            .await
            .err()
            .unwrap();
        assert_eq!(err_parts(err).0, ErrorCode::AlreadyExists);
        let part = dir.join("orphan.yerd-part");
        std::fs::write(&part, b"p").unwrap();
        let err = link_safety_part(dir, &part, STAMP_BASE, Language::En, ArchiveKind::SqlDump)
            .await
            .unwrap_err();
        assert_eq!(err_parts(err).0, ErrorCode::AlreadyExists);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failure_after_the_safety_snapshot_names_it_in_the_error() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_engine_with(
            tmp.path(),
            EXISTS,
            DUMP_OK,
            "echo 'ERROR 1: refused' >&2; exit 1",
        );
        let plan = safety_plan(tmp.path(), 10, None);
        let source = sql_source(tmp.path());
        let err = replay(&ctx, "app", &source, ReplayMode::Replace, Some(&plan), None)
            .await
            .err()
            .unwrap();
        assert!(err.touched);
        let names = snapshot_files(&plan.data.join("snapshots/mysql/app"));
        let id = names
            .first()
            .and_then(|n| n.strip_suffix(ArchiveKind::SqlDump.ext()))
            .unwrap()
            .to_owned();
        let (_, msg) = err_parts(err.response);
        assert!(msg.contains("refused"), "{msg}");
        assert!(
            msg.contains(&format!("the previous state is saved as snapshot {id}")),
            "{msg}"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failure_without_a_safety_snapshot_names_none() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_engine_with(
            tmp.path(),
            EXISTS,
            DUMP_OK,
            "echo 'ERROR 1: refused' >&2; exit 1",
        );
        let source = sql_source(tmp.path());
        let err = replay(&ctx, "app", &source, ReplayMode::Replace, None, None)
            .await
            .err()
            .unwrap();
        let (_, msg) = err_parts(err.response);
        assert!(!msg.contains("previous state"), "{msg}");
    }

    #[tokio::test]
    async fn snapshot_source_id_recognises_the_databases_own_snapshots() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let dir = data.join("snapshots/mysql/app");
        let other = data.join("snapshots/mysql/blog");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        let id = snapshot::snapshot_id(JAN_1_2000_MS, Some("seed"));
        let own = dir.join(snapshot::snapshot_file_name(&id, ArchiveKind::SqlDump));
        let stray = dir.join("notes.sql.gz");
        let elsewhere = tmp
            .path()
            .join(snapshot::snapshot_file_name(&id, ArchiveKind::SqlDump));
        let other_db = other.join(snapshot::snapshot_file_name(&id, ArchiveKind::SqlDump));
        for path in [&own, &stray, &elsewhere, &other_db] {
            std::fs::write(path, b"x").unwrap();
        }
        let dotted = dir
            .join("../app")
            .join(snapshot::snapshot_file_name(&id, ArchiveKind::SqlDump));
        for (path, want) in [
            (&own, Some(id.clone())),
            (&dotted, Some(id.clone())),
            (&stray, None),
            (&elsewhere, None),
            (&other_db, None),
        ] {
            assert_eq!(
                snapshot_source_id(&data, "mysql", "app", path, ArchiveKind::SqlDump).await,
                want,
                "{}",
                path.display()
            );
        }
        assert_eq!(
            snapshot_source_id(&data, "mysql", "missing", &own, ArchiveKind::SqlDump).await,
            None
        );
    }

    #[test]
    fn part_guard_removes_unless_disarmed() {
        let tmp = tempfile::tempdir().unwrap();
        let removed = tmp.path().join("a.yerd-part");
        let kept = tmp.path().join("b.yerd-part");
        std::fs::write(&removed, b"p").unwrap();
        std::fs::write(&kept, b"p").unwrap();
        std::mem::drop(PartGuard(Some(removed.clone())));
        let mut guard = PartGuard(Some(kept.clone()));
        guard.disarm();
        std::mem::drop(guard);
        assert!(!removed.exists());
        assert!(kept.exists());
    }

    #[test]
    fn safety_failed_keeps_the_cause_code_and_says_nothing_changed() {
        let (code, msg) = err_parts(safety_failed(
            Language::En,
            "app",
            Response::Error {
                code: ErrorCode::AlreadyExists,
                message: "clash".into(),
            },
        ));
        assert_eq!(code, ErrorCode::AlreadyExists);
        assert!(msg.contains("\"app\""), "{msg}");
        assert!(msg.contains("nothing was changed"), "{msg}");
        assert!(msg.contains("clash"), "{msg}");
    }

    /// A fake `clickhouse-client` that appends each `--query` to `queries` and
    /// every argument list to `args`. `BACKUP` writes a small zip-magic file
    /// at the `File('...')` path, unless `on_backup` fails first.
    #[cfg(unix)]
    fn fake_clickhouse(dir: &Path, on_list: &str, on_backup: &str, on_restore: &str) -> DbCtx {
        fake_clickhouse_with(dir, on_list, on_backup, on_restore, "")
    }

    /// [`fake_clickhouse`] with `extra_arms`, more shell `case` arms matched
    /// against the query text.
    #[cfg(unix)]
    fn fake_clickhouse_with(
        dir: &Path,
        on_list: &str,
        on_backup: &str,
        on_restore: &str,
        extra_arms: &str,
    ) -> DbCtx {
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let queries = dir.join("queries");
        let args = dir.join("args");
        let fixture = dir.join("backup-fixture.zip");
        native_archive(&fixture);
        write_script(
            &bin.join("clickhouse-client"),
            &format!(
                "q=''; prev=''\nfor a in \"$@\"; do [ \"$prev\" = '--query' ] && q=\"$a\"; prev=\"$a\"; done\nprintf '%s\\n' \"$*\" >> '{args}'\nprintf '%s\\n' \"$q\" >> '{queries}'\ncase \"$q\" in\n*system.databases*) {on_list};;\nBACKUP*) {on_backup}; p=$(printf '%s' \"$q\" | sed -n \"s/.*File('\\(.*\\)')$/\\1/p\"); cp '{fixture}' \"$p\";;\nRESTORE*) {on_restore};;\n{extra_arms}\nesac\nexit 0",
                args = args.display(),
                queries = queries.display(),
                fixture = fixture.display(),
            ),
        );
        DbCtx {
            engine: SqlEngine::ClickHouse,
            service_id: "clickhouse".to_owned(),
            display_name: "ClickHouse".to_owned(),
            client_path: bin.join("clickhouse-client"),
            port: 8123,
            client_port: 9000,
            ..fake_ctx(dir)
        }
    }

    #[cfg(unix)]
    fn lines_of(path: &Path) -> Vec<String> {
        std::fs::read_to_string(path)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    #[cfg(unix)]
    fn queries(dir: &Path) -> Vec<String> {
        lines_of(&dir.join("queries"))
    }

    const RENAME_ASIDE: &str = "RENAME DATABASE `app` TO `app__yerd_old`;";
    const RENAME_BACK: &str = "RENAME DATABASE `app__yerd_old` TO `app`;";
    const DROP_OLD: &str = "DROP DATABASE IF EXISTS `app__yerd_old` SYNC;";

    #[cfg(unix)]
    fn restore_query(dir: &Path) -> String {
        queries(dir)
            .into_iter()
            .find(|q| q.starts_with("RESTORE"))
            .unwrap()
    }

    #[cfg(unix)]
    fn zip_with(path: &Path, entries: &[(&str, &str)]) {
        let mut w = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (name, body) in entries {
            let opts: zip::write::FileOptions<()> = zip::write::FileOptions::default();
            w.start_file(*name, opts).unwrap();
            std::io::Write::write_all(&mut w, body.as_bytes()).unwrap();
        }
        w.finish().unwrap();
    }

    /// A `.backup` manifest shaped like the one `ClickHouse` writes, listing
    /// `names`.
    #[cfg(unix)]
    fn manifest_xml(names: &[&str]) -> String {
        let files = names
            .iter()
            .map(|n| format!("<file><name>{n}</name><size>1</size><checksum>00</checksum></file>"))
            .collect::<Vec<_>>()
            .concat();
        format!(
            "<config><version>1</version><deduplicate_files>1</deduplicate_files><timestamp>2026-12-28 12:51:28</timestamp><contents>{files}</contents></config>"
        )
    }

    #[cfg(unix)]
    fn native_archive(path: &Path) {
        let names = ["metadata/yerd_db.sql", "metadata/yerd_db/t.sql"];
        let manifest = manifest_xml(&names);
        zip_with(
            path,
            &[
                (".backup", manifest.as_str()),
                (names[0], "CREATE DATABASE yerd_db"),
                (names[1], "CREATE TABLE yerd_db.t (x Int8)"),
            ],
        );
    }

    #[cfg(unix)]
    fn transfer_files(ctx: &DbCtx) -> Vec<String> {
        let dir = snapshot::engine_snapshot_dir(&ctx.data, &ctx.service_id);
        if !dir.exists() {
            return Vec::new();
        }
        file_names(&dir)
            .into_iter()
            .filter(|n| n.starts_with(".yerd-transfer-"))
            .collect()
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn native_restore_saves_moves_aside_restores_then_drops_the_old_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse(tmp.path(), EXISTS, "true", "true");
        let plan = safety_plan(tmp.path(), 10, None);
        let dir = plan.data.join("snapshots/clickhouse/app");
        std::fs::create_dir_all(&dir).unwrap();
        let id = snapshot::snapshot_id(JAN_1_2000_MS, None);
        let source = dir.join(snapshot::snapshot_file_name(&id, ArchiveKind::NativeZip));
        native_archive(&source);

        replay(&ctx, "app", &source, ReplayMode::Replace, Some(&plan), None)
            .await
            .map_err(|e| e.response)
            .unwrap();

        let q = queries(tmp.path());
        assert_eq!(q.len(), 6, "{q:?}");
        assert!(q[0].contains("system.databases"), "{q:?}");
        assert!(q[1].contains("system.databases"), "{q:?}");
        assert!(
            q[2].starts_with("BACKUP DATABASE `app` AS yerd_db TO File('"),
            "{q:?}"
        );
        assert!(q[2].ends_with(".yerd-part.zip')"), "{q:?}");
        assert_eq!(q[3], RENAME_ASIDE);
        assert!(
            q[4].starts_with(&format!(
                "RESTORE DATABASE yerd_db AS `app` FROM File('{}/.yerd-transfer-",
                snapshot::engine_snapshot_dir(&ctx.data, "clickhouse").display()
            )),
            "{q:?}"
        );
        assert_eq!(q[5], DROP_OLD);
        assert!(transfer_files(&ctx).is_empty());
        assert!(source.exists());
        let names = snapshot_files(&dir);
        assert_eq!(names.len(), 2, "{names:?}");
        assert!(
            names
                .iter()
                .all(|n| n.strip_suffix(".zip").is_some() && !n.contains("yerd-part")),
            "{names:?}"
        );
        assert!(names.iter().all(|n| !n.ends_with(".sql.gz")), "{names:?}");
        let args = lines_of(&tmp.path().join("args"));
        for (line, query) in args.iter().zip(&q) {
            assert!(line.contains("--port=9000"), "{line}");
            let native = query.starts_with("BACKUP") || query.starts_with("RESTORE");
            assert_eq!(
                line.contains(crate::db_native::RECEIVE_TIMEOUT_ARG),
                native,
                "{line}"
            );
            assert_eq!(
                line.contains("--query_id=yerd-restore-"),
                query.starts_with("RESTORE"),
                "{line}"
            );
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn native_restore_of_a_user_file_stages_and_cleans_up() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse(tmp.path(), "exit 0", "true", "true");
        let source = tmp.path().join("x.bak");
        native_archive(&source);
        assert!(!ctx.data.join("snapshots").exists());

        replay(&ctx, "app", &source, ReplayMode::Replace, None, None)
            .await
            .map_err(|e| e.response)
            .unwrap();

        let restore = restore_query(tmp.path());
        let engine_dir = snapshot::engine_snapshot_dir(&ctx.data, "clickhouse");
        assert!(
            restore.starts_with(&format!(
                "RESTORE DATABASE yerd_db AS `app` FROM File('{}/.yerd-transfer-",
                engine_dir.display()
            )),
            "{restore}"
        );
        assert!(engine_dir.is_dir());
        assert!(transfer_files(&ctx).is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn native_restore_refuses_bad_sources_and_into_existing_before_any_query() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse(tmp.path(), EXISTS, "true", "true");
        let not_zip = tmp.path().join("dump.sql");
        std::fs::write(&not_zip, b"CREATE TABLE t (x INT);\n").unwrap();
        let zip = tmp.path().join("x.zip");
        native_archive(&zip);

        let bad = replay(&ctx, "app", &not_zip, ReplayMode::Replace, None, None)
            .await
            .err()
            .unwrap();
        assert!(!bad.touched);
        assert!(err_parts(bad.response).1.contains("backup archive"));

        let into = replay(&ctx, "app", &zip, ReplayMode::IntoExisting, None, None)
            .await
            .err()
            .unwrap();
        assert!(!into.touched);
        assert!(err_parts(into.response)
            .1
            .contains("replaces the whole database"));

        let engine_dir = snapshot::engine_snapshot_dir(&ctx.data, "clickhouse");
        std::fs::create_dir_all(&engine_dir).unwrap();
        let misnamed = engine_dir.join("app.bin");
        native_archive(&misnamed);
        assert!(
            replay(&ctx, "app", &misnamed, ReplayMode::Replace, None, None)
                .await
                .is_err()
        );

        assert!(queries(tmp.path()).is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_refused_restore_drops_the_partial_copy_and_renames_the_old_back() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse(
            tmp.path(),
            EXISTS,
            "true",
            "echo 'Received exception from server (version 26.12.1):' >&2; echo 'Code: 1. DB::Exception: boom' >&2; exit 1",
        );
        let plan = safety_plan(tmp.path(), 10, None);
        let source = tmp.path().join("x.zip");
        native_archive(&source);

        let err = replay(&ctx, "app", &source, ReplayMode::Replace, Some(&plan), None)
            .await
            .err()
            .unwrap();

        assert!(!err.touched);
        let (_, msg) = err_parts(err.response);
        assert!(msg.contains("boom"), "{msg}");
        assert!(!msg.contains("saved as snapshot"), "{msg}");
        let q = queries(tmp.path());
        let tail: Vec<&str> = q.iter().skip(3).map(String::as_str).collect();
        assert_eq!(tail.len(), 5, "{q:?}");
        assert_eq!(tail[0], RENAME_ASIDE);
        assert!(
            tail[1].starts_with("RESTORE DATABASE yerd_db AS `app`"),
            "{q:?}"
        );
        let args = lines_of(&tmp.path().join("args"));
        let query_id = args[4]
            .split(' ')
            .find_map(|a| a.strip_prefix("--query_id="))
            .unwrap();
        assert!(query_id.starts_with("yerd-restore-"), "{query_id}");
        assert_eq!(
            tail[2],
            format!("KILL QUERY WHERE query_id = '{query_id}' SYNC")
        );
        assert_eq!(tail[3], "DROP DATABASE IF EXISTS `app` SYNC;");
        assert_eq!(tail[4], RENAME_BACK);
        assert!(q.iter().all(|l| l != DROP_OLD), "{q:?}");
        assert!(transfer_files(&ctx).is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_restore_into_a_missing_database_skips_the_rename() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse(tmp.path(), "exit 0", "true", "true");
        let plan = safety_plan(tmp.path(), 10, None);
        let source = tmp.path().join("x.zip");
        native_archive(&source);

        replay(&ctx, "app", &source, ReplayMode::Replace, Some(&plan), None)
            .await
            .map_err(|e| e.response)
            .unwrap();

        let q = queries(tmp.path());
        assert_eq!(q.len(), 2, "{q:?}");
        assert!(
            q[1].starts_with("RESTORE DATABASE yerd_db AS `app`"),
            "{q:?}"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_restore_racing_a_new_database_keeps_it() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse(
            tmp.path(),
            EXISTS,
            "true",
            "echo 'Code: 82. DB::Exception: Database app already exists. (DATABASE_ALREADY_EXISTS)' >&2; exit 1",
        );
        let source = tmp.path().join("x.zip");
        native_archive(&source);

        let err = replay(&ctx, "app", &source, ReplayMode::Replace, None, None)
            .await
            .err()
            .unwrap();

        assert!(err.touched);
        let (_, msg) = err_parts(err.response);
        assert!(msg.contains("DATABASE_ALREADY_EXISTS"), "{msg}");
        assert!(
            msg.contains("could not be moved back and is in the database \"app__yerd_old\""),
            "{msg}"
        );
        let q = queries(tmp.path());
        assert!(
            q.iter().all(|l| l != "DROP DATABASE IF EXISTS `app` SYNC;"),
            "{q:?}"
        );
        assert!(q.iter().all(|l| l != RENAME_BACK), "{q:?}");
        assert!(q.last().unwrap().starts_with("KILL QUERY"), "{q:?}");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failed_drop_of_a_partial_new_database_is_a_touched_error() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse_with(
            tmp.path(),
            "exit 0",
            "true",
            "echo 'Code: 1. DB::Exception: boom' >&2; exit 1",
            "DROP*) echo 'Code: 1. DB::Exception: drop boom' >&2; exit 1;;",
        );
        let source = tmp.path().join("x.zip");
        native_archive(&source);

        let err = replay(&ctx, "app", &source, ReplayMode::Replace, None, None)
            .await
            .err()
            .unwrap();

        assert!(err.touched);
        let (_, msg) = err_parts(err.response);
        assert!(msg.contains("boom"), "{msg}");
        assert!(
            msg.contains("the partially restored database \"app\" could not be dropped"),
            "{msg}"
        );
        let q = queries(tmp.path());
        assert_eq!(q.last().unwrap(), "DROP DATABASE IF EXISTS `app` SYNC;");
        assert!(q.iter().all(|l| !l.starts_with("RENAME")), "{q:?}");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_rename_aside_that_errors_after_applying_is_a_touched_error() {
        let aside_hex = "app__yerd_old"
            .bytes()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .concat();
        let cases = [
            (
                format!("echo {aside_hex}"),
                "is in the database \"app__yerd_old\"",
            ),
            ("true".to_owned(), "check both databases"),
        ];
        for (after_rename, expected) in cases {
            let tmp = tempfile::tempdir().unwrap();
            let marker = tmp.path().join("renamed");
            let on_list = format!(
                "if [ -f '{}' ]; then {after_rename}; else echo 617070; fi",
                marker.display()
            );
            let on_rename = format!(
                "RENAME*) touch '{}'; echo 'Code: 999. DB::Exception: keeper timeout' >&2; exit 1;;",
                marker.display()
            );
            let ctx = fake_clickhouse_with(tmp.path(), &on_list, "true", "true", &on_rename);
            let plan = safety_plan(tmp.path(), 10, None);
            let source = tmp.path().join("x.zip");
            native_archive(&source);
            let state = Arc::new(state_in(tmp.path()));
            let (id, _cancel) = state.jobs.create().await;
            let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
            let job = JobCtx {
                state,
                id,
                tx,
                touched: Arc::new(AtomicBool::new(false)),
                committed: Arc::new(AtomicBool::new(false)),
                saved: Arc::new(std::sync::Mutex::new(None)),
                aside: Arc::new(std::sync::Mutex::new(None)),
            };

            let err = replay(
                &ctx,
                "app",
                &source,
                ReplayMode::Replace,
                Some(&plan),
                Some(&job),
            )
            .await
            .err()
            .unwrap();

            assert!(err.touched, "{expected}");
            assert!(job.touched.load(Ordering::Relaxed), "{expected}");
            assert_eq!(
                job.aside.lock().unwrap().as_deref(),
                Some("app__yerd_old"),
                "{expected}"
            );
            let (_, msg) = err_parts(err.response);
            assert!(msg.contains("keeper timeout"), "{msg}");
            assert!(msg.contains(expected), "{msg}");
            assert!(
                msg.contains("the previous state is saved as snapshot"),
                "{msg}"
            );
            assert!(!msg.contains("nothing was changed"), "{msg}");
            let q = queries(tmp.path());
            assert!(q.iter().all(|l| !l.starts_with("RESTORE")), "{q:?}");
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failed_rename_back_names_the_old_copy_and_the_safety_snapshot() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse_with(
            tmp.path(),
            EXISTS,
            "true",
            "echo 'Code: 1. DB::Exception: boom' >&2; exit 1",
            "RENAME*'_old` TO'*) echo 'Code: 48. DB::Exception: rename back boom' >&2; exit 1;;",
        );
        let plan = safety_plan(tmp.path(), 10, None);
        let source = tmp.path().join("x.zip");
        native_archive(&source);

        let err = replay(&ctx, "app", &source, ReplayMode::Replace, Some(&plan), None)
            .await
            .err()
            .unwrap();

        assert!(err.touched);
        let (_, msg) = err_parts(err.response);
        assert!(msg.contains("boom"), "{msg}");
        assert!(msg.contains("\"app__yerd_old\""), "{msg}");
        assert!(
            msg.contains("the previous state is saved as snapshot"),
            "{msg}"
        );
        assert_eq!(queries(tmp.path()).last().unwrap(), RENAME_BACK);
        assert!(transfer_files(&ctx).is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failed_drop_of_the_old_copy_is_logged_on_the_job() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse_with(
            tmp.path(),
            EXISTS,
            "true",
            "true",
            "DROP*) echo 'Code: 1. DB::Exception: drop boom' >&2; exit 1;;",
        );
        let source = tmp.path().join("x.zip");
        native_archive(&source);
        let state = Arc::new(state_in(tmp.path()));
        let (id, _cancel) = state.jobs.create().await;
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let job = JobCtx {
            state,
            id,
            tx,
            touched: Arc::new(AtomicBool::new(false)),
            committed: Arc::new(AtomicBool::new(false)),
            saved: Arc::new(std::sync::Mutex::new(None)),
            aside: Arc::new(std::sync::Mutex::new(None)),
        };

        replay(&ctx, "app", &source, ReplayMode::Replace, None, Some(&job))
            .await
            .map_err(|e| e.response)
            .unwrap();

        assert_eq!(queries(tmp.path()).last().unwrap(), DROP_OLD);
        std::mem::drop(job);
        let mut log = Vec::new();
        while let Some(line) = rx.recv().await {
            log.push(line);
        }
        let warning = log
            .iter()
            .find(|l| l.starts_with("warning: "))
            .unwrap_or_else(|| panic!("{log:?}"));
        assert!(
            warning.contains("the previous copy \"app__yerd_old\" could not be dropped"),
            "{warning}"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_cancelled_native_restore_names_the_moved_aside_copy() {
        for (on_restore, extra, cancel_at) in [
            ("sleep 30", "", "RESTORE"),
            ("true", "RENAME*) sleep 30;;", "RENAME"),
        ] {
            cancelled_native_restore_names_the_moved_aside_copy(on_restore, extra, cancel_at).await;
        }
    }

    #[cfg(unix)]
    async fn cancelled_native_restore_names_the_moved_aside_copy(
        on_restore: &str,
        extra: &str,
        cancel_at: &str,
    ) {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse_with(tmp.path(), EXISTS, "true", on_restore, extra);
        let source = tmp.path().join("x.zip");
        native_archive(&source);
        let state = Arc::new(state_in(tmp.path()));
        let guard = state.db_ops.try_acquire("clickhouse", "app").unwrap();
        let resp = spawn_db_job(
            state.clone(),
            guard,
            "Restoring",
            OnCancel::WarnPartial("app".to_owned()),
            move |job| async move {
                replay(&ctx, "app", &source, ReplayMode::Replace, None, Some(&job))
                    .await
                    .map_err(|_| "failed".to_owned())
            },
        )
        .await;
        let Response::JobStarted { job_id } = resp else {
            panic!("expected JobStarted, got {resp:?}");
        };
        for _ in 0..500 {
            if queries(tmp.path()).iter().any(|q| q.starts_with(cancel_at)) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        state.jobs.cancel(&job_id).await;
        let mut log = Vec::new();
        let mut final_state = JobState::Running;
        for _ in 0..500 {
            if let Response::JobProgress {
                state: s, log: l, ..
            } = state.jobs.poll(&job_id, 0).await
            {
                final_state = s;
                log = l;
            }
            if final_state != JobState::Running {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert_eq!(final_state, JobState::Cancelled, "{cancel_at}");
        let warning = log
            .iter()
            .find(|l| l.contains("may be partially restored"))
            .unwrap_or_else(|| panic!("{log:?}"));
        assert!(
            warning.ends_with("the previous data may be in the database \"app__yerd_old\""),
            "{cancel_at}: {warning}"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_failed_move_aside_runs_nothing_else() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse_with(
            tmp.path(),
            EXISTS,
            "true",
            "true",
            "RENAME*) echo 'Code: 48. DB::Exception: RENAME DATABASE is not supported. (NOT_IMPLEMENTED)' >&2; exit 1;;",
        );
        let source = tmp.path().join("x.zip");
        native_archive(&source);
        let state = Arc::new(state_in(tmp.path()));
        let (id, _cancel) = state.jobs.create().await;
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let job = JobCtx {
            state,
            id,
            tx,
            touched: Arc::new(AtomicBool::new(false)),
            committed: Arc::new(AtomicBool::new(false)),
            saved: Arc::new(std::sync::Mutex::new(None)),
            aside: Arc::new(std::sync::Mutex::new(None)),
        };

        let err = replay(&ctx, "app", &source, ReplayMode::Replace, None, Some(&job))
            .await
            .err()
            .unwrap();

        assert!(!err.touched);
        assert!(!job.touched.load(Ordering::Relaxed));
        assert!(job.aside.lock().unwrap().is_none());
        let (_, msg) = err_parts(err.response);
        assert!(msg.contains("NOT_IMPLEMENTED"), "{msg}");
        assert!(msg.contains("nothing was changed"), "{msg}");
        let q = queries(tmp.path());
        let rename = q.iter().position(|l| l == RENAME_ASIDE).unwrap();
        assert_eq!(q.len(), rename + 3, "{q:?}");
        assert!(
            q.iter()
                .skip(rename + 1)
                .all(|l| l.contains("system.databases")),
            "{q:?}"
        );
        assert!(
            q.iter()
                .all(|l| !l.starts_with("RESTORE") && !l.starts_with("DROP")),
            "{q:?}"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_leftover_old_copy_refuses_the_restore_before_any_change() {
        let tmp = tempfile::tempdir().unwrap();
        let both = format!(
            "echo 617070; echo {}",
            "app__yerd_old"
                .bytes()
                .map(|b| format!("{b:02X}"))
                .collect::<Vec<_>>()
                .concat()
        );
        let ctx = fake_clickhouse(tmp.path(), &both, "true", "true");
        let plan = safety_plan(tmp.path(), 10, None);
        let dir = plan.data.join("snapshots/clickhouse/app");
        let source = tmp.path().join("x.zip");
        native_archive(&source);

        let err = replay(&ctx, "app", &source, ReplayMode::Replace, Some(&plan), None)
            .await
            .err()
            .unwrap();

        assert!(!err.touched);
        let (code, msg) = err_parts(err.response);
        assert_eq!(code, ErrorCode::InvalidPath);
        assert!(msg.contains("\"app__yerd_old\" already exists"), "{msg}");
        let q = queries(tmp.path());
        assert_eq!(q.len(), 2, "{q:?}");
        assert!(q.iter().all(|l| l.contains("system.databases")), "{q:?}");
        assert!(!dir.exists() || snapshot_files(&dir).is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn native_safety_snapshot_is_a_zip_that_restore_snapshot_finds() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse(tmp.path(), EXISTS, "true", "true");
        let plan = safety_plan(tmp.path(), 10, None);

        let id = take_safety_snapshot(&ctx, "app", &plan, None)
            .await
            .unwrap();

        let dir = plan.data.join("snapshots/clickhouse/app");
        assert_eq!(
            snapshot_files(&dir),
            vec![snapshot::snapshot_file_name(&id, ArchiveKind::NativeZip)]
        );
        let listed = list_dir(&dir, ArchiveKind::NativeZip).await.unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].0.id, id);
        let source = dir.join(snapshot::snapshot_file_name(&id, ctx.engine.archive()));
        assert!(
            replay(&ctx, "app", &source, ReplayMode::Replace, None, None)
                .await
                .is_ok()
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn native_snapshot_job_finalises_the_zip_and_prunes_old_ones() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        state.config.lock().await.db_snapshot_keep = Some(2);
        let ctx = DbCtx {
            data: state.dirs.data.clone(),
            ..fake_clickhouse(tmp.path(), EXISTS, "true", "true")
        };
        let dir = prepare_snapshot_dirs(&ctx.data, "clickhouse", "app").unwrap();
        for i in 0..3 {
            let old = snapshot::snapshot_id(JAN_1_2000_MS + i * 60_000, None);
            native_archive(&dir.join(snapshot::snapshot_file_name(&old, ArchiveKind::NativeZip)));
        }
        std::fs::write(dir.join("stray.yerd-part.zip"), b"p").unwrap();
        let id = snapshot::snapshot_id(unix_now_ms(), None);
        let final_path = dir.join(snapshot::snapshot_file_name(&id, ArchiveKind::NativeZip));
        let guard = state.db_ops.try_acquire("clickhouse", "app").unwrap();

        let resp = create_native_snapshot(
            ctx,
            guard,
            "app",
            dir.clone(),
            id.clone(),
            final_path.clone(),
            state.clone(),
        )
        .await;
        let Response::JobStarted { job_id } = resp else {
            panic!("expected JobStarted, got {resp:?}");
        };
        let mut final_state = JobState::Running;
        for _ in 0..300 {
            if let Response::JobProgress { state: s, .. } = state.jobs.poll(&job_id, 0).await {
                final_state = s;
            }
            if final_state != JobState::Running {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert_eq!(final_state, JobState::Succeeded);

        let q = queries(tmp.path());
        assert_eq!(
            q,
            vec![format!(
                "BACKUP DATABASE `app` AS yerd_db TO File('{}')",
                crate::db_native::part_path(&dir, &id).display()
            )]
        );
        assert!(final_path.is_file());
        let listed: Vec<String> = list_dir(&dir, ArchiveKind::NativeZip)
            .await
            .unwrap()
            .into_iter()
            .map(|(e, _)| e.id)
            .collect();
        assert_eq!(listed.len(), 2, "{listed:?}");
        assert_eq!(listed[0], id);
        assert!(dir.join("stray.yerd-part.zip").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn native_backup_writes_only_the_final_file_and_restores_from_any_name() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse(tmp.path(), "exit 0", "true", "true");
        for name in ["x.zip", "x.bak"] {
            let target = tmp.path().join("out").join(name);
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();

            assert!(matches!(
                backup_native(&ctx, "app", &target).await,
                Response::Ok
            ));

            assert_eq!(file_names(target.parent().unwrap()), vec![name.to_owned()]);
            assert_eq!(&std::fs::read(&target).unwrap()[..4], b"PK\x03\x04");
            assert!(transfer_files(&ctx).is_empty());
            std::fs::remove_file(&target).ok();
        }
        let bak = tmp.path().join("y.bak");
        native_archive(&bak);
        assert!(replay(&ctx, "app", &bak, ReplayMode::Replace, None, None)
            .await
            .is_ok());
    }

    #[test]
    fn clickhouse_refusals_name_the_engine() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = DbCtx {
            engine: SqlEngine::ClickHouse,
            display_name: "ClickHouse".to_owned(),
            ..fake_ctx(tmp.path())
        };
        let (code, msg) = err_parts(refuse_reserved(&ctx, "app__yerd_old"));
        assert_eq!(code, ErrorCode::InvalidPath);
        assert!(
            msg.contains("\"app__yerd_old\"") && msg.contains("ClickHouse"),
            "{msg}"
        );
        let (code, msg) = err_parts(refuse_default(&ctx, "default"));
        assert_eq!(code, ErrorCode::InvalidPath);
        assert!(
            msg.contains("\"default\"") && msg.contains("ClickHouse"),
            "{msg}"
        );
        let (code, msg) = err_parts(dump_tool(&ctx).unwrap_err());
        assert_eq!(code, ErrorCode::InvalidPath);
        assert!(msg.contains(".zip"), "{msg}");
        assert!(database::is_protected_database(ctx.engine, "default"));
        assert!(!database::is_protected_database(
            SqlEngine::MySql,
            "default"
        ));
    }

    #[test]
    fn map_stderr_picks_the_clickhouse_exception_line() {
        let cases: &[(&str, ErrorCode, &str)] = &[
            (
                "Received exception from server (version 26.8.78):\nCode: 82. DB::Exception: Received from 127.0.0.1:9000. DB::Exception: Database app already exists. (DATABASE_ALREADY_EXISTS)\n(query: CREATE DATABASE `app`;)\n",
                ErrorCode::AlreadyExists,
                "Code: 82. DB::Exception: Received from 127.0.0.1:9000. DB::Exception: Database app already exists. (DATABASE_ALREADY_EXISTS)",
            ),
            (
                "Received exception from server (version 26.8.78):\nCode: 81. DB::Exception: Received from 127.0.0.1:9000. DB::Exception: Database app does not exist. (UNKNOWN_DATABASE)\n(query: DROP DATABASE `app` SYNC;)\n",
                ErrorCode::NotFound,
                "Code: 81. DB::Exception: Received from 127.0.0.1:9000. DB::Exception: Database app does not exist. (UNKNOWN_DATABASE)",
            ),
            (
                "Error on processing query: RESTORE DATABASE yerd_db AS `app` FROM File('/x.zip')\nCode: 598. DB::Exception: Backup File('/x.zip') not found. (BACKUP_NOT_FOUND)\n",
                ErrorCode::Internal,
                "Code: 598. DB::Exception: Backup File('/x.zip') not found. (BACKUP_NOT_FOUND)",
            ),
            (
                "Received exception from server (version 26.8.78):\nCode: 81. (UNKNOWN_DATABASE)\n",
                ErrorCode::NotFound,
                "Code: 81. (UNKNOWN_DATABASE)",
            ),
            (
                "ERROR 1007 (HY000): Can't create database 'app'; database exists\nCode: none here\n",
                ErrorCode::AlreadyExists,
                "ERROR 1007 (HY000): Can't create database 'app'; database exists",
            ),
        ];
        for (stderr, code, detail) in cases {
            let (got_code, msg) = err_parts(map_stderr(Language::En, stderr.as_bytes()));
            assert_eq!(msg, *detail);
            assert_eq!(got_code, *code, "{msg}");
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn native_restore_refuses_zips_that_are_not_yerd_backups_before_any_query() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse(tmp.path(), EXISTS, "true", "true");
        let plan = safety_plan(tmp.path(), 10, None);
        let unrelated = tmp.path().join("photos.zip");
        zip_with(&unrelated, &[("img/cat.jpg", "x"), ("readme.txt", "x")]);
        let other_db = tmp.path().join("other.zip");
        let shop_manifest = manifest_xml(&["metadata/shop.sql"]);
        zip_with(
            &other_db,
            &[(".backup", &shop_manifest), ("metadata/shop.sql", "x")],
        );
        let no_manifest = tmp.path().join("no-manifest.zip");
        zip_with(&no_manifest, &[("metadata/yerd_db.sql", "x")]);
        let junk_manifest = tmp.path().join("junk-manifest.zip");
        zip_with(
            &junk_manifest,
            &[(".backup", "junk"), ("metadata/yerd_db.sql", "x")],
        );
        let unlisted = tmp.path().join("unlisted.zip");
        let unlisted_manifest = manifest_xml(&["metadata/yerd_db/t.sql"]);
        zip_with(
            &unlisted,
            &[
                (".backup", &unlisted_manifest),
                ("metadata/yerd_db.sql", "x"),
            ],
        );
        let corrupt = tmp.path().join("corrupt.zip");
        std::fs::write(&corrupt, b"PK\x03\x04not really a zip").unwrap();

        for source in [
            &unrelated,
            &other_db,
            &no_manifest,
            &junk_manifest,
            &unlisted,
            &corrupt,
        ] {
            let err = replay(&ctx, "app", source, ReplayMode::Replace, Some(&plan), None)
                .await
                .err()
                .unwrap();
            assert!(!err.touched, "{}", source.display());
            let (code, msg) = err_parts(err.response);
            assert_eq!(code, ErrorCode::InvalidPath);
            assert!(msg.contains("is not a ClickHouse backup archive"), "{msg}");
        }
        assert!(queries(tmp.path()).is_empty());
        assert!(transfer_files(&ctx).is_empty());

        let valid = tmp.path().join("valid.zip");
        native_archive(&valid);
        replay(&ctx, "app", &valid, ReplayMode::Replace, None, None)
            .await
            .map_err(|e| e.response)
            .unwrap();
        assert_eq!(queries(tmp.path()).last().unwrap(), DROP_OLD);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn native_restore_through_a_symlink_names_the_allowed_path() {
        let tmp = tempfile::tempdir().unwrap();
        let ctx = fake_clickhouse(tmp.path(), "exit 0", "true", "true");
        let engine_dir = snapshot::engine_snapshot_dir(&ctx.data, "clickhouse");
        let app_dir = engine_dir.join("app");
        std::fs::create_dir_all(&app_dir).unwrap();
        let id = snapshot::snapshot_id(JAN_1_2000_MS, None);
        let name = snapshot::snapshot_file_name(&id, ArchiveKind::NativeZip);
        native_archive(&app_dir.join(&name));
        let link = tmp.path().join("linked");
        std::os::unix::fs::symlink(&app_dir, &link).unwrap();

        replay(
            &ctx,
            "app",
            &link.join(&name),
            ReplayMode::Replace,
            None,
            None,
        )
        .await
        .map_err(|e| e.response)
        .unwrap();

        let restore = restore_query(tmp.path());
        assert!(
            restore.starts_with(&format!(
                "RESTORE DATABASE yerd_db AS `app` FROM File('{}/.yerd-transfer-",
                engine_dir.display()
            )),
            "{restore}"
        );
        assert!(transfer_files(&ctx).is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_snapshot_deleted_mid_restore_still_restores() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let app_dir = snapshot::engine_snapshot_dir(&data, "clickhouse").join("app");
        std::fs::create_dir_all(&app_dir).unwrap();
        let id = snapshot::snapshot_id(JAN_1_2000_MS, None);
        let source = app_dir.join(snapshot::snapshot_file_name(&id, ArchiveKind::NativeZip));
        native_archive(&source);
        let delete_source = format!("{EXISTS}; rm -f '{}'", source.display());
        let restore_needs_file = r#"r=$(printf '%s' "$q" | sed -n "s/.*File('\([^']*\)').*/\1/p"); [ -f "$r" ] || { echo 'Code: 598. DB::Exception: Backup not found. (BACKUP_NOT_FOUND)' >&2; exit 1; }"#;
        let ctx = fake_clickhouse(tmp.path(), &delete_source, "true", restore_needs_file);
        let plan = safety_plan(tmp.path(), 10, None);

        replay(&ctx, "app", &source, ReplayMode::Replace, Some(&plan), None)
            .await
            .map_err(|e| e.response)
            .unwrap();

        assert!(!source.exists());
        let q = queries(tmp.path());
        assert!(q.iter().any(|l| l.starts_with("RESTORE")), "{q:?}");
        assert_eq!(q.last().unwrap(), DROP_OLD);
        assert!(transfer_files(&ctx).is_empty());
    }
}
