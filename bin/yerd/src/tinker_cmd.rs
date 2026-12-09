//! `yerd tinker [<site>] -e <code>`: run PHP code once in a Laravel site's
//! application context through the daemon's Tinker job, streaming its output.
//!
//! The first Ctrl-C asks the daemon to cancel the run and keeps polling so the
//! final output still prints; a second Ctrl-C stops waiting (exit 130).

use std::io::Read;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use tokio::sync::mpsc::UnboundedReceiver;
use yerd_ipc::{JobState, Request, Response, SiteEntry};

use crate::transport;

const POLL_INTERVAL: Duration = Duration::from_millis(250);

/// Run `yerd tinker`.
pub async fn run(site: Option<&str>, execute: &str) -> ExitCode {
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
        None => match site_here().await {
            Ok(Some(name)) => name,
            Ok(None) => {
                eprintln!("yerd: {}", crate::t!("cli-tinker-no-site-here"));
                return ExitCode::from(2);
            }
            Err(code) => return code,
        },
    };

    let job_id = match transport::exchange(&Request::RunTinker { site, code }).await {
        Ok(Response::JobStarted { job_id }) => job_id,
        other => return report_failure(other),
    };
    follow(&job_id).await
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
/// when sites nest. `dir` should be canonical, as the daemon's roots are.
#[must_use]
pub fn site_for_dir<'a>(sites: &'a [SiteEntry], dir: &Path) -> Option<&'a str> {
    sites
        .iter()
        .filter(|e| dir.starts_with(e.site.document_root()))
        .max_by_key(|e| e.site.document_root().as_os_str().len())
        .map(|e| e.site.name())
}

/// The site containing the current directory. `Err` carries the exit code
/// after the failure has been reported.
async fn site_here() -> Result<Option<String>, ExitCode> {
    let Some(cwd) = std::env::current_dir()
        .ok()
        .and_then(|d| std::fs::canonicalize(d).ok())
    else {
        return Ok(None);
    };
    match transport::exchange(&Request::ListSites).await {
        Ok(Response::Sites { sites }) => Ok(site_for_dir(&sites, &cwd).map(str::to_owned)),
        other => Err(report_failure(other)),
    }
}

async fn follow(job_id: &yerd_ipc::JobId) -> ExitCode {
    let mut interrupts = ctrl_c_presses().await;
    let mut cancel_sent = false;
    let mut cursor = 0u64;
    loop {
        let poll = Request::JobStatus {
            job_id: job_id.clone(),
            cursor,
        };
        let reply = tokio::select! {
            biased;
            reply = transport::exchange(&poll) => reply,
            _ = interrupts.recv() => {
                if cancel_sent {
                    return ExitCode::from(130);
                }
                cancel_sent = true;
                eprintln!("yerd: {}", crate::t!("cli-tinker-cancelling"));
                let _ = transport::exchange(&Request::JobCancel { job_id: job_id.clone() }).await;
                continue;
            }
        };
        let Ok(Response::JobProgress {
            state,
            log,
            next_cursor,
            error,
            ..
        }) = reply
        else {
            return report_failure(reply);
        };
        for line in &log {
            println!("{line}");
        }
        cursor = next_cursor;
        match state {
            JobState::Running => {}
            JobState::Succeeded => return ExitCode::SUCCESS,
            JobState::Failed => {
                if let Some(e) = error {
                    eprintln!("yerd: {e}");
                }
                return ExitCode::from(1);
            }
            JobState::Cancelled => {
                eprintln!("yerd: {}", crate::t!("cli-tinker-cancelled"));
                return ExitCode::from(130);
            }
        }
        tokio::select! {
            () = tokio::time::sleep(POLL_INTERVAL) => {}
            _ = interrupts.recv() => {
                if cancel_sent {
                    return ExitCode::from(130);
                }
                cancel_sent = true;
                eprintln!("yerd: {}", crate::t!("cli-tinker-cancelling"));
                let _ = transport::exchange(&Request::JobCancel { job_id: job_id.clone() }).await;
            }
        }
    }
}

/// Print why an exchange did not give the expected answer and pick the exit
/// code: 1 for a daemon error, 69 when the daemon is down, 74 otherwise.
fn report_failure(reply: Result<Response, crate::ClientError>) -> ExitCode {
    match reply {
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

async fn ctrl_c_presses() -> UnboundedReceiver<()> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(async move {
        while tokio::signal::ctrl_c().await.is_ok() {
            if tx.send(()).is_err() {
                break;
            }
        }
    });
    tokio::task::yield_now().await;
    rx
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use yerd_core::{PhpVersion, Site};

    fn entry(name: &str, root: &str) -> SiteEntry {
        let site = Site::linked(name, root, PhpVersion::new(8, 4)).unwrap();
        serde_json::from_value(serde_json::to_value(site).unwrap()).unwrap()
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
        let sites = vec![entry("srv", "/srv"), entry("app", "/srv/app")];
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
}
