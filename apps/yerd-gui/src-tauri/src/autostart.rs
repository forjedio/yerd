//! Autostart + the per-user daemon service mechanism.
//!
//! Two concerns:
//! - **Daemon service** (start/stop/enable-at-login): systemd `--user` on Linux,
//!   launchd LaunchAgent on macOS. The service manager, when available, is the
//!   *single supervisor* - `start` goes through it so a later autostart-enable
//!   can't end up with a second, competing daemon. Detached spawn is used only
//!   when no service manager exists (then daemon-at-login is unsupported).
//! - **GUI autostart**: the app's own login entry. On a bundled, non-translocated
//!   macOS build this is `SMAppService.mainApp` (the "Open at Login" entry,
//!   attributed to "Yerd"); elsewhere - and on dev/translocated macOS - it falls
//!   back to `tauri-plugin-autostart`. A legacy loose `Yerd.plist` from the
//!   plugin path is migrated to SMAppService on first launch
//!   (`migrate_gui_login_if_needed`). The "start minimized" preference lives in
//!   a Rust-readable settings file (no launch arg survives `mainApp`; `main`'s
//!   `launch_probe` detects a login launch instead).
//!
//! Everything is host-side and threads failures through [`GuiError`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri_plugin_autostart::ManagerExt as _;

use crate::error::GuiError;
use crate::tray::TrayIconVariant;

// ── GUI settings file (Rust-readable, beside yerd.toml) ──────────────────────

/// User-selectable title bar control style, drawn entirely by the frontend
/// (every window is decorationless - see `tauri.conf.json`). `Auto` (default)
/// matches the host OS convention, resolved client-side from `host_platform`.
/// Persisted in `gui-settings.json` via [`title_bar_style`]. Variant names are
/// chosen so `#[serde(rename_all = "kebab-case")]` produces wire values that
/// match `host_platform`'s own strings (`"macos"`, `"linux"`, `"windows"`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum TitleBarStyle {
    #[default]
    Auto,
    Macos,
    /// The alias keeps settings files written before the mirrored
    /// `"linux-reversed"` style was removed loading as `Linux`.
    #[serde(alias = "linux-reversed")]
    Linux,
    Windows,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct GuiSettings {
    /// User intent for "start the daemon at login" (the OS mechanism is applied
    /// on toggle; this is the reliable, cross-platform source of truth for the
    /// switch's shown state).
    #[serde(default)]
    daemon_autostart: bool,
    /// "Start the GUI minimized (hidden to tray)" - read by `main`'s `setup()`
    /// before the webview/localStorage exists, hence a file not localStorage.
    #[serde(default)]
    gui_minimized: bool,
    /// Whether the main GUI window was maximized when it was last changed.
    /// Read by `main` before showing the window so reopening Yerd preserves the
    /// native maximize/restore state without a visible normal-size flash.
    #[serde(default)]
    gui_maximized: bool,
    /// Whether the first-run welcome journey has been completed at least once.
    /// `#[serde(default)]` is mandatory: an existing `gui-settings.json` written
    /// before this field existed must still deserialize (else `load_settings`
    /// silently resets every preference to its default).
    #[serde(default)]
    onboarding_complete: bool,
    /// macOS one-shot: the legacy loose `Yerd.plist` GUI login item has been
    /// migrated to `SMAppService.mainApp` (so it shows as "Yerd" under Open at
    /// Login, not the Developer-ID name). Guards `migrate_gui_login_if_needed` so
    /// it runs once and never re-enables login for a user who later turned it off.
    #[serde(default)]
    gui_login_migrated: bool,
    /// macOS: the daemon version (= GUI version) that last *successfully*
    /// (re)registered the SMAppService daemon agent. Drives the upgrade
    /// self-repair (re-register from the new bundle when this advances) and the
    /// directional guard (an older GUI must never reconfigure a newer daemon).
    /// `#[serde(default)]` - additive; absent in pre-existing settings files.
    #[serde(default)]
    daemon_registered_version: Option<String>,
    /// macOS: set when this (older) GUI found a *newer* registered daemon and
    /// refused to downgrade it (carries the registered version); drives an
    /// Overview banner. Cleared once the versions agree again.
    #[serde(default)]
    daemon_version_conflict: Option<String>,
    /// User-selected tray icon appearance override; `Auto` (default) keeps
    /// today's per-OS behavior. `#[serde(default)]` is mandatory - an existing
    /// gui-settings.json without this field must still deserialize.
    #[serde(default)]
    tray_icon_variant: TrayIconVariant,
    /// User-selected title bar control style; `Auto` (default) keeps today's
    /// per-OS behavior. `#[serde(default)]` is mandatory - an existing
    /// gui-settings.json without this field must still deserialize.
    #[serde(default)]
    title_bar_style: TitleBarStyle,
    /// Global "Preferred editor": `None` is auto-detect (the best-ranked editor
    /// found on the host), `"system"` opens the folder with the desktop's
    /// default handler, and anything else is an IDE id from `IDE_SPECS`. Kept a
    /// `String` so an id this build doesn't know about round-trips untouched.
    /// `#[serde(default)]` is mandatory - an existing gui-settings.json without
    /// this field must still deserialize.
    #[serde(default)]
    preferred_ide: Option<String>,
    /// Per-site editor overrides keyed by site name, using the same encoding as
    /// [`GuiSettings::preferred_ide`]. Keys for sites the daemon no longer knows
    /// about are pruned by the editor-open commands, which already hold a fresh
    /// site list. `#[serde(default)]` is mandatory - an existing
    /// gui-settings.json without this field must still deserialize.
    #[serde(default)]
    site_ide_overrides: BTreeMap<String, String>,
    /// "Start the daemon when the Yerd app starts", stored inverted so the
    /// derived `Default`, a missing file, and a file written before this field
    /// existed all mean the setting is on. `#[serde(default)]` is mandatory - an
    /// existing gui-settings.json without this field must still deserialize.
    #[serde(default)]
    daemon_start_with_app_off: bool,
    /// "Stop the daemon when the Yerd app quits"; off by default.
    /// `#[serde(default)]` is mandatory - an existing gui-settings.json without
    /// this field must still deserialize.
    #[serde(default)]
    daemon_stop_on_quit: bool,
    /// Linux: the app removed its own `yerd.service` user unit, which was
    /// enabled, and must still enable the unit from the system configuration in
    /// its place. Kept until that `enable` succeeds, so a failed reload or
    /// enable is retried on the next start (see `write_unit`). Dropped without
    /// enabling when a user unit exists, since that unit replaces the system
    /// unit and the user manages it, or when a later login choice is applied.
    /// `#[serde(default)]` is mandatory - an existing gui-settings.json without
    /// this field must still deserialize.
    #[serde(default)]
    system_unit_enable_pending: bool,
}

/// Outcome of comparing the running GUI/daemon version against the version that
/// last registered the daemon. Pure + unit-tested; the macOS reconcile acts on
/// it. (Only the macOS reconcile calls `decide`, so it's dead code on other
/// targets - silenced rather than `#[cfg]`-gated so it stays testable on Linux.)
#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
enum Decision {
    /// GUI is older than the registered daemon - refuse (carries the registered version).
    Conflict(semver::Version),
    /// The registered daemon already matches this GUI - nothing to do.
    UpToDate,
    /// Version advanced (or unknown) - (re)register the daemon from this bundle.
    Reconcile,
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn decide(gui: &semver::Version, stored: Option<&semver::Version>) -> Decision {
    match stored {
        Some(reg) if gui < reg => Decision::Conflict(reg.clone()),
        Some(reg) if gui == reg => Decision::UpToDate,
        _ => Decision::Reconcile,
    }
}

/// The concrete registration action for the macOS self-repair, folded purely from
/// the version [`Decision`] and `phantom`. Pure + unit-tested (kept cross-platform
/// so it builds/tests on Linux). A `phantom` is an `.enabled` (approved, active)
/// registration whose launchd job is nonetheless definitively absent: SMAppService
/// can report `.enabled` while launchd has dropped the job from the user domain
/// (a BTM hiccup, crash, or manual `bootout`), leaving the same version registered.
/// A plain kickstart of a missing job fails, so that case still needs a full
/// re-register even though the version is unchanged. `phantom` is only ever true in
/// the `UpToDate` case; the other decisions ignore it.
#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
enum RegAction {
    /// This GUI is older than the registered daemon; refuse (carries reg version).
    Refuse(semver::Version),
    /// Registration matches this GUI and the launchd job is healthy; nothing to do.
    NoOp,
    /// Re-materialise from this bundle: unregister, register_repairing, kickstart.
    Reregister,
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn reg_action(decision: Decision, phantom: bool) -> RegAction {
    match decision {
        Decision::Conflict(reg) => RegAction::Refuse(reg),
        Decision::Reconcile => RegAction::Reregister,
        Decision::UpToDate if phantom => RegAction::Reregister,
        Decision::UpToDate => RegAction::NoOp,
    }
}

/// The persisted "this GUI is older than the registered daemon" marker, for the
/// Overview banner. Cross-platform (always `None` off macOS, where it's never set).
#[tauri::command]
pub fn daemon_version_conflict() -> Option<String> {
    load_settings().daemon_version_conflict
}

/// macOS: the daemon version (= GUI version) that last successfully registered
/// the SMAppService agent - surfaced in the diagnostics payload. `None` where the
/// field is unused (other OSes / never registered).
pub(crate) fn daemon_registered_version() -> Option<String> {
    load_settings().daemon_registered_version
}

fn settings_path() -> Result<PathBuf, GuiError> {
    use yerd_platform::{ActivePaths, Paths};
    let dirs = ActivePaths::new()
        .resolve()
        .map_err(|e| GuiError::internal(format!("cannot resolve config dir: {e}")))?;
    Ok(dirs.config.join("gui-settings.json"))
}

/// Serializes every read-modify-write of `gui-settings.json` within this
/// process. The temp file [`write_settings_atomic`] uses is only process-scoped,
/// so without this two threads writing at once would share one scratch path and
/// interleave into it; holding it across load-mutate-save additionally stops two
/// updates to different fields from losing one another. Not reentrant: code that
/// already holds it must use [`save_settings_at`], never [`save_settings`].
static SETTINGS_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Take [`SETTINGS_LOCK`], ignoring poisoning: the guarded data is `()`, so a
/// panicking writer leaves nothing in memory to be inconsistent.
fn lock_settings() -> std::sync::MutexGuard<'static, ()> {
    SETTINGS_LOCK.lock().unwrap_or_else(|p| p.into_inner())
}

/// Read settings from an explicit path, falling back to defaults for a missing,
/// unreadable, or unparseable file.
fn read_settings_at(path: &Path) -> GuiSettings {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn load_settings() -> GuiSettings {
    settings_path()
        .ok()
        .map(|p| read_settings_at(&p))
        .unwrap_or_default()
}

/// The scratch file [`write_settings_atomic`] serializes into. Deliberately a
/// sibling of the target so the final `rename` stays inside one filesystem, and
/// process-scoped so two Yerd processes writing at once can't share one temp.
/// Writers *inside* one process share this path, so they are serialized by
/// [`SETTINGS_LOCK`] instead.
fn temp_settings_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(std::ffi::OsString::from)
        .unwrap_or_else(|| std::ffi::OsString::from("gui-settings.json"));
    name.push(format!(".{}.tmp", std::process::id()));
    path.with_file_name(name)
}

/// Write the settings to `path` atomically: serialize into a sibling temp file,
/// then rename it over the target. A crash (or a full disk) mid-write must never
/// leave a truncated `gui-settings.json` behind, because [`load_settings`]
/// swallows a parse error and hands back defaults - silently wiping autostart,
/// tray, title bar, onboarding, and editor preferences. The temp file is removed
/// on any failure so a failed write leaves no litter.
fn write_settings_atomic(path: &Path, s: &GuiSettings) -> Result<(), GuiError> {
    let json = serde_json::to_vec_pretty(s)
        .map_err(|e| GuiError::internal(format!("serialize settings: {e}")))?;
    let temp = temp_settings_path(path);
    if let Err(e) = std::fs::write(&temp, &json) {
        let _ = std::fs::remove_file(&temp);
        return Err(GuiError::internal(format!(
            "cannot write {}: {e}",
            temp.display()
        )));
    }
    if let Err(e) = std::fs::rename(&temp, path) {
        let _ = std::fs::remove_file(&temp);
        return Err(GuiError::internal(format!(
            "cannot write {}: {e}",
            path.display()
        )));
    }
    Ok(())
}

/// Create the parent directory if needed and write `s` to `path` atomically.
/// Assumes [`SETTINGS_LOCK`] is already held by the caller.
fn save_settings_at(path: &Path, s: &GuiSettings) -> Result<(), GuiError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| GuiError::internal(format!("cannot create {}: {e}", parent.display())))?;
    }
    write_settings_atomic(path, s)
}

