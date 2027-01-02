//! Linux implementations of the host-platform traits.
//!
//! `Paths` uses XDG directories via the `directories` crate; the
//! `runtime` fallback parses `/proc/self/status` to find the real UID
//! when `XDG_RUNTIME_DIR` is unset. Privileged ops return
//! `NeedsHelper`; probes are read-only.

#![allow(clippy::similar_names)]

use std::fs;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use directories::ProjectDirs;

use crate::error::ops;
use crate::external_app::{launch_error, AppLauncher};
use crate::libvips::LibvipsProbe;
use crate::locale::LocaleSource;
use crate::metrics::SystemMetrics;
use crate::opener::SystemOpener;
use crate::os::unix::{
    capture_stdout_with_timeout, cp_path, detached, executable_in_directories, file_names_in,
    group_exists, lookup_host, process_exists, read_optional, signal_process_group,
    spawn_and_check, DEFAULT_STARTUP_WINDOW,
};
use crate::paths::{Paths, PlatformDirs};
use crate::port_binder::{BoundPort, PortBinder, PortPair};
use crate::port_redirect::PortRedirector;
use crate::process_table::ProcessTable;
use crate::pure::external_app::{
    cwd_argv, desktop_entry_matches, ide_cli_candidates_linux, linux_custom_terminal_command,
    linux_system_probe_programs, linux_terminal_cwd_args, parse_desktop_entry, spec_for, specs_for,
    AppRef, AppSpec, CwdArgs, DesktopApp, DetectedApp, LaunchTarget, Os,
};
use crate::pure::libvips;
use crate::pure::locale::locale_from_env;
use crate::pure::opener_spec::linux_default_openers;
use crate::pure::system_proxy::parse_gsettings;
use crate::pure::{
    networkmanager_dnsmasq, pem_match, port_plan, proc_metrics, process_signal, resolv_conf,
    resolved_drop_in, system_roots,
};
use crate::resolver::{InstalledResolver, ResolverInstaller};
use crate::system_proxy::SystemProxySource;
use crate::terminal::TerminalLauncher;
use crate::tree_copy::TreeCopyCommand;
use crate::trust_store::{BrowserCaTrust, CaFingerprint, NssOutcome, TrustStore};
use crate::{
    BindPairErrorReason, PlatformError, ResolverErrorReason, TerminalErrorReason,
    TrustStoreErrorReason,
};
use yerd_core::external_app::{
    classify_custom_target, is_desktop_id, validate_custom_name, CustomTarget,
};
use yerd_core::network::{ProxySource, SystemProxy};
use yerd_core::AppKind;

/// Linux terminal launcher.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxTerminalLauncher;

impl LinuxTerminalLauncher {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

/// The file name `program` actually runs, following symlinks. `x-terminal-emulator`
/// is Debian's alternatives link and can point at anything, so its flags have to
/// come from the link target: `gnome-terminal` needs `--working-directory`
/// because its D-Bus server does not inherit our `current_dir`, while handing
/// that same flag to `xterm` would stop it launching at all.
fn resolved_program(program: &str) -> String {
    let candidate = if program.contains('/') {
        Some(PathBuf::from(program))
    } else {
        std::env::var_os("PATH").and_then(|paths| {
            std::env::split_paths(&paths)
                .map(|dir| dir.join(program))
                .find(|candidate| candidate.is_file())
        })
    };
    candidate
        .and_then(|path| fs::canonicalize(path).ok())
        .and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| program.to_owned())
}

fn terminal_at(program: &std::ffi::OsStr, cwd: Option<CwdArgs>, dir: &Path) -> Command {
    let mut command = Command::new(program);
    if let Some(cwd) = cwd {
        command.args(cwd_argv(cwd, dir));
    }
    command.current_dir(dir);
    detached(&mut command);
    command
}

fn terminal_command(program: &str, path: &Path) -> Command {
    terminal_at(
        program.as_ref(),
        linux_terminal_cwd_args(&resolved_program(program)),
        path,
    )
}

fn launch_terminal(program: &str, path: &Path) -> std::io::Result<()> {
    terminal_command(program, path).spawn().map(|_| ())
}

/// The terminal the user selected in Plasma, read from `kdeglobals`. Honoured
/// ahead of the probe list so a machine with both Kitty and Konsole installed
/// doesn't open the wrong one purely because of our probe order.
fn configured_kde_terminal() -> Option<String> {
    for reader in ["kreadconfig6", "kreadconfig5"] {
        let output = Command::new(reader)
            .args([
                "--file",
                "kdeglobals",
                "--group",
                "General",
                "--key",
                "TerminalApplication",
            ])
            .output()
            .ok();
        let Some(output) = output else {
            continue;
        };
        if !output.status.success() {
            continue;
        }
        let value = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if !value.is_empty() {
            return Some(value);
        }
    }
    None
}

impl TerminalLauncher for LinuxTerminalLauncher {
    fn open_terminal(&self, path: &Path) -> Result<(), PlatformError> {
        let path_arg = path.to_string_lossy();
        let mut xdg = Command::new("xdg-terminal-exec");
        xdg.arg(format!("--dir={path_arg}")).current_dir(path);
        if detached(&mut xdg).spawn().is_ok() {
            return Ok(());
        }
        if launch_terminal("x-terminal-emulator", path).is_ok() {
            return Ok(());
        }
        if let Some(program) = configured_kde_terminal() {
            if launch_terminal(&program, path).is_ok() {
                return Ok(());
            }
        }
        for program in linux_system_probe_programs() {
            if launch_terminal(program, path).is_ok() {
                return Ok(());
            }
        }
        Err(PlatformError::Terminal {
            reason: TerminalErrorReason::NoSupportedTerminal,
        })
    }
}

