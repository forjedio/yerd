//! Preferred external applications (editor and terminal), host side.
//!
//! The daemon stores the preferences (`[external_apps]` in `yerd.toml`). This
//! module detects what is installed, maps the stored choices to views that
//! carry only ids and labels, and opens a site or folder through the shared
//! [`open_with_preference`] chain the CLI uses too. Custom app paths and
//! desktop ids never reach the webview.
//!
//! It also runs the one-time import of the editor preferences that
//! `gui-settings.json` held before they moved to the daemon.

use std::collections::BTreeMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Serialize;
use yerd_core::{AppChoice, AppKind, ExternalAppPrefs};
use yerd_ipc::{Request, Response, SiteEntry};
use yerd_platform::pure::external_app::{display_name_for, spec_for, still_present};
use yerd_platform::{
    available_apps, open_with_preference, AppLauncher, AppRef, DesktopApp, DetectedApp,
    LaunchOutcome, PlatformError, SystemOpener, TerminalLauncher,
};

use crate::autostart::{legacy_editor_prefs_at, mark_external_apps_imported_at};
use crate::commands::{finish, validated_project_directory};
use crate::error::GuiError;
use crate::ipc::{exchange, exchange_timeout};
use crate::tray::PROBE_TIMEOUT;

/// The webview's value for the system default choice.
const SYSTEM: &str = "system";

/// One detected app offered by a selector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppOption {
    /// Catalogue id.
    pub id: String,
    /// User-facing name.
    pub label: String,
}

/// The detected apps of both kinds, best first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppsView {
    /// Detected editors.
    pub editors: Vec<AppOption>,
    /// Detected terminals.
    pub terminals: Vec<AppOption>,
}

/// Which kind of choice a stored slot holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PrefKind {
    /// The system default.
    System,
    /// A catalogue app.
    Known,
    /// An app the user picked outside the catalogue.
    Custom,
}

/// One stored preference slot as the webview sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PrefView {
    /// What the slot holds.
    pub kind: PrefKind,
    /// The catalogue id, for known apps only.
    pub id: Option<String>,
    /// User-facing name; empty for the system default.
    pub label: String,
    /// Whether the app can be launched on this host.
    pub installed: bool,
}

/// Every stored preference slot as the webview sees it. `None` is unset.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PrefsView {
    /// Global editor.
    pub editor: Option<PrefView>,
    /// Global terminal.
    pub terminal: Option<PrefView>,
    /// Per-site editor overrides keyed by site name.
    pub site_editors: BTreeMap<String, PrefView>,
}

/// What an open action launched.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct LaunchOutcomeView {
    /// The app launched, or `None` for the system default.
    pub app: Option<String>,
    /// A stored choice that was skipped because it is not installed.
    pub missing: Option<String>,
}

impl From<LaunchOutcome> for LaunchOutcomeView {
    fn from(outcome: LaunchOutcome) -> Self {
        Self {
            app: outcome.app,
            missing: outcome.missing,
        }
    }
}

/// An application entry the Linux picker offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DesktopAppView {
    /// Desktop-file id.
    pub id: String,
    /// The entry's name.
    pub name: String,
}

/// One host detection of both kinds.
#[derive(Debug, Clone, Default)]
struct DetectedLists {
    editors: Vec<DetectedApp>,
    terminals: Vec<DetectedApp>,
}

impl DetectedLists {
    fn of(&self, kind: AppKind) -> &[DetectedApp] {
        match kind {
            AppKind::Editor => &self.editors,
            AppKind::Terminal => &self.terminals,
        }
    }

    /// Drop the apps whose launch path is gone since the scan.
    fn present(self, exists: impl Fn(&Path) -> bool) -> Self {
        Self {
            editors: keep_present(self.editors, &exists),
            terminals: keep_present(self.terminals, &exists),
        }
    }
}

fn keep_present(apps: Vec<DetectedApp>, exists: impl Fn(&Path) -> bool) -> Vec<DetectedApp> {
    apps.into_iter()
        .filter(|app| still_present(app, &exists))
        .collect()
}

/// The most recent host detection with the sequence number of the scan that
/// produced it, so a launch never re-scans and launch paths stay host-side.
static DETECTED: Mutex<Option<(u64, DetectedLists)>> = Mutex::new(None);

/// The start sequence of the next scan. A scan that finishes after a newer one
/// has been stored must not replace it.
static SCAN_SEQ: AtomicU64 = AtomicU64::new(0);

/// A poisoned cache still holds a usable detection, so recover rather than
/// propagate: this is a memo, not a correctness boundary.
fn detected_guard() -> MutexGuard<'static, Option<(u64, DetectedLists)>> {
    DETECTED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Store `lists` from the scan started as `seq` unless a newer scan is already
/// stored, and return the lists the cache now holds.
fn publish(
    cache: &mut Option<(u64, DetectedLists)>,
    seq: u64,
    lists: DetectedLists,
) -> DetectedLists {
    match cache {
        Some((stored, newer)) if *stored > seq => newer.clone(),
        _ => {
            *cache = Some((seq, lists.clone()));
            lists
        }
    }
}

