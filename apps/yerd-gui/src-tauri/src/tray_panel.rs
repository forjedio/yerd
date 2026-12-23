//! The tray quick panel: a small frameless popover (label `tray-panel`) with a
//! site jump list, opened by a left-click on the menu-bar icon.
//!
//! The window is not declared in `tauri.conf.json`; it is built lazily on first
//! show and then hidden (never destroyed) on blur, so users who never open it pay
//! nothing for a hidden webview. Right after it is built it is converted into a
//! non-activating `NSPanel` (tauri-nspanel), so it takes keyboard input without
//! activating Yerd or bringing the main window forward. Always-on-top is applied only at show time and
//! cleared on hide: setting it at create time crashes on macOS (NSWindow
//! collectionBehavior while the window is still hidden).
//!
//! Only macOS shows the panel today: Linux AppIndicator delivers no tray clicks
//! and no icon rect, so Linux keeps the menu. A Windows branch would widen the
//! `target_os = "macos"` gates below.

use std::sync::Mutex;
#[cfg(any(target_os = "macos", test))]
use std::time::Duration;
use std::time::Instant;

#[cfg(target_os = "macos")]
use objc2::MainThreadMarker;
#[cfg(target_os = "macos")]
use objc2_app_kit::{NSApplication, NSWindowCollectionBehavior, NSWindowStyleMask};
use tauri::{AppHandle, Emitter, Manager};
#[cfg(target_os = "macos")]
use tauri::{Rect, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry};
#[cfg(target_os = "macos")]
use tauri_nspanel::{ManagerExt, PanelHandle, WebviewWindowExt};

/// The panel window's label, shared with `main.rs` (blur handling) and the
/// frontend's window-label branch in `App.vue`.
pub(crate) const PANEL_LABEL: &str = "tray-panel";
/// The panel's logical size.
#[cfg(target_os = "macos")]
const PANEL_SIZE: (f64, f64) = (360.0, 480.0);
/// Logical inset kept between the panel and the monitor edges.
#[cfg(target_os = "macos")]
const MARGIN: f64 = 8.0;
/// Logical menu-bar height used when the tray icon rect is unknown.
#[cfg(target_os = "macos")]
const MENU_BAR_FALLBACK: f64 = 28.0;
/// How long after a blur-hide a tray click is ignored, so the click that blurred
/// the panel doesn't immediately reopen it.
#[cfg(any(target_os = "macos", test))]
const REOPEN_GUARD: Duration = Duration::from_millis(300);

static LAST_BLUR_HIDE: Mutex<Option<Instant>> = Mutex::new(None);

/// Top-left origin for the panel, in global logical points.
///
/// `icon` is the tray icon's logical `(left_x, bottom_y)` and `monitor` the
/// logical `(x, y, width, height)`. The panel is left-aligned under the icon and
/// clamped inside the monitor by `margin`; without an icon it is pinned to the
/// top-right corner under a `menu_bar` tall bar.
#[cfg(any(target_os = "macos", test))]
fn panel_origin(
    icon: Option<(f64, f64)>,
    monitor: (f64, f64, f64, f64),
    panel: (f64, f64),
    margin: f64,
    menu_bar: f64,
) -> (f64, f64) {
    let (mon_x, mon_y, mon_w, mon_h) = monitor;
    let (panel_w, panel_h) = panel;
    let min_x = mon_x + margin;
    let max_x = mon_x + mon_w - panel_w - margin;
    let (wanted_x, wanted_y) = icon.unwrap_or((max_x, mon_y + menu_bar));
    let x = if max_x < min_x {
        min_x
    } else {
        wanted_x.max(min_x).min(max_x)
    };
    let max_y = mon_y + mon_h - panel_h - margin;
    let y = wanted_y.min(max_y).max(mon_y + margin);
    (x, y)
}

/// Whether a tray click at `now` falls inside [`REOPEN_GUARD`] of the last
/// blur-hide.
#[cfg(any(target_os = "macos", test))]
fn reopen_suppressed(last_blur_hide: Option<Instant>, now: Instant) -> bool {
    last_blur_hide.is_some_and(|hidden| now.saturating_duration_since(hidden) < REOPEN_GUARD)
}

