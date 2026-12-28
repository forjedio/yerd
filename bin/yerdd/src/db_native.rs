//! `ClickHouse` backups and restores in the engine's own archive format.
//!
//! An engine whose [`ArchiveKind`] is `NativeZip` has no dump tool: its
//! snapshots and backups are written by `BACKUP DATABASE <db> AS yerd_db TO
//! File(...)` and read back by `RESTORE DATABASE yerd_db AS <target> FROM
//! File(...)`, run through the bundled client like every other statement. The
//! server only reads and writes archives under its allowed backups path, the
//! engine's snapshot directory, so a user file is first copied there as a
//! transfer file that is removed again on every exit path.
//!
//! [`crate::db_admin`] keeps the entry points, locks, jobs, safety snapshot
//! and prune rules, and branches into this module only where archive bytes are
//! produced or consumed.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use yerd_i18n::tr;
use yerd_ipc::Response;
use yerd_services::database;
use yerd_services::snapshot::{self, ArchiveKind};

use crate::db_admin::{
    check_replay_target, internal, invalid_path, mark_touched, run_client_with,
    take_safety_snapshot, DbCtx, JobCtx, ReplayError, ReplayMode, SafetyPlan,
};

/// Lets a long `BACKUP` or `RESTORE` outlast the client's default receive
/// timeout, which would otherwise cut it off.
pub(crate) const RECEIVE_TIMEOUT_ARG: &str = "--receive_timeout=3600";

/// The first bytes of every zip archive.
const ZIP_MAGIC: &[u8; 4] = b"PK\x03\x04";

/// The manifest every `ClickHouse` backup archive carries at its root.
const BACKUP_MANIFEST: &str = ".backup";

/// The entry `BACKUP DATABASE <db> AS yerd_db` always writes beside
/// [`BACKUP_MANIFEST`]: the database's own `CREATE` statement, stored under the
/// renamed database.
fn archive_db_entry() -> String {
    format!("metadata/{}.sql", database::NATIVE_ARCHIVE_DB)
}

/// Sequence for unique transfer file names.
static TRANSFER_SEQ: AtomicU64 = AtomicU64::new(0);

/// The part name a native archive is written to before it gets its final
/// name: `<id>.yerd-part.zip`, since the server picks the archive format from
/// the `.zip` suffix.
pub(crate) fn part_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.yerd-part{}", ArchiveKind::NativeZip.ext()))
}

/// Write `db` as a native archive at `target`, which must not exist yet (the
/// server creates it and refuses an existing file).
pub(crate) async fn backup_to(ctx: &DbCtx, db: &str, target: &Path) -> Result<(), Response> {
    let sql = database::native_backup_sql(db, target).ok_or_else(|| non_utf8(ctx, target))?;
    run_client_with(ctx, &[RECEIVE_TIMEOUT_ARG], &sql)
        .await
        .map(drop)
}

/// A file under the engine's snapshot directory that is removed, with any
/// `.lock` the server left beside it, when dropped.
pub(crate) struct StagedFile {
    path: PathBuf,
}

impl StagedFile {
    /// Where the file is.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for StagedFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
        let mut lock = self.path.clone().into_os_string();
        lock.push(".lock");
        let _ = std::fs::remove_file(PathBuf::from(lock));
    }
}

/// Reserve a transfer file name under the engine's snapshot directory, creating
/// `snapshots/` and the engine directory (private) when missing. Nothing is
/// written to the name.
pub(crate) fn new_transfer(ctx: &DbCtx) -> Result<StagedFile, Response> {
    let root = ctx.data.join("snapshots");
    let engine_dir = snapshot::engine_snapshot_dir(&ctx.data, &ctx.service_id);
    for dir in [&root, &engine_dir] {
        crate::secure_fs::create_private_dir(dir).map_err(|e| {
            internal(tr!(
                ctx.lang,
                "daemon-db-snapshot-dir-failed",
                path = dir.display().to_string(),
                error = e.to_string()
            ))
        })?;
    }
    let seq = TRANSFER_SEQ.fetch_add(1, Ordering::Relaxed);
    Ok(StagedFile {
        path: engine_dir.join(format!(
            ".yerd-transfer-{}-{seq}{}",
            std::process::id(),
            ArchiveKind::NativeZip.ext()
        )),
    })
}