/// Linux editor and terminal launcher using a command-line launcher or a
/// freedesktop desktop entry.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxAppLauncher;

impl LinuxAppLauncher {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

/// A desktop-launched GUI inherits a minimal `PATH`, so the Flatpak, Snap, Nix,
/// and Toolbox export directories are probed as a fallback.
fn executable_in_path(name: &str) -> Option<PathBuf> {
    if let Some(paths) = std::env::var_os("PATH") {
        if let Some(executable) = executable_in_path_from_paths(name, std::env::split_paths(&paths))
        {
            return Some(executable);
        }
    }

    let home = std::env::var_os("HOME").map(PathBuf::from);
    executable_in_directories(name, ide_cli_candidates_linux(home.as_deref()))
}

fn executable_in_path_from_paths<I>(name: &str, paths: I) -> Option<PathBuf>
where
    I: IntoIterator<Item = PathBuf>,
{
    executable_in_directories(name, paths)
}

fn app_executable(spec: &AppSpec) -> Option<PathBuf> {
    spec.linux
        .map_or(&[][..], |linux| linux.cli_names)
        .iter()
        .find_map(|name| executable_in_path(name))
}

/// Return the XDG application directories plus common package-manager exports.
fn application_dirs_from_parts(
    data_home: Option<&Path>,
    home: Option<&Path>,
    data_dirs: &[PathBuf],
) -> Vec<PathBuf> {
    let mut roots = Vec::new();

    let mut add_root = |root: PathBuf| {
        if !root.as_os_str().is_empty() && !roots.contains(&root) {
            roots.push(root);
        }
    };

    if let Some(data_home) = data_home {
        add_root(data_home.to_path_buf());
    }
    if let Some(home) = home {
        add_root(home.join(".local/share"));
        add_root(home.join(".local/share/flatpak/exports/share"));
        add_root(home.join(".nix-profile/share"));
    }

    for root in data_dirs {
        add_root(root.clone());
    }
    add_root(PathBuf::from("/var/lib/flatpak/exports/share"));
    add_root(PathBuf::from("/var/lib/snapd/desktop"));
    add_root(PathBuf::from("/run/current-system/sw/share"));
    roots
        .into_iter()
        .map(|root| root.join("applications"))
        .collect()
}

fn application_dirs() -> Vec<PathBuf> {
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let data_dirs = std::env::var_os("XDG_DATA_DIRS")
        .filter(|value| !value.is_empty())
        .map_or_else(
            || {
                vec![
                    PathBuf::from("/usr/local/share"),
                    PathBuf::from("/usr/share"),
                ]
            },
            |paths| std::env::split_paths(&paths).collect::<Vec<_>>(),
        );
    application_dirs_from_parts(data_home.as_deref(), home.as_deref(), &data_dirs)
}

/// `fs::metadata` rather than `entry.file_type()`: Flatpak and Nix export their
/// desktop entries as symlinks, and the unfollowed type would skip every one.
///
/// `wanted` is the set of app ids still unresolved by the `PATH` lookup; only
/// those are matched, and the walk stops as soon as all of them are found.
fn desktop_entries_in(
    directory: &Path,
    depth: u8,
    wanted: &[&'static str],
    matches: &mut Vec<(&'static str, PathBuf)>,
) {
    if matches.len() == wanted.len() {
        return;
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.is_file()
            && path.extension().and_then(|extension| extension.to_str()) == Some("desktop")
        {
            match_desktop_entry(&path, wanted, matches);
        } else if metadata.is_dir() && depth > 0 {
            desktop_entries_in(&path, depth - 1, wanted, matches);
        }
        if matches.len() == wanted.len() {
            return;
        }
    }
}

fn match_desktop_entry(
    path: &Path,
    wanted: &[&'static str],
    matches: &mut Vec<(&'static str, PathBuf)>,
) {
    let Ok(contents) = fs::read_to_string(path) else {
        return;
    };
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    for id in wanted {
        if matches.iter().any(|(found, _)| found == id) {
            continue;
        }
        if desktop_entry_matches(id, file_name, &contents) {
            matches.push((id, path.to_path_buf()));
            break;
        }
    }
}

fn desktop_entries_for_ides(wanted: &[&'static str]) -> Vec<(&'static str, PathBuf)> {
    let mut matches = Vec::new();
    for directory in application_dirs() {
        desktop_entries_in(&directory, 1, wanted, &mut matches);
        if matches.len() == wanted.len() {
            break;
        }
    }
    matches
}

/// `gio launch <entry> <path>` is the only desktop-entry launcher that takes the
/// project directory: `kioclient exec` reads its second positional as a MIME
/// type, so it would open the IDE without the folder and still report success.
/// A missing `gio` therefore surfaces as a typed launch error rather than a
/// silent no-op.
fn launch_desktop_entry(desktop_entry: &Path, path: &Path) -> std::io::Result<()> {
    let mut command = Command::new("gio");
    command.arg("launch").arg(desktop_entry).arg(path);
    spawn_and_check(detached(&mut command), "gio", DEFAULT_STARTUP_WINDOW)
}

fn is_file(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|metadata| metadata.is_file())
}

fn read_desktop_entry(path: &Path) -> Option<crate::pure::external_app::DesktopEntry> {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| parse_desktop_entry(&text))
}

/// The entry for desktop id `id`: the first `<root>/<id>` file in XDG
/// precedence, so a user override shadows the system copy. A winner marked
/// `Hidden=true` counts as uninstalled rather than letting a later copy show
/// through.
fn custom_desktop_entry(roots: &[PathBuf], id: &str) -> Option<PathBuf> {
    if !is_desktop_id(id) {
        return None;
    }
    let path = roots
        .iter()
        .map(|root| root.join(id))
        .find(|candidate| is_file(candidate))?;
    let entry = read_desktop_entry(&path)?;
    (!entry.hidden).then_some(path)
}

/// Application entries directly inside each of `roots`, for the custom-app
/// picker. Ids are deduplicated first, the first root in XDG precedence
/// winning, and only then filtered, so a user `Hidden=true` override removes
/// the app instead of letting the system entry show through. Entries that are
/// hidden, `NoDisplay`, unparsable, or whose id or name could not be stored are
/// dropped. Sorted by name.
fn desktop_apps_in(roots: &[PathBuf]) -> Vec<DesktopApp> {
    let mut winners: std::collections::BTreeMap<String, PathBuf> =
        std::collections::BTreeMap::new();
    for root in roots {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(id) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !id.ends_with(".desktop") || winners.contains_key(id) || !is_file(&path) {
                continue;
            }
            winners.insert(id.to_owned(), path);
        }
    }
    let mut apps: Vec<DesktopApp> = winners
        .into_iter()
        .filter_map(|(id, path)| {
            if !is_desktop_id(&id) {
                return None;
            }
            let entry = read_desktop_entry(&path)?;
            if entry.hidden || entry.no_display {
                return None;
            }
            let name = entry.name?;
            validate_custom_name(&name).ok()?;
            Some(DesktopApp { id, name })
        })
        .collect();
    apps.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.id.cmp(&right.id))
    });
    apps
}

