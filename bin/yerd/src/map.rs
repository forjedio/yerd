//! Pure command→request mapping and response→output rendering.
//!
//! Both directions are I/O-free and unit-tested: `to_request` validates
//! arguments client-side (so a bad name/version is a clean usage error before
//! any connect), and `render` turns a [`Response`] into stdout/stderr text and
//! an exit code.

use std::fmt::Write as _;

use yerd_core::tunnel_provider::TunnelProvider;
use yerd_core::{PhpVersion, Site, SiteKind};
use yerd_ipc::{
    Channel, CloudflaredStatus, Diagnosis, FixReport, PhpPoolStatus, PoolRunState, PortStatus,
    Request, Response, ServiceAvailability, ServiceRunState, ServiceStatus, Severity, SiteEntry,
    StatusReport, ToolStatus, TunnelInfo, TunnelKind, TunnelRunState, UpdateSource,
};

use crate::cli::{
    Command, DbAction, DbSnapshotAction, MailAction, NgrokAction, S3Action, ServiceAction,
    TunnelAction, TunnelProviderArg, ZrokAction,
};
use crate::error::ClientError;
use crate::i18n::{column_width, padded_cell};

/// Map a parsed [`Command`] to the wire [`Request`], validating site names and
/// PHP versions client-side.
#[allow(clippy::too_many_lines)]
pub fn to_request(cmd: &Command) -> Result<Request, ClientError> {
    Ok(match cmd {
        Command::Ping => Request::Ping,
        Command::Sites => Request::ListSites,
        Command::Park { path } => Request::Park { path: path.clone() },
        Command::Unlink { name } => {
            validate_name(name)?;
            Request::Unlink { name: name.clone() }
        }
        Command::Unpark { path } => Request::Unpark {
            path: path.to_string_lossy().into_owned(),
        },
        Command::Use {
            first,
            version,
            default,
        } => use_request(first, version.as_deref(), *default)?,
        Command::Set {
            target:
                crate::cli::SetTarget::Php {
                    setting,
                    value,
                    only,
                },
        } => {
            validate_php_setting(setting, Some(value))?;
            php_settings_request(setting, value.clone(), only.as_deref())?
        }
        Command::Unset {
            target: crate::cli::UnsetTarget::Php { setting, only },
        } => {
            validate_php_setting(setting, None)?;
            php_settings_request(setting, String::new(), only.as_deref())?
        }
        Command::Php {
            action: crate::cli::PhpAction::Ext { action },
        } => php_ext_to_request(action)?,
        Command::Php {
            action: crate::cli::PhpAction::Ini { action },
        } => php_ini_to_request(action)?,
        Command::Php {
            action: crate::cli::PhpAction::Pool { action },
        } => php_pool_to_request(action)?,
        Command::Php {
            action: crate::cli::PhpAction::Logs { version, lines },
        } => Request::PhpLogs {
            version: parse_php(version)?,
            lines: *lines,
        },
        Command::Install {
            target: crate::cli::InstallTarget::Php { version, legacy },
        } => install_php_request(version, *legacy)?,
        Command::Install {
            target: crate::cli::InstallTarget::Tool { id, version },
        } => install_tool_request(id, version.as_deref())?,
        Command::Restart {
            target: crate::cli::RestartTarget::Php { version },
        } => restart_php_request(version.as_deref())?,
        Command::Restart {
            target: crate::cli::RestartTarget::Daemon,
        } => Request::RestartDaemon,
        Command::Uninstall {
            target: Some(crate::cli::UninstallTarget::Php { version }),
            ..
        } => Request::UninstallPhp {
            version: parse_php(version)?,
        },
        Command::Uninstall {
            target: Some(crate::cli::UninstallTarget::Tool { id }),
            ..
        } => Request::UninstallTool { tool: id.clone() },
        Command::Uninstall { target: None, .. } => {
            return Err(ClientError::Usage(
                "full uninstall is handled locally, not over IPC".to_owned(),
            ));
        }
        Command::Tools => Request::ListTools,
        Command::Node { action } => node_request(action)?,
        Command::List {
            target: crate::cli::ListTarget::Php { check, available },
        } => list_php_request(*check, *available),
        Command::List {
            target: crate::cli::ListTarget::Parked,
        } => Request::ListParked,
        Command::Update {
            target: Some(crate::cli::UpdateTarget::Php { version }),
            yes,
            edge,
            stable,
            force,
        } => update_php_request(version.as_deref(), [*yes, *edge, *stable, *force])?,
        Command::Update {
            target: None,
            edge,
            stable,
            ..
        } => Request::CheckUpdate {
            channel: channel_from_flags(*edge, *stable),
        },
        Command::Services => Request::ListServices,
        Command::Service { action } => service_override_to_request(action)?,
        Command::Domain { action } => domain_request(action)?,
        Command::Proxy { action } => proxy_request(action)?,
        Command::Route { action } => route_request(action)?,
        Command::Header { action } => header_request(action)?,
        Command::Processes { action } => crate::processes_cmd::processes_request(action)?,
        Command::Tunnel { action } => tunnel_request(action)?,
        Command::Db { action } => db_request(action),
        Command::Adminer { action } => adminer_request(action),
        Command::S3 { action } => s3_request(action),
        Command::Mail { action } => mail_request(action),
        // `lan status` is normally intercepted in `run()` for a LAN-focused
        // view; this arm keeps the mapping total and shares `Status`.
        Command::Status
        | Command::Lan {
            action: crate::cli::LanAction::Status,
        } => Request::Status,
        Command::Doctor { action: None } => Request::Diagnose,
        Command::Doctor {
            action: Some(crate::cli::DoctorAction::Fix),
        } => Request::DoctorFix,
        Command::Secure { name } => {
            validate_name(name)?;
            Request::SetSecure {
                name: name.clone(),
                secure: true,
            }
        }
        Command::Unsecure { name } => {
            validate_name(name)?;
            Request::SetSecure {
                name: name.clone(),
                secure: false,
            }
        }
        Command::Root { name, path, auto } => {
            validate_name(name)?;
            Request::SetWebRoot {
                name: name.clone(),
                path: path.clone().filter(|_| !*auto),
            }
        }
        Command::FrontController { name, state } => {
            validate_name(name)?;
            Request::SetFrontController {
                name: name.clone(),
                enabled: state.is_on(),
            }
        }
        Command::Elevate { .. } | Command::Unelevate { .. } => {
            return Err(ClientError::Usage(
                "elevate/unelevate are handled locally, not over IPC".to_owned(),
            ));
        }
        Command::Tld { .. } => {
            return Err(ClientError::Usage(
                "tld is handled locally, not over IPC".to_owned(),
            ));
        }
        Command::Path { .. } => {
            return Err(ClientError::Usage(
                "path is handled locally, not over IPC".to_owned(),
            ));
        }
        Command::Daemon { .. } => {
            return Err(ClientError::Usage(
                "daemon is handled locally, not over IPC".to_owned(),
            ));
        }
        Command::Coverage { .. } => {
            return Err(ClientError::Usage(
                "coverage is handled locally, not over IPC".to_owned(),
            ));
        }
        Command::Exec { .. } => {
            return Err(ClientError::Usage(
                "exec is handled locally, not over IPC".to_owned(),
            ));
        }
        Command::Which { .. } => {
            return Err(ClientError::Usage(
                "which is handled locally, not over IPC".to_owned(),
            ));
        }
        Command::Tinker { .. } => {
            return Err(ClientError::Usage(
                "tinker streams a job, not a single IPC exchange".to_owned(),
            ));
        }
        Command::Edit { .. } | Command::Term { .. } => {
            return Err(ClientError::Usage(
                "edit and term are handled locally, not over IPC".to_owned(),
            ));
        }
        Command::Mcp => {
            return Err(ClientError::Usage(
                "mcp runs its own protocol loop, not a single IPC exchange".to_owned(),
            ));
        }
        Command::Init { .. } => {
            return Err(ClientError::Usage(
                "init is handled locally, not over IPC".to_owned(),
            ));
        }
        Command::Migrate { .. } => {
            return Err(ClientError::Usage(
                "migrate is handled locally, not over IPC".to_owned(),
            ));
        }
        Command::Worktree { .. } => {
            return Err(ClientError::Usage(
                "worktree finds its folder and site locally".to_owned(),
            ));
        }
        Command::Link { .. } => {
            return Err(ClientError::Usage(
                "link is handled locally, not over IPC".to_owned(),
            ));
        }
        Command::Lan {
            action: crate::cli::LanAction::Enable,
        } => Request::SetLanEnabled { enabled: true },
        Command::Lan {
            action: crate::cli::LanAction::Disable,
        } => Request::SetLanEnabled { enabled: false },
        Command::Lan {
            action: crate::cli::LanAction::Open { site },
        } => Request::SetSiteLan {
            site: site.clone(),
            open: true,
        },
        Command::Lan {
            action: crate::cli::LanAction::Close { site },
        } => Request::SetSiteLan {
            site: site.clone(),
            open: false,
        },
        Command::RemoteSetup => Request::MintRemoteSetupCode,
        Command::Language { language } => language_request(*language).ok_or_else(|| {
            ClientError::Usage("language without an argument is handled locally".to_owned())
        })?,
        Command::Network {
            action: crate::cli::NetworkAction::Proxy { action },
        } => network_proxy_request(action),
        Command::Xdebug { action } => xdebug_request(action)?,
        Command::LaravelRust { action } => laravel_rust_request(action)?,
        Command::LaravelGo { action } => laravel_go_request(action)?,
    })
}

/// `yerd use <version>` sets the default PHP (never a legacy one); `yerd use
/// <site> <version>` pins a site's PHP.
fn use_request(first: &str, version: Option<&str>, default: bool) -> Result<Request, ClientError> {
    if default {
        if first.parse::<PhpVersion>().is_ok() {
            return Err(ClientError::Usage(crate::t!(
                "cli-map-use-default-needs-site",
                version = first
            )));
        }
        validate_name(first)?;
        return Ok(Request::ClearPhp {
            name: first.to_owned(),
        });
    }
    let Some(version) = version else {
        let version = parse_php(first)?;
        if version.is_legacy() {
            return Err(ClientError::Usage(crate::t!(
                "cli-map-php-legacy-not-default",
                version = version.to_string()
            )));
        }
        return Ok(Request::SetDefaultPhp { version });
    };
    validate_name(first)?;
    Ok(Request::SetPhp {
        name: first.to_owned(),
        version: parse_php(version)?,
    })
}

/// Set one PHP setting globally, or for the `only` version.
fn php_settings_request(
    setting: &str,
    value: String,
    only: Option<&str>,
) -> Result<Request, ClientError> {
    let settings = std::collections::BTreeMap::from([(setting.to_owned(), value)]);
    Ok(match only {
        Some(v) => Request::SetPhpVersionSettings {
            version: parse_php(v)?,
            settings,
        },
        None => Request::SetPhpSettings { settings },
    })
}

fn install_php_request(version: &str, legacy: bool) -> Result<Request, ClientError> {
    let parsed = parse_php(version)?;
    if parsed.is_legacy() && !legacy {
        return Err(ClientError::Usage(crate::t!(
            "cli-map-php-legacy-needs-flag",
            version = parsed.to_string()
        )));
    }
    Ok(Request::InstallPhp {
        version: parsed,
        confirm_legacy: legacy,
    })
}

/// `yerd install <tool> [version]`: only Node takes a version.
fn install_tool_request(id: &str, version: Option<&str>) -> Result<Request, ClientError> {
    match version {
        None => Ok(Request::InstallTool {
            tool: id.to_owned(),
        }),
        Some(version) if id == "node" => {
            yerd_core::node::validate_selector(version).map_err(ClientError::Usage)?;
            Ok(Request::InstallNode {
                version: version.to_owned(),
            })
        }
        Some(_) => Err(ClientError::Usage(crate::t!(
            "cli-map-tool-version-node-only"
        ))),
    }
}

fn restart_php_request(version: Option<&str>) -> Result<Request, ClientError> {
    Ok(match version {
        Some(v) => Request::RestartPhp {
            version: parse_php(v)?,
        },
        None => Request::RestartAllPhp,
    })
}

/// Map a `yerd node <action>` to its wire request; `list` is handled locally.
fn node_request(action: &crate::cli::NodeAction) -> Result<Request, ClientError> {
    use crate::cli::NodeAction;
    match action {
        NodeAction::Use { version, site } => {
            yerd_core::node::validate_selector(version).map_err(ClientError::Usage)?;
            if let Some(site) = site {
                validate_name(site)?;
            }
            Ok(Request::SetNodeVersion {
                version: version.clone(),
                site: site.clone(),
            })
        }
        NodeAction::Unset { site } => {
            validate_name(site)?;
            Ok(Request::ClearNodeVersion { site: site.clone() })
        }
        NodeAction::Uninstall { version } => {
            if yerd_core::node::numeric_selector(version).map_or(true, |p| p.len() != 3) {
                return Err(ClientError::Usage(crate::t!(
                    "cli-map-node-exact-version",
                    version = format!("{version:?}")
                )));
            }
            Ok(Request::UninstallNode {
                version: version.clone(),
            })
        }
        NodeAction::List => Err(ClientError::Usage(
            "Node listing is handled locally".to_owned(),
        )),
    }
}

fn list_php_request(check: bool, available: bool) -> Request {
    if available {
        Request::AvailablePhp
    } else if check {
        Request::CheckPhpUpdates
    } else {
        Request::ListPhp
    }
}

/// `yerd update php [version]`, which takes none of the self-update `flags`.
fn update_php_request(version: Option<&str>, flags: [bool; 4]) -> Result<Request, ClientError> {
    if flags.contains(&true) {
        return Err(ClientError::Usage(crate::t!("cli-map-update-php-no-flags")));
    }
    Ok(Request::UpdatePhp {
        version: version.map(parse_php).transpose()?,
    })
}

fn mail_request(action: &MailAction) -> Request {
    match action {
        MailAction::List => Request::ListMails,
        MailAction::Show { id } => Request::GetMail { id: id.clone() },
        MailAction::Clear => Request::ClearMails,
    }
}

/// Map a `yerd adminer <action>` to its wire request. `domain` with no value
/// reads the current domain from `ListTools`.
#[must_use]
pub fn adminer_request(action: &crate::cli::AdminerAction) -> Request {
    use crate::cli::AdminerAction;
    match action {
        AdminerAction::Open { service, database } => Request::OpenAdminer {
            service: service.clone(),
            database: database.clone(),
        },
        AdminerAction::Domain {
            domain: Some(domain),
        } => Request::SetWebToolDomain {
            tool: "adminer".to_owned(),
            domain: domain.clone(),
        },
        AdminerAction::Domain { domain: None } => Request::ListTools,
    }
}

/// The request `yerd language [<lang>]` sends: `SetLanguage` with an argument,
/// none without one (the current language is read locally).
#[must_use]
pub fn language_request(arg: Option<crate::cli::LanguageArg>) -> Option<Request> {
    arg.map(|l| Request::SetLanguage {
        language: l.language(),
    })
}

/// Map a `yerd laravel-go <action>` to its wire request.
fn laravel_go_request(action: &crate::cli::LaravelGoAction) -> Result<Request, ClientError> {
    use crate::cli::LaravelGoAction;
    Ok(match action {
        LaravelGoAction::On { site } | LaravelGoAction::Off { site } => {
            validate_name(site)?;
            Request::SetLaravelGoServer {
                site: site.clone(),
                enabled: matches!(action, LaravelGoAction::On { .. }),
            }
        }
        LaravelGoAction::Status { site } => {
            validate_name(site)?;
            Request::LaravelGoStatus { site: site.clone() }
        }
        LaravelGoAction::New { .. } => {
            return Err(ClientError::Usage(
                "laravel-go new is handled locally, not over IPC".to_owned(),
            ));
        }
    })
}

/// Map a `yerd laravel-rust <action>` to its wire request.
fn laravel_rust_request(action: &crate::cli::LaravelRustAction) -> Result<Request, ClientError> {
    use crate::cli::LaravelRustAction;
    Ok(match action {
        LaravelRustAction::On { site } | LaravelRustAction::Off { site } => {
            validate_name(site)?;
            Request::SetLaravelRustServer {
                site: site.clone(),
                enabled: matches!(action, LaravelRustAction::On { .. }),
            }
        }
        LaravelRustAction::Status { site } => {
            validate_name(site)?;
            Request::LaravelRustStatus { site: site.clone() }
        }
        LaravelRustAction::New { .. } => {
            return Err(ClientError::Usage(
                "laravel-rust new is handled locally, not over IPC".to_owned(),
            ));
        }
    })
}

/// The PHP version sent in a Laravel Rust or Go `CreateSite`. The daemon
/// ignores it for those frameworks and registers the site with the configured default PHP,
/// so the CLI needs no status round-trip to learn the default.
pub const LARAVEL_RUST_UNUSED_PHP: PhpVersion = PhpVersion::new(8, 4);

/// The usage error for a `yerd laravel-rust new` name the Laravel CLI or Yerd
/// would refuse, so it is reported before anything is sent to the daemon.
/// The wording matches the daemon's own check.
#[must_use]
pub fn laravel_rust_name_error(name: &str) -> Option<String> {
    yerd_core::laravel_rust::app_name_error(name)
}

/// The usage error for a `yerd laravel-go new` name the Laravel CLI or Yerd
/// would refuse, matching the daemon's own check.
#[must_use]
pub fn laravel_go_name_error(name: &str) -> Option<String> {
    yerd_core::laravel_go::app_name_error(name)
}

fn wire_database(database: crate::cli::DatabaseArg) -> yerd_ipc::LaravelRustDatabase {
    use crate::cli::DatabaseArg;
    match database {
        DatabaseArg::Sqlite => yerd_ipc::LaravelRustDatabase::Sqlite,
        DatabaseArg::Postgres => yerd_ipc::LaravelRustDatabase::Postgres,
        DatabaseArg::Mysql => yerd_ipc::LaravelRustDatabase::Mysql,
    }
}

/// The `CreateSite` request for `yerd laravel-go new`, creating `name` inside
/// `parent_dir`.
#[must_use]
pub fn laravel_go_create_request(
    name: &str,
    parent_dir: std::path::PathBuf,
    database: crate::cli::DatabaseArg,
    secure: bool,
) -> Request {
    Request::CreateSite {
        spec: yerd_ipc::CreateSiteSpec {
            name: name.to_owned(),
            parent_dir,
            php: LARAVEL_RUST_UNUSED_PHP,
            secure,
            framework: yerd_ipc::Framework::LaravelGo {
                options: yerd_ipc::LaravelGoOptions {
                    database: wire_database(database),
                },
            },
        },
    }
}

/// The `CreateSite` request for `yerd laravel-rust new`, creating `name`
/// inside `parent_dir`.
#[must_use]
pub fn laravel_rust_create_request(
    name: &str,
    parent_dir: std::path::PathBuf,
    database: crate::cli::DatabaseArg,
    secure: bool,
) -> Request {
    let database = wire_database(database);
    Request::CreateSite {
        spec: yerd_ipc::CreateSiteSpec {
            name: name.to_owned(),
            parent_dir,
            php: LARAVEL_RUST_UNUSED_PHP,
            secure,
            framework: yerd_ipc::Framework::LaravelRust {
                options: yerd_ipc::LaravelRustOptions { database },
            },
        },
    }
}

/// Map a `yerd xdebug <action>` to its wire request. `status` reads the state
/// from `ListPhp`; `on`/`off` without a version leave it to the daemon to pick
/// the default PHP.
fn xdebug_request(action: &crate::cli::XdebugAction) -> Result<Request, ClientError> {
    use crate::cli::XdebugAction;
    use yerd_core::{XdebugMode, XdebugStart};
    let version = |v: &Option<String>| v.as_deref().map(parse_php).transpose();
    Ok(match action {
        XdebugAction::Status => Request::ListPhp,
        XdebugAction::Off { version: v } => Request::SetXdebug {
            version: version(v)?,
            enabled: Some(false),
            modes: None,
            start: None,
        },
        XdebugAction::On {
            version: v,
            mode,
            trigger,
            always,
        } => {
            let modes = mode
                .as_ref()
                .map(|list| {
                    list.iter()
                        .map(|m| {
                            m.parse::<XdebugMode>()
                                .map_err(|e| ClientError::Usage(e.to_string()))
                        })
                        .collect::<Result<Vec<_>, _>>()
                })
                .transpose()?;
            let start = if *trigger {
                Some(XdebugStart::Trigger)
            } else if *always {
                Some(XdebugStart::Always)
            } else {
                None
            };
            Request::SetXdebug {
                version: version(v)?,
                enabled: Some(true),
                modes,
                start,
            }
        }
    })
}

/// Map a `yerd network proxy <action>` to its wire request. `set` sends an
/// empty HTTPS URL when `--https` is absent, which the daemon resolves to the
/// HTTP proxy; `system` and `off` keep the stored URLs.
fn network_proxy_request(action: &crate::cli::OutboundProxyAction) -> Request {
    use crate::cli::OutboundProxyAction as ProxyAction;
    use yerd_core::network::OutboundProxyMode;
    match action {
        ProxyAction::Status => Request::GetNetworkSettings,
        ProxyAction::Test => Request::TestNetwork,
        ProxyAction::Set {
            url,
            https,
            no_proxy,
        } => Request::SetNetworkSettings {
            mode: OutboundProxyMode::Manual,
            http_proxy: Some(url.clone()),
            https_proxy: Some(https.clone().unwrap_or_default()),
            no_proxy: no_proxy.clone(),
        },
        ProxyAction::System => Request::SetNetworkSettings {
            mode: OutboundProxyMode::System,
            http_proxy: None,
            https_proxy: None,
            no_proxy: None,
        },
        ProxyAction::Off => Request::SetNetworkSettings {
            mode: OutboundProxyMode::Off,
            http_proxy: None,
            https_proxy: None,
            no_proxy: None,
        },
    }
}

/// Human view of [`Response::NetworkSettings`]: the mode, the proxy in use
/// (redacted) with its source, and the bypass list.
fn format_network_settings(s: &yerd_ipc::NetworkSettings) -> String {
    let mut out = crate::t!("cli-map-network-mode", mode = s.mode.as_str());
    if s.http_proxy.is_some() || s.https_proxy.is_some() {
        let same = crate::t!("cli-map-network-same-as-http");
        let _ = write!(
            out,
            "\n{}",
            crate::t!(
                "cli-map-network-manual",
                http = s.http_proxy.as_deref().unwrap_or("-"),
                https = s.https_proxy.as_deref().unwrap_or(&same)
            )
        );
    }
    match &s.effective {
        Some(e) if e.http_proxy.is_some() || e.https_proxy.is_some() => {
            let direct = crate::t!("cli-map-network-direct");
            let _ = write!(
                out,
                "\n{}",
                crate::t!(
                    "cli-map-network-in-use",
                    http = e.http_proxy.as_deref().unwrap_or(&direct),
                    https = e.https_proxy.as_deref().unwrap_or(&direct),
                    source = e.source.label()
                )
            );
            let _ = write!(
                out,
                "\n{}",
                crate::t!("cli-map-network-bypass", list = e.bypass.join(", "))
            );
        }
        Some(_) => {
            let _ = write!(out, "\n{}", crate::t!("cli-map-network-in-use-direct"));
        }
        None => {}
    }
    if !s.no_proxy.is_empty() {
        let _ = write!(
            out,
            "\n{}",
            crate::t!("cli-map-network-your-bypass", list = s.no_proxy.join(", "))
        );
    }
    out
}

/// Human view of [`Response::NetworkTest`]; a failed test exits 1.
fn format_network_test(r: &yerd_ipc::NetworkTestResult) -> Rendered {
    let route = match &r.via {
        Some(via) => crate::t!("cli-map-network-via", via = via, source = r.source.label()),
        None => crate::t!("cli-map-network-direct"),
    };
    let status = r.status.map_or_else(String::new, |s| format!(" HTTP {s}"));
    if r.ok {
        Rendered::ok(format!("ok: {}{status} {route}", r.url))
    } else {
        let failed = crate::t!("cli-map-network-request-failed");
        let reason = r.error.as_deref().unwrap_or(&failed);
        Rendered::err(format!("failed: {}{status} {route}: {reason}", r.url))
    }
}

/// Map a `yerd service <action>` to its wire request. Service ids are passed
/// through verbatim - the daemon returns `NotFound` for an unknown id. The
/// `set`/`unset` arms are only ever reached through
/// [`service_override_to_request`], which runs the client-side pre-flight
/// first.
fn service_request(action: &ServiceAction) -> Request {
    match action {
        ServiceAction::Available => Request::AvailableServices,
        ServiceAction::Install { service, version } => Request::InstallService {
            service: service.clone(),
            version: version.clone(),
        },
        ServiceAction::ChangeVersion { service, version } => Request::ChangeServiceVersion {
            service: service.clone(),
            version: version.clone(),
        },
        ServiceAction::Update { service } => Request::UpdateService {
            service: service.clone(),
        },
        ServiceAction::Uninstall {
            service,
            version,
            purge,
        } => Request::UninstallService {
            service: service.clone(),
            version: version.clone(),
            purge: *purge,
        },
        ServiceAction::Start { service } => Request::StartService {
            service: service.clone(),
        },
        ServiceAction::Stop { service } => Request::StopService {
            service: service.clone(),
        },
        ServiceAction::Restart { service } => Request::RestartService {
            service: service.clone(),
        },
        ServiceAction::SetPort {
            service,
            port,
            native,
        } => Request::SetServicePort {
            service: service.clone(),
            port: *port,
            secondary: *native,
        },
        ServiceAction::Logs { service, lines } => Request::ServiceLogs {
            service: service.clone(),
            lines: *lines,
        },
        ServiceAction::Add {
            type_id,
            site,
            port,
            version,
            autostart,
        } => Request::AddService {
            type_id: type_id.clone(),
            site: site.clone(),
            port: *port,
            version: version.clone(),
            autostart: autostart.map(super::cli::OnOff::is_on),
        },
        ServiceAction::Remove { service, purge } => Request::RemoveService {
            service: service.clone(),
            purge: *purge,
        },
        ServiceAction::SetAutostart { service, state } => Request::SetServiceAutostart {
            service: service.clone(),
            enabled: state.is_on(),
        },
        ServiceAction::SetSite { service, site } => Request::SetServiceSite {
            service: service.clone(),
            site: site.clone(),
        },
        ServiceAction::Set {
            service,
            key,
            value,
        } => Request::SetServiceOverrides {
            service: service.clone(),
            overrides: std::collections::BTreeMap::from([(key.clone(), value.clone())]),
        },
        ServiceAction::Unset { service, key } => Request::SetServiceOverrides {
            service: service.clone(),
            overrides: std::collections::BTreeMap::from([(key.clone(), String::new())]),
        },
        ServiceAction::Overrides { service } => Request::ServiceOverrides {
            service: service.clone(),
        },
    }
}

/// Validate a `yerd service set|unset` override client-side so a bad argument
/// fails before connect, then map it like every other service action. The
/// pre-flight lives here because [`service_request`] is infallible; the daemon
/// re-validates (it is the authority) and refuses the same cases.
fn service_override_to_request(action: &ServiceAction) -> Result<Request, ClientError> {
    let (service, key, value) = match action {
        ServiceAction::Set {
            service,
            key,
            value,
        } => (service, key, Some(value.as_str())),
        ServiceAction::Unset { service, key } => (service, key, None),
        other => return Ok(service_request(other)),
    };
    let type_id = service
        .split_once(':')
        .map_or(service.as_str(), |(ty, _)| ty);
    let Some(dialect) = yerd_core::service_directives::dialect_for(type_id) else {
        return Err(ClientError::Usage(crate::t!(
            "cli-map-service-no-overrides",
            service = service
        )));
    };
    yerd_core::service_directives::validate_name(key)
        .map_err(|e| ClientError::Usage(e.to_string()))?;
    if let Some(hint) = yerd_core::service_directives::reserved(dialect, key) {
        return Err(ClientError::Usage(crate::t!(
            "cli-map-managed-by-yerd",
            key = key,
            hint = hint.to_string()
        )));
    }
    if let Some(v) = value {
        yerd_core::service_directives::validate_value(dialect, v)
            .map_err(|e| ClientError::Usage(e.to_string()))?;
    }
    Ok(service_request(action))
}

/// Map a `yerd domain <action>` to its wire request, validating the target name
/// and domain shape client-side. The target may be a site or a whole-host proxy
/// (the daemon resolves both), so it is checked with [`validate_target_name`].
/// `List` is handled locally (it needs the TLD to render default domains), so it
/// never reaches here.
fn domain_request(action: &crate::cli::DomainAction) -> Result<Request, ClientError> {
    use crate::cli::DomainAction;
    Ok(match action {
        DomainAction::List { .. } => {
            return Err(ClientError::Usage(
                "domain list is handled locally, not over IPC".to_owned(),
            ));
        }
        DomainAction::Add { site, domain } => {
            validate_target_name(site)?;
            validate_domain(domain)?;
            Request::AddDomain {
                name: site.clone(),
                domain: domain.clone(),
            }
        }
        DomainAction::Remove { site, domain } => {
            validate_target_name(site)?;
            validate_domain(domain)?;
            Request::RemoveDomain {
                name: site.clone(),
                domain: domain.clone(),
            }
        }
        DomainAction::Primary { site, domain } => {
            validate_target_name(site)?;
            validate_domain(domain)?;
            Request::SetPrimaryDomain {
                name: site.clone(),
                domain: domain.clone(),
            }
        }
        DomainAction::Reset { site } => {
            validate_target_name(site)?;
            Request::ResetDomains { name: site.clone() }
        }
    })
}

/// Map a `yerd proxy <action>` (add, edit, remove, list) to its wire request.
/// Arity distinguishes a whole-host proxy from a path rule (see
/// [`crate::cli::ProxyAction`]). The upstream URL is validated by the daemon
/// (authoritative); the client only
/// checks the name and, for a rule, that the prefix is absolute. A whole-host
/// proxy name may be dotted, a path rule's site name may not, so each arm
/// validates its own name rather than sharing one up-front check.
fn proxy_request(action: &crate::cli::ProxyAction) -> Result<Request, ClientError> {
    use crate::cli::ProxyAction;
    Ok(match action {
        ProxyAction::List => Request::ListProxies,
        ProxyAction::Add {
            first,
            second,
            third,
        } => {
            if let Some(url) = third {
                validate_name(first)?;
                validate_prefix(second)?;
                Request::AddProxyRule {
                    site: first.clone(),
                    prefix: second.clone(),
                    url: url.clone(),
                }
            } else {
                validate_target_name(first)?;
                Request::AddProxy {
                    name: first.clone(),
                    url: second.clone(),
                }
            }
        }
        ProxyAction::Edit {
            first,
            second,
            third,
        } => {
            if let Some(url) = third {
                validate_name(first)?;
                validate_prefix(second)?;
                Request::UpdateProxyRule {
                    site: first.clone(),
                    prefix: second.clone(),
                    url: url.clone(),
                }
            } else if second.starts_with('/') {
                return Err(ClientError::Usage(crate::t!(
                    "cli-map-proxy-edit-missing-url",
                    site = first,
                    prefix = second
                )));
            } else {
                validate_target_name(first)?;
                Request::UpdateProxy {
                    name: first.clone(),
                    url: second.clone(),
                }
            }
        }
        ProxyAction::Remove { target, prefix } => {
            if let Some(prefix) = prefix {
                validate_name(target)?;
                validate_prefix(prefix)?;
                Request::RemoveProxyRule {
                    site: target.clone(),
                    prefix: prefix.clone(),
                }
            } else {
                validate_target_name(target)?;
                Request::RemoveProxy {
                    name: target.clone(),
                }
            }
        }
    })
}

/// Map a `yerd route <action>` to its wire request. The target is validated by
/// the daemon (authoritative, via `yerd_core::RouteRule`); the client only
/// checks the site name and that the prefix is absolute. `List` carries no
/// filter on the wire - the same full response is filtered client-side, so
/// there is only one IPC surface.
fn route_request(action: &crate::cli::RouteAction) -> Result<Request, ClientError> {
    use crate::cli::RouteAction;
    Ok(match action {
        RouteAction::List { .. } => Request::ListRoutes,
        RouteAction::Add {
            site,
            prefix,
            target,
        } => {
            validate_name(site)?;
            validate_prefix(prefix)?;
            Request::AddRouteRule {
                site: site.clone(),
                prefix: prefix.clone(),
                target: target.clone(),
            }
        }
        RouteAction::Remove { site, prefix } => {
            validate_name(site)?;
            validate_prefix(prefix)?;
            Request::RemoveRouteRule {
                site: site.clone(),
                prefix: prefix.clone(),
            }
        }
    })
}

/// Map a `yerd header <action>` to its wire request. Only the target name is
/// checked client-side, with [`validate_target_name`] since it may be a site
/// or a (possibly dotted) whole-host proxy; the header name and value are validated by the daemon
/// (authoritative, via `yerd_core::ResponseHeader`). `List` carries no filter
/// on the wire, exactly like `yerd route list`.
fn header_request(action: &crate::cli::HeaderAction) -> Result<Request, ClientError> {
    use crate::cli::HeaderAction;
    Ok(match action {
        HeaderAction::List { .. } => Request::ListResponseHeaders,
        HeaderAction::Set { site, name, value } => {
            validate_target_name(site)?;
            Request::SetResponseHeader {
                site: site.clone(),
                name: name.clone(),
                value: value.clone(),
            }
        }
        HeaderAction::Remove { site, name } => {
            validate_target_name(site)?;
            Request::RemoveResponseHeader {
                site: site.clone(),
                name: name.clone(),
            }
        }
    })
}

/// Client-side check that a proxy rule prefix is an absolute path, for a clean
/// exit-2 error before connecting. The daemon is authoritative.
fn validate_prefix(prefix: &str) -> Result<(), ClientError> {
    if !prefix.starts_with('/') {
        return Err(ClientError::Usage(crate::t!(
            "cli-map-invalid-prefix",
            prefix = format!("{prefix:?}")
        )));
    }
    Ok(())
}

