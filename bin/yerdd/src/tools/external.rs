//! Detect dev tools installed *outside* Yerd (on the user's PATH) so the Tooling
//! page can show them as "External" and the Laravel scaffold can use them.
//!
//! The daemon runs under launchd / `systemd --user` with a **restricted** PATH,
//! so it can't see Homebrew / fnm / global-Composer tools from its own env. We
//! resolve the user's **interactive-login** shell PATH to find them. Spawning the
//! shell is the heaviest I/O edge, but the path-walking also hits the filesystem
//! (`metadata`/`canonicalize`); nothing here is I/O-free. Unix-only - Windows
//! yields `None`/no externals.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use super::Tool;

/// Markers wrapping the printed PATH so rc-file banners / `echo` can't corrupt
/// the capture - we extract strictly between them.
const BEGIN: &str = "__YERD_PATH_BEGIN__";
const END: &str = "__YERD_PATH_END__";

/// How long a resolved PATH stays cached. `ListTools` can fire on each Tooling
/// page visit and spawning a heavy interactive-login shell every time is wasteful;
/// external installs rarely move, so a short TTL is plenty.
const PATH_TTL: Duration = Duration::from_secs(60);

/// `(resolved_at, dirs)` guarded for the process-wide PATH cache.
type PathCache = Mutex<Option<(Instant, Vec<PathBuf>)>>;

fn path_cache() -> &'static PathCache {
    static CACHE: OnceLock<PathCache> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

/// Resolve the user's real PATH directories by running their interactive-login
/// shell (cached for [`PATH_TTL`]). `None` on non-Unix, spawn/timeout failure, or
/// unparseable output.
pub async fn resolve_user_path() -> Option<Vec<PathBuf>> {
    if let Ok(guard) = path_cache().lock() {
        if let Some((at, dirs)) = guard.as_ref() {
            if at.elapsed() < PATH_TTL {
                return Some(dirs.clone());
            }
        }
    }
    let raw = capture_path_string().await?;
    let inner = between(&raw, BEGIN, END)?;
    let dirs: Vec<PathBuf> = inner
        .split(':')
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect();
    if dirs.is_empty() {
        return None;
    }
    if let Ok(mut guard) = path_cache().lock() {
        *guard = Some((Instant::now(), dirs.clone()));
    }
    Some(dirs)
}

/// Find an executable named `bin` on `dirs`, skipping `exclude_dir` (Yerd's
/// `{data}/bin` shim dir) and rejecting any hit that canonicalises under
/// `data_root` (e.g. a user symlink into `{data}` - that's managed, not external).
/// A hit in a relative `PATH` entry is made absolute against the daemon's
/// working directory, where it was found, so probes that run from another
/// directory still reach it. Symlinks are kept as they are.
#[must_use]
pub fn find_in_path(
    dirs: &[PathBuf],
    bin: &str,
    exclude_dir: &Path,
    data_root: &Path,
) -> Option<PathBuf> {
    let data_canon = std::fs::canonicalize(data_root).unwrap_or_else(|_| data_root.to_path_buf());
    for dir in dirs {
        if dir == exclude_dir {
            continue;
        }
        let cand = dir.join(bin);
        if !is_executable(&cand) {
            continue;
        }
        let canon = std::fs::canonicalize(&cand).unwrap_or_else(|_| cand.clone());
        if canon.starts_with(&data_canon) {
            continue;
        }
        if cand.is_relative() {
            if let Ok(cwd) = std::env::current_dir() {
                return Some(cwd.join(cand));
            }
        }
        return Some(cand);
    }
    None
}

/// The external install path of `tool`, if its primary command is on `dirs` and
/// not Yerd-managed.
#[must_use]
pub fn external_tool(
    dirs: &[PathBuf],
    tool: Tool,
    data_bin: &Path,
    data_root: &Path,
) -> Option<PathBuf> {
    find_in_path(dirs, tool.primary_bin(), data_bin, data_root)
}

/// Whether `p` is a regular file with any execute bit set.
#[cfg(unix)]
pub(crate) fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    p.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
pub(crate) fn is_executable(p: &Path) -> bool {
    p.is_file()
}

/// Substring strictly between the first `begin` and the following `end`.
fn between<'a>(s: &'a str, begin: &str, end: &str) -> Option<&'a str> {
    let start = s.find(begin)? + begin.len();
    let rest = s.get(start..)?;
    let stop = rest.find(end)?;
    rest.get(..stop)
}

// ── shell spawn (Unix) ───────────────────────────────────────────────────────