/// Save a caller-mutated `GuiSettings` under [`SETTINGS_LOCK`]. Prefer
/// [`update_settings`], which also holds the lock across the preceding read.
/// This exists for the multi-step macOS registration flows, which mutate across
/// several conditional branches before saving. (Those are the only callers, so
/// it is dead code on other targets - silenced rather than `#[cfg]`-gated so it
/// keeps type-checking on Linux.)
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn save_settings(s: &GuiSettings) -> Result<(), GuiError> {
    let path = settings_path()?;
    let _guard = lock_settings();
    save_settings_at(&path, s)
}

/// Read-modify-write the settings file under [`SETTINGS_LOCK`], skipping the
/// write when `mutate` reports it changed nothing.
fn update_settings_if_at(
    path: &Path,
    mutate: impl FnOnce(&mut GuiSettings) -> bool,
) -> Result<(), GuiError> {
    let _guard = lock_settings();
    let mut s = read_settings_at(path);
    if !mutate(&mut s) {
        return Ok(());
    }
    save_settings_at(path, &s)
}

/// [`update_settings`] for a `mutate` that may decide no write is warranted.
fn update_settings_if(mutate: impl FnOnce(&mut GuiSettings) -> bool) -> Result<(), GuiError> {
    let path = settings_path()?;
    update_settings_if_at(&path, mutate)
}

/// Apply `mutate` to the stored settings and persist the result, holding
/// [`SETTINGS_LOCK`] across the whole load-mutate-save so a concurrent update to
/// another field can't be lost. `mutate` must not itself touch the settings file.
fn update_settings(mutate: impl FnOnce(&mut GuiSettings)) -> Result<(), GuiError> {
    update_settings_if(|s| {
        mutate(s);
        true
    })
}

/// Read the persisted "start minimized" preference (used by `main`'s setup).
pub(crate) fn gui_minimized() -> bool {
    load_settings().gui_minimized
}

/// Read the persisted main-window maximize state (used by `main`'s setup and
/// tray reveal path).
#[cfg(not(target_os = "macos"))]
pub(crate) fn gui_maximized() -> bool {
    load_settings().gui_maximized
}

/// Read the persisted tray icon variant (used by `tray.rs`).
pub(crate) fn tray_icon_variant() -> TrayIconVariant {
    load_settings().tray_icon_variant
}

/// Read the persisted title bar style (used by the `get_title_bar_style` command).
fn title_bar_style() -> TitleBarStyle {
    load_settings().title_bar_style
}

// ── onboarding / first-run state ─────────────────────────────────────────────

/// First-run decision inputs for the GUI: has the welcome journey been completed,
/// and does this machine already have a Yerd setup?
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupState {
    /// The welcome journey has been finished at least once (`gui-settings.json`).
    pub onboarded: bool,
    /// Yerd has been set up before - a config file exists, a PHP version is
    /// installed, or the daemon service is registered. When true (or the daemon
    /// is reachable), the GUI shows the normal app / "Start daemon" screen rather
    /// than the first-run journey.
    pub is_set_up: bool,
}

/// Resolve yerd's platform dirs (config/data/…) from the host environment.
pub(crate) fn resolve_dirs() -> Option<yerd_platform::PlatformDirs> {
    use yerd_platform::{ActivePaths, Paths};
    ActivePaths::new().resolve().ok()
}

/// Whether any PHP version is installed under `{data}/php/php-*`. Dependency-free
/// FS probe (the GUI host doesn't depend on `yerd-php`).
fn any_php_installed(data: &std::path::Path) -> bool {
    let Ok(entries) = std::fs::read_dir(data.join("php")) else {
        return false;
    };
    entries
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with("php-") && e.path().is_dir())
}

/// Whether the daemon service is registered with the OS (independent of whether
/// it's currently running).
fn service_registered() -> bool {
    #[cfg(target_os = "macos")]
    {
        smapp_registered() || plist_path().map(|p| p.exists()).unwrap_or(false)
    }
    #[cfg(target_os = "linux")]
    {
        system_unit_exists() || unit_path().map(|p| p.exists()).unwrap_or(false)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        false
    }
}

/// Whether Yerd has been set up on this machine before (see [`SetupState`]).
fn is_set_up() -> bool {
    if let Some(dirs) = resolve_dirs() {
        if dirs.config.join("yerd.toml").is_file() || any_php_installed(&dirs.data) {
            return true;
        }
    }
    service_registered()
}

#[tauri::command]
pub fn setup_state() -> SetupState {
    SetupState {
        onboarded: load_settings().onboarding_complete,
        is_set_up: is_set_up(),
    }
}

/// Mark the first-run welcome journey complete (persisted in `gui-settings.json`).
#[tauri::command]
pub fn mark_onboarded() -> Result<(), GuiError> {
    update_settings(|s| s.onboarding_complete = true)
}

// ── command helpers ──────────────────────────────────────────────────────────

fn run_ok(program: &str, args: &[&str]) -> Result<(), GuiError> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| GuiError::internal(format!("`{program}` failed to launch: {e}")))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(GuiError::internal(format!(
            "`{program} {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )))
    }
}

/// Run a command and return its combined stdout+stderr regardless of exit
/// status, truncated to `max` bytes. Unlike [`run_ok`], this keeps the output
/// of commands that exit non-zero - `systemctl status` / `launchctl print`
/// routinely do, and that text is exactly what diagnostics want. `None` if the
/// command can't be launched at all. Only [`service_status_text`] uses it, on
/// the two platforms with a service manager - gated so a Windows build (where
/// that arm returns `None`) doesn't see it as dead code under `-D warnings`.
///
/// **Bounded.** This runs on a `spawn_blocking` thread in the diagnostics path,
/// but a wedged `systemctl --user`/`launchctl` would still leave the UI's
/// "diagnose" step stuck, so the wait is capped (the child is killed on expiry).
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn capture(program: &str, args: &[&str], max: usize) -> Option<String> {
    use std::process::Stdio;

    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;

    if let Err(outcome) = wait_bounded(&mut child, program) {
        return outcome;
    }

    let s = combined_output(&mut child);
    if s.is_empty() {
        return None;
    }
    Some(truncate_output(s, max))
}

/// Wait up to 4s for `child` to exit. `Err` carries what [`capture`] returns
/// instead: a timeout note (the child is killed), or `None` when waiting failed.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn wait_bounded(child: &mut std::process::Child, program: &str) -> Result<(), Option<String>> {
    use std::time::{Duration, Instant};

    let deadline = Instant::now() + Duration::from_secs(4);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return Ok(()),
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Some(format!("(`{program}` did not respond within 4s)")));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return Err(None),
        }
    }
}

/// The exited child's stdout, then its stderr on a new line when non-blank,
/// trimmed.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn combined_output(child: &mut std::process::Child) -> String {
    use std::io::Read as _;

    let mut out_buf = Vec::new();
    let mut err_buf = Vec::new();
    if let Some(mut so) = child.stdout.take() {
        let _ = so.read_to_end(&mut out_buf);
    }
    if let Some(mut se) = child.stderr.take() {
        let _ = se.read_to_end(&mut err_buf);
    }

    let mut s = String::from_utf8_lossy(&out_buf).into_owned();
    let err = String::from_utf8_lossy(&err_buf);
    if !err.trim().is_empty() {
        if !s.is_empty() {
            s.push('\n');
        }
        s.push_str(&err);
    }
    s.trim().to_string()
}

/// Cut `s` to at most `max` bytes on a char boundary, marking the cut.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn truncate_output(s: String, max: usize) -> String {
    if s.len() <= max {
        return s;
    }
    let mut t = String::new();
    for ch in s.chars() {
        if t.len() + ch.len_utf8() > max {
            break;
        }
        t.push(ch);
    }
    t.push_str("\n… (truncated)");
    t
}

/// Human-readable label for the mechanism that supervises the daemon on this
/// host - surfaced in diagnostics so a user/support can see which path was used.
pub(crate) fn service_manager_label() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        if systemd_user_available() {
            "systemd --user"
        } else {
            "detached spawn"
        }
    }
    #[cfg(target_os = "macos")]
    {
        if use_smappservice() {
            "launchd (SMAppService)"
        } else {
            "launchd (loose)"
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        "none"
    }
}

/// The service manager's own status text for the daemon job (`systemctl --user
/// status yerd` / `launchctl print gui/{uid}/dev.yerd.daemon`), truncated.
/// `None` when no service manager applies or the query produced nothing.
pub(crate) fn service_status_text() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        capture(
            "systemctl",
            &["--user", "status", "yerd", "--no-pager"],
            4096,
        )
    }
    #[cfg(target_os = "macos")]
    {
        capture("launchctl", &["print", &service_target()], 4096)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        None
    }
}

// ── service-manager availability ─────────────────────────────────────────────

