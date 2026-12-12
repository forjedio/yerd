//! `yerd adminer open|domain`: open a running SQL service in Adminer, signed
//! in, or show or move the domain Adminer answers on.
//!
//! The request mapping lives in [`crate::map::adminer_request`]; the rendering
//! here is pure and unit-tested, and [`run`] is the thin async edge. The
//! browser is opened through an injected [`SystemOpener`], so a failure to
//! launch it only adds a note: the URL is already printed.

use std::path::Path;
use std::process::ExitCode;

use yerd_ipc::{Response, WebToolStatus};
use yerd_platform::SystemOpener;

use crate::cli::AdminerAction;
use crate::map::{self, Rendered};
use crate::transport;

/// Run `yerd adminer`, opening login URLs with `opener`.
pub async fn run(action: &AdminerAction, json: bool, opener: &dyn SystemOpener) -> ExitCode {
    let req = map::adminer_request(action);
    let resp = match transport::exchange(&req).await {
        Ok(resp) => resp,
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            return ExitCode::from(if e.is_daemon_down() { 69 } else { 74 });
        }
    };
    print(&render(action, &resp, json, opener))
}

/// Render the daemon's reply to `action`. An `AdminerUrl` is printed and
/// handed to `opener`; when that fails a note goes to stderr and the exit code
/// stays 0.
pub fn render(
    action: &AdminerAction,
    resp: &Response,
    json: bool,
    opener: &dyn SystemOpener,
) -> Rendered {
    match (action, resp) {
        (_, Response::AdminerUrl { url }) => {
            let mut rendered = map::render(resp, json);
            if let Err(e) = opener.open_path(Path::new(url)) {
                rendered.stderr =
                    crate::t!("cli-commands-adminer-open-failed", error = e.to_string());
            }
            rendered
        }
        (
            AdminerAction::Domain {
                domain: Some(domain),
            },
            Response::Ok,
        ) if !json => Rendered {
            stdout: crate::t!(
                "cli-commands-adminer-domain-set",
                domain = normalized(domain)
            ),
            stderr: String::new(),
            code: 0,
        },
        (AdminerAction::Domain { domain: None }, Response::Tools { tools }) => {
            match tools
                .iter()
                .find(|t| t.id == "adminer")
                .and_then(|t| t.web_tool.as_ref())
            {
                Some(status) => render_domain(status, json),
                None => map::render(resp, json),
            }
        }
        _ => map::render(resp, json),
    }
}

/// `yerd adminer domain`: the full domain, then a line naming the site or
/// proxy that shadows it, if any. `--json` prints the status object.
#[must_use]
pub fn render_domain(status: &WebToolStatus, json: bool) -> Rendered {
    if json {
        let body = serde_json::json!({
            "domain": status.domain,
            "conflict": status.conflict,
        });
        return Rendered {
            stdout: serde_json::to_string_pretty(&body).unwrap_or_default(),
            stderr: String::new(),
            code: 0,
        };
    }
    let stderr = status
        .conflict
        .as_deref()
        .map(|owner| crate::t!("cli-commands-adminer-domain-in-use", owner = owner))
        .unwrap_or_default();
    Rendered {
        stdout: status.domain.clone(),
        stderr,
        code: 0,
    }
}

fn normalized(domain: &str) -> String {
    domain.trim_end_matches('.').to_ascii_lowercase()
}

