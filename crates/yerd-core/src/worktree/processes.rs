//! The process definitions a worktree copies from its parent.
//!
//! The parent's stored definitions are the source because the user already
//! trusted them; a branch's own `.yerd.toml` processes are never used.

use std::ops::RangeInclusive;

use crate::error::CoreError;
use crate::site_process::{ProcessKind, ProcessMode, Readiness, SiteProcess, SiteProcessSet};

/// Loopback ports handed out to worktree Vite servers. Clear of Vite's own
/// default (`5173`), which the parent normally holds.
pub const VITE_PORT_RANGE: RangeInclusive<u16> = 5200..=5999;

/// The processes for a worktree, and what was decided about each.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorktreeProcesses {
    /// The definitions to store for the worktree's site.
    pub set: SiteProcessSet,
    /// The process that was given its own Vite port and keeps its mode.
    pub vite: Option<String>,
    /// Processes copied with mode `manual`, so nothing starts them by itself.
    pub manual: Vec<String>,
    /// Processes not copied because they stay with the parent (Reverb).
    pub skipped: Vec<String>,
}

/// The processes a worktree gets from its parent's `parent` set.
///
/// The first plain Vite dev server runs on `vite_port` and is ready once that
/// port answers. `dev_script` is the `dev` script of the worktree's
/// `package.json`, which says whether `npm run dev` is plain Vite. Without a
/// port it is copied as `manual`, like everything else. Reverb is left out.
///
/// # Errors
///
/// Returns [`CoreError::InvalidSiteProcess`] when a rebuilt definition is not
/// valid, for example for port `0`.
pub fn worktree_processes(
    parent: &SiteProcessSet,
    vite_port: Option<u16>,
    dev_script: Option<&str>,
) -> Result<WorktreeProcesses, CoreError> {
    let mut out = WorktreeProcesses::default();
    let mut processes = Vec::new();
    for process in parent.processes() {
        let name = process.name().to_owned();
        if is_reverb(process.command()) {
            out.skipped.push(name);
            continue;
        }
        let vite = vite_port
            .filter(|_| out.vite.is_none() && process.kind() == ProcessKind::Daemon)
            .and_then(|port| Some((port, vite_command(process.command(), dev_script, port)?)));
        if let Some((port, command)) = vite {
            processes.push(rebuilt(
                process,
                &command,
                process.mode(),
                Some(Readiness::Tcp(port)),
            )?);
            out.vite = Some(name);
        } else {
            processes.push(rebuilt(
                process,
                process.command(),
                ProcessMode::Manual,
                process.readiness().cloned(),
            )?);
            out.manual.push(name);
        }
    }
    out.set = SiteProcessSet::new(
        parent.idle_timeout_minutes(),
        parent.wake_on_shared(),
        processes,
    )?;
    Ok(out)
}

fn rebuilt(
    process: &SiteProcess,
    command: &str,
    mode: ProcessMode,
    readiness: Option<Readiness>,
) -> Result<SiteProcess, CoreError> {
    SiteProcess::new(
        process.name(),
        command,
        process.cwd(),
        process.kind(),
        mode,
        readiness,
        process.stop_signal(),
        process.stop_grace_secs(),
    )
}

/// Whether `command` runs artisan's `reverb:start` and nothing else.
fn is_reverb(command: &str) -> bool {
    let words: Vec<&str> = command.split_whitespace().collect();
    !has_shell_syntax(command)
        && words.windows(2).any(|pair| {
            matches!(pair, [script, "reverb:start"]
                if *script == "artisan" || script.ends_with("/artisan"))
        })
}

/// `command` with a fixed port when it is a plain Vite dev server.
fn vite_command(command: &str, dev_script: Option<&str>, port: u16) -> Option<String> {
    if has_shell_syntax(command) || names_port(command) {
        return None;
    }
    let words: Vec<&str> = command.split_whitespace().collect();
    let command = command.trim();
    let flags = format!("--port {port} --strictPort");
    if is_vite(&words) {
        return Some(format!("{command} {flags}"));
    }
    let (runs_npm, script_args) = match words.as_slice() {
        ["npm", "run", "dev", rest @ ..] => (true, rest),
        ["pnpm" | "yarn" | "bun", "run", "dev", rest @ ..]
        | ["pnpm" | "yarn", "dev", rest @ ..] => (false, rest),
        _ => return None,
    };
    let script = dev_script?;
    let script_words: Vec<&str> = script.split_whitespace().collect();
    if has_shell_syntax(script) || names_port(script) || !is_vite(&script_words) {
        return None;
    }
    if runs_npm && !script_args.contains(&"--") {
        Some(format!("{command} -- {flags}"))
    } else {
        Some(format!("{command} {flags}"))
    }
}

/// Whether `words` run Vite's dev server directly, rather than a wrapper or
/// another Vite command such as `vite build --watch`.
fn is_vite(words: &[&str]) -> bool {
    let (["vite" | "./node_modules/.bin/vite" | "node_modules/.bin/vite", args @ ..]
    | ["npx" | "bunx" | "pnpm" | "yarn", "vite", args @ ..]
    | ["pnpm", "exec", "vite", args @ ..]) = words
    else {
        return false;
    };
    args.first().map_or(true, |arg| {
        arg.starts_with('-') || matches!(*arg, "dev" | "serve")
    })
}

fn names_port(command: &str) -> bool {
    command
        .split_whitespace()
        .any(|word| word == "--strictPort" || word == "--port" || word.starts_with("--port="))
}

