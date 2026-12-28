//! Tauri commands: one per `yerd-ipc` Request, plus a few host-only helpers.
//!
//! Every daemon command maps `command → Request`, calls [`crate::ipc::exchange`],
//! and converts a `Response::Error` into a [`GuiError`] so the frontend only
//! ever sees a success variant or a typed failure. There is no business logic
//! here - that lives in the daemon and its crates (the thin-client rule).

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::Manager;
use yerd_core::{PhpVersion, Tld, XdebugMode, XdebugStart};
use yerd_ipc::{ErrorCode, MigrationTool, Request, Response, SiteEntry, TldChangeStage};
use yerd_platform::{
    DetectedIde, IdeErrorReason, IdeLauncher, PlatformError, SystemOpener, TerminalLauncher,
};

use crate::error::GuiError;
use crate::ipc::{exchange, exchange_timeout};

/// Bound for the liveness/probe commands (`status`/`ping`/`daemon_info`): a
/// healthy in-memory reply returns in ms (the daemon serves connections
/// concurrently, so an in-flight install doesn't block it), so 5 s only ever
/// trips for a wedged/crash-looping daemon - letting the poller advance instead
/// of hanging. Heavy/mutating commands deliberately stay unbounded.
const PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

/// Bound for `set_xdebug`: above the daemon's own 90s fetch-and-probe
/// deadline, so a slow download normally comes back as a typed daemon error
/// and this only trips for a wedged daemon.
const XDEBUG_TIMEOUT: Duration = Duration::from_secs(120);

/// Bound for `list_php`: a local read that normally answers in milliseconds,
/// so this only trips for a wedged daemon. It keeps the PHP panel's recovery
/// read, issued after a `set_xdebug` timeout, from holding a socket forever.
const LIST_PHP_TIMEOUT: Duration = Duration::from_secs(30);

/// Cached mail attachment files older than this are removed on the next save.
const MAIL_ATTACHMENT_MAX_AGE: Duration = Duration::from_secs(24 * 60 * 60);

/// Convert a daemon `Response::Error` into a `GuiError`; pass success through.
fn finish(resp: Response) -> Result<Response, GuiError> {
    if let Response::Error { code, message } = &resp {
        return Err(GuiError::daemon(code_str(code), message.clone()));
    }
    Ok(resp)
}

/// Render an `ErrorCode` as its snake_case wire string (via serde so a new
/// variant doesn't need a match arm here).
fn code_str(code: &ErrorCode) -> String {
    serde_json::to_value(code)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_else(|| "internal".to_owned())
}

// ── liveness ───────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ping() -> Result<Response, GuiError> {
    finish(exchange_timeout(&Request::Ping, PROBE_TIMEOUT).await?)
}

// ── sites ──────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_sites() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListSites).await?)
}

#[tauri::command]
pub async fn park(path: String) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::Park {
            path: PathBuf::from(path),
        })
        .await?,
    )
}

#[tauri::command]
pub async fn link(name: String, path: String) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::Link {
            name,
            path: PathBuf::from(path),
        })
        .await?,
    )
}

/// Suggest a site name for a project folder name (its public suffix stripped,
/// the rest slugified), so the Link dialog names folders exactly as `yerd link`
/// and the daemon do. `None` when the folder yields no valid name.
#[tauri::command]
pub fn suggest_site_name(folder: String) -> Option<String> {
    yerd_core::folder_site_name(&folder)
}

#[tauri::command]
pub async fn unlink(name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::Unlink { name }).await?)
}

#[tauri::command]
pub async fn list_parked() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListParked).await?)
}

#[tauri::command]
pub async fn unpark(path: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::Unpark { path }).await?)
}

#[tauri::command]
pub async fn set_php(name: String, version: PhpVersion) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetPhp { name, version }).await?)
}

/// Clears a site's PHP pin so it follows the global default.
#[tauri::command]
pub async fn clear_php(name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::ClearPhp { name }).await?)
}

#[tauri::command]
pub async fn set_secure(name: String, secure: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetSecure { name, secure }).await?)
}

#[tauri::command]
pub async fn set_web_root(name: String, path: Option<String>) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetWebRoot { name, path }).await?)
}

// ── domains ────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn add_domain(name: String, domain: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::AddDomain { name, domain }).await?)
}

#[tauri::command]
pub async fn remove_domain(name: String, domain: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::RemoveDomain { name, domain }).await?)
}

#[tauri::command]
pub async fn set_primary_domain(name: String, domain: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetPrimaryDomain { name, domain }).await?)
}

#[tauri::command]
pub async fn reset_domains(name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::ResetDomains { name }).await?)
}

// ── proxies ────────────────────────────────────────────────────────────────

/// List every whole-host reverse proxy and per-site path-prefix rule.
#[tauri::command]
pub async fn list_proxies() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListProxies).await?)
}

/// Register a whole-host reverse proxy (`{name}.{tld}` → `url`).
#[tauri::command]
pub async fn add_proxy(name: String, url: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::AddProxy { name, url }).await?)
}

/// Remove the whole-host reverse proxy named `name`.
#[tauri::command]
pub async fn remove_proxy(name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::RemoveProxy { name }).await?)
}

/// Add a path-prefix rule to `site` (`site/prefix` → `url`), leaving other paths
/// served by PHP.
#[tauri::command]
pub async fn add_proxy_rule(
    site: String,
    prefix: String,
    url: String,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::AddProxyRule { site, prefix, url }).await?)
}

/// Remove the path-prefix rule `prefix` from `site`.
#[tauri::command]
pub async fn remove_proxy_rule(site: String, prefix: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::RemoveProxyRule { site, prefix }).await?)
}

/// Replace the upstream of the whole-host proxy `name`, keeping its domains and
/// HTTPS setting.
#[tauri::command]
pub async fn update_proxy(name: String, url: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::UpdateProxy { name, url }).await?)
}

/// Replace the upstream of `site`'s path-prefix rule `prefix`.
#[tauri::command]
pub async fn update_proxy_rule(
    site: String,
    prefix: String,
    url: String,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::UpdateProxyRule { site, prefix, url }).await?)
}

// ── routing rules ──────────────────────────────────────────────────────────

/// List every site's path-prefix routing rules.
#[tauri::command]
pub async fn list_routes() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListRoutes).await?)
}

/// Add a routing rule to `site`: URIs under `prefix` that match no real file are
/// handled by `target`, a path relative to the site's served root.
#[tauri::command]
pub async fn add_route_rule(
    site: String,
    prefix: String,
    target: String,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::AddRouteRule {
            site,
            prefix,
            target,
        })
        .await?,
    )
}

/// Remove the routing rule `prefix` from `site`.
#[tauri::command]
pub async fn remove_route_rule(site: String, prefix: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::RemoveRouteRule { site, prefix }).await?)
}

// ── response headers ───────────────────────────────────────────────────────

/// List every site's custom response headers.
#[tauri::command]
pub async fn list_response_headers() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListResponseHeaders).await?)
}

/// Set the custom response header `name` on `site`, replacing any existing
/// entry with that name.
#[tauri::command]
pub async fn set_response_header(
    site: String,
    name: String,
    value: String,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetResponseHeader { site, name, value }).await?)
}

/// Remove the custom response header `name` from `site`.
#[tauri::command]
pub async fn remove_response_header(site: String, name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::RemoveResponseHeader { site, name }).await?)
}

// ── project file (.yerd.toml) ──────────────────────────────────────────────

/// Read the `.yerd.toml` in `path`, or draft one when the folder has none.
#[tauri::command]
pub async fn project_config_draft(path: String) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::ProjectConfigDraft {
            path: PathBuf::from(path),
        })
        .await?,
    )
}

/// Apply the existing `.yerd.toml` in `path` as a background job; replies
/// `JobStarted` for the client to poll via `job_status`. `trust_processes` is
/// the draft's `processes_digest` the user confirmed. `None` gives no new
/// confirmation: the daemon still imports processes the site already trusts
/// (an approved digest, or definitions it already runs) and skips the rest.
/// With `contents` (an imported `.yerd.toml`), the daemon writes the file
/// first and refuses when one already exists.
#[tauri::command]
pub async fn apply_project_config(
    path: String,
    trust_processes: Option<String>,
    contents: Option<String>,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::ApplyProjectConfig {
            path: PathBuf::from(path),
            contents,
            trust_processes,
        })
        .await?,
    )
}

// ── settings import from other tools ───────────────────────────────────────

/// Detect another tool's settings in `path` and preview the `.yerd.toml` they
/// translate to; `tool` picks one when several match.
#[tauri::command]
pub async fn migration_preview(
    path: String,
    tool: Option<MigrationTool>,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::MigrationPreview {
            path: PathBuf::from(path),
            tool,
        })
        .await?,
    )
}

/// The sites (all, or under `root`) whose settings another tool can import,
/// and the tools a bulk import is offered for.
#[tauri::command]
pub async fn migration_candidates(root: Option<String>) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::MigrationCandidates {
            root: root.map(PathBuf::from),
        })
        .await?,
    )
}

