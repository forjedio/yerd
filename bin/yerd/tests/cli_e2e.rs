//! End-to-end: drive the CLI client transport against a real daemon booted on
//! a tempdir, exercising every command through the socket. Only the IPC task is
//! spawned (no proxy/DNS) - none of the shipped commands touch them, and
//! skipping them keeps the test fast and CI-stable.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

#[cfg(unix)]
mod tests {
    use std::time::Duration;

    use tokio::sync::watch;

    use yerd::cli::{Command, DomainAction};
    use yerd::{map, transport};
    use yerd_ipc::{ErrorCode, Response};

    fn make_dirs(tmp: &std::path::Path) -> yerd_platform::PlatformDirs {
        yerd_platform::PlatformDirs {
            config: tmp.join("c"),
            data: tmp.join("d"),
            state: tmp.join("s"),
            cache: tmp.join("ca"),
            runtime: tmp.join("r"),
        }
    }

    /// Two distinct, currently-free, non-zero ports - required because a
    /// mutation persists the config and `validate()` rejects port 0 / equal.
    fn valid_config() -> yerd_config::Config {
        let a = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let b = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let (pa, pb) = (
            a.local_addr().unwrap().port(),
            b.local_addr().unwrap().port(),
        );
        drop(a);
        drop(b);
        assert_ne!(pa, pb);
        let mut cfg = yerd_config::Config::default();
        cfg.ports.http = pa;
        cfg.ports.https = pb;
        cfg.dns_port = 0;
        cfg
    }

    async fn send(sock: &std::path::Path, cmd: &Command) -> Response {
        let req = map::to_request(cmd).expect("map command");
        transport::exchange_at(sock, &req).await.expect("exchange")
    }

    /// Drives `Command::Link`'s CLI-side resolution (`resolve_link`) directly
    /// and exchanges the resulting `Request::Link` with the daemon -
    /// `Command::Link` never reaches `map::to_request`, so `send()` can't be
    /// used for it.
    async fn link(sock: &std::path::Path, name: &str, path: &std::path::Path) -> Response {
        let req = yerd::resolve_link(Some(name), Some(path)).expect("resolve_link");
        transport::exchange_at(sock, &req).await.expect("exchange")
    }

    fn site_names(resp: &Response) -> Vec<String> {
        match resp {
            Response::Sites { sites } => sites.iter().map(|s| s.site.name().to_owned()).collect(),
            other => panic!("expected Sites, got {other:?}"),
        }
    }

    async fn blog_is_secure(sock: &std::path::Path) -> bool {
        match send(sock, &Command::Sites).await {
            Response::Sites { sites } => sites
                .iter()
                .find(|s| s.site.name() == "blog")
                .expect("blog present")
                .site
                .secure(),
            other => panic!("expected Sites, got {other:?}"),
        }
    }

