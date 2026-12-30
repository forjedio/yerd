//! Pure catalogue of the external applications Yerd can open a project in.
//!
//! One table, [`APP_SPECS`], holds every known editor and terminal with its
//! per-OS detection data and launch behaviour, so adding or changing an app is
//! a one-row edit. The OS is always a parameter ([`Os`]), never read from the
//! build, which keeps every lookup table-testable on any host.
//!
//! The module also holds the matchers the OS adapters use during detection
//! (macOS bundle names, freedesktop desktop entries), the desktop-entry parser
//! and `Exec` splitter behind the Linux custom-app picker, and [`resolve`], the
//! preference chain shared by the GUI host and the CLI.
//!
//! Terminal lookups match on the program's file name, not the whole string:
//! KDE stores `TerminalApplication` in `kdeglobals` as either a bare name
//! (`konsole`) or an absolute path (`/usr/bin/konsole`), and both must resolve
//! to the same flags or the terminal opens in the wrong directory. A trailing
//! `.wrapper` is stripped too: Debian's `x-terminal-emulator` alternative
//! points at `gnome-terminal.wrapper`, which forwards its arguments to
//! `gnome-terminal` and so takes the same flags.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use yerd_core::{AppChoice, AppKind};

/// The operating system a catalogue lookup is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    /// macOS.
    Macos,
    /// Linux.
    Linux,
}

/// How a known macOS app opens a folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacLaunch {
    /// `open -a <bundle> <dir>`: the app receives the folder as an open event.
    OpenFolder,
    /// Run an executable inside the bundle with fixed args, then the folder.
    /// For apps that ignore folder open events.
    BundleExec {
        /// Path of the executable relative to the bundle root.
        exe: &'static str,
        /// Arguments placed before the folder.
        args: &'static [&'static str],
    },
}

/// macOS detection and launch data for one app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacSpec {
    /// Bundle names (without `.app`) matched in the application roots.
    pub app_names: &'static [&'static str],
    /// CLI executable names, checked on `PATH` before the bundle scan.
    pub cli_names: &'static [&'static str],
    /// How a detected bundle is launched.
    pub launch: MacLaunch,
}

/// How a Linux terminal is pointed at a working directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CwdArgs {
    /// The folder is passed as the only argument.
    Positional,
    /// These flags, then the folder as a separate argument.
    Flags(&'static [&'static str]),
    /// One argument: this prefix with the folder appended (`--key=value`).
    Joined(&'static str),
}

/// Linux detection and launch data for one app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinuxSpec {
    /// CLI executable names, checked on `PATH` and the package-manager dirs.
    pub cli_names: &'static [&'static str],
    /// Desktop-entry `Name` values, matched case-insensitively.
    pub desktop_names: &'static [&'static str],
    /// Desktop-entry ids, without the `.desktop` suffix.
    pub desktop_ids: &'static [&'static str],
    /// How a terminal is pointed at the folder; editors take it positionally.
    pub cwd: CwdArgs,
    /// Whether the system-default terminal chain probes this program.
    pub system_probe: bool,
}

/// One known external application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppSpec {
    /// Stable id, unique across the whole catalogue; the persisted and wire form.
    pub id: &'static str,
    /// Whether this is an editor or a terminal.
    pub kind: AppKind,
    /// User-facing name.
    pub display_name: &'static str,
    /// Display order within its kind; for editors also the auto-detect
    /// preference, for Linux terminals the system-default probe order.
    pub rank: u8,
    /// macOS data, or `None` when the app is not offered on macOS.
    pub mac: Option<MacSpec>,
    /// Linux data, or `None` when the app is not offered on Linux.
    pub linux: Option<LinuxSpec>,
}

const fn editor(
    id: &'static str,
    display_name: &'static str,
    rank: u8,
    cli_names: &'static [&'static str],
    app_names: &'static [&'static str],
    desktop_names: &'static [&'static str],
    desktop_ids: &'static [&'static str],
) -> AppSpec {
    AppSpec {
        id,
        kind: AppKind::Editor,
        display_name,
        rank,
        mac: Some(MacSpec {
            app_names,
            cli_names,
            launch: MacLaunch::OpenFolder,
        }),
        linux: Some(LinuxSpec {
            cli_names,
            desktop_names,
            desktop_ids,
            cwd: CwdArgs::Positional,
            system_probe: false,
        }),
    }
}

const fn mac_terminal(app_names: &'static [&'static str], launch: MacLaunch) -> MacSpec {
    MacSpec {
        app_names,
        cli_names: &[],
        launch,
    }
}

const fn linux_terminal(
    cli_names: &'static [&'static str],
    cwd: CwdArgs,
    system_probe: bool,
) -> LinuxSpec {
    LinuxSpec {
        cli_names,
        desktop_names: &[],
        desktop_ids: &[],
        cwd,
        system_probe,
    }
}

const fn terminal(
    id: &'static str,
    display_name: &'static str,
    rank: u8,
    mac: Option<MacSpec>,
    linux: Option<LinuxSpec>,
) -> AppSpec {
    AppSpec {
        id,
        kind: AppKind::Terminal,
        display_name,
        rank,
        mac,
        linux,
    }
}

