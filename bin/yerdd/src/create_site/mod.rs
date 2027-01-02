//! `CreateSite` - scaffold a new project (`laravel new`, `laravel new --rust`,
//! `laravel new --go`, WP-CLI or `composer create-project`) then register it.
//!
//! Scaffolding runs far longer than one request/response round-trip and streams
//! output, so this runs as a background [job](crate::jobs): [`start`] spawns the
//! work and returns a [`Response::JobStarted`] immediately; the client polls
//! `JobStatus` for the streamed log + phase.
//!
//! This module holds the framework-agnostic job orchestration (name
//! reservation, the per-job scratch dir, `JobRegistry` wiring, the streamed-
//! process runner, registration); [`laravel`], [`wordpress`],
//! [`composer_project`], [`laravel_rust`] and [`laravel_go`] hold each
//! framework's own scaffolding body, dispatched on `spec.framework` from
//! [`run_inner`]. The Laravel Rust and Laravel Go bodies run the managed
//! Laravel CLI ([`crate::tools::laravel_cli`]).

mod composer_project;
mod laravel;
mod laravel_go;
mod laravel_rust;
mod registration;
pub(crate) mod wordpress;

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::watch;

use yerd_core::Language;
use yerd_i18n::tr;
use yerd_ipc::{CreateSiteSpec, ErrorCode, Framework, JobState, Response};

use crate::state::DaemonState;
use crate::tools::{self, Tool};

/// Hard cap on a single scaffolding/WP-CLI step (Composer + optional `npm
/// install && build`, or one `wp core …` invocation). Hitting it kills the
/// process group and fails the job.
pub(crate) const STEP_TIMEOUT: Duration = Duration::from_secs(20 * 60);

/// Validate the request synchronously, then spawn the background job.
pub async fn start(spec: CreateSiteSpec, state: Arc<DaemonState>) -> Response {
    // The enum is `#[non_exhaustive]`, so a catch-all is required and guards
    // future variants.
    match &spec.framework {
        Framework::Laravel { .. }
        | Framework::LaravelRust { .. }
        | Framework::LaravelGo { .. }
        | Framework::Wordpress { .. }
        | Framework::Codeigniter
        | Framework::Cakephp
        | Framework::Slim => {}
        _ => {
            return error(
                ErrorCode::Internal,
                tr!(state.lang(), "daemon-create-unsupported-framework"),
            )
        }
    }

    let name = match yerd_core::Site::linked(&spec.name, spec.parent_dir.clone(), spec.php) {
        Ok(site) => site.name().to_owned(),
        Err(e) => return error(ErrorCode::InvalidPath, e.to_string()),
    };

    let (job_id, cancel_rx) = state.jobs.create().await;
    let id = job_id.clone();
    tokio::spawn(async move {
        run_job(id, name, spec, state, cancel_rx).await;
    });
    Response::JobStarted { job_id }
}

/// Reserve the name, run the job, then always release the reservation + clean
/// the per-job scratch dir.
async fn run_job(
    id: String,
    name: String,
    spec: CreateSiteSpec,
    state: Arc<DaemonState>,
    cancel_rx: watch::Receiver<bool>,
) {
    if !state.reserved_names.lock().await.insert(name.clone()) {
        state
            .jobs
            .finish(
                &id,
                JobState::Failed,
                Some(tr!(
                    state.lang(),
                    "daemon-create-name-in-progress",
                    name = name.as_str()
                )),
            )
            .await;
        return;
    }

    let job_dir = state.dirs.cache.join(format!("create-{id}"));
    let outcome = run_inner(&id, &name, &spec, &job_dir, &state, cancel_rx).await;

    state.reserved_names.lock().await.remove(&name);
    let _ = std::fs::remove_dir_all(&job_dir);

    match outcome {
        Outcome::Succeeded => {
            state.jobs.set_phase(&id, "Done").await;
            state.jobs.finish(&id, JobState::Succeeded, None).await;
        }
        Outcome::Cancelled => {
            state
                .jobs
                .push_log(&id, tr!(state.lang(), "daemon-create-cancelled"))
                .await;
            state.jobs.finish(&id, JobState::Cancelled, None).await;
        }
        Outcome::Failed(msg) => {
            state.jobs.push_log(&id, format!("error: {msg}")).await;
            state.jobs.finish(&id, JobState::Failed, Some(msg)).await;
        }
    }
}

/// Terminal result of the scaffolding work.
enum Outcome {
    Succeeded,
    Failed(String),
    Cancelled,
}

/// Dispatch to the framework-specific scaffolding body.
async fn run_inner(
    id: &str,
    name: &str,
    spec: &CreateSiteSpec,
    job_dir: &Path,
    state: &Arc<DaemonState>,
    cancel_rx: watch::Receiver<bool>,
) -> Outcome {
    match &spec.framework {
        Framework::Laravel { options } => {
            laravel::run(id, name, spec, options, job_dir, state, cancel_rx).await
        }
        Framework::Wordpress { options } => {
            wordpress::run(id, name, spec, options, state, cancel_rx).await
        }
        Framework::LaravelRust { options } => {
            laravel_rust::run(id, name, spec, options, job_dir, state, cancel_rx).await
        }
        Framework::LaravelGo { options } => {
            laravel_go::run(id, name, spec, options, job_dir, state, cancel_rx).await
        }
        framework => match composer_project::Template::from_framework(framework) {
            Some(template) => {
                composer_project::run(id, name, spec, template, job_dir, state, cancel_rx).await
            }
            None => Outcome::Failed(tr!(state.lang(), "daemon-create-unsupported-framework")),
        },
    }
}

/// Whether cancellation has been requested - a cheap, non-blocking poll (does
/// not consume the "changed" flag `tokio::select!` would). Used between
/// sequential steps that aren't themselves wrapped in a `select!` (e.g.
/// database provisioning), where "stop before the next step" is the
/// achievable granularity rather than "kill instantly".
fn is_cancelled(cancel_rx: &watch::Receiver<bool>) -> bool {
    *cancel_rx.borrow()
}

