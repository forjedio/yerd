//! Pure rules shared by the Laravel app frameworks Yerd serves through their
//! own dev server: Laravel Rust and Laravel Go.
//!
//! Both are served by an HTTP server on a loopback port, never by PHP, and run
//! the same `npm run dev` command with `SERVER_HOST`/`SERVER_PORT`. This module
//! owns the shared port pool, the server command, the managed process
//! definition and its readiness and idle allowances. Framework-specific facts
//! live in [`crate::laravel_rust`] and [`crate::laravel_go`]. It does no I/O:
//! the port probe arrives as a closure.

use std::collections::BTreeSet;
use std::iter::Peekable;
use std::ops::RangeInclusive;
use std::str::Chars;
use std::time::Duration;

use crate::detect::SiteFramework;
use crate::error::CoreError;
use crate::site_process::{ProcessKind, ProcessMode, Readiness, SiteProcess, StopSignal};

/// A Laravel framework served by its own dev server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppFramework {
    /// Laravel Rust (a root `Cargo.toml` depending on `laravel-rust`).
    Rust,
    /// Laravel Go (a root `go.mod` requiring `go.laravel.com`).
    Go,
}

impl AppFramework {
    /// The reserved name of the site process that runs the app's dev server.
    #[must_use]
    pub const fn server_process_name(self) -> &'static str {
        match self {
            Self::Rust => "laravel-rust",
            Self::Go => "laravel-go",
        }
    }

    /// The human name, as used in messages.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rust => "Laravel Rust",
            Self::Go => "Laravel Go",
        }
    }

    /// The app framework a detected site framework is, if any.
    #[must_use]
    pub fn of(framework: SiteFramework) -> Option<Self> {
        match framework {
            SiteFramework::LaravelRust => Some(Self::Rust),
            SiteFramework::LaravelGo => Some(Self::Go),
            _ => None,
        }
    }
}

/// Loopback ports handed out to app sites of either framework.
pub const PORT_RANGE: RangeInclusive<u16> = 8100..=8999;

/// Why `name` can't be a new `framework` app, or `None` when it can. It must
/// be accepted by `laravel new` (an ASCII letter followed by ASCII letters,
/// digits or `-`) and be a valid Yerd site name (no trailing `-`, at most 63
/// bytes), so a bad name fails before the build rather than at registration.
#[must_use]
pub fn app_name_error(framework: AppFramework, name: &str) -> Option<String> {
    let mut chars = name.chars();
    let laravel_ok = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '-');
    if !laravel_ok {
        return Some(format!(
            "{} app names must start with a letter and use only letters, digits and -",
            framework.label()
        ));
    }
    crate::site::validate_and_lowercase_name(name)
        .err()
        .map(|e| match e {
            CoreError::InvalidSiteName { reason, .. } => reason.to_string(),
            other => other.to_string(),
        })
}

/// Readiness allowance for the managed server, long enough for a cold build
/// of the app and its dependencies (`cargo build`, or air's `go build`).
pub const COLD_BUILD_READY_WINDOW: Duration = Duration::from_secs(20 * 60);

/// The shortest idle timeout, in minutes, for a site running a managed
/// server, since restarting it can mean a slow cold build. A per-site
/// override still wins.
pub const MIN_IDLE_MINUTES: u32 = 30;

/// The first port in [`PORT_RANGE`] that is neither in `taken` nor reported
/// busy by `is_free`. `None` when the range is exhausted.
#[must_use]
pub fn allocate_port(taken: &BTreeSet<u16>, is_free: impl Fn(u16) -> bool) -> Option<u16> {
    allocate_port_in(PORT_RANGE, taken, is_free)
}