/// Every known editor and terminal.
///
/// VS Code deliberately has no bare `"Code"` desktop name: distro packages that
/// call themselves `Name=Code` are still matched through the desktop ids and
/// the `Exec` command, while unrelated applications whose name merely starts
/// with "Code" do not match.
///
/// Terminals open with `open -a` on macOS where the app accepts a folder open
/// event; kitty and `WezTerm` ignore it, so they run their own executable with a
/// working-directory flag. Ghostty is pickable on Linux but stays out of the
/// system-default probe chain.
pub const APP_SPECS: &[AppSpec] = &[
    editor(
        "phpstorm",
        "PhpStorm",
        0,
        &["phpstorm"],
        &["PhpStorm"],
        &["PhpStorm"],
        &["phpstorm", "jetbrains-phpstorm"],
    ),
    editor(
        "cursor",
        "Cursor",
        1,
        &["cursor"],
        &["Cursor"],
        &["Cursor"],
        &["cursor", "com.todesktop.230313mzl4w4u92"],
    ),
    editor(
        "windsurf",
        "Windsurf",
        2,
        &["windsurf"],
        &["Windsurf"],
        &["Windsurf"],
        &["windsurf"],
    ),
    editor(
        "zed",
        "Zed",
        3,
        &["zed", "zeditor"],
        &["Zed"],
        &["Zed"],
        &["zed", "dev.zed.Zed"],
    ),
    editor(
        "vscode",
        "VS Code",
        4,
        &["code", "code-insiders"],
        &["Visual Studio Code"],
        &["Visual Studio Code", "VS Code"],
        &["code", "com.visualstudio.code", "visual-studio-code"],
    ),
    editor(
        "vscodium",
        "VSCodium",
        5,
        &["codium", "vscodium"],
        &["VSCodium"],
        &["VSCodium"],
        &["codium", "com.vscodium.codium"],
    ),
    editor(
        "sublime",
        "Sublime Text",
        6,
        &["subl", "sublime_text"],
        &["Sublime Text", "Sublime Text 4"],
        &["Sublime Text"],
        &["sublime_text", "sublime-text"],
    ),
    AppSpec {
        id: "nova",
        kind: AppKind::Editor,
        display_name: "Nova",
        rank: 7,
        mac: Some(MacSpec {
            app_names: &["Nova"],
            cli_names: &[],
            launch: MacLaunch::OpenFolder,
        }),
        linux: None,
    },
    terminal(
        "terminal",
        "Terminal",
        0,
        Some(mac_terminal(&["Terminal"], MacLaunch::OpenFolder)),
        None,
    ),
    terminal(
        "gnome-terminal",
        "GNOME Terminal",
        1,
        None,
        Some(linux_terminal(
            &["gnome-terminal"],
            CwdArgs::Flags(&["--working-directory"]),
            true,
        )),
    ),
    terminal(
        "konsole",
        "Konsole",
        2,
        None,
        Some(linux_terminal(
            &["konsole"],
            CwdArgs::Flags(&["--workdir"]),
            true,
        )),
    ),
    terminal(
        "xfce4-terminal",
        "Xfce Terminal",
        3,
        None,
        Some(linux_terminal(
            &["xfce4-terminal"],
            CwdArgs::Flags(&["--working-directory"]),
            true,
        )),
    ),
    terminal(
        "iterm2",
        "iTerm2",
        4,
        Some(mac_terminal(&["iTerm"], MacLaunch::OpenFolder)),
        None,
    ),
    terminal(
        "kitty",
        "Kitty",
        5,
        Some(mac_terminal(
            &["kitty"],
            MacLaunch::BundleExec {
                exe: "Contents/MacOS/kitty",
                args: &["--single-instance", "--directory"],
            },
        )),
        Some(linux_terminal(
            &["kitty"],
            CwdArgs::Flags(&["--directory"]),
            true,
        )),
    ),
    terminal(
        "alacritty",
        "Alacritty",
        6,
        None,
        Some(linux_terminal(
            &["alacritty"],
            CwdArgs::Flags(&["--working-directory"]),
            true,
        )),
    ),
    terminal(
        "wezterm",
        "WezTerm",
        7,
        Some(mac_terminal(
            &["WezTerm"],
            MacLaunch::BundleExec {
                exe: "Contents/MacOS/wezterm",
                args: &["start", "--cwd"],
            },
        )),
        Some(linux_terminal(
            &["wezterm"],
            CwdArgs::Flags(&["start", "--cwd"]),
            true,
        )),
    ),
    terminal(
        "ghostty",
        "Ghostty",
        8,
        Some(mac_terminal(&["Ghostty"], MacLaunch::OpenFolder)),
        Some(linux_terminal(
            &["ghostty"],
            CwdArgs::Joined("--working-directory="),
            false,
        )),
    ),
    terminal(
        "warp",
        "Warp",
        9,
        Some(mac_terminal(&["Warp"], MacLaunch::OpenFolder)),
        None,
    ),
];

/// Find one known app by id.
#[must_use]
pub fn spec_for(id: &str) -> Option<&'static AppSpec> {
    APP_SPECS.iter().find(|spec| spec.id == id)
}

/// Whether `spec` is offered on `os`.
#[must_use]
pub fn supported_on(spec: &AppSpec, os: Os) -> bool {
    match os {
        Os::Macos => spec.mac.is_some(),
        Os::Linux => spec.linux.is_some(),
    }
}

/// The known apps of `kind` offered on `os`, in rank order.
#[must_use]
pub fn specs_for(kind: AppKind, os: Os) -> Vec<&'static AppSpec> {
    let mut specs: Vec<&'static AppSpec> = APP_SPECS
        .iter()
        .filter(|spec| spec.kind == kind && supported_on(spec, os))
        .collect();
    specs.sort_by_key(|spec| spec.rank);
    specs
}

/// User-facing name for a known id, falling back to the raw id when this build
/// has no row for it (a preference written by a newer Yerd).
#[must_use]
pub fn display_name_for(id: &str) -> String {
    spec_for(id).map_or_else(|| id.to_owned(), |spec| spec.display_name.to_owned())
}

/// Programs the Linux system-default terminal chain probes, in order.
///
/// Deliberately no `x-terminal-emulator`: it is Debian's alternatives symlink
/// rather than a terminal, so the caller probes it separately and resolves the
/// link before looking its flags up.
#[must_use]
pub fn linux_system_probe_programs() -> Vec<&'static str> {
    specs_for(AppKind::Terminal, Os::Linux)
        .into_iter()
        .filter_map(|spec| spec.linux.filter(|linux| linux.system_probe))
        .filter_map(|linux| linux.cli_names.first().copied())
        .collect()
}

/// How the known Linux terminal `program` is pointed at a folder, or `None`
/// for a program not in the catalogue (the caller then relies on the child
/// inheriting the working directory).
#[must_use]
pub fn linux_terminal_cwd_args(program: &str) -> Option<CwdArgs> {
    let file_name = Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(program);
    let name = file_name.strip_suffix(".wrapper").unwrap_or(file_name);
    specs_for(AppKind::Terminal, Os::Linux)
        .into_iter()
        .filter_map(|spec| spec.linux)
        .find(|linux| linux.cli_names.contains(&name))
        .map(|linux| linux.cwd)
}

/// The arguments that point a terminal at `dir`, given its [`CwdArgs`].
#[must_use]
pub fn cwd_argv(cwd: CwdArgs, dir: &Path) -> Vec<OsString> {
    match cwd {
        CwdArgs::Positional => vec![dir.as_os_str().to_owned()],
        CwdArgs::Flags(flags) => flags
            .iter()
            .map(OsString::from)
            .chain(std::iter::once(dir.as_os_str().to_owned()))
            .collect(),
        CwdArgs::Joined(prefix) => {
            let mut joined = OsString::from(prefix);
            joined.push(dir.as_os_str());
            vec![joined]
        }
    }
}

/// The program and arguments for a macOS [`MacLaunch::BundleExec`] app.
#[must_use]
pub fn bundle_exec_command(
    bundle: &Path,
    exe: &str,
    args: &[&str],
    dir: &Path,
) -> (PathBuf, Vec<OsString>) {
    let arguments = args
        .iter()
        .map(OsString::from)
        .chain(std::iter::once(dir.as_os_str().to_owned()))
        .collect();
    (bundle.join(exe), arguments)
}

/// Return extra macOS CLI directories used when the GUI has no shell `PATH`.
#[must_use]
pub fn ide_cli_candidates_macos(home: Option<&Path>) -> Vec<PathBuf> {
    let mut candidates = vec![
        PathBuf::from("/usr/local/bin"),
        PathBuf::from("/opt/homebrew/bin"),
    ];
    if let Some(home) = home {
        candidates.push(home.join("Library/Application Support/JetBrains/Toolbox/scripts"));
    }
    candidates
}

/// Return extra Linux CLI directories used when the GUI has no shell `PATH`.
/// Covers the Flatpak, Snap, Nix, and `JetBrains` Toolbox export directories a
/// desktop-launched process does not inherit.
#[must_use]
pub fn ide_cli_candidates_linux(home: Option<&Path>) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(home) = home {
        candidates.push(home.join(".local/bin"));
    }
    candidates.push(PathBuf::from("/var/lib/flatpak/exports/bin"));
    if let Some(home) = home {
        candidates.push(home.join(".local/share/flatpak/exports/bin"));
    }
    candidates.push(PathBuf::from("/snap/bin"));
    if let Some(home) = home {
        candidates.push(home.join(".nix-profile/bin"));
    }
    candidates.push(PathBuf::from("/run/current-system/sw/bin"));
    if let Some(home) = home {
        candidates.push(home.join(".local/share/JetBrains/Toolbox/scripts"));
    }
    candidates
}