/// Start a custom terminal from its desktop entry's `Exec` line, with the
/// project folder as the working directory, plus the catalogue's folder
/// arguments when the program is a known terminal. `gio launch` is not used
/// because it would hand the folder over as a file argument, which terminals
/// ignore.
fn launch_custom_terminal(desktop_entry: &Path, dir: &Path) -> std::io::Result<()> {
    let invalid = |message: &str| std::io::Error::new(std::io::ErrorKind::InvalidData, message);
    let text = fs::read_to_string(desktop_entry)?;
    let entry = parse_desktop_entry(&text).ok_or_else(|| invalid("not an application entry"))?;
    let exec = entry
        .exec
        .as_deref()
        .ok_or_else(|| invalid("desktop entry has no Exec line"))?;
    let context = entry.exec_context(Some(desktop_entry));
    let (program, arguments) = linux_custom_terminal_command(exec, &context, dir)
        .ok_or_else(|| invalid("desktop entry has an empty Exec line"))?;
    let mut command = Command::new(&program);
    command.args(arguments).current_dir(dir);
    spawn_and_check(detached(&mut command), &program, DEFAULT_STARTUP_WINDOW)
}

/// How a detected terminal is pointed at the folder: its catalogue row, or the
/// file-name lookup for anything else.
fn known_terminal_cwd(app: &DetectedApp, executable: &Path) -> Option<CwdArgs> {
    let catalogue = match &app.id {
        AppRef::Known(id) => spec_for(id)
            .and_then(|spec| spec.linux)
            .map(|linux| linux.cwd),
        AppRef::Custom(_) => None,
    };
    catalogue.or_else(|| linux_terminal_cwd_args(&executable.to_string_lossy()))
}

fn kde_session() -> bool {
    std::env::var_os("KDE_FULL_SESSION").is_some_and(|value| !value.is_empty())
        || std::env::var_os("XDG_CURRENT_DESKTOP").is_some_and(|value| {
            value
                .to_string_lossy()
                .split(':')
                .any(|desktop| desktop.eq_ignore_ascii_case("kde"))
        })
}

fn spawn_default_opener(program: &str, path: &Path) -> std::io::Result<()> {
    let mut command = Command::new(program);
    if program == "gio" {
        command.arg("open");
    }
    command.arg(path);
    spawn_and_check(&mut command, program, DEFAULT_STARTUP_WINDOW)
}

/// Linux system-default opener. KDE is checked first because some Plasma
/// sessions do not export `KDE_SESSION_VERSION`, which makes `xdg-open`
/// choose its obsolete `kfmclient` fallback instead of the native opener.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxSystemOpener;

impl LinuxSystemOpener {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl SystemOpener for LinuxSystemOpener {
    fn open_path(&self, path: &Path) -> Result<(), PlatformError> {
        let mut last_error = None;
        for program in linux_default_openers(kde_session()) {
            match spawn_default_opener(program, path) {
                Ok(()) => return Ok(()),
                Err(source) => last_error = Some((program, source)),
            }
        }
        let Some((program, source)) = last_error else {
            return Err(PlatformError::SystemOpen {
                reason: crate::OpenErrorReason::NoSupportedOpener,
            });
        };
        Err(PlatformError::SystemOpen {
            reason: crate::OpenErrorReason::Launch {
                program: (*program).to_owned(),
                source,
            },
        })
    }
}

/// Two-pass detection: resolve every spec's CLI target first, then hand only the
/// ids that are still unresolved to `scan`. When `PATH` already covers every
/// installed app, `scan` is never called and detection reads no desktop entry
/// at all. Both halves are parameters so a test can drive them without an
/// installed app or a mutated environment.
fn detect_apps<C, S>(kind: AppKind, cli: C, scan: S) -> Vec<DetectedApp>
where
    C: Fn(&AppSpec) -> Option<PathBuf>,
    S: FnOnce(&[&'static str]) -> Vec<(&'static str, PathBuf)>,
{
    let specs = specs_for(kind, Os::Linux);
    let cli_targets: Vec<Option<PathBuf>> = specs.iter().map(|spec| cli(spec)).collect();
    let unresolved: Vec<&'static str> = specs
        .iter()
        .zip(&cli_targets)
        .filter(|(_, target)| target.is_none())
        .map(|(spec, _)| spec.id)
        .collect();
    let desktop_entries = if unresolved.is_empty() {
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
                let entry = desktop_entries
                    .iter()
                    .find(|(found, _)| *found == spec.id)
                    .map(|(_, path)| path.clone())?;
                LaunchTarget::Application(entry)
            };
            Some(DetectedApp::known(spec, launch))
        })
        .collect()
}

