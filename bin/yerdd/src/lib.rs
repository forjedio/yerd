//! Yerd daemon - library shim.
//!
//! Binary-only crates don't expose a Rust API to integration tests
//! under `tests/`. This lib publishes the daemon's modules as a normal
//! crate so the lifecycle test can reach `bring_up_with_dirs`,
//! `DaemonError`, etc. All real logic lives in the individual modules;
//! this file is just `pub mod`s and a `run` entry point shared between
//! `main.rs` and the tests.

#![forbid(unsafe_code)]
#![allow(clippy::doc_markdown)]

pub mod about;
pub mod ansi;
pub mod args;
pub mod backend_resolver;
pub mod cert_store;
pub mod clickhouse_install;
pub mod codeigniter_url_sync;
pub mod create_site;
pub mod db_admin;
pub mod db_clone;
mod db_native;
pub mod detect_cache;
pub mod download;
pub mod dump_server;
pub mod elasticsearch_install;
pub mod error;
pub mod ext_install;
pub mod ffi_cache;
pub mod fs_watch;
pub mod insights;
pub mod ipc_server;
pub mod jobs;
pub mod lan_setup;
pub mod lan_sites;
pub mod laravel_app;
pub mod laravel_detect;
pub mod mail_site;
pub mod migration;
pub mod mongodb_install;
pub mod mutate;
pub mod network;
pub mod node_updates;
pub mod php_install;
pub mod php_updates;
pub mod project_file;
pub mod public_url;
pub mod s3_admin;
pub mod secure_fs;
pub mod self_update;
pub mod service_install;
pub mod service_updates;
pub mod services;
pub mod signals;
pub mod single_instance;
pub mod site_domains;
pub mod site_processes;
pub mod startup;
pub mod state;
pub mod tinker;
pub mod tld_change;
pub mod tool_updates;
pub mod tools;
pub mod tracing_init;
pub mod tunnel;
pub mod web_tools;
pub mod wordpress_detect;
pub mod wordpress_login;
pub mod wordpress_url_sync;
pub mod wordpress_users;
pub mod wordpress_versions;
pub mod worktree;
pub mod xdebug;

#[cfg(test)]
pub mod test_support;

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;

use crate::args::ServeArgs;
use crate::backend_resolver::DaemonBackendResolver;
use crate::error::DaemonError;
use crate::startup::Daemon;

/// What the run loop wants `main` to do after a graceful teardown: exit the
/// process, or re-exec it in place (a `RestartDaemon` request).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Normal shutdown - the process should exit.
    Exit,
    /// A restart was requested - `main` should re-exec the binary.
    Restart,
}

/// Build the reverse-proxy client-TLS bundle injected into the proxy: a
/// no-verify config for local/`.test` upstreams (self-signed dev backends), and
/// a public verifier over the bundled Mozilla roots for genuine public hosts.
///
/// This crate owns `webpki-roots` (banned in `yerd-proxy`); both configs are
/// built with an explicit `ring` provider so they don't depend on the
/// process-default `CryptoProvider` install order.
fn build_proxy_client_tls() -> Result<Arc<yerd_proxy::ProxyClientTls>, rustls::Error> {
    use rustls::crypto::ring::default_provider;
    use rustls::{ClientConfig, RootCertStore};

    let local = yerd_proxy::ProxyClientTls::no_verify_config()?;

    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let public = ClientConfig::builder_with_provider(Arc::new(default_provider()))
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth();

    Ok(Arc::new(yerd_proxy::ProxyClientTls::new(
        local,
        Arc::new(public),
    )))
}