/// A dry run of importing every site `tool` knows.
#[tauri::command]
pub async fn migration_plan(tool: MigrationTool) -> Result<Response, GuiError> {
    finish(exchange(&Request::MigrationPlan { tool }).await?)
}

/// Start the bulk import of every site `tool` knows; replies `JobStarted`.
/// `trust_processes` maps each folder to the process digest the user allowed.
#[tauri::command]
pub async fn apply_migration(
    tool: MigrationTool,
    trust_processes: Option<BTreeMap<String, String>>,
) -> Result<Response, GuiError> {
    let trust_processes = trust_processes
        .unwrap_or_default()
        .into_iter()
        .map(|(path, digest)| (PathBuf::from(path), digest))
        .collect();
    finish(
        exchange(&Request::ApplyMigration {
            tool,
            trust_processes,
        })
        .await?,
    )
}

/// Write `site`'s current settings to `.yerd.toml` in its folder.
#[tauri::command]
pub async fn export_project_config(site: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::ExportProjectConfig { site }).await?)
}

// ── site processes ─────────────────────────────────────────────────────────

/// List every site's processes with their status.
#[tauri::command]
pub async fn list_site_processes() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListSiteProcesses).await?)
}

/// Start one of `site`'s processes, or warm the whole site when `name` is
/// `None`. The daemon replies once the processes are ready or failed.
#[tauri::command]
pub async fn start_site_processes(
    site: String,
    name: Option<String>,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::StartSiteProcesses { site, name }).await?)
}

/// Stop one of `site`'s processes, or every running one when `name` is
/// `None`.
#[tauri::command]
pub async fn stop_site_processes(site: String, name: Option<String>) -> Result<Response, GuiError> {
    finish(exchange(&Request::StopSiteProcesses { site, name }).await?)
}

/// Restart one of `site`'s running processes on its own. The daemon replies
/// once the new process is ready or failed.
#[tauri::command]
pub async fn restart_site_process(site: String, name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::RestartSiteProcess { site, name }).await?)
}

/// The trailing `lines` lines of one process's log.
#[tauri::command]
pub async fn site_process_logs(
    site: String,
    name: String,
    lines: u32,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::SiteProcessLogs { site, name, lines }).await?)
}

/// Add a process definition to `site`.
#[tauri::command]
pub async fn add_site_process(
    site: String,
    process: yerd_ipc::SiteProcessSpec,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::AddSiteProcess { site, process }).await?)
}

/// Replace `site`'s process `name` with `process`, keeping its position.
#[tauri::command]
pub async fn update_site_process(
    site: String,
    name: String,
    process: yerd_ipc::SiteProcessSpec,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::UpdateSiteProcess {
            site,
            name,
            process,
        })
        .await?,
    )
}

/// Remove `site`'s process `name`, stopping it first.
#[tauri::command]
pub async fn remove_site_process(site: String, name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::RemoveSiteProcess { site, name }).await?)
}

/// Change `site`'s idle timeout and `wake_on_shared` overrides; a reset flag
/// clears its override so the global default applies.
#[tauri::command]
pub async fn set_site_process_settings(
    site: String,
    idle_timeout_minutes: Option<u32>,
    wake_on_shared: Option<bool>,
    reset_idle_timeout: Option<bool>,
    reset_wake_on_shared: Option<bool>,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::SetSiteProcessSettings {
            site,
            idle_timeout_minutes,
            wake_on_shared,
            reset_idle_timeout: reset_idle_timeout.unwrap_or(false),
            reset_wake_on_shared: reset_wake_on_shared.unwrap_or(false),
        })
        .await?,
    )
}

/// Read the global site-process defaults and their built-in values.
#[tauri::command]
pub async fn get_site_process_defaults() -> Result<Response, GuiError> {
    finish(exchange(&Request::GetSiteProcessDefaults).await?)
}

/// Change the global site-process defaults: fields in `reset` go back to
/// their built-in values, then each provided value is applied.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn set_site_process_defaults(
    idle_minutes: Option<u32>,
    hold_secs: Option<u32>,
    failure_cooldown_secs: Option<u32>,
    run_timeout_secs: Option<u32>,
    alive_secs: Option<u32>,
    stop_grace_secs: Option<u32>,
    wake_on_shared: Option<bool>,
    log_max_mb: Option<u32>,
    reset: Option<Vec<yerd_ipc::SiteProcessDefaultField>>,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::SetSiteProcessDefaults {
            idle_minutes,
            hold_secs,
            failure_cooldown_secs,
            run_timeout_secs,
            alive_secs,
            stop_grace_secs,
            wake_on_shared,
            log_max_mb,
            reset: reset.unwrap_or_default(),
        })
        .await?,
    )
}

// ── laravel rust ───────────────────────────────────────────────────────────

/// Turn Yerd-managed serving of the Laravel Rust site `site` on or off.
#[tauri::command]
pub async fn set_laravel_rust_server(site: String, enabled: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetLaravelRustServer { site, enabled }).await?)
}

/// The Laravel Rust site `site`'s port, managed state and hints.
#[tauri::command]
pub async fn laravel_rust_status(site: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::LaravelRustStatus { site }).await?)
}

// ── laravel go ─────────────────────────────────────────────────────────────

/// Turn Yerd-managed serving of the Laravel Go site `site` on or off.
#[tauri::command]
pub async fn set_laravel_go_server(site: String, enabled: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetLaravelGoServer { site, enabled }).await?)
}

/// The Laravel Go site `site`'s port, managed state, hints and Go problem.
#[tauri::command]
pub async fn laravel_go_status(site: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::LaravelGoStatus { site }).await?)
}

// ── site groups ────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_groups() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListGroups).await?)
}

#[tauri::command]
pub async fn create_group(name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::CreateGroup { name }).await?)
}

#[tauri::command]
pub async fn delete_group(name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::DeleteGroup { name }).await?)
}

#[tauri::command]
pub async fn set_group_order(order: Vec<String>) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetGroupOrder { order }).await?)
}

#[tauri::command]
pub async fn set_site_group(site: String, group: Option<String>) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetSiteGroup { site, group }).await?)
}

/// Star or unstar a site.
#[tauri::command]
pub async fn set_site_favourite(site: String, favourite: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetSiteFavourite { site, favourite }).await?)
}

#[tauri::command]
pub async fn rename_group(from: String, to: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::RenameGroup { from, to }).await?)
}

// ── php versions ───────────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_php() -> Result<Response, GuiError> {
    finish(exchange_timeout(&Request::ListPhp, LIST_PHP_TIMEOUT).await?)
}

#[tauri::command]
pub async fn check_php_updates() -> Result<Response, GuiError> {
    finish(exchange(&Request::CheckPhpUpdates).await?)
}

#[tauri::command]
pub async fn available_php() -> Result<Response, GuiError> {
    finish(exchange(&Request::AvailablePhp).await?)
}

#[tauri::command]
pub async fn install_php(version: PhpVersion, confirm_legacy: bool) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::InstallPhp {
            version,
            confirm_legacy,
        })
        .await?,
    )
}

/// Start a streamed PHP install; replies `JobStarted` for the client to poll via
/// `job_status`. The non-blocking sibling of `install_php`, used by the GUI so a
/// multi-minute download streams progress instead of spinning a single request.
#[tauri::command]
pub async fn install_php_streamed(
    version: PhpVersion,
    confirm_legacy: bool,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::InstallPhpStreamed {
            version,
            confirm_legacy,
        })
        .await?,
    )
}

#[tauri::command]
pub async fn set_default_php(version: PhpVersion) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetDefaultPhp { version }).await?)
}

#[tauri::command]
pub async fn update_php(version: Option<PhpVersion>) -> Result<Response, GuiError> {
    finish(exchange(&Request::UpdatePhp { version }).await?)
}

// ── self-update ────────────────────────────────────────────────────────────

/// Parse a channel string (`"stable"` / `"edge"`) from the frontend.
fn parse_channel(s: &str) -> Result<yerd_ipc::Channel, GuiError> {
    match s {
        "stable" => Ok(yerd_ipc::Channel::Stable),
        "edge" => Ok(yerd_ipc::Channel::Edge),
        other => Err(GuiError::internal(format!(
            "unknown update channel: {other}"
        ))),
    }
}

/// Check for a Yerd self-update. `channel` (`"stable"`/`"edge"`) overrides the
/// saved preference for this check only; omit to use the saved default.
#[tauri::command]
pub async fn check_updates(channel: Option<String>) -> Result<Response, GuiError> {
    let channel = channel.as_deref().map(parse_channel).transpose()?;
    finish(exchange(&Request::CheckUpdate { channel }).await?)
}

/// Return the last persisted update-check result (no network) to pre-fill the UI.
#[tauri::command]
pub async fn cached_update_status() -> Result<Response, GuiError> {
    finish(exchange(&Request::CachedUpdateStatus).await?)
}

