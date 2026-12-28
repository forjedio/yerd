//! Install archives streamed to a temp file instead of a `Vec<u8>` (issue #355).
//!
//! Holding a whole PHP build, service tarball or tool archive in memory left the
//! daemon's RSS tens of MB higher after every install. Installers now call
//! [`fetch`], which streams the body into a uniquely named `.part` file under
//! [`downloads_dir`], hash it with [`sha256_file`] (or [`sha512_file`]), and
//! extract from a reader.
//!
//! The temp dir lives under `data` rather than `cache`: every install
//! destination is under `data`, and on Linux `XDG_CACHE_HOME` may be a
//! different filesystem, which would turn the final renames into copies or
//! `EXDEV` failures. A [`TempDownload`] removes its file when dropped, so a
//! failed, rejected or cancelled install leaves nothing behind.

use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use sha2::{Digest, Sha256, Sha512};
use tokio::io::AsyncWriteExt as _;
use yerd_php::{DownloadError, Downloader};
use yerd_platform::PlatformDirs;

/// Monotonic counter for unique temp filenames (combined with the pid).
static SEQ: AtomicU64 = AtomicU64::new(0);

/// The Yerd-owned directory install downloads are streamed into.
#[must_use]
pub fn downloads_dir(dirs: &PlatformDirs) -> PathBuf {
    dirs.data.join(".downloads")
}

/// Lowercase hex SHA-256 of the file at `path`, read in 64 KiB chunks.
pub fn sha256_file(path: &Path) -> io::Result<String> {
    digest_file::<Sha256>(path)
}

/// Lowercase hex SHA-512 of the file at `path`, read in 64 KiB chunks.
pub fn sha512_file(path: &Path) -> io::Result<String> {
    digest_file::<Sha512>(path)
}

fn digest_file<D: Digest>(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = D::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        match buf.get(..n) {
            Some(chunk) if !chunk.is_empty() => hasher.update(chunk),
            _ => break,
        }
    }
    Ok(hex::encode(hasher.finalize()))
}

/// A downloaded temp file, removed on drop unless persisted or handed off.
#[derive(Debug)]
pub struct TempDownload {
    path: PathBuf,
    armed: bool,
}

impl TempDownload {
    /// Where the downloaded bytes are.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Open the file for reading from the start.
    pub fn open(&self) -> io::Result<File> {
        File::open(&self.path)
    }

    /// Rename the file to `dest`. Only valid on the same filesystem, which
    /// holds for any destination under `data`. On error the guard still
    /// removes the temp file.
    pub fn persist(mut self, dest: &Path) -> io::Result<()> {
        std::fs::rename(&self.path, dest)?;
        self.armed = false;
        Ok(())
    }

    /// Disarm the guard and hand the path to a caller that owns its cleanup.
    #[must_use]
    pub fn into_path(mut self) -> PathBuf {
        self.armed = false;
        std::mem::take(&mut self.path)
    }
}

impl Drop for TempDownload {
    fn drop(&mut self) {
        if self.armed {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// Filename prefix of every temp download; [`sweep_part_files`] matches it.
const PART_PREFIX: &str = ".yerd-dl-";

/// Filename suffix of every temp download.
const PART_SUFFIX: &str = ".part";

/// How many names [`create_in`] tries before giving up, so a leftover from an
/// earlier run that had the same pid cannot make an install fail.
const CREATE_ATTEMPTS: usize = 8;

/// Create `dir` if needed and a fresh, uniquely named `.part` file in it.
pub fn create_in(dir: &Path) -> io::Result<(TempDownload, File)> {
    create_in_with(dir, &SEQ)
}

fn create_in_with(dir: &Path, seq: &AtomicU64) -> io::Result<(TempDownload, File)> {
    std::fs::create_dir_all(dir)?;
    let mut last = io::Error::from(io::ErrorKind::AlreadyExists);
    for _ in 0..CREATE_ATTEMPTS {
        let n = seq.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(
            "{PART_PREFIX}{}-{n}{PART_SUFFIX}",
            std::process::id()
        ));
        match OpenOptions::new()
            .write(true)
            .read(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => return Ok((TempDownload { path, armed: true }, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => last = e,
            Err(e) => return Err(e),
        }
    }
    Err(last)
}

/// Remove temp downloads left in [`downloads_dir`] by a daemon that was killed
/// mid-install. Runs at startup, before any install job can start. A missing
/// directory, or one that is a symlink, is a no-op and any other error is
/// logged, never fatal. Returns how many files were removed.
pub fn sweep_part_files(dirs: &PlatformDirs) -> usize {
    let dir = downloads_dir(dirs);
    if !std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir()) {
        return 0;
    }
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return 0,
        Err(e) => {
            tracing::warn!(path = %dir.display(), error = %e, "could not list leftover downloads");
            return 0;
        }
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        let is_part = entry
            .file_name()
            .to_str()
            .is_some_and(|n| n.starts_with(PART_PREFIX) && n.ends_with(PART_SUFFIX));
        if !is_part || !entry.file_type().is_ok_and(|t| t.is_file()) {
            continue;
        }
        let path = entry.path();
        match std::fs::remove_file(&path) {
            Ok(()) => removed += 1,
            Err(e) => tracing::warn!(
                path = %path.display(),
                error = %e,
                "could not remove a leftover download"
            ),
        }
    }
    removed
}

/// Stream `url` into a new temp file under `dir` through `dl`.
///
/// The file is flushed before this returns, so it can be re-opened and hashed
/// at once. On any error, or if the future is dropped, the file is removed.
pub async fn fetch(
    dl: &dyn Downloader,
    dir: &Path,
    url: &str,
    progress: &(dyn Fn(u64, Option<u64>) + Send + Sync),
) -> Result<TempDownload, DownloadError> {
    let write_err = |e: io::Error| DownloadError::Write {
        url: url.to_owned(),
        reason: format!("{}: {e}", dir.display()),
    };
    let (guard, file) = create_in(dir).map_err(write_err)?;
    let mut file = tokio::fs::File::from_std(file);
    dl.download_into(url, &mut file, progress).await?;
    file.flush().await.map_err(write_err)?;
    Ok(guard)
}

/// A progress callback that ignores progress, for callers that report none.
pub fn no_progress(_: u64, _: Option<u64>) {}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use super::*;
    use crate::test_support::UrlDl;

    struct NeverDl;

    #[async_trait::async_trait]
    impl Downloader for NeverDl {
        async fn download(&self, _url: &str) -> Result<Vec<u8>, DownloadError> {
            std::future::pending().await
        }
    }

    fn entries(dir: &Path) -> Vec<PathBuf> {
        match std::fs::read_dir(dir) {
            Ok(rd) => rd.map(|e| e.unwrap().path()).collect(),
            Err(_) => Vec::new(),
        }
    }

    #[tokio::test]
    async fn fetch_writes_the_body_inside_the_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join(".downloads");
        let dl = UrlDl::default().with("https://x/a.tgz", "payload");
        let got = fetch(&dl, &dir, "https://x/a.tgz", &no_progress)
            .await
            .unwrap();
        assert_eq!(got.path().parent(), Some(dir.as_path()));
        assert!(got
            .path()
            .extension()
            .is_some_and(|ext| ext == std::ffi::OsStr::new("part")));
        let mut body = String::new();
        got.open().unwrap().read_to_string(&mut body).unwrap();
        assert_eq!(body, "payload");
        drop(got);
        assert!(entries(&dir).is_empty());
    }

