//! `yerd tinker [<site>] -e <code>`: run PHP code once in a Laravel site's
//! application context through the daemon's Tinker job, streaming its output.
//!
//! Ctrl-C is watched from before the job is submitted. The first press asks
//! the daemon to cancel the run (as soon as the job id is known) and keeps
//! polling so the final output still prints; a second press stops waiting
//! (exit 130), even while a request to the daemon is still pending.
//!
//! With `--json` nothing streams: the CLI follows the job quietly and prints
//! the final `job_progress` response, its `log` holding the lines collected
//! while following (the daemon keeps a bounded log, see the CLI docs).

use std::future::Future as _;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use tokio::sync::mpsc::UnboundedReceiver;
use yerd_ipc::{JobState, Request, Response};

use crate::transport;

const POLL_INTERVAL: Duration = Duration::from_millis(250);

/// Run `yerd tinker`.
pub async fn run(site: Option<&str>, execute: &str, json: bool) -> ExitCode {
    let code = match code_from(execute, || {
        let mut buf = String::new();
        std::io::stdin().read_to_string(&mut buf).map(|_| buf)
    }) {
        Ok(code) => code,
        Err(e) => {
            eprintln!(
                "yerd: {}",
                crate::t!("cli-tinker-read-stdin-failed", error = e.to_string())
            );
            return ExitCode::from(74);
        }
    };
    let site = match site {
        Some(name) => name.to_owned(),
        None => match site_here(json).await {
            Ok(Some(name)) => name,
            Ok(None) => {
                eprintln!("yerd: {}", crate::t!("cli-tinker-no-site-here"));
                return ExitCode::from(2);
            }
            Err(code) => return code,
        },
    };

    let mut interrupts = ctrl_c_presses().await;
    let request = Request::RunTinker { site, code };
    let submit = transport::exchange(&request);
    tokio::pin!(submit);
    let mut cancel_requested = false;
    let reply = loop {
        tokio::select! {
            biased;
            reply = &mut submit => break reply,
            Some(()) = interrupts.recv() => {
                if cancel_requested {
                    return ExitCode::from(130);
                }
                cancel_requested = true;
                eprintln!("yerd: {}", crate::t!("cli-tinker-cancelling"));
            }
        }
    };
    let job_id = match reply {
        Ok(Response::JobStarted { job_id }) => job_id,
        other => return report_failure(other, json),
    };
    if cancel_requested && !send_cancel(&job_id, &mut interrupts).await {
        return ExitCode::from(130);
    }
    follow(&job_id, interrupts, cancel_requested, json).await
}

/// The code to run: `-` reads it all from stdin, anything else is the code.
///
/// # Errors
/// Whatever `read_stdin` returns when `-` is given.
pub fn code_from(
    execute: &str,
    read_stdin: impl FnOnce() -> std::io::Result<String>,
) -> std::io::Result<String> {
    if execute == "-" {
        read_stdin()
    } else {
        Ok(execute.to_owned())
    }
}

/// The site whose project root contains `dir`, preferring the deepest root
/// when sites nest. `roots` pairs each site name with its project root; both
/// the roots and `dir` should be canonical so symlinked paths compare equal.
#[must_use]
pub fn site_for_dir<'a>(roots: &'a [(String, PathBuf)], dir: &Path) -> Option<&'a str> {
    roots
        .iter()
        .filter(|(_, root)| dir.starts_with(root))
        .max_by_key(|(_, root)| root.as_os_str().len())
        .map(|(name, _)| name.as_str())
}

/// The site containing the current directory. `Err` carries the exit code
/// after the failure has been reported.
async fn site_here(json: bool) -> Result<Option<String>, ExitCode> {
    let Ok(cwd) = std::env::current_dir() else {
        return Ok(None);
    };
    match transport::exchange(&Request::ListSites).await {
        Ok(Response::Sites { sites }) => Ok(site_containing(
            sites
                .iter()
                .map(|e| (e.site.name(), e.site.document_root())),
            &cwd,
        )),
        other => Err(report_failure(other, json)),
    }
}

