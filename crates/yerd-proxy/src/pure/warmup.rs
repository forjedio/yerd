//! Pure helpers for the on-demand process gate: navigation detection and the
//! bodies of the loading and failure responses.
//!
//! Every interpolated value goes through [`html_escape`], since the site label
//! comes from the `Host` header and the failure details from a process's own
//! output.

use std::fmt::Write as _;

use http::header::{HeaderMap, ACCEPT};
use http::Method;

use crate::pure::unbound::html_escape;

const SEC_FETCH_MODE: &str = "sec-fetch-mode";

/// Whether a request is a browser navigation that should see the loading page.
///
/// Only GET and HEAD qualify. `Sec-Fetch-Mode: navigate` wins; any other
/// `Sec-Fetch-Mode` (a `fetch()`, a script or style load) is not a navigation;
/// without the header, an `Accept` that lists `text/html` is.
#[must_use]
pub fn is_navigation(method: &Method, headers: &HeaderMap) -> bool {
    if *method != Method::GET && *method != Method::HEAD {
        return false;
    }
    if let Some(mode) = headers.get(SEC_FETCH_MODE) {
        return mode
            .to_str()
            .is_ok_and(|m| m.trim().eq_ignore_ascii_case("navigate"));
    }
    headers
        .get_all(ACCEPT)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .any(|v| v.to_ascii_lowercase().contains("text/html"))
}

/// The self-refreshing page shown to a navigation while the site warms up.
#[must_use]
pub fn loading_page(site_label: &str, retry_after_secs: u64) -> String {
    let site = html_escape(site_label);
    page(
        &format!("<meta http-equiv=\"refresh\" content=\"{retry_after_secs}\">"),
        &format!("Starting {site}"),
        &format!(
            "<h1>Starting {site}</h1>\
<p>Yerd is starting this site's processes. The page reloads by itself when they are ready.</p>"
        ),
    )
}

/// The page shown to a local navigation when the site's processes failed to
/// start, naming the process with its message and log tail.
#[must_use]
pub fn failure_page(site_label: &str, process: &str, message: &str, log_tail: &[String]) -> String {
    let site = html_escape(site_label);
    let process = html_escape(process);
    let message = html_escape(message);
    let mut tail = String::new();
    for line in log_tail {
        let _ = writeln!(tail, "{}", html_escape(line));
    }
    let log = if tail.is_empty() {
        String::new()
    } else {
        format!("<pre>{tail}</pre>")
    };
    page(
        "",
        &format!("{site} failed to start"),
        &format!(
            "<h1>{site} failed to start</h1>\
<p>The process <code>{process}</code> failed: {message}</p>{log}\
<p>Fix the problem and reload, or check <code>yerd processes logs</code>.</p>"
        ),
    )
}

/// The page shown to a LAN or tunnel navigation when the site's processes
/// failed to start. It carries no process name, message or log line, so local
/// details never leave the machine.
#[must_use]
pub fn shared_failure_page(site_label: &str) -> String {
    let site = html_escape(site_label);
    page(
        "",
        &format!("{site} is unavailable"),
        &format!(
            "<h1>{site} is unavailable</h1>\
<p>The site processes failed to start. Try again shortly.</p>"
        ),
    )
}

/// The short body for a non-navigation request while the site warms up.
#[must_use]
pub fn loading_text() -> &'static str {
    "Site processes are starting, retry shortly.\n"
}

/// The short body for a local non-navigation request when the site's
/// processes failed to start.
#[must_use]
pub fn failure_text(process: &str, message: &str, log_tail: &[String]) -> String {
    let mut out = format!("Site process {process} failed to start: {message}\n");
    for line in log_tail {
        let _ = writeln!(out, "{line}");
    }
    out
}

/// The short body for a LAN or tunnel non-navigation request when the site's
/// processes failed to start.
#[must_use]
pub fn shared_failure_text() -> &'static str {
    "Site processes failed to start.\n"
}

