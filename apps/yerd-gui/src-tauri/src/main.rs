// Hide the extra console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod commands;
mod daemon;
mod elevate;
mod error;
mod external_apps;
mod ipc;
mod language;
#[cfg(target_os = "macos")]
mod launch_probe;
#[cfg(target_os = "linux")]
mod linux_gfx;
mod logging;
#[cfg(target_os = "macos")]
mod mac_trust;
#[cfg(target_os = "macos")]
mod mac_zoom;
mod mail_window;
#[cfg(target_os = "macos")]
mod smappservice;
mod tray;
mod tray_panel;
mod window_fit;

#[cfg(target_os = "macos")]
use tauri::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{Manager, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

/// Launch arg the GUI's autostart entry carries (so a login-launched process is
/// distinguishable from a manual open). `tauri-plugin-autostart` fixes the args
/// at `init()` - they can't vary per `enable()` - so this is a constant marker;
/// the *minimized* preference is read separately from `gui-settings.json`.
const AUTOSTART_ARG: &str = "--autostarted";

fn main() {
    #[cfg(target_os = "linux")]
    let nv_explicit_sync_off = linux_gfx::apply();

    logging::init();

    #[cfg(target_os = "linux")]
    {
        if nv_explicit_sync_off {
            tracing::info!(
                "NVIDIA + Wayland detected: set {}=1 to avoid the WebKitGTK Error 71 crash",
                linux_gfx::NV_EXPLICIT_SYNC_VAR
            );
        }
        glib::set_prgname(Some("yerd-gui"));
        glib::set_application_name("Yerd");
    }

    #[cfg(target_os = "macos")]
    launch_probe::install_launch_probe();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
            tray::spawn_launch_update_check(app.clone());
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![AUTOSTART_ARG]),
        ))
        .invoke_handler(tauri::generate_handler![
            commands::ping,
            commands::list_sites,
            commands::park,
            commands::link,
            commands::unlink,
            commands::suggest_site_name,
            commands::list_parked,
            commands::unpark,
            commands::set_php,
            commands::clear_php,
            commands::set_secure,
            commands::set_web_root,
            commands::add_domain,
            commands::remove_domain,
            commands::set_primary_domain,
            commands::reset_domains,
            commands::list_proxies,
            commands::add_proxy,
            commands::remove_proxy,
            commands::add_proxy_rule,
            commands::remove_proxy_rule,
            commands::update_proxy,
            commands::update_proxy_rule,
            commands::list_routes,
            commands::add_route_rule,
            commands::remove_route_rule,
            commands::list_response_headers,
            commands::set_response_header,
            commands::remove_response_header,
            commands::project_config_draft,
            commands::apply_project_config,
            commands::migration_preview,
            commands::migration_candidates,
            commands::migration_plan,
            commands::apply_migration,
            commands::export_project_config,
            commands::list_site_processes,
            commands::start_site_processes,
            commands::stop_site_processes,
            commands::restart_site_process,
            commands::site_process_logs,
            commands::add_site_process,
            commands::update_site_process,
            commands::remove_site_process,
            commands::set_site_process_settings,
            commands::get_site_process_defaults,
            commands::set_site_process_defaults,
            commands::set_laravel_rust_server,
            commands::laravel_rust_status,
            commands::set_laravel_go_server,
            commands::laravel_go_status,
            commands::list_groups,
            commands::create_group,
            commands::delete_group,
            commands::set_group_order,
            commands::set_site_group,
            commands::set_site_favourite,
            commands::rename_group,
            commands::list_php,
            commands::check_php_updates,
            commands::available_php,
            commands::install_php,
            commands::install_php_streamed,
            commands::set_default_php,
            commands::update_php,
            commands::check_updates,
            commands::cached_update_status,
            commands::set_update_channel,
            commands::apply_update,
            commands::set_php_settings,
            commands::set_php_version_settings,
            commands::set_php_directives,
            commands::set_php_pool_settings,
            commands::set_xdebug,
            commands::list_php_extensions,
            commands::add_php_extension,
            commands::remove_php_extension,
            commands::restart_php,
            commands::php_logs,
            commands::restart_all_php,
            commands::uninstall_php,
            commands::restart_daemon,
            commands::set_lan_enabled,
            commands::mint_remote_setup_code,
            commands::list_lan_sites,
            commands::set_site_lan,
            commands::qr_svg,
            commands::list_services,
            commands::available_services,
            commands::available_wordpress_versions,
            commands::mint_wordpress_login_token,
            commands::set_wordpress_auto_login,
            commands::set_front_controller,
            commands::wordpress_admin_users,
            commands::install_service,
            commands::change_service_version,
            commands::update_service,
            commands::uninstall_service,
            commands::start_service,
            commands::stop_service,
            commands::restart_service,
            commands::set_service_port,
            commands::set_service_overrides,
            commands::service_overrides,
            commands::service_logs,
            commands::addable_service_types,
            commands::add_service,
            commands::remove_service,
            commands::set_service_autostart,
            commands::set_service_site,
            commands::create_database,
            commands::list_databases,
            commands::open_adminer,
            commands::set_web_tool_domain,
            commands::drop_database,
            commands::backup_database,
            commands::restore_database,
            commands::create_db_snapshot,
            commands::list_db_snapshots,
            commands::restore_db_snapshot,
            commands::delete_db_snapshot,
            commands::import_database,
            commands::set_db_snapshot_keep,
            commands::list_buckets,
            commands::create_bucket,
            commands::drop_bucket,
            commands::bucket_stats,
            commands::s3_credentials,
            commands::list_mails,
            commands::get_mail,
            commands::clear_mails,
            commands::delete_mails,
            commands::mark_mails_read,
            commands::set_mail_port,
            commands::set_fallback_ports,
            commands::set_dns_port,
            commands::set_mail_enabled,
            commands::set_symlink_protection,
            commands::set_mcp_enabled,
            commands::client_language,
            commands::set_language,
            commands::choose_language,
            commands::get_network_settings,
            commands::set_network_settings,
            commands::test_network,
            mail_window::show_mails_window,
            commands::status,
            commands::diagnose,
            commands::doctor_fix,
            commands::daemon_info,
            commands::protocol_version,
            commands::host_platform,
            commands::elevate,
            commands::elevate_all,
            commands::elevate_resolver_ports,
            commands::unelevate,
            commands::check_tld,
            commands::change_tld,
            commands::trust_ca,
            commands::untrust_ca,
            commands::list_dumps,
            commands::clear_dumps,
            commands::delete_dump,
            commands::set_dumps_enabled,
            commands::set_dumps_persist,
            commands::set_dumps_port,
            commands::set_dump_feature,
            commands::dumps_status,
            commands::insights_status,
            commands::set_insights_enabled,
            commands::set_insights_thresholds,
            commands::insights_overview,
            commands::list_insights_requests,
            commands::get_insights_request,
            commands::dismiss_insights_issue,
            commands::clear_insights,
            commands::list_tools,
            commands::check_tool_updates,
            commands::install_tool,
            commands::uninstall_tool,
            commands::install_tool_streamed,
            commands::list_node,
            commands::available_node,
            commands::install_node_streamed,
            commands::uninstall_node,
            commands::set_node_version,
            commands::clear_node_version,
            commands::node_site,
            commands::node_sites,
            commands::release_notes,
            commands::contributors,
            commands::start_quick_tunnel,
            commands::stop_tunnel,
            commands::tunnel_status,
            commands::cloudflared_login,
            commands::create_named_tunnel,
            commands::delete_named_tunnel,
            commands::list_named_tunnels,
            commands::route_tunnel_dns,
            commands::set_site_tunnel,
            commands::set_tunnel_password,
            commands::list_tunnel_providers,
            commands::set_ngrok_authtoken,
            commands::set_ngrok_domain,
            commands::enable_zrok,
            commands::disable_zrok,
            commands::set_default_tunnel_provider,
            external_apps::get_external_apps,
            external_apps::get_external_app_prefs,
            external_apps::set_external_app,
            external_apps::choose_app_bundle,
            external_apps::list_desktop_apps,
            external_apps::set_desktop_app,
            external_apps::open_site_in_editor,
            external_apps::open_terminal,
            commands::start_named_tunnel,
            commands::stop_named_tunnel,
            commands::create_site,
            commands::job_status,
            commands::job_cancel,
            commands::list_worktrees,
            commands::worktree_add,
            commands::worktree_wait,
            commands::worktree_setup,
            commands::worktree_set_database,
            commands::worktree_remove,
            commands::set_worktree_location,
            commands::run_tinker,
            commands::save_mail_attachment,
            show_dumps_window,
            toggle_window_zoom,
            tray_panel::hide_tray_panel,
            tray_panel::open_main_from_panel,
            daemon::daemon_installed,
            daemon::daemon_diagnostics,
            daemon::start_daemon,
            daemon::stop_daemon,
            daemon::cli_path_status,
            daemon::install_cli_to_path,
            daemon::remove_cli_from_path,
            daemon::open_login_items,
            autostart::get_autostart,
            autostart::set_autostart_daemon,
            autostart::set_autostart_gui,
            autostart::set_gui_minimized,
            autostart::get_app_lifecycle,
            autostart::set_start_daemon_with_app,
            autostart::set_stop_daemon_on_quit,
            autostart::set_gui_maximized,
            autostart::get_tray_icon_variant,
            autostart::set_tray_icon_variant,
            autostart::get_title_bar_style,
            autostart::set_title_bar_style,
            autostart::setup_state,
            autostart::mark_onboarded,
            autostart::daemon_version_conflict,
            autostart::daemon_self_repair_busy,
            logging::gui_log,
            logging::get_gui_logs,
            logging::get_diagnostics,
        ])
        .setup(setup_app)
        // Cmd+W and Cmd+M on a borderless/transparent window: AppKit's
        // performClose: / performMiniaturize: no-op (no closable/miniaturizable
        // style mask), so the custom menu items route here and call the Tauri
        // APIs directly. close() hits the CloseRequested handler below; minimize()
        // works the same as the titlebar control.
        .on_menu_event(|app, event| {
            let id = event.id.as_ref();
            if id != "close-window" && id != "minimize-window" {
                return;
            }
            if let Some(win) = focused_webview_window(app) {
                match id {
                    "close-window" => {
                        let _ = win.close();
                    }
                    "minimize-window" if win.label() != tray_panel::PANEL_LABEL => {
                        let _ = win.minimize();
                    }
                    _ => {}
                }
            }
        })
        // Close-to-tray: hide instead of quitting; the tray's Quit item exits. The
        // tray panel also hides when it loses focus.
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                if window.label() == tray_panel::PANEL_LABEL {
                    tray_panel::dismiss(window.app_handle());
                } else {
                    let _ = window.hide();
                    if window.label() == "main" {
                        set_dock_visible(window.app_handle(), false);
                    }
                }
                api.prevent_close();
            }
            WindowEvent::Focused(false) if window.label() == tray_panel::PANEL_LABEL => {
                tray_panel::hide_on_blur(window);
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .unwrap_or_else(|e| {
            eprintln!("yerd-gui: fatal error while running: {e}");
            std::process::exit(1);
        })
        .run(|_app, event| {
            if let tauri::RunEvent::Exit = event {
                daemon::stop_on_exit();
            }
        });
}