/// Return the macOS application roots scanned for app bundles.
#[must_use]
pub fn mac_application_locations(home: Option<&Path>) -> Vec<PathBuf> {
    let mut locations = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
        PathBuf::from("/Network/Applications"),
    ];
    if let Some(home) = home {
        locations.push(home.join("Applications"));
        locations.push(home.join("Library/Application Support/JetBrains/Toolbox/apps"));
    }
    locations
}

/// Return whether a desktop-entry `Name` identifies the selected app.
#[must_use]
pub fn desktop_name_matches(id: &str, name: &str) -> bool {
    spec_for(id)
        .and_then(|spec| spec.linux)
        .is_some_and(|linux| {
            linux
                .desktop_names
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(name.trim()))
        })
}

fn mac_preview_label_matches(value: &str) -> bool {
    ["Beta", "Canary", "EAP", "Insiders", "Nightly", "Preview"]
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(value))
}

fn mac_version_matches(value: &str) -> bool {
    let mut components = value.split('.');
    components.next().is_some_and(|component| {
        !component.is_empty()
            && component
                .chars()
                .all(|character| character.is_ascii_digit())
    }) && components.all(|component| {
        !component.is_empty()
            && component
                .chars()
                .all(|character| character.is_ascii_digit())
    })
}

fn mac_app_suffix_matches(suffix: &str) -> bool {
    let Some(suffix) = suffix.strip_prefix(' ') else {
        return false;
    };
    let mut words = suffix.split_whitespace();
    let Some(first) = words.next() else {
        return false;
    };
    if mac_version_matches(first) {
        return match words.next() {
            None => true,
            Some(label) if mac_preview_label_matches(label) => words.next().is_none(),
            Some(_) => false,
        };
    }
    if words.next().is_none() && mac_preview_label_matches(first) {
        return true;
    }
    let Some(label) = suffix.strip_prefix("- ") else {
        return false;
    };
    mac_preview_label_matches(label)
}

/// Return whether a macOS application bundle name identifies the selected app.
/// Versioned and preview bundle names may add a suffix after the known name:
/// `PhpStorm 2025.1`, `PhpStorm 2025.1 EAP`, `Visual Studio Code - Insiders`,
/// and the bare-label form Zed ships its preview channel under, `Zed Preview`.
#[must_use]
pub fn mac_app_name_matches(id: &str, name: &str) -> bool {
    let name = name.trim();
    spec_for(id).and_then(|spec| spec.mac).is_some_and(|mac| {
        mac.app_names.iter().any(|candidate| {
            if name.eq_ignore_ascii_case(candidate) {
                return true;
            }
            let Some(prefix) = name.get(..candidate.len()) else {
                return false;
            };
            let Some(suffix) = name.get(candidate.len()..) else {
                return false;
            };
            prefix.eq_ignore_ascii_case(candidate) && mac_app_suffix_matches(suffix)
        })
    })
}

fn desktop_id_matches(id: &str, file_name: &str) -> bool {
    let entry_id = file_name
        .trim()
        .strip_suffix(".desktop")
        .unwrap_or(file_name)
        .rsplit('/')
        .next()
        .unwrap_or_default();
    spec_for(id)
        .and_then(|spec| spec.linux)
        .is_some_and(|linux| {
            linux
                .desktop_ids
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(entry_id))
        })
}

fn executable_name(value: &str) -> Option<&str> {
    let value = value.trim();
    let executable = if let Some(quoted) = value.strip_prefix('"') {
        quoted.split_once('"').map_or(quoted, |(value, _)| value)
    } else if let Some(quoted) = value.strip_prefix('\'') {
        quoted.split_once('\'').map_or(quoted, |(value, _)| value)
    } else {
        value.split_whitespace().next().unwrap_or_default()
    };
    executable
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
}

fn desktop_exec_matches(id: &str, exec: &str) -> bool {
    let Some(executable) = executable_name(exec) else {
        return false;
    };
    spec_for(id)
        .and_then(|spec| spec.linux)
        .is_some_and(|linux| {
            linux
                .cli_names
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(executable))
        })
}

/// The `[Desktop Entry]` fields Yerd reads from an application entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DesktopEntry {
    /// The untranslated `Name`, with string escapes decoded.
    pub name: Option<String>,
    /// The `Exec` line, with string escapes decoded.
    pub exec: Option<String>,
    /// The `Icon` name or path.
    pub icon: Option<String>,
    /// `NoDisplay=true`: the entry is not meant for menus.
    pub no_display: bool,
    /// `Hidden=true`: the entry counts as deleted.
    pub hidden: bool,
}

impl DesktopEntry {
    /// The values `Exec` field codes expand to, for the entry read from
    /// `desktop_file` when that path is known.
    #[must_use]
    pub fn exec_context<'a>(&'a self, desktop_file: Option<&'a Path>) -> ExecContext<'a> {
        ExecContext {
            name: self.name.as_deref(),
            icon: self.icon.as_deref().filter(|icon| !icon.is_empty()),
            desktop_file,
        }
    }
}

/// What the `%c`, `%i` and `%k` field codes of an `Exec` line expand to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExecContext<'a> {
    /// The entry's `Name`, for `%c`.
    pub name: Option<&'a str>,
    /// The entry's `Icon`, for `%i`.
    pub icon: Option<&'a str>,
    /// The desktop file's location, for `%k`.
    pub desktop_file: Option<&'a Path>,
}

/// Decode the string-value escapes of the desktop entry spec: `\s`, `\n`,
/// `\t`, `\r` and `\\`. Any other backslash pair is kept as written, so the
/// `Exec` quoting rules still see it.
fn decode_escapes(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(character) = chars.next() {
        if character != '\\' {
            out.push(character);
            continue;
        }
        match chars.next() {
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\\') | None => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
        }
    }
    out
}

/// Parse the `[Desktop Entry]` group of a desktop file. Returns `None` unless
/// it declares `Type=Application`. Other groups (actions) are ignored. String
/// escapes in `Name`, `Exec` and `Icon` are decoded.
#[must_use]
pub fn parse_desktop_entry(text: &str) -> Option<DesktopEntry> {
    let mut in_desktop_entry = false;
    let mut is_application = false;
    let mut entry = DesktopEntry::default();

    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_desktop_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "Type" => is_application = value == "Application",
            "Name" => entry.name = Some(decode_escapes(value)),
            "Exec" => entry.exec = Some(decode_escapes(value)),
            "Icon" => entry.icon = Some(decode_escapes(value)),
            "NoDisplay" => entry.no_display = value == "true",
            "Hidden" => entry.hidden = value == "true",
            _ => {}
        }
    }

    is_application.then_some(entry)
}

/// Return whether desktop-entry text describes the selected app.
#[must_use]
pub fn desktop_entry_matches(id: &str, file_name: &str, text: &str) -> bool {
    let Some(entry) = parse_desktop_entry(text) else {
        return false;
    };
    entry
        .name
        .as_deref()
        .is_some_and(|value| desktop_name_matches(id, value))
        || desktop_id_matches(id, file_name)
        || entry
            .exec
            .as_deref()
            .is_some_and(|value| desktop_exec_matches(id, value))
}

/// Desktop-entry field codes for file and URL arguments, plus deprecated ones.
/// Yerd passes no files, so they are dropped. `%i` is here for when it sits
/// inside a longer argument, where it can't expand to its two arguments.
const DROPPED_FIELD_CODES: &[char] = &['f', 'F', 'u', 'U', 'd', 'D', 'n', 'N', 'i', 'v', 'm'];

