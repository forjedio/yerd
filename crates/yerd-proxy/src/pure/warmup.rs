//! Pure helpers for the on-demand process gate: navigation detection and the
//! bodies of the loading and failure responses.
//!
//! Every interpolated value goes through [`html_escape`], since the site label
//! comes from the `Host` header and the failure details from a process's own
//! output.

use std::fmt::Write as _;
use std::iter::Peekable;
use std::str::Chars;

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

/// Response header naming the gate state on every warm-up and failure
/// response, so the loading page's poller can tell "still starting" from
/// anything else.
pub const GATE_HEADER: &str = "x-yerd-gate";

/// [`GATE_HEADER`] value while the site's processes are starting.
pub const GATE_STARTING: &str = "starting";

/// [`GATE_HEADER`] value when the site's processes failed to start.
pub const GATE_FAILED: &str = "failed";

/// [`GATE_HEADER`] value on the proxy's own answer to a ready poll.
pub const GATE_READY: &str = "ready";

/// Request header the loading page sets on its poll. Once the site is ready
/// the proxy answers such a request itself instead of forwarding it, so the
/// poll never runs the app or shows up in Insights.
pub const GATE_POLL_HEADER: &str = "x-yerd-gate-poll";

/// Whether `headers` mark the loading page's readiness poll.
#[must_use]
pub fn is_gate_poll(headers: &HeaderMap) -> bool {
    headers.contains_key(GATE_POLL_HEADER)
}

/// Request header the loading page sets when it fetches the site's process
/// output. The proxy answers it itself, before the gate, and only for local
/// requests.
pub const GATE_LOG_HEADER: &str = "x-yerd-gate-log";

/// Whether `headers` mark the loading page's output fetch.
#[must_use]
pub fn is_gate_log(headers: &HeaderMap) -> bool {
    headers.contains_key(GATE_LOG_HEADER)
}

/// The body of an output fetch: `lines` with ANSI codes stripped, one per
/// line.
#[must_use]
pub fn gate_log_text(lines: &[String]) -> String {
    let mut out = String::new();
    for line in lines {
        let _ = writeln!(out, "{}", strip_ansi(line));
    }
    out
}

/// The page shown to a navigation while the site warms up: a spinner and an
/// elapsed timer. A script long-polls the same URL with `HEAD` (the daemon
/// holds non-navigation requests until the site settles) and reloads once
/// the response is no longer [`GATE_STARTING`]; without script, a
/// `<noscript>` meta refresh reloads every `retry_after_secs`. With
/// `show_output` (local requests only) the page also has a collapsed
/// "Show output" panel that, while open, fetches the current run's output
/// every second ([`GATE_LOG_HEADER`]) and stays scrolled to the newest line
/// unless the reader scrolls up.
#[must_use]
pub fn loading_page(site_label: &str, retry_after_secs: u64, show_output: bool) -> String {
    let site = html_escape(site_label);
    let output = if show_output { OUTPUT_PANEL } else { "" };
    let card = format!(
        "<div class=\"mark\">{RING}{LOGO}</div>\
<h1>Starting <span class=\"host\">{site}</span></h1>\
<p class=\"lead\">Yerd is starting this site's processes. The page carries on by itself as soon as they are ready.</p>\
<div class=\"status\" role=\"status\"><span class=\"dot\"></span>Starting processes\
<span class=\"elapsed\" id=\"elapsed\">0:00</span></div>\
{output}\
<div class=\"why\"><h2>Why am I seeing this?</h2>\
<p>This site has background processes, such as a Vite dev server or a queue worker, that Yerd runs only while you are using \
the site. They start on the first request and stop again after the site has been idle for a while, so they use no memory \
or CPU when you are not working on it.</p>\
<p>Requests wait here until every process reports it is ready, so you never see a half-working page. Manage them in Yerd \
under <strong>Sites</strong>, <strong>Processes</strong>.</p></div>"
    );
    page(
        &format!("Starting {site}"),
        &format!(
            "<noscript><meta http-equiv=\"refresh\" content=\"{retry_after_secs}\"></noscript>"
        ),
        if show_output { "card wide" } else { "card" },
        &card,
        LOADING_SCRIPT,
    )
}

