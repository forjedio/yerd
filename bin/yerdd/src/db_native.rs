//! `ClickHouse` backups and restores in the engine's own archive format.
//!
//! An engine whose [`ArchiveKind`] is `NativeZip` has no dump tool: its
//! snapshots and backups are written by `BACKUP DATABASE <db> AS yerd_db TO
//! File(...)` and read back by `RESTORE DATABASE yerd_db AS <target> FROM
//! File(...)`, run through the bundled client like every other statement. A
//! restore first renames an existing target aside and renames it back if the
//! server refuses the archive. The server only reads and writes
//! archives under its allowed backups path, the engine's snapshot directory,
//! so a user file is first copied there as a transfer file that is removed
//! again on every exit path.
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
    check_replay_target, database_exists, internal, invalid_path, mark_touched, run_client_with,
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

/// Sequence for unique `RESTORE` query ids.
static RESTORE_SEQ: AtomicU64 = AtomicU64::new(0);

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
/// beside it; anything else is copied there. Those checks are cheap early
/// refusals; the server's own checks are the real gate.
///
/// When `db` exists and [`database::replaced_aside_name`] is already taken
/// (a leftover of an earlier restore), the restore is refused before anything
/// runs, the safety snapshot included. Otherwise an existing `db` is saved as a
/// safety snapshot when `safety` asks for one, then renamed aside (the job
/// marks itself touched and remembers the name before the rename starts, so
/// a cancel from then on can say where the data may be) and the archive
/// restored as `db` under its own query id. The restore is not done into a
/// scratch name and renamed, because `RESTORE ... AS` rewrites view queries to
/// the name it restores under and a rename does not rewrite them back.
///
/// On success the moved-aside copy is dropped; if that drop fails the job log
/// says so (a job-less restore, `yerd db restore`, only logs it in the daemon
/// log) and the copy stays listed. On failure the restore query is killed
/// (the server may still be running it after the client gave up), the partial
/// `db` is dropped (unless the server says `db` already exists, which means
/// someone else created it first; a `db` another client creates between the
/// failed restore and this drop is not told apart) and the moved-aside copy is renamed back, so a
/// refused archive changes nothing; only a failed rename back leaves the
/// previous data under the moved-aside name.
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
    let restore_sql = database::native_restore_sql(db, staged.path())
        .ok_or_else(|| not_archive(ctx, staged.path()))?;

    if let Some(job) = job {
        job.phase("Preparing").await;
    }
    let exists = check_replay_target(ctx, db, mode).await?;
    let aside = database::replaced_aside_name(db);
    if exists
        && database_exists(ctx, &aside)
            .await
            .map_err(ReplayError::before)?
    {
        return Err(ReplayError::before(invalid_path(tr!(
            lang,
            "daemon-db-restore-old-exists",
            name = format!("{aside:?}")
        ))));
    }
    let saved = match safety {
        Some(plan) if exists => Some(
            take_safety_snapshot(ctx, db, plan, job)
                .await
                .map_err(|r| ReplayError::before(crate::db_admin::safety_failed(lang, db, r)))?,
        ),
        _ => None,
    };
    if let Some(job) = job {
        job.phase("Restoring").await;
    }
    mark_touched(job);
    if exists {
        if let Some(job) = job {
            job.remember_aside(&aside);
        }
        move_aside(ctx, db, &aside, job)
            .await
            .map_err(|e| e.with_saved(lang, saved.as_deref()))?;
    }
    let query_id = format!(
        "yerd-restore-{}-{}",
        std::process::id(),
        RESTORE_SEQ.fetch_add(1, Ordering::Relaxed)
    );
    let query_id_arg = format!("--query_id={query_id}");
    let restored = run_client_with(
        ctx,
        &[RECEIVE_TIMEOUT_ARG, query_id_arg.as_str()],
        &restore_sql,
    )
    .await;
    drop(staged);
    match restored {
        Ok(_) => {
            if exists && !drop_best_effort(ctx, &aside).await {
                if let Some(job) = job {
                    job.warn(tr!(
                        lang,
                        "daemon-db-restore-old-drop-failed",
                        name = format!("{aside:?}")
                    ));
                }
            }
            Ok(())
        }
        Err(e) => match roll_back(ctx, db, &query_id, exists.then_some(aside.as_str()), e).await {
            RollBack::Restored(response) => Err(ReplayError::before(response)),
            RollBack::Stranded(response) => {
                Err(ReplayError::after(response).with_saved(lang, saved.as_deref()))
            }
        },
    }
}

