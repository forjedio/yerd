//! Decisions about a worktree: what a reconcile pass does, which database it
//! gets, and what goes in its `.env`.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::git::GitWorktree;
use super::names::slug;
use super::WorktreeState;
use crate::dotenv::env_value;
use crate::error::{CoreError, WorktreeErrorReason};

/// A registered worktree as a reconcile pass sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct RegisteredWorktree {
    /// The registry key: the canonical folder path.
    pub path: PathBuf,
    /// The branch stored at the last pass.
    pub branch: String,
    /// The stored state.
    pub state: WorktreeState,
    /// Whether Yerd created the site link that serves it.
    pub link_created: bool,
    /// Whether its folder exists.
    pub folder_present: bool,
    /// Whether git's admin directory for it holds Yerd's marker file.
    pub marker_present: bool,
    /// Whether a job holds the path. A busy worktree is left to its job.
    pub busy: bool,
}

/// Everything a reconcile pass of one repository decides from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReconcileInput<'a> {
    /// The parsed `git worktree list`, or `None` when the main checkout is not
    /// reachable.
    pub listed: Option<&'a [GitWorktree]>,
    /// The repository's registered worktrees.
    pub registered: &'a [RegisteredWorktree],
    /// Whether the repository has had a successful scan before.
    pub scanned_before: bool,
    /// Whether a site is served from the main checkout.
    pub has_parent: bool,
    /// Whether an `add` job holds the repository while git runs, so an unknown
    /// entry may be that job's.
    pub repo_busy: bool,
}

/// One thing a reconcile pass has to do. Worktrees that need nothing, such as
/// one whose parent site is gone, produce no action and stay served.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconcileAction {
    /// The repository's first scan: serve it and mark it as needing setup.
    Register {
        /// The worktree's folder.
        path: PathBuf,
        /// Its branch, `None` when detached.
        branch: Option<String>,
    },
    /// A new worktree: wait for a stable HEAD, then register and provision it.
    Provision {
        /// The worktree's folder.
        path: PathBuf,
        /// Its branch, `None` when detached.
        branch: Option<String>,
    },
    /// The folder is gone: stop serving it and keep every setting.
    MarkMissing {
        /// The registry key.
        path: PathBuf,
    },
    /// The folder is back: serve it again with its settings.
    Restore {
        /// The registry key.
        path: PathBuf,
    },
    /// Git no longer lists it: remove the registry entry.
    Forget {
        /// The registry key.
        path: PathBuf,
        /// Whether Yerd created the link, so the site and its settings go too.
        /// Otherwise only what Yerd added to the site is undone.
        purge_site: bool,
    },
    /// A completed `git worktree add` whose job died: carry on with it.
    ResumeAdding {
        /// The registry key.
        path: PathBuf,
    },
    /// An unfinished `git worktree add` whose job died: finish the rollback.
    RollBackAdding {
        /// The registry key.
        path: PathBuf,
    },
    /// Its provisioning job died: mark it failed, resumable with `setup`.
    MarkInterrupted {
        /// The registry key.
        path: PathBuf,
    },
    /// Another branch is checked out in it now.
    UpdateBranch {
        /// The registry key.
        path: PathBuf,
        /// The branch to store.
        branch: String,
    },
}

/// What one reconcile pass of a repository does.
///
/// Nothing happens when git could not list the worktrees, so an unplugged disk
/// never loses settings. Registered worktrees come first, in the order given,
/// then new ones in git's order. A new worktree is only picked up while its
/// folder exists and the repository has a parent site. The caller waits for an
/// entry to stop changing before acting on [`ReconcileAction::Provision`],
/// [`ReconcileAction::ResumeAdding`] and [`ReconcileAction::RollBackAdding`].
///
/// `folder_exists` is asked only about worktrees that are not registered.
#[must_use]
pub fn plan_reconcile(
    input: &ReconcileInput<'_>,
    folder_exists: impl Fn(&Path) -> bool,
) -> Vec<ReconcileAction> {
    let Some(listed) = input.listed else {
        return Vec::new();
    };
    let worktrees = listed.get(1..).unwrap_or_default();
    let mut actions = Vec::new();
    let mut readded = BTreeSet::new();
    for entry in input.registered.iter().filter(|entry| !entry.busy) {
        let git = worktrees.iter().find(|w| w.path == entry.path);
        let adding = entry.state == WorktreeState::Adding;
        match git {
            Some(git) if adding || entry.marker_present => {
                actions.extend(listed_action(entry, git));
                actions.extend(branch_update(entry, git));
            }
            _ => {
                readded.insert(entry.path.as_path());
                actions.push(ReconcileAction::Forget {
                    path: entry.path.clone(),
                    purge_site: entry.link_created,
                });
            }
        }
    }
    if !input.has_parent || input.repo_busy {
        return actions;
    }
    let is_new = |w: &&GitWorktree| {
        readded.contains(w.path.as_path())
            || !input.registered.iter().any(|entry| entry.path == w.path)
    };
    for worktree in worktrees
        .iter()
        .filter(is_new)
        .filter(|w| folder_exists(&w.path))
    {
        let path = worktree.path.clone();
        let branch = worktree.branch.clone();
        actions.push(if input.scanned_before {
            ReconcileAction::Provision { path, branch }
        } else {
            ReconcileAction::Register { path, branch }
        });
    }
    actions
}