/// Pin a source already under the engine's snapshot directory to a private
/// transfer name there, so deleting the snapshot mid-restore cannot take the
/// archive away after the drop. A hard link when possible, else a copy.
pub(crate) async fn pin_in_allowed(ctx: &DbCtx, source: &Path) -> Result<StagedFile, Response> {
    let staged = new_transfer(ctx)?;
    if tokio::fs::hard_link(source, staged.path()).await.is_ok() {
        return Ok(staged);
    }
    tokio::fs::copy(source, staged.path()).await.map_err(|e| {
        internal(tr!(
            ctx.lang,
            "daemon-db-write-failed",
            path = staged.path().display().to_string(),
            error = e.to_string()
        ))
    })?;
    Ok(staged)
}

/// Copy a user file into the engine's snapshot directory, where the server is
/// allowed to read it.
pub(crate) async fn stage_into_allowed(ctx: &DbCtx, source: &Path) -> Result<StagedFile, Response> {
    let staged = new_transfer(ctx)?;
    tokio::fs::copy(source, staged.path()).await.map_err(|e| {
        internal(tr!(
            ctx.lang,
            "daemon-db-write-failed",
            path = staged.path().display().to_string(),
            error = e.to_string()
        ))
    })?;
    Ok(staged)
}

/// Restore the native archive `source` into `db`, replacing it.
///
/// Only `Replace` is supported: an archive restores a whole database, so
/// replaying into an existing one is refused. The source must be a readable
/// zip holding the `.backup` manifest and the `yerd_db` metadata entry every
/// Yerd backup writes, and a source inside the engine's snapshot directory must
/// also be named `*.zip`. That source is pinned to a private transfer name
/// beside it; anything else is copied there. All of that happens before
/// anything is touched, so an archive the server could not restore, or a
/// snapshot deleted mid-restore, never costs the database it would replace. An existing database is then saved as a safety
/// snapshot when `safety` asks for one, dropped, and restored from the
/// archive.
pub(crate) async fn replay_native(
    ctx: &DbCtx,
    db: &str,
    source: &Path,
    mode: ReplayMode,
    safety: Option<&SafetyPlan>,
    job: Option<&JobCtx>,
) -> Result<(), ReplayError> {
    let lang = ctx.lang;
    if mode != ReplayMode::Replace {
        return Err(ReplayError::before(invalid_path(tr!(
            lang,
            "daemon-db-native-restore-replaces",
            service = ctx.display_name.as_str()
        ))));
    }
    check_archive(ctx, source).await?;
    let inside = path_inside_snapshots(ctx, source).await;
    if let Some(path) = &inside {
        if !path
            .to_str()
            .is_some_and(|s| s.ends_with(ArchiveKind::NativeZip.ext()))
        {
            return Err(not_archive(ctx, source));
        }
    }
    let staged = match &inside {
        Some(path) => pin_in_allowed(ctx, path).await,
        None => stage_into_allowed(ctx, source).await,
    }
    .map_err(ReplayError::before)?;
    let archive = staged.path();

    if let Some(job) = job {
        job.phase("Preparing").await;
    }
    let exists = check_replay_target(ctx, db, mode).await?;
    let saved = match safety {
        Some(plan) if exists => Some(
            take_safety_snapshot(ctx, db, plan, job)
                .await
                .map_err(|r| ReplayError::before(crate::db_admin::safety_failed(lang, db, r)))?,
        ),
        _ => None,
    };
    let restore_sql =
        database::native_restore_sql(db, archive).ok_or_else(|| not_archive(ctx, archive));
    let applied = async {
        let restore_sql = restore_sql?;
        if let Some(job) = job {
            job.phase("Restoring").await;
        }
        mark_touched(job);
        run_client_with(ctx, &[], &database::drop_if_exists_sql(ctx.engine, db))
            .await
            .map_err(ReplayError::after)?;
        run_client_with(ctx, &[RECEIVE_TIMEOUT_ARG], &restore_sql)
            .await
            .map(drop)
            .map_err(ReplayError::after)
    }
    .await;
    drop(staged);
    applied.map_err(|e| e.with_saved(lang, saved.as_deref()))
}