impl AppLauncher for LinuxAppLauncher {
    /// Editors fall back to a desktop-entry scan; terminals resolve their CLI
    /// only, because `gio launch` would hand the folder to a terminal as a file
    /// argument it ignores.
    fn detect(&self, kind: AppKind) -> Vec<DetectedApp> {
        match kind {
            AppKind::Editor => detect_apps(kind, app_executable, desktop_entries_for_ides),
            AppKind::Terminal => detect_apps(kind, app_executable, |_| Vec::new()),
        }
    }

    fn custom(&self, kind: AppKind, target: &str, name: &str) -> Option<DetectedApp> {
        match classify_custom_target(target)? {
            CustomTarget::DesktopId(id) => {
                custom_desktop_entry(&application_dirs(), id).map(|entry| {
                    DetectedApp::custom(kind, target, name, LaunchTarget::Application(entry))
                })
            }
            CustomTarget::Bundle(_) => None,
        }
    }

    fn desktop_apps(&self) -> Vec<DesktopApp> {
        desktop_apps_in(&application_dirs())
    }

    fn launch(&self, app: &DetectedApp, dir: &Path) -> Result<(), PlatformError> {
        let started = match (app.kind, &app.launch) {
            (AppKind::Editor, LaunchTarget::Cli(executable)) => {
                let program = executable.to_string_lossy().into_owned();
                let mut command = Command::new(executable);
                command.arg(dir).current_dir(dir);
                spawn_and_check(detached(&mut command), &program, DEFAULT_STARTUP_WINDOW)
            }
            (AppKind::Editor, LaunchTarget::Application(desktop_entry)) => {
                launch_desktop_entry(desktop_entry, dir)
            }
            (AppKind::Terminal, LaunchTarget::Cli(executable)) => {
                let program = executable.to_string_lossy().into_owned();
                let mut command = terminal_at(
                    executable.as_os_str(),
                    known_terminal_cwd(app, executable),
                    dir,
                );
                spawn_and_check(&mut command, &program, DEFAULT_STARTUP_WINDOW)
            }
            (AppKind::Terminal, LaunchTarget::Application(desktop_entry)) => {
                launch_custom_terminal(desktop_entry, dir)
            }
        };
        started.map_err(|source| launch_error(app, source))
    }
}

/// Linux `Paths` implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxPaths;

impl LinuxPaths {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Paths for LinuxPaths {
    fn resolve(&self) -> Result<PlatformDirs, PlatformError> {
        let pd = ProjectDirs::from("io", "yerd", "Yerd").ok_or(PlatformError::MissingHomeDir)?;
        let config = pd.config_dir().to_path_buf();
        let data = pd.data_dir().to_path_buf();
        let cache = pd.cache_dir().to_path_buf();

        // state_dir() - XDG_STATE_HOME - is the right answer; if None,
        // fall back to $HOME/.local/state/yerd. Never collapse to data.
        let state = pd.state_dir().map_or_else(
            || {
                home_dir().map_or_else(
                    || PathBuf::from("./.local/state/yerd"),
                    |h| h.join(".local/state/yerd"),
                )
            },
            Path::to_path_buf,
        );

        // runtime_dir() - XDG_RUNTIME_DIR - falls back to /tmp/yerd-$UID
        // when None. Caller is responsible for mkdir(mode=0o700) and
        // ownership/mode verification.
        let runtime = pd.runtime_dir().map_or_else(
            || {
                let uid = read_real_uid().unwrap_or(0);
                PathBuf::from(format!("/tmp/yerd-{uid}"))
            },
            Path::to_path_buf,
        );

        Ok(PlatformDirs {
            config,
            data,
            state,
            cache,
            runtime,
        })
    }
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// Read the real UID from `/proc/self/status`. Returns `None` if `/proc`
/// is not mounted or the file shape is unexpected.
fn read_real_uid() -> Option<u32> {
    let text = fs::read_to_string("/proc/self/status").ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            let real = rest.split_whitespace().next()?;
            return real.parse().ok();
        }
    }
    None
}

/// Linux `TrustStore` implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxTrustStore;

impl LinuxTrustStore {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

/// Anchor directories Yerd scans on Linux. Order is not significant.
const ANCHOR_DIRS: &[&str] = &[
    "/usr/local/share/ca-certificates", // Debian/Ubuntu/Alpine
    "/etc/pki/ca-trust/source/anchors", // RHEL/Fedora/CentOS
    "/etc/ca-certificates/trust-source/anchors", // Arch
];

impl TrustStore for LinuxTrustStore {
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
        let chosen = ANCHOR_DIRS.iter().map(Path::new).find(|p| p.is_dir());

        let Some(dir) = chosen else {
            // No recognised layout - caller likely needs to install
            // ca-certificates first.
            return Err(PlatformError::TrustStore {
                reason: TrustStoreErrorReason::AnchorDirMissing(PathBuf::from(
                    "(no recognised anchor directory)",
                )),
            });
        };

        let entries = fs::read_dir(dir).map_err(|source| PlatformError::TrustStore {
            reason: TrustStoreErrorReason::AnchorEnumerate(source),
        })?;

        let mut blobs: Vec<(PathBuf, Vec<u8>)> = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("crt") {
                continue;
            }
            let bytes = fs::read(&path).map_err(|_| PlatformError::TrustStore {
                reason: TrustStoreErrorReason::AnchorRead(path.clone()),
            })?;
            blobs.push((path, bytes));
        }

