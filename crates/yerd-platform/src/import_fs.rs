//! `ImportFs` - read-only access to another tool's files (Herd, Lerd, Flock,
//! `EnvKit`) for the settings importer.
//!
//! Every read is capped and contained: [`ImportFs::read_capped`] refuses a
//! path whose canonical form leaves the canonical root, so a symlink in a
//! project folder or registry cannot make Yerd read an arbitrary file. Nothing
//! here writes, executes or spawns anything.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Read as _;
use std::path::{Path, PathBuf};

/// The result of a capped read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadOutcome {
    /// Nothing at the path.
    Missing,
    /// The file's bytes.
    Bytes(Vec<u8>),
    /// The file is larger than the cap.
    TooLarge,
    /// The path escapes its root or is not a regular file.
    Refused,
    /// Any other I/O failure.
    Error(String),
}

/// What a directory entry is, without following symlinks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// A regular file.
    File,
    /// A directory.
    Dir,
    /// A symbolic link.
    Symlink,
}

/// One directory entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirEntryInfo {
    /// The entry's file name.
    pub name: String,
    /// Its kind.
    pub kind: EntryKind,
}

/// Read-only, capped filesystem access for the importer.
pub trait ImportFs: Send + Sync {
    /// The user's home directory.
    fn home(&self) -> Option<PathBuf>;
    /// An environment variable.
    fn env(&self, key: &str) -> Option<OsString>;
    /// The canonical path, or `None` when it does not exist.
    fn canonicalize(&self, p: &Path) -> Option<PathBuf>;
    /// Reads `path` when it is a regular file inside `root` (both compared
    /// canonically), up to `max` bytes; a larger file is [`ReadOutcome::TooLarge`].
    fn read_capped(&self, root: &Path, path: &Path, max: u64) -> ReadOutcome;
    /// Like [`ImportFs::read_capped`] but returns at most the first `max`
    /// bytes of a larger file instead of failing.
    fn read_head(&self, root: &Path, path: &Path, max: u64) -> ReadOutcome;
    /// Up to `max` entries of `dir`, unsorted; empty when it is unreadable.
    fn list_dir(&self, dir: &Path, max: usize) -> Vec<DirEntryInfo>;
    /// The canonical directory a symlink points at, or `None` when it is not a
    /// link, dangles, or does not point at a directory.
    fn resolve_dir_link(&self, link: &Path) -> Option<PathBuf>;
}

/// The real filesystem.
#[derive(Debug, Clone, Default)]
pub struct FsImportFs {
    home: Option<PathBuf>,
    use_env: bool,
}

impl FsImportFs {
    /// Reads `home` and environment variables from the process.
    #[must_use]
    pub fn new() -> Self {
        Self {
            home: directories::BaseDirs::new().map(|d| d.home_dir().to_path_buf()),
            use_env: true,
        }
    }

    /// A fixed `home` and no environment variables, so every tool root
    /// resolves under it. For tests.
    #[must_use]
    pub fn with_home(home: PathBuf) -> Self {
        Self {
            home: Some(home),
            use_env: false,
        }
    }