/// `{parent}/{name}` must not exist, or must be an empty directory.
fn check_target_dir(lang: Language, project_dir: &Path) -> Result<(), String> {
    let path = project_dir.display().to_string();
    match std::fs::read_dir(project_dir) {
        Ok(mut entries) => {
            if entries.next().is_some() {
                Err(tr!(lang, "daemon-create-dir-not-empty", path = path))
            } else {
                Ok(())
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(tr!(
            lang,
            "daemon-create-cannot-read",
            path = path,
            error = e.to_string()
        )),
    }
}

/// Confirm the daemon can create files under `parent` (it may be any
/// user-chosen folder).
fn probe_writable(lang: Language, parent: &Path) -> Result<(), String> {
    let path = parent.display().to_string();
    if !parent.is_dir() {
        return Err(tr!(lang, "daemon-create-not-a-directory", path = path));
    }
    let probe = parent.join(format!(".yerd-write-probe-{}", std::process::id()));
    match std::fs::File::create(&probe) {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            Ok(())
        }
        Err(e) => Err(tr!(
            lang,
            "daemon-create-cannot-write",
            path = path,
            error = e.to_string()
        )),
    }
}

/// Install `tool` inline if it's neither managed nor available externally on
/// the user's PATH, streaming the install into this job's log (see
/// [`install_tool_inline`]). Only for tools the job actually resolves via PATH
/// (Laravel's optional Node/Bun/pnpm); a tool the job runs by its managed
/// filesystem entry point must use [`ensure_managed_tool`] instead - see
/// [`Tool::accepts_external`] for which is which.
async fn ensure_tool(
    id: &str,
    tool: Tool,
    user_dirs: &[PathBuf],
    state: &Arc<DaemonState>,
) -> Result<(), String> {
    let node_default = state.config.lock().await.node.default.clone();
    if tools::installed_version(&state.dirs, tool, node_default.as_deref()).is_some() {
        return Ok(());
    }
    let data_bin = tools::bin_dir(&state.dirs);
    if crate::tools::external::external_tool(user_dirs, tool, &data_bin, &state.dirs.data).is_some()
    {
        return Ok(());
    }
    install_tool_inline(id, tool, state).await
}

/// Like [`ensure_tool`], but an external copy on the user's PATH does not
/// count: only a managed install satisfies it. WordPress's Preflight needs
/// this for WP-CLI, because every `wp` step runs the managed `boot-fs.php`
/// entry point directly (see `wordpress::run_wp_step`), never a
/// PATH-resolved `wp`, so accepting an external install would let the job
/// proceed and then fail spawning a path that doesn't exist.
async fn ensure_managed_tool(id: &str, tool: Tool, state: &Arc<DaemonState>) -> Result<(), String> {
    let node_default = state.config.lock().await.node.default.clone();
    if tools::installed_version(&state.dirs, tool, node_default.as_deref()).is_some() {
        return Ok(());
    }
    install_tool_inline(id, tool, state).await
}

/// Download + install `tool` under the tool-mutation lock, streaming both an
/// `Installing {display_name}` phase update and the installer's own output
/// into this job's log, then reconcile the `{data}/bin` shims.
///
/// The output stream matters: WP-CLI is built by a `composer create-project`
/// that routinely runs for minutes (its own timeout is 10), so without it the
/// wizard sits on a bare phase label long enough to read as hung. Mirrors
/// `ipc_server::install_tool_streamed`'s drain - `tx` must be dropped before
/// awaiting it, or the reader never sees the channel close.
async fn install_tool_inline(id: &str, tool: Tool, state: &Arc<DaemonState>) -> Result<(), String> {
    state
        .jobs
        .set_phase(id, format!("Installing {}", tool.display_name()))
        .await;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    let drain = {
        let state = state.clone();
        let id = id.to_owned();
        tokio::spawn(async move {
            while let Some(line) = rx.recv().await {
                state.jobs.push_log(&id, line).await;
            }
        })
    };

    let dl = crate::network::downloader(state).await;
    let guard = state.tool_mutate.lock().await;
    let proxy_env = crate::network::child_env_plan(state).await;
    let result = tools::install(tool, &state.dirs, &dl, &proxy_env, state.lang(), Some(&tx)).await;
    drop(guard);
    drop(tx);
    let _ = drain.await;

    result.map_err(|e| {
        tr!(
            state.lang(),
            "daemon-create-tool-install-failed",
            tool = tool.display_name(),
            error = e.to_string()
        )
    })?;
    if tool == Tool::Node {
        crate::node_updates::poll_and_refresh(state, &dl).await;
    }
    crate::ipc_server::reconcile_tool_shims_now(state).await;
    Ok(())
}

/// Best-effort recursive delete of a rolled-back project on the blocking pool,
/// since a half-built project can hold large `node_modules` and `target` trees.
async fn remove_tree(dir: &Path) {
    let dir = dir.to_path_buf();
    let _ = tokio::task::spawn_blocking(move || std::fs::remove_dir_all(dir)).await;
}

/// Outcome of a streamed subprocess run via [`run_command_streamed`].
pub(crate) enum StreamedOutcome {
    Ok,
    Failed(String),
    Cancelled,
}

/// Spawn `php <entry_point> <args…>` and run it through
/// [`run_command_streamed`]. Shared by Laravel's `laravel new` (with a per-job
/// `PATH`/`COMPOSER_HOME` so its nested `composer create-project` uses the
/// right runtime) and WordPress's `wp core download`/`config create`/`core
/// install` (which need neither, since WP-CLI's own subcommands don't shell out
/// to Composer or rely on PATH-resolved tools).
///
/// `stdin_data`, if given, is written to the child's stdin (with a trailing
/// newline) and the pipe is then closed. This is how the admin password
/// reaches `wp core install --prompt=admin_password` without ever appearing
/// in the process's argv (world-readable via `ps`/`/proc/<pid>/cmdline`); with
/// `None`, stdin is `/dev/null` as before.
#[allow(clippy::too_many_arguments)]
async fn run_streamed(
    id: &str,
    php_cli: &Path,
    php_flags: &[String],
    entry_point: &Path,
    args: &[String],
    cwd: &Path,
    path_env: Option<&std::ffi::OsString>,
    composer_home: Option<&Path>,
    phprc: Option<&Path>,
    quiet_wp_cli_deprecations: bool,
    stdin_data: Option<&str>,
    state: &Arc<DaemonState>,
    cancel_rx: &mut watch::Receiver<bool>,
) -> StreamedOutcome {
    let mut cmd = tokio::process::Command::new(php_cli);
    cmd.args(php_flags)
        .arg(entry_point)
        .args(args)
        .current_dir(cwd);
    if let Some(p) = path_env {
        cmd.env("PATH", p);
    }
    if let Some(home) = composer_home {
        cmd.env("COMPOSER_HOME", home)
            .env("COMPOSER_NO_INTERACTION", "1");
    }
    if let Some(phprc) = phprc {
        cmd.env("PHPRC", phprc);
    }
    if quiet_wp_cli_deprecations {
        if let Ok(dir) = crate::tools::wp_cli::ensure_quiet_deprecations_scan_dir(&state.dirs) {
            cmd.env(
                "PHP_INI_SCAN_DIR",
                crate::tools::wp_cli::quiet_deprecations_scan_dir_env(&dir),
            );
        }
    }
    let label = entry_point.display().to_string();
    run_command_streamed(id, cmd, &label, stdin_data, STEP_TIMEOUT, state, cancel_rx).await
}

/// Run `cmd`, stream both pipes into the job log line by line, and wait,
/// killing the whole process group on cancel or after `timeout`.
/// `label` names the program in failure messages.
///
/// Forces `NO_COLOR=1` + `TERM=dumb` on the child: stdout/stderr are pipes (not a
/// tty), but Symfony Console / Laravel Prompts / WP-CLI still emit ANSI colour
/// and cursor-control (spinner redraws) from the inherited TERM. The job log is
/// shown in a plain `<pre>` with no terminal emulator, so those escapes render
/// literally and spinner frames stack as duplicate lines; the two env vars push
/// most tools toward undecorated, single-line output, and
/// `crate::jobs::JobRegistry::push_log` strips whatever colour/cursor escapes
/// still get through (some spinners write them unconditionally). The configured
/// outbound proxy is applied too, since every step may reach the network.
///
/// `stdin_data`, if given, is written to the child's stdin with a trailing
/// newline and the pipe is then closed; with `None`, stdin is `/dev/null`. The
/// write runs alongside the readers and stops with the run on cancel or
/// timeout.
/// Also used by [`crate::tinker`].
pub(crate) async fn run_command_streamed(
    id: &str,
    mut cmd: tokio::process::Command,
    label: &str,
    stdin_data: Option<&str>,
    timeout: Duration,
    state: &Arc<DaemonState>,
    cancel_rx: &mut watch::Receiver<bool>,
) -> StreamedOutcome {
    cmd.env("NO_COLOR", "1")
        .env("TERM", "dumb")
        .stdin(if stdin_data.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    crate::network::apply_child_env(&mut cmd, state).await;
    #[cfg(unix)]
    cmd.process_group(0);

    let mut child = match spawn_retrying_busy(&mut cmd).await {
        Ok(c) => c,
        Err(e) => {
            return StreamedOutcome::Failed(tr!(
                state.lang(),
                "daemon-create-start-failed",
                program = label,
                error = e.to_string()
            ))
        }
    };
    let pgid = child.id();

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let mut readers = Vec::new();
    if let Some(out) = stdout {
        readers.push(spawn_reader(state.clone(), id.to_owned(), out));
    }
    if let Some(err) = stderr {
        readers.push(spawn_reader(state.clone(), id.to_owned(), err));
    }
    let writer = match (stdin_data, child.stdin.take()) {
        (Some(data), Some(stdin)) => Some(spawn_writer(stdin, data.to_owned())),
        _ => None,
    };

    let deadline = tokio::time::Instant::now() + timeout;
    let aborts: Vec<_> = readers
        .iter()
        .chain(writer.iter())
        .map(tokio::task::JoinHandle::abort_handle)
        .collect();
    let stop = |aborts: &[tokio::task::AbortHandle]| {
        aborts.iter().for_each(tokio::task::AbortHandle::abort);
    };

    let result = tokio::select! {
        changed = cancel_rx.changed() => {
            let cancelled = changed.is_ok() && *cancel_rx.borrow();
            stop(&aborts);
            terminate_group(pgid, &mut child).await;
            if cancelled { StreamedOutcome::Cancelled } else { StreamedOutcome::Failed(tr!(state.lang(), "daemon-create-cancel-closed")) }
        }
        timed = tokio::time::timeout_at(deadline, child.wait()) => {
            match timed {
                Ok(Ok(status)) if status.success() => StreamedOutcome::Ok,
                Ok(Ok(status)) => StreamedOutcome::Failed(tr!(state.lang(), "daemon-create-exited-with", program = label, status = status.to_string())),
                Ok(Err(e)) => StreamedOutcome::Failed(tr!(state.lang(), "daemon-create-wait-failed", program = label, error = e.to_string())),
                Err(_) => {
                    stop(&aborts);
                    terminate_group(pgid, &mut child).await;
                    StreamedOutcome::Failed(tr!(state.lang(), "daemon-create-timed-out", program = label))
                }
            }
        }
    };

    let drain = async {
        for r in &mut readers {
            let _ = r.await;
        }
    };
    let outcome = tokio::select! {
        biased;
        () = drain => result,
        changed = cancel_rx.changed() => {
            stop(&aborts);
            kill_leftovers(pgid);
            if changed.is_ok() && *cancel_rx.borrow() { StreamedOutcome::Cancelled } else { result }
        }
        () = tokio::time::sleep_until(deadline) => {
            stop(&aborts);
            kill_leftovers(pgid);
            StreamedOutcome::Failed(tr!(state.lang(), "daemon-create-timed-out", program = label))
        }
    };
    if let Some(w) = writer {
        w.abort();
    }
    outcome
}

/// Write `data` and a trailing newline to a child's stdin, then close it. A
/// task of its own, so a child that never reads stdin can't hold up the output
/// readers, cancellation, or the timeout.
fn spawn_writer(
    mut stdin: tokio::process::ChildStdin,
    data: String,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        use tokio::io::AsyncWriteExt as _;
        if stdin.write_all(data.as_bytes()).await.is_ok() {
            let _ = stdin.write_all(b"\n").await;
        }
    })
}

