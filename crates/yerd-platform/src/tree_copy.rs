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
    /// The program's absolute path.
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
    fn runs_cp_by_absolute_path_with_the_source_and_target_last() {
        let source = Path::new("/code/shop/node_modules");
        let target = Path::new("/code/copy with space");
        let command = tree_copy_command(source, target).unwrap();
        assert!(Path::new(command.program).is_absolute());
        assert!(command.program.ends_with("/cp"));
        let (paths, flags): (Vec<_>, Vec<_>) = command
            .args
            .iter()
            .partition(|arg| Path::new(arg).is_absolute());
        assert_eq!(paths, [source.as_os_str(), target.as_os_str()]);
        assert!(!flags.is_empty());
    }
}
