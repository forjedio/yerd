//! The system-tray icon and its **dynamic** dropdown menu.
//!
//! Unlike the rest of the GUI, the tray must stay correct while the main window
//! is closed to tray - exactly when the frontend's daemon poller pauses (it
//! short-circuits on `document.visibilityState === "hidden"`). So the tray owns a
//! small **Rust-side poll** over the same `yerd-ipc` socket the commands use,
//! rebuilding the menu only when a diffed snapshot of daemon state actually
//! changes. This stays a thin client: it only calls `yerd-ipc`, never daemon
//! logic.
//!
//! Concurrency: a tray-initiated daemon lifecycle action (start/stop/restart)
//! owns the menu for the duration of the action via the `TRANSITION` flag, and
//! `MENU_LOCK` makes the poller's "is a transition active? then apply" decision
//! atomic with respect to the action clearing the flag - so a poller tick that
//! began its fetch before the action can't overwrite the action's transient menu.
//! `MENU_LOCK` is only ever taken from spawned worker tasks, never the main
//! thread (a worker blocks on the main thread while `set_menu` marshals, so a
//! main-thread lock would cycle-deadlock). Callers read `dark_menu_bar()`
//! themselves *before* taking the lock (on Linux it's a bounded D-Bus round
//! trip) and pass the result in, so the lock only ever wraps the menu-building
//! and `set_menu`/`set_icon` marshalling it was meant to serialize.

use std::str::FromStr;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use tauri::menu::{IconMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
#[cfg(target_os = "macos")]
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconEvent};
use tauri::{AppHandle, Emitter, Wry};

use yerd_core::{Language, PhpVersion};
use yerd_i18n::tr;
use yerd_ipc::{PhpPoolStatus, Request, Response};

use crate::ipc::{exchange, exchange_timeout};

const TRAY_ID: &str = "yerd-tray";
/// Background poll cadence. Modest because the tray is rarely open; diff-gating
/// means most ticks don't rebuild anything.
const POLL_INTERVAL: Duration = Duration::from_secs(6);
/// Bound for each tray status probe so a wedged daemon can't stall the poller.
pub(crate) const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
/// Bounded wait for a daemon lifecycle action to settle: `SETTLE_STEPS` steps of
/// a `SETTLE_STEP` sleep plus a short `SETTLE_PROBE_TIMEOUT` status probe, so the
/// whole transition stays near 10s even if every probe times out (rather than the
/// ~110s a 5s `PROBE_TIMEOUT` per step would give against a half-wedged socket).
const SETTLE_STEPS: u32 = 20;
const SETTLE_STEP: Duration = Duration::from_millis(500);
/// Per-probe timeout inside the settle loops - short so an unresponsive daemon
/// can't blow the settle bound far past `SETTLE_STEPS × SETTLE_STEP`.
const SETTLE_PROBE_TIMEOUT: Duration = Duration::from_millis(400);

/// Bundled menu-item icons (lucide, rasterised to 36px black PNGs, the glyph
/// padded to ~75% of the canvas so muda's fixed 18pt menu icon isn't oversized;
/// recoloured to white for dark mode at runtime by `menu_icon`, since muda
/// doesn't treat menu icons as templates).
mod icons {
    pub const OPEN: &[u8] = include_bytes!("../icons/menu/app-window.png");
    pub const UPDATE: &[u8] = include_bytes!("../icons/menu/download.png");
    pub const UPDATE_PHP: &[u8] = include_bytes!("../icons/menu/arrow-down-to-line.png");
    pub const NEW_SITE: &[u8] = include_bytes!("../icons/menu/rocket.png");
    pub const LINK: &[u8] = include_bytes!("../icons/menu/link.png");
    pub const PARK: &[u8] = include_bytes!("../icons/menu/folder-plus.png");
    pub const RESTART: &[u8] = include_bytes!("../icons/menu/rotate-cw.png");
    pub const STOP: &[u8] = include_bytes!("../icons/menu/square.png");
    pub const START: &[u8] = include_bytes!("../icons/menu/play.png");
    pub const CHECK_UPDATES: &[u8] = include_bytes!("../icons/menu/refresh-cw.png");
    pub const MAIL: &[u8] = include_bytes!("../icons/menu/mail.png");
    pub const DUMPS: &[u8] = include_bytes!("../icons/menu/clipboard-list.png");
    pub const SITES: &[u8] = include_bytes!("../icons/menu/layout-grid.png");
    pub const SERVICES: &[u8] = include_bytes!("../icons/menu/database.png");
    pub const ABOUT: &[u8] = include_bytes!("../icons/menu/info.png");
    pub const QUIT: &[u8] = include_bytes!("../icons/menu/power.png");
}

/// The navigable pages the tray links to (demoted below the direct actions). PHP
/// is listed inline and Mail/Dumps have their own openers, so they aren't here.
const NAV_ITEMS: &[(&str, NavPage, &[u8])] = &[
    ("nav:/sites", NavPage::Sites, icons::SITES),
    ("nav:/services", NavPage::Services, icons::SERVICES),
    ("nav:/about", NavPage::About, icons::ABOUT),
];

/// A page in [`NAV_ITEMS`], labelled at build time in the current language.
#[derive(Clone, Copy)]
enum NavPage {
    Sites,
    Services,
    About,
}

impl NavPage {
    fn label(self, lang: Language) -> String {
        match self {
            Self::Sites => tr!(lang, "desktop-tray-sites"),
            Self::Services => tr!(lang, "desktop-tray-services"),
            Self::About => tr!(lang, "desktop-tray-about"),
        }
    }
}

/// The bare "Y" glyph (solid black stroke, transparent ground), source for the
/// macOS template icon and for the [`TrayIconVariant::LightY`]/`DarkY`
/// overrides on every OS (see `main.rs` for the macOS template rationale).
const TRAY_ICON_MAC: &[u8] = include_bytes!("../icons/tray-mac.png");

/// Set while a tray-initiated daemon lifecycle action owns the menu.
static TRANSITION: AtomicBool = AtomicBool::new(false);
/// Serializes the poller's `check TRANSITION + set_menu` with an action's clear.
/// Held only around a synchronous `set_menu`, never across an `.await`, and never
/// from the main thread.
static MENU_LOCK: Mutex<()> = Mutex::new(());
/// The appearance the installed menu and icon were last drawn for: 0 before
/// the first draw, 1 for light, 2 for dark. Recorded by every writer (see
/// [`record_appearance`]) so the poller compares against what is on screen,
/// not only against what it drew itself.
static APPLIED_APPEARANCE: AtomicU8 = AtomicU8::new(0);