/// Read a child pipe line-by-line into the job log.
fn spawn_reader<R>(state: Arc<DaemonState>, id: String, pipe: R) -> tokio::task::JoinHandle<()>
where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
    tokio::spawn(async move {
        let mut lines = BufReader::new(pipe).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            state.jobs.push_log(&id, line).await;
        }
    })
}

/// Send SIGTERM to the process group, then SIGKILL after a short grace.
async fn terminate_group(pgid: Option<u32>, child: &mut tokio::process::Child) {
    #[cfg(unix)]
    {
        kill_group(pgid, nix::sys::signal::Signal::SIGTERM);
        if tokio::time::timeout(Duration::from_secs(5), child.wait())
            .await
            .is_err()
        {
            kill_group(pgid, nix::sys::signal::Signal::SIGKILL);
            let _ = child.wait().await;
        }
    }
    #[cfg(not(unix))]
    {
        let _ = pgid;
        let _ = child.start_kill();
        let _ = child.wait().await;
    }
}

/// Kill what is left of the process group once its leader has exited, for a
/// descendant that still holds the log pipes open.
fn kill_leftovers(pgid: Option<u32>) {
    #[cfg(unix)]
    kill_group(pgid, nix::sys::signal::Signal::SIGKILL);
    #[cfg(not(unix))]
    let _ = pgid;
}