/// Detect both kinds off the async runtime and refresh the cache.
async fn detect() -> Result<DetectedLists, GuiError> {
    let seq = SCAN_SEQ.fetch_add(1, Ordering::SeqCst);
    let lists = tokio::task::spawn_blocking(|| {
        let launcher = yerd_platform::ActiveAppLauncher::new();
        DetectedLists {
            editors: launcher.detect(AppKind::Editor),
            terminals: launcher.detect(AppKind::Terminal),
        }
    })
    .await
    .map_err(|error| GuiError::internal(format!("detecting applications failed: {error}")))?;
    Ok(publish(&mut detected_guard(), seq, lists))
}

async fn cached_or_detected() -> Result<DetectedLists, GuiError> {
    let cached = detected_guard().as_ref().map(|(_, lists)| lists.clone());
    match cached {
        Some(lists) => Ok(lists),
        None => detect().await,
    }
}

fn options(apps: &[DetectedApp]) -> Vec<AppOption> {
    apps.iter()
        .map(|app| AppOption {
            id: app.id.as_str().to_owned(),
            label: app.display_name.clone(),
        })
        .collect()
}

/// The editors and terminals detected on this host, best first. Detects once
/// per session; `rescan` forces a fresh scan (the Settings "Rescan" button).
#[tauri::command]
pub async fn get_external_apps(rescan: bool) -> Result<AppsView, GuiError> {
    let lists = if rescan {
        detect().await?
    } else {
        cached_or_detected().await?
    };
    Ok(AppsView {
        editors: options(&lists.editors),
        terminals: options(&lists.terminals),
    })
}

fn pref_view(
    launcher: &impl AppLauncher,
    kind: AppKind,
    choice: &AppChoice,
    detected: &[DetectedApp],
) -> PrefView {
    match choice {
        AppChoice::System => PrefView {
            kind: PrefKind::System,
            id: None,
            label: String::new(),
            installed: true,
        },
        AppChoice::Known { id } => PrefView {
            kind: PrefKind::Known,
            id: Some(id.clone()),
            label: display_name_for(id),
            installed: detected.iter().any(|app| {
                app.kind == kind && matches!(app.id, AppRef::Known(found) if found == id)
            }),
        },
        AppChoice::Custom { target, name } => PrefView {
            kind: PrefKind::Custom,
            id: None,
            label: name.clone(),
            installed: launcher.custom(kind, target, name).is_some(),
        },
    }
}

fn prefs_view(
    launcher: &impl AppLauncher,
    prefs: &ExternalAppPrefs,
    detected: &DetectedLists,
) -> PrefsView {
    let editors = detected.of(AppKind::Editor);
    let view =
        |kind: AppKind, choice: &AppChoice| pref_view(launcher, kind, choice, detected.of(kind));
    PrefsView {
        editor: prefs
            .editor
            .as_ref()
            .map(|choice| view(AppKind::Editor, choice)),
        terminal: prefs
            .terminal
            .as_ref()
            .map(|choice| view(AppKind::Terminal, choice)),
        site_editors: prefs
            .site_editors
            .iter()
            .map(|(site, choice)| {
                (
                    site.clone(),
                    pref_view(launcher, AppKind::Editor, choice, editors),
                )
            })
            .collect(),
    }
}

fn prefs_from(response: Response) -> Result<ExternalAppPrefs, GuiError> {
    match response {
        Response::ExternalApps { prefs } => Ok(*prefs),
        _ => Err(GuiError::internal(
            "unexpected daemon reply for the external app preferences",
        )),
    }
}

async fn fetch_prefs() -> Result<ExternalAppPrefs, GuiError> {
    prefs_from(finish(
        exchange_timeout(&Request::GetExternalApps, PROBE_TIMEOUT).await?,
    )?)
}

/// The stored editor and terminal preferences with whether each is installed
/// here. Runs the one-time import of the legacy editor preferences first.
#[tauri::command]
pub async fn get_external_app_prefs() -> Result<PrefsView, GuiError> {
    log_import(ensure_imported().await);
    let prefs = fetch_prefs().await?;
    let detected = cached_or_detected().await?.present(Path::exists);
    tokio::task::spawn_blocking(move || {
        prefs_view(&yerd_platform::ActiveAppLauncher::new(), &prefs, &detected)
    })
    .await
    .map_err(|error| GuiError::internal(format!("reading the app preferences failed: {error}")))
}

/// Send one `SetExternalApp` while holding `lock`, the import lock, so a
/// user's write can't land between the legacy import's read and its writes
/// and then be overwritten by them. The reply is bounded by `timeout` so a
/// stalled daemon can't hold the lock and block every later write.
async fn store_with<F, Fut>(
    lock: &tokio::sync::Mutex<()>,
    exchange: F,
    request: Request,
    timeout: Duration,
) -> Result<ExternalAppPrefs, GuiError>
where
    F: Fn(Request) -> Fut,
    Fut: Future<Output = Result<Response, GuiError>>,
{
    let _guard = lock.lock().await;
    prefs_from(bounded(&exchange, request, timeout).await?)
}

