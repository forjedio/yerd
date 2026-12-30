//! Stub-only test: every trait method returns `Unsupported` on
//! non-Linux, non-macOS targets (Phase 1: Windows).

#![cfg(not(any(target_os = "linux", target_os = "macos")))]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::net::{Ipv4Addr, SocketAddr};

mod common;

use yerd_core::AppKind;
use yerd_platform::{
    pure::external_app::spec_for, ActiveAppLauncher, ActivePaths, ActivePortBinder,
    ActiveResolverInstaller, ActiveSystemOpener, ActiveTerminalLauncher, ActiveTrustStore,
    AppLauncher, DetectedApp, LaunchTarget, Paths, PlatformError, PortBinder, ResolverInstaller,
    SystemOpener, TerminalLauncher, TrustStore,
};

use common::random_fingerprint;

fn loopback(port: u16) -> SocketAddr {
    SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), port)
}

#[test]
fn paths_resolve_unsupported() {
    let err = ActivePaths.resolve().unwrap_err();
    assert!(matches!(err, PlatformError::Unsupported { .. }));
}

#[test]
fn trust_store_unsupported() {
    let ts = ActiveTrustStore;
    let fp = random_fingerprint(0xCC);
    assert!(matches!(
        ts.install_system("p", &fp).unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
    assert!(matches!(
        ts.uninstall_system(&fp).unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
    assert!(matches!(
        ts.is_present_system(&fp).unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
    assert!(matches!(
        ts.install_firefox_nss(std::path::Path::new("/ca.pem"))
            .unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
    assert!(matches!(
        ts.uninstall_firefox_nss().unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
    assert!(matches!(
        ts.browser_ca_trust(&fp).unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
}

#[test]
fn resolver_unsupported() {
    let r = ActiveResolverInstaller;
    assert!(matches!(
        r.install("test", loopback(53)).unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
    assert!(matches!(
        r.uninstall("test").unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
    assert!(matches!(
        r.is_installed("test", "127.0.0.1:1053".parse().unwrap())
            .unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
    assert!(matches!(
        r.resolver_target("test").unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
    assert!(matches!(
        r.yerd_resolvers("127.0.0.1:1053".parse().unwrap())
            .unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
    assert!(r.lookup("yerd-resolver-probe.test").is_none());
}

#[test]
fn terminal_launcher_unsupported() {
    assert!(matches!(
        ActiveTerminalLauncher
            .open_terminal(std::path::Path::new("/srv/site"))
            .unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
}

#[test]
fn ide_launcher_unsupported() {
    let launcher = ActiveAppLauncher;
    assert!(launcher.detect(AppKind::Editor).is_empty());
    assert!(launcher.detect(AppKind::Terminal).is_empty());
    assert!(launcher.desktop_apps().is_empty());
    assert!(launcher
        .custom(AppKind::Editor, "/Applications/Nova.app", "Nova")
        .is_none());
    for id in ["vscode", "kitty"] {
        let app = DetectedApp::known(
            spec_for(id).unwrap(),
            LaunchTarget::Cli(std::path::PathBuf::from("/usr/bin/app")),
        );
        assert!(matches!(
            launcher
                .launch(&app, std::path::Path::new("/srv/site"))
                .unwrap_err(),
            PlatformError::Unsupported { .. }
        ));
    }
}

#[test]
fn system_opener_unsupported() {
    assert!(matches!(
        ActiveSystemOpener
            .open_path(std::path::Path::new("/srv/site"))
            .unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
}

#[test]
fn port_binder_unsupported() {
    let b = ActivePortBinder;
    assert!(matches!(
        b.bind(0).unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
    assert!(matches!(
        b.bind_pair(false, (0, 0), (0, 0)).unwrap_err(),
        PlatformError::Unsupported { .. }
    ));
}

#[test]
fn process_table_reports_nothing() {
    use yerd_platform::{ActiveProcessTable, ProcessTable};
    let table = ActiveProcessTable::new();

    assert_eq!(table.command_line(std::process::id()), None);
    assert!(!table.is_alive(std::process::id()));
    table.signal_group(std::process::id(), false);
}

#[test]
fn libvips_probe_is_unchecked() {
    use yerd_platform::{ActiveLibvipsProbe, LibvipsProbe};
    assert_eq!(ActiveLibvipsProbe.libvips_found(), None);
}

#[test]
fn system_proxy_source_reads_nothing() {
    use yerd_platform::{ActiveSystemProxySource, SystemProxySource};
    assert_eq!(ActiveSystemProxySource::new().read(), None);
}

#[test]
fn locale_source_reads_without_panicking() {
    use yerd_platform::{ActiveLocaleSource, LocaleSource};
    let _ = ActiveLocaleSource::new().preferred_locale();
}