/// One-time app setup, pulled out of `main`'s builder chain: window icon, the
/// Linux zoom-disable workaround, the tray, and initial window visibility.
fn setup_app(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "macos")]
    app.handle().plugin(tauri_nspanel::init())?;
    set_main_window_icon(app);
    #[cfg(target_os = "linux")]
    disable_webview_zoom(app);
    language::seed(app.handle());
    language::apply_window_titles(app.handle(), language::get());
    #[cfg(target_os = "macos")]
    app.set_menu(build_app_menu(app.handle(), language::get())?)?;
    tray::build_tray(app.handle())?;
    tray::spawn_tray_poller(app.handle().clone());
    tray::spawn_launch_update_check(app.handle().clone());
    show_initial_window(app);
    #[cfg(target_os = "macos")]
    {
        let app_handle = app.handle().clone();
        std::thread::spawn(move || {
            use std::sync::atomic::Ordering;
            use tauri::Emitter;

            autostart::migrate_gui_login_if_needed();
            autostart::DAEMON_SELF_REPAIR_BUSY.store(true, Ordering::SeqCst);
            let _ = app_handle.emit("daemon-self-repair", true);
            autostart::ensure_daemon_registration_retrying();
            autostart::DAEMON_SELF_REPAIR_BUSY.store(false, Ordering::SeqCst);
            let _ = app_handle.emit("daemon-self-repair", false);
        });
    }
    Ok(())
}