    /// `secure` then `unsecure` the already-promoted `blog` site, asserting the
    /// flag flips on and back off.
    async fn exercise_secure_toggle(sock: &std::path::Path) {
        assert!(matches!(
            send(
                sock,
                &Command::Secure {
                    name: "blog".into()
                }
            )
            .await,
            Response::Ok
        ));
        assert!(blog_is_secure(sock).await);
        assert!(matches!(
            send(
                sock,
                &Command::Unsecure {
                    name: "blog".into()
                }
            )
            .await,
            Response::Ok
        ));
        assert!(!blog_is_secure(sock).await);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[allow(clippy::too_many_lines)]
    async fn cli_commands_round_trip_against_daemon() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");

        let sites_root = tmp.path().join("Sites");
        std::fs::create_dir_all(sites_root.join("blog")).unwrap();
        let linked_dir = tmp.path().join("standalone");
        std::fs::create_dir_all(linked_dir.join("public")).unwrap();
        std::fs::write(linked_dir.join("artisan"), b"").unwrap();
        std::fs::write(linked_dir.join("public/index.php"), b"").unwrap();

        let daemon = yerdd::startup::bring_up_with_dirs(
            dirs.clone(),
            valid_config(),
            cfg_path.clone(),
            None,
        )
        .await
        .expect("bring_up_with_dirs");
        let sock = dirs.runtime.join("yerd.sock");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let state = daemon.state.clone();
        let ipc_task = tokio::spawn(yerdd::ipc_server::run(
            daemon.ipc_listener,
            state,
            shutdown_rx,
        ));
        let keep_alive = (
            daemon.lock,
            daemon.dns_bound,
            daemon.http_listener,
            daemon.https_listener,
            daemon.php_manager,
        );
        tokio::time::sleep(Duration::from_millis(100)).await;

        assert!(matches!(send(&sock, &Command::Ping).await, Response::Pong));

        assert!(matches!(
            send(
                &sock,
                &Command::Park {
                    path: sites_root.clone()
                }
            )
            .await,
            Response::Ok
        ));
        assert!(site_names(&send(&sock, &Command::Sites).await).contains(&"blog".to_owned()));

        assert!(matches!(
            link(&sock, "app", &linked_dir).await,
            Response::Ok
        ));
        assert!(site_names(&send(&sock, &Command::Sites).await).contains(&"app".to_owned()));
        match send(&sock, &Command::Sites).await {
            Response::Sites { sites } => {
                let app = sites.iter().find(|s| s.site.name() == "app").unwrap();
                assert_eq!(
                    app.site.web_subpath(),
                    std::path::Path::new("public"),
                    "linking a Laravel-shaped dir should auto-detect its web root"
                );
            }
            other => panic!("expected Sites, got {other:?}"),
        }

        let add = |site: &str, domain: &str| Command::Domain {
            action: DomainAction::Add {
                site: site.into(),
                domain: domain.into(),
            },
        };
        assert!(matches!(
            send(&sock, &add("app", "corp.test")).await,
            Response::Ok
        ));
        assert!(matches!(
            send(&sock, &add("app", "*.app.test")).await,
            Response::Ok
        ));
        assert!(matches!(
            send(
                &sock,
                &Command::Domain {
                    action: DomainAction::Primary {
                        site: "app".into(),
                        domain: "corp.test".into(),
                    },
                },
            )
            .await,
            Response::Ok
        ));
        match send(&sock, &Command::Sites).await {
            Response::Sites { sites } => {
                let app = sites.iter().find(|s| s.site.name() == "app").unwrap();
                assert_eq!(app.primary_domain.as_deref(), Some("corp.test"));
                assert!(app.domains.iter().any(|d| d == "corp.test"));
                assert!(app.domains.iter().any(|d| d == "*.app.test"));
            }
            other => panic!("expected Sites, got {other:?}"),
        }
        match send(&sock, &add("blog", "corp.test")).await {
            Response::Error { code, .. } => assert_eq!(code, ErrorCode::AlreadyExists),
            other => panic!("expected AlreadyExists error, got {other:?}"),
        }
        assert!(matches!(
            send(
                &sock,
                &Command::Domain {
                    action: DomainAction::Reset { site: "app".into() },
                },
            )
            .await,
            Response::Ok
        ));
        match send(&sock, &Command::Sites).await {
            Response::Sites { sites } => {
                let app = sites.iter().find(|s| s.site.name() == "app").unwrap();
                assert!(app.primary_domain.is_none());
                assert!(app.domains.is_empty());
            }
            other => panic!("expected Sites, got {other:?}"),
        }

        assert!(matches!(
            send(
                &sock,
                &Command::Use {
                    default: false,
                    first: "blog".into(),
                    version: Some("8.4".into())
                }
            )
            .await,
            Response::Ok
        ));
        match send(&sock, &Command::Sites).await {
            Response::Sites { sites } => {
                let blog = sites.iter().find(|s| s.site.name() == "blog").unwrap();
                assert_eq!(blog.site.php(), yerd_core::PhpVersion::new(8, 4));
                assert_eq!(blog.site.kind(), yerd_core::SiteKind::Parked);
            }
            other => panic!("expected Sites, got {other:?}"),
        }

        exercise_secure_toggle(&sock).await;

        match send(&sock, &Command::Status).await {
            Response::Status { report } => {
                assert_eq!(report.tld, "test");
                assert_eq!(report.daemon_pid, std::process::id());
                assert!(report.sites.linked >= 1);
                assert!(report.php.is_empty());
            }
            other => panic!("expected Status, got {other:?}"),
        }

        let diag = send(&sock, &Command::Doctor { action: None }).await;
        match &diag {
            Response::Diagnoses { items } => {
                assert!(items
                    .iter()
                    .any(|d| d.code == yerd_ipc::DiagnosisCode::NoPhpInstalled));
            }
            other => panic!("expected Diagnoses, got {other:?}"),
        }
        assert_eq!(map::render(&diag, false).code, 1, "FAIL → exit 1");
        assert_eq!(
            map::render(&diag, true).code,
            1,
            "JSON path agrees on exit 1"
        );

        match send(
            &sock,
            &Command::Doctor {
                action: Some(yerd::cli::DoctorAction::Fix),
            },
        )
        .await
        {
            Response::DoctorFix { report } => {
                assert!(report.performed.is_empty());
                assert!(report
                    .manual
                    .iter()
                    .any(|d| d.severity == yerd_ipc::Severity::Fail));
            }
            other => panic!("expected DoctorFix, got {other:?}"),
        }

        assert!(matches!(
            send(&sock, &Command::Unlink { name: "app".into() }).await,
            Response::Ok
        ));
        assert!(!site_names(&send(&sock, &Command::Sites).await).contains(&"app".to_owned()));

        match send(
            &sock,
            &Command::Unlink {
                name: "ghost".into(),
            },
        )
        .await
        {
            Response::Error { code, .. } => {
                assert_eq!(code, yerd_ipc::ErrorCode::NotFound);
            }
            other => panic!("expected Error, got {other:?}"),
        }

        let on_disk = std::fs::read_to_string(&cfg_path).expect("config written");
        let canonical = std::fs::canonicalize(&sites_root).unwrap();
        let canonical_str = canonical.to_string_lossy().into_owned();
        assert!(on_disk.contains(&canonical_str));

        match send(
            &sock,
            &Command::List {
                target: yerd::cli::ListTarget::Parked,
            },
        )
        .await
        {
            Response::Parked { paths } => {
                assert!(paths.contains(&canonical_str), "parked roots: {paths:?}");
            }
            other => panic!("expected Parked, got {other:?}"),
        }

        assert!(matches!(
            send(
                &sock,
                &Command::Unpark {
                    path: canonical.clone()
                }
            )
            .await,
            Response::Ok
        ));
        match send(
            &sock,
            &Command::List {
                target: yerd::cli::ListTarget::Parked,
            },
        )
        .await
        {
            Response::Parked { paths } => {
                assert!(!paths.contains(&canonical_str), "parked roots: {paths:?}");
            }
            other => panic!("expected Parked, got {other:?}"),
        }

        assert!(matches!(
            send(&sock, &Command::Unpark { path: canonical }).await,
            Response::Ok
        ));

        let adminer_domain = |domain: Option<&str>| Command::Adminer {
            action: yerd::cli::AdminerAction::Domain {
                domain: domain.map(str::to_owned),
            },
        };
        assert!(matches!(
            send(&sock, &adminer_domain(Some("db.test"))).await,
            Response::Ok
        ));
        match send(&sock, &adminer_domain(None)).await {
            Response::Tools { tools } => {
                let adminer = tools.iter().find(|t| t.id == "adminer").unwrap();
                let status = adminer.web_tool.as_ref().unwrap();
                assert_eq!(status.domain, "db.test");
                assert_eq!(status.conflict, None);
            }
            other => panic!("expected Tools, got {other:?}"),
        }

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(5), ipc_task).await;
        drop(keep_alive);
    }

    /// Drives the real `yerd mcp` session loop against a real daemon over the
    /// real socket: an agent's tool call must come back as live daemon data, and
    /// the GUI's toggle must be what gates it.
    ///
    /// The session starts `Disabled` and the toggle is flipped on before the
    /// first call, so this also covers the mid-session enable: the gate re-polls
    /// the daemon on each blocked call, reaching an already-running agent.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[allow(clippy::too_many_lines)]
    async fn mcp_session_serves_tools_gated_by_the_daemons_toggle() {
        use yerd_mcp::{Availability, Server};

        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");
        let sites_root = tmp.path().join("Sites");
        std::fs::create_dir_all(sites_root.join("blog")).unwrap();

        let daemon = yerdd::startup::bring_up_with_dirs(
            dirs.clone(),
            valid_config(),
            cfg_path.clone(),
            None,
        )
        .await
        .expect("bring_up_with_dirs");
        let sock = dirs.runtime.join("yerd.sock");
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let state = daemon.state.clone();
        let ipc_task = tokio::spawn(yerdd::ipc_server::run(
            daemon.ipc_listener,
            state,
            shutdown_rx,
        ));
        let keep_alive = (
            daemon.lock,
            daemon.dns_bound,
            daemon.http_listener,
            daemon.https_listener,
            daemon.php_manager,
        );
        tokio::time::sleep(Duration::from_millis(100)).await;

        assert!(matches!(
            send(
                &sock,
                &Command::Park {
                    path: sites_root.clone()
                }
            )
            .await,
            Response::Ok
        ));

        assert!(matches!(
            transport::exchange_at(&sock, &yerd_ipc::Request::SetMcpEnabled { enabled: true })
                .await
                .unwrap(),
            Response::Ok
        ));

        let stdin = format!(
            "{}\n{}\n{}\n",
            serde_json::json!({
                "jsonrpc": "2.0", "id": 1, "method": "initialize",
                "params": { "protocolVersion": yerd_mcp::LATEST_PROTOCOL_VERSION, "capabilities": {} },
            }),
            serde_json::json!({
                "jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": { "name": "list_sites", "arguments": {} },
            }),
            serde_json::json!({
                "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": { "name": "status", "arguments": {} },
            }),
        );
        let mut stdout: Vec<u8> = Vec::new();
        let sock_for_exchange = sock.clone();
        let _ = yerd::mcp_cmd::run_loop(
            std::io::Cursor::new(stdin.into_bytes()),
            &mut stdout,
            Server::new(Availability::Disabled, "9.9.9"),
            move |request, _timeout| {
                let sock = sock_for_exchange.clone();
                async move {
                    transport::exchange_at(&sock, &request)
                        .await
                        .map_err(|e| e.to_string())
                }
            },
        )
        .await;

        let replies: Vec<serde_json::Value> = String::from_utf8(stdout)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).expect("each line is one JSON message"))
            .collect();
        assert_eq!(replies.len(), 3);

        let sites_text = replies[1]
            .pointer("/result/content/0/text")
            .and_then(serde_json::Value::as_str)
            .expect("list_sites text");
        assert_eq!(
            replies[1].pointer("/result/isError"),
            Some(&serde_json::json!(false)),
            "enabling the toggle unblocked the running session: {sites_text}"
        );
        assert!(
            sites_text.contains("blog"),
            "the tool returned live daemon data: {sites_text}"
        );

        let status: serde_json::Value = serde_json::from_str(
            replies[2]
                .pointer("/result/content/0/text")
                .and_then(serde_json::Value::as_str)
                .expect("status text"),
        )
        .unwrap();
        assert_eq!(
            status["mcp_enabled"],
            serde_json::json!(true),
            "the status tool round-trips the setting the GUI writes"
        );
        assert!(
            status.get("daemon_pid").is_none(),
            "status is trimmed for agents"
        );

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(5), ipc_task).await;
        drop(keep_alive);
    }

    /// Per-version PHP config over the socket: `yerd set php ... --only 8.3`,
    /// `yerd php ini set/unset`, and the `NotFound` guard for an uninstalled
    /// version. PHP 8.3 is faked on disk (binaries only; no pool is running).
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[allow(clippy::too_many_lines)]
    async fn php_version_config_round_trips_against_daemon() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");

        let base = dirs.data.join("php").join("php-8.3");
        std::fs::create_dir_all(base.join("sbin")).unwrap();
        std::fs::create_dir_all(base.join("bin")).unwrap();
        std::fs::write(base.join("sbin").join("php-fpm"), b"x").unwrap();
        std::fs::write(base.join("bin").join("php"), b"x").unwrap();

        let daemon = yerdd::startup::bring_up_with_dirs(
            dirs.clone(),
            valid_config(),
            cfg_path.clone(),
            None,
        )
        .await
        .expect("bring_up_with_dirs");
        let sock = dirs.runtime.join("yerd.sock");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let state = daemon.state.clone();
        let ipc_task = tokio::spawn(yerdd::ipc_server::run(
            daemon.ipc_listener,
            state,
            shutdown_rx,
        ));
        let keep_alive = (
            daemon.lock,
            daemon.dns_bound,
            daemon.http_listener,
            daemon.https_listener,
            daemon.php_manager,
        );
        tokio::time::sleep(Duration::from_millis(100)).await;

        let v83 = yerd_core::PhpVersion::new(8, 3);
        let set_override = Command::Set {
            target: yerd::cli::SetTarget::Php {
                setting: "memory_limit".into(),
                value: "1G".into(),
                only: Some("8.3".into()),
            },
        };
        match send(&sock, &set_override).await {
            Response::PhpVersions {
                version_settings, ..
            } => {
                assert_eq!(
                    version_settings
                        .get(&v83)
                        .and_then(|m| m.get("memory_limit"))
                        .map(String::as_str),
                    Some("1G")
                );
            }
            other => panic!("expected PhpVersions, got {other:?}"),
        }

        match send(
            &sock,
            &Command::Set {
                target: yerd::cli::SetTarget::Php {
                    setting: "memory_limit".into(),
                    value: "1G".into(),
                    only: Some("8.4".into()),
                },
            },
        )
        .await
        {
            Response::Error { code, .. } => assert_eq!(code, ErrorCode::NotFound),
            other => panic!("expected NotFound, got {other:?}"),
        }

        let ini_set = Command::Php {
            action: yerd::cli::PhpAction::Ini {
                action: yerd::cli::PhpIniAction::Set {
                    version: "8.3".into(),
                    name: "xdebug.mode".into(),
                    value: "debug".into(),
                },
            },
        };
        match send(&sock, &ini_set).await {
            Response::PhpVersions { directives, .. } => {
                assert_eq!(
                    directives
                        .get(&v83)
                        .and_then(|m| m.get("xdebug.mode"))
                        .map(String::as_str),
                    Some("debug")
                );
            }
            other => panic!("expected PhpVersions, got {other:?}"),
        }

        let pool_set = Command::Php {
            action: yerd::cli::PhpAction::Pool {
                action: yerd::cli::PhpPoolAction::Set {
                    version: "8.3".into(),
                    name: "max_children".into(),
                    value: "32".into(),
                },
            },
        };
        match send(&sock, &pool_set).await {
            Response::PhpVersions { pool, .. } => {
                assert_eq!(
                    pool.get(&v83)
                        .and_then(|m| m.get("max_children"))
                        .map(String::as_str),
                    Some("32")
                );
            }
            other => panic!("expected PhpVersions, got {other:?}"),
        }

        let per_version_ini =
            std::fs::read_to_string(dirs.data.join("php-cli-8.3.ini")).expect("per-version ini");
        assert!(per_version_ini.contains("memory_limit = 1G\n"));
        assert!(per_version_ini.contains("xdebug.mode = debug\n"));
        assert!(
            !per_version_ini.contains("max_children"),
            "pool settings must not reach the CLI ini: {per_version_ini}"
        );
        let base_ini = std::fs::read_to_string(dirs.data.join("php-cli.ini")).expect("base ini");
        assert!(!base_ini.contains("memory_limit = 1G"));
        assert!(!base_ini.contains("xdebug.mode"));

        let on_disk = std::fs::read_to_string(&cfg_path).expect("config written");
        assert!(
            on_disk.contains("[php.version_settings.\"8.3\"]"),
            "{on_disk}"
        );
        assert!(on_disk.contains("[php.directives.\"8.3\"]"), "{on_disk}");
        assert!(on_disk.contains("[php.pool.\"8.3\"]"), "{on_disk}");

        let pool_unset = Command::Php {
            action: yerd::cli::PhpAction::Pool {
                action: yerd::cli::PhpPoolAction::Unset {
                    version: "8.3".into(),
                    name: "max_children".into(),
                },
            },
        };
        match send(&sock, &pool_unset).await {
            Response::PhpVersions { pool, .. } => {
                assert!(!pool.contains_key(&v83));
            }
            other => panic!("expected PhpVersions, got {other:?}"),
        }

        let ini_unset = Command::Php {
            action: yerd::cli::PhpAction::Ini {
                action: yerd::cli::PhpIniAction::Unset {
                    version: "8.3".into(),
                    name: "xdebug.mode".into(),
                },
            },
        };
        match send(&sock, &ini_unset).await {
            Response::PhpVersions { directives, .. } => {
                assert!(!directives.contains_key(&v83));
            }
            other => panic!("expected PhpVersions, got {other:?}"),
        }

        match send(
            &sock,
            &Command::Unset {
                target: yerd::cli::UnsetTarget::Php {
                    setting: "memory_limit".into(),
                    only: Some("8.3".into()),
                },
            },
        )
        .await
        {
            Response::PhpVersions {
                version_settings, ..
            } => {
                assert!(!version_settings.contains_key(&v83));
            }
            other => panic!("expected PhpVersions, got {other:?}"),
        }

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(5), ipc_task).await;
        drop(keep_alive);
    }

    /// `yerd xdebug status` and an `off` for an unconfigured version over the
    /// socket: both reply with `PhpVersions`, render to exit code 0 and leave
    /// no Xdebug entry behind. PHP 8.3 is faked on disk; nothing is downloaded.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn xdebug_status_and_off_render_against_daemon() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");

        let base = dirs.data.join("php").join("php-8.3");
        std::fs::create_dir_all(base.join("sbin")).unwrap();
        std::fs::create_dir_all(base.join("bin")).unwrap();
        std::fs::write(base.join("sbin").join("php-fpm"), b"x").unwrap();
        std::fs::write(base.join("bin").join("php"), b"x").unwrap();

        let daemon = yerdd::startup::bring_up_with_dirs(
            dirs.clone(),
            valid_config(),
            cfg_path.clone(),
            None,
        )
        .await
        .expect("bring_up_with_dirs");
        let sock = dirs.runtime.join("yerd.sock");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let state = daemon.state.clone();
        let ipc_task = tokio::spawn(yerdd::ipc_server::run(
            daemon.ipc_listener,
            state,
            shutdown_rx,
        ));
        let keep_alive = (
            daemon.lock,
            daemon.dns_bound,
            daemon.http_listener,
            daemon.https_listener,
            daemon.php_manager,
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
        let before = std::fs::read_to_string(&cfg_path).unwrap();

        let status = Command::Xdebug {
            action: yerd::cli::XdebugAction::Status,
        };
        let resp = send(&sock, &status).await;
        let rendered = map::render_xdebug_status(&resp, false);
        assert_eq!(rendered.code, 0, "{rendered:?}");
        assert!(rendered.stdout.contains("PHP 8.3"), "{rendered:?}");
        assert!(rendered.stdout.contains("9003"), "{rendered:?}");

        let off = Command::Xdebug {
            action: yerd::cli::XdebugAction::Off {
                version: Some("8.3".into()),
            },
        };
        let resp = send(&sock, &off).await;
        match &resp {
            Response::PhpVersions { xdebug, .. } => assert!(xdebug.is_empty()),
            other => panic!("expected PhpVersions, got {other:?}"),
        }
        assert_eq!(map::render_xdebug_status(&resp, false).code, 0);
        assert_eq!(std::fs::read_to_string(&cfg_path).unwrap(), before);

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(5), ipc_task).await;
        drop(keep_alive);
    }

    fn processes(action: yerd::cli::ProcessesAction) -> Command {
        Command::Processes { action }
    }

    fn listed_sites(resp: &Response) -> Vec<yerd_ipc::SiteProcessesEntry> {
        match resp {
            Response::SiteProcesses { sites } => sites.clone(),
            other => panic!("expected SiteProcesses, got {other:?}"),
        }
    }

    fn defaults_cmd(
        idle_minutes: Option<yerd::processes_cmd::OrDefault<u32>>,
        reset: Vec<yerd::processes_cmd::ResetArg>,
    ) -> Command {
        processes(yerd::cli::ProcessesAction::Defaults {
            idle_minutes,
            hold_secs: None,
            failure_cooldown_secs: None,
            run_timeout_secs: None,
            alive_secs: None,
            stop_grace_secs: None,
            log_max_mb: None,
            wake_on_shared: None,
            reset,
        })
    }

    /// `yerd processes` over the socket: add a definition, see it in the
    /// filtered JSON listing with its full command, edit it, change and clear
    /// the site's overrides, change and reset the global defaults, and remove
    /// it. The process is `manual`, so nothing is spawned.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[allow(clippy::too_many_lines)]
    async fn processes_commands_round_trip_against_daemon() {
        use yerd::cli::{ProcessModeArg, ProcessOptions, ProcessesAction};
        use yerd::processes_cmd::{self, EditFlags, OrDefault, ResetArg};

        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");
        let site_dir = tmp.path().join("blog");
        std::fs::create_dir_all(&site_dir).unwrap();

        let daemon = yerdd::startup::bring_up_with_dirs(
            dirs.clone(),
            valid_config(),
            cfg_path.clone(),
            None,
        )
        .await
        .expect("bring_up_with_dirs");
        let sock = dirs.runtime.join("yerd.sock");
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let state = daemon.state.clone();
        let ipc_task = tokio::spawn(yerdd::ipc_server::run(
            daemon.ipc_listener,
            state.clone(),
            shutdown_rx,
        ));
        let keep_alive = (
            daemon.lock,
            daemon.dns_bound,
            daemon.http_listener,
            daemon.https_listener,
            daemon.php_manager,
        );
        tokio::time::sleep(Duration::from_millis(100)).await;

        assert!(matches!(link(&sock, "blog", &site_dir).await, Response::Ok));

        let command = "php artisan queue:work --tries=3 --timeout=90 && echo a long command line";
        let added = send(
            &sock,
            &processes(ProcessesAction::Add {
                site: "blog".into(),
                name: "queue".into(),
                command: command.into(),
                options: ProcessOptions {
                    mode: Some(ProcessModeArg::Manual),
                    ..ProcessOptions::default()
                },
            }),
        )
        .await;
        assert!(matches!(added, Response::Ok), "got {added:?}");

        let list = send(
            &sock,
            &processes(ProcessesAction::List {
                site: Some("blog".into()),
            }),
        )
        .await;
        let sites = listed_sites(&list);
        let json = processes_cmd::render_site_processes(&sites, Some("blog"), true);
        let value: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(value["sites"][0]["site"], "blog");
        assert_eq!(value["sites"][0]["processes"][0]["spec"]["name"], "queue");
        assert_eq!(
            value["sites"][0]["processes"][0]["spec"]["command"],
            command
        );
        assert_eq!(value["sites"][0]["processes"][0]["spec"]["mode"], "manual");
        let human = processes_cmd::render_site_processes(&sites, Some("blog"), false);
        assert!(human.stdout.contains(command), "{human:?}");

        let options = ProcessOptions {
            ready: Some(OrDefault::Value(yerd_core::site_process::Readiness::Delay(
                2,
            ))),
            ..ProcessOptions::default()
        };
        let update = processes_cmd::edit_request(
            &sites,
            "blog",
            "queue",
            EditFlags {
                new_name: Some("worker"),
                command: None,
                no_cwd: false,
                options: &options,
            },
        )
        .unwrap();
        let edited = transport::exchange_at(&sock, &update).await.unwrap();
        assert!(matches!(edited, Response::Ok), "got {edited:?}");
        let sites =
            listed_sites(&send(&sock, &processes(ProcessesAction::List { site: None })).await);
        let worker = &sites[0].processes[0].spec;
        assert_eq!(worker.name, "worker");
        assert_eq!(worker.command, command);
        assert_eq!(
            worker.readiness,
            Some(yerd_core::site_process::Readiness::Delay(2))
        );

        let settings = |idle: OrDefault<u32>| {
            processes(ProcessesAction::Settings {
                site: "blog".into(),
                idle_timeout: Some(idle),
                wake_on_shared: None,
            })
        };
        assert!(matches!(
            send(&sock, &settings(OrDefault::Value(4))).await,
            Response::Ok
        ));
        let sites =
            listed_sites(&send(&sock, &processes(ProcessesAction::List { site: None })).await);
        assert_eq!(sites[0].idle_timeout_minutes, 4);
        assert_eq!(sites[0].idle_timeout_override, Some(4));
        assert!(matches!(
            send(&sock, &settings(OrDefault::Default)).await,
            Response::Ok
        ));
        let sites =
            listed_sites(&send(&sock, &processes(ProcessesAction::List { site: None })).await);
        assert_eq!(sites[0].idle_timeout_override, None);

        match send(&sock, &defaults_cmd(Some(OrDefault::Value(25)), Vec::new())).await {
            Response::SiteProcessDefaults { defaults, built_in } => {
                assert_eq!(defaults.idle_minutes, 25);
                assert_eq!(built_in.idle_minutes, 15);
            }
            other => panic!("expected SiteProcessDefaults, got {other:?}"),
        }
        let sites =
            listed_sites(&send(&sock, &processes(ProcessesAction::List { site: None })).await);
        assert_eq!(sites[0].idle_timeout_minutes, 25);
        let shown = send(&sock, &defaults_cmd(None, Vec::new())).await;
        let rendered = map::render(&shown, false);
        assert!(
            rendered.stdout.contains("25  (built-in: 15)"),
            "{rendered:?}"
        );
        match send(&sock, &defaults_cmd(None, vec![ResetArg::All])).await {
            Response::SiteProcessDefaults { defaults, built_in } => {
                assert_eq!(defaults, built_in);
            }
            other => panic!("expected SiteProcessDefaults, got {other:?}"),
        }

        let log_limit = |log_max_mb: OrDefault<u32>, reset: Vec<ResetArg>| {
            processes(ProcessesAction::Defaults {
                idle_minutes: None,
                hold_secs: None,
                failure_cooldown_secs: None,
                run_timeout_secs: None,
                alive_secs: None,
                stop_grace_secs: None,
                log_max_mb: Some(log_max_mb),
                wake_on_shared: None,
                reset,
            })
        };
        match send(&sock, &log_limit(OrDefault::Value(40), Vec::new())).await {
            Response::SiteProcessDefaults { defaults, built_in } => {
                assert_eq!(defaults.log_max_mb, 40);
                assert_eq!(built_in.log_max_mb, 10);
            }
            other => panic!("expected SiteProcessDefaults, got {other:?}"),
        }
        let rendered = map::render(&send(&sock, &defaults_cmd(None, Vec::new())).await, false);
        assert!(
            rendered.stdout.contains("40  (built-in: 10)"),
            "{rendered:?}"
        );
        match send(
            &sock,
            &defaults_cmd(
                None,
                vec![ResetArg::Field(
                    yerd_core::site_process::SiteProcessDefaultField::LogMaxMb,
                )],
            ),
        )
        .await
        {
            Response::SiteProcessDefaults { defaults, built_in } => {
                assert_eq!(defaults, built_in);
            }
            other => panic!("expected SiteProcessDefaults, got {other:?}"),
        }
        match send(&sock, &log_limit(OrDefault::Value(40), Vec::new())).await {
            Response::SiteProcessDefaults { defaults, .. } => assert_eq!(defaults.log_max_mb, 40),
            other => panic!("expected SiteProcessDefaults, got {other:?}"),
        }
        match send(&sock, &log_limit(OrDefault::Default, Vec::new())).await {
            Response::SiteProcessDefaults { defaults, built_in } => {
                assert_eq!(defaults, built_in);
            }
            other => panic!("expected SiteProcessDefaults, got {other:?}"),
        }

        let wake_off = map::render(
            &send(
                &sock,
                &processes(ProcessesAction::Settings {
                    site: "blog".into(),
                    idle_timeout: None,
                    wake_on_shared: Some(OrDefault::Value(false)),
                }),
            )
            .await,
            false,
        );
        assert_eq!(wake_off.code, 0, "{wake_off:?}");

        let zero_idle = yerd_ipc::Request::SetSiteProcessSettings {
            site: "blog".into(),
            idle_timeout_minutes: Some(0),
            wake_on_shared: None,
            reset_idle_timeout: false,
            reset_wake_on_shared: false,
        };
        match transport::exchange_at(&sock, &zero_idle).await.unwrap() {
            Response::Error { code, .. } => assert_eq!(code, ErrorCode::InvalidSetting),
            other => panic!("expected InvalidSetting, got {other:?}"),
        }

        match send(
            &sock,
            &processes(ProcessesAction::Logs {
                site: "blog".into(),
                name: "nope".into(),
                lines: 10,
            }),
        )
        .await
        {
            Response::Error { code, .. } => assert_eq!(code, ErrorCode::NotFound),
            other => panic!("expected NotFound, got {other:?}"),
        }

        assert!(matches!(
            send(
                &sock,
                &processes(ProcessesAction::Remove {
                    site: "blog".into(),
                    name: "worker".into(),
                }),
            )
            .await,
            Response::Ok
        ));
        let sites =
            listed_sites(&send(&sock, &processes(ProcessesAction::List { site: None })).await);
        assert_eq!(sites.len(), 1, "the wake override keeps the entry");
        assert!(sites[0].processes.is_empty());

        state.site_processes.shutdown().await;
        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(5), ipc_task).await;
        drop(keep_alive);
    }

    async fn poll_job(sock: &std::path::Path, job_id: &str) -> (yerd_ipc::JobState, Vec<String>) {
        let mut log = Vec::new();
        for _ in 0..200 {
            let resp = transport::exchange_at(
                sock,
                &yerd_ipc::Request::JobStatus {
                    job_id: job_id.to_owned(),
                    cursor: log.len() as u64,
                },
            )
            .await
            .expect("exchange");
            match resp {
                Response::JobProgress {
                    state, log: lines, ..
                } => {
                    log.extend(lines);
                    if state != yerd_ipc::JobState::Running {
                        return (state, log);
                    }
                }
                other => panic!("expected JobProgress, got {other:?}"),
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("apply job did not finish: {log:?}");
    }

    /// `yerd init` over the socket: applying a committed `.yerd.toml` links the
    /// folder with its HTTPS flag, extra domain and header. A later per-site
    /// command writes only `.yerd.local.toml`, until an export moves the change
    /// into `.yerd.toml`. The file has no `php`, so nothing is installed.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[allow(clippy::too_many_lines)]
    async fn init_applies_a_project_file_and_keeps_changes_local() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");
        let project = tmp.path().join("checkout");
        std::fs::create_dir_all(&project).unwrap();
        let file = project.join(".yerd.toml");
        std::fs::write(
            &file,
            "name = \"acme\"\nsecure = true\ndomains = [\"admin.acme\"]\n\n\
             [headers]\nX-Frame-Options = \"DENY\"\n",
        )
        .unwrap();

        let daemon = yerdd::startup::bring_up_with_dirs(
            dirs.clone(),
            valid_config(),
            cfg_path.clone(),
            None,
        )
        .await
        .expect("bring_up_with_dirs");
        let sock = dirs.runtime.join("yerd.sock");
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let ipc_task = tokio::spawn(yerdd::ipc_server::run(
            daemon.ipc_listener,
            daemon.state.clone(),
            shutdown_rx,
        ));
        let keep_alive = (
            daemon.lock,
            daemon.dns_bound,
            daemon.http_listener,
            daemon.https_listener,
            daemon.php_manager,
        );
        tokio::time::sleep(Duration::from_millis(100)).await;

        let started = transport::exchange_at(
            &sock,
            &yerd_ipc::Request::ApplyProjectConfig {
                path: project.clone(),
                contents: None,
                trust_processes: None,
            },
        )
        .await
        .expect("exchange");
        let Response::JobStarted { job_id } = started else {
            panic!("expected JobStarted, got {started:?}");
        };
        let (state, log) = poll_job(&sock, &job_id).await;
        assert_eq!(state, yerd_ipc::JobState::Succeeded, "{log:?}");

        match send(&sock, &Command::Sites).await {
            Response::Sites { sites } => {
                let acme = sites.iter().find(|s| s.site.name() == "acme").unwrap();
                assert!(acme.site.secure());
                assert!(acme.domains.contains(&"admin.acme.test".to_owned()));
            }
            other => panic!("expected Sites, got {other:?}"),
        }
        match transport::exchange_at(&sock, &yerd_ipc::Request::ListResponseHeaders)
            .await
            .expect("exchange")
        {
            Response::ResponseHeaders { headers } => {
                assert!(headers
                    .iter()
                    .any(|h| h.site == "acme" && h.name == "X-Frame-Options"));
            }
            other => panic!("expected ResponseHeaders, got {other:?}"),
        }

        let before = std::fs::read_to_string(&file).unwrap();
        assert!(before.contains("secure = true"), "{before}");
        assert!(matches!(
            send(
                &sock,
                &Command::Unsecure {
                    name: "acme".into()
                }
            )
            .await,
            Response::Ok
        ));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
        let local = project.join(".yerd.local.toml");
        let overrides = std::fs::read_to_string(&local).unwrap();
        assert!(overrides.contains("secure = false"), "{overrides}");

        let exported = transport::exchange_at(
            &sock,
            &yerd_ipc::Request::ExportProjectConfig {
                site: "acme".into(),
                dir: None,
            },
        )
        .await
        .expect("exchange");
        assert!(
            matches!(exported, Response::ProjectConfig { .. }),
            "{exported:?}"
        );
        let after = std::fs::read_to_string(&file).unwrap();
        assert!(after.contains("secure = false"), "{after}");
        assert!(after.contains("admin.acme"), "{after}");
        assert!(!local.exists());

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(5), ipc_task).await;
        drop(keep_alive);
    }

    /// Git by absolute path, without the machine's own settings or a
    /// repository the environment names.
    fn git(dir: &std::path::Path, args: &[&str]) {
        let mut command = std::process::Command::new("/usr/bin/git");
        for name in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
            "GIT_OBJECT_DIRECTORY",
            "GIT_ALTERNATE_OBJECT_DIRECTORIES",
            "GIT_NAMESPACE",
        ] {
            command.env_remove(name);
        }
        let status = command
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    async fn worktree(
        sock: &std::path::Path,
        action: &yerd::cli::WorktreeAction,
        path: &std::path::Path,
    ) -> Response {
        let req = yerd::worktree_cmd::request(action, path.to_path_buf()).unwrap();
        transport::exchange_at(sock, &req).await.expect("exchange")
    }

    /// A Laravel repository, and a PHP and Composer that do nothing.
    fn worktree_fixture(
        tmp: &std::path::Path,
        dirs: &yerd_platform::PlatformDirs,
    ) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;

        let php = dirs.data.join("php/php-8.3");
        for (file, contents) in [
            (php.join("bin/php"), "#!/bin/sh\nexit 0\n"),
            (php.join("sbin/php-fpm"), "#!/bin/sh\nexit 0\n"),
            (dirs.data.join("tools/composer/composer.phar"), ""),
        ] {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, contents).unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let shop = tmp.join("code/shop");
        std::fs::create_dir_all(shop.join("public")).unwrap();
        let shop = std::fs::canonicalize(shop).unwrap();
        for (file, contents) in [
            ("artisan", ""),
            ("public/index.php", ""),
            ("composer.json", "{}"),
            (".gitignore", ".env\n"),
        ] {
            std::fs::write(shop.join(file), contents).unwrap();
        }
        git(&shop, &["init", "-q", "-b", "main"]);
        git(&shop, &["add", "-A"]);
        git(&shop, &["commit", "-q", "-m", "first"]);
        std::fs::write(shop.join(".env"), "APP_URL=http://shop.test\n").unwrap();
        shop
    }

    /// `yerd worktree add`, `wait` and `remove` over the socket, with a script
    /// that does nothing in place of PHP and so of Composer.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn worktree_add_wait_and_remove_against_daemon() {
        use yerd::cli::WorktreeAction;
        use yerd::worktree_cmd::{add_spec, render_wait, site_around, split_add};

        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let shop = worktree_fixture(tmp.path(), &dirs);

        let mut cfg = valid_config();
        cfg.php.default = yerd_core::PhpVersion::new(8, 3);
        let cfg_path = dirs.config.join("yerd.toml");
        let mut daemon = yerdd::startup::bring_up_with_dirs(dirs.clone(), cfg, cfg_path, None)
            .await
            .expect("bring_up_with_dirs");
        let user_path = yerdd::worktree::UserPath::Fixed(Vec::new());
        std::sync::Arc::get_mut(&mut daemon.state)
            .unwrap()
            .worktrees = std::sync::Arc::new(yerdd::worktree::WorktreeManager::new(
            std::sync::Arc::new(yerdd::worktree::git::RealGit::new(user_path.clone())),
            std::sync::Arc::new(yerdd::worktree::ports::ProcessSteps),
            std::sync::Arc::new(yerdd::db_clone::EngineDatabases),
            user_path,
        ));
        let sock = dirs.runtime.join("yerd.sock");
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let ipc_task = tokio::spawn(yerdd::ipc_server::run(
            daemon.ipc_listener,
            daemon.state.clone(),
            shutdown_rx,
        ));
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(link(&sock, "shop", &shop).await, Response::Ok);

        let Response::Sites { sites } = send(&sock, &Command::Sites).await else {
            panic!("no site list");
        };
        let site = site_around(&sites, &shop.join("public")).unwrap();
        assert_eq!(site, "shop");
        let args = ["-b", "feature/a", "../shop-a", "--build", "skip"].map(str::to_owned);
        let spec = Box::new(add_spec(split_add(&args).unwrap(), site, &shop));
        let added = transport::exchange_at(&sock, &yerd_ipc::Request::WorktreeAdd { spec }).await;
        let Response::WorktreeProvision { provision } = added.unwrap() else {
            panic!("not added");
        };
        let folder = provision.path.unwrap();
        assert_eq!(folder, shop.with_file_name("shop-a"));
        let (state, log) = poll_job(&sock, &provision.job_id.unwrap()).await;
        assert_eq!(state, yerd_ipc::JobState::Succeeded, "{log:?}");

        let wait = WorktreeAction::Wait {
            path: None,
            timeout: 30,
        };
        let ready = worktree(&sock, &wait, &folder).await;
        assert_eq!(render_wait(&ready, false).code, 0, "{ready:?}");
        let listed = map::render(
            &worktree(&sock, &WorktreeAction::List, &folder).await,
            false,
        );
        assert!(listed
            .stdout
            .contains("feature-a.shop.test\tshop\tfeature/a\tready"));
        let stranger = worktree(&sock, &wait, &shop).await;
        assert_eq!(render_wait(&stranger, false).code, 3, "{stranger:?}");

        let remove = WorktreeAction::Remove {
            path: None,
            force: false,
            drop_database: false,
        };
        std::fs::write(folder.join("notes.txt"), "mine").unwrap();
        let dirty = worktree(&sock, &remove, &folder).await;
        assert!(
            matches!(
                dirty,
                Response::Error {
                    code: ErrorCode::WorktreeDirty,
                    ..
                }
            ),
            "{dirty:?}"
        );
        std::fs::remove_file(folder.join("notes.txt")).unwrap();
        let removed = worktree(&sock, &remove, &folder).await;
        assert_eq!(map::render(&removed, false).code, 0, "{removed:?}");
        assert!(!folder.exists());
        assert_eq!(
            site_names(&send(&sock, &Command::Sites).await),
            ["shop".to_owned()]
        );

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(5), ipc_task).await;
    }

    fn run_yerd(home: &std::path::Path, args: &[&str]) -> std::process::Output {
        std::process::Command::new(env!("CARGO_BIN_EXE_yerd"))
            .args(args)
            .env("LC_ALL", "en_US.UTF-8")
            .env("HOME", home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .output()
            .unwrap()
    }

    /// A database job command that fails before reaching the daemon still prints
    /// a machine-readable failure on stdout under `--json`, and exits 2.
    #[test]
    fn db_job_usage_failures_print_json_under_json() {
        let home = tempfile::tempdir().unwrap();
        let missing = home.path().join("missing.sql");
        let missing = missing.to_string_lossy().into_owned();
        for (args, needle) in [
            (
                vec!["--json", "db", "import", "mysql", "app", missing.as_str()],
                "cannot read backup file",
            ),
            (
                vec![
                    "--json",
                    "db",
                    "snapshot",
                    "restore",
                    "mysql",
                    "app",
                    "20261209T143005000Z",
                ],
                "--yes",
            ),
        ] {
            let out = run_yerd(home.path(), &args);
            assert_eq!(out.status.code(), Some(2), "{args:?} {out:?}");
            let stdout = String::from_utf8_lossy(&out.stdout);
            let parsed: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap();
            assert_eq!(parsed["state"], "failed", "{stdout}");
            assert!(
                parsed["error"].as_str().unwrap().contains(needle),
                "{stdout}"
            );
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(stderr.contains(needle), "{stderr}");
        }
        let out = run_yerd(home.path(), &["db", "import", "mysql", "app", &missing]);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }

    /// `db drop`, `db snapshot delete` and `s3 drop-bucket` without `--yes` and
    /// without a terminal are refused before any request is sent: exit 2 with the refusal, never
    /// the daemon-down exit (69) a sent request would produce in an empty home.
    #[test]
    fn destructive_db_commands_refuse_off_tty_without_yes() {
        let home = tempfile::tempdir().unwrap();
        for (args, refusal) in [
            (
                vec!["db", "drop", "postgres", "scratch_db"],
                "refusing to drop a database without confirmation",
            ),
            (
                vec![
                    "db",
                    "snapshot",
                    "delete",
                    "postgres",
                    "scratch_db",
                    "20261209T143005000Z",
                ],
                "refusing to delete a snapshot without confirmation",
            ),
            (
                vec!["s3", "drop-bucket", "user-uploads"],
                "refusing to delete a bucket without confirmation",
            ),
        ] {
            let out = run_yerd(home.path(), &args);
            assert_eq!(out.status.code(), Some(2), "{args:?} {out:?}");
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(stderr.contains(refusal), "{stderr}");
            assert!(stderr.contains("--yes"), "{stderr}");
            assert!(out.stdout.is_empty(), "{out:?}");
        }
    }

    /// A build dir has no install receipt, so it is not a headless install and
    /// `yerd daemon install` must refuse before touching any service manager.
    #[test]
    fn daemon_install_refuses_without_a_headless_receipt() {
        let home = tempfile::tempdir().unwrap();
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_yerd"))
            .args(["daemon", "install"])
            .env("LC_ALL", "en_US.UTF-8")
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path().join(".config"))
            .output()
            .unwrap();
        assert!(!out.status.success(), "{out:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("desktop app"), "{stderr}");
        assert!(stderr.contains("headless"), "{stderr}");
    }
}