/// Spawn the loopback tunnel origin listener `cloudflared` dials, serving it
/// with the shared router and the public host route map
/// ([`state::DaemonState::tunnel_routes`]). `None` when the listener failed to
/// bind at startup or the proxy client TLS bundle could not be built; sharing
/// is then unavailable but the daemon keeps running.
fn spawn_tunnel_listener(
    listener: Option<tokio::net::TcpListener>,
    public_url_prepend: Option<std::path::PathBuf>,
    state: &Arc<state::DaemonState>,
    shutdown_rx: watch::Receiver<bool>,
) -> Option<tokio::task::JoinHandle<Result<(), yerd_proxy::ProxyError>>> {
    let listener = listener?;
    let client_tls = match build_proxy_client_tls() {
        Ok(tls) => tls,
        Err(e) => {
            tracing::warn!(error = %e, "tunnel origin listener disabled: client TLS setup failed");
            return None;
        }
    };
    let resolver = Arc::new(DaemonBackendResolver {
        php_manager: state.php_manager.clone(),
        wordpress_sites: state.wordpress_sites.clone(),
        state: state.clone(),
        tap: state.insights.tap.clone(),
    });
    let binding = yerd_proxy::TunnelBinding {
        listener,
        routes: state.tunnel_routes.clone(),
        public_url_prepend,
    };
    let mut rx = shutdown_rx;
    Some(tokio::spawn(yerd_proxy::ProxyServer::serve_tunnel(
        binding,
        state.router.clone(),
        resolver,
        state.symlink_protection.clone(),
        client_tls,
        async move {
            let _ = rx.changed().await;
        },
    )))
}

/// Run the daemon to completion (until a shutdown signal or restart request).
///
/// `main` calls this inside a tokio runtime; integration tests call
/// `run_with_daemon` after seeding a `Daemon` via `bring_up_with_dirs`.
pub async fn run(args: ServeArgs) -> Result<Outcome, DaemonError> {
    let daemon = startup::bring_up(&args).await?;
    run_with_daemon(daemon).await
}

/// Drive an already-bootstrapped `Daemon` to completion.
#[doc(hidden)]
pub async fn run_with_daemon(daemon: Daemon) -> Result<Outcome, DaemonError> {
    let shutdown_tx = daemon.state.shutdown_tx.clone();
    let shutdown_rx = shutdown_tx.subscribe();
    let signal_task = tokio::spawn(signals::wait_for_shutdown(shutdown_tx));
    let result = run_until_shutdown(daemon, shutdown_rx).await;
    signal_task.abort();
    let _ = signal_task.await;
    result
}

/// Self-update poll wake interval. Short (15 min) so the wall-clock due-check
/// in `self_update::poll_if_due` recovers quickly after the process was
/// suspended. The default `MissedTickBehavior::Burst` means missed ticks from
/// runtime starvation (not suspend itself: a stalled monotonic clock accrues
/// no missed ticks) fire back-to-back on resume. Harmless either way: each is
/// awaited serially and `poll_if_due` wall-clock-gates every tick, so only the
/// first (or, on repeated fetch failures, the first few) actually fetch.
const SELF_UPDATE_WAKE: Duration = Duration::from_secs(15 * 60);