    #[tokio::test]
    async fn fetch_error_leaves_the_dir_empty() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join(".downloads");
        let err = fetch(&UrlDl::default(), &dir, "https://x/missing", &no_progress)
            .await
            .unwrap_err();
        assert!(matches!(err, DownloadError::Transport { .. }), "{err:?}");
        assert!(entries(&dir).is_empty());
    }

    #[tokio::test]
    async fn a_cancelled_fetch_leaves_the_dir_empty() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join(".downloads");
        let outcome = tokio::time::timeout(
            std::time::Duration::from_millis(50),
            fetch(&NeverDl, &dir, "https://x/slow", &no_progress),
        )
        .await;
        assert!(outcome.is_err());
        assert!(dir.is_dir());
        assert!(entries(&dir).is_empty());
    }

    #[test]
    fn sha256_file_matches_the_in_memory_hash() {
        let tmp = tempfile::tempdir().unwrap();
        let big: Vec<u8> = (0u8..=252).cycle().take(200 * 1024).collect();
        let cases: [(&str, &[u8]); 3] = [("empty", b""), ("one", b"x"), ("big", &big)];
        for (name, bytes) in cases {
            let path = tmp.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            assert_eq!(
                sha256_file(&path).unwrap(),
                crate::ext_install::sha256_hex(bytes),
                "{name}"
            );
        }
    }

    #[test]
    fn sha512_file_matches_the_in_memory_hash() {
        let tmp = tempfile::tempdir().unwrap();
        let big: Vec<u8> = (0u8..=252).cycle().take(200 * 1024).collect();
        let cases: [(&str, &[u8]); 3] = [("empty", b""), ("one", b"x"), ("big", &big)];
        for (name, bytes) in cases {
            let path = tmp.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            assert_eq!(
                sha512_file(&path).unwrap(),
                hex::encode(Sha512::digest(bytes)),
                "{name}"
            );
        }
    }

    #[test]
    fn persist_moves_the_file_and_into_path_disarms() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join(".downloads");

        let (guard, _file) = create_in(&dir).unwrap();
        let dest = tmp.path().join("placed");
        guard.persist(&dest).unwrap();
        assert!(dest.is_file());
        assert!(entries(&dir).is_empty());

        let (guard, _file) = create_in(&dir).unwrap();
        let kept = guard.into_path();
        assert!(kept.is_file());
    }

    #[test]
    fn create_in_skips_a_leftover_with_the_same_name() {
        let tmp = tempfile::tempdir().unwrap();
        let stale = tmp
            .path()
            .join(format!(".yerd-dl-{}-0.part", std::process::id()));
        std::fs::write(&stale, b"old").unwrap();
        let seq = AtomicU64::new(0);
        let (fresh, _file) = create_in_with(tmp.path(), &seq).unwrap();
        assert_ne!(fresh.path(), stale.as_path());
        assert_eq!(std::fs::read(&stale).unwrap(), b"old");
    }

    #[test]
    fn sweep_removes_only_stale_part_files() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = crate::test_support::dirs_in(tmp.path());
        assert_eq!(sweep_part_files(&dirs), 0);

        let dir = downloads_dir(&dirs);
        std::fs::create_dir_all(&dir).unwrap();
        let stale = dir.join(".yerd-dl-123-4.part");
        let unrelated = dir.join("keep.txt");
        std::fs::write(&stale, b"partial").unwrap();
        std::fs::write(&unrelated, b"keep").unwrap();

        assert_eq!(sweep_part_files(&dirs), 1);
        assert!(!stale.exists());
        assert!(unrelated.is_file());
    }

    #[test]
    fn create_in_hands_out_distinct_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let (a, _fa) = create_in(tmp.path()).unwrap();
        let (b, _fb) = create_in(tmp.path()).unwrap();
        assert_ne!(a.path(), b.path());
        assert_eq!(entries(tmp.path()).len(), 2);
    }
}
