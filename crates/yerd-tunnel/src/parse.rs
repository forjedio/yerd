//! Pure scanners over `cloudflared` log output.
//!
//! `cloudflared` reports its assigned Quick Tunnel URL, its errors, and the
//! browser-login URL as lines of human-readable log text. These hand-rolled
//! scanners extract the bits the supervisor needs. They use no regex
//! dependency, no slice indexing, and never panic: an absent match is simply
//! `None`, so the supervisor stays in "starting" until the line appears (or the
//! readiness window elapses). Edge health comes from the `/ready` probe, not
//! the log.

/// Find the assigned `https://<label>.trycloudflare.com` URL in a log chunk.
///
/// Returns the first match; `None` if the banner has not been printed yet.
#[must_use]
pub fn parse_quick_url(chunk: &str) -> Option<String> {
    split_tokens(chunk).find_map(extract_trycloudflare)
}

/// Find the browser-login auth URL (the first `https://…cloudflare.com…` token).
#[must_use]
pub fn find_auth_url(chunk: &str) -> Option<String> {
    split_tokens(chunk).find_map(|t| {
        let url = https_url_in(t)?;
        url.contains("cloudflare.com").then(|| url.to_owned())
    })
}

/// The failure reason a `cloudflared` log reports, e.g. `failed to request
/// quick Tunnel: ...`. `cloudflared` prints fatal action errors bare to stderr
/// with no timestamp or level, so the trailing unlevelled block (the lines
/// after the last zerolog-levelled or Go `log`-timestamped line) is read
/// first: its first Go crash opener (`panic: `, `fatal error: ` or a signal
/// such as `SIGABRT: `), else its last unindented line above any usage/help
/// output, skipping `See '... --help'.` hints. A goroutine dump whose opener
/// was cut off by the log tail yields nothing. When that block yields nothing,
/// the message of the last `ERR`, `FTL` or `PNC` line in the log is returned,
/// with the timestamp and level stripped. `None` when neither rule matches.
#[must_use]
pub fn last_error_line(log: &str) -> Option<String> {
    trailing_block_reason(log).or_else(|| {
        log.lines()
            .rev()
            .find_map(|l| level_message(l, &FAILURE_LEVELS))
    })
}

/// Zerolog console level tokens.
const LEVELS: [&str; 7] = ["TRC", "DBG", "INF", "WRN", "ERR", "FTL", "PNC"];

/// Level tokens whose message is a failure reason.
const FAILURE_LEVELS: [&str; 3] = ["ERR", "FTL", "PNC"];

/// The text after a line's first token in `levels`, trimmed; `None` when the
/// line has no such token or nothing follows it.
fn level_message(line: &str, levels: &[&str]) -> Option<String> {
    let mut rest = line;
    loop {
        let trimmed = rest.trim_start();
        let token_end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (token, after) = trimmed.split_at(token_end);
        if token.is_empty() {
            return None;
        }
        if levels.contains(&token) {
            let message = after.trim();
            return (!message.is_empty()).then(|| message.to_owned());
        }
        rest = after;
    }
}

/// The reason in the lines after the last levelled line, trimmed. A zerolog
/// levelled line or a Go `log` line (`2026/07/15 07:53:48 ...`) closes the
/// block, so a stale bare line from earlier in the run is never picked. Lines
/// from the first help section header down are ignored, since urfave/cli help
/// can carry unindented continuation lines. A Go crash opener wins; a
/// goroutine dump without one (its opener cut off) yields `None` rather than a
/// stack frame.
fn trailing_block_reason(log: &str) -> Option<String> {
    let mut block: Vec<&str> = Vec::new();
    for line in log.lines() {
        if has_level_token(line) || is_go_log_line(line) {
            block.clear();
        } else {
            block.push(line);
        }
    }
    let candidates: Vec<&str> = block
        .into_iter()
        .take_while(|l| !is_section_header(l))
        .filter(|l| !l.trim().is_empty() && !l.starts_with(char::is_whitespace) && !is_help_hint(l))
        .collect();
    if let Some(opener) = candidates.iter().find(|l| is_go_crash(l)) {
        return Some(opener.trim().to_owned());
    }
    if candidates.iter().any(|l| is_goroutine_dump_line(l)) {
        return None;
    }
    candidates.last().map(|l| l.trim().to_owned())
}

