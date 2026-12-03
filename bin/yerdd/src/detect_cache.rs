//! Project-signal cache for web-root and framework detection.
//!
//! Detection reads `composer.json` and stats a handful of files per project.
//! `scan_sites` and the per-site framework cache run on every config mutation
//! *and* every filesystem-watcher tick, so without a cache an unrelated
//! `yerd use`/`yerd secure` would re-read every project. This cache keys the
//! gathered [`ProjectSignals`] on a cheap freshness
//! stamp - the mtimes of the project-root dir, `composer.json`, `Cargo.toml`,
//! `go.mod` and `bin/` dir, each `None` when missing - so a rescan that finds
//! nothing changed reuses the previous result after a few `stat`s.
//!
//! The stamp captures the ways a project's signals can change: adding or
//! removing a top-level entry (e.g. cloning in `public/`) bumps the directory
//! mtime; editing `composer.json`, `Cargo.toml` or `go.mod` in place bumps
//! that file's mtime; adding a
//! nested marker such as `bin/console` bumps the `bin/` dir mtime. Keeping
//! each mtime (rather than only the newest) means a file appearing or
//! vanishing always changes the stamp, even within one tick of the
//! filesystem's coarse timestamp clock.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use yerd_core::{Detection, ProjectSignals};
use yerd_platform::gather_project_signals;

/// Caches per-project [`ProjectSignals`], keyed on a freshness stamp.
///
/// Uses a `std::sync::Mutex` (not tokio) because the critical section is a brief
/// map lookup/insert with no `.await`; `scan_sites` is synchronous.
#[derive(Default)]
pub struct DetectCache {
    inner: Mutex<HashMap<PathBuf, (Stamp, ProjectSignals)>>,
}

impl DetectCache {
    /// A fresh, empty cache.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Detect the web root for `project_root` from its cached signals.
    pub fn detect(&self, project_root: &Path) -> Detection {
        yerd_core::detect(&self.signals(project_root))
    }

    /// The project's signals, reusing a cached copy while its freshness stamp
    /// is unchanged. When the stamp can't be read (unreadable dir), the signals
    /// are gathered fresh and not cached.
    pub fn signals(&self, project_root: &Path) -> ProjectSignals {
        let Some(stamp) = freshness_stamp(project_root) else {
            return gather_project_signals(project_root);
        };
        let mut guard = self.lock();
        if let Some((cached_stamp, sig)) = guard.get(project_root) {
            if *cached_stamp == stamp {
                return sig.clone();
            }
        }
        let sig = gather_project_signals(project_root);
        guard.insert(project_root.to_path_buf(), (stamp, sig.clone()));
        sig
    }

    /// Lock helper that recovers from a poisoned mutex rather than panicking
    /// (the crate forbids `unwrap`/`expect`). A poisoned detection cache is
    /// harmless - the worst case is stale-but-valid signals.
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<PathBuf, (Stamp, ProjectSignals)>> {
        match self.inner.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        }
    }
}

/// The mtimes of the project-root dir, `composer.json`, `Cargo.toml`, `go.mod`
/// and `bin/` dir, each `None` when missing.
type Stamp = [Option<SystemTime>; 5];

