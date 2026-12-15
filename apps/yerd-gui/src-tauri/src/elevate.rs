//! OS-elevated invocation of the existing `yerd elevate` CLI.
//!
//! Invariants (see the plan's elevation section, grounded in
//! `bin/yerd/src/elevate.rs`):
//!   1. Elevate the CLI, not the GUI - the GUI process never becomes root.
//!   2. Resolve the trusted `yerd` path as a sibling of our own `current_exe`,
//!      never from `PATH` or the daemon (anti-forgery, like the CLI does).
//!   3. Thread the real uid through `env SUDO_UID=<uid>` because the elevation
//!      tool clears the environment; `yerd elevate` locates the user's socket
//!      and owner-checks the CA from `SUDO_UID`.
//!
//! Linux uses `pkexec`; macOS uses `osascript … with administrator privileges`.
//! Windows returns an explanatory error (the frontend gates the in-app "Fix"
//! to Linux/macOS, so that path is not reached there).

use std::path::PathBuf;

use yerd_core::Tld;

use crate::error::GuiError;

const TARGETS: [&str; 3] = ["trust", "resolver", "ports"];
/// The two CLI verbs we drive. Validated (like `TARGETS`) before reaching
/// `spawn_elevated`, where `verb` is interpolated into the macOS AppleScript -
/// both come from fixed allowlists, keeping that string injection-safe.
const VERBS: [&str; 2] = ["elevate", "unelevate"];

/// Validate the verb + target and run the elevated command, returning when it
/// exits. `verb` is `"elevate"` or `"unelevate"`; an **empty** `target` means
/// "all" - the CLI applies every step (`yerd elevate` with no subcommand).
pub async fn run(verb: &str, target: &str) -> Result<(), GuiError> {
    if !VERBS.contains(&verb) {
        return Err(GuiError::internal(format!("unknown verb: {verb}")));
    }
    if !target.is_empty() && !TARGETS.contains(&target) {
        return Err(GuiError::internal(format!(
            "unknown elevate target: {target}"
        )));
    }
    let mut args = vec![verb.to_owned()];
    if !target.is_empty() {
        args.push(target.to_owned());
    }
    run_args(args).await
}

/// Run `yerd tld set <tld>` under OS elevation, returning when it exits. The
/// TLD is already validated, so its charset is `[a-z0-9-]` and safe to place in
/// the macOS AppleScript and the pkexec argv.
pub async fn run_tld(tld: &Tld) -> Result<(), GuiError> {
    run_args(vec![
        "tld".to_owned(),
        "set".to_owned(),
        tld.as_str().to_owned(),
    ])
    .await
}

async fn run_args(args: Vec<String>) -> Result<(), GuiError> {
    let yerd = trusted_yerd()?;
    tokio::task::spawn_blocking(move || spawn_elevated(&yerd, &args))
        .await
        .map_err(|e| GuiError::internal(format!("join error: {e}")))?
}

/// Apply **multiple** targets under a single OS elevation prompt (macOS), so
/// "Fix all" doesn't ask for the password once per target. `targets` must be
/// non-empty and each from [`TARGETS`].
pub async fn run_many(verb: &str, targets: &[&str]) -> Result<(), GuiError> {
    if !VERBS.contains(&verb) {
        return Err(GuiError::internal(format!("unknown verb: {verb}")));
    }
    if targets.is_empty() {
        return Err(GuiError::internal("no elevate targets given"));
    }
    for t in targets {
        if !TARGETS.contains(t) {
            return Err(GuiError::internal(format!("unknown elevate target: {t}")));
        }
    }
    let yerd = trusted_yerd()?;
    let verb = verb.to_owned();
    let targets: Vec<String> = targets.iter().map(|s| (*s).to_owned()).collect();
    tokio::task::spawn_blocking(move || spawn_elevated_many(&yerd, &verb, &targets))
        .await
        .map_err(|e| GuiError::internal(format!("join error: {e}")))?
}

