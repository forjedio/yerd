//! pcov "cover" CLI shims (`phpcover`, `php<major>.<minor>cover`).
//!
//! These names are symlinks in `{data}/bin` pointing at *this* `yerd` binary.
//! When `yerd` is invoked under such a name (detected from `argv[0]` before clap),
//! it resolves the matching PHP CLI binary plus that version's `pcov.so`, points
//! `PHPRC` at a pcov-augmented copy of Yerd's CLI ini, and `exec`s PHP with
//! coverage enabled - leaving the clean `php`/`php<ver>` shims untouched.
//! `PHPRC` (rather than `-d` flags) is what it is: those flags are process-local,
//! but this env var is inherited by a child PHP the exec'd one spawns through its
//! absolute interpreter path (`PHP_BINARY`, what `artisan test`'s child
//! PHPUnit/Pest/paratest run does), so coverage stays enabled across that hop. A
//! child that instead resolves `php` from `PATH` re-enters Yerd's plain CLI shim,
//! which sets its own `PHPRC`; for that hop these shims also export
//! `YERD_COVER=1`, which the plain shim honours by deriving the cover ini for the
//! version *it* resolves. Unix-only: cover shims are never created on other
//! platforms.

use std::ffi::OsString;
use std::io::Write as _;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use yerd_core::{php_settings, PhpVersion};
use yerd_platform::{ActivePaths, Paths, PlatformDirs};

use yerd_i18n::tr;

use crate::shim::{cli_binary, fail, lang, resolve_default_php};

/// Which PHP a cover alias targets.
enum CoverSpec {
    /// `phpcover` - the default version (resolved at run time).
    Default,
    /// `php<major>.<minor>cover` - an explicit version.
    Version(u8, u8),
}

/// If `argv[0]` is a cover-alias name, run that PHP with pcov enabled and return
/// its exit code (on success `exec` replaces the process and never returns);
/// otherwise `None`, so `main` falls through to the normal CLI.
#[must_use]
pub fn dispatch() -> Option<ExitCode> {
    let arg0 = std::env::args_os().next()?;
    let name = Path::new(&arg0).file_name()?.to_str()?;
    let spec = parse_cover_name(name)?;
    let forward: Vec<OsString> = std::env::args_os().skip(1).collect();
    Some(run(&spec, &forward))
}

/// Front door for `yerd coverage <args…>`: run the default PHP version with pcov
/// enabled, forwarding `args` to PHP (same effect as the `phpcover` shim). On
/// success `exec` replaces the process and never returns.
#[must_use]
pub fn run_coverage(args: &[OsString]) -> ExitCode {
    run(&CoverSpec::Default, args)
}

/// Parse a cover-alias basename. Matches `phpcover` and `php<MAJOR>.<MINOR>cover`
/// exactly; returns `None` for `php`, `php<ver>`, and anything else (so a normal
/// `yerd` invocation, or a clean versioned shim, is never intercepted).
fn parse_cover_name(name: &str) -> Option<CoverSpec> {
    let rest = name.strip_prefix("php")?;
    let rest = rest.strip_suffix("cover")?;
    if rest.is_empty() {
        return Some(CoverSpec::Default);
    }
    let (maj, min) = rest.split_once('.')?;
    if maj.is_empty() || min.is_empty() {
        return None;
    }
    let major: u8 = maj.parse().ok()?;
    let minor: u8 = min.parse().ok()?;
    Some(CoverSpec::Version(major, minor))
}

fn run(spec: &CoverSpec, forward: &[OsString]) -> ExitCode {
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
    let (php_bin, minor) = match resolve_target(&dirs, spec) {
        Ok(t) => t,
        Err(msg) => return fail(msg),
    };
    let cover_ini_path = match prepare_cover_ini(&dirs, &minor) {
        Ok(p) => p,
        Err(msg) => return fail(msg),
    };

    let mut cmd = Command::new(&php_bin);
    cmd.env("PHPRC", &cover_ini_path)
        .env("YERD_COVER", "1")
        .args(forward);
    crate::shim::apply_network_env(&mut cmd, &dirs);
    let err = cmd.exec();
    if err.kind() == std::io::ErrorKind::NotFound {
        return fail(tr!(
            lang(),
            "cli-shims-php-binary-missing-version",
            path = php_bin.display().to_string(),
            error = err.to_string(),
            version = minor
        ));
    }
    fail(tr!(
        lang(),
        "cli-shims-exec-failed",
        path = php_bin.display().to_string(),
        error = err.to_string()
    ))
}