/// The action for a registered worktree git still lists.
fn listed_action(entry: &RegisteredWorktree, git: &GitWorktree) -> Option<ReconcileAction> {
    let path = entry.path.clone();
    match (entry.state, entry.folder_present) {
        (WorktreeState::Adding, _) if git.is_initializing() => {
            Some(ReconcileAction::RollBackAdding { path })
        }
        (WorktreeState::Missing, true) => Some(ReconcileAction::Restore { path }),
        (WorktreeState::Missing, false)
        | (WorktreeState::Ready | WorktreeState::Failed | WorktreeState::NeedsSetup, true) => None,
        (_, false) => Some(ReconcileAction::MarkMissing { path }),
        (WorktreeState::Adding, true) => Some(ReconcileAction::ResumeAdding { path }),
        (WorktreeState::Pending | WorktreeState::Provisioned, true) => {
            Some(ReconcileAction::MarkInterrupted { path })
        }
    }
}

/// Git reports no branch while detached, for example during a rebase, so the
/// stored one is kept then.
fn branch_update(entry: &RegisteredWorktree, git: &GitWorktree) -> Option<ReconcileAction> {
    let branch = git.branch.as_ref().filter(|b| **b != entry.branch)?;
    Some(ReconcileAction::UpdateBranch {
        path: entry.path.clone(),
        branch: branch.clone(),
    })
}

/// How a worktree gets its database.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum WorktreeDbMode {
    /// Use the parent's database.
    Share,
    /// Share, clone or create empty by comparing migrations; see
    /// [`resolve_auto`].
    Auto,
    /// A new empty database, then migrate.
    Empty,
    /// A copy of the main checkout's database, then migrate.
    CloneMain,
    /// A copy of the database of the worktree on this branch, then migrate.
    CloneBranch(String),
    /// The database kept from an earlier worktree of this branch.
    Reuse,
    /// Drop the isolated database, create it again and migrate.
    Reset,
    /// A fresh database, then migrate and seed.
    Reseed,
}

const CLONE_PREFIX: &str = "clone-";

impl fmt::Display for WorktreeDbMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Share => f.write_str("share"),
            Self::Auto => f.write_str("auto"),
            Self::Empty => f.write_str("empty"),
            Self::CloneMain => f.write_str("clone-main"),
            Self::CloneBranch(branch) => write!(f, "{CLONE_PREFIX}{branch}"),
            Self::Reuse => f.write_str("reuse"),
            Self::Reset => f.write_str("reset"),
            Self::Reseed => f.write_str("reseed"),
        }
    }
}

impl FromStr for WorktreeDbMode {
    type Err = CoreError;

    /// `clone-main` always means the main checkout, whatever its branch.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "share" => Ok(Self::Share),
            "auto" => Ok(Self::Auto),
            "empty" => Ok(Self::Empty),
            "clone-main" => Ok(Self::CloneMain),
            "reuse" => Ok(Self::Reuse),
            "reset" => Ok(Self::Reset),
            "reseed" => Ok(Self::Reseed),
            _ => s
                .strip_prefix(CLONE_PREFIX)
                .filter(|branch| !branch.trim().is_empty())
                .map(|branch| Self::CloneBranch(branch.to_owned()))
                .ok_or_else(|| CoreError::InvalidWorktree {
                    input: s.to_owned(),
                    reason: WorktreeErrorReason::UnknownDatabaseMode,
                }),
        }
    }
}

impl TryFrom<String> for WorktreeDbMode {
    type Error = CoreError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<WorktreeDbMode> for String {
    fn from(mode: WorktreeDbMode) -> Self {
        mode.to_string()
    }
}

/// What [`WorktreeDbMode::Auto`] means for two checkouts, comparing the file
/// names of their migrations: identical shares the parent's database, a
/// worktree with only extra migrations clones it, and one missing any of the
/// parent's gets an empty database.
#[must_use]
pub fn resolve_auto(parent: &BTreeSet<String>, worktree: &BTreeSet<String>) -> WorktreeDbMode {
    if parent == worktree {
        WorktreeDbMode::Share
    } else if parent.is_subset(worktree) {
        WorktreeDbMode::CloneMain
    } else {
        WorktreeDbMode::Empty
    }
}

/// A Laravel database driver for a server Yerd can isolate databases on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlDriver {
    /// `mysql`.
    MySql,
    /// `mariadb`.
    MariaDb,
    /// `pgsql`.
    Postgres,
}

impl SqlDriver {
    /// The `DB_CONNECTION` spelling.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MySql => "mysql",
            Self::MariaDb => "mariadb",
            Self::Postgres => "pgsql",
        }
    }

    /// The port Laravel uses when `DB_PORT` is not set.
    #[must_use]
    pub fn default_port(self) -> u16 {
        match self {
            Self::MySql | Self::MariaDb => 3306,
            Self::Postgres => 5432,
        }
    }

    /// Whether both speak the same protocol. Laravel's `mysql` driver also
    /// talks to `MariaDB` servers, and the reverse.
    #[must_use]
    pub fn is_compatible(self, other: Self) -> bool {
        (self == Self::Postgres) == (other == Self::Postgres)
    }
}

