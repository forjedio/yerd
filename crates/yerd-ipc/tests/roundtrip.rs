//! `encode_message` ∘ `decode_message` round-trips, plus negative
//! tests pinning the "fail-closed on unknown tag" and "accept unknown
//! envelope fields" policies.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use yerd_ipc::{
    decode_message, encode_message,
    types::{PhpVersion, Site},
    CaStatus, Diagnosis, DiagnosisCode, ErrorCode, FixReport, FixResult, IpcError, PhpPoolStatus,
    PoolRunState, PortStatus, ProxyRuleEntry, Request, Response, ResponseHeaderEntry,
    RouteRuleEntry, Severity, SiteCounts, StatusReport,
};

fn assert_request_roundtrips(r: Request) {
    let bytes = encode_message(&r).unwrap();
    let back: Request = decode_message(&bytes).unwrap();
    assert_eq!(back, r);
}

fn assert_response_roundtrips(r: Response) {
    let bytes = encode_message(&r).unwrap();
    let back: Response = decode_message(&bytes).unwrap();
    assert_eq!(back, r);
}

#[test]
fn proxies_response_with_managed_rule_roundtrips() {
    assert_response_roundtrips(Response::Proxies {
        proxies: vec![],
        rules: vec![
            ProxyRuleEntry {
                site: "app".into(),
                prefix: "/app".into(),
                target: "http://127.0.0.1:8080".into(),
                managed_by: Some("Reverb".into()),
            },
            ProxyRuleEntry {
                site: "app".into(),
                prefix: "/live".into(),
                target: "http://127.0.0.1:8082".into(),
                managed_by: None,
            },
        ],
    });
}

#[test]
fn set_xdebug_request_roundtrips() {
    assert_request_roundtrips(Request::SetXdebug {
        version: Some(PhpVersion::new(8, 4)),
        enabled: Some(true),
        modes: Some(vec![
            yerd_core::XdebugMode::Coverage,
            yerd_core::XdebugMode::Gcstats,
        ]),
        start: Some(yerd_core::XdebugStart::Always),
    });
    assert_request_roundtrips(Request::SetXdebug {
        version: None,
        enabled: Some(false),
        modes: None,
        start: None,
    });
    assert_request_roundtrips(Request::SetXdebug {
        version: None,
        enabled: None,
        modes: Some(vec![yerd_core::XdebugMode::Profile]),
        start: None,
    });
}

#[test]
fn set_language_request_roundtrips_for_every_language() {
    for language in yerd_core::Language::ALL {
        assert_request_roundtrips(Request::SetLanguage { language });
    }
}

