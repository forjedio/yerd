//! `yerd lan open <site>`, `yerd lan close <site>` and the open-sites part of
//! `yerd lan status`: thin clients of `SetSiteLan` / `ListLanSites`.
//!
//! The text rendering is pure ([`format_site`], [`format_status_sites`]) so it
//! is tested without a daemon; `--json` prints the same `LanSite` data.

use std::fmt::Write as _;
use std::process::ExitCode;
use std::time::Duration;

use yerd_ipc::{LanSite, LanWarning, Request, Response};

use crate::transport;

/// The human report for a site just opened on the LAN: the URL and a QR code
/// while it is served, otherwise why not, then its warnings. `tld` is the
/// daemon's configured TLD, named in the `.env` URL warning.
pub(crate) fn format_site(site: &LanSite, tld: &str) -> String {
    let mut s = String::new();
    match (&site.url, site.listening) {
        (Some(url), true) => {
            let _ = writeln!(
                s,
                "{}",
                crate::t!(
                    "cli-lan-open-url",
                    site = site.site.clone(),
                    url = url.clone()
                )
            );
            if let Some(qr) = crate::qr::indented(url, 2) {
                let _ = writeln!(s, "\n{}\n{qr}", crate::t!("cli-lan-open-scan"));
            }
        }
        (Some(_), false) => {
            let _ = writeln!(
                s,
                "{}",
                crate::t!(
                    "cli-lan-open-unbound",
                    site = site.site.clone(),
                    port = site.port.to_string()
                )
            );
        }
        (None, _) => {
            let _ = writeln!(
                s,
                "{}",
                crate::t!(
                    "cli-lan-open-inactive",
                    site = site.site.clone(),
                    port = site.port.to_string()
                )
            );
        }
    }
    push_warnings(&mut s, &site.warnings, "", tld);
    s
}

/// The open-sites block of `yerd lan status`: each site's URL (or port, while
/// it isn't served) with a QR code, then its warnings. `tld` is the daemon's
/// configured TLD, named in the `.env` URL warning.
pub(crate) fn format_status_sites(sites: &[LanSite], tld: &str) -> String {
    let mut s = String::new();
    if sites.is_empty() {
        let _ = writeln!(s, "{}", crate::t!("cli-lan-status-sites-none"));
        return s;
    }
    let _ = writeln!(s, "{}", crate::t!("cli-lan-status-sites"));
    for site in sites {
        match (&site.url, site.listening) {
            (Some(url), true) => {
                let _ = writeln!(s, "    {}  {url}", site.site);
                if let Some(qr) = crate::qr::indented(url, 4) {
                    let _ = writeln!(s, "{qr}");
                }
            }
            _ => {
                let _ = writeln!(
                    s,
                    "{}",
                    crate::t!(
                        "cli-lan-status-site-idle",
                        site = site.site.clone(),
                        port = site.port.to_string()
                    )
                );
            }
        }
        push_warnings(&mut s, &site.warnings, "    ", tld);
    }
    s
}

fn push_warnings(s: &mut String, warnings: &[LanWarning], indent: &str, tld: &str) {
    for w in warnings {
        let line = match w {
            LanWarning::LocalEnvUrl { key } => {
                crate::t!("cli-lan-warning-env-url", key = key.clone(), tld = tld)
            }
            LanWarning::Vite => crate::t!("cli-lan-warning-vite"),
        };
        let _ = writeln!(s, "{indent}{line}");
    }
}

/// How long `yerd lan status` waits for the optional site list before
/// printing without it.
const FETCH_SITES_TIMEOUT: Duration = Duration::from_secs(5);

/// The sites open on the LAN, or `None` when `ListLanSites` fails or takes
/// longer than [`FETCH_SITES_TIMEOUT`] (an older daemon, none running, or one
/// stuck). Prints nothing: the list is optional in `yerd lan status`, so a
/// failure must not look like one.
pub(crate) async fn fetch_sites() -> Option<Vec<LanSite>> {
    match tokio::time::timeout(
        FETCH_SITES_TIMEOUT,
        transport::exchange(&Request::ListLanSites),
    )
    .await
    {
        Ok(Ok(Response::LanSites { sites, .. })) => Some(sites),
        _ => None,
    }
}

