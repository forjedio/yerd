//! End-to-end lifecycle test: bring the daemon up against a tempdir
//! `PlatformDirs`, exchange one `Ping` over IPC, signal shutdown,
//! assert clean exit.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

#[cfg(unix)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use interprocess::local_socket::tokio::Stream as IpcStream;
    use interprocess::local_socket::traits::tokio::Stream as _;
    use interprocess::local_socket::{GenericFilePath, ToFsName};
    use tokio::sync::watch;

    use yerd_ipc::{
        read_message, write_message, FrameDecoder, Request, Response, DEFAULT_MAX_FRAME,
    };

    fn make_dirs(tmp: &std::path::Path) -> yerd_platform::PlatformDirs {
        yerd_platform::PlatformDirs {
            config: tmp.join("c"),
            data: tmp.join("d"),
            state: tmp.join("s"),
            cache: tmp.join("ca"),
            runtime: tmp.join("r"),
        }
    }

    fn default_config() -> yerd_config::Config {
        let mut cfg = yerd_config::Config::default();
        cfg.ports.http = 0;
        cfg.ports.https = 0;
        cfg.dns_port = 0;
        cfg
    }

    /// Two distinct, currently-free, non-zero TCP ports. Required by any test
    /// that triggers `Config::save`: `validate()` rejects http==0 / https==0 /
    /// http==https, so the ports-0 trick above is un-persistable.
    fn free_ports() -> (u16, u16) {
        let a = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let b = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let pa = a.local_addr().unwrap().port();
        let pb = b.local_addr().unwrap().port();
        drop(a);
        drop(b);
        assert_ne!(pa, pb);
        (pa, pb)
    }

    fn valid_config() -> yerd_config::Config {
        let (http, https) = free_ports();
        let mut cfg = yerd_config::Config::default();
        cfg.ports.http = http;
        cfg.ports.https = https;
        cfg.dns_port = 0;
        cfg
    }

    /// A mutation (`Park`) over the real socket persists the config and is
    /// reflected by a follow-up `ListSites`. Uses valid (persistable) ports.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn park_round_trip_persists() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg = valid_config();
        let cfg_path = dirs.config.join("yerd.toml");

        let sites_root = tmp.path().join("Sites");
        std::fs::create_dir_all(sites_root.join("blog")).unwrap();

        let daemon = yerdd::startup::bring_up_with_dirs(dirs.clone(), cfg, cfg_path.clone(), None)
            .await
            .expect("bring_up_with_dirs");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });

        tokio::time::sleep(Duration::from_millis(100)).await;
        let ipc_sock = dirs.runtime.join("yerd.sock");

        let park = Request::Park {
            path: sites_root.clone(),
        };
        let resp = round_trip(&ipc_sock, &park).await;
        assert!(matches!(resp, Response::Ok), "park got {resp:?}");

        let resp = round_trip(&ipc_sock, &Request::ListSites).await;
        match resp {
            Response::Sites { sites } => {
                assert!(
                    sites.iter().any(|s| s.site.name() == "blog"),
                    "expected 'blog' in {sites:?}"
                );
            }
            other => panic!("expected Sites, got {other:?}"),
        }

        let on_disk = std::fs::read_to_string(&cfg_path).expect("config file written");
        let canonical = std::fs::canonicalize(&sites_root).unwrap();
        assert!(
            on_disk.contains(&canonical.to_string_lossy().into_owned()),
            "parked path missing from {on_disk}"
        );

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    /// A first start with a `language`-less config seeds the language from the
    /// OS locale, persists it, and reports it in `Status`.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn first_start_seeds_language_from_locale() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg = valid_config();
        assert_eq!(cfg.language, None);
        let cfg_path = dirs.config.join("yerd.toml");
        let locale = std::sync::Arc::new(yerd_platform::FakeLocaleSource::with("fr_FR.UTF-8"));

        let daemon =
            yerdd::startup::bring_up_with_dirs(dirs.clone(), cfg, cfg_path.clone(), Some(locale))
                .await
                .expect("bring_up_with_dirs");

        let on_disk = std::fs::read_to_string(&cfg_path).expect("config file written");
        assert!(on_disk.contains("language = \"fr\"\n"), "got {on_disk}");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });

        tokio::time::sleep(Duration::from_millis(100)).await;
        let ipc_sock = dirs.runtime.join("yerd.sock");
        match round_trip(&ipc_sock, &Request::Status).await {
            Response::Status { report } => {
                assert_eq!(report.language, Some(yerd_core::Language::Fr));
            }
            other => panic!("expected Status, got {other:?}"),
        }

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    /// A missing or unsupported locale leaves `language` unset on disk so a
    /// later start can still seed it. The daemon reports English meanwhile.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn first_start_without_a_supported_locale_does_not_persist_a_language() {
        for tag in [None, Some("C"), Some("POSIX"), Some("zh-Hant-TW")] {
            let tmp = tempfile::tempdir().unwrap();
            let dirs = make_dirs(tmp.path());
            let cfg = valid_config();
            let cfg_path = dirs.config.join("yerd.toml");
            let locale = std::sync::Arc::new(yerd_platform::FakeLocaleSource {
                locale: tag.map(str::to_owned),
            });

            let daemon = yerdd::startup::bring_up_with_dirs(
                dirs.clone(),
                cfg,
                cfg_path.clone(),
                Some(locale),
            )
            .await
            .expect("bring_up_with_dirs");

            assert!(
                cfg_path.is_file(),
                "{tag:?}: first start must save yerd.toml"
            );
            let on_disk = std::fs::read_to_string(&cfg_path).unwrap_or_default();
            assert!(!on_disk.contains("language"), "{tag:?}: got {on_disk}");

            let (shutdown_tx, shutdown_rx) = watch::channel(false);
            let daemon_task =
                tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });

            tokio::time::sleep(Duration::from_millis(100)).await;
            let ipc_sock = dirs.runtime.join("yerd.sock");
            match round_trip(&ipc_sock, &Request::Status).await {
                Response::Status { report } => {
                    assert_eq!(report.language, Some(yerd_core::Language::En), "{tag:?}");
                }
                other => panic!("expected Status, got {other:?}"),
            }

            shutdown_tx.send_replace(true);
            let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
        }
    }

    /// A fresh install whose first start seeds no language still saves its
    /// `yerd.toml`, so a second start with a supported locale seeds from it
    /// rather than mistaking the install for a pre-translations one.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn fresh_install_seeds_on_a_later_start_after_an_unsupported_locale() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");

        let first_locale = std::sync::Arc::new(yerd_platform::FakeLocaleSource::with("pt_BR"));
        let daemon = yerdd::startup::bring_up_with_dirs(
            dirs.clone(),
            valid_config(),
            cfg_path.clone(),
            Some(first_locale),
        )
        .await
        .expect("first bring_up_with_dirs");
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });
        tokio::time::sleep(Duration::from_millis(100)).await;
        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
        assert!(cfg_path.is_file());

        let cfg = yerd_config::Config::load(&cfg_path).unwrap();
        assert_eq!(cfg.language, None);
        let second_locale =
            std::sync::Arc::new(yerd_platform::FakeLocaleSource::with("fr_FR.UTF-8"));
        let daemon = yerdd::startup::bring_up_with_dirs(
            dirs.clone(),
            cfg,
            cfg_path.clone(),
            Some(second_locale),
        )
        .await
        .expect("second bring_up_with_dirs");
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });

        tokio::time::sleep(Duration::from_millis(100)).await;
        let ipc_sock = dirs.runtime.join("yerd.sock");
        match round_trip(&ipc_sock, &Request::Status).await {
            Response::Status { report } => {
                assert_eq!(report.language, Some(yerd_core::Language::Fr));
            }
            other => panic!("expected Status, got {other:?}"),
        }

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    /// A pre-v39 config on disk is an upgrade from a release without
    /// languages: it migrates to English and the daemon does not re-seed it
    /// from the OS locale.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn upgraded_config_stays_english_despite_locale() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let current = valid_config().to_toml().unwrap();
        let v38 = current.replacen(
            &format!("version = {}\n", yerd_config::CURRENT_VERSION),
            "version = 38\n",
            1,
        );
        assert_ne!(v38, current);
        assert!(!v38.contains("language"));
        std::fs::create_dir_all(&dirs.config).unwrap();
        let cfg_path = dirs.config.join("yerd.toml");
        std::fs::write(&cfg_path, &v38).unwrap();
        let cfg = yerd_config::Config::load(&cfg_path).unwrap();
        assert_eq!(cfg.language, Some(yerd_core::Language::En));
        let locale = std::sync::Arc::new(yerd_platform::FakeLocaleSource::with("fr_FR.UTF-8"));

        let daemon =
            yerdd::startup::bring_up_with_dirs(dirs.clone(), cfg, cfg_path.clone(), Some(locale))
                .await
                .expect("bring_up_with_dirs");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });

        tokio::time::sleep(Duration::from_millis(100)).await;
        let ipc_sock = dirs.runtime.join("yerd.sock");
        match round_trip(&ipc_sock, &Request::Status).await {
            Response::Status { report } => {
                assert_eq!(report.language, Some(yerd_core::Language::En));
            }
            other => panic!("expected Status, got {other:?}"),
        }

        let on_disk = std::fs::read_to_string(&cfg_path).unwrap();
        assert!(!on_disk.contains("language = \"fr\""), "got {on_disk}");

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    /// An install that predates translations and never saved a `yerd.toml`
    /// still has its CA from an earlier start, so the daemon pins it to
    /// English and persists that instead of seeding from the OS locale.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn existing_install_without_config_stays_english_despite_locale() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        std::fs::create_dir_all(&dirs.data).unwrap();
        let validity = yerd_tls::Validity::new(
            time::OffsetDateTime::now_utc() - time::Duration::days(1),
            time::OffsetDateTime::now_utc() + time::Duration::days(365),
        )
        .unwrap();
        let ca = yerd_tls::CertAuthority::generate(yerd_core::CA_COMMON_NAME, validity).unwrap();
        std::fs::write(dirs.data.join("ca.cert.pem"), ca.cert_pem()).unwrap();
        std::fs::write(dirs.data.join("ca.key.pem"), ca.key_pem()).unwrap();
        let cfg = valid_config();
        assert_eq!(cfg.language, None);
        let cfg_path = dirs.config.join("yerd.toml");
        assert!(!cfg_path.exists());
        let locale = std::sync::Arc::new(yerd_platform::FakeLocaleSource::with("fr_FR.UTF-8"));

        let daemon =
            yerdd::startup::bring_up_with_dirs(dirs.clone(), cfg, cfg_path.clone(), Some(locale))
                .await
                .expect("bring_up_with_dirs");

        let on_disk = std::fs::read_to_string(&cfg_path).expect("config file written");
        assert!(on_disk.contains("language = \"en\"\n"), "got {on_disk}");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });

        tokio::time::sleep(Duration::from_millis(100)).await;
        let ipc_sock = dirs.runtime.join("yerd.sock");
        match round_trip(&ipc_sock, &Request::Status).await {
            Response::Status { report } => {
                assert_eq!(report.language, Some(yerd_core::Language::En));
            }
            other => panic!("expected Status, got {other:?}"),
        }

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    /// `SetSecure` over the real socket records a per-site override for the
    /// parked site (keeping it parked), sets the flag, and persists it under an
    /// `[[overrides]]` table on disk.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn set_secure_round_trip_persists() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg = valid_config();
        let cfg_path = dirs.config.join("yerd.toml");

        let sites_root = tmp.path().join("Sites");
        std::fs::create_dir_all(sites_root.join("blog")).unwrap();

        let daemon = yerdd::startup::bring_up_with_dirs(dirs.clone(), cfg, cfg_path.clone(), None)
            .await
            .expect("bring_up_with_dirs");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });

        tokio::time::sleep(Duration::from_millis(100)).await;
        let ipc_sock = dirs.runtime.join("yerd.sock");

        let resp = round_trip(
            &ipc_sock,
            &Request::Park {
                path: sites_root.clone(),
            },
        )
        .await;
        assert!(matches!(resp, Response::Ok), "park got {resp:?}");

        let resp = round_trip(
            &ipc_sock,
            &Request::SetSecure {
                name: "blog".into(),
                secure: true,
            },
        )
        .await;
        assert!(matches!(resp, Response::Ok), "set_secure got {resp:?}");

        match round_trip(&ipc_sock, &Request::ListSites).await {
            Response::Sites { sites } => {
                let blog = sites
                    .iter()
                    .find(|s| s.site.name() == "blog")
                    .expect("blog present");
                assert!(blog.site.secure(), "blog should be secure");
                assert_eq!(
                    blog.site.kind(),
                    yerd_core::SiteKind::Parked,
                    "blog must stay parked"
                );
            }
            other => panic!("expected Sites, got {other:?}"),
        }

        let on_disk = std::fs::read_to_string(&cfg_path).expect("config file written");
        assert!(
            on_disk.contains("[[overrides]]"),
            "expected an `[[overrides]]` table in {on_disk}"
        );
        assert!(
            on_disk.contains("secure = true"),
            "expected `secure = true` in {on_disk}"
        );
        assert!(
            !on_disk.contains("[[linked]]"),
            "blog must not be promoted to a linked site: {on_disk}"
        );

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    /// Parked folders ending in a public suffix are served under the stripped
    /// name, with the cross-root duplicate rule, and boot moves the name-keyed
    /// settings of a renamed site to its new name (persisted to disk, and
    /// reflected in the first router: the migrated suppressed apex applies)
    /// while leaving a still-live legacy name alone.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn boot_strips_public_suffixes_and_migrates_name_keyed_settings() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");

        let first_root = tmp.path().join("a-sites");
        let second_root = tmp.path().join("b-sites");
        for folder in ["laravel.com", "acme.org", "example.mysite.com", "shop.com"] {
            std::fs::create_dir_all(first_root.join(folder)).unwrap();
        }
        std::fs::create_dir_all(second_root.join("laravel.com")).unwrap();
        std::fs::create_dir_all(tmp.path().join("shop-linked")).unwrap();

        let mut cfg = valid_config();
        for root in [&first_root, &second_root] {
            cfg.parked.paths.insert(root.to_string_lossy().into_owned());
        }
        cfg.linked.push(
            yerd_core::Site::linked(
                "shop-com",
                tmp.path().join("shop-linked"),
                yerd_core::PhpVersion::new(8, 3),
            )
            .unwrap(),
        );
        cfg.favourites.sites.insert("laravel-com".to_owned());
        cfg.favourites.sites.insert("shop-com".to_owned());
        cfg.groups.order.push("Work".to_owned());
        cfg.groups
            .members
            .insert("laravel-com".to_owned(), "Work".to_owned());
        cfg.domains.parked.insert(
            first_root
                .join("laravel.com")
                .to_string_lossy()
                .into_owned(),
            yerd_config::DomainDelta {
                added: vec![yerd_core::Domain::parse_subpart("www.laravel").unwrap()],
                suppressed: vec![yerd_core::Domain::apex("laravel-com")],
                primary: None,
            },
        );
        cfg.save(&cfg_path).unwrap();

        let daemon = yerdd::startup::bring_up_with_dirs(dirs.clone(), cfg, cfg_path.clone(), None)
            .await
            .expect("bring_up_with_dirs");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });

        tokio::time::sleep(Duration::from_millis(100)).await;
        let ipc_sock = dirs.runtime.join("yerd.sock");

        match round_trip(&ipc_sock, &Request::ListSites).await {
            Response::Sites { sites } => {
                let mut names: Vec<&str> = sites.iter().map(|s| s.site.name()).collect();
                names.sort_unstable();
                assert_eq!(
                    names,
                    ["acme", "example-mysite", "laravel", "shop", "shop-com"]
                );
                let laravel = sites
                    .iter()
                    .find(|s| s.site.name() == "laravel")
                    .expect("laravel present");
                assert_eq!(
                    laravel.site.document_root(),
                    first_root.join("laravel.com").as_path()
                );
                assert_eq!(laravel.domains, ["www.laravel.test"]);
            }
            other => panic!("expected Sites, got {other:?}"),
        }

        let on_disk = yerd_config::Config::load(&cfg_path).unwrap();
        assert!(on_disk.favourites.sites.contains("laravel"));
        assert!(!on_disk.favourites.sites.contains("laravel-com"));
        assert!(on_disk.favourites.sites.contains("shop-com"));
        assert_eq!(
            on_disk.groups.members.get("laravel").map(String::as_str),
            Some("Work")
        );
        let claim_of = |folder: &str| {
            on_disk
                .parked
                .claims
                .get(&first_root.join(folder).to_string_lossy().into_owned())
                .map(|c| (c.name.as_str(), c.url_synced))
        };
        assert_eq!(claim_of("laravel.com"), Some(("laravel", false)));
        assert_eq!(claim_of("acme.org"), Some(("acme", false)));
        assert_eq!(claim_of("shop.com"), Some(("shop", true)));
        assert_eq!(on_disk.parked.claims.len(), 4);

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    /// The loopback tunnel origin listener routes by public `Host` through the
    /// route map the daemon rebuilds on `SetSiteTunnel`/`SetTunnelPassword`: a
    /// protected mapped host challenges for the share password, an unmapped
    /// host is a 404.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn tunnel_listener_routes_by_public_host() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg = valid_config();
        let cfg_path = dirs.config.join("yerd.toml");

        let sites_root = tmp.path().join("Sites");
        std::fs::create_dir_all(sites_root.join("blog")).unwrap();

        let daemon = yerdd::startup::bring_up_with_dirs(dirs.clone(), cfg, cfg_path.clone(), None)
            .await
            .expect("bring_up_with_dirs");
        let tunnel_port = daemon
            .state
            .tunnel_origin_port
            .expect("test daemon binds its tunnel listener");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });

        tokio::time::sleep(Duration::from_millis(100)).await;
        let ipc_sock = dirs.runtime.join("yerd.sock");

        for req in [
            Request::Park {
                path: sites_root.clone(),
            },
            Request::SetSiteTunnel {
                site: "blog".into(),
                hostname: Some("blog.example.com".into()),
            },
            Request::SetTunnelPassword {
                site: "blog".into(),
                password: Some("secret".into()),
            },
        ] {
            let resp = round_trip(&ipc_sock, &req).await;
            assert!(matches!(resp, Response::Ok), "{req:?} got {resp:?}");
        }

        let protected = raw_http_status(tunnel_port, "blog.example.com").await;
        assert_eq!(protected, 401);
        let unmapped = raw_http_status(tunnel_port, "nope.example.com").await;
        assert_eq!(unmapped, 404);

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    /// The provider setting requests are dispatched and persisted: the saved
    /// config holds the ngrok token, the normalised domain and the default.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn tunnel_provider_settings_round_trip_over_ipc() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");
        let daemon = yerdd::startup::bring_up_with_dirs(
            dirs.clone(),
            valid_config(),
            cfg_path.clone(),
            None,
        )
        .await
        .expect("bring_up_with_dirs");
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });
        tokio::time::sleep(Duration::from_millis(100)).await;
        let ipc_sock = dirs.runtime.join("yerd.sock");

        let token = "2fXkAbCdEfGhIjKlMnOpQrStUvWxYz0123456789abcdQa";
        for req in [
            Request::SetNgrokAuthtoken {
                authtoken: Some(token.into()),
            },
            Request::SetNgrokDomain {
                domain: Some("https://Demo.ngrok-free.app/".into()),
            },
            Request::SetDefaultTunnelProvider {
                provider: yerd_core::tunnel_provider::TunnelProvider::Ngrok,
            },
        ] {
            let resp = round_trip(&ipc_sock, &req).await;
            assert!(matches!(resp, Response::Ok), "{resp:?}");
        }

        let saved = yerd_config::Config::load(&cfg_path).unwrap();
        assert_eq!(saved.tunnel.ngrok.authtoken.as_deref(), Some(token));
        assert_eq!(
            saved.tunnel.ngrok.domain.as_deref(),
            Some("demo.ngrok-free.app")
        );
        assert_eq!(
            saved.tunnel.default_provider,
            yerd_core::tunnel_provider::TunnelProvider::Ngrok
        );

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    /// Sharing through a provider that is installed but not set up is refused
    /// over IPC before anything is spawned, and stopping a provider's share of
    /// an unknown site is a no-op. The staged managed `zrok2` short-circuits the
    /// `PATH` search, so the result does not depend on the host.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn share_through_unready_provider_is_refused_over_ipc() {
        use std::os::unix::fs::PermissionsExt as _;
        use yerd_core::tunnel_provider::TunnelProvider;
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");
        let zrok = dirs.data.join("tools").join("zrok").join("zrok2");
        std::fs::create_dir_all(zrok.parent().unwrap()).unwrap();
        std::fs::write(&zrok, "#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(&zrok, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::create_dir_all(tmp.path().join("app")).unwrap();
        let mut cfg = valid_config();
        cfg.linked.push(
            yerd_core::Site::linked(
                "app",
                tmp.path().join("app"),
                yerd_core::PhpVersion::new(8, 3),
            )
            .unwrap(),
        );
        let daemon = yerdd::startup::bring_up_with_dirs(dirs.clone(), cfg, cfg_path, None)
            .await
            .expect("bring_up_with_dirs");
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });
        tokio::time::sleep(Duration::from_millis(100)).await;
        let ipc_sock = dirs.runtime.join("yerd.sock");

        let resp = round_trip(
            &ipc_sock,
            &Request::StartQuickTunnel {
                site: "app".into(),
                provider: Some(TunnelProvider::Zrok),
                random_url: false,
            },
        )
        .await;
        let Response::Error { code, message } = resp else {
            panic!("expected an error, got {resp:?}");
        };
        assert_eq!(code, yerd_ipc::ErrorCode::InvalidPath);
        assert!(message.contains("yerd tunnel zrok enable"), "{message}");

        match round_trip(&ipc_sock, &Request::TunnelStatus).await {
            Response::Tunnels { tunnels, .. } => assert!(tunnels.is_empty(), "{tunnels:?}"),
            other => panic!("expected Tunnels, got {other:?}"),
        }
        match round_trip(
            &ipc_sock,
            &Request::StopTunnel {
                site: "nope".into(),
                provider: Some(TunnelProvider::Zrok),
            },
        )
        .await
        {
            Response::Tunnels { tunnels, .. } => assert!(tunnels.is_empty(), "{tunnels:?}"),
            other => panic!("expected Tunnels, got {other:?}"),
        }

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    /// Send one raw HTTP/1.1 `GET /` with `host` to the loopback `port` and
    /// return the response status code.
    async fn raw_http_status(port: u16, host: &str) -> u16 {
        use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
        let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .expect("connect tunnel listener");
        let request = format!("GET / HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut buf = Vec::new();
        tokio::time::timeout(Duration::from_secs(5), stream.read_to_end(&mut buf))
            .await
            .expect("tunnel listener answered in time")
            .unwrap();
        let text = String::from_utf8_lossy(&buf);
        let status_line = text.lines().next().expect("status line");
        status_line
            .split_whitespace()
            .nth(1)
            .expect("status code")
            .parse()
            .expect("numeric status")
    }

    /// Open a fresh connection, send one request, read one response.
    /// The settings import over the real socket: a `herd.yml` previews as a
    /// `.yerd.toml`, applying it links the folder, and a second preview sees
    /// the written file. The daemon reads tool registries under an empty temp
    /// home, so the machine's own Herd, Lerd or Flock files are never read.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn migration_preview_then_apply_links_the_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");
        let home = tmp.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let project = tmp.path().join("acme-project");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(
            project.join("herd.yml"),
            "name: acme\nphp: '8.3'\nsecured: false\n",
        )
        .unwrap();
        let project = std::fs::canonicalize(&project).unwrap();

        let import_fs: Arc<dyn yerd_platform::ImportFs> =
            Arc::new(yerd_platform::FsImportFs::with_home(home));
        let daemon = yerdd::startup::bring_up_with_import_fs(
            dirs.clone(),
            valid_config(),
            cfg_path,
            None,
            import_fs,
        )
        .await
        .expect("bring_up_with_import_fs");
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });
        tokio::time::sleep(Duration::from_millis(100)).await;
        let ipc_sock = dirs.runtime.join("yerd.sock");

        let preview = Request::MigrationPreview {
            path: project.clone(),
            tool: None,
        };
        let Response::MigrationPreview {
            tool,
            translation,
            project_file_exists,
            ..
        } = round_trip(&ipc_sock, &preview).await
        else {
            panic!("expected MigrationPreview");
        };
        assert_eq!(tool, Some(yerd_ipc::MigrationTool::Herd));
        assert!(!project_file_exists);
        let contents = translation.contents.expect("preview contents");
        assert!(contents.contains("php = \"8.3\""), "{contents}");

        let mut without_php = contents
            .lines()
            .filter(|l| !l.starts_with("php"))
            .collect::<Vec<_>>()
            .join("\n");
        without_php.push('\n');
        let apply = Request::ApplyProjectConfig {
            path: project.clone(),
            contents: Some(without_php),
            trust_processes: None,
        };
        let Response::JobStarted { job_id } = round_trip(&ipc_sock, &apply).await else {
            panic!("expected JobStarted");
        };
        let mut finished = None;
        for _ in 0..500 {
            let status = Request::JobStatus {
                job_id: job_id.clone(),
                cursor: 0,
            };
            match round_trip(&ipc_sock, &status).await {
                Response::JobProgress {
                    state: yerd_ipc::JobState::Running,
                    ..
                } => tokio::time::sleep(Duration::from_millis(20)).await,
                Response::JobProgress { state, log, .. } => {
                    finished = Some((state, log));
                    break;
                }
                other => panic!("unexpected {other:?}"),
            }
        }
        let (state, log) = finished.expect("job finished");
        assert_eq!(state, yerd_ipc::JobState::Succeeded, "{log:?}");

        let Response::Sites { sites } = round_trip(&ipc_sock, &Request::ListSites).await else {
            panic!("expected Sites");
        };
        let acme = sites
            .iter()
            .find(|s| s.site.name() == "acme")
            .expect("acme linked");
        assert_eq!(acme.site.kind(), yerd_core::SiteKind::Linked);

        let Response::MigrationPreview {
            project_file_exists,
            translation,
            ..
        } = round_trip(&ipc_sock, &preview).await
        else {
            panic!("expected MigrationPreview");
        };
        assert!(project_file_exists);
        assert_eq!(translation.contents, None);

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    /// The bulk import over the real socket: a Lerd registry under a temp
    /// home is offered for bulk import, its dry run plans a link, and the
    /// import job links the site with its extra domain.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn bulk_migration_plans_then_links_over_ipc() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");
        let home = tmp.path().join("home");
        let project = tmp.path().join("beta");
        std::fs::create_dir_all(&project).unwrap();
        let project = std::fs::canonicalize(&project).unwrap();
        let lerd_config = home.join(".config/lerd");
        let lerd_data = home.join(".local/share/lerd");
        std::fs::create_dir_all(&lerd_config).unwrap();
        std::fs::create_dir_all(&lerd_data).unwrap();
        std::fs::write(lerd_config.join("config.yaml"), "parked_directories: []\n").unwrap();
        std::fs::write(
            lerd_data.join("sites.yaml"),
            format!(
                "sites:\n  - name: beta\n    path: {}\n    domains: [beta.test, beta-api.test]\n",
                project.display()
            ),
        )
        .unwrap();

        let import_fs: Arc<dyn yerd_platform::ImportFs> =
            Arc::new(yerd_platform::FsImportFs::with_home(home));
        let daemon = yerdd::startup::bring_up_with_import_fs(
            dirs.clone(),
            valid_config(),
            cfg_path,
            None,
            import_fs,
        )
        .await
        .expect("bring_up_with_import_fs");
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });
        tokio::time::sleep(Duration::from_millis(100)).await;
        let ipc_sock = dirs.runtime.join("yerd.sock");
        let lerd = yerd_ipc::MigrationTool::Lerd;

        let Response::MigrationCandidates { bulk_available, .. } =
            round_trip(&ipc_sock, &Request::MigrationCandidates { root: None }).await
        else {
            panic!("expected MigrationCandidates");
        };
        assert!(bulk_available.contains(&lerd), "{bulk_available:?}");

        let Response::MigrationPlan { plan } =
            round_trip(&ipc_sock, &Request::MigrationPlan { tool: lerd }).await
        else {
            panic!("expected MigrationPlan");
        };
        assert!(plan.source_found);
        let beta = plan
            .sites
            .iter()
            .find(|s| s.name == "beta")
            .expect("beta planned");
        assert_eq!(beta.action, yerd_ipc::MigrationSiteAction::Link);

        let apply = Request::ApplyMigration {
            tool: lerd,
            trust_processes: std::collections::BTreeMap::new(),
        };
        let Response::JobStarted { job_id } = round_trip(&ipc_sock, &apply).await else {
            panic!("expected JobStarted");
        };
        let mut finished = None;
        for _ in 0..500 {
            let status = Request::JobStatus {
                job_id: job_id.clone(),
                cursor: 0,
            };
            match round_trip(&ipc_sock, &status).await {
                Response::JobProgress {
                    state: yerd_ipc::JobState::Running,
                    ..
                } => tokio::time::sleep(Duration::from_millis(20)).await,
                Response::JobProgress { state, log, .. } => {
                    finished = Some((state, log));
                    break;
                }
                other => panic!("unexpected {other:?}"),
            }
        }
        let (state, log) = finished.expect("job finished");
        assert_eq!(state, yerd_ipc::JobState::Succeeded, "{log:?}");

        let Response::Sites { sites } = round_trip(&ipc_sock, &Request::ListSites).await else {
            panic!("expected Sites");
        };
        let beta = sites
            .iter()
            .find(|s| s.site.name() == "beta")
            .expect("beta linked");
        assert_eq!(beta.site.kind(), yerd_core::SiteKind::Linked);
        let written = std::fs::read_to_string(project.join(".yerd.toml")).unwrap();
        assert!(written.contains("beta-api"), "{written}");

        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    async fn round_trip(sock: &std::path::Path, req: &Request) -> Response {
        let name = sock.to_fs_name::<GenericFilePath>().unwrap();
        let stream = IpcStream::connect(name).await.expect("connect");
        let (reader, writer) = stream.split();
        let mut reader = reader;
        let mut writer = writer;
        write_message(&mut writer, req, DEFAULT_MAX_FRAME)
            .await
            .expect("write");
        let mut decoder = FrameDecoder::new();
        read_message(&mut reader, &mut decoder)
            .await
            .expect("read")
            .expect("response")
    }

    /// Startup removes a stale snapshot part file and then the database folder
    /// it leaves empty, keeping folders that still hold snapshots and the
    /// engine folder. Fails if the empty-folder sweep is not wired in, or runs
    /// before the part-file sweep.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn boot_sweeps_part_files_then_empty_snapshot_dirs() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg_path = dirs.config.join("yerd.toml");

        let engine = dirs.data.join("snapshots/mysql");
        let stale = engine.join("stale_db");
        let empty = engine.join("dropped_db");
        let kept = engine.join("app");
        for dir in [&stale, &empty, &kept] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(stale.join("20261209T143005000Z.sql.gz.yerd-part"), b"p").unwrap();
        std::fs::write(kept.join("20261209T143005000Z.sql.gz"), b"x").unwrap();

        let daemon =
            yerdd::startup::bring_up_with_dirs(dirs.clone(), default_config(), cfg_path, None)
                .await
                .expect("bring_up_with_dirs");

        assert!(
            !stale.exists(),
            "folder left with only a part file is removed"
        );
        assert!(!empty.exists(), "empty folder is removed");
        assert!(kept.join("20261209T143005000Z.sql.gz").exists());
        assert!(engine.exists(), "engine folder is kept");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_task = tokio::spawn(async move { drive_subsystems(daemon, shutdown_rx).await });
        shutdown_tx.send_replace(true);
        let _ = tokio::time::timeout(Duration::from_secs(10), daemon_task).await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn boot_ping_shutdown_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = make_dirs(tmp.path());
        let cfg = default_config();
        let cfg_path = dirs.config.join("yerd.toml");

        let daemon = yerdd::startup::bring_up_with_dirs(dirs.clone(), cfg, cfg_path.clone(), None)
            .await
            .expect("bring_up_with_dirs");

        let ipc_sock = dirs.runtime.join("yerd.sock");
        assert!(ipc_sock.exists(), "IPC socket should be bound");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let daemon_for_task = daemon;
        let daemon_task =
            tokio::spawn(async move { drive_subsystems(daemon_for_task, shutdown_rx).await });

        tokio::time::sleep(Duration::from_millis(100)).await;

        let name = ipc_sock.as_path().to_fs_name::<GenericFilePath>().unwrap();
        let stream = IpcStream::connect(name).await.expect("connect IPC socket");
        let (reader, writer) = stream.split();
        let mut reader = reader;
        let mut writer = writer;

        write_message(&mut writer, &Request::Ping, DEFAULT_MAX_FRAME)
            .await
            .expect("write Ping");
        let mut decoder = FrameDecoder::new();
        let resp: Option<Response> = read_message(&mut reader, &mut decoder).await.unwrap();
        assert!(matches!(resp, Some(Response::Pong)));

        shutdown_tx.send_replace(true);
        let exit_result = tokio::time::timeout(Duration::from_secs(10), daemon_task)
            .await
            .expect("daemon should shut down within 10s")
            .expect("daemon task panicked");
        assert!(exit_result.is_ok(), "daemon exit was Err: {exit_result:?}");
    }

    #[allow(clippy::too_many_lines)]
    async fn drive_subsystems(
        daemon: yerdd::startup::Daemon,
        shutdown_rx: watch::Receiver<bool>,
    ) -> Result<(), yerdd::error::DaemonError> {
        let dns_handle = {
            let bound = daemon.dns_bound.expect("test daemon binds its DNS sockets");
            let responder = yerd_dns::Responder::new(daemon.dns_tld.clone());
            let mut rx = shutdown_rx.clone();
            tokio::spawn(async move {
                bound
                    .serve(responder, yerd_dns::AnswerAddrs::loopback(), async move {
                        let _ = rx.changed().await;
                    })
                    .await
            })
        };
        yerdd::site_processes::orphans::reap(&daemon.state.dirs).await;
        yerdd::site_processes::reconcile(&daemon.state, yerdd::site_processes::Launch::Deferred)
            .await;
        let proxy_handle = {
            let resolver = Arc::new(yerdd::backend_resolver::DaemonBackendResolver {
                php_manager: daemon.php_manager.clone(),
                wordpress_sites: daemon.state.wordpress_sites.clone(),
                state: daemon.state.clone(),
                tap: daemon.state.insights.tap.clone(),
            });
            let https = yerd_proxy::HttpsBinding {
                listener: daemon
                    .https_listener
                    .expect("test daemon binds its https listener"),
                public_port: daemon.state.redirect_https_port.clone(),
                cert_store: daemon.cert_store.clone(),
            };
            let router = daemon.state.router.clone();
            let login_tokens = daemon.state.wordpress_login_tokens.clone();
            let login_prepend_script = daemon.state.wordpress_login_prepend_script.clone();
            let mut rx = shutdown_rx.clone();
            tokio::spawn(yerd_proxy::ProxyServer::serve(
                daemon
                    .http_listener
                    .expect("test daemon binds its http listener"),
                Some(https),
                router,
                resolver,
                login_tokens,
                login_prepend_script,
                daemon.state.symlink_protection.clone(),
                std::sync::Arc::new(yerd_proxy::ProxyClientTls::new(
                    yerd_proxy::ProxyClientTls::no_verify_config().unwrap(),
                    yerd_proxy::ProxyClientTls::no_verify_config().unwrap(),
                )),
                false,
                async move {
                    let _ = rx.changed().await;
                },
            ))
        };
        let tunnel_handle = daemon.tunnel_listener.map(|listener| {
            let resolver = Arc::new(yerdd::backend_resolver::DaemonBackendResolver {
                php_manager: daemon.php_manager.clone(),
                wordpress_sites: daemon.state.wordpress_sites.clone(),
                state: daemon.state.clone(),
                tap: daemon.state.insights.tap.clone(),
            });
            let binding = yerd_proxy::TunnelBinding {
                listener,
                routes: daemon.state.tunnel_routes.clone(),
                public_url_prepend: daemon.tunnel_wp_prepend.clone(),
            };
            let mut rx = shutdown_rx.clone();
            tokio::spawn(yerd_proxy::ProxyServer::serve_tunnel(
                binding,
                daemon.state.router.clone(),
                resolver,
                daemon.state.symlink_protection.clone(),
                std::sync::Arc::new(yerd_proxy::ProxyClientTls::new(
                    yerd_proxy::ProxyClientTls::no_verify_config().unwrap(),
                    yerd_proxy::ProxyClientTls::no_verify_config().unwrap(),
                )),
                async move {
                    let _ = rx.changed().await;
                },
            ))
        });
        let ipc_handle = tokio::spawn(yerdd::ipc_server::run(
            daemon.ipc_listener,
            daemon.state.clone(),
            shutdown_rx.clone(),
        ));

        let _ = tokio::time::timeout(Duration::from_secs(10), dns_handle).await;
        let _ = tokio::time::timeout(Duration::from_secs(10), proxy_handle).await;
        if let Some(tunnel_handle) = tunnel_handle {
            let _ = tokio::time::timeout(Duration::from_secs(10), tunnel_handle).await;
        }
        let _ = tokio::time::timeout(Duration::from_secs(5), ipc_handle).await;
        daemon.state.site_processes.shutdown().await;

        {
            let mut mgr = daemon.php_manager.lock().await;
            let _ = mgr.shutdown().await;
        }
        drop(daemon.lock);
        let _ = (
            daemon.config_path,
            daemon.dirs,
            daemon.dns_addr,
            daemon.state,
        );
        Ok(())
    }
}
