//! Pure naming, path and retention logic for database snapshots.
//!
//! A snapshot is one archive stored at
//! `<data>/snapshots/<service id>/<db segment>/<id><ext>` (see
//! [`db_dir_segment`]): a gzip SQL dump (`.sql.gz`) for the SQL engines with a
//! dump tool, or a `ClickHouse` native backup (`.zip`), as [`ArchiveKind`]
//! says. The id is a fixed-width UTC stamp with
//! milliseconds, `YYYYMMDDTHHMMSSmmmZ`, optionally followed by `-<name>`. The file name is
//! the only metadata: there is no index or sidecar. Because the stamp has a fixed
//! width and sorts lexically in time order, a `-` inside a name is unambiguous.
//!
//! No I/O: the daemon reads the clock and the directory and passes the values in.

use std::fmt;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// The archive format an engine's snapshots and backups use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    /// A gzip-compressed SQL dump from the engine's dump tool.
    SqlDump,
    /// A `ClickHouse` native `BACKUP ... TO File(...)` zip archive.
    NativeZip,
}

impl ArchiveKind {
    /// File extension of a finished snapshot of this kind.
    #[must_use]
    pub const fn ext(self) -> &'static str {
        match self {
            Self::SqlDump => ".sql.gz",
            Self::NativeZip => ".zip",
        }
    }
}

const STAMP_LEN: usize = 19;
const MAX_NAME_LEN: usize = 64;
const SECS_PER_DAY: u64 = 86_400;
const MS_PER_SEC: u64 = 1000;

/// Why a snapshot name, id or database path segment was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapshotError {
    /// The snapshot name was empty.
    NameEmpty,
    /// The snapshot name exceeded 64 characters.
    NameTooLong,
    /// The snapshot name did not start with an ASCII letter or digit.
    NameBadStart,
    /// The snapshot name contained a character outside `[A-Za-z0-9_-]`.
    NameBadChar(char),
    /// The database name cannot be used as a single directory name.
    DbNotPathSafe,
    /// The snapshot id is not a stamp optionally followed by `-<name>`.
    InvalidId,
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NameEmpty => f.write_str("snapshot name must not be empty"),
            Self::NameTooLong => f.write_str("snapshot name must be 64 characters or fewer"),
            Self::NameBadStart => f.write_str("snapshot name must start with a letter or digit"),
            Self::NameBadChar(c) => write!(
                f,
                "snapshot name contains an invalid character {c:?}; use only letters, digits, '-' and '_'"
            ),
            Self::DbNotPathSafe => {
                f.write_str("database name cannot be used as a snapshot directory")
            }
            Self::InvalidId => f.write_str("not a valid snapshot id"),
        }
    }
}

impl std::error::Error for SnapshotError {}

/// One snapshot, as described by its file name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotEntry {
    /// The id: the file name without its [`ArchiveKind::ext`].
    pub id: String,
    /// The user-given name, when there is one.
    pub name: Option<String>,
    /// Creation time, seconds since the Unix epoch (UTC). The id's stamp also
    /// carries milliseconds.
    pub created_at: u64,
}

/// Validate a user-given snapshot name: 1-64 characters of `[A-Za-z0-9_-]`,
/// starting with a letter or digit. The rule keeps names path-safe.
pub fn validate_snapshot_name(name: &str) -> Result<(), SnapshotError> {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err(SnapshotError::NameEmpty);
    };
    if name.len() > MAX_NAME_LEN {
        return Err(SnapshotError::NameTooLong);
    }
    if !first.is_ascii_alphanumeric() {
        return Err(SnapshotError::NameBadStart);
    }
    match chars.find(|c| !(c.is_ascii_alphanumeric() || *c == '_' || *c == '-')) {
        Some(c) => Err(SnapshotError::NameBadChar(c)),
        None => Ok(()),
    }
}

/// The longest directory name the supported filesystems accept, in bytes.
const MAX_SEGMENT_LEN: usize = 255;

