//! Pure decisions for Laravel Rust sites.
//!
//! A Laravel Rust project (a root `Cargo.toml` depending on [`PACKAGE`]) is
//! served by its own HTTP server on a loopback port, never by PHP. This module
//! owns the port allocation rule, the server command Yerd runs (or shows), the
//! managed process definition, the `trust_proxies` source scan and the rules
//! for creating a new app (Rust version floor, app names, the `Cargo.toml`
//! database feature and `.env` edits). It does no I/O: the port probe arrives
//! as a closure.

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

/// The oldest Rust toolchain, as `(major, minor)`, that builds a new Laravel
/// Rust app (the starter's `rust-version`).
pub const MIN_RUST: (u32, u32) = (1, 99);

/// Whether a `rustc` version such as `1.100.1` or `1.99.0-nightly` meets
/// [`MIN_RUST`]. Unparsable input is unsupported.
#[must_use]
pub fn rust_version_supported(version: &str) -> bool {
    let core = version.trim().split(['-', '+']).next().unwrap_or_default();
    let mut parts = core.split('.');
    let (Some(major), Some(minor)) = (parts.next(), parts.next()) else {
        return false;
    };
    let (Ok(major), Ok(minor)) = (major.parse::<u32>(), minor.parse::<u32>()) else {
        return false;
    };
    if let Some(patch) = parts.next() {
        if patch.parse::<u32>().is_err() {
            return false;
        }
    }
    if parts.next().is_some() {
        return false;
    }
    (major, minor) >= MIN_RUST
}

/// Why `name` can't be a new Laravel Rust app, or `None` when it can. It must
/// be accepted by `laravel new --rust` (an ASCII letter followed by ASCII
/// letters, digits or `-`) and be a valid Yerd site name (no trailing `-`, at
/// most 63 bytes), so a bad name fails before the build rather than at
/// registration.
#[must_use]
pub fn app_name_error(name: &str) -> Option<String> {
    let mut chars = name.chars();
    let laravel_ok = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '-');
    if !laravel_ok {
        return Some(
            "Laravel Rust app names must start with a letter and use only letters, digits and -"
                .to_owned(),
        );
    }
    crate::site::validate_and_lowercase_name(name)
        .err()
        .map(|e| match e {
            CoreError::InvalidSiteName { reason, .. } => reason.to_string(),
            other => other.to_string(),
        })
}

/// Whether `name` can be a new Laravel Rust app; see [`app_name_error`].
#[must_use]
pub fn valid_app_name(name: &str) -> bool {
    app_name_error(name).is_none()
}

/// The starter's default database feature on its [`PACKAGE`] dependency.
const STARTER_DATABASE_FEATURE: &str = "\"database-postgres\"";

/// `cargo_toml` with the [`PACKAGE`] dependency's `database-postgres` feature
/// swapped for `feature`, on the first line that starts with [`PACKAGE`] and
/// names that feature. Every other byte is kept. `None` when no such line
/// exists, so a changed starter fails loudly rather than silently.
#[must_use]
pub fn set_database_feature(cargo_toml: &str, feature: &str) -> Option<String> {
    let mut out = String::with_capacity(cargo_toml.len() + feature.len());
    let mut done = false;
    for line in cargo_toml.split_inclusive('\n') {
        if !done
            && line.trim_start().starts_with(PACKAGE)
            && line.contains(STARTER_DATABASE_FEATURE)
        {
            out.push_str(&line.replacen(STARTER_DATABASE_FEATURE, &format!("\"{feature}\""), 1));
            done = true;
        } else {
            out.push_str(line);
        }
    }
    done.then_some(out)
}