/// The server database an `.env` points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlConnection {
    /// The driver.
    pub driver: SqlDriver,
    /// `DB_HOST`, or `127.0.0.1`.
    pub host: String,
    /// `DB_PORT`, or the driver's default.
    pub port: u16,
    /// `DB_DATABASE`.
    pub database: String,
}

impl SqlConnection {
    /// Whether the host is this machine.
    #[must_use]
    pub fn is_local(&self) -> bool {
        ["127.0.0.1", "localhost", "::1", "[::1]"]
            .iter()
            .any(|host| self.host.eq_ignore_ascii_case(host))
    }
}

impl fmt::Display for SqlConnection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} database {:?} on {}:{}",
            self.driver.as_str(),
            self.database,
            self.host,
            self.port
        )
    }
}

/// Why Yerd cannot tell which database an `.env` points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnsupportedDatabase {
    /// This URL key is set, which overrides the other keys.
    Url(&'static str),
    /// `DB_SOCKET` is set, which overrides the host and port.
    Socket,
    /// `DB_HOST` is `localhost` for `MySQL` or `MariaDB`, which PHP reaches
    /// through its own default socket rather than `DB_PORT`.
    LocalhostSocket,
    /// This key's value refers to another variable.
    Interpolated(&'static str),
    /// `DB_CONNECTION` is not set, so the default depends on the project.
    NoConnection,
    /// `DB_CONNECTION` names a driver Yerd does not know.
    UnknownDriver(String),
    /// `DB_DATABASE` is not set for a server connection.
    NoDatabase,
    /// `DB_PORT` is not a port number.
    InvalidPort(String),
    /// An in-memory `SQLite` database.
    InMemory,
}

impl fmt::Display for UnsupportedDatabase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Url(key) => write!(f, "a database set by {key}"),
            Self::Socket => f.write_str("a database set by DB_SOCKET"),
            Self::LocalhostSocket => f.write_str(
                "the DB_HOST localhost, which PHP connects to through a socket (set DB_HOST=127.0.0.1 to use DB_PORT)",
            ),
            Self::Interpolated(key) => write!(f, "a {key} that refers to another variable"),
            Self::NoConnection => f.write_str("no DB_CONNECTION"),
            Self::UnknownDriver(driver) => write!(f, "the unsupported driver {driver:?}"),
            Self::NoDatabase => f.write_str("no DB_DATABASE"),
            Self::InvalidPort(port) => write!(f, "the invalid DB_PORT {port:?}"),
            Self::InMemory => f.write_str("an in-memory SQLite database"),
        }
    }
}

/// The database a `.env` points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvDatabase {
    /// A `SQLite` file, with `DB_DATABASE` when it is set.
    Sqlite(Option<String>),
    /// A server database.
    Sql(SqlConnection),
    /// Something Yerd cannot isolate or check.
    Unsupported(UnsupportedDatabase),
}

impl fmt::Display for EnvDatabase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(Some(path)) => write!(f, "the SQLite file {path:?}"),
            Self::Sqlite(None) => f.write_str("the default SQLite file"),
            Self::Sql(connection) => connection.fmt(f),
            Self::Unsupported(reason) => reason.fmt(f),
        }
    }
}

/// The database `env` (the text of a `.env` file) points at, as Laravel reads
/// it. `DATABASE_URL` counts as well as `DB_URL` because Laravel used that name
/// before version 11.
#[must_use]
pub fn parent_database(env: &str) -> EnvDatabase {
    read_database(env).unwrap_or_else(EnvDatabase::Unsupported)
}

fn read_database(env: &str) -> Result<EnvDatabase, UnsupportedDatabase> {
    for key in ["DB_URL", "DATABASE_URL"] {
        if setting(env, key).is_some() {
            return Err(UnsupportedDatabase::Url(key));
        }
    }
    let connection = literal(env, "DB_CONNECTION")?.ok_or(UnsupportedDatabase::NoConnection)?;
    let database = literal(env, "DB_DATABASE")?;
    let driver = match connection.as_ref() {
        "sqlite" => {
            return match database {
                Some(path) if path.contains(":memory:") || path.contains("mode=memory") => {
                    Err(UnsupportedDatabase::InMemory)
                }
                path => Ok(EnvDatabase::Sqlite(path.map(Cow::into_owned))),
            };
        }
        "mysql" => SqlDriver::MySql,
        "mariadb" => SqlDriver::MariaDb,
        "pgsql" => SqlDriver::Postgres,
        other => return Err(UnsupportedDatabase::UnknownDriver(other.to_owned())),
    };
    if driver != SqlDriver::Postgres && setting(env, "DB_SOCKET").is_some() {
        return Err(UnsupportedDatabase::Socket);
    }
    let host = literal(env, "DB_HOST")?.unwrap_or(Cow::Borrowed("127.0.0.1"));
    if driver != SqlDriver::Postgres && host.eq_ignore_ascii_case("localhost") {
        return Err(UnsupportedDatabase::LocalhostSocket);
    }
    let port = match literal(env, "DB_PORT")? {
        Some(port) => port
            .parse()
            .map_err(|_| UnsupportedDatabase::InvalidPort(port.into_owned()))?,
        None => driver.default_port(),
    };
    Ok(EnvDatabase::Sql(SqlConnection {
        driver,
        host: host.into_owned(),
        port,
        database: database
            .ok_or(UnsupportedDatabase::NoDatabase)?
            .into_owned(),
    }))
}

