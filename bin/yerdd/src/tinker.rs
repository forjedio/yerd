//! Run a PHP snippet once in a Laravel site's application context ("Tinker").
//!
//! The snippet runs as `php artisan tinker --execute=<driver>` in the site's
//! project root, with the site's PHP CLI and its `PHPRC`. The code itself is
//! sent on stdin, so it never appears in the child's argv (`ps`). [`DRIVER`] is
//! fixed and holds no user input. It runs the snippet through PsySH's
//! `CodeCleaner`, which returns the last expression's value the way the Tinker
//! REPL does, and `dump()`s that value. Plain `--execute` would discard it, and
//! piping into interactive `tinker` joins lines that lack a semicolon and stops
//! at the first parse error.
//!
//! Tinker's `--execute` always returns 0: PsySH's `Shell::execute()` prints a
//! thrown error and swallows it. So the driver sets the exit status itself. On
//! an error it registers a shutdown function that exits 1 and rethrows, so
//! PsySH still prints the error in its usual format. A snippet's own `exit(n)`
//! (which PsySH turns into a `BreakException`) exits with `n`, though the job
//! only records failure, so the CLI exits 1 for any non-zero `n`. Both exits are
//! `eval`'d strings because PsySH's `ExitPass` rewrites any `exit` in the
//! driver's own code into a `BreakException`.
//!
//! A run is a private job (see [`crate::jobs::JobRegistry::create_private`]):
//! its output can hold config values or user rows, and AI agents must not read
//! it.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use yerd_core::Language;
use yerd_i18n::tr;
use yerd_ipc::{ErrorCode, JobState, Response};

use crate::create_site::{run_command_streamed, StreamedOutcome};
use crate::state::DaemonState;

/// How long a snippet may run before its process group is killed.
pub const TIMEOUT: Duration = Duration::from_secs(300);

/// Largest snippet accepted, in bytes.
pub const MAX_CODE_BYTES: usize = 256 * 1024;