/// Persist the self-update channel preference.
#[tauri::command]
pub async fn set_update_channel(channel: String) -> Result<Response, GuiError> {
    let channel = parse_channel(&channel)?;
    finish(exchange(&Request::SetUpdateChannel { channel }).await?)
}

/// Download + verify the latest update (via the daemon), then launch the
/// detached applier and quit so it can swap this running bundle. The applier
/// relaunches the GUI when it finishes.
///
/// On macOS this needs `/Applications/Yerd.app` to be user-writable (the common
/// admin case); elevated self-update is a follow-up. On Linux the applier uses
/// `pkexec dpkg -i` (`.deb`) or `pkexec pacman -U` (`.pkg.tar.zst`), which prompt
/// via the desktop polkit agent. The `kind_str` mapping below must stay in sync
/// with the `YERD_APPLY_KIND` parser in `bin/yerd/src/apply.rs`.
///
/// The exit is flagged as the self-update relaunch so the quit-time "stop the
/// daemon" preference doesn't stop the daemon.
#[tauri::command]
pub async fn apply_update(app: tauri::AppHandle, channel: Option<String>) -> Result<(), GuiError> {
    let channel = channel.as_deref().map(parse_channel).transpose()?;
    let (path, kind) = match finish(exchange(&Request::StageUpdate { channel }).await?)? {
        Response::Staged { path, kind, .. } => (path, kind),
        _ => return Err(GuiError::internal("unexpected response staging the update")),
    };
    let yerd = crate::daemon::resolve_binary("yerd")
        .ok_or_else(|| GuiError::internal("could not locate the bundled yerd binary"))?;
    let kind_str = match kind {
        yerd_ipc::StagedArtifact::AppTarGz => "app_tar_gz",
        yerd_ipc::StagedArtifact::Deb => "deb",
        yerd_ipc::StagedArtifact::Pacman => "pacman",
        yerd_ipc::StagedArtifact::Rpm => "rpm",
        _ => {
            return Err(GuiError::internal(
                "unknown staged artifact kind from the daemon",
            ))
        }
    };
    spawn_applier(&yerd, &path, kind_str)?;
    crate::daemon::mark_self_update_exit();
    app.exit(0);
    Ok(())
}

/// Launch the hidden applier mode of `yerd` detached, via env vars (the contract
/// mirrors `bin/yerd/src/apply.rs`; env names are string literals in both crates
/// since the GUI cannot depend on the `yerd` binary crate).
///
/// macOS: when the daemon is managed via `SMAppService`, the relaunched GUI is
/// the single owner of the launchd re-registration, so `YERD_APPLY_GUI_OWNS_DAEMON`
/// tells the applier not to restart the daemon itself - a second `kickstart -k`
/// would race the GUI's unregister/register (the phantom/EINVAL restart).
#[cfg(unix)]
fn spawn_applier(yerd: &std::path::Path, path: &str, kind: &str) -> Result<(), GuiError> {
    use std::os::unix::process::CommandExt as _;
    let mut cmd = std::process::Command::new(yerd);
    cmd.env("YERD_APPLY_UPDATE", "1")
        .env("YERD_APPLY_PATH", path)
        .env("YERD_APPLY_KIND", kind)
        .env("YERD_APPLY_RELAUNCH_GUI", "1")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .process_group(0);
    #[cfg(target_os = "macos")]
    if crate::autostart::use_smappservice() {
        cmd.env("YERD_APPLY_GUI_OWNS_DAEMON", "1");
    }
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| GuiError::internal(format!("could not launch the updater: {e}")))
}

#[cfg(not(unix))]
fn spawn_applier(_yerd: &std::path::Path, _path: &str, _kind: &str) -> Result<(), GuiError> {
    Err(GuiError::internal(
        "self-update is not supported on this platform",
    ))
}

#[tauri::command]
pub async fn set_php_settings(
    settings: std::collections::BTreeMap<String, String>,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetPhpSettings { settings }).await?)
}

#[tauri::command]
pub async fn set_php_version_settings(
    version: PhpVersion,
    settings: std::collections::BTreeMap<String, String>,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetPhpVersionSettings { version, settings }).await?)
}

#[tauri::command]
pub async fn set_php_directives(
    version: PhpVersion,
    directives: std::collections::BTreeMap<String, String>,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::SetPhpDirectives {
            version,
            directives,
        })
        .await?,
    )
}

/// Update one PHP version's FPM pool settings (`""` resets to the default).
#[tauri::command]
pub async fn set_php_pool_settings(
    version: PhpVersion,
    settings: std::collections::BTreeMap<String, String>,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetPhpPoolSettings { version, settings }).await?)
}

/// Turn the bundled Xdebug on or off for one PHP version (`None` means the
/// default PHP). Absent `enabled`/`modes`/`start` keep the version's current
/// values. Bounded by [`XDEBUG_TIMEOUT`]; on elapse the reply is an
/// `unreachable` error and the frontend reloads PHP state.
#[tauri::command]
pub async fn set_xdebug(
    version: Option<PhpVersion>,
    enabled: Option<bool>,
    modes: Option<Vec<XdebugMode>>,
    start: Option<XdebugStart>,
) -> Result<Response, GuiError> {
    finish(
        exchange_timeout(
            &Request::SetXdebug {
                version,
                enabled,
                modes,
                start,
            },
            XDEBUG_TIMEOUT,
        )
        .await?,
    )
}

#[tauri::command]
pub async fn list_php_extensions() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListPhpExtensions).await?)
}

#[tauri::command]
pub async fn add_php_extension(
    version: PhpVersion,
    path: String,
    name: Option<String>,
    zend: bool,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::AddPhpExtension {
            version,
            path,
            name,
            zend,
        })
        .await?,
    )
}

#[tauri::command]
pub async fn remove_php_extension(version: PhpVersion, name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::RemovePhpExtension { version, name }).await?)
}

#[tauri::command]
pub async fn restart_php(version: PhpVersion) -> Result<Response, GuiError> {
    finish(exchange(&Request::RestartPhp { version }).await?)
}

/// The trailing `lines` lines of a PHP version's FPM log for this daemon run.
#[tauri::command]
pub async fn php_logs(version: PhpVersion, lines: u32) -> Result<Response, GuiError> {
    finish(exchange(&Request::PhpLogs { version, lines }).await?)
}

#[tauri::command]
pub async fn restart_all_php() -> Result<Response, GuiError> {
    finish(exchange(&Request::RestartAllPhp).await?)
}

#[tauri::command]
pub async fn uninstall_php(version: PhpVersion) -> Result<Response, GuiError> {
    finish(exchange(&Request::UninstallPhp { version }).await?)
}

#[tauri::command]
pub async fn restart_daemon() -> Result<Response, GuiError> {
    finish(exchange(&Request::RestartDaemon).await?)
}

// ── LAN ──────────────────────────────────────────────────────────────────────

/// Persist LAN mode. The daemon applies it on its next start, so the caller
/// restarts it afterwards.
#[tauri::command]
pub async fn set_lan_enabled(enabled: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetLanEnabled { enabled }).await?)
}

/// Mint a one-time remote-setup code for another device on the LAN.
#[tauri::command]
pub async fn mint_remote_setup_code() -> Result<Response, GuiError> {
    finish(exchange(&Request::MintRemoteSetupCode).await?)
}

/// The sites open on the LAN, with their ports, URLs and warnings.
#[tauri::command]
pub async fn list_lan_sites() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListLanSites).await?)
}

/// Open a site on its own LAN port, or close it.
#[tauri::command]
pub async fn set_site_lan(site: String, open: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetSiteLan { site, open }).await?)
}

/// An SVG QR code for `text` (a LAN or share URL), so the webview needs no QR
/// library of its own.
#[tauri::command]
pub fn qr_svg(text: String) -> Result<String, GuiError> {
    qr_svg_of(&text)
}

fn qr_svg_of(text: &str) -> Result<String, GuiError> {
    use qrcode::render::svg;
    let code = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M)
        .map_err(|e| GuiError::internal(e.to_string()))?;
    Ok(code
        .render::<svg::Color<'_>>()
        .min_dimensions(160, 160)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .quiet_zone(true)
        .build())
}

// ── services (databases / caches) ────────────────────────────────────────────

#[tauri::command]
pub async fn list_services() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListServices).await?)
}

#[tauri::command]
pub async fn available_services() -> Result<Response, GuiError> {
    finish(exchange(&Request::AvailableServices).await?)
}

#[tauri::command]
pub async fn install_service(service: String, version: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::InstallService { service, version }).await?)
}

#[tauri::command]
pub async fn available_wordpress_versions() -> Result<Response, GuiError> {
    finish(exchange(&Request::AvailableWordpressVersions).await?)
}

#[tauri::command]
pub async fn mint_wordpress_login_token(site: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::MintWordpressLoginToken { site }).await?)
}