/// Why a source failed [`check_archive`].
enum ArchiveCheck {
    Unreadable(std::io::Error),
    NotYerdBackup,
}

/// Refuse a source that is not a zip whose central directory lists both the
/// `.backup` manifest and the `yerd_db` metadata entry. Only entry names are
/// read, on a blocking thread.
async fn check_archive(ctx: &DbCtx, source: &Path) -> Result<(), ReplayError> {
    let path = source.to_path_buf();
    let checked = tokio::task::spawn_blocking(move || inspect_archive(&path)).await;
    match checked {
        Ok(Ok(())) => Ok(()),
        Ok(Err(ArchiveCheck::Unreadable(e))) => Err(ReplayError::before(invalid_path(tr!(
            ctx.lang,
            "daemon-db-open-failed",
            path = source.display().to_string(),
            error = e.to_string()
        )))),
        Ok(Err(ArchiveCheck::NotYerdBackup)) => Err(not_archive(ctx, source)),
        Err(e) => Err(ReplayError::before(internal(e.to_string()))),
    }
}

fn inspect_archive(path: &Path) -> Result<(), ArchiveCheck> {
    use std::io::Read as _;
    let mut file = std::fs::File::open(path).map_err(ArchiveCheck::Unreadable)?;
    let mut head = [0_u8; 4];
    file.read_exact(&mut head)
        .map_err(|_| ArchiveCheck::NotYerdBackup)?;
    if &head != ZIP_MAGIC {
        return Err(ArchiveCheck::NotYerdBackup);
    }
    let archive = zip::ZipArchive::new(file).map_err(|_| ArchiveCheck::NotYerdBackup)?;
    if archive.index_for_name(BACKUP_MANIFEST).is_some()
        && archive.index_for_name(&archive_db_entry()).is_some()
    {
        Ok(())
    } else {
        Err(ArchiveCheck::NotYerdBackup)
    }
}

/// `source` as a path below the rendered engine snapshot directory when it
/// resolves to a file there, else `None`.
///
/// The server checks `backups.allowed_path` lexically, so the result is the
/// rendered (not canonical) engine directory joined with the file's path
/// below the canonical one: a source reached through a symlink still names a
/// path inside the allowed directory.
async fn path_inside_snapshots(ctx: &DbCtx, source: &Path) -> Option<PathBuf> {
    let engine_dir = snapshot::engine_snapshot_dir(&ctx.data, &ctx.service_id);
    let (Ok(dir), Ok(file)) = (
        tokio::fs::canonicalize(&engine_dir).await,
        tokio::fs::canonicalize(source).await,
    ) else {
        return None;
    };
    file.strip_prefix(&dir)
        .ok()
        .map(|rest| engine_dir.join(rest))
}

fn not_archive(ctx: &DbCtx, path: &Path) -> ReplayError {
    ReplayError::before(invalid_path(tr!(
        ctx.lang,
        "daemon-db-source-not-archive",
        path = path.display().to_string(),
        service = ctx.display_name.as_str()
    )))
}

fn non_utf8(ctx: &DbCtx, path: &Path) -> Response {
    invalid_path(tr!(
        ctx.lang,
        "daemon-db-path-not-utf8",
        path = path.display().to_string()
    ))
}