async fn store(
    kind: AppKind,
    site: Option<String>,
    choice: Option<AppChoice>,
) -> Result<ExternalAppPrefs, GuiError> {
    store_with(
        &IMPORT_LOCK,
        |request| async move { exchange(&request).await },
        Request::SetExternalApp { kind, site, choice },
        STORE_TIMEOUT,
    )
    .await
}

/// Map a webview value to a stored choice: `None` clears the slot, `"system"`
/// is the system default, and anything else must be a catalogue id of `kind`.
fn choice_from_value(kind: AppKind, value: Option<&str>) -> Result<Option<AppChoice>, GuiError> {
    match value {
        None => Ok(None),
        Some(SYSTEM) => Ok(Some(AppChoice::System)),
        Some(id) => match spec_for(id) {
            Some(spec) if spec.kind == kind => Ok(Some(AppChoice::Known { id: id.to_owned() })),
            _ => Err(GuiError::internal(format!(
                "unknown {} app: {id}",
                kind.as_str()
            ))),
        },
    }
}

/// Store the global editor or terminal, or with `site` a site's editor
/// override. `value` is `None` (auto, or the global choice for a site),
/// `"system"`, or a catalogue id. Custom apps are stored by
/// [`choose_app_bundle`] and [`set_desktop_app`] instead.
#[tauri::command]
pub async fn set_external_app(
    kind: AppKind,
    site: Option<String>,
    value: Option<String>,
) -> Result<(), GuiError> {
    let choice = choice_from_value(kind, value.as_deref())?;
    store(kind, site, choice).await.map(|_| ())
}

/// A custom choice for a picked `.app` bundle path, named after the bundle.
fn bundle_choice(path: &Path) -> Option<AppChoice> {
    let is_app = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("app"));
    if !is_app || !path.is_absolute() {
        return None;
    }
    let choice = AppChoice::Custom {
        target: path.to_str()?.to_owned(),
        name: path.file_stem()?.to_str()?.to_owned(),
    };
    choice.validate().ok().map(|()| choice)
}

#[cfg(target_os = "macos")]
async fn pick_bundle(app: tauri::AppHandle) -> Result<Option<PathBuf>, GuiError> {
    use tauri_plugin_dialog::DialogExt;
    let picked = tokio::task::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_directory("/Applications")
            .add_filter("Applications", &["app"])
            .blocking_pick_file()
    })
    .await
    .map_err(|error| GuiError::internal(format!("the app picker failed: {error}")))?;
    picked
        .map(|file| {
            file.into_path()
                .map_err(|error| GuiError::internal(format!("unusable app path: {error}")))
        })
        .transpose()
}

#[cfg(not(target_os = "macos"))]
async fn pick_bundle(_app: tauri::AppHandle) -> Result<Option<PathBuf>, GuiError> {
    Err(GuiError::internal(
        "choosing an application bundle is only supported on macOS",
    ))
}

/// macOS: let the user pick any `.app` bundle and store it as the editor or
/// terminal (or, with `site`, a site's editor). `None` when cancelled.
#[tauri::command]
pub async fn choose_app_bundle(
    app: tauri::AppHandle,
    kind: AppKind,
    site: Option<String>,
) -> Result<Option<PrefView>, GuiError> {
    let Some(path) = pick_bundle(app).await? else {
        return Ok(None);
    };
    let choice = bundle_choice(&path)
        .filter(|_| path.is_dir())
        .ok_or_else(|| {
            GuiError::internal(format!("not an application bundle: {}", path.display()))
        })?;
    let label = match &choice {
        AppChoice::Custom { name, .. } => name.clone(),
        AppChoice::System | AppChoice::Known { .. } => String::new(),
    };
    store(kind, site, Some(choice)).await?;
    Ok(Some(PrefView {
        kind: PrefKind::Custom,
        id: None,
        label,
        installed: true,
    }))
}

async fn desktop_listing() -> Result<Vec<DesktopApp>, GuiError> {
    tokio::task::spawn_blocking(|| yerd_platform::ActiveAppLauncher::new().desktop_apps())
        .await
        .map_err(|error| GuiError::internal(format!("listing applications failed: {error}")))
}

/// Linux: the installed application entries the user can pick as a custom
/// editor or terminal. Empty on other hosts.
#[tauri::command]
pub async fn list_desktop_apps() -> Result<Vec<DesktopAppView>, GuiError> {
    Ok(desktop_listing()
        .await?
        .into_iter()
        .map(|app| DesktopAppView {
            id: app.id,
            name: app.name,
        })
        .collect())
}

/// The custom choice for `id`, only when the host currently lists it.
fn desktop_choice(listing: &[DesktopApp], id: &str) -> Option<AppChoice> {
    listing
        .iter()
        .find(|app| app.id == id)
        .map(|app| AppChoice::Custom {
            target: app.id.clone(),
            name: app.name.clone(),
        })
}

/// Linux: store a listed application entry as the editor or terminal (or, with
/// `site`, a site's editor). The id is re-checked against a fresh listing.
#[tauri::command]
pub async fn set_desktop_app(
    kind: AppKind,
    site: Option<String>,
    desktop_id: String,
) -> Result<(), GuiError> {
    let listing = desktop_listing().await?;
    let choice = desktop_choice(&listing, &desktop_id)
        .ok_or_else(|| GuiError::internal(format!("unknown application: {desktop_id}")))?;
    store(kind, site, Some(choice)).await.map(|_| ())
}

