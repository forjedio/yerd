//! Yerd CLI - a thin `yerd-ipc` client of the `yerdd` daemon.
//!
//! Binary-only crates don't expose a Rust API to integration tests under
//! `tests/`. This lib publishes the CLI's modules so `tests/cli_e2e.rs` can
//! drive the pure mapping (`map`) and the transport (`transport`) against a
//! daemon booted on a tempdir. All behaviour lives in the modules; `main.rs`
//! is a thin wrapper around [`run`].

#![forbid(unsafe_code)]

pub mod adminer_cmd;
pub mod apply;
pub mod cli;
#[cfg(unix)]
pub mod cli_shim;
#[cfg(unix)]
pub mod composer_shim;
#[cfg(unix)]
pub mod cover_shim;
pub mod daemon_cmd;
#[cfg(unix)]
pub mod debug_shim;
pub mod elevate;
pub mod error;
#[cfg(unix)]
pub mod exec_cmd;
pub mod i18n;
pub mod init_cmd;
mod lan_cmd;
#[cfg(unix)]
pub mod laravel_shim;
pub mod map;
pub mod mcp_cmd;
pub mod migrate_cmd;
#[cfg(unix)]
pub mod node_cmd;
pub mod open_cmd;
pub mod path_cmd;
pub mod processes_cmd;
mod qr;
pub mod secret;
#[cfg(unix)]
pub mod service_client_shim;
#[cfg(unix)]
pub mod shim;
#[cfg(unix)]
pub mod site_scope;
pub mod tinker_cmd;
#[cfg(unix)]
pub mod tool_shim;
pub mod transport;
pub mod uninstall;
pub mod worktree_cmd;
#[cfg(unix)]
pub mod wp_shim;

use std::process::ExitCode;

pub use error::ClientError;

use cli::{Cli, Command};

/// Map the parsed command to a request, exchange it with the daemon, and
/// render the response. Returns the process exit code:
/// `0` success, `1` daemon error response, `2` usage error, `69` daemon
/// unreachable, `74` other transport/IO failure.
pub async fn run(cli: Cli) -> ExitCode {
    if let Some(code) = run_local_or_streamed(&cli).await {
        return code;
    }
    if let Some(noun) = map::db_job_noun(&cli.command) {
        return run_db_job(&cli.command, cli.json, &noun).await;
    }
    run_single_exchange(&cli).await
}

/// The commands handled without a single request/response exchange: local
/// commands, streamed jobs, and multi-request flows. `None` for every other
/// command.
#[allow(clippy::too_many_lines)]
async fn run_local_or_streamed(cli: &Cli) -> Option<ExitCode> {
    let code = match &cli.command {
        Command::Elevate { target } => elevate::run_elevate(*target, false).await,
        Command::Unelevate { target } => {
            elevate::run_elevate(target.map(crate::cli::ElevateTarget::from), true).await
        }
        Command::Tld { action } => elevate::run_tld_change(action).await,
        Command::Path { action } => path_cmd::run(*action),
        Command::Daemon { action } => daemon_cmd::run(*action),
        Command::Mcp => mcp_cmd::run().await,
        Command::Init { export } => init_cmd::run(cli.json, *export).await,
        Command::Migrate { tool, yes } => migrate_cmd::run(*tool, *yes, cli.json).await,
        Command::Tinker { site, execute } => {
            tinker_cmd::run(site.as_deref(), execute, cli.json).await
        }
        Command::Edit { site } => {
            open_cmd::run(yerd_ipc::AppKind::Editor, site.as_deref(), cli.json).await
        }
        Command::Term { site } => {
            open_cmd::run(yerd_ipc::AppKind::Terminal, site.as_deref(), cli.json).await
        }
        Command::LaravelRust {
            action:
                crate::cli::LaravelRustAction::New {
                    name,
                    path,
                    database,
                    secure,
                },
        } => {
            run_laravel_app_new(
                name,
                path.as_deref(),
                cli.json,
                map::laravel_rust_name_error(name),
                |parent| map::laravel_rust_create_request(name, parent, *database, *secure),
            )
            .await
        }
        Command::LaravelGo {
            action:
                crate::cli::LaravelGoAction::New {
                    name,
                    path,
                    database,
                    secure,
                },
        } => {
            run_laravel_app_new(
                name,
                path.as_deref(),
                cli.json,
                map::laravel_go_name_error(name),
                |parent| map::laravel_go_create_request(name, parent, *database, *secure),
            )
            .await
        }
        #[cfg(unix)]
        Command::Node {
            action: crate::cli::NodeAction::List,
        } => node_cmd::list(cli.json),
        #[cfg_attr(not(unix), allow(unused_variables))]
        Command::Coverage { args } => {
            #[cfg(unix)]
            {
                return Some(cover_shim::run_coverage(args));
            }
            #[cfg(not(unix))]
            {
                eprintln!(
                    "yerd: {}",
                    crate::t!("cli-lib-unix-only", command = "coverage")
                );
                return Some(ExitCode::from(2));
            }
        }
        #[cfg_attr(not(unix), allow(unused_variables))]
        Command::Exec { site, tool, args } => {
            #[cfg(unix)]
            {
                return Some(exec_cmd::run_exec(*tool, site.as_deref(), args).await);
            }
            #[cfg(not(unix))]
            {
                eprintln!("yerd: {}", crate::t!("cli-lib-unix-only", command = "exec"));
                return Some(ExitCode::from(2));
            }
        }
        #[cfg_attr(not(unix), allow(unused_variables))]
        Command::Which { tool, site } => {
            #[cfg(unix)]
            {
                return Some(exec_cmd::run_which(*tool, site.as_deref(), cli.json).await);
            }
            #[cfg(not(unix))]
            {
                eprintln!(
                    "yerd: {}",
                    crate::t!("cli-lib-unix-only", command = "which")
                );
                return Some(ExitCode::from(2));
            }
        }
        Command::Domain {
            action: crate::cli::DomainAction::List { site },
        } => run_domain_list(site.as_deref(), cli.json).await,
        Command::Route {
            action: crate::cli::RouteAction::List { site: Some(site) },
        } => run_route_list(site, cli.json).await,
        Command::Header {
            action: crate::cli::HeaderAction::List { site: Some(site) },
        } => run_header_list(site, cli.json).await,
        Command::Processes { action } => processes_cmd::run(action, cli.json).await,
        Command::Worktree { action } => Box::pin(worktree_cmd::run(action, cli.json)).await,
        Command::Adminer { action } => {
            adminer_cmd::run(action, cli.json, &yerd_platform::ActiveSystemOpener::new()).await
        }
        Command::Uninstall { target: None, yes } => uninstall::run(*yes),
        Command::Install {
            target: crate::cli::InstallTarget::Tool { .. },
        } if !cli.json => match map::to_request(&cli.command) {
            Ok(req) => stream_install_tool(map::streamed_install(req), cli.json).await,
            Err(e) => {
                eprintln!("yerd: {}", e.user_message());
                ExitCode::from(2)
            }
        },
        Command::Tunnel {
            action: crate::cli::TunnelAction::Login,
        } if !cli.json => stream_tunnel_job(yerd_ipc::Request::CloudflaredLogin).await,
        Command::Tunnel {
            action:
                crate::cli::TunnelAction::Share {
                    provider: Some(provider),
                    ..
                },
        } if provider.provider() != yerd_core::tunnel_provider::TunnelProvider::Cloudflare => {
            run_provider_share(&cli.command, provider.provider(), cli.json).await
        }
        Command::Update {
            target: None,
            yes: true,
            edge,
            stable,
            force,
        } => run_self_update_apply(cli.json, *edge, *stable, *force).await,
        Command::Lan {
            action: crate::cli::LanAction::Enable,
        } => run_lan_toggle(true, cli.json).await,
        Command::Lan {
            action: crate::cli::LanAction::Disable,
        } => run_lan_toggle(false, cli.json).await,
        Command::Lan {
            action: crate::cli::LanAction::Status,
        } => run_lan_status(cli.json).await,
        Command::Lan {
            action: crate::cli::LanAction::Open { site },
        } => lan_cmd::run_set(site, true, cli.json).await,
        Command::Lan {
            action: crate::cli::LanAction::Close { site },
        } => lan_cmd::run_set(site, false, cli.json).await,
        Command::Language { language } => run_language(*language, cli.json).await,
        _ => return None,
    };
    Some(code)
}