/// Whether a line starts with a Go `log` timestamp, `YYYY/MM/DD HH:MM:SS`.
fn is_go_log_line(line: &str) -> bool {
    let mut tokens = line.split(' ');
    let date = tokens.next().unwrap_or_default();
    let time = tokens.next().unwrap_or_default();
    digit_groups(date, '/', &[4, 2, 2]) && digit_groups(time, ':', &[2, 2, 2])
}

/// Whether `s` is exactly `lens.len()` ASCII-digit groups of the given lengths
/// joined by `sep`.
fn digit_groups(s: &str, sep: char, lens: &[usize]) -> bool {
    let mut parts = s.split(sep);
    for &len in lens {
        match parts.next() {
            Some(p) if p.len() == len && p.bytes().all(|b| b.is_ascii_digit()) => {}
            _ => return false,
        }
    }
    parts.next().is_none()
}

/// Whether a line belongs to a Go goroutine dump (`goroutine 7 [select]:` or
/// `created by ...`).
fn is_goroutine_dump_line(line: &str) -> bool {
    (line.starts_with("goroutine ") && line.contains(" [")) || line.starts_with("created by ")
}

/// Whether a level token is among the first two tokens (timestamp and level,
/// or the level alone).
fn has_level_token(line: &str) -> bool {
    line.split_whitespace().take(2).any(|t| LEVELS.contains(&t))
}

/// Whether a line is a urfave/cli help section header such as `GLOBAL OPTIONS:`.
fn is_section_header(line: &str) -> bool {
    let trimmed = line.trim_end();
    !line.starts_with(char::is_whitespace)
        && trimmed.ends_with(':')
        && trimmed.chars().any(char::is_alphabetic)
        && !trimmed.chars().any(char::is_lowercase)
}

/// Whether a line is the `See 'cloudflared ... --help'.` hint printed after a
/// usage error.
fn is_help_hint(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with("See '") && trimmed.ends_with("--help'.")
}

/// Whether a line opens a Go runtime crash report: `panic: `, `fatal error: `
/// or a signal name such as `SIGABRT: `.
fn is_go_crash(line: &str) -> bool {
    line.starts_with("panic: ") || line.starts_with("fatal error: ") || is_signal_opener(line)
}

fn is_signal_opener(line: &str) -> bool {
    line.strip_prefix("SIG")
        .and_then(|rest| rest.split_once(": "))
        .is_some_and(|(name, _)| !name.is_empty() && name.bytes().all(|b| b.is_ascii_uppercase()))
}