    fn contained(root: &Path, path: &Path) -> Result<(PathBuf, std::fs::Metadata), ReadOutcome> {
        let root = match std::fs::canonicalize(root) {
            Ok(r) => r,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(ReadOutcome::Missing),
            Err(e) => return Err(ReadOutcome::Error(e.to_string())),
        };
        let canonical = match std::fs::canonicalize(path) {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(if std::fs::symlink_metadata(path).is_ok() {
                    ReadOutcome::Refused
                } else {
                    ReadOutcome::Missing
                });
            }
            Err(e) => return Err(ReadOutcome::Error(e.to_string())),
        };
        if !canonical.starts_with(&root) {
            return Err(ReadOutcome::Refused);
        }
        match std::fs::metadata(&canonical) {
            Ok(m) if m.is_file() => Ok((canonical, m)),
            Ok(_) => Err(ReadOutcome::Refused),
            Err(e) => Err(ReadOutcome::Error(e.to_string())),
        }
    }

    fn read(root: &Path, path: &Path, max: u64, head: bool) -> ReadOutcome {
        let (canonical, checked) = match Self::contained(root, path) {
            Ok(c) => c,
            Err(outcome) => return outcome,
        };
        let file = match std::fs::File::open(&canonical) {
            Ok(f) => f,
            Err(e) => return ReadOutcome::Error(e.to_string()),
        };
        match file.metadata() {
            Ok(opened) if opened.is_file() && same_file(&opened, &checked) => {}
            Ok(_) => return ReadOutcome::Refused,
            Err(e) => return ReadOutcome::Error(e.to_string()),
        }
        let mut bytes = Vec::new();
        if let Err(e) = file.take(max.saturating_add(1)).read_to_end(&mut bytes) {
            return ReadOutcome::Error(e.to_string());
        }
        if bytes.len() as u64 > max {
            if !head {
                return ReadOutcome::TooLarge;
            }
            bytes.truncate(usize::try_from(max).unwrap_or(usize::MAX));
        }
        ReadOutcome::Bytes(bytes)
    }
}

/// Whether the opened handle is the file that passed the containment check,
/// so a path swapped for a symlink between the check and the open is refused.
#[cfg(unix)]
fn same_file(opened: &std::fs::Metadata, checked: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    opened.dev() == checked.dev() && opened.ino() == checked.ino()
}

#[cfg(not(unix))]
fn same_file(_opened: &std::fs::Metadata, _checked: &std::fs::Metadata) -> bool {
    true
}

impl ImportFs for FsImportFs {
    fn home(&self) -> Option<PathBuf> {
        self.home.clone()
    }

    fn env(&self, key: &str) -> Option<OsString> {
        if self.use_env {
            std::env::var_os(key)
        } else {
            None
        }
    }

    fn canonicalize(&self, p: &Path) -> Option<PathBuf> {
        std::fs::canonicalize(p).ok()
    }

    fn read_capped(&self, root: &Path, path: &Path, max: u64) -> ReadOutcome {
        Self::read(root, path, max, false)
    }

    fn read_head(&self, root: &Path, path: &Path, max: u64) -> ReadOutcome {
        Self::read(root, path, max, true)
    }

    fn list_dir(&self, dir: &Path, max: usize) -> Vec<DirEntryInfo> {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        entries
            .filter_map(Result::ok)
            .take(max)
            .filter_map(|entry| {
                let meta = std::fs::symlink_metadata(entry.path()).ok()?;
                let kind = if meta.file_type().is_symlink() {
                    EntryKind::Symlink
                } else if meta.is_dir() {
                    EntryKind::Dir
                } else {
                    EntryKind::File
                };
                Some(DirEntryInfo {
                    name: entry.file_name().to_string_lossy().into_owned(),
                    kind,
                })
            })
            .collect()
    }

    fn resolve_dir_link(&self, link: &Path) -> Option<PathBuf> {
        std::fs::read_link(link).ok()?;
        let target = std::fs::canonicalize(link).ok()?;
        std::fs::metadata(&target)
            .ok()
            .filter(std::fs::Metadata::is_dir)
            .map(|_| target)
    }
}

/// An in-memory [`ImportFs`] for tests. Paths are used as given (they are
/// treated as already canonical) unless `links` maps them elsewhere.
#[derive(Debug, Clone, Default)]
pub struct FakeImportFs {
    /// The home directory.
    pub home: Option<PathBuf>,
    /// Environment variables.
    pub env: BTreeMap<String, OsString>,
    /// File contents by path.
    pub files: BTreeMap<PathBuf, Vec<u8>>,
    /// Directories that exist.
    pub dirs: Vec<PathBuf>,
    /// Symlinks: link path to target path.
    pub links: BTreeMap<PathBuf, PathBuf>,
}

impl FakeImportFs {
    /// A fake with `home` and nothing else.
    #[must_use]
    pub fn with_home(home: &Path) -> Self {
        Self {
            home: Some(home.to_path_buf()),
            ..Self::default()
        }
    }