/// The directory name for an existing database's snapshots.
///
/// Existing names are engine-permissive and the snapshot root may sit on a
/// case- or normalisation-insensitive filesystem (APFS, HFS+), where `App` and
/// `app` would share a directory. So a name made only of `[a-z0-9_]` is used as
/// is, and any other name becomes `x-` followed by the lowercase hex of its UTF-8
/// bytes. When that would exceed 255 bytes, the name becomes `h-` followed by the
/// lowercase hex SHA-256 of its UTF-8 bytes. `-` is outside the plain set and the
/// prefixes differ, so the forms never collide, and none can traverse or break
/// the path. An empty name is refused.
pub fn db_dir_segment(db: &str) -> Result<String, SnapshotError> {
    if db.is_empty() {
        return Err(SnapshotError::DbNotPathSafe);
    }
    let plain = db
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if plain && db.len() <= MAX_SEGMENT_LEN {
        return Ok(db.to_owned());
    }
    let hexed = format!("x-{}", hex::encode(db.as_bytes()));
    if hexed.len() <= MAX_SEGMENT_LEN {
        return Ok(hexed);
    }
    Ok(format!("h-{}", hex::encode(Sha256::digest(db.as_bytes()))))
}

/// The directory holding all of an engine's snapshots:
/// `<data>/snapshots/<service_id>`.
#[must_use]
pub fn engine_snapshot_dir(data: &Path, service_id: &str) -> PathBuf {
    data.join("snapshots").join(service_id)
}

/// The directory holding `db`'s snapshots:
/// `<data>/snapshots/<service_id>/<segment>`, where the segment comes from
/// [`db_dir_segment`].
pub fn snapshot_dir(data: &Path, service_id: &str, db: &str) -> Result<PathBuf, SnapshotError> {
    let segment = db_dir_segment(db)?;
    Ok(engine_snapshot_dir(data, service_id).join(segment))
}