fn record_appearance(dark: bool) {
    APPLIED_APPEARANCE.store(if dark { 2 } else { 1 }, Ordering::Release);
}

fn applied_appearance() -> Option<bool> {
    match APPLIED_APPEARANCE.load(Ordering::Acquire) {
        1 => Some(false),
        2 => Some(true),
        _ => None,
    }
}

/// Take `MENU_LOCK`, recovering a poisoned lock rather than panicking (a poisoned
/// menu lock guards no critical invariant; `.unwrap()` would trip the workspace
/// `clippy::unwrap_used` deny).
fn lock_menu() -> MutexGuard<'static, ()> {
    MENU_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A diffable snapshot of the daemon state the menu renders. Plain data only, so
/// the per-tick equality check never touches muda objects. Deliberately does NOT
/// include live uptime: it would change every tick and rebuild the menu on a
/// timer (churn, and a rebuild can disrupt the menu if the user has it open), for
/// only a cosmetic label - so the menu rebuilds solely on meaningful state change.
/// `unread` is included (unlike uptime) because it drives the "Mail (N)" label and
/// only changes when mail arrives or is read, not on a timer.
#[derive(Clone, Default, PartialEq, Eq)]
struct TrayState {
    running: bool,
    default_php: Option<String>,
    installed: Vec<String>,
    http: Option<u16>,
    https: Option<u16>,
    /// The Yerd self-update target version, when one is available.
    update_target: Option<String>,
    /// True when any installed PHP version has a newer patch available.
    php_update: bool,
    /// True when any installed Node release has a newer patch available.
    node_update: bool,
    /// Captured emails not yet marked read.
    unread: u32,
    /// The language every label renders in. A change rebuilds the menu.
    language: Language,
    /// The language the daemon reported; `None` from a daemon predating the
    /// field, which leaves the app's language alone.
    reported_language: Option<Language>,
}

impl TrayState {
    /// The daemon-unreachable snapshot. It keeps the current language rather
    /// than resetting to English while the daemon is down.
    fn stopped() -> Self {
        Self {
            language: crate::language::get(),
            ..Self::default()
        }
    }
}

/// User-selectable tray icon appearance; `Auto` (default) keeps today's
/// per-OS behavior (macOS auto-tints a template; other OSes show the full
/// color app icon). Persisted in `gui-settings.json` via
/// `crate::autostart::tray_icon_variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum TrayIconVariant {
    #[default]
    Auto,
    LightY,
    DarkY,
    Full,
}

/// In-memory cache of the persisted tray icon variant, seeded once from disk
/// at startup (`build_tray`) and kept in sync by [`set_cached_variant`]
/// (called by `crate::autostart::set_tray_icon_variant` right after it saves
/// a change). The poller and refresh paths read this instead of hitting disk
/// (`crate::autostart::tray_icon_variant`, a `std::fs::read` +
/// `serde_json::from_slice`) on every tick.
static CACHED_VARIANT: Mutex<TrayIconVariant> = Mutex::new(TrayIconVariant::Auto);

/// The cached tray icon variant (see [`CACHED_VARIANT`]).
fn cached_variant() -> TrayIconVariant {
    *CACHED_VARIANT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Update the cached tray icon variant; called right after persisting a
/// change so the next poll tick / repaint picks it up without a disk read.
pub(crate) fn set_cached_variant(variant: TrayIconVariant) {
    *CACHED_VARIANT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = variant;
}

/// Build the tray and register it; called once from `setup_app`.
///
/// On macOS a left-click toggles the quick panel (see `tray_panel`) and a
/// right-click closes an open panel and opens the dynamic menu. Linux
/// AppIndicator delivers no click events, so there both clicks open the menu.
/// (Windows convention is left-click = open the app; revisit if/when Windows
/// support lands.)
pub(crate) fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let dark = dark_menu_bar();
    let menu = build_menu(app, &TrayState::stopped(), dark)?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Yerd")
        .menu(&menu)
        .show_menu_on_left_click(cfg!(not(target_os = "macos")))
        .on_menu_event(on_menu_event);
    #[cfg(target_os = "macos")]
    {
        builder = builder.on_tray_icon_event(on_tray_icon_event);
    }

    let variant = crate::autostart::tray_icon_variant();
    set_cached_variant(variant);
    let no_badges = Badges {
        update: false,
        unread: false,
    };
    if let Some(icon) = tray_icon(app, no_badges, variant, dark) {
        builder = builder.icon(icon);
    }
    #[cfg(target_os = "macos")]
    {
        builder = builder.icon_as_template(variant == TrayIconVariant::Auto);
    }

    builder.build(app)?;
    record_appearance(dark);
    Ok(())
}

/// Spawn the background poll loop; called from `setup_app` after `build_tray`.
///
/// Skips while a transition owns the menu, diffs the snapshot and the menu-bar
/// appearance (see [`needs_rebuild`]) to avoid needless rebuilds, and re-checks
/// `TRANSITION` under `MENU_LOCK` before applying so a
/// tick whose fetch overlapped a starting transition can't overwrite its
/// transient menu (see the module concurrency note). The daemon's language is
/// applied only when it differs from the previous tick's, so a reply fetched
/// before a local `set_language` can't switch the GUI back; a language queued
/// during onboarding is saved to the daemon first (see [`settle_pending`]).
pub(crate) fn spawn_tray_poller(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut last: Option<TrayState> = None;
        let mut last_reported: Option<Language> = None;
        let mut interval = tokio::time::interval(POLL_INTERVAL);
        loop {
            interval.tick().await;
            if TRANSITION.load(Ordering::Acquire) {
                continue;
            }
            let state = fetch_state().await;
            let reported = settle_pending(state.reported_language).await;
            crate::external_apps::log_import(crate::external_apps::ensure_imported().await);
            if let Some(lang) = reported {
                if last_reported != Some(lang) {
                    last_reported = Some(lang);
                    crate::language::observe(&app, lang);
                }
            }
            let dark = probe_dark_menu_bar().await;
            if !needs_rebuild(last.as_ref(), applied_appearance(), &state, dark) {
                continue;
            }
            let variant = cached_variant();
            let guard = lock_menu();
            if !TRANSITION.load(Ordering::Acquire) {
                apply(&app, &state, dark, variant);
                last = Some(state);
            }
            drop(guard);
        }
    });
}

/// Whether the poller must rebuild the menu and icon: on the first tick, when
/// the daemon state changed, or when the appearance differs from the one the
/// tray was last drawn for (by any writer). The appearance counts because the
/// menu glyphs and the badged tray icon are recoloured for it rather than
/// drawn as macOS templates.
fn needs_rebuild(
    last: Option<&TrayState>,
    applied_dark: Option<bool>,
    state: &TrayState,
    dark: bool,
) -> bool {
    last != Some(state) || applied_dark != Some(dark)
}

