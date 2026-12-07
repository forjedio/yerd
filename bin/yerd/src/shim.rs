//! Shared helpers for the multi-call shims (`phpcover`/`php<ver>cover` and
//! `composer`). When the `yerd` binary is invoked under one of those symlinked
//! names, it resolves the right managed PHP and `exec`s it; these helpers do the
//! version resolution against `{data}/php` and the `php` default shim.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use yerd_core::{Language, PhpVersion};
use yerd_platform::PlatformDirs;

/// The language a shim's messages render in. Shims dispatch before `main`
/// resolves the CLI language, so this resolves it lazily on first use, which
/// keeps a shim's happy path from ever reading `yerd.toml`. Unit tests skip the
/// disk read so they stay English.
pub(crate) fn lang() -> Language {
    if cfg!(not(test)) {
        crate::i18n::ensure_init();
    }
    crate::i18n::lang()
}

/// Whether a `"major.minor"` minor string names a legacy version (< 8.2). A
/// minor that doesn't parse is treated as non-legacy (it will fail elsewhere).
pub(crate) fn minor_is_legacy(minor: &str) -> bool {
    minor.parse::<PhpVersion>().is_ok_and(PhpVersion::is_legacy)
}

/// `{data}/php/php-<minor>/bin/php`.
#[must_use]
pub(crate) fn cli_binary(dirs: &PlatformDirs, minor: &str) -> PathBuf {
    dirs.data
        .join("php")
        .join(format!("php-{minor}"))
        .join("bin")
        .join("php")
}

/// The default PHP `(binary, "major.minor")` via the `php` shim's target, if the
/// shim is present and the derived binary exists.
///
/// Only meaningful when `php` is a *direct symlink* to a version's binary (the
/// pre-wrapper layout). Once `php` is a Yerd multi-call wrapper, the target has
/// no `php-<ver>` component and this returns `None`, so [`resolve_default_php`]
/// falls through to the config default.
#[must_use]
pub(crate) fn default_from_shim(dirs: &PlatformDirs) -> Option<(PathBuf, String)> {
    let target = std::fs::read_link(dirs.data.join("bin").join("php")).ok()?;
    let minor = minor_from_php_path(&target)?;
    if minor_is_legacy(&minor) {
        return None;
    }
    let php = cli_binary(dirs, &minor);
    php.is_file().then_some((php, minor))
}

/// The default PHP `(binary, "major.minor")` from the persisted config
/// (`{config}/yerd.toml`), if it parses and that version's CLI binary exists.
///
/// Every error (missing/corrupt/locked config, uninstalled default) is swallowed
/// to `None` so a `php` launch never fails on config trouble - the caller falls
/// back to the highest installed version.
#[must_use]
pub(crate) fn default_from_config(dirs: &PlatformDirs) -> Option<(PathBuf, String)> {
    let cfg = yerd_config::Config::load(&dirs.config.join("yerd.toml")).ok()?;
    let v = cfg.php.default;
    if v.is_legacy() {
        return None;
    }
    let minor = format!("{}.{}", v.major, v.minor);
    let php = cli_binary(dirs, &minor);
    php.is_file().then_some((php, minor))
}

/// Path to the bundled Composer phar (`{data}/tools/composer/composer.phar`).
/// Shared by the `composer` shim and `yerd exec composer`, which run the same
/// phar under different PHP versions.
#[must_use]
pub(crate) fn composer_phar(dirs: &PlatformDirs) -> PathBuf {
    dirs.data
        .join("tools")
        .join("composer")
        .join("composer.phar")
}

/// Message for when [`composer_phar`] doesn't exist. Shared so the `composer`
/// shim and `yerd exec composer` fail identically.
#[must_use]
pub(crate) fn composer_missing_message() -> String {
    yerd_i18n::tr!(lang(), "cli-shims-composer-missing")
}

/// Path to a version's generated CLI ini (`{data}/php-cli-<minor>.ini`).
#[must_use]
pub(crate) fn cli_ini_path(dirs: &PlatformDirs, minor: &str) -> PathBuf {
    dirs.data.join(format!("php-cli-{minor}.ini"))
}

/// The `PHPRC` target for a version's CLI: its per-version ini if present, else
/// the base `php-cli.ini` if present, else `None` (leave `PHPRC` unset).
#[must_use]
pub(crate) fn cli_phprc(dirs: &PlatformDirs, minor: &str) -> Option<PathBuf> {
    let per_version = cli_ini_path(dirs, minor);
    if per_version.is_file() {
        return Some(per_version);
    }
    let base = dirs.data.join("php-cli.ini");
    base.is_file().then_some(base)
}