/// Derive the pcov-enabled ini for `minor` and return its path
/// (`{data}/php-ext/php-<minor>/cover.ini`), writing it atomically.
///
/// Shared by the cover shims, which treat an `Err` as fatal, and by the plain
/// CLI shim under `YERD_COVER=1`, which treats it as a reason to run without
/// coverage. Every failure - no `pcov.so` for that version, an unreadable base
/// ini, a path that can't be rendered as an ini value, or a failed write -
/// returns `Err(message)` rather than exiting. A legacy minor gets its own
/// wording, since pcov is never built for < 8.2 and no amount of waiting for the
/// background fetch will produce one.
pub(crate) fn prepare_cover_ini(dirs: &PlatformDirs, minor: &str) -> Result<PathBuf, String> {
    let ext_dir = dirs.data.join("php-ext").join(format!("php-{minor}"));
    let pcov = ext_dir.join("pcov.so");
    if !pcov.is_file() {
        return Err(if crate::shim::minor_is_legacy(minor) {
            tr!(lang(), "cli-shims-cover-pcov-legacy", version = minor)
        } else {
            tr!(lang(), "cli-shims-cover-pcov-missing", version = minor)
        });
    }

    let base = match crate::shim::cli_phprc(dirs, minor) {
        Some(ini) => match std::fs::read_to_string(&ini) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => {
                return Err(tr!(
                    lang(),
                    "cli-shims-cover-read-cli-ini-failed",
                    error = e.to_string()
                ))
            }
        },
        None => String::new(),
    };
    let Some(cover_ini) = php_settings::render_cover_ini(&base, &pcov) else {
        return Err(tr!(
            lang(),
            "cli-shims-cover-unsafe-ini-path",
            path = pcov.display().to_string()
        ));
    };
    let cover_ini_path = ext_dir.join("cover.ini");
    if let Err(e) = atomic_write(&cover_ini_path, cover_ini.as_bytes()) {
        return Err(tr!(
            lang(),
            "cli-shims-write-failed",
            path = cover_ini_path.display().to_string(),
            error = e.to_string()
        ));
    }
    Ok(cover_ini_path)
}

/// Write `bytes` to `path` atomically (tempfile in the same directory +
/// rename). `bin/yerd` doesn't otherwise depend on `yerd-php` (the FPM/
/// site-pool crate), so this ~15-line helper is duplicated here rather than
/// pulling in that whole crate for it - the same trade `yerd-php`'s own
/// `io::atomic_write` already made against `yerd-config`'s equivalent. Also
/// used by the debug shims.
pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let parent = path.parent().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "path has no parent")
    })?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(bytes)?;
    tmp.flush()?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

/// Resolve `(php_binary, "major.minor")` for the spec.
fn resolve_target(dirs: &PlatformDirs, spec: &CoverSpec) -> Result<(PathBuf, String), String> {
    match spec {
        CoverSpec::Version(maj, min) => {
            if PhpVersion::new(*maj, *min).is_legacy() {
                return Err(tr!(
                    lang(),
                    "cli-shims-cover-legacy",
                    version = format!("{maj}.{min}")
                ));
            }
            let minor = format!("{maj}.{min}");
            let php = cli_binary(dirs, &minor);
            if php.is_file() {
                Ok((php, minor))
            } else {
                Err(tr!(lang(), "cli-shims-php-not-installed", version = minor))
            }
        }
        CoverSpec::Default => {
            resolve_default_php(dirs).ok_or_else(|| crate::shim::no_default_php_message(dirs))
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn parses_default_and_versioned_cover_names() {
        assert!(matches!(
            parse_cover_name("phpcover"),
            Some(CoverSpec::Default)
        ));
        assert!(matches!(
            parse_cover_name("php8.4cover"),
            Some(CoverSpec::Version(8, 4))
        ));
    }

    #[test]
    fn ignores_non_cover_names() {
        assert!(parse_cover_name("php").is_none());
        assert!(parse_cover_name("php8.4").is_none());
        assert!(parse_cover_name("phpunit").is_none());
        assert!(parse_cover_name("php8.cover").is_none());
        assert!(parse_cover_name("phpx.4cover").is_none());
    }

    fn dirs_at(tmp: &Path) -> PlatformDirs {
        PlatformDirs {
            config: tmp.join("c"),
            data: tmp.join("d"),
            state: tmp.join("s"),
            cache: tmp.join("ca"),
            runtime: tmp.join("r"),
        }
    }

    /// The plain CLI shim reaches [`prepare_cover_ini`] without a legacy gate in
    /// front of it, so the missing-pcov message has to tell a legacy minor the
    /// truth rather than sending the user off to wait for a fetch that will
    /// never produce a build.
    #[test]
    fn missing_pcov_message_distinguishes_legacy_from_not_yet_fetched() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_at(tmp.path());

        let legacy = prepare_cover_ini(&dirs, "8.1").unwrap_err();
        assert!(legacy.contains("legacy"), "got {legacy}");
        assert!(
            !legacy.contains("background fetch"),
            "legacy must not promise a fetch, got {legacy}"
        );

        let supported = prepare_cover_ini(&dirs, "8.4").unwrap_err();
        assert!(supported.contains("background fetch"), "got {supported}");
    }

    #[test]
    fn resolve_target_rejects_legacy_before_checking_install() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_at(tmp.path());
        // No 7.4 installed, yet the legacy gate fires first with a pcov message,
        // not "not installed".
        match resolve_target(&dirs, &CoverSpec::Version(7, 4)) {
            Err(msg) => {
                assert!(msg.contains("pcov"), "got {msg}");
                assert!(msg.contains("legacy"), "got {msg}");
            }
            Ok(_) => panic!("expected legacy rejection"),
        }
    }
}