/// Whether any window other than the panel is visible, from `(label, visible)`
/// pairs.
#[cfg(any(target_os = "macos", test))]
fn other_window_visible<'a>(windows: impl IntoIterator<Item = (&'a str, bool)>) -> bool {
    windows
        .into_iter()
        .any(|(label, visible)| visible && label != PANEL_LABEL)
}

/// The `NSPanel` subclass the panel window is converted into.
///
/// The conversion swaps the window's class, which drops tao's
/// `canBecomeKeyWindow` override, and a borderless window can't become key
/// otherwise, so the class opts back in (search and keyboard navigation need
/// key status).
#[cfg(target_os = "macos")]
mod panel_class {
    tauri_nspanel::tauri_panel! {
        panel!(YerdTrayPanel {
            config: {
                can_become_key_window: true,
                can_become_main_window: false
            }
        })
    }
}

/// Convert the panel window into a non-activating [`panel_class::YerdTrayPanel`].
///
/// `canHide = NO` keeps the panel showable while the user has hidden Yerd
/// (Cmd+H) without unhiding, and so activating, the app. `FullScreenAuxiliary`
/// lets the panel appear over a full-screen app's Space: without activation
/// Yerd can't switch Spaces, so the panel would otherwise be key but invisible.
/// It is OR-ed into the existing behaviour, keeping `MoveToActiveSpace` from
/// `show`. A failed style-mask change is logged and ignored: the panel still
/// works, it just activates Yerd, and [`dismiss`] hides the app again.
#[cfg(target_os = "macos")]
fn convert_to_panel(win: &WebviewWindow) -> tauri::Result<PanelHandle<Wry>> {
    let panel = win.to_panel::<panel_class::YerdTrayPanel>()?;
    if let Err(e) = panel.add_style_mask(NSWindowStyleMask::NonactivatingPanel) {
        tracing::warn!("tray panel: could not make the panel non-activating: {e:?}");
    }
    let ns_panel = panel.as_panel();
    ns_panel.setCanHide(false);
    ns_panel.setCollectionBehavior(
        ns_panel.collectionBehavior() | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    Ok(panel)
}

/// The existing panel window and its `NSPanel` handle, or a freshly built and
/// converted hidden one. A window whose earlier conversion failed is converted
/// again, so one failure doesn't break the panel until restart.
#[cfg(target_os = "macos")]
fn ensure_window(app: &AppHandle) -> tauri::Result<(WebviewWindow, PanelHandle<Wry>)> {
    if let Some(win) = app.get_webview_window(PANEL_LABEL) {
        let panel = match app.get_webview_panel(PANEL_LABEL) {
            Ok(panel) => panel,
            Err(_) => convert_to_panel(&win)?,
        };
        return Ok((win, panel));
    }
    let win = WebviewWindowBuilder::new(
        app,
        PANEL_LABEL,
        WebviewUrl::App("index.html#/tray-panel".into()),
    )
    .title("Yerd")
    .inner_size(PANEL_SIZE.0, PANEL_SIZE.1)
    .resizable(false)
    .decorations(false)
    .transparent(true)
    .skip_taskbar(true)
    .visible(false)
    .build()?;
    let panel = convert_to_panel(&win)?;
    Ok((win, panel))
}

/// The monitor under the cursor, falling back to the panel's current monitor and
/// then the primary one.
///
/// `cursor_position()` reports logical points scaled by the primary monitor's
/// factor, while `monitor_from_point` compares global logical points, so the
/// cursor is divided by the primary scale first. The tray rect can't be used for
/// this lookup: it is physical at the status-bar screen's scale.
#[cfg(target_os = "macos")]
fn cursor_monitor(win: &WebviewWindow) -> Option<tauri::Monitor> {
    let primary_scale = win
        .primary_monitor()
        .ok()
        .flatten()
        .map_or(1.0, |m| m.scale_factor());
    win.cursor_position()
        .ok()
        .and_then(|c| {
            win.monitor_from_point(c.x / primary_scale, c.y / primary_scale)
                .ok()
                .flatten()
        })
        .or_else(|| win.current_monitor().ok().flatten())
        .or_else(|| win.primary_monitor().ok().flatten())
}

/// Build the panel if needed, place it under `anchor` (the tray icon rect) and
/// show it as the key window without activating Yerd.
///
/// Placement works in global logical points throughout. The tray rect is
/// physical at the status-bar screen's scale and the monitor geometry is
/// physical, so both are converted with the resolved monitor's scale factor, and
/// the result is set as a `LogicalPosition` (tao's macOS `set_outer_position`
/// would otherwise convert a physical position with the panel's own scale). This
/// avoids every mixed-DPI mismatch.
///
/// tao's `show`/`set_focus` would activate the app, so the panel is ordered
/// front and made key through AppKit instead. The webview is then made first
/// responder explicitly: wry only does that for windows built visible, and
/// `show_and_make_key` would hand it to wry's parent view instead. Must run on
/// the main thread.
#[cfg(target_os = "macos")]
pub(crate) fn show(app: &AppHandle, anchor: Option<Rect>) -> tauri::Result<()> {
    let (win, panel) = ensure_window(app)?;
    if let Some(monitor) = cursor_monitor(&win) {
        let scale = monitor.scale_factor();
        let mon_pos = monitor.position().to_logical::<f64>(scale);
        let mon_size = monitor.size().to_logical::<f64>(scale);
        let icon = anchor.map(|rect| {
            let pos = rect.position.to_logical::<f64>(scale);
            let size = rect.size.to_logical::<f64>(scale);
            (pos.x, pos.y + size.height)
        });
        let (x, y) = panel_origin(
            icon,
            (mon_pos.x, mon_pos.y, mon_size.width, mon_size.height),
            PANEL_SIZE,
            MARGIN,
            MENU_BAR_FALLBACK,
        );
        let _ = win.set_position(tauri::LogicalPosition::new(x, y));
    }
    crate::move_window_to_active_space(&win);
    let _ = win.set_always_on_top(true);
    panel.order_front_regardless();
    panel.make_key_window();
    AsRef::<tauri::Webview>::as_ref(&win).set_focus()
}

/// Hide the panel when it is visible, otherwise show it, unless the same click
/// just blur-hid it (see [`REOPEN_GUARD`]). A click that closes the panel, by
/// either path, ends in [`dismiss`].
#[cfg(target_os = "macos")]
pub(crate) fn toggle(app: &AppHandle, anchor: Option<Rect>) -> tauri::Result<()> {
    if let Some(win) = app.get_webview_window(PANEL_LABEL) {
        if win.is_visible().unwrap_or(false) {
            dismiss(app);
            return Ok(());
        }
    }
    let last = *LAST_BLUR_HIDE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if reopen_suppressed(last, Instant::now()) {
        dismiss(app);
        return Ok(());
    }
    show(app, anchor)
}

/// Hide the panel (and drop always-on-top) when it exists.
pub(crate) fn hide(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(PANEL_LABEL) {
        let _ = win.set_always_on_top(false);
        let _ = win.hide();
    }
}

/// Hide the panel because it lost focus, remembering when for the reopen guard.
pub(crate) fn hide_on_blur(window: &tauri::Window) {
    *LAST_BLUR_HIDE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Instant::now());
    hide(window.app_handle());
}