/// Rename the existing `db` to `aside`. `ClickHouse` can apply the rename and
/// still return an error, so after one the names are checked: only data still
/// under `db` counts as nothing changed, and only then is the job's aside name
/// and touched mark cleared.
async fn move_aside(
    ctx: &DbCtx,
    db: &str,
    aside: &str,
    job: Option<&JobCtx>,
) -> Result<(), ReplayError> {
    let Err(e) = run_client_with(ctx, &[], &database::rename_database_sql(db, aside)).await else {
        return Ok(());
    };
    Err(match moved_after_error(ctx, db, aside).await {
        Moved::No => {
            if let Some(job) = job {
                job.forget_aside();
            }
            ReplayError::before(append(
                e,
                &tr!(
                    ctx.lang,
                    "daemon-db-restore-move-aside-failed",
                    name = format!("{db:?}")
                ),
            ))
        }
        Moved::Yes => ReplayError::after(append(
            e,
            &tr!(
                ctx.lang,
                "daemon-db-restore-moved-despite-error",
                name = format!("{aside:?}")
            ),
        )),
        Moved::Unknown => ReplayError::after(append(
            e,
            &tr!(
                ctx.lang,
                "daemon-db-restore-move-aside-unknown",
                db = format!("{db:?}"),
                name = format!("{aside:?}")
            ),
        )),
    })
}

/// Where the data is after `RENAME db TO aside` returned an error, which
/// `ClickHouse` can do after applying the rename.
enum Moved {
    /// Still under `db`: nothing changed.
    No,
    /// Under `aside`.
    Yes,
    /// Neither name could be confirmed.
    Unknown,
}

async fn moved_after_error(ctx: &DbCtx, db: &str, aside: &str) -> Moved {
    let at_db = database_exists(ctx, db).await.ok();
    let at_aside = database_exists(ctx, aside).await.ok();
    match (at_db, at_aside) {
        (Some(true), Some(false)) => Moved::No,
        (Some(false), Some(true)) => Moved::Yes,
        _ => Moved::Unknown,
    }
}

/// How [`roll_back`] left things.
enum RollBack {
    /// The previous state is back; carries the restore error.
    Restored(Response),
    /// The partial copy could not be dropped or the moved-aside copy could
    /// not be renamed back; carries the restore error saying which.
    Stranded(Response),
}

/// Undo a failed restore into `db`: stop the `RESTORE` started as `query_id`
/// in case the server is still running it after the client gave up, drop
/// whatever it left, then rename the moved-aside copy back. A
/// `DATABASE_ALREADY_EXISTS` refusal means someone else created `db` (the
/// restore runs with `create_database='create'`), so `db` is left alone and
/// the moved-aside copy stays where it is. Any other `db` present was created
/// by this restore.
async fn roll_back(
    ctx: &DbCtx,
    db: &str,
    query_id: &str,
    aside: Option<&str>,
    err: Response,
) -> RollBack {
    if let Err(e) = run_client_with(ctx, &[], &database::kill_query_sql(query_id)).await {
        tracing::warn!(query_id, response = ?e, "couldn't stop a failed restore's query");
    }
    let someone_elses = already_exists(&err);
    let mut err = err;
    let mut stranded = false;
    if !someone_elses && !drop_best_effort(ctx, db).await {
        err = append(
            err,
            &tr!(
                ctx.lang,
                "daemon-db-restore-partial-drop-failed",
                name = format!("{db:?}")
            ),
        );
        stranded = true;
    }
    if let Some(aside) = aside {
        let back = if someone_elses {
            false
        } else {
            match run_client_with(ctx, &[], &database::rename_database_sql(aside, db)).await {
                Ok(_) => true,
                Err(e) => {
                    tracing::warn!(database = db, response = ?e, "couldn't rename a moved-aside database back after a failed restore");
                    false
                }
            }
        };
        if !back {
            err = append(
                err,
                &tr!(
                    ctx.lang,
                    "daemon-db-restore-rollback-failed",
                    name = format!("{aside:?}")
                ),
            );
            stranded = true;
        }
    }
    if stranded {
        RollBack::Stranded(err)
    } else {
        RollBack::Restored(err)
    }
}