/// [`dark_menu_bar`] on a blocking thread, since on Linux it is a synchronous
/// D-Bus call and the poller runs it every tick. If that thread fails, the
/// appearance already on screen is kept, so a failed probe never repaints.
async fn probe_dark_menu_bar() -> bool {
    tauri::async_runtime::spawn_blocking(dark_menu_bar)
        .await
        .unwrap_or_else(|_| applied_appearance().unwrap_or(false))
}

/// The installed versions the "Default PHP:" block may offer, newest-last in
/// daemon order. Legacy (< 8.2) versions are dropped: the daemon refuses them as
/// the global default (`LegacyRestricted`), so listing one would only ever
/// produce an error toast on click. They stay installable and usable per-site.
fn default_php_choices(php: &[PhpPoolStatus]) -> Vec<String> {
    php.iter()
        .filter(|p| !p.version.is_legacy())
        .map(|p| p.version.to_string())
        .collect()
}

/// Fetch daemon status into a snapshot, plus the cached (network-free) update
/// target. An unreachable daemon yields the "stopped" snapshot.
/// Saves a language picked while the daemon was down (see
/// [`crate::language::queue`]) once the daemon answers, and returns the
/// language the GUI should follow on this tick.
async fn settle_pending(reported: Option<Language>) -> Option<Language> {
    use crate::language::{pending_action, requeue, take_pending, PendingAction};
    match pending_action(reported, take_pending()) {
        PendingAction::None => reported,
        PendingAction::Keep(chosen) => {
            requeue(chosen);
            reported
        }
        PendingAction::Done(chosen) => Some(chosen),
        PendingAction::Push(chosen) => {
            match exchange_timeout(&Request::SetLanguage { language: chosen }, PROBE_TIMEOUT).await
            {
                Ok(Response::Ok) => Some(chosen),
                Err(e) if e.code == "unreachable" => {
                    requeue(chosen);
                    reported
                }
                _ => reported,
            }
        }
    }
}

async fn fetch_state() -> TrayState {
    let report = match exchange_timeout(&Request::Status, PROBE_TIMEOUT).await {
        Ok(Response::Status { report }) => report,
        _ => return TrayState::stopped(),
    };
    let update_target = match exchange_timeout(&Request::CachedUpdateStatus, PROBE_TIMEOUT).await {
        Ok(Response::UpdateStatus {
            available: true,
            target,
            ..
        }) => target,
        _ => None,
    };
    TrayState {
        running: true,
        default_php: Some(report.default_php.to_string()),
        installed: default_php_choices(&report.php),
        http: Some(report.http.bound),
        https: Some(report.https.bound),
        update_target,
        php_update: report.php.iter().any(|p| p.update_available.is_some()),
        node_update: report.node_updates > 0,
        unread: report.mail.as_ref().map_or(0, |m| m.unread),
        language: report.language.unwrap_or_else(crate::language::get),
        reported_language: report.language,
    }
}

/// Which badges the icon needs: a red dot bottom-right for a waiting update (app
/// PHP or Node), an orange dot bottom-left for unread mail. They can coexist.
#[derive(Clone, Copy)]
struct Badges {
    update: bool,
    unread: bool,
}

impl Badges {
    fn any(self) -> bool {
        self.update || self.unread
    }
}

/// Build + install the menu for `state`, and badge the icon for waiting updates
/// and/or unread mail, in the user's chosen `variant`. No lock / no transition
/// logic - callers hold `MENU_LOCK` as needed, and must read `dark_menu_bar()`
/// and the tray icon variant themselves *before* taking it (see the module
/// concurrency note) since this only threads `dark`/`variant` through. On
/// macOS a coloured badge (or a non-`Auto` variant) can't be a template, so
/// templating only ever applies to the plain `Auto` icon.
fn apply(app: &AppHandle, state: &TrayState, dark: bool, variant: TrayIconVariant) {
    let Ok(menu) = build_menu(app, state, dark) else {
        return;
    };
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_menu(Some(menu));
        record_appearance(dark);
        let badges = Badges {
            update: state.update_target.is_some() || state.php_update || state.node_update,
            unread: state.unread > 0,
        };
        if let Some(icon) = tray_icon(app, badges, variant, dark) {
            let _ = tray.set_icon(Some(icon));
            #[cfg(target_os = "macos")]
            {
                let _ =
                    tray.set_icon_as_template(variant == TrayIconVariant::Auto && !badges.any());
            }
        }
    }
}

/// Red update dot, drawn bottom-right.
const BADGE_UPDATE: (u8, u8, u8) = (235, 64, 52);
/// Orange unread-mail dot, drawn bottom-left (opposite the update dot).
const BADGE_UNREAD: (u8, u8, u8) = (255, 149, 0);

/// Which bottom corner a badge dot sits in.
#[derive(Clone, Copy)]
enum DotPos {
    /// Bottom-right corner (the update dot).
    BottomRight,
    /// Bottom-left corner (the unread-mail dot).
    BottomLeft,
}

/// The tray icon for the current state + the user's chosen `variant`. Plain
/// icon when nothing's waiting; a copy with a red dot (bottom-right) for a
/// waiting update and/or an orange dot (bottom-left) for unread mail.
///
/// `Auto` is today's per-OS default: on macOS the monochrome template
/// (auto-tinted by the OS when unbadged; a coloured dot can't be a template,
/// so the badged copy is forced to the current appearance's label colour -
/// black in light, white in dark - and `apply` drops templating to match), on
/// other OSes the full-colour app icon. `LightY`/`DarkY` force the same
/// glyph to a fixed colour on every OS, regardless of appearance or badges.
/// `Full` is the full-colour app icon on every OS, including macOS.
///
/// `dark` is the caller's single `dark_menu_bar()` reading (see the module
/// concurrency note) - only the macOS `Auto`-and-badged case reads it, so it's
/// unused on other targets.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
fn tray_icon(
    app: &AppHandle,
    badges: Badges,
    variant: TrayIconVariant,
    dark: bool,
) -> Option<tauri::image::Image<'static>> {
    match variant {
        TrayIconVariant::Full => full_color_icon(app, badges),
        TrayIconVariant::LightY | TrayIconVariant::DarkY => {
            let (rgba, w, h) = y_glyph_rgba(variant == TrayIconVariant::LightY)?;
            if !badges.any() {
                return Some(tauri::image::Image::new_owned(rgba, w, h));
            }
            Some(draw_badges(rgba, w, h, badges))
        }
        TrayIconVariant::Auto => {
            #[cfg(target_os = "macos")]
            {
                let base = tauri::image::Image::from_bytes(TRAY_ICON_MAC).ok()?;
                let (w, h) = (base.width(), base.height());
                let mut rgba = base.rgba().to_vec();
                if !badges.any() {
                    return Some(tauri::image::Image::new_owned(rgba, w, h));
                }
                recolor_opaque(&mut rgba, dark);
                Some(draw_badges(rgba, w, h, badges))
            }
            #[cfg(not(target_os = "macos"))]
            {
                full_color_icon(app, badges)
            }
        }
    }
}

