//! `yerd path install|uninstall|print` - manage the yerd-owned PATH block in the
//! user's shell rc file(s), so a bare `php`/`composer` resolves to `{data}/bin`.
//!
//! Local, daemon-free, unprivileged: it only edits files the user owns. The pure
//! string logic lives in `yerd_platform::pure::shell_profile`; this module is the
//! I/O edge - it reads `$SHELL`/`$HOME`, picks the rc file(s), reads/writes them
//! atomically (preserving dotfiles symlinks), and reports what changed.

use std::process::ExitCode;

use crate::cli::PathAction;

/// Run `yerd path <action>`: edit the user's shell rc file(s) to add/remove
/// yerd's bin dir on PATH, or print the snippet. Returns the process exit code.
#[cfg(unix)]
pub fn run(action: PathAction) -> ExitCode {
    unix::run(action)
}

/// Non-Unix stub: PATH management isn't wired for this platform yet.
#[cfg(not(unix))]
pub fn run(_action: PathAction) -> ExitCode {
    use yerd_platform::{ActivePaths, Paths};
    let hint = ActivePaths::new()
        .resolve()
        .map(|d| d.data.join("bin").display().to_string())
        .unwrap_or_else(|_| crate::t!("cli-shims-path-bin-dir-fallback"));
    eprintln!(
        "yerd: {}",
        crate::t!("cli-shims-path-unsupported-platform", hint = hint)
    );
    ExitCode::FAILURE
}

/// Idempotently add the PATH block after a successful tool install (best-effort,
/// quiet). Called from the CLI's install path so `composer`/`node`/`bun` resolve
/// in the user's shell without a separate `yerd path install`. The
/// `BinDirNotOnPath` doctor warning is the backstop when this can't run.
/// `quiet` (set under `--json`) still performs the rc edit but suppresses the
/// human note, so machine consumers reading stdout get clean JSON.
#[cfg(unix)]
pub fn ensure_installed_after_tool(quiet: bool) {
    unix::ensure_installed_after_tool(quiet);
}

/// Non-Unix: no-op (PATH management isn't wired here yet; doctor warns instead).
#[cfg(not(unix))]
pub fn ensure_installed_after_tool(_quiet: bool) {}

/// Remove the yerd PATH block from an explicit user's shell rc file(s), given
/// their home directory and login-shell basename (e.g. `zsh`). Unlike [`run`],
/// this reads neither `$HOME` nor `$SHELL` - `yerd uninstall`, run under sudo,
/// must target the *invoking* user, not root. Returns the list of files it
/// edited (the block was present and removed). Best-effort: unreadable files
/// are skipped.
#[cfg(unix)]
pub fn remove_block_for_user(
    home: &std::path::Path,
    shell_basename: &str,
) -> Vec<std::path::PathBuf> {
    unix::remove_block_for_user(home, shell_basename)
}

#[cfg(unix)]
mod unix {
    use std::path::{Path, PathBuf};
    use std::process::ExitCode;

    use yerd_platform::pure::install_receipt::{InstallMode, ReceiptError};
    use yerd_platform::pure::shell_profile::{
        self, bash_login_relpath, detect_shell, rc_relpaths, render_block, HostOs, Shell,
        BASH_LOGIN_FILES,
    };
    use yerd_platform::{ActivePaths, Paths};

    use crate::cli::PathAction;