/// Extract `"major.minor"` from a `…/php/php-<major>.<minor>/…` path.
#[must_use]
pub(crate) fn minor_from_php_path(p: &Path) -> Option<String> {
    p.components().find_map(|c| {
        let rest = c.as_os_str().to_str()?.strip_prefix("php-")?;
        let (maj, min) = rest.split_once('.')?;
        let ok = !maj.is_empty()
            && !min.is_empty()
            && maj.bytes().all(|b| b.is_ascii_digit())
            && min.bytes().all(|b| b.is_ascii_digit());
        ok.then(|| rest.to_owned())
    })
}

/// Whether any PHP version is installed under `{data}/php` (legacy included) -
/// used to distinguish "nothing installed" from "only legacy installed" in the
/// no-default message.
#[must_use]
pub(crate) fn any_installed(dirs: &PlatformDirs) -> bool {
    let root = dirs.data.join("php");
    let Ok(entries) = std::fs::read_dir(&root) else {
        return false;
    };
    for entry in entries.flatten() {
        let fname = entry.file_name();
        let Some(name) = fname.to_str() else { continue };
        let Some(rest) = name.strip_prefix("php-") else {
            continue;
        };
        if cli_binary(dirs, rest).is_file() {
            return true;
        }
    }
    false
}

/// Message for when [`resolve_default_php`] returns `None`: distinguishes
/// "nothing installed" from "only legacy installed" so the guidance is accurate.
/// Shared by every shim that resolves the default PHP (`php`, `phpcover`,
/// `composer`, `laravel`, `wp`).
#[must_use]
pub(crate) fn no_default_php_message(dirs: &PlatformDirs) -> String {
    if any_installed(dirs) {
        yerd_i18n::tr!(lang(), "cli-shims-no-supported-default-php")
    } else {
        yerd_i18n::tr!(lang(), "cli-shims-no-php-installed")
    }
}

/// Highest installed **non-legacy** minor under `{data}/php` whose CLI binary
/// exists. Legacy minors (< 8.2) are skipped so bare `php` never resolves to a
/// legacy interpreter.
#[must_use]
pub(crate) fn highest_installed(dirs: &PlatformDirs) -> Option<(PathBuf, String)> {
    let root = dirs.data.join("php");
    let mut best: Option<(u8, u8)> = None;
    for entry in std::fs::read_dir(&root).ok()?.flatten() {
        let fname = entry.file_name();
        let Some(name) = fname.to_str() else { continue };
        let Some(rest) = name.strip_prefix("php-") else {
            continue;
        };
        let Some((maj, min)) = rest.split_once('.') else {
            continue;
        };
        let (Ok(maj), Ok(min)) = (maj.parse::<u8>(), min.parse::<u8>()) else {
            continue;
        };
        if PhpVersion::new(maj, min).is_legacy() {
            continue;
        }
        if !cli_binary(dirs, rest).is_file() {
            continue;
        }
        if best.map_or(true, |b| (maj, min) > b) {
            best = Some((maj, min));
        }
    }
    let (maj, min) = best?;
    let minor = format!("{maj}.{min}");
    Some((cli_binary(dirs, &minor), minor))
}

/// Resolve the default PHP `(binary, "major.minor")`: the config default first
/// (authoritative), then a legacy direct-symlink `php` shim target, then the
/// highest installed version. Every fallback excludes legacy (< 8.2) versions,
/// so bare `php` never runs a legacy interpreter. `None` when no *supported* PHP
/// is installed (even if a legacy version is) - callers render
/// [`no_default_php_message`] to explain.
#[must_use]
pub(crate) fn resolve_default_php(dirs: &PlatformDirs) -> Option<(PathBuf, String)> {
    default_from_config(dirs)
        .or_else(|| default_from_shim(dirs))
        .or_else(|| highest_installed(dirs))
}

/// Print `yerd: <msg>` to stderr and return a failure exit code.
pub(crate) fn fail(msg: String) -> ExitCode {
    eprintln!("yerd: {msg}");
    ExitCode::FAILURE
}

/// Fill in the daemon's resolved proxy environment (`{data}/network.env`) on a
/// shim's child, so Composer, npm, and friends reach the network the way
/// Yerd does. Nothing is added when the caller already names a proxy
/// (`http_proxy`, `https_proxy`, `all_proxy`, either case): the user's own
/// proxy always wins. A caller `no_proxy` alone is merged with Yerd's bypass
/// list. A missing or unreadable file is a no-op. It also appends `~/.cargo/bin`
/// to the child's `PATH` (see [`apply_cargo_path`]) so cargo is always findable.
pub(crate) fn apply_network_env(cmd: &mut std::process::Command, dirs: &PlatformDirs) {
    apply_cargo_path(cmd);
    apply_network_env_with(cmd, dirs, &|key| {
        std::env::var(key).ok().filter(|v| !v.is_empty())
    });
}

