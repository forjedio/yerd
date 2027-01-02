//! macOS implementations of the host-platform traits.
//!
//! `Paths` uses `directories` for `config`/`data`/`cache`; `state`
//! coincides with `data` on macOS (no XDG state distinction); `runtime`
//! is a deterministic `/tmp/yerd-$UID` directory (see `resolve` for why
//! it is not `std::env::temp_dir()`).
//!
//! `TrustStore::is_present_system` enumerates the default Keychain
//! search list (which includes `/Library/Keychains/System.keychain`)
//! via `security-framework` and matches certificates by SHA-256 over
//! their DER body. Privileged ops return `NeedsHelper`. `bind_pair`
//! has its own copy of the impl (the Linux one is `#[cfg]`-gated to
//! Linux); the shared decision logic lives in `pure::port_plan`.

#![allow(clippy::similar_names)]

use std::fs;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::Command;

use directories::ProjectDirs;

use crate::error::ops;
use crate::external_app::{launch_error, AppLauncher};
use crate::libvips::LibvipsProbe;
use crate::locale::LocaleSource;
use crate::metrics::SystemMetrics;
use crate::opener::SystemOpener;
use crate::os::unix::{
    capture_stdout_with_timeout, detached, executable_in_directories, file_names_in, group_exists,
    lookup_host, process_exists, read_optional, signal_process_group, spawn_and_check,
    DEFAULT_STARTUP_WINDOW,
};
use crate::paths::{Paths, PlatformDirs};
use crate::port_binder::{BoundPort, PortBinder, PortPair};
use crate::port_redirect::{
    loopback_port_reachable, loopback_redirect_reaches_proxy, PortRedirector,
};
use crate::process_table::ProcessTable;
use crate::pure::external_app::{
    bundle_exec_command, ide_cli_candidates_macos, mac_app_name_matches, mac_application_locations,
    mac_custom_terminal_launch, spec_for, specs_for, AppRef, AppSpec, DesktopApp, DetectedApp,
    LaunchTarget, MacLaunch, Os,
};
use crate::pure::libvips;
use crate::pure::locale::{is_neutral_locale, locale_from_env, parse_apple_languages};
use crate::pure::system_proxy::{parse_scutil_proxy, MacProxySettings};
use crate::pure::{
    launchd_ports, pem_match, pf_anchor, port_plan, process_signal, ps_metrics, resolver_file,
};
use crate::resolver::{InstalledResolver, ResolverInstaller};
use crate::system_proxy::SystemProxySource;
use crate::terminal::TerminalLauncher;
use crate::tree_copy::TreeCopyCommand;
use crate::trust_store::{BrowserCaTrust, CaFingerprint, NssOutcome, TrustStore};
use crate::{
    BindPairErrorReason, OpenErrorReason, PlatformError, ResolverErrorReason, TerminalErrorReason,
    TrustStoreErrorReason,
};
use yerd_core::external_app::{classify_custom_target, CustomTarget};
use yerd_core::network::{ProxySource, SystemProxy};
use yerd_core::AppKind;

/// macOS terminal launcher.
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosTerminalLauncher;