/// The page shown to a local navigation when the site's processes failed to
/// start: the process, its message, the tail of its log (ANSI colour codes
/// stripped) and a retry button that counts down `retry_after_secs`.
#[must_use]
pub fn failure_page(
    site_label: &str,
    site_name: &str,
    process: &str,
    message: &str,
    log_tail: &[String],
    retry_after_secs: u64,
) -> String {
    let site = html_escape(site_label);
    let name = html_escape(site_name);
    let process = html_escape(process);
    let message = html_escape(message);
    let mut tail = String::new();
    for line in log_tail {
        let _ = writeln!(tail, "{}", html_escape(&strip_ansi(line)));
    }
    let log = if tail.is_empty() {
        String::new()
    } else {
        format!(
            "<div class=\"terminal\"><div class=\"bar\"><span><strong>{process}</strong> log</span>\
<span>last {} lines</span></div><pre>{}</pre></div>",
            log_tail.len(),
            tail.trim_end()
        )
    };
    let card = format!(
        "<div class=\"mark\">{LOGO}<span class=\"badge\" aria-hidden=\"true\">!</span></div>\
<h1><span class=\"host\">{site}</span> couldn't start</h1>\
<p class=\"lead\">The <code>{process}</code> process failed: {message}</p>\
{log}\
<div class=\"actions\">{RETRY_BUTTON}</div>\
<p class=\"hint\">Full log: <code>yerd processes logs {name} {process}</code></p>\
<div class=\"why\"><h2>Why am I seeing this?</h2>\
<p>Yerd starts this site's background processes before serving it, and <code>{process}</code> exited or did not become \
ready in time. Rather than serve a half-working site, Yerd shows this page until the problem is fixed.</p>\
<p>The log above usually says what went wrong, for example a missing <code>npm install</code> or a port already in use. \
Fix it, then try again. To change or remove the process, open Yerd and go to <strong>Sites</strong>, \
<strong>{name}</strong>, <strong>Processes</strong>.</p></div>"
    );
    page(
        &format!("{site} couldn't start"),
        "",
        "card wide",
        &card,
        &retry_script(retry_after_secs),
    )
}

/// The page shown to a LAN or tunnel navigation when the site's processes
/// failed to start. It carries no process name, message or log line, so local
/// details never leave the machine.
#[must_use]
pub fn shared_failure_page(site_label: &str, retry_after_secs: u64) -> String {
    let site = html_escape(site_label);
    let card = format!(
        "<div class=\"mark\">{LOGO}<span class=\"badge\" aria-hidden=\"true\">!</span></div>\
<h1><span class=\"host\">{site}</span> is unavailable</h1>\
<p class=\"lead\">The site processes failed to start. Try again in a moment.</p>\
<div class=\"actions\">{RETRY_BUTTON}</div>\
<div class=\"why\"><h2>Why am I seeing this?</h2>\
<p>This site is served from a developer's machine by Yerd, which starts some of its background services on demand. \
They could not start just now. The site's owner can see the details on their machine.</p></div>"
    );
    page(
        &format!("{site} is unavailable"),
        "",
        "card",
        &card,
        &retry_script(retry_after_secs),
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

/// Remove ANSI escape sequences (colours, cursor moves) that dev servers
/// such as Vite write to their logs.
fn strip_ansi(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('[') => skip_csi(&mut chars),
            Some(']') => skip_osc(&mut chars),
            _ => {}
        }
    }
    out
}

fn skip_csi(chars: &mut Peekable<Chars<'_>>) {
    for c in chars.by_ref() {
        if ('\u{40}'..='\u{7e}').contains(&c) {
            break;
        }
    }
}

fn skip_osc(chars: &mut Peekable<Chars<'_>>) {
    while let Some(c) = chars.next() {
        if c == '\u{7}' || (c == '\u{1b}' && chars.next_if_eq(&'\\').is_some()) {
            break;
        }
    }
}