#[cfg(unix)]
fn kill_group(pgid: Option<u32>, signal: nix::sys::signal::Signal) {
    if let Some(p) = pgid {
        if let Ok(pid) = i32::try_from(p) {
            let _ = nix::sys::signal::killpg(nix::unistd::Pid::from_raw(pid), signal);
        }
    }
}

/// The Composer a job runs: Yerd's managed phar, or one from the user's PATH.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Composer {
    Managed(PathBuf),
    /// A `composer` from the user's PATH. Executed directly rather than as a
    /// PHP script, because it may be a shell shim (mise, asdf, Nix); its own
    /// `php` still resolves to the job's PHP through the composed PATH.
    External(PathBuf),
}

impl Composer {
    pub(crate) fn managed_phar(&self) -> Option<&Path> {
        match self {
            Self::Managed(phar) => Some(phar.as_path()),
            Self::External(_) => None,
        }
    }
}

pub(crate) fn resolve_composer(
    managed_phar: &Path,
    user_dirs: &[PathBuf],
    data_bin: &Path,
    data_root: &Path,
) -> Option<Composer> {
    if managed_phar.is_file() {
        return Some(Composer::Managed(managed_phar.to_path_buf()));
    }
    crate::tools::external::find_in_path(user_dirs, "composer", data_bin, data_root)
        .map(Composer::External)
}

/// Compose `PATH` = `<per-job bin> : [<node bin>] : <{data}/bin> : <user PATH> :
/// [<~/.cargo/bin>] : <inherited>`. The user's resolved PATH is appended so
/// externally-installed composer/node/bun/git/laravel are findable, while the
/// per-job bin (managed `php`), a chosen Node release's `bin`, and Yerd shims
/// keep precedence. `cargo_bin` makes cargo findable even when neither the
/// login PATH nor the daemon's own PATH lists it.
pub(crate) fn composed_path(
    job_bin: &Path,
    node_bin: Option<&Path>,
    data_bin: &Path,
    user_dirs: &[PathBuf],
    cargo_bin: Option<&Path>,
) -> std::ffi::OsString {
    let mut entries = vec![job_bin.to_path_buf()];
    entries.extend(node_bin.map(Path::to_path_buf));
    entries.push(data_bin.to_path_buf());
    entries.extend(user_dirs.iter().cloned());
    entries.extend(
        cargo_bin
            .filter(|p| std::env::join_paths([p]).is_ok())
            .map(Path::to_path_buf),
    );
    if let Some(existing) = std::env::var_os("PATH") {
        entries.extend(std::env::split_paths(&existing));
    }
    std::env::join_paths(entries).unwrap_or_else(|_| std::ffi::OsString::from(job_bin))
}

/// Single-quote a path for safe inclusion in a `/bin/sh` script, escaping any
/// embedded single quotes (`'` → `'\''`). Without this a data dir containing a
/// `'` (e.g. `/Users/o'brien/…`) would produce a broken wrapper script.
#[cfg(unix)]
fn sh_quote(p: &Path) -> String {
    format!("'{}'", p.to_string_lossy().replace('\'', "'\\''"))
}