fn split_exec(exec: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_token = false;
    let mut quoted = false;
    let mut chars = exec.chars();
    while let Some(character) = chars.next() {
        if quoted {
            match character {
                '"' => quoted = false,
                '\\' => current.extend(chars.next()),
                other => current.push(other),
            }
        } else if character == '"' {
            quoted = true;
            in_token = true;
        } else if character.is_whitespace() {
            if in_token {
                args.push(std::mem::take(&mut current));
                in_token = false;
            }
        } else {
            current.push(character);
            in_token = true;
        }
    }
    if in_token {
        args.push(current);
    }
    args
}

fn expand_field_codes(arg: &str, context: &ExecContext<'_>) -> Vec<String> {
    if arg == "%i" {
        return context
            .icon
            .map(|icon| vec!["--icon".to_owned(), icon.to_owned()])
            .unwrap_or_default();
    }
    let mut out = String::new();
    let mut had_code = false;
    let mut chars = arg.chars();
    while let Some(character) = chars.next() {
        if character != '%' {
            out.push(character);
            continue;
        }
        match chars.next() {
            Some('%') | None => out.push('%'),
            Some('c') => {
                had_code = true;
                out.push_str(context.name.unwrap_or_default());
            }
            Some('k') => {
                had_code = true;
                if let Some(path) = context.desktop_file {
                    out.push_str(&path.to_string_lossy());
                }
            }
            Some(code) if DROPPED_FIELD_CODES.contains(&code) => had_code = true,
            Some(other) => {
                out.push('%');
                out.push(other);
            }
        }
    }
    if had_code && out.is_empty() {
        Vec::new()
    } else {
        vec![out]
    }
}

/// Split a decoded desktop-entry `Exec` value into argv. Double-quoted
/// arguments may contain spaces and backslash escapes. `%c` becomes the entry
/// name, `%k` the desktop file's path and a standalone `%i` becomes
/// `--icon <Icon>`; each is dropped when its value is unknown. The file and URL
/// codes (`%f %F %u %U` and the deprecated ones) are dropped, and `%%` becomes
/// `%`.
#[must_use]
pub fn desktop_exec_argv(exec: &str, context: &ExecContext<'_>) -> Vec<String> {
    split_exec(exec)
        .iter()
        .flat_map(|arg| expand_field_codes(arg, context))
        .collect()
}

/// Window-selection flags that may precede the folder flag in a custom
/// terminal's `Exec` line without changing what the folder flag applies to.
const WINDOW_SELECTION_FLAGS: &[&str] = &["--window", "--tab", "--new-window", "--new-tab"];

/// The program and arguments for a custom Linux terminal picked by its desktop
/// entry, or `None` for an empty `Exec` line. The caller also sets the working
/// directory, but some terminals (GNOME Terminal's D-Bus server among them)
/// ignore it, so a program in the catalogue gets its folder arguments appended
/// when its launcher has no extra options: no arguments at all, or only
/// window-selection flags such as `--window`. A positional or subcommand form
/// (such as `wezterm start --cwd`) needs no arguments at all. Any other `Exec`
/// line is left untouched, since its arguments may be a subcommand or a
/// command to run that the folder arguments would break.
#[must_use]
pub fn linux_custom_terminal_command(
    exec: &str,
    context: &ExecContext<'_>,
    dir: &Path,
) -> Option<(String, Vec<OsString>)> {
    let words = desktop_exec_argv(exec, context);
    let (program, rest) = words.split_first()?;
    let appended = linux_terminal_cwd_args(program)
        .filter(|cwd| cwd_args_appendable(*cwd, rest))
        .map(|cwd| cwd_argv(cwd, dir))
        .unwrap_or_default();
    let arguments = rest.iter().map(OsString::from).chain(appended).collect();
    Some((program.clone(), arguments))
}

fn cwd_args_appendable(cwd: CwdArgs, exec_args: &[String]) -> bool {
    match cwd {
        CwdArgs::Flags([flag]) if flag.starts_with('-') => exec_args
            .iter()
            .all(|arg| WINDOW_SELECTION_FLAGS.contains(&arg.as_str())),
        CwdArgs::Joined(_) => exec_args
            .iter()
            .all(|arg| WINDOW_SELECTION_FLAGS.contains(&arg.as_str())),
        CwdArgs::Positional | CwdArgs::Flags(_) => exec_args.is_empty(),
    }
}

/// How a custom macOS terminal bundle is launched: the launch mode of the
/// catalogue terminal its bundle name matches, else `open -a`. The `kitty`
/// and `wezterm` bundles ignore folder open events, so a custom pick of either
/// still needs its bundle executable.
#[must_use]
pub fn mac_custom_terminal_launch(bundle: &Path) -> MacLaunch {
    let Some(stem) = bundle.file_stem().and_then(|stem| stem.to_str()) else {
        return MacLaunch::OpenFolder;
    };
    specs_for(AppKind::Terminal, Os::Macos)
        .into_iter()
        .find(|spec| mac_app_name_matches(spec.id, stem))
        .and_then(|spec| spec.mac)
        .map_or(MacLaunch::OpenFolder, |mac| mac.launch)
}

/// One application entry offered by the Linux custom-app picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopApp {
    /// The desktop-file id, such as `org.gnome.Ptyxis.desktop`.
    pub id: String,
    /// The entry's `Name`.
    pub name: String,
}

/// How a detected app is started.
///
/// `Application` is the host's indirect launch handle: a `.desktop` entry path
/// on Linux, a `.app` bundle path on macOS. Keeping it OS-neutral lets every
/// adapter implement the same arms without a `cfg`-gated variant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchTarget {
    /// A command-line launcher invoked directly with the project path.
    Cli(PathBuf),
    /// A desktop-integration handle opened through the host's launcher.
    Application(PathBuf),
}

/// Which app a [`DetectedApp`] is: a catalogue row or a user-picked custom app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppRef {
    /// A catalogue app, by id.
    Known(&'static str),
    /// A custom app, by its stored target.
    Custom(String),
}

impl AppRef {
    /// The catalogue id or the custom target.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Known(id) => id,
            Self::Custom(target) => target,
        }
    }
}

/// One app available on this host, with the target used to launch it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetectedApp {
    /// Editor or terminal.
    pub kind: AppKind,
    /// Catalogue id or custom target.
    pub id: AppRef,
    /// User-facing name.
    pub display_name: String,
    /// Resolved launch target.
    pub launch: LaunchTarget,
}

impl DetectedApp {
    /// A resolved custom app.
    #[must_use]
    pub fn custom(kind: AppKind, target: &str, name: &str, launch: LaunchTarget) -> Self {
        Self {
            kind,
            id: AppRef::Custom(target.to_owned()),
            display_name: name.to_owned(),
            launch,
        }
    }

    /// A detected catalogue app.
    #[must_use]
    pub fn known(spec: &'static AppSpec, launch: LaunchTarget) -> Self {
        Self {
            kind: spec.kind,
            id: AppRef::Known(spec.id),
            display_name: spec.display_name.to_owned(),
            launch,
        }
    }
}

/// What a resolution picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick<'a> {
    /// Launch this available app.
    App(&'a DetectedApp),
    /// Use the system default: the folder opener or the default terminal.
    System,
}

/// The outcome of [`resolve`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolution<'a> {
    /// The app to launch.
    pub pick: Pick<'a>,
    /// Name of the first stored choice that was not available, if any.
    pub missing: Option<String>,
}