/// Send the command's single request and render the reply.
async fn run_single_exchange(cli: &Cli) -> ExitCode {
    let req = match single_request(&cli.command) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            return ExitCode::from(2);
        }
    };

    if let Some(confirmation) = map::confirmation(&cli.command) {
        if let Err(code) = confirm(&confirmation, false) {
            return code;
        }
    }

    if let Some(id) = map::license_notice_id(&cli.command) {
        eprintln!("{}", yerd_i18n::tr(i18n::lang(), id, &[]));
    }
    let previous_version = previous_service_version(cli).await;
    match transport::exchange(&req).await {
        Ok(resp) => {
            let code = render_reply(cli, &resp, previous_version.as_deref());
            if !cli.json && resp == yerd_ipc::Response::Ok {
                print_import_hint(&req).await;
            }
            code
        }
        Err(e) if e.is_daemon_down() && matches!(cli.command, Command::Doctor { .. }) => {
            let r = map::render(&daemon_down_response(), cli.json);
            if !r.stdout.is_empty() {
                println!("{}", r.stdout);
            }
            ExitCode::from(r.code)
        }
        Err(e) => transport_failure(&e),
    }
}

/// After a successful link or park, point at settings another tool left in
/// the folder.
async fn print_import_hint(req: &yerd_ipc::Request) {
    match req {
        yerd_ipc::Request::Link { path, .. } => migrate_cmd::print_link_hint(path).await,
        yerd_ipc::Request::Park { path } => migrate_cmd::print_park_hint(path).await,
        _ => {}
    }
}

fn single_request(command: &Command) -> Result<yerd_ipc::Request, ClientError> {
    match command {
        Command::Link { name_or_path, path } => {
            resolve_link(name_or_path.as_deref(), path.as_deref())
        }
        Command::Tunnel { action } if map::stdin_secret_prompt(action).is_some() => {
            secret::read_secret_line(&map::stdin_secret_prompt(action).unwrap_or_default())
                .and_then(|token| map::tunnel_secret_request(action, token))
        }
        _ => map::to_request(command)
            .map(canonicalize_unpark)
            .and_then(absolutise_db_paths)
            .and_then(canonicalize_park_path),
    }
}

/// The service's current version before a `yerd service change-version`, for
/// the follow-up note; `None` for every other command.
async fn previous_service_version(cli: &Cli) -> Option<String> {
    match &cli.command {
        Command::Service {
            action: crate::cli::ServiceAction::ChangeVersion { service, .. },
        } if !cli.json && map::change_version_needs_previous(service) => {
            transport::exchange(&yerd_ipc::Request::ListServices)
                .await
                .ok()
                .and_then(|resp| map::current_service_version(&resp, service))
        }
        _ => None,
    }
}

fn render_reply(cli: &Cli, resp: &yerd_ipc::Response, previous_version: Option<&str>) -> ExitCode {
    let r = render_for(&cli.command, resp, cli.json);
    print_rendered(&r);
    if !cli.json && r.code == 0 {
        print_success_notes(&cli.command, previous_version);
    }
    if r.code == 0
        && matches!(
            &cli.command,
            Command::Install {
                target: crate::cli::InstallTarget::Tool { id, .. }
            } if tool_updates_path_block(id)
        )
    {
        path_cmd::ensure_installed_after_tool(cli.json);
    }
    ExitCode::from(r.code)
}

/// The human-mode follow-up lines some commands print after a successful reply.
fn print_success_notes(command: &Command, previous_version: Option<&str>) {
    match command {
        Command::Service {
            action: crate::cli::ServiceAction::ChangeVersion { service, version },
        } => {
            if let Some(note) = map::change_version_note(service, previous_version, version) {
                eprintln!("{note}");
            }
        }
        Command::Service {
            action: crate::cli::ServiceAction::Update { service },
        } => {
            println!("{}", map::service_updated_note(service));
        }
        Command::Service {
            action:
                crate::cli::ServiceAction::Set { service, .. }
                | crate::cli::ServiceAction::Unset { service, .. },
        } => {
            println!(
                "{}",
                crate::t!("cli-lib-service-saved", service = service.as_str())
            );
        }
        Command::Db {
            action:
                crate::cli::DbAction::Snapshot {
                    action: crate::cli::DbSnapshotAction::Keep { count },
                },
        } => {
            println!(
                "{}",
                crate::t!("cli-lib-db-snapshot-keep-saved", count = *count)
            );
        }
        Command::Use {
            version: None,
            default: false,
            ..
        } => print_php_path_hint(),
        Command::Update {
            target: None,
            yes: false,
            edge,
            stable,
            ..
        } if *edge || *stable => {
            let ch = if *edge { "edge" } else { "stable" };
            println!(
                "\nyerd: {}",
                crate::t!("cli-lib-update-channel-preview", channel = ch)
            );
        }
        _ => {}
    }
}

fn print_rendered(r: &map::Rendered) {
    if !r.stdout.is_empty() {
        println!("{}", r.stdout);
    }
    if !r.stderr.is_empty() {
        eprintln!("{}", r.stderr);
    }
}

/// Report a failed exchange: exit `69` when the daemon is down, `74` otherwise.
fn transport_failure(e: &ClientError) -> ExitCode {
    eprintln!("yerd: {}", e.user_message());
    ExitCode::from(if e.is_daemon_down() { 69 } else { 74 })
}

/// Report a reply other than the expected one: a daemon error exits `1`, any
/// other reply prints `unexpected` and exits `74`, and a failed exchange is
/// [`transport_failure`].
fn reply_failure(reply: Result<yerd_ipc::Response, ClientError>, unexpected: &str) -> ExitCode {
    match reply {
        Ok(yerd_ipc::Response::Error { message, .. }) => {
            eprintln!("yerd: {message}");
            ExitCode::from(1)
        }
        Ok(_) => {
            eprintln!("yerd: {unexpected}");
            ExitCode::from(74)
        }
        Err(e) => transport_failure(&e),
    }
}

/// Run a database job command (snapshot create or restore, import) to the end:
/// absolutise its paths, confirm a destructive restore, then follow the job.
async fn run_db_job(command: &Command, json: bool, noun: &str) -> ExitCode {
    let req = match map::to_request(command).and_then(absolutise_db_paths) {
        Ok(r) => r,
        Err(e) => return init_cmd::fail(json, &[], &e.user_message(), 2),
    };
    if let Some(confirmation) = map::confirmation(command) {
        if let Err(code) = confirm(&confirmation, json) {
            return code;
        }
    }
    init_cmd::follow(req, json, noun).await
}

/// Ask before a destructive command (db restore, db drop, db snapshot delete,
/// s3 drop-bucket) runs.
/// Without a terminal it is refused (exit 2) with a hint to pass `--yes`, also
/// as a job failure object on stdout when `json_failure` is set (the job
/// commands); a declined prompt exits 1. The prompt goes to stderr so `--json`
/// output stays clean.
fn confirm(confirmation: &map::Confirmation<'_>, json_failure: bool) -> Result<(), ExitCode> {
    use std::io::{IsTerminal, Write};
    if !std::io::stdin().is_terminal() {
        return Err(init_cmd::fail(
            json_failure,
            &[],
            &confirmation.refusal(),
            2,
        ));
    }
    eprint!("{} ", confirmation.prompt());
    let _ = std::io::stderr().flush();
    let mut line = String::new();
    if std::io::stdin().read_line(&mut line).is_ok()
        && crate::i18n::is_affirmative(crate::i18n::lang(), &line)
    {
        return Ok(());
    }
    Err(ExitCode::from(1))
}

/// Render a reply for `command`: `yerd xdebug` shows its `PhpVersions` reply
/// as the per-version Xdebug table rather than the full PHP listing; every
/// other command uses the generic renderer.
fn render_for(command: &Command, resp: &yerd_ipc::Response, json: bool) -> map::Rendered {
    match command {
        Command::Xdebug { .. } => map::render_xdebug_status(resp, json),
        Command::Tunnel {
            action: crate::cli::TunnelAction::Status { qr: true },
        } => map::render_tunnels_with_qr(resp, json),
        _ => map::render(resp, json),
    }
}

/// `yerd language [<lang>]`: without an argument, print the current language
/// (read locally, so it works with the daemon down); with one, set it through
/// the daemon and confirm in the new language.
async fn run_language(arg: Option<crate::cli::LanguageArg>, json: bool) -> ExitCode {
    use yerd_ipc::Response;

    let Some(arg) = arg else {
        let current = i18n::lang();
        if json {
            println!("{{\"language\":\"{}\"}}", current.as_str());
        } else {
            println!("{}", language_current_message());
        }
        return ExitCode::SUCCESS;
    };
    let language = arg.language();
    let req = yerd_ipc::Request::SetLanguage { language };
    match transport::exchange(&req).await {
        Ok(Response::Ok) => {
            i18n::init(language);
            if json {
                println!("{{\"language\":\"{}\"}}", language.as_str());
            } else {
                println!("{}", language_set_message(language));
            }
            ExitCode::SUCCESS
        }
        Ok(resp) => {
            let r = map::render(&resp, json);
            if !r.stdout.is_empty() {
                println!("{}", r.stdout);
            }
            if !r.stderr.is_empty() {
                eprintln!("{}", r.stderr);
            }
            ExitCode::from(r.code.max(1))
        }
        Err(e) if e.is_daemon_down() => {
            eprintln!("yerd: {}", e.user_message());
            ExitCode::from(69)
        }
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            ExitCode::from(74)
        }
    }
}