/// The site whose root contains `dir`, after canonicalizing `dir` and each
/// root, the way `yerd exec` scopes a site, so a symlink on either side still
/// matches. A site whose root no longer exists is skipped.
pub(crate) fn site_containing<'a>(
    sites: impl IntoIterator<Item = (&'a str, &'a Path)>,
    dir: &Path,
) -> Option<String> {
    let dir = std::fs::canonicalize(dir).ok()?;
    let roots: Vec<(String, PathBuf)> = sites
        .into_iter()
        .filter_map(|(name, root)| Some((name.to_owned(), std::fs::canonicalize(root).ok()?)))
        .collect();
    site_for_dir(&roots, &dir).map(str::to_owned)
}

async fn follow(
    job_id: &yerd_ipc::JobId,
    mut interrupts: UnboundedReceiver<()>,
    mut cancel_sent: bool,
    json: bool,
) -> ExitCode {
    let mut cursor = 0u64;
    let mut all_lines: Vec<String> = Vec::new();
    loop {
        let poll = Request::JobStatus {
            job_id: job_id.clone(),
            cursor,
        };
        let reply = tokio::select! {
            biased;
            reply = transport::exchange(&poll) => reply,
            Some(()) = interrupts.recv() => {
                if cancel_sent || !send_cancel(job_id, &mut interrupts).await {
                    return ExitCode::from(130);
                }
                cancel_sent = true;
                continue;
            }
        };
        let Ok(Response::JobProgress {
            state,
            phase,
            log,
            next_cursor,
            error,
        }) = reply
        else {
            return report_failure(reply, json);
        };
        if json {
            all_lines.extend(log);
        } else {
            for line in &log {
                println!("{line}");
            }
        }
        cursor = next_cursor;
        if state != JobState::Running {
            if json {
                print_json(&Response::JobProgress {
                    state,
                    phase,
                    log: all_lines,
                    next_cursor,
                    error,
                });
                return exit_code_for(state);
            }
            return finish(state, error);
        }
        tokio::select! {
            () = tokio::time::sleep(POLL_INTERVAL) => {}
            Some(()) = interrupts.recv() => {
                if cancel_sent || !send_cancel(job_id, &mut interrupts).await {
                    return ExitCode::from(130);
                }
                cancel_sent = true;
            }
        }
    }
}

/// Ask the daemon to cancel the job. The request has no deadline, so a further
/// Ctrl-C while it is pending gives up instead; that returns `false`.
async fn send_cancel(job_id: &yerd_ipc::JobId, interrupts: &mut UnboundedReceiver<()>) -> bool {
    eprintln!("yerd: {}", crate::t!("cli-tinker-cancelling"));
    let cancel = Request::JobCancel {
        job_id: job_id.clone(),
    };
    tokio::select! {
        biased;
        Some(()) = interrupts.recv() => false,
        _ = transport::exchange(&cancel) => true,
    }
}

/// Print the outcome of a finished job and pick the exit code.
fn finish(state: JobState, error: Option<String>) -> ExitCode {
    match state {
        JobState::Failed => {
            if let Some(e) = error {
                eprintln!("yerd: {e}");
            }
        }
        JobState::Cancelled => eprintln!("yerd: {}", crate::t!("cli-tinker-cancelled")),
        JobState::Running | JobState::Succeeded => {}
    }
    exit_code_for(state)
}

/// 0 for a run that succeeded, 1 for one that failed, 130 for a cancelled one.
#[must_use]
pub fn exit_code_for(state: JobState) -> ExitCode {
    match state {
        JobState::Running | JobState::Succeeded => ExitCode::SUCCESS,
        JobState::Failed => ExitCode::from(1),
        JobState::Cancelled => ExitCode::from(130),
    }
}

fn print_json(resp: &Response) {
    match serde_json::to_string_pretty(resp) {
        Ok(body) => println!("{body}"),
        Err(e) => println!("{{\"error\":\"serialize failed: {e}\"}}"),
    }
}

/// Print why an exchange did not give the expected answer and pick the exit
/// code: 1 for a daemon error, 69 when the daemon is down, 74 otherwise. With
/// `json`, a daemon error is printed as its JSON response.
fn report_failure(reply: Result<Response, crate::ClientError>, json: bool) -> ExitCode {
    match reply {
        Ok(resp @ Response::Error { .. }) if json => {
            print_json(&resp);
            ExitCode::from(1)
        }
        Ok(Response::Error { message, .. }) => {
            eprintln!("yerd: {message}");
            ExitCode::from(1)
        }
        Ok(_) => {
            eprintln!("yerd: {}", crate::t!("cli-tinker-unexpected"));
            ExitCode::from(74)
        }
        Err(e) if e.is_daemon_down() => {
            eprintln!("yerd: {}", e.user_message());
            ExitCode::from(69)
        }
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            ExitCode::from(74)
        }
    }
}