/// The daemon's configured TLD for the warning text, or the default when the
/// status read fails (the warning then still names a likely TLD).
async fn current_tld() -> String {
    match transport::exchange(&Request::Status).await {
        Ok(Response::Status { report }) => report.tld,
        _ => yerd_core::Tld::default().as_str().to_owned(),
    }
}

/// `yerd lan open <site>` / `yerd lan close <site>`.
pub(crate) async fn run_set(site: &str, open: bool, json: bool) -> ExitCode {
    let req = Request::SetSiteLan {
        site: site.to_owned(),
        open,
    };
    match transport::exchange(&req).await {
        Ok(Response::LanSite { site }) if open => {
            if json {
                println!("{}", serde_json::to_string(&site).unwrap_or_default());
            } else {
                print!("{}", format_site(&site, &current_tld().await));
            }
            ExitCode::SUCCESS
        }
        Ok(Response::Ok) if !open => {
            if json {
                println!("{}", serde_json::json!({ "site": site, "open": false }));
            } else {
                println!("{}", crate::t!("cli-lan-closed", site = site.to_owned()));
            }
            ExitCode::SUCCESS
        }
        Ok(Response::Error { message, .. }) => {
            eprintln!("yerd: {message}");
            ExitCode::from(1)
        }
        Ok(other) => {
            eprintln!(
                "yerd: {}",
                crate::t!(
                    "cli-lib-unexpected-response",
                    response = format!("{other:?}")
                )
            );
            ExitCode::from(1)
        }
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            ExitCode::from(69)
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn site(url: Option<&str>, listening: bool, warnings: Vec<LanWarning>) -> LanSite {
        LanSite {
            site: "shop".into(),
            port: 7400,
            url: url.map(str::to_owned),
            listening,
            warnings,
        }
    }

    #[test]
    fn format_site_shows_the_url_and_a_qr_code_when_served() {
        let s = format_site(&site(Some("http://192.168.1.4:7400"), true, vec![]), "test");
        assert!(s.contains("http://192.168.1.4:7400"), "{s}");
        assert!(s.contains('\u{2588}'), "QR code expected: {s}");
    }

    #[test]
    fn format_site_explains_an_inactive_or_unbound_site() {
        let inactive = format_site(&site(None, false, vec![]), "test");
        assert!(inactive.contains("7400"), "{inactive}");
        assert!(inactive.contains("yerd lan status"), "{inactive}");
        assert!(!inactive.contains('\u{2588}'));
        let unbound = format_site(
            &site(Some("http://192.168.1.4:7400"), false, vec![]),
            "test",
        );
        assert!(unbound.contains("7400"), "{unbound}");
        assert!(!unbound.contains('\u{2588}'));
    }

    #[test]
    fn format_site_lists_every_warning() {
        let s = format_site(
            &site(
                None,
                false,
                vec![
                    LanWarning::LocalEnvUrl {
                        key: "ASSET_URL".into(),
                    },
                    LanWarning::Vite,
                ],
            ),
            "yerd",
        );
        assert!(s.contains("ASSET_URL"), "{s}");
        assert!(s.contains("a .yerd host"), "{s}");
        assert!(s.contains("Vite"), "{s}");
    }

    #[test]
    fn format_status_sites_table() {
        let none = format_status_sites(&[], "test");
        assert!(none.contains("yerd lan open"), "{none}");
        let some = format_status_sites(
            &[
                site(Some("http://10.0.0.2:7400"), true, vec![LanWarning::Vite]),
                LanSite {
                    site: "blog".into(),
                    port: 7401,
                    url: None,
                    listening: false,
                    warnings: vec![],
                },
            ],
            "test",
        );
        assert!(some.contains("    shop  http://10.0.0.2:7400\n"), "{some}");
        assert!(some.contains("blog"), "{some}");
        assert!(some.contains("7401"), "{some}");
        assert!(some.contains("Vite"), "{some}");
    }
}