#[tauri::command]
pub async fn set_wordpress_auto_login(
    name: String,
    enabled: bool,
    user: Option<String>,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::SetWordpressAutoLogin {
            name,
            enabled,
            user,
        })
        .await?,
    )
}

#[tauri::command]
pub async fn set_front_controller(name: String, enabled: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetFrontController { name, enabled }).await?)
}

#[tauri::command]
pub async fn wordpress_admin_users(site: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::WordpressAdminUsers { site }).await?)
}

#[tauri::command]
pub async fn change_service_version(
    service: String,
    version: String,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::ChangeServiceVersion { service, version }).await?)
}

#[tauri::command]
pub async fn update_service(service: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::UpdateService { service }).await?)
}

#[tauri::command]
pub async fn uninstall_service(
    service: String,
    version: String,
    purge: bool,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::UninstallService {
            service,
            version,
            purge,
        })
        .await?,
    )
}

#[tauri::command]
pub async fn start_service(service: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::StartService { service }).await?)
}

#[tauri::command]
pub async fn stop_service(service: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::StopService { service }).await?)
}

#[tauri::command]
pub async fn restart_service(service: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::RestartService { service }).await?)
}

#[tauri::command]
pub async fn set_service_port(
    service: String,
    port: u16,
    secondary: Option<bool>,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::SetServicePort {
            service,
            port,
            secondary: secondary.unwrap_or(false),
        })
        .await?,
    )
}

/// Merge configuration overrides into a service instance (`""` removes a key).
/// Takes effect on the next start/restart; nothing is restarted here.
#[tauri::command]
pub async fn set_service_overrides(
    service: String,
    overrides: std::collections::BTreeMap<String, String>,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetServiceOverrides { service, overrides }).await?)
}

/// Read back a service instance's stored configuration overrides.
#[tauri::command]
pub async fn service_overrides(service: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::ServiceOverrides { service }).await?)
}

#[tauri::command]
pub async fn service_logs(service: String, lines: u32) -> Result<Response, GuiError> {
    finish(exchange(&Request::ServiceLogs { service, lines }).await?)
}

#[tauri::command]
pub async fn addable_service_types() -> Result<Response, GuiError> {
    finish(exchange(&Request::AddableServiceTypes).await?)
}

#[tauri::command]
pub async fn add_service(
    type_id: String,
    site: Option<String>,
    port: Option<u16>,
    version: Option<String>,
    autostart: bool,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::AddService {
            type_id,
            site,
            port,
            version,
            autostart: Some(autostart),
        })
        .await?,
    )
}

#[tauri::command]
pub async fn remove_service(service: String, purge: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::RemoveService { service, purge }).await?)
}

#[tauri::command]
pub async fn set_service_autostart(service: String, enabled: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetServiceAutostart { service, enabled }).await?)
}

#[tauri::command]
pub async fn set_service_site(service: String, site: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetServiceSite { service, site }).await?)
}

#[tauri::command]
pub async fn create_database(service: String, name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::CreateDatabase { service, name }).await?)
}

#[tauri::command]
pub async fn list_databases(service: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::ListDatabases { service }).await?)
}

/// Mint a single-use Adminer login URL for a running SQL service.
#[tauri::command]
pub async fn open_adminer(service: String, database: Option<String>) -> Result<Response, GuiError> {
    finish(exchange(&Request::OpenAdminer { service, database }).await?)
}

/// Move a web tool (only `adminer`) to another `.test` domain.
#[tauri::command]
pub async fn set_web_tool_domain(tool: String, domain: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetWebToolDomain { tool, domain }).await?)
}

#[tauri::command]
pub async fn drop_database(service: String, name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::DropDatabase { service, name }).await?)
}

#[tauri::command]
pub async fn backup_database(
    service: String,
    name: String,
    path: String,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::BackupDatabase {
            service,
            name,
            path: PathBuf::from(path),
        })
        .await?,
    )
}

#[tauri::command]
pub async fn restore_database(
    service: String,
    name: String,
    path: String,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::RestoreDatabase {
            service,
            name,
            path: PathBuf::from(path),
            replace: true,
            skip_snapshot: false,
        })
        .await?,
    )
}

/// Start a gzip snapshot of a database as a job.
#[tauri::command]
pub async fn create_db_snapshot(
    service: String,
    name: String,
    snapshot_name: Option<String>,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::CreateDbSnapshot {
            service,
            name,
            snapshot_name,
        })
        .await?,
    )
}

/// List a database's snapshots, newest first, with the keep-count.
#[tauri::command]
pub async fn list_db_snapshots(service: String, name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::ListDbSnapshots { service, name }).await?)
}

/// Restore a snapshot as a job. The daemon saves the database's current state
/// as a snapshot, then drops and recreates it.
#[tauri::command]
pub async fn restore_db_snapshot(
    service: String,
    name: String,
    id: String,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::RestoreDbSnapshot {
            service,
            name,
            id,
            skip_snapshot: false,
        })
        .await?,
    )
}

/// Delete one snapshot of a database.
#[tauri::command]
pub async fn delete_db_snapshot(
    service: String,
    name: String,
    id: String,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::DeleteDbSnapshot { service, name, id }).await?)
}

/// Import a `.sql` or `.sql.gz` file into a database as a job.
#[tauri::command]
pub async fn import_database(
    service: String,
    name: String,
    path: String,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::ImportDatabase {
            service,
            name,
            path: PathBuf::from(path),
        })
        .await?,
    )
}

/// Set how many unnamed snapshots are kept per database.
#[tauri::command]
pub async fn set_db_snapshot_keep(keep: u32) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetDbSnapshotKeep { keep }).await?)
}

// ── S3 storage (versitygw) ─────────────────────────────────────────────────

#[tauri::command]
pub async fn list_buckets() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListBuckets).await?)
}

#[tauri::command]
pub async fn create_bucket(name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::CreateBucket { name }).await?)
}

#[tauri::command]
pub async fn drop_bucket(name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::DropBucket { name }).await?)
}

#[tauri::command]
pub async fn bucket_stats(name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::BucketStats { name }).await?)
}

#[tauri::command]
pub async fn s3_credentials(show_secret: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::S3Credentials { show_secret }).await?)
}

// ── mail capture ───────────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_mails() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListMails).await?)
}

#[tauri::command]
pub async fn get_mail(id: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::GetMail { id }).await?)
}

#[tauri::command]
pub async fn clear_mails(app: tauri::AppHandle) -> Result<Response, GuiError> {
    let resp = finish(exchange(&Request::ClearMails).await?)?;
    clear_mail_attachment_cache(&app);
    Ok(resp)
}

/// Delete selected messages and drop the host attachment cache (files are not
/// keyed by mail id, so they follow the mailbox lifecycle as a whole).
#[tauri::command]
pub async fn delete_mails(app: tauri::AppHandle, ids: Vec<String>) -> Result<Response, GuiError> {
    let resp = finish(exchange(&Request::DeleteMails { ids }).await?)?;
    clear_mail_attachment_cache(&app);
    Ok(resp)
}

#[tauri::command]
pub async fn mark_mails_read(ids: Vec<String>) -> Result<Response, GuiError> {
    finish(exchange(&Request::MarkMailsRead { ids }).await?)
}

#[tauri::command]
pub async fn set_mail_port(port: u16) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetMailPort { port }).await?)
}

#[tauri::command]
pub async fn set_fallback_ports(http: u16, https: u16) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetFallbackPorts { http, https }).await?)
}

#[tauri::command]
pub async fn set_dns_port(port: u16) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetDnsPort { port }).await?)
}

#[tauri::command]
pub async fn set_mail_enabled(enabled: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetMailEnabled { enabled }).await?)
}

#[tauri::command]
pub async fn set_symlink_protection(enabled: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetSymlinkProtection { enabled }).await?)
}

#[tauri::command]
pub async fn set_mcp_enabled(enabled: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetMcpEnabled { enabled }).await?)
}

/// The language the desktop app is rendering in (seeded from config or the OS,
/// then kept in step with the daemon), so a webview can localise its first
/// paint without waiting for a status poll.
#[tauri::command]
pub fn client_language() -> String {
    crate::language::get().as_str().to_owned()
}

/// Persist a new interface language in the daemon, then switch the tray, the
/// native menus and every webview to it.
#[tauri::command]
pub async fn set_language(
    app: tauri::AppHandle,
    language: yerd_core::Language,
) -> Result<Response, GuiError> {
    let resp = finish(exchange(&Request::SetLanguage { language }).await?)?;
    crate::language::observe(&app, language);
    crate::tray::spawn_refresh(app);
    Ok(resp)
}

/// Like [`set_language`], for first-run onboarding: while the daemon is down
/// the choice applies to the app at once and is saved to the daemon when it
/// comes up.
#[tauri::command]
pub async fn choose_language(
    app: tauri::AppHandle,
    language: yerd_core::Language,
) -> Result<(), GuiError> {
    match exchange(&Request::SetLanguage { language }).await {
        Err(e) if e.code == "unreachable" => {
            crate::language::queue(&app, language);
            Ok(())
        }
        reply => {
            finish(reply?)?;
            crate::language::observe(&app, language);
            crate::tray::spawn_refresh(app);
            Ok(())
        }
    }
}