impl MacosTerminalLauncher {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl TerminalLauncher for MacosTerminalLauncher {
    /// Hand the directory straight to Terminal.app, which opens a new window
    /// with the folder as the login shell's working directory.
    ///
    /// The obvious alternative - writing a throwaway `.command` script and
    /// `open`ing it - is what a shipped build used to do, and it leaks: Terminal
    /// echoes the script's full temp path into the fresh window and stamps the
    /// launcher's filename into the window title. Passing the directory leaves
    /// the window as clean as one opened by hand.
    fn open_terminal(&self, path: &Path) -> Result<(), PlatformError> {
        let mut command = Command::new("/usr/bin/open");
        command.arg("-a").arg("Terminal").arg(path);
        wait_and_check(&mut command, "/usr/bin/open").map_err(|source| PlatformError::Terminal {
            reason: TerminalErrorReason::OpenTerminal(source),
        })
    }
}

/// macOS editor and terminal launcher: a CLI on `PATH` when the app has one,
/// otherwise the app bundle found in the standard application roots.
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosAppLauncher;

impl MacosAppLauncher {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

fn executable_in_path(name: &str) -> Option<PathBuf> {
    if let Some(paths) = std::env::var_os("PATH") {
        if let Some(executable) = executable_in_directories(name, std::env::split_paths(&paths)) {
            return Some(executable);
        }
    }

    let home = std::env::var_os("HOME").map(PathBuf::from);
    executable_in_directories(name, ide_cli_candidates_macos(home.as_deref()))
}

fn application_locations() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    application_locations_from_home(home.as_deref())
}

fn application_locations_from_home(home: Option<&Path>) -> Vec<PathBuf> {
    mac_application_locations(home)
}

fn app_cli(spec: &AppSpec) -> Option<PathBuf> {
    spec.mac
        .map_or(&[][..], |mac| mac.cli_names)
        .iter()
        .find_map(|name| executable_in_path(name))
}

/// How deep the bundle scan descends below an application root. Three levels
/// reach the `JetBrains` Toolbox layout, `apps/PhpStorm/ch-0/PhpStorm.app`.
const APPLICATION_SCAN_DEPTH: u8 = 3;

/// Recursive `read_dir` over one application root, replacing the old Spotlight
/// query so detection also works with `mdutil -i off`.
///
/// `wanted` is the set of app ids still unresolved by the CLI lookup; only those
/// are matched, and the walk stops as soon as all of them are found.
///
/// `path.is_dir()` follows symlinks on purpose: nix-darwin populates
/// `~/Applications/Nix Apps` with links, and the unfollowed entry type would
/// skip every one. A `*.app` is matched but never descended into, which keeps
/// the walk bounded on a large `/Applications`.
fn application_bundles_in(
    directory: &Path,
    depth: u8,
    wanted: &[&'static str],
    found: &mut Vec<(&'static str, PathBuf)>,
) {
    if found.len() == wanted.len() {
        return;
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        if let Some(stem) = name.strip_suffix(".app") {
            match_application_bundle(&path, stem, wanted, found);
        } else if depth > 0 {
            application_bundles_in(&path, depth - 1, wanted, found);
        }
        if found.len() == wanted.len() {
            return;
        }
    }
}

fn match_application_bundle(
    path: &Path,
    stem: &str,
    wanted: &[&'static str],
    found: &mut Vec<(&'static str, PathBuf)>,
) {
    for id in wanted {
        if found.iter().any(|(found_id, _)| found_id == id) {
            continue;
        }
        if mac_app_name_matches(id, stem) {
            found.push((id, path.to_path_buf()));
            break;
        }
    }
}

fn detected_applications(wanted: &[&'static str]) -> Vec<(&'static str, PathBuf)> {
    let mut found = Vec::new();
    for root in application_locations() {
        application_bundles_in(&root, APPLICATION_SCAN_DEPTH, wanted, &mut found);
        if found.len() == wanted.len() {
            break;
        }
    }
    found
}

/// macOS system-default opener.
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosSystemOpener;

impl MacosSystemOpener {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

/// Run a command that is expected to exit promptly and report its status.
/// Only used for `/usr/bin/open`, which returns as soon as it has handed the
/// request to `LaunchServices`; a long-lived launcher goes through
/// [`spawn_and_check`] instead.
fn wait_and_check(command: &mut Command, program: &str) -> io::Result<()> {
    let output = command.output()?;
    if output.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "{program} exited with {}",
            output.status
        )))
    }
}

impl SystemOpener for MacosSystemOpener {
    fn open_path(&self, path: &Path) -> Result<(), PlatformError> {
        let mut command = Command::new("/usr/bin/open");
        command.arg(path);
        wait_and_check(&mut command, "/usr/bin/open").map_err(|source| PlatformError::SystemOpen {
            reason: OpenErrorReason::Launch {
                program: "/usr/bin/open".to_owned(),
                source,
            },
        })
    }
}

/// Two-pass detection: resolve every spec's CLI target first, then hand only the
/// ids that are still unresolved to `scan`. When `PATH` already covers every
/// installed app, `scan` is never called and detection touches no application
/// root at all. Both halves are parameters so a test can drive them without an
/// installed app or a mutated environment.
fn detect_apps<C, S>(kind: AppKind, cli: C, scan: S) -> Vec<DetectedApp>
where
    C: Fn(&AppSpec) -> Option<PathBuf>,
    S: FnOnce(&[&'static str]) -> Vec<(&'static str, PathBuf)>,
{
    let specs = specs_for(kind, Os::Macos);
    let cli_targets: Vec<Option<PathBuf>> = specs.iter().map(|spec| cli(spec)).collect();
    let unresolved: Vec<&'static str> = specs
        .iter()
        .zip(&cli_targets)
        .filter(|(_, target)| target.is_none())
        .map(|(spec, _)| spec.id)
        .collect();
    let applications = if unresolved.is_empty() {
        Vec::new()
    } else {
        scan(&unresolved)
    };

    specs
        .into_iter()
        .zip(cli_targets)
        .filter_map(|(spec, target)| {
            let launch = if let Some(executable) = target {
                LaunchTarget::Cli(executable)
            } else {
                let bundle = applications
                    .iter()
                    .find(|(found, _)| *found == spec.id)
                    .map(|(_, path)| path.clone())?;
                LaunchTarget::Application(bundle)
            };
            Some(DetectedApp::known(spec, launch))
        })
        .collect()
}

/// How a bundle is launched: the catalogue row's mode for a known app or for a
/// custom terminal bundle that matches a catalogue terminal, else `open -a`.
fn mac_launch(app: &DetectedApp) -> MacLaunch {
    match (&app.id, app.kind, &app.launch) {
        (AppRef::Known(id), _, _) => spec_for(id)
            .and_then(|spec| spec.mac)
            .map_or(MacLaunch::OpenFolder, |mac| mac.launch),
        (AppRef::Custom(_), AppKind::Terminal, LaunchTarget::Application(bundle)) => {
            mac_custom_terminal_launch(bundle)
        }
        (AppRef::Custom(_), _, _) => MacLaunch::OpenFolder,
    }
}

impl AppLauncher for MacosAppLauncher {
    fn detect(&self, kind: AppKind) -> Vec<DetectedApp> {
        detect_apps(kind, app_cli, detected_applications)
    }

    fn custom(&self, kind: AppKind, target: &str, name: &str) -> Option<DetectedApp> {
        match classify_custom_target(target)? {
            CustomTarget::Bundle(bundle) if Path::new(bundle).is_dir() => Some(
                DetectedApp::custom(kind, target, name, LaunchTarget::Application(bundle.into())),
            ),
            CustomTarget::Bundle(_) | CustomTarget::DesktopId(_) => None,
        }
    }

    fn desktop_apps(&self) -> Vec<DesktopApp> {
        Vec::new()
    }

    fn launch(&self, app: &DetectedApp, dir: &Path) -> Result<(), PlatformError> {
        let started = match &app.launch {
            LaunchTarget::Cli(executable) => {
                let program = executable.to_string_lossy().into_owned();
                let mut command = Command::new(executable);
                command.arg(dir).current_dir(dir);
                spawn_and_check(detached(&mut command), &program, DEFAULT_STARTUP_WINDOW)
            }
            LaunchTarget::Application(bundle) => match mac_launch(app) {
                MacLaunch::BundleExec { exe, args } => {
                    let (program, argv) = bundle_exec_command(bundle, exe, args, dir);
                    let name = program.to_string_lossy().into_owned();
                    let mut command = Command::new(&program);
                    command.args(argv).current_dir(dir);
                    spawn_and_check(detached(&mut command), &name, DEFAULT_STARTUP_WINDOW)
                }
                MacLaunch::OpenFolder => {
                    let mut command = Command::new("/usr/bin/open");
                    command.arg("-a").arg(bundle).arg(dir);
                    wait_and_check(&mut command, "/usr/bin/open")
                }
            },
        };
        started.map_err(|source| launch_error(app, source))
    }
}

/// macOS `Paths` implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosPaths;

impl MacosPaths {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Paths for MacosPaths {
    fn resolve(&self) -> Result<PlatformDirs, PlatformError> {
        let pd = ProjectDirs::from("io", "yerd", "Yerd").ok_or(PlatformError::MissingHomeDir)?;
        let config = pd.config_dir().to_path_buf();
        let data = pd.data_dir().to_path_buf();
        let cache = pd.cache_dir().to_path_buf();
        let state = data.clone();

        // No XDG_RUNTIME_DIR on macOS. Use a deterministic, uid-derived
        // `/tmp/yerd-$UID` (matching Linux's XDG-less fallback) rather than
        // `std::env::temp_dir()` (`$TMPDIR` = a per-session `/var/folders/…`
        // path). Determinism is load-bearing: `yerd elevate`, running as root
        // under `osascript`/`sudo`, must reconstruct this socket path from
        // `SUDO_UID` alone (see `bin/yerd/src/elevate.rs::user_socket_candidates`),
        // and it cannot read another user's `$TMPDIR` without privileged FFI
        // (forbidden in this workspace). The daemon and GUI both resolve via
        // this same function, so they always agree on the path.
        //
        // Trade-off: `/tmp` is world-traversable + sticky, so a hostile local
        // uid could pre-create `/tmp/yerd-$UID` to make the daemon's
        // fail-closed `secure_fs::create_private_dir` (0o700, owner-checked)
        // refuse to start - the same DoS surface the Linux fallback already
        // accepts. Caller must still set mode 0o700.
        //
        // Sandbox caveat: this works because the GUI `.app` is unsigned and
        // unsandboxed, so it shares the user's `/tmp` namespace with a
        // terminal-launched daemon. If the app is ever signed + sandboxed,
        // `temp_dir()`/`/tmp` access becomes a container path and GUI↔daemon
        // IPC over this socket would break - revisit then.
        let uid = read_real_uid().unwrap_or(0);
        let runtime = PathBuf::from(format!("/tmp/yerd-{uid}"));

        Ok(PlatformDirs {
            config,
            data,
            state,
            cache,
            runtime,
        })
    }
}

/// Read the real UID via `/usr/bin/id -u`, which is present on every macOS
/// install. `std::process::Command` is acceptable here because (a) the input is
/// constant, (b) the output is parsed as a `u32`, (c) no privilege boundary is
/// crossed.
///
/// **The path must be absolute.** When the daemon is launched by
/// launchd/SMAppService its `PATH` is minimal and need not contain `/usr/bin`,
/// so a bare `id` would fail to exec → `None` → the caller's `unwrap_or(0)` would
/// silently bind the socket under `/tmp/yerd-0` while the GUI (full login `PATH`)
/// resolves `/tmp/yerd-$realuid` - the daemon then looks "unreachable" though it
/// is healthy. Matching the `/bin/ps` call below keeps this deterministic under
/// the service manager's stripped environment.
fn read_real_uid() -> Option<u32> {
    let out = std::process::Command::new("/usr/bin/id")
        .arg("-u")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8(out.stdout).ok()?;
    s.trim().parse().ok()
}

/// macOS `TrustStore` implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosTrustStore;

impl MacosTrustStore {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl TrustStore for MacosTrustStore {
    fn install_system(&self, _: &str, _: &CaFingerprint) -> Result<(), PlatformError> {
        Err(PlatformError::NeedsHelper {
            operation: ops::INSTALL_CA,
        })
    }

    fn uninstall_system(&self, _: &CaFingerprint) -> Result<(), PlatformError> {
        Err(PlatformError::NeedsHelper {
            operation: ops::UNINSTALL_CA,
        })
    }

    fn is_present_system(&self, fp: &CaFingerprint) -> Result<bool, PlatformError> {
        use security_framework::item::{ItemClass, ItemSearchOptions, Reference, SearchResult};

        let mut opts = ItemSearchOptions::new();
        opts.class(ItemClass::certificate());
        opts.load_refs(true);
        opts.limit(10_000);

        let results = opts.search().map_err(|e| PlatformError::TrustStore {
            reason: TrustStoreErrorReason::SystemApi(e.to_string()),
        })?;

        for result in results {
            if let SearchResult::Ref(Reference::Certificate(cert)) = result {
                let der = cert.to_der();
                if pem_match::sha256(&der) == *fp.as_bytes() {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn is_trusted(&self, ca_path: &Path, _fp: &CaFingerprint) -> Result<bool, PlatformError> {
        use security_framework::certificate::SecCertificate;
        use security_framework::trust_settings::{
            Domain, TrustSettings, TrustSettingsForCertificate,
        };

        // Read the cert's *stored trust settings* in the user and admin domains,
        // NOT `security verify-cert`. verify-cert reflects `trustd`'s effective
        // evaluation, which is cached and can serve a stale "trusted" result
        // after the trust setting is removed (observed: it survives even
        // `killall trustd`). Reading the settings store reflects the actual
        // configuration immediately. The `Ok(None)`-means-trust ambiguity the
        // crate documents only applies to Apple's built-in *system-store* roots;
        // a cert we trust via `set_trust_settings_always` / `add-trusted-cert
        // -r trustRoot` reads back as `Some(TrustRoot)`, so `None`/not-found here
        // unambiguously means "not trusted in this domain".
        let pem = fs::read(ca_path).map_err(|source| PlatformError::Io {
            path: ca_path.to_path_buf(),
            source,
        })?;
        let der = pem_match::first_cert_der(&pem).ok_or_else(|| PlatformError::TrustStore {
            reason: TrustStoreErrorReason::SystemApi("CA PEM has no certificate".to_owned()),
        })?;
        let cert = SecCertificate::from_der(&der).map_err(|e| PlatformError::TrustStore {
            reason: TrustStoreErrorReason::SystemApi(format!("parse CA der: {e}")),
        })?;

        let trusted_in = |domain: Domain| -> Result<bool, PlatformError> {
            match TrustSettings::new(domain).tls_trust_settings_for_certificate(&cert) {
                // The presence of a (non-Deny) trust record means we trusted this
                // CA. Crucially, `set_trust_settings_always` / `add-trusted-cert
                // -r trustRoot` write an *empty* settings array ("always trust as
                // root"), which this API surfaces as `Ok(None)` (its loop over the
                // empty array never runs) - so `Ok(None)` here means **trusted**,
                // not untrusted. The function only ever yields `Some(TrustRoot)`,
                // `Some(TrustAsRoot)`, `Some(Deny)`, or `None` (it filters
                // Unspecified/Invalid to `None`), so an explicit SSL `Deny` is the
                // only "has a record but not trusted" case.
                Ok(Some(TrustSettingsForCertificate::Deny)) => Ok(false),
                Ok(_) => Ok(true),
                // errSecItemNotFound (-25300): no record for this cert in this
                // domain → not trusted there (treat as `false`, don't propagate).
                Err(e) if e.code() == -25300 => Ok(false),
                Err(e) => Err(PlatformError::TrustStore {
                    reason: TrustStoreErrorReason::SystemApi(format!("trust settings: {e}")),
                }),
            }
        };
        Ok(trusted_in(Domain::User)? || trusted_in(Domain::Admin)?)
    }

    fn install_firefox_nss(&self, ca_path: &Path) -> Result<NssOutcome, PlatformError> {
        Ok(crate::nss_exec::real_install(ca_path))
    }

    fn uninstall_firefox_nss(&self) -> Result<NssOutcome, PlatformError> {
        Ok(crate::nss_exec::real_uninstall())
    }

    fn browser_ca_trust(&self, fp: &CaFingerprint) -> Result<BrowserCaTrust, PlatformError> {
        Ok(crate::nss_exec::real_browser_trust(fp))
    }

    /// Enumerates the system root keychains **in-process** via
    /// `security-framework` (no `security` subprocess, so a launchd-stripped
    /// PATH can't silently defeat it). The result is a superset baseline: it
    /// applies no trust-settings filtering and does not see login/profile
    /// roots, which is acceptable for a local dev tool.
    fn system_root_bundle(&self) -> Result<Option<String>, PlatformError> {
        use security_framework::item::{ItemClass, ItemSearchOptions, Reference, SearchResult};
        use security_framework::os::macos::item::ItemSearchOptionsExt;
        use security_framework::os::macos::keychain::SecKeychain;

        const ROOT_KEYCHAINS: [&str; 2] = [
            "/System/Library/Keychains/SystemRootCertificates.keychain",
            "/Library/Keychains/System.keychain",
        ];

        let keychains: Vec<SecKeychain> = ROOT_KEYCHAINS
            .iter()
            .filter_map(|p| SecKeychain::open(p).ok())
            .collect();
        if keychains.is_empty() {
            return Ok(None);
        }

        let mut opts = ItemSearchOptions::new();
        opts.class(ItemClass::certificate());
        opts.keychains(&keychains);
        opts.load_refs(true);
        opts.limit(10_000);

        let results = match opts.search() {
            Ok(r) => r,
            Err(e) if e.code() == -25300 => return Ok(None),
            Err(e) => {
                return Err(PlatformError::TrustStore {
                    reason: TrustStoreErrorReason::SystemApi(e.to_string()),
                })
            }
        };

        let mut pem = String::new();
        for result in results {
            if let SearchResult::Ref(Reference::Certificate(cert)) = result {
                pem.push_str(&pem_match::der_to_pem(&cert.to_der()));
                if !pem.ends_with('\n') {
                    pem.push('\n');
                }
            }
        }
        if pem.trim().is_empty() {
            Ok(None)
        } else {
            Ok(Some(pem))
        }
    }
}

/// macOS `ResolverInstaller` implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosResolverInstaller;

impl MacosResolverInstaller {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl ResolverInstaller for MacosResolverInstaller {
    fn install(&self, tld: &str, _addr: SocketAddr) -> Result<(), PlatformError> {
        if tld.is_empty() {
            return Err(PlatformError::Resolver {
                reason: ResolverErrorReason::TldEmpty,
            });
        }
        Err(PlatformError::NeedsHelper {
            operation: ops::INSTALL_RESOLVER,
        })
    }

    fn uninstall(&self, tld: &str) -> Result<(), PlatformError> {
        if tld.is_empty() {
            return Err(PlatformError::Resolver {
                reason: ResolverErrorReason::TldEmpty,
            });
        }
        Err(PlatformError::NeedsHelper {
            operation: ops::UNINSTALL_RESOLVER,
        })
    }

    fn is_installed(&self, tld: &str, addr: SocketAddr) -> Result<bool, PlatformError> {
        if tld.is_empty() {
            return Err(PlatformError::Resolver {
                reason: ResolverErrorReason::TldEmpty,
            });
        }
        let path = resolver_file_path(tld);
        let Ok(text) = fs::read_to_string(&path) else {
            return Ok(false);
        };
        // Require the file to actually point at the daemon's DNS responder
        // (nameserver AND port). A bare `nameserver 127.0.0.1` left by Valet/Herd
        // or an older Yerd defaults to port 53 - where nothing listens - so it
        // must read as NOT installed and get rewritten with the right port.
        Ok(resolver_file::matches(&text, addr))
    }

    fn resolver_target(&self, tld: &str) -> Result<Option<SocketAddr>, PlatformError> {
        if tld.is_empty() {
            return Err(PlatformError::Resolver {
                reason: ResolverErrorReason::TldEmpty,
            });
        }
        Ok(fs::read_to_string(resolver_file_path(tld))
            .ok()
            .and_then(|text| resolver_file::target(&text)))
    }

    /// Yerd's files are the ones carrying its marker comment, whatever they
    /// point at, plus unmarked ones (written before the marker) that point at
    /// `addr`. Fails when `/etc/resolver` exists but can't be listed, or a
    /// file in it can't be read, rather than reporting it as absent.
    fn yerd_resolvers(&self, addr: SocketAddr) -> Result<Vec<InstalledResolver>, PlatformError> {
        let mut names = file_names_in(Path::new(RESOLVER_DIR))?;
        names.sort();
        let mut found = Vec::new();
        for tld in names {
            let path = resolver_file_path(&tld);
            if read_optional(&path)?.is_some_and(|text| resolver_file::is_yerd_owned(&text, addr)) {
                found.push(InstalledResolver { tld, path });
            }
        }
        Ok(found)
    }

    fn lookup(&self, host: &str) -> Option<Vec<std::net::IpAddr>> {
        lookup_host(host)
    }
}

const RESOLVER_DIR: &str = "/etc/resolver";

fn resolver_file_path(tld: &str) -> PathBuf {
    PathBuf::from(format!("{RESOLVER_DIR}/{tld}"))
}

/// macOS `PortBinder` implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosPortBinder;

impl MacosPortBinder {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

fn bind_at(ip: Ipv4Addr, port: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind(SocketAddr::from((ip, port)))
}

fn bind_loopback(port: u16) -> std::io::Result<TcpListener> {
    bind_at(Ipv4Addr::LOCALHOST, port)
}

impl PortBinder for MacosPortBinder {
    fn bind(&self, port: u16) -> Result<BoundPort, PlatformError> {
        bind_loopback(port)
            .map(|listener| BoundPort { listener })
            .map_err(|source| PlatformError::Bind { port, source })
    }

    fn bind_pair(
        &self,
        lan: bool,
        desired: (u16, u16),
        fallback: (u16, u16),
    ) -> Result<PortPair, PlatformError> {
        bind_pair_impl(lan, desired, fallback)
    }
}

/// macOS uses the M2 LAN strategy: even in LAN mode the daemon binds the rootless
/// ports on `0.0.0.0`, and the LAN port forwarder (installed by `yerd elevate lan`)
/// carries inbound 80/443 to `<lan_ip>:<rootless>`. So `lan` here only widens the
/// bind address; the privileged-port redirect is a separate concern.
///
/// The daemon must never hold a privileged port directly, so a privileged
/// `desired` pair is replaced by `fallback` before any bind is attempted (see
/// [`port_plan::strip_privileged_desired`]). This keeps the daemon deterministically
/// on the rootless ports the forwarder targets, regardless of whether a privileged
/// bind would have been permitted.
fn bind_pair_impl(
    lan: bool,
    desired: (u16, u16),
    fallback: (u16, u16),
) -> Result<PortPair, PlatformError> {
    let desired = port_plan::strip_privileged_desired(desired, fallback);
    let ip = if lan {
        Ipv4Addr::UNSPECIFIED
    } else {
        Ipv4Addr::LOCALHOST
    };
    let http_attempt = bind_at(ip, desired.0);
    let https_attempt = bind_at(ip, desired.1);

    let http_outcome = http_attempt
        .as_ref()
        .map(|_| ())
        .map_err(std::io::Error::kind);
    let https_outcome = https_attempt
        .as_ref()
        .map(|_| ())
        .map_err(std::io::Error::kind);

    match port_plan::classify_desired(http_outcome, https_outcome) {
        port_plan::DesiredPairAction::KeepDesired => Ok(PortPair {
            http: BoundPort {
                listener: http_attempt.map_err(|e| PlatformError::Bind {
                    port: desired.0,
                    source: e,
                })?,
            },
            https: BoundPort {
                listener: https_attempt.map_err(|e| PlatformError::Bind {
                    port: desired.1,
                    source: e,
                })?,
            },
        }),
        port_plan::DesiredPairAction::HardFail(_) => {
            if let Err(e) = http_attempt {
                return Err(PlatformError::Bind {
                    port: desired.0,
                    source: e,
                });
            }
            if let Err(e) = https_attempt {
                return Err(PlatformError::Bind {
                    port: desired.1,
                    source: e,
                });
            }
            Err(PlatformError::Bind {
                port: desired.0,
                source: std::io::Error::from(std::io::ErrorKind::Other),
            })
        }
        port_plan::DesiredPairAction::UseFallback => {
            let desired_http_kind = http_outcome.err().unwrap_or(std::io::ErrorKind::Other);
            let desired_https_kind = https_outcome.err().unwrap_or(std::io::ErrorKind::Other);
            drop(http_attempt);
            drop(https_attempt);

            let fb_http = bind_at(ip, fallback.0);
            let fb_https = bind_at(ip, fallback.1);

            let fb_http_outcome = fb_http.as_ref().map(|_| ()).map_err(std::io::Error::kind);
            let fb_https_outcome = fb_https.as_ref().map(|_| ()).map_err(std::io::Error::kind);

            match port_plan::classify_fallback(fb_http_outcome, fb_https_outcome) {
                port_plan::FallbackPairAction::KeepFallback => Ok(PortPair {
                    http: BoundPort {
                        listener: fb_http.map_err(|e| PlatformError::Bind {
                            port: fallback.0,
                            source: e,
                        })?,
                    },
                    https: BoundPort {
                        listener: fb_https.map_err(|e| PlatformError::Bind {
                            port: fallback.1,
                            source: e,
                        })?,
                    },
                }),
                port_plan::FallbackPairAction::BothFailed => Err(PlatformError::BindPair {
                    reason: BindPairErrorReason::BothPairsFailed {
                        desired_http: desired_http_kind,
                        desired_https: desired_https_kind,
                        fallback_http: fb_http_outcome.err().unwrap_or(std::io::ErrorKind::Other),
                        fallback_https: fb_https_outcome.err().unwrap_or(std::io::ErrorKind::Other),
                    },
                }),
            }
        }
    }
}

/// macOS `ProcessTable` implementation.
///
/// Reads the command line with `/bin/ps -ww -o command= -p <pid>` (an absolute
/// path, like [`MacosSystemMetrics`], and `-ww` so long arguments are never
/// truncated), decoded by [`crate::pure::process_signal::decode_ps_command`],
/// and signals through `killpg`. Best-effort: every failure reads as an absent
/// process.
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosProcessTable;

impl MacosProcessTable {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl ProcessTable for MacosProcessTable {
    fn command_line(&self, pid: u32) -> Option<String> {
        let output = Command::new("/bin/ps")
            .args(["-ww", "-o", "command=", "-p", &pid.to_string()])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        process_signal::decode_ps_command(&String::from_utf8_lossy(&output.stdout))
    }

    fn signal_group(&self, pid: u32, force: bool) {
        signal_process_group(pid, force);
    }

    fn is_alive(&self, pid: u32) -> bool {
        process_exists(pid)
    }

    fn group_alive(&self, pgid: u32) -> bool {
        group_exists(pgid)
    }
}

/// macOS `SystemMetrics` implementation.
///
/// RSS is read from `ps -o rss= -p <pid>` (no `unsafe`-free per-process RSS
/// source exists in `std`), delegating the parse to
/// [`crate::pure::ps_metrics`]. Every failure collapses to `None` - metrics are
/// best-effort. `load_average` remains unimplemented (the Services UI shows
/// only memory; a `getloadavg`/`sysctl`-based impl can land later).
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosSystemMetrics;

impl MacosSystemMetrics {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl SystemMetrics for MacosSystemMetrics {
    fn rss_bytes(&self, pid: u32) -> Option<u64> {
        // `-o rss=` prints headerless RSS in KiB; an absolute path keeps this
        // deterministic under the daemon's minimal PATH. A missing pid exits
        // non-zero with empty stdout, so both guards below collapse to `None`.
        let output = Command::new("/bin/ps")
            .args(["-o", "rss=", "-p", &pid.to_string()])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        ps_metrics::parse_ps_rss_bytes(&stdout)
    }

    fn load_average(&self) -> Option<[f64; 3]> {
        None
    }
}

/// macOS `PortRedirector` implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosPortRedirector;

impl MacosPortRedirector {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

/// The launchd port forwarder installs 80 and 443 together. `is_active`
/// requires the HTTP half to reach *this* proxy (the `Server: yerd` marker),
/// not merely that something answers on :80: launchd keeps accepting on its
/// socket even when the forwarder can't deliver, and a foreign listener could
/// also hold the port. The HTTPS half only needs reachability, since confirming
/// it would need a TLS handshake.
///
/// The target readers prefer the current forwarder plists, then the pre-#387
/// old-label forwarder plists, then a legacy pf anchor file, so stale-redirect
/// findings keep working on machines elevated by an older Yerd that haven't
/// re-run `elevate` yet.
impl PortRedirector for MacosPortRedirector {
    fn is_active(&self) -> Option<bool> {
        Some(loopback_redirect_reaches_proxy(80) && loopback_port_reachable(443))
    }

    fn redirect_targets(&self) -> Option<(u16, u16)> {
        targets_with_legacy_fallback(
            (
                Path::new(launchd_ports::FORWARD_HTTP_PLIST),
                Path::new(launchd_ports::FORWARD_HTTPS_PLIST),
            ),
            (
                Path::new(launchd_ports::LEGACY_PORTS_HTTP_PLIST),
                Path::new(launchd_ports::LEGACY_PORTS_HTTPS_PLIST),
            ),
            Path::new(pf_anchor::ANCHOR_PATH),
        )
    }

    fn lan_redirect_targets(&self) -> Option<(u16, u16)> {
        targets_with_legacy_fallback(
            (
                Path::new(launchd_ports::LAN_FORWARD_HTTP_PLIST),
                Path::new(launchd_ports::LAN_FORWARD_HTTPS_PLIST),
            ),
            (
                Path::new(launchd_ports::LEGACY_LAN_PORTS_HTTP_PLIST),
                Path::new(launchd_ports::LEGACY_LAN_PORTS_HTTPS_PLIST),
            ),
            Path::new(pf_anchor::LAN_ANCHOR_PATH),
        )
    }

    fn legacy_pf_redirect(&self) -> Option<bool> {
        Some(any_path_exists(&[
            Path::new(pf_anchor::PLIST_PATH),
            Path::new(pf_anchor::LAN_PLIST_PATH),
            Path::new(pf_anchor::ANCHOR_PATH),
            Path::new(pf_anchor::LAN_ANCHOR_PATH),
        ]))
    }
}

fn any_path_exists(paths: &[&Path]) -> bool {
    paths.iter().any(|path| path.exists())
}

/// Targets from the first set that has any file on disk: the current
/// forwarder plists, then the pre-#387 old-label plists, then the legacy pf
/// anchor. A chosen plist pair must parse in full, with no fall-through.
fn targets_with_legacy_fallback(
    current: (&Path, &Path),
    old: (&Path, &Path),
    legacy_anchor: &Path,
) -> Option<(u16, u16)> {
    if current.0.exists() || current.1.exists() {
        forwarder_targets_at(current.0, current.1)
    } else if old.0.exists() || old.1.exists() {
        forwarder_targets_at(old.0, old.1)
    } else {
        anchor_targets_at(legacy_anchor)
    }
}

/// Read the rootless target ports from the two forwarder plists of one scope.
/// The helper writes them world-readable; `None` unless both parse.
fn forwarder_targets_at(http: &Path, https: &Path) -> Option<(u16, u16)> {
    let read = |path: &Path| {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| launchd_ports::parse_forwarder_target(&text))
    };
    Some((read(http)?, read(https)?))
}

/// Read and parse the destination ports of a legacy pf anchor file. Older
/// helpers wrote both anchors world-readable, so the unprivileged daemon can
/// read them; any read or parse failure collapses to `None` (never a false
/// finding).
fn anchor_targets_at(path: &Path) -> Option<(u16, u16)> {
    let text = fs::read_to_string(path).ok()?;
    pf_anchor::parse_anchor_targets(&text)
}

/// macOS libvips probe: stats the macOS candidate paths.
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosLibvipsProbe;

impl MacosLibvipsProbe {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl LibvipsProbe for MacosLibvipsProbe {
    fn libvips_found(&self) -> Option<bool> {
        Some(libvips::any_present(
            &libvips::candidates_macos(),
            Path::is_file,
        ))
    }
}

/// How long the `scutil --proxy` read may take before it is abandoned, so the
/// daemon's awaited startup probe can never hang.
const SCUTIL_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);

/// macOS proxy source: System Settings as reported by `scutil --proxy` (the
/// `SCDynamicStore` proxy dictionary). The safe Core Foundation bindings cannot
/// read the `ExceptionsList` array without `unsafe`, so the dictionary is read
/// through `scutil` and parsed by [`parse_scutil_proxy`].
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosSystemProxySource;

impl MacosSystemProxySource {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl SystemProxySource for MacosSystemProxySource {
    fn kind(&self) -> ProxySource {
        ProxySource::MacosSystemSettings
    }

    fn read(&self) -> Option<SystemProxy> {
        let mut cmd = Command::new("/usr/sbin/scutil");
        cmd.arg("--proxy");
        let output = capture_stdout_with_timeout(&mut cmd, SCUTIL_TIMEOUT)?;
        parse_scutil_proxy(&output).map(MacProxySettings::into_system_proxy)
    }
}

/// How long the `defaults read -g AppleLanguages` read may take before it is
/// abandoned, so startup can never hang on it.
const DEFAULTS_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);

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

/// macOS locale source: the POSIX locale environment first (Terminal sets
/// `LANG`), then the user's first `AppleLanguages` preference, which is what a
/// launchd daemon or a Finder-launched app sees. A neutral `C`/`POSIX` value in
/// the environment says nothing about the user's language, so it falls through
/// to `AppleLanguages` too.
#[derive(Debug, Default, Clone, Copy)]
pub struct MacosLocaleSource;

impl MacosLocaleSource {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl LocaleSource for MacosLocaleSource {
    fn preferred_locale(&self) -> Option<String> {
        env_locale()
            .filter(|tag| !is_neutral_locale(tag))
            .or_else(|| {
                let mut cmd = Command::new("/usr/bin/defaults");
                cmd.args(["read", "-g", "AppleLanguages"]);
                let output = capture_stdout_with_timeout(&mut cmd, DEFAULTS_TIMEOUT)?;
                parse_apple_languages(&output)
            })
    }
}

/// Copies a tree with `clonefile`, falling back to `copyfile`.
/// The `Result` is for the platforms that have no such command.
#[allow(clippy::unnecessary_wraps)]
pub fn tree_copy_command(source: &Path, target: &Path) -> Result<TreeCopyCommand, PlatformError> {
    Ok(TreeCopyCommand::new(
        PathBuf::from("/bin/cp"),
        &["-c", "-R", "-p"],
        source,
        target,
    ))
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn resolver_file_path_shape() {
        let p = resolver_file_path("test");
        assert_eq!(p, Path::new("/etc/resolver/test"));
    }

    /// A hyphenated/multi-char TLD lands verbatim under /etc/resolver.
    #[test]
    fn resolver_file_path_interpolates_tld() {
        assert_eq!(
            resolver_file_path("my-app"),
            Path::new("/etc/resolver/my-app")
        );
    }

    // ---- constructors are pure and infallible -------------------------

    /// Exercise every `const fn new()`; they're zero-sized markers.
    #[test]
    fn constructors_are_usable() {
        let _ = MacosPaths::new();
        let _ = MacosTrustStore::new();
        let _ = MacosResolverInstaller::new();
        let _ = MacosPortBinder::new();
        let _ = MacosSystemMetrics::new();
        let _ = MacosPortRedirector::new();
    }

    #[test]
    fn short_lived_process_status_is_reported() {
        let mut success = Command::new("/bin/sh");
        success.args(["-c", "exit 0"]);
        assert!(wait_and_check(&mut success, "/bin/sh").is_ok());

        let mut failure = Command::new("/bin/sh");
        failure.args(["-c", "exit 7"]);
        assert!(wait_and_check(&mut failure, "/bin/sh").is_err());
    }

    /// Every known macOS editor id, the scan's `wanted` set when nothing
    /// resolved on `PATH`.
    fn every_id() -> Vec<&'static str> {
        specs_for(AppKind::Editor, Os::Macos)
            .iter()
            .map(|spec| spec.id)
            .collect()
    }

    /// A versioned bundle name is matched by the scan itself, with no Spotlight
    /// index involved.
    #[test]
    fn versioned_bundles_are_found_without_spotlight() {
        let root = tempfile::tempdir().unwrap();
        let application = root.path().join("PhpStorm 2025.1.app");
        fs::create_dir(&application).unwrap();
        fs::create_dir(root.path().join("Unrelated.app")).unwrap();

        let mut found = Vec::new();
        application_bundles_in(root.path(), APPLICATION_SCAN_DEPTH, &every_id(), &mut found);
        assert_eq!(found, vec![("phpstorm", application)]);
    }

    #[test]
    fn toolbox_nested_bundles_are_found_at_depth_three() {
        let root = tempfile::tempdir().unwrap();
        let application = root.path().join("PhpStorm/ch-0/PhpStorm.app");
        fs::create_dir_all(&application).unwrap();

        let mut found = Vec::new();
        application_bundles_in(root.path(), APPLICATION_SCAN_DEPTH, &every_id(), &mut found);
        assert_eq!(found, vec![("phpstorm", application)]);
    }

    /// A bundle for an IDE the CLI pass already resolved is skipped.
    #[test]
    fn bundles_outside_the_wanted_set_are_ignored() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("PhpStorm.app")).unwrap();
        let zed = root.path().join("Zed.app");
        fs::create_dir(&zed).unwrap();

        let mut found = Vec::new();
        application_bundles_in(root.path(), APPLICATION_SCAN_DEPTH, &["zed"], &mut found);
        assert_eq!(found, vec![("zed", zed)]);
    }

    /// The whole point of the two-pass split: when `PATH` covers every editor the
    /// application roots are never touched.
    #[test]
    fn detection_skips_the_bundle_scan_when_every_editor_resolves_via_cli() {
        let scanned = std::cell::Cell::new(false);
        let detected = detect_apps(
            AppKind::Editor,
            |spec| Some(PathBuf::from(format!("/usr/local/bin/{}", spec.id))),
            |_| {
                scanned.set(true);
                Vec::new()
            },
        );

        assert!(!scanned.get(), "the bundle scan must not run");
        let ids: Vec<&str> = detected.iter().map(|ide| ide.id.as_str()).collect();
        assert_eq!(ids, every_id());
        assert!(detected
            .iter()
            .all(|ide| matches!(ide.launch, LaunchTarget::Cli(_))));
    }

    #[test]
    fn detection_scans_only_for_editors_missing_from_path() {
        let asked = std::cell::RefCell::new(Vec::new());
        let detected = detect_apps(
            AppKind::Editor,
            |spec| (spec.id == "zed").then(|| PathBuf::from("/usr/local/bin/zed")),
            |wanted| {
                asked.borrow_mut().extend_from_slice(wanted);
                vec![("phpstorm", PathBuf::from("/Applications/PhpStorm.app"))]
            },
        );

        assert!(!asked.borrow().contains(&"zed"));
        assert_eq!(asked.borrow().len(), every_id().len() - 1);
        let ids: Vec<&str> = detected.iter().map(|ide| ide.id.as_str()).collect();
        assert_eq!(ids, vec!["phpstorm", "zed"]);
        assert!(matches!(
            detected.first().map(|ide| &ide.launch),
            Some(LaunchTarget::Application(_))
        ));
        assert!(matches!(
            detected.get(1).map(|ide| &ide.launch),
            Some(LaunchTarget::Cli(_))
        ));
    }

    /// Terminals have no CLI names on macOS, so they always go to the bundle
    /// scan, which reaches `Utilities/Terminal.app` within its depth.
    #[test]
    fn terminal_detection_scans_for_every_terminal_bundle() {
        let root = tempfile::tempdir().unwrap();
        let terminal = root.path().join("Utilities/Terminal.app");
        fs::create_dir_all(&terminal).unwrap();
        let asked = std::cell::RefCell::new(Vec::new());
        let detected = detect_apps(AppKind::Terminal, app_cli, |wanted| {
            asked.borrow_mut().extend_from_slice(wanted);
            let mut found = Vec::new();
            application_bundles_in(root.path(), APPLICATION_SCAN_DEPTH, wanted, &mut found);
            found
        });

        assert_eq!(
            *asked.borrow(),
            vec!["terminal", "iterm2", "kitty", "wezterm", "ghostty", "warp"]
        );
        assert_eq!(detected.len(), 1);
        assert_eq!(detected[0].id, AppRef::Known("terminal"));
        assert_eq!(detected[0].kind, AppKind::Terminal);
        assert_eq!(detected[0].launch, LaunchTarget::Application(terminal));
    }

    #[test]
    fn custom_accepts_only_an_existing_bundle() {
        let root = tempfile::tempdir().unwrap();
        let bundle = root.path().join("Nova.app");
        fs::create_dir(&bundle).unwrap();
        let target = bundle.to_string_lossy().into_owned();
        let launcher = MacosAppLauncher::new();

        let found = launcher.custom(AppKind::Editor, &target, "Nova").unwrap();
        assert_eq!(found.id, AppRef::Custom(target.clone()));
        assert_eq!(found.display_name, "Nova");
        assert_eq!(found.launch, LaunchTarget::Application(bundle.clone()));

        let gone = root.path().join("Gone.app").to_string_lossy().into_owned();
        assert!(launcher.custom(AppKind::Editor, &gone, "Gone").is_none());
        assert!(launcher
            .custom(AppKind::Terminal, "org.gnome.Ptyxis.desktop", "Ptyxis")
            .is_none());
        assert!(launcher.desktop_apps().is_empty());
    }

    #[test]
    fn launch_mode_follows_the_catalogue_row() {
        let bundle = || LaunchTarget::Application(PathBuf::from("/Applications/x.app"));
        let kitty = DetectedApp::known(spec_for("kitty").unwrap(), bundle());
        let iterm = DetectedApp::known(spec_for("iterm2").unwrap(), bundle());
        let custom = DetectedApp::custom(AppKind::Terminal, "/Applications/x.app", "X", bundle());
        assert!(matches!(mac_launch(&kitty), MacLaunch::BundleExec { .. }));
        assert_eq!(mac_launch(&iterm), MacLaunch::OpenFolder);
        assert_eq!(mac_launch(&custom), MacLaunch::OpenFolder);
        let kitty_bundle = || LaunchTarget::Application(PathBuf::from("/Applications/kitty.app"));
        let custom_kitty = DetectedApp::custom(
            AppKind::Terminal,
            "/Applications/kitty.app",
            "kitty",
            kitty_bundle(),
        );
        let editor_kitty = DetectedApp::custom(
            AppKind::Editor,
            "/Applications/kitty.app",
            "kitty",
            kitty_bundle(),
        );
        assert!(matches!(
            mac_launch(&custom_kitty),
            MacLaunch::BundleExec { .. }
        ));
        assert_eq!(mac_launch(&editor_kitty), MacLaunch::OpenFolder);
    }

    /// nix-darwin fills `~/Applications/Nix Apps` with symlinks, so the scan has
    /// to follow them.
    #[test]
    fn symlinked_bundles_are_found() {
        let directory = tempfile::tempdir().unwrap();
        let store = directory.path().join("store");
        let root = directory.path().join("Applications");
        fs::create_dir(&store).unwrap();
        fs::create_dir(&root).unwrap();

        let real = store.join("Zed.app");
        fs::create_dir(&real).unwrap();
        let link = root.join("Zed.app");
        std::os::unix::fs::symlink(&real, &link).unwrap();

        let mut found = Vec::new();
        application_bundles_in(&root, APPLICATION_SCAN_DEPTH, &every_id(), &mut found);
        assert_eq!(found, vec![("zed", link)]);
    }

    #[test]
    fn application_locations_uses_the_supplied_home() {
        let home = PathBuf::from("/Users/test");
        let locations = application_locations_from_home(Some(&home));
        assert!(locations.contains(&home.join("Applications")));
        assert!(
            locations.contains(&home.join("Library/Application Support/JetBrains/Toolbox/apps"))
        );
        assert!(!locations.contains(&home.join("Downloads")));
    }

    // ---- Paths::resolve / read_real_uid -------------------------------

    /// The runtime dir is derived from `read_real_uid().unwrap_or(0)`; tie
    /// the two together without depending on `/usr/bin/id` succeeding (both
    /// sides collapse to uid 0 if it doesn't). State collapses to data on
    /// macOS (no XDG state distinction).
    #[test]
    fn resolve_runtime_path_matches_read_real_uid() {
        let uid = read_real_uid().unwrap_or(0);
        let dirs = MacosPaths::new().resolve().unwrap();
        assert_eq!(dirs.runtime, PathBuf::from(format!("/tmp/yerd-{uid}")));
        assert_eq!(dirs.state, dirs.data);
    }

    // ---- ResolverInstaller TldEmpty guards ----------------------------

    #[test]
    fn resolver_install_empty_tld_is_tld_empty() {
        let r = MacosResolverInstaller::new();
        let addr: SocketAddr = "127.0.0.1:53".parse().unwrap();
        let err = r.install("", addr).unwrap_err();
        assert!(matches!(
            err,
            PlatformError::Resolver {
                reason: ResolverErrorReason::TldEmpty
            }
        ));
    }

    #[test]
    fn resolver_uninstall_empty_tld_is_tld_empty() {
        let r = MacosResolverInstaller::new();
        let err = r.uninstall("").unwrap_err();
        assert!(matches!(
            err,
            PlatformError::Resolver {
                reason: ResolverErrorReason::TldEmpty
            }
        ));
    }

    #[test]
    fn resolver_is_installed_empty_tld_is_tld_empty() {
        let r = MacosResolverInstaller::new();
        let addr: SocketAddr = "127.0.0.1:53".parse().unwrap();
        let err = r.is_installed("", addr).unwrap_err();
        assert!(matches!(
            err,
            PlatformError::Resolver {
                reason: ResolverErrorReason::TldEmpty
            }
        ));
    }

    /// `/etc/resolver/<unlikely tld>` won't exist; the read fails and the
    /// probe reports "not installed" rather than erroring.
    #[test]
    fn resolver_is_installed_unreadable_file_is_false() {
        let r = MacosResolverInstaller::new();
        let addr: SocketAddr = "127.0.0.1:1053".parse().unwrap();
        assert!(!r.is_installed("yerd-absent-tld-zzz", addr).unwrap());
    }

    // ---- TrustStore NeedsHelper + NSS ---------------------------------

    #[test]
    fn trust_install_uninstall_return_needs_helper() {
        let ts = MacosTrustStore::new();
        let fp = CaFingerprint::new([0x11; 32]);
        assert!(matches!(
            ts.install_system("pem", &fp).unwrap_err(),
            PlatformError::NeedsHelper { operation } if operation == ops::INSTALL_CA
        ));
        assert!(matches!(
            ts.uninstall_system(&fp).unwrap_err(),
            PlatformError::NeedsHelper { operation } if operation == ops::UNINSTALL_CA
        ));
    }

    // Browser NSS install/uninstall/probe orchestration is tested in-memory
    // with fakes in `crate::nss_exec`; exercising the real delegation here
    // would spawn `certutil` and mutate the host's `~/.pki/nssdb` during
    // `cargo test`, so it is deliberately not tested at this edge.

    // ---- bind_loopback / bind_pair_impl integration -------------------

    #[test]
    fn bind_loopback_zero_yields_ephemeral_port() {
        let listener = bind_loopback(0).unwrap();
        assert_ne!(listener.local_addr().unwrap().port(), 0);
    }

    /// (0, 0) makes both ephemeral binds succeed, exercising the `KeepDesired` arm.
    #[test]
    fn bind_pair_impl_keeps_desired_when_both_free() {
        let pair = bind_pair_impl(false, (0, 0), (0, 0)).unwrap();
        let http = pair.http.port().unwrap();
        let https = pair.https.port().unwrap();
        assert_ne!(http, 0);
        assert_ne!(https, 0);
        assert_ne!(http, https);
    }

    /// In LAN mode the pair binds the wildcard address, so the resolved local
    /// address is `0.0.0.0` rather than loopback.
    #[test]
    fn bind_pair_impl_lan_binds_wildcard() {
        let pair = bind_pair_impl(true, (0, 0), (0, 0)).unwrap();
        assert_eq!(
            pair.http.listener.local_addr().unwrap().ip(),
            std::net::IpAddr::V4(Ipv4Addr::UNSPECIFIED)
        );
        assert_eq!(
            pair.https.listener.local_addr().unwrap().ip(),
            std::net::IpAddr::V4(Ipv4Addr::UNSPECIFIED)
        );
    }

    /// Even when the desired pair is taken and it falls back, LAN mode still
    /// binds the wildcard address for both listeners.
    #[test]
    fn bind_pair_impl_lan_fallback_still_binds_wildcard() {
        let occupied = bind_at(Ipv4Addr::UNSPECIFIED, 0).unwrap();
        let taken = occupied.local_addr().unwrap().port();
        let pair = bind_pair_impl(true, (taken, 0), (0, 0)).unwrap();
        assert_eq!(
            pair.http.listener.local_addr().unwrap().ip(),
            std::net::IpAddr::V4(Ipv4Addr::UNSPECIFIED)
        );
        assert_eq!(
            pair.https.listener.local_addr().unwrap().ip(),
            std::net::IpAddr::V4(Ipv4Addr::UNSPECIFIED)
        );
        assert_ne!(pair.http.port().unwrap(), taken);
    }

    /// Occupy a real loopback port so the desired-HTTP bind fails with
    /// `AddrInUse` (a retry kind), driving `UseFallback` then `KeepFallback` on
    /// (0, 0).
    #[test]
    fn bind_pair_impl_uses_fallback_when_desired_http_taken() {
        let occupied = bind_loopback(0).unwrap();
        let taken = occupied.local_addr().unwrap().port();

        let pair = bind_pair_impl(false, (taken, 0), (0, 0)).unwrap();
        assert_ne!(pair.http.port().unwrap(), 0);
        assert_ne!(pair.https.port().unwrap(), 0);
    }

    /// Occupy both the desired-HTTP and fallback-HTTP ports so the desired
    /// pair retries, then the fallback also fails: `BothFailed` then `BindPair`.
    #[test]
    fn bind_pair_impl_both_pairs_failed_yields_bind_pair_error() {
        let occ_desired = bind_loopback(0).unwrap();
        let desired_http = occ_desired.local_addr().unwrap().port();
        let occ_fallback = bind_loopback(0).unwrap();
        let fallback_http = occ_fallback.local_addr().unwrap().port();

        let err = bind_pair_impl(false, (desired_http, 0), (fallback_http, 0)).unwrap_err();
        assert!(matches!(
            err,
            PlatformError::BindPair {
                reason: BindPairErrorReason::BothPairsFailed { .. }
            }
        ));
    }

    #[test]
    fn port_binder_bind_reports_bind_error_for_taken_port() {
        let occupied = bind_loopback(0).unwrap();
        let taken = occupied.local_addr().unwrap().port();
        let err = MacosPortBinder::new().bind(taken).unwrap_err();
        assert!(matches!(err, PlatformError::Bind { port, .. } if port == taken));
    }

    /// A privileged desired pair is never attempted: it is replaced by the
    /// rootless fallback first, so the bind succeeds without root and lands on
    /// non-privileged ports even though 80/443 were requested.
    #[test]
    fn bind_pair_impl_never_attempts_privileged_desired() {
        let pair = bind_pair_impl(false, (80, 443), (0, 0)).unwrap();
        let http = pair.http.port().unwrap();
        let https = pair.https.port().unwrap();
        assert!(http != 80 && http != 443 && http != 0);
        assert!(https != 80 && https != 443 && https != 0);
    }

    // ---- PortRedirector anchor target reads ---------------------------

    const LEGACY_ANCHOR: &str =
        "rdr pass on lo0 inet proto tcp from any to any port 80 -> 127.0.0.1 port 8080\n\
rdr pass on lo0 inet proto tcp from any to any port 443 -> 127.0.0.1 port 8443\n";

    fn forwarder_plist(from: u16, to: u16) -> String {
        launchd_ports::compose_forwarder_plist(
            launchd_ports::Scope::Loopback,
            "dev.yerd.test",
            Path::new("/Applications/Yerd.app/Contents/MacOS/yerd-forward"),
            "someone",
            from,
            to,
        )
    }

    /// A legacy anchor file parses to its rootless target ports.
    #[test]
    fn anchor_targets_at_reads_legacy_rules() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dev.yerd");
        std::fs::write(&path, LEGACY_ANCHOR).unwrap();
        assert_eq!(anchor_targets_at(&path), Some((8080, 8443)));
    }

    #[derive(Clone, Copy)]
    enum File {
        Absent,
        Plist(u16, u16),
        Garbage,
    }

    #[test]
    fn forwarder_targets_need_both_plists() {
        use File::{Absent, Garbage, Plist};
        let cases = [
            (
                "no plists: legacy anchor is read",
                [Absent, Absent, Absent, Absent],
                Some((8080, 8443)),
            ),
            (
                "old pair only",
                [Absent, Absent, Plist(80, 7080), Plist(443, 7443)],
                Some((7080, 7443)),
            ),
            (
                "new pair wins over old pair",
                [
                    Plist(80, 9080),
                    Plist(443, 9443),
                    Plist(80, 7080),
                    Plist(443, 7443),
                ],
                Some((9080, 9443)),
            ),
            (
                "one new plist: no fallback, and no targets",
                [Plist(80, 9080), Absent, Plist(80, 7080), Plist(443, 7443)],
                None,
            ),
            (
                "new pair with a garbage file",
                [Plist(80, 9080), Garbage, Absent, Absent],
                None,
            ),
        ];
        for (name, files, want) in cases {
            let dir = tempfile::tempdir().unwrap();
            let paths = ["new-http", "new-https", "old-http", "old-https"]
                .map(|n| dir.path().join(format!("{n}.plist")));
            let anchor = dir.path().join("dev.yerd");
            std::fs::write(&anchor, LEGACY_ANCHOR).unwrap();
            for (path, file) in paths.iter().zip(files) {
                match file {
                    Absent => {}
                    Plist(from, to) => std::fs::write(path, forwarder_plist(from, to)).unwrap(),
                    Garbage => std::fs::write(path, "garbage").unwrap(),
                }
            }
            assert_eq!(
                targets_with_legacy_fallback(
                    (&paths[0], &paths[1]),
                    (&paths[2], &paths[3]),
                    &anchor,
                ),
                want,
                "{name}"
            );
        }
    }

    #[test]
    fn any_path_exists_detects_a_single_legacy_file() {
        let dir = tempfile::tempdir().unwrap();
        let plist = dir.path().join("dev.yerd.pf.plist");
        let anchor = dir.path().join("dev.yerd.lan");
        assert!(!any_path_exists(&[&plist, &anchor]));
        std::fs::write(&anchor, LEGACY_ANCHOR).unwrap();
        assert!(any_path_exists(&[&plist, &anchor]));
        assert!(!any_path_exists(&[]));
    }

    /// A missing or garbage anchor file collapses to `None`, never a false read.
    #[test]
    fn anchor_targets_at_missing_or_garbage_is_none() {
        assert_eq!(
            anchor_targets_at(Path::new("/etc/pf.anchors/yerd-absent-zzz")),
            None
        );
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("garbage");
        std::fs::write(&path, "not a pf rule\n").unwrap();
        assert_eq!(anchor_targets_at(&path), None);
    }

    // ---- SystemMetrics ------------------------------------------------

    /// For an implausible pid, `/bin/ps` exits non-zero with empty stdout
    /// (and if ps were absent, the spawn collapses to None too), so either
    /// way the result is deterministically None.
    #[test]
    fn rss_bytes_none_for_nonexistent_pid() {
        let m = MacosSystemMetrics::new();
        assert!(m.rss_bytes(u32::MAX).is_none());
    }

    #[test]
    fn load_average_is_none() {
        assert_eq!(MacosSystemMetrics::new().load_average(), None);
    }

    // ---- PortRedirector ----------------------------------------------

    /// The result is best-effort over live sockets, but the macOS impl
    /// always returns `Some(_)` (never `None`) regardless of the network.
    #[test]
    fn port_redirector_is_active_always_some() {
        assert!(MacosPortRedirector::new().is_active().is_some());
    }
}
