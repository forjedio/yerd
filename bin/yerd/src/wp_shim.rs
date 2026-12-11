//! `wp` multi-call shim.
//!
//! `{data}/bin/wp` is a symlink to *this* `yerd` binary. When invoked under
//! that name (detected from `argv[0]` before clap), yerd execs WP-CLI's
//! filesystem entry point - `php …/tools/wp-cli/vendor/wp-cli/wp-cli/php/
//! boot-fs.php <args…>` - rather than upstream's `bin/wp` shell wrapper, which
//! exists only to locate a `php` on `PATH`; we already know which PHP to use.
//!
//! PHP runs from the caller's current directory with the absolute
//! `boot-fs.php` path, so relative path arguments, `WordPress` install
//! discovery and `wp-cli.yml` lookup all resolve from where `wp` was typed.
//!
//! WP-CLI releases before 3.0 splice `$GLOBALS['argv'][0]` unescaped into
//! the shell strings of their re-invocations (`WP_CLI::launch_self()`,
//! `runcommand` with `launch`, alias groups), and on macOS the absolute script
//! path always contains a space (`~/Library/Application Support/...`). When
//! the installed `class-wp-cli.php` still does that and the path needs shell
//! quoting, the shim passes
//! `-d auto_prepend_file={data}/wp-cli-shim/escape-argv0.php`, a prepend that
//! rewrites `argv[0]` into the escaped script path preceded by that same
//! `-d` flag. WP-CLI starts those children with an empty environment, so the
//! flag has to travel on the command line: each child runs the prepend again
//! and the fix holds at any nesting depth. A user's own `auto_prepend_file`
//! is overridden for those `wp` runs only; WP-CLI's `--require` covers that
//! use. WP-CLI 3.0 and later escape the path themselves and get no prepend.
//!
//! If the invocation's current directory is inside a registered site, `wp`
//! runs under *that site's* pinned PHP version, scoped to the site's served
//! root (`document_root` joined with `web_subpath`) via `--path=`, so `wp
//! option get siteurl` and friends behave the way the site itself is served.
//! The resolution itself lives in [`crate::site_scope`], shared with `yerd
//! exec` / `yerd which`; see that module for the fallback and failure rules.
//! Unix-only.

use std::ffi::OsString;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use yerd_platform::{ActivePaths, Paths, PlatformDirs};

use yerd_i18n::tr;

use crate::shim::{cli_phprc, fail, lang, resolve_default_php};
use crate::site_scope::{site_scope, ScopeResolution};

/// Silences PHP-engine `E_DEPRECATED` notices from WP-CLI's own bundled
/// Composer dependencies (`react/promise`, `wp-cli/php-cli-tools`), which
/// aren't kept current with newer PHP releases and otherwise flood every
/// invocation with "Deprecated: ..." noise unrelated to whether the command
/// actually succeeded. Kept in sync with the identical constant in
/// `bin/yerdd/src/tools/wp_cli.rs` (this is a different binary - `bin/yerd`
/// can't depend on `bin/yerdd` - so it can't just import that one).
const QUIET_DEPRECATIONS: [&str; 2] = ["-d", "error_reporting=E_ALL & ~E_DEPRECATED"];

/// [`QUIET_DEPRECATIONS`] only reaches the `wp` process we spawn directly - it
/// doesn't reach a PHP process WP-CLI spawns *internally* via
/// `WP_CLI::launch_self()` (used by several subcommands, `rewrite structure`
/// among them, to re-invoke themselves), since that re-invocation builds its
/// own bare `php <script>` command line with none of our flags. This writes a
/// tiny drop-in ini applying the same suppression, in a directory added to
/// `PHP_INI_SCAN_DIR` (see [`quiet_deprecations_scan_dir_env`]) - unlike a CLI
/// flag, an env var is inherited by any child process, so it still applies
/// after a `launch_self()` re-exec.
///
/// It also pins `display_errors = stderr`: this shim now sets `PHPRC` to the
/// generated CLI ini (so `memory_limit` etc. apply), and that ini carries the
/// user's `display_errors`, defaulting to `On` - which would route PHP warnings
/// to *stdout* and corrupt `wp ... --format=json` output. Scanned after the
/// main ini, this drop-in wins and forces errors back to stderr. Idempotent
/// (safe to call on every invocation). Kept in sync with the identical function
/// in `bin/yerdd/src/tools/wp_cli.rs` - see [`QUIET_DEPRECATIONS`]'s doc comment
/// for why this is duplicated rather than shared.
fn ensure_quiet_deprecations_scan_dir(dirs: &PlatformDirs) -> std::io::Result<PathBuf> {
    let dir = dirs.data.join("wp-cli-quiet.d");
    std::fs::create_dir_all(&dir)?;
    std::fs::write(
        dir.join("quiet-deprecations.ini"),
        "error_reporting = E_ALL & ~E_DEPRECATED\ndisplay_errors = stderr\n",
    )?;
    Ok(dir)
}