/// The full-colour app icon, optionally badged. Shared by `Full` (every OS)
/// and `Auto` on non-macOS (today's per-OS default there).
fn full_color_icon(app: &AppHandle, badges: Badges) -> Option<tauri::image::Image<'static>> {
    let base = app.default_window_icon()?;
    let (w, h) = (base.width(), base.height());
    let rgba = base.rgba().to_vec();
    if !badges.any() {
        return Some(tauri::image::Image::new_owned(rgba, w, h));
    }
    Some(draw_badges(rgba, w, h, badges))
}

/// Decode the "Y" glyph and force it to solid white (`light`) or solid black.
/// Pure (no `AppHandle`), so it's the part of the `LightY`/`DarkY` icon path
/// that's directly unit-testable.
fn y_glyph_rgba(light: bool) -> Option<(Vec<u8>, u32, u32)> {
    let base = tauri::image::Image::from_bytes(TRAY_ICON_MAC).ok()?;
    let (w, h) = (base.width(), base.height());
    let mut rgba = base.rgba().to_vec();
    recolor_opaque(&mut rgba, light);
    Some((rgba, w, h))
}

/// Recolour every opaque pixel in `rgba` to solid white (`to_white`) or solid
/// black, preserving alpha. Shared by [`tray_icon`]'s `LightY`/`DarkY`/badged-
/// `Auto` paths and [`menu_icon`]'s dark-mode recolor.
fn recolor_opaque(rgba: &mut [u8], to_white: bool) {
    let value = if to_white { 255u8 } else { 0u8 };
    for px in rgba.chunks_exact_mut(4) {
        if let [r, g, b, a] = px {
            if *a > 0 {
                (*r, *g, *b) = (value, value, value);
            }
        }
    }
}

/// Composite the requested dots onto an RGBA buffer: red bottom-right for an
/// update, orange bottom-left for unread mail.
fn draw_badges(
    mut rgba: Vec<u8>,
    width: u32,
    height: u32,
    badges: Badges,
) -> tauri::image::Image<'static> {
    if badges.update {
        draw_dot(&mut rgba, width, height, BADGE_UPDATE, DotPos::BottomRight);
    }
    if badges.unread {
        draw_dot(&mut rgba, width, height, BADGE_UNREAD, DotPos::BottomLeft);
    }
    tauri::image::Image::new_owned(rgba, width, height)
}

/// Paint a small anti-aliased solid dot of `color` onto `rgba`, in the requested
/// bottom corner. (`as` casts and the per-pixel math are inherent to image work.)
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn draw_dot(rgba: &mut [u8], width: u32, height: u32, color: (u8, u8, u8), pos: DotPos) {
    let radius = ((width.min(height) as f32) * 0.16).max(3.0);
    let cy = height as f32 - radius * 1.3;
    let cx = match pos {
        DotPos::BottomRight => width as f32 - radius,
        DotPos::BottomLeft => radius,
    };
    for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
        let dx = (i as u32 % width) as f32 + 0.5 - cx;
        let dy = (i as u32 / width) as f32 + 0.5 - cy;
        let coverage = (radius - dx.hypot(dy) + 0.5).clamp(0.0, 1.0);
        if coverage <= 0.0 {
            continue;
        }
        if let [r, g, b, a] = px {
            let inv = 1.0 - coverage;
            *r = (f32::from(color.0) * coverage + f32::from(*r) * inv) as u8;
            *g = (f32::from(color.1) * coverage + f32::from(*g) * inv) as u8;
            *b = (f32::from(color.2) * coverage + f32::from(*b) * inv) as u8;
            *a = (255.0 * coverage + f32::from(*a) * inv) as u8;
        }
    }
}

/// Whether the system is in Dark mode, so the badged (non-template) icon and
/// the menu-item glyphs can be painted in the matching colour. Reads the
/// thread-safe `AppleInterfaceStyle` user default, so it's fine off the main
/// thread.
#[cfg(target_os = "macos")]
fn dark_menu_bar() -> bool {
    use objc2_foundation::{NSString, NSUserDefaults};
    let defaults = NSUserDefaults::standardUserDefaults();
    defaults
        .stringForKey(&NSString::from_str("AppleInterfaceStyle"))
        .is_some_and(|s| s.to_string().eq_ignore_ascii_case("dark"))
}

/// Whether the desktop prefers dark mode, so `menu_icon` can paint the glyph in
/// a colour that reads against the theme (muda menu icons aren't templates, and
/// there's no single GTK/Qt API across desktops to ask for the exact label
/// colour). Reads the xdg-desktop-portal `Settings` `color-scheme` preference
/// (GNOME, KDE Plasma, and other portal-backed desktops all implement it) via
/// `dark-light`'s own async-std executor (zbus's async-io backend here, not its
/// `tokio` feature - see the Cargo.toml comment), so its blocking D-Bus round
/// trip (typically sub-25ms against a live portal; unbounded only if the
/// session bus itself is wedged) runs independent of our tokio runtime and is
/// safe to call from the tray poller's worker thread as well as the main
/// thread.
/// Callers take this reading *before* `MENU_LOCK` (see the module concurrency
/// note) so the probe never runs while the lock is held. Any failure (no
/// portal, older desktop) reads as light, which just leaves the glyph at its
/// original black - the current behaviour, so no regression.
#[cfg(target_os = "linux")]
fn dark_menu_bar() -> bool {
    matches!(dark_light::detect(), Ok(dark_light::Mode::Dark))
}

/// No dark-mode signal on other targets (Windows isn't implemented yet) - the
/// menu-item glyphs just stay at their original black, today's behaviour.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn dark_menu_bar() -> bool {
    false
}

/// Install the transient menu shown while a lifecycle action is in flight.
fn apply_transient(app: &AppHandle, label: &str) {
    let Ok(menu) = build_transient_menu(app, label) else {
        return;
    };
    let guard = lock_menu();
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_menu(Some(menu));
    }
    drop(guard);
}