/// Extract the first UUID (`8-4-4-4-12` lowercase hex) from text, e.g. the id
/// `cloudflared tunnel create` prints ("Created tunnel NAME with id <uuid>").
#[must_use]
pub fn find_tunnel_id(text: &str) -> Option<String> {
    split_tokens(text)
        .map(|t| t.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-'))
        .find(|t| is_uuid(t))
        .map(str::to_owned)
}

/// Whether `s` is a canonical `8-4-4-4-12` hex UUID.
fn is_uuid(s: &str) -> bool {
    let groups = [8usize, 4, 4, 4, 12];
    let mut parts = s.split('-');
    for &len in &groups {
        match parts.next() {
            Some(p) if p.len() == len && p.bytes().all(|b| b.is_ascii_hexdigit()) => {}
            _ => return false,
        }
    }
    parts.next().is_none()
}

/// Split a chunk into candidate tokens on whitespace and the box-drawing /
/// quoting characters `cloudflared`'s banner wraps URLs in.
fn split_tokens(chunk: &str) -> impl Iterator<Item = &str> {
    chunk
        .split(|c: char| c.is_whitespace() || matches!(c, '|' | '"' | '\'' | '*' | '+' | '<' | '>'))
}

/// Extract a `https://` substring from a token, trimming trailing punctuation.
fn https_url_in(token: &str) -> Option<&str> {
    let start = token.find("https://")?;
    let url = token.get(start..)?;
    Some(url.trim_end_matches(['.', ',', ')', ']', '}', ';', ':']))
}

/// Return `https://<host>` when `token` holds a `*.trycloudflare.com` URL.
fn extract_trycloudflare(token: &str) -> Option<String> {
    let url = https_url_in(token)?;
    let host = url.strip_prefix("https://")?;
    let host = host.split('/').next().unwrap_or(host);
    if host.len() > ".trycloudflare.com".len() && host.ends_with(".trycloudflare.com") {
        Some(format!("https://{host}"))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_url_from_banner_box() {
        let chunk = "\
2024-01-01T00:00:00Z INF +--------------------------------------------------------+
2024-01-01T00:00:00Z INF |  Your quick Tunnel has been created! Visit it at:       |
2024-01-01T00:00:00Z INF |  https://calm-river-1234.trycloudflare.com              |
2024-01-01T00:00:00Z INF +--------------------------------------------------------+";
        assert_eq!(
            parse_quick_url(chunk).as_deref(),
            Some("https://calm-river-1234.trycloudflare.com")
        );
    }

    #[test]
    fn parses_url_on_a_plain_line() {
        let chunk = "registered tunnel https://abc-def.trycloudflare.com for you";
        assert_eq!(
            parse_quick_url(chunk).as_deref(),
            Some("https://abc-def.trycloudflare.com")
        );
    }

    #[test]
    fn ignores_noise_and_other_urls() {
        let chunk = "INF connecting to https://api.cloudflare.com/region edge=v2";
        assert_eq!(parse_quick_url(chunk), None);
    }

    #[test]
    fn returns_none_before_url_appears() {
        assert_eq!(parse_quick_url("INF Starting tunnel\nINF Connecting"), None);
        assert_eq!(parse_quick_url(""), None);
    }

    #[test]
    fn bare_apex_is_not_a_valid_tunnel_host() {
        assert_eq!(parse_quick_url("https://trycloudflare.com"), None);
    }

    const BOGUS_FLAG_HELP: &str = concat!(
        "Incorrect Usage. flag provided but not defined: -bogus\n",
        "\n",
        "NAME:\n",
        "   cloudflared tunnel - Use Cloudflare Tunnel to expose private services to the Internet or to Cloudflare connected private users.\n",
        "\n",
        "OPTIONS:\n",
        "   --config value           Specifies a config file in YAML format.\n",
        "   --origincert value       Path to the certificate generated for your origin when you run cloudflared login. [$TUNNEL_ORIGIN_CERT]\n",
        "   --autoupdate-freq value  Autoupdate frequency. Default is 24h0m0s. (default: 24h0m0s)\n",
        "   --no-autoupdate          Disable periodic check for updates, restarting the server with the new version. (default: false) [$NO_AUTOUPDATE]\n",
        "   --no-prechecks           Skip connectivity pre-checks at startup. (default: false) [$TUNNEL_NO_PRECHECKS]\n",
        "   --metrics value          Listen address for metrics reporting. If no address is passed cloudflared will try to bind to [localhost:20241 localhost:20242 localhost:20243 localhost:20244 localhost:20245].\n",
        "If all are unavailable, a random port will be used. Note that when running cloudflared from an virtual\n",
        "environment the default address binds to all interfaces, hence, it is important to isolate the host\n",
        "and virtualized host network stacks from each other (default: \"localhost:0\") [$TUNNEL_METRICS]\n",
    );

    const GO_PANIC: &str = concat!(
        "2026-07-15T07:53:47Z INF Starting tunnel\n",
        "panic: runtime error: invalid memory address or nil pointer dereference\n",
        "[signal SIGSEGV: segmentation violation code=0x1 addr=0x0 pc=0x1]\n",
        "\n",
        "goroutine 42 [running]:\n",
        "github.com/quic-go/quic-go.(*Conn).handlePacket(0x0)\n",
        "\t/go/pkg/mod/github.com/quic-go/quic-go/conn.go:812 +0x1a\n",
        "created by github.com/quic-go/quic-go.(*Conn).run in goroutine 1\n",
        "\t/go/pkg/mod/github.com/quic-go/quic-go/conn.go:540 +0x2b\n",
    );

    const SIGNAL_DUMP: &str = concat!(
        "2026-07-15T07:53:47Z INF Starting tunnel\n",
        "SIGABRT: abort\n",
        "PC=0x7ff8 m=0 sigcode=0\n",
        "\n",
        "goroutine 0 [idle]:\n",
        "\truntime.pthread_kill(0x0)\n",
        "rax    0x0\n",
        "gs     0x0\n",
    );

    const CUT_DUMP: &str = concat!(
        "github.com/quic-go/quic-go.(*Conn).run(0x0)\n",
        "\t/go/pkg/mod/github.com/quic-go/quic-go/conn.go:540 +0x2b\n",
        "goroutine 7 [select]:\n",
        "main.main()\n",
        "\t/go/src/cloudflared/main.go:12 +0x1\n",
        "created by github.com/quic-go/quic-go.(*Conn).run in goroutine 1\n",
        "\t/go/pkg/mod/github.com/quic-go/quic-go/conn.go:540 +0x2b\n",
    );

    #[test]
    fn last_error_line_table() {
        let cut_dump_after_err =
            format!("2026-07-15T07:53:46Z ERR Failed to serve tunnel connection\n{CUT_DUMP}");
        let cases: [(&str, Option<&str>); 26] = [
            (
                "2026-07-15T07:53:48Z ERR no more connections active and exiting\n2026-07-15T07:53:48Z INF Tunnel server stopped\n2026-07-15T07:53:48Z INF Metrics server stopped",
                Some("no more connections active and exiting"),
            ),
            (
                "ERR first\n2026-01-01T00:00:00Z INF ok\n2026-01-01T00:00:01Z ERR second error=x",
                Some("second error=x"),
            ),
            (
                "ERR only level at line start",
                Some("only level at line start"),
            ),
            ("2026-01-01T00:00:00Z INF all good", None),
            ("2026-01-01T00:00:00Z ERR   ", None),
            ("INF ERRORS are not a level token", None),
            ("", None),
            (
                "2026-07-15T07:53:47Z INF Thank you for trying Cloudflare Tunnel.\n2026-07-15T07:53:47Z INF Requesting new quick Tunnel on trycloudflare.com...\nfailed to request quick Tunnel: Post \"http://127.0.0.1:1/tunnel\": dial tcp 127.0.0.1:1: connect: connection refused\n",
                Some("failed to request quick Tunnel: Post \"http://127.0.0.1:1/tunnel\": dial tcp 127.0.0.1:1: connect: connection refused"),
            ),
            (
                "open /nonexistent.yml: no such file or directory",
                Some("open /nonexistent.yml: no such file or directory"),
            ),
            (
                "error parsing YAML in config file at bad.yml: yaml: line 1: did not find expected node content",
                Some("error parsing YAML in config file at bad.yml: yaml: line 1: did not find expected node content"),
            ),
            (
                "2026-01-01T00:00:00Z INF starting\n2026-01-01T00:00:00Z FTL cannot determine default origin certificate path",
                Some("cannot determine default origin certificate path"),
            ),
            (
                "2026-01-01T00:00:00Z ERR edge refused\nsome bare text",
                Some("some bare text"),
            ),
            (
                "2026-01-01T00:00:00Z ERR Failed to dial a quic connection\n2026-01-01T00:00:05Z INF Retrying\n2026-01-01T00:00:09Z FTL cannot load ingress rules",
                Some("cannot load ingress rules"),
            ),
            (
                "2026-01-01T00:00:00Z INF starting\n2026-01-01T00:00:01Z PNC unrecoverable state",
                Some("unrecoverable state"),
            ),
            (
                "\"cloudflared tunnel run\" requires the ID or name of the tunnel to run as the last command line argument or in the configuration file.\nSee 'cloudflared tunnel run --help'.\n",
                Some("\"cloudflared tunnel run\" requires the ID or name of the tunnel to run as the last command line argument or in the configuration file."),
            ),
            (
                BOGUS_FLAG_HELP,
                Some("Incorrect Usage. flag provided but not defined: -bogus"),
            ),
            (
                "2026-07-15T07:53:47Z INF Starting tunnel\n2026-07-15T07:53:48Z ERR Failed to dial a quic connection\n2026/07/15 07:53:48 failed to sufficiently increase receive buffer size (was: 208 kiB, wanted: 7168 kiB, got: 416 kiB)\n",
                Some("Failed to dial a quic connection"),
            ),
            (
                cut_dump_after_err.as_str(),
                Some("Failed to serve tunnel connection"),
            ),
            (CUT_DUMP, None),
            (SIGNAL_DUMP, Some("SIGABRT: abort")),
            (
                "2026/07/15 7:53:48 not a go log timestamp",
                Some("2026/07/15 7:53:48 not a go log timestamp"),
            ),
            (
                GO_PANIC,
                Some("panic: runtime error: invalid memory address or nil pointer dereference"),
            ),
            (
                BOGUS_FLAG_HELP
                    .trim_start_matches("Incorrect Usage. flag provided but not defined: -bogus\n\n"),
                None,
            ),
            ("\n   \n", None),
            (
                "2026-07-15T07:53:47Z INF Starting tunnel\n2026/07/15 07:53:48 failed to sufficiently increase receive buffer size (was: 208 kiB, wanted: 7168 kiB, got: 416 kiB)\n2026-07-15T07:53:49Z INF Registered tunnel connection",
                None,
            ),
            (
                "ion refused\n2026-07-15T07:53:49Z INF Tunnel server stopped\n2026-07-15T07:53:49Z INF Metrics server stopped",
                None,
            ),
        ];
        for (log, expected) in cases {
            assert_eq!(last_error_line(log).as_deref(), expected, "{log:?}");
        }
    }

    #[test]
    fn finds_login_auth_url() {
        let chunk = "Please open the following URL and log in:\n\
            https://dash.cloudflare.com/argotunnel?callback=https%3A%2F%2Flogin.example .";
        assert_eq!(
            find_auth_url(chunk).as_deref(),
            Some("https://dash.cloudflare.com/argotunnel?callback=https%3A%2F%2Flogin.example")
        );
    }

    #[test]
    fn login_url_absent_yields_none() {
        assert_eq!(find_auth_url("INF waiting for login"), None);
    }

    #[test]
    fn finds_tunnel_id_from_create_output() {
        let out = "Created tunnel mysite with id 6ff42ae2-765d-4adf-8112-31c55c1551ef\n";
        assert_eq!(
            find_tunnel_id(out).as_deref(),
            Some("6ff42ae2-765d-4adf-8112-31c55c1551ef")
        );
    }

    #[test]
    fn rejects_non_uuid() {
        assert_eq!(find_tunnel_id("no id here, just words and 12345"), None);
        assert!(!is_uuid("6ff42ae2-765d-4adf-8112-31c55c1551e")); // 11 in last group
        assert!(!is_uuid("zzzzzzzz-765d-4adf-8112-31c55c1551ef")); // non-hex
        assert!(is_uuid("6ff42ae2-765d-4adf-8112-31c55c1551ef"));
    }
}