/// Hide the panel on an explicit close (Escape, a tray click, the window's
/// close request, or after opening a site).
///
/// The panel itself doesn't activate Yerd, but Yerd can already be the active
/// app with no visible window (the main window was just closed to the tray, or
/// the panel could not be made non-activating). Then, on macOS, the whole app
/// is hidden too: otherwise Yerd stays active with no key window and keystrokes
/// go nowhere. Blur-hides and right-click hides skip this, since another app or
/// the tray menu already took focus. Must run on the main thread; elsewhere the
/// app check is skipped.
pub(crate) fn dismiss(app: &AppHandle) {
    hide(app);
    #[cfg(target_os = "macos")]
    {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        if !NSApplication::sharedApplication(mtm).isActive() {
            return;
        }
        let windows = app.webview_windows();
        let states = windows
            .iter()
            .map(|(label, win)| (label.as_str(), win.is_visible().unwrap_or(false)));
        if !other_window_visible(states) {
            let _ = app.hide();
        }
    }
}

/// Hide the panel from the frontend (Escape, or after opening a site), see
/// [`dismiss`].
#[tauri::command]
pub fn hide_tray_panel(app: AppHandle) {
    dismiss(&app);
}

/// Hide the panel and bring up the main window, navigating to `route` if given.
#[tauri::command]
pub fn open_main_from_panel(app: AppHandle, route: Option<String>) {
    hide(&app);
    crate::show_main(&app);
    if let Some(route) = route {
        let _ = app.emit("navigate", route);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{other_window_visible, panel_origin, reopen_suppressed};
    use std::time::{Duration, Instant};

    /// Each case is `(name, icon, monitor, panel, expected origin)` with an 8pt
    /// margin and a 28pt menu-bar fallback.
    #[test]
    fn panel_origin_anchors_under_the_icon_and_stays_on_screen() {
        type Case = (
            &'static str,
            Option<(f64, f64)>,
            (f64, f64, f64, f64),
            (f64, f64),
            (f64, f64),
        );
        let cases: [Case; 6] = [
            (
                "left-aligned when it fits",
                Some((1000.0, 24.0)),
                (0.0, 0.0, 1512.0, 982.0),
                (360.0, 480.0),
                (1000.0, 24.0),
            ),
            (
                "shifted left at the right edge",
                Some((1400.0, 24.0)),
                (0.0, 0.0, 1512.0, 982.0),
                (360.0, 480.0),
                (1144.0, 24.0),
            ),
            (
                "clamped at the left edge",
                Some((2.0, 24.0)),
                (0.0, 0.0, 1512.0, 982.0),
                (360.0, 480.0),
                (8.0, 24.0),
            ),
            (
                "no rect pins top-right under the menu bar",
                None,
                (0.0, 0.0, 1512.0, 982.0),
                (360.0, 480.0),
                (1144.0, 28.0),
            ),
            (
                "second monitor with a non-zero origin",
                Some((3000.0, 25.0)),
                (1512.0, 0.0, 1920.0, 1080.0),
                (360.0, 480.0),
                (3000.0, 25.0),
            ),
            (
                "panel taller than the monitor sits at the top margin",
                Some((100.0, 24.0)),
                (0.0, 0.0, 1024.0, 400.0),
                (360.0, 480.0),
                (100.0, 8.0),
            ),
        ];
        for (name, icon, monitor, panel, expected) in cases {
            assert_eq!(
                panel_origin(icon, monitor, panel, 8.0, 28.0),
                expected,
                "{name}"
            );
        }
    }

    /// Each case is `(name, millis since the blur-hide or None, suppressed)`.
    #[test]
    fn reopen_suppressed_only_inside_the_guard() {
        let base = Instant::now();
        let cases: [(&str, Option<u64>, bool); 4] = [
            ("never blur-hidden", None, false),
            ("within the guard", Some(120), true),
            ("at the boundary", Some(300), false),
            ("after the guard", Some(900), false),
        ];
        for (name, elapsed, expected) in cases {
            let now = base + Duration::from_millis(elapsed.unwrap_or(0));
            let last = elapsed.map(|_| base);
            assert_eq!(reopen_suppressed(last, now), expected, "{name}");
        }
    }

    /// Each case is `(name, windows as (label, visible), any other visible)`.
    #[test]
    fn other_window_visible_ignores_the_panel_and_hidden_windows() {
        type Case = (&'static str, &'static [(&'static str, bool)], bool);
        let cases: [Case; 5] = [
            ("no windows", &[], false),
            ("only the panel, visible", &[("tray-panel", true)], false),
            (
                "everything hidden",
                &[("main", false), ("dumps", false), ("mails", false)],
                false,
            ),
            (
                "main visible",
                &[("main", true), ("tray-panel", false)],
                true,
            ),
            ("mails visible", &[("main", false), ("mails", true)], true),
        ];
        for (name, windows, expected) in cases {
            assert_eq!(
                other_window_visible(windows.iter().copied()),
                expected,
                "{name}"
            );
        }
    }
}
