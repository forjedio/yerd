//! Pure decisions for Laravel Rust sites.
//!
//! A Laravel Rust project (a root `Cargo.toml` depending on [`PACKAGE`]) is
//! served by its own HTTP server on a loopback port, never by PHP. This module
//! owns the port allocation rule, the server command Yerd runs (or shows), the
//! managed process definition and the `trust_proxies` source scan. It does no
//! I/O: the port probe arrives as a closure.

use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use std::time::Duration;

use crate::error::CoreError;
use crate::site_process::{ProcessKind, ProcessMode, Readiness, SiteProcess, StopSignal};

/// The crate name whose presence in `[dependencies]` marks a Laravel Rust site.
pub const PACKAGE: &str = "laravel-rust";

/// The reserved name of the site process that runs the app's dev server.
pub const SERVER_PROCESS: &str = "laravel-rust";

/// Loopback ports handed out to Laravel Rust sites.
pub const PORT_RANGE: RangeInclusive<u16> = 8100..=8999;

/// Readiness allowance for the managed server, long enough for a cold
/// `cargo build` of the app and its dependencies.
pub const COLD_BUILD_READY_WINDOW: Duration = Duration::from_secs(20 * 60);

/// The shortest idle timeout, in minutes, for a site running the managed
/// server, since restarting it can mean a slow `cargo build`. A per-site
/// override still wins.
pub const MIN_IDLE_MINUTES: u32 = 30;

/// The line that tells a Laravel Rust app to trust Yerd's proxy headers.
pub const TRUST_PROXIES_SNIPPET: &str = r#"middleware.trust_proxies(["127.0.0.1", "::1"]);"#;

/// The first port in [`PORT_RANGE`] that is neither in `taken` nor reported
/// busy by `is_free`. `None` when the range is exhausted.
#[must_use]
pub fn allocate_port(taken: &BTreeSet<u16>, is_free: impl Fn(u16) -> bool) -> Option<u16> {
    PORT_RANGE
        .into_iter()
        .find(|p| !taken.contains(p) && is_free(*p))
}

/// The shell command that serves the app on `port`, used both for the managed
/// process and as the manual command shown to the user.
#[must_use]
pub fn server_command(port: u16) -> String {
    format!("SERVER_HOST=127.0.0.1 SERVER_PORT={port} npm run dev")
}

/// The command the managed process runs: [`server_command`], after a one-time
/// `npm install` when the site has no `node_modules` yet.
#[must_use]
pub fn managed_command(port: u16) -> String {
    format!(
        "[ -d node_modules ] || npm install && {}",
        server_command(port)
    )
}

/// The managed process definition: an on-request daemon running
/// [`managed_command`] in the site root, ready once `port` accepts connections.
///
/// # Errors
///
/// Returns [`CoreError::InvalidSiteProcess`] when `port` is `0`.
pub fn server_process(port: u16) -> Result<SiteProcess, CoreError> {
    SiteProcess::new(
        SERVER_PROCESS,
        &managed_command(port),
        None,
        ProcessKind::Daemon,
        ProcessMode::OnRequest,
        Some(Readiness::Tcp(port)),
        StopSignal::Term,
        None,
    )
}

/// Whether `process` is the managed server definition: named
/// [`SERVER_PROCESS`], ready on a TCP port and running exactly
/// [`managed_command`] for that port. A user process that merely shares the
/// name does not qualify.
#[must_use]
pub fn is_managed_server(process: &SiteProcess) -> bool {
    match process.readiness() {
        Some(Readiness::Tcp(port)) => {
            process.name() == SERVER_PROCESS && process.command() == managed_command(*port)
        }
        _ => false,
    }
}

/// Whether `app_rs` (the contents of `src/app.rs`) calls `trust_proxies(`
/// outside a `//` line comment or a `/* */` block comment.
#[must_use]
pub fn trust_proxies_configured(app_rs: &str) -> bool {
    strip_comments(app_rs).contains("trust_proxies(")
}