/// `env` with each `(key, value)` written as `KEY=value`: the first active
/// (not `#` commented) `KEY=` line is replaced, keeping its line ending, and an
/// absent key is appended on a new line.
#[must_use]
pub fn set_env_values(env: &str, pairs: &[(&str, &str)]) -> String {
    let mut lines: Vec<String> = env.split_inclusive('\n').map(str::to_owned).collect();
    for (key, value) in pairs {
        let prefix = format!("{key}=");
        let found = lines
            .iter_mut()
            .find(|line| line.trim_start().starts_with(&prefix));
        if let Some(line) = found {
            let ending = if line.ends_with("\r\n") {
                "\r\n"
            } else if line.ends_with('\n') {
                "\n"
            } else {
                ""
            };
            *line = format!("{key}={value}{ending}");
        } else {
            let newline = if lines.iter().any(|l| l.ends_with("\r\n")) {
                "\r\n"
            } else {
                "\n"
            };
            if let Some(last) = lines.last_mut() {
                if !last.ends_with('\n') {
                    last.push_str(newline);
                }
            }
            lines.push(format!("{key}={value}{newline}"));
        }
    }
    lines.concat()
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

    #[test]
    fn rust_version_supported_table() {
        let cases: &[(&str, bool)] = &[
            ("1.98.9", false),
            ("1.99.0", true),
            ("1.99", true),
            ("1.100.1", true),
            ("1.99.0-nightly", true),
            ("1.98.0-nightly", false),
            ("2.0.0", true),
            ("0.200.0", false),
            ("garbage", false),
            ("", false),
            ("1", false),
            ("1.x.0", false),
            ("1.99.x", false),
            ("1.99.0.1", false),
        ];
        for (version, want) in cases {
            assert_eq!(rust_version_supported(version), *want, "{version}");
        }
    }

    #[test]
    fn valid_app_name_table() {
        let cases: &[(&str, bool)] = &[
            ("blog", true),
            ("Blog2", true),
            ("my_app", false),
            ("my-app", true),
            ("3d-shop", false),
            ("_app", false),
            ("a.b", false),
            ("a b", false),
            ("", false),
            ("blog-", false),
            ("Blog-2", true),
        ];
        for (name, want) in cases {
            assert_eq!(valid_app_name(name), *want, "{name}");
        }
        let longest = format!("a{}", "b".repeat(62));
        assert!(valid_app_name(&longest));
        assert_eq!(
            app_name_error(&format!("{longest}c")).as_deref(),
            Some("site name exceeds 63 bytes")
        );
        assert_eq!(
            app_name_error("blog-").as_deref(),
            Some("site name must not start or end with '-'")
        );
        assert!(app_name_error("my_app")
            .is_some_and(|e| e.starts_with("Laravel Rust app names must start with a letter")));
    }

    const SKELETON_CARGO: &str = "[package]\nname = \"blog\"\nrust-version = \"1.99\"\n\n[dependencies]\nlaravel-rust = { version = \"0.1\", features = [\"database-postgres\", \"redis\", \"sqs\"] }\nserde = \"1\"\n";

    #[test]
    fn set_database_feature_table() {
        let cases: &[(&str, &str)] = &[
            ("database-sqlite", "\"database-sqlite\", \"redis\""),
            ("database-mysql", "\"database-mysql\", \"redis\""),
            ("database-postgres", "\"database-postgres\", \"redis\""),
        ];
        for (feature, want) in cases {
            let got = set_database_feature(SKELETON_CARGO, feature).unwrap();
            assert!(got.contains(want), "{feature}: {got}");
            assert_eq!(
                got.replace(feature, "database-postgres"),
                SKELETON_CARGO,
                "{feature}"
            );
            assert!(got.ends_with("serde = \"1\"\n"), "{feature}");
        }
        assert_eq!(
            set_database_feature(SKELETON_CARGO, "database-postgres").as_deref(),
            Some(SKELETON_CARGO)
        );
    }

    #[test]
    fn set_database_feature_requires_the_dependency_line() {
        assert_eq!(
            set_database_feature("[dependencies]\nserde = \"1\"\n", "database-sqlite"),
            None
        );
        let commented = "# laravel-rust = { features = [\"database-postgres\"] }\n";
        assert_eq!(set_database_feature(commented, "database-sqlite"), None);
        let both = format!("{commented}{SKELETON_CARGO}");
        let got = set_database_feature(&both, "database-sqlite").unwrap();
        assert!(got.starts_with(commented));
        assert!(got.contains("[\"database-sqlite\", \"redis\""));
    }

    #[test]
    fn set_env_values_table() {
        type Case<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)], &'a str);
        let cases: &[Case] = &[
            (
                "replace",
                "APP_NAME=x\nDB_CONNECTION=postgres\n",
                &[("DB_CONNECTION", "sqlite")],
                "APP_NAME=x\nDB_CONNECTION=sqlite\n",
            ),
            (
                "append",
                "APP_NAME=x\n",
                &[("DATABASE_URL", "sqlite://db")],
                "APP_NAME=x\nDATABASE_URL=sqlite://db\n",
            ),
            (
                "append after a missing final newline",
                "APP_NAME=x",
                &[("A", "1")],
                "APP_NAME=x\nA=1\n",
            ),
            (
                "missing final newline kept on replace",
                "A=0\nB=0",
                &[("B", "1")],
                "A=0\nB=1",
            ),
            (
                "crlf preserved",
                "A=0\r\nB=0\r\n",
                &[("A", "1"), ("C", "2")],
                "A=1\r\nB=0\r\nC=2\r\n",
            ),
            (
                "commented line skipped",
                "# DB_CONNECTION=mysql\nDB_CONNECTION=postgres\n",
                &[("DB_CONNECTION", "sqlite")],
                "# DB_CONNECTION=mysql\nDB_CONNECTION=sqlite\n",
            ),
            (
                "only commented line appends",
                "#A=0\n",
                &[("A", "1")],
                "#A=0\nA=1\n",
            ),
            (
                "prefix key not confused",
                "DB=x\nDB_CONNECTION=y\n",
                &[("DB", "z")],
                "DB=z\nDB_CONNECTION=y\n",
            ),
            ("empty", "", &[("A", "1")], "A=1\n"),
        ];
        for (name, env, pairs, want) in cases {
            assert_eq!(set_env_values(env, pairs), *want, "{name}");
        }
    }
}