/// The value of `key`, treating Laravel's spellings of null and empty as
/// absent.
fn setting<'a>(env: &'a str, key: &str) -> Option<Cow<'a, str>> {
    env_value(env, key).filter(|value| {
        !["", "null", "(null)", "empty", "(empty)"]
            .iter()
            .any(|blank| value.eq_ignore_ascii_case(blank))
    })
}

fn literal<'a>(
    env: &'a str,
    key: &'static str,
) -> Result<Option<Cow<'a, str>>, UnsupportedDatabase> {
    match setting(env, key) {
        Some(value) if value.contains("${") => Err(UnsupportedDatabase::Interpolated(key)),
        value => Ok(value),
    }
}

/// Laravel's `SQLite` file when `DB_DATABASE` is not set.
const DEFAULT_SQLITE: &str = "database/database.sqlite";

/// Where a worktree's `SQLite` database goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlitePlacement {
    /// The worktree has its own file.
    Own {
        /// The parent's file to copy from.
        source: PathBuf,
        /// The worktree's file.
        target: PathBuf,
        /// Whether `DB_DATABASE` has to be rewritten to `target`.
        rewrite_env: bool,
    },
    /// The file stays shared, because it lives outside the parent checkout or
    /// its absolute path cannot be rewritten.
    Shared {
        /// The shared file.
        path: PathBuf,
    },
}

/// Places a worktree's `SQLite` file for the `DB_DATABASE` value `value`.
///
/// A relative or absent value is kept and resolves to the same place in the
/// worktree. An absolute path inside the parent checkout moves to the matching
/// worktree path, unless `env_tracked` says the `.env` is committed and may not
/// be edited. Any path outside the parent checkout is left alone.
#[must_use]
pub fn sqlite_placement(
    value: Option<&str>,
    parent_root: &Path,
    worktree_root: &Path,
    env_tracked: bool,
) -> SqlitePlacement {
    let path = Path::new(value.unwrap_or(DEFAULT_SQLITE));
    let absolute = path.is_absolute();
    let full = normalise(&parent_root.join(path));
    let already_own = absolute
        .then(|| full.strip_prefix(worktree_root).ok())
        .flatten();
    if let Some(inside) = already_own {
        return SqlitePlacement::Own {
            source: parent_root.join(inside),
            target: full.clone(),
            rewrite_env: false,
        };
    }
    match full.strip_prefix(parent_root) {
        Ok(inside) if !absolute || !env_tracked => SqlitePlacement::Own {
            source: full.clone(),
            target: worktree_root.join(inside),
            rewrite_env: absolute,
        },
        _ => SqlitePlacement::Shared { path: full },
    }
}

/// `path` with `.` and `..` resolved without touching the disk.
fn normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// The database a worktree's `.env` must point at before artisan may run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedDatabase<'a> {
    /// The isolated database Yerd recorded.
    Sql {
        /// The recorded service's driver.
        driver: SqlDriver,
        /// The port that service listens on.
        port: u16,
        /// The recorded database name.
        database: &'a str,
    },
    /// Any `SQLite` file inside the worktree.
    Sqlite,
}

/// The `.env` points at a database other than the worktree's own, so
/// migrations must not run.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(".env points at {found}, not at this worktree's own database")]
pub struct UnexpectedDatabase {
    /// What the `.env` points at.
    pub found: EnvDatabase,
}

/// Checks, from the `.env` text as it is right now, that migrations would run
/// on the worktree's own database.
///
/// Paths are compared as written. A caller that has to rule out a `SQLite` path
/// leaving the worktree through a symlink resolves it first.
///
/// # Errors
///
/// Returns [`UnexpectedDatabase`] naming what was found instead.
pub fn guard_database(
    env: &str,
    expected: ExpectedDatabase<'_>,
    worktree_root: &Path,
) -> Result<(), UnexpectedDatabase> {
    let found = parent_database(env);
    let matches = match (&found, expected) {
        (
            EnvDatabase::Sql(connection),
            ExpectedDatabase::Sql {
                driver,
                port,
                database,
            },
        ) => {
            connection.is_local()
                && connection.driver.is_compatible(driver)
                && connection.port == port
                && connection.database == database
        }
        (EnvDatabase::Sqlite(path), ExpectedDatabase::Sqlite) => {
            let path = path.as_deref().unwrap_or(DEFAULT_SQLITE);
            normalise(&worktree_root.join(path)).starts_with(worktree_root)
        }
        _ => false,
    };
    if matches {
        Ok(())
    } else {
        Err(UnexpectedDatabase { found })
    }
}