/// The document root the daemon holds for `name`.
fn resolve_site_root(sites: &[SiteEntry], name: &str) -> Option<PathBuf> {
    sites
        .iter()
        .find(|entry| entry.site.name() == name)
        .map(|entry| entry.site.document_root().to_path_buf())
}

/// Resolve the daemon-owned document root for a site the webview named. The
/// webview never supplies a directory, so an arbitrary host path can't be
/// handed to an editor.
async fn site_root_for_editor(site: &str) -> Result<PathBuf, GuiError> {
    let response = finish(exchange_timeout(&Request::ListSites, PROBE_TIMEOUT).await?)?;
    let Response::Sites { sites } = response else {
        return Err(GuiError::internal(
            "unexpected daemon reply while resolving the site folder",
        ));
    };
    resolve_site_root(&sites, site)
        .ok_or_else(|| GuiError::internal(format!("unknown site: {site}")))
}

/// Resolve `kind`'s preferences against the still-present detected apps and
/// open `dir`. `site` selects a per-site editor override.
#[allow(clippy::too_many_arguments)]
fn open_with(
    launcher: &impl AppLauncher,
    terminal: &impl TerminalLauncher,
    opener: &impl SystemOpener,
    kind: AppKind,
    prefs: &ExternalAppPrefs,
    site: Option<&str>,
    detected: Vec<DetectedApp>,
    dir: &Path,
    exists: impl Fn(&Path) -> bool,
) -> Result<LaunchOutcome, PlatformError> {
    let present = keep_present(detected, exists);
    let (site_override, global) = match kind {
        AppKind::Editor => (
            site.and_then(|name| prefs.site_editors.get(&name.to_lowercase())),
            prefs.editor.as_ref(),
        ),
        AppKind::Terminal => (None, prefs.terminal.as_ref()),
    };
    let available = available_apps(launcher, kind, present, [site_override, global]);
    open_with_preference(
        kind,
        launcher,
        terminal,
        opener,
        &available,
        site_override,
        global,
        dir,
    )
}

/// [`open_with`] on a blocking thread with the host's real launchers.
async fn open_on_host(
    kind: AppKind,
    prefs: ExternalAppPrefs,
    site: Option<String>,
    dir: PathBuf,
) -> Result<LaunchOutcomeView, GuiError> {
    let detected = cached_or_detected().await?.of(kind).to_vec();
    tokio::task::spawn_blocking(move || {
        open_with(
            &yerd_platform::ActiveAppLauncher::new(),
            &yerd_platform::ActiveTerminalLauncher::new(),
            &yerd_platform::ActiveSystemOpener::new(),
            kind,
            &prefs,
            site.as_deref(),
            detected,
            &dir,
            Path::exists,
        )
    })
    .await
    .map_err(|error| GuiError::internal(format!("opening the application failed: {error}")))?
    .map(LaunchOutcomeView::from)
    .map_err(|error| GuiError::internal(error.to_string()))
}

/// Open a site's folder in its preferred editor: the site override, then the
/// global editor, then the best detected editor, then the folder opener. The
/// outcome names a stored editor that was skipped as not installed.
#[tauri::command]
pub async fn open_site_in_editor(site: String) -> Result<LaunchOutcomeView, GuiError> {
    log_import(ensure_imported().await);
    let root = site_root_for_editor(&site).await?;
    let prefs = fetch_prefs().await.unwrap_or_default();
    open_on_host(AppKind::Editor, prefs, Some(site), root).await
}

/// Open a terminal at a project directory in the preferred terminal, or the
/// system default. The outcome names a stored terminal that was skipped as not
/// installed.
#[tauri::command]
pub async fn open_terminal(path: String) -> Result<LaunchOutcomeView, GuiError> {
    log_import(ensure_imported().await);
    let dir = validated_project_directory(path)?;
    let prefs = fetch_prefs().await.unwrap_or_default();
    open_on_host(AppKind::Terminal, prefs, None, dir).await
}

// ── one-time import of the legacy gui-settings.json editor preferences ────

/// Held across a whole import so a caller arriving mid-import waits for the
/// imported preferences instead of racing past them.
static IMPORT_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// How long a preference write may wait for the daemon while it holds
/// [`IMPORT_LOCK`]. Longer than [`PROBE_TIMEOUT`] because the daemon queues the
/// write behind any other config change, so a busy daemon is not mistaken for a
/// lost write; it only stops a wedged daemon from holding the lock forever.
const STORE_TIMEOUT: Duration = Duration::from_secs(30);

/// A legacy gui-settings value as a stored choice.
fn legacy_choice(value: &str) -> Option<AppChoice> {
    match value.trim() {
        "" => None,
        SYSTEM => Some(AppChoice::System),
        id => Some(AppChoice::Known { id: id.to_owned() }),
    }
}