#[test]
fn encode_then_decode_request_roundtrip() {
    assert_request_roundtrips(Request::Ping);
    assert_request_roundtrips(Request::ListSites);
    assert_request_roundtrips(Request::Park {
        path: PathBuf::from("/srv/foo"),
    });
    assert_request_roundtrips(Request::Link {
        name: "foo".into(),
        path: PathBuf::from("/srv/foo"),
    });
    assert_request_roundtrips(Request::Unlink { name: "foo".into() });
    assert_request_roundtrips(Request::ListParked);
    assert_request_roundtrips(Request::Unpark {
        path: "/srv/sites".into(),
    });
    assert_request_roundtrips(Request::SetPhp {
        name: "foo".into(),
        version: PhpVersion::new(8, 3),
    });
    assert_request_roundtrips(Request::SetSecure {
        name: "foo".into(),
        secure: true,
    });
    assert_request_roundtrips(Request::DaemonInfo);
    assert_request_roundtrips(Request::InstallPhp {
        version: PhpVersion::new(8, 5),
        confirm_legacy: false,
    });
    assert_request_roundtrips(Request::SetDefaultPhp {
        version: PhpVersion::new(8, 4),
    });
    assert_request_roundtrips(Request::ListPhp);
    assert_request_roundtrips(Request::UpdatePhp {
        version: Some(PhpVersion::new(8, 5)),
    });
    assert_request_roundtrips(Request::UpdatePhp { version: None });
    assert_request_roundtrips(Request::CheckPhpUpdates);
    assert_request_roundtrips(Request::CheckToolUpdates);
    assert_request_roundtrips(Request::Status);
    assert_request_roundtrips(Request::Diagnose);
    assert_request_roundtrips(Request::DoctorFix);
    assert_request_roundtrips(Request::SetMcpEnabled { enabled: true });
    assert_request_roundtrips(Request::UpdateProxy {
        name: "grafana".into(),
        url: "http://localhost:3001".into(),
    });
    assert_request_roundtrips(Request::UpdateProxyRule {
        site: "codestash".into(),
        prefix: "/live".into(),
        url: "http://127.0.0.1:8082".into(),
    });
    assert_request_roundtrips(Request::CheckUpdate {
        channel: Some(yerd_ipc::Channel::Edge),
    });
    assert_request_roundtrips(Request::CheckUpdate { channel: None });
    assert_request_roundtrips(Request::CachedUpdateStatus);
    assert_request_roundtrips(Request::SetUpdateChannel {
        channel: yerd_ipc::Channel::Stable,
    });
    assert_request_roundtrips(Request::ListGroups);
    assert_request_roundtrips(Request::CreateGroup {
        name: "Blog".into(),
    });
    assert_request_roundtrips(Request::DeleteGroup {
        name: "Blog".into(),
    });
    assert_request_roundtrips(Request::SetGroupOrder {
        order: vec!["Blog".into(), "Shop".into()],
    });
    assert_request_roundtrips(Request::SetSiteGroup {
        site: "app".into(),
        group: Some("Blog".into()),
    });
    assert_request_roundtrips(Request::SetSiteGroup {
        site: "app".into(),
        group: None,
    });
    assert_request_roundtrips(Request::RenameGroup {
        from: "Blog".into(),
        to: "Journal".into(),
    });
    assert_request_roundtrips(Request::AddRouteRule {
        site: "portal".into(),
        prefix: "/api".into(),
        target: "api/index.php".into(),
    });
    assert_request_roundtrips(Request::RemoveRouteRule {
        site: "portal".into(),
        prefix: "/api".into(),
    });
    assert_request_roundtrips(Request::ListRoutes);
    assert_request_roundtrips(Request::SetResponseHeader {
        site: "api".into(),
        name: "Access-Control-Allow-Origin".into(),
        value: "https://app.test".into(),
    });
    assert_request_roundtrips(Request::RemoveResponseHeader {
        site: "api".into(),
        name: "Access-Control-Allow-Origin".into(),
    });
    assert_request_roundtrips(Request::ListResponseHeaders);
}