fn print(r: &Rendered) -> ExitCode {
    if !r.stdout.is_empty() {
        println!("{}", r.stdout);
    }
    if !r.stderr.is_empty() {
        eprintln!("{}", r.stderr);
    }
    ExitCode::from(r.code)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use yerd_ipc::{ErrorCode, Request, ToolStatus};
    use yerd_platform::FakeSystemOpener;

    const URL: &str = "http://adminer.test/?yerd_login_token=abc";

    fn open() -> AdminerAction {
        AdminerAction::Open {
            service: "mysql".into(),
            database: Some("app".into()),
        }
    }

    fn domain(value: Option<&str>) -> AdminerAction {
        AdminerAction::Domain {
            domain: value.map(str::to_owned),
        }
    }

    fn adminer_row(web_tool: Option<WebToolStatus>) -> ToolStatus {
        ToolStatus {
            id: "adminer".into(),
            display_name: "Adminer".into(),
            installed: true,
            version: Some("v6.3.2".into()),
            binaries: Vec::new(),
            external: false,
            external_path: None,
            update_available: None,
            components: Vec::new(),
            external_version: None,
            web_tool,
        }
    }

    #[test]
    fn requests_per_action() {
        let cases = [
            (
                open(),
                Request::OpenAdminer {
                    service: "mysql".into(),
                    database: Some("app".into()),
                },
            ),
            (
                AdminerAction::Open {
                    service: "postgres".into(),
                    database: None,
                },
                Request::OpenAdminer {
                    service: "postgres".into(),
                    database: None,
                },
            ),
            (
                domain(Some("db.test")),
                Request::SetWebToolDomain {
                    tool: "adminer".into(),
                    domain: "db.test".into(),
                },
            ),
            (domain(None), Request::ListTools),
        ];
        for (action, want) in cases {
            assert_eq!(map::adminer_request(&action), want, "{action:?}");
        }
    }

    #[test]
    fn open_prints_and_opens_the_url() {
        let resp = Response::AdminerUrl { url: URL.into() };
        for json in [false, true] {
            let opener = FakeSystemOpener::new();
            let r = render(&open(), &resp, json, &opener);
            assert_eq!(r.code, 0);
            assert!(r.stdout.contains(URL), "{}", r.stdout);
            assert!(r.stderr.is_empty(), "{}", r.stderr);
            assert_eq!(opener.opened(), vec![PathBuf::from(URL)]);
        }
    }

    #[test]
    fn open_failure_adds_a_note_and_still_succeeds() {
        let opener = FakeSystemOpener::failing(std::io::ErrorKind::NotFound);
        let r = render(
            &open(),
            &Response::AdminerUrl { url: URL.into() },
            false,
            &opener,
        );
        assert_eq!(r.code, 0);
        assert_eq!(r.stdout, URL);
        assert!(!r.stderr.is_empty());
        assert_eq!(opener.opened(), vec![PathBuf::from(URL)]);
    }

    #[test]
    fn daemon_errors_render_through_the_shared_path() {
        let opener = FakeSystemOpener::new();
        let resp = Response::Error {
            code: ErrorCode::NotFound,
            message: "Adminer isn't installed.".into(),
        };
        let r = render(&open(), &resp, false, &opener);
        assert_eq!(r, map::render(&resp, false));
        assert_eq!(r.code, 1);
        assert!(opener.opened().is_empty());
    }

    #[test]
    fn domain_show_and_set() {
        let opener = FakeSystemOpener::new();
        let tools = |conflict: Option<&str>| Response::Tools {
            tools: vec![adminer_row(Some(WebToolStatus {
                domain: "db.test".into(),
                conflict: conflict.map(str::to_owned),
            }))],
        };

        let r = render(&domain(None), &tools(None), false, &opener);
        assert_eq!(
            (r.stdout.as_str(), r.stderr.as_str(), r.code),
            ("db.test", "", 0)
        );

        let r = render(&domain(None), &tools(Some("db")), false, &opener);
        assert_eq!(r.stdout, "db.test");
        assert!(r.stderr.contains("db"), "{}", r.stderr);
        assert!(r.stderr.contains("yerd adminer domain"), "{}", r.stderr);

        let r = render(&domain(None), &tools(Some("db")), true, &opener);
        let json: serde_json::Value = serde_json::from_str(&r.stdout).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"domain": "db.test", "conflict": "db"})
        );

        let r = render(&domain(Some("DB.Test.")), &Response::Ok, false, &opener);
        assert!(r.stdout.contains("db.test"), "{}", r.stdout);
        assert!(!r.stdout.contains("DB.Test"), "{}", r.stdout);

        let r = render(&domain(Some("db.test")), &Response::Ok, true, &opener);
        assert_eq!(r, map::render(&Response::Ok, true));

        let old_daemon = Response::Tools {
            tools: vec![adminer_row(None)],
        };
        let r = render(&domain(None), &old_daemon, false, &opener);
        assert_eq!(r, map::render(&old_daemon, false));
        assert!(opener.opened().is_empty());
    }
}