    /// Adds a file and its parent directories.
    #[must_use]
    pub fn file(mut self, path: impl Into<PathBuf>, body: impl Into<Vec<u8>>) -> Self {
        let path = path.into();
        if let Some(parent) = path.parent() {
            self = self.dir(parent.to_path_buf());
        }
        self.files.insert(path, body.into());
        self
    }

    /// Adds a directory and its parents.
    #[must_use]
    pub fn dir(mut self, path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        for ancestor in path.ancestors() {
            if ancestor.as_os_str().is_empty() || self.dirs.iter().any(|d| d == ancestor) {
                continue;
            }
            self.dirs.push(ancestor.to_path_buf());
        }
        self
    }

    /// Adds a symlink.
    #[must_use]
    pub fn link(mut self, link: impl Into<PathBuf>, target: impl Into<PathBuf>) -> Self {
        let link = link.into();
        if let Some(parent) = link.parent() {
            self = self.dir(parent.to_path_buf());
        }
        self.links.insert(link, target.into());
        self
    }

    fn resolve(&self, p: &Path) -> PathBuf {
        let mut out = PathBuf::new();
        for component in p.components() {
            out.push(component);
            if let Some(target) = self.links.get(&out) {
                out.clone_from(target);
            }
        }
        out
    }

    fn exists(&self, p: &Path) -> bool {
        self.files.contains_key(p) || self.dirs.iter().any(|d| d == p)
    }

    fn read(&self, root: &Path, path: &Path, max: u64, head: bool) -> ReadOutcome {
        let resolved = self.resolve(path);
        let root = self.resolve(root);
        if !self.exists(&resolved) {
            return if self.links.contains_key(path) {
                ReadOutcome::Refused
            } else {
                ReadOutcome::Missing
            };
        }
        if !resolved.starts_with(&root) {
            return ReadOutcome::Refused;
        }
        let Some(bytes) = self.files.get(&resolved) else {
            return ReadOutcome::Refused;
        };
        if bytes.len() as u64 > max {
            if head {
                let cut = usize::try_from(max).unwrap_or(usize::MAX);
                return ReadOutcome::Bytes(bytes.iter().take(cut).copied().collect());
            }
            return ReadOutcome::TooLarge;
        }
        ReadOutcome::Bytes(bytes.clone())
    }
}

impl ImportFs for FakeImportFs {
    fn home(&self) -> Option<PathBuf> {
        self.home.clone()
    }

    fn env(&self, key: &str) -> Option<OsString> {
        self.env.get(key).cloned()
    }

    fn canonicalize(&self, p: &Path) -> Option<PathBuf> {
        let resolved = self.resolve(p);
        self.exists(&resolved).then_some(resolved)
    }

    fn read_capped(&self, root: &Path, path: &Path, max: u64) -> ReadOutcome {
        self.read(root, path, max, false)
    }

    fn read_head(&self, root: &Path, path: &Path, max: u64) -> ReadOutcome {
        self.read(root, path, max, true)
    }

    fn list_dir(&self, dir: &Path, max: usize) -> Vec<DirEntryInfo> {
        let dir = self.resolve(dir);
        let mut out: Vec<DirEntryInfo> = Vec::new();
        let mut push = |path: &Path, kind: EntryKind| {
            if path.parent() == Some(dir.as_path()) {
                if let Some(name) = path.file_name() {
                    out.push(DirEntryInfo {
                        name: name.to_string_lossy().into_owned(),
                        kind,
                    });
                }
            }
        };
        for path in self.files.keys() {
            push(path, EntryKind::File);
        }
        for path in &self.dirs {
            push(path, EntryKind::Dir);
        }
        for path in self.links.keys() {
            push(path, EntryKind::Symlink);
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out.truncate(max);
        out
    }

    fn resolve_dir_link(&self, link: &Path) -> Option<PathBuf> {
        self.links.get(link)?;
        let target = self.resolve(link);
        self.dirs.contains(&target).then_some(target)
    }
}