#[cfg(target_os = "linux")]
fn systemd_user_available() -> bool {
    Command::new("systemctl")
        .args(["--user", "show-environment"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Whether a per-user service manager is available (launchd on macOS always is;
/// systemd `--user` on Linux must be probed). When false, the daemon-at-login
/// toggle is unsupported and start/stop fall back to detached spawn + SIGTERM.
pub(crate) fn manager_available() -> bool {
    #[cfg(target_os = "linux")]
    {
        systemd_user_available()
    }
    #[cfg(target_os = "macos")]
    {
        true
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        false
    }
}

// ── Linux: systemd --user unit ───────────────────────────────────────────────

/// Whether an administrator or a declarative system (such as NixOS) provides
/// `yerd.service` for every user. A unit in the user's config dir would shadow
/// it, so the app then never writes one.
#[cfg(target_os = "linux")]
fn system_unit_exists() -> bool {
    std::path::Path::new("/etc/systemd/user/yerd.service").is_file()
}

#[cfg(target_os = "linux")]
fn unit_path() -> Result<PathBuf, GuiError> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| crate::daemon::home_dir().map(|h| h.join(".config")))
        .ok_or_else(|| GuiError::internal("cannot resolve XDG config dir"))?;
    Ok(base.join("systemd").join("user").join("yerd.service"))
}

/// Render the systemd unit text (resolving the current `yerdd` path). Extracted
/// so [`unit_is_current`] can compare against the on-disk file without
/// duplicating the template.
#[cfg(target_os = "linux")]
fn render_unit() -> Result<String, GuiError> {
    let yerdd = crate::daemon::resolve_yerdd()
        .ok_or_else(|| GuiError::internal("yerdd is not installed"))?;
    Ok(unit_text(&yerdd.display().to_string()))
}

#[cfg(target_os = "linux")]
fn unit_text(yerdd: &str) -> String {
    format!(
        "[Unit]\nDescription=Yerd local PHP development daemon\n\n[Service]\nType=simple\nExecStart={yerdd} serve\nRestart=on-failure\n\n[Install]\nWantedBy=default.target\n"
    )
}

/// Pure: whether `text` is a unit the app wrote, for any `yerdd` path. A unit the
/// user changed in any other way is not.
#[cfg(target_os = "linux")]
fn is_generated_unit(text: &str) -> bool {
    text.lines()
        .find_map(|line| line.strip_prefix("ExecStart=")?.strip_suffix(" serve"))
        .is_some_and(|yerdd| text == unit_text(yerdd))
}

/// The user unit, when the app wrote it.
#[cfg(target_os = "linux")]
fn generated_user_unit() -> Option<PathBuf> {
    let path = unit_path().ok()?;
    let text = std::fs::read_to_string(&path).ok()?;
    is_generated_unit(&text).then_some(path)
}

/// Pure: what `write_unit` does with an enable of the system unit that is still
/// pending (`pending`). `None` with nothing pending, `Some(true)` to enable the
/// system unit, and `Some(false)` to drop the pending enable, because a user
/// unit (`user_unit`) now replaces the system unit and the user manages it.
#[cfg(target_os = "linux")]
fn pending_enable(pending: bool, user_unit: bool) -> Option<bool> {
    pending.then_some(!user_unit)
}

/// Whether `systemctl --user is-enabled yerd` reports the unit as enabled. An
/// error when the query itself fails, so a failure is never read as disabled.
#[cfg(target_os = "linux")]
fn unit_enabled() -> Result<bool, GuiError> {
    let out = Command::new("systemctl")
        .args(["--user", "is-enabled", "yerd"])
        .output()
        .map_err(|e| GuiError::internal(format!("`systemctl` failed to launch: {e}")))?;
    enablement_from(out.status.success(), &String::from_utf8_lossy(&out.stdout)).ok_or_else(|| {
        GuiError::internal(format!(
            "`systemctl --user is-enabled yerd` failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    })
}

/// Pure: the answer of `systemctl is-enabled` from its exit status and stdout.
/// It prints a state (`enabled`, `disabled`, ...) and exits 0 when the unit is
/// enabled. With no state on stdout the query failed, so `None`.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn enablement_from(success: bool, stdout: &str) -> Option<bool> {
    (!stdout.trim().is_empty()).then_some(success)
}

/// Whether the on-disk unit already matches what we'd write (same `ExecStart`
/// etc.). Drives only the install-vs-start *label* - `write_unit` still runs
/// unconditionally. Best-effort: without a system unit, any error → `false`
/// (treat as needs-install). A unit from the system configuration is current
/// unless one that the app wrote earlier still shadows it.
#[cfg(target_os = "linux")]
fn unit_is_current() -> bool {
    if system_unit_exists() {
        return generated_user_unit().is_none();
    }
    match (render_unit(), unit_path()) {
        (Ok(rendered), Ok(path)) => std::fs::read_to_string(&path)
            .map(|c| c == rendered)
            .unwrap_or(false),
        _ => false,
    }
}

/// Write the user unit, or with a unit from the system configuration, disable
/// and remove the one the app wrote earlier and reload systemd. A unit the user
/// changed is kept.
///
/// The unit is removed first, so a failed removal leaves it enabled. Disabling
/// by name then drops the app's `default.target.wants` link, which would keep
/// starting the system unit at login while the app shows that setting as
/// decided by the system configuration. When the removed unit was enabled, the
/// system unit is enabled in its place: with an `[Install]` section that keeps
/// the daemon starting at login, without one `enable` only prints a notice.
/// That step is recorded (`system_unit_enable_pending`) before the removal and
/// cleared only after `enable` succeeds, so a failed reload or enable is
/// retried on the next start, although the user unit is already gone. A failed
/// `enable` is only logged, so it can't stop the daemon from starting. Once the
/// generated unit is gone, a user unit that still exists is one the user
/// manages, so the pending enable is dropped instead of acting on it. The
/// reload runs even with nothing to remove: if the reload after an earlier
/// removal failed, systemd still runs the removed unit, and the next start must
/// repair that.
///
/// Without a system unit, a user unit that is written where none existed is
/// enabled when the login setting is on. That covers a system unit that went
/// away after the migration above, which left the setting on but nothing
/// enabled, so the switch would otherwise show a login start that never
/// happens. A failed `enable` is only logged.
#[cfg(target_os = "linux")]
fn write_unit() -> Result<(), GuiError> {
    if system_unit_exists() {
        if let Some(path) = generated_user_unit() {
            if unit_enabled()? {
                update_settings(|s| s.system_unit_enable_pending = true)?;
            }
            std::fs::remove_file(&path).map_err(|e| {
                GuiError::internal(format!("cannot remove {}: {e}", path.display()))
            })?;
            let _ = run_ok("systemctl", &["--user", "disable", "yerd"]);
        }
        run_ok("systemctl", &["--user", "daemon-reload"])?;
        let managed_user_unit = unit_path().is_ok_and(|path| path.exists());
        let pending = load_settings().system_unit_enable_pending;
        if let Some(enable) = pending_enable(pending, managed_user_unit) {
            if enable {
                if let Err(e) = run_ok("systemctl", &["--user", "enable", "yerd"]) {
                    tracing::warn!(
                        "enabling the system unit failed, retrying on the next start: {e}"
                    );
                    return Ok(());
                }
            }
            update_settings(|s| s.system_unit_enable_pending = false)?;
        }
        return Ok(());
    }
    let unit = render_unit()?;
    let path = unit_path()?;
    let created = !path.exists();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| GuiError::internal(format!("cannot create {}: {e}", parent.display())))?;
    }
    std::fs::write(&path, unit)
        .map_err(|e| GuiError::internal(format!("cannot write {}: {e}", path.display())))?;
    let _ = run_ok("systemctl", &["--user", "daemon-reload"]);
    if created && load_settings().daemon_autostart {
        if let Err(e) = run_ok("systemctl", &["--user", "enable", "yerd"]) {
            tracing::warn!("enabling the rewritten user unit for login start failed: {e}");
        }
    }
    Ok(())
}

// ── macOS: launchd LaunchAgent ───────────────────────────────────────────────

#[cfg(target_os = "macos")]
fn uid() -> u32 {
    // SAFETY: `getuid` is a libc syscall with no preconditions or memory effects.
    unsafe { libc::getuid() }
}

#[cfg(target_os = "macos")]
fn service_target() -> String {
    format!("gui/{}/dev.yerd.daemon", uid())
}

#[cfg(target_os = "macos")]
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(target_os = "macos")]
fn plist_path() -> Result<PathBuf, GuiError> {
    let home = crate::daemon::home_dir().ok_or_else(|| GuiError::internal("HOME is not set"))?;
    Ok(home
        .join("Library")
        .join("LaunchAgents")
        .join("dev.yerd.daemon.plist"))
}

// ── macOS: SMAppService vs the loose-launchd fallback ────────────────────────

/// Whether to manage the daemon via [`crate::smappservice`] (the bundled,
/// non-translocated release path - gives the "Yerd" Login Items entry) rather
/// than the loose `launchctl bootstrap` fallback. False when:
/// - `YERD_NO_AUTO_DAEMON` is set (the CI launch smoke test → zero SMAppService
///   calls), or
/// - we're not running from an `.app` bundle (`cargo run` dev builds), or
/// - the app is **translocated** (run from a DMG/Downloads - `register()` would
///   fail on the unstable path), or
/// - the embedded agent plist is absent (a plain `tauri build` with no bundle
///   overlay → degrade gracefully instead of erroring with `notFound`).
#[cfg(target_os = "macos")]
pub(crate) fn use_smappservice() -> bool {
    if std::env::var_os("YERD_NO_AUTO_DAEMON").is_some() {
        return false;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let exe = exe.to_string_lossy();
    let bundled = exe.contains(".app/Contents/MacOS/");
    bundled && !is_translocated() && embedded_plist_path().is_some_and(|p| p.is_file())
}

/// True if our own executable is under an App Translocation mount (Gatekeeper
/// runs un-quarantined apps from a randomized read-only `/AppTranslocation/…`
/// path until the user moves them to /Applications).
#[cfg(target_os = "macos")]
pub(crate) fn is_translocated() -> bool {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().contains("/AppTranslocation/"))
        .unwrap_or(false)
}

/// Path to the agent plist embedded in our own bundle
/// (`Yerd.app/Contents/Library/LaunchAgents/dev.yerd.daemon.plist`), derived
/// from `current_exe` at `…/Contents/MacOS/yerd-gui`.
#[cfg(target_os = "macos")]
fn embedded_plist_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let contents = exe.parent()?.parent()?;
    Some(contents.join("Library/LaunchAgents/dev.yerd.daemon.plist"))
}

/// Whether the daemon is currently registered (or pending approval) via
/// SMAppService. Read-only.
#[cfg(target_os = "macos")]
fn smapp_registered() -> bool {
    crate::smappservice::status(crate::smappservice::Service::Daemon)
        .map(crate::smappservice::status_means_registered)
        .unwrap_or(false)
}

/// Whether SMAppService reports the daemon exactly `.enabled` (approved and
/// active). Unlike [`smapp_registered`], this excludes `.requiresApproval`: a
/// not-yet-approved agent has no loaded launchd job by design, so it must not be
/// mistaken for a phantom (see [`reg_action`]) and re-registered on every launch.
/// Read-only.
#[cfg(target_os = "macos")]
fn smapp_status_enabled() -> bool {
    crate::smappservice::status(crate::smappservice::Service::Daemon)
        .map(|s| s == crate::smappservice::STATUS_ENABLED)
        .unwrap_or(false)
}

/// Migrate away from a prior release's **loose** LaunchAgent before registering
/// via SMAppService. The loose agent and the SMAppService agent share the Label
/// `dev.yerd.daemon`, so an unconditional teardown could boot out the *live*
/// registered agent - therefore this acts **only when the loose plist file
/// actually exists** on disk (the SMAppService agent has no file there). Without
/// it, an upgrade would leave the old `RunAtLoad` loose agent competing for the
/// IPC socket/ports. Best-effort throughout.
#[cfg(target_os = "macos")]
fn cleanup_legacy() {
    let Ok(path) = plist_path() else {
        return;
    };
    if !path.exists() {
        return;
    }
    let target = service_target();
    let _ = run_ok("launchctl", &["bootout", &target]);
    let _ = std::fs::remove_file(&path);
    let _ = run_ok("launchctl", &["enable", &target]);
}

/// After a `register()`, if macOS is waiting for the user to approve the item in
/// Login Items, take them there. Best-effort.
#[cfg(target_os = "macos")]
fn nudge_if_requires_approval() {
    let pending = crate::smappservice::status(crate::smappservice::Service::Daemon)
        .map(|s| s == crate::smappservice::STATUS_REQUIRES_APPROVAL)
        .unwrap_or(false);
    if pending {
        crate::smappservice::open_login_items_settings();
    }
}

// ── macOS: version-stamped daemon registration self-repair ───────────────────
//
// Both a manual in-place app upgrade and the automated self-update replace the
// whole bundle and relaunch the GUI, but neither re-registers the daemon - so
// launchd keeps running the *old* `yerdd` from the stale BTM entry. `setup_app`
// and `daemon_start` run `ensure_daemon_registration` on every launch: when the
// app version has advanced it forces a fresh registration (re-pointing launchd
// at the new bundle); an *older* GUI against a *newer* registered daemon is
// refused outright. All SMAppService mutations are serialized by this lock.

#[cfg(target_os = "macos")]
static DAEMON_REG_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Set while `setup_app`'s macOS launch-time self-repair thread is actively
/// inside `ensure_daemon_registration`, so the frontend can show the
/// Install/Start button as busy instead of idle. Not cfg-gated: it stays
/// `false` forever on Linux, where nothing ever mutates it - a cheap,
/// cross-platform-safe getter beats cfg-gating the command itself. Purely a UX
/// signal; `DAEMON_REG_LOCK` is what actually serializes daemon mutation.
pub(crate) static DAEMON_SELF_REPAIR_BUSY: AtomicBool = AtomicBool::new(false);

/// Tauri command backing the frontend's `daemonSelfRepairBusy()`.
#[tauri::command]
pub fn daemon_self_repair_busy() -> bool {
    DAEMON_SELF_REPAIR_BUSY.load(Ordering::SeqCst)
}

/// This GUI's version (= the bundled `yerdd` version; both `version.workspace`).
#[cfg(target_os = "macos")]
fn gui_version() -> semver::Version {
    semver::Version::parse(env!("CARGO_PKG_VERSION"))
        .unwrap_or_else(|_| semver::Version::new(0, 0, 0))
}

/// Run `program args` discarding its output and return whether it exited
/// successfully, bounded by `secs` (kill + `None` on timeout). The bounded
/// sibling of [`capture`] for callers that only need the exit-status predicate -
/// so a wedged `launchctl` can't hang the launch path (this runs from
/// startup-repair and daemon start).
#[cfg(target_os = "macos")]
fn bounded_status(program: &str, args: &[&str], secs: u64) -> Option<bool> {
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let deadline = Instant::now() + Duration::from_secs(secs);
    loop {
        match child.try_wait() {
            Ok(Some(st)) => return Some(st.success()),
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return None,
        }
    }
}

/// Whether launchd currently has the daemon job - by **exit status** (a missing
/// job makes `launchctl print` exit non-zero). Unlike `service_status_text()`,
/// which returns `Some("Could not find service…")` for a missing job, this is a
/// true predicate: `true` for an upgrade victim (job exists), `false` for a
/// never-registered fresh user. Bounded so a wedged `launchctl` can't hang the
/// launch path (timeout → `false`: treat an unresponsive launchctl as "no job",
/// which skips re-registration rather than hanging).
#[cfg(target_os = "macos")]
fn daemon_launchd_job_exists() -> bool {
    bounded_status("launchctl", &["print", &service_target()], 4).unwrap_or(false)
}

/// Whether launchd DEFINITIVELY has no job for the daemon - `launchctl print` ran
/// and exited non-zero (`Some(false)`). A timeout yields `None` → `false` here
/// (unknown, not "missing"), so a wedged launchctl never triggers a needless
/// re-register. This is the strict inverse of [`daemon_launchd_job_exists`],
/// which folds a timeout into "no job" because its caller wants the conservative
/// default; the self-repair heal wants the opposite conservatism.
#[cfg(target_os = "macos")]
fn daemon_launchd_job_missing() -> bool {
    bounded_status("launchctl", &["print", &service_target()], 4) == Some(false)
}

/// Append a line to `{cache}/yerd-gui-repair.log`. The GUI has no `tracing`
/// subscriber and bundled-`.app` stderr isn't retrievable, so the self-repair
/// trail goes to a file that `daemon_diagnostics` tails (and "Copy diagnostics"
/// includes). Best-effort; capped so it can't grow unbounded.
#[cfg(target_os = "macos")]
fn repair_log(line: &str) {
    use std::io::Write as _;
    use yerd_platform::{ActivePaths, Paths};
    let Ok(dirs) = ActivePaths::new().resolve() else {
        return;
    };
    let _ = std::fs::create_dir_all(&dirs.cache);
    let path = dirs.cache.join("yerd-gui-repair.log");
    if std::fs::metadata(&path)
        .map(|m| m.len() > 64 * 1024)
        .unwrap_or(false)
    {
        let _ = std::fs::remove_file(&path);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(f, "{line}");
    }
}

/// Re-assert the daemon registration from the *current* bundle when the app
/// version has advanced (in-place or automated upgrade), and refuse an older GUI
/// reconfiguring a newer daemon. Run from `setup_app` (covers both upgrade kinds)
/// and `daemon_start`. Serialized by [`DAEMON_REG_LOCK`].
///
/// The re-register path uses a **non-killing** `launchctl kickstart` (no `-k`):
/// `register_repairing` already (re)starts the daemon from the fresh bundle via the
/// agent's `RunAtLoad`, so a plain kickstart just ensures it is running. A `-k`
/// here would kill that just-spawned instance inside launchd's `minimum runtime`
/// window, tripping the daemon's `ThrottleInterval` and blocking the caller on the
/// throttled respawn (see [`plan_start`]).
#[cfg(target_os = "macos")]
pub(crate) fn ensure_daemon_registration() -> Result<(), GuiError> {
    if !use_smappservice() {
        return Ok(());
    }
    let _guard = DAEMON_REG_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let gui = gui_version();
    let mut s = load_settings();

    let has_registration = s.daemon_autostart || smapp_registered() || daemon_launchd_job_exists();
    if !has_registration {
        if s.daemon_registered_version.is_some() || s.daemon_version_conflict.is_some() {
            s.daemon_registered_version = None;
            s.daemon_version_conflict = None;
            let _ = save_settings(&s);
        }
        return Ok(());
    }

    let stored = s
        .daemon_registered_version
        .as_deref()
        .and_then(|v| semver::Version::parse(v).ok());

    let decision = decide(&gui, stored.as_ref());
    let phantom = matches!(decision, Decision::UpToDate)
        && smapp_status_enabled()
        && daemon_launchd_job_missing();

    match reg_action(decision, phantom) {
        RegAction::Refuse(reg) => {
            repair_log(&format!(
                "version conflict: GUI {gui} < registered daemon {reg}; refusing to reconfigure/downgrade"
            ));
            let reg_s = reg.to_string();
            if s.daemon_version_conflict.as_deref() != Some(reg_s.as_str()) {
                s.daemon_version_conflict = Some(reg_s);
                let _ = save_settings(&s);
            }
            return Err(GuiError::internal(format!(
                "This Yerd ({gui}) is older than the registered background daemon ({reg}). \
                 Refusing to reconfigure or downgrade it — install Yerd {reg} or newer."
            )));
        }
        RegAction::NoOp => {
            if s.daemon_version_conflict.is_some() {
                s.daemon_version_conflict = None;
                let _ = save_settings(&s);
            }
            return Ok(());
        }
        RegAction::Reregister => {}
    }

    let reason = if phantom {
        "launchd job missing despite enabled registration"
    } else {
        "version advanced"
    };
    repair_log(&format!(
        "self-repair: re-registering daemon for {gui} (was {stored:?}, {reason})"
    ));
    let _ = crate::smappservice::unregister(crate::smappservice::Service::Daemon);
    match crate::smappservice::register_repairing(crate::smappservice::Service::Daemon) {
        Ok(()) => {
            let _ = run_ok("launchctl", &["kickstart", &service_target()]);
            let mut s = load_settings();
            s.daemon_registered_version = Some(gui.to_string());
            s.daemon_version_conflict = None;
            let _ = save_settings(&s);
            nudge_if_requires_approval();
            repair_log(&format!("self-repair: OK, daemon registered for {gui}"));
            Ok(())
        }
        Err(e) => {
            repair_log(&format!("self-repair FAILED: {}", e.message));
            Err(e)
        }
    }
}

/// [`ensure_daemon_registration`], retried once after a short pause on error. A
/// self-update swaps the bundle out from under BTM, so the first re-registration
/// can hit a transient failure while BTM settles; on that path the GUI is the
/// daemon's single owner (the applier deliberately does not restart it), so the
/// retry is what closes the post-swap phantom/EINVAL window.
#[cfg(target_os = "macos")]
pub(crate) fn ensure_daemon_registration_retrying() {
    if ensure_daemon_registration().is_err() {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let _ = ensure_daemon_registration();
    }
}

/// Register the SMAppService agent if not already on (idempotent), migrating any
/// loose legacy agent first, then nudge for approval if needed. `nudge = false`
/// suppresses the System-Settings open so the onboarding flow (which enables the
/// daemon *and* the GUI) doesn't open Login Items more than once.
#[cfg(target_os = "macos")]
fn smapp_enable(nudge: bool) -> Result<(), GuiError> {
    let _guard = DAEMON_REG_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    if smapp_registered() {
        if nudge {
            nudge_if_requires_approval();
        }
        return Ok(());
    }
    cleanup_legacy();
    crate::smappservice::register_repairing(crate::smappservice::Service::Daemon)?;
    {
        let mut s = load_settings();
        s.daemon_registered_version = Some(gui_version().to_string());
        let _ = save_settings(&s);
    }
    if nudge {
        nudge_if_requires_approval();
    }
    Ok(())
}

// ── macOS: GUI login item via SMAppService.mainApp ───────────────────────────
//
// The GUI "launch at login" used to ride `tauri-plugin-autostart` in LaunchAgent
// mode, which writes a *loose* `~/Library/LaunchAgents/Yerd.plist`. macOS files
// loose agents under the signing identity's name (an individual's legal name),
// not "Yerd". Registering the main app via `SMAppService.mainApp` puts it under
// **Login Items → Open at Login** attributed to "Yerd". `mainApp` uses the app's
// own `Info.plist`, so there is no embedded plist and no bundle-config change.

/// The loose `~/Library/LaunchAgents/Yerd.plist` that `tauri-plugin-autostart`
/// writes (Label `Yerd`). Present only on un-migrated installs.
#[cfg(target_os = "macos")]
fn gui_loose_plist_path() -> Result<PathBuf, GuiError> {
    let home = crate::daemon::home_dir().ok_or_else(|| GuiError::internal("HOME is not set"))?;
    Ok(home.join("Library").join("LaunchAgents").join("Yerd.plist"))
}

/// launchctl service target for the loose plist (its Label is `Yerd`).
#[cfg(target_os = "macos")]
fn gui_loose_service_target() -> String {
    format!("gui/{}/Yerd", uid())
}

/// Whether to manage GUI login via SMAppService (vs the `tauri-plugin-autostart`
/// fallback). Same gates as the daemon's [`use_smappservice`] *except* no
/// embedded-plist check - `mainApp` registers the app's own `Info.plist`.
#[cfg(target_os = "macos")]
fn gui_use_smappservice() -> bool {
    if std::env::var_os("YERD_NO_AUTO_DAEMON").is_some() {
        return false;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    exe.to_string_lossy().contains(".app/Contents/MacOS/") && !is_translocated()
}

/// Whether the GUI main-app login item is registered (or pending approval).
#[cfg(target_os = "macos")]
fn gui_smapp_registered() -> bool {
    crate::smappservice::status(crate::smappservice::Service::MainApp)
        .map(crate::smappservice::status_means_registered)
        .unwrap_or(false)
}

/// macOS only: the GUI login item is registered but awaiting the user's approval
/// in Login Items. Always false on the fallback path / other OSes.
fn gui_pending_approval() -> bool {
    #[cfg(target_os = "macos")]
    if gui_use_smappservice() {
        return crate::smappservice::status(crate::smappservice::Service::MainApp)
            .map(|s| s == crate::smappservice::STATUS_REQUIRES_APPROVAL)
            .unwrap_or(false);
    }
    false
}

/// Tear down the loose `tauri-plugin-autostart` login item (`Yerd.plist`).
/// Best-effort, and a no-op when the file is absent. Safe even with a live
/// `mainApp` registration: that item is keyed on the app bundle, not a launchd
/// Label, so booting out `gui/{uid}/Yerd` cannot affect it.
#[cfg(target_os = "macos")]
fn gui_cleanup_legacy() {
    let Ok(path) = gui_loose_plist_path() else {
        return;
    };
    if !path.exists() {
        return;
    }
    let target = gui_loose_service_target();
    let _ = run_ok("launchctl", &["bootout", &target]);
    let _ = std::fs::remove_file(&path);
    let _ = run_ok("launchctl", &["enable", &target]);
}

/// Register the GUI as a login item via `SMAppService.mainApp` (idempotent).
///
/// Ordering matters: register **first**, then remove the loose `Yerd.plist` only
/// on success - so a failed register leaves the old login item intact rather than
/// silently de-registering the user, and a later attempt can still migrate it.
/// `nudge = false` suppresses the Login-Items open (onboarding opens it once).
#[cfg(target_os = "macos")]
fn gui_smapp_enable(nudge: bool) -> Result<(), GuiError> {
    if gui_smapp_registered() {
        gui_cleanup_legacy();
        if nudge && gui_pending_approval() {
            crate::smappservice::open_login_items_settings();
        }
        return Ok(());
    }
    crate::smappservice::register_repairing(crate::smappservice::Service::MainApp)?;
    gui_cleanup_legacy();
    if nudge && gui_pending_approval() {
        crate::smappservice::open_login_items_settings();
    }
    Ok(())
}

/// Unregister the GUI login item and remove any leftover loose plist.
#[cfg(target_os = "macos")]
fn gui_smapp_disable() -> Result<(), GuiError> {
    if gui_smapp_registered() {
        crate::smappservice::unregister(crate::smappservice::Service::MainApp)?;
    }
    gui_cleanup_legacy();
    Ok(())
}

/// One-time startup migration of an existing loose `Yerd.plist` login item to
/// `SMAppService.mainApp`, so already-"login-on" users stop showing under the
/// Developer-ID name. Flag-guarded (`gui_login_migrated`) so it runs once and
/// won't re-enable login for a user who later turned it off. Silent - never
/// opens System Settings at startup (the General-tab banner surfaces approval).
/// The one-shot flag is set only on success, so a failed register retries next
/// launch with the loose plist still in place.
#[cfg(target_os = "macos")]
pub(crate) fn migrate_gui_login_if_needed() {
    if !gui_use_smappservice() {
        return;
    }
    let mut s = load_settings();
    if s.gui_login_migrated {
        return;
    }
    let loose = gui_loose_plist_path().map(|p| p.exists()).unwrap_or(false);
    if loose {
        if gui_smapp_enable(false).is_ok() {
            s.gui_login_migrated = true;
            let _ = save_settings(&s);
        }
    } else {
        s.gui_login_migrated = true;
        let _ = save_settings(&s);
    }
}

/// Write the LaunchAgent plist and bootstrap it (idempotent - an already-loaded
/// agent is fine). `RunAtLoad` + `KeepAlive{SuccessfulExit:false}`: it relaunches
/// at login *when enabled* and after a crash, but a clean stop stays stopped.
#[cfg(target_os = "macos")]
fn ensure_bootstrapped() -> Result<(), GuiError> {
    let yerdd = if is_translocated() {
        crate::daemon::resolve_yerdd_stable().ok_or_else(|| {
            GuiError::internal(
                "Yerd is running from a temporary location. Move Yerd.app to your \
                 Applications folder (or install the Yerd CLI) to run the daemon.",
            )
        })?
    } else {
        crate::daemon::resolve_yerdd()
            .ok_or_else(|| GuiError::internal("yerdd is not installed"))?
    };
    let path = plist_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| GuiError::internal(format!("cannot create {}: {e}", parent.display())))?;
    }
    std::fs::write(&path, launch_agent_plist(&yerdd))
        .map_err(|e| GuiError::internal(format!("cannot write {}: {e}", path.display())))?;
    let _ = run_ok(
        "launchctl",
        &[
            "bootstrap",
            &format!("gui/{}", uid()),
            &path.to_string_lossy(),
        ],
    );
    Ok(())
}