// ── outbound proxy ─────────────────────────────────────────────────────────

#[tauri::command]
pub async fn get_network_settings() -> Result<Response, GuiError> {
    finish(exchange(&Request::GetNetworkSettings).await?)
}

#[tauri::command]
pub async fn set_network_settings(
    mode: yerd_core::network::OutboundProxyMode,
    http_proxy: Option<String>,
    https_proxy: Option<String>,
    no_proxy: Option<Vec<String>>,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::SetNetworkSettings {
            mode,
            http_proxy,
            https_proxy,
            no_proxy,
        })
        .await?,
    )
}

#[tauri::command]
pub async fn test_network() -> Result<Response, GuiError> {
    finish(exchange(&Request::TestNetwork).await?)
}

// ── status / doctor / info ─────────────────────────────────────────────────

#[tauri::command]
pub async fn status() -> Result<Response, GuiError> {
    finish(exchange_timeout(&Request::Status, PROBE_TIMEOUT).await?)
}

#[tauri::command]
pub async fn diagnose() -> Result<Response, GuiError> {
    finish(exchange(&Request::Diagnose).await?)
}

#[tauri::command]
pub async fn doctor_fix() -> Result<Response, GuiError> {
    finish(exchange(&Request::DoctorFix).await?)
}

#[tauri::command]
pub async fn daemon_info() -> Result<Response, GuiError> {
    finish(exchange_timeout(&Request::DaemonInfo, PROBE_TIMEOUT).await?)
}

// ── host-only helpers (no daemon IPC) ──────────────────────────────────────

/// The negotiated IPC protocol version, for the About view.
#[tauri::command]
pub fn protocol_version() -> u32 {
    yerd_ipc::PROTOCOL_VERSION
}

/// The host OS string (`"linux"`, `"macos"`, `"windows"`), to gate platform UI.
#[tauri::command]
pub fn host_platform() -> &'static str {
    std::env::consts::OS
}

/// Run `yerd elevate <target>` under OS elevation. See the plan's elevation
/// section: the GUI never elevates itself; it elevates the audited CLI and
/// threads the real uid through (`pkexec` clears `SUDO_UID`).
#[tauri::command]
pub async fn elevate(target: String) -> Result<(), GuiError> {
    crate::elevate::run("elevate", &target).await
}

/// Run `yerd elevate` with no subcommand - applies every step (trust, resolver,
/// ports) in one OS-elevated invocation.
#[tauri::command]
pub async fn elevate_all() -> Result<(), GuiError> {
    crate::elevate::run("elevate", "").await
}

/// Apply resolver + ports in a **single** OS-elevated prompt. macOS "Fix all"
/// uses this (trust is handled separately in-process) so the user gets one
/// password prompt for the two root steps instead of one each.
#[tauri::command]
pub async fn elevate_resolver_ports() -> Result<(), GuiError> {
    crate::elevate::run_many("elevate", &["resolver", "ports"]).await
}

/// Revert what `elevate` configured: runs `yerd unelevate <target>` under the
/// same OS elevation. On macOS, `unelevate resolver` restores the pre-Yerd
/// resolver from its backup (else removes Yerd's file).
#[tauri::command]
pub async fn unelevate(target: String) -> Result<(), GuiError> {
    crate::elevate::run("unelevate", &target).await
}

/// Check a TLD change with the daemon. Side-effect free; the reply is `Ok` or
/// the daemon's typed reason the change would be refused.
#[tauri::command]
pub async fn check_tld(tld: String) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::SetTld {
            tld,
            stage: TldChangeStage::Check,
        })
        .await?,
    )
}

/// Change the TLD by running `yerd tld set <tld>` under OS elevation. The
/// elevated CLI drives the change and waits for the daemon to restart onto it.
#[tauri::command]
pub async fn change_tld(tld: String) -> Result<(), GuiError> {
    let tld = selectable_tld(&tld)?;
    crate::elevate::run_tld(&tld).await
}

/// Validate a user-chosen TLD before it reaches the elevation argv.
fn selectable_tld(raw: &str) -> Result<Tld, GuiError> {
    Tld::new_selectable(raw).map_err(|e| GuiError::daemon("invalid_setting", e.to_string()))
}

/// Trust the local CA for the current user, in-process (macOS only). Unlike
/// `elevate("trust")` this needs no root and prompts as "Yerd"; see `mac_trust`.
///
/// The keychain trust covers Safari and the Chromium-family browsers; Firefox
/// on macOS keeps its own NSS store, so this also asks the daemon to populate
/// it (best-effort - a missing `certutil` or Firefox profile is surfaced by
/// `doctor`, not treated as a trust failure).
#[tauri::command]
pub async fn trust_ca() -> Result<(), GuiError> {
    #[cfg(target_os = "macos")]
    {
        crate::mac_trust::trust_ca().await?;
        let _ = exchange(&Request::TrustBrowsers { uninstall: false }).await;
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err(GuiError::internal(
            "in-app CA trust is only supported on macOS",
        ))
    }
}

/// Remove the current user's trust of the local CA (macOS only). Returns `true`
/// if a system-wide trust set via the terminal still remains (the GUI can't
/// remove that without root). Also removes the CA from the browser NSS store
/// (the mirror of [`trust_ca`]).
#[tauri::command]
pub async fn untrust_ca() -> Result<bool, GuiError> {
    #[cfg(target_os = "macos")]
    {
        let _ = exchange(&Request::TrustBrowsers { uninstall: true }).await;
        crate::mac_trust::untrust_ca().await
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err(GuiError::internal(
            "in-app CA trust is only supported on macOS",
        ))
    }
}

// ── dumps (Laravel telemetry) ────────────────────────────────────────────────

#[tauri::command]
pub async fn list_dumps(since: u64) -> Result<Response, GuiError> {
    finish(exchange(&Request::ListDumps { since_id: since }).await?)
}

#[tauri::command]
pub async fn clear_dumps() -> Result<Response, GuiError> {
    finish(exchange(&Request::ClearDumps).await?)
}

#[tauri::command]
pub async fn delete_dump(id: u64) -> Result<Response, GuiError> {
    finish(exchange(&Request::DeleteDump { id }).await?)
}

#[tauri::command]
pub async fn set_dumps_enabled(enabled: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetDumpsEnabled { enabled }).await?)
}

#[tauri::command]
pub async fn set_dumps_persist(persist: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetDumpsPersist { persist }).await?)
}

#[tauri::command]
pub async fn set_dumps_port(port: u16) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetDumpsPort { port }).await?)
}

#[tauri::command]
pub async fn set_dump_feature(feature: String, enabled: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetDumpFeature { feature, enabled }).await?)
}

#[tauri::command]
pub async fn dumps_status() -> Result<Response, GuiError> {
    finish(exchange(&Request::DumpsStatus).await?)
}

// ── insights (per-site request performance) ─────────────────────────────────

#[tauri::command]
pub async fn insights_status() -> Result<Response, GuiError> {
    finish(exchange(&Request::InsightsStatus).await?)
}

#[tauri::command]
pub async fn set_insights_enabled(site: String, enabled: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetInsightsEnabled { site, enabled }).await?)
}

#[tauri::command]
pub async fn set_insights_thresholds(
    thresholds: yerd_ipc::InsightsThresholds,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetInsightsThresholds { thresholds }).await?)
}

#[tauri::command]
pub async fn insights_overview(
    site: String,
    range: yerd_ipc::InsightsRange,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::InsightsOverview { site, range }).await?)
}

#[tauri::command]
pub async fn list_insights_requests(
    site: String,
    range: yerd_ipc::InsightsRange,
    query: Option<String>,
    sort: yerd_ipc::InsightsSort,
    limit: u32,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::ListInsightsRequests {
            site,
            range,
            query,
            sort,
            limit,
        })
        .await?,
    )
}

#[tauri::command]
pub async fn get_insights_request(
    site: String,
    request_id: String,
    ts_ms: u64,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::GetInsightsRequest {
            site,
            request_id,
            ts_ms,
        })
        .await?,
    )
}

#[tauri::command]
pub async fn dismiss_insights_issue(
    site: String,
    key: String,
    dismissed: bool,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::DismissInsightsIssue {
            site,
            key,
            dismissed,
        })
        .await?,
    )
}

#[tauri::command]
pub async fn clear_insights(site: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::ClearInsights { site }).await?)
}

// ── dev tools (composer / node / bun) ────────────────────────────────────────

#[tauri::command]
pub async fn list_tools() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListTools).await?)
}

#[tauri::command]
pub async fn check_tool_updates() -> Result<Response, GuiError> {
    finish(exchange(&Request::CheckToolUpdates).await?)
}

#[tauri::command]
pub async fn install_tool(tool: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::InstallTool { tool }).await?)
}