/// Light client-side shape check for a domain FQDN, for a clean exit-2 error
/// before connecting. The daemon is authoritative (it strips and validates
/// against the configured TLD); this only catches obvious typos: ASCII,
/// `[a-z0-9.*-]`, at least two labels, non-empty labels, and `*` only as the
/// leftmost label.
fn validate_domain(domain: &str) -> Result<(), ClientError> {
    let bad = |reason: String| {
        ClientError::Usage(crate::t!(
            "cli-map-invalid-domain",
            domain = format!("{domain:?}"),
            reason = reason
        ))
    };
    if domain.is_empty() {
        return Err(bad(crate::t!("cli-map-domain-empty")));
    }
    let lowered = domain.to_ascii_lowercase();
    let trimmed = lowered.strip_suffix('.').unwrap_or(&lowered);
    let labels: Vec<&str> = trimmed.split('.').collect();
    if labels.len() < 2 {
        return Err(bad(crate::t!("cli-map-domain-needs-tld")));
    }
    for (i, label) in labels.iter().enumerate() {
        if label.is_empty() {
            return Err(bad(crate::t!("cli-map-domain-empty-label")));
        }
        if *label == "*" {
            if i != 0 {
                return Err(bad(crate::t!("cli-map-domain-wildcard-leftmost")));
            }
            continue;
        }
        if !label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(bad(crate::t!("cli-map-domain-bad-chars")));
        }
    }
    Ok(())
}

/// Map a `yerd tunnel <action>` to its wire request. `Login` is a streamed job
/// the CLI intercepts before this point; mapping it here keeps the match total.
/// A token-taking action with the token omitted is a usage error here: the CLI
/// reads that token from stdin first (see [`stdin_secret_prompt`]).
fn tunnel_request(action: &TunnelAction) -> Result<Request, ClientError> {
    let req = match action {
        TunnelAction::Share {
            site,
            provider,
            random_url,
        } => Request::StartQuickTunnel {
            site: site.clone(),
            provider: provider.map(TunnelProviderArg::provider),
            random_url: *random_url,
        },
        TunnelAction::Stop { site, provider } => Request::StopTunnel {
            site: site.clone(),
            provider: provider.map(TunnelProviderArg::provider),
        },
        TunnelAction::Status { .. } => Request::TunnelStatus,
        TunnelAction::Login => Request::CloudflaredLogin,
        TunnelAction::Create { name } => Request::CreateNamedTunnel { name: name.clone() },
        TunnelAction::Delete { name } => Request::DeleteNamedTunnel { name: name.clone() },
        TunnelAction::List => Request::ListNamedTunnels,
        TunnelAction::Route { tunnel, hostname } => Request::RouteTunnelDns {
            tunnel: tunnel.clone(),
            hostname: hostname.clone(),
        },
        TunnelAction::SetHost {
            site,
            hostname,
            clear,
        } => Request::SetSiteTunnel {
            site: site.clone(),
            hostname: if *clear { None } else { hostname.clone() },
        },
        TunnelAction::Password {
            site,
            password,
            clear,
        } => Request::SetTunnelPassword {
            site: site.clone(),
            password: if *clear { None } else { password.clone() },
        },
        TunnelAction::Publish => Request::StartNamedTunnel,
        TunnelAction::Unpublish => Request::StopNamedTunnel,
        TunnelAction::Providers => Request::ListTunnelProviders,
        TunnelAction::Ngrok {
            action: NgrokAction::Token { clear: true, .. },
        } => Request::SetNgrokAuthtoken { authtoken: None },
        TunnelAction::Ngrok {
            action: NgrokAction::Token { token, .. },
        }
        | TunnelAction::Zrok {
            action: ZrokAction::Enable { token },
        } => {
            let token = token
                .clone()
                .ok_or_else(|| ClientError::Usage(crate::t!("cli-map-token-required")))?;
            return tunnel_secret_request(action, token);
        }
        TunnelAction::Ngrok {
            action: NgrokAction::Domain { domain, clear },
        } => Request::SetNgrokDomain {
            domain: if *clear { None } else { domain.clone() },
        },
        TunnelAction::Zrok {
            action: ZrokAction::Disable,
        } => Request::DisableZrok,
        TunnelAction::Default { provider } => Request::SetDefaultTunnelProvider {
            provider: provider.provider(),
        },
    };
    Ok(req)
}

/// What the CLI does when a `StartQuickTunnel` reply lacks the share it asked
/// for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderStartCheck {
    /// The daemon ignored the requested provider: report an error, not success.
    pub unsupported: bool,
    /// The site whose Cloudflare share this start created and must be stopped.
    pub stop_cloudflare: Option<String>,
    /// Whether this start may have created a Cloudflare share that couldn't be
    /// identified, so the user must check and stop it by hand.
    pub cleanup_unknown: bool,
}

fn cloudflare_quick_sites(tunnels: &[TunnelInfo]) -> impl Iterator<Item = &str> {
    tunnels
        .iter()
        .filter(|t| t.kind == TunnelKind::Quick && t.provider == TunnelProvider::Cloudflare)
        .map(|t| t.site.as_str())
}

/// Check a `StartQuickTunnel` reply against the provider that was asked for.
/// A daemon that predates ngrok and zrok ignores `provider` and starts a
/// Cloudflare quick link, so a reply holding no share at all through a
/// non-Cloudflare `provider` is unsupported. The stray Cloudflare share is the
/// one Cloudflare quick share in `after` that `before` (the `TunnelStatus`
/// ahead of the start, or `None` when unknown) lacks; it is left alone when
/// that can't be told for certain.
#[must_use]
pub fn check_provider_start(
    provider: TunnelProvider,
    before: Option<&[TunnelInfo]>,
    after: &[TunnelInfo],
) -> ProviderStartCheck {
    if provider == TunnelProvider::Cloudflare || after.iter().any(|t| t.provider == provider) {
        return ProviderStartCheck {
            unsupported: false,
            stop_cloudflare: None,
            cleanup_unknown: false,
        };
    }
    let Some(prior) = before else {
        return ProviderStartCheck {
            unsupported: true,
            stop_cloudflare: None,
            cleanup_unknown: true,
        };
    };
    let existing: std::collections::BTreeSet<&str> = cloudflare_quick_sites(prior).collect();
    let created: Vec<&str> = cloudflare_quick_sites(after)
        .filter(|s| !existing.contains(s))
        .collect();
    let stop_cloudflare = match created.as_slice() {
        [site] => Some((*site).to_owned()),
        _ => None,
    };
    ProviderStartCheck {
        unsupported: true,
        stop_cloudflare,
        cleanup_unknown: created.len() > 1,
    }
}

/// The warning shown when a start may have left a Cloudflare quick link
/// running that couldn't be identified.
#[must_use]
pub fn cleanup_unknown_message() -> String {
    crate::t!("cli-map-cleanup-unknown")
}

/// The error shown when the running daemon can't share through `provider`.
#[must_use]
pub fn unsupported_provider_message(provider: TunnelProvider) -> String {
    crate::t!(
        "cli-map-unsupported-provider",
        provider = provider.display_name()
    )
}

/// The warning shown when the stray Cloudflare share of `site` couldn't be
/// stopped, naming the command that stops it by hand.
#[must_use]
pub fn cleanup_failed_message(site: &str) -> String {
    crate::t!("cli-map-cleanup-failed", site = site)
}

/// The stderr prompt for a token-taking tunnel action whose token was
/// omitted, so the CLI reads it from stdin; `None` for every other action.
#[must_use]
pub fn stdin_secret_prompt(action: &TunnelAction) -> Option<String> {
    match action {
        TunnelAction::Ngrok {
            action:
                NgrokAction::Token {
                    token: None,
                    clear: false,
                },
        } => Some(crate::t!("cli-map-prompt-ngrok-token")),
        TunnelAction::Zrok {
            action: ZrokAction::Enable { token: None },
        } => Some(crate::t!("cli-map-prompt-zrok-token")),
        _ => None,
    }
}

/// The message id of the licence notice to print before a command that
/// installs a service whose engine carries one (`MongoDB`'s SSPL line):
/// `service install`, `service change-version`, `service update` and
/// `service add`. `None` for everything else.
#[must_use]
pub(crate) fn license_notice_id(cmd: &Command) -> Option<&'static str> {
    let Command::Service { action } = cmd else {
        return None;
    };
    let id = match action {
        ServiceAction::Install { service, .. }
        | ServiceAction::ChangeVersion { service, .. }
        | ServiceAction::Update { service } => service,
        ServiceAction::Add { type_id, .. } => type_id,
        _ => return None,
    };
    yerd_services::ServiceRegistry::builtin()
        .get(id)
        .and_then(|d| d.license_notice_id())
}

/// Whether `service change-version` on `service` needs the version it replaces
/// to word its note: engines whose data lives per release line.
#[must_use]
pub(crate) fn change_version_needs_previous(service: &str) -> bool {
    yerd_services::ServiceRegistry::builtin()
        .get(service)
        .is_some_and(|d| d.datadir_scope() == yerd_services::DatadirScope::ReleaseLine)
}

/// The version a `service change-version` replaces, read from a
/// `ListServices` reply: the selected version, else the newest installed.
#[must_use]
pub(crate) fn current_service_version(resp: &Response, service: &str) -> Option<String> {
    let Response::Services { services } = resp else {
        return None;
    };
    let status = services.iter().find(|s| s.service == service)?;
    status.selected_version.clone().or_else(|| {
        status
            .installed_versions
            .iter()
            .filter_map(|v| v.parse::<yerd_services::ServiceVersion>().ok())
            .max()
            .map(|v| v.as_str().to_owned())
    })
}

/// The line printed after a successful `service update` of `service`. It names
/// no version: `yerd services` shows the one now installed.
#[must_use]
pub(crate) fn service_updated_note(service: &str) -> String {
    crate::t!("cli-map-service-updated", service = service)
}

/// The note printed after a successful `service change-version` of `service`
/// from `previous` to `target`: Meilisearch's index warning, or, for an engine
/// with a data directory per release line, where the old line's data went when
/// the switch crosses lines. `None` when there is nothing to say.
#[must_use]
pub(crate) fn change_version_note(
    service: &str,
    previous: Option<&str>,
    target: &str,
) -> Option<String> {
    if service == "meilisearch" {
        return Some(format!(
            "warning: {}",
            crate::t!("cli-map-meilisearch-note")
        ));
    }
    if !change_version_needs_previous(service) {
        return None;
    }
    let def = yerd_services::ServiceRegistry::builtin().get(service)?;
    let old: yerd_services::ServiceVersion = previous?.parse().ok()?;
    let new: yerd_services::ServiceVersion = target.parse().ok()?;
    let (old, new) = (old.release_line(), new.release_line());
    (old != new).then(|| {
        format!(
            "note: {}",
            crate::t!(
                "cli-map-release-line-note",
                name = def.display_name(),
                new = new.to_string(),
                old = old.to_string()
            )
        )
    })
}

/// The request for a token-taking tunnel action given its token, whether it
/// came from argv or stdin.
///
/// # Errors
///
/// [`ClientError::Usage`] when `action` does not take a token.
pub fn tunnel_secret_request(action: &TunnelAction, token: String) -> Result<Request, ClientError> {
    match action {
        TunnelAction::Ngrok {
            action: NgrokAction::Token { .. },
        } => Ok(Request::SetNgrokAuthtoken {
            authtoken: Some(token),
        }),
        TunnelAction::Zrok {
            action: ZrokAction::Enable { .. },
        } => Ok(Request::EnableZrok { token }),
        _ => Err(ClientError::Usage(crate::t!("cli-map-no-token-action"))),
    }
}

fn s3_request(action: &S3Action) -> Request {
    match action {
        S3Action::Buckets => Request::ListBuckets,
        S3Action::CreateBucket { name } => Request::CreateBucket { name: name.clone() },
        S3Action::DropBucket { name, yes: _ } => Request::DropBucket { name: name.clone() },
        S3Action::BucketStats { name } => Request::BucketStats { name: name.clone() },
        S3Action::Creds { show_secret } => Request::S3Credentials {
            show_secret: *show_secret,
        },
    }
}

fn db_request(action: &DbAction) -> Request {
    match action {
        DbAction::List { service } => Request::ListDatabases {
            service: service.clone(),
        },
        DbAction::Create { service, name } => Request::CreateDatabase {
            service: service.clone(),
            name: name.clone(),
        },
        DbAction::Drop {
            service,
            name,
            yes: _,
        } => Request::DropDatabase {
            service: service.clone(),
            name: name.clone(),
        },
        DbAction::Backup {
            service,
            name,
            path,
        } => Request::BackupDatabase {
            service: service.clone(),
            name: name.clone(),
            path: path.clone(),
        },
        DbAction::Restore {
            service,
            name,
            path,
            yes: _,
            no_snapshot,
        } => Request::RestoreDatabase {
            service: service.clone(),
            name: name.clone(),
            path: path.clone(),
            replace: true,
            skip_snapshot: *no_snapshot,
        },
        DbAction::Import {
            service,
            name,
            path,
        } => Request::ImportDatabase {
            service: service.clone(),
            name: name.clone(),
            path: path.clone(),
        },
        DbAction::Snapshot { action } => db_snapshot_request(action),
    }
}

fn db_snapshot_request(action: &DbSnapshotAction) -> Request {
    match action {
        DbSnapshotAction::Create {
            service,
            name,
            snapshot_name,
        } => Request::CreateDbSnapshot {
            service: service.clone(),
            name: name.clone(),
            snapshot_name: snapshot_name.clone(),
        },
        DbSnapshotAction::List { service, name } => Request::ListDbSnapshots {
            service: service.clone(),
            name: name.clone(),
        },
        DbSnapshotAction::Restore {
            service,
            name,
            id,
            yes: _,
            no_snapshot,
        } => Request::RestoreDbSnapshot {
            service: service.clone(),
            name: name.clone(),
            id: id.clone(),
            skip_snapshot: *no_snapshot,
        },
        DbSnapshotAction::Delete {
            service,
            name,
            id,
            yes: _,
        } => Request::DeleteDbSnapshot {
            service: service.clone(),
            name: name.clone(),
            id: id.clone(),
        },
        DbSnapshotAction::Keep { count } => Request::SetDbSnapshotKeep { keep: *count },
    }
}

/// A destructive command that must be confirmed before its request is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmation<'a> {
    /// `db restore` / `db snapshot restore`.
    Restore {
        /// Database being replaced.
        db: &'a str,
        /// Whether a safety snapshot of its current state is saved first.
        snapshot: bool,
    },
    /// `db drop`.
    Drop {
        /// Database being dropped.
        db: &'a str,
    },
    /// `db snapshot delete`.
    DeleteSnapshot {
        /// Database the snapshot belongs to.
        db: &'a str,
        /// Snapshot id being deleted.
        id: &'a str,
    },
    /// `s3 drop-bucket`.
    DropBucket {
        /// Bucket being deleted with every object in it.
        bucket: &'a str,
    },
}

impl Confirmation<'_> {
    /// The translated question asked on a terminal before the command runs.
    #[must_use]
    pub fn prompt(&self) -> String {
        match self {
            Self::Restore { db, snapshot: true } => {
                crate::t!("cli-lib-db-restore-confirm", name = format!("{db:?}"))
            }
            Self::Restore {
                db,
                snapshot: false,
            } => crate::t!(
                "cli-lib-db-restore-confirm-no-snapshot",
                name = format!("{db:?}")
            ),
            Self::Drop { db } => crate::t!("cli-lib-db-drop-confirm", name = format!("{db:?}")),
            Self::DeleteSnapshot { db, id } => crate::t!(
                "cli-lib-db-snapshot-delete-confirm",
                id = format!("{id:?}"),
                name = format!("{db:?}")
            ),
            Self::DropBucket { bucket } => {
                crate::t!(
                    "cli-lib-s3-drop-bucket-confirm",
                    name = format!("{bucket:?}")
                )
            }
        }
    }

    /// The translated refusal printed when there is no terminal to ask on.
    #[must_use]
    pub fn refusal(&self) -> String {
        match self {
            Self::Restore { .. } => crate::t!("cli-lib-db-restore-needs-yes"),
            Self::Drop { .. } => crate::t!("cli-lib-db-drop-needs-yes"),
            Self::DeleteSnapshot { .. } => crate::t!("cli-lib-db-snapshot-delete-needs-yes"),
            Self::DropBucket { .. } => crate::t!("cli-lib-s3-drop-bucket-needs-yes"),
        }
    }
}

/// The destructive command the user must confirm, when they have not passed
/// `--yes`. `None` for every other command.
#[must_use]
pub fn confirmation(command: &Command) -> Option<Confirmation<'_>> {
    match command {
        Command::Db {
            action:
                DbAction::Restore {
                    name,
                    yes: false,
                    no_snapshot,
                    ..
                }
                | DbAction::Snapshot {
                    action:
                        DbSnapshotAction::Restore {
                            name,
                            yes: false,
                            no_snapshot,
                            ..
                        },
                },
        } => Some(Confirmation::Restore {
            db: name.as_str(),
            snapshot: !*no_snapshot,
        }),
        Command::Db {
            action: DbAction::Drop {
                name, yes: false, ..
            },
        } => Some(Confirmation::Drop { db: name.as_str() }),
        Command::Db {
            action:
                DbAction::Snapshot {
                    action:
                        DbSnapshotAction::Delete {
                            name,
                            id,
                            yes: false,
                            ..
                        },
                },
        } => Some(Confirmation::DeleteSnapshot {
            db: name.as_str(),
            id: id.as_str(),
        }),
        Command::S3 {
            action: S3Action::DropBucket { name, yes: false },
        } => Some(Confirmation::DropBucket {
            bucket: name.as_str(),
        }),
        _ => None,
    }
}

/// The translated noun naming a database job command in follow messages
/// (snapshot create, snapshot restore, import). `None` for every other command,
/// which runs as a single request.
#[must_use]
pub fn db_job_noun(command: &Command) -> Option<String> {
    match command {
        Command::Db {
            action:
                DbAction::Snapshot {
                    action: DbSnapshotAction::Create { .. },
                },
        } => Some(crate::t!("cli-map-db-job-snapshot")),
        Command::Db {
            action:
                DbAction::Snapshot {
                    action: DbSnapshotAction::Restore { .. },
                },
        } => Some(crate::t!("cli-map-db-job-restore")),
        Command::Db {
            action: DbAction::Import { .. },
        } => Some(crate::t!("cli-map-db-job-import")),
        _ => None,
    }
}

fn parse_php(s: &str) -> Result<PhpVersion, ClientError> {
    s.parse::<PhpVersion>().map_err(|e| {
        ClientError::Usage(crate::t!(
            "cli-map-invalid-php-version",
            input = format!("{s:?}"),
            error = e.to_string()
        ))
    })
}

/// Map a `yerd php ext` action to its wire request, validating the version and
/// (for `add`) the name/path client-side so a bad argument fails before connect.
fn php_ext_to_request(action: &crate::cli::PhpExtAction) -> Result<Request, ClientError> {
    use crate::cli::PhpExtAction;
    Ok(match action {
        PhpExtAction::Add {
            version,
            path,
            zend,
            name,
        } => {
            let v = parse_php(version)?;
            let path_str = path
                .to_str()
                .ok_or_else(|| ClientError::Usage(crate::t!("cli-map-ext-path-utf8")))?
                .to_owned();
            let derived = name
                .clone()
                .or_else(|| yerd_core::php_extensions::default_name_from_path(&path_str))
                .unwrap_or_default();
            yerd_core::php_extensions::validate_entry(&derived, &path_str, *zend)
                .map_err(|e| ClientError::Usage(e.to_string()))?;
            Request::AddPhpExtension {
                version: v,
                path: path_str,
                name: name.clone(),
                zend: *zend,
            }
        }
        PhpExtAction::Remove { version, name } => Request::RemovePhpExtension {
            version: parse_php(version)?,
            name: name.clone(),
        },
        PhpExtAction::List => Request::ListPhpExtensions,
    })
}

/// Map a `yerd php ini` action to its wire request, validating the version,
/// directive name, and value client-side so a bad argument fails before
/// connect. The daemon re-validates (it is the authority).
fn php_ini_to_request(action: &crate::cli::PhpIniAction) -> Result<Request, ClientError> {
    use crate::cli::PhpIniAction;
    let validate_directive = |name: &str, value: Option<&str>| -> Result<(), ClientError> {
        yerd_core::php_directives::validate_name(name)
            .map_err(|e| ClientError::Usage(e.to_string()))?;
        if let Some(hint) = yerd_core::php_directives::reserved(name) {
            return Err(ClientError::Usage(crate::t!(
                "cli-map-managed-by-yerd",
                key = name,
                hint = hint.to_string()
            )));
        }
        if let Some(v) = value {
            yerd_core::php_directives::validate_value(v)
                .map_err(|e| ClientError::Usage(e.to_string()))?;
        }
        Ok(())
    };
    Ok(match action {
        PhpIniAction::Set {
            version,
            name,
            value,
        } => {
            let v = parse_php(version)?;
            validate_directive(name, Some(value))?;
            Request::SetPhpDirectives {
                version: v,
                directives: std::collections::BTreeMap::from([(name.clone(), value.clone())]),
            }
        }
        PhpIniAction::Unset { version, name } => {
            let v = parse_php(version)?;
            validate_directive(name, None)?;
            Request::SetPhpDirectives {
                version: v,
                directives: std::collections::BTreeMap::from([(name.clone(), String::new())]),
            }
        }
        PhpIniAction::List => Request::ListPhp,
    })
}

/// Map `yerd php pool` onto its request, validating the version, setting name,
/// and value client-side so a bad argument fails before connect. The daemon
/// re-validates (it is the authority).
fn php_pool_to_request(action: &crate::cli::PhpPoolAction) -> Result<Request, ClientError> {
    use crate::cli::PhpPoolAction;
    Ok(match action {
        PhpPoolAction::Set {
            version,
            name,
            value,
        } => {
            let v = parse_php(version)?;
            yerd_core::php_pool::validate_name(name)
                .map_err(|e| ClientError::Usage(e.to_string()))?;
            yerd_core::php_pool::validate_value(value)
                .map_err(|e| ClientError::Usage(e.to_string()))?;
            Request::SetPhpPoolSettings {
                version: v,
                settings: std::collections::BTreeMap::from([(name.clone(), value.clone())]),
            }
        }
        PhpPoolAction::Unset { version, name } => {
            let v = parse_php(version)?;
            yerd_core::php_pool::validate_name(name)
                .map_err(|e| ClientError::Usage(e.to_string()))?;
            Request::SetPhpPoolSettings {
                version: v,
                settings: std::collections::BTreeMap::from([(name.clone(), String::new())]),
            }
        }
        PhpPoolAction::List => Request::ListPhp,
    })
}

/// The channel override for a self-update check, from the `--edge`/`--stable`
/// flags (mutually exclusive at the clap layer). `None` = use the saved default.
#[must_use]
pub fn channel_from_flags(edge: bool, stable: bool) -> Option<Channel> {
    if edge {
        Some(Channel::Edge)
    } else if stable {
        Some(Channel::Stable)
    } else {
        None
    }
}

/// A site's effective domain set + primary FQDN, derived from a [`SiteEntry`] and
/// the configured `tld`. For an effectively-default site the daemon omits the
/// domain fields, so the primary/domains are synthesized as `{name}.{tld}`.
#[must_use]
pub fn site_domains(entry: &SiteEntry, tld: &str) -> (String, Vec<String>) {
    let default = format!("{}.{tld}", entry.site.name());
    let primary = entry
        .primary_domain
        .clone()
        .unwrap_or_else(|| default.clone());
    let domains = if entry.domains.is_empty() {
        vec![default]
    } else {
        entry.domains.clone()
    };
    (primary, domains)
}