#[test]
#[allow(clippy::too_many_lines)]
fn encode_then_decode_response_roundtrip() {
    assert_response_roundtrips(Response::Pong);
    assert_response_roundtrips(Response::Ok);
    assert_response_roundtrips(Response::Tools {
        tools: vec![yerd_ipc::ToolStatus {
            id: "rustup".into(),
            display_name: "rustup".into(),
            installed: true,
            version: Some("1.29.0".into()),
            binaries: vec!["rustup".into(), "cargo".into(), "rustc".into()],
            external: false,
            external_path: None,
            update_available: None,
            components: Vec::new(),
            external_version: None,
            web_tool: None,
            default_toolchain: Some("1.85.0-aarch64-apple-darwin".into()),
        }],
    });
    assert_response_roundtrips(Response::Info {
        dns_addr: "127.0.0.1:1053".parse().unwrap(),
        tld: "test".into(),
        ca_path: PathBuf::from("/x/ca.cert.pem"),
        ca_fingerprint: "ab".repeat(32),
        http_port: 8080,
        https_port: 8443,
        fallback_http: 8080,
        fallback_https: 8443,
        dns_port: 1053,
        lan_ip: Some("192.168.1.42".parse().unwrap()),
    });
    assert_response_roundtrips(Response::PhpVersions {
        installed: vec![PhpVersion::new(8, 3), PhpVersion::new(8, 5)],
        default: PhpVersion::new(8, 5),
        updates: Box::default(),
        settings: BTreeMap::new(),
        version_settings: Box::new(BTreeMap::new()),
        directives: Box::new(BTreeMap::new()),
        ffi_versions: Box::new(vec![]),
        libvips_found: None,
        xdebug: Box::default(),
        xdebug_versions: Box::default(),
        pool: Box::new(BTreeMap::new()),
    });
    assert_response_roundtrips(Response::PhpVersions {
        installed: vec![PhpVersion::new(8, 5)],
        default: PhpVersion::new(8, 5),
        updates: Box::new(vec![yerd_ipc::PhpUpdate {
            version: PhpVersion::new(8, 5),
            installed: "8.5.6".into(),
            latest: "8.5.7".into(),
        }]),
        settings: BTreeMap::from([("memory_limit".to_string(), "512M".to_string())]),
        version_settings: Box::new(BTreeMap::from([(
            PhpVersion::new(8, 5),
            BTreeMap::from([("memory_limit".to_string(), "1G".to_string())]),
        )])),
        directives: Box::new(BTreeMap::from([(
            PhpVersion::new(8, 5),
            BTreeMap::from([("xdebug.mode".to_string(), "debug".to_string())]),
        )])),
        ffi_versions: Box::new(vec![]),
        libvips_found: None,
        xdebug: Box::default(),
        xdebug_versions: Box::default(),
        pool: Box::new(BTreeMap::from([(
            PhpVersion::new(8, 5),
            BTreeMap::from([("max_children".to_string(), "32".to_string())]),
        )])),
    });
    assert_response_roundtrips(Response::Parked { paths: vec![] });
    assert_response_roundtrips(Response::Parked {
        paths: vec!["/a".into(), "/b".into()],
    });
    assert_response_roundtrips(Response::Sites { sites: vec![] });
    let site = Site::parked("foo", "/srv/foo", PhpVersion::new(8, 3)).unwrap();
    assert_response_roundtrips(Response::Sites {
        sites: vec![yerd_ipc::SiteEntry {
            php_pinned: false,
            site: site.clone(),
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
        }],
    });
    assert_response_roundtrips(Response::Sites {
        sites: vec![yerd_ipc::SiteEntry {
            php_pinned: false,
            site,
            is_wordpress: true,
            primary_domain: Some("corp.test".into()),
            domains: vec!["corp.test".into(), "*.blog.test".into()],
            apex_shadowed_by: Some("shop".into()),
            uses_front_controller: true,
            is_laravel: false,
            favourite: false,
            framework: None,
            added_at: None,
            lan_port: None,
            worktree: None,
        }],
    });
    let mut pinned_parked = Site::parked("bar", "/srv/bar", PhpVersion::new(8, 4)).unwrap();
    pinned_parked.set_php_pinned(true);
    let mut unpinned_linked = Site::linked("app", "/srv/app", PhpVersion::new(8, 3)).unwrap();
    unpinned_linked.set_php_pinned(false);
    for site in [pinned_parked, unpinned_linked] {
        let entry = yerd_ipc::SiteEntry {
            php_pinned: site.php_pinned(),
            site,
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
        let json = serde_json::to_string(&entry).unwrap();
        let back: yerd_ipc::SiteEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(back.site.php_pinned(), entry.php_pinned, "{json}");
        assert_response_roundtrips(Response::Sites { sites: vec![entry] });
    }
    for code in [
        ErrorCode::NotFound,
        ErrorCode::WorktreeDirty,
        ErrorCode::DatabaseKept,
        ErrorCode::AlreadyExists,
        ErrorCode::InvalidPath,
        ErrorCode::Internal,
    ] {
        assert_response_roundtrips(Response::Error {
            code,
            message: "x".into(),
        });
    }
    assert_response_roundtrips(Response::Status {
        report: Box::new(StatusReport {
            daemon_pid: 4242,
            uptime_secs: 7,
            daemon_rss_bytes: Some(2048),
            tld: "test".into(),
            http: PortStatus {
                requested: 80,
                bound: 80,
                fell_back: false,
            },
            https: PortStatus {
                requested: 443,
                bound: 8443,
                fell_back: true,
            },
            dns_addr: "127.0.0.1:1053".parse().unwrap(),
            ca: CaStatus {
                path: PathBuf::from("/x/ca.cert.pem"),
                fingerprint: "ab".repeat(32),
                trusted_system: None,
                php_trusts_ca: Some(true),
                browser_trust: Some(yerd_ipc::BrowserTrust::Untrusted),
            },
            resolver_installed: Some(false),
            resolver_points_to: None,
            port_redirect: Some(true),
            foreign_web_listener: Some(true),
            resolver_backup: None,
            default_php: PhpVersion::new(8, 5),
            php: vec![PhpPoolStatus {
                version: PhpVersion::new(8, 5),
                installed_patch: Some("8.5.6".into()),
                state: PoolRunState::Stopped,
                pid: None,
                listen: None,
                rss_bytes: None,
                update_available: Some("8.5.7".into()),
            }],
            sites: SiteCounts {
                parked: 1,
                linked: 0,
                secured: 0,
            },
            load_avg: None,
            daemon_version: "2.0.1".into(),
            services: vec![],
            mail: None,
            web_unbound: Some(yerd_ipc::UnboundWeb {
                http: 8080,
                https: 8443,
            }),
            dns_unbound: Some(1053),
            boot_id: Some(42),
            shared_sites: 3,
            symlink_protection: false,
            mcp_enabled: true,
            shadows: vec![yerd_ipc::DomainShadow {
                site: "blog".into(),
                shadowed_by: "shop".into(),
            }],
            lan_enabled: true,
            lan_ip: Some("192.168.1.42".parse().unwrap()),
            lan_setup_bound: Some(true),
            port_redirect_targets: None,
            lan_redirect_targets: None,
            legacy_pf_redirect: None,
            node_updates: 0,
            tool_updates: 0,
            service_updates: 0,
            tools_checked_at: None,
            language: Some(yerd_core::Language::En),
        }),
    });
    assert_response_roundtrips(Response::Diagnoses {
        items: vec![Diagnosis {
            code: DiagnosisCode::AllGood,
            severity: Severity::Ok,
            title: "all good".into(),
            detail: String::new(),
            remedy: None,
        }],
    });
    assert_response_roundtrips(Response::DoctorFix {
        report: FixReport {
            performed: vec![FixResult {
                code: DiagnosisCode::FpmPoolFailed,
                ok: true,
                message: "restarted".into(),
            }],
            manual: vec![Diagnosis {
                code: DiagnosisCode::ResolverNotInstalled,
                severity: Severity::Warn,
                title: "resolver".into(),
                detail: String::new(),
                remedy: Some("sudo yerd elevate resolver".into()),
            }],
        },
    });
    assert_response_roundtrips(Response::UpdateStatus {
        current: "2.0.2-rc.3".into(),
        latest_stable: Some("2.0.1".into()),
        latest_edge: Some("2.0.2-rc.3".into()),
        channel: yerd_ipc::Channel::Edge,
        available: true,
        target: Some("2.0.2-rc.3".into()),
        ahead_of_stable: false,
        source: yerd_ipc::UpdateSource::Cached,
        checked_at_epoch: Some(1_719_445_200),
    });
    assert_response_roundtrips(Response::Groups {
        order: vec!["Blog".into(), "Shop".into()],
        members: std::collections::BTreeMap::from([("app".to_string(), "Blog".to_string())]),
    });
    assert_response_roundtrips(Response::Routes {
        rules: vec![RouteRuleEntry {
            site: "portal".into(),
            prefix: "/api".into(),
            target: "api/index.php".into(),
        }],
    });
    assert_response_roundtrips(Response::ResponseHeaders {
        headers: vec![ResponseHeaderEntry {
            site: "api".into(),
            name: "Access-Control-Allow-Origin".into(),
            value: "https://app.test".into(),
        }],
    });
}

#[test]
fn decode_rejects_unknown_type_tag() {
    let bytes = br#"{"type":"this_is_not_a_known_variant"}"#;
    let err = decode_message::<Request>(bytes).unwrap_err();
    assert!(matches!(err, IpcError::Decode(_)), "got {err:?}");
}

#[test]
fn decode_rejects_missing_required_field() {
    let bytes = br#"{"type":"link","name":"foo"}"#;
    let err = decode_message::<Request>(bytes).unwrap_err();
    assert!(matches!(err, IpcError::Decode(_)), "got {err:?}");
}

#[test]
fn decode_accepts_unknown_envelope_field() {
    let bytes = br#"{"type":"ping","__extra":42}"#;
    let r: Request = decode_message(bytes).unwrap();
    assert_eq!(r, Request::Ping);
}

#[test]
fn decode_tolerates_unknown_field_inside_wire_site_entry() {
    // `Site`'s own `deny_unknown_fields` still rejects unknown fields when
    // deserialized bare (see `yerd_core::site::tests::deserialize_rejects_unknown_field`
    // - that guarantee matters for `yerd.toml` parsing, which deserializes
    // `Site` directly and is unaffected by this test). But `Response::Sites`
    // wraps each `Site` in `SiteEntry` via `#[serde(flatten)]`, and serde's
    // flatten implementation collects the remaining map into a generic
    // buffer before handing it to the flattened field's `Deserialize` impl -
    // a known upstream limitation where `deny_unknown_fields` on the
    // flattened type no longer reliably fires. The net effect is narrow and
    // one-directional: a client parsing a `Sites` response now tolerates an
    // unrecognised field inside a site entry rather than erroring, which is
    // an acceptable (arguably desirable, forward-compatible) loosening for a
    // server-to-client response, not a request the daemon must validate
    // strictly.
    let bytes = br#"{"type":"sites","sites":[{"name":"foo","document_root":"/srv/foo","php":"8.3","secure":false,"kind":"parked","surprise":1}]}"#;
    let r: Response = decode_message(bytes).unwrap();
    match r {
        Response::Sites { sites } => assert_eq!(sites.len(), 1),
        other => panic!("expected Sites, got {other:?}"),
    }
}

#[test]
fn decode_rejects_unknown_error_code() {
    let bytes = br#"{"type":"error","code":"rate_limited","message":"x"}"#;
    let err = decode_message::<Response>(bytes).unwrap_err();
    assert!(matches!(err, IpcError::Decode(_)), "got {err:?}");
}

#[test]
fn network_variants_roundtrip() {
    assert_request_roundtrips(Request::GetNetworkSettings);
    assert_request_roundtrips(Request::TestNetwork);
    assert_request_roundtrips(Request::SetNetworkSettings {
        mode: yerd_core::network::OutboundProxyMode::Off,
        http_proxy: None,
        https_proxy: Some(String::new()),
        no_proxy: Some(vec![]),
    });
    assert_response_roundtrips(Response::NetworkSettings {
        settings: Box::new(yerd_ipc::NetworkSettings {
            mode: yerd_core::network::OutboundProxyMode::Manual,
            http_proxy: Some("http://u:***@proxy:3128".into()),
            https_proxy: None,
            no_proxy: vec![".corp.com".into()],
            effective: Some(yerd_ipc::EffectiveProxy {
                mode: yerd_core::network::OutboundProxyMode::Manual,
                source: yerd_core::network::ProxySource::Manual,
                http_proxy: Some("http://u:***@proxy:3128".into()),
                https_proxy: Some("http://u:***@proxy:3128".into()),
                bypass: vec!["localhost".into(), ".test".into()],
            }),
        }),
    });
    assert_response_roundtrips(Response::NetworkTest {
        result: Box::new(yerd_ipc::NetworkTestResult {
            ok: false,
            url: "https://files.yerd.app/latest.json".into(),
            status: None,
            error: Some("connect failed".into()),
            via: Some("http://proxy:3128".into()),
            source: yerd_core::network::ProxySource::DaemonEnv,
        }),
    });
}

#[test]
fn project_config_variants_roundtrip() {
    assert_request_roundtrips(Request::ProjectConfigDraft {
        path: PathBuf::from("/p/acme"),
    });
    assert_request_roundtrips(Request::ApplyProjectConfig {
        path: PathBuf::from("/p/acme"),
        contents: None,
        trust_processes: None,
    });
    assert_request_roundtrips(Request::ApplyProjectConfig {
        path: PathBuf::from("/p/acme"),
        contents: Some("secure = true\n".into()),
        trust_processes: Some("sha256:abc".into()),
    });
    assert_request_roundtrips(Request::ExportProjectConfig {
        site: "acme".into(),
        dir: None,
    });
    assert_request_roundtrips(Request::ExportProjectConfig {
        site: "acme".into(),
        dir: Some(PathBuf::from("/p/acme")),
    });
    assert_response_roundtrips(Response::ProjectConfig {
        file: PathBuf::from("/p/acme/.yerd.toml"),
        exists: false,
        site: None,
        name: Some("acme".into()),
        contents: "name = \"acme\"\n".into(),
        project_processes: Box::new(yerd_ipc::ProjectProcesses {
            processes: vec![],
            processes_digest: Some("sha256:abc".into()),
            processes_trusted: false,
        }),
    });
    assert_response_roundtrips(Response::Error {
        code: ErrorCode::ProjectFileInvalid,
        message: "invalid `php` in .yerd.toml".into(),
    });
}

#[test]
fn site_process_variants_roundtrip() {
    use yerd_ipc::types::{ProcessKind, ProcessMode, Readiness, StopSignal};
    let spec = yerd_ipc::SiteProcessSpec {
        name: "vite".into(),
        command: "npm run dev".into(),
        cwd: Some("frontend".into()),
        kind: ProcessKind::Daemon,
        mode: ProcessMode::OnRequest,
        readiness: Some(Readiness::File("storage/ready".into())),
        stop_signal: StopSignal::Int,
        stop_grace_secs: Some(4),
    };
    assert_response_roundtrips(Response::SiteProcesses {
        sites: vec![yerd_ipc::SiteProcessesEntry {
            site: "app".into(),
            idle_timeout_minutes: 30,
            idle_timeout_override: None,
            wake_on_shared: false,
            wake_on_shared_override: Some(false),
            phase: yerd_ipc::SiteProcessPhase::WarmingUp,
            last_error: None,
            processes: vec![
                yerd_ipc::SiteProcessStatus {
                    spec: spec.clone(),
                    state: yerd_ipc::ProcessRunState::Starting,
                    pid: Some(77),
                    exit_code: None,
                    restarts: 1,
                    last_error: None,
                    stop_grace_secs: 4,
                },
                yerd_ipc::SiteProcessStatus {
                    spec: yerd_ipc::SiteProcessSpec {
                        name: "migrate".into(),
                        kind: ProcessKind::Run,
                        readiness: None,
                        stop_grace_secs: None,
                        ..spec.clone()
                    },
                    state: yerd_ipc::ProcessRunState::Exited,
                    pid: None,
                    exit_code: Some(0),
                    restarts: 0,
                    last_error: None,
                    stop_grace_secs: 10,
                },
            ],
        }],
    });
    assert_request_roundtrips(Request::RestartSiteProcess {
        site: "app".into(),
        name: "horizon".into(),
    });
    assert_request_roundtrips(Request::AgentStartSiteProcesses {
        site: "app".into(),
        name: Some("vite".into()),
    });
    assert_request_roundtrips(Request::AgentRestartSiteProcess {
        site: "app".into(),
        name: "horizon".into(),
    });
    assert_request_roundtrips(Request::UpdateSiteProcess {
        site: "app".into(),
        name: "web".into(),
        process: spec,
    });
    assert_request_roundtrips(Request::SetSiteProcessDefaults {
        idle_minutes: Some(1),
        hold_secs: None,
        failure_cooldown_secs: None,
        run_timeout_secs: None,
        alive_secs: None,
        stop_grace_secs: None,
        wake_on_shared: Some(true),
        log_max_mb: None,
        reset: vec![yerd_ipc::SiteProcessDefaultField::HoldSecs],
    });
    assert_response_roundtrips(Response::Error {
        code: ErrorCode::ProcessStartFailed,
        message: "migrate exited with 1".into(),
    });
}

#[test]
fn laravel_rust_variants_roundtrip() {
    assert_request_roundtrips(Request::SetLaravelRustServer {
        site: "app".into(),
        enabled: false,
    });
    assert_request_roundtrips(Request::LaravelRustStatus { site: "app".into() });
    for hint in [None, Some("middleware.trust_proxies([]);".to_owned())] {
        assert_response_roundtrips(Response::LaravelRustStatus {
            status: yerd_ipc::LaravelRustStatus {
                site: "app".into(),
                port: 8123,
                managed: hint.is_none(),
                manual_command: "SERVER_HOST=127.0.0.1 SERVER_PORT=8123 npm run dev".into(),
                trust_proxies_hint: hint,
            },
        });
    }
}

#[test]
fn laravel_go_variants_roundtrip() {
    assert_request_roundtrips(Request::SetLaravelGoServer {
        site: "shop".into(),
        enabled: false,
    });
    assert_request_roundtrips(Request::LaravelGoStatus {
        site: "shop".into(),
    });
    for (hint, problem) in [
        (None, None),
        (
            Some("m.Proxies = []string{\"127.0.0.1\", \"::1\"}".to_owned()),
            Some("Go isn't installed.".to_owned()),
        ),
    ] {
        assert_response_roundtrips(Response::LaravelGoStatus {
            status: yerd_ipc::LaravelGoStatus {
                site: "shop".into(),
                port: 8123,
                managed: hint.is_none(),
                manual_command: "SERVER_HOST=127.0.0.1 SERVER_PORT=8123 npm run dev".into(),
                trust_proxies_hint: hint,
                go_problem: problem,
            },
        });
    }
}

#[test]
fn insights_variants_roundtrip() {
    assert_request_roundtrips(Request::InsightsStatus);
    assert_request_roundtrips(Request::SetInsightsEnabled {
        site: "blog".into(),
        enabled: false,
    });
    assert_request_roundtrips(Request::SetInsightsThresholds {
        thresholds: yerd_ipc::InsightsThresholds::default(),
    });
    assert_request_roundtrips(Request::InsightsOverview {
        site: "blog".into(),
        range: yerd_ipc::InsightsRange::OneDay,
    });
    assert_request_roundtrips(Request::ListInsightsRequests {
        site: "blog".into(),
        range: yerd_ipc::InsightsRange::OneHour,
        query: Some("GET".into()),
        sort: yerd_ipc::InsightsSort::Slowest,
        limit: 500,
    });
    assert_request_roundtrips(Request::GetInsightsRequest {
        site: "blog".into(),
        request_id: "ab".repeat(16),
        ts_ms: 1_700_000_000_000,
    });
    assert_request_roundtrips(Request::DismissInsightsIssue {
        site: "blog".into(),
        key: "00000000000000ff".into(),
        dismissed: false,
    });
    assert_request_roundtrips(Request::ClearInsights {
        site: "blog".into(),
    });
    assert_response_roundtrips(Response::InsightsStatus {
        sites: vec![],
        thresholds: yerd_ipc::InsightsThresholds::default(),
        capture_enabled: false,
        open_issues: 0,
    });
    assert_response_roundtrips(Response::InsightsOverview {
        overview: Box::new(yerd_ipc::InsightsOverview::empty(
            yerd_ipc::InsightsRange::OneHour,
        )),
    });
    assert_response_roundtrips(Response::InsightsRequests { requests: vec![] });
}

#[test]
fn create_site_laravel_go_roundtrips() {
    for database in [
        yerd_ipc::LaravelRustDatabase::Sqlite,
        yerd_ipc::LaravelRustDatabase::Postgres,
        yerd_ipc::LaravelRustDatabase::Mysql,
    ] {
        assert_request_roundtrips(Request::CreateSite {
            spec: yerd_ipc::CreateSiteSpec {
                name: "blog".into(),
                parent_dir: PathBuf::from("/srv"),
                php: PhpVersion::new(8, 4),
                secure: true,
                framework: yerd_ipc::Framework::LaravelGo {
                    options: yerd_ipc::LaravelGoOptions { database },
                },
            },
        });
    }
}

#[test]
fn create_site_laravel_rust_roundtrips() {
    for database in [
        yerd_ipc::LaravelRustDatabase::Sqlite,
        yerd_ipc::LaravelRustDatabase::Postgres,
        yerd_ipc::LaravelRustDatabase::Mysql,
    ] {
        assert_request_roundtrips(Request::CreateSite {
            spec: yerd_ipc::CreateSiteSpec {
                name: "blog".into(),
                parent_dir: PathBuf::from("/srv"),
                php: PhpVersion::new(8, 4),
                secure: true,
                framework: yerd_ipc::Framework::LaravelRust {
                    options: yerd_ipc::LaravelRustOptions { database },
                },
            },
        });
    }
}

fn migration_plan_fixture() -> yerd_ipc::MigrationPlan {
    yerd_ipc::MigrationPlan {
        tool: yerd_ipc::MigrationTool::Herd,
        source_found: true,
        parked: vec![yerd_ipc::MigrationParkedDir {
            path: PathBuf::from("/u/Herd"),
            already_parked: false,
        }],
        sites: vec![yerd_ipc::MigrationPlanSite {
            name: "shop".into(),
            path: PathBuf::from("/u/Herd/shop"),
            action: yerd_ipc::MigrationSiteAction::Skip,
            conflict: None,
            project_file_exists: false,
            contents: Some("php = \"8.3\"\n".into()),
            unmapped: vec![yerd_ipc::MigrationNote {
                setting: "integrations".into(),
                value: String::new(),
                reason: "not in .yerd.toml".into(),
            }],
            processes: vec![],
            processes_digest: None,
        }],
        proxies: vec![yerd_ipc::MigrationPlanProxy {
            name: "vite".into(),
            url: "http://127.0.0.1:5173".into(),
            secure: false,
            conflict: Some("taken".into()),
            unmapped: vec![],
        }],
        unmapped: vec![],
    }
}

#[test]
fn migration_requests_and_responses_roundtrip() {
    for tool in yerd_ipc::MigrationTool::ALL {
        assert_request_roundtrips(Request::MigrationPreview {
            path: PathBuf::from("/p/acme"),
            tool: Some(tool),
        });
        assert_request_roundtrips(Request::MigrationPlan { tool });
    }
    assert_request_roundtrips(Request::MigrationPreview {
        path: PathBuf::from("/p/acme"),
        tool: None,
    });
    assert_request_roundtrips(Request::MigrationCandidates { root: None });
    assert_request_roundtrips(Request::MigrationCandidates {
        root: Some(PathBuf::from("/u/Sites")),
    });
    let mut trust = BTreeMap::new();
    trust.insert(PathBuf::from("/p/acme"), "sha256:00".to_owned());
    assert_request_roundtrips(Request::ApplyMigration {
        tool: yerd_ipc::MigrationTool::Lerd,
        trust_processes: trust,
    });
    assert_response_roundtrips(Response::MigrationPreview {
        file: PathBuf::from("/p/acme/.yerd.toml"),
        project_file_exists: false,
        site: Some("acme".into()),
        detected: vec![yerd_ipc::MigrationTool::Herd, yerd_ipc::MigrationTool::Lerd],
        tool: None,
        translation: Box::default(),
    });
    assert_response_roundtrips(Response::MigrationCandidates {
        candidates: vec![yerd_ipc::MigrationCandidate {
            site: "acme".into(),
            path: PathBuf::from("/p/acme"),
            tools: vec![yerd_ipc::MigrationTool::Envkit],
        }],
        bulk_available: vec![yerd_ipc::MigrationTool::Flock],
    });
    assert_response_roundtrips(Response::MigrationPlan {
        plan: Box::new(migration_plan_fixture()),
    });
}

#[test]
fn external_apps_variants_roundtrip() {
    assert_request_roundtrips(Request::GetExternalApps);
    assert_request_roundtrips(Request::SetExternalApp {
        kind: yerd_ipc::AppKind::Editor,
        site: Some("blog".into()),
        choice: Some(yerd_ipc::AppChoice::Custom {
            target: "org.gnome.Ptyxis.desktop".into(),
            name: "Ptyxis".into(),
        }),
    });
    assert_request_roundtrips(Request::SetExternalApp {
        kind: yerd_ipc::AppKind::Terminal,
        site: None,
        choice: None,
    });
    let mut prefs = yerd_ipc::ExternalAppPrefs::default();
    prefs.site_editors.insert(
        "blog".into(),
        yerd_ipc::AppChoice::Known { id: "zed".into() },
    );
    assert_response_roundtrips(Response::ExternalApps {
        prefs: Box::new(prefs),
    });
}