/// The `yerd language` report of the current language, in that language.
#[must_use]
pub fn language_current_message() -> String {
    let current = i18n::lang();
    crate::t!(
        "cli-language-current",
        name = current.native_name(),
        code = current.as_str()
    )
}

/// The `yerd language <lang>` confirmation, rendered in the new language.
#[must_use]
pub fn language_set_message(language: yerd_core::Language) -> String {
    yerd_i18n::tr!(
        language,
        "cli-language-set",
        name = language.native_name(),
        code = language.as_str()
    )
}

/// `yerd lan enable|disable`: a two-request flow that persists the flag then
/// **enforces** the daemon restart that re-binds the listeners (a listen
/// socket's bind address is fixed at bind time, so a hint is not enough for a
/// security-toggling command). Captures `boot_id` before, sends `RestartDaemon`,
/// and polls `Status` across the re-exec socket gap until `boot_id` changes.
async fn run_lan_toggle(enabled: bool, json: bool) -> ExitCode {
    use yerd_ipc::{Request, Response};

    let before = match fetch_boot_id().await {
        Ok(id) => id,
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            return ExitCode::from(69);
        }
    };

    match transport::exchange(&Request::SetLanEnabled { enabled }).await {
        Ok(Response::Ok) => {}
        Ok(Response::Error { message, .. }) => {
            eprintln!("yerd: {message}");
            return ExitCode::from(1);
        }
        Ok(other) => {
            eprintln!(
                "yerd: {}",
                crate::t!(
                    "cli-lib-unexpected-response",
                    response = format!("{other:?}")
                )
            );
            return ExitCode::from(1);
        }
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            return ExitCode::from(69);
        }
    }

    if let Err(e) = restart_and_await_boot_change(before).await {
        let message = if enabled {
            crate::t!(
                "cli-lib-lan-enable-restart-unconfirmed",
                cause = e.user_message()
            )
        } else {
            crate::t!(
                "cli-lib-lan-disable-restart-unconfirmed",
                cause = e.user_message()
            )
        };
        eprintln!("yerd: {message}");
        eprintln!("      {}", crate::t!("cli-lib-lan-restart-manually"));
        return ExitCode::from(74);
    }

    if json {
        println!("{{\"lan_enabled\":{enabled},\"restarted\":true}}");
        return ExitCode::SUCCESS;
    }

    if enabled {
        println!("{}", crate::t!("cli-lib-lan-enabled"));
        println!();
        if cfg!(target_os = "macos") {
            println!("{}", crate::t!("cli-lib-lan-next-macos"));
            println!("    sudo yerd elevate lan");
            println!("{}", crate::t!("cli-lib-lan-next-macos-ports"));
        } else {
            println!("{}", crate::t!("cli-lib-lan-next-linux"));
        }
        println!();
        println!("{}", crate::t!("cli-lib-lan-provision"));
        println!("{}", crate::t!("cli-lib-lan-check"));
    } else {
        println!("{}", crate::t!("cli-lib-lan-disabled"));
        if cfg!(target_os = "macos") {
            println!();
            println!("{}", crate::t!("cli-lib-lan-forwarder-remove"));
            println!("    sudo yerd unelevate lan");
            println!("{}", crate::t!("cli-lib-lan-forwarder-residual"));
        }
    }
    ExitCode::SUCCESS
}

/// `yerd lan status`: a LAN-focused view of the daemon's `Status`, showing
/// configured-vs-effective state so "enabled but not exposed" (and, on macOS,
/// "disabled but the LAN forwarder still installed") are both visible. The
/// open-site list is optional: when `ListLanSites` fails (an older daemon) the
/// rest still prints and `--json` carries `"sites":null`.
async fn run_lan_status(json: bool) -> ExitCode {
    use yerd_ipc::{Request, Response};
    let report = match transport::exchange(&Request::Status).await {
        Ok(Response::Status { report }) => report,
        Ok(other) => {
            eprintln!(
                "yerd: {}",
                crate::t!(
                    "cli-lib-unexpected-response",
                    response = format!("{other:?}")
                )
            );
            return ExitCode::from(1);
        }
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            return ExitCode::from(69);
        }
    };

    let sites = lan_cmd::fetch_sites().await;

    if json {
        let ip = report
            .lan_ip
            .map_or_else(|| "null".to_owned(), |i| format!("\"{i}\""));
        let bound = report
            .lan_setup_bound
            .map_or_else(|| "null".to_owned(), |b| b.to_string());
        let sites = serde_json::to_string(&sites).unwrap_or_else(|_| "null".to_owned());
        println!(
            "{{\"lan_enabled\":{},\"lan_ip\":{ip},\"lan_setup_bound\":{bound},\"sites\":{sites}}}",
            report.lan_enabled
        );
        return ExitCode::SUCCESS;
    }

    if !report.lan_enabled {
        println!("{}", crate::t!("cli-lib-lan-status-off"));
        println!("{}", crate::t!("cli-lib-lan-status-enable-hint"));
        #[cfg(target_os = "macos")]
        println!("{}", crate::t!("cli-lib-lan-status-residual-note"));
        if let Some(sites) = sites.as_deref().filter(|s| !s.is_empty()) {
            print!("{}", lan_cmd::format_status_sites(sites, &report.tld));
        }
        return ExitCode::SUCCESS;
    }

    println!("{}", crate::t!("cli-lib-lan-status-on"));
    match report.lan_ip {
        Some(ip) => println!(
            "{}",
            crate::t!("cli-lib-lan-status-address", ip = ip.to_string())
        ),
        None => println!("{}", crate::t!("cli-lib-lan-status-address-unknown")),
    }
    match report.lan_setup_bound {
        Some(true) => println!("{}", crate::t!("cli-lib-lan-status-bootstrap-listening")),
        Some(false) => {
            println!("{}", crate::t!("cli-lib-lan-status-bootstrap-unbound"));
        }
        None => {}
    }
    if cfg!(target_os = "macos") {
        println!("{}", crate::t!("cli-lib-lan-status-macos-redirect"));
    } else {
        println!("{}", crate::t!("cli-lib-lan-status-linux-firewall"));
    }
    if let Some(sites) = &sites {
        print!("{}", lan_cmd::format_status_sites(sites, &report.tld));
    }
    ExitCode::SUCCESS
}

/// Read the running daemon's `boot_id` (a per-process random id used to detect a
/// completed restart across the pid-preserving re-exec).
pub(crate) async fn fetch_boot_id() -> Result<Option<u64>, ClientError> {
    use yerd_ipc::{Request, Response};
    match transport::exchange(&Request::Status).await? {
        Response::Status { report } => Ok(report.boot_id),
        other => Err(ClientError::Usage(crate::t!(
            "cli-lib-unexpected-status-response",
            response = format!("{other:?}")
        ))),
    }
}

/// Send `RestartDaemon`, then poll `Status` (tolerating the transient
/// connection failure while the daemon re-execs) until `boot_id` differs from
/// `before` or a bounded timeout elapses.
#[cfg(unix)]
pub(crate) async fn restart_and_await_boot_change(before: Option<u64>) -> Result<(), ClientError> {
    use yerd_ipc::Request;
    // The daemon writes `Ok` and flushes *before* it re-execs, so this returns
    // normally; a transient error is tolerated too (the socket may already be
    // tearing down).
    let _ = transport::exchange(&Request::RestartDaemon).await;
    await_boot_change_at(&transport::socket_path()?, before).await
}

/// Restarting the daemon needs the Unix socket client.
#[cfg(not(unix))]
pub(crate) async fn restart_and_await_boot_change(_before: Option<u64>) -> Result<(), ClientError> {
    transport::exchange(&yerd_ipc::Request::RestartDaemon)
        .await
        .map(|_| ())
}