#[tauri::command]
pub async fn uninstall_tool(tool: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::UninstallTool { tool }).await?)
}

#[tauri::command]
pub async fn install_tool_streamed(tool: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::InstallToolStreamed { tool }).await?)
}

// ── Node versions ────────────────────────────────────────────────────────────

/// Installed Node releases with their default marker, update, and uninstall effects.
#[tauri::command]
pub async fn list_node() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListNode).await?)
}

/// The nodejs.org release index grouped by major (fetched on demand).
#[tauri::command]
pub async fn available_node() -> Result<Response, GuiError> {
    finish(exchange(&Request::AvailableNode).await?)
}

/// Install a Node release as a background job; `update` replaces the older patch.
#[tauri::command]
pub async fn install_node_streamed(version: String, update: bool) -> Result<Response, GuiError> {
    finish(exchange(&Request::InstallNodeStreamed { version, update }).await?)
}

/// Uninstall one exact Node release and return the remaining releases.
#[tauri::command]
pub async fn uninstall_node(version: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::UninstallNode { version }).await?)
}

/// Set the global Node default (`site` is `None`) or a site's saved preference.
#[tauri::command]
pub async fn set_node_version(version: String, site: Option<String>) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetNodeVersion { version, site }).await?)
}

/// Clear a site's saved Node preference.
#[tauri::command]
pub async fn clear_node_version(site: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::ClearNodeVersion { site }).await?)
}

/// A site's Node preference, project file, and the release it resolves to.
#[tauri::command]
pub async fn node_site(site: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::NodeSite { site }).await?)
}

/// Every site's Node resolution in one call.
#[tauri::command]
pub async fn node_sites() -> Result<Response, GuiError> {
    finish(exchange(&Request::NodeSites).await?)
}

// ── about (release notes, contributors) ──────────────────────────────────────

/// The running release's notes and a few earlier stable releases.
#[tauri::command]
pub async fn release_notes() -> Result<Response, GuiError> {
    finish(exchange(&Request::ReleaseNotes).await?)
}

/// The human contributors to the Yerd repository.
#[tauri::command]
pub async fn contributors() -> Result<Response, GuiError> {
    finish(exchange(&Request::Contributors).await?)
}

// ── tunnels (Cloudflare Tunnel integration) ──────────────────────────────────

/// Share a site through `provider` (the configured default when absent);
/// `random_url` makes an ngrok share ignore the configured static domain.
#[tauri::command]
pub async fn start_quick_tunnel(
    site: String,
    provider: Option<yerd_core::tunnel_provider::TunnelProvider>,
    random_url: Option<bool>,
) -> Result<Response, GuiError> {
    finish(
        exchange(&Request::StartQuickTunnel {
            site,
            provider,
            random_url: random_url.unwrap_or(false),
        })
        .await?,
    )
}

/// Stop a site's share through `provider`, or every per-site share of it
/// when absent.
#[tauri::command]
pub async fn stop_tunnel(
    site: String,
    provider: Option<yerd_core::tunnel_provider::TunnelProvider>,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::StopTunnel { site, provider }).await?)
}

/// Report the live tunnels plus `cloudflared` install/login status.
#[tauri::command]
pub async fn tunnel_status() -> Result<Response, GuiError> {
    finish(exchange(&Request::TunnelStatus).await?)
}

/// Log in to a Cloudflare account as a streamed job (surfaces the auth URL).
#[tauri::command]
pub async fn cloudflared_login() -> Result<Response, GuiError> {
    finish(exchange(&Request::CloudflaredLogin).await?)
}

/// Create a named tunnel on the logged-in account.
#[tauri::command]
pub async fn create_named_tunnel(name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::CreateNamedTunnel { name }).await?)
}

/// Delete a named tunnel from the account and forget it locally.
#[tauri::command]
pub async fn delete_named_tunnel(name: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::DeleteNamedTunnel { name }).await?)
}

/// List the locally recorded named tunnels, site mappings, and authorized zone.
#[tauri::command]
pub async fn list_named_tunnels() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListNamedTunnels).await?)
}

/// Create the proxied DNS route pointing `hostname` at `tunnel`.
#[tauri::command]
pub async fn route_tunnel_dns(tunnel: String, hostname: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::RouteTunnelDns { tunnel, hostname }).await?)
}

/// Persist (or clear, with `None`) a site's public hostname mapping.
#[tauri::command]
pub async fn set_site_tunnel(site: String, hostname: Option<String>) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetSiteTunnel { site, hostname }).await?)
}

/// Set (or clear, with `None`) a site's share password.
#[tauri::command]
pub async fn set_tunnel_password(
    site: String,
    password: Option<String>,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetTunnelPassword { site, password }).await?)
}

/// List the tunnel providers with their readiness and settings.
#[tauri::command]
pub async fn list_tunnel_providers() -> Result<Response, GuiError> {
    finish(exchange(&Request::ListTunnelProviders).await?)
}

/// Save (or clear, with `None`) the ngrok authtoken.
#[tauri::command]
pub async fn set_ngrok_authtoken(authtoken: Option<String>) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetNgrokAuthtoken { authtoken }).await?)
}

/// Save (or clear, with `None`) the ngrok static domain.
#[tauri::command]
pub async fn set_ngrok_domain(domain: Option<String>) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetNgrokDomain { domain }).await?)
}

/// Enable Yerd's zrok environment with an account token.
#[tauri::command]
pub async fn enable_zrok(token: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::EnableZrok { token }).await?)
}

/// Disable Yerd's zrok environment.
#[tauri::command]
pub async fn disable_zrok() -> Result<Response, GuiError> {
    finish(exchange(&Request::DisableZrok).await?)
}

/// Set the provider new shares use by default.
#[tauri::command]
pub async fn set_default_tunnel_provider(
    provider: yerd_core::tunnel_provider::TunnelProvider,
) -> Result<Response, GuiError> {
    finish(exchange(&Request::SetDefaultTunnelProvider { provider }).await?)
}

/// Start the consolidated named tunnel if it is not running. Idempotent: a live
/// connector is never restarted.
#[tauri::command]
pub async fn start_named_tunnel() -> Result<Response, GuiError> {
    finish(exchange(&Request::StartNamedTunnel).await?)
}

/// Stop the consolidated named tunnel.
#[tauri::command]
pub async fn stop_named_tunnel() -> Result<Response, GuiError> {
    finish(exchange(&Request::StopNamedTunnel).await?)
}

// ── site creation ──────────────────────────────────────────────────────────

#[tauri::command]
pub async fn create_site(spec: yerd_ipc::CreateSiteSpec) -> Result<Response, GuiError> {
    finish(exchange(&Request::CreateSite { spec }).await?)
}

#[tauri::command]
pub async fn job_status(job_id: String, cursor: u64) -> Result<Response, GuiError> {
    finish(exchange(&Request::JobStatus { job_id, cursor }).await?)
}

#[tauri::command]
pub async fn job_cancel(job_id: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::JobCancel { job_id }).await?)
}

/// Start a Tinker run of `code` in `site`'s application context; replies with
/// the job to poll via [`job_status`].
#[tauri::command]
pub async fn run_tinker(site: String, code: String) -> Result<Response, GuiError> {
    finish(exchange(&Request::RunTinker { site, code }).await?)
}

// ── host helpers ───────────────────────────────────────────────────────────

fn validated_project_directory(path: String) -> Result<PathBuf, GuiError> {
    let path = PathBuf::from(path);
    if path.is_dir() {
        Ok(path)
    } else {
        Err(GuiError::internal(format!(
            "project path is not a directory: {}",
            path.display()
        )))
    }
}

/// Validate a project directory and delegate terminal launching to the active
/// OS implementation in `yerd-platform`.
#[tauri::command]
pub async fn open_terminal(path: String) -> Result<(), GuiError> {
    let path = validated_project_directory(path)?;
    yerd_platform::ActiveTerminalLauncher::new()
        .open_terminal(&path)
        .map_err(|error| GuiError::internal(error.to_string()))
}

/// An IDE available to the current host, returned to the site details sidebar.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdeOption {
    /// Stable identifier used by the site details action.
    pub id: String,
    /// User-facing IDE name.
    pub label: String,
}

/// The most recent host detection, so a launch never re-scans and the resolved
/// launch paths stay host-side (the webview only ever sees ids and labels).
/// `static Mutex` precedent: `DAEMON_REG_LOCK` in `autostart.rs`.
static DETECTED_IDES: Mutex<Option<Vec<DetectedIde>>> = Mutex::new(None);

/// A poisoned cache still holds a usable detection, so recover rather than
/// propagate: this is a memo, not a correctness boundary.
fn detected_ides_guard() -> MutexGuard<'static, Option<Vec<DetectedIde>>> {
    DETECTED_IDES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Detect off the async runtime and refresh the host-side cache.