fn choice_name(choice: &AppChoice) -> String {
    match choice {
        AppChoice::System => String::new(),
        AppChoice::Known { id } => display_name_for(id),
        AppChoice::Custom { name, .. } => name.clone(),
    }
}

fn find_available<'a>(
    kind: AppKind,
    choice: &AppChoice,
    available: &'a [DetectedApp],
) -> Option<&'a DetectedApp> {
    available
        .iter()
        .filter(|app| app.kind == kind)
        .find(|app| match (choice, &app.id) {
            (AppChoice::Known { id }, AppRef::Known(found)) => id == found,
            (AppChoice::Custom { target, .. }, AppRef::Custom(found)) => target == found,
            _ => false,
        })
}

fn best_detected_editor(available: &[DetectedApp]) -> Option<&DetectedApp> {
    available
        .iter()
        .filter(|app| app.kind == AppKind::Editor)
        .filter_map(|app| match app.id {
            AppRef::Known(id) => spec_for(id).map(|spec| (spec.rank, app)),
            AppRef::Custom(_) => None,
        })
        .min_by_key(|(rank, _)| *rank)
        .map(|(_, app)| app)
}

/// Walk the preference chain for `kind`: the site override (editors only),
/// then the global choice, then auto. Auto is the best-ranked detected editor,
/// or the system default terminal. A stored choice that is not in `available`
/// falls through to the next link and is reported as `missing`.
#[must_use]
pub fn resolve<'a>(
    kind: AppKind,
    site_override: Option<&AppChoice>,
    global: Option<&AppChoice>,
    available: &'a [DetectedApp],
) -> Resolution<'a> {
    let site_override = match kind {
        AppKind::Editor => site_override,
        AppKind::Terminal => None,
    };
    let mut missing = None;
    for choice in [site_override, global].into_iter().flatten() {
        if *choice == AppChoice::System {
            return Resolution {
                pick: Pick::System,
                missing,
            };
        }
        if let Some(app) = find_available(kind, choice, available) {
            return Resolution {
                pick: Pick::App(app),
                missing,
            };
        }
        if missing.is_none() {
            missing = Some(choice_name(choice));
        }
    }
    let pick = match kind {
        AppKind::Editor => best_detected_editor(available).map_or(Pick::System, Pick::App),
        AppKind::Terminal => Pick::System,
    };
    Resolution { pick, missing }
}