/// The first port in `range` that is neither in `taken` nor reported busy by
/// `is_free`. `None` when the range is exhausted.
#[must_use]
pub fn allocate_port_in(
    range: RangeInclusive<u16>,
    taken: &BTreeSet<u16>,
    is_free: impl Fn(u16) -> bool,
) -> Option<u16> {
    range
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

/// The managed process definition for `framework`: an on-request daemon
/// running [`managed_command`] in the site root, ready once `port` accepts
/// connections.
///
/// # Errors
///
/// Returns [`CoreError::InvalidSiteProcess`] when `port` is `0`.
pub fn server_process(framework: AppFramework, port: u16) -> Result<SiteProcess, CoreError> {
    SiteProcess::new(
        framework.server_process_name(),
        &managed_command(port),
        None,
        ProcessKind::Daemon,
        ProcessMode::OnRequest,
        Some(Readiness::Tcp(port)),
        StopSignal::Term,
        None,
    )
}

/// The framework whose managed server `process` is: named after it, ready on
/// a TCP port and running exactly [`managed_command`] for that port. A user
/// process that merely shares the name does not qualify.
#[must_use]
pub fn managed_server_of(process: &SiteProcess) -> Option<AppFramework> {
    let Some(Readiness::Tcp(port)) = process.readiness() else {
        return None;
    };
    if process.command() != managed_command(*port) {
        return None;
    }
    [AppFramework::Rust, AppFramework::Go]
        .into_iter()
        .find(|fw| fw.server_process_name() == process.name())
}

/// `source` with `//` line comments and `/* */` block comments removed.
/// `"..."` strings (with backslash escapes) and backtick raw strings are kept
/// as they are, so a marker inside one, such as a `"stripe/*"` glob, isn't
/// taken for a comment.
pub(crate) fn strip_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' | '`' => copy_string(c, &mut chars, &mut out),
            '/' if chars.peek() == Some(&'/') => while chars.next_if(|n| *n != '\n').is_some() {},
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                out.push(' ');
                skip_block_comment(&mut chars);
            }
            _ => out.push(c),
        }
    }
    out
}

/// Copy a string opened by `quote` through its closing quote. A `"` string
/// honours backslash escapes and ends at a newline; a backtick string is raw.
fn copy_string(quote: char, chars: &mut Peekable<Chars<'_>>, out: &mut String) {
    out.push(quote);
    let interpreted = quote == '"';
    let mut escaped = false;
    for s in chars.by_ref() {
        out.push(s);
        if escaped {
            escaped = false;
        } else if interpreted && s == '\\' {
            escaped = true;
        } else if s == quote || (interpreted && s == '\n') {
            break;
        }
    }
}

fn skip_block_comment(chars: &mut Peekable<Chars<'_>>) {
    let mut prev = '\0';
    for s in chars.by_ref() {
        if prev == '*' && s == '/' {
            break;
        }
        prev = s;
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn process(name: &str, command: &str, readiness: Option<Readiness>) -> SiteProcess {
        SiteProcess::new(
            name,
            command,
            None,
            ProcessKind::Daemon,
            ProcessMode::OnRequest,
            readiness,
            StopSignal::Term,
            None,
        )
        .unwrap()
    }

    #[test]
    fn framework_names() {
        let cases: &[(AppFramework, &str, &str, SiteFramework)] = &[
            (
                AppFramework::Rust,
                "laravel-rust",
                "Laravel Rust",
                SiteFramework::LaravelRust,
            ),
            (
                AppFramework::Go,
                "laravel-go",
                "Laravel Go",
                SiteFramework::LaravelGo,
            ),
        ];
        for (fw, name, label, site) in cases {
            assert_eq!(fw.server_process_name(), *name);
            assert_eq!(fw.label(), *label);
            assert_eq!(AppFramework::of(*site), Some(*fw));
        }
        assert_eq!(AppFramework::of(SiteFramework::Laravel), None);
        assert_eq!(AppFramework::of(SiteFramework::Other), None);
    }

    #[test]
    fn server_process_names_the_framework() {
        let go = server_process(AppFramework::Go, 8101).unwrap();
        assert_eq!(go.name(), "laravel-go");
        assert_eq!(go.command(), managed_command(8101));
        assert_eq!(go.readiness(), Some(&Readiness::Tcp(8101)));
        assert_eq!(go.mode(), ProcessMode::OnRequest);
        assert_eq!(go.kind(), ProcessKind::Daemon);
        assert!(server_process(AppFramework::Go, 0).is_err());
    }

    #[test]
    fn managed_server_of_table() {
        let managed = managed_command(8100);
        let cases: &[(&str, SiteProcess, Option<AppFramework>)] = &[
            (
                "rust server",
                server_process(AppFramework::Rust, 8100).unwrap(),
                Some(AppFramework::Rust),
            ),
            (
                "go server",
                server_process(AppFramework::Go, 8100).unwrap(),
                Some(AppFramework::Go),
            ),
            (
                "reserved go name with a user command",
                process("laravel-go", "go run .", Some(Readiness::Tcp(8100))),
                None,
            ),
            (
                "reserved rust name with a user command",
                process("laravel-rust", "cargo run", Some(Readiness::Tcp(8100))),
                None,
            ),
            (
                "delay readiness",
                process("laravel-go", &managed, Some(Readiness::Delay(5))),
                None,
            ),
            ("no readiness", process("laravel-go", &managed, None), None),
            (
                "managed command on another port",
                process("laravel-go", &managed, Some(Readiness::Tcp(8101))),
                None,
            ),
            (
                "managed command under another name",
                process("server", &managed, Some(Readiness::Tcp(8100))),
                None,
            ),
        ];
        for (name, process, want) in cases {
            assert_eq!(managed_server_of(process), *want, "{name}");
        }
    }

    #[test]
    fn strip_comments_table() {
        let cases: &[(&str, &str, &str)] = &[
            ("no comments", "a\nb\n", "a\nb\n"),
            ("line comment", "a // b\nc", "a \nc"),
            ("block comment", "a /* b */ c", "a   c"),
            ("unterminated block", "a /* b", "a  "),
            ("line comment at end", "a // b", "a "),
            (
                "glob in a string",
                "x(\"stripe/*\")\ny = 1",
                "x(\"stripe/*\")\ny = 1",
            ),
            (
                "slashes in a string",
                "u := \"http://a\" // c",
                "u := \"http://a\" ",
            ),
            ("escaped quote", "\"a\\\"/*\" b", "\"a\\\"/*\" b"),
            ("raw string", "`/* x */` y", "`/* x */` y"),
            ("newline ends a string", "\"a\n// c", "\"a\n"),
            ("raw string spans lines", "`a\n// b` c", "`a\n// b` c"),
            ("backslash in raw string", "`a\\` // c", "`a\\` "),
            ("unterminated string", "\"a /* b", "\"a /* b"),
            ("empty block", "a/**/b", "a b"),
            ("block needs its own star", "a/*/b", "a "),
            ("lone slash", "a / b", "a / b"),
            ("trailing slash", "a/", "a/"),
        ];
        for (name, src, want) in cases {
            assert_eq!(strip_comments(src), *want, "{name}");
        }
    }
}