/// The `PHP_INI_SCAN_DIR` value for [`ensure_quiet_deprecations_scan_dir`]'s
/// directory - prefixed with the Unix path-list separator (`:`) so PHP scans
/// its compiled-in default ini directory first, then this one, rather than
/// replacing the default scan directory outright.
fn quiet_deprecations_scan_dir_env(dir: &Path) -> String {
    format!(":{}", dir.display())
}

/// PHP prepend that rewrites `argv[0]` into
/// `-d 'auto_prepend_file=<this file>' '<script>'`, so WP-CLI's unescaped
/// re-invocation shell strings stay valid and carry the prepend onward. It
/// single-quotes byte for byte rather than calling `escapeshellarg`, which
/// drops non-ASCII bytes under PHP's default C locale. See the module docs.
const ARGV0_ESCAPE_PREPEND: &str = r#"<?php
if (PHP_SAPI === 'cli' && isset($GLOBALS['argv'][0])) {
    $GLOBALS['argv'][0] = "-d 'auto_prepend_file=" . str_replace("'", "'\''", __FILE__) . "' '" . str_replace("'", "'\''", $GLOBALS['argv'][0]) . "'";
}
"#;

/// Writes `contents` to `path` unless it already holds exactly that, via a
/// temp file in the same directory and a rename so a concurrent `wp` never
/// reads a truncated file.
fn write_if_changed(path: &Path, contents: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|current| current == contents) {
        return Ok(());
    }
    let mut tmp_name = path.as_os_str().to_owned();
    tmp_name.push(format!(".tmp-{}", std::process::id()));
    let tmp = PathBuf::from(tmp_name);
    let result = std::fs::write(&tmp, contents).and_then(|()| std::fs::rename(&tmp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// Ensures `{data}/wp-cli-shim/escape-argv0.php` holds
/// [`ARGV0_ESCAPE_PREPEND`] and returns its path. The caller only passes the
/// prepend to PHP on success, since a missing `auto_prepend_file` target
/// breaks every script run.
fn ensure_argv_escape_prepend(dirs: &PlatformDirs) -> std::io::Result<PathBuf> {
    let dir = dirs.data.join("wp-cli-shim");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("escape-argv0.php");
    write_if_changed(&path, ARGV0_ESCAPE_PREPEND)?;
    Ok(path)
}

/// The line WP-CLI releases before 3.0 use to take `argv[0]` into their
/// re-invocation shell strings without escaping it. 3.0 and later wrap it in
/// `escapeshellarg` themselves, where the prepend would double-quote it.
const UNESCAPED_ARGV0_SPLICE: &str = "$script_path = $GLOBALS['argv'][0];";

/// Whether `class_wp_cli` (the installed `php/class-wp-cli.php` source)
/// still splices `argv[0]` unescaped, so it needs [`ARGV0_ESCAPE_PREPEND`]. Pure.
fn splices_argv0_unescaped(class_wp_cli: &str) -> bool {
    class_wp_cli.contains(UNESCAPED_ARGV0_SPLICE)
}

/// Whether `path` holds an ASCII character that a POSIX shell would split or
/// interpret, so it can't be spliced into a command line unquoted. Non-ASCII
/// bytes pass through a shell untouched and count as safe. Pure.
fn needs_shell_quoting(path: &Path) -> bool {
    path.as_os_str()
        .as_encoded_bytes()
        .iter()
        .any(|b| b.is_ascii() && !(b.is_ascii_alphanumeric() || b"/._-+,:@%=".contains(b)))
}

/// Whether `path` can go into a `-d auto_prepend_file=` value unquoted. PHP
/// parses that value as INI, where characters such as `"`, `$`, `;` and the
/// bitwise operators change its meaning, so only plain path characters,
/// spaces, `'` and non-ASCII bytes qualify. Pure.
fn ini_safe_path(path: &Path) -> bool {
    path.as_os_str()
        .as_encoded_bytes()
        .iter()
        .all(|b| !b.is_ascii() || b.is_ascii_alphanumeric() || b" /._-+,:@%='".contains(b))
}

/// Writes the prepend and returns its canonical path, which is what PHP
/// reports as `__FILE__` and so what nested runs pass on. Fails if that path
/// isn't [`ini_safe_path`].
fn usable_argv_escape_prepend(dirs: &PlatformDirs) -> std::io::Result<PathBuf> {
    let path = std::fs::canonicalize(ensure_argv_escape_prepend(dirs)?)?;
    if ini_safe_path(&path) {
        Ok(path)
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("{} can't be passed to PHP as an ini value", path.display()),
        ))
    }
}

