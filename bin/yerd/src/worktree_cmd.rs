//! `yerd worktree`: git worktrees of Laravel sites, each served as its own
//! site.
//!
//! The daemon does the work. This module works out which site and folder are
//! meant, asks the questions only a person can answer, and follows the setup
//! job. Splitting `add`'s arguments, building requests, rendering and the exit
//! codes are pure, so they are tested without a daemon.

use std::future::Future;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::str::FromStr;

use yerd_core::worktree::git::{branch_shorthand, find_path};
use yerd_core::Language;
use yerd_ipc::{
    ErrorCode, KeptWorktreeDatabase, Request, Response, SiteEntry, WorktreeAddSpec, WorktreeBuild,
    WorktreeDatabaseName, WorktreeDatabaseOutcome, WorktreeDbMode, WorktreeInfo, WorktreeProvision,
    WorktreeState, DEFAULT_WORKTREE_TIMEOUT_SECONDS,
};

use crate::cli::{WorktreeAction, WorktreeDbAction};
use crate::error::ClientError;
use crate::init_cmd::{self, Prompter, StdPrompter};
use crate::map::{self, Rendered};
use crate::transport;

/// `wait`: the folder is not a worktree Yerd manages.
const EXIT_NOT_MANAGED: u8 = 3;
/// `wait`: setup failed, or has not been run.
const EXIT_NOT_SET_UP: u8 = 4;
/// `wait`: setup was still going on when the time was up.
const EXIT_TIMED_OUT: u8 = 5;

/// `yerd worktree add`'s arguments, split into Yerd's own and git's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddArgs {
    /// `--site`.
    pub site: Option<String>,
    /// `--build`.
    pub build: WorktreeBuild,
    /// `--db`.
    pub db: Option<WorktreeDbMode>,
    /// `false` with `--no-migrate`.
    pub migrate: bool,
    /// `--json`, when it came after the first argument.
    pub json: bool,
    /// Everything else, for `git worktree add`.
    pub git: Vec<String>,
}

/// Splits `yerd worktree add`'s arguments. Yerd's own options may come anywhere
/// before `--`; everything else is git's, in its order.
///
/// # Errors
/// A usage error when an option's value is missing or invalid.
pub fn split_add(args: &[String]) -> Result<AddArgs, ClientError> {
    let mut split = AddArgs {
        site: None,
        build: WorktreeBuild::Auto,
        db: None,
        migrate: true,
        json: false,
        git: Vec::new(),
    };
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--" {
            split.git.push(arg.clone());
            split.git.extend(rest.cloned());
            break;
        }
        let (name, attached) = match arg.split_once('=') {
            Some((name, value)) => (name, Some(value.to_owned())),
            None => (arg.as_str(), None),
        };
        match (name, &attached) {
            ("--no-migrate", None) => split.migrate = false,
            ("--json", None) => split.json = true,
            ("--site" | "--build" | "--db", _) => {
                let value = attached.or_else(|| rest.next().cloned()).ok_or_else(|| {
                    ClientError::Usage(crate::t!("cli-commands-worktree-needs-value", flag = name))
                })?;
                match name {
                    "--site" => split.site = Some(value),
                    "--build" => split.build = parse(&value)?,
                    _ => split.db = Some(parse(&value)?),
                }
            }
            _ => split.git.push(arg.clone()),
        }
    }
    Ok(split)
}

fn parse<T: FromStr>(value: &str) -> Result<T, ClientError>
where
    T::Err: std::fmt::Display,
{
    value
        .parse()
        .map_err(|e: T::Err| ClientError::Usage(e.to_string()))
}

/// The add request for `args`. A plain `<branch> [base]` uses the structured
/// fields, so an unknown branch is created. Otherwise the arguments go to git,
/// with a relative path resolved against `cwd`, since the daemon does not run
/// in the caller's folder. The reply is not held, because the CLI follows the
/// job's log itself.
#[must_use]
pub fn add_spec(args: AddArgs, site: String, cwd: &Path) -> WorktreeAddSpec {
    let shorthand = branch_shorthand(&args.git)
        .map(|(branch, base)| (branch.to_owned(), base.map(str::to_owned)));
    let (branch, base, git_args) = match shorthand {
        Some((branch, base)) => (Some(branch), base, Vec::new()),
        None => (None, None, absolute_path(args.git, cwd)),
    };
    WorktreeAddSpec {
        site,
        branch,
        base,
        git_args,
        build: args.build,
        db: args.db,
        migrate: args.migrate,
        wait: false,
        timeout_seconds: DEFAULT_WORKTREE_TIMEOUT_SECONDS,
    }
}

fn absolute_path(mut args: Vec<String>, cwd: &Path) -> Vec<String> {
    let path = find_path(&args).and_then(|at| args.get_mut(at));
    if let Some(path) = path.filter(|path| path.starts_with('.')) {
        *path = cwd.join(&*path).to_string_lossy().into_owned();
    }
    args
}