#[allow(clippy::too_many_lines)]
async fn run_until_shutdown(
    daemon: Daemon,
    shutdown_rx: watch::Receiver<bool>,
) -> Result<Outcome, DaemonError> {
    let dns_handle = spawn_dns(
        daemon.dns_bound,
        &daemon.dns_tld,
        daemon.state.dns_pending_tld.clone(),
        daemon.dns_answer,
        shutdown_rx.clone(),
    );

    let (lan_enabled, lan_tld, lan_dns_port, lan_setup_port) = {
        let cfg = daemon.state.config.lock().await;
        (
            cfg.lan_enabled,
            cfg.tld.as_str().to_owned(),
            cfg.dns_port,
            cfg.lan_setup_port,
        )
    };

    crate::site_processes::orphans::reap(&daemon.state.dirs).await;
    crate::site_processes::reconcile(&daemon.state, crate::site_processes::Launch::Deferred).await;
    let _site_process_gate = daemon
        .state
        .site_processes
        .spawn_launch_gate(daemon.state.clone(), shutdown_rx.clone());
    let site_process_sweeper = daemon
        .state
        .site_processes
        .spawn_idle_sweeper(shutdown_rx.clone());

    let proxy_handle = spawn_proxy(
        (daemon.http_listener, daemon.https_listener),
        &daemon.state,
        &daemon.php_manager,
        &daemon.cert_store,
        lan_enabled,
        shutdown_rx.clone(),
    )?;

    let lan_wp_prepend = daemon.tunnel_wp_prepend.clone();
    let tunnel_handle = spawn_tunnel_listener(
        daemon.tunnel_listener,
        daemon.tunnel_wp_prepend,
        &daemon.state,
        shutdown_rx.clone(),
    );
    crate::tunnel::orphans::reap(&daemon.state.dirs).await;
    crate::tools::cloudflared::migrate_cloudflared_now(&daemon.state.dirs).await;
    crate::tunnel::rebuild_routes(&daemon.state).await;
    match build_proxy_client_tls() {
        Ok(client_tls) => {
            crate::lan_sites::install(
                &daemon.state,
                client_tls,
                lan_wp_prepend,
                shutdown_rx.clone(),
            )
            .await;
        }
        Err(e) => {
            tracing::warn!(error = %e, "LAN site listeners disabled: client TLS setup failed");
        }
    }

    let redirect_probe_handle =
        spawn_redirect_probe(proxy_handle.is_some(), &daemon.state, shutdown_rx.clone());

    let lan_setup_handle = spawn_lan_setup(
        lan_enabled,
        daemon.lan_ip,
        lan_tld,
        lan_dns_port,
        lan_setup_port,
        &daemon.state,
        shutdown_rx.clone(),
    )
    .await;

    let ipc_handle = tokio::spawn(ipc_server::run(
        daemon.ipc_listener,
        daemon.state.clone(),
        shutdown_rx.clone(),
    ));

    let dump_handle = {
        let state = daemon.state.clone();
        tokio::spawn(crate::dump_server::run(state, shutdown_rx.clone()))
    };

    let insights_handle =
        crate::insights::spawn(daemon.state.insights.clone(), shutdown_rx.clone());

    let _network_probe = {
        let state = daemon.state.clone();
        tokio::spawn(async move {
            state
                .network
                .refresh(&state, crate::network::LoginShell::Probe)
                .await;
            state.network.mark_ready();
        })
    };

    let network_refresher = tokio::spawn(run_network_refresher(
        daemon.state.clone(),
        shutdown_rx.clone(),
    ));

    let update_check_handle =
        tokio::spawn(run_update_checks(daemon.state.clone(), shutdown_rx.clone()));

    let watch_handle = {
        let state = daemon.state.clone();
        let rx = shutdown_rx.clone();
        tokio::spawn(crate::fs_watch::run(state, rx))
    };

    let worktree_handle = {
        let state = daemon.state.clone();
        let mut rx = shutdown_rx.clone();
        tokio::spawn(async move {
            if state.network.wait_ready_or_shutdown(&mut rx).await {
                crate::worktree::watch::run(state, rx).await;
            }
        })
    };

    let mail_handle = daemon.mail_listener.map(|listener| {
        let store = daemon.state.mail_store.clone();
        let mut rx = shutdown_rx.clone();
        let resolver = Arc::new(crate::mail_site::RouterSiteResolver {
            router: daemon.state.router.clone(),
        });
        tokio::spawn(yerd_mail::serve(listener, store, resolver, async move {
            let _ = rx.changed().await;
        }))
    });

    let _autostart = {
        let state = daemon.state.clone();
        let renamed = daemon.renamed_sites;
        let new_app_sites = daemon.new_app_sites;
        tokio::spawn(async move {
            crate::services::auto_start_installed(state.clone()).await;
            crate::startup::sync_renamed_site_urls(&state, &renamed).await;
            crate::laravel_app::sync_new_sites(&state, &new_app_sites).await;
        })
    };
    let _tunnel_resume = tokio::spawn(crate::tunnel::supervise::resume(
        daemon.state.clone(),
        daemon
            .state
            .named_stop_epoch
            .load(std::sync::atomic::Ordering::SeqCst),
    ));

    let _ext_install = tokio::spawn(ensure_dump_extensions(
        daemon.state.clone(),
        shutdown_rx.clone(),
    ));

    let _pcov_shims = {
        let state = daemon.state.clone();
        let mut rx = shutdown_rx.clone();
        tokio::spawn(async move {
            if !state.network.wait_ready_or_shutdown(&mut rx).await {
                return;
            }
            crate::ipc_server::refresh_pcov_and_shims(&state).await;
            crate::ipc_server::write_cli_ini_now(&state).await;
        })
    };

    let _xdebug_refresh = {
        let state = daemon.state.clone();
        let mut rx = shutdown_rx.clone();
        tokio::spawn(async move {
            if !state.network.wait_ready_or_shutdown(&mut rx).await {
                return;
            }
            let dl = crate::network::downloader(&state).await;
            crate::xdebug::refresh_enabled(
                &state,
                &dl,
                &yerd_php::TokioCommandRunner,
                crate::ext_install::host_os_arch(),
                crate::xdebug::FETCH_DEADLINE,
            )
            .await;
        })
    };

    let _tool_shims = {
        let state = daemon.state.clone();
        tokio::spawn(async move {
            crate::ipc_server::prune_superseded_node(&state).await;
            crate::ipc_server::reconcile_tool_shims_now(&state).await;
            crate::ipc_server::reconcile_client_shims_now(&state).await;
        })
    };

    let mut wait_rx = shutdown_rx;
    let _ = wait_rx.changed().await;

    join_within(dns_handle, Duration::from_secs(10)).await;
    join_within(proxy_handle, Duration::from_secs(10)).await;
    join_within(tunnel_handle, Duration::from_secs(10)).await;
    join_within(redirect_probe_handle, Duration::from_secs(5)).await;
    join_within(lan_setup_handle, Duration::from_secs(5)).await;
    let _ = tokio::time::timeout(Duration::from_secs(5), ipc_handle).await;
    let _ = tokio::time::timeout(Duration::from_secs(5), dump_handle).await;
    let _ = tokio::time::timeout(Duration::from_secs(5), insights_handle).await;
    let _ = tokio::time::timeout(Duration::from_secs(5), update_check_handle).await;
    let _ = tokio::time::timeout(Duration::from_secs(5), network_refresher).await;
    let _ = tokio::time::timeout(Duration::from_secs(5), watch_handle).await;
    let _ = tokio::time::timeout(Duration::from_secs(5), worktree_handle).await;
    join_within(mail_handle, Duration::from_secs(5)).await;
    let _ = tokio::time::timeout(Duration::from_secs(5), site_process_sweeper).await;
    daemon.state.site_processes.shutdown().await;

    {
        let mut mgr = daemon.php_manager.lock().await;
        let _ = mgr.shutdown().await;
    }
    {
        let mut mgr = daemon.state.service_manager.lock().await;
        let _ = mgr.shutdown().await;
    }
    {
        let mut mgr = daemon.state.tunnel_manager.lock().await;
        let _ = mgr.shutdown().await;
    }

    let outcome = if daemon.state.restart_requested.load(Ordering::Acquire) {
        Outcome::Restart
    } else {
        Outcome::Exit
    };
    drop(daemon.lock);
    Ok(outcome)
}