/// The `auto_prepend_file` to pass, if any: only when the installed WP-CLI
/// splices `argv[0]` unescaped and `boot_fs` needs shell quoting. A failure
/// prints a warning and returns `None`, so `wp` still runs.
fn argv_escape_prepend(dirs: &PlatformDirs, boot_fs: &Path) -> Option<PathBuf> {
    let class_wp_cli = std::fs::read_to_string(boot_fs.parent()?.join("class-wp-cli.php")).ok()?;
    if !splices_argv0_unescaped(&class_wp_cli) || !needs_shell_quoting(boot_fs) {
        return None;
    }
    match usable_argv_escape_prepend(dirs) {
        Ok(path) => Some(path),
        Err(e) => {
            eprintln!(
                "yerd: {}",
                tr!(
                    lang(),
                    "cli-shims-wp-prepend-unavailable",
                    error = e.to_string()
                )
            );
            None
        }
    }
}

/// Builds the PHP command running WP-CLI: [`QUIET_DEPRECATIONS`], the
/// optional `auto_prepend_file` flag, the absolute `boot_fs`, the user's
/// arguments, then `--path=<served_root>` for a scoped site. Leaves the
/// working directory as the caller's. Pure.
fn wp_command(
    php_bin: &Path,
    prepend: Option<&Path>,
    boot_fs: &Path,
    user_args: impl IntoIterator<Item = OsString>,
    served_root: Option<&Path>,
) -> Command {
    let mut cmd = Command::new(php_bin);
    cmd.args(QUIET_DEPRECATIONS);
    if let Some(prepend) = prepend {
        let mut directive = OsString::from("auto_prepend_file=");
        directive.push(prepend);
        cmd.arg("-d").arg(directive);
    }
    cmd.arg(boot_fs).args(user_args);
    if let Some(served_root) = served_root {
        cmd.arg(format!("--path={}", served_root.display()));
    }
    cmd
}

/// If `argv[0]` is `wp`, exec WP-CLI and return its exit code (on success
/// `exec` replaces the process and never returns); otherwise `None`, so
/// `main` falls through to the next shim / CLI.
#[must_use]
pub fn dispatch() -> Option<ExitCode> {
    let arg0 = std::env::args_os().next()?;
    let name = Path::new(&arg0).file_name()?.to_str()?;
    if name != "wp" {
        return None;
    }
    Some(run())
}