/// Build the macOS application menu.
///
/// Mirrors Tauri's default macOS menu but replaces the predefined Close with a
/// custom `close-window` item (Cmd+W). The predefined Close fires AppKit's
/// `performClose:`, which our borderless transparent windows ignore (no closable
/// style mask), so Cmd+W routes through `window.close()` in `on_menu_event`
/// instead, giving the same close-to-tray gesture as the titlebar button. Every
/// label is rendered in `lang`; `language::observe` rebuilds the menu when it
/// changes.
#[cfg(target_os = "macos")]
fn build_app_menu(
    app: &tauri::AppHandle,
    lang: yerd_core::Language,
) -> tauri::Result<Menu<tauri::Wry>> {
    use yerd_i18n::tr;
    let pkg = app.package_info();
    let config = app.config();
    let about = AboutMetadata {
        name: Some(pkg.name.clone()),
        version: Some(pkg.version.to_string()),
        copyright: config.bundle.copyright.clone(),
        authors: config.bundle.publisher.clone().map(|p| vec![p]),
        ..Default::default()
    };

    // Custom Cmd+W / Cmd+M items (handled in on_menu_event): the predefined
    // Close/Minimize no-op on our borderless windows, so these route to the Tauri
    // close()/minimize() APIs instead.
    let close = MenuItem::with_id(
        app,
        "close-window",
        tr!(lang, "desktop-menu-close"),
        true,
        Some("CmdOrCtrl+W"),
    )?;
    let minimize = MenuItem::with_id(
        app,
        "minimize-window",
        tr!(lang, "desktop-menu-minimize"),
        true,
        Some("CmdOrCtrl+M"),
    )?;
    let app_name = pkg.name.clone();

    let app_menu = Submenu::with_items(
        app,
        pkg.name.clone(),
        true,
        &[
            &PredefinedMenuItem::about(
                app,
                Some(&tr!(lang, "desktop-menu-about", app = app_name.as_str())),
                Some(about),
            )?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, Some(&tr!(lang, "desktop-menu-services")))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(
                app,
                Some(&tr!(lang, "desktop-menu-hide", app = app_name.as_str())),
            )?,
            &PredefinedMenuItem::hide_others(app, Some(&tr!(lang, "desktop-menu-hide-others")))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(
                app,
                Some(&tr!(lang, "desktop-menu-quit", app = app_name.as_str())),
            )?,
        ],
    )?;
    let file_menu = Submenu::with_items(app, tr!(lang, "desktop-menu-file"), true, &[&close])?;
    let edit_menu = Submenu::with_items(
        app,
        tr!(lang, "desktop-menu-edit"),
        true,
        &[
            &PredefinedMenuItem::undo(app, Some(&tr!(lang, "desktop-menu-undo")))?,
            &PredefinedMenuItem::redo(app, Some(&tr!(lang, "desktop-menu-redo")))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, Some(&tr!(lang, "desktop-menu-cut")))?,
            &PredefinedMenuItem::copy(app, Some(&tr!(lang, "desktop-menu-copy")))?,
            &PredefinedMenuItem::paste(app, Some(&tr!(lang, "desktop-menu-paste")))?,
            &PredefinedMenuItem::select_all(app, Some(&tr!(lang, "desktop-menu-select-all")))?,
        ],
    )?;
    let view_menu = Submenu::with_items(
        app,
        tr!(lang, "desktop-menu-view"),
        true,
        &[&PredefinedMenuItem::fullscreen(
            app,
            Some(&tr!(lang, "desktop-menu-fullscreen")),
        )?],
    )?;
    let window_menu = Submenu::with_items(
        app,
        tr!(lang, "desktop-menu-window"),
        true,
        &[
            &minimize,
            &PredefinedMenuItem::maximize(app, Some(&tr!(lang, "desktop-menu-zoom")))?,
            &PredefinedMenuItem::separator(app)?,
            &close,
        ],
    )?;

    Menu::with_items(
        app,
        &[&app_menu, &file_menu, &edit_menu, &view_menu, &window_menu],
    )
}