/// Poll `Status` on the daemon socket at `sock` (tolerating the transient
/// connection failure while the daemon re-execs) until `boot_id` differs from
/// `before` or an absolute 15 s deadline passes; each `Status` exchange is
/// bounded by the time left, so a hung socket cannot stretch the wait. Takes
/// the socket explicitly so the elevated `yerd tld set` can watch the
/// invoking user's daemon, not root's.
#[cfg(unix)]
pub(crate) async fn await_boot_change_at(
    sock: &std::path::Path,
    before: Option<u64>,
) -> Result<(), ClientError> {
    use tokio::time::{sleep_until, timeout_at, Instant};
    use yerd_ipc::{Request, Response};
    let deadline = Instant::now() + std::time::Duration::from_secs(15);
    let step = std::time::Duration::from_millis(200);
    loop {
        sleep_until(std::cmp::min(Instant::now() + step, deadline)).await;
        if let Ok(Ok(Response::Status { report })) =
            timeout_at(deadline, transport::exchange_at(sock, &Request::Status)).await
        {
            if report.boot_id != before && report.boot_id.is_some() {
                return Ok(());
            }
        }
        if Instant::now() >= deadline {
            return Err(ClientError::Usage(crate::t!("cli-lib-restart-timeout")));
        }
    }
}

/// `yerd route list <site>`: one `ListRoutes` round-trip, narrowed to `site`
/// client-side. The unfiltered form goes through the normal `render` path.
async fn run_route_list(site: &str, json: bool) -> ExitCode {
    use yerd_ipc::{Request, Response};
    match transport::exchange(&Request::ListRoutes).await {
        Ok(Response::Routes { rules }) => {
            let r = map::render_routes(&rules, Some(site), json);
            if !r.stdout.is_empty() {
                println!("{}", r.stdout);
            }
            if !r.stderr.is_empty() {
                eprintln!("{}", r.stderr);
            }
            ExitCode::from(r.code)
        }
        Ok(other) => {
            let r = map::render(&other, json);
            if !r.stdout.is_empty() {
                println!("{}", r.stdout);
            }
            if !r.stderr.is_empty() {
                eprintln!("{}", r.stderr);
            }
            ExitCode::from(r.code)
        }
        Err(e) if e.is_daemon_down() => {
            eprintln!("yerd: {}", e.user_message());
            ExitCode::from(69)
        }
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            ExitCode::from(74)
        }
    }
}

/// `yerd header list <site>`: one `ListResponseHeaders` round-trip, narrowed
/// to `site` client-side. The unfiltered form goes through the normal `render`
/// path.
async fn run_header_list(site: &str, json: bool) -> ExitCode {
    use yerd_ipc::{Request, Response};
    match transport::exchange(&Request::ListResponseHeaders).await {
        Ok(Response::ResponseHeaders { headers }) => {
            let r = map::render_response_headers(&headers, Some(site), json);
            if !r.stdout.is_empty() {
                println!("{}", r.stdout);
            }
            if !r.stderr.is_empty() {
                eprintln!("{}", r.stderr);
            }
            ExitCode::from(r.code)
        }
        Ok(other) => {
            let r = map::render(&other, json);
            if !r.stdout.is_empty() {
                println!("{}", r.stdout);
            }
            if !r.stderr.is_empty() {
                eprintln!("{}", r.stderr);
            }
            ExitCode::from(r.code)
        }
        Err(e) if e.is_daemon_down() => {
            eprintln!("yerd: {}", e.user_message());
            ExitCode::from(69)
        }
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            ExitCode::from(74)
        }
    }
}

/// `yerd domain list [site]`: a local two-request flow. Needs the TLD (via
/// `DaemonInfo`) to render an effectively-default site's `{name}.{tld}` domain,
/// then lists sites and renders a domain-focused view.
async fn run_domain_list(site: Option<&str>, json: bool) -> ExitCode {
    use yerd_ipc::{Request, Response};
    let tld = match transport::exchange(&Request::DaemonInfo).await {
        Ok(Response::Info { tld, .. }) => tld,
        Ok(_) => {
            eprintln!("yerd: {}", crate::t!("cli-lib-unexpected-daemon-response"));
            return ExitCode::from(74);
        }
        Err(e) if e.is_daemon_down() => {
            eprintln!("yerd: {}", e.user_message());
            return ExitCode::from(69);
        }
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            return ExitCode::from(74);
        }
    };

    match transport::exchange(&Request::ListSites).await {
        Ok(Response::Sites { sites }) => {
            let r = map::render_domains(&sites, &tld, site, json);
            if !r.stdout.is_empty() {
                println!("{}", r.stdout);
            }
            if !r.stderr.is_empty() {
                eprintln!("{}", r.stderr);
            }
            ExitCode::from(r.code)
        }
        Ok(other) => {
            let r = map::render(&other, json);
            if !r.stdout.is_empty() {
                println!("{}", r.stdout);
            }
            if !r.stderr.is_empty() {
                eprintln!("{}", r.stderr);
            }
            ExitCode::from(r.code)
        }
        Err(e) if e.is_daemon_down() => {
            eprintln!("yerd: {}", e.user_message());
            ExitCode::from(69)
        }
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            ExitCode::from(74)
        }
    }
}

/// `yerd update --yes`: the self-update apply path.
///
/// Persists the channel when `--edge`/`--stable` is given, checks the channel,
/// and when a newer version is available asks the daemon to download + verify
/// the artifact ([`Request::StageUpdate`]) and then applies it **in-process**
/// (the CLI is a short-lived terminal process: it swaps the bundle it runs from,
/// off its old inode, then exits). The detached-subprocess applier is only for
/// the GUI, which must quit during the swap.
///
/// An unverified check stops early with exit 1: staging re-verifies the same
/// manifest, so neither "up to date" nor a download would be true.
#[allow(clippy::fn_params_excessive_bools)]
async fn run_self_update_apply(json: bool, edge: bool, stable: bool, force: bool) -> ExitCode {
    use yerd_ipc::{Request, Response};

    if json {
        eprintln!("yerd: {}", crate::t!("cli-lib-update-json-unsupported"));
        return ExitCode::from(2);
    }

    let channel_override = map::channel_from_flags(edge, stable);

    if let Some(channel) = channel_override {
        if let Err(code) = set_update_channel(channel, edge).await {
            return code;
        }
    }

    let (current, latest_stable, available, target, ahead_of_stable, source) =
        match transport::exchange(&Request::CheckUpdate {
            channel: channel_override,
        })
        .await
        {
            Ok(Response::UpdateStatus {
                current,
                latest_stable,
                available,
                target,
                ahead_of_stable,
                source,
                ..
            }) => (
                current,
                latest_stable,
                available,
                target,
                ahead_of_stable,
                source,
            ),
            other => {
                return reply_failure(other, &crate::t!("cli-lib-unexpected-checking-updates"))
            }
        };

    if source == yerd_ipc::UpdateSource::Unverified {
        eprintln!("yerd: {}", crate::t!("cli-lib-update-unverified"));
        return ExitCode::from(1);
    }

    if !available {
        print_no_update(&current, latest_stable.as_deref(), ahead_of_stable, force);
        return ExitCode::SUCCESS;
    }

    let target = target.unwrap_or_else(|| crate::t!("cli-lib-update-the-update"));
    println!(
        "yerd: {}",
        crate::t!("cli-lib-update-downloading", target = target)
    );
    let (path, kind, daemon_dir) = match transport::exchange(&Request::StageUpdate {
        channel: channel_override,
    })
    .await
    {
        Ok(Response::Staged {
            path,
            kind,
            install_dir,
            ..
        }) => (path, kind, install_dir),
        other => return reply_failure(other, &crate::t!("cli-lib-unexpected-staging-update")),
    };

    if kind == yerd_ipc::StagedArtifact::HeadlessTarGz {
        let own_dir = yerd_platform::install_mode::current_exe_dir();
        if let Err(e) = apply::check_daemon_dir(daemon_dir.as_deref(), own_dir.as_deref()) {
            eprintln!("yerd: {e}");
            return ExitCode::from(1);
        }
    }
    tokio::task::spawn_blocking(move || apply::run(std::path::Path::new(&path), kind, false, false))
        .await
        .unwrap_or_else(|e| {
            eprintln!(
                "yerd: {}",
                crate::t!("cli-lib-update-applier-failed", cause = e.to_string())
            );
            ExitCode::from(74)
        })
}

/// Persist the update channel picked by `--edge`/`--stable`, confirming it.
async fn set_update_channel(channel: yerd_ipc::Channel, edge: bool) -> Result<(), ExitCode> {
    use yerd_ipc::{Request, Response};
    let name = if edge { "edge" } else { "stable" };
    match transport::exchange(&Request::SetUpdateChannel { channel }).await {
        Ok(Response::Ok) => {
            println!(
                "yerd: {}",
                crate::t!("cli-lib-update-channel-set", channel = name)
            );
            Ok(())
        }
        other => Err(reply_failure(
            other,
            &crate::t!("cli-lib-unexpected-setting-channel"),
        )),
    }
}