fn retry_script(retry_after_secs: u64) -> String {
    format!(
        "(function(){{var b=document.getElementById(\"retry\"),n={retry_after_secs};\
function tick(){{if(n>0){{b.setAttribute(\"aria-disabled\",\"true\");b.textContent=\"Try again in \"+n+\"s\";n--;setTimeout(tick,1e3)}}\
else{{b.removeAttribute(\"aria-disabled\");b.textContent=\"Try again\"}}}}\
tick();b.addEventListener(\"click\",function(e){{e.preventDefault();location.reload()}})}})();"
    )
}

fn page(title: &str, head_extra: &str, card_class: &str, card: &str, script: &str) -> String {
    format!(
        "<!doctype html>\
<html lang=\"en\">\
<head>\
<meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<meta name=\"color-scheme\" content=\"light dark\">\
<meta name=\"robots\" content=\"noindex\">\
{head_extra}\
<title>{title} · Yerd</title>\
<style>{FONT_CSS}{PAGE_CSS}</style>\
</head>\
<body><main class=\"shell\">\
<section class=\"{card_class}\">{card}</section>\
<footer class=\"foot\">{MARK}<span class=\"wordmark\">YERD</span></footer>\
</main>\
<script>{script}</script>\
</body>\
</html>"
    )
}

const RETRY_BUTTON: &str = "<a class=\"btn\" id=\"retry\" href=\"\">Try again</a>";

const LOADING_SCRIPT: &str = "(function(){var t=Date.now(),e=document.getElementById(\"elapsed\");\
setInterval(function(){var s=Math.floor((Date.now()-t)/1e3);e.textContent=Math.floor(s/60)+\":\"+(\"0\"+s%60).slice(-2)},1e3);\
function poll(){fetch(location.href,{method:\"HEAD\",cache:\"no-store\",credentials:\"same-origin\",headers:{\"X-Yerd-Gate-Poll\":\"1\"}}).then(function(r){\
if(r.headers.get(\"x-yerd-gate\")===\"starting\"){setTimeout(poll,500)}else{location.reload()}},\
function(){setTimeout(poll,2e3)})}setTimeout(poll,500);\
var d=document.getElementById(\"output\");if(!d)return;var o=document.getElementById(\"log\"),n=document.getElementById(\"lines\"),f=false,l=null;\
function fetchLog(){if(!d.open||f)return;f=true;fetch(location.href,{cache:\"no-store\",credentials:\"same-origin\",headers:{\"X-Yerd-Gate-Log\":\"1\"}}).then(function(r){\
return r.status===200?r.text():r.status===204?false:null}).then(function(t){f=false;if(t===null||t===l)return;l=t;\
if(t===false){o.textContent=\"Yerd isn't running any processes for this site.\";n.textContent=\"\";return}\
var b=o.scrollHeight-o.scrollTop-o.clientHeight<24;o.textContent=t||\"No output yet.\";\
var c=t?t.replace(/\\n$/,\"\").split(\"\\n\").length:0;n.textContent=c?c+(c===1?\" line\":\" lines\"):\"\";if(b)o.scrollTop=o.scrollHeight},\
function(){f=false})}\
var k=\"yerd-gate-output\";try{if(sessionStorage.getItem(k)===\"1\")d.open=true}catch(x){}\
d.addEventListener(\"toggle\",function(){try{sessionStorage.setItem(k,d.open?\"1\":\"0\")}catch(x){}if(d.open){l=null;fetchLog();o.scrollTop=o.scrollHeight}});\
setInterval(fetchLog,1e3)})();";

/// The collapsed output panel on the local loading page; see [`loading_page`].
const OUTPUT_PANEL: &str = "<details class=\"output\" id=\"output\"><summary>Show output</summary>\
<div class=\"terminal\"><div class=\"bar\"><span><strong>Process output</strong> from this run</span>\
<span id=\"lines\"></span></div><pre id=\"log\" aria-live=\"off\">Loading output\u{2026}</pre></div></details>";