/// Explicitly set the window icon so the Linux taskbar shows the Yerd mark in
/// dev (no installed .desktop to source it from).
fn set_main_window_icon(app: &tauri::App) {
    if let (Some(win), Some(icon)) = (
        app.get_webview_window("main"),
        app.default_window_icon().cloned(),
    ) {
        let _ = win.set_icon(icon);
    }
}

/// Disable webview zoom on Linux. WebKitGTK handles both gestures below the DOM,
/// so the frontend JS guards can't catch them:
///   - Ctrl+wheel / Ctrl+± change the `zoom-level` property → clamp it.
///   - touchpad pinch is a GtkGestureZoom WebKit installs on its view, which
///     ignores `zoom-level` entirely → remove its handlers.
///
/// (Documented wry workaround, GTK3-only - which is our stack.)
#[cfg(target_os = "linux")]
fn disable_webview_zoom(app: &tauri::App) {
    let Some(win) = app.get_webview_window("main") else {
        return;
    };
    let _ = win.with_webview(|pw| {
        use glib::prelude::ObjectExt;
        use webkit2gtk::WebViewExt;
        let wv = pw.inner();

        wv.set_zoom_level(1.0);
        wv.connect_zoom_level_notify(|wv| {
            if (wv.zoom_level() - 1.0).abs() > f64::EPSILON {
                wv.set_zoom_level(1.0);
            }
        });

        // SAFETY: `wk-view-zoom-gesture` is WebKitWebViewBase's internal
        // GtkGestureZoom, stored via `g_object_set_data`. We only destroy its
        // signal handlers so "scale-changed" no longer zooms - we do NOT free the
        // data (which segfaults when JS later prevents events), leaving the object
        // owned by WebKit.
        unsafe {
            if let Some(gesture) = wv.data::<glib::Object>("wk-view-zoom-gesture") {
                glib::gobject_ffi::g_signal_handlers_destroy(gesture.as_ptr().cast());
            }
        }
    });
}