/// What `yerd update --yes` prints when no newer version is available.
fn print_no_update(current: &str, latest_stable: Option<&str>, ahead_of_stable: bool, force: bool) {
    let message = if ahead_of_stable && force {
        crate::t!(
            "cli-lib-update-prerelease-force",
            current = current,
            stable = stable_label(latest_stable)
        )
    } else if ahead_of_stable {
        crate::t!(
            "cli-lib-update-prerelease",
            current = current,
            stable = stable_label(latest_stable)
        )
    } else {
        crate::t!("cli-lib-update-up-to-date", current = current)
    };
    println!("yerd: {message}");
}

/// Whether a successful streamed install should write Yerd's PATH block.
/// Not for rustup, which installs into `~/.cargo` rather than `{data}/bin`,
/// nor for the Laravel CLI, which is never put on `PATH`, nor for Adminer,
/// which has no commands.
fn updates_path_block(start: &yerd_ipc::Request) -> bool {
    match start {
        yerd_ipc::Request::InstallToolStreamed { tool } => tool_updates_path_block(tool),
        _ => true,
    }
}

/// Whether installing tool `id` should write Yerd's PATH block: not for
/// rustup (it edits the profile itself), the Laravel CLI (kept off PATH) or
/// Adminer (no commands).
fn tool_updates_path_block(id: &str) -> bool {
    id != "rustup" && id != "laravel-cli" && id != "adminer"
}

/// Install a dev tool or a Node release as a streamed job (`start` is an
/// `InstallToolStreamed` or `InstallNodeStreamed` request), printing its output
/// line by line until the job reaches a terminal state. Mirrors the GUI's
/// streamed install. Yerd's PATH block is written on success when
/// [`updates_path_block`] says so.
async fn stream_install_tool(start: yerd_ipc::Request, json: bool) -> ExitCode {
    use yerd_ipc::{Request, Response};

    let updates_path_block = updates_path_block(&start);
    let job_id = match transport::exchange(&start).await {
        Ok(Response::JobStarted { job_id }) => job_id,
        other => return reply_failure(other, &crate::t!("cli-lib-unexpected-starting-install")),
    };

    let mut cursor = 0u64;
    loop {
        let (state, log, next_cursor, error) = match transport::exchange(&Request::JobStatus {
            job_id: job_id.clone(),
            cursor,
        })
        .await
        {
            Ok(Response::JobProgress {
                state,
                log,
                next_cursor,
                error,
                ..
            }) => (state, log, next_cursor, error),
            other => return reply_failure(other, &crate::t!("cli-lib-unexpected-polling-install")),
        };
        for line in &log {
            println!("{line}");
        }
        cursor = next_cursor;
        if let Some(code) = install_state_exit(state, error, updates_path_block, json).await {
            return code;
        }
    }
}

/// The exit code once a streamed install reaches a terminal `state`, writing
/// Yerd's PATH block on success when asked. A running job pauses before the
/// next poll and yields `None`.
async fn install_state_exit(
    state: yerd_ipc::JobState,
    error: Option<String>,
    updates_path_block: bool,
    json: bool,
) -> Option<ExitCode> {
    use yerd_ipc::JobState;
    match state {
        JobState::Running => {
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            None
        }
        JobState::Succeeded => {
            if updates_path_block {
                path_cmd::ensure_installed_after_tool(json);
            }
            Some(ExitCode::SUCCESS)
        }
        JobState::Failed => {
            if let Some(e) = error {
                eprintln!("yerd: {e}");
            }
            Some(ExitCode::from(1))
        }
        JobState::Cancelled => {
            eprintln!("yerd: {}", crate::t!("cli-lib-install-cancelled"));
            Some(ExitCode::from(1))
        }
    }
}

/// Run the streamed Cloudflare account login job, printing progress lines
/// (including the login auth URL) as they arrive. Mirrors
/// [`stream_install_tool`].
async fn stream_tunnel_job(req: yerd_ipc::Request) -> ExitCode {
    use std::time::Duration;
    use yerd_ipc::{JobState, Request, Response};

    let job_id = match transport::exchange(&req).await {
        Ok(Response::JobStarted { job_id }) => job_id,
        Ok(Response::Error { message, .. }) => {
            eprintln!("yerd: {message}");
            return ExitCode::from(1);
        }
        Ok(_) => {
            eprintln!("yerd: {}", crate::t!("cli-lib-unexpected-starting-login"));
            return ExitCode::from(74);
        }
        Err(e) if e.is_daemon_down() => {
            eprintln!("yerd: {}", e.user_message());
            return ExitCode::from(69);
        }
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            return ExitCode::from(74);
        }
    };

    let mut cursor = 0u64;
    loop {
        match transport::exchange(&Request::JobStatus {
            job_id: job_id.clone(),
            cursor,
        })
        .await
        {
            Ok(Response::JobProgress {
                state,
                log,
                next_cursor,
                error,
                ..
            }) => {
                for line in &log {
                    println!("{line}");
                }
                cursor = next_cursor;
                match state {
                    JobState::Running => tokio::time::sleep(Duration::from_millis(400)).await,
                    JobState::Succeeded => return ExitCode::SUCCESS,
                    JobState::Failed => {
                        if let Some(e) = error {
                            eprintln!("yerd: {e}");
                        }
                        return ExitCode::from(1);
                    }
                    JobState::Cancelled => {
                        eprintln!("yerd: {}", crate::t!("cli-lib-login-cancelled"));
                        return ExitCode::from(1);
                    }
                }
            }
            Ok(Response::Error { message, .. }) => {
                eprintln!("yerd: {message}");
                return ExitCode::from(1);
            }
            Ok(_) => {
                eprintln!("yerd: {}", crate::t!("cli-lib-unexpected-polling-login"));
                return ExitCode::from(74);
            }
            Err(e) if e.is_daemon_down() => {
                eprintln!("yerd: {}", e.user_message());
                return ExitCode::from(69);
            }
            Err(e) => {
                eprintln!("yerd: {}", e.user_message());
                return ExitCode::from(74);
            }
        }
    }
}

/// `yerd tunnel share --provider ngrok|zrok`: start the share, guarding against
/// an older daemon that ignores `provider` and starts Cloudflare instead. The
/// tunnel list is read first so a Cloudflare share that start created can be
/// stopped again, leaving one the user already had alone. A failed stop is
/// reported, since that site may still be public.
async fn run_provider_share(
    command: &Command,
    provider: yerd_core::tunnel_provider::TunnelProvider,
    json: bool,
) -> ExitCode {
    use yerd_ipc::{Request, Response};
    let before = match transport::exchange(&Request::TunnelStatus).await {
        Ok(Response::Tunnels { tunnels, .. }) => Some(tunnels),
        _ => None,
    };
    let req = match map::to_request(command) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            return ExitCode::from(2);
        }
    };
    let resp = match transport::exchange(&req).await {
        Ok(resp) => resp,
        Err(e) => return transport_failure(&e),
    };
    if let Response::Tunnels { tunnels, .. } = &resp {
        let check = map::check_provider_start(provider, before.as_deref(), tunnels);
        if check.unsupported {
            return report_unsupported_provider(check, provider).await;
        }
    }
    let r = render_for(command, &resp, json);
    print_rendered(&r);
    ExitCode::from(r.code)
}

/// Clean up after a daemon that ignored the requested provider: stop the
/// Cloudflare share it started (or warn when that can't be known) and exit `1`.
async fn report_unsupported_provider(
    check: map::ProviderStartCheck,
    provider: yerd_core::tunnel_provider::TunnelProvider,
) -> ExitCode {
    use yerd_ipc::{Request, Response};
    if let Some(name) = check.stop_cloudflare {
        let stop = Request::StopTunnel {
            site: name.clone(),
            provider: Some(yerd_core::tunnel_provider::TunnelProvider::Cloudflare),
        };
        if matches!(
            transport::exchange(&stop).await,
            Err(_) | Ok(Response::Error { .. })
        ) {
            eprintln!("yerd: warning: {}", map::cleanup_failed_message(&name));
        }
    } else if check.cleanup_unknown {
        eprintln!("yerd: warning: {}", map::cleanup_unknown_message());
    }
    eprintln!("yerd: {}", map::unsupported_provider_message(provider));
    ExitCode::from(1)
}