/// The site whose main checkout `cwd` belongs to: the innermost site around it,
/// or that site's parent when it serves a worktree.
#[must_use]
pub fn site_around(sites: &[SiteEntry], cwd: &Path) -> Option<String> {
    let depth = |entry: &SiteEntry| {
        let root = entry.site.document_root();
        let real = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        cwd.starts_with(&real).then(|| real.components().count())
    };
    let (_, entry) = sites
        .iter()
        .filter_map(|entry| depth(entry).map(|depth| (depth, entry)))
        .max_by_key(|(depth, _)| *depth)?;
    match &entry.worktree {
        Some(worktree) => worktree.parent.clone(),
        None => Some(entry.site.name().to_owned()),
    }
}

/// The request for a command about the worktree at `path`, which the commands
/// without one ignore. Setup options are sent only when their flag was given,
/// so the others keep what the unfinished setup was asked for.
///
/// # Errors
/// A usage error for `add`, which needs a site too, and for isolating a
/// database in the mode that shares it.
pub fn request(action: &WorktreeAction, path: PathBuf) -> Result<Request, ClientError> {
    Ok(match action {
        WorktreeAction::Add { .. } => {
            return Err(ClientError::Usage(
                "worktree add is built from its arguments".to_owned(),
            ))
        }
        WorktreeAction::List | WorktreeAction::Location { location: None } => {
            Request::ListWorktrees { site: None }
        }
        WorktreeAction::Remove {
            force,
            drop_database,
            ..
        } => Request::WorktreeRemove {
            path,
            force: *force,
            drop_database: *drop_database,
        },
        WorktreeAction::Wait { timeout, .. } => Request::WorktreeWait {
            path,
            timeout_seconds: *timeout,
        },
        WorktreeAction::Setup {
            build,
            db,
            migrate,
            no_migrate,
            ..
        } => Request::WorktreeSetup {
            path,
            build: build.clone(),
            db: db.clone(),
            migrate: migrate_option(*migrate, *no_migrate),
        },
        WorktreeAction::Db {
            action: WorktreeDbAction::Isolate { db, no_migrate, .. },
        } => {
            if *db == WorktreeDbMode::Share {
                return Err(ClientError::Usage(crate::t!(
                    "cli-commands-worktree-isolate-share"
                )));
            }
            Request::WorktreeSetDatabase {
                path,
                db: db.clone(),
                migrate: migrate_option(false, *no_migrate),
            }
        }
        WorktreeAction::Db {
            action: WorktreeDbAction::Share { .. },
        } => Request::WorktreeSetDatabase {
            path,
            db: WorktreeDbMode::Share,
            migrate: None,
        },
        WorktreeAction::Location {
            location: Some(location),
        } => Request::SetWorktreeLocation {
            location: location.location(),
        },
    })
}

fn migrate_option(migrate: bool, no_migrate: bool) -> Option<bool> {
    (migrate || no_migrate).then_some(migrate)
}

/// The exit code for how far a worktree's setup got.
#[must_use]
pub fn provision_exit_code(provision: &WorktreeProvision) -> u8 {
    match provision.state {
        _ if provision.ready => 0,
        WorktreeState::Ready
        | WorktreeState::Failed
        | WorktreeState::NeedsSetup
        | WorktreeState::Missing => EXIT_NOT_SET_UP,
        _ => EXIT_TIMED_OUT,
    }
}

/// The reply to `yerd worktree wait`, with its own exit codes.
#[must_use]
pub fn render_wait(resp: &Response, json: bool) -> Rendered {
    let mut rendered = map::render(resp, json);
    if let Response::Error {
        code: ErrorCode::NotFound,
        ..
    } = resp
    {
        rendered.code = EXIT_NOT_MANAGED;
    }
    rendered
}

/// How far a worktree's setup got, as text.
#[must_use]
pub fn format_provision(provision: &WorktreeProvision) -> Rendered {
    let code = provision_exit_code(provision);
    let path = provision.path.as_deref().unwrap_or(Path::new(""));
    let (stdout, stderr) = if code == 0 {
        let ready = crate::t!(
            "cli-commands-worktree-ready",
            path = path.display().to_string()
        );
        (ready, String::new())
    } else {
        let state = || provision.state.as_str().to_owned();
        let note = provision.note.clone().unwrap_or_else(state);
        (String::new(), format!("yerd: {note}"))
    };
    Rendered {
        stdout,
        stderr,
        code,
    }
}

/// The worktrees as an English tab-separated table that scripts can match,
/// then the databases kept from removed ones.
#[must_use]
pub fn format_worktrees(worktrees: &[WorktreeInfo], kept: &[KeptWorktreeDatabase]) -> String {
    let mut lines = Vec::new();
    if worktrees.is_empty() {
        lines.push(crate::t!("cli-commands-worktree-none"));
    } else {
        lines.push(
            [
                yerd_i18n::tr!(Language::En, "cli-map-col-domain"),
                yerd_i18n::tr!(Language::En, "cli-commands-worktree-col-parent"),
                yerd_i18n::tr!(Language::En, "cli-commands-worktree-col-branch"),
                yerd_i18n::tr!(Language::En, "cli-map-col-state"),
                yerd_i18n::tr!(Language::En, "cli-commands-worktree-col-database"),
                yerd_i18n::tr!(Language::En, "cli-commands-worktree-col-path"),
            ]
            .join("\t"),
        );
    }
    for info in worktrees {
        let worktree = &info.worktree;
        let state = match &info.failure {
            Some(failure) => format!("{} ({failure})", worktree.state.as_str()),
            None => worktree.state.as_str().to_owned(),
        };
        let database = worktree.database.as_ref().map(database_label);
        lines.push(
            [
                info.domain.as_str(),
                worktree.parent.as_deref().unwrap_or("-"),
                &worktree.branch,
                &state,
                database.as_deref().unwrap_or("-"),
                &info.path.display().to_string(),
            ]
            .join("\t"),
        );
    }
    lines.extend(kept.iter().map(|kept| {
        crate::t!(
            "cli-commands-worktree-kept",
            database = database_label(&kept.database),
            branch = kept.branch.as_str()
        )
    }));
    lines.join("\n")
}