/// Build `{job_dir}/bin` containing a `php` symlink to the chosen version and,
/// when `composer_phar` is `Some` (Yerd-managed Composer), a `composer` wrapper
/// that runs that same PHP so every `composer` call on the job's PATH (the
/// Laravel installer's nested `create-project` included) uses the requested
/// runtime (Composer derives its child PHP from `PHP_BINARY`).
/// When `None` (external Composer), no wrapper is written - Composer is found on
/// the composed PATH and runs under the managed `php` via its shebang. Unix-only.
#[cfg(unix)]
pub(crate) fn build_job_bin(
    lang: Language,
    job_dir: &Path,
    php_cli: &Path,
    composer_phar: Option<&Path>,
) -> Result<PathBuf, String> {
    use std::os::unix::fs::PermissionsExt;

    let bin = job_dir.join("bin");
    std::fs::create_dir_all(&bin).map_err(|e| format!("{}: {e}", bin.display()))?;

    let php_link = bin.join("php");
    let _ = std::fs::remove_file(&php_link);
    std::os::unix::fs::symlink(php_cli, &php_link)
        .map_err(|e| tr!(lang, "daemon-create-link-php-failed", error = e.to_string()))?;

    if let Some(phar) = composer_phar {
        let composer = bin.join("composer");
        let script = format!(
            "#!/bin/sh\nexec {} {} \"$@\"\n",
            sh_quote(php_cli),
            sh_quote(phar)
        );
        std::fs::write(&composer, script).map_err(|e| {
            tr!(
                lang,
                "daemon-create-write-wrapper-failed",
                wrapper = "composer",
                error = e.to_string()
            )
        })?;
        std::fs::set_permissions(&composer, std::fs::Permissions::from_mode(0o755)).map_err(
            |e| {
                tr!(
                    lang,
                    "daemon-create-chmod-wrapper-failed",
                    wrapper = "composer",
                    error = e.to_string()
                )
            },
        )?;
    }
    Ok(bin)
}

#[cfg(not(unix))]
pub(crate) fn build_job_bin(
    lang: Language,
    _job_dir: &Path,
    _php_cli: &Path,
    _composer_phar: Option<&Path>,
) -> Result<PathBuf, String> {
    Err(tr!(lang, "daemon-create-unsupported-platform"))
}

/// Write a `pnpm` wrapper into the job's bin that drops every `--no-ansi`
/// argument before running `real_pnpm`.
///
/// The Laravel installer appends `--no-ansi` to each command it runs whenever
/// its output is not a terminal, which is always the case under the daemon.
/// npm ignores the unknown flag, but pnpm 12 rejects it, and the installer
/// reports that failure as success, leaving the project with no
/// `node_modules` or built assets. Colour is still off because the job sets
/// `NO_COLOR`. Unix-only.
#[cfg(unix)]
fn write_pnpm_wrapper(lang: Language, job_bin: &Path, real_pnpm: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;

    let wrapper = job_bin.join("pnpm");
    let script = format!(
        "#!/bin/sh\nfor a do\n  shift\n  [ \"$a\" = --no-ansi ] || set -- \"$@\" \"$a\"\ndone\nexec {} \"$@\"\n",
        sh_quote(real_pnpm)
    );
    std::fs::write(&wrapper, script).map_err(|e| {
        tr!(
            lang,
            "daemon-create-write-wrapper-failed",
            wrapper = "pnpm",
            error = e.to_string()
        )
    })?;
    std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).map_err(|e| {
        tr!(
            lang,
            "daemon-create-chmod-wrapper-failed",
            wrapper = "pnpm",
            error = e.to_string()
        )
    })
}

#[cfg(not(unix))]
fn write_pnpm_wrapper(lang: Language, _job_bin: &Path, _real_pnpm: &Path) -> Result<(), String> {
    Err(tr!(lang, "daemon-create-unsupported-platform"))
}

fn error(code: ErrorCode, message: String) -> Response {
    Response::Error { code, message }
}

