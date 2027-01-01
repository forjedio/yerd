//! Per-OS implementations selected by `#[cfg(target_os = ...)]`.
//!
//! Exactly one of `linux`, `macos`, or `unsupported` is active per build.
//! The `active` re-export below is the entry point used by `lib.rs`.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod unix;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod unsupported;

pub(crate) mod active {
    //! Type aliases for the currently-active OS implementation.

    #[cfg(target_os = "linux")]
    pub use super::linux::{
        tree_copy_command, LinuxAppLauncher as ActiveAppLauncher,
        LinuxLibvipsProbe as ActiveLibvipsProbe, LinuxLocaleSource as ActiveLocaleSource,
        LinuxPaths as ActivePaths, LinuxPortBinder as ActivePortBinder,
        LinuxPortRedirector as ActivePortRedirector, LinuxProcessTable as ActiveProcessTable,
        LinuxResolverInstaller as ActiveResolverInstaller,
        LinuxSystemMetrics as ActiveSystemMetrics, LinuxSystemOpener as ActiveSystemOpener,
        LinuxSystemProxySource as ActiveSystemProxySource,
        LinuxTerminalLauncher as ActiveTerminalLauncher, LinuxTrustStore as ActiveTrustStore,
    };

    #[cfg(target_os = "macos")]
    pub use super::macos::{
        tree_copy_command, MacosAppLauncher as ActiveAppLauncher,
        MacosLibvipsProbe as ActiveLibvipsProbe, MacosLocaleSource as ActiveLocaleSource,
        MacosPaths as ActivePaths, MacosPortBinder as ActivePortBinder,
        MacosPortRedirector as ActivePortRedirector, MacosProcessTable as ActiveProcessTable,
        MacosResolverInstaller as ActiveResolverInstaller,
        MacosSystemMetrics as ActiveSystemMetrics, MacosSystemOpener as ActiveSystemOpener,
        MacosSystemProxySource as ActiveSystemProxySource,
        MacosTerminalLauncher as ActiveTerminalLauncher, MacosTrustStore as ActiveTrustStore,
    };

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    pub use super::unsupported::{
        tree_copy_command, UnsupportedAppLauncher as ActiveAppLauncher,
        UnsupportedLibvipsProbe as ActiveLibvipsProbe,
        UnsupportedLocaleSource as ActiveLocaleSource, UnsupportedPaths as ActivePaths,
        UnsupportedPortBinder as ActivePortBinder,
        UnsupportedPortRedirector as ActivePortRedirector,
        UnsupportedProcessTable as ActiveProcessTable,
        UnsupportedResolverInstaller as ActiveResolverInstaller,
        UnsupportedSystemMetrics as ActiveSystemMetrics,
        UnsupportedSystemOpener as ActiveSystemOpener,
        UnsupportedSystemProxySource as ActiveSystemProxySource,
        UnsupportedTerminalLauncher as ActiveTerminalLauncher,
        UnsupportedTrustStore as ActiveTrustStore,
    };
}