/// Render `yerd domain list [site]`. `tld` comes from a `DaemonInfo` round-trip
/// (needed to show default `{name}.{tld}` domains). With `filter`, shows only
/// that site (exit 1 if absent).
#[must_use]
pub fn render_domains(
    sites: &[SiteEntry],
    tld: &str,
    filter: Option<&str>,
    json: bool,
) -> Rendered {
    let selected: Vec<&SiteEntry> = match filter {
        Some(f) => {
            let f = f.to_ascii_lowercase();
            sites.iter().filter(|e| e.site.name() == f).collect()
        }
        None => sites.iter().collect(),
    };

    if let Some(f) = filter {
        if selected.is_empty() {
            return Rendered::err(crate::t!(
                "cli-map-domains-no-site",
                name = format!("{f:?}")
            ));
        }
    }

    if json {
        let items: Vec<_> = selected
            .iter()
            .map(|e| {
                let (primary, domains) = site_domains(e, tld);
                serde_json::json!({
                    "name": e.site.name(),
                    "primary": primary,
                    "domains": domains,
                    "apex_shadowed_by": e.apex_shadowed_by,
                })
            })
            .collect();
        let body = serde_json::to_string(&serde_json::json!({ "domains": items }))
            .unwrap_or_else(|_| "{\"domains\":[]}".to_owned());
        return Rendered::ok(body);
    }

    if selected.is_empty() {
        return Rendered::ok(crate::t!("cli-map-domains-none"));
    }
    let mut out = String::new();
    for e in selected {
        let (primary, domains) = site_domains(e, tld);
        let list = domains
            .iter()
            .map(|d| {
                if *d == primary {
                    crate::t!("cli-map-primary-suffix", domain = d)
                } else {
                    d.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let _ = write!(out, "{}: {list}", e.site.name());
        if let Some(by) = &e.apex_shadowed_by {
            let _ = write!(
                out,
                "  [{}]",
                crate::t!("cli-map-apex-shadowed-by", by = by)
            );
        }
        out.push('\n');
    }
    if out.ends_with('\n') {
        out.pop();
    }
    Rendered::ok(out)
}

/// Lowercase display name for a wire channel.
fn channel_str(c: Channel) -> &'static str {
    match c {
        Channel::Edge => "edge",
        _ => "stable",
    }
}

/// Render the `yerd update` report: current version, both channel latests, the
/// active channel, the availability status, and whether the figures are live or
/// cached. Both channel latests are always shown (per the feature spec).
#[allow(clippy::too_many_arguments)]
fn format_update_status(
    current: &str,
    latest_stable: Option<&str>,
    latest_edge: Option<&str>,
    channel: Channel,
    available: bool,
    target: Option<&str>,
    ahead_of_stable: bool,
    source: UpdateSource,
) -> String {
    let unknown = crate::t!("cli-map-unknown");
    let status = match (available, target) {
        (true, Some(t)) => crate::t!("cli-map-update-available", version = t),
        _ if ahead_of_stable => crate::t!("cli-map-update-up-to-date-prerelease"),
        _ => crate::t!("cli-map-update-up-to-date"),
    };
    let src = match source {
        UpdateSource::Cached => crate::t!("cli-map-update-source-cached"),
        UpdateSource::Unverified => crate::t!("cli-map-update-source-unverified"),
        _ => crate::t!("cli-map-update-source-live"),
    };
    aligned_rows(
        &[
            (crate::t!("cli-map-update-current"), current.to_owned()),
            (
                crate::t!("cli-map-update-latest-stable"),
                latest_stable.unwrap_or(&unknown).to_owned(),
            ),
            (
                crate::t!("cli-map-update-latest-edge"),
                latest_edge.unwrap_or(&unknown).to_owned(),
            ),
            (
                crate::t!("cli-map-update-channel"),
                channel_str(channel).to_owned(),
            ),
            (crate::t!("cli-map-update-status"), status),
            (crate::t!("cli-map-update-source"), src),
        ],
        1,
    )
}

/// Rows of `label value`, with `gap` spaces after the widest label.
fn aligned_rows(rows: &[(String, String)], gap: usize) -> String {
    let width = rows
        .iter()
        .map(|(label, _)| column_width(label))
        .max()
        .unwrap_or(0)
        + gap;
    rows.iter()
        .map(|(label, value)| format!("{}{value}", padded_cell(label, width)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Validate a PHP setting name (always) and value (when setting, not unsetting)
/// client-side, so a typo is a clean usage error before connecting.
fn validate_php_setting(setting: &str, value: Option<&str>) -> Result<(), ClientError> {
    if !yerd_core::php_settings::is_supported(setting) {
        return Err(ClientError::Usage(crate::t!(
            "cli-map-unknown-php-setting",
            setting = format!("{setting:?}"),
            supported = yerd_core::php_settings::supported_names().join(", ")
        )));
    }
    if let Some(v) = value {
        yerd_core::php_settings::validate_value(setting, v)
            .map_err(|e| ClientError::Usage(e.to_string()))?;
    }
    Ok(())
}

/// Validate a site name client-side by constructing a throwaway `Site` (the
/// document root is irrelevant - only the name is checked).
pub(crate) fn validate_name(name: &str) -> Result<(), ClientError> {
    Site::linked(name, "/", PhpVersion::new(8, 3))
        .map(|_| ())
        .map_err(|e| {
            ClientError::Usage(crate::t!(
                "cli-map-invalid-site-name",
                name = format!("{name:?}"),
                error = e.to_string()
            ))
        })
}

/// Validate a name that may denote either a site or a whole-host proxy, for the
/// commands the daemon resolves against both namespaces.
///
/// Delegates to `yerd_core::validate_proxy_name`, which accepts every valid site
/// name plus the dotted names only a proxy can hold; the wrapper just rewords
/// the failure as a usage error.
pub(crate) fn validate_target_name(name: &str) -> Result<(), ClientError> {
    yerd_core::validate_proxy_name(name)
        .map(|_| ())
        .map_err(|e| {
            ClientError::Usage(crate::t!(
                "cli-map-invalid-target-name",
                name = format!("{name:?}"),
                error = e.to_string()
            ))
        })
}

/// The result of rendering a response: text to print and a process exit code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    /// Text for stdout (may be empty).
    pub stdout: String,
    /// Text for stderr (may be empty).
    pub stderr: String,
    /// Process exit code.
    pub code: u8,
}

impl Rendered {
    fn ok(stdout: String) -> Self {
        Self {
            stdout,
            stderr: String::new(),
            code: 0,
        }
    }

    fn err(stderr: String) -> Self {
        Self {
            stdout: String::new(),
            stderr,
            code: 1,
        }
    }
}

/// The installed Node releases left after an uninstall, newest first.
fn format_node_versions(installed: &[yerd_ipc::NodeRelease]) -> String {
    if installed.is_empty() {
        return crate::t!("cli-map-node-none");
    }
    let lines: Vec<String> = installed
        .iter()
        .map(|n| {
            if n.default {
                crate::t!("cli-map-default-suffix", value = n.version.as_str())
            } else {
                n.version.clone()
            }
        })
        .collect();
    format!(
        "{}\n{}",
        crate::t!("cli-map-node-installed"),
        lines.join("\n")
    )
}

/// Turn a blocking install request into its streamed job equivalent, so the
/// CLI can print progress. Other requests pass through unchanged.
#[must_use]
pub fn streamed_install(req: Request) -> Request {
    match req {
        Request::InstallTool { tool } => Request::InstallToolStreamed { tool },
        Request::InstallNode { version } => Request::InstallNodeStreamed {
            version,
            update: false,
        },
        other => other,
    }
}

/// Render a daemon [`Response`] to stdout/stderr text + an exit code. With
/// `json`, prints the response as pretty JSON instead of a human table.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn render(resp: &Response, json: bool) -> Rendered {
    let code = doctor_exit_code(resp);
    if json {
        return render_json(resp, code);
    }
    match resp {
        Response::Pong => Rendered::ok("pong".to_owned()),
        Response::Ok => Rendered::ok("ok".to_owned()),
        Response::Sites { sites } => Rendered::ok(format_sites(sites)),
        Response::Parked { paths } => Rendered::ok(format_parked(paths)),
        Response::PhpVersions {
            installed,
            default,
            updates,
            settings,
            version_settings,
            directives,
            pool,
            ..
        } => Rendered::ok(format_php_versions(
            installed,
            *default,
            updates,
            settings,
            version_settings,
            directives,
            pool,
        )),
        Response::AvailablePhp {
            available,
            installed,
            legacy,
        } => Rendered::ok(format_available_php(available, installed, legacy)),
        Response::PhpExtensions { by_version } => Rendered::ok(format_php_extensions(by_version)),
        Response::Error { code: c, message } => Rendered::err(format!("error ({c:?}): {message}")),
        Response::RemoteSetup {
            code: _,
            url,
            script_sha256,
            expires_in_secs,
        } => Rendered::ok(format_remote_setup(url, script_sha256, *expires_in_secs)),
        Response::Status { report } => Rendered {
            stdout: format_status(report),
            stderr: String::new(),
            code,
        },
        Response::Diagnoses { items } => Rendered {
            stdout: format_doctor(items),
            stderr: String::new(),
            code,
        },
        Response::DoctorFix { report } => Rendered {
            stdout: format_fix(report),
            stderr: String::new(),
            code,
        },
        Response::Services { services } => Rendered::ok(format_services(services)),
        Response::AvailableServices { services } => {
            Rendered::ok(format_available_services(services))
        }
        Response::AddableServices { types } => Rendered::ok(format_addable_services(types)),
        Response::ServiceInstanceId { id } => Rendered::ok(id.clone()),
        Response::ServiceLogs { lines } | Response::PhpLogs { lines } => {
            Rendered::ok(format_log_lines(lines))
        }
        Response::ServiceOverrides { overrides } => Rendered::ok(format_overrides(overrides)),
        Response::Databases { databases } => Rendered::ok(format_database_names(databases)),
        Response::DbSnapshots { snapshots, keep } => {
            Rendered::ok(format_db_snapshots(snapshots, *keep))
        }
        Response::Buckets { buckets } => Rendered::ok(format_bucket_names(buckets)),
        Response::BucketStats { objects, bytes } => Rendered::ok(crate::t!(
            "cli-map-bucket-stats",
            objects = *objects,
            size = fmt_bytes(*bytes),
            bytes = *bytes
        )),
        Response::BucketDropped { objects_removed } => Rendered::ok(crate::t!(
            "cli-map-bucket-dropped",
            objects = *objects_removed
        )),
        Response::S3Credentials {
            endpoint,
            access_key,
            secret_key,
        } => Rendered::ok(format!(
            "{}\n{}\n{}",
            crate::t!("cli-map-s3-endpoint", endpoint = endpoint),
            crate::t!("cli-map-s3-access-key", key = access_key),
            crate::t!(
                "cli-map-s3-secret-key",
                key = secret_key
                    .clone()
                    .unwrap_or_else(|| crate::t!("cli-map-s3-secret-hidden"))
            )
        )),
        Response::Mails { mails } => Rendered::ok(format_mails(mails)),
        Response::Mail { mail } => Rendered::ok(format_mail(mail)),
        Response::Tools { tools } => Rendered::ok(format_tools(tools)),
        Response::Tunnels {
            tunnels,
            cloudflared,
        } => Rendered::ok(format_tunnels(tunnels, cloudflared)),
        Response::NamedTunnels {
            tunnels,
            sites,
            zone,
        } => Rendered::ok(format_named_tunnels(tunnels, sites, zone.as_deref())),
        Response::TunnelProviders {
            providers,
            default_provider,
        } => Rendered::ok(format_tunnel_providers(providers, *default_provider)),
        Response::UpdateStatus {
            current,
            latest_stable,
            latest_edge,
            channel,
            available,
            target,
            ahead_of_stable,
            source,
            checked_at_epoch: _,
        } => Rendered::ok(format_update_status(
            current,
            latest_stable.as_deref(),
            latest_edge.as_deref(),
            *channel,
            *available,
            target.as_deref(),
            *ahead_of_stable,
            *source,
        )),
        Response::Proxies { proxies, rules } => Rendered::ok(format_proxies(proxies, rules)),
        Response::Routes { rules } => Rendered::ok(format_routes(rules, None)),
        Response::ResponseHeaders { headers } => {
            Rendered::ok(format_response_headers(headers, None))
        }
        Response::NodeVersions { installed } => Rendered::ok(format_node_versions(installed)),
        Response::NetworkSettings { settings } => Rendered::ok(format_network_settings(settings)),
        Response::NetworkTest { result } => format_network_test(result),
        Response::SiteProcesses { sites } => {
            Rendered::ok(crate::processes_cmd::format_site_processes(sites, None))
        }
        Response::SiteProcessLogs { lines } => {
            Rendered::ok(crate::processes_cmd::format_logs(lines))
        }
        Response::SiteProcessDefaults { defaults, built_in } => {
            Rendered::ok(crate::processes_cmd::format_defaults(defaults, built_in))
        }
        Response::LaravelRustStatus { status } => Rendered::ok(format_laravel_rust_status(status)),
        Response::LaravelGoStatus { status } => Rendered::ok(format_laravel_go_status(status)),
        Response::AdminerUrl { url } => Rendered::ok(url.clone()),
        Response::Worktrees {
            worktrees,
            kept_databases,
            ..
        } => Rendered::ok(crate::worktree_cmd::format_worktrees(
            worktrees,
            kept_databases,
        )),
        Response::WorktreeProvision { provision } => {
            crate::worktree_cmd::format_provision(provision)
        }
        Response::WorktreeRemoved { database, warnings } => {
            crate::worktree_cmd::format_removed(database, warnings)
        }
        _ => Rendered::err(crate::t!("cli-map-unexpected-response")),
    }
}

fn render_json(resp: &Response, code: u8) -> Rendered {
    let body = serde_json::to_string_pretty(resp)
        .unwrap_or_else(|e| format!("{{\"error\":\"serialize failed: {e}\"}}"));
    Rendered {
        stdout: body,
        stderr: String::new(),
        code,
    }
}

fn format_addable_services(types: &[yerd_ipc::AddableServiceType]) -> String {
    types
        .iter()
        .map(|t| {
            let name = if t.already_installed {
                crate::t!("cli-map-installed-suffix", value = t.display_name.as_str())
            } else {
                t.display_name.clone()
            };
            format!("{} - {name}", t.type_id)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_log_lines(lines: &[String]) -> String {
    if lines.is_empty() {
        crate::t!("cli-map-no-log-output")
    } else {
        lines.join("\n")
    }
}

fn format_overrides(overrides: &std::collections::BTreeMap<String, String>) -> String {
    if overrides.is_empty() {
        return crate::t!("cli-map-no-overrides");
    }
    overrides
        .iter()
        .map(|(k, v)| format!("{k} = {v}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_database_names(databases: &[yerd_ipc::DatabaseSummary]) -> String {
    if databases.is_empty() {
        return crate::t!("cli-map-no-databases");
    }
    databases
        .iter()
        .map(|d| d.name.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_bucket_names(buckets: &[yerd_ipc::BucketSummary]) -> String {
    if buckets.is_empty() {
        return crate::t!("cli-map-no-buckets");
    }
    buckets
        .iter()
        .map(|b| b.name.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Render the reply to `yerd xdebug on|off|status`: one row per installed PHP
/// version (`on` with its modes and start, `off`, or `not available` where no
/// Xdebug is published for that version on this host; a version switched on
/// but not available says it isn't loaded) and an IDE port hint.
/// With `json`, or for any reply other than `PhpVersions` (an error), this is
/// [`render`].
#[must_use]
pub fn render_xdebug_status(resp: &Response, json: bool) -> Rendered {
    let Response::PhpVersions {
        installed,
        default,
        xdebug,
        xdebug_versions,
        ..
    } = resp
    else {
        return render(resp, json);
    };
    if json {
        return render(resp, json);
    }
    if installed.is_empty() {
        return Rendered::ok(crate::t!(
            "cli-map-php-none-installed",
            default = default.to_string()
        ));
    }
    let labels: Vec<String> = installed
        .iter()
        .map(|v| {
            if v == default {
                crate::t!("cli-map-default-suffix", value = v.to_string())
            } else {
                v.to_string()
            }
        })
        .collect();
    let width = labels.iter().map(|l| column_width(l)).max().unwrap_or(0);
    let mut out = String::new();
    for (v, label) in installed.iter().zip(&labels) {
        let available = xdebug_versions.contains(v);
        let state = match xdebug.get(v) {
            Some(s) if s.enabled && available => crate::t!(
                "cli-map-xdebug-on-modes",
                modes = s.mode_value(),
                start = s.start.to_string()
            ),
            Some(s) if s.enabled => crate::t!("cli-map-xdebug-on-not-loaded"),
            _ if available => crate::t!("cli-map-xdebug-off"),
            _ => crate::t!("cli-map-xdebug-not-available"),
        };
        let _ = writeln!(out, "PHP {}  {state}", padded_cell(label, width));
    }
    let _ = write!(
        out,
        "\n{}",
        crate::t!(
            "cli-map-xdebug-ide-port",
            port = yerd_core::php_xdebug::CLIENT_PORT.to_string()
        )
    );
    Rendered::ok(out)
}

/// Render `yerd route list [site]`. With `filter`, shows only that site's rules.
/// The filter is applied here rather than on the wire: `ListRoutes` returns
/// every site's rules and the CLI narrows them, so there is one IPC surface.
#[must_use]
pub fn render_routes(
    rules: &[yerd_ipc::RouteRuleEntry],
    filter: Option<&str>,
    json: bool,
) -> Rendered {
    if json {
        let selected: Vec<&yerd_ipc::RouteRuleEntry> = select_routes(rules, filter);
        let body = serde_json::to_string_pretty(&selected)
            .unwrap_or_else(|e| format!("{{\"error\":\"serialize failed: {e}\"}}"));
        return Rendered::ok(body);
    }
    Rendered::ok(format_routes(rules, filter))
}

fn select_routes<'a>(
    rules: &'a [yerd_ipc::RouteRuleEntry],
    filter: Option<&str>,
) -> Vec<&'a yerd_ipc::RouteRuleEntry> {
    match filter {
        Some(f) => {
            let f = f.to_ascii_lowercase();
            rules.iter().filter(|r| r.site == f).collect()
        }
        None => rules.iter().collect(),
    }
}

/// Render `yerd proxy list`: whole-host proxies then per-site path rules. A
/// proxy the daemon reports as customized gains an indented `domains:` line,
/// mirroring `yerd domain list`; an effectively-default proxy carries no domain
/// fields and renders as a single line. A service-managed path rule is suffixed
/// `(managed by <service>)`.
fn format_proxies(proxies: &[yerd_ipc::ProxyEntry], rules: &[yerd_ipc::ProxyRuleEntry]) -> String {
    if proxies.is_empty() && rules.is_empty() {
        return crate::t!("cli-map-proxies-none");
    }
    let mut out = String::new();
    if !proxies.is_empty() {
        write_whole_host_proxies(&mut out, proxies);
    }
    if !rules.is_empty() {
        if !out.is_empty() {
            out.push('\n');
        }
        write_proxy_rules(&mut out, rules);
    }
    out.trim_end().to_owned()
}

fn write_whole_host_proxies(out: &mut String, proxies: &[yerd_ipc::ProxyEntry]) {
    use std::fmt::Write as _;
    let _ = writeln!(out, "{}", crate::t!("cli-map-proxies-whole-host"));
    for p in proxies {
        let scheme = if p.secure { "https" } else { "http" };
        let _ = writeln!(out, "  {} ({scheme}) -> {}", p.name, p.target);
        if !p.domains.is_empty() {
            let _ = writeln!(
                out,
                "    {}",
                crate::t!("cli-map-proxies-domains", list = format_proxy_domains(p))
            );
        }
    }
}

fn write_proxy_rules(out: &mut String, rules: &[yerd_ipc::ProxyRuleEntry]) {
    use std::fmt::Write as _;
    let _ = writeln!(out, "{}", crate::t!("cli-map-proxies-path-rules"));
    for r in rules {
        let _ = write!(out, "  {} {} -> {}", r.site, r.prefix, r.target);
        if let Some(service) = &r.managed_by {
            let _ = write!(
                out,
                " {}",
                crate::t!("cli-map-managed-by", service = service)
            );
        }
        out.push('\n');
    }
}

/// Comma-separated effective domain list for a proxy, with the primary marked -
/// the same shape [`render_domains`] uses for a site.
fn format_proxy_domains(proxy: &yerd_ipc::ProxyEntry) -> String {
    proxy
        .domains
        .iter()
        .map(|d| {
            if proxy.primary_domain.as_ref() == Some(d) {
                crate::t!("cli-map-primary-suffix", domain = d)
            } else {
                d.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Render `yerd header list [site]`. With `filter`, shows only that site's
/// headers; the filter is applied client-side, as for [`render_routes`]. The
/// JSON form keeps the `response_headers` envelope, so filtered and unfiltered
/// output share one shape.
#[must_use]
pub fn render_response_headers(
    headers: &[yerd_ipc::ResponseHeaderEntry],
    filter: Option<&str>,
    json: bool,
) -> Rendered {
    if json {
        let selected = select_response_headers(headers, filter)
            .into_iter()
            .cloned()
            .collect();
        return render(&Response::ResponseHeaders { headers: selected }, true);
    }
    Rendered::ok(format_response_headers(headers, filter))
}

fn select_response_headers<'a>(
    headers: &'a [yerd_ipc::ResponseHeaderEntry],
    filter: Option<&str>,
) -> Vec<&'a yerd_ipc::ResponseHeaderEntry> {
    match filter {
        Some(f) => {
            let f = f.to_ascii_lowercase();
            headers.iter().filter(|h| h.site == f).collect()
        }
        None => headers.iter().collect(),
    }
}

/// Render `yerd header list`: one row per header, `site Name: value`.
fn format_response_headers(
    headers: &[yerd_ipc::ResponseHeaderEntry],
    filter: Option<&str>,
) -> String {
    use std::fmt::Write as _;
    let selected = select_response_headers(headers, filter);
    if selected.is_empty() {
        return match filter {
            Some(site) => crate::t!("cli-map-headers-none-for", site = site),
            None => crate::t!("cli-map-headers-none"),
        };
    }
    let mut out = format!("{}\n", crate::t!("cli-map-headers-title"));
    for h in selected {
        let _ = writeln!(out, "  {} {}: {}", h.site, h.name, h.value);
    }
    out.trim_end().to_owned()
}

/// Render `yerd route list`: one row per rule, `site prefix -> target`.
fn format_routes(rules: &[yerd_ipc::RouteRuleEntry], filter: Option<&str>) -> String {
    use std::fmt::Write as _;
    let selected = select_routes(rules, filter);
    if selected.is_empty() {
        return match filter {
            Some(site) => crate::t!("cli-map-routes-none-for", site = site),
            None => crate::t!("cli-map-routes-none"),
        };
    }
    let mut out = format!("{}\n", crate::t!("cli-map-routes-title"));
    for r in selected {
        let _ = writeln!(out, "  {} {} -> {}", r.site, r.prefix, r.target);
    }
    out.trim_end().to_owned()
}

/// Process exit code for a response: `1` for an error or any `Fail`-severity
/// doctor finding, otherwise `0`. Pure; used by both the JSON and human paths.
#[must_use]
pub fn doctor_exit_code(resp: &Response) -> u8 {
    match resp {
        Response::Error { .. } => 1,
        Response::Diagnoses { items } => {
            u8::from(items.iter().any(|d| d.severity == Severity::Fail))
        }
        Response::DoctorFix { report } => {
            u8::from(report.manual.iter().any(|d| d.severity == Severity::Fail))
        }
        Response::NetworkTest { result } => u8::from(!result.ok),
        Response::WorktreeProvision { provision } => {
            crate::worktree_cmd::provision_exit_code(provision)
        }
        _ => 0,
    }
}

/// A cell of a tab-separated table. Column headers and status values stay
/// English in every language so scripts can match on them; free text in a
/// table still follows the user's language.
macro_rules! en {
    ($id:literal $(, $k:ident = $v:expr)* $(,)?) => {
        yerd_i18n::tr!(yerd_core::Language::En, $id $(, $k = $v)*)
    };
}

/// Renders `yerd db snapshot list`: an English tab-separated table (scripts can
/// match it) with CREATED in UTC, then a translated keep-count footer.
fn format_db_snapshots(snapshots: &[yerd_ipc::DbSnapshotSummary], keep: u32) -> String {
    if snapshots.is_empty() {
        return crate::t!("cli-map-no-snapshots");
    }
    let mut out = [
        en!("cli-map-col-id"),
        en!("cli-map-col-name"),
        en!("cli-map-col-created"),
        en!("cli-map-col-size"),
    ]
    .join("\t");
    for snap in snapshots {
        out.push('\n');
        out.push_str(
            &[
                snap.id.clone(),
                snap.name.clone().unwrap_or_else(|| "-".to_owned()),
                yerd_services::snapshot::format_utc_display(snap.created_at),
                fmt_bytes(snap.size_bytes),
            ]
            .join("\t"),
        );
    }
    out.push_str("\n\n");
    out.push_str(&crate::t!("cli-map-snapshot-keep", count = keep));
    out
}

/// Renders the `yerd sites` table. The optional WORDPRESS and DOMAIN columns are
/// added only when at least one listed site needs them, so the common case's
/// table stays unchanged; full per-site domain lists live in `yerd domain list`.
fn format_sites(sites: &[SiteEntry]) -> String {
    if sites.is_empty() {
        return crate::t!("cli-map-sites-none");
    }
    let show_wordpress = sites.iter().any(|entry| entry.is_wordpress);
    let show_domain = sites
        .iter()
        .any(|e| e.primary_domain.is_some() || e.apex_shadowed_by.is_some());
    let mut columns = vec![
        en!("cli-map-col-name"),
        en!("cli-map-col-kind"),
        en!("cli-map-col-php"),
        en!("cli-map-col-secure"),
        en!("cli-map-col-served"),
        en!("cli-map-col-docroot"),
        en!("cli-map-col-front-ctrl"),
    ];
    if show_domain {
        columns.push(en!("cli-map-col-domain"));
    }
    if show_wordpress {
        columns.push(en!("cli-map-col-wordpress"));
    }
    let mut out = columns.join("\t");
    for entry in sites {
        write_site_row(&mut out, entry, show_domain, show_wordpress);
    }
    out
}

fn write_site_row(out: &mut String, entry: &SiteEntry, show_domain: bool, show_wordpress: bool) {
    let s = &entry.site;
    let kind = match s.kind() {
        SiteKind::Parked => en!("cli-map-site-parked"),
        SiteKind::Linked => en!("cli-map-site-linked"),
    };
    let app = entry
        .framework
        .and_then(yerd_core::laravel_app::AppFramework::of);
    let php = match app {
        Some(framework) => framework.server_process_name().to_owned(),
        None if entry.php_pinned => s.php().to_string(),
        None => en!("cli-map-default-suffix", value = s.php().to_string()),
    };
    let _ = write!(
        out,
        "\n{}\t{}\t{}\t{}\t{}\t{}\t{}",
        s.name(),
        kind,
        php,
        s.secure(),
        site_served_column(entry, app.is_some()),
        s.document_root().display(),
        site_front_column(entry, app.is_some())
    );
    if show_domain {
        let _ = write!(out, "\t{}", site_domain_column(entry));
    }
    if show_wordpress {
        let wp = if entry.is_wordpress {
            en!("cli-map-yes")
        } else {
            "-".to_owned()
        };
        let _ = write!(out, "\t{wp}");
    }
}

fn site_served_column(entry: &SiteEntry, is_app: bool) -> String {
    let subpath = entry.site.web_subpath();
    if is_app {
        "-".to_owned()
    } else if subpath.as_os_str().is_empty() {
        "/".to_owned()
    } else {
        subpath.display().to_string()
    }
}

fn site_front_column(entry: &SiteEntry, is_app: bool) -> String {
    if is_app {
        "-".to_owned()
    } else if entry.uses_front_controller {
        "index.php".to_owned()
    } else {
        en!("cli-map-site-direct")
    }
}

fn site_domain_column(entry: &SiteEntry) -> String {
    match (&entry.primary_domain, &entry.apex_shadowed_by) {
        (_, Some(by)) => crate::t!("cli-map-apex-shadowed-by", by = by),
        (Some(p), None) => p.clone(),
        (None, None) => "-".to_owned(),
    }
}

/// Renders `yerd laravel-rust status`: the port, who runs the app, and the
/// `trust_proxies` warning when `src/app.rs` lacks the call.
fn format_laravel_rust_status(status: &yerd_ipc::LaravelRustStatus) -> String {
    let mut out = format!(
        "{}\n",
        crate::t!(
            "cli-map-laravel-rust-app-on",
            site = status.site.as_str(),
            port = status.port.to_string()
        )
    );
    out.push_str(&app_runner_text(
        status.managed,
        yerd_core::laravel_rust::SERVER_PROCESS,
        &format!("yerd laravel-rust off {}", status.site),
        &status.manual_command,
        &format!("yerd laravel-rust on {}", status.site),
    ));
    if let Some(snippet) = &status.trust_proxies_hint {
        let _ = write!(
            out,
            "\n\nwarning: {}\n  {snippet}",
            crate::t!("cli-map-laravel-rust-trust-proxies")
        );
    }
    out
}

/// Who runs a Laravel Rust or Go app: Yerd on demand (`managed`), naming the
/// process and the opt-out command, or the user, naming how to start it and
/// the opt-in command.
fn app_runner_text(
    managed: bool,
    process: &str,
    off_command: &str,
    manual_command: &str,
    on_command: &str,
) -> String {
    if managed {
        crate::t!(
            "cli-map-app-managed",
            process = process,
            command = off_command
        )
    } else {
        format!(
            "{}\n  {manual_command}\n{}",
            crate::t!("cli-map-app-unmanaged-start"),
            crate::t!("cli-map-app-unmanaged-let", command = on_command)
        )
    }
}

/// Renders `yerd laravel-go status`: any Go problem first, then the port, who
/// runs the app, and the `m.Proxies` warning when `bootstrap/app.go` lacks it.
fn format_laravel_go_status(status: &yerd_ipc::LaravelGoStatus) -> String {
    let mut out = format!(
        "{}\n",
        crate::t!(
            "cli-map-laravel-go-app-on",
            site = status.site.as_str(),
            port = status.port.to_string()
        )
    );
    if let Some(problem) = &status.go_problem {
        let _ = writeln!(
            out,
            "{}\n",
            crate::t!("cli-map-laravel-go-problem", problem = problem.as_str())
        );
    }
    out.push_str(&app_runner_text(
        status.managed,
        yerd_core::laravel_app::AppFramework::Go.server_process_name(),
        &format!("yerd laravel-go off {}", status.site),
        &status.manual_command,
        &format!("yerd laravel-go on {}", status.site),
    ));
    if let Some(snippet) = &status.trust_proxies_hint {
        let _ = write!(
            out,
            "\n\nwarning: {}\n  {snippet}",
            crate::t!("cli-map-laravel-go-trust-proxies")
        );
    }
    out
}

fn format_parked(paths: &[String]) -> String {
    if paths.is_empty() {
        return crate::t!("cli-map-parked-none");
    }
    paths.join("\n")
}

/// The remote-device bootstrap instructions (hash-anchored flow). The SHA-256
/// printed here is the trust anchor - it travels by copy-paste, NOT over the
/// wire. The device fetches one self-contained installer (which embeds the CA)
/// over plain HTTP, the pasted command verifies its SHA-256 equals this value,
/// and only then runs it. Content integrity comes from the hash, so the plain
/// transport is safe.
///
/// `url` is the plain-HTTP installer URL (`http://<ip>:<port>/remote-setup?code=…`).
fn format_remote_setup(url: &str, script_sha256: &str, expires_in_secs: u64) -> String {
    let mins = expires_in_secs / 60;
    format!(
        "{}\n\
         \n\
         \x20 curl -fsS --retry 3 -o yerd-setup.sh '{url}' && [ \"$(openssl dgst -sha256 -r yerd-setup.sh | cut -d' ' -f1)\" = \"{script_sha256}\" ] && sudo bash yerd-setup.sh\n\
         \n\
         {}",
        crate::t!("cli-map-remote-setup-intro"),
        crate::t!("cli-map-remote-setup-how", minutes = mins)
    )
}

fn format_service_state(s: ServiceRunState) -> String {
    match s {
        ServiceRunState::Running => en!("cli-map-state-running"),
        ServiceRunState::Stopped => en!("cli-map-state-stopped"),
        ServiceRunState::Failed => en!("cli-map-state-failed"),
        _ => en!("cli-map-unknown"),
    }
}

/// Flatten tab/CR/LF in a value so a folded or multi-line mail header can't
/// break the tab-separated `yerd mail list` table (the `--json` path needs no
/// such treatment - serde already escapes control bytes).
fn flatten_cell(s: &str) -> String {
    s.replace(['\t', '\r', '\n'], " ")
}

/// Render `yerd mail list` - a tab-separated table of captured emails.
fn format_mails(mails: &[yerd_ipc::MailSummary]) -> String {
    if mails.is_empty() {
        return crate::t!("cli-map-mails-none");
    }
    let mut out = [
        en!("cli-map-col-id"),
        en!("cli-map-col-from"),
        en!("cli-map-col-subject"),
    ]
    .join("\t");
    for m in mails {
        let subject = if m.subject.is_empty() {
            crate::t!("cli-map-mail-no-subject")
        } else {
            flatten_cell(&m.subject)
        };
        let _ = write!(out, "\n{}\t{}\t{}", m.id, flatten_cell(&m.from), subject);
    }
    out
}

/// Render `yerd mail show <id>` - headers followed by the text body (falling
/// back to a note when only an HTML body is present).
fn format_mail(mail: &yerd_ipc::MailDetail) -> String {
    let mut out = aligned_rows(
        &[
            (crate::t!("cli-map-mail-from"), mail.from.clone()),
            (crate::t!("cli-map-mail-to"), mail.to.join(", ")),
            (crate::t!("cli-map-mail-subject"), mail.subject.clone()),
        ],
        1,
    );
    out.push_str("\n\n");
    match (&mail.text_body, &mail.html_body) {
        (Some(text), _) => out.push_str(text),
        (None, Some(_)) => out.push_str(&crate::t!("cli-map-mail-html-only")),
        (None, None) => out.push_str(&crate::t!("cli-map-mail-empty")),
    }
    out
}

fn format_services(services: &[ServiceStatus]) -> String {
    if services.is_empty() {
        return crate::t!("cli-map-services-none");
    }
    let mut out = [
        en!("cli-map-col-service"),
        en!("cli-map-col-state"),
        en!("cli-map-col-port"),
        en!("cli-map-col-version"),
        en!("cli-map-col-enabled"),
        en!("cli-map-col-installed"),
        en!("cli-map-col-update"),
    ]
    .join("\t");
    for s in services {
        if s.installed_versions.is_empty() {
            let _ = write!(
                out,
                "\n{}\t{}\t-\t-\t{}\t-\t-",
                s.service,
                en!("cli-map-not-installed"),
                s.enabled
            );
            continue;
        }
        let version = s
            .selected_version
            .as_deref()
            .or_else(|| s.installed_versions.last().map(String::as_str))
            .unwrap_or("-");
        let port = match s.secondary_port {
            Some(secondary) => format!("{}/{secondary}", s.port),
            None => s.port.to_string(),
        };
        let _ = write!(
            out,
            "\n{}\t{}\t{}\t{}\t{}\t{}\t{}",
            s.service,
            format_service_state(s.state),
            port,
            version,
            s.enabled,
            s.installed_versions.join(","),
            s.update_available.as_deref().unwrap_or("-")
        );
    }
    out
}

/// The oldest version of a tool that counts when found on the user's `PATH`,
/// mirroring the daemon's check (`yerdd::tools::go::MIN_VERSION`).
fn tool_min_version(id: &str) -> Option<&'static str> {
    (id == "go").then_some("1.27")
}

/// Render `yerd tools` as a tab-separated table (tool, status, commands, location).
fn format_tools(tools: &[ToolStatus]) -> String {
    if tools.is_empty() {
        return crate::t!("cli-map-tools-none");
    }
    let mut out = [
        en!("cli-map-col-tool"),
        en!("cli-map-col-status"),
        en!("cli-map-col-commands"),
        en!("cli-map-col-location"),
    ]
    .join("\t");
    for t in tools {
        let base = tool_base_status(t);
        let status = if t.installed && !t.components.is_empty() {
            let parts: Vec<String> = t
                .components
                .iter()
                .map(|c| format!("{} {}", c.name, c.version.as_deref().unwrap_or("-")))
                .collect();
            format!("{base} ({})", parts.join(", "))
        } else {
            base
        };
        let location = t.external_path.as_deref().unwrap_or("-");
        let commands = if t.binaries.is_empty() {
            "-".to_owned()
        } else {
            t.binaries.join(",")
        };
        let _ = write!(out, "\n{}\t{}\t{}\t{}", t.id, status, commands, location);
    }
    out
}

/// `yerd tunnel status --qr`: the usual tunnel table, then each share's public
/// URL with a QR code under it. `--json` and any other reply render as usual.
#[must_use]
pub fn render_tunnels_with_qr(resp: &Response, json: bool) -> Rendered {
    let mut rendered = render(resp, json);
    if let (false, Response::Tunnels { tunnels, .. }) = (json, resp) {
        rendered.stdout.push_str(&format_tunnel_qrs(tunnels));
    }
    rendered
}

/// A QR code per share with a URL. A failed share is skipped: its URL is from
/// the last run and leads nowhere, and the desktop app hides its code too.
fn format_tunnel_qrs(tunnels: &[TunnelInfo]) -> String {
    let mut out = String::new();
    for t in tunnels {
        if t.state == TunnelRunState::Failed {
            continue;
        }
        let Some(url) = t.url.as_deref() else {
            continue;
        };
        let Some(qr) = crate::qr::indented(url, 2) else {
            continue;
        };
        let _ = write!(
            out,
            "\n\n{} ({}): {url}\n{qr}",
            t.site,
            t.provider.display_name()
        );
    }
    out
}

/// A tool's status cell before any component versions: its installed version,
/// an external install, or a too-old copy found on `PATH`.
fn tool_base_status(t: &ToolStatus) -> String {
    if t.installed {
        return t
            .version
            .clone()
            .unwrap_or_else(|| en!("cli-map-tool-installed"));
    }
    if t.external {
        return t.external_version.as_deref().map_or_else(
            || en!("cli-map-tool-external"),
            |v| en!("cli-map-tool-external-version", version = v),
        );
    }
    if t.external_path.is_none() {
        return en!("cli-map-not-installed");
    }
    let found = t.external_version.as_deref().map_or_else(
        || en!("cli-map-tool-found"),
        |v| en!("cli-map-tool-found-version", version = v),
    );
    match tool_min_version(&t.id) {
        Some(min) => en!(
            "cli-map-tool-not-installed-found-needs",
            found = found,
            min = min
        ),
        None => en!("cli-map-tool-not-installed-found", found = found),
    }
}

fn format_tunnels(tunnels: &[TunnelInfo], cloudflared: &CloudflaredStatus) -> String {
    let cf = if cloudflared.installed {
        cloudflared.version.as_deref().map_or_else(
            || format!("cloudflared: {}", crate::t!("cli-map-tool-installed")),
            |v| format!("cloudflared: {v}"),
        )
    } else {
        format!(
            "cloudflared: {}",
            crate::t!("cli-map-tunnels-cloudflared-missing")
        )
    };
    if tunnels.is_empty() {
        return format!("{cf}\n{}", crate::t!("cli-map-tunnels-none"));
    }
    let mut out = format!(
        "{cf}\n\n{}",
        [
            en!("cli-map-col-site"),
            en!("cli-map-col-provider"),
            en!("cli-map-col-state"),
            en!("cli-map-col-url"),
        ]
        .join("\t")
    );
    for t in tunnels {
        let target = t.url.as_deref().or(t.hostname.as_deref()).unwrap_or("-");
        let protected = if t.protected {
            format!("\t{}", en!("cli-map-tunnel-password"))
        } else {
            String::new()
        };
        let static_domain = if t.static_domain {
            format!(" {}", en!("cli-map-tunnel-static-domain"))
        } else {
            String::new()
        };
        let _ = write!(
            out,
            "\n{}\t{}{}\t{}\t{}{}",
            t.site,
            t.provider.display_name(),
            static_domain,
            tunnel_state_label(t),
            target,
            protected
        );
        if let Some(err) = &t.last_error {
            let _ = write!(out, "\n  error: {err}");
        }
        for warning in &t.warnings {
            let _ = write!(out, "\n  warning: {warning}");
        }
    }
    out
}

fn format_tunnel_providers(
    providers: &[yerd_ipc::TunnelProviderStatus],
    default_provider: yerd_core::tunnel_provider::TunnelProvider,
) -> String {
    use yerd_core::tunnel_provider::ProviderReadiness;
    let mut out = [
        en!("cli-map-col-provider"),
        en!("cli-map-col-status"),
        en!("cli-map-col-binary"),
        en!("cli-map-col-settings"),
    ]
    .join("\t");
    for p in providers {
        let status = match p.readiness {
            ProviderReadiness::Ready => en!("cli-map-provider-ready"),
            ProviderReadiness::NeedsSetup => en!("cli-map-provider-needs-setup"),
            ProviderReadiness::NotInstalled => en!("cli-map-not-installed"),
        };
        let binary = provider_binary(p);
        let settings = provider_settings(p);
        let _ = write!(
            out,
            "\n{}\t{status}\t{binary}\t{settings}",
            p.provider.display_name()
        );
    }
    let _ = write!(
        out,
        "\n\n{}",
        crate::t!(
            "cli-map-provider-default",
            provider = default_provider.display_name()
        )
    );
    out
}

/// The provider's binary cell: name and version, where it was found, and any
/// available update.
fn provider_binary(p: &yerd_ipc::TunnelProviderStatus) -> String {
    use yerd_core::tunnel_provider::TunnelProvider;
    let bin_name = match p.provider {
        TunnelProvider::Cloudflare => "cloudflared",
        TunnelProvider::Ngrok => "ngrok",
        TunnelProvider::Zrok => "zrok2",
    };
    let mut binary = match (&p.source, &p.version) {
        (None, _) => "-".to_owned(),
        (Some(_), Some(v)) => format!("{bin_name} {v}"),
        (Some(_), None) => bin_name.to_owned(),
    };
    match (&p.source, &p.path) {
        (Some(yerd_ipc::CloudflaredSource::System), Some(path)) => {
            let _ = write!(binary, " (PATH {path})");
        }
        (Some(yerd_ipc::CloudflaredSource::System), None) => binary.push_str(" (PATH)"),
        (Some(_), _) => binary.push_str(" (Yerd)"),
        (None, _) => {}
    }
    if let Some(update) = &p.update_available {
        let _ = write!(
            binary,
            " - {}",
            crate::t!("cli-map-provider-update", version = update.as_str())
        );
    }
    binary
}

fn provider_settings(p: &yerd_ipc::TunnelProviderStatus) -> String {
    use yerd_core::tunnel_provider::TunnelProvider;
    match p.provider {
        TunnelProvider::Cloudflare if p.configured => {
            crate::t!("cli-map-provider-account-connected")
        }
        TunnelProvider::Cloudflare => crate::t!("cli-map-provider-no-account"),
        TunnelProvider::Ngrok => {
            let token = p.authtoken_hint.as_deref().map_or_else(
                || crate::t!("cli-map-provider-no-token"),
                |h| crate::t!("cli-map-provider-token", hint = h),
            );
            match &p.domain {
                Some(domain) => crate::t!(
                    "cli-map-provider-token-domain",
                    token = token,
                    domain = domain.as_str()
                ),
                None => token,
            }
        }
        TunnelProvider::Zrok if p.configured => crate::t!("cli-map-provider-enabled"),
        TunnelProvider::Zrok => crate::t!("cli-map-provider-not-enabled"),
    }
}

/// The human state label. Every reported failure is being retried: the daemon
/// removes a quick share whose first start fails rather than reporting it, so a
/// failed tunnel of either kind reads as retrying.
fn tunnel_state_label(t: &TunnelInfo) -> String {
    match t.state {
        TunnelRunState::Running => en!("cli-map-tunnel-online"),
        TunnelRunState::Failed => en!("cli-map-tunnel-retrying"),
        TunnelRunState::Connecting => en!("cli-map-tunnel-connecting"),
        TunnelRunState::Reconnecting => en!("cli-map-tunnel-reconnecting"),
        _ => en!("cli-map-unknown"),
    }
}

fn format_named_tunnels(
    tunnels: &[yerd_ipc::NamedTunnelMeta],
    sites: &[yerd_ipc::SiteHostname],
    zone: Option<&str>,
) -> String {
    let mut out = if tunnels.is_empty() {
        crate::t!("cli-map-named-tunnels-none")
    } else {
        let mut s = [en!("cli-map-col-name"), "UUID".to_owned()].join("\t");
        for t in tunnels {
            let _ = write!(s, "\n{}\t{}", t.name, t.uuid);
        }
        s
    };
    if let Some(zone) = zone {
        let _ = write!(
            out,
            "\n\n{}",
            crate::t!("cli-map-named-tunnels-zone", zone = zone)
        );
    }
    if !sites.is_empty() {
        let _ = write!(
            out,
            "\n\n{}\t{}",
            en!("cli-map-col-exposed-site"),
            en!("cli-map-col-hostname")
        );
        for s in sites {
            let protected = if s.protected {
                format!("\t{}", en!("cli-map-tunnel-password"))
            } else {
                String::new()
            };
            let _ = write!(out, "\n{}\t{}{}", s.site, s.hostname, protected);
        }
    }
    out
}

fn format_available_services(services: &[ServiceAvailability]) -> String {
    if services.is_empty() {
        return crate::t!("cli-map-services-none-available");
    }
    let mut out = [
        en!("cli-map-col-service"),
        en!("cli-map-col-available"),
        en!("cli-map-col-installed"),
    ]
    .join("\t");
    for s in services {
        let available = if s.available.is_empty() {
            "-".to_owned()
        } else {
            s.available.join(",")
        };
        let installed = if s.installed.is_empty() {
            "-".to_owned()
        } else {
            s.installed.join(",")
        };
        let _ = write!(out, "\n{}\t{}\t{}", s.service, available, installed);
    }
    out
}

fn format_php_versions(
    installed: &[PhpVersion],
    default: PhpVersion,
    updates: &[yerd_ipc::PhpUpdate],
    settings: &std::collections::BTreeMap<String, String>,
    version_settings: &std::collections::BTreeMap<
        PhpVersion,
        std::collections::BTreeMap<String, String>,
    >,
    directives: &std::collections::BTreeMap<PhpVersion, std::collections::BTreeMap<String, String>>,
    pool: &std::collections::BTreeMap<PhpVersion, std::collections::BTreeMap<String, String>>,
) -> String {
    let mut out = if installed.is_empty() {
        crate::t!("cli-map-php-none-installed", default = default.to_string())
    } else {
        installed
            .iter()
            .map(|v| php_version_line(*v, default, updates))
            .collect::<Vec<_>>()
            .join("\n")
    };
    if !settings.is_empty() {
        let _ = write!(out, "\n\n{}", crate::t!("cli-map-php-settings"));
        for (k, v) in settings {
            let _ = write!(out, "\n  {k} = {v}");
        }
    }
    for v in installed {
        let _ = write!(out, "\n\nPHP {v}:");
        write_php_version_config(
            &mut out,
            settings,
            version_settings.get(v),
            directives.get(v),
            pool.get(v),
        );
    }
    out
}

fn php_version_line(v: PhpVersion, default: PhpVersion, updates: &[yerd_ipc::PhpUpdate]) -> String {
    let mut line = if v == default {
        crate::t!("cli-map-default-suffix", value = v.to_string())
    } else {
        v.to_string()
    };
    if let Some(u) = updates.iter().find(|u| u.version == v) {
        let _ = write!(
            line,
            " - {}",
            crate::t!(
                "cli-map-php-update-available",
                installed = u.installed.clone(),
                latest = u.latest.clone()
            )
        );
    }
    line
}

/// One installed version's block: its overrides of the global settings, its
/// directives, and its effective `pm.max_children`.
fn write_php_version_config(
    out: &mut String,
    settings: &std::collections::BTreeMap<String, String>,
    overrides: Option<&std::collections::BTreeMap<String, String>>,
    dirs: Option<&std::collections::BTreeMap<String, String>>,
    pool: Option<&std::collections::BTreeMap<String, String>>,
) {
    for (k, val) in overrides.into_iter().flatten() {
        let _ = write!(
            out,
            "\n  {k} = {val}  {}",
            crate::t!("cli-map-php-overrides", value = global_of(settings, k))
        );
    }
    for (k, val) in dirs.into_iter().flatten() {
        let _ = write!(out, "\n  {k} = {val}");
    }
    let default = yerd_core::php_pool::DEFAULT_MAX_CHILDREN;
    match yerd_core::php_pool::override_max_children(pool) {
        Some(n) => {
            let _ = write!(
                out,
                "\n  pm.max_children = {n}  {}",
                crate::t!(
                    "cli-map-php-overrides-default",
                    default = default.to_string()
                )
            );
        }
        None => {
            let _ = write!(
                out,
                "\n  pm.max_children = {default}  {}",
                crate::t!("cli-map-default-tag")
            );
        }
    }
}

/// The global value a per-version override shadows, for display; "PHP default"
/// when the setting isn't set globally.
fn global_of(settings: &std::collections::BTreeMap<String, String>, key: &str) -> String {
    settings.get(key).map_or_else(
        || crate::t!("cli-map-php-default"),
        |v| crate::t!("cli-map-php-global", value = v),
    )
}

/// Render the installable versions, tagging the ones already installed. Legacy
/// (< 8.2) versions, when offered, are listed in a separate, clearly-warned
/// section below the supported ones.
fn format_available_php(
    available: &[PhpVersion],
    installed: &[PhpVersion],
    legacy: &[PhpVersion],
) -> String {
    if available.is_empty() && legacy.is_empty() {
        return crate::t!("cli-map-php-none-available");
    }
    let tag = |v: &PhpVersion| {
        if installed.contains(v) {
            crate::t!("cli-map-installed-suffix", value = v.to_string())
        } else {
            v.to_string()
        }
    };
    let mut out = available.iter().map(&tag).collect::<Vec<_>>().join("\n");
    if !legacy.is_empty() {
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        let _ = writeln!(out, "{}", crate::t!("cli-map-php-legacy-heading"));
        out.push_str(&legacy.iter().map(&tag).collect::<Vec<_>>().join("\n"));
    }
    out
}

/// Render the custom-extension registry, grouped by version, tagging any entry
/// whose `.so` is missing on disk.
fn format_php_extensions(
    by_version: &std::collections::BTreeMap<PhpVersion, Vec<yerd_ipc::PhpExtInfo>>,
) -> String {
    use std::fmt::Write as _;
    if by_version.is_empty() {
        return crate::t!("cli-map-php-ext-none");
    }
    let mut out = String::new();
    for (v, exts) in by_version {
        let _ = writeln!(out, "PHP {v}:");
        for e in exts {
            let kind = if e.zend {
                "zend_extension"
            } else {
                "extension"
            };
            let missing = if e.present {
                String::new()
            } else {
                format!("  {}", crate::t!("cli-map-php-ext-missing"))
            };
            let _ = writeln!(out, "  {} [{kind}] {}{missing}", e.name, e.path);
        }
    }
    out.trim_end().to_owned()
}

/// Render a [`StatusReport`] as a human-readable block.
#[allow(clippy::too_many_lines)]
fn format_status(r: &StatusReport) -> String {
    use std::fmt::Write;
    let daemon = crate::t!("cli-map-status-label-daemon");
    let version_label = crate::t!("cli-map-status-label-version");
    let tld = crate::t!("cli-map-status-label-tld");
    let http = crate::t!("cli-map-status-label-http");
    let https = crate::t!("cli-map-status-label-https");
    let ports = crate::t!("cli-map-status-label-ports");
    let dns = crate::t!("cli-map-status-label-dns");
    let ca = crate::t!("cli-map-status-label-ca");
    let resolver = crate::t!("cli-map-status-label-resolver");
    let load = crate::t!("cli-map-status-label-load");
    let sites = crate::t!("cli-map-status-label-sites");
    let php = crate::t!("cli-map-status-label-php");
    let width = [
        &daemon,
        &version_label,
        &tld,
        &http,
        &https,
        &ports,
        &dns,
        &ca,
        &resolver,
        &load,
        &sites,
        &php,
    ]
    .iter()
    .map(|l| column_width(l))
    .max()
    .unwrap_or(0)
        + 2;
    let row = |label: &str, value: &str| format!("{}{value}", padded_cell(label, width));
    let mut s = String::new();
    let rss = r
        .daemon_rss_bytes
        .map(|b| format!(", rss {}", fmt_bytes(b)))
        .unwrap_or_default();
    let running = crate::t!(
        "cli-map-status-daemon-running",
        pid = r.daemon_pid.to_string(),
        uptime = fmt_duration(r.uptime_secs),
        rss = rss
    );
    let _ = writeln!(s, "{}", row(&daemon, &running));
    let version = if r.daemon_version.is_empty() {
        crate::t!("cli-map-unknown")
    } else {
        r.daemon_version.clone()
    };
    let _ = writeln!(s, "{}", row(&version_label, &version));
    let _ = writeln!(s, "{}", row(&tld, &format!(".{}", r.tld)));
    let redirected = r.port_redirect == Some(true);
    if let Some(u) = r.web_unbound {
        let _ = writeln!(
            s,
            "{}",
            row(
                &http,
                &crate::t!("cli-map-status-http-unbound", port = u.http.to_string())
            )
        );
        let _ = writeln!(
            s,
            "{}",
            row(
                &https,
                &crate::t!("cli-map-status-https-unbound", port = u.https.to_string())
            )
        );
    } else {
        let _ = writeln!(s, "{}", row(&http, &fmt_port(r.http, redirected)));
        let _ = writeln!(s, "{}", row(&https, &fmt_port(r.https, redirected)));
    }
    if r.foreign_web_listener == Some(true) {
        let _ = writeln!(
            s,
            "{}",
            row(&ports, &crate::t!("cli-map-status-ports-conflict"))
        );
    }
    if let Some(line) = redirect_stale_line(r) {
        let _ = writeln!(s, "{}", row(&ports, &line));
    }
    if let Some(port) = r.dns_unbound {
        let _ = writeln!(
            s,
            "{}",
            row(
                &dns,
                &crate::t!("cli-map-status-dns-unbound", port = port.to_string())
            )
        );
    } else {
        let _ = writeln!(s, "{}", row(&dns, &r.dns_addr.to_string()));
    }
    let _ = writeln!(
        s,
        "{}",
        row(
            &ca,
            &crate::t!(
                "cli-map-status-ca-trusted",
                trusted = fmt_tristate(r.ca.trusted_system),
                path = r.ca.path.display().to_string()
            )
        )
    );
    let _ = writeln!(
        s,
        "{}",
        row(
            &resolver,
            &crate::t!(
                "cli-map-status-resolver-installed",
                installed = fmt_tristate(r.resolver_installed)
            )
        )
    );
    if let Some(hint) = resolver_hint(r) {
        let _ = writeln!(s, "{}", row("", &format!("→ {hint}")));
    }
    if let Some([one, five, fifteen]) = r.load_avg {
        let _ = writeln!(
            s,
            "{}",
            row(
                &load,
                &format!(
                    "{} {} {}",
                    fmt_centi(one),
                    fmt_centi(five),
                    fmt_centi(fifteen)
                )
            )
        );
    }
    let _ = writeln!(
        s,
        "{}",
        row(
            &sites,
            &crate::t!(
                "cli-map-status-sites",
                parked = r.sites.parked,
                linked = r.sites.linked,
                secured = r.sites.secured
            )
        )
    );

    if r.php.is_empty() {
        let _ = write!(s, "\n{}", row(&php, &crate::t!("cli-map-status-php-none")));
        return s;
    }
    let _ = write!(s, "\n{php}");
    for p in &r.php {
        let _ = write!(s, "{}", format_php_pool_line(p, r.default_php));
    }
    s
}

/// The hint to install the resolver, shown when it is missing and the web
/// listeners are bound.
fn resolver_hint(r: &StatusReport) -> Option<String> {
    if r.resolver_installed != Some(false) || r.web_unbound.is_some() {
        return None;
    }
    let port = if r.http.bound == 80 {
        String::new()
    } else {
        format!(":{}", r.http.bound)
    };
    Some(crate::t!(
        "cli-map-status-resolver-hint",
        port = port,
        tld = r.tld.as_str()
    ))
}

/// Render one PHP pool's status line (leading `"\n  "`), used by [`format_status`].
fn format_php_pool_line(p: &PhpPoolStatus, default_php: PhpVersion) -> String {
    use std::fmt::Write;
    let default = if p.version == default_php {
        format!(" {}", crate::t!("cli-map-default-tag"))
    } else {
        String::new()
    };
    let state = match p.state {
        PoolRunState::Running => crate::t!("cli-map-state-running"),
        PoolRunState::Stopped => crate::t!("cli-map-state-stopped"),
        PoolRunState::Failed => crate::t!("cli-map-state-failed"),
        _ => "?".to_owned(),
    };
    let mut line = format!("\n  {}{default}  {state}", p.version);
    if let Some(pid) = p.pid {
        let _ = write!(line, "  pid {pid}");
    }
    if let Some(listen) = &p.listen {
        let _ = write!(line, "  {listen}");
    }
    if let Some(rss) = p.rss_bytes {
        let _ = write!(line, "  rss {}", fmt_bytes(rss));
    }
    if let Some(update) = &p.update_available {
        let _ = write!(line, "  update→{update}");
    }
    line
}

/// Render the doctor findings as ✓/⚠/✗ lines with remedies.
fn format_doctor(items: &[Diagnosis]) -> String {
    use std::fmt::Write;
    if items.is_empty() {
        return crate::t!("cli-map-doctor-no-findings");
    }
    let mut s = String::new();
    for (i, d) in items.iter().enumerate() {
        if i > 0 {
            s.push('\n');
        }
        let _ = write!(s, "{} {}", severity_mark(d.severity), d.title);
        if !d.detail.is_empty() {
            let _ = write!(s, "\n    {}", d.detail);
        }
        if let Some(remedy) = &d.remedy {
            let _ = write!(s, "\n    → {remedy}");
        }
    }
    s
}

/// Render a [`FixReport`]: what was fixed, then what still needs attention.
fn format_fix(report: &FixReport) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    if report.performed.is_empty() {
        s.push_str(&crate::t!("cli-map-doctor-no-fixes"));
    } else {
        s.push_str(&crate::t!("cli-map-doctor-applied-fixes"));
        for f in &report.performed {
            let mark = if f.ok { "✓" } else { "✗" };
            let _ = write!(s, "\n  {mark} {}", f.message);
        }
    }
    if !report.manual.is_empty() {
        let _ = write!(s, "\n\n{}", crate::t!("cli-map-doctor-needs-attention"));
        for d in &report.manual {
            let _ = write!(s, "\n  {} {}", severity_mark(d.severity), d.title);
            if let Some(remedy) = &d.remedy {
                let _ = write!(s, "\n      → {remedy}");
            }
        }
    }
    s
}

fn severity_mark(sev: Severity) -> &'static str {
    match sev {
        Severity::Ok => "✓",
        Severity::Warn => "⚠",
        Severity::Fail => "✗",
        _ => "•",
    }
}

fn fmt_port(p: PortStatus, redirected: bool) -> String {
    if p.fell_back {
        let tag = if redirected {
            crate::t!("cli-map-port-redirected")
        } else {
            crate::t!("cli-map-port-fallback")
        };
        format!("{} → {} ({tag})", p.requested, p.bound)
    } else {
        p.bound.to_string()
    }
}

fn fmt_tristate(b: Option<bool>) -> String {
    match b {
        Some(true) => crate::t!("cli-map-yes"),
        Some(false) => crate::t!("cli-map-no"),
        None => crate::t!("cli-map-unknown"),
    }
}

/// The `ports` status message when an installed macOS port forwarder targets a
/// port the daemon is no longer serving. The host (loopback) case takes
/// precedence and names both elevate commands; a LAN-only mismatch (host fine)
/// names the LAN step. `None` when nothing is stale. Mirrors the doctor's stale
/// findings.
fn redirect_stale_line(r: &StatusReport) -> Option<String> {
    let mismatched =
        |t: yerd_ipc::PortRedirectTargets| t.http != r.http.bound || t.https != r.https.bound;
    if r.port_redirect_targets.is_some_and(mismatched) {
        return Some(crate::t!("cli-map-status-stale-redirect"));
    }
    if r.lan_enabled && r.lan_redirect_targets.is_some_and(mismatched) {
        return Some(crate::t!("cli-map-status-stale-lan-redirect"));
    }
    None
}

/// Render integer hundredths (e.g. `152`) as a decimal (`1.52`).
fn fmt_centi(c: u32) -> String {
    format!("{}.{:02}", c / 100, c % 100)
}

/// Human-readable uptime, coarse-grained.
fn fmt_duration(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, (secs % 3600) / 60, secs % 60);
    if h > 0 {
        format!("{h}h{m}m")
    } else if m > 0 {
        format!("{m}m{s}s")
    } else {
        format!("{s}s")
    }
}

/// Human-readable byte size (integer math; no float-cast lints).
fn fmt_bytes(b: u64) -> String {
    if b < 1024 {
        return format!("{b} B");
    }
    let kib = b / 1024;
    if kib < 1024 {
        return format!("{kib} KiB");
    }
    let mib_whole = kib / 1024;
    let mib_tenths = (kib % 1024) * 10 / 1024;
    format!("{mib_whole}.{mib_tenths} MiB")
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use yerd_ipc::ErrorCode;

    #[test]
    fn license_notice_is_shown_for_mongodb_and_elasticsearch_installs() {
        use clap::Parser as _;
        let notice = Some(yerd_services::mongodb::MONGODB_LICENSE_NOTICE_ID);
        let elastic = Some(yerd_services::elasticsearch::LICENSE_NOTICE_ID);
        for (args, want) in [
            (
                vec!["yerd", "service", "install", "elasticsearch", "9.6.0"],
                elastic,
            ),
            (
                vec!["yerd", "service", "add", "--type", "elasticsearch"],
                elastic,
            ),
            (vec!["yerd", "service", "update", "elasticsearch"], elastic),
            (
                vec!["yerd", "service", "install", "mongodb", "8.0.38"],
                notice,
            ),
            (
                vec!["yerd", "service", "change-version", "mongodb", "7.0.48"],
                notice,
            ),
            (vec!["yerd", "service", "add", "--type", "mongodb"], notice),
            (vec!["yerd", "service", "update", "mongodb"], notice),
            (vec!["yerd", "service", "update", "redis"], None),
            (vec!["yerd", "service", "install", "mysql", "8.4"], None),
            (
                vec!["yerd", "service", "change-version", "mysql", "9.1"],
                None,
            ),
            (vec!["yerd", "service", "add", "--type", "mysql"], None),
            (
                vec![
                    "yerd", "service", "add", "--type", "reverb", "--site", "blog",
                ],
                None,
            ),
            (vec!["yerd", "service", "start", "mongodb"], None),
        ] {
            let cli = crate::cli::Cli::try_parse_from(&args).unwrap();
            assert_eq!(license_notice_id(&cli.command), want, "{args:?}");
        }
    }

    #[test]
    fn format_tunnels_renders_each_run_state() {
        let cf = CloudflaredStatus {
            installed: true,
            version: None,
            source: None,
            logged_in: false,
            update_available: None,
        };
        for (state, label) in [
            (TunnelRunState::Running, "online"),
            (TunnelRunState::Failed, "failed, retrying"),
            (TunnelRunState::Connecting, "connecting"),
            (TunnelRunState::Reconnecting, "reconnecting"),
        ] {
            let tunnel = TunnelInfo {
                site: "app".into(),
                kind: yerd_ipc::TunnelKind::Quick,
                state,
                url: Some("https://x.trycloudflare.com".into()),
                hostname: None,
                last_error: None,
                protected: false,
                warnings: Vec::new(),
                provider: yerd_core::tunnel_provider::TunnelProvider::Cloudflare,
                static_domain: false,
            };
            let out = format_tunnels(&[tunnel], &cf);
            assert!(
                out.contains(&format!(
                    "\napp\tCloudflare\t{label}\thttps://x.trycloudflare.com"
                )),
                "{out}"
            );
        }
    }

    fn tunnel_info(kind: yerd_ipc::TunnelKind, state: TunnelRunState) -> TunnelInfo {
        TunnelInfo {
            site: "app".into(),
            kind,
            state,
            url: None,
            hostname: Some("app.example.com".into()),
            last_error: None,
            protected: false,
            warnings: Vec::new(),
            provider: yerd_core::tunnel_provider::TunnelProvider::Cloudflare,
            static_domain: false,
        }
    }

    fn installed_cloudflared() -> CloudflaredStatus {
        CloudflaredStatus {
            installed: true,
            version: None,
            source: None,
            logged_in: true,
            update_available: None,
        }
    }

    #[test]
    fn failed_tunnels_of_either_kind_render_as_retrying() {
        let cf = installed_cloudflared();
        for (kind, label) in [
            (yerd_ipc::TunnelKind::Named, "failed, retrying"),
            (yerd_ipc::TunnelKind::Quick, "failed, retrying"),
        ] {
            let out = format_tunnels(&[tunnel_info(kind, TunnelRunState::Failed)], &cf);
            assert!(
                out.contains(&format!("\napp\tCloudflare\t{label}\tapp.example.com")),
                "{out}"
            );
        }
    }

    #[test]
    fn format_tunnels_renders_last_error_warnings_and_protected() {
        let mut tunnel = tunnel_info(yerd_ipc::TunnelKind::Quick, TunnelRunState::Reconnecting);
        tunnel.last_error = Some("connection refused".into());
        tunnel.protected = true;
        tunnel.warnings = vec!["Vite dev server is running".into(), "SESSION_DOMAIN".into()];
        let out = format_tunnels(&[tunnel], &installed_cloudflared());
        assert!(
            out.contains("\napp\tCloudflare\treconnecting\tapp.example.com\t(password)"),
            "{out}"
        );
        assert!(out.contains("\n  error: connection refused"), "{out}");
        assert!(
            out.contains("\n  warning: Vite dev server is running\n  warning: SESSION_DOMAIN"),
            "{out}"
        );
    }

    #[test]
    fn format_tunnels_points_a_missing_cloudflared_at_the_tool_install() {
        let cf = CloudflaredStatus {
            installed: false,
            ..installed_cloudflared()
        };
        let out = format_tunnels(&[], &cf);
        assert!(out.contains("yerd install tool cloudflared"), "{out}");
    }

    #[test]
    fn format_tunnels_omits_extras_when_absent() {
        let tunnel = tunnel_info(yerd_ipc::TunnelKind::Named, TunnelRunState::Running);
        let out = format_tunnels(&[tunnel], &installed_cloudflared());
        assert!(
            out.ends_with("\napp\tCloudflare\tonline\tapp.example.com"),
            "{out}"
        );
        assert!(!out.contains("error:"), "{out}");
        assert!(!out.contains("warning:"), "{out}");
        assert!(!out.contains("(password)"), "{out}");
    }

    #[test]
    fn format_tunnels_renders_the_provider_column() {
        use yerd_core::tunnel_provider::TunnelProvider;
        let mut ngrok = tunnel_info(yerd_ipc::TunnelKind::Quick, TunnelRunState::Running);
        ngrok.provider = TunnelProvider::Ngrok;
        ngrok.static_domain = true;
        ngrok.hostname = None;
        ngrok.url = Some("https://demo.ngrok-free.app".into());
        let mut zrok = tunnel_info(yerd_ipc::TunnelKind::Quick, TunnelRunState::Connecting);
        zrok.provider = TunnelProvider::Zrok;
        zrok.hostname = None;
        let out = format_tunnels(&[ngrok, zrok], &installed_cloudflared());
        assert!(out.contains("\n\nSITE\tPROVIDER\tSTATE\tURL\n"), "{out}");
        assert!(
            out.contains("\napp\tngrok (static domain)\tonline\thttps://demo.ngrok-free.app"),
            "{out}"
        );
        assert!(out.ends_with("\napp\tzrok\tconnecting\t-"), "{out}");
    }

    #[test]
    fn tunnel_share_and_stop_map_their_provider() {
        use crate::cli::TunnelProviderArg;
        use yerd_core::tunnel_provider::TunnelProvider;
        for (action, expected) in [
            (
                TunnelAction::Share {
                    site: "app".into(),
                    provider: None,
                    random_url: false,
                },
                Request::StartQuickTunnel {
                    site: "app".into(),
                    provider: None,
                    random_url: false,
                },
            ),
            (
                TunnelAction::Share {
                    site: "app".into(),
                    provider: Some(TunnelProviderArg::Ngrok),
                    random_url: true,
                },
                Request::StartQuickTunnel {
                    site: "app".into(),
                    provider: Some(TunnelProvider::Ngrok),
                    random_url: true,
                },
            ),
            (
                TunnelAction::Stop {
                    site: "app".into(),
                    provider: None,
                },
                Request::StopTunnel {
                    site: "app".into(),
                    provider: None,
                },
            ),
            (
                TunnelAction::Stop {
                    site: "app".into(),
                    provider: Some(TunnelProviderArg::Zrok),
                },
                Request::StopTunnel {
                    site: "app".into(),
                    provider: Some(TunnelProvider::Zrok),
                },
            ),
        ] {
            assert_eq!(tunnel_request(&action).unwrap(), expected, "{action:?}");
        }
    }

    #[test]
    fn tunnel_provider_actions_map_to_requests() {
        use crate::cli::TunnelProviderArg;
        use yerd_core::tunnel_provider::TunnelProvider;
        let token = |t: Option<&str>, clear: bool| TunnelAction::Ngrok {
            action: NgrokAction::Token {
                token: t.map(str::to_owned),
                clear,
            },
        };
        let domain = |d: Option<&str>, clear: bool| TunnelAction::Ngrok {
            action: NgrokAction::Domain {
                domain: d.map(str::to_owned),
                clear,
            },
        };
        for (action, expected) in [
            (TunnelAction::Providers, Request::ListTunnelProviders),
            (
                token(Some("tok"), false),
                Request::SetNgrokAuthtoken {
                    authtoken: Some("tok".into()),
                },
            ),
            (
                token(None, true),
                Request::SetNgrokAuthtoken { authtoken: None },
            ),
            (
                domain(Some("x.ngrok-free.app"), false),
                Request::SetNgrokDomain {
                    domain: Some("x.ngrok-free.app".into()),
                },
            ),
            (domain(None, true), Request::SetNgrokDomain { domain: None }),
            (
                TunnelAction::Zrok {
                    action: ZrokAction::Enable {
                        token: Some("zt".into()),
                    },
                },
                Request::EnableZrok { token: "zt".into() },
            ),
            (
                TunnelAction::Zrok {
                    action: ZrokAction::Disable,
                },
                Request::DisableZrok,
            ),
            (
                TunnelAction::Default {
                    provider: TunnelProviderArg::Ngrok,
                },
                Request::SetDefaultTunnelProvider {
                    provider: TunnelProvider::Ngrok,
                },
            ),
        ] {
            assert_eq!(tunnel_request(&action).unwrap(), expected, "{action:?}");
            assert_eq!(stdin_secret_prompt(&action), None, "{action:?}");
        }
    }

    #[test]
    fn omitted_tokens_are_read_from_stdin() {
        let ngrok = TunnelAction::Ngrok {
            action: NgrokAction::Token {
                token: None,
                clear: false,
            },
        };
        let zrok = TunnelAction::Zrok {
            action: ZrokAction::Enable { token: None },
        };
        for action in [&ngrok, &zrok] {
            assert!(matches!(
                tunnel_request(action),
                Err(ClientError::Usage(m)) if m == "token required"
            ));
            assert!(stdin_secret_prompt(action).is_some());
        }
        assert_eq!(
            tunnel_secret_request(&ngrok, "tok".into()).unwrap(),
            Request::SetNgrokAuthtoken {
                authtoken: Some("tok".into())
            }
        );
        assert_eq!(
            tunnel_secret_request(&zrok, "zt".into()).unwrap(),
            Request::EnableZrok { token: "zt".into() }
        );
        assert!(tunnel_secret_request(&TunnelAction::Providers, "x".into()).is_err());
    }

    fn share(site: &str, provider: TunnelProvider) -> TunnelInfo {
        TunnelInfo {
            site: site.into(),
            provider,
            hostname: None,
            ..tunnel_info(yerd_ipc::TunnelKind::Quick, TunnelRunState::Running)
        }
    }

    #[test]
    fn tunnel_status_qr_appends_a_code_per_share_url() {
        let mut live = share("app", TunnelProvider::Cloudflare);
        live.url = Some("https://abc.trycloudflare.com".into());
        let pending = share("blog", TunnelProvider::Ngrok);
        let mut failed = share("shop", TunnelProvider::Cloudflare);
        failed.url = Some("https://stale.trycloudflare.com".into());
        failed.state = TunnelRunState::Failed;
        let resp = Response::Tunnels {
            tunnels: vec![live, pending, failed],
            cloudflared: installed_cloudflared(),
        };
        let plain = render(&resp, false).stdout;
        let with_qr = render_tunnels_with_qr(&resp, false).stdout;
        assert!(with_qr.starts_with(&plain));
        let extra = &with_qr[plain.len()..];
        assert!(
            extra.contains("app (Cloudflare): https://abc.trycloudflare.com\n"),
            "{extra}"
        );
        assert!(
            !extra.contains("blog"),
            "a share without a URL gets no code"
        );
        assert!(
            !extra.contains("stale"),
            "a failed share's stale URL gets no code"
        );
        assert!(extra.contains('\u{2588}'));
        assert_eq!(
            render_tunnels_with_qr(&resp, true).stdout,
            render(&resp, true).stdout
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn check_provider_start_spots_a_daemon_that_ignored_the_provider() {
        type Case = (
            &'static str,
            TunnelProvider,
            Option<Vec<TunnelInfo>>,
            Vec<TunnelInfo>,
            ProviderStartCheck,
        );
        let cf = || share("app", TunnelProvider::Cloudflare);
        let ngrok = || share("app", TunnelProvider::Ngrok);
        let zrok_blog = || share("blog", TunnelProvider::Zrok);
        let other = || share("blog", TunnelProvider::Cloudflare);
        let third = || share("shop", TunnelProvider::Cloudflare);
        let ok = ProviderStartCheck {
            unsupported: false,
            stop_cloudflare: None,
            cleanup_unknown: false,
        };
        let unsupported = |stop: Option<&str>| ProviderStartCheck {
            unsupported: true,
            stop_cloudflare: stop.map(str::to_owned),
            cleanup_unknown: false,
        };
        let unknown = ProviderStartCheck {
            unsupported: true,
            stop_cloudflare: None,
            cleanup_unknown: true,
        };
        let cases: Vec<Case> = vec![
            (
                "cloudflare asked",
                TunnelProvider::Cloudflare,
                Some(vec![]),
                vec![cf()],
                ok.clone(),
            ),
            (
                "share present",
                TunnelProvider::Ngrok,
                Some(vec![]),
                vec![cf(), ngrok()],
                ok.clone(),
            ),
            (
                "share present under the daemon's canonical name",
                TunnelProvider::Ngrok,
                None,
                vec![ngrok()],
                ok.clone(),
            ),
            (
                "another site shares through the provider",
                TunnelProvider::Zrok,
                Some(vec![]),
                vec![zrok_blog()],
                ok.clone(),
            ),
            (
                "old daemon created cloudflare",
                TunnelProvider::Ngrok,
                Some(vec![other()]),
                vec![other(), cf()],
                unsupported(Some("app")),
            ),
            (
                "old daemon, created share found by diff alone",
                TunnelProvider::Zrok,
                Some(vec![]),
                vec![cf()],
                unsupported(Some("app")),
            ),
            (
                "cloudflare existed",
                TunnelProvider::Ngrok,
                Some(vec![cf()]),
                vec![cf()],
                unsupported(None),
            ),
            (
                "prior list unknown",
                TunnelProvider::Ngrok,
                None,
                vec![cf()],
                unknown.clone(),
            ),
            (
                "nothing came back",
                TunnelProvider::Zrok,
                Some(vec![other()]),
                vec![other()],
                unsupported(None),
            ),
            (
                "two new cloudflare shares are ambiguous",
                TunnelProvider::Ngrok,
                Some(vec![]),
                vec![cf(), third()],
                unknown,
            ),
        ];
        for (label, provider, before, after, want) in cases {
            assert_eq!(
                check_provider_start(provider, before.as_deref(), &after),
                want,
                "{label}"
            );
        }
    }

    #[test]
    fn cleanup_failed_message_names_the_manual_stop() {
        assert_eq!(
            cleanup_failed_message("app"),
            "app may still be public through its Cloudflare quick link - stop it with `yerd tunnel stop app --provider cloudflare`"
        );
    }

    #[test]
    fn cleanup_unknown_message_names_status_and_the_manual_stop() {
        let m = cleanup_unknown_message();
        assert!(m.contains("`yerd tunnel status`"), "{m}");
        assert!(
            m.contains("`yerd tunnel stop <site> --provider cloudflare`"),
            "{m}"
        );
    }

    #[test]
    fn unsupported_provider_message_names_the_provider() {
        assert_eq!(
            unsupported_provider_message(TunnelProvider::Zrok),
            "The running Yerd daemon doesn't support zrok sharing yet - restart Yerd and try again"
        );
    }

    fn provider_status(
        provider: yerd_core::tunnel_provider::TunnelProvider,
        readiness: yerd_core::tunnel_provider::ProviderReadiness,
    ) -> yerd_ipc::TunnelProviderStatus {
        yerd_ipc::TunnelProviderStatus {
            provider,
            readiness,
            version: None,
            source: None,
            path: None,
            update_available: None,
            configured: false,
            authtoken_hint: None,
            domain: None,
        }
    }

    #[test]
    fn format_tunnel_providers_cases() {
        use yerd_core::tunnel_provider::{ProviderReadiness, TunnelProvider};
        let cloudflare = yerd_ipc::TunnelProviderStatus {
            version: Some("2026.6.1".into()),
            source: Some(yerd_ipc::CloudflaredSource::Managed),
            configured: true,
            ..provider_status(TunnelProvider::Cloudflare, ProviderReadiness::Ready)
        };
        let ngrok = yerd_ipc::TunnelProviderStatus {
            version: Some("3.18.4".into()),
            source: Some(yerd_ipc::CloudflaredSource::Managed),
            update_available: Some("3.19.0".into()),
            configured: true,
            authtoken_hint: Some("2fXk••••••••Qa".into()),
            domain: Some("x.ngrok-free.app".into()),
            ..provider_status(TunnelProvider::Ngrok, ProviderReadiness::Ready)
        };
        let zrok = yerd_ipc::TunnelProviderStatus {
            version: Some("2.0.11".into()),
            source: Some(yerd_ipc::CloudflaredSource::System),
            path: Some("/opt/bin/zrok2".into()),
            configured: true,
            ..provider_status(TunnelProvider::Zrok, ProviderReadiness::Ready)
        };
        let out = format_tunnel_providers(&[cloudflare, ngrok, zrok], TunnelProvider::Ngrok);
        assert_eq!(
            out,
            "PROVIDER\tSTATUS\tBINARY\tSETTINGS\n\
             Cloudflare\tready\tcloudflared 2026.6.1 (Yerd)\taccount connected\n\
             ngrok\tready\tngrok 3.18.4 (Yerd) - update 3.19.0 in Tooling\ttoken 2fXk••••••••Qa, domain x.ngrok-free.app\n\
             zrok\tready\tzrok2 2.0.11 (PATH /opt/bin/zrok2)\tenabled\n\n\
             default for new shares: ngrok"
        );

        let missing = [
            provider_status(TunnelProvider::Cloudflare, ProviderReadiness::NotInstalled),
            provider_status(TunnelProvider::Ngrok, ProviderReadiness::NotInstalled),
            provider_status(TunnelProvider::Zrok, ProviderReadiness::NotInstalled),
        ];
        let out = format_tunnel_providers(&missing, TunnelProvider::Cloudflare);
        assert!(
            out.contains("\nCloudflare\tnot installed\t-\tno account"),
            "{out}"
        );
        assert!(out.contains("\nngrok\tnot installed\t-\tno token"), "{out}");
        assert!(
            out.contains("\nzrok\tnot installed\t-\tnot enabled"),
            "{out}"
        );
        assert!(out.ends_with("default for new shares: Cloudflare"), "{out}");
    }

    #[test]
    fn format_named_tunnels_marks_protected_sites() {
        let sites = [
            yerd_ipc::SiteHostname {
                site: "a".into(),
                hostname: "a.example.com".into(),
                protected: true,
            },
            yerd_ipc::SiteHostname {
                site: "b".into(),
                hostname: "b.example.com".into(),
                protected: false,
            },
        ];
        let out = format_named_tunnels(&[], &sites, None);
        assert!(out.contains("\na\ta.example.com\t(password)"), "{out}");
        assert!(out.ends_with("\nb\tb.example.com"), "{out}");
    }

    #[test]
    fn maps_tunnel_password_set_and_clear() {
        assert_eq!(
            to_request(&Command::Tunnel {
                action: TunnelAction::Password {
                    site: "app".into(),
                    password: Some("hunter2".into()),
                    clear: false,
                }
            })
            .unwrap(),
            Request::SetTunnelPassword {
                site: "app".into(),
                password: Some("hunter2".into()),
            }
        );
        assert_eq!(
            to_request(&Command::Tunnel {
                action: TunnelAction::Password {
                    site: "app".into(),
                    password: None,
                    clear: true,
                }
            })
            .unwrap(),
            Request::SetTunnelPassword {
                site: "app".into(),
                password: None,
            }
        );
    }

    #[test]
    fn maps_publish_and_unpublish_to_named_start_and_stop() {
        assert_eq!(
            to_request(&Command::Tunnel {
                action: TunnelAction::Publish
            })
            .unwrap(),
            Request::StartNamedTunnel
        );
        assert_eq!(
            to_request(&Command::Tunnel {
                action: TunnelAction::Unpublish
            })
            .unwrap(),
            Request::StopNamedTunnel
        );
    }

    fn proxy_cmd(action: crate::cli::OutboundProxyAction) -> Command {
        Command::Network {
            action: crate::cli::NetworkAction::Proxy { action },
        }
    }

    #[test]
    fn maps_network_proxy_commands() {
        use crate::cli::OutboundProxyAction as ProxyAction;
        use yerd_core::network::OutboundProxyMode;
        let cases = [
            (ProxyAction::Status, Request::GetNetworkSettings),
            (ProxyAction::Test, Request::TestNetwork),
            (
                ProxyAction::Set {
                    url: "http://proxy:3128".into(),
                    https: None,
                    no_proxy: None,
                },
                Request::SetNetworkSettings {
                    mode: OutboundProxyMode::Manual,
                    http_proxy: Some("http://proxy:3128".into()),
                    https_proxy: Some(String::new()),
                    no_proxy: None,
                },
            ),
            (
                ProxyAction::Set {
                    url: "http://a:1".into(),
                    https: Some("http://b:2".into()),
                    no_proxy: Some(vec!["corp.com".into(), "10.0.0.0/8".into()]),
                },
                Request::SetNetworkSettings {
                    mode: OutboundProxyMode::Manual,
                    http_proxy: Some("http://a:1".into()),
                    https_proxy: Some("http://b:2".into()),
                    no_proxy: Some(vec!["corp.com".into(), "10.0.0.0/8".into()]),
                },
            ),
            (
                ProxyAction::System,
                Request::SetNetworkSettings {
                    mode: OutboundProxyMode::System,
                    http_proxy: None,
                    https_proxy: None,
                    no_proxy: None,
                },
            ),
            (
                ProxyAction::Off,
                Request::SetNetworkSettings {
                    mode: OutboundProxyMode::Off,
                    http_proxy: None,
                    https_proxy: None,
                    no_proxy: None,
                },
            ),
        ];
        for (action, expected) in cases {
            assert_eq!(to_request(&proxy_cmd(action)).unwrap(), expected);
        }
    }

    #[test]
    fn parses_network_proxy_set_flags() {
        use clap::Parser as _;
        let cli = crate::cli::Cli::try_parse_from([
            "yerd",
            "network",
            "proxy",
            "set",
            "http://p:1",
            "--https",
            "http://s:2",
            "--no-proxy",
            "corp.com,10.0.0.0/8",
        ])
        .unwrap();
        let Command::Network {
            action: crate::cli::NetworkAction::Proxy { action },
        } = cli.command
        else {
            panic!("expected network proxy");
        };
        assert_eq!(
            action,
            crate::cli::OutboundProxyAction::Set {
                url: "http://p:1".into(),
                https: Some("http://s:2".into()),
                no_proxy: Some(vec!["corp.com".into(), "10.0.0.0/8".into()]),
            }
        );
    }

    #[test]
    fn renders_network_status_redacted() {
        use yerd_core::network::{OutboundProxyMode, ProxySource};
        let resp = Response::NetworkSettings {
            settings: Box::new(yerd_ipc::NetworkSettings {
                mode: OutboundProxyMode::Manual,
                http_proxy: Some("http://u:***@proxy:3128".into()),
                https_proxy: None,
                no_proxy: vec![".corp.com".into()],
                effective: Some(yerd_ipc::EffectiveProxy {
                    mode: OutboundProxyMode::Manual,
                    source: ProxySource::Manual,
                    http_proxy: Some("http://u:***@proxy:3128".into()),
                    https_proxy: Some("http://u:***@proxy:3128".into()),
                    bypass: vec!["localhost".into(), ".test".into(), ".corp.com".into()],
                }),
            }),
        };
        let r = render(&resp, false);
        assert_eq!(r.code, 0);
        assert!(r.stdout.contains("mode: manual"), "{}", r.stdout);
        assert!(r.stdout.contains("http://u:***@proxy:3128"), "{}", r.stdout);
        assert!(r.stdout.contains("(from manual setting)"), "{}", r.stdout);
        assert!(
            r.stdout.contains("bypass: localhost, .test, .corp.com"),
            "{}",
            r.stdout
        );

        let direct = Response::NetworkSettings {
            settings: Box::new(yerd_ipc::NetworkSettings {
                mode: OutboundProxyMode::System,
                http_proxy: None,
                https_proxy: None,
                no_proxy: vec![],
                effective: Some(yerd_ipc::EffectiveProxy {
                    mode: OutboundProxyMode::System,
                    source: ProxySource::None,
                    http_proxy: None,
                    https_proxy: None,
                    bypass: vec![],
                }),
            }),
        };
        assert!(render(&direct, false).stdout.contains("in use: direct"));
    }

    #[test]
    fn renders_network_test_and_exit_code() {
        use yerd_core::network::ProxySource;
        let result = |ok: bool| Response::NetworkTest {
            result: Box::new(yerd_ipc::NetworkTestResult {
                ok,
                url: "https://files.yerd.app/latest.json".into(),
                status: ok.then_some(200),
                error: (!ok).then(|| "connection refused".into()),
                via: Some("http://u:***@proxy:3128".into()),
                source: ProxySource::LoginShell,
            }),
        };
        let pass = render(&result(true), false);
        assert_eq!(pass.code, 0);
        assert!(pass
            .stdout
            .contains("HTTP 200 via http://u:***@proxy:3128 (login shell)"));
        let fail = render(&result(false), false);
        assert_eq!(fail.code, 1);
        assert!(
            fail.stderr.contains("connection refused"),
            "{}",
            fail.stderr
        );
        assert_eq!(render(&result(false), true).code, 1);
        assert_eq!(render(&result(true), true).code, 0);
    }

    #[test]
    fn maps_lan_and_remote_setup_commands() {
        use crate::cli::LanAction;
        assert_eq!(
            to_request(&Command::Lan {
                action: LanAction::Enable
            })
            .unwrap(),
            Request::SetLanEnabled { enabled: true }
        );
        assert_eq!(
            to_request(&Command::Lan {
                action: LanAction::Disable
            })
            .unwrap(),
            Request::SetLanEnabled { enabled: false }
        );
        assert_eq!(
            to_request(&Command::Lan {
                action: LanAction::Status
            })
            .unwrap(),
            Request::Status
        );
        assert_eq!(
            to_request(&Command::Lan {
                action: LanAction::Open {
                    site: "shop".into()
                }
            })
            .unwrap(),
            Request::SetSiteLan {
                site: "shop".into(),
                open: true
            }
        );
        assert_eq!(
            to_request(&Command::Lan {
                action: LanAction::Close {
                    site: "shop".into()
                }
            })
            .unwrap(),
            Request::SetSiteLan {
                site: "shop".into(),
                open: false
            }
        );
        assert_eq!(
            to_request(&Command::RemoteSetup).unwrap(),
            Request::MintRemoteSetupCode
        );
    }

    #[test]
    fn language_maps_to_set_language_only_with_an_argument() {
        use crate::cli::LanguageArg;
        for (arg, expected) in [
            (LanguageArg::En, yerd_core::Language::En),
            (LanguageArg::Fr, yerd_core::Language::Fr),
            (LanguageArg::Es, yerd_core::Language::Es),
            (LanguageArg::Nl, yerd_core::Language::Nl),
            (LanguageArg::De, yerd_core::Language::De),
            (LanguageArg::Zh, yerd_core::Language::Zh),
        ] {
            let want = Request::SetLanguage { language: expected };
            assert_eq!(language_request(Some(arg)), Some(want.clone()));
            assert_eq!(
                to_request(&Command::Language {
                    language: Some(arg)
                })
                .unwrap(),
                want
            );
        }
        assert_eq!(language_request(None), None);
        assert!(matches!(
            to_request(&Command::Language { language: None }),
            Err(ClientError::Usage(_))
        ));
    }

    #[test]
    fn remote_setup_render_pins_the_script_hash_in_one_line() {
        let out = format_remote_setup(
            "http://192.168.1.42:7073/remote-setup?code=abc",
            &"ab".repeat(32),
            900,
        );
        assert!(out.contains(&"ab".repeat(32)), "script hash present: {out}");
        assert!(
            out.contains("openssl dgst -sha256 -r yerd-setup.sh"),
            "hashes the downloaded script: {out}"
        );
        assert!(
            out.contains("http://192.168.1.42:7073/remote-setup?code=abc"),
            "installer fetched over the plain-HTTP url: {out}"
        );
        assert!(
            !out.contains("https://") && !out.contains("--cacert"),
            "no HTTPS / CA-file hop remains: {out}"
        );
        let cmd = out
            .lines()
            .find(|l| l.trim_start().starts_with("curl "))
            .expect("has a curl command line");
        assert_eq!(
            cmd.matches("&&").count(),
            2,
            "the whole flow is one chained line (fetch && verify && run): {cmd}"
        );
        assert!(
            cmd.contains("sudo bash yerd-setup.sh"),
            "runs the verified script: {cmd}"
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn maps_each_command_to_its_request() {
        assert_eq!(to_request(&Command::Ping).unwrap(), Request::Ping);
        assert_eq!(to_request(&Command::Sites).unwrap(), Request::ListSites);
        assert_eq!(
            to_request(&Command::Park {
                path: PathBuf::from("/srv/sites")
            })
            .unwrap(),
            Request::Park {
                path: PathBuf::from("/srv/sites")
            }
        );
        assert_eq!(
            to_request(&Command::Unlink { name: "foo".into() }).unwrap(),
            Request::Unlink { name: "foo".into() }
        );
        assert_eq!(
            to_request(&Command::Unpark {
                path: PathBuf::from("/srv/sites")
            })
            .unwrap(),
            Request::Unpark {
                path: "/srv/sites".into()
            }
        );
        assert_eq!(
            to_request(&Command::List {
                target: crate::cli::ListTarget::Parked
            })
            .unwrap(),
            Request::ListParked
        );
        assert_eq!(
            to_request(&Command::Use {
                default: false,
                first: "foo".into(),
                version: Some("8.4".into())
            })
            .unwrap(),
            Request::SetPhp {
                name: "foo".into(),
                version: PhpVersion::new(8, 4)
            }
        );
        assert_eq!(
            to_request(&Command::Use {
                default: false,
                first: "8.5".into(),
                version: None
            })
            .unwrap(),
            Request::SetDefaultPhp {
                version: PhpVersion::new(8, 5)
            }
        );
        assert_eq!(
            to_request(&Command::Use {
                first: "foo".into(),
                version: None,
                default: true,
            })
            .unwrap(),
            Request::ClearPhp { name: "foo".into() }
        );
        assert_eq!(
            to_request(&Command::Set {
                target: crate::cli::SetTarget::Php {
                    setting: "memory_limit".into(),
                    value: "512M".into(),
                    only: None
                }
            })
            .unwrap(),
            Request::SetPhpSettings {
                settings: std::collections::BTreeMap::from([(
                    "memory_limit".to_string(),
                    "512M".to_string()
                )])
            }
        );
        assert_eq!(
            to_request(&Command::Set {
                target: crate::cli::SetTarget::Php {
                    setting: "memory_limit".into(),
                    value: "1G".into(),
                    only: Some("8.3".into())
                }
            })
            .unwrap(),
            Request::SetPhpVersionSettings {
                version: PhpVersion::new(8, 3),
                settings: std::collections::BTreeMap::from([(
                    "memory_limit".to_string(),
                    "1G".to_string()
                )])
            }
        );
        assert_eq!(
            to_request(&Command::Unset {
                target: crate::cli::UnsetTarget::Php {
                    setting: "memory_limit".into(),
                    only: None
                }
            })
            .unwrap(),
            Request::SetPhpSettings {
                settings: std::collections::BTreeMap::from([(
                    "memory_limit".to_string(),
                    String::new()
                )])
            }
        );
        assert_eq!(
            to_request(&Command::Unset {
                target: crate::cli::UnsetTarget::Php {
                    setting: "memory_limit".into(),
                    only: Some("8.3".into())
                }
            })
            .unwrap(),
            Request::SetPhpVersionSettings {
                version: PhpVersion::new(8, 3),
                settings: std::collections::BTreeMap::from([(
                    "memory_limit".to_string(),
                    String::new()
                )])
            }
        );
        assert_eq!(
            to_request(&Command::Install {
                target: crate::cli::InstallTarget::Php {
                    version: "8.5".into(),
                    legacy: false,
                }
            })
            .unwrap(),
            Request::InstallPhp {
                version: PhpVersion::new(8, 5),
                confirm_legacy: false,
            }
        );
        assert_eq!(
            to_request(&Command::Restart {
                target: crate::cli::RestartTarget::Php {
                    version: Some("8.5".into())
                }
            })
            .unwrap(),
            Request::RestartPhp {
                version: PhpVersion::new(8, 5)
            }
        );
        assert_eq!(
            to_request(&Command::Restart {
                target: crate::cli::RestartTarget::Php { version: None }
            })
            .unwrap(),
            Request::RestartAllPhp
        );
        assert_eq!(
            to_request(&Command::Restart {
                target: crate::cli::RestartTarget::Daemon
            })
            .unwrap(),
            Request::RestartDaemon
        );
        assert_eq!(
            to_request(&Command::Uninstall {
                target: Some(crate::cli::UninstallTarget::Php {
                    version: "8.5".into()
                }),
                yes: false
            })
            .unwrap(),
            Request::UninstallPhp {
                version: PhpVersion::new(8, 5)
            }
        );
        assert_eq!(
            to_request(&Command::List {
                target: crate::cli::ListTarget::Php {
                    check: false,
                    available: false
                }
            })
            .unwrap(),
            Request::ListPhp
        );
        assert_eq!(to_request(&Command::Tools).unwrap(), Request::ListTools);
        assert_eq!(
            to_request(&Command::Install {
                target: crate::cli::InstallTarget::Tool {
                    id: "node".into(),
                    version: None
                }
            })
            .unwrap(),
            Request::InstallTool {
                tool: "node".into()
            }
        );
        assert_eq!(
            to_request(&Command::Uninstall {
                target: Some(crate::cli::UninstallTarget::Tool { id: "bun".into() }),
                yes: false
            })
            .unwrap(),
            Request::UninstallTool { tool: "bun".into() }
        );
        assert_eq!(
            to_request(&Command::List {
                target: crate::cli::ListTarget::Php {
                    check: true,
                    available: false
                }
            })
            .unwrap(),
            Request::CheckPhpUpdates
        );
        assert_eq!(
            to_request(&Command::List {
                target: crate::cli::ListTarget::Php {
                    check: false,
                    available: true
                }
            })
            .unwrap(),
            Request::AvailablePhp
        );
        assert_eq!(
            to_request(&Command::List {
                target: crate::cli::ListTarget::Php {
                    check: true,
                    available: true
                }
            })
            .unwrap(),
            Request::AvailablePhp
        );
        assert_eq!(
            to_request(&Command::Update {
                target: Some(crate::cli::UpdateTarget::Php { version: None }),
                yes: false,
                edge: false,
                stable: false,
                force: false,
            })
            .unwrap(),
            Request::UpdatePhp { version: None }
        );
        assert_eq!(
            to_request(&Command::Update {
                target: Some(crate::cli::UpdateTarget::Php {
                    version: Some("8.5".into())
                }),
                yes: false,
                edge: false,
                stable: false,
                force: false,
            })
            .unwrap(),
            Request::UpdatePhp {
                version: Some(PhpVersion::new(8, 5))
            }
        );
        assert_eq!(
            to_request(&Command::Update {
                target: None,
                yes: false,
                edge: false,
                stable: false,
                force: false,
            })
            .unwrap(),
            Request::CheckUpdate { channel: None }
        );
        assert_eq!(
            to_request(&Command::Update {
                target: None,
                yes: false,
                edge: true,
                stable: false,
                force: false,
            })
            .unwrap(),
            Request::CheckUpdate {
                channel: Some(Channel::Edge)
            }
        );
        assert!(matches!(
            to_request(&Command::Update {
                target: Some(crate::cli::UpdateTarget::Php { version: None }),
                yes: true,
                edge: false,
                stable: false,
                force: false,
            }),
            Err(ClientError::Usage(_))
        ));
        assert_eq!(
            to_request(&Command::Secure { name: "foo".into() }).unwrap(),
            Request::SetSecure {
                name: "foo".into(),
                secure: true
            }
        );
        assert_eq!(
            to_request(&Command::Unsecure { name: "foo".into() }).unwrap(),
            Request::SetSecure {
                name: "foo".into(),
                secure: false
            }
        );
        assert_eq!(
            to_request(&Command::FrontController {
                name: "foo".into(),
                state: crate::cli::OnOff::On,
            })
            .unwrap(),
            Request::SetFrontController {
                name: "foo".into(),
                enabled: true
            }
        );
        assert_eq!(
            to_request(&Command::FrontController {
                name: "foo".into(),
                state: crate::cli::OnOff::Off,
            })
            .unwrap(),
            Request::SetFrontController {
                name: "foo".into(),
                enabled: false
            }
        );
        assert_eq!(
            to_request(&Command::Root {
                name: "foo".into(),
                path: Some("public".into()),
                auto: false,
            })
            .unwrap(),
            Request::SetWebRoot {
                name: "foo".into(),
                path: Some("public".into()),
            }
        );
        assert_eq!(
            to_request(&Command::Root {
                name: "foo".into(),
                path: Some("public".into()),
                auto: true,
            })
            .unwrap(),
            Request::SetWebRoot {
                name: "foo".into(),
                path: None,
            }
        );
        assert_eq!(
            to_request(&Command::Root {
                name: "foo".into(),
                path: None,
                auto: false,
            })
            .unwrap(),
            Request::SetWebRoot {
                name: "foo".into(),
                path: None,
            }
        );
    }

    #[test]
    fn rejects_bad_version_and_name_before_connect() {
        match to_request(&Command::Use {
            default: false,
            first: "foo".into(),
            version: Some("not-a-version".into()),
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
        match to_request(&Command::Use {
            default: false,
            first: "not-a-version".into(),
            version: None,
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
        match to_request(&Command::Unlink {
            name: "bad/name".into(),
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
        match to_request(&Command::Secure {
            name: "bad name".into(),
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
        match to_request(&Command::Set {
            target: crate::cli::SetTarget::Php {
                setting: "not_a_setting".into(),
                value: "1".into(),
                only: None,
            },
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
        match to_request(&Command::Set {
            target: crate::cli::SetTarget::Php {
                setting: "memory_limit".into(),
                value: "bogus".into(),
                only: None,
            },
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
        match to_request(&Command::Set {
            target: crate::cli::SetTarget::Php {
                setting: "memory_limit".into(),
                value: "1G".into(),
                only: Some("bogus".into()),
            },
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
    }

    #[test]
    fn php_ini_actions_map_and_validate() {
        assert_eq!(
            to_request(&Command::Php {
                action: crate::cli::PhpAction::Ini {
                    action: crate::cli::PhpIniAction::Set {
                        version: "8.3".into(),
                        name: "xdebug.mode".into(),
                        value: "debug".into(),
                    }
                }
            })
            .unwrap(),
            Request::SetPhpDirectives {
                version: PhpVersion::new(8, 3),
                directives: std::collections::BTreeMap::from([(
                    "xdebug.mode".to_string(),
                    "debug".to_string()
                )])
            }
        );
        assert_eq!(
            to_request(&Command::Php {
                action: crate::cli::PhpAction::Ini {
                    action: crate::cli::PhpIniAction::Unset {
                        version: "8.3".into(),
                        name: "xdebug.mode".into(),
                    }
                }
            })
            .unwrap(),
            Request::SetPhpDirectives {
                version: PhpVersion::new(8, 3),
                directives: std::collections::BTreeMap::from([(
                    "xdebug.mode".to_string(),
                    String::new()
                )])
            }
        );
        assert_eq!(
            to_request(&Command::Php {
                action: crate::cli::PhpAction::Ini {
                    action: crate::cli::PhpIniAction::List
                }
            })
            .unwrap(),
            Request::ListPhp
        );

        for (name, value) in [
            ("memory_limit", "1G"),
            ("extension", "/evil.so"),
            ("1bad", "x"),
            ("xdebug.mode", "debug; evil"),
        ] {
            match to_request(&Command::Php {
                action: crate::cli::PhpAction::Ini {
                    action: crate::cli::PhpIniAction::Set {
                        version: "8.3".into(),
                        name: name.into(),
                        value: value.into(),
                    },
                },
            }) {
                Err(ClientError::Usage(_)) => {}
                other => panic!("expected Usage error for {name}={value}, got {other:?}"),
            }
        }
    }

    #[test]
    fn php_pool_actions_map_and_validate() {
        assert_eq!(
            to_request(&Command::Php {
                action: crate::cli::PhpAction::Pool {
                    action: crate::cli::PhpPoolAction::Set {
                        version: "8.3".into(),
                        name: "max_children".into(),
                        value: "32".into(),
                    }
                }
            })
            .unwrap(),
            Request::SetPhpPoolSettings {
                version: PhpVersion::new(8, 3),
                settings: std::collections::BTreeMap::from([(
                    "max_children".to_string(),
                    "32".to_string()
                )])
            }
        );
        assert_eq!(
            to_request(&Command::Php {
                action: crate::cli::PhpAction::Pool {
                    action: crate::cli::PhpPoolAction::Unset {
                        version: "8.3".into(),
                        name: "max_children".into(),
                    }
                }
            })
            .unwrap(),
            Request::SetPhpPoolSettings {
                version: PhpVersion::new(8, 3),
                settings: std::collections::BTreeMap::from([(
                    "max_children".to_string(),
                    String::new()
                )])
            }
        );
        assert_eq!(
            to_request(&Command::Php {
                action: crate::cli::PhpAction::Pool {
                    action: crate::cli::PhpPoolAction::List
                }
            })
            .unwrap(),
            Request::ListPhp
        );

        for (name, value) in [
            ("max_children", "0"),
            ("max_children", "1025"),
            ("max_children", "abc"),
            ("max_children", ""),
            ("start_servers", "4"),
            ("pm.max_children", "32"),
        ] {
            match to_request(&Command::Php {
                action: crate::cli::PhpAction::Pool {
                    action: crate::cli::PhpPoolAction::Set {
                        version: "8.3".into(),
                        name: name.into(),
                        value: value.into(),
                    },
                },
            }) {
                Err(ClientError::Usage(_)) => {}
                other => panic!("expected Usage error for {name}={value}, got {other:?}"),
            }
        }

        match to_request(&Command::Php {
            action: crate::cli::PhpAction::Pool {
                action: crate::cli::PhpPoolAction::Unset {
                    version: "8.3".into(),
                    name: "start_servers".into(),
                },
            },
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error for an unknown unset name, got {other:?}"),
        }
    }

    #[test]
    fn renders_update_status_with_all_rows() {
        let resp = Response::UpdateStatus {
            current: "2.0.0".into(),
            latest_stable: Some("2.0.5".into()),
            latest_edge: Some("2.1.0-rc.1".into()),
            channel: Channel::Stable,
            available: true,
            target: Some("2.0.5".into()),
            ahead_of_stable: false,
            source: UpdateSource::Live,
            checked_at_epoch: None,
        };
        let out = render(&resp, false).stdout;
        assert!(out.contains("Current:       2.0.0"), "{out}");
        assert!(out.contains("Latest stable: 2.0.5"), "{out}");
        assert!(out.contains("Latest edge:   2.1.0-rc.1"), "{out}");
        assert!(out.contains("Channel:       stable"), "{out}");
        assert!(
            out.contains("Status:        update available: 2.0.5"),
            "{out}"
        );
        assert!(out.contains("Source:        live"), "{out}");
        assert_eq!(render(&resp, false).code, 0);
    }

    #[test]
    fn renders_update_status_cached_and_ahead_of_stable() {
        let resp = Response::UpdateStatus {
            current: "2.1.0-rc.3".into(),
            latest_stable: Some("2.0.5".into()),
            latest_edge: Some("2.1.0-rc.3".into()),
            channel: Channel::Stable,
            available: false,
            target: None,
            ahead_of_stable: true,
            source: UpdateSource::Cached,
            checked_at_epoch: None,
        };
        let out = render(&resp, false).stdout;
        assert!(out.contains("ahead of stable"), "{out}");
        assert!(out.contains("Source:        cached"), "{out}");
    }

    #[test]
    fn renders_update_status_unverified_source() {
        let resp = Response::UpdateStatus {
            current: "2.0.0".into(),
            latest_stable: Some("2.0.5".into()),
            latest_edge: None,
            channel: Channel::Stable,
            available: true,
            target: Some("2.0.5".into()),
            ahead_of_stable: false,
            source: UpdateSource::Unverified,
            checked_at_epoch: None,
        };
        let out = render(&resp, false).stdout;
        assert!(
            out.contains("Source:        cached (the update manifest failed its signature check"),
            "{out}"
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn renders_human_responses_and_exit_codes() {
        assert_eq!(render(&Response::Pong, false).stdout, "pong");
        assert_eq!(render(&Response::Pong, false).code, 0);
        assert_eq!(render(&Response::Ok, false).code, 0);

        let empty = render(&Response::Sites { sites: vec![] }, false);
        assert_eq!(empty.stdout, "no sites");
        assert_eq!(empty.code, 0);

        let tools = render(
            &Response::Tools {
                tools: vec![
                    ToolStatus {
                        id: "node".into(),
                        display_name: "Node.js".into(),
                        installed: true,
                        version: Some("v24.17.0".into()),
                        binaries: vec!["node".into(), "npm".into(), "npx".into()],
                        external: false,
                        external_path: None,
                        update_available: None,
                        components: Vec::new(),
                        external_version: None,
                        web_tool: None,
                        default_toolchain: None,
                    },
                    ToolStatus {
                        id: "bun".into(),
                        display_name: "Bun".into(),
                        installed: false,
                        version: None,
                        binaries: vec!["bun".into(), "bunx".into()],
                        external: true,
                        external_path: Some("/opt/homebrew/bin/bun".into()),
                        update_available: None,
                        components: Vec::new(),
                        external_version: None,
                        web_tool: None,
                        default_toolchain: None,
                    },
                    ToolStatus {
                        id: "rustup".into(),
                        display_name: "rustup".into(),
                        installed: true,
                        version: Some("1.29.0".into()),
                        binaries: vec!["rustup".into(), "cargo".into(), "rustc".into()],
                        external: false,
                        external_path: None,
                        update_available: None,
                        components: vec![
                            yerd_ipc::ToolComponent {
                                name: "cargo".into(),
                                version: Some("1.96.0".into()),
                            },
                            yerd_ipc::ToolComponent {
                                name: "rustc".into(),
                                version: None,
                            },
                        ],
                        external_version: None,
                        web_tool: None,
                        default_toolchain: None,
                    },
                    ToolStatus {
                        id: "go".into(),
                        display_name: "Go".into(),
                        installed: false,
                        version: None,
                        binaries: vec!["go".into(), "gofmt".into()],
                        external: true,
                        external_path: Some("/usr/local/go/bin/go".into()),
                        update_available: None,
                        components: Vec::new(),
                        external_version: Some("1.27.4".into()),
                        web_tool: None,
                        default_toolchain: None,
                    },
                    ToolStatus {
                        id: "go".into(),
                        display_name: "Go".into(),
                        installed: false,
                        version: None,
                        binaries: vec!["go".into(), "gofmt".into()],
                        external: false,
                        external_path: Some("/opt/go/bin/go".into()),
                        update_available: None,
                        components: Vec::new(),
                        external_version: Some("1.26.1".into()),
                        web_tool: None,
                        default_toolchain: None,
                    },
                    ToolStatus {
                        id: "go".into(),
                        display_name: "Go".into(),
                        installed: false,
                        version: None,
                        binaries: vec!["go".into(), "gofmt".into()],
                        external: false,
                        external_path: Some("/srv/go/bin/go".into()),
                        update_available: None,
                        components: Vec::new(),
                        external_version: None,
                        web_tool: None,
                        default_toolchain: None,
                    },
                    ToolStatus {
                        id: "laravel-cli".into(),
                        display_name: "Laravel CLI".into(),
                        installed: true,
                        version: Some("0.5.0".into()),
                        binaries: Vec::new(),
                        external: false,
                        external_path: None,
                        update_available: None,
                        components: Vec::new(),
                        external_version: None,
                        web_tool: None,
                        default_toolchain: None,
                    },
                ],
            },
            false,
        );
        assert!(tools.stdout.contains("node"));
        assert!(tools.stdout.contains("v24.17.0"));
        assert!(tools.stdout.contains("npm"));
        assert!(tools.stdout.contains("external"));
        assert!(tools.stdout.contains("/opt/homebrew/bin/bun"));
        assert!(tools
            .stdout
            .contains("rustup\t1.29.0 (cargo 1.96.0, rustc -)\trustup,cargo,rustc\t-"));
        assert!(tools.stdout.contains("node\tv24.17.0\tnode,npm,npx\t-"));
        assert!(tools
            .stdout
            .contains("bun\texternal\tbun,bunx\t/opt/homebrew/bin/bun\n"));
        assert!(tools
            .stdout
            .contains("go\texternal 1.27.4\tgo,gofmt\t/usr/local/go/bin/go"));
        assert!(tools
            .stdout
            .contains("go\tnot installed (found 1.26.1, needs 1.27+)\tgo,gofmt\t/opt/go/bin/go"));
        assert!(tools
            .stdout
            .contains("go\tnot installed (found, needs 1.27+)\tgo,gofmt\t/srv/go/bin/go"));
        assert!(tools.stdout.contains("laravel-cli\t0.5.0\t-\t-"));
        assert_eq!(tools.code, 0);

        let site = Site::linked("foo", "/srv/foo", PhpVersion::new(8, 3)).unwrap();
        let listed = render(
            &Response::Sites {
                sites: vec![SiteEntry {
                    php_pinned: false,
                    site,
                    is_wordpress: false,
                    primary_domain: None,
                    domains: vec![],
                    apex_shadowed_by: None,
                    uses_front_controller: true,
                    is_laravel: false,
                    favourite: false,
                    framework: None,
                    added_at: None,
                    lan_port: None,
                    worktree: None,
                }],
            },
            false,
        );
        assert!(listed.stdout.contains("foo"));
        assert!(listed.stdout.contains("linked"));
        assert!(listed.stdout.contains("8.3"));
        assert!(
            !listed.stdout.contains("WORDPRESS"),
            "no WORDPRESS column when nothing listed is WordPress"
        );
        assert!(
            listed.stdout.contains("FRONT-CTRL"),
            "front-controller column header"
        );
        assert!(
            listed.stdout.contains("index.php"),
            "uses_front_controller=true renders as index.php"
        );
        assert_eq!(listed.code, 0);

        let blog = Site::parked("blog", "/srv/blog", PhpVersion::new(8, 3)).unwrap();
        let with_wp = render(
            &Response::Sites {
                sites: vec![SiteEntry {
                    php_pinned: false,
                    site: blog,
                    is_wordpress: true,
                    primary_domain: None,
                    domains: vec![],
                    apex_shadowed_by: None,
                    uses_front_controller: false,
                    is_laravel: false,
                    favourite: false,
                    framework: None,
                    added_at: None,
                    lan_port: None,
                    worktree: None,
                }],
            },
            false,
        );
        assert!(with_wp.stdout.contains("WORDPRESS"));
        assert!(with_wp.stdout.contains("yes"));
        assert!(
            with_wp.stdout.contains("direct"),
            "uses_front_controller=false renders as direct"
        );

        let err = render(
            &Response::Error {
                code: ErrorCode::NotFound,
                message: "nope".into(),
            },
            false,
        );
        assert!(err.stdout.is_empty());
        assert!(err.stderr.contains("nope"));
        assert_eq!(err.code, 1);
    }

    #[test]
    fn renders_parked_folders() {
        let empty = render(&Response::Parked { paths: vec![] }, false);
        assert_eq!(empty.stdout, "no parked folders");
        assert_eq!(empty.code, 0);

        let listed = render(
            &Response::Parked {
                paths: vec!["/srv/a".into(), "/srv/b".into()],
            },
            false,
        );
        assert!(listed.stdout.contains("/srv/a"));
        assert!(listed.stdout.contains("/srv/b"));
        assert_eq!(listed.code, 0);
    }

    #[test]
    fn renders_php_versions_marking_default() {
        let r = render(
            &Response::PhpVersions {
                installed: vec![PhpVersion::new(8, 3), PhpVersion::new(8, 5)],
                default: PhpVersion::new(8, 5),
                updates: Box::new(vec![yerd_ipc::PhpUpdate {
                    version: PhpVersion::new(8, 3),
                    installed: "8.3.6".into(),
                    latest: "8.3.31".into(),
                }]),
                settings: std::collections::BTreeMap::new(),
                version_settings: Box::new(std::collections::BTreeMap::new()),
                directives: Box::new(std::collections::BTreeMap::new()),
                ffi_versions: Box::new(vec![]),
                libvips_found: None,
                xdebug: Box::default(),
                xdebug_versions: Box::default(),
                pool: Box::new(std::collections::BTreeMap::new()),
            },
            false,
        );
        assert_eq!(r.code, 0);
        assert!(r.stdout.contains("8.5 (default)"));
        assert!(!r.stdout.contains("8.3 (default)"));
        assert!(r.stdout.contains("8.3 - update available: 8.3.6 → 8.3.31"));
        assert!(!r.stdout.contains("8.5 - update available"));
        assert!(!r.stdout.contains("settings:"));

        let empty = render(
            &Response::PhpVersions {
                installed: vec![],
                default: PhpVersion::new(8, 3),
                updates: Box::default(),
                settings: std::collections::BTreeMap::new(),
                version_settings: Box::new(std::collections::BTreeMap::new()),
                directives: Box::new(std::collections::BTreeMap::new()),
                ffi_versions: Box::new(vec![]),
                libvips_found: None,
                xdebug: Box::default(),
                xdebug_versions: Box::default(),
                pool: Box::new(std::collections::BTreeMap::new()),
            },
            false,
        );
        assert!(empty.stdout.contains("no PHP versions installed"));
    }

    #[test]
    fn renders_php_versions_with_per_version_overrides_and_directives() {
        let v83 = PhpVersion::new(8, 3);
        let r = render(
            &Response::PhpVersions {
                installed: vec![v83, PhpVersion::new(8, 5)],
                default: PhpVersion::new(8, 5),
                updates: Box::default(),
                settings: std::collections::BTreeMap::from([(
                    "memory_limit".to_string(),
                    "512M".to_string(),
                )]),
                version_settings: Box::new(std::collections::BTreeMap::from([(
                    v83,
                    std::collections::BTreeMap::from([
                        ("memory_limit".to_string(), "1G".to_string()),
                        ("display_errors".to_string(), "Off".to_string()),
                    ]),
                )])),
                directives: Box::new(std::collections::BTreeMap::from([(
                    v83,
                    std::collections::BTreeMap::from([(
                        "xdebug.mode".to_string(),
                        "debug".to_string(),
                    )]),
                )])),
                ffi_versions: Box::new(vec![]),
                libvips_found: None,
                xdebug: Box::default(),
                xdebug_versions: Box::default(),
                pool: Box::new(std::collections::BTreeMap::from([(
                    v83,
                    std::collections::BTreeMap::from([(
                        "max_children".to_string(),
                        "32".to_string(),
                    )]),
                )])),
            },
            false,
        );
        assert_eq!(r.code, 0);
        assert!(r.stdout.contains("PHP 8.3:"), "got: {}", r.stdout);
        assert!(
            r.stdout
                .contains("memory_limit = 1G  (overrides global 512M)"),
            "got: {}",
            r.stdout
        );
        assert!(
            r.stdout
                .contains("display_errors = Off  (overrides PHP default)"),
            "got: {}",
            r.stdout
        );
        assert!(
            r.stdout.contains("xdebug.mode = debug"),
            "got: {}",
            r.stdout
        );
        assert!(
            r.stdout
                .contains("pm.max_children = 32  (overrides default 16)"),
            "got: {}",
            r.stdout
        );
        assert!(r.stdout.contains("PHP 8.5:"), "got: {}", r.stdout);
        assert!(
            r.stdout.contains("pm.max_children = 16  (default)"),
            "8.5 has no override, so it reports the default; got: {}",
            r.stdout
        );
    }

    #[test]
    fn php_ext_add_maps_and_defaults_name() {
        let req = to_request(&Command::Php {
            action: crate::cli::PhpAction::Ext {
                action: crate::cli::PhpExtAction::Add {
                    version: "8.5".into(),
                    path: "/opt/php/pecl/scrypt.so".into(),
                    zend: false,
                    name: None,
                },
            },
        })
        .unwrap();
        assert_eq!(
            req,
            Request::AddPhpExtension {
                version: PhpVersion::new(8, 5),
                path: "/opt/php/pecl/scrypt.so".to_string(),
                name: None,
                zend: false,
            }
        );
    }

    #[test]
    fn php_ext_add_rejects_non_absolute_path_client_side() {
        let err = to_request(&Command::Php {
            action: crate::cli::PhpAction::Ext {
                action: crate::cli::PhpExtAction::Add {
                    version: "8.5".into(),
                    path: "relative/scrypt.so".into(),
                    zend: false,
                    name: None,
                },
            },
        });
        assert!(matches!(err, Err(ClientError::Usage(_))));
    }

    #[test]
    fn php_ext_list_and_remove_map() {
        assert_eq!(
            to_request(&Command::Php {
                action: crate::cli::PhpAction::Ext {
                    action: crate::cli::PhpExtAction::List
                }
            })
            .unwrap(),
            Request::ListPhpExtensions
        );
        assert_eq!(
            to_request(&Command::Php {
                action: crate::cli::PhpAction::Ext {
                    action: crate::cli::PhpExtAction::Remove {
                        version: "8.5".into(),
                        name: "scrypt".into(),
                    }
                }
            })
            .unwrap(),
            Request::RemovePhpExtension {
                version: PhpVersion::new(8, 5),
                name: "scrypt".into(),
            }
        );
    }

    #[test]
    fn renders_php_extensions_grouped_with_missing_flag() {
        let r = render(
            &Response::PhpExtensions {
                by_version: std::collections::BTreeMap::from([(
                    PhpVersion::new(8, 5),
                    vec![
                        yerd_ipc::PhpExtInfo {
                            name: "scrypt".into(),
                            path: "/a/scrypt.so".into(),
                            zend: false,
                            present: true,
                        },
                        yerd_ipc::PhpExtInfo {
                            name: "xdebug".into(),
                            path: "/a/xdebug.so".into(),
                            zend: true,
                            present: false,
                        },
                    ],
                )]),
            },
            false,
        );
        assert_eq!(r.code, 0);
        assert!(r.stdout.contains("PHP 8.5:"));
        assert!(r.stdout.contains("scrypt [extension] /a/scrypt.so"));
        assert!(r
            .stdout
            .contains("xdebug [zend_extension] /a/xdebug.so  (missing!)"));
    }

    #[test]
    fn renders_empty_php_extensions() {
        let r = render(
            &Response::PhpExtensions {
                by_version: std::collections::BTreeMap::new(),
            },
            false,
        );
        assert!(r.stdout.contains("no custom PHP extensions registered"));
    }

    #[test]
    fn renders_php_settings_block() {
        let r = render(
            &Response::PhpVersions {
                installed: vec![PhpVersion::new(8, 5)],
                default: PhpVersion::new(8, 5),
                updates: Box::default(),
                settings: std::collections::BTreeMap::from([
                    ("memory_limit".to_string(), "512M".to_string()),
                    ("display_errors".to_string(), "On".to_string()),
                ]),
                version_settings: Box::new(std::collections::BTreeMap::new()),
                directives: Box::new(std::collections::BTreeMap::new()),
                ffi_versions: Box::new(vec![]),
                libvips_found: None,
                xdebug: Box::default(),
                xdebug_versions: Box::default(),
                pool: Box::new(std::collections::BTreeMap::new()),
            },
            false,
        );
        assert_eq!(r.code, 0);
        assert!(r.stdout.contains("settings:"));
        assert!(r.stdout.contains("memory_limit = 512M"));
        assert!(r.stdout.contains("display_errors = On"));
    }

    #[test]
    fn renders_available_php_tagging_installed() {
        let r = render(
            &Response::AvailablePhp {
                available: vec![
                    PhpVersion::new(8, 3),
                    PhpVersion::new(8, 4),
                    PhpVersion::new(8, 5),
                ],
                installed: vec![PhpVersion::new(8, 4)],
                legacy: vec![],
            },
            false,
        );
        assert_eq!(r.code, 0);
        assert!(r.stdout.contains("8.4 (installed)"));
        assert!(r.stdout.contains("\n8.3") || r.stdout.starts_with("8.3"));
        assert!(!r.stdout.contains("8.3 (installed)"));
        assert!(!r.stdout.contains("8.5 (installed)"));
        assert!(!r.stdout.contains("Legacy"), "no legacy section when empty");

        let empty = render(
            &Response::AvailablePhp {
                available: vec![],
                installed: vec![],
                legacy: vec![],
            },
            false,
        );
        assert!(empty.stdout.contains("no installable PHP versions"));
    }

    #[test]
    fn renders_available_php_legacy_section() {
        let r = render(
            &Response::AvailablePhp {
                available: vec![PhpVersion::new(8, 4), PhpVersion::new(8, 5)],
                installed: vec![PhpVersion::new(8, 1)],
                legacy: vec![PhpVersion::new(7, 4), PhpVersion::new(8, 1)],
            },
            false,
        );
        assert_eq!(r.code, 0);
        assert!(r.stdout.contains("Legacy (out of support"));
        assert!(r.stdout.contains("7.4"));
        assert!(r.stdout.contains("8.1 (installed)"));
    }

    #[test]
    fn use_default_with_a_version_points_to_both_forms() {
        match to_request(&Command::Use {
            default: true,
            first: "8.5".into(),
            version: None,
        }) {
            Err(ClientError::Usage(msg)) => {
                assert!(msg.contains("yerd use <site> --default"), "{msg}");
                assert!(msg.contains("yerd use 8.5"), "{msg}");
            }
            other => panic!("expected Usage error, got {other:?}"),
        }
    }

    #[test]
    fn sites_php_cell_marks_an_unpinned_site_as_default() {
        let cases: &[(bool, &str)] = &[
            (true, "\nfoo\tlinked\t8.3\tfalse\t"),
            (false, "\nfoo\tlinked\t8.3 (default)\tfalse\t"),
        ];
        for (pinned, want) in cases {
            let mut site = Site::linked("foo", "/srv/foo", PhpVersion::new(8, 3)).unwrap();
            site.set_php_pinned(*pinned);
            let listed = render(
                &Response::Sites {
                    sites: vec![SiteEntry {
                        php_pinned: *pinned,
                        site,
                        is_wordpress: false,
                        primary_domain: None,
                        domains: vec![],
                        apex_shadowed_by: None,
                        uses_front_controller: true,
                        is_laravel: false,
                        favourite: false,
                        framework: None,
                        added_at: None,
                        lan_port: None,
                        worktree: None,
                    }],
                },
                false,
            );
            assert!(listed.stdout.contains(want), "{pinned}: {}", listed.stdout);
        }
    }

    #[test]
    fn use_rejects_legacy_default() {
        match to_request(&Command::Use {
            default: false,
            first: "7.4".into(),
            version: None,
        }) {
            Err(ClientError::Usage(msg)) => assert!(msg.contains("legacy")),
            other => panic!("expected Usage error, got {other:?}"),
        }
    }

    #[test]
    fn install_legacy_requires_flag() {
        match to_request(&Command::Install {
            target: crate::cli::InstallTarget::Php {
                version: "7.4".into(),
                legacy: false,
            },
        }) {
            Err(ClientError::Usage(msg)) => assert!(msg.contains("--legacy")),
            other => panic!("expected Usage error, got {other:?}"),
        }
        assert_eq!(
            to_request(&Command::Install {
                target: crate::cli::InstallTarget::Php {
                    version: "7.4".into(),
                    legacy: true,
                },
            })
            .unwrap(),
            Request::InstallPhp {
                version: PhpVersion::new(7, 4),
                confirm_legacy: true,
            }
        );
    }

    #[test]
    fn maps_status_and_doctor_commands() {
        assert_eq!(to_request(&Command::Status).unwrap(), Request::Status);
        assert_eq!(
            to_request(&Command::Doctor { action: None }).unwrap(),
            Request::Diagnose
        );
        assert_eq!(
            to_request(&Command::Doctor {
                action: Some(crate::cli::DoctorAction::Fix)
            })
            .unwrap(),
            Request::DoctorFix
        );
    }

    fn sample_report() -> yerd_ipc::StatusReport {
        yerd_ipc::StatusReport {
            daemon_pid: 4242,
            uptime_secs: 65,
            daemon_rss_bytes: Some(12_000_000),
            tld: "test".into(),
            http: PortStatus {
                requested: 80,
                bound: 8080,
                fell_back: true,
            },
            https: PortStatus {
                requested: 443,
                bound: 443,
                fell_back: false,
            },
            dns_addr: "127.0.0.1:1053".parse().unwrap(),
            ca: yerd_ipc::CaStatus {
                path: "/x/ca.cert.pem".into(),
                fingerprint: "ab".repeat(32),
                trusted_system: Some(false),
                php_trusts_ca: None,
                browser_trust: None,
            },
            resolver_installed: None,
            resolver_points_to: None,
            port_redirect: None,
            foreign_web_listener: None,
            resolver_backup: None,
            default_php: PhpVersion::new(8, 5),
            php: vec![yerd_ipc::PhpPoolStatus {
                version: PhpVersion::new(8, 5),
                installed_patch: Some("8.5.6".into()),
                state: PoolRunState::Running,
                pid: Some(99),
                listen: Some("/run/fpm.sock".into()),
                rss_bytes: Some(3_200_000),
                update_available: None,
            }],
            sites: yerd_ipc::SiteCounts {
                parked: 2,
                linked: 1,
                secured: 1,
            },
            load_avg: Some([152, 48, 5]),
            daemon_version: "2.0.1".into(),
            services: vec![],
            mail: None,
            web_unbound: None,
            dns_unbound: None,
            boot_id: None,
            shared_sites: 0,
            symlink_protection: true,
            shadows: vec![],
            mcp_enabled: false,
            lan_enabled: false,
            lan_ip: None,
            lan_setup_bound: None,
            port_redirect_targets: None,
            lan_redirect_targets: None,
            legacy_pf_redirect: None,
            node_updates: 0,
            tool_updates: 0,
            service_updates: 0,
            tools_checked_at: None,
            language: Some(yerd_core::Language::En),
        }
    }

    #[test]
    fn domain_add_remove_primary_reset_map_to_requests() {
        use crate::cli::DomainAction;
        assert_eq!(
            to_request(&Command::Domain {
                action: DomainAction::Add {
                    site: "foo".into(),
                    domain: "api.foo.test".into(),
                },
            })
            .unwrap(),
            Request::AddDomain {
                name: "foo".into(),
                domain: "api.foo.test".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Domain {
                action: DomainAction::Primary {
                    site: "foo".into(),
                    domain: "corp.test".into(),
                },
            })
            .unwrap(),
            Request::SetPrimaryDomain {
                name: "foo".into(),
                domain: "corp.test".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Domain {
                action: DomainAction::Reset { site: "foo".into() },
            })
            .unwrap(),
            Request::ResetDomains { name: "foo".into() }
        );
    }

    #[test]
    fn domain_and_proxy_commands_accept_a_dotted_proxy_name() {
        use crate::cli::{DomainAction, ProxyAction};
        assert_eq!(
            to_request(&Command::Proxy {
                action: ProxyAction::Add {
                    first: "api.account".into(),
                    second: "http://127.0.0.1:9011".into(),
                    third: None,
                },
            })
            .unwrap(),
            Request::AddProxy {
                name: "api.account".into(),
                url: "http://127.0.0.1:9011".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Proxy {
                action: ProxyAction::Remove {
                    target: "api.account".into(),
                    prefix: None,
                },
            })
            .unwrap(),
            Request::RemoveProxy {
                name: "api.account".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Domain {
                action: DomainAction::Add {
                    site: "account-dev".into(),
                    domain: "custom-domain.test".into(),
                },
            })
            .unwrap(),
            Request::AddDomain {
                name: "account-dev".into(),
                domain: "custom-domain.test".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Domain {
                action: DomainAction::Reset {
                    site: "api.account".into(),
                },
            })
            .unwrap(),
            Request::ResetDomains {
                name: "api.account".into(),
            }
        );
    }

    #[test]
    fn malformed_names_and_dotted_rule_targets_are_usage_errors() {
        use crate::cli::ProxyAction;
        let err = to_request(&Command::Proxy {
            action: ProxyAction::Add {
                first: "api..account".into(),
                second: "http://127.0.0.1:9011".into(),
                third: None,
            },
        })
        .unwrap_err();
        assert!(matches!(err, ClientError::Usage(_)), "got: {err:?}");
        assert_eq!(
            err.to_string(),
            "invalid site or proxy name \"api..account\": proxy name \"api..account\" is invalid: \
             domain must not contain an empty label"
        );
        assert!(to_request(&Command::Proxy {
            action: ProxyAction::Add {
                first: "api.account".into(),
                second: "/app".into(),
                third: Some("http://127.0.0.1:8080".into()),
            },
        })
        .is_err());
        assert!(to_request(&Command::Proxy {
            action: ProxyAction::Remove {
                target: "api.account".into(),
                prefix: Some("/app".into()),
            },
        })
        .is_err());
        let err = to_request(&Command::Proxy {
            action: ProxyAction::Edit {
                first: "codestash".into(),
                second: "/live".into(),
                third: None,
            },
        })
        .unwrap_err();
        assert!(matches!(err, ClientError::Usage(_)), "got: {err:?}");
        assert_eq!(
            err.to_string(),
            "missing upstream URL for rule codestash/live: usage is yerd proxy edit <site> <prefix> <url>"
        );
    }

    #[test]
    fn domain_list_is_handled_locally() {
        use crate::cli::DomainAction;
        assert!(matches!(
            to_request(&Command::Domain {
                action: DomainAction::List { site: None },
            }),
            Err(ClientError::Usage(_))
        ));
    }

    #[test]
    fn validate_domain_accepts_and_rejects() {
        assert!(validate_domain("api.foo.test").is_ok());
        assert!(validate_domain("*.foo.test").is_ok());
        assert!(validate_domain("foo").is_err()); // needs a TLD
        assert!(validate_domain("foo.*.test").is_err()); // misplaced wildcard
        assert!(validate_domain("a_b.test").is_err()); // bad char
        assert!(validate_domain("foo..test").is_err()); // empty label
    }

    #[test]
    fn render_domains_marks_primary_and_shadow() {
        let e = SiteEntry {
            php_pinned: false,
            site: Site::linked("blog", "/srv/blog", PhpVersion::new(8, 3)).unwrap(),
            is_wordpress: false,
            primary_domain: Some("corp.test".into()),
            domains: vec!["corp.test".into(), "*.blog.test".into()],
            apex_shadowed_by: Some("shop".into()),
            uses_front_controller: false,
            is_laravel: false,
            favourite: false,
            framework: None,
            added_at: None,
            lan_port: None,
            worktree: None,
        };
        let r = render_domains(&[e], "test", None, false);
        assert!(r.stdout.contains("corp.test (primary)"));
        assert!(r.stdout.contains("*.blog.test"));
        assert!(r.stdout.contains("apex shadowed by shop"));
    }

    #[test]
    fn render_domains_synthesizes_default_domain() {
        let e = SiteEntry {
            php_pinned: false,
            site: Site::linked("foo", "/srv/foo", PhpVersion::new(8, 3)).unwrap(),
            is_wordpress: false,
            primary_domain: None,
            domains: vec![],
            apex_shadowed_by: None,
            uses_front_controller: false,
            is_laravel: false,
            favourite: false,
            framework: None,
            added_at: None,
            lan_port: None,
            worktree: None,
        };
        let r = render_domains(&[e], "test", None, false);
        assert!(r.stdout.contains("foo.test (primary)"));
    }

    #[test]
    fn render_domains_unknown_site_filter_errors() {
        let r = render_domains(&[], "test", Some("ghost"), false);
        assert_eq!(r.code, 1);
        assert_eq!(
            r.stderr,
            "no site named \"ghost\" (a proxy's domains are listed by `yerd proxy list`)"
        );
    }

    #[test]
    fn fmt_port_distinguishes_fallback_from_redirect() {
        let fell_back = PortStatus {
            requested: 80,
            bound: 8080,
            fell_back: true,
        };
        assert_eq!(fmt_port(fell_back, false), "80 → 8080 (fallback)");
        assert_eq!(fmt_port(fell_back, true), "80 → 8080 (redirected)");
        let bound = PortStatus {
            requested: 80,
            bound: 80,
            fell_back: false,
        };
        assert_eq!(fmt_port(bound, true), "80");
    }

    #[test]
    fn status_shows_stale_redirect_lines() {
        let mut r = sample_report();
        r.http.bound = 8080;
        r.https.bound = 8443;

        r.port_redirect_targets = Some(yerd_ipc::PortRedirectTargets {
            http: 9090,
            https: 9443,
        });
        let out = format_status(&r);
        assert!(out.contains("stale redirect"), "{out}");
        assert!(out.contains("elevate ports"), "{out}");

        r.port_redirect_targets = Some(yerd_ipc::PortRedirectTargets {
            http: 8080,
            https: 8443,
        });
        r.lan_enabled = true;
        r.lan_redirect_targets = Some(yerd_ipc::PortRedirectTargets {
            http: 80,
            https: 443,
        });
        let out = format_status(&r);
        assert!(out.contains("stale LAN redirect"), "{out}");

        r.lan_redirect_targets = Some(yerd_ipc::PortRedirectTargets {
            http: 8080,
            https: 8443,
        });
        let out = format_status(&r);
        assert!(!out.contains("stale"), "{out}");
    }

    #[test]
    fn status_degraded_web_ports_shows_not_serving() {
        let mut r = sample_report();
        r.http = PortStatus {
            requested: 80,
            bound: 0,
            fell_back: true,
        };
        r.https = PortStatus {
            requested: 443,
            bound: 0,
            fell_back: true,
        };
        r.web_unbound = Some(yerd_ipc::UnboundWeb {
            http: 8080,
            https: 8443,
        });
        let out = format_status(&r);
        assert!(out.contains("not serving - couldn't bind 8080"), "{out}");
        assert!(out.contains("not serving - couldn't bind 8443"), "{out}");
        assert!(!out.contains("→ 0"), "{out}");
    }

    #[test]
    fn status_degraded_dns_shows_not_resolving() {
        let mut r = sample_report();
        r.dns_unbound = Some(1053);
        let out = format_status(&r);
        assert!(
            out.contains("not resolving - couldn't bind port 1053"),
            "{out}"
        );
        assert!(!out.contains("dns       127.0.0.1:1053"), "{out}");
    }

    #[test]
    fn renders_status_human_block() {
        let out = render(
            &Response::Status {
                report: Box::new(sample_report()),
            },
            false,
        );
        assert_eq!(out.code, 0);
        assert!(out.stdout.contains("pid 4242"));
        assert!(out.stdout.contains("version   2.0.1"));
        assert!(out.stdout.contains("80 → 8080 (fallback)"));
        assert!(out.stdout.contains("trusted: no"));
        assert!(out.stdout.contains("installed: unknown"));
        assert!(out.stdout.contains("1.52 0.48 0.05"));
        assert!(out.stdout.contains("8.5 (default)  running"));
        assert!(out.stdout.contains("pid 99"));
    }

    #[test]
    fn status_shows_unknown_for_empty_daemon_version() {
        let mut report = sample_report();
        report.daemon_version = String::new();
        let out = render(
            &Response::Status {
                report: Box::new(report),
            },
            false,
        );
        assert!(
            out.stdout.contains("version   unknown"),
            "got: {}",
            out.stdout
        );
    }

    #[test]
    fn renders_doctor_and_sets_exit_code_on_fail() {
        let warn_only = Response::Diagnoses {
            items: vec![Diagnosis {
                code: yerd_ipc::DiagnosisCode::CaNotTrusted,
                severity: Severity::Warn,
                title: "Local CA not trusted".into(),
                detail: "d".into(),
                remedy: Some("sudo yerd elevate trust".into()),
            }],
        };
        let r = render(&warn_only, false);
        assert_eq!(r.code, 0, "warn-only must not fail the exit code");
        assert!(r.stdout.contains("⚠ Local CA not trusted"));
        assert!(r.stdout.contains("→ sudo yerd elevate trust"));

        let with_fail = Response::Diagnoses {
            items: vec![Diagnosis {
                code: yerd_ipc::DiagnosisCode::NoPhpInstalled,
                severity: Severity::Fail,
                title: "No PHP".into(),
                detail: "d".into(),
                remedy: None,
            }],
        };
        assert_eq!(render(&with_fail, false).code, 1);
        assert_eq!(render(&with_fail, true).code, 1);
    }

    #[test]
    fn renders_doctor_fix_report() {
        let resp = Response::DoctorFix {
            report: FixReport {
                performed: vec![yerd_ipc::FixResult {
                    code: yerd_ipc::DiagnosisCode::FpmPoolFailed,
                    ok: true,
                    message: "restarted PHP 8.5 FPM pool".into(),
                }],
                manual: vec![Diagnosis {
                    code: yerd_ipc::DiagnosisCode::ResolverNotInstalled,
                    severity: Severity::Warn,
                    title: "Resolver not installed".into(),
                    detail: "d".into(),
                    remedy: Some("sudo yerd elevate resolver".into()),
                }],
            },
        };
        let r = render(&resp, false);
        assert_eq!(r.code, 0);
        assert!(r.stdout.contains("✓ restarted PHP 8.5 FPM pool"));
        assert!(r.stdout.contains("still needs attention"));
        assert!(r.stdout.contains("sudo yerd elevate resolver"));
    }

    #[test]
    fn fmt_bytes_is_human_readable() {
        assert_eq!(fmt_bytes(512), "512 B");
        assert_eq!(fmt_bytes(2048), "2 KiB");
        assert_eq!(fmt_bytes(3_200_000), "3.0 MiB");
    }

    #[test]
    fn json_rendering_is_valid_and_codes_match() {
        let ok = render(&Response::Ok, true);
        assert!(serde_json::from_str::<serde_json::Value>(&ok.stdout).is_ok());
        assert_eq!(ok.code, 0);

        let err = render(
            &Response::Error {
                code: ErrorCode::Internal,
                message: "boom".into(),
            },
            true,
        );
        let v: serde_json::Value = serde_json::from_str(&err.stdout).unwrap();
        assert_eq!(v["type"], "error");
        assert_eq!(err.code, 1);
    }

    #[test]
    fn maps_laravel_rust_commands() {
        use crate::cli::LaravelRustAction;
        let cases = [
            (
                LaravelRustAction::On {
                    site: "rusty".into(),
                },
                Request::SetLaravelRustServer {
                    site: "rusty".into(),
                    enabled: true,
                },
            ),
            (
                LaravelRustAction::Off {
                    site: "rusty".into(),
                },
                Request::SetLaravelRustServer {
                    site: "rusty".into(),
                    enabled: false,
                },
            ),
            (
                LaravelRustAction::Status {
                    site: "rusty".into(),
                },
                Request::LaravelRustStatus {
                    site: "rusty".into(),
                },
            ),
        ];
        for (action, want) in cases {
            assert_eq!(to_request(&Command::LaravelRust { action }).unwrap(), want);
        }
        assert!(to_request(&Command::LaravelRust {
            action: LaravelRustAction::On {
                site: "bad name".into(),
            },
        })
        .is_err());
    }

    #[test]
    fn laravel_rust_new_is_local_and_builds_the_create_request() {
        use crate::cli::{DatabaseArg, LaravelRustAction};
        let err = to_request(&Command::LaravelRust {
            action: LaravelRustAction::New {
                name: "blog".into(),
                path: None,
                database: DatabaseArg::Sqlite,
                secure: false,
            },
        })
        .unwrap_err();
        assert!(err.to_string().contains("handled locally"), "{err}");

        for (name, ok) in [
            ("blog", true),
            ("Blog-2", true),
            ("my_app", false),
            ("3d", false),
            ("", false),
            ("blog-", false),
        ] {
            assert_eq!(laravel_rust_name_error(name).is_none(), ok, "{name}");
        }
        assert_eq!(
            laravel_rust_name_error(&format!("a{}", "b".repeat(63))).as_deref(),
            Some("site name exceeds 63 bytes")
        );

        let cases = [
            (DatabaseArg::Sqlite, yerd_ipc::LaravelRustDatabase::Sqlite),
            (
                DatabaseArg::Postgres,
                yerd_ipc::LaravelRustDatabase::Postgres,
            ),
            (DatabaseArg::Mysql, yerd_ipc::LaravelRustDatabase::Mysql),
        ];
        for (arg, database) in cases {
            for secure in [false, true] {
                assert_eq!(
                    laravel_rust_create_request(
                        "blog",
                        std::path::PathBuf::from("/srv/sites"),
                        arg,
                        secure
                    ),
                    Request::CreateSite {
                        spec: yerd_ipc::CreateSiteSpec {
                            name: "blog".into(),
                            parent_dir: std::path::PathBuf::from("/srv/sites"),
                            php: LARAVEL_RUST_UNUSED_PHP,
                            secure,
                            framework: yerd_ipc::Framework::LaravelRust {
                                options: yerd_ipc::LaravelRustOptions { database },
                            },
                        },
                    },
                    "{arg:?} {secure}"
                );
            }
        }
    }

    #[test]
    fn laravel_go_new_is_local_and_builds_the_create_request() {
        use crate::cli::{DatabaseArg, LaravelGoAction};
        let err = to_request(&Command::LaravelGo {
            action: LaravelGoAction::New {
                name: "blog".into(),
                path: None,
                database: DatabaseArg::Sqlite,
                secure: false,
            },
        })
        .unwrap_err();
        assert!(err.to_string().contains("handled locally"), "{err}");

        assert!(laravel_go_name_error("blog").is_none());
        assert!(laravel_go_name_error("3d")
            .is_some_and(|e| e.starts_with("Laravel Go app names must start with a letter")));

        assert_eq!(
            laravel_go_create_request(
                "blog",
                std::path::PathBuf::from("/srv/sites"),
                DatabaseArg::Mysql,
                true
            ),
            Request::CreateSite {
                spec: yerd_ipc::CreateSiteSpec {
                    name: "blog".into(),
                    parent_dir: std::path::PathBuf::from("/srv/sites"),
                    php: LARAVEL_RUST_UNUSED_PHP,
                    secure: true,
                    framework: yerd_ipc::Framework::LaravelGo {
                        options: yerd_ipc::LaravelGoOptions {
                            database: yerd_ipc::LaravelRustDatabase::Mysql,
                        },
                    },
                },
            }
        );
    }

    fn laravel_rust_status(managed: bool, hint: bool) -> Response {
        Response::LaravelRustStatus {
            status: yerd_ipc::LaravelRustStatus {
                site: "rusty".into(),
                port: 8100,
                managed,
                manual_command: "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev".into(),
                trust_proxies_hint: hint
                    .then(|| yerd_core::laravel_rust::TRUST_PROXIES_SNIPPET.to_owned()),
            },
        }
    }

    #[test]
    fn renders_laravel_rust_status() {
        let managed = render(&laravel_rust_status(true, false), false);
        assert_eq!(managed.code, 0);
        assert!(
            managed.stdout.contains("127.0.0.1:8100"),
            "{}",
            managed.stdout
        );
        assert!(
            managed.stdout.contains("process laravel-rust"),
            "{}",
            managed.stdout
        );
        assert!(
            !managed.stdout.contains("SERVER_PORT"),
            "{}",
            managed.stdout
        );
        assert!(!managed.stdout.contains("warning"), "{}", managed.stdout);
        for needle in ["npm install", "yerd laravel-rust off rusty"] {
            assert!(managed.stdout.contains(needle), "{}", managed.stdout);
        }

        let manual = render(&laravel_rust_status(false, true), false);
        assert!(
            manual
                .stdout
                .contains("  SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev"),
            "{}",
            manual.stdout
        );
        assert!(
            manual.stdout.contains("yerd laravel-rust on rusty"),
            "{}",
            manual.stdout
        );
        assert!(
            manual.stdout.contains("warning: src/app.rs"),
            "{}",
            manual.stdout
        );
        assert!(
            manual
                .stdout
                .contains(yerd_core::laravel_rust::TRUST_PROXIES_SNIPPET),
            "{}",
            manual.stdout
        );

        let json = render(&laravel_rust_status(false, true), true);
        let v: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(v["type"], "laravel_rust_status");
        assert_eq!(v["status"]["port"], 8100);
        assert_eq!(v["status"]["managed"], false);
    }

    #[test]
    fn sites_table_labels_a_laravel_rust_site() {
        let site = Site::parked("rusty", "/srv/rusty", PhpVersion::new(8, 3)).unwrap();
        let out = render(
            &Response::Sites {
                sites: vec![SiteEntry {
                    php_pinned: false,
                    site,
                    is_wordpress: false,
                    primary_domain: None,
                    domains: vec![],
                    apex_shadowed_by: None,
                    uses_front_controller: true,
                    is_laravel: false,
                    favourite: false,
                    framework: Some(yerd_core::SiteFramework::LaravelRust),
                    added_at: None,
                    lan_port: None,
                    worktree: None,
                }],
            },
            false,
        )
        .stdout;
        assert!(
            out.contains("\nrusty\tparked\tlaravel-rust\tfalse\t-\t/srv/rusty\t-"),
            "{out}"
        );
    }

    #[test]
    fn laravel_rust_status_render_is_unchanged() {
        let managed = render(&laravel_rust_status(true, true), false).stdout;
        assert_eq!(
            managed.trim_end(),
            "rusty: Laravel Rust app on 127.0.0.1:8100\nYerd runs `npm run dev` on the first request (process laravel-rust), after a one-time `npm install` when node_modules is missing. Run it yourself instead: yerd laravel-rust off rusty\n\nwarning: src/app.rs has no trust_proxies call, so the app will not trust Yerd's X-Forwarded-* headers (HTTPS and host). Add:\n  middleware.trust_proxies([\"127.0.0.1\", \"::1\"]);"
        );
    }

    #[test]
    fn maps_laravel_go_commands() {
        use crate::cli::LaravelGoAction;
        let cases = [
            (
                LaravelGoAction::On {
                    site: "shop".into(),
                },
                Request::SetLaravelGoServer {
                    site: "shop".into(),
                    enabled: true,
                },
            ),
            (
                LaravelGoAction::Off {
                    site: "shop".into(),
                },
                Request::SetLaravelGoServer {
                    site: "shop".into(),
                    enabled: false,
                },
            ),
            (
                LaravelGoAction::Status {
                    site: "shop".into(),
                },
                Request::LaravelGoStatus {
                    site: "shop".into(),
                },
            ),
        ];
        for (action, want) in cases {
            assert_eq!(to_request(&Command::LaravelGo { action }).unwrap(), want);
        }
        assert!(to_request(&Command::LaravelGo {
            action: LaravelGoAction::On {
                site: "bad name".into(),
            },
        })
        .is_err());
    }

    fn laravel_go_status(managed: bool, hint: bool, problem: Option<&str>) -> Response {
        Response::LaravelGoStatus {
            status: yerd_ipc::LaravelGoStatus {
                site: "shop".into(),
                port: 8101,
                managed,
                manual_command: "SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev".into(),
                trust_proxies_hint: hint
                    .then(|| yerd_core::laravel_go::TRUST_PROXIES_SNIPPET.to_owned()),
                go_problem: problem.map(str::to_owned),
            },
        }
    }

    #[test]
    fn renders_laravel_go_status() {
        let managed = render(&laravel_go_status(true, false, None), false).stdout;
        assert_eq!(
            managed.trim_end(),
            "shop: Laravel Go app on 127.0.0.1:8101\nYerd runs `npm run dev` on the first request (process laravel-go), after a one-time `npm install` when node_modules is missing. Run it yourself instead: yerd laravel-go off shop"
        );

        let manual = render(&laravel_go_status(false, true, None), false).stdout;
        assert!(
            manual.contains("  SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev\nor let Yerd run it: yerd laravel-go on shop"),
            "{manual}"
        );
        assert!(
            manual.contains("\n\nwarning: bootstrap/app.go doesn't set m.Proxies, so the app ignores Yerd's X-Forwarded-* headers and builds http:// URLs on HTTPS. Add inside the Middleware func:\n  m.Proxies = []string{\"127.0.0.1\", \"::1\"}"),
            "{manual}"
        );
        assert!(!manual.contains("Go needs attention"), "{manual}");

        let problem = "Go 1.26.1 installed at /usr/local/bin/go, needs 1.27 or newer. Run `yerd install tool go`, or click Install Go on the Go card in Yerd's Tooling; Yerd's Go goes ahead of it on the PATH.";
        let blocked = render(&laravel_go_status(true, false, Some(problem)), false).stdout;
        let lines: Vec<&str> = blocked.lines().collect();
        assert_eq!(lines[0], "shop: Laravel Go app on 127.0.0.1:8101");
        assert_eq!(lines[1], format!("Go needs attention: {problem}"));
        assert!(lines[1].contains("`yerd install tool go`"));
        assert_eq!(lines[2], "");

        let json = render(&laravel_go_status(false, true, Some(problem)), true);
        let v: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(v["type"], "laravel_go_status");
        assert_eq!(v["status"]["port"], 8101);
        assert_eq!(v["status"]["go_problem"], problem);
    }

    #[test]
    fn sites_table_labels_a_laravel_go_site() {
        let site = Site::parked("shop", "/srv/shop", PhpVersion::new(8, 3)).unwrap();
        let out = render(
            &Response::Sites {
                sites: vec![SiteEntry {
                    php_pinned: false,
                    site,
                    is_wordpress: false,
                    primary_domain: None,
                    domains: vec![],
                    apex_shadowed_by: None,
                    uses_front_controller: true,
                    is_laravel: false,
                    favourite: false,
                    framework: Some(yerd_core::SiteFramework::LaravelGo),
                    added_at: None,
                    lan_port: None,
                    worktree: None,
                }],
            },
            false,
        )
        .stdout;
        assert!(
            out.contains("\nshop\tparked\tlaravel-go\tfalse\t-\t/srv/shop\t-"),
            "{out}"
        );
    }

    #[test]
    fn maps_route_command() {
        use crate::cli::RouteAction;
        assert_eq!(
            to_request(&Command::Route {
                action: RouteAction::Add {
                    site: "portal".into(),
                    prefix: "/api".into(),
                    target: "api/index.php".into(),
                },
            })
            .unwrap(),
            Request::AddRouteRule {
                site: "portal".into(),
                prefix: "/api".into(),
                target: "api/index.php".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Route {
                action: RouteAction::Remove {
                    site: "portal".into(),
                    prefix: "/api".into(),
                },
            })
            .unwrap(),
            Request::RemoveRouteRule {
                site: "portal".into(),
                prefix: "/api".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Route {
                action: RouteAction::List { site: None },
            })
            .unwrap(),
            Request::ListRoutes
        );
        assert_eq!(
            to_request(&Command::Route {
                action: RouteAction::List {
                    site: Some("portal".into())
                },
            })
            .unwrap(),
            Request::ListRoutes,
            "the site filter is applied client-side, not on the wire"
        );
    }

    #[test]
    fn route_command_rejects_a_relative_prefix() {
        use crate::cli::RouteAction;
        assert!(to_request(&Command::Route {
            action: RouteAction::Add {
                site: "portal".into(),
                prefix: "api".into(),
                target: "api/index.php".into(),
            },
        })
        .is_err());
    }

    #[test]
    fn renders_route_list_with_and_without_a_filter() {
        let rules = vec![
            yerd_ipc::RouteRuleEntry {
                site: "portal".into(),
                prefix: "/api".into(),
                target: "api/index.php".into(),
            },
            yerd_ipc::RouteRuleEntry {
                site: "spa".into(),
                prefix: "/".into(),
                target: "index.html".into(),
            },
        ];

        let all = render_routes(&rules, None, false);
        assert_eq!(all.code, 0);
        assert!(all.stdout.contains("portal /api -> api/index.php"));
        assert!(all.stdout.contains("spa / -> index.html"));

        let one = render_routes(&rules, Some("Portal"), false);
        assert!(one.stdout.contains("portal /api -> api/index.php"));
        assert!(
            !one.stdout.contains("spa"),
            "the filter must be case-insensitive and exclusive"
        );

        let none = render_routes(&rules, Some("ghost"), false);
        assert_eq!(none.stdout, "no routing rules configured for ghost");

        let empty = render_routes(&[], None, false);
        assert_eq!(empty.stdout, "no routing rules configured");
    }

    #[test]
    fn maps_header_command() {
        use crate::cli::HeaderAction;
        assert_eq!(
            to_request(&Command::Header {
                action: HeaderAction::Set {
                    site: "api".into(),
                    name: "Access-Control-Allow-Origin".into(),
                    value: "https://app.test".into(),
                },
            })
            .unwrap(),
            Request::SetResponseHeader {
                site: "api".into(),
                name: "Access-Control-Allow-Origin".into(),
                value: "https://app.test".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Header {
                action: HeaderAction::Remove {
                    site: "api".into(),
                    name: "access-control-allow-origin".into(),
                },
            })
            .unwrap(),
            Request::RemoveResponseHeader {
                site: "api".into(),
                name: "access-control-allow-origin".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Header {
                action: HeaderAction::List { site: None },
            })
            .unwrap(),
            Request::ListResponseHeaders
        );
        assert_eq!(
            to_request(&Command::Header {
                action: HeaderAction::List {
                    site: Some("api".into())
                },
            })
            .unwrap(),
            Request::ListResponseHeaders,
            "the site filter is applied client-side, not on the wire"
        );
    }

    #[test]
    fn maps_header_command_on_a_dotted_proxy_name() {
        use crate::cli::HeaderAction;
        assert_eq!(
            to_request(&Command::Header {
                action: HeaderAction::Set {
                    site: "api.account".into(),
                    name: "X-A".into(),
                    value: "1".into(),
                },
            })
            .unwrap(),
            Request::SetResponseHeader {
                site: "api.account".into(),
                name: "X-A".into(),
                value: "1".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Header {
                action: HeaderAction::Remove {
                    site: "api.account".into(),
                    name: "X-A".into(),
                },
            })
            .unwrap(),
            Request::RemoveResponseHeader {
                site: "api.account".into(),
                name: "X-A".into(),
            }
        );
        for bad in ["", "bad name", "-api"] {
            assert!(
                matches!(
                    to_request(&Command::Header {
                        action: HeaderAction::Set {
                            site: bad.into(),
                            name: "X-A".into(),
                            value: "1".into(),
                        },
                    }),
                    Err(ClientError::Usage(_))
                ),
                "{bad:?} must be a usage error"
            );
        }
    }

    #[test]
    fn renders_header_list_with_and_without_a_filter() {
        let headers = vec![
            yerd_ipc::ResponseHeaderEntry {
                site: "api".into(),
                name: "Access-Control-Allow-Origin".into(),
                value: "https://app.test".into(),
            },
            yerd_ipc::ResponseHeaderEntry {
                site: "app".into(),
                name: "X-Frame-Options".into(),
                value: "DENY".into(),
            },
        ];

        let all = render_response_headers(&headers, None, false);
        assert_eq!(all.code, 0);
        assert!(all
            .stdout
            .contains("api Access-Control-Allow-Origin: https://app.test"));
        assert!(all.stdout.contains("app X-Frame-Options: DENY"));

        let one = render_response_headers(&headers, Some("API"), false);
        assert!(one.stdout.contains("api Access-Control-Allow-Origin"));
        assert!(
            !one.stdout.contains("X-Frame-Options"),
            "the filter must be case-insensitive and exclusive"
        );

        let json = render_response_headers(&headers, Some("api"), true);
        let parsed: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(
            parsed,
            serde_json::json!({
                "type": "response_headers",
                "headers": [{
                    "site": "api",
                    "name": "Access-Control-Allow-Origin",
                    "value": "https://app.test"
                }]
            })
        );

        let none = render_response_headers(&headers, Some("ghost"), false);
        assert_eq!(none.stdout, "no response headers configured for ghost");

        let empty = render_response_headers(&[], None, false);
        assert_eq!(empty.stdout, "no response headers configured");
    }

    #[test]
    fn filtered_header_json_matches_the_unfiltered_shape() {
        let headers = vec![yerd_ipc::ResponseHeaderEntry {
            site: "api".into(),
            name: "X-Frame-Options".into(),
            value: "DENY".into(),
        }];
        let unfiltered = render(
            &Response::ResponseHeaders {
                headers: headers.clone(),
            },
            true,
        );
        let filtered = render_response_headers(&headers, Some("api"), true);
        assert_eq!(filtered.stdout, unfiltered.stdout);
        assert_eq!(filtered.code, unfiltered.code);
    }

    #[test]
    fn maps_proxy_command() {
        use crate::cli::ProxyAction;
        assert_eq!(
            to_request(&Command::Proxy {
                action: ProxyAction::Add {
                    first: "reverb".into(),
                    second: "http://localhost:8080".into(),
                    third: None,
                },
            })
            .unwrap(),
            Request::AddProxy {
                name: "reverb".into(),
                url: "http://localhost:8080".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Proxy {
                action: ProxyAction::Add {
                    first: "myapp".into(),
                    second: "/app".into(),
                    third: Some("http://127.0.0.1:8080".into()),
                },
            })
            .unwrap(),
            Request::AddProxyRule {
                site: "myapp".into(),
                prefix: "/app".into(),
                url: "http://127.0.0.1:8080".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Proxy {
                action: ProxyAction::Remove {
                    target: "reverb".into(),
                    prefix: None,
                },
            })
            .unwrap(),
            Request::RemoveProxy {
                name: "reverb".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Proxy {
                action: ProxyAction::Remove {
                    target: "myapp".into(),
                    prefix: Some("/app".into()),
                },
            })
            .unwrap(),
            Request::RemoveProxyRule {
                site: "myapp".into(),
                prefix: "/app".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Proxy {
                action: ProxyAction::Edit {
                    first: "grafana".into(),
                    second: "http://localhost:3001".into(),
                    third: None,
                },
            })
            .unwrap(),
            Request::UpdateProxy {
                name: "grafana".into(),
                url: "http://localhost:3001".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Proxy {
                action: ProxyAction::Edit {
                    first: "codestash".into(),
                    second: "/live".into(),
                    third: Some("http://127.0.0.1:8082".into()),
                },
            })
            .unwrap(),
            Request::UpdateProxyRule {
                site: "codestash".into(),
                prefix: "/live".into(),
                url: "http://127.0.0.1:8082".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Proxy {
                action: ProxyAction::List,
            })
            .unwrap(),
            Request::ListProxies
        );
        assert!(to_request(&Command::Proxy {
            action: ProxyAction::Add {
                first: "myapp".into(),
                second: "app".into(),
                third: Some("http://127.0.0.1:8080".into()),
            },
        })
        .is_err());
    }

    #[test]
    fn format_proxies_lists_domains_only_for_a_customized_proxy() {
        let plain = yerd_ipc::ProxyEntry {
            name: "reverb".into(),
            target: "http://127.0.0.1:8080".into(),
            secure: false,
            primary_domain: None,
            domains: vec![],
        };
        assert_eq!(
            format_proxies(std::slice::from_ref(&plain), &[]),
            "Whole-host proxies:\n  reverb (http) -> http://127.0.0.1:8080"
        );

        let customized = yerd_ipc::ProxyEntry {
            name: "account-dev".into(),
            target: "http://127.0.0.1:48087".into(),
            secure: true,
            primary_domain: Some("custom-domain.test".into()),
            domains: vec![
                "account-dev.test".into(),
                "custom-domain.test".into(),
                "*.account-dev.test".into(),
            ],
        };
        assert_eq!(
            format_proxies(&[plain, customized], &[]),
            "Whole-host proxies:\n  reverb (http) -> http://127.0.0.1:8080\n  \
             account-dev (https) -> http://127.0.0.1:48087\n    domains: account-dev.test, \
             custom-domain.test (primary), *.account-dev.test"
        );
    }

    /// A customized proxy whose primary is still its apex reports
    /// `primary_domain: None` (the daemon omits a primary equal to the apex), and
    /// the renderer has no TLD to rebuild that apex from, so no domain carries the
    /// marker. Pinned so the behaviour and `docs/reference/cli/proxies.md` agree.
    #[test]
    fn format_proxies_marks_nothing_when_the_primary_is_the_apex() {
        let apex_primary = yerd_ipc::ProxyEntry {
            name: "account-dev".into(),
            target: "http://127.0.0.1:48087".into(),
            secure: false,
            primary_domain: None,
            domains: vec!["account-dev.test".into(), "custom-domain.test".into()],
        };
        assert_eq!(
            format_proxies(std::slice::from_ref(&apex_primary), &[]),
            "Whole-host proxies:\n  account-dev (http) -> http://127.0.0.1:48087\n    \
             domains: account-dev.test, custom-domain.test"
        );
    }

    #[test]
    fn format_proxies_marks_service_managed_rules() {
        let rule = |prefix: &str, managed_by: Option<&str>| yerd_ipc::ProxyRuleEntry {
            site: "app".into(),
            prefix: prefix.into(),
            target: "http://127.0.0.1:8080".into(),
            managed_by: managed_by.map(Into::into),
        };
        assert_eq!(
            format_proxies(&[], &[rule("/app", Some("Reverb")), rule("/live", None)]),
            "Path rules:\n  app /app -> http://127.0.0.1:8080 (managed by Reverb)\n  \
             app /live -> http://127.0.0.1:8080"
        );
    }

    #[test]
    fn maps_services_command() {
        assert_eq!(
            to_request(&Command::Services).unwrap(),
            Request::ListServices
        );
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn maps_every_service_action() {
        use crate::cli::ServiceAction;
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Available
            })
            .unwrap(),
            Request::AvailableServices
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Install {
                    service: "redis".into(),
                    version: "8".into()
                }
            })
            .unwrap(),
            Request::InstallService {
                service: "redis".into(),
                version: "8".into()
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::ChangeVersion {
                    service: "mysql".into(),
                    version: "9.1.0".into()
                }
            })
            .unwrap(),
            Request::ChangeServiceVersion {
                service: "mysql".into(),
                version: "9.1.0".into()
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Update {
                    service: "redis".into(),
                }
            })
            .unwrap(),
            Request::UpdateService {
                service: "redis".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Uninstall {
                    service: "mariadb".into(),
                    version: "11".into(),
                    purge: true
                }
            })
            .unwrap(),
            Request::UninstallService {
                service: "mariadb".into(),
                version: "11".into(),
                purge: true
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Start {
                    service: "redis".into()
                }
            })
            .unwrap(),
            Request::StartService {
                service: "redis".into()
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Stop {
                    service: "redis".into()
                }
            })
            .unwrap(),
            Request::StopService {
                service: "redis".into()
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Restart {
                    service: "redis".into()
                }
            })
            .unwrap(),
            Request::RestartService {
                service: "redis".into()
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::SetPort {
                    service: "redis".into(),
                    port: 6380,
                    native: false
                }
            })
            .unwrap(),
            Request::SetServicePort {
                service: "redis".into(),
                port: 6380,
                secondary: false
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::SetPort {
                    service: "clickhouse".into(),
                    port: 9001,
                    native: true
                }
            })
            .unwrap(),
            Request::SetServicePort {
                service: "clickhouse".into(),
                port: 9001,
                secondary: true
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Logs {
                    service: "mysql".into(),
                    lines: 50
                }
            })
            .unwrap(),
            Request::ServiceLogs {
                service: "mysql".into(),
                lines: 50
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Add {
                    type_id: "reverb".into(),
                    site: Some("blog".into()),
                    port: Some(8081),
                    version: None,
                    autostart: Some(crate::cli::OnOff::Off),
                }
            })
            .unwrap(),
            Request::AddService {
                type_id: "reverb".into(),
                site: Some("blog".into()),
                port: Some(8081),
                version: None,
                autostart: Some(false),
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Remove {
                    service: "reverb:blog".into(),
                    purge: true,
                }
            })
            .unwrap(),
            Request::RemoveService {
                service: "reverb:blog".into(),
                purge: true,
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::SetAutostart {
                    service: "redis".into(),
                    state: crate::cli::OnOff::On,
                }
            })
            .unwrap(),
            Request::SetServiceAutostart {
                service: "redis".into(),
                enabled: true,
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::SetSite {
                    service: "reverb:blog".into(),
                    site: "shop".into(),
                }
            })
            .unwrap(),
            Request::SetServiceSite {
                service: "reverb:blog".into(),
                site: "shop".into(),
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Overrides {
                    service: "mysql".into()
                }
            })
            .unwrap(),
            Request::ServiceOverrides {
                service: "mysql".into()
            }
        );
    }

    #[test]
    fn maps_service_set_and_unset_to_a_single_entry_override_map() {
        use crate::cli::ServiceAction;
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Set {
                    service: "mysql".into(),
                    key: "max_connections".into(),
                    value: "500".into(),
                }
            })
            .unwrap(),
            Request::SetServiceOverrides {
                service: "mysql".into(),
                overrides: std::collections::BTreeMap::from([(
                    "max_connections".to_string(),
                    "500".to_string()
                )]),
            }
        );
        assert_eq!(
            to_request(&Command::Service {
                action: ServiceAction::Unset {
                    service: "mysql".into(),
                    key: "max_connections".into(),
                }
            })
            .unwrap(),
            Request::SetServiceOverrides {
                service: "mysql".into(),
                overrides: std::collections::BTreeMap::from([(
                    "max_connections".to_string(),
                    String::new()
                )]),
            }
        );
    }

    #[test]
    fn service_set_refuses_a_reserved_key_in_either_spelling() {
        use crate::cli::ServiceAction;
        for key in ["bind-address", "bind_address"] {
            match to_request(&Command::Service {
                action: ServiceAction::Set {
                    service: "mysql".into(),
                    key: key.into(),
                    value: "0.0.0.0".into(),
                },
            }) {
                Err(ClientError::Usage(m)) => {
                    assert!(m.contains("managed by Yerd"), "{key}: {m}");
                    assert!(m.contains("loopback"), "{key}: {m}");
                }
                other => panic!("expected Usage error for {key}, got {other:?}"),
            }
        }
    }

    #[test]
    fn service_set_refuses_a_bad_shape_and_a_service_without_overrides() {
        use crate::cli::ServiceAction;
        match to_request(&Command::Service {
            action: ServiceAction::Set {
                service: "mysql".into(),
                key: "1bad".into(),
                value: "500".into(),
            },
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
        match to_request(&Command::Service {
            action: ServiceAction::Set {
                service: "mysql".into(),
                key: "max_connections".into(),
                value: "500 # evil".into(),
            },
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
        match to_request(&Command::Service {
            action: ServiceAction::Set {
                service: "meilisearch".into(),
                key: "max_connections".into(),
                value: "500".into(),
            },
        }) {
            Err(ClientError::Usage(m)) => {
                assert_eq!(m, "meilisearch does not support configuration overrides");
            }
            other => panic!("expected Usage error, got {other:?}"),
        }
        match to_request(&Command::Service {
            action: ServiceAction::Unset {
                service: "reverb:blog".into(),
                key: "max_connections".into(),
            },
        }) {
            Err(ClientError::Usage(m)) => {
                assert_eq!(m, "reverb:blog does not support configuration overrides");
            }
            other => panic!("expected Usage error, got {other:?}"),
        }
    }

    #[test]
    fn maps_every_s3_action() {
        use crate::cli::S3Action;
        let cases = [
            (S3Action::Buckets, Request::ListBuckets),
            (
                S3Action::CreateBucket {
                    name: "assets".into(),
                },
                Request::CreateBucket {
                    name: "assets".into(),
                },
            ),
            (
                S3Action::DropBucket {
                    name: "assets".into(),
                    yes: false,
                },
                Request::DropBucket {
                    name: "assets".into(),
                },
            ),
            (
                S3Action::DropBucket {
                    name: "assets".into(),
                    yes: true,
                },
                Request::DropBucket {
                    name: "assets".into(),
                },
            ),
            (
                S3Action::BucketStats {
                    name: "assets".into(),
                },
                Request::BucketStats {
                    name: "assets".into(),
                },
            ),
            (
                S3Action::Creds { show_secret: false },
                Request::S3Credentials { show_secret: false },
            ),
            (
                S3Action::Creds { show_secret: true },
                Request::S3Credentials { show_secret: true },
            ),
        ];
        for (action, want) in cases {
            assert_eq!(to_request(&Command::S3 { action }).unwrap(), want);
        }
    }

    #[test]
    fn maps_every_db_action() {
        use crate::cli::DbAction;
        assert_eq!(
            to_request(&Command::Db {
                action: DbAction::List {
                    service: "mysql".into()
                }
            })
            .unwrap(),
            Request::ListDatabases {
                service: "mysql".into()
            }
        );
        assert_eq!(
            to_request(&Command::Db {
                action: DbAction::Create {
                    service: "mysql".into(),
                    name: "app".into()
                }
            })
            .unwrap(),
            Request::CreateDatabase {
                service: "mysql".into(),
                name: "app".into()
            }
        );
        for yes in [false, true] {
            assert_eq!(
                to_request(&Command::Db {
                    action: DbAction::Drop {
                        service: "mysql".into(),
                        name: "app".into(),
                        yes
                    }
                })
                .unwrap(),
                Request::DropDatabase {
                    service: "mysql".into(),
                    name: "app".into()
                }
            );
        }
        assert_eq!(
            to_request(&Command::Db {
                action: DbAction::Backup {
                    service: "mysql".into(),
                    name: "app".into(),
                    path: PathBuf::from("dump.sql")
                }
            })
            .unwrap(),
            Request::BackupDatabase {
                service: "mysql".into(),
                name: "app".into(),
                path: PathBuf::from("dump.sql")
            }
        );
        assert_eq!(
            to_request(&Command::Db {
                action: DbAction::Restore {
                    service: "mysql".into(),
                    name: "app".into(),
                    path: PathBuf::from("dump.sql"),
                    yes: true,
                    no_snapshot: false
                }
            })
            .unwrap(),
            Request::RestoreDatabase {
                service: "mysql".into(),
                name: "app".into(),
                path: PathBuf::from("dump.sql"),
                replace: true,
                skip_snapshot: false
            }
        );
        assert_eq!(
            to_request(&Command::Db {
                action: DbAction::Import {
                    service: "mysql".into(),
                    name: "app".into(),
                    path: PathBuf::from("dump.sql.gz")
                }
            })
            .unwrap(),
            Request::ImportDatabase {
                service: "mysql".into(),
                name: "app".into(),
                path: PathBuf::from("dump.sql.gz")
            }
        );
    }

    #[test]
    fn maps_db_restore_no_snapshot_to_skip_snapshot() {
        assert_eq!(
            to_request(&Command::Db {
                action: DbAction::Restore {
                    service: "mysql".into(),
                    name: "app".into(),
                    path: PathBuf::from("dump.sql"),
                    yes: false,
                    no_snapshot: true
                }
            })
            .unwrap(),
            Request::RestoreDatabase {
                service: "mysql".into(),
                name: "app".into(),
                path: PathBuf::from("dump.sql"),
                replace: true,
                skip_snapshot: true
            }
        );
    }

    fn snapshot_cmd(action: crate::cli::DbSnapshotAction) -> Command {
        Command::Db {
            action: DbAction::Snapshot { action },
        }
    }

    #[test]
    fn maps_every_db_snapshot_action() {
        use crate::cli::DbSnapshotAction;
        let cases = [
            (
                DbSnapshotAction::Create {
                    service: "mysql".into(),
                    name: "app".into(),
                    snapshot_name: None,
                },
                Request::CreateDbSnapshot {
                    service: "mysql".into(),
                    name: "app".into(),
                    snapshot_name: None,
                },
            ),
            (
                DbSnapshotAction::Create {
                    service: "postgres".into(),
                    name: "app".into(),
                    snapshot_name: Some("before".into()),
                },
                Request::CreateDbSnapshot {
                    service: "postgres".into(),
                    name: "app".into(),
                    snapshot_name: Some("before".into()),
                },
            ),
            (
                DbSnapshotAction::List {
                    service: "mysql".into(),
                    name: "app".into(),
                },
                Request::ListDbSnapshots {
                    service: "mysql".into(),
                    name: "app".into(),
                },
            ),
            (
                DbSnapshotAction::Restore {
                    service: "mysql".into(),
                    name: "app".into(),
                    id: "20261209T143005000Z".into(),
                    yes: false,
                    no_snapshot: false,
                },
                Request::RestoreDbSnapshot {
                    service: "mysql".into(),
                    name: "app".into(),
                    id: "20261209T143005000Z".into(),
                    skip_snapshot: false,
                },
            ),
            (
                DbSnapshotAction::Restore {
                    service: "mysql".into(),
                    name: "app".into(),
                    id: "20261209T143005000Z".into(),
                    yes: true,
                    no_snapshot: true,
                },
                Request::RestoreDbSnapshot {
                    service: "mysql".into(),
                    name: "app".into(),
                    id: "20261209T143005000Z".into(),
                    skip_snapshot: true,
                },
            ),
            (
                DbSnapshotAction::Delete {
                    service: "mysql".into(),
                    name: "app".into(),
                    id: "20261209T143005000Z".into(),
                    yes: false,
                },
                Request::DeleteDbSnapshot {
                    service: "mysql".into(),
                    name: "app".into(),
                    id: "20261209T143005000Z".into(),
                },
            ),
            (
                DbSnapshotAction::Delete {
                    service: "mysql".into(),
                    name: "app".into(),
                    id: "20261209T143005000Z".into(),
                    yes: true,
                },
                Request::DeleteDbSnapshot {
                    service: "mysql".into(),
                    name: "app".into(),
                    id: "20261209T143005000Z".into(),
                },
            ),
            (
                DbSnapshotAction::Keep { count: 5 },
                Request::SetDbSnapshotKeep { keep: 5 },
            ),
        ];
        for (action, want) in cases {
            assert_eq!(to_request(&snapshot_cmd(action)).unwrap(), want);
        }
    }

    #[test]
    fn confirmation_only_for_destructive_commands_without_yes() {
        use crate::cli::DbSnapshotAction;
        let restore = |yes, no_snapshot| Command::Db {
            action: DbAction::Restore {
                service: "mysql".into(),
                name: "app".into(),
                path: PathBuf::from("dump.sql"),
                yes,
                no_snapshot,
            },
        };
        let snap_restore = |yes, no_snapshot| {
            snapshot_cmd(DbSnapshotAction::Restore {
                service: "mysql".into(),
                name: "blog".into(),
                id: "20261209T143005000Z".into(),
                yes,
                no_snapshot,
            })
        };
        let drop = |yes| Command::Db {
            action: DbAction::Drop {
                service: "mysql".into(),
                name: "app".into(),
                yes,
            },
        };
        let snap_delete = |yes| {
            snapshot_cmd(DbSnapshotAction::Delete {
                service: "mysql".into(),
                name: "blog".into(),
                id: "20261209T143005000Z".into(),
                yes,
            })
        };
        let import = Command::Db {
            action: DbAction::Import {
                service: "mysql".into(),
                name: "app".into(),
                path: PathBuf::from("dump.sql"),
            },
        };
        let create = Command::Db {
            action: DbAction::Create {
                service: "mysql".into(),
                name: "app".into(),
            },
        };
        let cases = [
            (
                restore(false, false),
                Some(Confirmation::Restore {
                    db: "app",
                    snapshot: true,
                }),
            ),
            (
                restore(false, true),
                Some(Confirmation::Restore {
                    db: "app",
                    snapshot: false,
                }),
            ),
            (restore(true, false), None),
            (
                snap_restore(false, false),
                Some(Confirmation::Restore {
                    db: "blog",
                    snapshot: true,
                }),
            ),
            (
                snap_restore(false, true),
                Some(Confirmation::Restore {
                    db: "blog",
                    snapshot: false,
                }),
            ),
            (snap_restore(true, true), None),
            (drop(false), Some(Confirmation::Drop { db: "app" })),
            (drop(true), None),
            (
                snap_delete(false),
                Some(Confirmation::DeleteSnapshot {
                    db: "blog",
                    id: "20261209T143005000Z",
                }),
            ),
            (snap_delete(true), None),
            (import, None),
            (create, None),
            (Command::Ping, None),
        ];
        for (command, want) in &cases {
            assert_eq!(confirmation(command), *want, "{command:?}");
        }
    }

    #[test]
    fn confirmation_for_s3_drop_bucket_only_without_yes() {
        use crate::cli::S3Action;
        let drop_bucket = |yes| Command::S3 {
            action: S3Action::DropBucket {
                name: "media".into(),
                yes,
            },
        };
        let create_bucket = Command::S3 {
            action: S3Action::CreateBucket {
                name: "media".into(),
            },
        };
        assert_eq!(
            confirmation(&drop_bucket(false)),
            Some(Confirmation::DropBucket { bucket: "media" })
        );
        assert_eq!(confirmation(&drop_bucket(true)), None);
        assert_eq!(confirmation(&create_bucket), None);
    }

    #[test]
    fn confirmation_prompts_name_the_target() {
        let restore = Confirmation::Restore {
            db: "app",
            snapshot: true,
        };
        let restore_no_snapshot = Confirmation::Restore {
            db: "app",
            snapshot: false,
        };
        let drop = Confirmation::Drop { db: "app" };
        let delete = Confirmation::DeleteSnapshot {
            db: "blog",
            id: "20261209T143005000Z",
        };
        assert_eq!(
            restore.prompt(),
            "Replace database \"app\"? If it exists, its current state is saved as a snapshot first, then it is dropped and recreated before the restore. Type 'yes' to confirm:"
        );
        assert_eq!(
            restore_no_snapshot.prompt(),
            "Replace database \"app\"? It is dropped and recreated before the restore, and no snapshot of its current state is taken. Type 'yes' to confirm:"
        );
        for c in [restore, restore_no_snapshot] {
            assert_eq!(
                c.refusal(),
                "refusing to replace a database without confirmation; re-run with --yes to proceed non-interactively"
            );
        }
        assert!(drop.prompt().contains("\"app\""));
        assert!(drop.refusal().contains("--yes"));
        assert!(delete.prompt().contains("\"blog\""));
        assert!(delete.prompt().contains("\"20261209T143005000Z\""));
        assert!(delete.refusal().contains("--yes"));
        assert_ne!(drop.refusal(), restore.refusal());
        assert_ne!(delete.refusal(), drop.refusal());
        let drop_bucket = Confirmation::DropBucket { bucket: "media" };
        assert_eq!(
            drop_bucket.prompt(),
            "Delete bucket \"media\" and every object in it? This can't be undone. Type 'yes' to confirm:"
        );
        assert_eq!(
            drop_bucket.refusal(),
            "refusing to delete a bucket without confirmation; re-run with --yes to proceed non-interactively"
        );
    }

    #[test]
    fn db_job_noun_marks_only_the_job_commands() {
        use crate::cli::DbSnapshotAction;
        let create = snapshot_cmd(DbSnapshotAction::Create {
            service: "mysql".into(),
            name: "app".into(),
            snapshot_name: None,
        });
        let restore = snapshot_cmd(DbSnapshotAction::Restore {
            service: "mysql".into(),
            name: "app".into(),
            id: "20261209T143005000Z".into(),
            yes: true,
            no_snapshot: false,
        });
        let import = Command::Db {
            action: DbAction::Import {
                service: "mysql".into(),
                name: "app".into(),
                path: PathBuf::from("dump.sql"),
            },
        };
        assert!(db_job_noun(&create).is_some());
        assert!(db_job_noun(&restore).is_some());
        assert!(db_job_noun(&import).is_some());
        for sync in [
            snapshot_cmd(DbSnapshotAction::List {
                service: "mysql".into(),
                name: "app".into(),
            }),
            snapshot_cmd(DbSnapshotAction::Keep { count: 3 }),
            Command::Db {
                action: DbAction::Restore {
                    service: "mysql".into(),
                    name: "app".into(),
                    path: PathBuf::from("dump.sql"),
                    yes: false,
                    no_snapshot: false,
                },
            },
        ] {
            assert_eq!(db_job_noun(&sync), None);
        }
    }

    #[test]
    fn renders_db_snapshots() {
        let empty = render(
            &Response::DbSnapshots {
                snapshots: vec![],
                keep: 10,
            },
            false,
        );
        assert_eq!(empty.stdout, "no snapshots");

        let listed = render(
            &Response::DbSnapshots {
                snapshots: vec![
                    yerd_ipc::DbSnapshotSummary {
                        id: "20261209T143005000Z-seed".into(),
                        name: Some("seed".into()),
                        created_at: 1_796_826_605,
                        size_bytes: 2048,
                    },
                    yerd_ipc::DbSnapshotSummary {
                        id: "20261209T143004000Z".into(),
                        name: None,
                        created_at: 1_796_826_604,
                        size_bytes: 512,
                    },
                ],
                keep: 7,
            },
            false,
        );
        assert_eq!(listed.code, 0);
        let lines: Vec<&str> = listed.stdout.lines().collect();
        assert_eq!(
            lines,
            [
                "ID\tNAME\tCREATED\tSIZE",
                "20261209T143005000Z-seed\tseed\t2026-12-09 14:30:05\t2 KiB",
                "20261209T143004000Z\t-\t2026-12-09 14:30:04\t512 B",
                "",
                "keeping the 7 newest unnamed snapshot(s) per database; named snapshots are never pruned",
            ]
        );
    }

    #[test]
    fn maps_every_mail_action() {
        use crate::cli::MailAction;
        assert_eq!(
            to_request(&Command::Mail {
                action: MailAction::List
            })
            .unwrap(),
            Request::ListMails
        );
        assert_eq!(
            to_request(&Command::Mail {
                action: MailAction::Show { id: "abc".into() }
            })
            .unwrap(),
            Request::GetMail { id: "abc".into() }
        );
        assert_eq!(
            to_request(&Command::Mail {
                action: MailAction::Clear
            })
            .unwrap(),
            Request::ClearMails
        );
    }

    #[test]
    fn install_php_rejects_bad_version() {
        match to_request(&Command::Install {
            target: crate::cli::InstallTarget::Php {
                version: "not-a-version".into(),
                legacy: false,
            },
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
        match to_request(&Command::Restart {
            target: crate::cli::RestartTarget::Php {
                version: Some("xx".into()),
            },
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
        match to_request(&Command::Uninstall {
            target: Some(crate::cli::UninstallTarget::Php {
                version: "xx".into(),
            }),
            yes: false,
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
        match to_request(&Command::Update {
            target: Some(crate::cli::UpdateTarget::Php {
                version: Some("xx".into()),
            }),
            yes: false,
            edge: false,
            stable: false,
            force: false,
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
    }

    #[test]
    fn unset_unknown_php_setting_is_usage_error() {
        match to_request(&Command::Unset {
            target: crate::cli::UnsetTarget::Php {
                setting: "not_a_setting".into(),
                only: None,
            },
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
    }

    #[test]
    fn set_php_ffi_enable_maps_and_rejects_preload() {
        assert_eq!(
            to_request(&Command::Set {
                target: crate::cli::SetTarget::Php {
                    setting: "ffi.enable".into(),
                    value: "on".into(),
                    only: Some("8.4".into())
                }
            })
            .unwrap(),
            Request::SetPhpVersionSettings {
                version: PhpVersion::new(8, 4),
                settings: std::collections::BTreeMap::from([(
                    "ffi.enable".to_string(),
                    "on".to_string()
                )])
            }
        );
        match to_request(&Command::Set {
            target: crate::cli::SetTarget::Php {
                setting: "ffi.enable".into(),
                value: "preload".into(),
                only: None,
            },
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
    }

    #[test]
    fn root_rejects_bad_name() {
        match to_request(&Command::Root {
            name: "bad name".into(),
            path: None,
            auto: true,
        }) {
            Err(ClientError::Usage(_)) => {}
            other => panic!("expected Usage error, got {other:?}"),
        }
    }

    #[test]
    fn update_php_with_self_update_flags_each_error() {
        for (yes, edge, stable, force) in [
            (true, false, false, false),
            (false, true, false, false),
            (false, false, true, false),
            (false, false, false, true),
        ] {
            assert!(
                matches!(
                    to_request(&Command::Update {
                        target: Some(crate::cli::UpdateTarget::Php { version: None }),
                        yes,
                        edge,
                        stable,
                        force,
                    }),
                    Err(ClientError::Usage(_))
                ),
                "flags y={yes} e={edge} s={stable} f={force} should be a usage error"
            );
        }
    }

    #[test]
    fn bare_update_stable_flag_overrides_channel() {
        assert_eq!(
            to_request(&Command::Update {
                target: None,
                yes: false,
                edge: false,
                stable: true,
                force: false,
            })
            .unwrap(),
            Request::CheckUpdate {
                channel: Some(Channel::Stable)
            }
        );
    }

    #[test]
    fn local_only_commands_are_usage_errors() {
        for cmd in [
            Command::Uninstall {
                target: None,
                yes: false,
            },
            Command::Elevate { target: None },
            Command::Unelevate { target: None },
            Command::Elevate {
                target: Some(crate::cli::ElevateTarget::Trust),
            },
            Command::Unelevate {
                target: Some(crate::cli::UnelevateTarget::Resolver),
            },
            Command::Path {
                action: crate::cli::PathAction::Install,
            },
            Command::Tld {
                action: crate::cli::TldAction::Set {
                    name: "yerd".to_owned(),
                },
            },
            Command::Tld {
                action: crate::cli::TldAction::Reset,
            },
            Command::Daemon {
                action: crate::cli::DaemonAction::Install,
            },
            Command::Coverage { args: vec![] },
            Command::Exec {
                site: None,
                tool: crate::cli::ExecTool::Php,
                args: vec![],
            },
            Command::Which {
                tool: crate::cli::WhichTool::Php,
                site: None,
            },
            Command::Tinker {
                site: None,
                execute: "1".into(),
            },
            Command::Edit { site: None },
            Command::Term {
                site: Some("blog".into()),
            },
            Command::Mcp,
            Command::Init { export: false },
            Command::Migrate {
                tool: crate::cli::MigrateTool::Lerd,
                yes: false,
            },
            Command::Migrate {
                tool: crate::cli::MigrateTool::Valet,
                yes: false,
            },
            Command::Link {
                name_or_path: None,
                path: None,
            },
        ] {
            match to_request(&cmd) {
                Err(ClientError::Usage(_)) => {}
                other => panic!("expected Usage error for {cmd:?}, got {other:?}"),
            }
        }
    }

    #[test]
    fn channel_from_flags_table() {
        assert_eq!(channel_from_flags(true, false), Some(Channel::Edge));
        assert_eq!(channel_from_flags(false, true), Some(Channel::Stable));
        assert_eq!(channel_from_flags(false, false), None);
        assert_eq!(channel_from_flags(true, true), Some(Channel::Edge));
    }

    fn service_status(installed: Vec<String>) -> ServiceStatus {
        ServiceStatus {
            service: "redis".into(),
            display_name: "Redis".into(),
            installed_versions: installed,
            selected_version: None,
            state: ServiceRunState::Running,
            pid: Some(42),
            listen: Some("127.0.0.1:6379".into()),
            port: 6379,
            enabled: true,
            supports_databases: false,
            type_id: String::new(),
            site: None,
            error: None,
            supports_overrides: false,
            update_available: None,
            stale_entry: false,
            secondary_port: None,
        }
    }

    #[test]
    fn renders_services_table_and_states() {
        let empty = render(&Response::Services { services: vec![] }, false);
        assert_eq!(empty.stdout, "no services");
        assert_eq!(empty.code, 0);

        let installed = render(
            &Response::Services {
                services: vec![service_status(vec!["7".into(), "8".into()])],
            },
            false,
        );
        assert!(installed.stdout.contains("SERVICE\tSTATE\tPORT"));
        assert!(installed.stdout.contains("redis\trunning\t6379"));
        assert!(installed.stdout.contains("\t8\t"), "{}", installed.stdout);
        assert!(installed.stdout.contains("7,8"));
        assert!(installed.stdout.contains("\tINSTALLED\tUPDATE"));
        assert!(installed.stdout.ends_with("7,8\t-"), "{}", installed.stdout);

        let mut clickhouse = service_status(vec!["26.8.78.4".into()]);
        clickhouse.service = "clickhouse".into();
        clickhouse.port = 8123;
        clickhouse.secondary_port = Some(9000);
        let both_ports = render(
            &Response::Services {
                services: vec![clickhouse],
            },
            false,
        );
        assert!(
            both_ports
                .stdout
                .contains("clickhouse\trunning\t8123/9000\t"),
            "{}",
            both_ports.stdout
        );

        let mut outdated = service_status(vec!["9.1.0".into()]);
        outdated.update_available = Some("9.1.1".into());
        let updatable = render(
            &Response::Services {
                services: vec![outdated],
            },
            false,
        );
        assert!(
            updatable.stdout.ends_with("\t9.1.0\t9.1.1"),
            "{}",
            updatable.stdout
        );

        let not_installed = render(
            &Response::Services {
                services: vec![service_status(vec![])],
            },
            false,
        );
        assert!(not_installed.stdout.contains("redis\tnot installed\t-\t-"));

        let mut stopped = service_status(vec!["8".into()]);
        stopped.state = ServiceRunState::Stopped;
        stopped.selected_version = Some("8".into());
        assert!(render(
            &Response::Services {
                services: vec![stopped]
            },
            false
        )
        .stdout
        .contains("redis\tstopped"));

        let mut failed = service_status(vec!["8".into()]);
        failed.state = ServiceRunState::Failed;
        assert!(render(
            &Response::Services {
                services: vec![failed]
            },
            false
        )
        .stdout
        .contains("redis\tfailed"));
    }

    #[test]
    fn change_version_note_per_engine() {
        let cases: &[(&str, Option<&str>, &str, Option<&str>)] = &[
            (
                "mongodb",
                Some("8.0.38"),
                "8.2.1",
                Some(
                    "note: MongoDB 8.2 uses its own data directory (empty unless you've run 8.2 \
                     before); your 8.0 data stays in data-8.0 and comes back if you switch back \
                     to 8.0.",
                ),
            ),
            (
                "mongodb",
                Some("8.2.1"),
                "7.0.48",
                Some(
                    "note: MongoDB 7.0 uses its own data directory (empty unless you've run 7.0 \
                     before); your 8.2 data stays in data-8.2 and comes back if you switch back \
                     to 8.2.",
                ),
            ),
            ("mongodb", Some("8.0.38"), "8.0.40", None),
            ("mongodb", None, "8.2.1", None),
            ("mongodb", Some("not a version!"), "8.2.1", None),
            ("postgres", Some("17.6"), "18.4", None),
            ("redis", Some("7.4.0"), "8.0.0", None),
        ];
        for (service, previous, target, want) in cases {
            assert_eq!(
                change_version_note(service, *previous, target).as_deref(),
                *want,
                "{service} {previous:?} -> {target}"
            );
        }
        assert!(change_version_note("meilisearch", None, "1.11.0")
            .unwrap()
            .contains("Meilisearch indexes do not transfer"));
    }

    #[test]
    fn change_version_needs_previous_only_for_release_line_engines() {
        for (service, want) in [
            ("mongodb", true),
            ("postgres", false),
            ("meilisearch", false),
            ("nope", false),
        ] {
            assert_eq!(change_version_needs_previous(service), want, "{service}");
        }
    }

    #[test]
    fn current_service_version_prefers_selected_then_newest_installed() {
        let status = |installed: &[&str], selected: Option<&str>| {
            let mut s = service_status(installed.iter().map(|v| (*v).to_owned()).collect());
            s.service = "mongodb".into();
            s.selected_version = selected.map(str::to_owned);
            s
        };
        let cases: &[(Response, &str, Option<&str>)] = &[
            (
                Response::Services {
                    services: vec![status(&["8.0.38", "8.2.1"], Some("8.0.38"))],
                },
                "mongodb",
                Some("8.0.38"),
            ),
            (
                Response::Services {
                    services: vec![status(&["8.0.38", "8.10.1", "8.2.1"], None)],
                },
                "mongodb",
                Some("8.10.1"),
            ),
            (
                Response::Services {
                    services: vec![status(&[], None)],
                },
                "mongodb",
                None,
            ),
            (
                Response::Services {
                    services: vec![status(&["8.0.38"], None)],
                },
                "redis",
                None,
            ),
            (Response::Ok, "mongodb", None),
        ];
        for (resp, service, want) in cases {
            assert_eq!(
                current_service_version(resp, service).as_deref(),
                *want,
                "{service} {resp:?}"
            );
        }
    }

    #[test]
    fn renders_available_services() {
        let empty = render(&Response::AvailableServices { services: vec![] }, false);
        assert_eq!(empty.stdout, "no services available");

        let listed = render(
            &Response::AvailableServices {
                services: vec![
                    ServiceAvailability {
                        service: "redis".into(),
                        available: vec!["7".into(), "8".into()],
                        installed: vec!["8".into()],
                        latest: vec![],
                    },
                    ServiceAvailability {
                        service: "mysql".into(),
                        available: vec![],
                        installed: vec![],
                        latest: vec![],
                    },
                ],
            },
            false,
        );
        assert!(listed.stdout.contains("SERVICE\tAVAILABLE\tINSTALLED"));
        assert!(listed.stdout.contains("redis\t7,8\t8"));
        assert!(listed.stdout.contains("mysql\t-\t-"));
    }

    #[test]
    fn renders_service_logs() {
        let empty = render(&Response::ServiceLogs { lines: vec![] }, false);
        assert_eq!(empty.stdout, "no log output");

        let lines = render(
            &Response::ServiceLogs {
                lines: vec!["line one".into(), "line two".into()],
            },
            false,
        );
        assert_eq!(lines.stdout, "line one\nline two");
        assert_eq!(lines.code, 0);
    }

    #[test]
    fn renders_php_logs() {
        let empty = render(&Response::PhpLogs { lines: vec![] }, false);
        assert_eq!(empty.stdout, "no log output");

        let lines = render(
            &Response::PhpLogs {
                lines: vec!["NOTICE: ready".into(), "PHP Fatal error: boom".into()],
            },
            false,
        );
        assert_eq!(lines.stdout, "NOTICE: ready\nPHP Fatal error: boom");
        assert_eq!(lines.code, 0);
    }

    #[test]
    fn php_logs_maps_to_the_request_and_rejects_a_bad_version() {
        assert_eq!(
            to_request(&Command::Php {
                action: crate::cli::PhpAction::Logs {
                    version: "8.3".into(),
                    lines: 50,
                },
            })
            .unwrap(),
            Request::PhpLogs {
                version: PhpVersion::new(8, 3),
                lines: 50,
            }
        );
        assert!(matches!(
            to_request(&Command::Php {
                action: crate::cli::PhpAction::Logs {
                    version: "eight".into(),
                    lines: 50,
                },
            }),
            Err(ClientError::Usage(_))
        ));
    }

    #[test]
    fn renders_service_overrides() {
        let empty = render(
            &Response::ServiceOverrides {
                overrides: std::collections::BTreeMap::new(),
            },
            false,
        );
        assert_eq!(empty.stdout, "no overrides");

        let listed = render(
            &Response::ServiceOverrides {
                overrides: std::collections::BTreeMap::from([
                    ("max_connections".to_string(), "500".to_string()),
                    ("sql_mode".to_string(), "STRICT_ALL_TABLES".to_string()),
                ]),
            },
            false,
        );
        assert_eq!(
            listed.stdout,
            "max_connections = 500\nsql_mode = STRICT_ALL_TABLES"
        );
        assert_eq!(listed.code, 0);
    }

    #[test]
    fn renders_databases() {
        let empty = render(&Response::Databases { databases: vec![] }, false);
        assert_eq!(empty.stdout, "no databases");

        let listed = render(
            &Response::Databases {
                databases: vec![
                    yerd_ipc::DatabaseSummary { name: "app".into() },
                    yerd_ipc::DatabaseSummary {
                        name: "blog".into(),
                    },
                ],
            },
            false,
        );
        assert_eq!(listed.stdout, "app\nblog");
    }

    #[test]
    fn renders_s3_responses() {
        let cases = [
            (Response::Buckets { buckets: vec![] }, "no buckets"),
            (
                Response::Buckets {
                    buckets: vec![
                        yerd_ipc::BucketSummary {
                            name: "assets".into(),
                        },
                        yerd_ipc::BucketSummary {
                            name: "media".into(),
                        },
                    ],
                },
                "assets\nmedia",
            ),
            (
                Response::BucketStats {
                    objects: 3,
                    bytes: 2048,
                },
                "3 objects, 2 KiB (2048 bytes)",
            ),
            (
                Response::BucketDropped { objects_removed: 5 },
                "deleted bucket - 5 objects removed",
            ),
            (
                Response::S3Credentials {
                    endpoint: "http://127.0.0.1:7070".into(),
                    access_key: "yerd_abc".into(),
                    secret_key: None,
                },
                "endpoint: http://127.0.0.1:7070\naccess key: yerd_abc\nsecret key: (hidden - pass --show-secret)",
            ),
            (
                Response::S3Credentials {
                    endpoint: "http://127.0.0.1:7070".into(),
                    access_key: "yerd_abc".into(),
                    secret_key: Some("s3cr3t".into()),
                },
                "endpoint: http://127.0.0.1:7070\naccess key: yerd_abc\nsecret key: s3cr3t",
            ),
        ];
        for (resp, want) in cases {
            let r = render(&resp, false);
            assert_eq!(r.stdout, want, "{resp:?}");
            assert_eq!(r.code, 0);
        }
    }

    #[test]
    fn renders_s3_credentials_as_json_without_hidden_secret() {
        let r = render(
            &Response::S3Credentials {
                endpoint: "http://127.0.0.1:7070".into(),
                access_key: "yerd_abc".into(),
                secret_key: None,
            },
            true,
        );
        assert!(
            r.stdout.contains("\"access_key\": \"yerd_abc\""),
            "{}",
            r.stdout
        );
        assert!(!r.stdout.contains("secret_key"), "{}", r.stdout);
    }

    #[test]
    fn renders_mail_list() {
        let empty = render(&Response::Mails { mails: vec![] }, false);
        assert_eq!(empty.stdout, "no captured emails");

        let listed = render(
            &Response::Mails {
                mails: vec![
                    yerd_ipc::MailSummary {
                        id: "id1".into(),
                        from: "a@example.com".into(),
                        to: vec!["b@example.com".into()],
                        subject: "hello\tthere\nworld".into(),
                        date_epoch: 0,
                        read: false,
                        site: None,
                    },
                    yerd_ipc::MailSummary {
                        id: "id2".into(),
                        from: "c@example.com".into(),
                        to: vec![],
                        subject: String::new(),
                        date_epoch: 0,
                        read: false,
                        site: None,
                    },
                ],
            },
            false,
        );
        assert!(listed.stdout.contains("ID\tFROM\tSUBJECT"));
        assert!(listed
            .stdout
            .contains("id1\ta@example.com\thello there world"));
        assert!(listed.stdout.contains("id2\tc@example.com\t(no subject)"));
    }

    #[test]
    fn renders_mail_detail_body_variants() {
        let base = yerd_ipc::MailDetail {
            id: "id1".into(),
            from: "a@example.com".into(),
            to: vec!["b@example.com".into(), "c@example.com".into()],
            subject: "Hi".into(),
            date_epoch: 0,
            headers: vec![],
            html_body: None,
            text_body: Some("plain body".into()),
            attachments: vec![],
        };
        let text = render(
            &Response::Mail {
                mail: Box::new(base.clone()),
            },
            false,
        );
        assert!(text.stdout.contains("From:    a@example.com"));
        assert!(text
            .stdout
            .contains("To:      b@example.com, c@example.com"));
        assert!(text.stdout.contains("Subject: Hi"));
        assert!(text.stdout.contains("plain body"));

        let mut html_only = base.clone();
        html_only.text_body = None;
        html_only.html_body = Some("<p>hi</p>".into());
        assert!(render(
            &Response::Mail {
                mail: Box::new(html_only)
            },
            false
        )
        .stdout
        .contains("HTML-only message"));

        let mut empty = base;
        empty.text_body = None;
        empty.html_body = None;
        assert!(render(
            &Response::Mail {
                mail: Box::new(empty)
            },
            false
        )
        .stdout
        .contains("(empty message)"));
    }

    #[test]
    fn migrate_parses_every_bulk_tool() {
        use clap::Parser as _;
        for (arg, tool) in [
            ("herd", crate::cli::MigrateTool::Herd),
            ("valet", crate::cli::MigrateTool::Valet),
            ("lerd", crate::cli::MigrateTool::Lerd),
            ("flock", crate::cli::MigrateTool::Flock),
        ] {
            let cli = crate::cli::Cli::try_parse_from(["yerd", "migrate", arg]).unwrap();
            assert!(
                matches!(cli.command, Command::Migrate { tool: t, yes: false } if t == tool),
                "{arg}"
            );
        }
    }

    fn node_request(args: &[&str]) -> Result<Request, ClientError> {
        use clap::Parser as _;
        let cli = crate::cli::Cli::try_parse_from(args).unwrap();
        to_request(&cli.command)
    }

    #[test]
    fn node_commands_map_to_requests() {
        for (args, expected) in [
            (
                &["yerd", "node", "unset", "--site", "blog"][..],
                Request::ClearNodeVersion {
                    site: "blog".into(),
                },
            ),
            (
                &["yerd", "node", "uninstall", "v22.12.0"][..],
                Request::UninstallNode {
                    version: "v22.12.0".into(),
                },
            ),
            (
                &["yerd", "node", "use", "lts/iron", "--site", "blog"][..],
                Request::SetNodeVersion {
                    version: "lts/iron".into(),
                    site: Some("blog".into()),
                },
            ),
            (
                &["yerd", "node", "use", "lts/*"][..],
                Request::SetNodeVersion {
                    version: "lts/*".into(),
                    site: None,
                },
            ),
            (
                &["yerd", "node", "use", "node"][..],
                Request::SetNodeVersion {
                    version: "node".into(),
                    site: None,
                },
            ),
            (
                &["yerd", "install", "tool", "node", "lts/iron"][..],
                Request::InstallNode {
                    version: "lts/iron".into(),
                },
            ),
        ] {
            assert_eq!(node_request(args).unwrap(), expected, "{args:?}");
        }
        for args in [
            &["yerd", "node", "unset", "--site", "bad name"][..],
            &["yerd", "node", "uninstall", "22"][..],
            &["yerd", "node", "uninstall", "lts/iron"][..],
            &["yerd", "node", "use", "latest"][..],
            &["yerd", "install", "tool", "node", "lts/"][..],
            &["yerd", "install", "tool", "bun", "1"][..],
        ] {
            assert!(
                matches!(node_request(args), Err(ClientError::Usage(_))),
                "{args:?}"
            );
        }
    }

    #[test]
    fn installs_stream_as_jobs() {
        for (req, expected) in [
            (
                Request::InstallTool {
                    tool: "node".into(),
                },
                Request::InstallToolStreamed {
                    tool: "node".into(),
                },
            ),
            (
                Request::InstallNode {
                    version: "lts/iron".into(),
                },
                Request::InstallNodeStreamed {
                    version: "lts/iron".into(),
                    update: false,
                },
            ),
            (Request::ListNode, Request::ListNode),
        ] {
            assert_eq!(streamed_install(req), expected);
        }
    }

    #[test]
    fn node_versions_render_remaining_releases() {
        let release = |version: &str, default| yerd_ipc::NodeRelease {
            version: version.into(),
            lts: true,
            codename: None,
            default,
            uninstall_blocked: false,
            clears_preferences: vec![],
            update: None,
        };
        let text = render(
            &Response::NodeVersions {
                installed: vec![release("24.1.0", false), release("22.12.0", true)],
            },
            false,
        );
        assert_eq!(text.code, 0);
        assert_eq!(
            text.stdout,
            "installed Node releases:\n24.1.0\n22.12.0 (default)"
        );
        assert_eq!(
            render(&Response::NodeVersions { installed: vec![] }, false).stdout,
            "no Node releases installed"
        );
    }

    fn xdebug_request_from(args: &[&str]) -> Result<Request, ClientError> {
        use clap::Parser as _;
        let cli = crate::cli::Cli::try_parse_from(args).unwrap();
        to_request(&cli.command)
    }

    #[test]
    fn xdebug_commands_map_to_requests() {
        use yerd_core::{XdebugMode, XdebugStart};
        let cases = [
            (
                &["yerd", "xdebug", "on"][..],
                Request::SetXdebug {
                    version: None,
                    enabled: Some(true),
                    modes: None,
                    start: None,
                },
            ),
            (
                &[
                    "yerd",
                    "xdebug",
                    "on",
                    "8.4",
                    "--mode",
                    "debug,profile",
                    "--trigger",
                ][..],
                Request::SetXdebug {
                    version: Some(PhpVersion::new(8, 4)),
                    enabled: Some(true),
                    modes: Some(vec![XdebugMode::Debug, XdebugMode::Profile]),
                    start: Some(XdebugStart::Trigger),
                },
            ),
            (
                &["yerd", "xdebug", "on", "--always"][..],
                Request::SetXdebug {
                    version: None,
                    enabled: Some(true),
                    modes: None,
                    start: Some(XdebugStart::Always),
                },
            ),
            (
                &["yerd", "xdebug", "off"][..],
                Request::SetXdebug {
                    version: None,
                    enabled: Some(false),
                    modes: None,
                    start: None,
                },
            ),
            (
                &["yerd", "xdebug", "off", "8.3"][..],
                Request::SetXdebug {
                    version: Some(PhpVersion::new(8, 3)),
                    enabled: Some(false),
                    modes: None,
                    start: None,
                },
            ),
            (&["yerd", "xdebug", "status"][..], Request::ListPhp),
        ];
        for (args, expected) in cases {
            assert_eq!(xdebug_request_from(args).unwrap(), expected, "{args:?}");
        }
    }

    #[test]
    fn xdebug_bad_arguments_are_usage_errors() {
        for args in [
            &["yerd", "xdebug", "on", "--mode", "off"][..],
            &["yerd", "xdebug", "on", "--mode", "debug,bogus"][..],
            &["yerd", "xdebug", "on", "nope"][..],
            &["yerd", "xdebug", "off", "8"][..],
        ] {
            assert!(
                matches!(xdebug_request_from(args), Err(ClientError::Usage(_))),
                "{args:?}"
            );
        }
    }

    #[test]
    fn xdebug_trigger_and_always_conflict() {
        use clap::Parser as _;
        let err =
            crate::cli::Cli::try_parse_from(["yerd", "xdebug", "on", "--trigger", "--always"])
                .unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
    }

    fn xdebug_versions_reply() -> Response {
        let v82 = PhpVersion::new(8, 2);
        let v84 = PhpVersion::new(8, 4);
        Response::PhpVersions {
            installed: vec![PhpVersion::new(7, 4), v82, v84],
            default: v84,
            updates: Box::default(),
            settings: std::collections::BTreeMap::new(),
            version_settings: Box::default(),
            directives: Box::default(),
            ffi_versions: Box::default(),
            libvips_found: None,
            xdebug: Box::new(std::collections::BTreeMap::from([(
                v84,
                yerd_core::XdebugSettings {
                    enabled: true,
                    modes: vec![yerd_core::XdebugMode::Debug, yerd_core::XdebugMode::Profile],
                    start: yerd_core::XdebugStart::Trigger,
                },
            )])),
            xdebug_versions: Box::new(vec![v82, v84]),
            pool: Box::default(),
        }
    }

    #[test]
    fn xdebug_status_renders_on_off_and_unavailable_rows() {
        let r = render_xdebug_status(&xdebug_versions_reply(), false);
        assert_eq!(r.code, 0);
        assert_eq!(
            r.stdout,
            "PHP 7.4            not available\n\
             PHP 8.2            off\n\
             PHP 8.4 (default)  on   modes: debug,profile  start: trigger\n\
             \n\
             Your IDE should listen on port 9003 by default (match any `xdebug.client_port` override)."
        );
    }

    #[test]
    fn xdebug_status_flags_an_enabled_version_that_is_not_available() {
        let mut reply = xdebug_versions_reply();
        if let Response::PhpVersions { xdebug, .. } = &mut reply {
            xdebug.insert(
                PhpVersion::new(7, 4),
                yerd_core::XdebugSettings {
                    enabled: true,
                    ..yerd_core::XdebugSettings::default()
                },
            );
        }
        let r = render_xdebug_status(&reply, false);
        assert!(
            r.stdout
                .contains("PHP 7.4            on (not available on this platform, not loaded)\n"),
            "{}",
            r.stdout
        );
        assert!(
            r.stdout.contains("PHP 8.2            off\n"),
            "{}",
            r.stdout
        );
    }

    #[test]
    fn xdebug_status_json_and_errors_pass_through_render() {
        let reply = xdebug_versions_reply();
        assert_eq!(render_xdebug_status(&reply, true), render(&reply, true));
        let err = Response::Error {
            code: yerd_ipc::ErrorCode::XdebugUnavailable,
            message: "nope".into(),
        };
        let r = render_xdebug_status(&err, false);
        assert_eq!(r, render(&err, false));
        assert_eq!(r.code, 1);
    }

    #[test]
    fn xdebug_status_with_nothing_installed_points_at_install() {
        let reply = Response::PhpVersions {
            installed: vec![],
            default: PhpVersion::new(8, 4),
            updates: Box::default(),
            settings: std::collections::BTreeMap::new(),
            version_settings: Box::default(),
            directives: Box::default(),
            ffi_versions: Box::default(),
            libvips_found: None,
            xdebug: Box::default(),
            xdebug_versions: Box::default(),
            pool: Box::default(),
        };
        assert!(render_xdebug_status(&reply, false)
            .stdout
            .contains("yerd install php 8.4"));
    }
}