/// Fetch the current state and apply it under the lock unless a transition owns
/// the menu. Used by the non-lifecycle actions (set-default-PHP, update check).
async fn refresh_now(app: &AppHandle) {
    let state = fetch_state().await;
    let dark = probe_dark_menu_bar().await;
    let variant = cached_variant();
    let guard = lock_menu();
    if !TRANSITION.load(Ordering::Acquire) {
        apply(app, &state, dark, variant);
    }
    drop(guard);
}

/// Spawn [`refresh_now`] in the background; used to repaint the tray
/// immediately after the user changes the tray icon variant in Settings.
pub(crate) fn spawn_refresh(app: AppHandle) {
    tauri::async_runtime::spawn(async move { refresh_now(&app).await });
}

/// Push an owned menu item as a boxed trait object (lets the builder mix
/// `MenuItem`/`CheckMenuItem`/`Submenu`/separators in one list).
fn push(items: &mut Vec<Box<dyn IsMenuItem<Wry>>>, item: impl IsMenuItem<Wry> + 'static) {
    items.push(Box::new(item));
}

fn finish_menu(app: &AppHandle, items: &[Box<dyn IsMenuItem<Wry>>]) -> tauri::Result<Menu<Wry>> {
    let refs: Vec<&dyn IsMenuItem<Wry>> = items.iter().map(AsRef::as_ref).collect();
    Menu::with_items(app, &refs)
}

/// The Mail menu label: "Mail (N)" with the unread count ("99+" over 100), or
/// plain "Mail" when nothing is unread.
fn mail_label(lang: Language, unread: u32) -> String {
    if unread == 0 {
        tr!(lang, "desktop-tray-mail")
    } else if unread > 99 {
        tr!(lang, "desktop-tray-mail-unread-many")
    } else {
        tr!(lang, "desktop-tray-mail-unread", count = unread)
    }
}

/// The full menu for the current daemon state. `dark` is a single
/// `dark_menu_bar()` reading the caller took before taking `MENU_LOCK` (see the
/// module concurrency note), threaded through every icon in this build.
///
/// Layout: a top zone (Open Yerd, plus Update Yerd / PHP / Node while an update
/// waits) before the status header, then the running- or stopped-daemon block,
/// then Quit. In the running block the installed PHP versions sit under a
/// "Default PHP:" label, each indented with a tick drawn into the label text
/// itself (rather than the fixed native checkmark column) so it nests with the
/// versions; picking one switches the default and the tick moves.
fn build_menu(app: &AppHandle, state: &TrayState, dark: bool) -> tauri::Result<Menu<Wry>> {
    let lang = state.language;
    let mut items: Vec<Box<dyn IsMenuItem<Wry>>> = Vec::new();

    push(
        &mut items,
        action(
            app,
            "open",
            tr!(lang, "desktop-tray-open"),
            icons::OPEN,
            dark,
        )?,
    );
    if state.update_target.is_some() {
        push(
            &mut items,
            action(
                app,
                "update:apply",
                tr!(lang, "desktop-tray-update-yerd"),
                icons::UPDATE,
                dark,
            )?,
        );
    }
    if state.php_update {
        push(
            &mut items,
            action(
                app,
                "update:php",
                tr!(lang, "desktop-tray-update-php"),
                icons::UPDATE_PHP,
                dark,
            )?,
        );
    }
    if state.node_update {
        push(
            &mut items,
            action(
                app,
                "update:node",
                tr!(lang, "desktop-tray-update-node"),
                icons::UPDATE_PHP,
                dark,
            )?,
        );
    }
    push(&mut items, PredefinedMenuItem::separator(app)?);

    if state.running {
        push_running_items(app, state, dark, &mut items)?;
    } else {
        push_stopped_items(app, state, dark, &mut items)?;
    }

    push(
        &mut items,
        action(
            app,
            "quit",
            tr!(lang, "desktop-tray-quit"),
            icons::QUIT,
            dark,
        )?,
    );
    finish_menu(app, &items)
}

/// The running-daemon block of [`build_menu`].
fn push_running_items(
    app: &AppHandle,
    state: &TrayState,
    dark: bool,
    items: &mut Vec<Box<dyn IsMenuItem<Wry>>>,
) -> tauri::Result<()> {
    let lang = state.language;
    push(
        items,
        disabled(app, "noop:header", tr!(lang, "desktop-tray-daemon-running"))?,
    );
    if let (Some(http), Some(https)) = (state.http, state.https) {
        push(
            items,
            disabled(app, "noop:ports", format!("HTTP :{http} · HTTPS :{https}"))?,
        );
    }
    if state.update_target.is_none() {
        push(
            items,
            action(
                app,
                "update:check",
                tr!(lang, "desktop-tray-check-updates"),
                icons::CHECK_UPDATES,
                dark,
            )?,
        );
    }
    push(
        items,
        action(
            app,
            "daemon:restart",
            tr!(lang, "desktop-tray-restart-daemon"),
            icons::RESTART,
            dark,
        )?,
    );
    push(
        items,
        action(
            app,
            "daemon:stop",
            tr!(lang, "desktop-tray-stop-daemon"),
            icons::STOP,
            dark,
        )?,
    );
    push(items, PredefinedMenuItem::separator(app)?);

    if !state.installed.is_empty() {
        push_default_php_items(app, state, items)?;
    }

    push(
        items,
        action(
            app,
            "jump-to-site",
            tr!(lang, "desktop-tray-jump-to-site"),
            icons::SITES,
            dark,
        )?,
    );
    push(
        items,
        action(
            app,
            "new-site",
            tr!(lang, "desktop-tray-new-laravel-site"),
            icons::NEW_SITE,
            dark,
        )?,
    );
    push(
        items,
        action(
            app,
            "sites:link",
            tr!(lang, "desktop-tray-link-site"),
            icons::LINK,
            dark,
        )?,
    );
    push(
        items,
        action(
            app,
            "sites:park",
            tr!(lang, "desktop-tray-park-directory"),
            icons::PARK,
            dark,
        )?,
    );
    push(items, PredefinedMenuItem::separator(app)?);
    push(
        items,
        action(
            app,
            "mail",
            mail_label(lang, state.unread),
            icons::MAIL,
            dark,
        )?,
    );
    push(
        items,
        action(
            app,
            "dumps",
            tr!(lang, "desktop-tray-dumps"),
            icons::DUMPS,
            dark,
        )?,
    );
    push(items, PredefinedMenuItem::separator(app)?);
    for (id, page, icon) in NAV_ITEMS {
        push(items, action(app, *id, page.label(lang), icon, dark)?);
    }
    push(items, PredefinedMenuItem::separator(app)?);
    Ok(())
}