/// `source` with `//` line comments and `/* */` block comments removed. String
/// literals are not tracked, so a comment marker inside one is treated as a
/// comment, which at worst shows the hint needlessly.
fn strip_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    loop {
        let next = match (rest.find("//"), rest.find("/*")) {
            (Some(line), Some(block)) if block < line => Some((block, true)),
            (Some(line), _) => Some((line, false)),
            (None, Some(block)) => Some((block, true)),
            (None, None) => None,
        };
        let Some((at, is_block)) = next else {
            out.push_str(rest);
            return out;
        };
        out.push_str(rest.get(..at).unwrap_or_default());
        let after = if is_block {
            out.push(' ');
            rest.get(at + 2..)
                .and_then(|tail| tail.find("*/").map(|end| at + 2 + end + 2))
        } else {
            rest.get(at..)
                .and_then(|tail| tail.find('\n'))
                .map(|nl| at + nl)
        };
        match after {
            Some(after) => rest = rest.get(after..).unwrap_or_default(),
            None => return out,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn allocate_port_table() {
        type Case<'a> = (&'a str, &'a [u16], &'a [u16], Option<u16>);
        let cases: &[Case] = &[
            ("empty takes the first", &[], &[], Some(8100)),
            ("skips taken", &[8100, 8101], &[], Some(8102)),
            ("skips busy", &[], &[8100], Some(8101)),
            ("skips taken and busy", &[8100], &[8101], Some(8102)),
            (
                "ports outside the range do not matter",
                &[80, 9000],
                &[],
                Some(8100),
            ),
        ];
        for (name, taken, busy, want) in cases {
            let taken: BTreeSet<u16> = taken.iter().copied().collect();
            let got = allocate_port(&taken, |p| !busy.contains(&p));
            assert_eq!(got, *want, "{name}");
        }
    }

    #[test]
    fn allocate_port_exhausted() {
        let taken: BTreeSet<u16> = PORT_RANGE.collect();
        assert_eq!(allocate_port(&taken, |_| true), None);
        assert_eq!(allocate_port(&BTreeSet::new(), |_| false), None);
    }

    #[test]
    fn server_command_shape() {
        assert_eq!(
            server_command(8123),
            "SERVER_HOST=127.0.0.1 SERVER_PORT=8123 npm run dev"
        );
    }

    #[test]
    fn managed_command_shape() {
        assert_eq!(
            managed_command(8123),
            "[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=8123 npm run dev"
        );
    }

    #[test]
    fn server_process_shape() {
        let p = server_process(8100).unwrap();
        assert_eq!(p.name(), SERVER_PROCESS);
        assert_eq!(p.command(), managed_command(8100));
        assert_eq!(p.cwd(), None);
        assert_eq!(p.kind(), ProcessKind::Daemon);
        assert_eq!(p.mode(), ProcessMode::OnRequest);
        assert_eq!(p.readiness(), Some(&Readiness::Tcp(8100)));
        assert_eq!(p.stop_signal(), StopSignal::Term);
        assert_eq!(p.stop_grace_secs(), None);
        assert!(server_process(0).is_err());
    }

    #[test]
    fn trust_proxies_configured_table() {
        let cases: &[(&str, &str, bool)] = &[
            ("empty", "", false),
            (
                "call present",
                "fn app() {\n    middleware.trust_proxies([\"127.0.0.1\"]);\n}\n",
                true,
            ),
            (
                "commented out",
                "    // middleware.trust_proxies([\"127.0.0.1\"]);\n",
                false,
            ),
            ("unrelated source", "fn main() {}\n", false),
            (
                "commented and active",
                "// trust_proxies\nm.trust_proxies([]);\n",
                true,
            ),
            (
                "inside a block comment",
                "/*\n    middleware.trust_proxies([\"127.0.0.1\"]);\n*/\nfn app() {}\n",
                false,
            ),
            (
                "inline block comment",
                "fn app() { /* m.trust_proxies([]); */ }\n",
                false,
            ),
            (
                "after a closed block comment",
                "/* setup */ m.trust_proxies([]);\n",
                true,
            ),
            (
                "trailing line comment",
                "let x = 1; // m.trust_proxies([]);\n",
                false,
            ),
            (
                "doc mention",
                "/// Call trust_proxies( here.\nfn app() {}\n",
                false,
            ),
            (
                "bare mention without a call",
                "let trust_proxies = true;\n",
                false,
            ),
            (
                "unterminated block comment",
                "/* m.trust_proxies([]);\n",
                false,
            ),
        ];
        for (name, src, want) in cases {
            assert_eq!(trust_proxies_configured(src), *want, "{name}");
        }
    }
}