/// The values a project's env overrides can refer to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvOverrideContext<'a> {
    /// `{{domain}}`: the worktree's full domain (`feature-a.shop.test`).
    /// `{{site}}` is the same with every separator turned into `_`, which is
    /// safe in a database name.
    pub domain: &'a str,
    /// `{{scheme}}`: `https` when set, else `http`.
    pub secure: bool,
    /// `{{branch}}`: the worktree's label (`feature-a`).
    pub label: &'a str,
    /// `{{parent}}`: the parent site's name (`shop`).
    pub parent: &'a str,
}

/// `template` with its `{{placeholders}}` filled in.
///
/// # Errors
///
/// Returns [`CoreError::InvalidWorktree`] naming the first unknown
/// placeholder.
pub fn render_env_override(
    template: &str,
    context: &EnvOverrideContext<'_>,
) -> Result<String, CoreError> {
    render(template, |name| match name {
        "domain" => Some(context.domain.to_owned()),
        "scheme" => Some(if context.secure { "https" } else { "http" }.to_owned()),
        "branch" => Some(context.label.to_owned()),
        "parent" => Some(context.parent.to_owned()),
        "site" => Some(slug(context.domain, '_')),
        _ => None,
    })
}

/// Checks that an env override only uses known placeholders.
///
/// # Errors
///
/// Returns [`CoreError::InvalidWorktree`] naming the first unknown one.
pub fn validate_env_override(template: &str) -> Result<(), CoreError> {
    let context = EnvOverrideContext {
        domain: "",
        secure: false,
        label: "",
        parent: "",
    };
    render_env_override(template, &context).map(|_| ())
}