/// `unix_secs` as `YYYY-MM-DD HH:MM:SS` in UTC.
#[must_use]
pub fn format_utc_display(unix_secs: u64) -> String {
    let (y, mo, d, h, mi, s) = civil_parts(unix_secs);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

/// `unix_ms` (milliseconds since the Unix epoch) as the fixed-width id stamp
/// `YYYYMMDDTHHMMSSmmmZ` in UTC.
#[must_use]
pub fn format_stamp(unix_ms: u64) -> String {
    let (y, mo, d, h, mi, s) = civil_parts(unix_ms / MS_PER_SEC);
    let ms = unix_ms % MS_PER_SEC;
    format!("{y:04}{mo:02}{d:02}T{h:02}{mi:02}{s:02}{ms:03}Z")
}

/// The id for a snapshot taken at `unix_ms` (milliseconds since the Unix
/// epoch), with an optional name.
#[must_use]
pub fn snapshot_id(unix_ms: u64, name: Option<&str>) -> String {
    let stamp = format_stamp(unix_ms);
    match name {
        Some(name) => format!("{stamp}-{name}"),
        None => stamp,
    }
}

/// The file name for a snapshot id of the given kind.
#[must_use]
pub fn snapshot_file_name(id: &str, kind: ArchiveKind) -> String {
    format!("{id}{}", kind.ext())
}

/// Parse a directory entry's file name as a finished snapshot of `kind`.
/// `None` for anything else, including part files, the other kind's archives
/// and stray files.
#[must_use]
pub fn parse_snapshot_file(file_name: &str, kind: ArchiveKind) -> Option<SnapshotEntry> {
    let id = file_name.strip_suffix(kind.ext())?;
    parse_snapshot_id(id).ok()
}

/// Whether a file in a snapshot directory is something an interrupted job left
/// behind: a SQL part file (`*.sql.gz.yerd-part`), a native part archive
/// (`*.yerd-part.zip`), a user file staged for a native restore or backup
/// (`.yerd-transfer-*.zip`), or the `.lock` file `ClickHouse` keeps beside an
/// archive it is writing.
#[must_use]
pub fn is_leftover(file_name: &str) -> bool {
    if file_name.ends_with(".sql.gz.yerd-part") {
        return true;
    }
    let name = file_name.strip_suffix(".lock").unwrap_or(file_name);
    name.ends_with(".yerd-part.zip")
        || name
            .strip_prefix(".yerd-transfer-")
            .and_then(|rest| rest.strip_suffix(".zip"))
            .is_some()
}

/// Validate a user-supplied snapshot id with the same rules as a file name.
/// Only a stamp and an optional valid name can pass, so an id can never
/// traverse out of the snapshot directory.
pub fn parse_snapshot_id(id: &str) -> Result<SnapshotEntry, SnapshotError> {
    let stamp = id.get(..STAMP_LEN).ok_or(SnapshotError::InvalidId)?;
    let rest = id.get(STAMP_LEN..).ok_or(SnapshotError::InvalidId)?;
    let created_at = parse_stamp(stamp).ok_or(SnapshotError::InvalidId)? / MS_PER_SEC;
    let name = if rest.is_empty() {
        None
    } else {
        let name = rest.strip_prefix('-').ok_or(SnapshotError::InvalidId)?;
        validate_snapshot_name(name).map_err(|_| SnapshotError::InvalidId)?;
        Some(name.to_owned())
    };
    Ok(SnapshotEntry {
        id: id.to_owned(),
        name,
        created_at,
    })
}

/// Order entries newest first, breaking ties by id descending. Ids start with
/// the millisecond stamp, so entries within the same second still order by time.
pub fn sort_newest_first(entries: &mut [SnapshotEntry]) {
    entries.sort_by(|a, b| {
        b.created_at
            .cmp(&a.created_at)
            .then_with(|| b.id.cmp(&a.id))
    });
}

/// The ids of unnamed snapshots beyond the `keep` newest. Named snapshots are
/// never returned, and neither is any id in `protect` (the snapshot just taken,
/// or a restore's safety snapshot and source), even when a clock moved backwards
/// or age makes it sort oldest. A protected snapshot still counts toward `keep`.
#[must_use]
pub fn prune_victims(entries: &[SnapshotEntry], keep: usize, protect: &[&str]) -> Vec<String> {
    let mut unnamed: Vec<SnapshotEntry> = entries
        .iter()
        .filter(|e| e.name.is_none())
        .cloned()
        .collect();
    sort_newest_first(&mut unnamed);
    unnamed
        .into_iter()
        .skip(keep)
        .map(|e| e.id)
        .filter(|id| !protect.contains(&id.as_str()))
        .collect()
}

/// Parse a `YYYYMMDDTHHMMSSmmmZ` stamp into milliseconds since the Unix epoch.
fn parse_stamp(stamp: &str) -> Option<u64> {
    let bytes = stamp.as_bytes();
    if bytes.len() != STAMP_LEN || bytes.get(8) != Some(&b'T') || bytes.get(18) != Some(&b'Z') {
        return None;
    }
    let digits = |range: std::ops::Range<usize>| -> Option<u32> {
        let part = stamp.get(range)?;
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        part.parse().ok()
    };
    let y = i64::from(digits(0..4)?);
    let mo = digits(4..6)?;
    let d = digits(6..8)?;
    let h = u64::from(digits(9..11)?);
    let mi = u64::from(digits(11..13)?);
    let s = u64::from(digits(13..15)?);
    let ms = u64::from(digits(15..18)?);
    if y < 1970 || !(1..=12).contains(&mo) || d == 0 || d > days_in_month(y, mo) {
        return None;
    }
    if h > 23 || mi > 59 || s > 59 {
        return None;
    }
    let days = u64::try_from(days_from_civil(y, mo, d)).ok()?;
    Some((days * SECS_PER_DAY + h * 3600 + mi * 60 + s) * MS_PER_SEC + ms)
}

fn civil_parts(unix_secs: u64) -> (i64, u32, u32, u64, u64, u64) {
    let days = i64::try_from(unix_secs / SECS_PER_DAY).unwrap_or(i64::MAX / 2);
    let (y, mo, d) = civil_from_days(days);
    let rem = unix_secs % SECS_PER_DAY;
    (y, mo, d, rem / 3600, rem % 3600 / 60, rem % 60)
}

/// Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = u32::try_from(doy - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let m = u32::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1);
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Days since 1970-01-01 from a civil date.
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let m = i64::from(m);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        _ => 28,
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

    type ParsedFile = (&'static str, Option<&'static str>);

    const DEC_9_2026: u64 = 1_796_826_605;
    const DEC_9_2026_MS: u64 = DEC_9_2026 * 1000;
    const FEB_29_2000: u64 = 951_782_400;

    fn entry(id: &str) -> SnapshotEntry {
        parse_snapshot_id(id).unwrap()
    }

    #[test]
    fn snapshot_name_validation() {
        let long = "a".repeat(65);
        let max = "a".repeat(64);
        for (name, want) in [
            ("before-upgrade", Ok(())),
            ("v2_seed", Ok(())),
            ("9lives", Ok(())),
            (max.as_str(), Ok(())),
            ("", Err(SnapshotError::NameEmpty)),
            (long.as_str(), Err(SnapshotError::NameTooLong)),
            ("-x", Err(SnapshotError::NameBadStart)),
            ("_x", Err(SnapshotError::NameBadStart)),
            ("../x", Err(SnapshotError::NameBadStart)),
            ("a/b", Err(SnapshotError::NameBadChar('/'))),
            ("a.b", Err(SnapshotError::NameBadChar('.'))),
            ("a b", Err(SnapshotError::NameBadChar(' '))),
            ("naïve", Err(SnapshotError::NameBadChar('ï'))),
            ("é", Err(SnapshotError::NameBadStart)),
        ] {
            assert_eq!(validate_snapshot_name(name), want, "{name:?}");
        }
    }

    #[test]
    fn db_dir_segment_encodes_non_plain_names() {
        let cjk = "数".repeat(50);
        let at_limit = "é".repeat(63);
        let over_limit = "é".repeat(64);
        let at_limit_hex = format!("x-{}", "c3a9".repeat(63));
        let hashed = |name: &str| format!("h-{}", hex::encode(Sha256::digest(name.as_bytes())));
        let cjk_hash = hashed(&cjk);
        let over_hash = hashed(&over_limit);
        for (db, want) in [
            ("app", Ok("app")),
            ("my_app_2", Ok("my_app_2")),
            ("App", Ok("x-417070")),
            ("APP", Ok("x-415050")),
            ("my-app", Ok("x-6d792d617070")),
            ("has spaces", Ok("x-68617320737061636573")),
            ("a.b", Ok("x-612e62")),
            (".", Ok("x-2e")),
            ("..", Ok("x-2e2e")),
            ("a/b", Ok("x-612f62")),
            ("a\\b", Ok("x-615c62")),
            ("x-61", Ok("x-782d3631")),
            ("\u{e9}", Ok("x-c3a9")),
            ("e\u{301}", Ok("x-65cc81")),
            (at_limit.as_str(), Ok(at_limit_hex.as_str())),
            (over_limit.as_str(), Ok(over_hash.as_str())),
            (cjk.as_str(), Ok(cjk_hash.as_str())),
            ("", Err(SnapshotError::DbNotPathSafe)),
        ] {
            assert_eq!(db_dir_segment(db), want.map(str::to_owned), "{db:?}");
        }
        assert_eq!(at_limit_hex.len(), MAX_SEGMENT_LEN - 1);
        assert_eq!(cjk_hash.len(), 66);
        assert!(cjk_hash.starts_with("h-"));
    }

    #[test]
    fn db_dir_segment_never_folds_distinct_names_together() {
        let names = ["app", "App", "APP", "x-617070", "\u{e9}", "e\u{301}"];
        let folded: std::collections::HashSet<String> = names
            .iter()
            .map(|n| db_dir_segment(n).unwrap().to_lowercase())
            .collect();
        assert_eq!(folded.len(), names.len());
    }

    #[test]
    fn snapshot_dir_joins_under_data() {
        assert_eq!(
            snapshot_dir(Path::new("/d"), "mysql", "app").unwrap(),
            PathBuf::from("/d/snapshots/mysql/app")
        );
        assert_eq!(
            snapshot_dir(Path::new("/d"), "mysql", "..").unwrap(),
            PathBuf::from("/d/snapshots/mysql/x-2e2e")
        );
        assert_eq!(
            snapshot_dir(Path::new("/d"), "mysql", ""),
            Err(SnapshotError::DbNotPathSafe)
        );
    }

    #[test]
    fn stamp_round_trips() {
        for (ms, stamp) in [
            (0, "19700101T000000000Z"),
            (FEB_29_2000 * 1000, "20000229T000000000Z"),
            (DEC_9_2026_MS, "20261209T143005000Z"),
            (DEC_9_2026_MS + 7, "20261209T143005007Z"),
            (DEC_9_2026_MS + 999, "20261209T143005999Z"),
        ] {
            assert_eq!(format_stamp(ms), stamp);
            assert_eq!(parse_stamp(stamp), Some(ms), "{stamp}");
        }
    }

    #[test]
    fn stamp_parse_rejects_invalid_fields() {
        for bad in [
            "20261309T143005000Z",
            "20261200T143005000Z",
            "20260230T143005000Z",
            "20261209T243005000Z",
            "20261209T146005000Z",
            "20261209T143060000Z",
            "19691231T000000000Z",
            "20261209 143005000Z",
            "20261209T143005000",
            "20261209T1430050001Z",
            "2026120xT143005000Z",
            "+0261209T143005000Z",
            "20261209T14300500xZ",
            "20261209T143005Z",
            "20261209T143005Z000",
        ] {
            assert_eq!(parse_stamp(bad), None, "{bad}");
        }
    }

    #[test]
    fn utc_display_format() {
        for (secs, want) in [
            (0, "1970-01-01 00:00:00"),
            (FEB_29_2000, "2000-02-29 00:00:00"),
            (DEC_9_2026, "2026-12-09 14:30:05"),
        ] {
            assert_eq!(format_utc_display(secs), want);
        }
    }

    #[test]
    fn snapshot_ids_and_file_names() {
        assert_eq!(snapshot_id(DEC_9_2026_MS, None), "20261209T143005000Z");
        assert_eq!(
            snapshot_id(DEC_9_2026_MS + 42, Some("before-upgrade")),
            "20261209T143005042Z-before-upgrade"
        );
        assert_eq!(
            snapshot_file_name("20261209T143005000Z", ArchiveKind::SqlDump),
            "20261209T143005000Z.sql.gz"
        );
        assert_eq!(
            snapshot_file_name("20261209T143005000Z-x", ArchiveKind::NativeZip),
            "20261209T143005000Z-x.zip"
        );
    }

    #[test]
    fn parse_snapshot_file_matches_only_its_own_kind() {
        let cases: &[(&str, ArchiveKind, Option<&str>)] = &[
            (
                "20261209T143005000Z.zip",
                ArchiveKind::NativeZip,
                Some("20261209T143005000Z"),
            ),
            ("20261209T143005000Z.zip", ArchiveKind::SqlDump, None),
            ("20261209T143005000Z.sql.gz", ArchiveKind::NativeZip, None),
            (
                "20261209T143005000Z.sql.gz",
                ArchiveKind::SqlDump,
                Some("20261209T143005000Z"),
            ),
            (
                "20261209T143005000Z.yerd-part.zip",
                ArchiveKind::NativeZip,
                None,
            ),
            ("20261209T143005000Z.zip.gz", ArchiveKind::NativeZip, None),
            ("20261209T143005000Z.zip.lock", ArchiveKind::NativeZip, None),
            (
                "20261209T143005000Z-mine.zip",
                ArchiveKind::NativeZip,
                Some("20261209T143005000Z-mine"),
            ),
        ];
        for (file, kind, want) in cases {
            assert_eq!(
                parse_snapshot_file(file, *kind).map(|e| e.id),
                want.map(str::to_owned),
                "{file} {kind:?}"
            );
        }
    }

    #[test]
    fn leftovers_are_part_and_transfer_files_only() {
        let cases: &[(&str, bool)] = &[
            ("20261209T143005000Z.sql.gz.yerd-part", true),
            ("20261209T143005000Z.yerd-part.zip", true),
            ("20261209T143005000Z.yerd-part.zip.lock", true),
            (".yerd-transfer-42-0.zip", true),
            (".yerd-transfer-42-0.zip.lock", true),
            ("20261209T143005000Z.sql.gz", false),
            ("20261209T143005000Z.zip", false),
            ("20261209T143005000Z.zip.lock", false),
            ("20261209T143005000Z-a.zip", false),
            (".yerd-transfer-42-0.sql", false),
            ("notes.txt", false),
        ];
        for (name, want) in cases {
            assert_eq!(is_leftover(name), *want, "{name}");
        }
    }

    #[test]
    fn engine_snapshot_dir_joins_under_data() {
        assert_eq!(
            engine_snapshot_dir(Path::new("/d"), "clickhouse"),
            Path::new("/d/snapshots/clickhouse")
        );
    }

    #[test]
    fn parse_snapshot_file_cases() {
        let cases: [(&str, Option<ParsedFile>); 11] = [
            (
                "20261209T143005000Z.sql.gz",
                Some(("20261209T143005000Z", None)),
            ),
            (
                "20261209T143005999Z.sql.gz",
                Some(("20261209T143005999Z", None)),
            ),
            (
                "20261209T143005000Z-before-upgrade.sql.gz",
                Some(("20261209T143005000Z-before-upgrade", Some("before-upgrade"))),
            ),
            ("20261209T143005000Z.sql.gz.yerd-part", None),
            ("20261209T143005000Z.sql", None),
            ("20261309T143005000Z.sql.gz", None),
            ("20261209T143005000Z-.sql.gz", None),
            ("20261209T143005000Z-a.b.sql.gz", None),
            ("20261209T143005000Zx.sql.gz", None),
            ("20261209T143005Z.sql.gz", None),
            ("notes.txt", None),
        ];
        for (file, want) in cases {
            let got = parse_snapshot_file(file, ArchiveKind::SqlDump);
            match want {
                Some((id, name)) => {
                    let got = got.unwrap();
                    assert_eq!(got.id, id);
                    assert_eq!(got.name.as_deref(), name);
                    assert_eq!(got.created_at, DEC_9_2026);
                }
                None => assert_eq!(got, None, "{file}"),
            }
        }
    }

    #[test]
    fn parse_snapshot_id_refuses_traversal() {
        for bad in [
            "../x",
            "",
            "20261209T143005000Z/../x",
            "20261209T143005000Z-../x",
        ] {
            assert_eq!(
                parse_snapshot_id(bad),
                Err(SnapshotError::InvalidId),
                "{bad}"
            );
        }
    }

    #[test]
    fn sort_orders_newest_first_then_id_desc() {
        let mut entries = vec![
            entry("20261209T143005000Z"),
            entry("20261209T143006000Z"),
            entry("20261209T143005000Z-b"),
            entry("20261209T143005000Z-a"),
            entry("20261209T143005500Z"),
        ];
        sort_newest_first(&mut entries);
        let ids: Vec<&str> = entries.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "20261209T143006000Z",
                "20261209T143005500Z",
                "20261209T143005000Z-b",
                "20261209T143005000Z-a",
                "20261209T143005000Z",
            ]
        );
    }

    #[test]
    fn prune_victims_keeps_newest_unnamed_and_all_named() {
        let unnamed: Vec<SnapshotEntry> = (0..5)
            .map(|i| entry(&format_stamp(DEC_9_2026_MS + i * 1000)))
            .collect();
        let named = vec![
            entry("20200101T000000000Z-old"),
            entry("20200101T000001000Z-a"),
        ];
        let mut mixed = unnamed.clone();
        mixed.extend(named.clone());

        for (entries, keep, want) in [
            (
                mixed.clone(),
                1,
                vec![
                    "20261209T143008000Z",
                    "20261209T143007000Z",
                    "20261209T143006000Z",
                    "20261209T143005000Z",
                ],
            ),
            (
                mixed.clone(),
                3,
                vec!["20261209T143006000Z", "20261209T143005000Z"],
            ),
            (mixed.clone(), 10, vec![]),
            (named.clone(), 0, vec![]),
        ] {
            assert_eq!(prune_victims(&entries, keep, &[]), want, "keep {keep}");
        }
    }

    #[test]
    fn prune_victims_orders_by_millisecond_within_a_second() {
        let entries = vec![
            entry("20261209T143005001Z"),
            entry("20261209T143005999Z"),
            entry("20261209T143005500Z"),
        ];
        assert_eq!(
            prune_victims(&entries, 1, &[]),
            vec!["20261209T143005500Z", "20261209T143005001Z"]
        );
    }

    #[test]
    fn prune_victims_with_equal_timestamps_uses_id_order() {
        let entries = vec![
            entry("20261209T143005000Z"),
            entry("20261209T143005000Z-named"),
            entry("20261209T143004000Z"),
            entry("20261209T143004000Z-x"),
        ];
        assert_eq!(prune_victims(&entries, 1, &[]), vec!["20261209T143004000Z"]);
        assert_eq!(prune_victims(&entries, 0, &[]).len(), 2);
    }

    #[test]
    fn prune_victims_never_selects_a_protected_snapshot() {
        let entries = vec![
            entry("20261209T143010000Z"),
            entry("20261209T143009000Z"),
            entry("20261209T143008000Z"),
            entry("20261209T120000000Z"),
        ];
        let old: &[&str] = &["20261209T120000000Z"];
        let newest: &[&str] = &["20261209T143010000Z"];
        let both: &[&str] = &["20261209T143008000Z", "20261209T120000000Z"];
        for (keep, protect, want) in [
            (2, old, vec!["20261209T143008000Z"]),
            (
                0,
                old,
                vec![
                    "20261209T143010000Z",
                    "20261209T143009000Z",
                    "20261209T143008000Z",
                ],
            ),
            (2, &[], vec!["20261209T143008000Z", "20261209T120000000Z"]),
            (3, newest, vec!["20261209T120000000Z"]),
            (1, both, vec!["20261209T143009000Z"]),
        ] {
            assert_eq!(
                prune_victims(&entries, keep, protect),
                want,
                "keep {keep} protect {protect:?}"
            );
        }
    }

    #[test]
    fn prune_after_a_restore_keeps_the_oldest_source_at_the_keep_limit() {
        let source = "20261201T090000000Z";
        let safety = "20261209T143005123Z";
        let at_limit = vec![
            entry(source),
            entry("20261205T090000000Z"),
            entry("20261208T090000000Z"),
            entry("20261208T090000000Z-pinned"),
        ];
        let mut after = at_limit.clone();
        after.push(entry(safety));
        for (entries, keep, protect, want) in [
            (at_limit.clone(), 3, vec![safety, source], vec![]),
            (after.clone(), 3, vec![safety, source], vec![]),
            (after.clone(), 3, vec![safety], vec![source]),
            (
                after.clone(),
                1,
                vec![safety, source],
                vec!["20261208T090000000Z", "20261205T090000000Z"],
            ),
            (
                after.clone(),
                0,
                vec![safety, source],
                vec!["20261208T090000000Z", "20261205T090000000Z"],
            ),
        ] {
            assert_eq!(
                prune_victims(&entries, keep, &protect),
                want,
                "keep {keep} protect {protect:?}"
            );
        }
    }
}