fn run() -> ExitCode {
    let dirs = match ActivePaths::new().resolve() {
        Ok(d) => d,
        Err(e) => {
            return fail(tr!(
                lang(),
                "cli-shims-dirs-unresolved",
                error = e.to_string()
            ))
        }
    };
    let cwd = std::env::current_dir()
        .ok()
        .and_then(|cwd| std::fs::canonicalize(cwd).ok());

    let resolution = match &cwd {
        Some(cwd) => site_scope(&dirs, cwd),
        None => ScopeResolution::NoScope {
            daemon_unavailable: false,
        },
    };
    let scoped = match resolution {
        // A site whose served root is missing from disk can't be scoped: a
        // `--path=` aimed at the project root would point WP-CLI somewhere
        // WordPress isn't served from, so fall back exactly as an unmatched
        // cwd does. (Such a site is still *matched*, unlike before, so an
        // uninstalled pinned version now errors below rather than silently
        // falling back - the loud failure the pin is there to produce.)
        ScopeResolution::Scoped(s) => s.served_root.is_some().then_some(s),
        ScopeResolution::MatchedPhpMissing { php_version } => {
            return fail(tr!(
                lang(),
                "cli-shims-exec-pinned-php-missing",
                version = php_version.to_string()
            ));
        }
        // Deliberately silent on an unanswered lookup, unlike `yerd exec`:
        // scoping is a convenience here (WP-CLI still runs, just unscoped),
        // `wp` is invoked far more often, and a stray line would corrupt
        // `wp ... --format=json` for anything parsing it.
        ScopeResolution::NoScope { .. } => None,
    };
    let (php_bin, minor, scope) = match scoped {
        Some(s) => (s.php_bin.clone(), s.php_minor.clone(), Some(s)),
        None => match resolve_default_php(&dirs) {
            Some((php, minor)) => (php, minor, None),
            None => return fail(crate::shim::no_default_php_message(&dirs)),
        },
    };

    let boot_fs = dirs
        .data
        .join("tools")
        .join("wp-cli")
        .join("vendor")
        .join("wp-cli")
        .join("wp-cli")
        .join("php")
        .join("boot-fs.php");
    if !boot_fs.is_file() {
        return fail(tr!(lang(), "cli-shims-wp-cli-missing"));
    }
    let prepend = argv_escape_prepend(&dirs, &boot_fs);
    let mut cmd = wp_command(
        &php_bin,
        prepend.as_deref(),
        &boot_fs,
        std::env::args_os().skip(1),
        scope.as_ref().and_then(|s| s.served_root.as_deref()),
    );
    if let Ok(dir) = ensure_quiet_deprecations_scan_dir(&dirs) {
        cmd.env("PHP_INI_SCAN_DIR", quiet_deprecations_scan_dir_env(&dir));
    }
    if let Some(phprc) = cli_phprc(&dirs, &minor) {
        cmd.env("PHPRC", phprc);
    }
    crate::shim::apply_network_env(&mut cmd, &dirs);

    let err = cmd.exec();
    if err.kind() == std::io::ErrorKind::NotFound {
        return fail(tr!(
            lang(),
            "cli-shims-php-binary-missing",
            path = php_bin.display().to_string(),
            error = err.to_string()
        ));
    }
    fail(tr!(
        lang(),
        "cli-shims-exec-failed",
        path = php_bin.display().to_string(),
        error = err.to_string()
    ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use yerd_platform::PlatformDirs;

    #[test]
    fn quiet_deprecations_scan_dir_env_prefixes_the_default_scan_separator() {
        let dir = Path::new("/data/wp-cli-quiet.d");
        assert_eq!(
            quiet_deprecations_scan_dir_env(dir),
            ":/data/wp-cli-quiet.d"
        );
    }

    #[test]
    fn ensure_quiet_deprecations_scan_dir_writes_a_suppressing_ini() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = PlatformDirs {
            config: tmp.path().join("c"),
            data: tmp.path().join("d"),
            state: tmp.path().join("s"),
            cache: tmp.path().join("ca"),
            runtime: tmp.path().join("r"),
        };
        let dir = ensure_quiet_deprecations_scan_dir(&dirs).unwrap();
        let ini = std::fs::read_to_string(dir.join("quiet-deprecations.ini")).unwrap();
        assert!(ini.contains("error_reporting"));
        assert!(ini.contains("~E_DEPRECATED"));
        assert!(ini.contains("display_errors = stderr"));
        assert!(ensure_quiet_deprecations_scan_dir(&dirs).is_ok());
    }

    fn temp_dirs(root: &Path) -> PlatformDirs {
        PlatformDirs {
            config: root.join("c"),
            data: root.join("d"),
            state: root.join("s"),
            cache: root.join("ca"),
            runtime: root.join("r"),
        }
    }

    #[test]
    fn wp_command_runs_absolute_boot_fs_from_caller_cwd() {
        let php = Path::new("/opt/php/bin/php");
        let prepend =
            Path::new("/Users/x/Library/Application Support/Yerd/wp-cli-shim/escape-argv0.php");
        let boot_fs = Path::new("/Users/x/Library/Application Support/Yerd/boot-fs.php");
        let served = Path::new("/srv/site/public");
        let cases: [(Option<&Path>, Option<&Path>, Vec<&str>); 4] = [
            (
                None,
                None,
                vec![
                    "-d",
                    "error_reporting=E_ALL & ~E_DEPRECATED",
                    "/Users/x/Library/Application Support/Yerd/boot-fs.php",
                    "i18n",
                    "make-pot",
                ],
            ),
            (
                Some(prepend),
                None,
                vec![
                    "-d",
                    "error_reporting=E_ALL & ~E_DEPRECATED",
                    "-d",
                    "auto_prepend_file=/Users/x/Library/Application Support/Yerd/wp-cli-shim/escape-argv0.php",
                    "/Users/x/Library/Application Support/Yerd/boot-fs.php",
                    "i18n",
                    "make-pot",
                ],
            ),
            (
                None,
                Some(served),
                vec![
                    "-d",
                    "error_reporting=E_ALL & ~E_DEPRECATED",
                    "/Users/x/Library/Application Support/Yerd/boot-fs.php",
                    "i18n",
                    "make-pot",
                    "--path=/srv/site/public",
                ],
            ),
            (
                Some(prepend),
                Some(served),
                vec![
                    "-d",
                    "error_reporting=E_ALL & ~E_DEPRECATED",
                    "-d",
                    "auto_prepend_file=/Users/x/Library/Application Support/Yerd/wp-cli-shim/escape-argv0.php",
                    "/Users/x/Library/Application Support/Yerd/boot-fs.php",
                    "i18n",
                    "make-pot",
                    "--path=/srv/site/public",
                ],
            ),
        ];
        for (prepend, served_root, expected) in cases {
            let user_args = [OsString::from("i18n"), OsString::from("make-pot")];
            let cmd = wp_command(php, prepend, boot_fs, user_args, served_root);
            assert_eq!(cmd.get_program(), php.as_os_str());
            assert!(cmd.get_current_dir().is_none());
            let args: Vec<&std::ffi::OsStr> = cmd.get_args().collect();
            assert_eq!(
                args, expected,
                "prepend={prepend:?} served_root={served_root:?}"
            );
        }
    }

    #[test]
    fn splices_argv0_unescaped_detects_pre_3_wp_cli_only() {
        let cases = [
            ("\t\t$script_path = $GLOBALS['argv'][0];\n", true),
            ("\t\t$script_path = escapeshellarg( $argv[0] );\n", false),
            ("", false),
        ];
        for (source, expected) in cases {
            assert_eq!(splices_argv0_unescaped(source), expected, "{source:?}");
        }
    }

    #[test]
    fn ini_safe_path_rejects_ini_special_characters() {
        let cases = [
            (
                "/Users/x/Library/Application Support/io.yerd.Yerd/wp-cli-shim/escape-argv0.php",
                true,
            ),
            ("/home/o'brien/caf\u{e9}/escape-argv0.php", true),
            ("/home/x/a\"b/escape-argv0.php", false),
            ("/home/x/${HOME}/escape-argv0.php", false),
            ("/home/x/a;b/escape-argv0.php", false),
            ("/home/x/a(b)/escape-argv0.php", false),
            ("/home/x/a\\b/escape-argv0.php", false),
        ];
        for (path, expected) in cases {
            assert_eq!(ini_safe_path(Path::new(path)), expected, "{path}");
        }
    }

    #[test]
    fn needs_shell_quoting_flags_shell_special_characters() {
        let cases = [
            (
                "/Users/x/Library/Application Support/io.yerd.Yerd/boot-fs.php",
                true,
            ),
            ("/home/x/.local/share/yerd/boot-fs.php", false),
            ("/opt/a-b_c+d,e:f@g%h=i/boot-fs.php", false),
            ("/home/o'brien/boot-fs.php", true),
            ("/home/x/$HOME/boot-fs.php", true),
            ("/home/caf\u{e9}/boot-fs.php", false),
            ("/home/caf\u{e9} x/boot-fs.php", true),
        ];
        for (path, expected) in cases {
            assert_eq!(needs_shell_quoting(Path::new(path)), expected, "{path}");
        }
    }

    #[test]
    fn ensure_argv_escape_prepend_writes_the_prepend() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = temp_dirs(tmp.path());
        let path = ensure_argv_escape_prepend(&dirs).unwrap();
        assert_eq!(path, dirs.data.join("wp-cli-shim").join("escape-argv0.php"));
        let php = std::fs::read_to_string(&path).unwrap();
        assert_eq!(php, ARGV0_ESCAPE_PREPEND);
        for needle in ["auto_prepend_file=", "__FILE__", "str_replace", "PHP_SAPI"] {
            assert!(php.contains(needle), "missing {needle}");
        }
        assert_eq!(ensure_argv_escape_prepend(&dirs).unwrap(), path);
    }

    #[test]
    fn ensure_argv_escape_prepend_replaces_a_stale_file_without_leftovers() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = temp_dirs(tmp.path());
        let dir = dirs.data.join("wp-cli-shim");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("escape-argv0.php"), "<?php // stale\n").unwrap();
        let path = ensure_argv_escape_prepend(&dirs).unwrap();
        assert_eq!(std::fs::read_to_string(path).unwrap(), ARGV0_ESCAPE_PREPEND);
        let names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["escape-argv0.php".to_owned()]);
    }

    #[test]
    fn dispatch_ignores_non_wp_argv0() {
        assert_eq!(Path::new("/x/wp").file_name().unwrap(), "wp");
        assert_ne!(Path::new("/x/wpcli").file_name().unwrap(), "wp");
    }
}