/// The loose per-user daemon LaunchAgent. `AssociatedBundleIdentifiers` makes
/// Login Items attribute it to Yerd rather than the signing certificate holder.
#[cfg(target_os = "macos")]
fn launch_agent_plist(yerdd: &Path) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n  <key>Label</key><string>dev.yerd.daemon</string>\n  <key>AssociatedBundleIdentifiers</key>\n  <array><string>{}</string></array>\n  <key>ProgramArguments</key>\n  <array><string>{}</string><string>serve</string></array>\n  <key>RunAtLoad</key><true/>\n  <key>KeepAlive</key>\n  <dict><key>SuccessfulExit</key><false/></dict>\n  <key>ThrottleInterval</key><integer>5</integer>\n</dict>\n</plist>\n",
        yerd_platform::pure::launchd_ports::APP_BUNDLE_ID,
        xml_escape(&yerdd.display().to_string())
    )
}

// ── daemon start / stop / autostart (used by crate::daemon + the commands) ───

/// A phase of "starting the daemon", surfaced to the GUI start button so it can
/// show the current step. Rust emits only the phases that map to work it
/// performs (install / upgrade / start); the frontend owns `running` (the
/// readiness wait) and `idle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StartPhase {
    Installing,
    Upgrading,
    Starting,
}