/// The `yerd` binary that sits beside this app's executable.
fn trusted_yerd() -> Result<PathBuf, GuiError> {
    #[cfg(target_os = "macos")]
    if crate::autostart::is_translocated() {
        return Err(GuiError::internal(
            "Move Yerd to your Applications folder, then try again \
             (it's running from a temporary location).",
        ));
    }
    let exe = std::env::current_exe()
        .map_err(|e| GuiError::internal(format!("cannot resolve current exe: {e}")))?;
    let dir = exe
        .parent()
        .ok_or_else(|| GuiError::internal("app executable has no parent directory"))?;
    let cand = dir.join("yerd");
    if cand.is_file() {
        Ok(cand)
    } else {
        Err(GuiError::internal(format!(
            "the yerd CLI was not found beside the app at {}",
            cand.display()
        )))
    }
}

/// Run `yerd <args…>` elevated. Every argument is either from an allowlist or
/// a validated TLD, checked by the callers in this module.
#[cfg(target_os = "linux")]
fn spawn_elevated(yerd: &std::path::Path, args: &[String]) -> Result<(), GuiError> {
    let uid = current_uid();
    let command = args.join(" ");
    let mut cmd = std::process::Command::new("pkexec");
    cmd.arg("/usr/bin/env")
        .arg(format!("SUDO_UID={uid}"))
        .arg(yerd)
        .args(args);
    let status = cmd
        .status()
        .map_err(|e| GuiError::internal(format!("failed to launch pkexec: {e}")))?;

    if status.success() {
        return Ok(());
    }
    match status.code() {
        Some(126) => Err(GuiError::internal("authorization was dismissed or denied")),
        Some(127) => Err(GuiError::internal("authentication could not be started")),
        Some(c) => Err(GuiError::internal(format!(
            "yerd {command} exited with status {c}"
        ))),
        None => Err(GuiError::internal(format!(
            "yerd {command} was terminated by a signal"
        ))),
    }
}

/// Run `yerd <args…>` elevated. Every argument is either from an allowlist or
/// a validated TLD, checked by the callers in this module.
#[cfg(target_os = "macos")]
fn spawn_elevated(yerd: &std::path::Path, args: &[String]) -> Result<(), GuiError> {
    let uid = current_uid();
    let path = applescript_escape(&yerd.to_string_lossy());
    let script = format!(
        "do shell script {} with administrator privileges",
        shell_chunk(uid, &path, args),
    );
    run_osascript(&script, &args.join(" "))
}

/// Apply **several** targets in ONE `with administrator privileges` prompt by
/// chaining them with `&&` inside a single `do shell script`, so "Fix all" asks
/// for the password once instead of once per target. `targets` is non-empty and
/// each entry is from the validated allowlist (see [`run_many`]).
#[cfg(target_os = "macos")]
fn spawn_elevated_many(
    yerd: &std::path::Path,
    verb: &str,
    targets: &[String],
) -> Result<(), GuiError> {
    let uid = current_uid();
    let path = applescript_escape(&yerd.to_string_lossy());
    let joined = targets
        .iter()
        .map(|t| shell_chunk(uid, &path, &[verb.to_owned(), t.clone()]))
        .collect::<Vec<_>>()
        .join(" & \" && \" & ");
    let script = format!("do shell script {joined} with administrator privileges");
    run_osascript(&script, verb)
}

/// One AppleScript string expression that yields the shell command
/// `env SUDO_UID=N <yerd> <args…>`. The `yerd` path goes through
/// `quoted form of` (shell-safe regardless of spaces/specials); `args` come
/// from fixed allowlists or are a validated TLD, so they're injection-safe.
/// `SUDO_UID` MUST be embedded - `osascript … with administrator privileges` runs
/// as root with a clean env and does NOT set `SUDO_UID` (a `sudo`-ism), yet
/// `yerd elevate` relies on it for socket lookup and the CA owner-check.
#[cfg(target_os = "macos")]
fn shell_chunk(uid: u32, escaped_path: &str, args: &[String]) -> String {
    let tail: String = args.iter().map(|a| format!(" {a}")).collect();
    format!("\"env SUDO_UID={uid} \" & quoted form of \"{escaped_path}\" & \"{tail}\"")
}