/// Best-effort: rewrite an `Unpark` request's path to its canonical form so a
/// relative or symlinked path the user typed matches the canonical string the
/// daemon stored when the directory was parked. The daemon matches `unpark`
/// *exactly* (it deliberately does not canonicalise - so a directory deleted
/// from disk is still removable by its exact stored path); doing it here, at the
/// I/O boundary, keeps `map::to_request` pure. A path that can't be canonicalised
/// (e.g. already deleted) is left exactly as typed.
fn canonicalize_unpark(req: yerd_ipc::Request) -> yerd_ipc::Request {
    if let yerd_ipc::Request::Unpark { path } = &req {
        if let Ok(canon) = std::fs::canonicalize(path) {
            return yerd_ipc::Request::Unpark {
                path: canon.to_string_lossy().into_owned(),
            };
        }
    }
    req
}

/// Absolutise the file path of a `BackupDatabase`, `RestoreDatabase` or
/// `ImportDatabase` request against the user's current directory before it reaches
/// the daemon - the daemon's own cwd differs from the user's shell, so a relative
/// path would otherwise resolve in the wrong place. Done here, at the I/O boundary, to keep `map::to_request` pure.
///
/// Restore and import require the source file to exist (fail loudly if missing);
/// backup's destination does not exist yet, so it is merely made absolute.
fn absolutise_db_paths(req: yerd_ipc::Request) -> Result<yerd_ipc::Request, ClientError> {
    use yerd_ipc::Request;
    match req {
        Request::RestoreDatabase {
            service,
            name,
            path,
            replace,
            skip_snapshot,
        } => Ok(Request::RestoreDatabase {
            service,
            name,
            path: absolute_source(&path)?,
            replace,
            skip_snapshot,
        }),
        Request::ImportDatabase {
            service,
            name,
            path,
        } => Ok(Request::ImportDatabase {
            service,
            name,
            path: absolute_source(&path)?,
        }),
        Request::BackupDatabase {
            service,
            name,
            path,
        } => Ok(Request::BackupDatabase {
            service,
            name,
            path: absolutise(&path)?,
        }),
        other => Ok(other),
    }
}

/// Absolutise a dump file the daemon will read against the user's cwd, keeping
/// the final component as typed so the daemon picks the format (`.sql` or
/// `.sql.gz`) from the name the user gave, not a symlink's target. The path must
/// exist and be a file, following any symlink for that check.
fn absolute_source(path: &std::path::Path) -> Result<std::path::PathBuf, ClientError> {
    let abs = absolutise(path)?;
    let shown = path.display().to_string();
    let meta = std::fs::metadata(&abs).map_err(|e| {
        ClientError::Usage(crate::t!(
            "cli-lib-backup-unreadable",
            path = shown.clone(),
            cause = e.to_string()
        ))
    })?;
    if !meta.is_file() {
        return Err(ClientError::Usage(crate::t!(
            "cli-lib-backup-not-file",
            path = shown
        )));
    }
    Ok(abs)
}

/// Absolutise and canonicalise a `Park` request against the user's current
/// directory before it reaches the daemon. The daemon's cwd differs from the
/// user's shell, so a relative path like `.` would otherwise resolve there.
fn canonicalize_park_path(req: yerd_ipc::Request) -> Result<yerd_ipc::Request, ClientError> {
    use yerd_ipc::Request;
    match req {
        Request::Park { path } => {
            let abs = absolutise(&path)?;
            let canon = std::fs::canonicalize(&abs).map_err(|e| {
                ClientError::Usage(crate::t!(
                    "cli-lib-path-unresolvable",
                    path = path.display().to_string(),
                    cause = e.to_string()
                ))
            })?;
            Ok(Request::Park { path: canon })
        }
        other => Ok(other),
    }
}

/// Make a (possibly relative) path absolute by joining it onto the current directory.
/// Does not require the path to exist (used for a backup destination).
fn absolutise(path: &std::path::Path) -> Result<std::path::PathBuf, ClientError> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    let cwd = std::env::current_dir().map_err(cwd_error)?;
    Ok(cwd.join(path))
}

/// `yerd laravel-rust new` and `yerd laravel-go new`: refuse a bad name
/// (`name_error`, exit 2), then send `request` for the site inside `path`
/// (default: the current directory) and follow the daemon job's log to the
/// end.
async fn run_laravel_app_new(
    name: &str,
    path: Option<&std::path::Path>,
    json: bool,
    name_error: Option<String>,
    request: impl FnOnce(std::path::PathBuf) -> yerd_ipc::Request,
) -> ExitCode {
    if let Some(message) = name_error {
        return init_cmd::fail(json, &[], &message, 2);
    }
    let parent = match path {
        Some(p) => absolutise(p),
        None => std::env::current_dir().map_err(cwd_error),
    };
    let parent = match parent {
        Ok(parent) => parent,
        Err(e) => return init_cmd::fail(json, &[], &e.user_message(), 2),
    };
    if !json {
        println!(
            "{}",
            crate::t!(
                "cli-lib-creating-app",
                name = name.to_ascii_lowercase(),
                path = parent.display().to_string()
            )
        );
    }
    init_cmd::follow(request(parent), json, "create").await
}

/// The usage error for an unreadable current directory.
fn cwd_error(e: std::io::Error) -> ClientError {
    ClientError::Usage(crate::t!("cli-lib-cwd-unresolvable", cause = e.to_string()))
}

/// The latest stable version for an update message, or a localised
/// "unknown" when the daemon did not report one.
fn stable_label(latest_stable: Option<&str>) -> String {
    latest_stable.map_or_else(|| crate::t!("cli-lib-update-stable-unknown"), str::to_owned)
}

/// Whether a single positional argument to `yerd link` should be treated as
/// a directory rather than a bare site name: contains a path separator, or
/// is `.`/`..`. Bare words (`yerd link project`) are always names, even if a
/// same-named subdirectory happens to exist.
fn looks_like_path(s: &str) -> bool {
    s == "." || s == ".." || s.contains('/') || s.contains(std::path::MAIN_SEPARATOR)
}

/// Resolve `yerd link`'s optional name/path into a concrete `Request::Link`.
/// Cwd-dependent (reads `std::env::current_dir()` when path is omitted) and
/// therefore not part of the pure `map::to_request` pipeline - kept here at
/// the I/O boundary, mirroring `absolutise`/`absolutise_db_paths`.
///
/// Public so `tests/cli_e2e.rs` can drive the same CLI-side resolution this
/// crate's `run()` uses, then exchange the result with a real daemon.
pub fn resolve_link(
    name_or_path: Option<&str>,
    path: Option<&std::path::Path>,
) -> Result<yerd_ipc::Request, ClientError> {
    let explicit_path = path.or_else(|| {
        name_or_path
            .filter(|s| looks_like_path(s))
            .map(std::path::Path::new)
    });
    let explicit_name = if path.is_some() {
        name_or_path
    } else {
        name_or_path.filter(|s| !looks_like_path(s))
    };

    let resolved_path = match explicit_path {
        Some(p) => absolutise(p)?,
        None => std::env::current_dir().map_err(cwd_error)?,
    };

    let resolved_name = if let Some(n) = explicit_name {
        map::validate_name(n)?;
        n.to_owned()
    } else {
        let normalized = normalize_lexically(&resolved_path);
        let folder = normalized
            .file_name()
            .map(|s| s.to_string_lossy())
            .unwrap_or_default();
        yerd_core::folder_site_name(&folder).ok_or_else(|| {
            ClientError::Usage(crate::t!(
                "cli-lib-link-no-name",
                path = resolved_path.display().to_string()
            ))
        })?
    };

    Ok(yerd_ipc::Request::Link {
        name: resolved_name,
        path: resolved_path,
    })
}