impl StartPhase {
    /// Wire string for the `daemon-start-phase` Tauri event.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            StartPhase::Installing => "installing",
            StartPhase::Upgrading => "upgrading",
            StartPhase::Starting => "starting",
        }
    }

    /// Subject for a phase-named timeout error ("<subject> timed out …").
    pub(crate) fn timed_out_subject(self) -> &'static str {
        match self {
            StartPhase::Installing => "installing the daemon",
            StartPhase::Upgrading => "upgrading the daemon",
            StartPhase::Starting => "starting the daemon",
        }
    }
}

/// One ordered step of the start sequence: a phase label (for the button), its
/// OWN timeout budget, and the blocking work to run. `daemon.rs` emits the phase,
/// then runs `run` inside a `spawn_blocking` bounded by `budget`. The budget is
/// explicit (not derived from the label) so the slow macOS register/reconcile
/// step gets the worst-case allowance even when its label is the optimistic
/// "Starting". Independent per-step budgets replace the former single combined
/// 15 s, so a hung `launchctl`/`systemctl` can't exceed one step's slice.
pub(crate) struct StartStep {
    pub phase: StartPhase,
    pub budget: std::time::Duration,
    pub run: Box<dyn FnOnce() -> Result<(), GuiError> + Send>,
}

/// Writing a unit/plist + service-manager start.
const INSTALL_BUDGET: std::time::Duration = std::time::Duration::from_secs(12);
/// The macOS SMAppService ensure/register step: unregister + register_repairing +
/// kickstart is the slowest single action (XPC), so it gets the largest slice
/// regardless of the optimistic label `reg_phase` chose. macOS-only - the Linux
/// start plan never uses it.
#[cfg(target_os = "macos")]
const REGISTER_BUDGET: std::time::Duration = std::time::Duration::from_secs(20);
/// A plain service-manager start/kickstart.
const START_BUDGET: std::time::Duration = std::time::Duration::from_secs(8);

/// Map the macOS daemon-registration state to the phase *label* to show. Pure +
/// unit-tested (kept cross-platform so it builds/tests on Linux); the step still
/// calls the real [`ensure_daemon_registration`], which re-derives and acts on
/// the same inputs.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn reg_plan(
    has_registration: bool,
    gui: &semver::Version,
    stored: Option<&semver::Version>,
) -> StartPhase {
    if !has_registration {
        return StartPhase::Installing;
    }
    match stored {
        Some(s) if gui > s => StartPhase::Upgrading,
        _ => StartPhase::Starting,
    }
}

/// Label for the macOS SMAppService register/ensure step (gathers the live
/// registration inputs, then defers to the pure [`reg_plan`]). May block on a
/// `launchctl print` probe - callers run it off the async runtime.
#[cfg(target_os = "macos")]
fn reg_phase() -> StartPhase {
    let gui = gui_version();
    let s = load_settings();
    let has_registration = s.daemon_autostart || smapp_registered() || daemon_launchd_job_exists();
    let stored = s
        .daemon_registered_version
        .as_deref()
        .and_then(|v| semver::Version::parse(v).ok());
    reg_plan(has_registration, &gui, stored.as_ref())
}