/// The project's [`Stamp`], or `None` if nothing is stat-able (forces a
/// fresh, uncached detection).
fn freshness_stamp(root: &Path) -> Option<Stamp> {
    let mtime = |p: PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let stamp = [
        mtime(root.to_path_buf()),
        mtime(root.join("composer.json")),
        mtime(root.join("Cargo.toml")),
        mtime(root.join("go.mod")),
        mtime(root.join("bin")),
    ];
    stamp.iter().any(Option::is_some).then_some(stamp)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn detects_and_caches() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("public")).unwrap();
        fs::write(dir.path().join("public/index.php"), b"").unwrap();
        let cache = DetectCache::new();
        let first = cache.detect(dir.path());
        assert_eq!(first.subpath, PathBuf::from("public"));
        let second = cache.detect(dir.path());
        assert_eq!(first, second);
    }

    #[test]
    fn caches_signals_until_composer_changes() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("composer.json"),
            br#"{"require":{"statamic/cms":"^5"}}"#,
        )
        .unwrap();
        let cache = DetectCache::new();
        let first = cache.signals(dir.path());
        assert!(first.composer_requires.contains("statamic/cms"));
        assert_eq!(cache.lock().len(), 1);
        assert_eq!(cache.signals(dir.path()), first);
        assert_eq!(
            yerd_core::detect_framework(&first),
            Some(yerd_core::SiteFramework::Statamic)
        );
    }

    #[test]
    fn nested_bin_marker_refreshes_cached_signals() {
        let dir = TempDir::new().unwrap();
        let bin = dir.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        let cache = DetectCache::new();
        let past = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        for p in [dir.path(), bin.as_path()] {
            fs::File::open(p).unwrap().set_modified(past).unwrap();
        }
        assert!(!cache.signals(dir.path()).markers.contains("bin/console"));
        fs::write(bin.join("console"), b"").unwrap();
        fs::File::open(dir.path())
            .unwrap()
            .set_modified(past)
            .unwrap();
        assert!(cache.signals(dir.path()).markers.contains("bin/console"));
    }

    #[test]
    fn cargo_toml_edit_refreshes_cached_signals() {
        let dir = TempDir::new().unwrap();
        let manifest = dir.path().join("Cargo.toml");
        fs::write(&manifest, b"[dependencies]\nserde = \"1\"\n").unwrap();
        let past = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        for p in [dir.path(), manifest.as_path()] {
            fs::File::open(p).unwrap().set_modified(past).unwrap();
        }
        let cache = DetectCache::new();
        assert!(!cache
            .signals(dir.path())
            .cargo_dependencies
            .contains("laravel-rust"));
        fs::write(
            &manifest,
            b"[dependencies]\nserde = \"1\"\nlaravel-rust = \"0.1\"\n",
        )
        .unwrap();
        fs::File::open(dir.path())
            .unwrap()
            .set_modified(past)
            .unwrap();
        let sig = cache.signals(dir.path());
        assert!(sig.cargo_dependencies.contains("laravel-rust"));
        assert_eq!(
            yerd_core::detect_framework(&sig),
            Some(yerd_core::SiteFramework::LaravelRust)
        );
    }

    #[test]
    fn go_mod_edit_refreshes_cached_signals() {
        let dir = TempDir::new().unwrap();
        let go_mod = dir.path().join("go.mod");
        fs::write(&go_mod, b"module app\n\ngo 1.27\n").unwrap();
        let past = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        for p in [dir.path(), go_mod.as_path()] {
            fs::File::open(p).unwrap().set_modified(past).unwrap();
        }
        let cache = DetectCache::new();
        assert!(cache.signals(dir.path()).go_requires.is_empty());
        fs::write(
            &go_mod,
            b"module app\n\ngo 1.27\n\nrequire go.laravel.com v0.1.1\n",
        )
        .unwrap();
        fs::File::open(dir.path())
            .unwrap()
            .set_modified(past)
            .unwrap();
        let sig = cache.signals(dir.path());
        assert!(sig.go_requires.contains("go.laravel.com"));
        assert_eq!(
            yerd_core::detect_framework(&sig),
            Some(yerd_core::SiteFramework::LaravelGo)
        );
    }

    #[test]
    fn a_manifest_appearing_in_the_same_tick_refreshes_cached_signals() {
        let dir = TempDir::new().unwrap();
        let past = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        let pin = |p: &Path| fs::File::open(p).unwrap().set_modified(past).unwrap();
        pin(dir.path());
        let cache = DetectCache::new();
        assert!(cache.signals(dir.path()).cargo_dependencies.is_empty());
        let manifest = dir.path().join("Cargo.toml");
        fs::write(&manifest, b"[dependencies]\nlaravel-rust = \"0.1\"\n").unwrap();
        pin(&manifest);
        pin(dir.path());
        assert!(cache
            .signals(dir.path())
            .cargo_dependencies
            .contains("laravel-rust"));
    }

    #[test]
    fn unreadable_root_returns_unresolved_without_caching() {
        let cache = DetectCache::new();
        let det = cache.detect(Path::new("/nonexistent/yerd/xyz"));
        assert!(!det.resolved);
        assert!(cache.lock().is_empty());
    }
}
