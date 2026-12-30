//! User-terminal launching abstraction.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::error::TerminalErrorReason;
use crate::PlatformError;

/// OS terminal-launch abstraction: the host's default terminal.
pub trait TerminalLauncher {
    /// Open a terminal with `path` as its working directory.
    fn open_terminal(&self, path: &Path) -> Result<(), PlatformError>;
}

/// Test fake recording every opened directory.
#[derive(Debug, Default)]
pub struct FakeTerminalLauncher {
    open_error: Option<std::io::ErrorKind>,
    opened: Mutex<Vec<PathBuf>>,
}

impl FakeTerminalLauncher {
    /// A fake that opens successfully.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A fake whose every open fails with `kind`.
    #[must_use]
    pub fn failing(kind: std::io::ErrorKind) -> Self {
        Self {
            open_error: Some(kind),
            opened: Mutex::new(Vec::new()),
        }
    }

    /// Every path passed to [`TerminalLauncher::open_terminal`], in order.
    #[must_use]
    pub fn opened(&self) -> Vec<PathBuf> {
        self.guard().clone()
    }

    /// A poisoned lock still holds the recorded calls, so recover rather than
    /// propagate: this is a test double, not a correctness boundary.
    fn guard(&self) -> MutexGuard<'_, Vec<PathBuf>> {
        self.opened.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl TerminalLauncher for FakeTerminalLauncher {
    fn open_terminal(&self, path: &Path) -> Result<(), PlatformError> {
        self.guard().push(path.to_path_buf());
        match self.open_error {
            None => Ok(()),
            Some(kind) => Err(PlatformError::Terminal {
                reason: TerminalErrorReason::OpenTerminal(std::io::Error::from(kind)),
            }),
        }
    }
}