/// Build the ordered start steps for this platform. **May block** (the macOS
/// label probes `launchctl`, the Linux label reads the unit file), so
/// `daemon.rs` calls it inside `spawn_blocking`. Each step keeps the same work
/// the former one-shot `daemon_start` did; only the timeout is now per-phase.
///
/// macOS non-killing start: the Starting step (and the register step) use a plain
/// `launchctl kickstart` (no `-k`). The daemon is already (re)started from the
/// fresh bundle by `register_repairing`'s `RunAtLoad` - on this launch or from a
/// concurrent `setup_app` re-register after a self-update - so a plain kickstart
/// only ensures it is running (starting a registered-but-stopped daemon, no-op on
/// a live one). A `-k` would kill a daemon that has run for less than launchd's
/// `minimum runtime`, trip the daemon's `ThrottleInterval`, and block `kickstart`
/// past `START_BUDGET`, surfacing a false "service manager did not respond" even
/// though the throttled daemon then comes up on its own.
pub(crate) fn plan_start(nudge: bool) -> Result<Vec<StartStep>, GuiError> {
    #[cfg(target_os = "linux")]
    {
        let _ = nudge;
        if systemd_user_available() {
            if unit_is_current() {
                return Ok(vec![StartStep {
                    phase: StartPhase::Starting,
                    budget: INSTALL_BUDGET,
                    run: Box::new(|| {
                        write_unit()?;
                        run_ok("systemctl", &["--user", "start", "yerd"])
                    }),
                }]);
            }
            return Ok(vec![
                StartStep {
                    phase: StartPhase::Installing,
                    budget: INSTALL_BUDGET,
                    run: Box::new(write_unit),
                },
                StartStep {
                    phase: StartPhase::Starting,
                    budget: START_BUDGET,
                    run: Box::new(|| run_ok("systemctl", &["--user", "start", "yerd"])),
                },
            ]);
        }
        Ok(vec![StartStep {
            phase: StartPhase::Starting,
            budget: START_BUDGET,
            run: Box::new(crate::daemon::spawn_detached),
        }])
    }
    #[cfg(target_os = "macos")]
    {
        if use_smappservice() {
            Ok(vec![
                StartStep {
                    phase: reg_phase(),
                    budget: REGISTER_BUDGET,
                    run: Box::new(move || {
                        ensure_daemon_registration()?;
                        smapp_enable(nudge)
                    }),
                },
                StartStep {
                    phase: StartPhase::Starting,
                    budget: START_BUDGET,
                    run: Box::new(|| {
                        let _ = run_ok("launchctl", &["kickstart", &service_target()]);
                        Ok(())
                    }),
                },
            ])
        } else {
            Ok(vec![
                StartStep {
                    phase: StartPhase::Installing,
                    budget: INSTALL_BUDGET,
                    run: Box::new(ensure_bootstrapped),
                },
                StartStep {
                    phase: StartPhase::Starting,
                    budget: START_BUDGET,
                    run: Box::new(|| run_ok("launchctl", &["kickstart", &service_target()])),
                },
            ])
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = nudge;
        Err(GuiError::internal(
            "starting the daemon is not supported on this platform",
        ))
    }
}

/// Stop the daemon via the service manager (best-effort; the caller adds a
/// universal SIGTERM-of-pid fallback for daemons not under the service).
pub(crate) fn daemon_stop() {
    #[cfg(target_os = "linux")]
    {
        if systemd_user_available() {
            let _ = run_ok("systemctl", &["--user", "stop", "yerd"]);
        }
    }
    #[cfg(target_os = "macos")]
    {
        let _ = run_ok("launchctl", &["kill", "SIGTERM", &service_target()]);
    }
}

/// Enable/disable launch at login. `nudge` (macOS) gates the auto-open of Login
/// Items on `requiresApproval` so onboarding can open it just once.
///
/// On Linux a unit from the system configuration is refused: NixOS-style units
/// have no `[Install]` section, so `systemctl --user enable|disable` only prints
/// a notice, and the system configuration decides. This is also so when a user
/// unit that the user changed shadows it: the system configuration's global
/// links can still start the daemon at login after a user-scoped `disable`, and
/// an edited unit without `[Install]` can't be enabled, so a toggle here could
/// show a state that isn't true. The user manages that unit with `systemctl`.
fn daemon_set_login(on: bool, nudge: bool) -> Result<(), GuiError> {
    #[cfg(target_os = "linux")]
    {
        let _ = nudge;
        if system_unit_exists() {
            return Err(GuiError::internal(
                "the system configuration provides yerd.service and decides whether it starts at login",
            ));
        }
        if !systemd_user_available() {
            return Err(GuiError::internal(
                "systemd --user is unavailable; cannot manage daemon autostart",
            ));
        }
        write_unit()?;
        run_ok(
            "systemctl",
            &["--user", if on { "enable" } else { "disable" }, "yerd"],
        )
    }
    #[cfg(target_os = "macos")]
    {
        if use_smappservice() {
            if on {
                ensure_daemon_registration()?;
                smapp_enable(nudge)
            } else {
                smapp_disable_daemon()
            }
        } else {
            ensure_bootstrapped()?;
            run_ok(
                "launchctl",
                &[if on { "enable" } else { "disable" }, &service_target()],
            )
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (on, nudge);
        Err(GuiError::internal(
            "daemon autostart is not supported on this platform",
        ))
    }
}

/// Unregister the SMAppService daemon (unless a newer Yerd registered it) and
/// clear any legacy loose agent.
#[cfg(target_os = "macos")]
fn smapp_disable_daemon() -> Result<(), GuiError> {
    if smapp_registered() {
        refuse_newer_daemon_unregister()?;
        crate::smappservice::unregister(crate::smappservice::Service::Daemon)?;
    }
    cleanup_legacy();
    Ok(())
}

/// Refuse when the registered background daemon is newer than this GUI, so an
/// older copy can't unregister it.
#[cfg(target_os = "macos")]
fn refuse_newer_daemon_unregister() -> Result<(), GuiError> {
    let gui = gui_version();
    let stored = load_settings()
        .daemon_registered_version
        .as_deref()
        .and_then(|v| semver::Version::parse(v).ok());
    match stored {
        Some(reg) if gui < reg => Err(GuiError::internal(format!(
            "This Yerd ({gui}) is older than the registered background \
             daemon ({reg}); refusing to unregister it — install Yerd \
             {reg} or newer."
        ))),
        _ => Ok(()),
    }
}

// ── commands ─────────────────────────────────────────────────────────────────

/// Current autostart state for the General tab.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutostartState {
    /// Daemon-at-login intent (false when unsupported).
    pub daemon: bool,
    /// Whether daemon autostart is even possible (a service manager exists).
    pub daemon_supported: bool,
    /// Linux only: the system configuration provides `yerd.service`, so it, not
    /// this toggle, decides whether the daemon starts at login. `daemon_supported`
    /// is then false.
    pub daemon_system_managed: bool,
    /// GUI-at-login: SMAppService.mainApp registration on the bundled macOS path,
    /// else the autostart plugin's state.
    pub gui: bool,
    /// Start-the-GUI-minimized preference.
    pub gui_minimized: bool,
    /// macOS only: the daemon is registered but **waiting for the user to enable
    /// it in System Settings → Login Items** (SMAppService `requiresApproval`).
    /// Drives a first-run banner; always false elsewhere.
    pub daemon_pending_approval: bool,
    /// macOS only: the GUI login item is registered but **waiting for the user to
    /// enable it in System Settings → Login Items** (SMAppService
    /// `requiresApproval`). Drives a banner; always false elsewhere.
    pub gui_pending_approval: bool,
}

/// Current "run daemon at login" state for the General tab. On the macOS
/// SMAppService path this is the live registration status (the toggle *is*
/// registration), plus a **read-only** reconciliation: a leftover loose agent (a
/// translocated first run, or a pre-SMAppService release) reports as on so the
/// UI doesn't lie - the next explicit enable/start runs the safe
/// `cleanup_legacy()`. Linux + the macOS fallback use the stored intent flag.
fn daemon_enabled(settings: &GuiSettings, supported: bool) -> bool {
    #[cfg(target_os = "macos")]
    if use_smappservice() {
        let legacy = plist_path().map(|p| p.exists()).unwrap_or(false);
        return smapp_registered() || legacy;
    }
    supported && settings.daemon_autostart
}

/// Whether the system configuration provides the daemon's unit (Linux only), so
/// the daemon-at-login toggle can't change anything.
fn daemon_system_managed() -> bool {
    #[cfg(target_os = "linux")]
    {
        system_unit_exists()
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// macOS SMAppService `requiresApproval` - registered but pending the user's
/// toggle in Login Items. Always false on the fallback path / other OSes.
pub(crate) fn daemon_pending_approval() -> bool {
    #[cfg(target_os = "macos")]
    if use_smappservice() {
        return crate::smappservice::status(crate::smappservice::Service::Daemon)
            .map(|s| s == crate::smappservice::STATUS_REQUIRES_APPROVAL)
            .unwrap_or(false);
    }
    false
}

/// "Run the Yerd app at login" state for the General tab. On the bundled macOS
/// path this is the live SMAppService.mainApp registration plus a read-only
/// reconcile of a leftover loose `Yerd.plist` (so an un-migrated install doesn't
/// read as off); elsewhere it's the autostart plugin's own state.
fn gui_login_enabled(app: &tauri::AppHandle) -> Result<bool, GuiError> {
    #[cfg(target_os = "macos")]
    if gui_use_smappservice() {
        let loose = gui_loose_plist_path().map(|p| p.exists()).unwrap_or(false);
        return Ok(gui_smapp_registered() || loose);
    }
    app.autolaunch()
        .is_enabled()
        .map_err(|e| GuiError::internal(format!("could not query GUI autostart: {e}")))
}

#[tauri::command]
pub fn get_autostart(app: tauri::AppHandle) -> Result<AutostartState, GuiError> {
    let settings = load_settings();
    let system_managed = daemon_system_managed();
    let supported = manager_available() && !system_managed;
    let gui = gui_login_enabled(&app)?;
    Ok(AutostartState {
        daemon: daemon_enabled(&settings, supported),
        daemon_supported: supported,
        daemon_system_managed: system_managed,
        gui,
        gui_minimized: settings.gui_minimized,
        daemon_pending_approval: daemon_pending_approval(),
        gui_pending_approval: gui_pending_approval(),
    })
}

#[tauri::command]
pub fn set_autostart_daemon(on: bool, nudge: bool) -> Result<(), GuiError> {
    daemon_set_login(on, nudge)?;
    update_settings(|s| apply_login_choice(s, on))
}

/// Pure: record a login choice that was applied. It supersedes an enable that
/// `write_unit` still had pending from an earlier migration.
fn apply_login_choice(s: &mut GuiSettings, on: bool) {
    s.daemon_autostart = on;
    s.system_unit_enable_pending = false;
}

#[tauri::command]
pub fn set_autostart_gui(app: tauri::AppHandle, on: bool, nudge: bool) -> Result<(), GuiError> {
    #[cfg(target_os = "macos")]
    if gui_use_smappservice() {
        return if on {
            gui_smapp_enable(nudge)
        } else {
            gui_smapp_disable()
        };
    }
    let _ = nudge;
    let mgr = app.autolaunch();
    let r = if on { mgr.enable() } else { mgr.disable() };
    r.map_err(|e| GuiError::internal(format!("could not change GUI autostart: {e}")))
}

#[tauri::command]
pub fn set_gui_minimized(on: bool) -> Result<(), GuiError> {
    update_settings(|s| s.gui_minimized = on)
}

/// The daemon start/stop-with-the-app preferences for the General tab and the
/// app's boot. Read straight from `gui-settings.json`, with no service-manager
/// probe, so it is cheap enough to call before the first paint.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppLifecycle {
    /// Start the daemon when the app opens and finds it not running.
    pub start_daemon_with_app: bool,
    /// Stop the daemon when the user explicitly quits the app.
    pub stop_daemon_on_quit: bool,
}

fn app_lifecycle(s: &GuiSettings) -> AppLifecycle {
    AppLifecycle {
        start_daemon_with_app: !s.daemon_start_with_app_off,
        stop_daemon_on_quit: s.daemon_stop_on_quit,
    }
}

/// Read the daemon start/stop-with-the-app preferences.
#[tauri::command]
pub fn get_app_lifecycle() -> AppLifecycle {
    app_lifecycle(&load_settings())
}

/// Persist "Start the daemon when the Yerd app starts". This only gates the
/// app's own start on launch: on macOS the first launch after an update can
/// still start the daemon once, because the launch-time self-repair
/// re-registers the background daemon (and so starts it) from the new bundle.
#[tauri::command]
pub fn set_start_daemon_with_app(on: bool) -> Result<(), GuiError> {
    update_settings(|s| s.daemon_start_with_app_off = !on)
}

/// Persist "Stop the daemon when the Yerd app quits".
#[tauri::command]
pub fn set_stop_daemon_on_quit(on: bool) -> Result<(), GuiError> {
    update_settings(|s| s.daemon_stop_on_quit = on)
}

/// Read the persisted "stop the daemon on quit" preference (used by the
/// quit-time hook in `daemon.rs`).
pub(crate) fn stop_daemon_on_quit() -> bool {
    load_settings().daemon_stop_on_quit
}

/// Persist the main GUI window's native maximize state.
#[tauri::command]
pub fn set_gui_maximized(maximized: bool) -> Result<(), GuiError> {
    update_settings(|s| s.gui_maximized = maximized)
}

/// Current tray icon variant, for the Settings screen.
#[tauri::command]
pub fn get_tray_icon_variant() -> TrayIconVariant {
    tray_icon_variant()
}

/// Persist the chosen tray icon variant and repaint the live tray immediately.
#[tauri::command]
pub fn set_tray_icon_variant(
    app: tauri::AppHandle,
    variant: TrayIconVariant,
) -> Result<(), GuiError> {
    update_settings(|s| s.tray_icon_variant = variant)?;
    crate::tray::set_cached_variant(variant);
    crate::tray::spawn_refresh(app);
    Ok(())
}

/// Current title bar style, for the Settings screen.
#[tauri::command]
pub fn get_title_bar_style() -> TitleBarStyle {
    title_bar_style()
}

/// Persist the chosen title bar style. The style is drawn entirely by the
/// frontend, so unlike the tray icon there's no live host-side repaint to
/// trigger here - each open window picks up the change via its own broadcast.
#[tauri::command]
pub fn set_title_bar_style(style: TitleBarStyle) -> Result<(), GuiError> {
    update_settings(|s| s.title_bar_style = style)
}

/// Current global preferred editor, for the Settings screen. `None` means
/// auto-detect.
#[tauri::command]
pub fn get_preferred_ide() -> Option<String> {
    load_settings().preferred_ide
}

/// Persist the chosen global preferred editor; `None` restores auto-detect.
#[tauri::command]
pub fn set_preferred_ide(ide: Option<String>) -> Result<(), GuiError> {
    update_settings(|s| s.preferred_ide = ide)
}

/// Every stored per-site editor override, keyed by site name.
#[tauri::command]
pub fn get_site_ide_overrides() -> BTreeMap<String, String> {
    load_settings().site_ide_overrides
}

/// Persist one site's editor override; `None` clears it so the site falls back
/// to the global preference. No IPC happens here - stale keys are pruned by the
/// editor-open commands, which already hold an authoritative site list.
#[tauri::command]
pub fn set_site_ide_override(site: String, ide: Option<String>) -> Result<(), GuiError> {
    update_settings(|s| match ide {
        Some(ide) => {
            s.site_ide_overrides.insert(site, ide);
        }
        None => {
            s.site_ide_overrides.remove(&site);
        }
    })
}

/// Drop overrides for sites absent from `known`, reporting whether the map
/// changed. Pure so the caller decides when a write is worth doing.
pub(crate) fn prune_site_overrides(
    overrides: &mut BTreeMap<String, String>,
    known: &[String],
) -> bool {
    let before = overrides.len();
    overrides.retain(|site, _| known.iter().any(|name| name == site));
    overrides.len() != before
}

/// Load, prune against `known`, and save only if something was actually
/// removed. Cosmetic housekeeping: a failed write is not worth failing the
/// editor launch the caller is in the middle of.
pub(crate) fn prune_site_ide_overrides(known: &[String]) {
    let _ = update_settings_if(|s| prune_site_overrides(&mut s.site_ide_overrides, known));
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{
        app_lifecycle, apply_login_choice, daemon_self_repair_busy, decide, enablement_from,
        prune_site_overrides, read_settings_at, reg_action, reg_plan, temp_settings_path,
        update_settings_if_at, write_settings_atomic, AppLifecycle, Decision, GuiSettings,
        RegAction, StartPhase, TitleBarStyle, DAEMON_SELF_REPAIR_BUSY,
    };
    use crate::tray::TrayIconVariant;
    use semver::Version;
    use std::collections::BTreeMap;
    use std::sync::atomic::Ordering;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn launchd_bundle_id_matches_app_identifier() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(
            conf["identifier"].as_str(),
            Some(yerd_platform::pure::launchd_ports::APP_BUNDLE_ID)
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn launch_agent_plist_names_the_app_bundle() {
        let p = super::launch_agent_plist(std::path::Path::new("/tmp/a&b/yerdd"));
        for needle in [
            "<key>AssociatedBundleIdentifiers</key>\n  <array><string>dev.yerd.gui</string></array>",
            "<key>ProgramArguments</key>\n  <array><string>/tmp/a&amp;b/yerdd</string><string>serve</string></array>",
            "<key>Label</key><string>dev.yerd.daemon</string>",
        ] {
            assert!(p.contains(needle), "missing {needle:?} in\n{p}");
        }
    }

    #[test]
    fn gui_settings_without_tray_icon_variant_field_deserializes_to_auto() {
        let s: GuiSettings = serde_json::from_str("{}").expect("empty object deserializes");
        assert_eq!(s.tray_icon_variant, TrayIconVariant::Auto);
    }

    #[test]
    fn gui_settings_without_title_bar_style_field_deserializes_to_auto() {
        let s: GuiSettings = serde_json::from_str("{}").expect("empty object deserializes");
        assert_eq!(s.title_bar_style, TitleBarStyle::Auto);
        assert!(!s.gui_maximized);
    }

    #[test]
    fn gui_settings_without_editor_fields_deserializes_to_auto_detect() {
        let s: GuiSettings = serde_json::from_str("{}").expect("empty object deserializes");
        assert_eq!(s.preferred_ide, None);
        assert!(s.site_ide_overrides.is_empty());
    }

    #[test]
    fn gui_settings_keep_a_pending_system_unit_enable() {
        let s: GuiSettings = serde_json::from_str("{}").expect("empty object deserializes");
        assert!(!s.system_unit_enable_pending);
        let pending = GuiSettings {
            system_unit_enable_pending: true,
            ..GuiSettings::default()
        };
        let json = serde_json::to_string(&pending).unwrap();
        let back: GuiSettings = serde_json::from_str(&json).unwrap();
        assert!(back.system_unit_enable_pending);
    }

    #[test]
    fn a_login_choice_supersedes_a_pending_system_unit_enable() {
        for on in [true, false] {
            let mut s = GuiSettings {
                daemon_autostart: !on,
                system_unit_enable_pending: true,
                ..GuiSettings::default()
            };
            apply_login_choice(&mut s, on);
            assert_eq!(s.daemon_autostart, on);
            assert!(!s.system_unit_enable_pending);
        }
    }

    #[test]
    fn enablement_from_table() {
        let cases = [
            (true, "enabled\n", Some(true)),
            (true, "static\n", Some(true)),
            (false, "disabled\n", Some(false)),
            (false, "masked\n", Some(false)),
            (false, "", None),
            (false, "  \n", None),
            (true, "", None),
        ];
        for (success, stdout, want) in cases {
            assert_eq!(
                enablement_from(success, stdout),
                want,
                "{success} {stdout:?}"
            );
        }
    }

    #[test]
    fn gui_settings_round_trips_stored_editor_preferences() {
        let json = r#"{"preferred_ide":"phpstorm","site_ide_overrides":{"blog":"system"}}"#;
        let s: GuiSettings = serde_json::from_str(json).expect("editor fields deserialize");
        assert_eq!(s.preferred_ide.as_deref(), Some("phpstorm"));
        assert_eq!(
            s.site_ide_overrides.get("blog").map(String::as_str),
            Some("system")
        );
    }

    /// One `prune_site_overrides` table row.
    struct PruneCase {
        stored: &'static [&'static str],
        known: &'static [&'static str],
        kept: &'static [&'static str],
        changed: bool,
    }

    #[test]
    fn prune_site_overrides_drops_only_unknown_sites() {
        let cases = [
            PruneCase {
                stored: &[],
                known: &[],
                kept: &[],
                changed: false,
            },
            PruneCase {
                stored: &["blog"],
                known: &["blog", "shop"],
                kept: &["blog"],
                changed: false,
            },
            PruneCase {
                stored: &["blog", "gone"],
                known: &["blog"],
                kept: &["blog"],
                changed: true,
            },
            PruneCase {
                stored: &["gone"],
                known: &[],
                kept: &[],
                changed: true,
            },
        ];

        for case in cases {
            let mut overrides: BTreeMap<String, String> = case
                .stored
                .iter()
                .map(|site| ((*site).to_owned(), "zed".to_owned()))
                .collect();
            let known: Vec<String> = case.known.iter().map(|s| (*s).to_owned()).collect();

            assert_eq!(prune_site_overrides(&mut overrides, &known), case.changed);
            let kept: Vec<&str> = overrides.keys().map(String::as_str).collect();
            assert_eq!(kept, case.kept);
        }
    }

    #[test]
    fn settings_write_round_trips_and_leaves_no_temporary_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("gui-settings.json");
        let mut overrides = BTreeMap::new();
        overrides.insert("blog".to_owned(), "zed".to_owned());
        let settings = GuiSettings {
            gui_maximized: true,
            preferred_ide: Some("phpstorm".to_owned()),
            site_ide_overrides: overrides,
            ..GuiSettings::default()
        };

        write_settings_atomic(&path, &settings).expect("atomic write succeeds");

        let raw = std::fs::read(&path).unwrap();
        let loaded: GuiSettings = serde_json::from_slice(&raw).expect("settings deserialize");
        assert!(loaded.gui_maximized);
        assert_eq!(loaded.preferred_ide.as_deref(), Some("phpstorm"));
        assert_eq!(
            loaded.site_ide_overrides.get("blog").map(String::as_str),
            Some("zed")
        );
        assert!(!temp_settings_path(&path).exists());
    }

    /// A directory squatting on the temp path makes the scratch write fail, which
    /// is the observable stand-in for a crash or a full disk: the previously
    /// stored settings must survive untouched rather than be truncated.
    #[test]
    fn a_failed_write_leaves_the_previous_settings_intact() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("gui-settings.json");
        std::fs::write(&path, br#"{"gui_maximized":true,"preferred_ide":"zed"}"#).unwrap();
        std::fs::create_dir(temp_settings_path(&path)).unwrap();

        assert!(write_settings_atomic(&path, &GuiSettings::default()).is_err());

        let raw = std::fs::read(&path).unwrap();
        let loaded: GuiSettings = serde_json::from_slice(&raw).expect("settings deserialize");
        assert!(loaded.gui_maximized);
        assert_eq!(loaded.preferred_ide.as_deref(), Some("zed"));
    }

    /// Two writers in one process share a single process-scoped temp path, so
    /// unserialized they interleave their scratch writes and their
    /// load-mutate-save cycles drop each other's changes.
    /// `update_settings_if_at` is the path-injectable form of the helper every
    /// settings command now goes through, and takes the same `SETTINGS_LOCK`,
    /// so surviving keys here are evidence for the real commands too.
    #[test]
    fn concurrent_updates_keep_every_change_and_leave_a_parseable_file() {
        const ROUNDS: usize = 50;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("gui-settings.json");

        std::thread::scope(|scope| {
            for (prefix, maximizes) in [("a", true), ("b", false)] {
                let path = &path;
                scope.spawn(move || {
                    for i in 0..ROUNDS {
                        update_settings_if_at(path, |s| {
                            s.site_ide_overrides
                                .insert(format!("{prefix}{i}"), "zed".to_owned());
                            if maximizes {
                                s.gui_maximized = true;
                            } else {
                                s.preferred_ide = Some("phpstorm".to_owned());
                            }
                            true
                        })
                        .unwrap();
                    }
                });
            }
        });

        let loaded = read_settings_at(&path);
        assert_eq!(loaded.site_ide_overrides.len(), ROUNDS * 2);
        assert!(loaded.gui_maximized);
        assert_eq!(loaded.preferred_ide.as_deref(), Some("phpstorm"));
        assert!(!temp_settings_path(&path).exists());
    }

    /// A `mutate` that reports no change must not rewrite the file - the
    /// `prune_site_ide_overrides` housekeeping path depends on it.
    #[test]
    fn an_unchanged_update_skips_the_write() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("gui-settings.json");

        update_settings_if_at(&path, |_| false).expect("no-op update succeeds");

        assert!(!path.exists());
    }

    #[test]
    fn gui_settings_without_lifecycle_fields_defaults_to_start_on_stop_off() {
        let expected = AppLifecycle {
            start_daemon_with_app: true,
            stop_daemon_on_quit: false,
        };
        let parsed: GuiSettings = serde_json::from_str("{}").expect("empty object deserializes");
        assert_eq!(app_lifecycle(&parsed), expected);
        assert_eq!(app_lifecycle(&GuiSettings::default()), expected);
    }

    #[test]
    fn app_lifecycle_maps_stored_fields() {
        let cases = [
            (false, false, true, false),
            (false, true, true, true),
            (true, false, false, false),
            (true, true, false, true),
        ];
        for (start_off, stop_on_quit, start, stop) in cases {
            let s = GuiSettings {
                daemon_start_with_app_off: start_off,
                daemon_stop_on_quit: stop_on_quit,
                ..GuiSettings::default()
            };
            assert_eq!(
                app_lifecycle(&s),
                AppLifecycle {
                    start_daemon_with_app: start,
                    stop_daemon_on_quit: stop,
                },
                "start_off={start_off} stop_on_quit={stop_on_quit}"
            );
        }
    }

    #[test]
    fn lifecycle_updates_leave_other_preferences_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("gui-settings.json");
        std::fs::write(&path, br#"{"daemon_autostart":true,"gui_minimized":true}"#).unwrap();

        update_settings_if_at(&path, |s| {
            s.daemon_start_with_app_off = true;
            true
        })
        .unwrap();
        let after_start = read_settings_at(&path);
        assert!(after_start.daemon_autostart);
        assert!(after_start.gui_minimized);
        assert!(after_start.daemon_start_with_app_off);
        assert!(!after_start.daemon_stop_on_quit);

        update_settings_if_at(&path, |s| {
            s.daemon_stop_on_quit = true;
            true
        })
        .unwrap();
        let after_stop = read_settings_at(&path);
        assert!(after_stop.daemon_autostart);
        assert!(after_stop.gui_minimized);
        assert!(after_stop.daemon_start_with_app_off);
        assert!(after_stop.daemon_stop_on_quit);
    }

    #[test]
    fn title_bar_style_wire_values() {
        assert_eq!(
            serde_json::to_string(&TitleBarStyle::Auto).unwrap(),
            "\"auto\""
        );
        assert_eq!(
            serde_json::to_string(&TitleBarStyle::Macos).unwrap(),
            "\"macos\""
        );
        assert_eq!(
            serde_json::to_string(&TitleBarStyle::Linux).unwrap(),
            "\"linux\""
        );
        assert_eq!(
            serde_json::to_string(&TitleBarStyle::Windows).unwrap(),
            "\"windows\""
        );
    }

    #[test]
    fn title_bar_style_reads_removed_linux_reversed_as_linux() {
        let style: TitleBarStyle = serde_json::from_str("\"linux-reversed\"").unwrap();
        assert_eq!(style, TitleBarStyle::Linux);
        assert_eq!(serde_json::to_string(&style).unwrap(), "\"linux\"");
    }

    #[test]
    fn gui_settings_with_linux_reversed_keeps_other_preferences() {
        let s: GuiSettings = serde_json::from_str(
            r#"{"title_bar_style":"linux-reversed","gui_maximized":true,"tray_icon_variant":"dark-y"}"#,
        )
        .unwrap();
        assert_eq!(s.title_bar_style, TitleBarStyle::Linux);
        assert!(s.gui_maximized);
        assert_eq!(s.tray_icon_variant, TrayIconVariant::DarkY);
    }

    /// `daemon_self_repair_busy` round-trips the flag it reads; false by
    /// default. Restores the shared static to `false` afterwards since it's a
    /// process-wide static shared across the test binary.
    #[test]
    fn daemon_self_repair_busy_round_trips_the_flag() {
        assert!(!daemon_self_repair_busy());
        DAEMON_SELF_REPAIR_BUSY.store(true, Ordering::SeqCst);
        assert!(daemon_self_repair_busy());
        DAEMON_SELF_REPAIR_BUSY.store(false, Ordering::SeqCst);
        assert!(!daemon_self_repair_busy());
    }

    #[test]
    fn reg_plan_installs_when_unregistered() {
        assert_eq!(reg_plan(false, &v("2.0.3"), None), StartPhase::Installing);
        assert_eq!(
            reg_plan(false, &v("2.0.3"), Some(&v("2.0.1"))),
            StartPhase::Installing
        );
    }

    #[test]
    fn reg_plan_upgrades_on_version_advance() {
        assert_eq!(
            reg_plan(true, &v("2.0.3"), Some(&v("2.0.2"))),
            StartPhase::Upgrading
        );
    }

    #[test]
    fn reg_plan_starts_when_current_unknown_or_conflicting() {
        assert_eq!(
            reg_plan(true, &v("2.0.3"), Some(&v("2.0.3"))),
            StartPhase::Starting
        );
        assert_eq!(reg_plan(true, &v("2.0.3"), None), StartPhase::Starting);
        assert_eq!(
            reg_plan(true, &v("2.0.2"), Some(&v("2.0.3"))),
            StartPhase::Starting
        );
    }

    #[test]
    fn decide_reconciles_on_advance_or_unknown() {
        assert_eq!(decide(&v("2.0.3"), None), Decision::Reconcile);
        assert_eq!(decide(&v("2.0.3"), Some(&v("2.0.2"))), Decision::Reconcile);
        assert_eq!(
            decide(&v("2.0.2"), Some(&v("2.0.2-rc.6"))),
            Decision::Reconcile
        );
    }

    #[test]
    fn decide_is_up_to_date_on_equal() {
        assert_eq!(decide(&v("2.0.3"), Some(&v("2.0.3"))), Decision::UpToDate);
    }

    #[test]
    fn decide_conflicts_when_gui_is_older() {
        assert_eq!(
            decide(&v("2.0.2"), Some(&v("2.0.3"))),
            Decision::Conflict(v("2.0.3"))
        );
        assert_eq!(
            decide(&v("2.0.2-rc.6"), Some(&v("2.0.2-rc.7"))),
            Decision::Conflict(v("2.0.2-rc.7"))
        );
    }

    #[test]
    fn reg_action_covers_version_and_phantom() {
        let cases = [
            (
                Decision::Conflict(v("2.1.0")),
                false,
                RegAction::Refuse(v("2.1.0")),
            ),
            (
                Decision::Conflict(v("2.1.0")),
                true,
                RegAction::Refuse(v("2.1.0")),
            ),
            (Decision::Reconcile, false, RegAction::Reregister),
            (Decision::Reconcile, true, RegAction::Reregister),
            (Decision::UpToDate, false, RegAction::NoOp),
            (Decision::UpToDate, true, RegAction::Reregister),
        ];
        for (decision, phantom, expected) in cases {
            assert_eq!(reg_action(decision, phantom), expected);
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod system_unit_tests {
    use super::*;

    #[test]
    fn only_an_unchanged_unit_counts_as_generated() {
        let ours = unit_text("/opt/old yerd/yerdd");
        let cases = [
            (ours.clone(), true),
            (unit_text("/usr/bin/yerdd"), true),
            (ours.replace("on-failure", "always"), false),
            (format!("{ours}# mine\n"), false),
            (ours.replace(" serve", ""), false),
            (String::new(), false),
        ];
        for (text, want) in cases {
            assert_eq!(is_generated_unit(&text), want, "{text}");
        }
    }

    #[test]
    fn a_user_unit_drops_a_pending_system_unit_enable() {
        let cases = [
            (false, false, None),
            (false, true, None),
            (true, false, Some(true)),
            (true, true, Some(false)),
        ];
        for (pending, user_unit, want) in cases {
            assert_eq!(
                pending_enable(pending, user_unit),
                want,
                "pending={pending} user_unit={user_unit}"
            );
        }
    }
}