/// Spawns the background task that keeps
/// [`crate::state::DaemonState::redirect_https_port`] in sync with a live
/// privileged-port redirect (the macOS port forwarder, installed by
/// `yerd elevate ports`) -
/// the only case where the daemon's own bound HTTPS port can diverge from
/// what's actually reachable without a restart. Returns `None` (spawning
/// nothing) when the proxy isn't running or the HTTPS listener bound its
/// well-known port directly, since neither case has anything to detect.
///
/// Ticks every [`REDIRECT_PROBE_INTERVAL`] - nothing triggers an immediate
/// re-check when `yerd elevate`/`unelevate ports` runs, so this poll is the
/// only way the daemon notices, but that's a rare, deliberate, manual action,
/// not a hot path: a slower tick just means a slightly longer window where a
/// freshly-elevated (or torn-down) redirect isn't yet reflected in the
/// HTTP→HTTPS `Location` header, which is a one-time, low-stakes staleness
/// worth trading for far fewer self-inflicted `loopback_port_reachable`
/// probes - each one is a bare TCP connect-and-close against the proxy's own
/// TLS listener, logged as a (harmless) "TLS handshake failed" at `-v`.
const REDIRECT_PROBE_INTERVAL: Duration = Duration::from_secs(60);

/// Spawn the LAN remote-setup bootstrap endpoint, or return `None` (leaving
/// `state.lan_setup_bound` false) when LAN is off, no LAN IP was discovered, the
/// CA can't be read, or the port won't bind.
///
/// The public CA bytes are read once from `state.ca_path`, whose basename is
/// asserted to be exactly `ca.cert.pem` first, then embedded into the installer
/// script. The endpoint only ever serves that script (which carries the public
/// CA, never the private key), and its SHA-256 is recorded in
/// `state.lan_setup_script_sha256` so `yerd remote-setup` prints the exact hash
/// the device will verify.
async fn spawn_lan_setup(
    lan_enabled: bool,
    lan_ip: Option<std::net::Ipv4Addr>,
    tld: String,
    dns_port: u16,
    setup_port: u16,
    state: &Arc<crate::state::DaemonState>,
    shutdown_rx: watch::Receiver<bool>,
) -> Option<tokio::task::JoinHandle<()>> {
    if !lan_enabled {
        return None;
    }
    let Some(lan_ip) = lan_ip else {
        tracing::warn!(
            "LAN on but no LAN IP discovered - remote-setup bootstrap disabled this boot"
        );
        return None;
    };

    let ca_path = &state.ca_path;
    if ca_path.file_name().and_then(|s| s.to_str()) != Some("ca.cert.pem") {
        tracing::error!(path = %ca_path.display(), "refusing to serve a non-`ca.cert.pem` file");
        return None;
    }
    let ca_pem = match std::fs::read(ca_path) {
        Ok(b) => b,
        Err(e) => {
            tracing::warn!(error = %e, "LAN setup: could not read CA - bootstrap disabled");
            return None;
        }
    };
    let Ok(ca_str) = std::str::from_utf8(&ca_pem) else {
        tracing::warn!("LAN setup: CA is not valid UTF-8 PEM - bootstrap disabled");
        return None;
    };
    let script = crate::lan_setup::pure::installer_script(lan_ip, &tld, dns_port, ca_str);
    let script_sha256 = crate::ext_install::sha256_hex(script.as_bytes());

    let bind = std::net::SocketAddr::from((std::net::Ipv4Addr::UNSPECIFIED, setup_port));
    let listener = match tokio::net::TcpListener::bind(bind).await {
        Ok(l) => l,
        Err(e) => {
            tracing::warn!(error = %e, port = setup_port, "LAN setup: bootstrap port busy - bootstrap disabled");
            return None;
        }
    };

    *state.lan_setup_script_sha256.lock().await = Some(script_sha256);
    state
        .lan_setup_bound
        .store(true, std::sync::atomic::Ordering::Relaxed);
    tracing::info!(port = setup_port, lan_ip = %lan_ip, "LAN remote-setup endpoint bound");

    let ctx = Arc::new(crate::lan_setup::SetupContext {
        script: script.into_bytes(),
        state: state.clone(),
    });
    Some(tokio::spawn(crate::lan_setup::serve(
        listener,
        ctx,
        shutdown_rx,
    )))
}

