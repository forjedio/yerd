//! Stub implementations for unsupported OSes (Phase 1: Windows).
//!
//! Every trait method returns `Err(PlatformError::Unsupported { operation })`.
//! This lets `cargo check --workspace` stay green on every host while the
//! macOS + Linux impls are the only ones with behaviour.

use std::net::{IpAddr, SocketAddr};
use std::path::Path;

use crate::error::ops;
use crate::external_app::AppLauncher;
use crate::libvips::LibvipsProbe;
use crate::locale::LocaleSource;
use crate::metrics::SystemMetrics;
use crate::opener::SystemOpener;
use crate::paths::{Paths, PlatformDirs};
use crate::port_binder::{BoundPort, PortBinder, PortPair};
use crate::port_redirect::PortRedirector;
use crate::process_table::ProcessTable;
use crate::pure::external_app::{DesktopApp, DetectedApp};
use crate::pure::locale::locale_from_env;
use crate::resolver::{InstalledResolver, ResolverInstaller};
use crate::system_proxy::SystemProxySource;
use crate::terminal::TerminalLauncher;
use crate::tree_copy::TreeCopyCommand;
use crate::trust_store::{CaFingerprint, NssOutcome, TrustStore};
use crate::PlatformError;
use yerd_core::network::{ProxySource, SystemProxy};
use yerd_core::AppKind;

/// Stub terminal launcher for unsupported OSes.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedTerminalLauncher;

impl UnsupportedTerminalLauncher {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl TerminalLauncher for UnsupportedTerminalLauncher {
    fn open_terminal(&self, _: &Path) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::OPEN_TERMINAL,
        })
    }
}

/// Stub editor and terminal launcher for unsupported OSes: detects nothing and
/// refuses every launch.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedAppLauncher;

impl UnsupportedAppLauncher {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl AppLauncher for UnsupportedAppLauncher {
    fn detect(&self, _: AppKind) -> Vec<DetectedApp> {
        Vec::new()
    }

    fn custom(&self, _: AppKind, _: &str, _: &str) -> Option<DetectedApp> {
        None
    }

    fn desktop_apps(&self) -> Vec<DesktopApp> {
        Vec::new()
    }

    fn launch(&self, app: &DetectedApp, _: &Path) -> Result<(), PlatformError> {
        let operation = match app.kind {
            AppKind::Editor => ops::OPEN_IDE,
            AppKind::Terminal => ops::OPEN_TERMINAL,
        };
        Err(PlatformError::Unsupported { operation })
    }
}

/// Stub system opener for unsupported OSes.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedSystemOpener;

impl UnsupportedSystemOpener {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl SystemOpener for UnsupportedSystemOpener {
    fn open_path(&self, _: &Path) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::OPEN_DEFAULT,
        })
    }
}

/// Stub `Paths` for unsupported OSes.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedPaths;

impl Paths for UnsupportedPaths {
    fn resolve(&self) -> Result<PlatformDirs, PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::PATHS_RESOLVE,
        })
    }
}

/// Stub `TrustStore` for unsupported OSes.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedTrustStore;

impl UnsupportedTrustStore {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl TrustStore for UnsupportedTrustStore {
    fn install_system(&self, _: &str, _: &CaFingerprint) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::INSTALL_CA,
        })
    }

    fn uninstall_system(&self, _: &CaFingerprint) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::UNINSTALL_CA,
        })
    }

    fn is_present_system(&self, _: &CaFingerprint) -> Result<bool, PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::IS_PRESENT_SYSTEM,
        })
    }

    fn install_firefox_nss(&self, _: &Path) -> Result<NssOutcome, PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::INSTALL_FIREFOX_NSS,
        })
    }

    fn uninstall_firefox_nss(&self) -> Result<NssOutcome, PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::UNINSTALL_FIREFOX_NSS,
        })
    }

    /// No host root source on unsupported OSes: reports "no roots" (`Ok(None)`)
    /// rather than erroring, so the daemon simply leaves PHP's default trust
    /// store untouched.
    fn system_root_bundle(&self) -> Result<Option<String>, PlatformError> {
        Ok(None)
    }
}

/// Stub `ResolverInstaller` for unsupported OSes.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedResolverInstaller;

