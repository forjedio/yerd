//! Dependencies and builds: which JS package manager a checkout uses, how to
//! install without changing a lockfile, when a worktree may start from a copy
//! of its parent's installed packages, and the build choice.

use std::fmt;
use std::str::FromStr;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, WorktreeErrorReason};

/// Composer's lockfile.
pub const COMPOSER_LOCKFILE: &str = "composer.lock";
/// The file Composer rewrites at the end of an install.
pub const COMPOSER_INSTALL_MARKER: &str = "vendor/composer/installed.json";
/// The Composer arguments that install what `composer.lock` names.
pub const COMPOSER_INSTALL_ARGS: &[&str] = &["install", "--no-interaction", "--no-ansi"];

/// A JS package manager, told apart by its lockfile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PackageManager {
    /// npm.
    Npm,
    /// pnpm.
    Pnpm,
    /// Yarn 1.
    YarnClassic,
    /// Yarn 2 and later.
    YarnBerry,
    /// Bun.
    Bun,
}

impl PackageManager {
    /// The package manager whose lockfile the checkout has. `has_file` answers
    /// for a file name in the project root and `yarn_lock` is the text of
    /// `yarn.lock`. npm comes last, since a stray `package-lock.json` is the
    /// usual leftover of a project that moved to another manager. `None` when
    /// there is no lockfile.
    #[must_use]
    pub fn detect(has_file: impl Fn(&str) -> bool, yarn_lock: Option<&str>) -> Option<Self> {
        let yarn = match yarn_lock {
            Some(text) if text.lines().any(|line| line.starts_with("__metadata:")) => {
                Self::YarnBerry
            }
            _ => Self::YarnClassic,
        };
        [Self::Bun, Self::Pnpm, yarn, Self::Npm]
            .into_iter()
            .find(|manager| manager.lockfiles().iter().any(|name| has_file(name)))
    }

    /// The executable's name.
    #[must_use]
    pub fn program(self) -> &'static str {
        match self {
            Self::Npm => "npm",
            Self::Pnpm => "pnpm",
            Self::YarnClassic | Self::YarnBerry => "yarn",
            Self::Bun => "bun",
        }
    }

    /// The lockfile names, in the order the manager prefers them: npm ignores
    /// `package-lock.json` when there is an `npm-shrinkwrap.json`.
    #[must_use]
    pub fn lockfiles(self) -> &'static [&'static str] {
        match self {
            Self::Npm => &["npm-shrinkwrap.json", "package-lock.json"],
            Self::Pnpm => &["pnpm-lock.yaml"],
            Self::YarnClassic | Self::YarnBerry => &["yarn.lock"],
            Self::Bun => &["bun.lock", "bun.lockb"],
        }
    }

    /// The path whose modification time says when packages were last installed.
    /// Bun writes no marker file, so its folder stands in.
    #[must_use]
    pub fn install_marker(self) -> &'static str {
        match self {
            Self::Npm => "node_modules/.package-lock.json",
            Self::Pnpm => "node_modules/.modules.yaml",
            Self::YarnClassic => "node_modules/.yarn-integrity",
            Self::YarnBerry => "node_modules/.yarn-state.yml",
            Self::Bun => "node_modules",
        }
    }

    /// The arguments that install exactly what the lockfile names, so the
    /// worktree stays clean. `None` when no install is needed: `npm ci` deletes
    /// `node_modules` first, which would throw away a seeded copy.
    #[must_use]
    pub fn install_args(self, seeded: bool) -> Option<&'static [&'static str]> {
        match self {
            Self::Npm if seeded => None,
            Self::Npm => Some(&["ci"]),
            Self::Pnpm | Self::YarnClassic | Self::Bun => Some(&["install", "--frozen-lockfile"]),
            Self::YarnBerry => Some(&["install", "--immutable"]),
        }
    }
}

/// Whether a worktree may start from a copy of its parent's installed
/// packages: both lockfiles exist and are byte-identical, and the parent's
/// install marker is not older than its lockfile, so what is installed matches
/// it.
#[must_use]
pub fn should_seed(
    parent_lock: Option<&[u8]>,
    worktree_lock: Option<&[u8]>,
    parent_lock_modified: Option<SystemTime>,
    parent_marker_modified: Option<SystemTime>,
) -> bool {
    let same_lock = parent_lock.is_some() && parent_lock == worktree_lock;
    let installed = matches!(
        (parent_lock_modified, parent_marker_modified),
        (Some(lock), Some(marker)) if marker >= lock
    );
    same_lock && installed
}

/// The `package.json` scripts a `script:` build may run.
pub const BUILD_SCRIPTS: [&str; 5] = ["build", "prod", "build:prod", "build-prod", "production"];

const SCRIPT_PREFIX: &str = "script:";
const WORKER_PREFIX: &str = "worker:";

/// How a worktree's frontend assets are built.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum WorktreeBuild {
    /// Nothing when the worktree has an automatic Vite process, else the
    /// `build` script when there is one.
    #[default]
    Auto,
    /// Do not build.
    Skip,
    /// Run this `package.json` script, one of [`BUILD_SCRIPTS`].
    Script(String),
    /// Start this copied process instead of building.
    Worker(String),
}

impl fmt::Display for WorktreeBuild {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Auto => f.write_str("auto"),
            Self::Skip => f.write_str("skip"),
            Self::Script(name) => write!(f, "{SCRIPT_PREFIX}{name}"),
            Self::Worker(name) => write!(f, "{WORKER_PREFIX}{name}"),
        }
    }
}