    pub fn run(action: PathAction) -> ExitCode {
        let bin_dirs = match ActivePaths::new().resolve() {
            Ok(d) => own_path_dirs(d.data.join("bin")),
            Err(e) => {
                return fail(crate::t!(
                    "cli-shims-dirs-unresolved",
                    error = e.to_string()
                ))
            }
        };
        let bin_dirs: Vec<&Path> = bin_dirs.iter().map(PathBuf::as_path).collect();

        let shell = detect_shell(&shell_basename());
        if matches!(action, PathAction::Print) {
            print!("{}", render_block(shell.unwrap_or(Shell::Posix), &bin_dirs));
            return ExitCode::SUCCESS;
        }

        let Some(shell) = shell else {
            eprintln!(
                "yerd: {}\n\n{}",
                crate::t!("cli-shims-path-shell-undetected"),
                render_block(Shell::Posix, &bin_dirs)
            );
            return ExitCode::FAILURE;
        };

        let home = match std::env::var_os("HOME") {
            Some(h) if !h.is_empty() => PathBuf::from(h),
            _ => return fail(crate::t!("cli-shims-path-home-unset")),
        };

        let install = matches!(action, PathAction::Install);
        let mut touched = Vec::new();
        let mut any_err = false;
        let rels = if install {
            install_relpaths(shell, &home)
        } else {
            cleanup_relpaths(shell)
        };
        for rel in rels {
            let rc = home.join(&rel);
            if !install && !rc.exists() {
                continue;
            }
            match edit_one(&rc, shell, &bin_dirs, install) {
                Ok(true) => touched.push(rc),
                Ok(false) => {}
                Err(e) => {
                    eprintln!("yerd: {}: {e}", rc.display());
                    any_err = true;
                }
            }
        }

        report(&touched, install, &bin_dirs, any_err);
        if any_err {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        }
    }

    /// Add the PATH block after a tool install - idempotent and quiet. Does
    /// nothing when it's already present, or when the shell / `$HOME` can't be
    /// determined (the `BinDirNotOnPath` doctor warning is the backstop). Prints
    /// a one-line note only when it actually adds the block, so repeat installs
    /// stay silent.
    pub fn ensure_installed_after_tool(quiet: bool) {
        let Ok(d) = ActivePaths::new().resolve() else {
            return;
        };
        let bin_dir = d.data.join("bin");
        let bin_dirs = own_path_dirs(bin_dir.clone());
        let bin_dirs: Vec<&Path> = bin_dirs.iter().map(PathBuf::as_path).collect();
        let Some(shell) = detect_shell(&shell_basename()) else {
            return;
        };
        let Some(home) = std::env::var_os("HOME")
            .filter(|h| !h.is_empty())
            .map(PathBuf::from)
        else {
            return;
        };
        let mut added = false;
        for rel in install_relpaths(shell, &home) {
            if let Ok(true) = edit_one(&home.join(&rel), shell, &bin_dirs, true) {
                added = true;
            }
        }
        if added && !quiet {
            println!(
                "\nyerd: {}",
                crate::t!(
                    "cli-shims-path-added-after-tool",
                    dir = bin_dir.display().to_string()
                )
            );
        }
    }

    /// Remove the yerd PATH block from `home`'s rc file(s) for the shell named
    /// by `shell_basename`. Daemon-free and home-explicit (the uninstall path
    /// runs under sudo, where `$HOME`/`$SHELL` point at root). The dirs are
    /// irrelevant to removal - `shell_profile::remove_block` matches the guarded
    /// markers - so none are passed. Returns the files actually changed.
    pub fn remove_block_for_user(home: &Path, shell_basename: &str) -> Vec<PathBuf> {
        let Some(shell) = detect_shell(shell_basename) else {
            return Vec::new();
        };
        let mut touched = Vec::new();
        for rel in cleanup_relpaths(shell) {
            let rc = home.join(&rel);
            if !rc.exists() {
                continue;
            }
            if let Ok(true) = edit_one(&rc, shell, &[], false) {
                touched.push(rc);
            }
        }
        touched
    }

    /// The rc files to add the block to. Bash's login file is whichever one
    /// Bash would actually read (see [`bash_login_relpath`]).
    fn install_relpaths(shell: Shell, home: &Path) -> Vec<PathBuf> {
        rc_relpaths(shell, host_os())
            .into_iter()
            .map(|rel| {
                if shell == Shell::Bash && rel == Path::new(".bash_profile") {
                    bash_login_relpath(|name| home.join(name).exists())
                } else {
                    rel
                }
            })
            .collect()
    }