/// Ctrl-C presses as a channel. If the handler can't be installed the sender
/// is dropped and `recv` yields `None`, which callers match as "no press".
///
/// `tokio::signal::ctrl_c()` installs its handler only when first polled, so
/// this returns once the listener has been polled, not merely spawned: a press
/// straight after is then caught rather than killing the process.
async fn ctrl_c_presses() -> UnboundedReceiver<()> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let (ready_tx, ready_rx) = tokio::sync::oneshot::channel::<()>();
    tokio::spawn(async move {
        let mut ready = Some(ready_tx);
        loop {
            let press = tokio::signal::ctrl_c();
            tokio::pin!(press);
            let pressed = std::future::poll_fn(|cx| {
                let poll = press.as_mut().poll(cx);
                if let Some(ready) = ready.take() {
                    let _ = ready.send(());
                }
                poll
            })
            .await;
            if pressed.is_err() || tx.send(()).is_err() {
                break;
            }
        }
    });
    let _ = ready_rx.await;
    rx
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    fn roots(pairs: &[(&str, &str)]) -> Vec<(String, PathBuf)> {
        pairs
            .iter()
            .map(|(name, root)| ((*name).to_owned(), PathBuf::from(root)))
            .collect()
    }

    #[test]
    fn dash_reads_stdin_and_anything_else_is_the_code() {
        assert_eq!(
            code_from("-", || Ok("User::count()".into())).unwrap(),
            "User::count()"
        );
        assert_eq!(
            code_from("1 + 1", || panic!("stdin must not be read")).unwrap(),
            "1 + 1"
        );
        assert_eq!(
            code_from("-1", || panic!("stdin must not be read")).unwrap(),
            "-1"
        );
        assert!(code_from("-", || Err(std::io::Error::other("closed"))).is_err());
    }

    #[test]
    fn the_deepest_site_containing_the_directory_wins() {
        let sites = roots(&[("srv", "/srv"), ("app", "/srv/app")]);
        assert_eq!(site_for_dir(&sites, Path::new("/srv/app")), Some("app"));
        assert_eq!(
            site_for_dir(&sites, Path::new("/srv/app/routes")),
            Some("app")
        );
        assert_eq!(site_for_dir(&sites, Path::new("/srv/other")), Some("srv"));
        assert_eq!(site_for_dir(&sites, Path::new("/home/dev")), None);
        assert_eq!(
            site_for_dir(&sites, Path::new("/srv/application")),
            Some("srv"),
            "a sibling with a common prefix is not inside /srv/app"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_on_either_side_still_finds_the_site() {
        let tmp = tempfile::tempdir().unwrap();
        let real = tmp.path().join("projects/app");
        std::fs::create_dir_all(real.join("routes")).unwrap();
        std::fs::create_dir_all(tmp.path().join("elsewhere")).unwrap();
        let link = tmp.path().join("app-link");
        std::os::unix::fs::symlink(&real, &link).unwrap();

        assert_eq!(
            site_containing([("app", link.as_path())], &real.join("routes")),
            Some("app".to_owned()),
            "a site linked through a symlink, run from the real directory"
        );
        assert_eq!(
            site_containing([("app", real.as_path())], &link.join("routes")),
            Some("app".to_owned()),
            "a site at the real path, run from inside the symlink"
        );
        assert_eq!(
            site_containing([("app", link.as_path())], &tmp.path().join("elsewhere")),
            None
        );
        assert_eq!(
            site_containing(
                [
                    ("gone", tmp.path().join("missing").as_path()),
                    ("app", link.as_path())
                ],
                &real
            ),
            Some("app".to_owned()),
            "a site whose root is gone is skipped"
        );
    }

    #[test]
    fn exit_codes_follow_the_job_state() {
        for (state, expected) in [
            (JobState::Succeeded, ExitCode::SUCCESS),
            (JobState::Failed, ExitCode::from(1)),
            (JobState::Cancelled, ExitCode::from(130)),
        ] {
            assert_eq!(exit_code_for(state), expected, "{state:?}");
        }
    }
}