fn apply_network_env_with(
    cmd: &mut std::process::Command,
    dirs: &PlatformDirs,
    caller: &dyn Fn(&str) -> Option<String>,
) {
    use yerd_core::network::{parse_env_file, shim_fill_in, ENV_FILE_NAME, SHIM_ENV_NAMES};
    let Ok(text) = std::fs::read_to_string(dirs.data.join(ENV_FILE_NAME)) else {
        return;
    };
    for (key, value) in shim_fill_in(&parse_env_file(&text, &SHIM_ENV_NAMES), caller) {
        cmd.env(key, value);
    }
}

/// `current` with `cargo_bin` appended as its last entry, or just `cargo_bin`
/// when `current` is `None`. `None` (leave `PATH` as is) when the directory does
/// not exist or is already listed. Appending keeps the user's own order winning.
pub(crate) fn path_with_cargo_bin(
    current: Option<&OsStr>,
    cargo_bin: &Path,
    cargo_bin_exists: bool,
) -> Option<OsString> {
    if !cargo_bin_exists {
        return None;
    }
    let mut entries: Vec<PathBuf> = current
        .map(std::env::split_paths)
        .into_iter()
        .flatten()
        .collect();
    if entries.iter().any(|e| e == cargo_bin) {
        return None;
    }
    entries.push(cargo_bin.to_path_buf());
    std::env::join_paths(entries).ok()
}

/// Append `$HOME/.cargo/bin` to the `PATH` `cmd` will run with: the one already
/// set on `cmd` (such as `node_cmd`'s explicit `PATH`), else the inherited one.
#[cfg(unix)]
fn apply_cargo_path(cmd: &mut std::process::Command) {
    let Some(home) = std::env::var_os("HOME").filter(|h| !h.is_empty()) else {
        return;
    };
    let cargo_bin = Path::new(&home).join(".cargo").join("bin");
    let current = match cmd.get_envs().find(|(key, _)| *key == OsStr::new("PATH")) {
        Some((_, value)) => value.map(OsStr::to_os_string),
        None => std::env::var_os("PATH"),
    };
    if let Some(path) = path_with_cargo_bin(current.as_deref(), &cargo_bin, cargo_bin.is_dir()) {
        cmd.env("PATH", path);
    }
}