impl UnsupportedResolverInstaller {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl ResolverInstaller for UnsupportedResolverInstaller {
    fn install(&self, _: &str, _: SocketAddr) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::INSTALL_RESOLVER,
        })
    }

    fn uninstall(&self, _: &str) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::UNINSTALL_RESOLVER,
        })
    }

    fn is_installed(&self, _: &str, _: SocketAddr) -> Result<bool, PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::IS_INSTALLED_RESOLVER,
        })
    }

    fn resolver_target(&self, _: &str) -> Result<Option<SocketAddr>, PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::RESOLVER_TARGET,
        })
    }

    fn yerd_resolvers(&self, _: SocketAddr) -> Result<Vec<InstalledResolver>, PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::YERD_RESOLVERS,
        })
    }

    /// No system lookup here, so always `None`. The doctor never acts on it:
    /// `is_installed` is unsupported, so the resolver never counts as
    /// installed and the not-resolving check is skipped.
    fn lookup(&self, _: &str) -> Option<Vec<IpAddr>> {
        None
    }
}

/// Stub `PortBinder` for unsupported OSes.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedPortBinder;

impl PortBinder for UnsupportedPortBinder {
    fn bind(&self, _: u16) -> Result<BoundPort, PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::BIND,
        })
    }

    fn bind_pair(&self, _: bool, _: (u16, u16), _: (u16, u16)) -> Result<PortPair, PlatformError> {
        Err(PlatformError::Unsupported {
            operation: ops::BIND_PAIR,
        })
    }
}

/// Stub `SystemMetrics` for unsupported OSes - metrics are best-effort, so this
/// returns `None` (no metrics) rather than an error.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedSystemMetrics;

impl UnsupportedSystemMetrics {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl SystemMetrics for UnsupportedSystemMetrics {
    fn rss_bytes(&self, _: u32) -> Option<u64> {
        None
    }

    fn load_average(&self) -> Option<[f64; 3]> {
        None
    }
}

/// Stub `ProcessTable` for unsupported OSes. Deliberately infallible rather
/// than returning `PlatformError::Unsupported`: the table is best-effort like
/// `SystemMetrics`, and an OS Yerd cannot supervise processes on has no orphans
/// to reap. Every process reads as absent and signals are no-ops.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedProcessTable;

impl UnsupportedProcessTable {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl ProcessTable for UnsupportedProcessTable {
    fn command_line(&self, _: u32) -> Option<String> {
        None
    }

    fn signal_group(&self, _: u32, _: bool) {}

    fn is_alive(&self, _: u32) -> bool {
        false
    }

    fn group_alive(&self, _: u32) -> bool {
        false
    }
}

/// Unsupported-OS `PortRedirector`: always `None` (not applicable).
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedPortRedirector;

impl UnsupportedPortRedirector {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl PortRedirector for UnsupportedPortRedirector {
    fn is_active(&self) -> Option<bool> {
        None
    }

    /// The proxy doesn't run on unsupported platforms, so the loopback-probe
    /// default would be meaningless - report "not probed".
    fn foreign_web_listener(&self) -> Option<bool> {
        None
    }
}

/// Stub libvips probe for unsupported OSes: never checks.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedLibvipsProbe;

impl UnsupportedLibvipsProbe {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl LibvipsProbe for UnsupportedLibvipsProbe {
    fn libvips_found(&self) -> Option<bool> {
        None
    }
}

/// Stub proxy source for unsupported OSes: never reads anything.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedSystemProxySource;

impl UnsupportedSystemProxySource {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl SystemProxySource for UnsupportedSystemProxySource {
    fn kind(&self) -> ProxySource {
        ProxySource::None
    }

    fn read(&self) -> Option<SystemProxy> {
        None
    }
}

/// The POSIX locale environment of this process (`LC_ALL`, `LC_MESSAGES`,
/// `LANG`) resolved by [`locale_from_env`].
fn env_locale() -> Option<String> {
    let read = |key: &str| std::env::var(key).ok();
    locale_from_env(
        read("LC_ALL").as_deref(),
        read("LC_MESSAGES").as_deref(),
        read("LANG").as_deref(),
    )
}

/// Locale source for unsupported OSes: the POSIX locale environment only.
#[derive(Debug, Default, Clone, Copy)]
pub struct UnsupportedLocaleSource;

impl UnsupportedLocaleSource {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl LocaleSource for UnsupportedLocaleSource {
    fn preferred_locale(&self) -> Option<String> {
        env_locale()
    }
}

/// Always refuses: there is no tree copy for this OS yet.
pub fn tree_copy_command(_: &Path, _: &Path) -> Result<TreeCopyCommand, PlatformError> {
    Err(PlatformError::Unsupported {
        operation: ops::COPY_TREE,
    })
}