fn spawn_dns(
    bound: Option<yerd_dns::Bound>,
    tld: &yerd_core::Tld,
    pending: yerd_dns::PendingTld,
    dns_answer: yerd_dns::AnswerAddrs,
    shutdown_rx: watch::Receiver<bool>,
) -> Option<tokio::task::JoinHandle<Result<(), yerd_dns::DnsError>>> {
    let Some(bound) = bound else {
        tracing::warn!(
            "DNS responder disabled (degraded): dns_port couldn't bind - .test names won't resolve until the port is fixed and the daemon restarts"
        );
        return None;
    };
    let responder = yerd_dns::Responder::with_pending(tld.clone(), pending);
    let mut rx = shutdown_rx;
    Some(tokio::spawn(async move {
        bound
            .serve(responder, dns_answer, async move {
                let _ = rx.changed().await;
            })
            .await
    }))
}

fn spawn_proxy(
    listeners: (
        Option<tokio::net::TcpListener>,
        Option<tokio::net::TcpListener>,
    ),
    state: &Arc<state::DaemonState>,
    php_manager: &Arc<tokio::sync::Mutex<crate::backend_resolver::DaemonPhpManager>>,
    cert_store: &Arc<crate::cert_store::DaemonCertStore>,
    lan_enabled: bool,
    shutdown_rx: watch::Receiver<bool>,
) -> Result<Option<tokio::task::JoinHandle<Result<(), yerd_proxy::ProxyError>>>, DaemonError> {
    let (Some(http_listener), Some(tls_listener)) = listeners else {
        tracing::warn!(
            "web proxy disabled (degraded): no HTTP/HTTPS listeners - sites won't be served until the fallback ports are fixed and the daemon restarts"
        );
        return Ok(None);
    };
    let router = state.router.clone();
    let resolver = Arc::new(DaemonBackendResolver {
        php_manager: php_manager.clone(),
        wordpress_sites: state.wordpress_sites.clone(),
        state: state.clone(),
        tap: state.insights.tap.clone(),
    });
    let https = yerd_proxy::HttpsBinding {
        listener: tls_listener,
        public_port: state.redirect_https_port.clone(),
        cert_store: cert_store.clone(),
    };
    let mut rx = shutdown_rx;
    let login_tokens = state.wordpress_login_tokens.clone();
    let login_prepend_script = state.wordpress_login_prepend_script.clone();
    let symlink_protection = state.symlink_protection.clone();
    let client_tls = build_proxy_client_tls()?;
    Ok(Some(tokio::spawn(yerd_proxy::ProxyServer::serve(
        http_listener,
        Some(https),
        router,
        resolver,
        login_tokens,
        login_prepend_script,
        symlink_protection,
        client_tls,
        lan_enabled,
        async move {
            let _ = rx.changed().await;
        },
    ))))
}

