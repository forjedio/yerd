//! OS abstraction layer for Yerd.
//!
//! The core traits live here - [`Paths`], [`TrustStore`], [`ResolverInstaller`],
//! [`PortBinder`], [`PortRedirector`], [`TerminalLauncher`], [`AppLauncher`],
//! [`SystemOpener`], and [`ProcessTable`] - each with a single thin
//! implementation per OS selected by `#[cfg(target_os = ...)]`. macOS and Linux
//! ship in Phase 1;
//! Windows compiles against the [`os::unsupported`] stub that returns
//! [`PlatformError::Unsupported`] for every method.
//!
//! ## Privilege boundary
//!
//! `yerd-platform` is unprivileged library code. Operations that need root
//! return [`PlatformError::NeedsHelper`]. The typed [`HelperInvocation`]
//! enum carries the request to the `yerd-helper` binary (a separate crate)
//! for execution. The OS impls never spawn the helper themselves - a
//! privileged caller owns the `Command::new(...)` call: the daemon for its
//! own setup, or the `yerd elevate` CLI when run under `sudo`.
//!
//! ## Purity
//!
//! Decision logic that does not need OS interaction lives in the
//! [`pure`] module and is fully unit-tested in-memory.

#![forbid(unsafe_code)]

pub mod detect;
pub mod error;
pub mod external_app;
pub mod helper;
pub mod import_fs;
pub mod install_mode;
pub mod lan_ip;
pub mod libvips;
pub mod locale;
pub mod metrics;
pub mod node;
pub mod nss_exec;
pub mod opener;
pub mod paths;
pub mod port_binder;
pub mod port_redirect;
pub mod process_table;
pub mod pure;
pub mod resolver;
pub mod system_proxy;
pub mod terminal;
pub mod tool_root;
pub mod tree_copy;
pub mod trust_store;

mod os;

pub use detect::{gather_project_signals, FsSignalSource, ProjectSignalSource};
pub use error::{
    BindPairErrorReason, IdeErrorReason, OpenErrorReason, PlatformError, ResolverErrorReason,
    TerminalErrorReason, TrustStoreErrorReason,
};
pub use external_app::{
    available_apps, open_with_preference, AppLauncher, FakeAppLauncher, LaunchOutcome,
};
pub use helper::{ArgvParseError, HelperInvocation};
pub use import_fs::{DirEntryInfo, EntryKind, FakeImportFs, FsImportFs, ImportFs, ReadOutcome};
pub use lan_ip::{ActiveLanIpProvider, FakeLanIpProvider, LanIpProvider};
pub use libvips::{FakeLibvipsProbe, LibvipsProbe};
pub use locale::{FakeLocaleSource, LocaleSource};
pub use metrics::SystemMetrics;
pub use opener::{FakeSystemOpener, SystemOpener};
pub use paths::{Paths, PlatformDirs};
pub use port_binder::{BoundPort, PortBinder, PortPair};
pub use port_redirect::PortRedirector;
pub use process_table::{FakeProcessTable, ProcessTable, RecordedSignal};
pub use pure::external_app::{AppRef, DesktopApp, DetectedApp, LaunchTarget};
pub use resolver::{FakeResolverInstaller, InstalledResolver, ResolverInstaller};
pub use system_proxy::{FakeSystemProxySource, SystemProxySource};
pub use terminal::{FakeTerminalLauncher, TerminalLauncher};
pub use tool_root::{single_top_level_dir, RootDirError};
pub use tree_copy::{tree_copy_command, TreeCopyCommand};
pub use trust_store::{
    BrowserCaTrust, CaFingerprint, FingerprintParseError, NssFailure, NssOutcome, TrustStore,
};

pub use os::active::{
    ActiveAppLauncher, ActiveLibvipsProbe, ActiveLocaleSource, ActivePaths, ActivePortBinder,
    ActivePortRedirector, ActiveProcessTable, ActiveResolverInstaller, ActiveSystemMetrics,
    ActiveSystemOpener, ActiveSystemProxySource, ActiveTerminalLauncher, ActiveTrustStore,
};