/// Decide the initial window visibility. On macOS this is **deferred one
/// main-runloop turn** (see [`show_initial_window`]) because the login-launch
/// probe is only authoritative once `applicationDidFinishLaunching` has fully
/// dispatched; elsewhere it runs inline.
///
/// Show the main window - unless this is a login/autostart launch AND the user
/// chose "start minimized", in which case it stays in the tray (Dock hidden).
/// The window is born hidden (`"visible": false` in tauri.conf, to avoid an
/// undecorated flash); a manual open and a non-minimized autostart both show.
fn decide_initial_window(app: &tauri::AppHandle) {
    let Some(win) = app.get_webview_window("main") else {
        return;
    };
    fit_main_window_to_display(&win);
    #[cfg(not(target_os = "macos"))]
    restore_main_window_state(&win);
    let autostarted = std::env::args().any(|a| a == AUTOSTART_ARG);
    #[cfg(target_os = "macos")]
    let autostarted = autostarted || launch_probe::is_login_launch();
    if autostarted && autostart::gui_minimized() {
        set_dock_visible(app, false);
    } else {
        let _ = win.show();
        let _ = win.set_focus();
    }
}

/// Shrink the main window to fit the display's work area when the configured
/// launch size (`tauri.conf.json`) is larger, so it never opens partly off
/// screen. Works from the configured logical size rather than `outer_size()`,
/// which is unreliable for a hidden, never-realized window (tao on Linux seeds
/// it with the window position). The fitted window keeps a small margin inside
/// the work area so macOS never treats it as already zoomed.
#[allow(clippy::cast_possible_truncation)]
fn fit_main_window_to_display(win: &tauri::WebviewWindow) {
    let Some(configured) = win
        .config()
        .app
        .windows
        .iter()
        .find(|cfg| cfg.label == win.label())
        .map(|cfg| (cfg.width, cfg.height))
    else {
        return;
    };
    let monitor = match win.current_monitor() {
        Ok(Some(m)) => m,
        _ => match win.primary_monitor() {
            Ok(Some(m)) => m,
            _ => return,
        },
    };
    let scale = monitor.scale_factor();
    if scale <= 0.0 {
        return;
    }
    let work = monitor.work_area();
    let area = (
        f64::from(work.size.width) / scale,
        f64::from(work.size.height) / scale,
    );
    if !window_fit::needs_fit(configured, area) {
        return;
    }
    let size = window_fit::fit_size(configured, area);
    let origin = (
        f64::from(work.position.x) / scale,
        f64::from(work.position.y) / scale,
    );
    let (x, y) = window_fit::centered_origin(size, origin, area);
    let _ = win.set_size(tauri::LogicalSize::new(size.0, size.1));
    let _ = win.set_position(tauri::PhysicalPosition::new(
        (x * scale).round() as i32,
        (y * scale).round() as i32,
    ));
}