        match pem_match::find_by_fingerprint(&blobs, fp.as_bytes()) {
            Ok(Some(_)) => Ok(true),
            Ok(None) => Ok(false),
            Err(bad_path) => Err(PlatformError::TrustStore {
                reason: TrustStoreErrorReason::AnchorPemInvalid(bad_path),
            }),
        }
    }

    /// On Linux, presence in an anchor directory or the system root bundle is
    /// system trust (unlike macOS, where presence and trust are distinct), so
    /// this is the presence probe plus `provided_by_system`.
    fn is_trusted(&self, _ca_path: &Path, fp: &CaFingerprint) -> Result<bool, PlatformError> {
        if self.provided_by_system(fp) {
            return Ok(true);
        }
        self.is_present_system(fp)
    }

    /// Only a system without an anchor directory counts, so on every other
    /// distro the helper still writes and repairs Yerd's own anchor.
    fn provided_by_system(&self, fp: &CaFingerprint) -> bool {
        !ANCHOR_DIRS.iter().any(|dir| Path::new(dir).is_dir())
            && self
                .system_root_bundle()
                .ok()
                .flatten()
                .is_some_and(|bundle| pem_match::bundle_contains(&bundle, fp.as_bytes()))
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

    fn system_root_bundle(&self) -> Result<Option<String>, PlatformError> {
        Ok(system_roots::pick_first_readable(
            &system_roots::linux_root_candidates(),
            |p| fs::read_to_string(p).ok(),
        ))
    }
}

/// Linux `ResolverInstaller` implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxResolverInstaller;

impl LinuxResolverInstaller {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl ResolverInstaller for LinuxResolverInstaller {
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

    /// Installed only when the backend the helper installs into (see
    /// [`networkmanager_dnsmasq::active_installed`]) routes `tld` to `addr`,
    /// so a stale file of the other backend doesn't count.
    fn is_installed(&self, tld: &str, addr: SocketAddr) -> Result<bool, PlatformError> {
        if tld.is_empty() {
            return Err(PlatformError::Resolver {
                reason: ResolverErrorReason::TldEmpty,
            });
        }
        let targets = backend_targets(tld);
        Ok(networkmanager_dnsmasq::active_installed(
            targets.backend,
            targets.nm_active,
            targets.resolved(),
            targets.dnsmasq,
            addr,
        ))
    }

    fn provided_by_system(&self, tld: &str, addr: SocketAddr) -> bool {
        let targets = backend_targets(tld);
        targets.provided_by_system(addr)
    }

    /// The target of the backend the helper installs into, so a stale file of
    /// the other backend can't mislead the doctor.
    fn resolver_target(&self, tld: &str) -> Result<Option<SocketAddr>, PlatformError> {
        if tld.is_empty() {
            return Err(PlatformError::Resolver {
                reason: ResolverErrorReason::TldEmpty,
            });
        }
        let targets = backend_targets(tld);
        Ok(networkmanager_dnsmasq::active_target(
            targets.backend,
            targets.nm_active,
            targets.resolved(),
            targets.dnsmasq,
        ))
    }

    /// Every `yerd-<tld>.conf` in the systemd-resolved drop-in and
    /// `NetworkManager` dnsmasq directories that routes its TLD to loopback,
    /// whatever the port (see [`networkmanager_dnsmasq::is_local_yerd_target`]),
    /// so a file left for an old DNS port is listed but a LAN-client file aimed
    /// at another machine's Yerd is not. Fails when a directory exists but
    /// can't be listed, or a file in it can't be read, rather than reporting it
    /// as absent.
    fn yerd_resolvers(&self, _addr: SocketAddr) -> Result<Vec<InstalledResolver>, PlatformError> {
        let mut found = Vec::new();
        for (dir, path_for, target_of) in [
            (
                DROP_IN_DIR,
                drop_in_path as fn(&str) -> PathBuf,
                drop_in_target as fn(&str, &str) -> Option<SocketAddr>,
            ),
            (
                DNSMASQ_DIR,
                dnsmasq_path,
                networkmanager_dnsmasq::parse_target,
            ),
        ] {
            let mut names = file_names_in(Path::new(dir))?;
            names.sort();
            for name in names {
                let Some(tld) = networkmanager_dnsmasq::yerd_file_tld(&name) else {
                    continue;
                };
                let path = path_for(tld);
                let target = read_optional(&path)?.and_then(|text| target_of(&text, tld));
                if networkmanager_dnsmasq::is_local_yerd_target(target) {
                    found.push(InstalledResolver {
                        tld: tld.to_owned(),
                        path,
                    });
                }
            }
        }
        Ok(found)
    }

    fn lookup(&self, host: &str) -> Option<Vec<std::net::IpAddr>> {
        lookup_host(host)
    }
}

/// What the Linux resolver probes need for one TLD: the backend the helper
/// would install into, whether Yerd's `NetworkManager` switch is on, and where
/// the systemd-resolved drop-in, a DNS delegate from the system configuration
/// and the dnsmasq file route the TLD.
struct BackendTargets {
    backend: resolv_conf::LinuxResolverBackend,
    nm_active: bool,
    drop_in: Option<SocketAddr>,
    delegate: Option<SocketAddr>,
    dnsmasq: Option<SocketAddr>,
}

impl BackendTargets {
    /// Where systemd-resolved sends the TLD. Yerd's own drop-in comes first.
    fn resolved(&self) -> Option<SocketAddr> {
        self.drop_in.or(self.delegate)
    }