/// The Yerd logo: the white "Y" on the indigo gradient squircle.
const LOGO: &str = "<svg class=\"logo\" viewBox=\"0 0 256 256\" xmlns=\"http://www.w3.org/2000/svg\" role=\"img\" aria-label=\"Yerd\">\
<defs><linearGradient id=\"yerd-gate-bg\" x1=\"32\" y1=\"16\" x2=\"224\" y2=\"240\" gradientUnits=\"userSpaceOnUse\">\
<stop stop-color=\"#6366F1\"/><stop offset=\"1\" stop-color=\"#4338CA\"/></linearGradient></defs>\
<rect width=\"256\" height=\"256\" rx=\"60\" fill=\"url(#yerd-gate-bg)\"/>\
<path d=\"M82 76 L128 140 L174 76 M128 140 L128 188\" fill=\"none\" stroke=\"#fff\" stroke-width=\"30\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>\
</svg>";

/// The bare "Y" mark in `currentColor`, for the footer.
const MARK: &str = "<svg viewBox=\"0 0 256 256\" xmlns=\"http://www.w3.org/2000/svg\" aria-hidden=\"true\">\
<path d=\"M82 76 L128 140 L174 76 M128 140 L128 188\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"30\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>\
</svg>";

const RING: &str = "<svg class=\"ring\" viewBox=\"0 0 96 96\" aria-hidden=\"true\">\
<circle class=\"track\" cx=\"48\" cy=\"48\" r=\"44\"/><circle class=\"arc\" cx=\"48\" cy=\"48\" r=\"44\"/></svg>";

/// The GUI's faces, subset to printable ASCII (Outage Cut to the "YERD"
/// wordmark) and inlined so the page needs no network. See
/// `assets/gate/README.md` for how the subsets are made.
const FONT_CSS: &str = concat!(
    "@font-face{font-family:\"Yerd Inter\";font-weight:100 900;font-display:swap;src:url(data:font/woff2;base64,",
    include_str!("../../assets/gate/fonts/inter.woff2.b64"),
    ") format(\"woff2\")}",
    "@font-face{font-family:\"Yerd Mono\";font-weight:400;font-display:swap;src:url(data:font/woff2;base64,",
    include_str!("../../assets/gate/fonts/jetbrains-mono.woff2.b64"),
    ") format(\"woff2\")}",
    "@font-face{font-family:\"Yerd Display\";ascent-override:85%;descent-override:15%;font-display:swap;src:url(data:font/woff2;base64,",
    include_str!("../../assets/gate/fonts/outage-cut.woff2.b64"),
    ") format(\"woff2\")}",
);