/// Apply the persisted native state before revealing the main window. The
/// window starts hidden, so restoring maximized here avoids showing a normal
/// sized frame first. A false value needs no action because a new Tauri window
/// starts restored; an already-created window is also left unchanged when its
/// persisted state is restored.
#[cfg(not(target_os = "macos"))]
fn restore_main_window_state(win: &tauri::WebviewWindow) {
    if autostart::gui_maximized() {
        let _ = win.maximize();
    }
}

/// Schedule the initial-window decision. On macOS it must wait until the
/// `applicationDidFinishLaunching` notification has fully dispatched (so the
/// launch probe is set), so it's posted to the main queue via GCD - which always
/// drains on a *later* runloop turn. (Tauri's `run_on_main_thread` runs inline
/// when already on the main thread, which `setup` is, so it would NOT defer.)
fn show_initial_window(app: &tauri::App) {
    let handle = app.handle().clone();
    #[cfg(target_os = "macos")]
    dispatch2::DispatchQueue::main().exec_async(move || decide_initial_window(&handle));
    #[cfg(not(target_os = "macos"))]
    decide_initial_window(&handle);
}

/// The currently focused managed webview window, if any. `AppHandle::get_focused_window`
/// is behind Tauri's unstable feature, so this scans the managed windows instead.
fn focused_webview_window(app: &tauri::AppHandle) -> Option<tauri::WebviewWindow> {
    app.webview_windows()
        .into_values()
        .find(|w| w.is_focused().unwrap_or(false))
}

/// Reveal and focus the main window (from the tray or a window-control handler),
/// restoring the dock icon. On macOS it first moves to the active Space.
pub(crate) fn show_main(app: &tauri::AppHandle) {
    unhide_app(app);
    set_dock_visible(app, true);
    if let Some(win) = app.get_webview_window("main") {
        // Must run before show()/set_focus() so the window lands on the active
        // Space rather than the one it was last shown on.
        #[cfg(target_os = "macos")]
        move_window_to_active_space(&win);
        #[cfg(not(target_os = "macos"))]
        restore_main_window_state(&win);
        let _ = win.show();
        let _ = win.set_focus();
    }
}

