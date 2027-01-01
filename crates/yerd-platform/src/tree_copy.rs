//! The command that copies a directory tree, sharing disk blocks where the
//! filesystem can.
//!
//! Used to start a git worktree from its project's `vendor` and
//! `node_modules`. Each OS's own `cp` clones files on APFS, Btrfs and XFS and
//! falls back to a plain copy elsewhere. Symlinks inside the tree are copied as
//! they are, which pnpm's relative links need.
//!
//! This only builds the command. The caller runs it, so a long copy can be
//! logged and cancelled like any other step.

use std::ffi::OsString;
use std::path::Path;

use crate::PlatformError;

/// A program and its arguments, ready to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeCopyCommand {
    /// The program's path or name.
    pub program: &'static str,
    /// Its arguments.
    pub args: Vec<OsString>,
}

impl TreeCopyCommand {
    /// `program <flags> <source> <target>`.
    pub(crate) fn new(program: &'static str, flags: &[&str], source: &Path, target: &Path) -> Self {
        let args = flags
            .iter()
            .map(OsString::from)
            .chain([source.into(), target.into()])
            .collect();
        Self { program, args }
    }
}

/// The command that copies the directory `source` to `target`, which must not
/// exist yet: `cp` would otherwise copy into it.
///
/// # Errors
///
/// Returns [`PlatformError::Unsupported`] on an OS without an implementation.
pub fn tree_copy_command(source: &Path, target: &Path) -> Result<TreeCopyCommand, PlatformError> {
    crate::os::active::tree_copy_command(source, target)
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn copies_a_tree_and_keeps_relative_symlinks() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("node_modules");
        std::fs::create_dir_all(source.join(".store/pkg")).unwrap();
        std::fs::write(source.join(".store/pkg/index.js"), "x").unwrap();
        std::os::unix::fs::symlink(".store/pkg", source.join("pkg")).unwrap();
        let target = tmp.path().join("copy with space");

        let command = tree_copy_command(&source, &target).unwrap();
        let status = std::process::Command::new(command.program)
            .args(&command.args)
            .status()
            .unwrap();

        assert!(status.success());
        assert_eq!(
            std::fs::read_link(target.join("pkg")).unwrap(),
            Path::new(".store/pkg")
        );
        assert_eq!(
            std::fs::read_to_string(target.join("pkg/index.js")).unwrap(),
            "x"
        );
        std::fs::write(target.join("pkg/index.js"), "changed").unwrap();
        assert_eq!(
            std::fs::read_to_string(source.join("pkg/index.js")).unwrap(),
            "x"
        );
    }
}