/// Whether a previously detected app's launch path still exists. A session
/// cache can outlive an uninstall; filtering it through this before resolving
/// makes a removed app fall through as missing instead of failing to spawn.
/// `exists` is injected so the check stays pure.
#[must_use]
pub fn still_present(app: &DetectedApp, exists: impl Fn(&Path) -> bool) -> bool {
    match &app.launch {
        LaunchTarget::Cli(path) | LaunchTarget::Application(path) => exists(path),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn ids(specs: &[&AppSpec]) -> Vec<&'static str> {
        specs.iter().map(|spec| spec.id).collect()
    }

    #[test]
    fn editor_rank_order_is_the_documented_auto_detect_preference() {
        let editors: Vec<&AppSpec> = APP_SPECS
            .iter()
            .filter(|spec| spec.kind == AppKind::Editor)
            .collect();
        let mut ranked = editors.clone();
        ranked.sort_by_key(|spec| spec.rank);
        assert_eq!(
            ids(&ranked),
            vec!["phpstorm", "cursor", "windsurf", "zed", "vscode", "vscodium", "sublime", "nova"]
        );
    }

    #[test]
    fn ids_are_unique_across_the_catalogue_and_ranks_within_a_kind() {
        let mut all: Vec<&str> = APP_SPECS.iter().map(|spec| spec.id).collect();
        all.sort_unstable();
        let count = all.len();
        all.dedup();
        assert_eq!(all.len(), count);

        for kind in [AppKind::Editor, AppKind::Terminal] {
            let mut ranks: Vec<u8> = APP_SPECS
                .iter()
                .filter(|spec| spec.kind == kind)
                .map(|spec| spec.rank)
                .collect();
            ranks.sort_unstable();
            let count = ranks.len();
            ranks.dedup();
            assert_eq!(ranks.len(), count, "{kind:?}");
        }
    }

    #[test]
    fn every_spec_is_reachable_by_id() {
        for spec in APP_SPECS {
            assert!(spec_for(spec.id).is_some());
            assert!(spec.mac.is_some() || spec.linux.is_some(), "{}", spec.id);
        }
        assert!(spec_for("system").is_none());
    }

    #[test]
    fn specs_for_lists_each_kind_per_os() {
        let cases = [
            (
                AppKind::Terminal,
                Os::Macos,
                vec!["terminal", "iterm2", "kitty", "wezterm", "ghostty", "warp"],
            ),
            (
                AppKind::Terminal,
                Os::Linux,
                vec![
                    "gnome-terminal",
                    "konsole",
                    "xfce4-terminal",
                    "kitty",
                    "alacritty",
                    "wezterm",
                    "ghostty",
                ],
            ),
            (
                AppKind::Editor,
                Os::Macos,
                vec![
                    "phpstorm", "cursor", "windsurf", "zed", "vscode", "vscodium", "sublime",
                    "nova",
                ],
            ),
            (
                AppKind::Editor,
                Os::Linux,
                vec![
                    "phpstorm", "cursor", "windsurf", "zed", "vscode", "vscodium", "sublime",
                ],
            ),
        ];
        for (kind, os, expected) in cases {
            assert_eq!(ids(&specs_for(kind, os)), expected, "{kind:?} {os:?}");
        }
    }

    #[test]
    fn system_probe_keeps_the_historical_terminal_order() {
        assert_eq!(
            linux_system_probe_programs(),
            vec![
                "gnome-terminal",
                "konsole",
                "xfce4-terminal",
                "kitty",
                "alacritty",
                "wezterm"
            ]
        );
    }

    #[test]
    fn display_names_fall_back_to_the_raw_id() {
        assert_eq!(display_name_for("phpstorm"), "PhpStorm");
        assert_eq!(display_name_for("iterm2"), "iTerm2");
        assert_eq!(display_name_for("not-an-app"), "not-an-app");
    }

    #[test]
    fn known_programs_map_to_their_cwd_args() {
        let cases = [
            ("konsole", Some(CwdArgs::Flags(&["--workdir"]))),
            (
                "gnome-terminal",
                Some(CwdArgs::Flags(&["--working-directory"])),
            ),
            ("kitty", Some(CwdArgs::Flags(&["--directory"]))),
            ("alacritty", Some(CwdArgs::Flags(&["--working-directory"]))),
            (
                "xfce4-terminal",
                Some(CwdArgs::Flags(&["--working-directory"])),
            ),
            ("wezterm", Some(CwdArgs::Flags(&["start", "--cwd"]))),
            ("ghostty", Some(CwdArgs::Joined("--working-directory="))),
            ("x-terminal-emulator", None),
            ("xterm", None),
            ("code", None),
            ("", None),
        ];
        for (program, expected) in cases {
            assert_eq!(
                linux_terminal_cwd_args(program),
                expected,
                "program: {program}"
            );
        }
    }

    #[test]
    fn absolute_paths_match_on_the_file_name() {
        let cases = [
            ("/usr/bin/konsole", Some(CwdArgs::Flags(&["--workdir"]))),
            (
                "/opt/kitty/bin/kitty",
                Some(CwdArgs::Flags(&["--directory"])),
            ),
            ("/usr/local/bin/xterm", None),
        ];
        for (program, expected) in cases {
            assert_eq!(
                linux_terminal_cwd_args(program),
                expected,
                "program: {program}"
            );
        }
    }

    #[test]
    fn debian_wrapper_scripts_match_the_terminal_they_wrap() {
        let cases = [
            (
                "gnome-terminal.wrapper",
                Some(CwdArgs::Flags(&["--working-directory"])),
            ),
            (
                "/usr/bin/gnome-terminal.wrapper",
                Some(CwdArgs::Flags(&["--working-directory"])),
            ),
            ("xterm.wrapper", None),
        ];
        for (program, expected) in cases {
            assert_eq!(
                linux_terminal_cwd_args(program),
                expected,
                "program: {program}"
            );
        }
    }

    #[test]
    fn cwd_argv_builds_each_form() {
        let dir = Path::new("/srv/my site");
        let cases = [
            (CwdArgs::Positional, vec!["/srv/my site"]),
            (
                CwdArgs::Flags(&["start", "--cwd"]),
                vec!["start", "--cwd", "/srv/my site"],
            ),
            (
                CwdArgs::Joined("--working-directory="),
                vec!["--working-directory=/srv/my site"],
            ),
        ];
        for (cwd, expected) in cases {
            let expected: Vec<OsString> = expected.into_iter().map(OsString::from).collect();
            assert_eq!(cwd_argv(cwd, dir), expected, "{cwd:?}");
        }
    }

    #[test]
    fn bundle_exec_command_runs_the_bundled_executable() {
        let (program, args) = bundle_exec_command(
            Path::new("/Applications/kitty.app"),
            "Contents/MacOS/kitty",
            &["--single-instance", "--directory"],
            Path::new("/srv/blog"),
        );
        assert_eq!(
            program,
            PathBuf::from("/Applications/kitty.app/Contents/MacOS/kitty")
        );
        assert_eq!(
            args,
            vec![
                OsString::from("--single-instance"),
                OsString::from("--directory"),
                OsString::from("/srv/blog"),
            ]
        );
    }

    #[test]
    fn mac_bundle_exec_rows_name_their_executable() {
        for (id, exe) in [
            ("kitty", "Contents/MacOS/kitty"),
            ("wezterm", "Contents/MacOS/wezterm"),
        ] {
            let launch = spec_for(id).and_then(|spec| spec.mac).map(|mac| mac.launch);
            assert!(
                matches!(launch, Some(MacLaunch::BundleExec { exe: found, .. }) if found == exe),
                "{id}"
            );
        }
    }

    #[test]
    fn desktop_entries_match_only_the_application_group() {
        let zed = "# comment\n[Desktop Entry]\nType=Application\nName=Zed\nExec=zeditor %U\n";
        assert!(desktop_entry_matches("zed", "dev.zed.Zed.desktop", zed));
        assert!(!desktop_entry_matches("vscode", "dev.zed.Zed.desktop", zed));

        let wrong_type = "[Desktop Entry]\nType=Link\nName=Zed\n";
        assert!(!desktop_entry_matches(
            "zed",
            "dev.zed.Zed.desktop",
            wrong_type
        ));
    }

    #[test]
    fn desktop_entries_match_known_ids_and_exec_commands() {
        let vscode = "[Desktop Entry]\nType=Application\nName=Code Editor\nExec=/usr/bin/code %F\n";
        assert!(desktop_entry_matches("vscode", "code.desktop", vscode));

        let phpstorm = "[Desktop Entry]\nType=Application\nName=JetBrains IDE\nExec=\"/opt/PhpStorm/bin/phpstorm\" %f\n";
        assert!(desktop_entry_matches(
            "phpstorm",
            "jetbrains-phpstorm.desktop",
            phpstorm
        ));

        let unrelated = "[Desktop Entry]\nType=Application\nName=Codecs\nExec=codecs\n";
        assert!(!desktop_entry_matches(
            "vscode",
            "codecs.desktop",
            unrelated
        ));
    }

    #[test]
    fn bare_code_name_matches_only_with_a_vs_code_exec_or_id() {
        let packaged = "[Desktop Entry]\nType=Application\nName=Code\nExec=code %F\n";
        assert!(desktop_entry_matches(
            "vscode",
            "unrelated.desktop",
            packaged
        ));

        let impostor = "[Desktop Entry]\nType=Application\nName=Code\nExec=some-other-editor %F\n";
        assert!(!desktop_entry_matches(
            "vscode",
            "unrelated.desktop",
            impostor
        ));
    }

    #[test]
    fn vscodium_matches_its_names_ids_and_exec_commands() {
        let by_name = "[Desktop Entry]\nType=Application\nName=VSCodium\nExec=/usr/bin/codium %F\n";
        assert!(desktop_entry_matches(
            "vscodium",
            "unrelated.desktop",
            by_name
        ));

        let by_id = "[Desktop Entry]\nType=Application\nName=Editor\nExec=editor\n";
        assert!(desktop_entry_matches(
            "vscodium",
            "com.vscodium.codium.desktop",
            by_id
        ));

        assert!(mac_app_name_matches("vscodium", "VSCodium"));
        assert!(!mac_app_name_matches("vscodium", "VSCodium Backup"));
    }

    #[test]
    fn mac_app_names_match_versioned_and_preview_bundles() {
        let cases = [
            ("phpstorm", "PhpStorm 2025.1", true),
            ("phpstorm", "PhpStorm 2025.1 EAP", true),
            ("vscode", "Visual Studio Code - Insiders", true),
            ("zed", "Zed Preview", true),
            ("zed", "Zed Nightly", true),
            ("cursor", "Cursor Nightly", true),
            ("nova", "Nova", true),
            ("terminal", "Terminal", true),
            ("iterm2", "iTerm", true),
            ("ghostty", "Ghostty", true),
            ("vscode", "Codecs", false),
            ("vscode", "Visual Studio Code - Backup", false),
            ("zed", "Zed Backup", false),
            ("zed", "Zed Preview Copy", false),
            ("zed", "Zed Old Preview", false),
            ("cursor", "Cursor 2 Backup", false),
            ("konsole", "Konsole", false),
        ];

        for (id, name, expected) in cases {
            assert_eq!(
                mac_app_name_matches(id, name),
                expected,
                "unexpected match result for {name}"
            );
        }
    }

    #[test]
    fn nova_is_not_offered_on_linux() {
        assert!(!desktop_entry_matches(
            "nova",
            "nova.desktop",
            "[Desktop Entry]\nType=Application\nName=Nova\nExec=nova\n"
        ));
    }

    #[test]
    fn macos_cli_candidates_include_common_gui_launch_paths() {
        let home = PathBuf::from("/Users/test");
        assert_eq!(
            ide_cli_candidates_macos(Some(&home)),
            vec![
                PathBuf::from("/usr/local/bin"),
                PathBuf::from("/opt/homebrew/bin"),
                PathBuf::from("/Users/test/Library/Application Support/JetBrains/Toolbox/scripts"),
            ]
        );
        assert_eq!(
            ide_cli_candidates_macos(None),
            vec![
                PathBuf::from("/usr/local/bin"),
                PathBuf::from("/opt/homebrew/bin")
            ]
        );
    }

    #[test]
    fn linux_cli_candidates_include_common_gui_launch_paths() {
        let home = PathBuf::from("/home/test");
        assert_eq!(
            ide_cli_candidates_linux(Some(&home)),
            vec![
                PathBuf::from("/home/test/.local/bin"),
                PathBuf::from("/var/lib/flatpak/exports/bin"),
                PathBuf::from("/home/test/.local/share/flatpak/exports/bin"),
                PathBuf::from("/snap/bin"),
                PathBuf::from("/home/test/.nix-profile/bin"),
                PathBuf::from("/run/current-system/sw/bin"),
                PathBuf::from("/home/test/.local/share/JetBrains/Toolbox/scripts"),
            ]
        );
        assert_eq!(
            ide_cli_candidates_linux(None),
            vec![
                PathBuf::from("/var/lib/flatpak/exports/bin"),
                PathBuf::from("/snap/bin"),
                PathBuf::from("/run/current-system/sw/bin"),
            ]
        );
    }

    #[test]
    fn macos_application_locations_include_supported_roots() {
        let home = PathBuf::from("/Users/test");
        assert_eq!(
            mac_application_locations(Some(&home)),
            vec![
                PathBuf::from("/Applications"),
                PathBuf::from("/System/Applications"),
                PathBuf::from("/Network/Applications"),
                PathBuf::from("/Users/test/Applications"),
                PathBuf::from("/Users/test/Library/Application Support/JetBrains/Toolbox/apps"),
            ]
        );
        assert_eq!(
            mac_application_locations(None),
            vec![
                PathBuf::from("/Applications"),
                PathBuf::from("/System/Applications"),
                PathBuf::from("/Network/Applications")
            ]
        );
    }

    #[test]
    fn parse_desktop_entry_reads_the_main_group() {
        let text = "[Desktop Entry]\nType=Application\nName=Ptyxis\nName[fr]=Terminal\nExec=ptyxis --new-window\nNoDisplay=true\n[Desktop Action new]\nName=New\nExec=ptyxis --tab\n";
        assert_eq!(
            parse_desktop_entry(text),
            Some(DesktopEntry {
                name: Some("Ptyxis".to_owned()),
                exec: Some("ptyxis --new-window".to_owned()),
                icon: None,
                no_display: true,
                hidden: false,
            })
        );
        let hidden = "[Desktop Entry]\nType=Application\nName=Gone\nHidden=true\n";
        assert!(parse_desktop_entry(hidden).unwrap().hidden);
        assert_eq!(
            parse_desktop_entry("[Desktop Entry]\nType=Link\nName=X\n"),
            None
        );
        assert_eq!(parse_desktop_entry("Type=Application\n"), None);
    }

    #[test]
    fn linux_custom_terminal_command_appends_cwd_args_only_to_plain_launchers() {
        type Expected<'a> = Option<(&'a str, Vec<&'a str>)>;
        let dir = Path::new("/srv/my site");
        let cases: &[(&str, Expected)] = &[
            (
                "gnome-terminal",
                Some((
                    "gnome-terminal",
                    vec!["--working-directory", "/srv/my site"],
                )),
            ),
            (
                "/usr/bin/kitty %U",
                Some(("/usr/bin/kitty", vec!["--directory", "/srv/my site"])),
            ),
            (
                "alacritty",
                Some(("alacritty", vec!["--working-directory", "/srv/my site"])),
            ),
            (
                "ghostty",
                Some(("ghostty", vec!["--working-directory=/srv/my site"])),
            ),
            (
                "xfce4-terminal",
                Some((
                    "xfce4-terminal",
                    vec!["--working-directory", "/srv/my site"],
                )),
            ),
            (
                "wezterm",
                Some(("wezterm", vec!["start", "--cwd", "/srv/my site"])),
            ),
            (
                "gnome-terminal --window",
                Some((
                    "gnome-terminal",
                    vec!["--window", "--working-directory", "/srv/my site"],
                )),
            ),
            (
                "xfce4-terminal --tab",
                Some((
                    "xfce4-terminal",
                    vec!["--tab", "--working-directory", "/srv/my site"],
                )),
            ),
            ("wezterm --window", Some(("wezterm", vec!["--window"]))),
            (
                "kitty +kitten ssh devbox",
                Some(("kitty", vec!["+kitten", "ssh", "devbox"])),
            ),
            ("kitty @ launch", Some(("kitty", vec!["@", "launch"]))),
            (
                "alacritty msg create-window",
                Some(("alacritty", vec!["msg", "create-window"])),
            ),
            ("alacritty -e tmux", Some(("alacritty", vec!["-e", "tmux"]))),
            (
                "gnome-terminal -- htop",
                Some(("gnome-terminal", vec!["--", "htop"])),
            ),
            (
                "kitty --directory ~ --single-instance",
                Some(("kitty", vec!["--directory", "~", "--single-instance"])),
            ),
            (
                "alacritty --working-directory=/x",
                Some(("alacritty", vec!["--working-directory=/x"])),
            ),
            (
                "wezterm connect unix",
                Some(("wezterm", vec!["connect", "unix"])),
            ),
            ("ghostty -e btop", Some(("ghostty", vec!["-e", "btop"]))),
            (
                "ptyxis --new-window",
                Some(("ptyxis", vec!["--new-window"])),
            ),
            ("", None),
            ("%F", None),
        ];
        for (exec, expected) in cases {
            let actual = linux_custom_terminal_command(exec, &ExecContext::default(), dir);
            let expected = expected.as_ref().map(|(program, args)| {
                (
                    (*program).to_owned(),
                    args.iter().map(OsString::from).collect::<Vec<_>>(),
                )
            });
            assert_eq!(actual, expected, "exec {exec:?}");
        }
    }

    #[test]
    fn mac_custom_terminal_launch_matches_catalogue_bundle_names() {
        let cases: &[(&str, bool)] = &[
            ("/Applications/kitty.app", true),
            ("/Users/me/Applications/WezTerm.app", true),
            ("/Applications/iTerm.app", false),
            ("/Applications/Ghostty.app", false),
            ("/Applications/Hyper.app", false),
            ("/", false),
        ];
        for (bundle, bundle_exec) in cases {
            let launch = mac_custom_terminal_launch(Path::new(bundle));
            assert_eq!(
                matches!(launch, MacLaunch::BundleExec { .. }),
                *bundle_exec,
                "bundle {bundle}"
            );
        }
        assert_eq!(
            mac_custom_terminal_launch(Path::new("/Applications/kitty.app")),
            spec_for("kitty").unwrap().mac.unwrap().launch
        );
    }

    #[test]
    fn desktop_exec_argv_handles_quoting_and_field_codes() {
        let cases = [
            ("ptyxis --new-window %U", vec!["ptyxis", "--new-window"]),
            (
                "\"/opt/My Term/bin/term\" --flag %f",
                vec!["/opt/My Term/bin/term", "--flag"],
            ),
            ("printf 100%% %F", vec!["printf", "100%"]),
            ("term \"say \\\"hi\\\"\"", vec!["term", "say \"hi\""]),
            ("app %i %c %k", vec!["app"]),
            ("app --file=%f", vec!["app", "--file="]),
            ("  spaced   out  ", vec!["spaced", "out"]),
            ("", vec![]),
        ];
        for (exec, expected) in cases {
            assert_eq!(
                desktop_exec_argv(exec, &ExecContext::default()),
                expected,
                "exec: {exec}"
            );
        }
    }

    #[test]
    fn desktop_exec_argv_expands_name_icon_and_location() {
        let context = ExecContext {
            name: Some("My Term"),
            icon: Some("my-term"),
            desktop_file: Some(Path::new("/usr/share/applications/my.desktop")),
        };
        let cases = [
            (
                "term %i --title %c %k",
                vec![
                    "term",
                    "--icon",
                    "my-term",
                    "--title",
                    "My Term",
                    "/usr/share/applications/my.desktop",
                ],
            ),
            ("term --class=%c", vec!["term", "--class=My Term"]),
            ("term --x%i", vec!["term", "--x"]),
        ];
        for (exec, expected) in cases {
            assert_eq!(desktop_exec_argv(exec, &context), expected, "exec: {exec}");
        }
    }

    #[test]
    fn desktop_file_text_becomes_argv_with_escapes_decoded() {
        let cases = [
            (
                "Exec=\"/opt/My\\sTerm/term\" --title %c\nName=Tab\\tTerm\n",
                vec!["/opt/My Term/term", "--title", "Tab\tTerm"],
            ),
            (
                "Exec=term \"a\\\\\\\\b\" plain\\\\x\n",
                vec!["term", "a\\b", "plain\\x"],
            ),
            (
                "Exec=term %i\nIcon=utilities\\sterminal\n",
                vec!["term", "--icon", "utilities terminal"],
            ),
            ("Exec=term %i %k\nIcon=\n", vec!["term", "/apps/t.desktop"]),
        ];
        for (body, expected) in cases {
            let text = format!("[Desktop Entry]\nType=Application\n{body}");
            let entry = parse_desktop_entry(&text).unwrap();
            let context = entry.exec_context(Some(Path::new("/apps/t.desktop")));
            let argv = desktop_exec_argv(entry.exec.as_deref().unwrap(), &context);
            assert_eq!(argv, expected, "{body}");
        }
    }

    fn known(id: &'static str) -> DetectedApp {
        DetectedApp::known(
            spec_for(id).unwrap(),
            LaunchTarget::Cli(PathBuf::from(format!("/usr/bin/{id}"))),
        )
    }

    fn custom_app(kind: AppKind, target: &str, name: &str) -> DetectedApp {
        DetectedApp {
            kind,
            id: AppRef::Custom(target.to_owned()),
            display_name: name.to_owned(),
            launch: LaunchTarget::Application(PathBuf::from(target)),
        }
    }

    fn known_choice(id: &str) -> AppChoice {
        AppChoice::Known { id: id.to_owned() }
    }

    fn custom_choice(target: &str, name: &str) -> AppChoice {
        AppChoice::Custom {
            target: target.to_owned(),
            name: name.to_owned(),
        }
    }

    fn picked(resolution: &Resolution<'_>) -> Option<String> {
        match resolution.pick {
            Pick::App(app) => Some(app.id.as_str().to_owned()),
            Pick::System => None,
        }
    }

    struct Case<'a> {
        label: &'a str,
        kind: AppKind,
        site: Option<AppChoice>,
        global: Option<AppChoice>,
        available: &'a [DetectedApp],
        pick: Option<&'a str>,
        missing: Option<&'a str>,
    }

    fn check(case: &Case<'_>) {
        let resolution = resolve(
            case.kind,
            case.site.as_ref(),
            case.global.as_ref(),
            case.available,
        );
        assert_eq!(picked(&resolution).as_deref(), case.pick, "{}", case.label);
        assert_eq!(
            resolution.missing.as_deref(),
            case.missing,
            "{}",
            case.label
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn resolve_walks_the_preference_chain() {
        let nova = "/Applications/Nova.app";
        let all = vec![
            known("zed"),
            known("phpstorm"),
            known("iterm2"),
            custom_app(AppKind::Editor, nova, "Nova"),
        ];
        let only_iterm = vec![known("iterm2")];
        let editor = AppKind::Editor;
        let terminal = AppKind::Terminal;
        let cases = [
            Case {
                label: "override available",
                kind: editor,
                site: Some(known_choice("zed")),
                global: Some(known_choice("phpstorm")),
                available: &all,
                pick: Some("zed"),
                missing: None,
            },
            Case {
                label: "override missing, global available",
                kind: editor,
                site: Some(known_choice("cursor")),
                global: Some(known_choice("zed")),
                available: &all,
                pick: Some("zed"),
                missing: Some("Cursor"),
            },
            Case {
                label: "both missing, best detected editor",
                kind: editor,
                site: Some(known_choice("cursor")),
                global: Some(known_choice("sublime")),
                available: &all,
                pick: Some("phpstorm"),
                missing: Some("Cursor"),
            },
            Case {
                label: "system override",
                kind: editor,
                site: Some(AppChoice::System),
                global: Some(known_choice("zed")),
                available: &all,
                pick: None,
                missing: None,
            },
            Case {
                label: "missing override then system global",
                kind: editor,
                site: Some(known_choice("cursor")),
                global: Some(AppChoice::System),
                available: &all,
                pick: None,
                missing: Some("Cursor"),
            },
            Case {
                label: "custom override available",
                kind: editor,
                site: Some(custom_choice(nova, "Nova")),
                global: None,
                available: &all,
                pick: Some(nova),
                missing: None,
            },
            Case {
                label: "editor with nothing detected",
                kind: editor,
                site: None,
                global: None,
                available: &[],
                pick: None,
                missing: None,
            },
            Case {
                label: "terminal unset",
                kind: terminal,
                site: None,
                global: None,
                available: &all,
                pick: None,
                missing: None,
            },
            Case {
                label: "terminal ignores the site override",
                kind: terminal,
                site: Some(known_choice("iterm2")),
                global: None,
                available: &all,
                pick: None,
                missing: None,
            },
            Case {
                label: "terminal known available",
                kind: terminal,
                site: None,
                global: Some(known_choice("iterm2")),
                available: &all,
                pick: Some("iterm2"),
                missing: None,
            },
            Case {
                label: "terminal custom missing",
                kind: terminal,
                site: None,
                global: Some(custom_choice("/Applications/Hyper.app", "Hyper")),
                available: &all,
                pick: None,
                missing: Some("Hyper"),
            },
            Case {
                label: "unknown known id",
                kind: editor,
                site: None,
                global: Some(known_choice("emacs")),
                available: &[],
                pick: None,
                missing: Some("emacs"),
            },
            Case {
                label: "terminal id sent as editor",
                kind: editor,
                site: None,
                global: Some(known_choice("iterm2")),
                available: &only_iterm,
                pick: None,
                missing: Some("iTerm2"),
            },
        ];
        for case in &cases {
            check(case);
        }
    }

    #[test]
    fn auto_never_picks_a_custom_editor() {
        let available = vec![custom_app(
            AppKind::Editor,
            "/Applications/Nova.app",
            "Nova",
        )];
        let resolution = resolve(AppKind::Editor, None, None, &available);
        assert_eq!(resolution.pick, Pick::System);
    }

    #[test]
    fn still_present_checks_the_launch_path() {
        let cli = DetectedApp::known(
            spec_for("zed").unwrap(),
            LaunchTarget::Cli(PathBuf::from("/usr/bin/zed")),
        );
        let bundle = custom_app(AppKind::Editor, "/Applications/Nova.app", "Nova");
        let cases = [
            (&cli, "/usr/bin/zed", true),
            (&cli, "/elsewhere", false),
            (&bundle, "/Applications/Nova.app", true),
            (&bundle, "/usr/bin/zed", false),
        ];
        for (app, present, want) in cases {
            assert_eq!(
                still_present(app, |path| path == Path::new(present)),
                want,
                "{present}"
            );
        }
    }
}