/// Spawn `cmd`, retrying while Linux reports `ETXTBSY`. A program written just
/// before it runs (the downloaded Laravel CLI) can be briefly busy, because a
/// fork on another daemon thread inherits the writer's fd until that child
/// execs; the same race `yerd_supervise` handles for site processes. `rustup-init`
/// is run the same way, see [`crate::tools::rustup`].
pub(crate) async fn spawn_retrying_busy(
    cmd: &mut tokio::process::Command,
) -> std::io::Result<tokio::process::Child> {
    const ATTEMPTS: u32 = 20;
    let mut attempt = 1;
    loop {
        match cmd.spawn() {
            Err(e) if is_text_file_busy(&e) && attempt < ATTEMPTS => {
                attempt += 1;
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            result => return result,
        }
    }
}

/// Whether `e` is `ETXTBSY`, matched on the raw errno to stay within the
/// MSRV clippy checks against (`ErrorKind::ExecutableFileBusy` is 1.83).
#[cfg(unix)]
fn is_text_file_busy(e: &std::io::Error) -> bool {
    e.raw_os_error() == Some(nix::libc::ETXTBSY)
}

#[cfg(not(unix))]
fn is_text_file_busy(_e: &std::io::Error) -> bool {
    false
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
    use yerd_core::PhpVersion;
    use yerd_ipc::{
        AuthProvider, Database, JsRuntime, LaravelOptions, StarterKit, Testing, WordPressDatabase,
        WordPressDbEngine, WordPressOptions,
    };

    fn laravel_opts() -> LaravelOptions {
        LaravelOptions {
            starter_kit: StarterKit::None,
            auth: AuthProvider::Laravel,
            livewire_class_components: false,
            teams: false,
            testing: Testing::Pest,
            database: Database::Sqlite,
            js: JsRuntime::Skip,
            git: false,
            boost: false,
            node: None,
        }
    }

    fn wordpress_opts() -> WordPressOptions {
        WordPressOptions {
            core_version: None,
            locale: "en_GB".to_owned(),
            admin_user: "admin".to_owned(),
            admin_email: "admin@blog.test".to_owned(),
            admin_password: "hunter2hunter2".to_owned(),
            site_title: "My Blog".to_owned(),
            table_prefix: "wp_".to_owned(),
            database: WordPressDatabase {
                engine: WordPressDbEngine::Mysql,
                name: "blog".to_owned(),
            },
        }
    }

    fn laravel_spec(name: &str, parent: &Path) -> CreateSiteSpec {
        CreateSiteSpec {
            name: name.to_owned(),
            parent_dir: parent.to_path_buf(),
            php: PhpVersion::new(8, 3),
            secure: false,
            framework: Framework::Laravel {
                options: laravel_opts(),
            },
        }
    }

    fn wordpress_spec(name: &str, parent: &Path) -> CreateSiteSpec {
        CreateSiteSpec {
            name: name.to_owned(),
            parent_dir: parent.to_path_buf(),
            php: PhpVersion::new(8, 3),
            secure: true,
            framework: Framework::Wordpress {
                options: wordpress_opts(),
            },
        }
    }

    #[test]
    fn check_target_dir_accepts_absent_and_empty() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(check_target_dir(Language::En, &tmp.path().join("nope")).is_ok());
        let empty = tmp.path().join("empty");
        std::fs::create_dir(&empty).unwrap();
        assert!(check_target_dir(Language::En, &empty).is_ok());
        std::fs::write(empty.join("f"), b"x").unwrap();
        assert!(check_target_dir(Language::En, &empty).is_err());
    }

    #[test]
    fn check_target_dir_errors_on_unreadable_path() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path().join("afile");
        std::fs::write(&f, b"x").unwrap();
        let err = check_target_dir(Language::En, &f).unwrap_err();
        assert!(err.contains("cannot read"), "got {err:?}");
    }

    #[test]
    fn probe_writable_accepts_dir_and_rejects_non_dir() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(probe_writable(Language::En, tmp.path()).is_ok());
        let leftovers: Vec<_> = std::fs::read_dir(tmp.path())
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains("yerd-write-probe"))
            .collect();
        assert!(leftovers.is_empty(), "probe file should be removed");

        let f = tmp.path().join("afile");
        std::fs::write(&f, b"x").unwrap();
        assert!(probe_writable(Language::En, &f).is_err());
        assert!(probe_writable(Language::En, &tmp.path().join("missing")).is_err());
    }

    #[test]
    fn error_builds_response_error() {
        match error(ErrorCode::InvalidPath, "nope".to_owned()) {
            Response::Error { code, message } => {
                assert_eq!(code, ErrorCode::InvalidPath);
                assert_eq!(message, "nope");
            }
            other => panic!("expected error, got {other:?}"),
        }
    }

    #[test]
    fn is_cancelled_reflects_current_value() {
        let (tx, rx) = watch::channel(false);
        assert!(!is_cancelled(&rx));
        let _ = tx.send(true);
        assert!(is_cancelled(&rx));
    }

    #[cfg(unix)]
    async fn job_log(state: &DaemonState, id: &str) -> Vec<String> {
        match state.jobs.poll(id, 0).await {
            Response::JobProgress { log, .. } => log,
            other => panic!("expected JobProgress, got {other:?}"),
        }
    }

    /// A failed create keeps the untranslated `error: ` wire prefix on its job
    /// log line while the message after it follows the daemon's language.
    #[cfg(unix)]
    #[tokio::test]
    async fn failed_create_keeps_error_prefix_and_localises_the_message() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(crate::test_support::state_in(tmp.path()));
        state.language.set(Language::Fr);
        let (id, cancel_rx) = state.jobs.create().await;
        let spec = laravel_spec("blog", tmp.path());
        run_job(
            id.clone(),
            "blog".to_owned(),
            spec,
            state.clone(),
            cancel_rx,
        )
        .await;
        let log = job_log(&state, &id).await;
        let line = log
            .iter()
            .find_map(|l| l.strip_prefix("error: "))
            .unwrap_or_else(|| panic!("no error: line in {log:?}"));
        assert_eq!(line, "PHP 8.3 n'est pas installé");
    }

    /// Job phase names are wire tokens the GUI matches, so a French daemon still
    /// reports them in English.
    #[cfg(unix)]
    #[tokio::test]
    async fn french_create_reports_english_phase_names() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(crate::test_support::state_in(tmp.path()));
        state.language.set(Language::Fr);
        let (id, cancel_rx) = state.jobs.create().await;
        let spec = CreateSiteSpec {
            framework: Framework::Codeigniter,
            ..laravel_spec("shop", tmp.path())
        };
        run_job(
            id.clone(),
            "shop".to_owned(),
            spec,
            state.clone(),
            cancel_rx,
        )
        .await;
        match state.jobs.poll(&id, 0).await {
            Response::JobProgress { phase, state, .. } => {
                assert_eq!(phase, "Preflight");
                assert_eq!(state, JobState::Failed);
            }
            other => panic!("expected JobProgress, got {other:?}"),
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn run_command_streamed_logs_both_pipes() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(crate::test_support::state_in(tmp.path()));
        let (id, _job_rx) = state.jobs.create().await;
        let (_tx, mut rx) = watch::channel(false);
        let mut cmd = tokio::process::Command::new("/bin/sh");
        cmd.args(["-c", "echo a; echo b >&2"]);
        let out = run_command_streamed(&id, cmd, "sh", None, STEP_TIMEOUT, &state, &mut rx).await;
        assert!(matches!(out, StreamedOutcome::Ok));
        let log = job_log(&state, &id).await;
        assert!(log.iter().any(|l| l == "a"), "{log:?}");
        assert!(log.iter().any(|l| l == "b"), "{log:?}");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn run_command_streamed_stops_a_descendant_holding_the_pipes() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(crate::test_support::state_in(tmp.path()));
        let (id, _job_rx) = state.jobs.create().await;
        let (tx, mut rx) = watch::channel(false);
        let canceller = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(300)).await;
            let _ = tx.send(true);
            tx
        });
        let mut cmd = tokio::process::Command::new("/bin/sh");
        cmd.args(["-c", "sleep 30 & echo started"]);
        let started = std::time::Instant::now();
        let out = run_command_streamed(&id, cmd, "sh", None, STEP_TIMEOUT, &state, &mut rx).await;
        assert!(matches!(out, StreamedOutcome::Cancelled));
        assert!(started.elapsed() < Duration::from_secs(10));
        assert!(job_log(&state, &id).await.iter().any(|l| l == "started"));
        drop(canceller.await.unwrap());

        let (_tx, mut rx) = watch::channel(false);
        let mut cmd = tokio::process::Command::new("/bin/sh");
        cmd.args(["-c", "sleep 30 & exit 0"]);
        let started = std::time::Instant::now();
        let out = run_command_streamed(
            &id,
            cmd,
            "sh",
            None,
            Duration::from_millis(300),
            &state,
            &mut rx,
        )
        .await;
        assert!(matches!(out, StreamedOutcome::Failed(ref m) if m.contains("timed out")));
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn run_command_streamed_kills_the_child_on_cancel() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(crate::test_support::state_in(tmp.path()));
        let (id, _job_rx) = state.jobs.create().await;
        let (tx, mut rx) = watch::channel(false);
        let canceller = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(200)).await;
            let _ = tx.send(true);
            tx
        });
        let mut cmd = tokio::process::Command::new("sleep");
        cmd.arg("30");
        let started = std::time::Instant::now();
        let out =
            run_command_streamed(&id, cmd, "sleep", None, STEP_TIMEOUT, &state, &mut rx).await;
        assert!(matches!(out, StreamedOutcome::Cancelled));
        assert!(started.elapsed() < Duration::from_secs(20));
        drop(canceller.await.unwrap());
    }

    #[tokio::test]
    async fn start_rejects_invalid_site_name() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(crate::test_support::state_in(tmp.path()));
        let spec = laravel_spec("Not A Valid Name!", tmp.path());
        match start(spec, state).await {
            Response::Error { code, .. } => assert_eq!(code, ErrorCode::InvalidPath),
            other => panic!("expected error, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn start_accepts_wordpress_framework() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(crate::test_support::state_in(tmp.path()));
        let spec = wordpress_spec("blog", tmp.path());
        match start(spec, state).await {
            Response::JobStarted { .. } => {}
            other => panic!("expected JobStarted, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn start_accepts_composer_frameworks() {
        for framework in [Framework::Codeigniter, Framework::Cakephp, Framework::Slim] {
            let tmp = tempfile::tempdir().unwrap();
            let state = Arc::new(crate::test_support::state_in(tmp.path()));
            let spec = CreateSiteSpec {
                name: "app".to_owned(),
                parent_dir: tmp.path().to_path_buf(),
                php: PhpVersion::new(8, 3),
                secure: false,
                framework,
            };
            match start(spec, state).await {
                Response::JobStarted { .. } => {}
                other => panic!("expected JobStarted, got {other:?}"),
            }
        }
    }

    #[tokio::test]
    async fn ensure_managed_tool_short_circuits_on_managed_marker() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(crate::test_support::state_in(tmp.path()));
        let tool_dir = state.dirs.data.join("tools").join("wp-cli");
        std::fs::create_dir_all(&tool_dir).unwrap();
        std::fs::write(tool_dir.join(".version"), "v2.12.0\n").unwrap();
        let result = ensure_managed_tool("job", Tool::WpCli, &state).await;
        assert!(result.is_ok());
    }

    /// The regression behind issue #150: an external `wp` on the user's PATH
    /// satisfies [`ensure_tool`] but must not satisfy [`ensure_managed_tool`],
    /// because the WordPress job only ever runs the managed `boot-fs.php`.
    /// With nothing managed, the managed variant proceeds to a real install,
    /// which fails fast here because these dirs contain no PHP to run
    /// Composer with - no network is touched.
    #[cfg(unix)]
    #[tokio::test]
    async fn external_wp_satisfies_ensure_tool_but_not_ensure_managed_tool() {
        use std::os::unix::fs::PermissionsExt as _;

        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(crate::test_support::state_in(tmp.path()));
        let ext = tmp.path().join("extbin");
        std::fs::create_dir_all(&ext).unwrap();
        let wp = ext.join("wp");
        std::fs::write(&wp, b"#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&wp, std::fs::Permissions::from_mode(0o755)).unwrap();

        let user_dirs = vec![ext];
        let external_ok = ensure_tool("job", Tool::WpCli, &user_dirs, &state).await;
        assert!(external_ok.is_ok());

        let err = ensure_managed_tool("job", Tool::WpCli, &state)
            .await
            .unwrap_err();
        assert!(err.contains("failed to install WP-CLI"), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn composed_path_puts_job_bin_first() {
        let job_bin = Path::new("/jobs/abc/bin");
        let data_bin = Path::new("/data/bin");
        let user = vec![PathBuf::from("/opt/homebrew/bin")];
        let composed = composed_path(job_bin, None, data_bin, &user, None);
        let entries: Vec<PathBuf> = std::env::split_paths(&composed).collect();
        assert_eq!(entries.first().unwrap(), job_bin);
        assert_eq!(entries.get(1).unwrap(), data_bin);
        assert!(entries.iter().any(|p| p == Path::new("/opt/homebrew/bin")));
    }

    #[cfg(unix)]
    #[test]
    fn composed_path_puts_a_chosen_node_ahead_of_the_shims() {
        let job_bin = Path::new("/jobs/abc/bin");
        let node_bin = Path::new("/data/tools/node-versions/22.12.0/node-v22.12.0/bin");
        let data_bin = Path::new("/data/bin");
        let composed = composed_path(job_bin, Some(node_bin), data_bin, &[], None);
        let entries: Vec<PathBuf> = std::env::split_paths(&composed).collect();
        assert_eq!(entries.first().unwrap(), job_bin);
        assert_eq!(entries.get(1).unwrap(), node_bin);
        assert_eq!(entries.get(2).unwrap(), data_bin);
    }

    #[cfg(unix)]
    #[test]
    fn composed_path_puts_cargo_bin_after_user_dirs_before_inherited() {
        let job_bin = Path::new("/jobs/abc/bin");
        let data_bin = Path::new("/data/bin");
        let cargo_bin = Path::new("/home/u/.cargo/bin");
        let user = vec![PathBuf::from("/opt/homebrew/bin")];
        let composed = composed_path(job_bin, None, data_bin, &user, Some(cargo_bin));
        let entries: Vec<PathBuf> = std::env::split_paths(&composed).collect();
        assert_eq!(entries.get(2).unwrap(), Path::new("/opt/homebrew/bin"));
        assert_eq!(entries.get(3).unwrap(), cargo_bin);
        let inherited = std::env::var_os("PATH").map_or(0, |p| std::env::split_paths(&p).count());
        assert_eq!(entries.len(), 4 + inherited);
    }

    #[cfg(unix)]
    #[test]
    fn composed_path_without_cargo_bin_adds_nothing() {
        let job_bin = Path::new("/jobs/abc/bin");
        let data_bin = Path::new("/data/bin");
        let user = vec![PathBuf::from("/opt/homebrew/bin")];
        let with = composed_path(job_bin, None, data_bin, &user, Some(Path::new("/c/bin")));
        let without = composed_path(job_bin, None, data_bin, &user, None);
        assert_eq!(
            std::env::split_paths(&with).count(),
            std::env::split_paths(&without).count() + 1
        );
        assert!(!std::env::split_paths(&without).any(|p| p == Path::new("/c/bin")));
    }

    #[cfg(unix)]
    #[test]
    fn composed_path_skips_an_unjoinable_cargo_bin_and_keeps_the_rest() {
        let job_bin = Path::new("/jobs/abc/bin");
        let data_bin = Path::new("/data/bin");
        let user = vec![PathBuf::from("/opt/homebrew/bin")];
        let cargo_bin = Path::new("/home/dev:work/.cargo/bin");
        let with = composed_path(job_bin, None, data_bin, &user, Some(cargo_bin));
        let without = composed_path(job_bin, None, data_bin, &user, None);
        assert_eq!(with, without);
        assert!(std::env::split_paths(&with).any(|p| p == Path::new("/opt/homebrew/bin")));
    }

    #[cfg(unix)]
    #[test]
    fn sh_quote_escapes_embedded_single_quotes() {
        assert_eq!(sh_quote(Path::new("/Users/obrien")), "'/Users/obrien'");
        assert_eq!(
            sh_quote(Path::new("/Users/o'brien/data")),
            "'/Users/o'\\''brien/data'"
        );
    }

    #[cfg(unix)]
    #[test]
    fn build_job_bin_links_php_and_writes_composer_wrapper() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let job_dir = tmp.path().join("job");
        let php = tmp.path().join("php-bin");
        std::fs::write(&php, b"#!fake-php").unwrap();
        let phar = tmp.path().join("composer.phar");
        std::fs::write(&phar, b"phar").unwrap();

        let bin = build_job_bin(Language::En, &job_dir, &php, Some(phar.as_path())).unwrap();
        assert_eq!(std::fs::read_link(bin.join("php")).unwrap(), php);
        let wrapper = std::fs::read_to_string(bin.join("composer")).unwrap();
        assert!(wrapper.starts_with("#!/bin/sh\n"));
        assert!(wrapper.contains(&php.to_string_lossy().into_owned()));
        assert!(wrapper.contains(&phar.to_string_lossy().into_owned()));
        let mode = std::fs::metadata(bin.join("composer"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0o111, "wrapper should be executable");
    }

    #[cfg(unix)]
    #[test]
    fn pnpm_wrapper_drops_no_ansi_and_keeps_other_args() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let job_bin = tmp.path().join("bin");
        std::fs::create_dir_all(&job_bin).unwrap();
        let real_dir = tmp.path().join("it's real");
        std::fs::create_dir_all(&real_dir).unwrap();
        let real = real_dir.join("pnpm");
        std::fs::write(&real, b"#!/bin/sh\nfor a do printf '[%s]' \"$a\"; done\n").unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o755)).unwrap();

        write_pnpm_wrapper(Language::En, &job_bin, &real).unwrap();

        let cases: &[(&[&str], &str)] = &[
            (
                &["install", "--ignore-scripts", "--no-ansi"],
                "[install][--ignore-scripts]",
            ),
            (&["build", "--no-ansi"], "[build]"),
            (&["--no-ansi"], ""),
            (&["run", "a b", "--no-ansi-x"], "[run][a b][--no-ansi-x]"),
            (&[], ""),
        ];
        for (args, want) in cases {
            let out = std::process::Command::new(job_bin.join("pnpm"))
                .args(*args)
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}");
            assert_eq!(String::from_utf8_lossy(&out.stdout), *want, "{args:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn build_job_bin_without_phar_writes_no_composer_wrapper() {
        let tmp = tempfile::tempdir().unwrap();
        let job_dir = tmp.path().join("job");
        let php = tmp.path().join("php-bin");
        std::fs::write(&php, b"#!fake-php").unwrap();

        let bin = build_job_bin(Language::En, &job_dir, &php, None).unwrap();
        assert!(bin.join("php").exists());
        assert!(!bin.join("composer").exists());
    }

    #[test]
    fn resolve_composer_prefers_managed_phar() {
        let tmp = tempfile::tempdir().unwrap();
        let phar = tmp.path().join("composer.phar");
        std::fs::write(&phar, b"phar").unwrap();
        let got = resolve_composer(&phar, &[], &tmp.path().join("bin"), tmp.path());
        assert_eq!(got, Some(Composer::Managed(phar)));
    }

    #[cfg(unix)]
    #[test]
    fn resolve_composer_falls_back_to_external_on_path() {
        use std::os::unix::fs::PermissionsExt as _;

        let tmp = tempfile::tempdir().unwrap();
        let ext = tmp.path().join("extbin");
        std::fs::create_dir_all(&ext).unwrap();
        let shim = ext.join("composer");
        std::fs::write(&shim, b"#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).unwrap();

        let data = tmp.path().join("data");
        std::fs::create_dir_all(&data).unwrap();

        let got = resolve_composer(
            &data.join("composer.phar"),
            &[ext],
            &data.join("bin"),
            &data,
        );
        assert_eq!(got, Some(Composer::External(shim)));
    }

    #[test]
    fn resolve_composer_none_without_managed_or_external() {
        let tmp = tempfile::tempdir().unwrap();
        let got = resolve_composer(
            &tmp.path().join("missing.phar"),
            &[],
            &tmp.path().join("bin"),
            tmp.path(),
        );
        assert_eq!(got, None);
    }
}