/// Replaces each `{{name}}` with what `lookup` returns. Spaces inside the
/// braces are allowed, and an unclosed `{{` is kept as text.
fn render(template: &str, lookup: impl Fn(&str) -> Option<String>) -> Result<String, CoreError> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some((before, after)) = rest.split_once("{{") {
        let Some((name, tail)) = after.split_once("}}") else {
            break;
        };
        out.push_str(before);
        let value = lookup(name.trim()).ok_or_else(|| CoreError::InvalidWorktree {
            input: format!("{{{{{name}}}}}"),
            reason: WorktreeErrorReason::UnknownPlaceholder,
        })?;
        out.push_str(&value);
        rest = tail;
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    const MAIN: &str = "/code/shop";
    const TREE: &str = "/code/shop/shop-a";

    fn git(path: &str, branch: Option<&str>) -> GitWorktree {
        GitWorktree {
            path: PathBuf::from(path),
            head: Some("abc".to_owned()),
            branch: branch.map(str::to_owned),
            ..GitWorktree::default()
        }
    }

    fn registered(state: WorktreeState) -> RegisteredWorktree {
        RegisteredWorktree {
            path: PathBuf::from(TREE),
            branch: "a".to_owned(),
            state,
            link_created: true,
            folder_present: true,
            marker_present: true,
            busy: false,
        }
    }

    fn plan(
        listed: Option<&[GitWorktree]>,
        entries: &[RegisteredWorktree],
        scanned_before: bool,
        has_parent: bool,
    ) -> Vec<ReconcileAction> {
        let input = ReconcileInput {
            listed,
            registered: entries,
            scanned_before,
            has_parent,
            repo_busy: false,
        };
        plan_reconcile(&input, |_| true)
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn reconcile_registered_worktrees() {
        use WorktreeState::{Adding, Failed, Missing, NeedsSetup, Pending, Provisioned, Ready};

        type Case<'a> = (
            &'a str,
            Option<&'a [GitWorktree]>,
            RegisteredWorktree,
            Vec<ReconcileAction>,
        );

        let tree = || PathBuf::from(TREE);
        let normal = [git(MAIN, Some("main")), git(TREE, Some("a"))];
        let gone = [git(MAIN, Some("main"))];
        let initializing = [
            git(MAIN, Some("main")),
            GitWorktree {
                locked: Some("initializing".to_owned()),
                ..git(TREE, Some("a"))
            },
        ];
        let entry = registered;
        let no_folder = |state| RegisteredWorktree {
            folder_present: false,
            ..registered(state)
        };
        let no_marker = |state| RegisteredWorktree {
            marker_present: false,
            ..registered(state)
        };
        let forget = |purge_site| ReconcileAction::Forget {
            path: tree(),
            purge_site,
        };
        let cases: Vec<Case> = vec![
            ("main not reachable", None, no_folder(Ready), vec![]),
            ("nothing changed", Some(&normal), entry(Ready), vec![]),
            ("failed stays", Some(&normal), entry(Failed), vec![]),
            (
                "needs setup stays",
                Some(&normal),
                entry(NeedsSetup),
                vec![],
            ),
            (
                "folder missing",
                Some(&normal),
                no_folder(Ready),
                vec![ReconcileAction::MarkMissing { path: tree() }],
            ),
            ("still missing", Some(&normal), no_folder(Missing), vec![]),
            (
                "folder back",
                Some(&normal),
                entry(Missing),
                vec![ReconcileAction::Restore { path: tree() }],
            ),
            (
                "no longer listed",
                Some(&gone),
                no_folder(Ready),
                vec![forget(true)],
            ),
            (
                "no longer listed, missing",
                Some(&gone),
                no_folder(Missing),
                vec![forget(true)],
            ),
            (
                "no longer listed, adopted",
                Some(&gone),
                RegisteredWorktree {
                    link_created: false,
                    ..no_folder(Ready)
                },
                vec![forget(false)],
            ),
            (
                "marker missing",
                Some(&normal),
                no_marker(Ready),
                vec![
                    forget(true),
                    ReconcileAction::Provision {
                        path: tree(),
                        branch: Some("a".to_owned()),
                    },
                ],
            ),
            (
                "pending without a job",
                Some(&normal),
                entry(Pending),
                vec![ReconcileAction::MarkInterrupted { path: tree() }],
            ),
            (
                "provisioned without a job",
                Some(&normal),
                entry(Provisioned),
                vec![ReconcileAction::MarkInterrupted { path: tree() }],
            ),
            (
                "busy",
                Some(&gone),
                RegisteredWorktree {
                    busy: true,
                    ..entry(Pending)
                },
                vec![],
            ),
            (
                "adding, complete, no marker yet",
                Some(&normal),
                no_marker(Adding),
                vec![ReconcileAction::ResumeAdding { path: tree() }],
            ),
            (
                "adding, still initializing",
                Some(&initializing),
                no_marker(Adding),
                vec![ReconcileAction::RollBackAdding { path: tree() }],
            ),
            (
                "adding, git never listed it",
                Some(&gone),
                no_marker(Adding),
                vec![forget(true)],
            ),
        ];
        for (label, listed, entry, want) in cases {
            assert_eq!(plan(listed, &[entry], true, true), want, "{label}");
        }
    }

    #[test]
    fn reconcile_parent_gone_keeps_serving() {
        let listed = [
            git(MAIN, Some("main")),
            git(TREE, Some("a")),
            git("/code/new", Some("new")),
        ];
        let entry = registered(WorktreeState::Ready);
        assert_eq!(plan(Some(&listed), &[entry], true, false), vec![]);
    }

    #[test]
    fn reconcile_new_worktrees() {
        let listed = [git(MAIN, Some("main")), git(TREE, None)];
        let path = PathBuf::from(TREE);
        assert_eq!(
            plan(Some(&listed), &[], false, true),
            [ReconcileAction::Register {
                path: path.clone(),
                branch: None
            }]
        );
        assert_eq!(
            plan(Some(&listed), &[], true, true),
            [ReconcileAction::Provision { path, branch: None }]
        );
        let input = ReconcileInput {
            listed: Some(&listed),
            registered: &[],
            scanned_before: true,
            has_parent: true,
            repo_busy: false,
        };
        assert_eq!(plan_reconcile(&input, |_| false), []);
        let busy = ReconcileInput {
            repo_busy: true,
            ..input
        };
        assert_eq!(plan_reconcile(&busy, |_| true), []);
    }

    #[test]
    fn reconcile_updates_the_branch_but_keeps_it_while_detached() {
        let entry = registered(WorktreeState::Ready);
        let switched = [git(MAIN, Some("main")), git(TREE, Some("b"))];
        assert_eq!(
            plan(Some(&switched), std::slice::from_ref(&entry), true, true),
            [ReconcileAction::UpdateBranch {
                path: PathBuf::from(TREE),
                branch: "b".to_owned()
            }]
        );
        let detached = [git(MAIN, Some("main")), git(TREE, None)];
        assert_eq!(plan(Some(&detached), &[entry], true, true), []);
    }

    #[test]
    fn db_mode_round_trips_through_its_spelling() {
        let cases = [
            ("share", WorktreeDbMode::Share),
            ("auto", WorktreeDbMode::Auto),
            ("empty", WorktreeDbMode::Empty),
            ("clone-main", WorktreeDbMode::CloneMain),
            (
                "clone-feature/a",
                WorktreeDbMode::CloneBranch("feature/a".to_owned()),
            ),
            ("reuse", WorktreeDbMode::Reuse),
            ("reset", WorktreeDbMode::Reset),
            ("reseed", WorktreeDbMode::Reseed),
        ];
        for (text, mode) in cases {
            assert_eq!(text.parse(), Ok(mode.clone()));
            assert_eq!(mode.to_string(), text);
            let json = format!("\"{text}\"");
            assert_eq!(serde_json::to_string(&mode).unwrap(), json);
            assert_eq!(serde_json::from_str::<WorktreeDbMode>(&json).unwrap(), mode);
        }
        for bad in ["", "clone", "clone-", "Share", "drop"] {
            assert!(bad.parse::<WorktreeDbMode>().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn resolve_auto_table() {
        type Case<'a> = (&'a [&'a str], &'a [&'a str], WorktreeDbMode);
        let cases: &[Case] = &[
            (&["1", "2"], &["1", "2"], WorktreeDbMode::Share),
            (&[], &[], WorktreeDbMode::Share),
            (&["1"], &["1", "2"], WorktreeDbMode::CloneMain),
            (&["1", "2"], &["1"], WorktreeDbMode::Empty),
            (&["1", "2"], &["1", "3"], WorktreeDbMode::Empty),
        ];
        let set = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect();
        for (parent, worktree, want) in cases {
            assert_eq!(resolve_auto(&set(parent), &set(worktree)), *want);
        }
    }

    fn sql(driver: SqlDriver, host: &str, port: u16, database: &str) -> EnvDatabase {
        EnvDatabase::Sql(SqlConnection {
            driver,
            host: host.to_owned(),
            port,
            database: database.to_owned(),
        })
    }

    #[test]
    fn parent_database_table() {
        use UnsupportedDatabase as U;
        let unsupported = EnvDatabase::Unsupported;
        let cases = [
            ("DB_CONNECTION=sqlite\n", EnvDatabase::Sqlite(None)),
            (
                "DB_CONNECTION=sqlite\nDB_DATABASE=/x/db.sqlite\n",
                EnvDatabase::Sqlite(Some("/x/db.sqlite".to_owned())),
            ),
            (
                "DB_CONNECTION=sqlite\nDB_DATABASE=:memory:\n",
                unsupported(U::InMemory),
            ),
            (
                "DB_CONNECTION=mysql\nDB_DATABASE=shop\n",
                sql(SqlDriver::MySql, "127.0.0.1", 3306, "shop"),
            ),
            (
                "DB_CONNECTION=mariadb\nDB_HOST=127.0.0.1\nDB_PORT=3307\nDB_DATABASE=\"shop\"\n",
                sql(SqlDriver::MariaDb, "127.0.0.1", 3307, "shop"),
            ),
            (
                "DB_CONNECTION=mysql\nDB_HOST=LocalHost\nDB_DATABASE=shop\n",
                unsupported(U::LocalhostSocket),
            ),
            (
                "DB_CONNECTION=pgsql\nDB_HOST=localhost\nDB_DATABASE=shop\n",
                sql(SqlDriver::Postgres, "localhost", 5432, "shop"),
            ),
            (
                "export DB_CONNECTION = pgsql\nDB_DATABASE=shop\nDB_URL=null\nDB_SOCKET=\n",
                sql(SqlDriver::Postgres, "127.0.0.1", 5432, "shop"),
            ),
            (
                "DB_CONNECTION=mysql\nDB_DATABASE=shop\nDB_URL=mysql://u:secret@h/db\n",
                unsupported(U::Url("DB_URL")),
            ),
            (
                "DB_CONNECTION=mysql\nDB_DATABASE=shop\nDATABASE_URL=mysql://h/db\n",
                unsupported(U::Url("DATABASE_URL")),
            ),
            (
                "DB_CONNECTION=mysql\nDB_DATABASE=shop\nDB_SOCKET=/tmp/my.sock\n",
                unsupported(U::Socket),
            ),
            (
                "DB_CONNECTION=mysql\nDB_DATABASE=\"${APP}_db\"\n",
                unsupported(U::Interpolated("DB_DATABASE")),
            ),
            (
                "DB_CONNECTION=sqlsrv\nDB_DATABASE=shop\n",
                unsupported(U::UnknownDriver("sqlsrv".to_owned())),
            ),
            ("DB_CONNECTION=mysql\n", unsupported(U::NoDatabase)),
            (
                "DB_CONNECTION=mysql\nDB_PORT=x\nDB_DATABASE=shop\n",
                unsupported(U::InvalidPort("x".to_owned())),
            ),
            ("APP_NAME=x\n", unsupported(U::NoConnection)),
        ];
        for (env, want) in cases {
            assert_eq!(parent_database(env), want, "{env}");
        }
    }

    #[test]
    fn database_messages_never_show_a_url() {
        let found = parent_database("DB_URL=mysql://u:secret@h/db\n");
        assert_eq!(found.to_string(), "a database set by DB_URL");
    }

    #[test]
    fn sql_connection_is_local_table() {
        for (host, want) in [
            ("127.0.0.1", true),
            ("LOCALHOST", true),
            ("::1", true),
            ("db.example.com", false),
            ("/tmp", false),
        ] {
            let EnvDatabase::Sql(connection) = sql(SqlDriver::MySql, host, 3306, "x") else {
                panic!("not a server connection");
            };
            assert_eq!(connection.is_local(), want, "{host}");
        }
    }

    #[test]
    fn sqlite_placement_table() {
        let own = |source: &str, target: &str, rewrite_env| SqlitePlacement::Own {
            source: PathBuf::from(source),
            target: PathBuf::from(target),
            rewrite_env,
        };
        let shared = |path: &str| SqlitePlacement::Shared {
            path: PathBuf::from(path),
        };
        let cases = [
            (
                "absent",
                None,
                false,
                own(
                    "/code/shop/database/database.sqlite",
                    "/code/shop/shop-a/database/database.sqlite",
                    false,
                ),
            ),
            (
                "relative, tracked",
                Some("./storage/db.sqlite"),
                true,
                own(
                    "/code/shop/storage/db.sqlite",
                    "/code/shop/shop-a/storage/db.sqlite",
                    false,
                ),
            ),
            (
                "absolute inside the parent",
                Some("/code/shop/db.sqlite"),
                false,
                own("/code/shop/db.sqlite", "/code/shop/shop-a/db.sqlite", true),
            ),
            (
                "absolute inside the parent, tracked",
                Some("/code/shop/db.sqlite"),
                true,
                shared("/code/shop/db.sqlite"),
            ),
            (
                "absolute already inside the worktree",
                Some("/code/shop/shop-a/db.sqlite"),
                false,
                own("/code/shop/db.sqlite", "/code/shop/shop-a/db.sqlite", false),
            ),
            (
                "relative into the worktree's folder",
                Some("shop-a/db.sqlite"),
                false,
                own(
                    "/code/shop/shop-a/db.sqlite",
                    "/code/shop/shop-a/shop-a/db.sqlite",
                    false,
                ),
            ),
            (
                "absolute outside",
                Some("/data/db.sqlite"),
                false,
                shared("/data/db.sqlite"),
            ),
            (
                "sibling folder with the same prefix",
                Some("/code/shop2/db.sqlite"),
                false,
                shared("/code/shop2/db.sqlite"),
            ),
            (
                "relative leaving the parent",
                Some("../db.sqlite"),
                false,
                shared("/code/db.sqlite"),
            ),
        ];
        for (label, value, tracked, want) in cases {
            let got = sqlite_placement(value, Path::new(MAIN), Path::new(TREE), tracked);
            assert_eq!(got, want, "{label}");
        }
    }

    #[test]
    fn guard_database_table() {
        let isolated = ExpectedDatabase::Sql {
            driver: SqlDriver::MariaDb,
            port: 3306,
            database: "shop_a",
        };
        let base = "DB_CONNECTION=mysql\nDB_DATABASE=shop_a\n";
        let cases = [
            ("isolated", base.to_owned(), isolated, true),
            (
                "parent database",
                "DB_CONNECTION=mysql\nDB_DATABASE=shop\n".to_owned(),
                isolated,
                false,
            ),
            (
                "other port",
                format!("{base}DB_PORT=3307\n"),
                isolated,
                false,
            ),
            (
                "other host",
                format!("{base}DB_HOST=db.example.com\n"),
                isolated,
                false,
            ),
            (
                "url override",
                format!("{base}DB_URL=mysql://h/shop\n"),
                isolated,
                false,
            ),
            (
                "other engine on the same port",
                "DB_CONNECTION=pgsql\nDB_PORT=3306\nDB_DATABASE=shop_a\n".to_owned(),
                isolated,
                false,
            ),
            (
                "sqlite expected, server found",
                base.to_owned(),
                ExpectedDatabase::Sqlite,
                false,
            ),
            (
                "sqlite default",
                "DB_CONNECTION=sqlite\n".to_owned(),
                ExpectedDatabase::Sqlite,
                true,
            ),
            (
                "sqlite inside",
                format!("DB_CONNECTION=sqlite\nDB_DATABASE={TREE}/db.sqlite\n"),
                ExpectedDatabase::Sqlite,
                true,
            ),
            (
                "sqlite of the parent",
                format!("DB_CONNECTION=sqlite\nDB_DATABASE={MAIN}/db.sqlite\n"),
                ExpectedDatabase::Sqlite,
                false,
            ),
            (
                "sqlite leaving through dots",
                "DB_CONNECTION=sqlite\nDB_DATABASE=../db.sqlite\n".to_owned(),
                ExpectedDatabase::Sqlite,
                false,
            ),
        ];
        for (label, env, expected, ok) in cases {
            let got = guard_database(&env, expected, Path::new(TREE));
            assert_eq!(got.is_ok(), ok, "{label}: {got:?}");
        }
    }

    #[test]
    fn guard_database_names_what_it_found() {
        let err = guard_database(
            "DB_CONNECTION=mysql\nDB_DATABASE=shop\n",
            ExpectedDatabase::Sqlite,
            Path::new(TREE),
        )
        .unwrap_err();
        assert_eq!(
            err.to_string(),
            ".env points at mysql database \"shop\" on 127.0.0.1:3306, not at this worktree's own database"
        );
    }

    #[test]
    fn render_env_override_table() {
        let context = EnvOverrideContext {
            domain: "feature-a.shop.test",
            secure: true,
            label: "feature-a",
            parent: "shop",
        };
        let cases = [
            ("redis", "redis"),
            (
                "{{scheme}}://app.{{domain}}",
                "https://app.feature-a.shop.test",
            ),
            ("{{parent}}_{{ branch }}", "shop_feature-a"),
            ("{{site}}", "feature_a_shop_test"),
            ("{{unclosed", "{{unclosed"),
            ("${APP_NAME}", "${APP_NAME}"),
        ];
        for (template, want) in cases {
            assert_eq!(
                render_env_override(template, &context).unwrap(),
                want,
                "{template}"
            );
            assert!(validate_env_override(template).is_ok(), "{template}");
        }
        let plain = EnvOverrideContext {
            secure: false,
            ..context
        };
        assert_eq!(render_env_override("{{scheme}}", &plain).unwrap(), "http");
    }

    #[test]
    fn unknown_placeholder_is_named() {
        let err = validate_env_override("{{domain}} {{port}}").unwrap_err();
        assert_eq!(
            err,
            CoreError::InvalidWorktree {
                input: "{{port}}".to_owned(),
                reason: WorktreeErrorReason::UnknownPlaceholder,
            }
        );
    }
}