    /// Whether the delegate is what routes the TLD to `addr`. A drop-in aimed
    /// elsewhere wins over it, so the helper must still repair that one.
    fn provided_by_system(&self, addr: SocketAddr) -> bool {
        self.backend == resolv_conf::LinuxResolverBackend::SystemdResolved
            && self.delegate == Some(addr)
            && self.resolved() == Some(addr)
    }
}

/// Reads the same evidence as the helper's `install_resolver`
/// (`/etc/resolv.conf` and `/run/systemd/resolve`) to pick the backend.
fn backend_targets(tld: &str) -> BackendTargets {
    let resolv = fs::read_to_string("/etc/resolv.conf").unwrap_or_default();
    let resolved_runtime = fs::metadata("/run/systemd/resolve").is_ok_and(|m| m.is_dir());
    BackendTargets {
        backend: resolv_conf::detect_linux_backend(&resolv, resolved_runtime),
        nm_active: fs::read_to_string(networkmanager_path())
            .is_ok_and(|text| networkmanager_dnsmasq::matches_networkmanager(&text)),
        drop_in: fs::read_to_string(drop_in_path(tld))
            .ok()
            .and_then(|text| drop_in_target(&text, tld)),
        delegate: fs::read_to_string(delegate_path(tld))
            .ok()
            .and_then(|text| resolved_drop_in::delegate_target(&text, tld)),
        dnsmasq: fs::read_to_string(dnsmasq_path(tld))
            .ok()
            .and_then(|text| networkmanager_dnsmasq::parse_target(&text, tld)),
    }
}

/// Where a systemd-resolved drop-in routes `tld`, when it is a drop-in for it.
fn drop_in_target(text: &str, tld: &str) -> Option<SocketAddr> {
    resolved_drop_in::parse(text)
        .filter(|parsed| parsed.domain == tld)
        .map(|parsed| parsed.dns)
}

const DROP_IN_DIR: &str = "/etc/systemd/resolved.conf.d";

const DNSMASQ_DIR: &str = "/etc/NetworkManager/dnsmasq.d";

fn drop_in_path(tld: &str) -> PathBuf {
    PathBuf::from(format!("{DROP_IN_DIR}/yerd-{tld}.conf"))
}

fn delegate_path(tld: &str) -> PathBuf {
    PathBuf::from(format!(
        "/etc/systemd/dns-delegate.d/yerd-{tld}.dns-delegate"
    ))
}

fn networkmanager_path() -> PathBuf {
    PathBuf::from("/etc/NetworkManager/conf.d/yerd-dnsmasq.conf")
}

fn dnsmasq_path(tld: &str) -> PathBuf {
    PathBuf::from(format!("{DNSMASQ_DIR}/yerd-{tld}.conf"))
}

/// Linux `PortBinder` implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxPortBinder;

impl LinuxPortBinder {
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

impl PortBinder for LinuxPortBinder {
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

pub(crate) fn bind_pair_impl(
    lan: bool,
    desired: (u16, u16),
    fallback: (u16, u16),
) -> Result<PortPair, PlatformError> {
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

/// Linux `ProcessTable` implementation.
///
/// Reads `/proc/<pid>/cmdline`, decoded by
/// [`crate::pure::process_signal::decode_proc_cmdline`], and signals through
/// `killpg`. Best-effort: every failure reads as an absent process.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxProcessTable;

impl LinuxProcessTable {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl ProcessTable for LinuxProcessTable {
    fn command_line(&self, pid: u32) -> Option<String> {
        let raw = fs::read(format!("/proc/{pid}/cmdline")).ok()?;
        process_signal::decode_proc_cmdline(&raw)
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

/// Linux `SystemMetrics` implementation.
///
/// Reads `/proc/<pid>/status` (`VmRSS`) and `/proc/loadavg`, delegating the
/// parsing to [`crate::pure::proc_metrics`]. Every read failure collapses to
/// `None` - metrics are best-effort.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxSystemMetrics;

impl LinuxSystemMetrics {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl SystemMetrics for LinuxSystemMetrics {
    fn rss_bytes(&self, pid: u32) -> Option<u64> {
        let contents = fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
        proc_metrics::parse_vmrss_bytes(&contents)
    }

    fn load_average(&self) -> Option<[f64; 3]> {
        let contents = fs::read_to_string("/proc/loadavg").ok()?;
        proc_metrics::parse_loadavg(&contents)
    }
}

/// Linux `PortRedirector` implementation.
///
/// Not applicable on Linux: `yerd elevate ports` grants
/// `cap_net_bind_service`, so the daemon binds 80/443 directly rather than
/// going through a redirect. The probe always returns `None` ("N/A").
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxPortRedirector;

impl LinuxPortRedirector {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl PortRedirector for LinuxPortRedirector {
    fn is_active(&self) -> Option<bool> {
        None
    }

    fn provided_by_system(&self) -> bool {
        fs::read_to_string("/proc/sys/net/ipv4/ip_unprivileged_port_start")
            .is_ok_and(|text| port_plan::web_ports_unprivileged(&text))
    }
}

/// Linux libvips probe: stats the Linux candidate paths.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxLibvipsProbe;

impl LinuxLibvipsProbe {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl LibvipsProbe for LinuxLibvipsProbe {
    fn libvips_found(&self) -> Option<bool> {
        Some(libvips::any_present(
            &libvips::candidates_linux(),
            Path::is_file,
        ))
    }
}

/// How long the `gsettings` read may take before it is abandoned, so the
/// daemon's awaited startup probe can never hang on a wedged D-Bus session.
const GSETTINGS_TIMEOUT: Duration = Duration::from_secs(3);

/// Linux proxy source: GNOME `org.gnome.system.proxy` via `gsettings`. A
/// missing binary, a non-GNOME desktop, a failure, or a timeout reads as `None`.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxSystemProxySource;

impl LinuxSystemProxySource {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl SystemProxySource for LinuxSystemProxySource {
    fn kind(&self) -> ProxySource {
        ProxySource::GnomeSettings
    }

    fn read(&self) -> Option<SystemProxy> {
        let mut cmd = Command::new("gsettings");
        cmd.args(["list-recursively", "org.gnome.system.proxy"]);
        let output = capture_stdout_with_timeout(&mut cmd, GSETTINGS_TIMEOUT)?;
        parse_gsettings(&output)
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

/// Linux locale source: the POSIX locale environment only.
#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxLocaleSource;

impl LinuxLocaleSource {
    /// Construct.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl LocaleSource for LinuxLocaleSource {
    fn preferred_locale(&self) -> Option<String> {
        env_locale()
    }
}

/// Copies a tree with reflinks, falling back to a plain copy. Runs the `cp` on
/// this process's own `PATH`, since `NixOS` has none in `/bin`.
/// The `Result` is for the platforms that have no such command.
#[allow(clippy::unnecessary_wraps)]
pub fn tree_copy_command(source: &Path, target: &Path) -> Result<TreeCopyCommand, PlatformError> {
    Ok(TreeCopyCommand::new(
        cp_path(std::env::var_os("PATH").as_deref()),
        &["-a", "--reflink=auto"],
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
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn provided_by_system_table() {
        use resolv_conf::LinuxResolverBackend::{NetworkManager, SystemdResolved};
        let ours: SocketAddr = "127.0.0.1:1053".parse().unwrap();
        let other: SocketAddr = "127.0.0.1:53".parse().unwrap();
        let cases = [
            (SystemdResolved, None, Some(ours), true),
            (SystemdResolved, Some(ours), Some(ours), true),
            (SystemdResolved, Some(other), Some(ours), false),
            (SystemdResolved, Some(ours), None, false),
            (SystemdResolved, None, Some(other), false),
            (NetworkManager, None, Some(ours), false),
        ];
        for (backend, drop_in, delegate, want) in cases {
            let targets = BackendTargets {
                backend,
                nm_active: false,
                drop_in,
                delegate,
                dnsmasq: None,
            };
            assert_eq!(
                targets.provided_by_system(ours),
                want,
                "{drop_in:?} {delegate:?}"
            );
        }
    }

    #[test]
    fn drop_in_path_shape() {
        let p = drop_in_path("test");
        assert_eq!(
            p,
            PathBuf::from("/etc/systemd/resolved.conf.d/yerd-test.conf")
        );
    }

    #[test]
    fn read_real_uid_returns_some_when_proc_present() {
        if Path::new("/proc/self/status").exists() {
            assert!(read_real_uid().is_some());
        }
    }

    #[test]
    fn executable_path_lookup_uses_injected_path_entries() {
        let directory = tempfile::tempdir().unwrap();
        let executable = directory.path().join("phpstorm");
        fs::write(&executable, b"#!/bin/sh\n").unwrap();
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(
            executable_in_path_from_paths("phpstorm", vec![directory.path().to_path_buf()]),
            Some(executable)
        );
    }

    /// Every known Linux editor id, the scan's `wanted` set when nothing
    /// resolved on `PATH`.
    fn every_id() -> Vec<&'static str> {
        specs_for(AppKind::Editor, Os::Linux)
            .iter()
            .map(|spec| spec.id)
            .collect()
    }

    #[test]
    fn desktop_entry_scan_finds_nested_application_entries() {
        let directory = tempfile::tempdir().unwrap();
        let nested = directory.path().join("applications");
        fs::create_dir(&nested).unwrap();
        let entry = nested.join("dev.zed.Zed.desktop");
        fs::write(
            &entry,
            "[Desktop Entry]\nType=Application\nName=Zed\nExec=zeditor %U\n",
        )
        .unwrap();

        let mut matches = Vec::new();
        desktop_entries_in(directory.path(), 1, &every_id(), &mut matches);
        assert_eq!(matches, vec![("zed", entry)]);
    }

    /// An entry for an IDE the CLI pass already resolved is skipped.
    #[test]
    fn desktop_entries_outside_the_wanted_set_are_ignored() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(
            directory.path().join("dev.zed.Zed.desktop"),
            "[Desktop Entry]\nType=Application\nName=Zed\nExec=zeditor %U\n",
        )
        .unwrap();
        let phpstorm = directory.path().join("phpstorm.desktop");
        fs::write(
            &phpstorm,
            "[Desktop Entry]\nType=Application\nName=PhpStorm\nExec=phpstorm %f\n",
        )
        .unwrap();

        let mut matches = Vec::new();
        desktop_entries_in(directory.path(), 0, &["phpstorm"], &mut matches);
        assert_eq!(matches, vec![("phpstorm", phpstorm)]);
    }

    /// The whole point of the two-pass split: when `PATH` covers every editor no
    /// desktop entry is read at all.
    #[test]
    fn detection_skips_the_desktop_scan_when_every_editor_resolves_via_cli() {
        let scanned = std::cell::Cell::new(false);
        let detected = detect_apps(
            AppKind::Editor,
            |spec| Some(PathBuf::from(format!("/usr/bin/{}", spec.id))),
            |_| {
                scanned.set(true);
                Vec::new()
            },
        );

        assert!(!scanned.get(), "the desktop-entry scan must not run");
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
            |spec| (spec.id == "zed").then(|| PathBuf::from("/usr/bin/zeditor")),
            |wanted| {
                asked.borrow_mut().extend_from_slice(wanted);
                vec![(
                    "phpstorm",
                    PathBuf::from("/usr/share/applications/phpstorm.desktop"),
                )]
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

    /// Flatpak and Nix expose desktop entries as symlinks into their own store,
    /// so the scan has to follow them.
    #[test]
    fn desktop_entry_scan_follows_symlinked_entries() {
        let directory = tempfile::tempdir().unwrap();
        let store = directory.path().join("store");
        let applications = directory.path().join("applications");
        fs::create_dir(&store).unwrap();
        fs::create_dir(&applications).unwrap();

        let real = store.join("dev.zed.Zed.desktop");
        fs::write(
            &real,
            "[Desktop Entry]\nType=Application\nName=Zed\nExec=zeditor %U\n",
        )
        .unwrap();
        let link = applications.join("dev.zed.Zed.desktop");
        std::os::unix::fs::symlink(&real, &link).unwrap();

        let mut matches = Vec::new();
        desktop_entries_in(&applications, 0, &every_id(), &mut matches);
        assert_eq!(matches, vec![("zed", link)]);
    }

    #[test]
    fn terminal_detection_resolves_the_cli_only() {
        let detected = detect_apps(
            AppKind::Terminal,
            |spec| (spec.id == "ghostty").then(|| PathBuf::from("/usr/bin/ghostty")),
            |_| Vec::new(),
        );
        assert_eq!(detected.len(), 1);
        assert_eq!(detected[0].id, AppRef::Known("ghostty"));
        assert_eq!(
            detected[0].launch,
            LaunchTarget::Cli(PathBuf::from("/usr/bin/ghostty"))
        );
    }

    fn write_entry(directory: &Path, id: &str, body: &str) -> PathBuf {
        let path = directory.join(id);
        fs::write(&path, format!("[Desktop Entry]\nType=Application\n{body}")).unwrap();
        path
    }

    #[test]
    fn desktop_apps_dedupe_before_filtering_and_sort_by_name() {
        let directory = tempfile::tempdir().unwrap();
        let user = directory.path().join("user");
        let system = directory.path().join("system");
        fs::create_dir(&user).unwrap();
        fs::create_dir(&system).unwrap();

        write_entry(&user, "gone.desktop", "Name=Gone\nHidden=true\n");
        write_entry(&system, "gone.desktop", "Name=Gone\nExec=gone\n");
        write_entry(&user, "zed.desktop", "Name=Zed\nExec=zed\n");
        write_entry(&system, "zed.desktop", "Name=Zed System\nExec=zed\n");
        write_entry(&system, "ptyxis.desktop", "Name=Ptyxis\nExec=ptyxis\n");
        write_entry(&system, "helper.desktop", "Name=Helper\nNoDisplay=true\n");
        write_entry(&system, "nameless.desktop", "Exec=nameless\n");
        write_entry(
            &system,
            "long.desktop",
            &format!("Name={}\n", "x".repeat(129)),
        );
        write_entry(&system, ".desktop", "Name=Blank\n");
        fs::write(
            system.join("link.desktop"),
            "[Desktop Entry]\nType=Link\nName=L\n",
        )
        .unwrap();
        fs::write(system.join("notes.txt"), "Name=Notes\n").unwrap();

        let apps = desktop_apps_in(&[user, system]);
        let listed: Vec<(&str, &str)> = apps
            .iter()
            .map(|app| (app.id.as_str(), app.name.as_str()))
            .collect();
        assert_eq!(
            listed,
            vec![("ptyxis.desktop", "Ptyxis"), ("zed.desktop", "Zed")]
        );
    }

    #[test]
    fn custom_desktop_entry_uses_the_first_root_and_honours_hidden() {
        let directory = tempfile::tempdir().unwrap();
        let user = directory.path().join("user");
        let system = directory.path().join("system");
        fs::create_dir(&user).unwrap();
        fs::create_dir(&system).unwrap();
        let ptyxis = write_entry(&system, "ptyxis.desktop", "Name=Ptyxis\nExec=ptyxis\n");
        write_entry(&user, "gone.desktop", "Name=Gone\nHidden=true\n");
        write_entry(&system, "gone.desktop", "Name=Gone\nExec=gone\n");
        let roots = [user, system];

        assert_eq!(custom_desktop_entry(&roots, "ptyxis.desktop"), Some(ptyxis));
        assert_eq!(custom_desktop_entry(&roots, "gone.desktop"), None);
        assert_eq!(custom_desktop_entry(&roots, "missing.desktop"), None);
        assert_eq!(custom_desktop_entry(&roots, "../ptyxis.desktop"), None);
    }

    #[test]
    fn known_terminals_take_their_catalogue_cwd_args() {
        let ghostty = DetectedApp::known(
            spec_for("ghostty").unwrap(),
            LaunchTarget::Cli(PathBuf::from("/snap/bin/ghostty-wrapper")),
        );
        assert_eq!(
            known_terminal_cwd(&ghostty, Path::new("/snap/bin/ghostty-wrapper")),
            Some(CwdArgs::Joined("--working-directory="))
        );
        let custom = DetectedApp::custom(
            AppKind::Terminal,
            "konsole.desktop",
            "Konsole",
            LaunchTarget::Cli(PathBuf::from("/usr/bin/konsole")),
        );
        assert_eq!(
            known_terminal_cwd(&custom, Path::new("/usr/bin/konsole")),
            Some(CwdArgs::Flags(&["--workdir"]))
        );
    }

    #[test]
    fn application_dirs_include_injected_xdg_roots() {
        let directory = tempfile::tempdir().unwrap();
        let data_home = directory.path().join("data-home");
        let home = directory.path().join("home");
        let system_data = directory.path().join("system-data");
        let directories = application_dirs_from_parts(
            Some(&data_home),
            Some(&home),
            std::slice::from_ref(&system_data),
        );
        assert!(directories.contains(&data_home.join("applications")));
        assert!(directories.contains(&home.join(".local/share/applications")));
        assert!(directories.contains(&system_data.join("applications")));
    }

    #[test]
    #[allow(clippy::unwrap_used)]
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

    #[test]
    #[allow(clippy::unwrap_used)]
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
}