/// The fixed code passed to `--execute`. It reads the snippet from stdin,
/// cleans it with PsySH (adding the implicit return of the last expression),
/// evaluates it, and dumps any value. `NoReturnValue` marks a snippet whose
/// last statement is not an expression, such as `foreach`. Laravel's
/// `CliDumper` appends the dump's source location (always PsySH's eval'd code
/// here), so the driver turns that off where the method exists; older Laravel
/// versions lack it. See the module docs for how it sets the exit status.
pub const DRIVER: &str = concat!(
    "if (method_exists('Illuminate\\\\Foundation\\\\Console\\\\CliDumper', 'dontIncludeSource')) {",
    " \\Illuminate\\Foundation\\Console\\CliDumper::dontIncludeSource();",
    " }",
    " try {",
    " $__yerd_code = (new \\Psy\\CodeCleaner())->clean(explode(\"\\n\", stream_get_contents(STDIN)));",
    " if ($__yerd_code === false) { throw new \\ParseError(\"Unexpected end of input\"); }",
    " $__yerd_ret = eval($__yerd_code);",
    " if (!$__yerd_ret instanceof \\Psy\\CodeCleaner\\NoReturnValue) { dump($__yerd_ret); }",
    " } catch (\\Psy\\Exception\\BreakException $__yerd_e) {",
    " eval('exit(' . (int) $__yerd_e->getCode() . ');');",
    " } catch (\\Throwable $__yerd_e) {",
    " register_shutdown_function(static function () { eval('exit(1);'); });",
    " throw $__yerd_e;",
    " }",
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CodeProblem {
    Empty,
    TooLarge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProjectProblem {
    NotLaravel,
    TinkerMissing,
}

/// Start a Tinker run for `site`. Validates synchronously, then returns
/// [`Response::JobStarted`] for a private job.
pub async fn start(site: &str, code: String, state: Arc<DaemonState>) -> Response {
    let lang = state.lang();
    if let Some(problem) = code_problem(&code) {
        return invalid(code_message(lang, problem));
    }
    let (root, php) = {
        let guard = state.router.read().await;
        match guard.get(site) {
            Some(s) => (s.document_root().to_path_buf(), s.php()),
            None => {
                return Response::Error {
                    code: ErrorCode::NotFound,
                    message: tr!(lang, "daemon-tinker-no-site", site = site),
                }
            }
        }
    };
    if let Some(problem) = project_problem(&root) {
        return invalid(project_message(lang, problem, site));
    }
    let php_cli = crate::php_install::cli_binary_path(&state.dirs, php);
    if !php_cli.is_file() {
        return Response::Error {
            code: ErrorCode::Internal,
            message: tr!(lang, "daemon-wp-php-missing", version = php.to_string()),
        };
    }
    let phprc = crate::php_install::cli_phprc(&state.dirs, php);

    let (job_id, cancel) = state.jobs.create_private().await;
    tokio::spawn(run(
        job_id.clone(),
        root,
        php_cli,
        phprc,
        code,
        state,
        cancel,
    ));
    Response::JobStarted { job_id }
}

async fn run(
    id: String,
    root: PathBuf,
    php_cli: PathBuf,
    phprc: Option<PathBuf>,
    code: String,
    state: Arc<DaemonState>,
    mut cancel: watch::Receiver<bool>,
) {
    let mut cmd = tokio::process::Command::new(&php_cli);
    cmd.args(command_args()).current_dir(&root);
    if let Some(phprc) = phprc {
        cmd.env("PHPRC", phprc);
    }
    let outcome = run_command_streamed(
        &id,
        cmd,
        "artisan tinker",
        Some(&code),
        TIMEOUT,
        &state,
        &mut cancel,
    )
    .await;
    let (job_state, error) = match outcome {
        StreamedOutcome::Ok => (JobState::Succeeded, None),
        StreamedOutcome::Cancelled => (JobState::Cancelled, None),
        StreamedOutcome::Failed(message) => (JobState::Failed, Some(message)),
    };
    state.jobs.finish(&id, job_state, error).await;
}

/// The child's argv after the PHP binary: PHP errors go to stderr (also
/// captured), and `--no-ansi` keeps Symfony Console output plain.
#[must_use]
pub fn command_args() -> Vec<String> {
    vec![
        "-d".to_owned(),
        "display_errors=stderr".to_owned(),
        "artisan".to_owned(),
        "tinker".to_owned(),
        "--no-ansi".to_owned(),
        format!("--execute={DRIVER}"),
    ]
}

fn code_problem(code: &str) -> Option<CodeProblem> {
    if code.trim().is_empty() {
        Some(CodeProblem::Empty)
    } else if code.len() > MAX_CODE_BYTES {
        Some(CodeProblem::TooLarge)
    } else {
        None
    }
}

/// The driver needs PsySH's classes, which `laravel/tinker` brings in.
fn project_problem(root: &Path) -> Option<ProjectProblem> {
    if !crate::laravel_detect::is_laravel(root) {
        Some(ProjectProblem::NotLaravel)
    } else if !root.join("vendor/laravel/tinker").is_dir()
        || !root.join("vendor/psy/psysh").is_dir()
    {
        Some(ProjectProblem::TinkerMissing)
    } else {
        None
    }
}

fn code_message(lang: Language, problem: CodeProblem) -> String {
    match problem {
        CodeProblem::Empty => tr!(lang, "daemon-tinker-empty"),
        CodeProblem::TooLarge => tr!(
            lang,
            "daemon-tinker-too-large",
            max = (MAX_CODE_BYTES / 1024).to_string()
        ),
    }
}

fn project_message(lang: Language, problem: ProjectProblem, site: &str) -> String {
    match problem {
        ProjectProblem::NotLaravel => tr!(lang, "daemon-tinker-not-laravel", site = site),
        ProjectProblem::TinkerMissing => tr!(lang, "daemon-tinker-not-installed", site = site),
    }
}

fn invalid(message: String) -> Response {
    Response::Error {
        code: ErrorCode::InvalidPath,
        message,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::test_support::state_in;

    #[test]
    fn driver_never_carries_user_code_and_reads_stdin() {
        let args = command_args();
        assert_eq!(args.last().unwrap(), &format!("--execute={DRIVER}"));
        assert!(DRIVER.contains("stream_get_contents(STDIN)"));
        assert!(DRIVER.contains("\\Psy\\CodeCleaner()"));
        assert!(DRIVER.contains("NoReturnValue"));
        assert!(
            DRIVER.contains("CliDumper::dontIncludeSource();") && DRIVER.contains("method_exists("),
            "dumps must not carry Laravel's source suffix, guarded for older Laravel"
        );
        assert!(
            !DRIVER.contains("__psysh__"),
            "PsySH rejects code that touches $__psysh__"
        );
        assert!(
            DRIVER.contains("register_shutdown_function(static function () { eval('exit(1);'); })"),
            "a thrown error must exit 1, since Tinker's --execute always returns 0"
        );
        assert!(
            !DRIVER.replace("eval('exit(", "").contains("exit("),
            "a bare exit in the driver is rewritten by PsySH's ExitPass"
        );
        assert_eq!(
            &args[..5],
            [
                "-d",
                "display_errors=stderr",
                "artisan",
                "tinker",
                "--no-ansi"
            ]
        );
    }

    #[test]
    fn code_is_checked_before_a_job_starts() {
        assert_eq!(code_problem(""), Some(CodeProblem::Empty));
        assert_eq!(code_problem(" \n\t"), Some(CodeProblem::Empty));
        assert_eq!(code_problem("User::count()"), None);
        assert_eq!(
            code_problem(&"x".repeat(MAX_CODE_BYTES + 1)),
            Some(CodeProblem::TooLarge)
        );
        assert_eq!(code_problem(&"x".repeat(MAX_CODE_BYTES)), None);
    }

    #[test]
    fn projects_need_artisan_and_tinker() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        assert_eq!(project_problem(root), Some(ProjectProblem::NotLaravel));

        std::fs::write(root.join("artisan"), "<?php").unwrap();
        assert_eq!(project_problem(root), Some(ProjectProblem::TinkerMissing));

        std::fs::create_dir_all(root.join("vendor/laravel/tinker")).unwrap();
        assert_eq!(project_problem(root), Some(ProjectProblem::TinkerMissing));

        std::fs::create_dir_all(root.join("vendor/psy/psysh")).unwrap();
        assert_eq!(project_problem(root), None);
    }

    #[test]
    fn every_problem_has_a_message() {
        for problem in [CodeProblem::Empty, CodeProblem::TooLarge] {
            assert!(!code_message(Language::En, problem).contains("daemon-tinker"));
        }
        for problem in [ProjectProblem::NotLaravel, ProjectProblem::TinkerMissing] {
            let message = project_message(Language::En, problem, "app");
            assert!(message.contains("app"), "{message}");
            assert!(!message.contains("daemon-tinker"), "{message}");
        }
    }

    #[tokio::test]
    async fn an_unknown_site_is_not_found() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let r = start("nope", "1 + 1".into(), state).await;
        assert!(matches!(
            r,
            Response::Error {
                code: ErrorCode::NotFound,
                ..
            }
        ));
    }

    #[tokio::test]
    async fn empty_code_is_refused_before_the_site_lookup() {
        let tmp = tempfile::tempdir().unwrap();
        let state = Arc::new(state_in(tmp.path()));
        let r = start("nope", "   ".into(), state).await;
        assert!(matches!(
            r,
            Response::Error {
                code: ErrorCode::InvalidPath,
                ..
            }
        ));
    }

    #[cfg(unix)]
    mod end_to_end {
        use super::*;
        use std::os::unix::fs::PermissionsExt;
        use yerd_core::{PhpVersion, Site};

        /// A Laravel-shaped site whose PHP CLI is `script`, a shell script.
        async fn site_with_php(tmp: &Path, script: &str) -> Arc<DaemonState> {
            let state = state_in(tmp);
            let root = tmp.join("app");
            std::fs::create_dir_all(root.join("vendor/laravel/tinker")).unwrap();
            std::fs::create_dir_all(root.join("vendor/psy/psysh")).unwrap();
            std::fs::write(root.join("artisan"), "<?php").unwrap();
            let php = PhpVersion::new(8, 4);
            let cli = crate::php_install::cli_binary_path(&state.dirs, php);
            std::fs::create_dir_all(cli.parent().unwrap()).unwrap();
            std::fs::write(&cli, script).unwrap();
            std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o755)).unwrap();
            let site = Site::linked("app", root.to_str().unwrap(), php).unwrap();
            state.router.write().await.insert(site).unwrap();
            Arc::new(state)
        }

        async fn run_to_end(state: &Arc<DaemonState>, code: &str) -> (String, Response) {
            let Response::JobStarted { job_id } = start("app", code.into(), state.clone()).await
            else {
                panic!("no job started");
            };
            for _ in 0..500 {
                let r = state.jobs.poll(&job_id, 0).await;
                if let Response::JobProgress { state: s, .. } = &r {
                    if *s != JobState::Running {
                        return (job_id, r);
                    }
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            panic!("job never finished");
        }

        #[tokio::test]
        async fn code_reaches_the_child_on_stdin_not_argv() {
            let tmp = tempfile::tempdir().unwrap();
            let state = site_with_php(
                tmp.path(),
                "#!/bin/sh\nprintf 'cmd:%s %s %s\\n' \"$3\" \"$4\" \"$5\"\ncase \"$*\" in *SECRET*) echo leaked;; esac\nsed 's/^/in:/'\n",
            )
            .await;
            let (job_id, r) = run_to_end(&state, "echo 'SECRET';").await;
            let Response::JobProgress { state: s, log, .. } = r else {
                panic!("expected progress");
            };
            assert_eq!(s, JobState::Succeeded, "{log:?}");
            assert!(
                log.contains(&"cmd:artisan tinker --no-ansi".to_owned()),
                "{log:?}"
            );
            assert!(log.contains(&"in:echo 'SECRET';".to_owned()), "{log:?}");
            assert!(!log.contains(&"leaked".to_owned()), "{log:?}");

            assert!(matches!(
                state.jobs.poll_as_agent(&job_id, 0).await,
                Response::Error {
                    code: ErrorCode::NotFound,
                    ..
                }
            ));
        }

        #[tokio::test]
        async fn a_child_that_never_reads_stdin_can_still_be_cancelled() {
            let tmp = tempfile::tempdir().unwrap();
            let state = site_with_php(tmp.path(), "#!/bin/sh\nexec sleep 30\n").await;
            let code = "x".repeat(MAX_CODE_BYTES);
            let Response::JobStarted { job_id } = start("app", code, state.clone()).await else {
                panic!("no job started");
            };
            tokio::time::sleep(Duration::from_millis(200)).await;
            state.jobs.cancel(&job_id).await;
            for _ in 0..500 {
                if let Response::JobProgress { state: s, .. } = state.jobs.poll(&job_id, 0).await {
                    if s != JobState::Running {
                        assert_eq!(s, JobState::Cancelled);
                        return;
                    }
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            panic!("a blocked stdin write held the run past its cancel");
        }

        #[tokio::test]
        async fn a_failing_snippet_fails_the_job_and_keeps_its_output() {
            let tmp = tempfile::tempdir().unwrap();
            let state = site_with_php(
                tmp.path(),
                "#!/bin/sh\necho before\necho '   RuntimeException  boom.' >&2\nexit 1\n",
            )
            .await;
            let (_, r) = run_to_end(&state, "throw new RuntimeException('boom');").await;
            let Response::JobProgress {
                state: s,
                log,
                error,
                ..
            } = r
            else {
                panic!("expected progress");
            };
            assert_eq!(s, JobState::Failed);
            assert!(error.is_some());
            assert!(log.contains(&"before".to_owned()), "{log:?}");
            assert!(
                log.iter().any(|l| l.contains("RuntimeException  boom.")),
                "{log:?}"
            );
        }
    }
}