/// Whether `err` is the server's `DATABASE_ALREADY_EXISTS` (code 82).
fn already_exists(err: &Response) -> bool {
    matches!(err, Response::Error { message, .. }
        if message.contains("DATABASE_ALREADY_EXISTS") || message.contains("Code: 82."))
}

/// Drop `name` if it exists. A failure is logged and reported as `false`.
async fn drop_best_effort(ctx: &DbCtx, name: &str) -> bool {
    match run_client_with(ctx, &[], &database::drop_if_exists_sql(ctx.engine, name)).await {
        Ok(_) => true,
        Err(e) => {
            tracing::warn!(database = name, response = ?e, "couldn't drop a database after a restore");
            false
        }
    }
}

/// `response`'s message with `line` added below it.
fn append(response: Response, line: &str) -> Response {
    match response {
        Response::Error { code, message } => Response::Error {
            code,
            message: format!("{message}\n{line}"),
        },
        other => other,
    }
}

/// Why a source failed [`check_archive`].
enum ArchiveCheck {
    Unreadable(std::io::Error),
    NotYerdBackup,
}

/// Refuse a source that is not a zip holding the `yerd_db` metadata entry and
/// a `.backup` manifest that parses and lists it. Runs on a blocking thread.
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
    let mut archive = zip::ZipArchive::new(file).map_err(|_| ArchiveCheck::NotYerdBackup)?;
    if archive.index_for_name(&archive_db_entry()).is_none() {
        return Err(ArchiveCheck::NotYerdBackup);
    }
    let manifest = archive
        .by_name(BACKUP_MANIFEST)
        .map_err(|_| ArchiveCheck::NotYerdBackup)?;
    if manifest.size() > MANIFEST_MAX_BYTES {
        return Err(ArchiveCheck::NotYerdBackup);
    }
    let capped = std::io::BufReader::new(manifest.take(MANIFEST_MAX_BYTES));
    if manifest_lists_db(capped) {
        Ok(())
    } else {
        Err(ArchiveCheck::NotYerdBackup)
    }
}

/// The largest `.backup` manifest read; a bigger one is refused.
const MANIFEST_MAX_BYTES: u64 = 64 * 1024 * 1024;

/// The deepest element nesting accepted in a manifest.
const MANIFEST_MAX_DEPTH: usize = 32;

/// Whether `reader` streams a `ClickHouse` backup manifest: a `<config>` root
/// with a `<version>` child and a `<contents><file><name>` equal to the
/// `yerd_db` metadata entry. Malformed XML is `false`.
fn manifest_lists_db(reader: impl std::io::BufRead) -> bool {
    use quick_xml::events::Event;
    let mut xml = quick_xml::Reader::from_reader(reader);
    let mut buf = Vec::new();
    let mut scan = ManifestScan::default();
    loop {
        let ok = match xml.read_event_into(&mut buf) {
            Err(_) => false,
            Ok(Event::Eof) => break,
            Ok(Event::Start(e)) => scan.open(e.name().as_ref()),
            Ok(Event::Empty(e)) => scan.open(e.name().as_ref()) && scan.close(),
            Ok(Event::End(_)) => scan.close(),
            Ok(Event::Text(t)) => scan.text(&t),
            Ok(Event::CData(t)) => scan.text(&t),
            Ok(Event::GeneralRef(_)) => scan.text(b"&"),
            Ok(Event::Comment(_) | Event::Decl(_) | Event::PI(_) | Event::DocType(_)) => true,
        };
        if !ok {
            return false;
        }
        buf.clear();
    }
    scan.root == Root::Closed && scan.has_version && scan.lists_db
}