    /// The rc files a block may have been added to: for Bash, every login file
    /// [`install_relpaths`] could have picked.
    fn cleanup_relpaths(shell: Shell) -> Vec<PathBuf> {
        let mut rels = rc_relpaths(shell, host_os());
        if shell == Shell::Bash {
            for name in BASH_LOGIN_FILES {
                let rel = PathBuf::from(name);
                if !rels.contains(&rel) {
                    rels.push(rel);
                }
            }
        }
        rels
    }

    /// Edit one rc file. Returns `Ok(true)` if the file's contents changed.
    fn edit_one(
        rc: &Path,
        shell: Shell,
        bin_dirs: &[&Path],
        install: bool,
    ) -> std::io::Result<bool> {
        let real = resolve_symlink(rc)?;

        let existing = match std::fs::read_to_string(&real) {
            Ok(s) => s,
            Err(ref e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };

        let updated = if install {
            shell_profile::upsert_block(&existing, shell, bin_dirs)
        } else {
            shell_profile::remove_block(&existing)
        };
        if updated == existing {
            return Ok(false);
        }

        if real.exists() {
            let bak = backup_path(&real);
            if !bak.exists() {
                let _ = std::fs::copy(&real, &bak);
            }
        }

        write_atomic(&real, &existing, &updated)?;
        Ok(true)
    }

    /// The real file behind `rc`: follows a symlink one or more hops via
    /// `canonicalize`; if `rc` doesn't exist yet, returns it unchanged (it'll be
    /// created). A broken/parent-relative case falls back to `rc` itself.
    fn resolve_symlink(rc: &Path) -> std::io::Result<PathBuf> {
        match std::fs::symlink_metadata(rc) {
            Ok(m) if m.file_type().is_symlink() => match std::fs::canonicalize(rc) {
                Ok(real) => Ok(real),
                Err(ref e) if e.kind() == std::io::ErrorKind::NotFound => Ok(rc.to_path_buf()),
                Err(e) => Err(e),
            },
            Ok(_) => Ok(rc.to_path_buf()),
            Err(ref e) if e.kind() == std::io::ErrorKind::NotFound => Ok(rc.to_path_buf()),
            Err(e) => Err(e),
        }
    }

    /// `<file>.yerd.bak` alongside the real file.
    fn backup_path(real: &Path) -> PathBuf {
        let mut name = real.file_name().unwrap_or_default().to_os_string();
        name.push(".yerd.bak");
        real.with_file_name(name)
    }

    /// Write `contents` to `dest` via a temp sibling + rename (atomic, and keeps
    /// the temp on the same filesystem as the real file so rename can't EXDEV).
    /// Creates parent dirs (needed for `~/.config/fish`) and preserves the
    /// existing file mode, defaulting to 0o644 for a new file.
    fn write_atomic(dest: &Path, prev: &str, contents: &str) -> std::io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        use std::sync::atomic::{AtomicU64, Ordering};

        static SEQ: AtomicU64 = AtomicU64::new(0);

        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mode = std::fs::metadata(dest).map(|m| m.permissions().mode()).ok();

        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let mut name = dest.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".yerd-tmp-{}-{seq}", std::process::id()));
        let tmp = dest.with_file_name(name);
        let _ = std::fs::remove_file(&tmp);

        if let Ok(current) = std::fs::read_to_string(dest) {
            if current != prev {
                return Err(std::io::Error::other(crate::t!(
                    "cli-shims-path-file-changed"
                )));
            }
        }

        std::fs::write(&tmp, contents)?;
        let m = mode.unwrap_or(0o644);
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(m))?;
        std::fs::rename(&tmp, dest)
    }

    fn report(touched: &[PathBuf], install: bool, bin_dirs: &[&Path], had_errors: bool) {
        if touched.is_empty() {
            if had_errors {
                return;
            }
            if install {
                println!("yerd: {}", crate::t!("cli-shims-path-already-configured"));
            } else {
                println!("yerd: {}", crate::t!("cli-shims-path-no-block"));
            }
            return;
        }
        for f in touched {
            let file = f.display().to_string();
            if install {
                println!("{}", crate::t!("cli-shims-path-added-to", file = file));
            } else {
                println!("{}", crate::t!("cli-shims-path-removed-from", file = file));
            }
        }
        if install {
            let first = touched
                .first()
                .map(|p| p.display().to_string())
                .unwrap_or_default();
            let dirs = bin_dirs
                .iter()
                .map(|d| d.display().to_string())
                .collect::<Vec<_>>()
                .join(&crate::t!("cli-shims-path-dirs-joiner"));
            println!(
                "\n{}\n  source {first}",
                crate::t!(
                    "cli-shims-path-now-on-path",
                    dirs = dirs,
                    count = bin_dirs.len()
                ),
            );
        } else {
            println!("\n{}", crate::t!("cli-shims-path-open-new-terminal"));
        }
    }

    /// The dirs this `yerd` puts on PATH: `{data}/bin`, plus its own install
    /// dir for a headless install.
    fn own_path_dirs(data_bin: PathBuf) -> Vec<PathBuf> {
        path_dirs(
            data_bin,
            yerd_platform::install_mode::detect(),
            yerd_platform::install_mode::current_exe_dir(),
        )
    }

    /// `{data}/bin`, then the install dir when the receipt says headless. A
    /// receipt error falls back to the plain one-dir block.
    fn path_dirs(
        data_bin: PathBuf,
        mode: Result<InstallMode, ReceiptError>,
        exe_dir: Option<PathBuf>,
    ) -> Vec<PathBuf> {
        match (mode, exe_dir) {
            (Ok(InstallMode::Headless), Some(dir)) if dir != data_bin => vec![data_bin, dir],
            _ => vec![data_bin],
        }
    }

    fn shell_basename() -> String {
        std::env::var_os("SHELL")
            .map(PathBuf::from)
            .as_deref()
            .and_then(basename)
            .filter(|s| !s.is_empty())
            .or_else(login_shell_basename)
            .unwrap_or_default()
    }

    /// The current user's login shell basename from the passwd database, or
    /// `None` if it can't be resolved. Used only as a `$SHELL` fallback.
    fn login_shell_basename() -> Option<String> {
        let user = nix::unistd::User::from_uid(nix::unistd::Uid::current())
            .ok()
            .flatten()?;
        basename(&user.shell).filter(|s| !s.is_empty())
    }

    /// File-name component of `p` as an owned `String`.
    fn basename(p: &Path) -> Option<String> {
        p.file_name().map(|s| s.to_string_lossy().into_owned())
    }

    fn host_os() -> HostOs {
        if cfg!(target_os = "macos") {
            HostOs::MacOs
        } else {
            HostOs::Linux
        }
    }

    fn fail(msg: String) -> ExitCode {
        eprintln!("yerd: {msg}");
        ExitCode::FAILURE
    }

    #[cfg(test)]
    #[allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
    mod tests {
        use super::*;
        use std::fs;

        /// Build the exact guarded PATH block `yerd path install` writes, so the
        /// removal path matches the real markers byte-for-byte.
        fn block_for(shell: Shell, bin: &Path) -> String {
            render_block(shell, &[bin])
        }

        #[test]
        fn path_dirs_adds_the_install_dir_only_for_headless() {
            let data = PathBuf::from("/home/u/.local/share/yerd/bin");
            let exe = PathBuf::from("/home/u/.yerd/bin");
            let cases = [
                (
                    Ok(InstallMode::Headless),
                    Some(exe.clone()),
                    vec![data.clone(), exe.clone()],
                ),
                (Ok(InstallMode::Headless), None, vec![data.clone()]),
                (
                    Ok(InstallMode::Headless),
                    Some(data.clone()),
                    vec![data.clone()],
                ),
                (
                    Ok(InstallMode::Package),
                    Some(exe.clone()),
                    vec![data.clone()],
                ),
                (
                    Err(ReceiptError::Unrecognised),
                    Some(exe.clone()),
                    vec![data.clone()],
                ),
                (Err(ReceiptError::ExeUnresolved), None, vec![data.clone()]),
            ];
            for (mode, exe_dir, want) in cases {
                assert_eq!(
                    path_dirs(data.clone(), mode, exe_dir.clone()),
                    want,
                    "{mode:?} {exe_dir:?}"
                );
            }
        }

        #[test]
        fn remove_block_for_user_removes_zsh_block_and_reports_file() {
            let home = tempfile::tempdir().unwrap();
            let rc = home.path().join(".zshrc");
            let bin = Path::new("/data/io.yerd.Yerd/bin");
            let original = format!("# my zshrc\nexport FOO=1\n\n{}", block_for(Shell::Zsh, bin));
            fs::write(&rc, &original).unwrap();

            let touched = remove_block_for_user(home.path(), "zsh");

            assert_eq!(touched, vec![rc.clone()]);
            let after = fs::read_to_string(&rc).unwrap();
            assert!(
                !shell_profile::contains_block(&after),
                "block remained: {after}"
            );
            assert!(after.contains("export FOO=1"));
            assert_eq!(after, "# my zshrc\nexport FOO=1\n");
        }

        #[test]
        fn remove_block_for_user_no_block_present_returns_empty() {
            let home = tempfile::tempdir().unwrap();
            let rc = home.path().join(".zshrc");
            fs::write(&rc, "export FOO=1\n").unwrap();

            let touched = remove_block_for_user(home.path(), "zsh");
            assert!(touched.is_empty());
            assert_eq!(fs::read_to_string(&rc).unwrap(), "export FOO=1\n");
        }

        #[test]
        fn remove_block_for_user_unknown_shell_is_noop() {
            let home = tempfile::tempdir().unwrap();
            assert!(remove_block_for_user(home.path(), "nushell").is_empty());
            assert!(remove_block_for_user(home.path(), "").is_empty());
        }

        #[test]
        fn remove_block_for_user_missing_rc_file_is_skipped() {
            let home = tempfile::tempdir().unwrap();
            assert!(remove_block_for_user(home.path(), "zsh").is_empty());
        }

        #[test]
        fn remove_block_for_user_bash_touches_only_files_with_the_block() {
            let home = tempfile::tempdir().unwrap();
            let bin = Path::new("/data/io.yerd.Yerd/bin");
            let bashrc = home.path().join(".bashrc");
            let bash_profile = home.path().join(".bash_profile");
            fs::write(&bashrc, block_for(Shell::Bash, bin)).unwrap();
            fs::write(&bash_profile, "export EDITOR=vim\n").unwrap();

            let touched = remove_block_for_user(home.path(), "bash");

            assert_eq!(touched, vec![bashrc.clone()]);
            assert_eq!(fs::read_to_string(&bashrc).unwrap(), "");
            assert_eq!(
                fs::read_to_string(&bash_profile).unwrap(),
                "export EDITOR=vim\n"
            );
        }

        /// A dotfiles setup where `~/.zshrc` is a symlink to a real file
        /// elsewhere: removal must write through the link, leaving the symlink
        /// intact.
        #[test]
        fn remove_block_for_user_follows_symlinked_rc() {
            let home = tempfile::tempdir().unwrap();
            let store = tempfile::tempdir().unwrap();
            let real = store.path().join("zshrc");
            let bin = Path::new("/data/io.yerd.Yerd/bin");
            fs::write(
                &real,
                format!("export KEEP=1\n\n{}", block_for(Shell::Zsh, bin)),
            )
            .unwrap();
            let link = home.path().join(".zshrc");
            std::os::unix::fs::symlink(&real, &link).unwrap();

            let touched = remove_block_for_user(home.path(), "zsh");
            assert_eq!(touched.len(), 1);
            assert!(fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink());
            let after = fs::read_to_string(&real).unwrap();
            assert!(!shell_profile::contains_block(&after));
            assert!(after.contains("export KEEP=1"));
        }
    }
}