/// Pipe an AppleScript to `osascript` (on stdin, not a fragile `-e` one-liner) and
/// translate the outcome into a [`GuiError`].
#[cfg(target_os = "macos")]
fn run_osascript(script: &str, verb: &str) -> Result<(), GuiError> {
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    let mut child = Command::new("/usr/bin/osascript")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| GuiError::internal(format!("failed to launch osascript: {e}")))?;
    child
        .stdin
        .take()
        .ok_or_else(|| GuiError::internal("osascript stdin unavailable"))?
        .write_all(script.as_bytes())
        .map_err(|e| GuiError::internal(format!("failed to write osascript script: {e}")))?;
    let out = child
        .wait_with_output()
        .map_err(|e| GuiError::internal(format!("osascript failed: {e}")))?;

    if out.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    if is_user_cancel(&stderr) {
        return Err(GuiError::internal("authorization was dismissed"));
    }
    Err(GuiError::internal(format!(
        "yerd {verb} failed: {}",
        stderr.trim()
    )))
}

/// Whether osascript's stderr is its own "User canceled" error, which always
/// ends in `(-128)`. Only the tail counts: the elevated command's output, which
/// can carry a user-chosen TLD such as `dev-128`, comes earlier in the text.
#[cfg(target_os = "macos")]
fn is_user_cancel(stderr: &str) -> bool {
    stderr.trim_end().ends_with("(-128)")
}

/// Escape a string for embedding inside an AppleScript double-quoted string
/// literal. `quoted form of` then handles the shell layer.
#[cfg(target_os = "macos")]
fn applescript_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn spawn_elevated(_yerd: &std::path::Path, _args: &[String]) -> Result<(), GuiError> {
    Err(GuiError::internal(
        "in-app elevation is not supported on this platform; run `yerd elevate` in a terminal",
    ))
}

/// Non-macOS batch: apply each target in turn. The GUI only uses the batched path
/// on macOS (Linux "Fix all" uses the single all-in-one `yerd elevate` via
/// [`run`]), so this is a correctness fallback rather than a one-prompt path.
#[cfg(not(target_os = "macos"))]
fn spawn_elevated_many(
    yerd: &std::path::Path,
    verb: &str,
    targets: &[String],
) -> Result<(), GuiError> {
    for t in targets {
        spawn_elevated(yerd, &[verb.to_owned(), t.clone()])?;
    }
    Ok(())
}

/// The effective uid of the (unprivileged) GUI process.
#[cfg(unix)]
pub(crate) fn current_uid() -> u32 {
    // SAFETY: `geteuid` is an always-succeeding syscall with no preconditions
    // and no memory effects; it cannot fail or invoke UB.
    unsafe { libc::geteuid() }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn user_cancel_is_only_osascripts_own_error() {
        let cases = [
            ("0:42: execution error: User canceled. (-128)\n", true),
            ("execution error: User canceled. (-128)", true),
            (
                "execution error: yerd: nothing changed: Yerd still serves .dev-128 (1)",
                false,
            ),
            ("yerd: rolled back to .dev-128", false),
            ("", false),
        ];
        for (stderr, want) in cases {
            assert_eq!(is_user_cancel(stderr), want, "{stderr}");
        }
    }

    #[test]
    fn shell_chunk_for_tld_set() {
        let args = ["tld".to_owned(), "set".to_owned(), "yerd".to_owned()];
        assert_eq!(
            shell_chunk(501, "/Applications/Yerd.app/Contents/MacOS/yerd", &args),
            "\"env SUDO_UID=501 \" & quoted form of \"/Applications/Yerd.app/Contents/MacOS/yerd\" & \" tld set yerd\""
        );
    }

    #[test]
    fn shell_chunk_for_elevate_with_and_without_target() {
        assert_eq!(
            shell_chunk(501, "/y", &["elevate".to_owned(), "resolver".to_owned()]),
            "\"env SUDO_UID=501 \" & quoted form of \"/y\" & \" elevate resolver\""
        );
        assert_eq!(
            shell_chunk(501, "/y", &["elevate".to_owned()]),
            "\"env SUDO_UID=501 \" & quoted form of \"/y\" & \" elevate\""
        );
    }
}