impl FromStr for WorktreeBuild {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = |reason| CoreError::InvalidWorktree {
            input: s.to_owned(),
            reason,
        };
        if let Some(name) = s.strip_prefix(SCRIPT_PREFIX) {
            return if BUILD_SCRIPTS.contains(&name) {
                Ok(Self::Script(name.to_owned()))
            } else {
                Err(err(WorktreeErrorReason::ScriptNotAllowed))
            };
        }
        if let Some(name) = s.strip_prefix(WORKER_PREFIX) {
            return match crate::site_process::validate_name(name) {
                Ok(()) => Ok(Self::Worker(name.to_owned())),
                Err(_) => Err(err(WorktreeErrorReason::InvalidWorkerName)),
            };
        }
        match s {
            "auto" => Ok(Self::Auto),
            "skip" => Ok(Self::Skip),
            _ => Err(err(WorktreeErrorReason::UnknownBuild)),
        }
    }
}

impl TryFrom<String> for WorktreeBuild {
    type Error = CoreError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<WorktreeBuild> for String {
    fn from(build: WorktreeBuild) -> Self {
        build.to_string()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn detect_table() {
        type Case<'a> = (&'a [&'a str], Option<&'a str>, Option<PackageManager>);
        let classic = Some("# yarn lockfile v1\n\nvite@^5:\n");
        let berry = Some("# generated\n\n__metadata:\n  version: 8\n");
        let cases: &[Case] = &[
            (&["package-lock.json"], None, Some(PackageManager::Npm)),
            (&["npm-shrinkwrap.json"], None, Some(PackageManager::Npm)),
            (&["pnpm-lock.yaml"], None, Some(PackageManager::Pnpm)),
            (&["yarn.lock"], classic, Some(PackageManager::YarnClassic)),
            (&["yarn.lock"], berry, Some(PackageManager::YarnBerry)),
            (&["bun.lock"], None, Some(PackageManager::Bun)),
            (&["bun.lockb"], None, Some(PackageManager::Bun)),
            (
                &["package-lock.json", "pnpm-lock.yaml"],
                None,
                Some(PackageManager::Pnpm),
            ),
            (&["package.json"], None, None),
        ];
        assert_eq!(
            PackageManager::Npm.lockfiles().first(),
            Some(&"npm-shrinkwrap.json")
        );
        for (files, yarn_lock, want) in cases {
            let got = PackageManager::detect(|name| files.contains(&name), *yarn_lock);
            assert_eq!(got, *want, "{files:?}");
        }
    }

    #[test]
    fn install_args_table() {
        let frozen: &[&str] = &["install", "--frozen-lockfile"];
        let cases: &[(PackageManager, bool, Option<&[&str]>)] = &[
            (PackageManager::Npm, false, Some(&["ci"])),
            (PackageManager::Npm, true, None),
            (PackageManager::Pnpm, true, Some(frozen)),
            (PackageManager::YarnClassic, false, Some(frozen)),
            (
                PackageManager::YarnBerry,
                false,
                Some(&["install", "--immutable"]),
            ),
            (PackageManager::Bun, true, Some(frozen)),
        ];
        for (manager, seeded, want) in cases {
            assert_eq!(manager.install_args(*seeded), *want, "{manager:?}");
        }
    }

    #[test]
    fn should_seed_table() {
        let at = |secs| Some(SystemTime::UNIX_EPOCH + Duration::from_secs(secs));
        let a: Option<&[u8]> = Some(b"a");
        let b: Option<&[u8]> = Some(b"b");
        let cases = [
            ("identical and fresh", a, a, at(1), at(2), true),
            ("same time", a, a, at(1), at(1), true),
            ("stale install", a, a, at(2), at(1), false),
            ("lockfiles differ", a, b, at(1), at(2), false),
            ("never installed", a, a, at(1), None, false),
            ("no lockfiles", None, None, None, at(1), false),
            ("worktree has none", a, None, at(1), at(2), false),
        ];
        for (label, parent, worktree, lock, marker, want) in cases {
            assert_eq!(should_seed(parent, worktree, lock, marker), want, "{label}");
        }
    }

    #[test]
    fn build_round_trips_through_its_spelling() {
        let cases = [
            ("auto", WorktreeBuild::Auto),
            ("skip", WorktreeBuild::Skip),
            (
                "script:build:prod",
                WorktreeBuild::Script("build:prod".to_owned()),
            ),
            ("worker:vite", WorktreeBuild::Worker("vite".to_owned())),
        ];
        for (text, build) in cases {
            assert_eq!(text.parse(), Ok(build.clone()));
            let json = format!("\"{text}\"");
            assert_eq!(serde_json::to_string(&build).unwrap(), json);
            assert_eq!(serde_json::from_str::<WorktreeBuild>(&json).unwrap(), build);
        }
    }

    #[test]
    fn build_errors_table() {
        let cases = [
            ("", WorktreeErrorReason::UnknownBuild),
            ("build", WorktreeErrorReason::UnknownBuild),
            ("script:deploy", WorktreeErrorReason::ScriptNotAllowed),
            ("script:", WorktreeErrorReason::ScriptNotAllowed),
            ("worker:", WorktreeErrorReason::InvalidWorkerName),
            ("worker:A b", WorktreeErrorReason::InvalidWorkerName),
        ];
        for (text, reason) in cases {
            let want = CoreError::InvalidWorktree {
                input: text.to_owned(),
                reason,
            };
            assert_eq!(text.parse::<WorktreeBuild>(), Err(want), "{text:?}");
        }
    }
}