fn database_label(database: &WorktreeDatabaseName) -> String {
    format!("{}/{}", database.service, database.name)
}

/// What a removal did, with its warnings on stderr.
#[must_use]
pub fn format_removed(database: &WorktreeDatabaseOutcome, warnings: &[String]) -> Rendered {
    let mut stdout = crate::t!("cli-commands-worktree-removed");
    let outcome = match database {
        WorktreeDatabaseOutcome::None => None,
        WorktreeDatabaseOutcome::Kept { database } => Some(crate::t!(
            "cli-commands-worktree-database-kept",
            database = database_label(database)
        )),
        WorktreeDatabaseOutcome::Dropped { database } => Some(crate::t!(
            "cli-commands-worktree-database-dropped",
            database = database_label(database)
        )),
    };
    if let Some(outcome) = outcome {
        stdout.push('\n');
        stdout.push_str(&outcome);
    }
    Rendered {
        stdout,
        stderr: warnings.join("\n"),
        code: 0,
    }
}

/// Asks what to do about the database kept for the branch, after printing the
/// daemon's `message` about it. Only an exact answer is accepted, since
/// `reset` deletes what the database holds.
///
/// # Errors
/// The prompt's I/O error, including the end of input.
pub fn ask_database_mode(prompter: &mut dyn Prompter, message: &str) -> io::Result<WorktreeDbMode> {
    prompter.say(message)?;
    loop {
        let question = crate::t!("cli-commands-worktree-ask-database");
        let answer = prompter.ask(&question, "reuse")?;
        match answer.trim() {
            "" | "reuse" => return Ok(WorktreeDbMode::Reuse),
            "reset" => return Ok(WorktreeDbMode::Reset),
            "share" => return Ok(WorktreeDbMode::Share),
            _ => {}
        }
    }
}

/// `start` with its database mode replaced.
fn with_database_mode(start: Request, mode: WorktreeDbMode) -> Request {
    match start {
        Request::WorktreeAdd { mut spec } => {
            spec.db = Some(mode);
            Request::WorktreeAdd { spec }
        }
        Request::WorktreeSetup {
            path,
            build,
            migrate,
            ..
        } => Request::WorktreeSetup {
            path,
            build,
            db: Some(mode),
            migrate,
        },
        other => other,
    }
}

/// Asks whether to remove the worktree, and then whether to drop its database
/// too, which is the answer. The second is not asked when `drop_database` says
/// so already. `None` when it is not to be removed.
///
/// # Errors
/// The prompt's I/O error, including the end of input.
pub fn ask_removal(
    prompter: &mut dyn Prompter,
    worktree: &WorktreeInfo,
    drop_database: bool,
) -> io::Result<Option<bool>> {
    let question = crate::t!(
        "cli-commands-worktree-ask-remove",
        path = worktree.path.display().to_string()
    );
    if !prompter.confirm(&question, false)? {
        return Ok(None);
    }
    let drop_database = match &worktree.worktree.database {
        Some(database) if !drop_database => {
            let question = crate::t!(
                "cli-commands-worktree-ask-drop",
                database = database_label(database)
            );
            prompter.confirm(&question, false)?
        }
        _ => drop_database,
    };
    Ok(Some(drop_database))
}

/// Run `yerd worktree`.
pub async fn run(action: &WorktreeAction, json: bool) -> ExitCode {
    let given = match action {
        WorktreeAction::Add { args } => return run_add(args, json).await,
        WorktreeAction::List | WorktreeAction::Location { .. } => Ok(PathBuf::new()),
        WorktreeAction::Remove { path, .. }
        | WorktreeAction::Wait { path, .. }
        | WorktreeAction::Setup { path, .. }
        | WorktreeAction::Db {
            action: WorktreeDbAction::Isolate { path, .. } | WorktreeDbAction::Share { path },
        } => worktree_folder(path.as_deref()),
    };
    let req = match given.and_then(|path| request(action, path)) {
        Ok(req) => req,
        Err(e) => return usage(&e),
    };
    match action {
        WorktreeAction::Remove { .. } => run_remove(req, json).await,
        WorktreeAction::Setup { .. } | WorktreeAction::Db { .. } => run_job(req, json).await,
        WorktreeAction::Wait { .. } => match transport::exchange(&req).await {
            Ok(resp) => print(&render_wait(&resp, json)),
            Err(e) => crate::transport_failure(&e),
        },
        WorktreeAction::Location { location: None } if !json => {
            match transport::exchange(&req).await {
                Ok(Response::Worktrees { location, .. }) => {
                    println!("{}", location.as_str());
                    ExitCode::SUCCESS
                }
                Ok(resp) => print(&map::render(&resp, json)),
                Err(e) => crate::transport_failure(&e),
            }
        }
        _ => send(&req, json).await,
    }
}