/// The installed PHP versions under a "Default PHP:" label, the default ticked.
fn push_default_php_items(
    app: &AppHandle,
    state: &TrayState,
    items: &mut Vec<Box<dyn IsMenuItem<Wry>>>,
) -> tauri::Result<()> {
    let lang = state.language;
    push(
        items,
        disabled(app, "noop:phplabel", tr!(lang, "desktop-tray-default-php"))?,
    );
    for v in &state.installed {
        let checked = state.default_php.as_deref() == Some(v.as_str());
        let label = format!("    {}PHP {v}", if checked { "✓ " } else { "  " });
        push(
            items,
            MenuItem::with_id(app, format!("php:set:{v}"), label, true, None::<&str>)?,
        );
    }
    push(items, PredefinedMenuItem::separator(app)?);
    Ok(())
}

/// The stopped-daemon block of [`build_menu`].
fn push_stopped_items(
    app: &AppHandle,
    state: &TrayState,
    dark: bool,
    items: &mut Vec<Box<dyn IsMenuItem<Wry>>>,
) -> tauri::Result<()> {
    let lang = state.language;
    push(
        items,
        disabled(app, "noop:header", tr!(lang, "desktop-tray-daemon-stopped"))?,
    );
    push(
        items,
        action(
            app,
            "daemon:start",
            tr!(lang, "desktop-tray-start-daemon"),
            icons::START,
            dark,
        )?,
    );
    push(items, PredefinedMenuItem::separator(app)?);
    push(
        items,
        action(
            app,
            "mail",
            mail_label(lang, state.unread),
            icons::MAIL,
            dark,
        )?,
    );
    push(
        items,
        action(
            app,
            "dumps",
            tr!(lang, "desktop-tray-dumps"),
            icons::DUMPS,
            dark,
        )?,
    );
    push(items, PredefinedMenuItem::separator(app)?);
    Ok(())
}

/// The collapsed menu shown during a daemon transition: a disabled status line
/// plus the always-safe actions. Crucially, **no** daemon-lifecycle items, so a
/// second start/stop/restart can't fire mid-transition and clear `TRANSITION`.
fn build_transient_menu(app: &AppHandle, label: &str) -> tauri::Result<Menu<Wry>> {
    let lang = crate::language::get();
    let mut items: Vec<Box<dyn IsMenuItem<Wry>>> = Vec::new();
    let dark = dark_menu_bar();
    push(&mut items, disabled(app, "noop:transient", label)?);
    push(&mut items, PredefinedMenuItem::separator(app)?);
    push(
        &mut items,
        action(
            app,
            "open",
            tr!(lang, "desktop-tray-open"),
            icons::OPEN,
            dark,
        )?,
    );
    push(
        &mut items,
        action(app, "mail", mail_label(lang, 0), icons::MAIL, dark)?,
    );
    push(
        &mut items,
        action(
            app,
            "dumps",
            tr!(lang, "desktop-tray-dumps"),
            icons::DUMPS,
            dark,
        )?,
    );
    push(&mut items, PredefinedMenuItem::separator(app)?);
    push(
        &mut items,
        action(
            app,
            "quit",
            tr!(lang, "desktop-tray-quit"),
            icons::QUIT,
            dark,
        )?,
    );
    finish_menu(app, &items)
}

/// A clickable item with a leading icon, recoloured per `dark` (see
/// `menu_icon`).
fn action(
    app: &AppHandle,
    id: impl Into<tauri::menu::MenuId>,
    text: impl AsRef<str>,
    icon: &[u8],
    dark: bool,
) -> tauri::Result<IconMenuItem<Wry>> {
    IconMenuItem::with_id(app, id, text, true, menu_icon(icon, dark), None::<&str>)
}

/// Decode a bundled menu-item PNG, recolouring its black glyph to white when
/// `dark` (muda menu icons aren't templates, so they don't auto-tint). Callers
/// pass one `dark_menu_bar()` reading per menu build rather than probing per
/// icon - on Linux that reading is a D-Bus round trip, so this keeps a rebuild
/// at one portal query instead of one per item.
fn menu_icon(png: &[u8], dark: bool) -> Option<tauri::image::Image<'static>> {
    let img = tauri::image::Image::from_bytes(png).ok()?;
    let (w, h) = (img.width(), img.height());
    let mut rgba = img.rgba().to_vec();
    if dark {
        recolor_opaque(&mut rgba, true);
    }
    Some(tauri::image::Image::new_owned(rgba, w, h))
}

/// A non-interactive label (status header / subline).
fn disabled(
    app: &AppHandle,
    id: impl Into<tauri::menu::MenuId>,
    text: impl AsRef<str>,
) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, id, text, false, None::<&str>)
}

/// The single global menu-event handler. It keeps receiving events for items
/// installed later via `set_menu` (the listener is registered on the tray, not
/// the menu instance), so every dynamic id is matched here. Runs on the main
/// thread; it must never take `MENU_LOCK` (it only spawns work or shows windows).
/// `noop:*` labels and unknown ids - including the macOS app menu's
/// `close-window`/`minimize-window`, which share this global event stream - fall
/// through unmatched.
fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    let id = event.id.as_ref();
    match id {
        "open" => crate::show_main(app),
        "quit" => app.exit(0),
        "dumps" => {
            let _ = crate::show_dumps(app);
        }
        "mail" => {
            let _ = crate::mail_window::show_mails(app);
        }
        "jump-to-site" => jump_to_site(app),
        "new-site" => {
            crate::show_main(app);
            let _ = app.emit("sites-intent", "create");
        }
        "sites:link" => {
            crate::show_main(app);
            let _ = app.emit("sites-intent", "link");
        }
        "sites:park" => {
            crate::show_main(app);
            let _ = app.emit("sites-intent", "park");
        }
        "update:apply" => {
            crate::show_main(app);
            let _ = app.emit("navigate", "/about");
        }
        "update:php" => {
            crate::show_main(app);
            let _ = app.emit("navigate", "/php");
        }
        "update:node" => {
            crate::show_main(app);
            let _ = app.emit("navigate", "/node");
        }
        "update:check" => spawn_update_check(app.clone()),
        "daemon:start" => spawn_lifecycle(app.clone(), Lifecycle::Start),
        "daemon:restart" => spawn_lifecycle(app.clone(), Lifecycle::Restart),
        "daemon:stop" => spawn_lifecycle(app.clone(), Lifecycle::Stop),
        _ => {
            if let Some(version) = id.strip_prefix("php:set:") {
                spawn_set_default_php(app.clone(), version.to_string());
            } else if let Some(route) = id.strip_prefix("nav:") {
                crate::show_main(app);
                let _ = app.emit("navigate", route.to_string());
            }
        }
    }
}