/// Lexically resolve `.`/`..` components out of `path` without touching the
/// filesystem (no `canonicalize` - `resolve_link` deliberately doesn't
/// require the target to exist), so `Path::file_name()` sees the folder
/// actually being linked. `Path::file_name()` already normalises a trailing
/// `.` away on its own, but a trailing `..` survives as-is (it can't tell
/// what it cancels without looking further back), so e.g. `yerd link ..`
/// would otherwise fail to derive the parent folder's name even though it's
/// well-defined.
fn normalize_lexically(path: &std::path::Path) -> std::path::PathBuf {
    use std::path::{Component, PathBuf};
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(out.components().next_back(), Some(Component::Normal(_))) {
                    out.pop();
                } else {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// A synthetic `daemon_down` FAIL diagnosis, used when `yerd doctor` can't reach
/// the daemon. Routed through `map::render` so it honours `--json` and exits 1.
fn daemon_down_response() -> yerd_ipc::Response {
    yerd_ipc::Response::Diagnoses {
        items: vec![yerd_ipc::Diagnosis {
            code: yerd_ipc::DiagnosisCode::DaemonDown,
            severity: yerd_ipc::Severity::Fail,
            title: crate::t!("cli-lib-doctor-daemon-down-title"),
            detail: crate::t!("cli-lib-doctor-daemon-down-detail"),
            remedy: Some(crate::t!("cli-lib-doctor-daemon-down-remedy")),
        }],
    }
}

/// Print where the managed `php` shim lives and warn if another `php` already
/// shadows it on `PATH`. Best-effort: silently does nothing if dirs can't be
/// resolved.
fn print_php_path_hint() {
    use yerd_platform::{ActivePaths, Paths};
    let Ok(dirs) = ActivePaths::new().resolve() else {
        return;
    };
    let bin = dirs.data.join("bin");
    println!(
        "{}",
        crate::t!("cli-lib-php-path-hint", path = bin.display().to_string())
    );
    println!("{}", crate::t!("cli-lib-php-path-provides"));
    if let Some(existing) = first_php_on_path() {
        if existing != bin.join("php") {
            println!(
                "{}",
                crate::t!(
                    "cli-lib-php-path-shadowed",
                    existing = existing.display().to_string(),
                    path = bin.display().to_string()
                )
            );
        }
    }
}

/// First `php` executable found on `PATH`, if any.
fn first_php_on_path() -> Option<std::path::PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join("php"))
        .find(|candidate| candidate.is_file())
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
    use std::path::{Path, PathBuf};
    use yerd_ipc::Request;

    #[test]
    fn updates_path_block_skips_tools_kept_off_path() {
        let cases = [
            ("go", true),
            ("node", true),
            ("rustup", false),
            ("laravel-cli", false),
            ("adminer", false),
        ];
        for (tool, want) in cases {
            let start = Request::InstallToolStreamed {
                tool: tool.to_owned(),
            };
            assert_eq!(updates_path_block(&start), want, "{tool}");
        }
    }

    #[test]
    fn render_for_uses_the_xdebug_table_only_for_xdebug_commands() {
        use clap::Parser;
        let reply = yerd_ipc::Response::PhpVersions {
            installed: vec![yerd_core::PhpVersion::new(8, 4)],
            default: yerd_core::PhpVersion::new(8, 4),
            updates: Box::default(),
            settings: std::collections::BTreeMap::new(),
            version_settings: Box::default(),
            directives: Box::default(),
            ffi_versions: Box::default(),
            libvips_found: None,
            xdebug: Box::default(),
            xdebug_versions: Box::new(vec![yerd_core::PhpVersion::new(8, 4)]),
            pool: Box::default(),
        };
        let error = yerd_ipc::Response::Error {
            code: yerd_ipc::ErrorCode::NotFound,
            message: "nope".into(),
        };
        let xdebug = crate::cli::Cli::try_parse_from(["yerd", "xdebug", "status"]).unwrap();
        let php = crate::cli::Cli::try_parse_from(["yerd", "status"]).unwrap();
        for json in [false, true] {
            for resp in [&reply, &error] {
                assert_eq!(
                    render_for(&xdebug.command, resp, json),
                    map::render_xdebug_status(resp, json)
                );
                assert_eq!(
                    render_for(&php.command, resp, json),
                    map::render(resp, json)
                );
            }
        }
        assert_ne!(
            render_for(&xdebug.command, &reply, false),
            map::render(&reply, false)
        );
    }

    // ─── canonicalize_unpark ────────────────────────────────────────

    #[test]
    fn canonicalize_unpark_resolves_existing_path() {
        let tmp = tempfile::tempdir().unwrap();
        let nested = tmp.path().join("sub");
        std::fs::create_dir(&nested).unwrap();
        let req = Request::Unpark {
            path: nested.to_string_lossy().into_owned(),
        };
        let out = canonicalize_unpark(req);
        let Request::Unpark { path } = out else {
            panic!("expected Unpark");
        };
        let canon = std::fs::canonicalize(&nested).unwrap();
        assert_eq!(path, canon.to_string_lossy());
    }

    #[test]
    fn canonicalize_unpark_leaves_missing_path_untouched() {
        let raw = "/no/such/dir/that/exists/anywhere-xyz";
        let req = Request::Unpark {
            path: raw.to_owned(),
        };
        match canonicalize_unpark(req) {
            Request::Unpark { path } => assert_eq!(path, raw),
            _ => panic!("expected Unpark"),
        }
    }

    #[test]
    fn canonicalize_unpark_passes_through_other_requests() {
        assert_eq!(canonicalize_unpark(Request::Ping), Request::Ping);
        let listed = canonicalize_unpark(Request::ListSites);
        assert_eq!(listed, Request::ListSites);
    }

    // ─── canonicalize_park_path ─────────────────────────────────────

    #[test]
    fn canonicalize_park_path_resolves_dot_against_cwd() {
        let out = canonicalize_park_path(Request::Park {
            path: PathBuf::from("."),
        })
        .unwrap();

        let Request::Park { path } = out else {
            panic!("expected Park");
        };
        assert_eq!(path, std::fs::canonicalize(".").unwrap());
    }

    #[test]
    fn canonicalize_park_path_canonicalises_absolute_path() {
        let tmp = tempfile::tempdir().unwrap();
        let out = canonicalize_park_path(Request::Park {
            path: tmp.path().to_path_buf(),
        })
        .unwrap();
        let Request::Park { path } = out else {
            panic!("expected Park");
        };
        assert_eq!(path, std::fs::canonicalize(tmp.path()).unwrap());
    }

    #[test]
    fn canonicalize_park_path_missing_dir_is_usage_error() {
        let err = canonicalize_park_path(Request::Park {
            path: PathBuf::from("/no/such/park/root-xyz"),
        })
        .unwrap_err();
        assert!(matches!(err, ClientError::Usage(_)));
    }

    #[test]
    fn canonicalize_park_path_passes_through_other_requests() {
        assert_eq!(
            canonicalize_park_path(Request::Ping).unwrap(),
            Request::Ping
        );
    }

    // ─── absolutise_db_paths ──────────────────────────────────────

    #[test]
    fn absolutise_db_paths_restore_existing_file_is_kept_absolute() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("dump.sql");
        std::fs::write(&file, b"-- sql").unwrap();
        let req = Request::RestoreDatabase {
            service: "mysql".into(),
            name: "app".into(),
            path: file.clone(),
            replace: true,
            skip_snapshot: true,
        };
        let out = absolutise_db_paths(req).unwrap();
        let Request::RestoreDatabase {
            path,
            service,
            name,
            replace,
            skip_snapshot,
        } = out
        else {
            panic!("expected RestoreDatabase");
        };
        assert_eq!(service, "mysql");
        assert_eq!(name, "app");
        assert!(replace);
        assert!(skip_snapshot);
        assert_eq!(path, file);
    }

    #[cfg(unix)]
    #[test]
    fn absolutise_db_paths_keeps_the_symlink_name_the_user_typed() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("latest-dump");
        std::fs::write(&target, b"gz").unwrap();
        let link = tmp.path().join("dump.sql.gz");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        for req in [
            Request::RestoreDatabase {
                service: "mysql".into(),
                name: "app".into(),
                path: link.clone(),
                replace: true,
                skip_snapshot: false,
            },
            Request::ImportDatabase {
                service: "mysql".into(),
                name: "app".into(),
                path: link.clone(),
            },
        ] {
            let path = match absolutise_db_paths(req).unwrap() {
                Request::RestoreDatabase { path, .. } | Request::ImportDatabase { path, .. } => {
                    path
                }
                other => panic!("unexpected {other:?}"),
            };
            assert_eq!(path, link);
        }
    }

    #[test]
    fn absolutise_db_paths_refuses_a_directory_source() {
        let tmp = tempfile::tempdir().unwrap();
        for req in [
            Request::RestoreDatabase {
                service: "mysql".into(),
                name: "app".into(),
                path: tmp.path().to_path_buf(),
                replace: true,
                skip_snapshot: false,
            },
            Request::ImportDatabase {
                service: "mysql".into(),
                name: "app".into(),
                path: tmp.path().to_path_buf(),
            },
        ] {
            let err = absolutise_db_paths(req).unwrap_err();
            assert!(matches!(err, ClientError::Usage(_)), "got: {err:?}");
            assert!(err.to_string().contains("not a file"), "{err}");
        }
    }

    #[test]
    fn absolutise_db_paths_restore_missing_file_is_usage_error() {
        let req = Request::RestoreDatabase {
            service: "mysql".into(),
            name: "app".into(),
            path: PathBuf::from("/no/such/backup-file-xyz.sql"),
            replace: true,
            skip_snapshot: false,
        };
        let err = absolutise_db_paths(req).unwrap_err();
        assert!(matches!(err, ClientError::Usage(_)), "got: {err:?}");
        assert!(err.to_string().contains("cannot read backup file"));
    }

    #[test]
    fn absolutise_db_paths_backup_relative_is_absolutised() {
        let req = Request::BackupDatabase {
            service: "mysql".into(),
            name: "app".into(),
            path: PathBuf::from("rel/app.sql"),
        };
        let out = absolutise_db_paths(req).unwrap();
        let Request::BackupDatabase { path, .. } = out else {
            panic!("expected BackupDatabase");
        };
        assert!(
            path.is_absolute(),
            "backup path should be absolutised: {path:?}"
        );
        assert!(path.ends_with("rel/app.sql"));
    }

    #[test]
    fn absolutise_db_paths_backup_absolute_is_unchanged() {
        let abs = PathBuf::from("/var/tmp/app.sql");
        let req = Request::BackupDatabase {
            service: "mysql".into(),
            name: "app".into(),
            path: abs.clone(),
        };
        let out = absolutise_db_paths(req).unwrap();
        match out {
            Request::BackupDatabase { path, .. } => assert_eq!(path, abs),
            _ => panic!("expected BackupDatabase"),
        }
    }

    #[test]
    fn absolutise_db_paths_import_existing_file_is_kept_absolute() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("dump.sql.gz");
        std::fs::write(&file, b"gz").unwrap();
        let req = Request::ImportDatabase {
            service: "mysql".into(),
            name: "app".into(),
            path: file.clone(),
        };
        let Request::ImportDatabase {
            path,
            service,
            name,
        } = absolutise_db_paths(req).unwrap()
        else {
            panic!("expected ImportDatabase");
        };
        assert_eq!(service, "mysql");
        assert_eq!(name, "app");
        assert_eq!(path, file);
    }

    #[test]
    fn absolutise_db_paths_import_missing_file_is_usage_error() {
        let req = Request::ImportDatabase {
            service: "mysql".into(),
            name: "app".into(),
            path: PathBuf::from("/no/such/import-file-xyz.sql"),
        };
        let err = absolutise_db_paths(req).unwrap_err();
        assert!(matches!(err, ClientError::Usage(_)), "got: {err:?}");
    }

    #[test]
    fn absolutise_db_paths_other_request_passes_through() {
        let out = absolutise_db_paths(Request::Ping).unwrap();
        assert_eq!(out, Request::Ping);
    }

    // ─── absolutise ─────────────────────────────────────────────────

    #[test]
    fn absolutise_returns_absolute_path_unchanged() {
        let abs = Path::new("/etc/hosts");
        assert_eq!(absolutise(abs).unwrap(), abs.to_path_buf());
    }

    #[test]
    fn absolutise_joins_relative_onto_cwd() {
        let rel = Path::new("some/where.sql");
        let out = absolutise(rel).unwrap();
        assert!(out.is_absolute());
        let cwd = std::env::current_dir().unwrap();
        assert_eq!(out, cwd.join(rel));
    }

    // ─── looks_like_path ────────────────────────────────────────────

    #[test]
    fn looks_like_path_classifies_bare_words_vs_paths() {
        let cases: &[(&str, bool)] = &[
            ("project", false),
            ("my-app", false),
            (".", true),
            ("..", true),
            ("./project", true),
            ("~/sites/example", true),
            ("/abs/path", true),
        ];
        for (input, expected) in cases {
            assert_eq!(looks_like_path(input), *expected, "input {input:?}");
        }
    }

    // ─── resolve_link ───────────────────────────────────────────────

    #[test]
    fn resolve_link_no_args_uses_cwd_and_derives_name() {
        let req = resolve_link(None, None).unwrap();
        let Request::Link { name, path } = req else {
            panic!("expected Link");
        };
        let cwd = std::env::current_dir().unwrap();
        assert_eq!(path, cwd);
        let folder = cwd.file_name().and_then(|s| s.to_str()).unwrap_or("");
        assert_eq!(Some(name), yerd_core::folder_site_name(folder));
    }

    #[test]
    fn resolve_link_bare_word_uses_cwd_as_path() {
        let req = resolve_link(Some("myapp"), None).unwrap();
        let Request::Link { name, path } = req else {
            panic!("expected Link");
        };
        assert_eq!(name, "myapp");
        assert_eq!(path, std::env::current_dir().unwrap());
    }

    #[test]
    fn resolve_link_single_path_arg_derives_name() {
        let req = resolve_link(Some("../my-app"), None).unwrap();
        let Request::Link { name, path } = req else {
            panic!("expected Link");
        };
        assert_eq!(name, "my-app");
        assert!(path.is_absolute());
        assert!(path.ends_with("../my-app"));
    }

    #[test]
    fn resolve_link_strips_public_suffix_from_folder_name() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("laravel.com");
        let arg = dir.to_string_lossy().into_owned();
        let req = resolve_link(Some(&arg), None).unwrap();
        let Request::Link { name, path } = req else {
            panic!("expected Link");
        };
        assert_eq!(name, "laravel");
        assert!(path.ends_with("laravel.com"));
    }

    #[test]
    fn resolve_link_explicit_name_and_path_unchanged() {
        let req = resolve_link(Some("blog"), Some(Path::new("rel/blog"))).unwrap();
        let Request::Link { name, path } = req else {
            panic!("expected Link");
        };
        assert_eq!(name, "blog");
        assert!(path.is_absolute());
        assert!(path.ends_with("rel/blog"));
    }

    /// "weird/???" looks like a path (contains '/'), so the name is derived
    /// from its final component "???", which slugifies to `None`.
    #[test]
    fn resolve_link_undecipherable_name_errors() {
        let err = resolve_link(Some("weird/???"), None).unwrap_err();
        assert!(matches!(err, ClientError::Usage(_)), "got: {err:?}");
    }

    #[test]
    fn resolve_link_rejects_invalid_explicit_name() {
        let err = resolve_link(Some("bad name"), Some(Path::new("/x"))).unwrap_err();
        assert!(matches!(err, ClientError::Usage(_)), "got: {err:?}");
    }

    /// "" doesn't look like a path, so it's routed to explicit-name
    /// validation, which rejects an empty name.
    #[test]
    fn resolve_link_empty_string_name_errors() {
        let err = resolve_link(Some(""), None).unwrap_err();
        assert!(matches!(err, ClientError::Usage(_)), "got: {err:?}");
    }

    /// "/" normalises to the filesystem root, which has no `Normal`
    /// component left to derive a name from.
    #[test]
    fn resolve_link_root_path_has_no_file_name_errors() {
        let err = resolve_link(Some("/"), None).unwrap_err();
        assert!(matches!(err, ClientError::Usage(_)), "got: {err:?}");
    }

    #[test]
    fn resolve_link_trailing_curdir_derives_name() {
        let req = resolve_link(Some("some/dir/."), None).unwrap();
        let Request::Link { name, .. } = req else {
            panic!("expected Link");
        };
        assert_eq!(name, "dir");
    }

    #[test]
    fn resolve_link_trailing_parentdir_derives_name() {
        let req = resolve_link(Some("some/parent/child/.."), None).unwrap();
        let Request::Link { name, .. } = req else {
            panic!("expected Link");
        };
        assert_eq!(name, "parent");
    }

    // ─── normalize_lexically ────────────────────────────────────────

    #[test]
    fn normalize_lexically_cases() {
        let cases: &[(&str, &str)] = &[
            ("/home/user/myapp/.", "/home/user/myapp"),
            ("/home/user/myapp/..", "/home/user"),
            ("/a/b/../c", "/a/c"),
            ("/../../foo", "/../../foo"),
            ("/", "/"),
        ];
        for (input, expected) in cases {
            assert_eq!(
                normalize_lexically(Path::new(input)),
                Path::new(expected),
                "input {input:?}"
            );
        }
    }

    // ─── daemon_down_response ───────────────────────────────────────

    #[test]
    fn daemon_down_response_is_single_fail_diagnosis() {
        match daemon_down_response() {
            yerd_ipc::Response::Diagnoses { items } => {
                assert_eq!(items.len(), 1);
                assert_eq!(items[0].code, yerd_ipc::DiagnosisCode::DaemonDown);
                assert_eq!(items[0].severity, yerd_ipc::Severity::Fail);
                assert!(items[0].remedy.is_some());
            }
            other => panic!("expected Diagnoses, got {other:?}"),
        }
    }

    // ─── PATH helpers ───────────────────────────────────────────────

    /// The result depends on the host PATH, so any returned candidate (if one
    /// exists) must end in `php` and be a file.
    #[test]
    fn first_php_on_path_returns_option() {
        if let Some(p) = first_php_on_path() {
            assert!(p.ends_with("php"));
            assert!(p.is_file());
        }
    }

    /// Best-effort printer; must not panic regardless of environment.
    #[test]
    fn print_php_path_hint_runs() {
        print_php_path_hint();
    }
}