async fn run_add(args: &[String], json: bool) -> ExitCode {
    let (mut args, cwd) = match split_add(args).and_then(|args| Ok((args, current_dir()?))) {
        Ok(found) => found,
        Err(e) => return usage(&e),
    };
    let json = json || args.json;
    let site = match args.site.take() {
        Some(site) => site,
        None => match transport::exchange(&Request::ListSites).await {
            Ok(Response::Sites { sites }) => match site_around(&sites, &cwd) {
                Some(site) => site,
                None => {
                    return usage(&ClientError::Usage(crate::t!(
                        "cli-commands-worktree-no-site"
                    )))
                }
            },
            Ok(resp) => return print(&map::render(&resp, json)),
            Err(e) => return crate::transport_failure(&e),
        },
    };
    let spec = Box::new(add_spec(args, site, &cwd));
    run_job(Request::WorktreeAdd { spec }, json).await
}

/// Starts a setup job and follows its log. On a terminal a kept database in the
/// way is asked about, once. Ctrl-C cancels the job from the moment it has
/// started, and until then ends the command, so it also works at the question.
async fn run_job(start: Request, json: bool) -> ExitCode {
    let mut reply = transport::exchange(&start).await;
    let asks = matches!(
        start,
        Request::WorktreeAdd { .. } | Request::WorktreeSetup { .. }
    );
    if let Ok(Response::Error {
        code: ErrorCode::DatabaseKept,
        message,
    }) = &reply
    {
        if asks && interactive(json) {
            let Ok(mode) = ask_database_mode(&mut StdPrompter, message) else {
                return ExitCode::from(1);
            };
            reply = transport::exchange(&with_database_mode(start, mode)).await;
        }
    }
    let job_id = match &reply {
        Ok(Response::JobStarted { job_id }) => Some(job_id.clone()),
        Ok(Response::WorktreeProvision { provision }) => provision.job_id.clone(),
        _ => None,
    };
    match (job_id, reply) {
        (Some(job_id), _) => init_cmd::follow_started(&job_id, json, "setup").await,
        (None, Ok(resp)) => print(&map::render(&resp, json)),
        (None, Err(e)) => crate::transport_failure(&e),
    }
}

async fn run_remove(req: Request, json: bool) -> ExitCode {
    let mut terminal = StdPrompter;
    let prompter: Option<&mut dyn Prompter> = if interactive(json) {
        Some(&mut terminal)
    } else {
        None
    };
    let exchange = |req| async move { transport::exchange(&req).await };
    match remove(req, prompter, exchange).await {
        Ok(Some(resp)) => print(&map::render(&resp, json)),
        Ok(None) => ExitCode::from(1),
        Err(e) => crate::transport_failure(&e),
    }
}

/// Removes a worktree with `exchange`. With a `prompter` it is asked about
/// first, then again when it has uncommitted changes, leaving out whatever the
/// request already answers. Without one the request is sent as it is. `None`
/// when an answer was no.
async fn remove<F, Fut>(
    req: Request,
    prompter: Option<&mut dyn Prompter>,
    mut exchange: F,
) -> Result<Option<Response>, ClientError>
where
    F: FnMut(Request) -> Fut,
    Fut: Future<Output = Result<Response, ClientError>>,
{
    let (
        Some(prompter),
        Request::WorktreeRemove {
            path,
            force,
            drop_database,
        },
    ) = (prompter, &req)
    else {
        return exchange(req).await.map(Some);
    };
    let listed = match exchange(Request::ListWorktrees { site: None }).await? {
        Response::Worktrees { worktrees, .. } => worktrees,
        other => return Ok(Some(other)),
    };
    let removable = listed
        .iter()
        .find(|info| info.path == *path && info.worktree.created_by_yerd);
    let Some(worktree) = removable else {
        return exchange(req).await.map(Some);
    };
    let Ok(Some(drop_database)) = ask_removal(prompter, worktree, *drop_database) else {
        return Ok(None);
    };
    let request = |force| Request::WorktreeRemove {
        path: path.clone(),
        force,
        drop_database,
    };
    let resp = exchange(request(*force)).await?;
    let Response::Error {
        code: ErrorCode::WorktreeDirty,
        message,
    } = &resp
    else {
        return Ok(Some(resp));
    };
    eprintln!("yerd: {message}");
    let question = crate::t!("cli-commands-worktree-ask-discard");
    if !prompter.confirm(&question, false).unwrap_or(false) {
        return Ok(None);
    }
    exchange(request(true)).await.map(Some)
}

fn interactive(json: bool) -> bool {
    !json && io::stdin().is_terminal()
}

async fn send(req: &Request, json: bool) -> ExitCode {
    match transport::exchange(req).await {
        Ok(resp) => print(&map::render(&resp, json)),
        Err(e) => crate::transport_failure(&e),
    }
}