/// macOS: show the main window on the currently active Space instead of pulling
/// the user back to the Space it was last on.
///
/// An NSWindow is bound to one Space, so show() switches Spaces to it. Adding
/// MoveToActiveSpace to its collection behaviour brings it to the active Space on
/// activation. Set on every show (cheap, idempotent) so it survives behaviour
/// resets and applies to windows created before this ran.
#[cfg(target_os = "macos")]
fn move_window_to_active_space(win: &tauri::WebviewWindow) {
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

    let Ok(ptr) = win.ns_window() else {
        return;
    };
    if ptr.is_null() {
        return;
    }
    // SAFETY: ns_window() returns the window's live NSWindow pointer, and the only
    // show_main callers (tray/window-event handlers) run on the main thread, where
    // AppKit window mutation must happen.
    let ns_window: &NSWindow = unsafe { &*ptr.cast::<NSWindow>() };
    let behavior = ns_window.collectionBehavior() | NSWindowCollectionBehavior::MoveToActiveSpace;
    ns_window.setCollectionBehavior(behavior);
}

/// Unhide the app (`NSApp unhide`) before revealing a window, in case the user
/// hid Yerd (Cmd+H): tao's `set_focus` only activates a window that is already
/// visible, which a window of a hidden app is not. A no-op when the app isn't
/// hidden, and on other platforms.
pub(crate) fn unhide_app(app: &tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    {
        let _ = app.show();
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

/// Reveal an auxiliary window (mails/dumps): if it's already open just focus it,
/// otherwise center it on the monitor under the cursor (the user's active screen)
/// before showing. `cfg_w`/`cfg_h` are the window's configured *logical* size - a
/// hidden/never-presented window's `outer_size()` is unreliable, so the caller
/// passes the size it built the window with.
///
/// Must run on the main thread (it calls `move_window_to_active_space`, which does
/// AppKit mutation): only call from synchronous commands / menu-event handlers.
pub(crate) fn reveal_aux_window(win: &tauri::WebviewWindow, cfg_w: f64, cfg_h: f64) {
    unhide_app(win.app_handle());
    if win.is_visible().unwrap_or(false) {
        let _ = win.set_focus();
        return;
    }
    position_on_cursor_monitor(win, cfg_w, cfg_h);
    #[cfg(target_os = "macos")]
    move_window_to_active_space(win);
    let _ = win.show();
    let _ = win.set_focus();
}

/// Center `win` on the monitor containing the cursor. Monitor geometry is in
/// physical pixels but the configured size is logical, so scale by the monitor's
/// factor before centering. Best-effort: a failed cursor/monitor query or a
/// platform that rejects `set_position` (e.g. Wayland) just leaves the OS default.
#[allow(clippy::cast_possible_truncation)]
fn position_on_cursor_monitor(win: &tauri::WebviewWindow, cfg_w: f64, cfg_h: f64) {
    let Ok(cursor) = win.cursor_position() else {
        return;
    };
    let monitor = match win.monitor_from_point(cursor.x, cursor.y) {
        Ok(Some(m)) => m,
        _ => match win.primary_monitor() {
            Ok(Some(m)) => m,
            _ => return,
        },
    };
    let scale = monitor.scale_factor();
    let pos = monitor.position();
    let size = monitor.size();
    let x = pos.x + ((f64::from(size.width) - cfg_w * scale) / 2.0) as i32;
    let y = pos.y + ((f64::from(size.height) - cfg_h * scale) / 2.0) as i32;
    let _ = win.set_position(tauri::PhysicalPosition::new(x, y));
}

/// Show (or lazily create) the auxiliary "dumps" window - the live Laravel
/// telemetry viewer. Reuses the statically-declared window when it already
/// exists; rebuilds it only if a prior close destroyed it.
pub(crate) fn show_dumps(app: &tauri::AppHandle) -> tauri::Result<()> {
    if let Some(win) = app.get_webview_window("dumps") {
        reveal_aux_window(&win, 900.0, 640.0);
        return Ok(());
    }
    let win = tauri::WebviewWindowBuilder::new(
        app,
        "dumps",
        tauri::WebviewUrl::App("index.html#/dumps-window".into()),
    )
    .title(language::dumps_title(language::get()))
    .inner_size(900.0, 640.0)
    .min_inner_size(640.0, 420.0)
    .decorations(false)
    .transparent(true)
    .visible(false)
    .build()?;
    reveal_aux_window(&win, 900.0, 640.0);
    Ok(())
}

/// Open the dumps window from the frontend ("Show Dumps" button). Returns the
/// crate's `GuiError` so the frontend sees the same typed `{ code, message }`
/// failure shape as every other command.
#[tauri::command]
fn show_dumps_window(app: tauri::AppHandle) -> Result<(), crate::error::GuiError> {
    show_dumps(&app)
        .map_err(|e| crate::error::GuiError::internal(format!("failed to show dumps window: {e}")))
}

/// Toggle the calling window between zoomed and restored, without the frame
/// animation tao applies to a decorationless window (see `mac_zoom`). Registered
/// on every platform so the handler list stays platform-independent; the
/// frontend only calls it on macOS, where it is the titlebar's zoom path.
#[tauri::command]
fn toggle_window_zoom(window: tauri::WebviewWindow) {
    #[cfg(target_os = "macos")]
    mac_zoom::toggle(&window);
    #[cfg(not(target_os = "macos"))]
    let _ = window;
}

/// Show or hide the app's Dock presence by flipping the macOS activation policy:
/// `Regular` = normal app (Dock icon), `Accessory` = menu-bar-only (no Dock
/// icon, doesn't show as active). Used so closing the window to the tray drops
/// it from the Dock; reopening from the tray brings it back. No-op off macOS.
#[cfg(target_os = "macos")]
fn set_dock_visible(app: &tauri::AppHandle, visible: bool) {
    let policy = if visible {
        tauri::ActivationPolicy::Regular
    } else {
        tauri::ActivationPolicy::Accessory
    };
    let _ = app.set_activation_policy(policy);
    restore_dock_icon();
}

/// Re-apply the embedded Yerd icon to the Dock tile. macOS re-reads the app icon
/// whenever the activation policy changes; in a **dev** run there is no `.app`
/// bundle to source it from, so the tile shows the generic executable icon (Tauri
/// only sets the icon once, at startup, in dev). Release builds carry the bundle
/// icon, so this is gated to debug builds to avoid overriding the
/// higher-resolution bundled `.icns`.
// `lockFocus`/`unlockFocus` are deprecated (resolution-independent drawing) but
// are the simplest way to composite into an `NSImage` without pulling in a
// block-based dependency; they still work on current macOS and this is dev-only.
#[cfg(all(target_os = "macos", debug_assertions))]
#[allow(deprecated)]
fn restore_dock_icon() {
    use objc2::{AllocAnyThread as _, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSCompositingOperation, NSImage};
    use objc2_foundation::{NSData, NSPoint, NSRect, NSSize};

    const APP_ICON_PNG: &[u8] = include_bytes!("../icons/icon.png");
    const TILE: f64 = 512.0;
    const MARGIN: f64 = TILE * 0.1;
    const INNER: f64 = TILE - 2.0 * MARGIN;

    // SAFETY: `set_dock_visible` is only called from the main event-loop thread
    // (tray/window-event handlers and `setup`), so a main-thread marker is valid.
    let mtm = unsafe { MainThreadMarker::new_unchecked() };
    let nsapp = NSApplication::sharedApplication(mtm);

    let data = NSData::with_bytes(APP_ICON_PNG);
    let Some(src) = NSImage::initWithData(NSImage::alloc(), &data) else {
        return;
    };

    let canvas = NSImage::initWithSize(NSImage::alloc(), NSSize::new(TILE, TILE));
    canvas.lockFocus();
    src.drawInRect_fromRect_operation_fraction(
        NSRect::new(NSPoint::new(MARGIN, MARGIN), NSSize::new(INNER, INNER)),
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(0.0, 0.0)),
        NSCompositingOperation::SourceOver,
        1.0,
    );
    canvas.unlockFocus();

    // SAFETY: standard AppKit setter; `canvas` is a valid NSImage we just built.
    unsafe { nsapp.setApplicationIconImage(Some(&canvas)) };
}

#[cfg(all(target_os = "macos", not(debug_assertions)))]
fn restore_dock_icon() {}

#[cfg(not(target_os = "macos"))]
fn set_dock_visible(_app: &tauri::AppHandle, _visible: bool) {}