#[cfg(unix)]
async fn capture_path_string() -> Option<String> {
    let shell = user_shell();
    let args = shell_invocation(&shell);
    capture_until_end(&shell, &args).await
}

/// Run `shell` with `args` and return its stdout up to and including [`END`].
///
/// Reading stops at the marker rather than at EOF: a background process started
/// from an rc file (`ssh-agent`, `gpg-agent`, `emacs --daemon`) inherits stdout
/// and would otherwise hold the pipe open until the timeout.
#[cfg(unix)]
async fn capture_until_end(shell: &str, args: &[String]) -> Option<String> {
    use std::process::Stdio;
    use tokio::io::AsyncReadExt as _;

    let mut cmd = tokio::process::Command::new(shell);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let mut child = cmd.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    let read = async {
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let n = stdout.read(&mut chunk).await.ok()?;
            buf.extend_from_slice(chunk.get(..n)?);
            let text = String::from_utf8_lossy(&buf);
            if n == 0 || text.contains(END) {
                return Some(text.into_owned());
            }
        }
    };
    tokio::time::timeout(std::time::Duration::from_secs(3), read)
        .await
        .ok()
        .flatten()
}

#[cfg(not(unix))]
async fn capture_path_string() -> Option<String> {
    None
}

/// Read the `*_proxy` exports of the user's interactive-login shell.
///
/// Uncached: `crate::network::NetworkRuntime` owns caching and only probes at
/// daemon start, on a settings save, and on a connection test. `None` when the
/// shell could not be run or printed no markers.
#[cfg(unix)]
pub async fn capture_user_proxy_env() -> Option<yerd_core::network::SystemProxy> {
    use yerd_core::network::{from_env_lookup, parse_env_file, PROXY_ENV_NAMES};

    let shell = user_shell();
    let args = proxy_env_invocation(&shell);
    let raw = capture_until_end(&shell, &args).await?;
    let vars = parse_env_file(between(&raw, BEGIN, END)?, &PROXY_ENV_NAMES);
    Some(from_env_lookup(&|k| {
        vars.iter()
            .find(|(name, _)| name == k)
            .map(|(_, v)| v.clone())
    }))
}

/// Non-Unix stub: there is no login shell to probe.
#[cfg(not(unix))]
pub async fn capture_user_proxy_env() -> Option<yerd_core::network::SystemProxy> {
    None
}

/// Shell args printing `KEY=value` for each of the eight
/// [`yerd_core::network::PROXY_ENV_NAMES`] between [`BEGIN`]/[`END`]. The
/// same `printf` script runs under fish (which expands `"$var"` too), so only
/// the flags differ, chosen as in [`shell_invocation`].
#[cfg(unix)]
fn proxy_env_invocation(shell: &str) -> Vec<String> {
    use yerd_platform::pure::shell_profile::{detect_shell, Shell};

    let base = Path::new(shell)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let lines: Vec<String> = yerd_core::network::PROXY_ENV_NAMES
        .iter()
        .map(|name| format!("printf '{name}=%s\\n' \"${name}\""))
        .collect();
    let script = format!("printf '{BEGIN}'; {}; printf '{END}'", lines.join("; "));
    match detect_shell(base) {
        Some(Shell::Fish) => vec!["-il".to_owned(), "-c".to_owned(), script],
        Some(Shell::Zsh | Shell::Bash) => vec!["-ilc".to_owned(), script],
        _ => vec!["-ic".to_owned(), script],
    }
}

/// The user's login shell: `$SHELL` → the passwd entry for this uid (launchd /
/// `systemd --user` often drop `$SHELL`) → a per-OS default.
#[cfg(unix)]
pub(crate) fn user_shell() -> String {
    if let Some(s) = std::env::var_os("SHELL") {
        if !s.is_empty() {
            return s.to_string_lossy().into_owned();
        }
    }
    if let Ok(Some(user)) = nix::unistd::User::from_uid(nix::unistd::getuid()) {
        if !user.shell.as_os_str().is_empty() {
            return user.shell.to_string_lossy().into_owned();
        }
    }
    if cfg!(target_os = "macos") {
        "/bin/zsh".to_owned()
    } else {
        "/bin/bash".to_owned()
    }
}