async fn detect_ides() -> Result<Vec<DetectedIde>, GuiError> {
    let ides = tokio::task::spawn_blocking(|| yerd_platform::ActiveIdeLauncher::new().detect())
        .await
        .map_err(|error| GuiError::internal(format!("detecting IDEs failed: {error}")))?;
    *detected_ides_guard() = Some(ides.clone());
    Ok(ides)
}

/// List supported IDE launchers detected on this host, best first. Re-detects
/// on every call, which is what makes the Settings "Rescan" button work.
#[tauri::command]
pub async fn get_installed_ides() -> Result<Vec<IdeOption>, GuiError> {
    Ok(ide_options(&detect_ides().await?))
}

fn ide_options(ides: &[DetectedIde]) -> Vec<IdeOption> {
    ides.iter()
        .map(|ide| IdeOption {
            id: ide.id.to_owned(),
            label: ide.display_name.to_owned(),
        })
        .collect()
}

/// The document root the daemon holds for `name`.
fn resolve_site_root(sites: &[SiteEntry], name: &str) -> Option<PathBuf> {
    sites
        .iter()
        .find(|entry| entry.site.name() == name)
        .map(|entry| entry.site.document_root().to_path_buf())
}

/// Resolve the daemon-owned document root for a site the webview named.
///
/// The webview never supplies a directory: it names a site, and the daemon's own
/// answer decides which path is opened, so an arbitrary host directory can no
/// longer be handed to an editor. Stale per-site overrides are pruned from the
/// same answer, but only once the requested site is found in it - a daemon
/// mid-restart replying with an empty list must not wipe every stored override.
async fn site_root_for_editor(site: &str) -> Result<PathBuf, GuiError> {
    let response = finish(exchange_timeout(&Request::ListSites, PROBE_TIMEOUT).await?)?;
    let Response::Sites { sites } = response else {
        return Err(GuiError::internal(
            "unexpected daemon reply while resolving the site folder",
        ));
    };
    let root = resolve_site_root(&sites, site)
        .ok_or_else(|| GuiError::internal(format!("unknown site: {site}")))?;
    let known: Vec<String> = sites
        .iter()
        .map(|entry| entry.site.name().to_owned())
        .collect();
    crate::autostart::prune_site_ide_overrides(&known);
    Ok(root)
}

/// User-facing name for an IDE id, falling back to the raw id when this build
/// has no spec row for it (a preference written by a newer Yerd).
fn ide_display_name(id: &str) -> String {
    yerd_platform::pure::ide_spec::spec_for(id)
        .map_or_else(|| id.to_owned(), |spec| spec.display_name.to_owned())
}

/// Launch `id` from an already-detected list; an id that was not detected is a
/// typed "not installed" failure rather than a fresh host scan.
fn launch_ide(
    launcher: &impl IdeLauncher,
    detected: &[DetectedIde],
    id: &str,
    root: &Path,
) -> Result<(), PlatformError> {
    let ide = detected
        .iter()
        .find(|ide| ide.id == id)
        .ok_or_else(|| PlatformError::Ide {
            reason: IdeErrorReason::NotInstalled(ide_display_name(id)),
        })?;
    launcher.launch(ide, root)
}

/// Hand a resolved site root to the host's default folder handler.
fn open_root(opener: &impl SystemOpener, root: &Path) -> Result<(), GuiError> {
    opener
        .open_path(root)
        .map_err(|error| GuiError::internal(error.to_string()))
}

/// Open a site's folder with the host's default application. The platform
/// abstraction handles KDE's native opener before generic XDG fallbacks and
/// keeps site paths outside the frontend opener scope working.
#[tauri::command]
pub async fn open_in_default(site: String) -> Result<(), GuiError> {
    let root = site_root_for_editor(&site).await?;
    tokio::task::spawn_blocking(move || open_root(&yerd_platform::ActiveSystemOpener::new(), &root))
        .await
        .map_err(|error| GuiError::internal(format!("opening the site folder failed: {error}")))?
}

/// Open a site's folder in a selected, host-detected IDE.
#[tauri::command]
pub async fn open_in_ide(site: String, ide: String) -> Result<(), GuiError> {
    let root = site_root_for_editor(&site).await?;
    let cached = detected_ides_guard().clone();
    let detected = match cached {
        Some(detected) => detected,
        None => detect_ides().await?,
    };
    tokio::task::spawn_blocking(move || {
        launch_ide(
            &yerd_platform::ActiveIdeLauncher::new(),
            &detected,
            &ide,
            &root,
        )
    })
    .await
    .map_err(|error| GuiError::internal(format!("opening the editor failed: {error}")))?
    .map_err(|error| GuiError::internal(error.to_string()))
}

/// Persist a mail attachment into the app cache and return its absolute path.
///
/// The OS opener cannot open a `data:` URL as a document, so the frontend sends
/// the attachment as standard base64; we decode and write the file here, then
/// the GUI opens the returned path. Keeping base64 until this boundary avoids
/// shipping a large `number[]` through the webview IPC JSON path.
#[tauri::command]
pub async fn save_mail_attachment(
    app: tauri::AppHandle,
    filename: String,
    data: String,
) -> Result<String, GuiError> {
    let bytes = base64_decode(&data)?;
    let dir = mail_attachments_dir(&app)?;
    std::fs::create_dir_all(&dir)
        .map_err(|e| GuiError::internal(format!("could not create attachment cache: {e}")))?;
    purge_stale_mail_attachments(&dir);

    let path = write_mail_attachment_file(&dir, &safe_attachment_filename(&filename), &bytes)?;
    Ok(path.to_string_lossy().into_owned())
}

fn mail_attachments_dir(app: &tauri::AppHandle) -> Result<PathBuf, GuiError> {
    let mut dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| GuiError::internal(format!("could not locate cache directory: {e}")))?;
    dir.push("mail-attachments");
    Ok(dir)
}