async fn run_network_refresher(state: Arc<state::DaemonState>, mut rx: watch::Receiver<bool>) {
    let mut tick = tokio::time::interval(crate::network::RESOLVE_TTL);
    tick.tick().await;
    loop {
        tokio::select! {
            _ = tick.tick() => {
                state
                    .network
                    .refresh(&state, crate::network::LoginShell::UseCached)
                    .await;
            }
            _ = rx.changed() => break,
        }
    }
}

/// The PHP, Node, tool and service listing poll (every 12h, which also
/// refreshes the Tooling badge's pending-update set and the service update
/// cache) and self-update wake loop, once the network settings are resolved.
async fn run_update_checks(state: Arc<state::DaemonState>, mut rx: watch::Receiver<bool>) {
    if !state.network.wait_ready_or_shutdown(&mut rx).await {
        return;
    }
    let mut php_tick = tokio::time::interval(Duration::from_secs(12 * 60 * 60));
    let mut self_tick = tokio::time::interval(SELF_UPDATE_WAKE);
    loop {
        tokio::select! {
            _ = php_tick.tick() => {
                if !poll_listings_or_shutdown(&state, &mut rx).await {
                    break;
                }
            }
            _ = self_tick.tick() => {
                let dl = crate::network::downloader(&state).await;
                crate::self_update::poll_if_due(&state, &dl, yerd_update::UPDATE_PUBLIC_KEY)
                    .await;
            }
            _ = rx.changed() => break,
        }
    }
}

/// Polls the PHP, Node, tool and service listings; `false` when shutdown
/// interrupted it.
async fn poll_listings_or_shutdown(
    state: &Arc<state::DaemonState>,
    rx: &mut watch::Receiver<bool>,
) -> bool {
    let dl: Arc<dyn yerd_supervise::Downloader> = Arc::new(crate::network::downloader(state).await);
    let polls = async {
        tokio::join!(
            crate::php_updates::poll_and_refresh(
                state,
                dl.as_ref(),
                yerd_update::PHP_LISTING_PUBLIC_KEY
            ),
            crate::node_updates::poll_and_refresh(state, dl.as_ref()),
            crate::tool_updates::poll_and_recount(state, dl.as_ref()),
            crate::service_updates::poll_and_refresh(state, &dl),
        )
    };
    tokio::select! {
        _ = polls => true,
        _ = rx.changed() => false,
    }
}