fn page(head_extra: &str, title: &str, body: &str) -> String {
    format!(
        "<!doctype html>\
<html lang=\"en\">\
<head>\
<meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<meta name=\"color-scheme\" content=\"light dark\">\
{head_extra}\
<title>{title}</title>\
<style>{PAGE_CSS}</style>\
</head>\
<body><main>{body}</main></body>\
</html>"
    )
}

const PAGE_CSS: &str = "body{font:15px/1.5 system-ui,sans-serif;margin:0;padding:48px 16px;\
background:#fafafa;color:#18181b}main{max-width:720px;margin:0 auto}h1{font-size:20px}\
pre{background:#f4f4f5;padding:12px;overflow:auto;font-size:13px;white-space:pre-wrap}\
@media (prefers-color-scheme:dark){body{background:#09090b;color:#fafafa}pre{background:#18181b}}";

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use super::*;
    use http::HeaderValue;

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.append(*name, HeaderValue::from_static(value));
        }
        map
    }

    type Row = (Method, Vec<(&'static str, &'static str)>, bool);

    #[test]
    fn is_navigation_table() {
        let html = ("accept", "text/html,application/xhtml+xml");
        let json = ("accept", "application/json");
        let cases: [Row; 12] = [
            (Method::GET, vec![("sec-fetch-mode", "navigate")], true),
            (Method::HEAD, vec![("sec-fetch-mode", "navigate")], true),
            (Method::GET, vec![("sec-fetch-mode", "NAVIGATE")], true),
            (Method::GET, vec![("sec-fetch-mode", "cors"), html], false),
            (
                Method::GET,
                vec![("sec-fetch-mode", "no-cors"), html],
                false,
            ),
            (Method::GET, vec![html], true),
            (Method::GET, vec![("accept", "TEXT/HTML")], true),
            (Method::HEAD, vec![html], true),
            (Method::GET, vec![json], false),
            (Method::GET, vec![], false),
            (
                Method::POST,
                vec![("sec-fetch-mode", "navigate"), html],
                false,
            ),
            (Method::PUT, vec![html], false),
        ];
        for (method, pairs, want) in cases {
            assert_eq!(
                is_navigation(&method, &headers(&pairs)),
                want,
                "{method} {pairs:?}"
            );
        }
    }

    #[test]
    fn loading_page_refreshes_and_escapes() {
        let page = loading_page("<b>app</b>.test", 2);
        assert!(page.contains("<meta http-equiv=\"refresh\" content=\"2\">"));
        assert!(page.contains("&lt;b&gt;app&lt;/b&gt;.test"));
        assert!(!page.contains("<b>app"));
    }

    #[test]
    fn failure_page_escapes_every_value() {
        let page = failure_page(
            "app.test",
            "<vite>",
            "exit \"1\" & <done>",
            &["<script>alert(1)</script>".to_owned(), "plain".to_owned()],
        );
        let cases = [
            ("&lt;vite&gt;", true),
            ("exit &quot;1&quot; &amp; &lt;done&gt;", true),
            ("&lt;script&gt;alert(1)&lt;/script&gt;", true),
            ("plain", true),
            ("<script>", false),
            ("<vite>", false),
            ("http-equiv=\"refresh\"", false),
        ];
        for (needle, present) in cases {
            assert_eq!(page.contains(needle), present, "{needle}");
        }
    }

    #[test]
    fn failure_page_without_tail_has_no_pre() {
        assert!(!failure_page("app.test", "vite", "x", &[]).contains("<pre>"));
    }

    #[test]
    fn shared_failure_page_has_no_details_and_escapes_label() {
        let page = shared_failure_page("<i>app</i>");
        assert!(page.contains("&lt;i&gt;app&lt;/i&gt;"));
        assert!(page.contains("failed to start"));
        assert!(!page.contains("<pre>"));
    }

    #[test]
    fn text_bodies() {
        assert_eq!(
            failure_text("vite", "exited with 1", &["a".to_owned(), "b".to_owned()]),
            "Site process vite failed to start: exited with 1\na\nb\n"
        );
        assert!(loading_text().ends_with('\n'));
        assert!(!shared_failure_text().contains("vite"));
    }
}