/// A left-button release on the tray icon toggles the quick panel under it.
///
/// A right-button press hides the panel: it arrives before the native menu's
/// tracking loop starts, while the release can be consumed by the menu. The
/// menu itself still opens natively. Everything else is ignored.
#[cfg(target_os = "macos")]
fn on_tray_icon_event(tray: &TrayIcon<Wry>, event: TrayIconEvent) {
    match event {
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            rect,
            ..
        } => {
            let _ = crate::tray_panel::toggle(tray.app_handle(), Some(rect));
        }
        TrayIconEvent::Click {
            button: MouseButton::Right,
            button_state: MouseButtonState::Down,
            ..
        } => crate::tray_panel::hide(tray.app_handle()),
        _ => {}
    }
}

/// "Jump to site…": the quick panel under the tray icon on macOS.
#[cfg(target_os = "macos")]
fn jump_to_site(app: &AppHandle) {
    let anchor = app
        .tray_by_id(TRAY_ID)
        .and_then(|t| t.rect().ok().flatten());
    let _ = crate::tray_panel::show(app, anchor);
}

/// "Jump to site…": the main window's command palette where there is no panel.
#[cfg(not(target_os = "macos"))]
fn jump_to_site(app: &AppHandle) {
    crate::show_main(app);
    let _ = app.emit("open-palette", ());
}

#[derive(Clone, Copy)]
enum Lifecycle {
    Start,
    Restart,
    Stop,
}

/// Clears `TRANSITION` on drop, so even a panicking lifecycle task or a runtime
/// shutdown mid-action can't leave the tray and poller frozen on "Restarting…".
struct TransitionGuard;
impl Drop for TransitionGuard {
    fn drop(&mut self) {
        TRANSITION.store(false, Ordering::Release);
    }
}

/// Run a daemon lifecycle action while owning the menu: claim `TRANSITION` (a
/// second click while one is in flight is ignored - the transient menu also hides
/// the lifecycle items), show a transient menu, await the bounded settle, then
/// rebuild from fresh state. The final apply clears `TRANSITION` under the lock;
/// the `TransitionGuard` is a backstop that clears it on any abnormal exit.
///
/// Restart waits on a `boot_id` change: the daemon replies `Ok` *before* it
/// re-execs (then the socket briefly drops), so the boot_id change is the only
/// reliable completion signal; the request itself is bounded so a wedged daemon
/// can't hang the task with `TRANSITION` set.
fn spawn_lifecycle(app: AppHandle, kind: Lifecycle) {
    if TRANSITION
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    tauri::async_runtime::spawn(async move {
        let _guard = TransitionGuard;
        let lang = crate::language::get();
        let label = match kind {
            Lifecycle::Start => tr!(lang, "desktop-tray-starting"),
            Lifecycle::Restart => tr!(lang, "desktop-tray-restarting"),
            Lifecycle::Stop => tr!(lang, "desktop-tray-stopping"),
        };
        apply_transient(&app, &label);

        match kind {
            Lifecycle::Start => {
                let _ = crate::daemon::start(app.clone(), true).await;
                wait_until_reachable(true).await;
            }
            Lifecycle::Restart => {
                let prev = current_boot_id().await;
                let _ = exchange_timeout(&Request::RestartDaemon, PROBE_TIMEOUT).await;
                wait_until_restarted(prev).await;
            }
            Lifecycle::Stop => {
                let _ = crate::daemon::stop().await;
                wait_until_reachable(false).await;
            }
        }

        let state = fetch_state().await;
        let dark = probe_dark_menu_bar().await;
        let variant = cached_variant();
        let guard = lock_menu();
        apply(&app, &state, dark, variant);
        TRANSITION.store(false, Ordering::Release);
        drop(guard);
    });
}

/// Apply a tray PHP-version pick (`php:set:{v}`) and refresh the menu. A
/// non-parseable id is ignored.
fn spawn_set_default_php(app: AppHandle, version: String) {
    let Ok(version) = PhpVersion::from_str(&version) else {
        return;
    };
    tauri::async_runtime::spawn(async move {
        let _ = exchange(&Request::SetDefaultPhp { version }).await;
        refresh_now(&app).await;
    });
}

/// Run a live (network) self-update check bounded by a timeout - a `None` channel
/// resolves the daemon's persisted preference - then refresh the menu.
async fn run_update_check(app: &AppHandle) {
    let _ = exchange_timeout(
        &Request::CheckUpdate { channel: None },
        Duration::from_secs(20),
    )
    .await;
    refresh_now(app).await;
}

/// Spawn [`run_update_check`] in the background; used by the tray's "Check for
/// updates" menu item.
fn spawn_update_check(app: AppHandle) {
    tauri::async_runtime::spawn(async move { run_update_check(&app).await });
}

/// Fire once at GUI launch (and on a subsequent single-instance re-invoke): if
/// the daemon's last self-update check is already stale (`yerd_update::
/// CHECK_INTERVAL_SECS`, 4h), kick a live check immediately rather than
/// waiting for the daemon's own wall-clock-gated poll to catch up. Silent and
/// non-blocking - an unreachable daemon or fetch failure is swallowed exactly
/// like the daemon's own failure-tolerant polling.
pub(crate) fn spawn_launch_update_check(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let checked_at = match exchange_timeout(&Request::CachedUpdateStatus, PROBE_TIMEOUT).await {
            Ok(Response::UpdateStatus {
                checked_at_epoch, ..
            }) => checked_at_epoch,
            _ => None,
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        if yerd_update::is_check_due(checked_at, now) {
            run_update_check(&app).await;
        }
    });
}

/// Read the daemon's current `boot_id` (the restart-completion key).
async fn current_boot_id() -> Option<u64> {
    match exchange_timeout(&Request::Status, PROBE_TIMEOUT).await {
        Ok(Response::Status { report }) => report.boot_id,
        _ => None,
    }
}

/// Bounded-poll until the daemon's reachability matches `want`.
async fn wait_until_reachable(want: bool) {
    for _ in 0..SETTLE_STEPS {
        tokio::time::sleep(SETTLE_STEP).await;
        let reachable = matches!(
            exchange_timeout(&Request::Status, SETTLE_PROBE_TIMEOUT).await,
            Ok(Response::Status { .. })
        );
        if reachable == want {
            return;
        }
    }
}