/// The `SetExternalApp` requests that copy the legacy editor preferences into
/// the slots `current` still leaves unset, so a retry never overwrites a newer
/// choice. Site keys are lowercased like the daemon's.
fn import_requests(
    preferred: Option<&str>,
    overrides: &BTreeMap<String, String>,
    current: &ExternalAppPrefs,
) -> Vec<Request> {
    let mut requests = Vec::new();
    if current.editor.is_none() {
        if let Some(choice) = preferred.and_then(legacy_choice) {
            requests.push(Request::SetExternalApp {
                kind: AppKind::Editor,
                site: None,
                choice: Some(choice),
            });
        }
    }
    let mut sites = BTreeMap::new();
    for (site, value) in overrides {
        let key = site.trim().to_lowercase();
        if key.is_empty() || current.site_editors.contains_key(&key) {
            continue;
        }
        if let Some(choice) = legacy_choice(value) {
            sites.entry(key).or_insert(choice);
        }
    }
    requests.extend(
        sites
            .into_iter()
            .map(|(site, choice)| Request::SetExternalApp {
                kind: AppKind::Editor,
                site: Some(site),
                choice: Some(choice),
            }),
    );
    requests
}

async fn bounded<F, Fut>(
    exchange: &F,
    request: Request,
    timeout: Duration,
) -> Result<Response, GuiError>
where
    F: Fn(Request) -> Fut,
    Fut: Future<Output = Result<Response, GuiError>>,
{
    match tokio::time::timeout(timeout, exchange(request)).await {
        Ok(reply) => finish(reply?),
        Err(_) => Err(GuiError::unreachable(format!(
            "daemon did not respond within {}s",
            timeout.as_secs()
        ))),
    }
}

/// The import logic behind [`ensure_imported`], with the exchange, settings
/// path, timeout and lock injected for tests. The marker is set only after
/// every request succeeded; any failure leaves it for the next call.
async fn ensure_imported_with<F, Fut>(
    lock: &tokio::sync::Mutex<()>,
    exchange: F,
    path: &Path,
    timeout: Duration,
) -> Result<(), GuiError>
where
    F: Fn(Request) -> Fut,
    Fut: Future<Output = Result<Response, GuiError>>,
{
    if legacy_editor_prefs_at(path).imported {
        return Ok(());
    }
    let _guard = lock.lock().await;
    let legacy = legacy_editor_prefs_at(path);
    if legacy.imported {
        return Ok(());
    }
    let preferred = legacy.preferred.as_deref();
    if import_requests(preferred, &legacy.overrides, &ExternalAppPrefs::default()).is_empty() {
        return mark_external_apps_imported_at(path);
    }
    let current = prefs_from(bounded(&exchange, Request::GetExternalApps, timeout).await?)?;
    for request in import_requests(preferred, &legacy.overrides, &current) {
        prefs_from(bounded(&exchange, request, timeout).await?)?;
    }
    mark_external_apps_imported_at(path)
}

/// Copy the legacy `gui-settings.json` editor preferences into the daemon
/// once. A no-op after it has succeeded; the tray poller retries it each tick
/// until then.
pub(crate) async fn ensure_imported() -> Result<(), GuiError> {
    let path = crate::autostart::gui_settings_path()?;
    ensure_imported_with(
        &IMPORT_LOCK,
        |request| async move { exchange(&request).await },
        &path,
        PROBE_TIMEOUT,
    )
    .await
}