const PAGE_CSS: &str = include_str!("../../assets/gate/gate.css");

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
    fn loading_page_shows_the_output_panel_only_when_asked() {
        let local = loading_page("app.test", 2, true);
        assert!(local.contains("<details class=\"output\" id=\"output\">"));
        assert!(local.contains("X-Yerd-Gate-Log"));
        assert!(local.contains("Yerd isn't running any processes for this site."));
        assert!(local.contains("class=\"card wide\""));
        let shared = loading_page("app.test", 2, false);
        assert!(!shared.contains("id=\"output\""));
        assert!(shared.contains("class=\"card\""));
    }

    #[test]
    fn gate_log_text_strips_ansi_and_ends_lines() {
        let lines = vec![
            "\u{1b}[32mCompiling\u{1b}[0m app".to_owned(),
            "ready".to_owned(),
        ];
        assert_eq!(gate_log_text(&lines), "Compiling app\nready\n");
        assert_eq!(gate_log_text(&[]), "");
    }

    #[test]
    fn is_gate_log_reads_the_header() {
        assert!(is_gate_log(&headers(&[("x-yerd-gate-log", "1")])));
        assert!(!is_gate_log(&headers(&[("x-yerd-gate-poll", "1")])));
    }

    #[test]
    fn loading_page_refreshes_and_escapes() {
        let page = loading_page("<b>app</b>.test", 2, false);
        assert!(page.contains("<noscript><meta http-equiv=\"refresh\" content=\"2\"></noscript>"));
        assert!(page.contains("&lt;b&gt;app&lt;/b&gt;.test"));
        assert!(!page.contains("<b>app"));
    }

    #[test]
    fn loading_page_polls_for_the_gate_header() {
        let page = loading_page("app.test", 2, false);
        for needle in [
            "class=\"ring\"",
            "id=\"elapsed\"",
            "method:\"HEAD\"",
            "headers:{\"X-Yerd-Gate-Poll\":\"1\"}",
            &format!("r.headers.get(\"{GATE_HEADER}\")===\"{GATE_STARTING}\""),
        ] {
            assert!(page.contains(needle), "{needle}");
        }
    }

    #[test]
    fn pages_are_self_contained() {
        for page in [
            loading_page("app.test", 2, true),
            failure_page("app.test", "app", "vite", "x", &["a".to_owned()], 10),
            shared_failure_page("app.test", 10),
        ] {
            assert!(page.contains("font-family:\"Yerd Inter\""));
            assert!(page.contains("font-family:\"Yerd Display\""));
            assert!(page.contains("class=\"wordmark\">YERD<"));
            assert!(page.contains("aria-label=\"Yerd\""));
            assert!(!page.contains("src=\"http"));
            assert!(!page.contains("url(http"));
            assert!(!page.contains("<link"));
        }
    }

    #[test]
    fn failure_page_escapes_every_value() {
        let page = failure_page(
            "app.test",
            "<app>",
            "<vite>",
            "exit \"1\" & <done>",
            &["<script>alert(1)</script>".to_owned(), "plain".to_owned()],
            10,
        );
        let cases = [
            ("&lt;vite&gt;", true),
            ("exit &quot;1&quot; &amp; &lt;done&gt;", true),
            ("&lt;script&gt;alert(1)&lt;/script&gt;", true),
            ("plain", true),
            ("<script>alert", false),
            ("<vite>", false),
            ("<app>", false),
            ("yerd processes logs &lt;app&gt; &lt;vite&gt;", true),
            ("http-equiv=\"refresh\"", false),
        ];
        for (needle, present) in cases {
            assert_eq!(page.contains(needle), present, "{needle}");
        }
    }

    #[test]
    fn failure_page_without_tail_has_no_pre() {
        assert!(!failure_page("app.test", "app", "vite", "x", &[], 10).contains("<pre>"));
    }

    #[test]
    fn failure_page_strips_ansi_and_counts_down() {
        let page = failure_page(
            "app.test",
            "app",
            "vite",
            "exited",
            &["\u{1b}[31merror\u{1b}[39m: \u{1b}[1mboom\u{1b}[22m".to_owned()],
            7,
        );
        assert!(page.contains("<pre>error: boom</pre>"), "{page}");
        assert!(page.contains("last 1 lines"));
        assert!(page.contains("n=7;"));
        assert!(page.contains("id=\"retry\""));
    }

    #[test]
    fn shared_failure_page_has_no_details_and_escapes_label() {
        let page = shared_failure_page("<i>app</i>", 10);
        assert!(page.contains("&lt;i&gt;app&lt;/i&gt;"));
        assert!(page.contains("failed to start"));
        assert!(!page.contains("<pre>"));
        assert!(!page.contains("yerd processes logs"));
    }

    #[test]
    fn gate_poll_header_detection() {
        assert!(is_gate_poll(&headers(&[("x-yerd-gate-poll", "1")])));
        assert!(is_gate_poll(&headers(&[("X-Yerd-Gate-Poll", "")])));
        assert!(!is_gate_poll(&headers(&[("accept", "text/html")])));
        assert!(GATE_POLL_HEADER.eq_ignore_ascii_case("X-Yerd-Gate-Poll"));
    }

    #[test]
    fn strip_ansi_table() {
        let cases = [
            ("plain", "plain"),
            ("\u{1b}[32m➜\u{1b}[39m  Local", "➜  Local"),
            ("\u{1b}[2K\u{1b}[1Gready", "ready"),
            ("\u{1b}]8;;https://x\u{7}link\u{1b}]8;;\u{7}", "link"),
            ("\u{1b}]0;title\u{1b}\\rest", "rest"),
            ("trailing \u{1b}[", "trailing "),
        ];
        for (input, want) in cases {
            assert_eq!(strip_ansi(input), want, "{input:?}");
        }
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