/// Bounded-poll until a restart completes: with a known previous `boot_id`, until
/// the daemon is reachable with a *different* `boot_id` (the old process is
/// briefly alive with the old id); against an older daemon that sends no
/// `boot_id`, until an unreachable→reachable transition is observed.
async fn wait_until_restarted(prev: Option<u64>) {
    let mut saw_down = false;
    for _ in 0..SETTLE_STEPS {
        tokio::time::sleep(SETTLE_STEP).await;
        match exchange_timeout(&Request::Status, SETTLE_PROBE_TIMEOUT).await {
            Ok(Response::Status { report }) => match prev {
                Some(old) => {
                    if report.boot_id.is_some_and(|new| new != old) {
                        return;
                    }
                }
                None => {
                    if saw_down {
                        return;
                    }
                }
            },
            _ => saw_down = true,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{default_php_choices, icons, mail_label, menu_icon, recolor_opaque, y_glyph_rgba};
    use super::{needs_rebuild, Language, PhpPoolStatus, PhpVersion, TrayIconVariant, TrayState};
    use yerd_ipc::PoolRunState;

    #[test]
    fn needs_rebuild_on_first_tick_state_change_or_appearance_switch() {
        let idle = TrayState::default();
        let badged = TrayState {
            php_update: true,
            ..TrayState::default()
        };
        for (last, applied_dark, state, dark, expected) in [
            (None, None, &idle, false, true),
            (None, Some(false), &idle, false, true),
            (Some(&idle), None, &idle, false, true),
            (Some(&idle), Some(false), &idle, false, false),
            (Some(&idle), Some(true), &idle, true, false),
            (Some(&idle), Some(false), &idle, true, true),
            (Some(&badged), Some(true), &badged, false, true),
            (Some(&idle), Some(false), &badged, false, true),
        ] {
            assert_eq!(
                needs_rebuild(last, applied_dark, state, dark),
                expected,
                "applied dark {applied_dark:?}, now dark {dark}, state changed {}",
                last != Some(state),
            );
        }
    }

    fn pool(major: u8, minor: u8) -> PhpPoolStatus {
        PhpPoolStatus {
            version: PhpVersion::new(major, minor),
            installed_patch: None,
            state: PoolRunState::Stopped,
            pid: None,
            listen: None,
            rss_bytes: None,
            update_available: None,
        }
    }

    #[test]
    fn mail_label_is_localised_and_capped() {
        for (lang, unread, expected) in [
            (Language::En, 0, "Mail"),
            (Language::En, 3, "Mail (3)"),
            (Language::En, 120, "Mail (99+)"),
            (Language::Fr, 0, "E-mails"),
            (Language::Fr, 3, "E-mails (3)"),
            (Language::Es, 3, "Correo (3)"),
            (Language::Es, 100, "Correo (99+)"),
            (Language::Nl, 3, "Mail (3)"),
            (Language::De, 0, "E-Mails"),
            (Language::De, 3, "E-Mails (3)"),
            (Language::De, 100, "E-Mails (99+)"),
            (Language::Zh, 0, "邮件"),
            (Language::Zh, 3, "邮件（3）"),
            (Language::Zh, 100, "邮件（99+）"),
        ] {
            assert_eq!(mail_label(lang, unread), expected, "{lang:?} {unread}");
        }
    }

    #[test]
    fn default_php_choices_drops_legacy_versions() {
        let pools = [pool(7, 4), pool(8, 1), pool(8, 2), pool(8, 4)];
        assert_eq!(default_php_choices(&pools), vec!["8.2", "8.4"]);
    }

    #[test]
    fn default_php_choices_is_empty_when_only_legacy_is_installed() {
        assert!(default_php_choices(&[pool(7, 4), pool(8, 0)]).is_empty());
    }

    #[test]
    fn menu_icon_light_leaves_pixels_unchanged() {
        let raw = tauri::image::Image::from_bytes(icons::OPEN).expect("bundled icon decodes");
        let light = menu_icon(icons::OPEN, false).expect("bundled icon decodes");
        assert_eq!(light.rgba(), raw.rgba());
    }

    #[test]
    fn menu_icon_dark_recolors_opaque_pixels_white() {
        let dark = menu_icon(icons::OPEN, true).expect("bundled icon decodes");
        for px in dark.rgba().chunks_exact(4) {
            if let [r, g, b, a] = *px {
                if a > 0 {
                    assert_eq!((r, g, b), (255, 255, 255));
                }
            }
        }
    }

    #[test]
    fn menu_icon_dark_preserves_alpha_channel() {
        let raw = tauri::image::Image::from_bytes(icons::OPEN).expect("bundled icon decodes");
        let dark = menu_icon(icons::OPEN, true).expect("bundled icon decodes");
        let raw_alpha: Vec<u8> = raw.rgba().chunks_exact(4).map(|px| px[3]).collect();
        let dark_alpha: Vec<u8> = dark.rgba().chunks_exact(4).map(|px| px[3]).collect();
        assert_eq!(raw_alpha, dark_alpha);
    }

    #[test]
    fn recolor_opaque_to_white_sets_opaque_pixels_white() {
        let mut rgba = vec![10, 20, 30, 255, 40, 50, 60, 0];
        recolor_opaque(&mut rgba, true);
        assert_eq!(&rgba[0..4], &[255, 255, 255, 255]);
        assert_eq!(&rgba[4..8], &[40, 50, 60, 0]);
    }

    #[test]
    fn recolor_opaque_to_black_sets_opaque_pixels_black() {
        let mut rgba = vec![10, 20, 30, 255, 40, 50, 60, 0];
        recolor_opaque(&mut rgba, false);
        assert_eq!(&rgba[0..4], &[0, 0, 0, 255]);
        assert_eq!(&rgba[4..8], &[40, 50, 60, 0]);
    }

    #[test]
    fn y_glyph_rgba_light_is_white() {
        let (rgba, _, _) = y_glyph_rgba(true).expect("bundled tray glyph decodes");
        for px in rgba.chunks_exact(4) {
            if let [r, g, b, a] = *px {
                if a > 0 {
                    assert_eq!((r, g, b), (255, 255, 255));
                }
            }
        }
    }

    #[test]
    fn y_glyph_rgba_dark_is_black() {
        let (rgba, _, _) = y_glyph_rgba(false).expect("bundled tray glyph decodes");
        for px in rgba.chunks_exact(4) {
            if let [r, g, b, a] = *px {
                if a > 0 {
                    assert_eq!((r, g, b), (0, 0, 0));
                }
            }
        }
    }

    #[test]
    fn tray_icon_variant_wire_names_are_kebab_case() {
        let cases = [
            (TrayIconVariant::Auto, "\"auto\""),
            (TrayIconVariant::LightY, "\"light-y\""),
            (TrayIconVariant::DarkY, "\"dark-y\""),
            (TrayIconVariant::Full, "\"full\""),
        ];
        for (variant, wire) in cases {
            assert_eq!(
                serde_json::to_string(&variant).expect("enum serializes"),
                wire
            );
        }
    }
}