fn clear_mail_attachment_cache(app: &tauri::AppHandle) {
    if let Ok(dir) = mail_attachments_dir(app) {
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn purge_stale_mail_attachments(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let Ok(modified) = meta.modified() else {
            continue;
        };
        let Ok(age) = now.duration_since(modified) else {
            continue;
        };
        if age > MAIL_ATTACHMENT_MAX_AGE {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Create `{stamp}-{name}` (or `{stamp}-{n}-{name}` on collision) with
/// `create_new` so two saves in the same millisecond cannot truncate each other.
fn write_mail_attachment_file(
    dir: &Path,
    safe_name: &str,
    bytes: &[u8],
) -> Result<PathBuf, GuiError> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| GuiError::internal(format!("system clock error: {e}")))?
        .as_millis();

    for attempt in 0u32..1000 {
        let file_name = if attempt == 0 {
            format!("{stamp}-{safe_name}")
        } else {
            format!("{stamp}-{attempt}-{safe_name}")
        };
        let path = dir.join(&file_name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                if let Err(e) = file.write_all(bytes) {
                    drop(file);
                    let _ = std::fs::remove_file(&path);
                    return Err(GuiError::internal(format!(
                        "could not write attachment: {e}"
                    )));
                }
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(GuiError::internal(format!(
                    "could not write attachment: {e}"
                )));
            }
        }
    }
    Err(GuiError::internal(
        "could not write attachment: too many name collisions",
    ))
}

/// Standard (padded) base64 decode for attachment payloads.
///
/// Kept local to avoid a new dependency for this one host helper (mirrors the
/// encoder in `yerd-mail`'s MIME path).
fn base64_decode(input: &str) -> Result<Vec<u8>, GuiError> {
    let raw = input.as_bytes();
    if raw.len() % 4 != 0 {
        return Err(invalid_base64());
    }
    let mut out = Vec::with_capacity(raw.len() / 4 * 3);
    let quartets = raw.len() / 4;
    for (i, chunk) in raw.chunks_exact(4).enumerate() {
        decode_quartet(chunk, i + 1 == quartets, &mut out)?;
    }
    Ok(out)
}

fn invalid_base64() -> GuiError {
    GuiError::internal("attachment data is not valid base64")
}

fn base64_sextet(c: u8) -> Result<u8, GuiError> {
    match c {
        b'A'..=b'Z' => Ok(c - b'A'),
        b'a'..=b'z' => Ok(c - b'a' + 26),
        b'0'..=b'9' => Ok(c - b'0' + 52),
        b'+' => Ok(62),
        b'/' => Ok(63),
        _ => Err(invalid_base64()),
    }
}

/// Decode one four-character group into `out`. `=` padding may only end the
/// `is_last` group, and a padded third character needs a padded fourth.
fn decode_quartet(chunk: &[u8], is_last: bool, out: &mut Vec<u8>) -> Result<(), GuiError> {
    let [c0, c1, c2, c3] = <[u8; 4]>::try_from(chunk).map_err(|_| invalid_base64())?;
    let pad2 = c2 == b'=';
    let pad3 = c3 == b'=';
    if pad2 && !pad3 {
        return Err(invalid_base64());
    }
    if (pad2 || pad3) && !is_last {
        return Err(invalid_base64());
    }
    let s0 = base64_sextet(c0)?;
    let s1 = base64_sextet(c1)?;
    let s2 = if pad2 { 0 } else { base64_sextet(c2)? };
    let s3 = if pad3 { 0 } else { base64_sextet(c3)? };
    let n = (u32::from(s0) << 18) | (u32::from(s1) << 12) | (u32::from(s2) << 6) | u32::from(s3);
    out.push(((n >> 16) & 0xff) as u8);
    if !pad2 {
        out.push(((n >> 8) & 0xff) as u8);
    }
    if !pad3 {
        out.push((n & 0xff) as u8);
    }
    Ok(())
}

fn safe_attachment_filename(name: &str) -> String {
    let candidate = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("attachment")
        .trim();
    let filtered: String = candidate
        .chars()
        .map(|c| match c {
            ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    if filtered.is_empty() {
        "attachment".to_owned()
    } else {
        filtered
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    use yerd_platform::{FakeIdeLauncher, FakeSystemOpener, LaunchTarget};

    #[test]
    fn qr_svg_renders_an_svg_document() {
        let svg = qr_svg_of("http://192.168.1.4:7400").unwrap();
        assert!(svg.contains("<svg"), "{svg}");
        assert!(svg.contains("#000000"));
        assert!(svg.contains("#ffffff"));
    }

    fn detected(id: &'static str, display_name: &'static str) -> DetectedIde {
        DetectedIde {
            id,
            display_name,
            launch: LaunchTarget::Cli(PathBuf::from(format!("/usr/bin/{id}"))),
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
        }
    }

    #[test]
    fn xdebug_timeout_outlasts_the_daemon_deadline() {
        assert!(XDEBUG_TIMEOUT > Duration::from_secs(90));
        assert!(XDEBUG_TIMEOUT > PROBE_TIMEOUT);
    }

    #[test]
    fn list_php_timeout_is_bounded_but_generous() {
        assert_eq!(LIST_PHP_TIMEOUT, Duration::from_secs(30));
        assert!(LIST_PHP_TIMEOUT > PROBE_TIMEOUT);
        assert!(LIST_PHP_TIMEOUT < XDEBUG_TIMEOUT);
    }

    #[test]
    fn ide_options_preserve_wire_and_display_names() {
        let options = ide_options(&[
            detected("vscode", "VS Code"),
            detected("phpstorm", "PhpStorm"),
        ]);
        assert_eq!(options.len(), 2);
        assert_eq!(options[0].id, "vscode");
        assert_eq!(options[0].label, "VS Code");
        assert_eq!(options[1].id, "phpstorm");
        assert_eq!(options[1].label, "PhpStorm");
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
    fn launch_ide_dispatches_to_the_requested_detected_editor() {
        let launcher = FakeIdeLauncher::new(vec![]);
        let detected = [detected("phpstorm", "PhpStorm"), detected("zed", "Zed")];

        launch_ide(&launcher, &detected, "zed", Path::new("/srv/blog")).expect("launch succeeds");

        assert_eq!(
            launcher.launches(),
            vec![("zed".to_owned(), PathBuf::from("/srv/blog"))]
        );
    }

    #[test]
    fn launch_ide_rejects_an_undetected_id_with_its_display_name() {
        let launcher = FakeIdeLauncher::new(vec![]);

        let error = launch_ide(&launcher, &[], "phpstorm", Path::new("/srv/blog"))
            .expect_err("undetected id fails");
        assert!(error.to_string().contains("PhpStorm is not installed"));

        let unknown = launch_ide(&launcher, &[], "not-an-editor", Path::new("/srv/blog"))
            .expect_err("unknown id fails");
        assert!(unknown
            .to_string()
            .contains("not-an-editor is not installed"));
        assert!(launcher.launches().is_empty());
    }

    #[test]
    fn launch_ide_propagates_a_launcher_failure() {
        let launcher = FakeIdeLauncher::failing(vec![], std::io::ErrorKind::PermissionDenied);
        let detected = [detected("zed", "Zed")];

        let error = launch_ide(&launcher, &detected, "zed", Path::new("/srv/blog"))
            .expect_err("launcher failure propagates");
        assert!(error.to_string().contains("Zed"));
    }

    #[test]
    fn open_root_maps_an_opener_failure_to_a_typed_gui_error() {
        let opener = FakeSystemOpener::new();
        open_root(&opener, Path::new("/srv/blog")).expect("open succeeds");
        assert_eq!(opener.opened(), vec![PathBuf::from("/srv/blog")]);

        let failing = FakeSystemOpener::failing(std::io::ErrorKind::NotFound);
        let error = open_root(&failing, Path::new("/srv/blog")).expect_err("open fails");
        assert_eq!(error.code, "internal");
        assert!(error.message.contains("fake-opener"));
    }

    #[test]
    fn finish_passes_success_through() {
        match finish(Response::Ok) {
            Ok(Response::Ok) => {}
            other => panic!("expected Ok(Response::Ok), got {other:?}"),
        }
        match finish(Response::Sites { sites: vec![] }) {
            Ok(Response::Sites { sites }) => assert!(sites.is_empty()),
            other => panic!("expected Sites, got {other:?}"),
        }
    }

    #[test]
    fn finish_maps_daemon_error_to_gui_error() {
        let err = finish(Response::Error {
            code: ErrorCode::NotFound,
            message: "no such site".to_owned(),
        })
        .unwrap_err();
        assert_eq!(err.code, "not_found");
        assert_eq!(err.message, "no such site");
    }

    #[test]
    fn validated_project_directory_accepts_directories() {
        let directory = tempfile::tempdir().expect("tempdir");
        assert_eq!(
            validated_project_directory(directory.path().display().to_string()).unwrap(),
            directory.path()
        );
    }

    #[test]
    fn validated_project_directory_rejects_non_directories() {
        let err = validated_project_directory("/path/that/does/not/exist".to_owned())
            .expect_err("missing path must be rejected");
        assert_eq!(
            err.message,
            "project path is not a directory: /path/that/does/not/exist"
        );
    }

    #[test]
    fn selectable_tld_rejects_unsafe_and_public_labels() {
        for raw in [
            "com", "a;b", "a\"b", "a b", "local", "dev.test", "", "123", "0x1f",
        ] {
            let err = selectable_tld(raw).expect_err(raw);
            assert_eq!(err.code, "invalid_setting", "{raw}");
        }
    }

    #[test]
    fn selectable_tld_lowercases_a_private_label() {
        assert_eq!(selectable_tld("Yerd").unwrap().as_str(), "yerd");
    }

    #[test]
    fn code_str_renders_tld_elevation_required() {
        assert_eq!(
            code_str(&ErrorCode::TldElevationRequired),
            "tld_elevation_required"
        );
    }

    #[test]
    fn code_str_renders_snake_case_for_every_known_variant() {
        assert_eq!(code_str(&ErrorCode::NotFound), "not_found");
        assert_eq!(code_str(&ErrorCode::AlreadyExists), "already_exists");
        assert_eq!(code_str(&ErrorCode::InvalidPath), "invalid_path");
        assert_eq!(code_str(&ErrorCode::Internal), "internal");
    }

    #[test]
    fn safe_attachment_filename_strips_path_and_unsafe_chars() {
        let cases = [
            ("invoice.pdf", "invoice.pdf"),
            ("../../etc/passwd", "passwd"),
            (r"C:\Temp\report.pdf", "report.pdf"),
            ("bad:name*.pdf", "bad_name_.pdf"),
            ("   ", "attachment"),
            ("", "attachment"),
            ("ok name.docx", "ok name.docx"),
        ];
        for (input, expected) in cases {
            assert_eq!(safe_attachment_filename(input), expected, "input={input:?}");
        }
    }

    #[test]
    fn base64_decode_matches_known_vectors() {
        assert_eq!(base64_decode("").unwrap(), b"");
        assert_eq!(base64_decode("Zg==").unwrap(), b"f");
        assert_eq!(base64_decode("Zm8=").unwrap(), b"fo");
        assert_eq!(base64_decode("Zm9v").unwrap(), b"foo");
        assert_eq!(base64_decode("Zm9vYmFy").unwrap(), b"foobar");
    }

    #[test]
    fn base64_decode_rejects_invalid_input() {
        assert!(base64_decode("Zg").is_err());
        assert!(base64_decode("!!!!").is_err());
        assert!(base64_decode("Zm9v====").is_err());
        assert!(
            base64_decode("Zg==Zm8=").is_err(),
            "padding must only appear on the final quartet"
        );
    }

    #[test]
    fn write_mail_attachment_file_uses_unique_names_on_collision() {
        let dir = tempfile::tempdir().expect("tempdir");
        let first = write_mail_attachment_file(dir.path(), "a.txt", b"one").expect("first write");
        let second = write_mail_attachment_file(dir.path(), "a.txt", b"two").expect("second write");
        assert_ne!(first, second);
        assert_eq!(std::fs::read(&first).expect("read first"), b"one");
        assert_eq!(std::fs::read(&second).expect("read second"), b"two");
    }
}