/// Build the shell args to print the PATH between [`BEGIN`]/[`END`] markers.
/// Interactive (`-i`) is load-bearing: fnm/nvm mutate PATH from `~/.zshrc` /
/// `~/.bashrc`, which a non-interactive login shell never sources. Login (`-l`)
/// additionally picks up profile-installed tools (e.g. Homebrew). `dash` rejects
/// `-l`, so the POSIX fallback is interactive-only.
#[cfg(unix)]
fn shell_invocation(shell: &str) -> Vec<String> {
    use yerd_platform::pure::shell_profile::{detect_shell, Shell};

    let base = Path::new(shell)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let posix_cmd = format!("printf '{BEGIN}%s{END}' \"$PATH\"");
    match detect_shell(base) {
        Some(Shell::Fish) => vec![
            "-il".to_owned(),
            "-c".to_owned(),
            format!("printf '{BEGIN}%s{END}' (string join : $PATH)"),
        ],
        Some(Shell::Zsh | Shell::Bash) => vec!["-ilc".to_owned(), posix_cmd],
        _ => vec!["-ic".to_owned(), posix_cmd],
    }
}

#[cfg(all(test, unix))]
#[allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt as _;

    fn touch_exec(dir: &Path, name: &str) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, b"#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[test]
    fn between_extracts_inner() {
        assert_eq!(
            between("noise__A__/usr/bin__B__tail", "__A__", "__B__"),
            Some("/usr/bin")
        );
        assert_eq!(between("no markers", "__A__", "__B__"), None);
    }

    #[test]
    fn find_in_path_skips_exclude_dir_and_data_root() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let data_bin = data.join("bin");
        let ext = tmp.path().join("opt");
        std::fs::create_dir_all(&data_bin).unwrap();
        std::fs::create_dir_all(&ext).unwrap();

        touch_exec(&data_bin, "composer");
        let real = touch_exec(&ext, "composer");

        let dirs = vec![data_bin.clone(), ext.clone()];
        let found = find_in_path(&dirs, "composer", &data_bin, &data).unwrap();
        assert_eq!(found, real);

        assert!(find_in_path(
            std::slice::from_ref(&data_bin),
            "composer",
            &data_bin,
            &data
        )
        .is_none());
    }

    #[test]
    fn find_in_path_rejects_symlink_into_data() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let data_bin = data.join("bin");
        let userbin = tmp.path().join("userbin");
        std::fs::create_dir_all(&data_bin).unwrap();
        std::fs::create_dir_all(&userbin).unwrap();
        let managed = touch_exec(&data_bin, "node");
        std::os::unix::fs::symlink(&managed, userbin.join("node")).unwrap();

        assert!(find_in_path(&[userbin], "node", &data_bin, &data).is_none());
    }

    #[test]
    fn find_in_path_makes_a_relative_entry_absolute() {
        let tmp = tempfile::tempdir_in(".").unwrap();
        let rel = Path::new(".").join(tmp.path().file_name().unwrap());
        assert!(rel.is_relative());
        touch_exec(&rel, "go");
        let data = tmp.path().join("data");

        let found =
            find_in_path(std::slice::from_ref(&rel), "go", &data.join("bin"), &data).unwrap();
        assert!(found.is_absolute(), "{found:?}");
        assert_eq!(found, std::env::current_dir().unwrap().join(rel.join("go")));
        assert!(is_executable(&found));
    }

    #[test]
    fn between_requires_both_markers_in_order() {
        assert_eq!(between("__A__/usr/bin", "__A__", "__B__"), None);
        assert_eq!(between("__B____A__", "__A__", "__B__"), None);
        assert_eq!(between("__A____B__", "__A__", "__B__"), Some(""));
    }

    #[test]
    fn find_in_path_skips_non_executable_files() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let dir = tmp.path().join("bin");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("composer"), b"#!/bin/sh\n").unwrap();
        assert!(find_in_path(
            std::slice::from_ref(&dir),
            "composer",
            &data.join("bin"),
            &data
        )
        .is_none());
        std::fs::set_permissions(dir.join("composer"), std::fs::Permissions::from_mode(0o755))
            .unwrap();
        assert!(find_in_path(&[dir], "composer", &data.join("bin"), &data).is_some());
    }

    #[test]
    fn external_tool_resolves_primary_bin() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let dir = tmp.path().join("opt");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        let bun = touch_exec(&dir, "bun");
        let found = external_tool(&[dir], Tool::Bun, &data.join("bin"), &data).unwrap();
        assert_eq!(found, bun);
    }

    #[test]
    fn external_tool_resolves_pnpm() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let dir = tmp.path().join("opt");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        let pnpm = touch_exec(&dir, "pnpm");
        let found = external_tool(&[dir], Tool::Pnpm, &data.join("bin"), &data).unwrap();
        assert_eq!(found, pnpm);
    }

    #[test]
    fn external_tool_resolves_tunnel_agents() {
        for (tool, bin) in [(Tool::Ngrok, "ngrok"), (Tool::Zrok, "zrok2")] {
            let tmp = tempfile::tempdir().unwrap();
            let data = tmp.path().join("data");
            let dir = tmp.path().join("opt");
            std::fs::create_dir_all(&data).unwrap();
            std::fs::create_dir_all(&dir).unwrap();
            let want = touch_exec(&dir, bin);
            let found = external_tool(&[dir], tool, &data.join("bin"), &data);
            assert_eq!(found, Some(want), "{tool:?}");
        }
    }

    #[test]
    fn shell_invocation_picks_interactive_login_flags() {
        assert_eq!(shell_invocation("/bin/zsh")[0], "-ilc");
        assert_eq!(shell_invocation("/usr/bin/bash")[0], "-ilc");
        let fish = shell_invocation("/opt/homebrew/bin/fish");
        assert_eq!(fish[0], "-il");
        assert_eq!(fish[1], "-c");
        assert!(fish[2].contains("string join"));
        assert_eq!(shell_invocation("/bin/dash")[0], "-ic");
        let z = shell_invocation("/bin/zsh");
        assert!(z[1].contains(BEGIN) && z[1].contains(END));
    }

    #[test]
    fn user_shell_prefers_shell_env() {
        static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        let _guard = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();
        let prev = std::env::var_os("SHELL");
        std::env::set_var("SHELL", "/custom/myshell");
        assert_eq!(user_shell(), "/custom/myshell");
        match prev {
            Some(v) => std::env::set_var("SHELL", v),
            None => std::env::remove_var("SHELL"),
        }
    }

    #[test]
    fn proxy_env_invocation_flags_per_shell() {
        for (shell, flags) in [
            ("/bin/zsh", vec!["-ilc"]),
            ("/usr/bin/bash", vec!["-ilc"]),
            ("/opt/homebrew/bin/fish", vec!["-il", "-c"]),
            ("/bin/dash", vec!["-ic"]),
        ] {
            let args = proxy_env_invocation(shell);
            assert_eq!(args.len(), flags.len() + 1, "{shell}");
            for (got, want) in args.iter().zip(&flags) {
                assert_eq!(got, want, "{shell}");
            }
            let script = args.last().unwrap();
            assert!(script.contains(BEGIN) && script.contains(END), "{shell}");
            for name in yerd_core::network::PROXY_ENV_NAMES {
                assert!(script.contains(&format!("\"${name}\"")), "{shell} {name}");
            }
            assert!(!script.contains("NODE_USE_ENV_PROXY"));
        }
    }

    #[tokio::test]
    async fn proxy_env_script_prints_parseable_lines() {
        let args = proxy_env_invocation("/bin/dash");
        let script = format!(
            "http_proxy=http://p:1 NO_PROXY=corp.com; export http_proxy NO_PROXY; {}",
            args.last().unwrap()
        );
        let out = capture_until_end("/bin/sh", &sh(&script)).await.unwrap();
        let inner = between(&out, BEGIN, END).unwrap();
        let vars = yerd_core::network::parse_env_file(inner, &yerd_core::network::PROXY_ENV_NAMES);
        assert!(vars.contains(&("http_proxy".to_owned(), "http://p:1".to_owned())));
        assert!(vars.contains(&("NO_PROXY".to_owned(), "corp.com".to_owned())));
        assert!(vars.contains(&("https_proxy".to_owned(), String::new())));
    }

    fn sh(script: &str) -> Vec<String> {
        vec!["-c".to_owned(), script.to_owned()]
    }

    #[tokio::test]
    async fn capture_stops_at_end_marker_despite_a_background_stdout_holder() {
        let script = format!("sleep 10 & printf '{BEGIN}/x{END}'");
        let started = Instant::now();
        let out = capture_until_end("/bin/sh", &sh(&script)).await.unwrap();
        assert_eq!(between(&out, BEGIN, END), Some("/x"));
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[tokio::test]
    async fn capture_without_marker_returns_output_at_eof() {
        let out = capture_until_end("/bin/sh", &sh("printf hi")).await;
        assert_eq!(out.as_deref(), Some("hi"));
    }

    #[tokio::test]
    async fn capture_of_a_missing_shell_is_none() {
        assert_eq!(
            capture_until_end("/nonexistent/sh", &sh("true")).await,
            None
        );
    }
}