async fn ensure_dump_extensions(state: Arc<state::DaemonState>, mut rx: watch::Receiver<bool>) {
    if !state.network.wait_ready_or_shutdown(&mut rx).await {
        return;
    }
    if state.config.lock().await.dumps.enabled {
        let dl = crate::network::downloader(&state).await;
        let replaced = crate::ext_install::ensure_for_installed(&state.dirs, &dl).await;
        crate::dump_server::restart_started_pools(&state, &replaced).await;
    }
}

async fn join_within<T>(handle: Option<tokio::task::JoinHandle<T>>, limit: Duration) {
    if let Some(handle) = handle {
        let _ = tokio::time::timeout(limit, handle).await;
    }
}

fn spawn_redirect_probe(
    proxy_running: bool,
    state: &Arc<crate::state::DaemonState>,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Option<tokio::task::JoinHandle<()>> {
    if !proxy_running || !state.https.fell_back {
        return None;
    }
    let state = state.clone();
    Some(tokio::spawn(async move {
        let mut tick = tokio::time::interval(REDIRECT_PROBE_INTERVAL);
        loop {
            tokio::select! {
                _ = tick.tick() => {
                    let active = tokio::task::spawn_blocking(|| {
                        use yerd_platform::PortRedirector;
                        yerd_platform::ActivePortRedirector::new().is_active()
                    })
                    .await
                    .unwrap_or(None);
                    let port = effective_redirect_port(state.https, active);
                    state.redirect_https_port.store(port, Ordering::Relaxed);
                }
                _ = shutdown_rx.changed() => break,
            }
        }
    }))
}

/// Port the HTTP→HTTPS redirect `Location` header should advertise, given the
/// HTTPS listener's bind status and a live
/// [`yerd_platform::PortRedirector::is_active`] probe result.
///
/// When the daemon bound the well-known port directly there's nothing to
/// correct. When it fell back to a rootless port, a live privileged-port
/// redirect (the macOS port forwarder, installed by `yerd elevate ports`) makes the
/// well-known port reachable too, so the redirect should advertise it instead
/// of leaking the internal fallback port into the browser's address bar. This
/// holds in LAN mode too: the loopback probe measures exactly whether `:443` is
/// reachable on-host (via the `elevate ports` redirect), so a LAN-enabled host
/// that hasn't elevated still advertises the reachable fallback port.
pub(crate) fn effective_redirect_port(
    https: yerd_ipc::PortStatus,
    redirect_active: Option<bool>,
) -> u16 {
    if !https.fell_back || redirect_active == Some(true) {
        https.requested
    } else {
        https.bound
    }
}

#[cfg(test)]
mod redirect_port_tests {
    use super::effective_redirect_port;

    fn status(requested: u16, bound: u16) -> yerd_ipc::PortStatus {
        yerd_ipc::PortStatus {
            requested,
            bound,
            fell_back: requested != bound,
        }
    }

    #[test]
    fn bound_on_well_known_port_ignores_the_probe() {
        assert_eq!(effective_redirect_port(status(443, 443), None), 443);
        assert_eq!(effective_redirect_port(status(443, 443), Some(false)), 443);
        assert_eq!(effective_redirect_port(status(443, 443), Some(true)), 443);
    }

    #[test]
    fn fallback_with_a_live_redirect_advertises_the_well_known_port() {
        assert_eq!(effective_redirect_port(status(443, 8443), Some(true)), 443);
    }

    #[test]
    fn fallback_without_a_live_redirect_advertises_the_bound_port() {
        assert_eq!(
            effective_redirect_port(status(443, 8443), Some(false)),
            8443
        );
        assert_eq!(effective_redirect_port(status(443, 8443), None), 8443);
    }
}