/// No-op off Unix: rustup's `~/.cargo/bin` layout is only handled on Unix.
#[cfg(not(unix))]
fn apply_cargo_path(_cmd: &mut std::process::Command) {}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn dirs_at(tmp: &Path) -> PlatformDirs {
        PlatformDirs {
            config: tmp.join("c"),
            data: tmp.join("d"),
            state: tmp.join("s"),
            cache: tmp.join("ca"),
            runtime: tmp.join("r"),
        }
    }

    fn fake_cli(dirs: &PlatformDirs, minor: &str) {
        let base = dirs
            .data
            .join("php")
            .join(format!("php-{minor}"))
            .join("bin");
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(base.join("php"), b"x").unwrap();
    }

    #[test]
    fn highest_installed_skips_legacy_versions() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_at(tmp.path());
        fake_cli(&dirs, "8.0");
        fake_cli(&dirs, "8.2");
        assert_eq!(
            highest_installed(&dirs).map(|(_, m)| m),
            Some("8.2".to_owned()),
            "legacy 8.0 is skipped; 8.2 wins"
        );
    }

    #[test]
    fn highest_installed_none_when_only_legacy() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_at(tmp.path());
        fake_cli(&dirs, "7.4");
        assert_eq!(highest_installed(&dirs), None);
        assert!(any_installed(&dirs), "7.4 is still installed");
    }

    #[test]
    fn no_default_message_distinguishes_legacy_only_from_empty() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_at(tmp.path());
        std::fs::create_dir_all(dirs.data.join("php")).unwrap();
        assert!(no_default_php_message(&dirs).contains("no PHP installed"));
        fake_cli(&dirs, "7.4");
        let msg = no_default_php_message(&dirs);
        assert!(msg.contains("supported"));
        assert!(msg.contains("php7.4"));
    }

    #[test]
    fn minor_is_legacy_splits_at_floor() {
        assert!(minor_is_legacy("7.4"));
        assert!(minor_is_legacy("8.1"));
        assert!(!minor_is_legacy("8.2"));
        assert!(!minor_is_legacy("8.5"));
        assert!(!minor_is_legacy("garbage"));
    }

    #[test]
    fn minor_from_php_path_extracts_dotted_minor() {
        assert_eq!(
            minor_from_php_path(Path::new("/d/php/php-8.4/bin/php")).as_deref(),
            Some("8.4")
        );
        assert_eq!(minor_from_php_path(Path::new("/d/bin/php")), None);
    }

    #[test]
    fn cli_phprc_prefers_per_version_then_base_then_none() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = PlatformDirs {
            config: tmp.path().join("c"),
            data: tmp.path().join("d"),
            state: tmp.path().join("s"),
            cache: tmp.path().join("ca"),
            runtime: tmp.path().join("r"),
        };
        std::fs::create_dir_all(&dirs.data).unwrap();

        assert_eq!(cli_phprc(&dirs, "8.4"), None);

        let base = dirs.data.join("php-cli.ini");
        std::fs::write(&base, "; base\n").unwrap();
        assert_eq!(cli_phprc(&dirs, "8.4"), Some(base.clone()));

        let per_version = dirs.data.join("php-cli-8.4.ini");
        std::fs::write(&per_version, "; per-version\n").unwrap();
        assert_eq!(cli_phprc(&dirs, "8.4"), Some(per_version));
    }

    fn added_env(cmd: &std::process::Command) -> Vec<(String, String)> {
        cmd.get_envs()
            .filter_map(|(k, v)| Some((k.to_str()?.to_owned(), v?.to_str()?.to_owned())))
            .collect()
    }

    #[test]
    fn network_env_fill_in_cases() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_at(tmp.path());
        let mut cmd = std::process::Command::new("true");
        apply_network_env_with(&mut cmd, &dirs, &|_| None);
        assert!(added_env(&cmd).is_empty(), "no file is a no-op");

        std::fs::create_dir_all(&dirs.data).unwrap();
        std::fs::write(
            dirs.data.join("network.env"),
            "HTTPS_PROXY=http://p:1\nNO_PROXY=localhost\nNODE_USE_ENV_PROXY=1\nEVIL=1\n",
        )
        .unwrap();
        let mut cmd = std::process::Command::new("true");
        apply_network_env_with(&mut cmd, &dirs, &|_| None);
        let mut got = added_env(&cmd);
        got.sort();
        assert_eq!(
            got,
            vec![
                ("HTTPS_PROXY".to_owned(), "http://p:1".to_owned()),
                ("NODE_USE_ENV_PROXY".to_owned(), "1".to_owned()),
                ("NO_PROXY".to_owned(), "localhost".to_owned()),
            ]
        );

        let mut cmd = std::process::Command::new("true");
        apply_network_env_with(&mut cmd, &dirs, &|k| {
            (k == "https_proxy").then(|| "http://mine:1".to_owned())
        });
        assert!(added_env(&cmd).is_empty());

        let mut cmd = std::process::Command::new("true");
        apply_network_env_with(&mut cmd, &dirs, &|k| {
            (k == "NO_PROXY").then(|| "corp.com".to_owned())
        });
        let got = added_env(&cmd);
        assert!(got.contains(&("HTTPS_PROXY".to_owned(), "http://p:1".to_owned())));
        assert!(got.contains(&("no_proxy".to_owned(), "corp.com,localhost".to_owned())));
        assert!(got.contains(&("NO_PROXY".to_owned(), "corp.com,localhost".to_owned())));
    }

    #[cfg(unix)]
    #[test]
    fn path_with_cargo_bin_cases() {
        let cargo = Path::new("/home/u/.cargo/bin");
        let cases: &[(Option<&str>, bool, Option<&str>)] = &[
            (Some("/usr/bin:/bin"), false, None),
            (Some("/usr/bin:/home/u/.cargo/bin:/bin"), true, None),
            (None, true, Some("/home/u/.cargo/bin")),
            (
                Some("/usr/bin:/bin"),
                true,
                Some("/usr/bin:/bin:/home/u/.cargo/bin"),
            ),
            (
                Some("/data/node/bin:/usr/bin"),
                true,
                Some("/data/node/bin:/usr/bin:/home/u/.cargo/bin"),
            ),
        ];
        for (current, exists, want) in cases {
            let got = path_with_cargo_bin(current.map(OsStr::new), cargo, *exists);
            assert_eq!(got.as_deref(), want.map(OsStr::new), "{current:?} {exists}");
        }
    }
}