/// How far a [`manifest_lists_db`] scan is through the root element.
#[derive(Default, PartialEq, Eq)]
enum Root {
    #[default]
    Unseen,
    Open,
    Closed,
}

/// Where a [`manifest_lists_db`] scan is and what it has seen.
#[derive(Default)]
struct ManifestScan {
    path: Vec<Vec<u8>>,
    name: Option<Vec<u8>>,
    root: Root,
    has_version: bool,
    lists_db: bool,
}

impl ManifestScan {
    fn at(&self, want: &[&[u8]]) -> bool {
        self.path.len() == want.len() && self.path.iter().zip(want).all(|(a, b)| a == b)
    }

    fn open(&mut self, tag: &[u8]) -> bool {
        if self.path.is_empty() {
            if self.root != Root::Unseen || tag != b"config" {
                return false;
            }
            self.root = Root::Open;
        }
        if self.path.len() >= MANIFEST_MAX_DEPTH {
            return false;
        }
        if self.at(&[b"config"]) && tag == b"version" {
            self.has_version = true;
        }
        if self.at(&[b"config", b"contents", b"file"]) && tag == b"name" {
            self.name = Some(Vec::new());
        }
        self.path.push(tag.to_vec());
        true
    }

    fn close(&mut self) -> bool {
        if self.at(&[b"config", b"contents", b"file", b"name"]) {
            if let Some(name) = self.name.take() {
                if name == archive_db_entry().as_bytes() {
                    self.lists_db = true;
                }
            }
        }
        if self.path.pop().is_none() {
            return false;
        }
        if self.path.is_empty() {
            self.root = Root::Closed;
        }
        true
    }

    fn text(&mut self, bytes: &[u8]) -> bool {
        if let Some(name) = self.name.as_mut() {
            name.extend_from_slice(bytes);
        }
        true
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const ENTRY: &str = "<file><name>metadata/yerd_db.sql</name><size>83</size></file>";

    fn manifest(contents: &str) -> String {
        format!(
            "<config><version>1</version><deduplicate_files>1</deduplicate_files><contents>{contents}</contents></config>"
        )
    }

    #[test]
    fn manifests_must_list_the_yerd_db_metadata_entry() {
        let other = "<file><name>metadata/shop.sql</name><size>1</size></file>";
        let cases: Vec<(String, bool)> = vec![
            (manifest(ENTRY), true),
            (format!("<?xml version=\"1.0\"?>\n{}", manifest(&format!("{other}{ENTRY}"))), true),
            (manifest(other), false),
            (manifest(""), false),
            (
                format!("<config><contents>{ENTRY}</contents></config>"),
                false,
            ),
            (format!("<backup><version>1</version><contents>{ENTRY}</contents></backup>"), false),
            (format!("<config><version>1</version>{ENTRY}</config>"), false),
            (
                manifest("<file><name>metadata/yerd_db.sql.bak</name></file>"),
                false,
            ),
            (
                manifest("<file><name>metadata/yerd&amp;db.sql</name></file>"),
                false,
            ),
            (format!("{}<config/>", manifest(ENTRY)), false),
            (manifest(ENTRY).replace("</config>", ""), false),
            ("not xml at all".to_owned(), false),
            ("<config><version>1</version><contents><file><name>metadata/yerd_db.sql</nam></file></contents></config>".to_owned(), false),
            (String::new(), false),
        ];
        for (xml, want) in cases {
            assert_eq!(manifest_lists_db(xml.as_bytes()), want, "{xml}");
        }
    }
}