/// An import failure never fails the action that triggered it; it is retried
/// on the next call.
pub(crate) fn log_import(result: Result<(), GuiError>) {
    if let Err(error) = result {
        tracing::debug!("importing the legacy editor preferences failed: {error}");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    use std::sync::atomic::{AtomicUsize, Ordering};

    use yerd_core::PhpVersion;
    use yerd_platform::{FakeAppLauncher, FakeSystemOpener, FakeTerminalLauncher, LaunchTarget};

    fn known(id: &'static str) -> DetectedApp {
        DetectedApp::known(
            spec_for(id).unwrap(),
            LaunchTarget::Cli(PathBuf::from(format!("/usr/bin/{id}"))),
        )
    }

    fn known_choice(id: &str) -> AppChoice {
        AppChoice::Known { id: id.to_owned() }
    }

    fn nova() -> AppChoice {
        AppChoice::Custom {
            target: "/Applications/Nova.app".to_owned(),
            name: "Nova".to_owned(),
        }
    }

    fn set(site: Option<&str>, choice: AppChoice) -> Request {
        Request::SetExternalApp {
            kind: AppKind::Editor,
            site: site.map(str::to_owned),
            choice: Some(choice),
        }
    }

    fn site_entry(name: &str, root: &str) -> SiteEntry {
        SiteEntry {
            php_pinned: false,
            site: yerd_core::Site::linked(name, PathBuf::from(root), PhpVersion::new(8, 3))
                .expect("valid site"),
            is_wordpress: false,
            primary_domain: None,
            domains: Vec::new(),
            apex_shadowed_by: None,
            uses_front_controller: false,
            is_laravel: false,
            favourite: false,
            framework: None,
            added_at: None,
            lan_port: None,
            worktree: None,
        }
    }

    fn lists(editor: &'static str) -> DetectedLists {
        DetectedLists {
            editors: vec![known(editor)],
            terminals: vec![],
        }
    }

    #[test]
    fn an_older_scan_never_replaces_a_newer_one() {
        let mut cache = None;

        let newer = publish(&mut cache, 2, lists("zed"));
        let older = publish(&mut cache, 1, lists("cursor"));

        assert_eq!(newer.editors, vec![known("zed")]);
        assert_eq!(older.editors, vec![known("zed")]);
        assert_eq!(cache.map(|(seq, _)| seq), Some(2));

        let mut cache = Some((1, lists("cursor")));
        let latest = publish(&mut cache, 3, lists("zed"));
        assert_eq!(latest.editors, vec![known("zed")]);
        assert_eq!(cache.map(|(seq, _)| seq), Some(3));
    }

    #[tokio::test]
    async fn a_store_waits_for_a_running_import() {
        let lock = tokio::sync::Mutex::new(());
        let sent = AtomicUsize::new(0);
        let held = lock.lock().await;

        let store = store_with(
            &lock,
            |_| async {
                sent.fetch_add(1, Ordering::SeqCst);
                Ok(empty_prefs())
            },
            set(None, AppChoice::System),
            Duration::from_secs(5),
        );
        tokio::pin!(store);

        assert!(finished_soon(store.as_mut()).await.is_none());
        assert_eq!(sent.load(Ordering::SeqCst), 0);

        drop(held);
        store.await.unwrap();
        assert_eq!(sent.load(Ordering::SeqCst), 1);
    }

    async fn finished_soon<F: Future + Unpin>(future: F) -> Option<F::Output> {
        tokio::time::timeout(Duration::from_millis(20), future)
            .await
            .ok()
    }

    #[test]
    fn resolve_site_root_matches_by_name_only() {
        let sites = vec![
            site_entry("blog", "/srv/blog"),
            site_entry("shop", "/srv/shop"),
        ];
        assert_eq!(
            resolve_site_root(&sites, "shop"),
            Some(PathBuf::from("/srv/shop"))
        );
        assert_eq!(resolve_site_root(&sites, "missing"), None);
        assert_eq!(resolve_site_root(&[], "blog"), None);
    }

    #[test]
    fn import_requests_map_only_unset_slots() {
        let overrides: BTreeMap<String, String> = [
            ("Blog".to_owned(), "system".to_owned()),
            ("shop".to_owned(), "zed".to_owned()),
            (" ".to_owned(), "zed".to_owned()),
            ("docs".to_owned(), String::new()),
        ]
        .into_iter()
        .collect();
        let shop_set = ExternalAppPrefs {
            editor: Some(known_choice("cursor")),
            site_editors: [("shop".to_owned(), AppChoice::System)]
                .into_iter()
                .collect(),
            ..ExternalAppPrefs::default()
        };
        let none: BTreeMap<String, String> = BTreeMap::new();
        let cases = [
            (
                "nothing to import",
                None::<&str>,
                &none,
                ExternalAppPrefs::default(),
                Vec::<Request>::new(),
            ),
            (
                "system global",
                Some("system"),
                &none,
                ExternalAppPrefs::default(),
                vec![set(None, AppChoice::System)],
            ),
            (
                "known global and lowercased site keys",
                Some("phpstorm"),
                &overrides,
                ExternalAppPrefs::default(),
                vec![
                    set(None, known_choice("phpstorm")),
                    set(Some("blog"), AppChoice::System),
                    set(Some("shop"), known_choice("zed")),
                ],
            ),
            (
                "slots already set are skipped",
                Some("phpstorm"),
                &overrides,
                shop_set,
                vec![set(Some("blog"), AppChoice::System)],
            ),
            (
                "blank global",
                Some("  "),
                &none,
                ExternalAppPrefs::default(),
                Vec::<Request>::new(),
            ),
        ];
        for (label, preferred, overrides, current, want) in cases {
            assert_eq!(
                import_requests(preferred, overrides, &current),
                want,
                "{label}"
            );
        }
    }

    #[test]
    fn pref_views_report_labels_and_installation() {
        let launcher = FakeAppLauncher::new(vec![]).with_custom(
            "/Applications/Nova.app",
            PathBuf::from("/Applications/Nova.app"),
        );
        let gone = AppChoice::Custom {
            target: "/Applications/Gone.app".to_owned(),
            name: "Gone".to_owned(),
        };
        let detected = DetectedLists {
            editors: vec![known("zed")],
            terminals: vec![known("kitty")],
        };
        let prefs = ExternalAppPrefs {
            editor: Some(known_choice("phpstorm")),
            terminal: Some(known_choice("kitty")),
            site_editors: [
                ("blog".to_owned(), gone),
                ("shop".to_owned(), nova()),
                ("docs".to_owned(), known_choice("zed")),
                ("wiki".to_owned(), AppChoice::System),
            ]
            .into_iter()
            .collect(),
        };

        let view = prefs_view(&launcher, &prefs, &detected);

        let pref = |kind, id: Option<&str>, label: &str, installed| PrefView {
            kind,
            id: id.map(str::to_owned),
            label: label.to_owned(),
            installed,
        };
        assert_eq!(
            view.editor,
            Some(pref(PrefKind::Known, Some("phpstorm"), "PhpStorm", false))
        );
        assert_eq!(
            view.terminal,
            Some(pref(PrefKind::Known, Some("kitty"), "Kitty", true))
        );
        assert_eq!(
            view.site_editors["blog"],
            pref(PrefKind::Custom, None, "Gone", false)
        );
        assert_eq!(
            view.site_editors["shop"],
            pref(PrefKind::Custom, None, "Nova", true)
        );
        assert_eq!(
            view.site_editors["docs"],
            pref(PrefKind::Known, Some("zed"), "Zed", true)
        );
        assert_eq!(
            view.site_editors["wiki"],
            pref(PrefKind::System, None, "", true)
        );
    }

    #[test]
    fn a_known_id_of_the_other_kind_is_not_installed() {
        let launcher = FakeAppLauncher::new(vec![]);
        let view = pref_view(
            &launcher,
            AppKind::Editor,
            &known_choice("kitty"),
            &[known("kitty")],
        );
        assert!(!view.installed);
    }

    #[test]
    fn choice_from_value_accepts_only_catalogue_ids_of_the_kind() {
        assert_eq!(choice_from_value(AppKind::Editor, None).unwrap(), None);
        assert_eq!(
            choice_from_value(AppKind::Terminal, Some("system")).unwrap(),
            Some(AppChoice::System)
        );
        assert_eq!(
            choice_from_value(AppKind::Editor, Some("zed")).unwrap(),
            Some(known_choice("zed"))
        );
        assert_eq!(
            choice_from_value(AppKind::Terminal, Some("iterm2")).unwrap(),
            Some(known_choice("iterm2"))
        );
        for (kind, value) in [
            (AppKind::Editor, "iterm2"),
            (AppKind::Terminal, "zed"),
            (AppKind::Editor, "emacs"),
            (AppKind::Editor, ""),
        ] {
            assert!(choice_from_value(kind, Some(value)).is_err(), "{value}");
        }
    }

    #[test]
    fn bundle_choice_accepts_absolute_app_paths() {
        let cases = [
            ("/Applications/Nova.app", Some("Nova")),
            ("/Applications/Utilities/My Term.APP", Some("My Term")),
            ("/Applications/Nova.txt", None),
            ("/Applications/Nova", None),
            ("Applications/Nova.app", None),
        ];
        for (path, name) in cases {
            let want = name.map(|name| AppChoice::Custom {
                target: path.to_owned(),
                name: name.to_owned(),
            });
            assert_eq!(bundle_choice(Path::new(path)), want, "{path}");
        }
    }

    #[test]
    fn desktop_choice_requires_a_listed_id() {
        let listing = vec![DesktopApp {
            id: "org.gnome.Ptyxis.desktop".to_owned(),
            name: "Ptyxis".to_owned(),
        }];
        assert_eq!(
            desktop_choice(&listing, "org.gnome.Ptyxis.desktop"),
            Some(AppChoice::Custom {
                target: "org.gnome.Ptyxis.desktop".to_owned(),
                name: "Ptyxis".to_owned(),
            })
        );
        assert_eq!(desktop_choice(&listing, "evil.desktop"), None);
    }

    #[test]
    fn a_missing_custom_override_falls_back_to_the_opener() {
        let launcher = FakeAppLauncher::new(vec![]);
        let terminal = FakeTerminalLauncher::new();
        let opener = FakeSystemOpener::new();
        let prefs = ExternalAppPrefs {
            site_editors: [("blog".to_owned(), nova())].into_iter().collect(),
            ..ExternalAppPrefs::default()
        };

        let outcome = open_with(
            &launcher,
            &terminal,
            &opener,
            AppKind::Editor,
            &prefs,
            Some("Blog"),
            vec![],
            Path::new("/srv/blog"),
            |_| true,
        )
        .unwrap();

        assert_eq!(outcome.app, None);
        assert_eq!(outcome.missing.as_deref(), Some("Nova"));
        assert_eq!(opener.opened(), vec![PathBuf::from("/srv/blog")]);
        assert!(launcher.launches().is_empty());
    }

    #[test]
    fn a_cached_editor_whose_path_is_gone_falls_back_with_its_name() {
        let launcher = FakeAppLauncher::new(vec![]);
        let terminal = FakeTerminalLauncher::new();
        let opener = FakeSystemOpener::new();
        let prefs = ExternalAppPrefs {
            editor: Some(known_choice("zed")),
            ..ExternalAppPrefs::default()
        };

        let outcome = open_with(
            &launcher,
            &terminal,
            &opener,
            AppKind::Editor,
            &prefs,
            Some("blog"),
            vec![known("zed")],
            Path::new("/srv/blog"),
            |_| false,
        )
        .unwrap();

        assert_eq!(outcome.missing.as_deref(), Some("Zed"));
        assert_eq!(opener.opened(), vec![PathBuf::from("/srv/blog")]);
        assert!(launcher.launches().is_empty());
    }

    #[test]
    fn a_terminal_ignores_site_overrides_and_uses_the_global_choice() {
        let launcher = FakeAppLauncher::new(vec![]);
        let terminal = FakeTerminalLauncher::new();
        let opener = FakeSystemOpener::new();
        let prefs = ExternalAppPrefs {
            terminal: Some(known_choice("kitty")),
            site_editors: [("blog".to_owned(), AppChoice::System)]
                .into_iter()
                .collect(),
            ..ExternalAppPrefs::default()
        };

        let outcome = open_with(
            &launcher,
            &terminal,
            &opener,
            AppKind::Terminal,
            &prefs,
            Some("blog"),
            vec![known("kitty")],
            Path::new("/srv/blog"),
            |_| true,
        )
        .unwrap();

        assert_eq!(outcome.app.as_deref(), Some("Kitty"));
        assert_eq!(
            launcher.launches(),
            vec![("kitty".to_owned(), PathBuf::from("/srv/blog"))]
        );
        assert!(terminal.opened().is_empty());
    }

    fn settings_with_legacy(dir: &tempfile::TempDir) -> PathBuf {
        let path = dir.path().join("gui-settings.json");
        std::fs::write(
            &path,
            br#"{"preferred_ide":"zed","site_ide_overrides":{"blog":"system"}}"#,
        )
        .unwrap();
        path
    }

    fn empty_prefs() -> Response {
        Response::ExternalApps {
            prefs: Box::default(),
        }
    }

    #[tokio::test]
    async fn concurrent_imports_send_the_requests_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = settings_with_legacy(&dir);
        let lock = tokio::sync::Mutex::new(());
        let sent = Mutex::new(Vec::new());
        let fake = |request: Request| {
            sent.lock().unwrap().push(request);
            async {
                tokio::task::yield_now().await;
                Ok(empty_prefs())
            }
        };

        let (first, second) = tokio::join!(
            ensure_imported_with(&lock, fake, &path, Duration::from_secs(5)),
            ensure_imported_with(&lock, fake, &path, Duration::from_secs(5)),
        );

        first.unwrap();
        second.unwrap();
        assert_eq!(
            sent.into_inner().unwrap(),
            vec![
                Request::GetExternalApps,
                set(None, known_choice("zed")),
                set(Some("blog"), AppChoice::System),
            ]
        );
        assert!(legacy_editor_prefs_at(&path).imported);
    }

    #[tokio::test]
    async fn nothing_to_import_only_sets_the_marker() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("gui-settings.json");
        let lock = tokio::sync::Mutex::new(());
        let calls = AtomicUsize::new(0);
        let fake = |_: Request| {
            calls.fetch_add(1, Ordering::SeqCst);
            async { Ok(empty_prefs()) }
        };

        ensure_imported_with(&lock, fake, &path, Duration::from_secs(5))
            .await
            .unwrap();

        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(legacy_editor_prefs_at(&path).imported);
    }

    #[tokio::test]
    async fn a_failed_set_leaves_the_marker_unset() {
        let dir = tempfile::tempdir().unwrap();
        let path = settings_with_legacy(&dir);
        let lock = tokio::sync::Mutex::new(());
        let fake = |request: Request| async move {
            match request {
                Request::GetExternalApps => Ok(empty_prefs()),
                _ => Ok(Response::Error {
                    code: yerd_ipc::ErrorCode::InvalidSetting,
                    message: "nope".to_owned(),
                }),
            }
        };

        let result = ensure_imported_with(&lock, fake, &path, Duration::from_secs(5)).await;

        assert!(result.is_err());
        assert!(!legacy_editor_prefs_at(&path).imported);
    }

    #[tokio::test(start_paused = true)]
    async fn a_hung_daemon_times_out_and_releases_the_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = settings_with_legacy(&dir);
        let lock = tokio::sync::Mutex::new(());
        let timeout = Duration::from_secs(5);
        let fake = |_: Request| std::future::pending::<Result<Response, GuiError>>();
        let started = tokio::time::Instant::now();

        let (first, second) = tokio::join!(
            ensure_imported_with(&lock, fake, &path, timeout),
            ensure_imported_with(&lock, fake, &path, timeout),
        );

        assert_eq!(first.unwrap_err().code, "unreachable");
        assert_eq!(second.unwrap_err().code, "unreachable");
        assert_eq!(started.elapsed(), timeout * 2);
        assert!(!legacy_editor_prefs_at(&path).imported);
    }

    #[tokio::test(start_paused = true)]
    async fn a_hung_store_times_out_and_releases_the_lock() {
        let lock = tokio::sync::Mutex::new(());
        let timeout = Duration::from_secs(5);
        let fake = |_: Request| std::future::pending::<Result<Response, GuiError>>();
        let started = tokio::time::Instant::now();

        let (first, second) = tokio::join!(
            store_with(&lock, fake, set(None, AppChoice::System), timeout),
            store_with(&lock, fake, set(None, AppChoice::System), timeout),
        );

        assert_eq!(first.unwrap_err().code, "unreachable");
        assert_eq!(second.unwrap_err().code, "unreachable");
        assert_eq!(started.elapsed(), timeout * 2);
    }
}