fn has_shell_syntax(command: &str) -> bool {
    command.contains([';', '|', '&', '<', '>', '$', '`', '(', ')', '#', '\n'])
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::site_process::StopSignal;

    fn process(name: &str, command: &str, mode: ProcessMode) -> SiteProcess {
        SiteProcess::new(
            name,
            command,
            Some("app"),
            ProcessKind::Daemon,
            mode,
            Some(Readiness::Tcp(5173)),
            StopSignal::Int,
            Some(7),
        )
        .unwrap()
    }

    #[test]
    fn vite_command_table() {
        let cases: &[(&str, Option<&str>, Option<&str>)] = &[
            (
                "npm run dev",
                Some("vite"),
                Some("npm run dev -- --port 5200 --strictPort"),
            ),
            (
                "npm run dev -- --host",
                Some("vite"),
                Some("npm run dev -- --host --port 5200 --strictPort"),
            ),
            (
                "pnpm run dev",
                Some("vite --host"),
                Some("pnpm run dev --port 5200 --strictPort"),
            ),
            (
                "pnpm dev",
                Some("vite"),
                Some("pnpm dev --port 5200 --strictPort"),
            ),
            (
                "yarn dev",
                Some("vite dev"),
                Some("yarn dev --port 5200 --strictPort"),
            ),
            (
                "bun run dev",
                Some("vite"),
                Some("bun run dev --port 5200 --strictPort"),
            ),
            ("npx vite", None, Some("npx vite --port 5200 --strictPort")),
            (" vite ", None, Some("vite --port 5200 --strictPort")),
            ("npm run dev", None, None),
            ("npm run dev", Some("concurrently vite tsc"), None),
            ("npm run dev", Some("vite & tsc -w"), None),
            ("npm run dev", Some("vite --port 3000"), None),
            ("npm run dev", Some("vite build --watch"), None),
            ("npm run dev -- --port=3000", Some("vite"), None),
            ("npm install && npm run dev", Some("vite"), None),
            ("npm run watch", Some("vite"), None),
            ("composer run dev", Some("vite"), None),
        ];
        for (command, dev_script, want) in cases {
            assert_eq!(
                vite_command(command, *dev_script, 5200).as_deref(),
                *want,
                "{command} / {dev_script:?}"
            );
        }
    }

    #[test]
    fn copies_each_kind_of_process() {
        let parent = SiteProcessSet::new(
            Some(20),
            Some(false),
            vec![
                process("vite", "npm run dev", ProcessMode::OnRequest),
                process("queue", "php artisan queue:work", ProcessMode::Always),
                process("horizon", "php artisan horizon", ProcessMode::Always),
                process("reverb", "php artisan reverb:start", ProcessMode::Always),
                process("all", "composer run dev", ProcessMode::OnRequest),
                process("ssr", "npx vite --host", ProcessMode::OnRequest),
            ],
        )
        .unwrap();
        let got = worktree_processes(&parent, Some(5201), Some("vite")).unwrap();
        assert_eq!(got.vite.as_deref(), Some("vite"));
        assert_eq!(got.manual, ["queue", "horizon", "all", "ssr"]);
        assert_eq!(got.skipped, ["reverb"]);
        assert_eq!(got.set.idle_timeout_minutes(), Some(20));
        assert_eq!(got.set.wake_on_shared(), Some(false));

        let vite = got.set.get("vite").unwrap();
        assert_eq!(vite.command(), "npm run dev -- --port 5201 --strictPort");
        assert_eq!(vite.mode(), ProcessMode::OnRequest);
        assert_eq!(vite.readiness(), Some(&Readiness::Tcp(5201)));
        assert_eq!(vite.cwd(), Some("app"));
        assert_eq!(vite.stop_signal(), StopSignal::Int);
        assert_eq!(vite.stop_grace_secs(), Some(7));

        let queue = got.set.get("queue").unwrap();
        assert_eq!(queue.command(), "php artisan queue:work");
        assert_eq!(queue.mode(), ProcessMode::Manual);
        assert!(!got.set.processes().iter().any(|p| p.name() == "reverb"));
    }

    #[test]
    fn vite_without_a_port_is_manual() {
        let parent = SiteProcessSet::new(
            None,
            None,
            vec![process("vite", "vite", ProcessMode::Always)],
        )
        .unwrap();
        let got = worktree_processes(&parent, None, None).unwrap();
        assert_eq!(got.vite, None);
        assert_eq!(got.manual, ["vite"]);
        let vite = got.set.get("vite").unwrap();
        assert_eq!(vite.command(), "vite");
        assert_eq!(vite.mode(), ProcessMode::Manual);
    }

    #[test]
    fn a_wrapper_that_also_runs_reverb_is_copied_as_manual() {
        let command = "php artisan reverb:start & npm run dev";
        let parent = SiteProcessSet::new(
            None,
            None,
            vec![process("dev", command, ProcessMode::Always)],
        )
        .unwrap();
        let got = worktree_processes(&parent, Some(5200), Some("vite")).unwrap();
        assert_eq!(got.manual, ["dev"]);
        assert!(got.skipped.is_empty());
    }

    #[test]
    fn is_reverb_table() {
        for (command, want) in [
            ("php artisan reverb:start", true),
            ("php8.4 artisan reverb:start --debug", true),
            ("./artisan reverb:start", true),
            ("echo reverb:start", false),
            ("php artisan queue:work", false),
            ("php artisan queue:work --name reverb:start", false),
            ("php artisan reverb:start & npm run dev", false),
        ] {
            assert_eq!(is_reverb(command), want, "{command}");
        }
    }

    #[test]
    fn vite_ports_skip_taken_and_busy_ones() {
        let taken = [5200].into_iter().collect();
        let got = crate::laravel_app::allocate_port_in(VITE_PORT_RANGE, &taken, |p| p != 5201);
        assert_eq!(got, Some(5202));
    }
}