fn print(rendered: &Rendered) -> ExitCode {
    crate::print_rendered(rendered);
    ExitCode::from(rendered.code)
}

fn usage(e: &ClientError) -> ExitCode {
    eprintln!("yerd: {}", e.user_message());
    ExitCode::from(2)
}

fn current_dir() -> Result<PathBuf, ClientError> {
    std::env::current_dir()
        .and_then(std::fs::canonicalize)
        .map_err(crate::cwd_error)
}

/// The worktree a command is about, as the registry spells it: `given`, else
/// the checkout around the current folder.
fn worktree_folder(given: Option<&Path>) -> Result<PathBuf, ClientError> {
    let cwd = current_dir()?;
    Ok(match given {
        Some(path) => real_path(&cwd.join(path)),
        None => checkout_around(&cwd).unwrap_or(&cwd).to_path_buf(),
    })
}

/// `path` without symlinks, also when only its parent still exists.
fn real_path(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| {
        path.parent()
            .zip(path.file_name())
            .and_then(|(parent, name)| Some(std::fs::canonicalize(parent).ok()?.join(name)))
            .unwrap_or_else(|| path.to_path_buf())
    })
}

/// The nearest folder around `cwd` with a `.git`, which is a file in a
/// worktree.
fn checkout_around(cwd: &Path) -> Option<&Path> {
    cwd.ancestors().find(|dir| dir.join(".git").exists())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use std::collections::VecDeque;

    use clap::Parser;

    use super::*;
    use crate::cli::{Cli, Command};
    use yerd_core::{PhpVersion, Site};
    use yerd_ipc::{SiteWorktree, WorktreeLocation};

    struct Scripted {
        answers: VecDeque<&'static str>,
        shown: Vec<String>,
    }

    impl Scripted {
        fn new(answers: &[&'static str]) -> Self {
            Self {
                answers: answers.iter().copied().collect(),
                shown: Vec::new(),
            }
        }

        fn answer(&mut self, label: &str) -> io::Result<&'static str> {
            self.shown.push(label.to_owned());
            let end = || io::Error::from(io::ErrorKind::UnexpectedEof);
            self.answers.pop_front().ok_or_else(end)
        }
    }

    impl Prompter for Scripted {
        fn ask(&mut self, label: &str, _default: &str) -> io::Result<String> {
            self.answer(label).map(str::to_owned)
        }

        fn confirm(&mut self, label: &str, default: bool) -> io::Result<bool> {
            let answer = self.answer(label)?;
            Ok(if answer.is_empty() {
                default
            } else {
                answer == "y"
            })
        }

        fn say(&mut self, text: &str) -> io::Result<()> {
            self.shown.push(text.to_owned());
            Ok(())
        }
    }

    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| (*arg).to_owned()).collect()
    }

    fn action(args: &[&str]) -> WorktreeAction {
        let all = ["yerd", "worktree"].iter().chain(args);
        match Cli::try_parse_from(all).unwrap().command {
            Command::Worktree { action } => action,
            other => panic!("{other:?}"),
        }
    }

    fn add(args: &[&str]) -> AddArgs {
        let WorktreeAction::Add { args } = action(args) else {
            panic!("not an add");
        };
        split_add(&args).unwrap()
    }

    fn info(state: WorktreeState, database: Option<&str>) -> WorktreeInfo {
        WorktreeInfo {
            path: PathBuf::from("/code/shop-a"),
            site: Some("shop-a".to_owned()),
            domain: "a.shop.test".to_owned(),
            worktree: SiteWorktree {
                parent: Some("shop".to_owned()),
                branch: "a".to_owned(),
                state,
                created_by_yerd: true,
                database: database.map(|name| WorktreeDatabaseName {
                    service: "mysql".to_owned(),
                    name: name.to_owned(),
                }),
            },
            failure: None,
        }
    }

    fn provision(state: WorktreeState) -> WorktreeProvision {
        WorktreeProvision {
            provisioned: false,
            ready: state == WorktreeState::Ready,
            state,
            job_id: None,
            path: Some(PathBuf::from("/code/shop-a")),
            output: Vec::new(),
            note: (state != WorktreeState::Ready).then(|| "what to do".to_owned()),
        }
    }

    #[test]
    fn add_splits_yerds_options_from_gits_wherever_they_are() {
        let default = split_add(&[]).unwrap();
        let site = |name: &str| Some(name.to_owned());
        let cases = [
            (
                &["--site", "shop", "feature/a", "main"][..],
                AddArgs {
                    site: site("shop"),
                    git: strings(&["feature/a", "main"]),
                    ..default.clone()
                },
            ),
            (
                &["-b", "a", "--db=clone-main", "../a", "--json"],
                AddArgs {
                    db: Some(WorktreeDbMode::CloneMain),
                    json: true,
                    git: strings(&["-b", "a", "../a"]),
                    ..default.clone()
                },
            ),
            (
                &["a", "--no-migrate", "--build", "skip", "--site=shop"],
                AddArgs {
                    site: site("shop"),
                    build: WorktreeBuild::Skip,
                    migrate: false,
                    git: strings(&["a"]),
                    ..default.clone()
                },
            ),
            (
                &["--detach", "--", "--site", "--db"],
                AddArgs {
                    git: strings(&["--detach", "--", "--site", "--db"]),
                    ..default.clone()
                },
            ),
        ];
        for (args, expected) in cases {
            let whole: Vec<&str> = std::iter::once("add").chain(args.iter().copied()).collect();
            assert_eq!(add(&whole), expected, "{args:?}");
        }
    }

    #[test]
    fn add_refuses_a_missing_or_unknown_value() {
        for args in [
            &["a", "--site"][..],
            &["--db"],
            &["a", "--db", "nothing"],
            &["a", "--build=everything"],
        ] {
            let refused = split_add(&strings(args));
            assert!(matches!(refused, Err(ClientError::Usage(_))), "{args:?}");
        }
    }

    #[test]
    fn add_spec_uses_the_shorthand_or_makes_the_path_absolute() {
        let cases = [
            (&["a"][..], Some("a"), None, &[][..]),
            (&["a", "main"], Some("a"), Some("main"), &[]),
            (&["-b", "a"], None, None, &["-b", "a"]),
            (&["./a", "a"], None, None, &["/work/./a", "a"]),
            (
                &["-b", "./a", "../b"],
                None,
                None,
                &["-b", "./a", "/work/../b"],
            ),
            (&["/c", "a"], None, None, &["/c", "a"]),
        ];
        for (args, branch, base, git_args) in cases {
            let split = split_add(&strings(args)).unwrap();
            let spec = add_spec(split, "shop".to_owned(), Path::new("/work"));
            assert_eq!(spec.branch.as_deref(), branch, "{args:?}");
            assert_eq!(spec.base.as_deref(), base, "{args:?}");
            assert_eq!(spec.git_args, strings(git_args), "{args:?}");
            assert!(!spec.wait && spec.migrate && spec.db.is_none());
        }
    }

    #[test]
    fn worktree_commands_map_to_one_request_each() {
        let path = || PathBuf::from("/w");
        let setup = |build, db, migrate| Request::WorktreeSetup {
            path: path(),
            build,
            db,
            migrate,
        };
        let database = |db, migrate| Request::WorktreeSetDatabase {
            path: path(),
            db,
            migrate,
        };
        let cases = [
            (&["list"][..], Request::ListWorktrees { site: None }),
            (
                &["remove", "/w"],
                Request::WorktreeRemove {
                    path: path(),
                    force: false,
                    drop_database: false,
                },
            ),
            (
                &["remove", "--force"],
                Request::WorktreeRemove {
                    path: path(),
                    force: true,
                    drop_database: false,
                },
            ),
            (
                &["remove", "/w", "--drop-database"],
                Request::WorktreeRemove {
                    path: path(),
                    force: false,
                    drop_database: true,
                },
            ),
            (
                &["wait"],
                Request::WorktreeWait {
                    path: path(),
                    timeout_seconds: 300,
                },
            ),
            (
                &["wait", "/w", "--timeout", "5"],
                Request::WorktreeWait {
                    path: path(),
                    timeout_seconds: 5,
                },
            ),
            (&["setup"], setup(None, None, None)),
            (&["setup", "--migrate"], setup(None, None, Some(true))),
            (
                &["setup", "--no-migrate", "--build", "script:build"],
                setup(
                    Some(WorktreeBuild::Script("build".to_owned())),
                    None,
                    Some(false),
                ),
            ),
            (
                &["setup", "--db", "reset"],
                setup(None, Some(WorktreeDbMode::Reset), None),
            ),
            (&["db", "isolate"], database(WorktreeDbMode::Empty, None)),
            (
                &["db", "isolate", "--db", "clone-main", "--no-migrate"],
                database(WorktreeDbMode::CloneMain, Some(false)),
            ),
            (
                &["db", "share", "/w"],
                database(WorktreeDbMode::Share, None),
            ),
            (&["location"], Request::ListWorktrees { site: None }),
            (
                &["location", "sibling"],
                Request::SetWorktreeLocation {
                    location: WorktreeLocation::Sibling,
                },
            ),
        ];
        for (args, expected) in cases {
            assert_eq!(
                request(&action(args), path()).unwrap(),
                expected,
                "{args:?}"
            );
        }
        for args in [&["add", "a"][..], &["db", "isolate", "--db", "share"]] {
            assert!(request(&action(args), path()).is_err(), "{args:?}");
        }
    }

    #[test]
    fn worktree_site_is_the_innermost_one_or_its_parent() {
        let tmp = tempfile::tempdir().unwrap();
        let shop = std::fs::canonicalize(tmp.path()).unwrap().join("shop");
        let inner = shop.join("shop-a");
        std::fs::create_dir_all(inner.join("app")).unwrap();
        let entry = |name: &str, root: &Path, worktree| {
            let site = Site::linked(name, root, PhpVersion::new(8, 3)).unwrap();
            let mut value = serde_json::to_value(&site).unwrap();
            let fields = value.as_object_mut().unwrap();
            fields.insert("uses_front_controller".to_owned(), true.into());
            let mut entry: SiteEntry = serde_json::from_value(value).unwrap();
            entry.worktree = worktree;
            entry
        };
        let worktree = info(WorktreeState::Ready, None).worktree;
        let orphan = SiteWorktree {
            parent: None,
            ..worktree.clone()
        };
        let sites = [
            entry("shop", &shop, None),
            entry("shop-a", &inner, Some(worktree)),
        ];
        let around = |cwd: &Path| site_around(&sites, cwd);
        assert_eq!(around(&shop).as_deref(), Some("shop"));
        assert_eq!(around(&inner.join("app")).as_deref(), Some("shop"));
        assert_eq!(around(tmp.path()), None);
        assert_eq!(
            site_around(&[entry("a", &inner, Some(orphan))], &inner),
            None
        );
    }

    #[test]
    fn worktree_wait_exit_codes() {
        let cases = [
            (WorktreeState::Ready, 0),
            (WorktreeState::Failed, 4),
            (WorktreeState::NeedsSetup, 4),
            (WorktreeState::Missing, 4),
            (WorktreeState::Adding, 5),
            (WorktreeState::Pending, 5),
            (WorktreeState::Provisioned, 5),
        ];
        for (state, code) in cases {
            let resp = Response::WorktreeProvision {
                provision: Box::new(provision(state)),
            };
            for json in [false, true] {
                assert_eq!(render_wait(&resp, json).code, code, "{state:?} {json}");
            }
            let shown = render_wait(&resp, false);
            assert_eq!(shown.stdout.is_empty(), code != 0, "{state:?}");
            assert_eq!(shown.stderr.contains("what to do"), code != 0, "{state:?}");
        }
        for (code, exit) in [(ErrorCode::NotFound, 3), (ErrorCode::Internal, 1)] {
            let resp = Response::Error {
                code,
                message: "no".to_owned(),
            };
            assert_eq!(render_wait(&resp, false).code, exit);
            assert_eq!(render_wait(&resp, true).code, exit);
        }
    }

    #[test]
    fn worktrees_are_listed_with_their_kept_databases() {
        let mut failed = info(WorktreeState::Failed, Some("shop_a"));
        failed.failure = Some("composer".to_owned());
        let kept = [KeptWorktreeDatabase {
            parent: Some("shop".to_owned()),
            branch: "old".to_owned(),
            database: WorktreeDatabaseName {
                service: "mysql".to_owned(),
                name: "shop_old".to_owned(),
            },
        }];
        let shown = format_worktrees(&[failed], &kept);
        let lines: Vec<&str> = shown.lines().collect();
        assert_eq!(lines.len(), 3, "{shown}");
        assert!(shown.starts_with("DOMAIN\tPARENT\tBRANCH\tSTATE\tDATABASE\tPATH\n"));
        assert!(
            shown.contains("a.shop.test\tshop\ta\tfailed (composer)\tmysql/shop_a\t/code/shop-a")
        );
        assert!(shown.contains("mysql/shop_old"));
        assert!(!format_worktrees(&[], &[]).contains('\t'));
    }

    #[test]
    fn worktree_removal_says_what_became_of_the_database() {
        let database = WorktreeDatabaseName {
            service: "mysql".to_owned(),
            name: "shop_a".to_owned(),
        };
        let kept = WorktreeDatabaseOutcome::Kept {
            database: database.clone(),
        };
        let dropped = WorktreeDatabaseOutcome::Dropped { database };
        let warnings = ["careful".to_owned()];
        assert!(format_removed(&kept, &[]).stdout.contains("mysql/shop_a"));
        assert_ne!(format_removed(&kept, &[]), format_removed(&dropped, &[]));
        let plain = format_removed(&WorktreeDatabaseOutcome::None, &warnings);
        assert!(!plain.stdout.contains("mysql"));
        assert_eq!(plain.stderr, "careful");
    }

    #[test]
    fn worktree_kept_database_question_takes_only_exact_answers() {
        for (answers, expected) in [
            (&[""][..], WorktreeDbMode::Reuse),
            (&["res", "reset"], WorktreeDbMode::Reset),
            (&["y", "share"], WorktreeDbMode::Share),
        ] {
            let mut prompter = Scripted::new(answers);
            let mode = ask_database_mode(&mut prompter, "kept").unwrap();
            assert_eq!(mode, expected, "{answers:?}");
            assert_eq!(prompter.shown.len(), answers.len() + 1);
        }
        assert!(ask_database_mode(&mut Scripted::new(&[]), "kept").is_err());
    }

    #[test]
    fn worktree_answer_replaces_the_requested_mode() {
        for args in [&["a", "--db", "empty"][..], &["-b", "a", "--db", "empty"]] {
            let split = split_add(&strings(args)).unwrap();
            let spec = Box::new(add_spec(split, "shop".to_owned(), Path::new("/")));
            let changed = with_database_mode(Request::WorktreeAdd { spec }, WorktreeDbMode::Reuse);
            let Request::WorktreeAdd { spec } = changed else {
                panic!("{changed:?}");
            };
            assert_eq!(spec.db, Some(WorktreeDbMode::Reuse));
        }
        let setup = request(&action(&["setup", "--db", "empty"]), PathBuf::new()).unwrap();
        let expected = request(&action(&["setup", "--db", "share"]), PathBuf::new()).unwrap();
        assert_eq!(with_database_mode(setup, WorktreeDbMode::Share), expected);
    }

    /// Runs `yerd worktree remove` with `flags` against a daemon that refuses a
    /// dirty worktree without force. Returns whether the answer was not no, the
    /// questions asked, and each removal sent as `(force, drop_database)`.
    async fn removal(
        flags: &[&str],
        dirty: bool,
        answers: Option<&[&'static str]>,
    ) -> (bool, Vec<String>, Vec<(bool, bool)>) {
        let args: Vec<&str> = std::iter::once("remove")
            .chain(flags.iter().copied())
            .collect();
        let worktree = info(WorktreeState::Ready, Some("shop_a"));
        let req = request(&action(&args), worktree.path.clone()).unwrap();
        let mut sent = Vec::new();
        let daemon = |req| {
            let reply = match req {
                Request::ListWorktrees { .. } => Response::Worktrees {
                    worktrees: vec![worktree.clone()],
                    kept_databases: Vec::new(),
                    location: WorktreeLocation::Inside,
                },
                Request::WorktreeRemove {
                    force,
                    drop_database,
                    ..
                } => {
                    sent.push((force, drop_database));
                    if dirty && !force {
                        Response::Error {
                            code: ErrorCode::WorktreeDirty,
                            message: "dirty".to_owned(),
                        }
                    } else {
                        Response::WorktreeRemoved {
                            database: WorktreeDatabaseOutcome::None,
                            warnings: Vec::new(),
                        }
                    }
                }
                other => panic!("{other:?}"),
            };
            std::future::ready(Ok(reply))
        };
        let mut scripted = answers.map(Scripted::new);
        let prompter = scripted.as_mut().map(|p| p as &mut dyn Prompter);
        let done = remove(req, prompter, daemon).await.unwrap().is_some();
        let asked = scripted.map_or_else(Vec::new, |p| {
            assert!(p.answers.is_empty(), "{:?} left", p.answers);
            p.shown
        });
        (done, asked, sent)
    }

    #[tokio::test]
    async fn worktree_removal_asks_only_what_no_flag_answers() {
        type Case<'a> = (
            &'a [&'a str],
            bool,
            &'a [&'static str],
            bool,
            &'a [&'a str],
            &'a [(bool, bool)],
        );
        let cases: &[Case] = &[
            (&[], false, &["n"], false, &["SQLite"], &[]),
            (
                &[],
                false,
                &["y", ""],
                true,
                &["SQLite", "drop"],
                &[(false, false)],
            ),
            (
                &[],
                true,
                &["y", "y", "y"],
                true,
                &["SQLite", "drop", "Discard"],
                &[(false, true), (true, true)],
            ),
            (
                &[],
                true,
                &["y", "", ""],
                false,
                &["SQLite", "drop", "Discard"],
                &[(false, false)],
            ),
            (
                &["--force"],
                true,
                &["y", ""],
                true,
                &["SQLite", "drop"],
                &[(true, false)],
            ),
            (
                &["--drop-database"],
                true,
                &["y", "y"],
                true,
                &["SQLite", "Discard"],
                &[(false, true), (true, true)],
            ),
            (
                &["--force", "--drop-database"],
                true,
                &["y"],
                true,
                &["SQLite"],
                &[(true, true)],
            ),
        ];
        for (flags, dirty, answers, done, questions, requests) in cases {
            let (finished, asked, sent) = removal(flags, *dirty, Some(answers)).await;
            assert_eq!(finished, *done, "{flags:?} {answers:?}");
            assert_eq!(sent, *requests, "{flags:?} {answers:?}");
            assert_eq!(asked.len(), questions.len(), "{flags:?}: {asked:?}");
            for (question, part) in asked.iter().zip(*questions) {
                assert!(question.contains(part), "{flags:?}: {question}");
            }
        }
    }

    #[tokio::test]
    async fn worktree_removal_without_a_terminal_follows_the_flags_alone() {
        for (flags, expected) in [
            (&[][..], (false, false)),
            (&["--force"], (true, false)),
            (&["--drop-database"], (false, true)),
            (&["--force", "--drop-database"], (true, true)),
        ] {
            let (_, _, sent) = removal(flags, true, None).await;
            assert_eq!(sent, [expected], "{flags:?}");
        }
    }

    #[test]
    fn worktree_without_its_own_database_is_only_asked_about_once() {
        let plain = info(WorktreeState::Ready, None);
        let mut prompter = Scripted::new(&["y"]);
        let answer = ask_removal(&mut prompter, &plain, false).unwrap();
        assert_eq!(answer, Some(false));
        assert_eq!(prompter.shown.len(), 1);
    }

    #[test]
    fn worktree_folder_is_the_checkout_around_the_current_one() {
        let tmp = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(tmp.path()).unwrap().join("shop-a");
        let app = root.join("app/Models");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(root.join(".git"), "gitdir: x").unwrap();
        assert_eq!(checkout_around(&app), Some(root.as_path()));
        assert_eq!(real_path(&root.join("app/../app")), root.join("app"));
        assert_eq!(real_path(&root.join("gone")), root.join("gone"));
    }
}
