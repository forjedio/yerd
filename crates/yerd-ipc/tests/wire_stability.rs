//! Byte-exact wire-stability assertions for every `Request`,
//! `Response`, and `ErrorCode` variant.
//!
//! These literals are the published contract. A rename, reorder, or
//! casing change of any field or variant fails this file, which fails
//! CI before any downstream client sees a divergent wire format.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::disallowed_names
)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use yerd_ipc::{
    types::{MajorLine, NodeSource, PhpVersion, Site},
    AddableServiceType, BucketSummary, CaStatus, Channel, CloudflaredSource, CloudflaredStatus,
    Contributor, DatabaseSummary, DbSnapshotSummary, Diagnosis, DiagnosisCode, DumpCategory,
    DumpCounts, DumpEvent, DumpExtStatus, ErrorCode, FixReport, FixResult, InsightsEvent,
    InsightsIssue, InsightsIssueKind, InsightsKpis, InsightsLifecycle, InsightsOverview,
    InsightsPoint, InsightsQuery, InsightsRange, InsightsRequestDetail, InsightsRequestIssue,
    InsightsRequestSummary, InsightsRoute, InsightsRouteKind, InsightsSlice, InsightsSort,
    InsightsThresholds, InsightsTimePart, MailAttachment, MailDetail, MailHeader, MailStatus,
    MailSummary, NamedTunnelMeta, NodePreferenceRef, NodeProjectFile, NodeRelease, NodeSiteEntry,
    PhpPoolStatus, PoolRunState, PortRedirectTargets, PortStatus, ProxyEntry, ProxyRuleEntry,
    ReleaseNoteItem, ReleaseNotesEntry, Request, Response, ServiceAvailability, ServiceRunState,
    ServiceStatus, Severity, SiteCounts, SiteHostname, StagedArtifact, StatusReport, ToolComponent,
    ToolStatus, TunnelInfo, TunnelKind, TunnelProviderStatus, TunnelRunState, UpdateSource,
    WebToolStatus,
};

// ---------- Request ----------

#[test]
fn request_ping_byte_shape() {
    let s = serde_json::to_string(&Request::Ping).unwrap();
    assert_eq!(s, r#"{"type":"ping"}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, Request::Ping);
}

#[test]
fn request_list_sites_byte_shape() {
    let s = serde_json::to_string(&Request::ListSites).unwrap();
    assert_eq!(s, r#"{"type":"list_sites"}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, Request::ListSites);
}

#[test]
fn request_set_lan_enabled_byte_shape() {
    let s = serde_json::to_string(&Request::SetLanEnabled { enabled: true }).unwrap();
    assert_eq!(s, r#"{"type":"set_lan_enabled","enabled":true}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, Request::SetLanEnabled { enabled: true });
}

#[test]
fn request_mint_remote_setup_code_byte_shape() {
    let s = serde_json::to_string(&Request::MintRemoteSetupCode).unwrap();
    assert_eq!(s, r#"{"type":"mint_remote_setup_code"}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, Request::MintRemoteSetupCode);
}

#[test]
fn request_trust_browsers_byte_shape() {
    let s = serde_json::to_string(&Request::TrustBrowsers { uninstall: false }).unwrap();
    assert_eq!(s, r#"{"type":"trust_browsers","uninstall":false}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, Request::TrustBrowsers { uninstall: false });
}

#[test]
fn response_browser_trust_byte_shape() {
    let r = Response::BrowserTrust {
        attempted: 3,
        succeeded: 2,
        certutil_missing: false,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"browser_trust","attempted":3,"succeeded":2,"certutil_missing":false}"#
    );
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn browser_trust_enum_byte_shape() {
    for (v, tag) in [
        (yerd_ipc::BrowserTrust::Trusted, "trusted"),
        (yerd_ipc::BrowserTrust::Untrusted, "untrusted"),
        (yerd_ipc::BrowserTrust::ToolMissing, "tool_missing"),
    ] {
        let s = serde_json::to_string(&v).unwrap();
        assert_eq!(s, format!("\"{tag}\""));
        let back: yerd_ipc::BrowserTrust = serde_json::from_str(&s).unwrap();
        assert_eq!(back, v);
    }
}

#[test]
fn response_remote_setup_byte_shape() {
    let r = Response::RemoteSetup {
        code: "deadbeef".into(),
        url: "http://192.168.1.42:7073/remote-setup?code=deadbeef".into(),
        script_sha256: "ab".repeat(32),
        expires_in_secs: 900,
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = format!(
        r#"{{"type":"remote_setup","code":"deadbeef","url":"http://192.168.1.42:7073/remote-setup?code=deadbeef","script_sha256":"{}","expires_in_secs":900}}"#,
        "ab".repeat(32)
    );
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn request_park_byte_shape() {
    let r = Request::Park {
        path: PathBuf::from("/srv/foo"),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"park","path":"/srv/foo"}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn request_link_byte_shape() {
    let r = Request::Link {
        name: "foo".into(),
        path: PathBuf::from("/srv/foo"),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"link","name":"foo","path":"/srv/foo"}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn request_unlink_byte_shape() {
    let r = Request::Unlink { name: "foo".into() };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"unlink","name":"foo"}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn request_add_domain_byte_shape() {
    let r = Request::AddDomain {
        name: "foo".into(),
        domain: "api.foo.test".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"add_domain","name":"foo","domain":"api.foo.test"}"#
    );
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn request_remove_domain_byte_shape() {
    let r = Request::RemoveDomain {
        name: "foo".into(),
        domain: "*.foo.test".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"remove_domain","name":"foo","domain":"*.foo.test"}"#
    );
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn request_set_primary_domain_byte_shape() {
    let r = Request::SetPrimaryDomain {
        name: "foo".into(),
        domain: "corp.test".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_primary_domain","name":"foo","domain":"corp.test"}"#
    );
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn request_reset_domains_byte_shape() {
    let r = Request::ResetDomains { name: "foo".into() };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"reset_domains","name":"foo"}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn request_list_parked_byte_shape() {
    let s = serde_json::to_string(&Request::ListParked).unwrap();
    assert_eq!(s, r#"{"type":"list_parked"}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, Request::ListParked);
}

#[test]
fn request_unpark_byte_shape() {
    let r = Request::Unpark {
        path: "/srv/sites".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"unpark","path":"/srv/sites"}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn request_set_php_byte_shape() {
    let r = Request::SetPhp {
        name: "foo".into(),
        version: PhpVersion::new(8, 3),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_php","name":"foo","version":"8.3"}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn request_clear_php_byte_shape() {
    let r = Request::ClearPhp { name: "foo".into() };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"clear_php","name":"foo"}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_sites_php_pinned_byte_shape() {
    let app = Site::linked("app", "/srv/app", PhpVersion::new(8, 3)).unwrap();
    let mut entry = plain(app);
    entry.php_pinned = true;
    entry.site.set_php_pinned(true);
    let r = Response::Sites { sites: vec![entry] };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"sites","sites":[{"name":"app","document_root":"/srv/app","php":"8.3","secure":false,"kind":"linked","php_pinned":true,"uses_front_controller":false}]}"#;
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn request_set_secure_byte_shape() {
    let r = Request::SetSecure {
        name: "foo".into(),
        secure: true,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_secure","name":"foo","secure":true}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn request_set_web_root_byte_shape() {
    let some = Request::SetWebRoot {
        name: "foo".into(),
        path: Some("public".into()),
    };
    let s = serde_json::to_string(&some).unwrap();
    assert_eq!(s, r#"{"type":"set_web_root","name":"foo","path":"public"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), some);

    let none = Request::SetWebRoot {
        name: "foo".into(),
        path: None,
    };
    let s = serde_json::to_string(&none).unwrap();
    assert_eq!(s, r#"{"type":"set_web_root","name":"foo","path":null}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), none);
}

#[test]
fn request_daemon_info_byte_shape() {
    let s = serde_json::to_string(&Request::DaemonInfo).unwrap();
    assert_eq!(s, r#"{"type":"daemon_info"}"#);
    let back: Request = serde_json::from_str(&s).unwrap();
    assert_eq!(back, Request::DaemonInfo);
}

#[test]
fn request_install_php_byte_shape() {
    let r = Request::InstallPhp {
        version: PhpVersion::new(8, 5),
        confirm_legacy: false,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"install_php","version":"8.5"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_install_php_legacy_byte_shape() {
    let r = Request::InstallPhp {
        version: PhpVersion::new(7, 4),
        confirm_legacy: true,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"install_php","version":"7.4","confirm_legacy":true}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_install_php_old_payload_decodes_without_confirm_legacy() {
    let back: Request = serde_json::from_str(r#"{"type":"install_php","version":"8.5"}"#).unwrap();
    assert_eq!(
        back,
        Request::InstallPhp {
            version: PhpVersion::new(8, 5),
            confirm_legacy: false,
        }
    );
}

#[test]
fn request_install_php_streamed_byte_shape() {
    let r = Request::InstallPhpStreamed {
        version: PhpVersion::new(8, 5),
        confirm_legacy: false,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"install_php_streamed","version":"8.5"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_install_php_streamed_legacy_byte_shape() {
    let r = Request::InstallPhpStreamed {
        version: PhpVersion::new(8, 1),
        confirm_legacy: true,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"install_php_streamed","version":"8.1","confirm_legacy":true}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_default_php_byte_shape() {
    let r = Request::SetDefaultPhp {
        version: PhpVersion::new(8, 4),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_default_php","version":"8.4"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_list_php_byte_shape() {
    let s = serde_json::to_string(&Request::ListPhp).unwrap();
    assert_eq!(s, r#"{"type":"list_php"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::ListPhp
    );
}

#[test]
fn request_update_php_byte_shape() {
    let some = Request::UpdatePhp {
        version: Some(PhpVersion::new(8, 5)),
    };
    let s = serde_json::to_string(&some).unwrap();
    assert_eq!(s, r#"{"type":"update_php","version":"8.5"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), some);

    let all = Request::UpdatePhp { version: None };
    let s = serde_json::to_string(&all).unwrap();
    assert_eq!(s, r#"{"type":"update_php","version":null}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), all);
}

#[test]
fn request_check_php_updates_byte_shape() {
    let s = serde_json::to_string(&Request::CheckPhpUpdates).unwrap();
    assert_eq!(s, r#"{"type":"check_php_updates"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::CheckPhpUpdates
    );
}

#[test]
fn request_available_php_byte_shape() {
    let s = serde_json::to_string(&Request::AvailablePhp).unwrap();
    assert_eq!(s, r#"{"type":"available_php"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::AvailablePhp
    );
}

#[test]
fn request_add_php_extension_byte_shape() {
    let r = Request::AddPhpExtension {
        version: PhpVersion::new(8, 5),
        path: "/a/scrypt.so".into(),
        name: Some("scrypt".into()),
        zend: false,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"add_php_extension","version":"8.5","path":"/a/scrypt.so","name":"scrypt","zend":false}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);

    let none = Request::AddPhpExtension {
        version: PhpVersion::new(8, 5),
        path: "/a/scrypt.so".into(),
        name: None,
        zend: true,
    };
    let s = serde_json::to_string(&none).unwrap();
    assert_eq!(
        s,
        r#"{"type":"add_php_extension","version":"8.5","path":"/a/scrypt.so","name":null,"zend":true}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), none);
}

#[test]
fn request_remove_php_extension_byte_shape() {
    let r = Request::RemovePhpExtension {
        version: PhpVersion::new(8, 5),
        name: "scrypt".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"remove_php_extension","version":"8.5","name":"scrypt"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_list_php_extensions_byte_shape() {
    let s = serde_json::to_string(&Request::ListPhpExtensions).unwrap();
    assert_eq!(s, r#"{"type":"list_php_extensions"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::ListPhpExtensions
    );
}

#[test]
fn request_restart_php_byte_shape() {
    let r = Request::RestartPhp {
        version: PhpVersion::new(8, 3),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"restart_php","version":"8.3"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_php_logs_byte_shape() {
    let r = Request::PhpLogs {
        version: PhpVersion::new(8, 3),
        lines: 200,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"php_logs","version":"8.3","lines":200}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_php_logs_byte_shape() {
    let r = Response::PhpLogs {
        lines: vec!["NOTICE: ready to handle connections".into()],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"php_logs","lines":["NOTICE: ready to handle connections"]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn request_restart_all_php_byte_shape() {
    let s = serde_json::to_string(&Request::RestartAllPhp).unwrap();
    assert_eq!(s, r#"{"type":"restart_all_php"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::RestartAllPhp
    );
}

#[test]
fn request_uninstall_php_byte_shape() {
    let r = Request::UninstallPhp {
        version: PhpVersion::new(8, 3),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"uninstall_php","version":"8.3"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_status_byte_shape() {
    let s = serde_json::to_string(&Request::Status).unwrap();
    assert_eq!(s, r#"{"type":"status"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::Status
    );
}

#[test]
fn request_diagnose_byte_shape() {
    let s = serde_json::to_string(&Request::Diagnose).unwrap();
    assert_eq!(s, r#"{"type":"diagnose"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::Diagnose
    );
}

#[test]
fn request_restart_daemon_byte_shape() {
    let s = serde_json::to_string(&Request::RestartDaemon).unwrap();
    assert_eq!(s, r#"{"type":"restart_daemon"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::RestartDaemon
    );
}

#[test]
fn request_doctor_fix_byte_shape() {
    let s = serde_json::to_string(&Request::DoctorFix).unwrap();
    assert_eq!(s, r#"{"type":"doctor_fix"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::DoctorFix
    );
}

// ---------- Response ----------

#[test]
fn response_pong_byte_shape() {
    let s = serde_json::to_string(&Response::Pong).unwrap();
    assert_eq!(s, r#"{"type":"pong"}"#);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, Response::Pong);
}

#[test]
fn response_ok_byte_shape() {
    let s = serde_json::to_string(&Response::Ok).unwrap();
    assert_eq!(s, r#"{"type":"ok"}"#);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, Response::Ok);
}

#[test]
fn response_sites_zero_byte_shape() {
    let r = Response::Sites { sites: vec![] };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"sites","sites":[]}"#);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

/// A non-WordPress `SiteEntry` - `is_wordpress` is omitted from the wire
/// (`skip_serializing_if`), so this is what most sites look like.
fn plain(mut site: Site) -> yerd_ipc::SiteEntry {
    site.set_php_pinned(false);
    yerd_ipc::SiteEntry {
        php_pinned: false,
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
    }
}

#[test]
fn response_sites_one_byte_shape() {
    let foo = Site::parked("foo", "/srv/foo", PhpVersion::new(8, 3)).unwrap();
    let r = Response::Sites {
        sites: vec![plain(foo)],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"sites","sites":[{"name":"foo","document_root":"/srv/foo","php":"8.3","secure":false,"kind":"parked","uses_front_controller":false}]}"#;
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_sites_two_byte_shape() {
    let alpha = Site::parked("alpha", "/srv/alpha", PhpVersion::new(8, 3)).unwrap();
    let mut beta = Site::linked("beta", "/srv/beta", PhpVersion::new(7, 4)).unwrap();
    beta.set_secure(true);
    let r = Response::Sites {
        sites: vec![plain(alpha), plain(beta)],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"sites","sites":[{"name":"alpha","document_root":"/srv/alpha","php":"8.3","secure":false,"kind":"parked","uses_front_controller":false},{"name":"beta","document_root":"/srv/beta","php":"7.4","secure":true,"kind":"linked","uses_front_controller":false}]}"#;
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_sites_with_web_subpath_byte_shape() {
    let mut app = Site::linked("app", "/srv/app", PhpVersion::new(8, 3)).unwrap();
    app.set_web_subpath("public");
    let r = Response::Sites {
        sites: vec![plain(app)],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"sites","sites":[{"name":"app","document_root":"/srv/app","web_subpath":"public","php":"8.3","secure":false,"kind":"linked","uses_front_controller":false}]}"#;
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_sites_wordpress_byte_shape() {
    let blog = Site::parked("blog", "/srv/blog", PhpVersion::new(8, 3)).unwrap();
    let r = Response::Sites {
        sites: vec![yerd_ipc::SiteEntry {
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
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"sites","sites":[{"name":"blog","document_root":"/srv/blog","php":"8.3","secure":false,"kind":"parked","is_wordpress":true,"uses_front_controller":false}]}"#;
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_sites_customized_domains_byte_shape() {
    let blog = Site::parked("blog", "/srv/blog", PhpVersion::new(8, 3)).unwrap();
    let r = Response::Sites {
        sites: vec![yerd_ipc::SiteEntry {
            php_pinned: false,
            site: blog,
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
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"sites","sites":[{"name":"blog","document_root":"/srv/blog","php":"8.3","secure":false,"kind":"parked","primary_domain":"corp.test","domains":["corp.test","*.blog.test"],"apex_shadowed_by":"shop","uses_front_controller":false}]}"#;
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_sites_wp_auto_login_byte_shape() {
    let mut blog = Site::parked("blog", "/srv/blog", PhpVersion::new(8, 3)).unwrap();
    blog.set_wp_auto_login(true);
    blog.set_wp_auto_login_user(Some("admin".into()));
    let r = Response::Sites {
        sites: vec![yerd_ipc::SiteEntry {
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
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"sites","sites":[{"name":"blog","document_root":"/srv/blog","php":"8.3","secure":false,"kind":"parked","wp_auto_login":true,"wp_auto_login_user":"admin","is_wordpress":true,"uses_front_controller":false}]}"#;
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_sites_favourite_byte_shape() {
    let blog = Site::parked("blog", "/srv/blog", PhpVersion::new(8, 3)).unwrap();
    let mut entry = plain(blog);
    entry.favourite = true;
    let r = Response::Sites { sites: vec![entry] };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"sites","sites":[{"name":"blog","document_root":"/srv/blog","php":"8.3","secure":false,"kind":"parked","uses_front_controller":false,"favourite":true}]}"#;
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_sites_framework_byte_shape() {
    let cms = Site::parked("cms", "/srv/cms", PhpVersion::new(8, 3)).unwrap();
    let mut entry = plain(cms);
    entry.framework = Some(yerd_ipc::types::SiteFramework::Statamic);
    let r = Response::Sites { sites: vec![entry] };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"sites","sites":[{"name":"cms","document_root":"/srv/cms","php":"8.3","secure":false,"kind":"parked","uses_front_controller":false,"framework":"statamic"}]}"#;
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_sites_added_at_byte_shape() {
    let blog = Site::parked("blog", "/srv/blog", PhpVersion::new(8, 3)).unwrap();
    let mut entry = plain(blog);
    entry.added_at = Some(1_764_100_000);
    let r = Response::Sites { sites: vec![entry] };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"sites","sites":[{"name":"blog","document_root":"/srv/blog","php":"8.3","secure":false,"kind":"parked","uses_front_controller":false,"added_at":1764100000}]}"#;
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_parked_byte_shape() {
    let r = Response::Parked {
        paths: vec!["/a".into(), "/b".into()],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"parked","paths":["/a","/b"]}"#);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_parked_empty_byte_shape() {
    let r = Response::Parked { paths: vec![] };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"parked","paths":[]}"#);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_info_byte_shape() {
    let r = Response::Info {
        dns_addr: "127.0.0.1:1053".parse().unwrap(),
        tld: "test".into(),
        ca_path: std::path::PathBuf::from("/home/u/.local/share/yerd/ca.cert.pem"),
        ca_fingerprint: "ab".repeat(32),
        http_port: 8080,
        https_port: 8443,
        fallback_http: 8080,
        fallback_https: 8443,
        dns_port: 1053,
        lan_ip: None,
    };
    let s = serde_json::to_string(&r).unwrap();
    // `lan_ip: None` is skipped, so the byte shape is unchanged from before v18.
    let expected = format!(
        r#"{{"type":"info","dns_addr":"127.0.0.1:1053","tld":"test","ca_path":"/home/u/.local/share/yerd/ca.cert.pem","ca_fingerprint":"{}","http_port":8080,"https_port":8443,"fallback_http":8080,"fallback_https":8443,"dns_port":1053}}"#,
        "ab".repeat(32)
    );
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);

    // With a LAN IP present it appears as a trailing field.
    let with_lan = Response::Info {
        dns_addr: "127.0.0.1:1053".parse().unwrap(),
        tld: "test".into(),
        ca_path: std::path::PathBuf::from("/x"),
        ca_fingerprint: "ab".repeat(32),
        http_port: 8080,
        https_port: 8443,
        fallback_http: 8080,
        fallback_https: 8443,
        dns_port: 1053,
        lan_ip: Some("192.168.1.42".parse().unwrap()),
    };
    let s2 = serde_json::to_string(&with_lan).unwrap();
    let expected_lan = format!(
        r#"{{"type":"info","dns_addr":"127.0.0.1:1053","tld":"test","ca_path":"/x","ca_fingerprint":"{}","http_port":8080,"https_port":8443,"fallback_http":8080,"fallback_https":8443,"dns_port":1053,"lan_ip":"192.168.1.42"}}"#,
        "ab".repeat(32)
    );
    assert_eq!(s2, expected_lan);
    assert_eq!(serde_json::from_str::<Response>(&s2).unwrap(), with_lan);

    let legacy = format!(
        r#"{{"type":"info","dns_addr":"127.0.0.1:1053","tld":"test","ca_path":"/x","ca_fingerprint":"{}"}}"#,
        "ab".repeat(32)
    );
    let decoded: Response = serde_json::from_str(&legacy).unwrap();
    assert!(matches!(
        decoded,
        Response::Info {
            http_port: 0,
            https_port: 0,
            fallback_http: 0,
            fallback_https: 0,
            dns_port: 0,
            ..
        }
    ));
}

#[test]
fn response_php_versions_byte_shape() {
    let r = Response::PhpVersions {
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
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"php_versions","installed":["8.3","8.5"],"default":"8.5"}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_php_versions_ffi_and_libvips_byte_shape() {
    let r = Response::PhpVersions {
        installed: vec![PhpVersion::new(8, 5)],
        default: PhpVersion::new(8, 5),
        updates: Box::default(),
        settings: BTreeMap::new(),
        version_settings: Box::new(BTreeMap::new()),
        directives: Box::new(BTreeMap::new()),
        pool: Box::new(BTreeMap::new()),
        ffi_versions: Box::new(vec![PhpVersion::new(8, 5)]),
        libvips_found: Some(false),
        xdebug: Box::default(),
        xdebug_versions: Box::default(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"php_versions","installed":["8.5"],"default":"8.5","ffi_versions":["8.5"],"libvips_found":false}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);

    let old = r#"{"type":"php_versions","installed":["8.5"],"default":"8.5"}"#;
    match serde_json::from_str::<Response>(old).unwrap() {
        Response::PhpVersions {
            ffi_versions,
            libvips_found,
            ..
        } => {
            assert!(ffi_versions.is_empty());
            assert_eq!(libvips_found, None);
        }
        other => panic!("expected PhpVersions, got {other:?}"),
    }
}

#[test]
fn response_php_extensions_byte_shape() {
    let r = Response::PhpExtensions {
        by_version: BTreeMap::from([(
            PhpVersion::new(8, 5),
            vec![yerd_ipc::PhpExtInfo {
                name: "scrypt".into(),
                path: "/a/scrypt.so".into(),
                zend: false,
                present: true,
            }],
        )]),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"php_extensions","by_version":{"8.5":[{"name":"scrypt","path":"/a/scrypt.so","zend":false,"present":true}]}}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_php_versions_with_updates_byte_shape() {
    let r = Response::PhpVersions {
        installed: vec![PhpVersion::new(8, 5)],
        default: PhpVersion::new(8, 5),
        updates: Box::new(vec![yerd_ipc::PhpUpdate {
            version: PhpVersion::new(8, 5),
            installed: "8.5.6".into(),
            latest: "8.5.7".into(),
        }]),
        settings: BTreeMap::new(),
        version_settings: Box::new(BTreeMap::new()),
        directives: Box::new(BTreeMap::new()),
        ffi_versions: Box::new(vec![]),
        libvips_found: None,
        xdebug: Box::default(),
        xdebug_versions: Box::default(),
        pool: Box::new(BTreeMap::new()),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"php_versions","installed":["8.5"],"default":"8.5","updates":[{"version":"8.5","installed":"8.5.6","latest":"8.5.7"}]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_php_versions_with_settings_byte_shape() {
    let r = Response::PhpVersions {
        installed: vec![PhpVersion::new(8, 5)],
        default: PhpVersion::new(8, 5),
        updates: Box::default(),
        settings: BTreeMap::from([
            ("memory_limit".to_string(), "512M".to_string()),
            ("display_errors".to_string(), "On".to_string()),
        ]),
        version_settings: Box::new(BTreeMap::new()),
        directives: Box::new(BTreeMap::new()),
        ffi_versions: Box::new(vec![]),
        libvips_found: None,
        xdebug: Box::default(),
        xdebug_versions: Box::default(),
        pool: Box::new(BTreeMap::new()),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"php_versions","installed":["8.5"],"default":"8.5","settings":{"display_errors":"On","memory_limit":"512M"}}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_php_versions_with_version_settings_and_directives_byte_shape() {
    let r = Response::PhpVersions {
        installed: vec![PhpVersion::new(8, 3)],
        default: PhpVersion::new(8, 3),
        updates: Box::default(),
        settings: BTreeMap::new(),
        version_settings: Box::new(BTreeMap::from([(
            PhpVersion::new(8, 3),
            BTreeMap::from([("memory_limit".to_string(), "1G".to_string())]),
        )])),
        directives: Box::new(BTreeMap::from([(
            PhpVersion::new(8, 3),
            BTreeMap::from([("xdebug.mode".to_string(), "debug".to_string())]),
        )])),
        ffi_versions: Box::new(vec![]),
        libvips_found: None,
        xdebug: Box::default(),
        xdebug_versions: Box::default(),
        pool: Box::new(BTreeMap::new()),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"php_versions","installed":["8.3"],"default":"8.3","version_settings":{"8.3":{"memory_limit":"1G"}},"directives":{"8.3":{"xdebug.mode":"debug"}}}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);

    let legacy = r#"{"type":"php_versions","installed":["8.3"],"default":"8.3"}"#;
    let decoded: Response = serde_json::from_str(legacy).unwrap();
    assert!(matches!(
        decoded,
        Response::PhpVersions {
            ref version_settings,
            ref directives,
            ref pool,
            ..
        } if version_settings.is_empty() && directives.is_empty() && pool.is_empty()
    ));
}

#[test]
fn response_php_versions_with_pool_byte_shape() {
    let r = Response::PhpVersions {
        installed: vec![PhpVersion::new(8, 4)],
        default: PhpVersion::new(8, 4),
        updates: Box::default(),
        settings: BTreeMap::new(),
        version_settings: Box::new(BTreeMap::new()),
        directives: Box::new(BTreeMap::new()),
        ffi_versions: Box::new(vec![]),
        libvips_found: None,
        xdebug: Box::default(),
        xdebug_versions: Box::default(),
        pool: Box::new(BTreeMap::from([(
            PhpVersion::new(8, 4),
            BTreeMap::from([("max_children".to_string(), "32".to_string())]),
        )])),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"php_versions","installed":["8.4"],"default":"8.4","pool":{"8.4":{"max_children":"32"}}}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn request_set_php_pool_settings_byte_shape() {
    let r = Request::SetPhpPoolSettings {
        version: PhpVersion::new(8, 4),
        settings: BTreeMap::from([("max_children".to_string(), "32".to_string())]),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_php_pool_settings","version":"8.4","settings":{"max_children":"32"}}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);

    let reset = Request::SetPhpPoolSettings {
        version: PhpVersion::new(8, 4),
        settings: BTreeMap::from([("max_children".to_string(), String::new())]),
    };
    let s = serde_json::to_string(&reset).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_php_pool_settings","version":"8.4","settings":{"max_children":""}}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), reset);
}

#[test]
fn request_set_php_settings_byte_shape() {
    let empty = Request::SetPhpSettings {
        settings: BTreeMap::new(),
    };
    let s = serde_json::to_string(&empty).unwrap();
    assert_eq!(s, r#"{"type":"set_php_settings","settings":{}}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), empty);

    let populated = Request::SetPhpSettings {
        settings: BTreeMap::from([
            ("memory_limit".to_string(), "512M".to_string()),
            ("max_execution_time".to_string(), "30".to_string()),
        ]),
    };
    let s = serde_json::to_string(&populated).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_php_settings","settings":{"max_execution_time":"30","memory_limit":"512M"}}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), populated);
}

#[test]
fn request_set_php_version_settings_byte_shape() {
    let r = Request::SetPhpVersionSettings {
        version: PhpVersion::new(8, 3),
        settings: BTreeMap::from([("memory_limit".to_string(), "1G".to_string())]),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_php_version_settings","version":"8.3","settings":{"memory_limit":"1G"}}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_php_directives_byte_shape() {
    let r = Request::SetPhpDirectives {
        version: PhpVersion::new(8, 3),
        directives: BTreeMap::from([("xdebug.mode".to_string(), "debug".to_string())]),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_php_directives","version":"8.3","directives":{"xdebug.mode":"debug"}}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_available_php_byte_shape() {
    let r = Response::AvailablePhp {
        available: vec![PhpVersion::new(8, 4), PhpVersion::new(8, 5)],
        installed: vec![PhpVersion::new(8, 5)],
        legacy: vec![],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"available_php","available":["8.4","8.5"],"installed":["8.5"]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_available_php_with_legacy_byte_shape() {
    let r = Response::AvailablePhp {
        available: vec![PhpVersion::new(8, 4), PhpVersion::new(8, 5)],
        installed: vec![PhpVersion::new(8, 5)],
        legacy: vec![PhpVersion::new(7, 4), PhpVersion::new(8, 1)],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"available_php","available":["8.4","8.5"],"installed":["8.5"],"legacy":["7.4","8.1"]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_error_each_code_byte_shape() {
    for (code, text) in [
        (ErrorCode::NotFound, "not_found"),
        (ErrorCode::AlreadyExists, "already_exists"),
        (ErrorCode::InvalidPath, "invalid_path"),
        (ErrorCode::PortInUse, "port_in_use"),
        (ErrorCode::ExtensionLoadFailed, "extension_load_failed"),
        (ErrorCode::LegacyRestricted, "legacy_restricted"),
        (ErrorCode::XdebugUnavailable, "xdebug_unavailable"),
        (ErrorCode::InvalidSetting, "invalid_setting"),
        (ErrorCode::ProjectFileInvalid, "project_file_invalid"),
        (ErrorCode::ProcessStartFailed, "process_start_failed"),
        (ErrorCode::ProcessRefused, "process_refused"),
        (ErrorCode::TldElevationRequired, "tld_elevation_required"),
        (ErrorCode::WorktreeDirty, "worktree_dirty"),
        (ErrorCode::DatabaseKept, "database_kept"),
        (ErrorCode::Internal, "internal"),
    ] {
        let r = Response::Error {
            code,
            message: "x".into(),
        };
        let s = serde_json::to_string(&r).unwrap();
        let expected = format!(r#"{{"type":"error","code":"{text}","message":"x"}}"#);
        assert_eq!(s, expected, "code = {code:?}");
        let back: Response = serde_json::from_str(&s).unwrap();
        assert_eq!(back, r, "code = {code:?}");
    }
}

#[test]
fn response_status_byte_shape() {
    let r = Response::Status {
        report: Box::new(StatusReport {
            daemon_pid: 4242,
            uptime_secs: 7,
            daemon_rss_bytes: Some(2048),
            tld: "test".into(),
            http: PortStatus {
                requested: 80,
                bound: 8080,
                fell_back: true,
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
                trusted_system: Some(false),
                php_trusts_ca: None,
                browser_trust: None,
            },
            resolver_installed: Some(true),
            resolver_points_to: None,
            port_redirect: None,
            foreign_web_listener: None,
            resolver_backup: None,
            default_php: PhpVersion::new(8, 5),
            php: vec![PhpPoolStatus {
                version: PhpVersion::new(8, 5),
                installed_patch: Some("8.5.6".into()),
                state: PoolRunState::Running,
                pid: Some(99),
                listen: Some("/run/fpm.sock".into()),
                rss_bytes: Some(1024),
                update_available: None,
            }],
            sites: SiteCounts {
                parked: 1,
                linked: 2,
                secured: 1,
            },
            load_avg: Some([100, 50, 25]),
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
        }),
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = format!(
        r#"{{"type":"status","report":{{"daemon_pid":4242,"uptime_secs":7,"daemon_rss_bytes":2048,"tld":"test","http":{{"requested":80,"bound":8080,"fell_back":true}},"https":{{"requested":443,"bound":8443,"fell_back":true}},"dns_addr":"127.0.0.1:1053","ca":{{"path":"/x/ca.cert.pem","fingerprint":"{}","trusted_system":false}},"resolver_installed":true,"default_php":"8.5","php":[{{"version":"8.5","installed_patch":"8.5.6","state":"running","pid":99,"listen":"/run/fpm.sock","rss_bytes":1024,"update_available":null}}],"sites":{{"parked":1,"linked":2,"secured":1}},"load_avg":[100,50,25],"daemon_version":"2.0.1","symlink_protection":true,"mcp_enabled":false,"lan_enabled":false,"language":"en"}}}}"#,
        "ab".repeat(32)
    );
    assert_eq!(s, expected);
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn status_port_redirect_appears_only_when_some() {
    let mut report = sample_status_report();
    report.port_redirect = Some(true);
    let s = serde_json::to_string(&report).unwrap();
    assert!(
        s.contains(r#""resolver_installed":true,"port_redirect":true"#),
        "{s}"
    );

    report.port_redirect = None;
    let s = serde_json::to_string(&report).unwrap();
    assert!(!s.contains("port_redirect"), "{s}");
}

#[test]
fn status_redirect_targets_appear_only_when_some() {
    let mut report = sample_status_report();
    report.port_redirect_targets = Some(PortRedirectTargets {
        http: 8080,
        https: 8443,
    });
    report.lan_redirect_targets = Some(PortRedirectTargets {
        http: 8081,
        https: 8444,
    });
    let s = serde_json::to_string(&report).unwrap();
    assert!(
        s.contains(r#""port_redirect_targets":{"http":8080,"https":8443}"#),
        "{s}"
    );
    assert!(
        s.contains(r#""lan_redirect_targets":{"http":8081,"https":8444}"#),
        "{s}"
    );

    report.port_redirect_targets = None;
    report.lan_redirect_targets = None;
    let s = serde_json::to_string(&report).unwrap();
    assert!(!s.contains("redirect_targets"), "{s}");
}

#[test]
fn status_legacy_pf_redirect_appears_only_when_some() {
    let mut report = sample_status_report();
    report.legacy_pf_redirect = Some(true);
    let s = serde_json::to_string(&report).unwrap();
    assert!(s.contains(r#""legacy_pf_redirect":true"#), "{s}");

    report.legacy_pf_redirect = None;
    let s = serde_json::to_string(&report).unwrap();
    assert!(!s.contains("legacy_pf_redirect"), "{s}");
}

#[test]
fn status_foreign_web_listener_appears_only_when_some() {
    let mut report = sample_status_report();
    report.port_redirect = Some(true);
    report.foreign_web_listener = Some(true);
    let s = serde_json::to_string(&report).unwrap();
    assert!(
        s.contains(r#""port_redirect":true,"foreign_web_listener":true"#),
        "{s}"
    );

    report.foreign_web_listener = None;
    let s = serde_json::to_string(&report).unwrap();
    assert!(!s.contains("foreign_web_listener"), "{s}");
}

#[test]
fn status_resolver_backup_appears_only_when_some() {
    let mut report = sample_status_report();
    report.port_redirect = Some(true);
    report.resolver_backup =
        Some("/Library/Application Support/io.yerd.Yerd/resolver-backups/test-1.conf".to_owned());
    let s = serde_json::to_string(&report).unwrap();
    assert!(
        s.contains(r#""port_redirect":true,"resolver_backup":"/Library"#),
        "{s}"
    );

    report.resolver_backup = None;
    let s = serde_json::to_string(&report).unwrap();
    assert!(!s.contains("resolver_backup"), "{s}");
}

#[test]
fn status_node_updates_appears_only_when_nonzero() {
    let mut report = sample_status_report();
    let s = serde_json::to_string(&report).unwrap();
    assert!(!s.contains("node_updates"), "{s}");
    report.node_updates = 2;
    let s = serde_json::to_string(&report).unwrap();
    assert!(s.ends_with(r#","node_updates":2,"language":"en"}"#), "{s}");
}

#[test]
fn status_service_updates_appears_only_when_nonzero() {
    let mut report = sample_status_report();
    let s = serde_json::to_string(&report).unwrap();
    assert!(!s.contains("service_updates"), "{s}");
    report.service_updates = 1;
    let s = serde_json::to_string(&report).unwrap();
    assert!(
        s.ends_with(r#","service_updates":1,"language":"en"}"#),
        "{s}"
    );
    assert_eq!(serde_json::from_str::<StatusReport>(&s).unwrap(), report);
}

#[test]
fn status_tool_fields_appear_only_when_set() {
    let mut report = sample_status_report();
    let s = serde_json::to_string(&report).unwrap();
    assert!(!s.contains("tool_updates"), "{s}");
    assert!(!s.contains("tools_checked_at"), "{s}");
    report.tool_updates = 2;
    report.tools_checked_at = Some(1_719_445_200);
    let s = serde_json::to_string(&report).unwrap();
    assert!(
        s.ends_with(r#","tool_updates":2,"tools_checked_at":1719445200,"language":"en"}"#),
        "{s}"
    );
}

/// A minimal healthy report for field-presence assertions.
fn sample_status_report() -> StatusReport {
    StatusReport {
        daemon_pid: 1,
        uptime_secs: 0,
        daemon_rss_bytes: None,
        tld: "test".into(),
        http: PortStatus {
            requested: 80,
            bound: 8080,
            fell_back: true,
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
            trusted_system: Some(true),
            php_trusts_ca: None,
            browser_trust: None,
        },
        resolver_installed: Some(true),
        resolver_points_to: None,
        port_redirect: None,
        foreign_web_listener: None,
        resolver_backup: None,
        default_php: PhpVersion::new(8, 5),
        php: vec![],
        sites: SiteCounts::default(),
        load_avg: None,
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
fn status_services_appear_only_when_non_empty() {
    let mut report = sample_status_report();
    let s = serde_json::to_string(&report).unwrap();
    assert!(
        !s.contains("services"),
        "empty services must be omitted: {s}"
    );

    report.services = vec![ServiceStatus {
        service: "redis".into(),
        display_name: "Redis (Valkey)".into(),
        installed_versions: vec!["8".into()],
        selected_version: Some("8".into()),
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
    }];
    let s = serde_json::to_string(&report).unwrap();
    assert!(
        s.contains(r#""daemon_version":"2.0.1","services":[{"service":"redis""#),
        "{s}"
    );
    let back: StatusReport = serde_json::from_str(&s).unwrap();
    assert_eq!(back, report);
}

#[test]
fn response_diagnoses_byte_shape() {
    let r = Response::Diagnoses {
        items: vec![Diagnosis {
            code: DiagnosisCode::PortFallback,
            severity: Severity::Warn,
            title: "t".into(),
            detail: "d".into(),
            remedy: Some("sudo yerd elevate ports".into()),
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"diagnoses","items":[{"code":"port_fallback","severity":"warn","title":"t","detail":"d","remedy":"sudo yerd elevate ports"}]}"#
    );
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn response_doctor_fix_byte_shape() {
    let r = Response::DoctorFix {
        report: FixReport {
            performed: vec![FixResult {
                code: DiagnosisCode::FpmPoolFailed,
                ok: true,
                message: "restarted 8.5".into(),
            }],
            manual: vec![Diagnosis {
                code: DiagnosisCode::CaNotTrusted,
                severity: Severity::Warn,
                title: "t".into(),
                detail: "d".into(),
                remedy: Some("sudo yerd elevate trust".into()),
            }],
        },
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"doctor_fix","report":{"performed":[{"code":"fpm_pool_failed","ok":true,"message":"restarted 8.5"}],"manual":[{"code":"ca_not_trusted","severity":"warn","title":"t","detail":"d","remedy":"sudo yerd elevate trust"}]}}"#
    );
    let back: Response = serde_json::from_str(&s).unwrap();
    assert_eq!(back, r);
}

#[test]
fn pool_run_state_each_variant_byte_shape() {
    for (st, expected) in [
        (PoolRunState::Running, r#""running""#),
        (PoolRunState::Stopped, r#""stopped""#),
        (PoolRunState::Failed, r#""failed""#),
    ] {
        assert_eq!(serde_json::to_string(&st).unwrap(), expected);
    }
}

#[test]
fn severity_each_variant_byte_shape() {
    for (sv, expected) in [
        (Severity::Ok, r#""ok""#),
        (Severity::Warn, r#""warn""#),
        (Severity::Fail, r#""fail""#),
    ] {
        assert_eq!(serde_json::to_string(&sv).unwrap(), expected);
    }
}

#[test]
fn diagnosis_code_each_variant_byte_shape() {
    let cases: &[(DiagnosisCode, &str)] = &[
        (DiagnosisCode::DaemonDown, r#""daemon_down""#),
        (DiagnosisCode::PortFallback, r#""port_fallback""#),
        (DiagnosisCode::WebPortsUnbound, r#""web_ports_unbound""#),
        (
            DiagnosisCode::ForeignWebListener,
            r#""foreign_web_listener""#,
        ),
        (DiagnosisCode::DnsPortUnbound, r#""dns_port_unbound""#),
        (DiagnosisCode::CaNotTrusted, r#""ca_not_trusted""#),
        (
            DiagnosisCode::ResolverNotInstalled,
            r#""resolver_not_installed""#,
        ),
        (DiagnosisCode::NoPhpInstalled, r#""no_php_installed""#),
        (
            DiagnosisCode::DefaultPhpNotInstalled,
            r#""default_php_not_installed""#,
        ),
        (DiagnosisCode::FpmPoolFailed, r#""fpm_pool_failed""#),
        (
            DiagnosisCode::PhpUpdateAvailable,
            r#""php_update_available""#,
        ),
        (DiagnosisCode::NoSites, r#""no_sites""#),
        (
            DiagnosisCode::ResolverBackupSaved,
            r#""resolver_backup_saved""#,
        ),
        (DiagnosisCode::ServiceFailed, r#""service_failed""#),
        (DiagnosisCode::BinDirNotOnPath, r#""bin_dir_not_on_path""#),
        (DiagnosisCode::PhpCaNotTrusted, r#""php_ca_not_trusted""#),
        (
            DiagnosisCode::SymlinkProtectionDisabled,
            r#""symlink_protection_disabled""#,
        ),
        (DiagnosisCode::DomainShadowed, r#""domain_shadowed""#),
        (DiagnosisCode::PortRedirectStale, r#""port_redirect_stale""#),
        (DiagnosisCode::LanRedirectStale, r#""lan_redirect_stale""#),
        (
            DiagnosisCode::LegacyPortRedirect,
            r#""legacy_port_redirect""#,
        ),
        (
            DiagnosisCode::ServiceOverrideInvalid,
            r#""service_override_invalid""#,
        ),
        (
            DiagnosisCode::OutboundProxyUnreachable,
            r#""outbound_proxy_unreachable""#,
        ),
        (
            DiagnosisCode::OutboundProxyPacUnsupported,
            r#""outbound_proxy_pac_unsupported""#,
        ),
        (
            DiagnosisCode::ResolverPointsElsewhere,
            r#""resolver_points_elsewhere""#,
        ),
        (DiagnosisCode::StaleResolver, r#""stale_resolver""#),
        (DiagnosisCode::TldNotResolving, r#""tld_not_resolving""#),
        (DiagnosisCode::StaleServiceEntry, r#""stale_service_entry""#),
        (DiagnosisCode::AllGood, r#""all_good""#),
    ];
    for (code, expected) in cases {
        assert_eq!(&serde_json::to_string(code).unwrap(), expected, "{code:?}");
    }
}

// ---------- ErrorCode (standalone) ----------

#[test]
fn error_code_each_variant_byte_shape() {
    let cases: &[(ErrorCode, &str)] = &[
        (ErrorCode::NotFound, r#""not_found""#),
        (ErrorCode::AlreadyExists, r#""already_exists""#),
        (ErrorCode::InvalidPath, r#""invalid_path""#),
        (ErrorCode::PortInUse, r#""port_in_use""#),
        (ErrorCode::ExtensionLoadFailed, r#""extension_load_failed""#),
        (ErrorCode::PortReserved, r#""port_reserved""#),
        (ErrorCode::SiteNotFound, r#""site_not_found""#),
        (ErrorCode::SiteNotLaravel, r#""site_not_laravel""#),
        (ErrorCode::UnknownServiceType, r#""unknown_service_type""#),
        (
            ErrorCode::InstanceAlreadyExists,
            r#""instance_already_exists""#,
        ),
        (ErrorCode::LanNotReady, r#""lan_not_ready""#),
        (ErrorCode::LegacyRestricted, r#""legacy_restricted""#),
        (ErrorCode::XdebugUnavailable, r#""xdebug_unavailable""#),
        (ErrorCode::InvalidSetting, r#""invalid_setting""#),
        (ErrorCode::ProjectFileInvalid, r#""project_file_invalid""#),
        (ErrorCode::ProcessStartFailed, r#""process_start_failed""#),
        (ErrorCode::ProcessRefused, r#""process_refused""#),
        (
            ErrorCode::TldElevationRequired,
            r#""tld_elevation_required""#,
        ),
        (ErrorCode::WorktreeDirty, r#""worktree_dirty""#),
        (ErrorCode::DatabaseKept, r#""database_kept""#),
        (ErrorCode::Internal, r#""internal""#),
    ];
    for (code, expected) in cases {
        let s = serde_json::to_string(code).unwrap();
        assert_eq!(&s, expected, "code = {code:?}");
        let back: ErrorCode = serde_json::from_str(&s).unwrap();
        assert_eq!(back, *code);
    }
}

// ---------- Services (request + response) ----------

#[test]
fn request_list_services_byte_shape() {
    let s = serde_json::to_string(&Request::ListServices).unwrap();
    assert_eq!(s, r#"{"type":"list_services"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::ListServices
    );
}

#[test]
fn request_available_services_byte_shape() {
    let s = serde_json::to_string(&Request::AvailableServices).unwrap();
    assert_eq!(s, r#"{"type":"available_services"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::AvailableServices
    );
}

#[test]
fn request_available_wordpress_versions_byte_shape() {
    let s = serde_json::to_string(&Request::AvailableWordpressVersions).unwrap();
    assert_eq!(s, r#"{"type":"available_wordpress_versions"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::AvailableWordpressVersions
    );
}

#[test]
fn request_mint_wordpress_login_token_byte_shape() {
    let r = Request::MintWordpressLoginToken {
        site: "blog".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"mint_wordpress_login_token","site":"blog"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_wordpress_auto_login_byte_shape() {
    let r = Request::SetWordpressAutoLogin {
        name: "blog".into(),
        enabled: true,
        user: Some("admin".into()),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_wordpress_auto_login","name":"blog","enabled":true,"user":"admin"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_front_controller_byte_shape() {
    let r = Request::SetFrontController {
        name: "blog".into(),
        enabled: true,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_front_controller","name":"blog","enabled":true}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_add_route_rule_byte_shape() {
    let r = Request::AddRouteRule {
        site: "portal".into(),
        prefix: "/api".into(),
        target: "api/index.php".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"add_route_rule","site":"portal","prefix":"/api","target":"api/index.php"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_remove_route_rule_byte_shape() {
    let r = Request::RemoveRouteRule {
        site: "portal".into(),
        prefix: "/api".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"remove_route_rule","site":"portal","prefix":"/api"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_list_routes_byte_shape() {
    let r = Request::ListRoutes;
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"list_routes"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_routes_byte_shape() {
    let r = Response::Routes {
        rules: vec![yerd_ipc::RouteRuleEntry {
            site: "portal".into(),
            prefix: "/api".into(),
            target: "api/index.php".into(),
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"routes","rules":[{"site":"portal","prefix":"/api","target":"api/index.php"}]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn request_wordpress_admin_users_byte_shape() {
    let r = Request::WordpressAdminUsers {
        site: "blog".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"wordpress_admin_users","site":"blog"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_install_service_byte_shape() {
    let r = Request::InstallService {
        service: "redis".into(),
        version: "8".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"install_service","service":"redis","version":"8"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_uninstall_service_byte_shape() {
    let r = Request::UninstallService {
        service: "redis".into(),
        version: "8".into(),
        purge: true,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"uninstall_service","service":"redis","version":"8","purge":true}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_start_stop_restart_service_byte_shape() {
    let start = Request::StartService {
        service: "redis".into(),
    };
    assert_eq!(
        serde_json::to_string(&start).unwrap(),
        r#"{"type":"start_service","service":"redis"}"#
    );
    let stop = Request::StopService {
        service: "redis".into(),
    };
    assert_eq!(
        serde_json::to_string(&stop).unwrap(),
        r#"{"type":"stop_service","service":"redis"}"#
    );
    let restart = Request::RestartService {
        service: "redis".into(),
    };
    assert_eq!(
        serde_json::to_string(&restart).unwrap(),
        r#"{"type":"restart_service","service":"redis"}"#
    );
    for r in [start, stop, restart] {
        let s = serde_json::to_string(&r).unwrap();
        assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
    }
}

#[test]
fn request_set_service_port_byte_shape() {
    let r = Request::SetServicePort {
        service: "redis".into(),
        port: 6380,
        secondary: false,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_service_port","service":"redis","port":6380}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

/// `secondary` is additive: emitted last only when `true`.
#[test]
fn request_set_service_port_secondary_byte_shape() {
    let r = Request::SetServicePort {
        service: "clickhouse".into(),
        port: 9001,
        secondary: true,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_service_port","service":"clickhouse","port":9001,"secondary":true}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_service_overrides_byte_shape() {
    let r = Request::SetServiceOverrides {
        service: "mysql".into(),
        overrides: BTreeMap::from([
            ("max_connections".to_string(), "500".to_string()),
            ("sql_mode".to_string(), String::new()),
        ]),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_service_overrides","service":"mysql","overrides":{"max_connections":"500","sql_mode":""}}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_service_overrides_byte_shape() {
    let r = Request::ServiceOverrides {
        service: "mysql".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"service_overrides","service":"mysql"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_service_overrides_byte_shape() {
    let r = Response::ServiceOverrides {
        overrides: BTreeMap::from([("max_connections".to_string(), "500".to_string())]),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"service_overrides","overrides":{"max_connections":"500"}}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_service_overrides_empty_byte_shape() {
    let r = Response::ServiceOverrides {
        overrides: BTreeMap::new(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"service_overrides","overrides":{}}"#);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn request_add_service_byte_shape() {
    let r = Request::AddService {
        type_id: "reverb".into(),
        site: Some("blog".into()),
        port: Some(8081),
        version: None,
        autostart: Some(false),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"add_service","type_id":"reverb","site":"blog","port":8081,"version":null,"autostart":false}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_remove_service_byte_shape() {
    let r = Request::RemoveService {
        service: "reverb:blog".into(),
        purge: true,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"remove_service","service":"reverb:blog","purge":true}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_service_autostart_byte_shape() {
    let r = Request::SetServiceAutostart {
        service: "redis".into(),
        enabled: false,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_service_autostart","service":"redis","enabled":false}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_service_site_byte_shape() {
    let r = Request::SetServiceSite {
        service: "reverb:blog".into(),
        site: "shop".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_service_site","service":"reverb:blog","site":"shop"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_addable_service_types_byte_shape() {
    let r = Request::AddableServiceTypes;
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"addable_service_types"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_addable_services_byte_shape() {
    let r = Response::AddableServices {
        types: vec![AddableServiceType {
            type_id: "reverb".into(),
            display_name: "Reverb".into(),
            multiplicity: "per_site".into(),
            requires_site: true,
            requires_version: false,
            already_installed: false,
            available_versions: vec![],
            default_port: 8080,
            suggested_port: 8081,
            license_notice: None,
            latest_versions: vec![],
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"addable_services","types":[{"type_id":"reverb","display_name":"Reverb","multiplicity":"per_site","requires_site":true,"requires_version":false,"already_installed":false,"available_versions":[],"default_port":8080,"suggested_port":8081}]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_addable_services_license_notice_byte_shape() {
    let r = Response::AddableServices {
        types: vec![AddableServiceType {
            type_id: "mongodb".into(),
            display_name: "MongoDB".into(),
            multiplicity: "single".into(),
            requires_site: false,
            requires_version: true,
            already_installed: false,
            available_versions: vec!["8.0.38".into()],
            default_port: 27017,
            suggested_port: 27017,
            license_notice: Some("SSPL notice".into()),
            latest_versions: vec![],
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"addable_services","types":[{"type_id":"mongodb","display_name":"MongoDB","multiplicity":"single","requires_site":false,"requires_version":true,"already_installed":false,"available_versions":["8.0.38"],"default_port":27017,"suggested_port":27017,"license_notice":"SSPL notice"}]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_addable_services_latest_versions_byte_shape() {
    let r = Response::AddableServices {
        types: vec![AddableServiceType {
            type_id: "postgres".into(),
            display_name: "PostgreSQL".into(),
            multiplicity: "single".into(),
            requires_site: false,
            requires_version: true,
            already_installed: false,
            available_versions: vec!["18.4".into(), "18.7-full".into(), "18.7".into()],
            default_port: 5432,
            suggested_port: 5432,
            license_notice: None,
            latest_versions: vec!["18.7-full".into(), "18.7".into()],
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"addable_services","types":[{"type_id":"postgres","display_name":"PostgreSQL","multiplicity":"single","requires_site":false,"requires_version":true,"already_installed":false,"available_versions":["18.4","18.7-full","18.7"],"default_port":5432,"suggested_port":5432,"latest_versions":["18.7-full","18.7"]}]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn addable_service_type_latest_versions_defaults_to_empty_when_absent() {
    let json = r#"{"type_id":"redis","display_name":"Redis","multiplicity":"single","requires_site":false,"requires_version":true,"already_installed":false,"available_versions":["8.6.3"],"default_port":6379,"suggested_port":6379}"#;
    let decoded: AddableServiceType = serde_json::from_str(json).unwrap();
    assert!(decoded.latest_versions.is_empty());
}

#[test]
fn addable_service_type_license_notice_defaults_to_none_when_absent() {
    let json = r#"{"type_id":"redis","display_name":"Redis","multiplicity":"single","requires_site":false,"requires_version":true,"already_installed":false,"available_versions":[],"default_port":6379,"suggested_port":6379}"#;
    let decoded: AddableServiceType = serde_json::from_str(json).unwrap();
    assert_eq!(decoded.license_notice, None);
}

#[test]
fn response_service_instance_id_byte_shape() {
    let r = Response::ServiceInstanceId {
        id: "reverb:shop".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"service_instance_id","id":"reverb:shop"}"#);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

/// A per-site instance status with the additive fields populated: `type_id`,
/// `site`, and `error` appear after `supports_databases`, in that order.
#[test]
fn response_services_per_site_instance_byte_shape() {
    let r = Response::Services {
        services: vec![ServiceStatus {
            service: "reverb:blog".into(),
            display_name: "Reverb".into(),
            installed_versions: vec![],
            selected_version: None,
            state: ServiceRunState::Failed,
            pid: None,
            listen: None,
            port: 8081,
            enabled: false,
            supports_databases: false,
            type_id: "reverb".into(),
            site: Some("blog".into()),
            error: Some("artisan reverb:start exited with code 1".into()),
            supports_overrides: false,
            update_available: None,
            stale_entry: false,
            secondary_port: None,
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"services","services":[{"service":"reverb:blog","display_name":"Reverb","installed_versions":[],"selected_version":null,"state":"failed","pid":null,"listen":null,"port":8081,"enabled":false,"supports_databases":false,"type_id":"reverb","site":"blog","error":"artisan reverb:start exited with code 1"}]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn request_service_logs_byte_shape() {
    let r = Request::ServiceLogs {
        service: "redis".into(),
        lines: 100,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"service_logs","service":"redis","lines":100}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_create_database_byte_shape() {
    let r = Request::CreateDatabase {
        service: "mysql".into(),
        name: "app".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"create_database","service":"mysql","name":"app"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_change_service_version_byte_shape() {
    let r = Request::ChangeServiceVersion {
        service: "redis".into(),
        version: "9.1.0".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"change_service_version","service":"redis","version":"9.1.0"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_update_service_byte_shape() {
    let r = Request::UpdateService {
        service: "redis".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"update_service","service":"redis"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_list_databases_byte_shape() {
    let r = Request::ListDatabases {
        service: "mysql".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"list_databases","service":"mysql"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_drop_database_byte_shape() {
    let r = Request::DropDatabase {
        service: "mysql".into(),
        name: "app".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"drop_database","service":"mysql","name":"app"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_backup_database_byte_shape() {
    let r = Request::BackupDatabase {
        service: "mysql".into(),
        name: "app".into(),
        path: PathBuf::from("/srv/app.sql"),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"backup_database","service":"mysql","name":"app","path":"/srv/app.sql"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_restore_database_byte_shape() {
    let r = Request::RestoreDatabase {
        service: "mysql".into(),
        name: "app".into(),
        path: PathBuf::from("/srv/app.sql"),
        replace: false,
        skip_snapshot: false,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"restore_database","service":"mysql","name":"app","path":"/srv/app.sql"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_restore_database_replace_byte_shape() {
    let r = Request::RestoreDatabase {
        service: "mysql".into(),
        name: "app".into(),
        path: PathBuf::from("/srv/app.sql"),
        replace: true,
        skip_snapshot: false,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"restore_database","service":"mysql","name":"app","path":"/srv/app.sql","replace":true}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_restore_database_without_replace_decodes_as_false() {
    let decoded: Request = serde_json::from_str(
        r#"{"type":"restore_database","service":"mysql","name":"app","path":"/srv/app.sql"}"#,
    )
    .unwrap();
    assert_eq!(
        decoded,
        Request::RestoreDatabase {
            service: "mysql".into(),
            name: "app".into(),
            path: PathBuf::from("/srv/app.sql"),
            replace: false,
            skip_snapshot: false,
        }
    );
}

#[test]
fn request_restore_database_skip_snapshot_byte_shape() {
    let r = Request::RestoreDatabase {
        service: "mysql".into(),
        name: "app".into(),
        path: PathBuf::from("/srv/app.sql"),
        replace: true,
        skip_snapshot: true,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"restore_database","service":"mysql","name":"app","path":"/srv/app.sql","replace":true,"skip_snapshot":true}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_restore_database_without_skip_snapshot_decodes_as_false() {
    let decoded: Request = serde_json::from_str(
        r#"{"type":"restore_database","service":"mysql","name":"app","path":"/srv/app.sql","replace":true}"#,
    )
    .unwrap();
    assert_eq!(
        decoded,
        Request::RestoreDatabase {
            service: "mysql".into(),
            name: "app".into(),
            path: PathBuf::from("/srv/app.sql"),
            replace: true,
            skip_snapshot: false,
        }
    );
}

#[test]
fn request_create_db_snapshot_byte_shape() {
    let named = Request::CreateDbSnapshot {
        service: "mysql".into(),
        name: "app".into(),
        snapshot_name: Some("before-upgrade".into()),
    };
    let s = serde_json::to_string(&named).unwrap();
    assert_eq!(
        s,
        r#"{"type":"create_db_snapshot","service":"mysql","name":"app","snapshot_name":"before-upgrade"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), named);

    let unnamed = Request::CreateDbSnapshot {
        service: "mysql".into(),
        name: "app".into(),
        snapshot_name: None,
    };
    let s = serde_json::to_string(&unnamed).unwrap();
    assert_eq!(
        s,
        r#"{"type":"create_db_snapshot","service":"mysql","name":"app"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), unnamed);
}

#[test]
fn request_list_db_snapshots_byte_shape() {
    let r = Request::ListDbSnapshots {
        service: "postgres".into(),
        name: "app".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"list_db_snapshots","service":"postgres","name":"app"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_restore_db_snapshot_byte_shape() {
    let r = Request::RestoreDbSnapshot {
        service: "mysql".into(),
        name: "app".into(),
        id: "20261209T143005Z".into(),
        skip_snapshot: false,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"restore_db_snapshot","service":"mysql","name":"app","id":"20261209T143005Z"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_restore_db_snapshot_skip_snapshot_byte_shape() {
    let r = Request::RestoreDbSnapshot {
        service: "mysql".into(),
        name: "app".into(),
        id: "20261209T143005123Z".into(),
        skip_snapshot: true,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"restore_db_snapshot","service":"mysql","name":"app","id":"20261209T143005123Z","skip_snapshot":true}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_restore_db_snapshot_without_skip_snapshot_decodes_as_false() {
    let decoded: Request = serde_json::from_str(
        r#"{"type":"restore_db_snapshot","service":"mysql","name":"app","id":"20261209T143005123Z"}"#,
    )
    .unwrap();
    assert_eq!(
        decoded,
        Request::RestoreDbSnapshot {
            service: "mysql".into(),
            name: "app".into(),
            id: "20261209T143005123Z".into(),
            skip_snapshot: false,
        }
    );
}

#[test]
fn request_delete_db_snapshot_byte_shape() {
    let r = Request::DeleteDbSnapshot {
        service: "mariadb".into(),
        name: "app".into(),
        id: "20261209T143005Z-seed".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"delete_db_snapshot","service":"mariadb","name":"app","id":"20261209T143005Z-seed"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_import_database_byte_shape() {
    let r = Request::ImportDatabase {
        service: "mysql".into(),
        name: "app".into(),
        path: PathBuf::from("/srv/app.sql.gz"),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"import_database","service":"mysql","name":"app","path":"/srv/app.sql.gz"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_db_snapshot_keep_byte_shape() {
    let r = Request::SetDbSnapshotKeep { keep: 5 };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_db_snapshot_keep","keep":5}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_db_snapshots_byte_shape() {
    let r = Response::DbSnapshots {
        snapshots: vec![
            DbSnapshotSummary {
                id: "20261209T143005Z-seed".into(),
                name: Some("seed".into()),
                created_at: 1_796_826_605,
                size_bytes: 2048,
            },
            DbSnapshotSummary {
                id: "20261209T143004Z".into(),
                name: None,
                created_at: 1_796_826_604,
                size_bytes: 1024,
            },
        ],
        keep: 10,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"db_snapshots","snapshots":[{"id":"20261209T143005Z-seed","name":"seed","created_at":1796826605,"size_bytes":2048},{"id":"20261209T143004Z","created_at":1796826604,"size_bytes":1024}],"keep":10}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_databases_byte_shape() {
    let r = Response::Databases {
        databases: vec![
            DatabaseSummary { name: "app".into() },
            DatabaseSummary {
                name: "blog".into(),
            },
        ],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"databases","databases":[{"name":"app"},{"name":"blog"}]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_services_byte_shape() {
    let r = Response::Services {
        services: vec![ServiceStatus {
            service: "redis".into(),
            display_name: "Redis (Valkey)".into(),
            installed_versions: vec!["8".into()],
            selected_version: Some("8".into()),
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
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"services","services":[{"service":"redis","display_name":"Redis (Valkey)","installed_versions":["8"],"selected_version":"8","state":"running","pid":42,"listen":"127.0.0.1:6379","port":6379,"enabled":true,"supports_databases":false}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

/// `supports_overrides` is additive: omitted from the wire when `false` (the
/// shape older clients already parse) and emitted last when `true`.
#[test]
fn response_services_supports_overrides_byte_shape() {
    let r = Response::Services {
        services: vec![ServiceStatus {
            service: "mysql".into(),
            display_name: "MySQL".into(),
            installed_versions: vec!["9.7".into()],
            selected_version: Some("9.7".into()),
            state: ServiceRunState::Running,
            pid: Some(42),
            listen: Some("127.0.0.1:3306".into()),
            port: 3306,
            enabled: true,
            supports_databases: true,
            type_id: "mysql".into(),
            site: None,
            error: None,
            supports_overrides: true,
            update_available: None,
            stale_entry: false,
            secondary_port: None,
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"services","services":[{"service":"mysql","display_name":"MySQL","installed_versions":["9.7"],"selected_version":"9.7","state":"running","pid":42,"listen":"127.0.0.1:3306","port":3306,"enabled":true,"supports_databases":true,"type_id":"mysql","supports_overrides":true}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

/// An older daemon's payload, which has no `supports_overrides` key at all,
/// still decodes and reads as "no overrides".
#[test]
fn service_status_without_supports_overrides_decodes_as_false() {
    let s = r#"{"type":"services","services":[{"service":"redis","display_name":"Redis (Valkey)","installed_versions":["8"],"selected_version":"8","state":"running","pid":42,"listen":"127.0.0.1:6379","port":6379,"enabled":true,"supports_databases":false}]}"#;
    match serde_json::from_str::<Response>(s).unwrap() {
        Response::Services { services } => assert!(!services[0].supports_overrides),
        other => panic!("expected Response::Services, got {other:?}"),
    }
}

/// `stale_entry` is additive: omitted from the wire when `false` and emitted
/// last when `true`.
#[test]
fn response_services_stale_entry_byte_shape() {
    let mut status = ServiceStatus {
        service: "mariadb".into(),
        display_name: "MariaDB".into(),
        installed_versions: vec![],
        selected_version: None,
        state: ServiceRunState::Stopped,
        pid: None,
        listen: None,
        port: 3306,
        enabled: true,
        supports_databases: true,
        type_id: "mariadb".into(),
        site: None,
        error: None,
        supports_overrides: false,
        update_available: None,
        stale_entry: false,
        secondary_port: None,
    };
    let r = Response::Services {
        services: vec![status.clone()],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"services","services":[{"service":"mariadb","display_name":"MariaDB","installed_versions":[],"selected_version":null,"state":"stopped","pid":null,"listen":null,"port":3306,"enabled":true,"supports_databases":true,"type_id":"mariadb"}]}"#
    );
    status.stale_entry = true;
    let r = Response::Services {
        services: vec![status],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"services","services":[{"service":"mariadb","display_name":"MariaDB","installed_versions":[],"selected_version":null,"state":"stopped","pid":null,"listen":null,"port":3306,"enabled":true,"supports_databases":true,"type_id":"mariadb","stale_entry":true}]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

/// `secondary_port` is additive: omitted when `None` and emitted last when
/// set.
#[test]
fn response_services_secondary_port_byte_shape() {
    let status = ServiceStatus {
        service: "clickhouse".into(),
        display_name: "ClickHouse".into(),
        installed_versions: vec![],
        selected_version: None,
        state: ServiceRunState::Stopped,
        pid: None,
        listen: None,
        port: 8123,
        enabled: true,
        supports_databases: true,
        type_id: "clickhouse".into(),
        site: None,
        error: None,
        supports_overrides: true,
        update_available: None,
        stale_entry: false,
        secondary_port: Some(9000),
    };
    let r = Response::Services {
        services: vec![status],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"services","services":[{"service":"clickhouse","display_name":"ClickHouse","installed_versions":[],"selected_version":null,"state":"stopped","pid":null,"listen":null,"port":8123,"enabled":true,"supports_databases":true,"type_id":"clickhouse","supports_overrides":true,"secondary_port":9000}]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

/// An older daemon's payload, which has no `stale_entry` key at all, still
/// decodes and reads as "not stale".
#[test]
fn service_status_without_stale_entry_decodes_as_false() {
    let s = r#"{"type":"services","services":[{"service":"redis","display_name":"Redis (Valkey)","installed_versions":["8"],"selected_version":"8","state":"running","pid":42,"listen":"127.0.0.1:6379","port":6379,"enabled":true,"supports_databases":false}]}"#;
    match serde_json::from_str::<Response>(s).unwrap() {
        Response::Services { services } => assert!(!services[0].stale_entry),
        other => panic!("expected Response::Services, got {other:?}"),
    }
}

#[test]
fn service_status_update_available_skipped_when_none() {
    let mut status = ServiceStatus {
        service: "redis".into(),
        display_name: "Redis (Valkey)".into(),
        installed_versions: vec!["9.1.0".into()],
        selected_version: Some("9.1.0".into()),
        state: ServiceRunState::Stopped,
        pid: None,
        listen: None,
        port: 6379,
        enabled: true,
        supports_databases: false,
        type_id: "redis".into(),
        site: None,
        error: None,
        supports_overrides: true,
        update_available: None,
        stale_entry: false,
        secondary_port: None,
    };
    let s = serde_json::to_string(&status).unwrap();
    assert!(!s.contains("update_available"), "{s}");
    status.update_available = Some("9.1.1".into());
    let s = serde_json::to_string(&status).unwrap();
    assert!(
        s.ends_with(r#","supports_overrides":true,"update_available":"9.1.1"}"#),
        "{s}"
    );
    assert_eq!(serde_json::from_str::<ServiceStatus>(&s).unwrap(), status);
}

#[test]
fn response_services_empty_byte_shape() {
    let r = Response::Services { services: vec![] };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"services","services":[]}"#);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_available_services_byte_shape() {
    let r = Response::AvailableServices {
        services: vec![ServiceAvailability {
            service: "redis".into(),
            available: vec!["7".into(), "8".into()],
            installed: vec!["8".into()],
            latest: vec![],
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"available_services","services":[{"service":"redis","available":["7","8"],"installed":["8"]}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_available_services_latest_byte_shape() {
    let r = Response::AvailableServices {
        services: vec![ServiceAvailability {
            service: "postgres".into(),
            available: vec!["18.4".into(), "18.7-full".into(), "18.7".into()],
            installed: vec!["18.4".into()],
            latest: vec!["18.7-full".into(), "18.7".into()],
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"available_services","services":[{"service":"postgres","available":["18.4","18.7-full","18.7"],"installed":["18.4"],"latest":["18.7-full","18.7"]}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn service_availability_latest_defaults_to_empty_when_absent() {
    let json = r#"{"service":"redis","available":["7","8"],"installed":["8"]}"#;
    let decoded: ServiceAvailability = serde_json::from_str(json).unwrap();
    assert!(decoded.latest.is_empty());
}

#[test]
fn response_wordpress_versions_byte_shape() {
    use yerd_ipc::WordPressVersionInfo;
    let r = Response::WordpressVersions {
        versions: vec![WordPressVersionInfo {
            branch: "6.7".into(),
            latest: "6.7.5".into(),
            min_php: PhpVersion::new(7, 3),
            max_php: PhpVersion::new(8, 4),
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"wordpress_versions","versions":[{"branch":"6.7","latest":"6.7.5","min_php":"7.3","max_php":"8.4"}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_wordpress_versions_empty_byte_shape() {
    let r = Response::WordpressVersions { versions: vec![] };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"wordpress_versions","versions":[]}"#);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_wordpress_login_token_byte_shape() {
    let r = Response::WordpressLoginToken {
        token: "deadbeef".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"wordpress_login_token","token":"deadbeef"}"#);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_wordpress_admin_users_byte_shape() {
    let r = Response::WordpressAdminUsers {
        users: vec![yerd_ipc::WordPressAdminUser {
            login: "admin".into(),
            display_name: "Admin".into(),
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected =
        r#"{"type":"wordpress_admin_users","users":[{"login":"admin","display_name":"Admin"}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_wordpress_admin_users_empty_byte_shape() {
    let r = Response::WordpressAdminUsers { users: vec![] };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"wordpress_admin_users","users":[]}"#);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_service_logs_byte_shape() {
    let r = Response::ServiceLogs {
        lines: vec!["starting".into(), "ready".into()],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"service_logs","lines":["starting","ready"]}"#);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn service_run_state_each_variant_byte_shape() {
    for (st, expected) in [
        (ServiceRunState::Running, r#""running""#),
        (ServiceRunState::Stopped, r#""stopped""#),
        (ServiceRunState::Failed, r#""failed""#),
    ] {
        assert_eq!(serde_json::to_string(&st).unwrap(), expected);
    }
}

// ---------- Dumps ----------

#[test]
fn request_list_dumps_byte_shape() {
    let r = Request::ListDumps { since_id: 0 };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"list_dumps","since_id":0}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_clear_dumps_byte_shape() {
    let s = serde_json::to_string(&Request::ClearDumps).unwrap();
    assert_eq!(s, r#"{"type":"clear_dumps"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::ClearDumps
    );
}

#[test]
fn request_delete_dump_byte_shape() {
    let r = Request::DeleteDump { id: 7 };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"delete_dump","id":7}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_dumps_enabled_byte_shape() {
    let r = Request::SetDumpsEnabled { enabled: true };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_dumps_enabled","enabled":true}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_dumps_port_byte_shape() {
    let r = Request::SetDumpsPort { port: 2304 };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_dumps_port","port":2304}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_dump_feature_byte_shape() {
    let r = Request::SetDumpFeature {
        feature: "queries".into(),
        enabled: false,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_dump_feature","feature":"queries","enabled":false}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_dumps_persist_byte_shape() {
    let r = Request::SetDumpsPersist { persist: true };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_dumps_persist","persist":true}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_dumps_status_byte_shape() {
    let s = serde_json::to_string(&Request::DumpsStatus).unwrap();
    assert_eq!(s, r#"{"type":"dumps_status"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::DumpsStatus
    );
}

#[test]
fn dump_category_each_variant_byte_shape() {
    for (c, expected) in [
        (DumpCategory::Dump, r#""dump""#),
        (DumpCategory::Query, r#""query""#),
        (DumpCategory::Job, r#""job""#),
        (DumpCategory::View, r#""view""#),
        (DumpCategory::Request, r#""request""#),
        (DumpCategory::Log, r#""log""#),
        (DumpCategory::Cache, r#""cache""#),
        (DumpCategory::Http, r#""http""#),
    ] {
        assert_eq!(serde_json::to_string(&c).unwrap(), expected);
    }
}

#[test]
fn dump_counts_byte_shape() {
    let c = DumpCounts::default();
    let s = serde_json::to_string(&c).unwrap();
    assert_eq!(
        s,
        r#"{"dumps":0,"queries":0,"jobs":0,"views":0,"requests":0,"logs":0,"cache":0,"http":0}"#
    );
    assert_eq!(serde_json::from_str::<DumpCounts>(&s).unwrap(), c);
}

#[test]
fn dump_event_byte_shape() {
    let e = DumpEvent {
        id: 1,
        category: DumpCategory::Query,
        ts_ms: 1_718_360_452_123,
        site: "blog.test".into(),
        request_id: "abc".into(),
        payload: serde_json::json!({ "sql": "select 1" }),
    };
    let s = serde_json::to_string(&e).unwrap();
    let expected = r#"{"id":1,"category":"query","ts_ms":1718360452123,"site":"blog.test","request_id":"abc","payload":{"sql":"select 1"}}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<DumpEvent>(&s).unwrap(), e);
}

#[test]
fn dump_ext_status_byte_shape() {
    let x = DumpExtStatus {
        version: PhpVersion::new(8, 3),
        present: true,
        legacy: false,
    };
    let s = serde_json::to_string(&x).unwrap();
    assert_eq!(s, r#"{"version":"8.3","present":true}"#);
    assert_eq!(serde_json::from_str::<DumpExtStatus>(&s).unwrap(), x);
}

#[test]
fn dump_ext_status_legacy_byte_shape() {
    let x = DumpExtStatus {
        version: PhpVersion::new(7, 4),
        present: false,
        legacy: true,
    };
    let s = serde_json::to_string(&x).unwrap();
    assert_eq!(s, r#"{"version":"7.4","present":false,"legacy":true}"#);
    assert_eq!(serde_json::from_str::<DumpExtStatus>(&s).unwrap(), x);
}

#[test]
fn response_dumps_byte_shape() {
    let r = Response::Dumps {
        events: vec![DumpEvent {
            id: 1,
            category: DumpCategory::Dump,
            ts_ms: 1_718_360_452_123,
            site: "blog.test".into(),
            request_id: "abc".into(),
            payload: serde_json::json!({ "value_text": "hi" }),
        }],
        removed_ids: vec![3],
        counts: DumpCounts {
            dumps: 1,
            ..DumpCounts::default()
        },
        latest_id: 1,
        min_live_id: 1,
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"dumps","events":[{"id":1,"category":"dump","ts_ms":1718360452123,"site":"blog.test","request_id":"abc","payload":{"value_text":"hi"}}],"removed_ids":[3],"counts":{"dumps":1,"queries":0,"jobs":0,"views":0,"requests":0,"logs":0,"cache":0,"http":0},"latest_id":1,"min_live_id":1}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

// ---------- Insights ----------

fn assert_request_pin(r: &Request, expected: &str) {
    let s = serde_json::to_string(r).unwrap();
    assert_eq!(s, expected);
    assert_eq!(&serde_json::from_str::<Request>(&s).unwrap(), r);
}

fn assert_response_pin(r: &Response, expected: &str) {
    let s = serde_json::to_string(r).unwrap();
    assert_eq!(s, expected);
    assert_eq!(&serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn request_insights_variants_byte_shape() {
    let cases: Vec<(Request, &str)> = vec![
        (Request::InsightsStatus, r#"{"type":"insights_status"}"#),
        (
            Request::SetInsightsEnabled {
                site: "blog".into(),
                enabled: true,
            },
            r#"{"type":"set_insights_enabled","site":"blog","enabled":true}"#,
        ),
        (
            Request::SetInsightsThresholds {
                thresholds: InsightsThresholds::default(),
            },
            r#"{"type":"set_insights_thresholds","thresholds":{"n_plus_one_min":5,"duplicate_min":2,"slow_query_ms":100,"large_read_rows":1000,"max_queries":50}}"#,
        ),
        (
            Request::InsightsOverview {
                site: "blog".into(),
                range: InsightsRange::OneHour,
            },
            r#"{"type":"insights_overview","site":"blog","range":"1h"}"#,
        ),
        (
            Request::ListInsightsRequests {
                site: "blog".into(),
                range: InsightsRange::FiveMinutes,
                query: None,
                sort: InsightsSort::Recent,
                limit: 100,
            },
            r#"{"type":"list_insights_requests","site":"blog","range":"5m","sort":"recent","limit":100}"#,
        ),
        (
            Request::ListInsightsRequests {
                site: "blog".into(),
                range: InsightsRange::OneDay,
                query: Some("orders".into()),
                sort: InsightsSort::Slowest,
                limit: 10,
            },
            r#"{"type":"list_insights_requests","site":"blog","range":"24h","query":"orders","sort":"slowest","limit":10}"#,
        ),
        (
            Request::GetInsightsRequest {
                site: "blog".into(),
                request_id: "0123456789abcdef0000000000000001".into(),
                ts_ms: 1,
            },
            r#"{"type":"get_insights_request","site":"blog","request_id":"0123456789abcdef0000000000000001","ts_ms":1}"#,
        ),
        (
            Request::DismissInsightsIssue {
                site: "blog".into(),
                key: "00000000000000ff".into(),
                dismissed: true,
            },
            r#"{"type":"dismiss_insights_issue","site":"blog","key":"00000000000000ff","dismissed":true}"#,
        ),
        (
            Request::ClearInsights {
                site: "blog".into(),
            },
            r#"{"type":"clear_insights","site":"blog"}"#,
        ),
    ];
    for (r, expected) in &cases {
        assert_request_pin(r, expected);
    }
}

#[test]
fn insights_enum_values_byte_shape() {
    for (r, s) in [
        (InsightsRange::FiveMinutes, r#""5m""#),
        (InsightsRange::OneHour, r#""1h""#),
        (InsightsRange::OneDay, r#""24h""#),
    ] {
        assert_eq!(serde_json::to_string(&r).unwrap(), s);
        assert_eq!(serde_json::from_str::<InsightsRange>(s).unwrap(), r);
    }
    for (v, s) in [
        (InsightsSort::Recent, r#""recent""#),
        (InsightsSort::Slowest, r#""slowest""#),
    ] {
        assert_eq!(serde_json::to_string(&v).unwrap(), s);
        assert_eq!(serde_json::from_str::<InsightsSort>(s).unwrap(), v);
    }
    for (v, s) in [
        (InsightsRouteKind::Template, r#""template""#),
        (InsightsRouteKind::Script, r#""script""#),
        (InsightsRouteKind::Path, r#""path""#),
    ] {
        assert_eq!(serde_json::to_string(&v).unwrap(), s);
        assert_eq!(serde_json::from_str::<InsightsRouteKind>(s).unwrap(), v);
    }
    for (v, s) in [
        (InsightsIssueKind::NPlusOne, r#""n_plus_one""#),
        (InsightsIssueKind::Duplicate, r#""duplicate""#),
        (InsightsIssueKind::SlowQuery, r#""slow_query""#),
        (InsightsIssueKind::LargeRead, r#""large_read""#),
        (InsightsIssueKind::TooManyQueries, r#""too_many_queries""#),
    ] {
        assert_eq!(serde_json::to_string(&v).unwrap(), s);
        assert_eq!(serde_json::from_str::<InsightsIssueKind>(s).unwrap(), v);
    }
    for (v, s) in [
        (InsightsTimePart::App, r#""app""#),
        (InsightsTimePart::Db, r#""db""#),
        (InsightsTimePart::Http, r#""http""#),
        (InsightsTimePart::Wait, r#""wait""#),
    ] {
        assert_eq!(serde_json::to_string(&v).unwrap(), s);
        assert_eq!(serde_json::from_str::<InsightsTimePart>(s).unwrap(), v);
    }
}

#[test]
fn response_insights_status_byte_shape() {
    let r = Response::InsightsStatus {
        sites: vec!["blog".into()],
        thresholds: InsightsThresholds::default(),
        capture_enabled: true,
        open_issues: 3,
    };
    assert_response_pin(
        &r,
        r#"{"type":"insights_status","sites":["blog"],"thresholds":{"n_plus_one_min":5,"duplicate_min":2,"slow_query_ms":100,"large_read_rows":1000,"max_queries":50},"capture_enabled":true,"open_issues":3}"#,
    );
}

#[test]
fn response_insights_overview_empty_byte_shape() {
    let r = Response::InsightsOverview {
        overview: Box::new(InsightsOverview::empty(InsightsRange::FiveMinutes)),
    };
    assert_response_pin(
        &r,
        r#"{"type":"insights_overview","overview":{"range":"5m","kpis":{"requests":0,"per_minute":0.0,"static_skipped":0,"failed_pct":0.0,"s5xx":0,"s4xx":0,"queries_max":0},"cold":0,"dropped_requests":0,"dropped_frames":0,"ext_seen":false,"ext_available":true,"series":[],"breakdown":[],"routes":[],"queries":[],"issues":[]}}"#,
    );
}

#[test]
fn response_insights_overview_populated_byte_shape() {
    let overview = InsightsOverview {
        range: InsightsRange::OneHour,
        kpis: InsightsKpis {
            p50_ms: Some(12.5),
            p95_ms: Some(80.0),
            p50_delta_ms: Some(-1.5),
            p95_spike_ms: Some(212.0),
            p95_spike_at_ms: Some(60_000),
            requests: 31,
            per_minute: 0.5,
            static_skipped: 412,
            failed_pct: 3.2,
            s5xx: 1,
            s4xx: 2,
            queries_avg: Some(4.5),
            queries_max: 48,
            queries_max_route: Some("GET /orders/{order}".into()),
        },
        cold: 2,
        dropped_requests: 0,
        dropped_frames: 1,
        ext_seen: true,
        ext_available: true,
        series: vec![InsightsPoint {
            t_ms: 60_000,
            count: 3,
            p50_ms: Some(10.0),
            p95_ms: None,
            errors: 0,
        }],
        breakdown: vec![InsightsSlice {
            part: InsightsTimePart::Db,
            share: 0.25,
            mean_ms: 3.0,
        }],
        routes: vec![InsightsRoute {
            method: "GET".into(),
            label: "/orders/{order}".into(),
            kind: InsightsRouteKind::Template,
            name: Some("orders.show".into()),
            action: None,
            requests: 3,
            p50_ms: Some(10.0),
            p95_ms: Some(20.0),
            share: 1.0,
            queries_per_request: Some(48.0),
            issue_kinds: vec![InsightsIssueKind::NPlusOne],
        }],
        queries: vec![InsightsQuery {
            fingerprint: "select * from users where id = ?".into(),
            count: 48,
            total_ms: 24.0,
            mean_ms: 0.5,
            route_label: None,
        }],
        issues: vec![InsightsIssue {
            key: "00000000000000ff".into(),
            kind: InsightsIssueKind::NPlusOne,
            sql: Some("select * from users where id = ?".into()),
            hint: "Eager load".into(),
            file: Some("app/Http/Controllers/OrderController.php".into()),
            line: Some(42),
            route_method: Some("GET".into()),
            route_label: Some("/orders/{order}".into()),
            occurrences: 48,
            affected_requests: 1,
            impact_ms: 24.0,
            max_in_request: 48,
            last_request_id: Some("ab".into()),
            last_request_ts_ms: Some(60_000),
            dismissed: false,
        }],
    };
    let r = Response::InsightsOverview {
        overview: Box::new(overview),
    };
    assert_response_pin(
        &r,
        r#"{"type":"insights_overview","overview":{"range":"1h","kpis":{"p50_ms":12.5,"p95_ms":80.0,"p50_delta_ms":-1.5,"p95_spike_ms":212.0,"p95_spike_at_ms":60000,"requests":31,"per_minute":0.5,"static_skipped":412,"failed_pct":3.2,"s5xx":1,"s4xx":2,"queries_avg":4.5,"queries_max":48,"queries_max_route":"GET /orders/{order}"},"cold":2,"dropped_requests":0,"dropped_frames":1,"ext_seen":true,"ext_available":true,"series":[{"t_ms":60000,"count":3,"p50_ms":10.0,"errors":0}],"breakdown":[{"part":"db","share":0.25,"mean_ms":3.0}],"routes":[{"method":"GET","label":"/orders/{order}","kind":"template","name":"orders.show","requests":3,"p50_ms":10.0,"p95_ms":20.0,"share":1.0,"queries_per_request":48.0,"issue_kinds":["n_plus_one"]}],"queries":[{"fingerprint":"select * from users where id = ?","count":48,"total_ms":24.0,"mean_ms":0.5}],"issues":[{"key":"00000000000000ff","kind":"n_plus_one","sql":"select * from users where id = ?","hint":"Eager load","file":"app/Http/Controllers/OrderController.php","line":42,"route_method":"GET","route_label":"/orders/{order}","occurrences":48,"affected_requests":1,"impact_ms":24.0,"max_in_request":48,"last_request_id":"ab","last_request_ts_ms":60000}]}}"#,
    );
}

fn insights_summary_fixture() -> InsightsRequestSummary {
    InsightsRequestSummary {
        id: "0123456789abcdef0000000000000001".into(),
        ts_ms: 1_700_000_000_000,
        method: "GET".into(),
        path: "/orders/1042".into(),
        route_label: "/orders/{order}".into(),
        route_name: None,
        route_action: Some("OrderController@show".into()),
        status: 200,
        duration_ms: 48.5,
        ext_duration_ms: None,
        bytes: 1024,
        content_type: Some("text/html".into()),
        cold: true,
        aborted: false,
        traced: true,
        queries: 2,
        dumps: 0,
        logs: 1,
        issue_kinds: vec![],
        db_ms: Some(1.5),
        http_ms: None,
        wait_ms: Some(0.0),
        app_ms: Some(47.0),
    }
}

#[test]
fn response_insights_requests_byte_shape() {
    let r = Response::InsightsRequests {
        requests: vec![insights_summary_fixture()],
    };
    assert_response_pin(
        &r,
        r#"{"type":"insights_requests","requests":[{"id":"0123456789abcdef0000000000000001","ts_ms":1700000000000,"method":"GET","path":"/orders/1042","route_label":"/orders/{order}","route_action":"OrderController@show","status":200,"duration_ms":48.5,"bytes":1024,"content_type":"text/html","cold":true,"traced":true,"queries":2,"dumps":0,"logs":1,"db_ms":1.5,"wait_ms":0.0,"app_ms":47.0}]}"#,
    );
}

#[test]
fn response_insights_request_byte_shape() {
    let r = Response::InsightsRequest {
        request: Box::new(InsightsRequestDetail {
            summary: insights_summary_fixture(),
            events: vec![InsightsEvent {
                idx: 0,
                category: DumpCategory::Query,
                t_us: Some(150),
                dur_us: Some(500),
                payload: serde_json::json!({ "sql": "select 1" }),
            }],
            issues: vec![InsightsRequestIssue {
                kind: InsightsIssueKind::Duplicate,
                key: "00000000000000ff".into(),
                event_indices: vec![0, 1],
                count: 2,
                time_ms: 1.0,
                file: None,
                line: None,
                hint: "Cache it".into(),
                dismissed: false,
            }],
            truncated: true,
            lifecycle: None,
        }),
    };
    assert_response_pin(
        &r,
        r#"{"type":"insights_request","request":{"summary":{"id":"0123456789abcdef0000000000000001","ts_ms":1700000000000,"method":"GET","path":"/orders/1042","route_label":"/orders/{order}","route_action":"OrderController@show","status":200,"duration_ms":48.5,"bytes":1024,"content_type":"text/html","cold":true,"traced":true,"queries":2,"dumps":0,"logs":1,"db_ms":1.5,"wait_ms":0.0,"app_ms":47.0},"events":[{"idx":0,"category":"query","t_us":150,"dur_us":500,"payload":{"sql":"select 1"}}],"issues":[{"kind":"duplicate","key":"00000000000000ff","event_indices":[0,1],"count":2,"time_ms":1.0,"hint":"Cache it"}],"truncated":true}}"#,
    );
}

#[test]
fn response_insights_request_lifecycle_and_dismissed_byte_shape() {
    let r = Response::InsightsRequest {
        request: Box::new(InsightsRequestDetail {
            summary: insights_summary_fixture(),
            events: vec![InsightsEvent {
                idx: 0,
                category: DumpCategory::Query,
                t_us: Some(150),
                dur_us: Some(500),
                payload: serde_json::json!({ "sql": "select 1" }),
            }],
            issues: vec![InsightsRequestIssue {
                kind: InsightsIssueKind::Duplicate,
                key: "00000000000000ff".into(),
                event_indices: vec![0, 1],
                count: 2,
                time_ms: 1.0,
                file: None,
                line: None,
                hint: "Cache it".into(),
                dismissed: true,
            }],
            truncated: true,
            lifecycle: Some(InsightsLifecycle {
                booted_us: Some(21843),
                controller_us: None,
                handled_us: Some(41020),
            }),
        }),
    };
    assert_response_pin(
        &r,
        r#"{"type":"insights_request","request":{"summary":{"id":"0123456789abcdef0000000000000001","ts_ms":1700000000000,"method":"GET","path":"/orders/1042","route_label":"/orders/{order}","route_action":"OrderController@show","status":200,"duration_ms":48.5,"bytes":1024,"content_type":"text/html","cold":true,"traced":true,"queries":2,"dumps":0,"logs":1,"db_ms":1.5,"wait_ms":0.0,"app_ms":47.0},"events":[{"idx":0,"category":"query","t_us":150,"dur_us":500,"payload":{"sql":"select 1"}}],"issues":[{"kind":"duplicate","key":"00000000000000ff","event_indices":[0,1],"count":2,"time_ms":1.0,"hint":"Cache it","dismissed":true}],"truncated":true,"lifecycle":{"booted_us":21843,"handled_us":41020}}}"#,
    );
}

// ---------- Mail ----------

#[test]
fn request_list_mails_byte_shape() {
    let s = serde_json::to_string(&Request::ListMails).unwrap();
    assert_eq!(s, r#"{"type":"list_mails"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::ListMails
    );
}

#[test]
fn request_get_mail_byte_shape() {
    let r = Request::GetMail {
        id: "000001".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"get_mail","id":"000001"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_clear_mails_byte_shape() {
    let s = serde_json::to_string(&Request::ClearMails).unwrap();
    assert_eq!(s, r#"{"type":"clear_mails"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::ClearMails
    );
}

#[test]
fn request_delete_mails_byte_shape() {
    let r = Request::DeleteMails {
        ids: vec!["000001".into(), "000002".into()],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"delete_mails","ids":["000001","000002"]}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_mark_mails_read_byte_shape() {
    let r = Request::MarkMailsRead {
        ids: vec!["000001".into()],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"mark_mails_read","ids":["000001"]}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_mail_port_byte_shape() {
    let r = Request::SetMailPort { port: 2525 };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_mail_port","port":2525}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_fallback_ports_byte_shape() {
    let r = Request::SetFallbackPorts {
        http: 8080,
        https: 8443,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_fallback_ports","http":8080,"https":8443}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_dns_port_byte_shape() {
    let r = Request::SetDnsPort { port: 1053 };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_dns_port","port":1053}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_mail_enabled_byte_shape() {
    let r = Request::SetMailEnabled { enabled: true };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_mail_enabled","enabled":true}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_symlink_protection_byte_shape() {
    let r = Request::SetSymlinkProtection { enabled: true };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_symlink_protection","enabled":true}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_network_byte_shapes() {
    use yerd_core::network::OutboundProxyMode;
    for (r, expected) in [
        (
            Request::GetNetworkSettings,
            r#"{"type":"get_network_settings"}"#,
        ),
        (Request::TestNetwork, r#"{"type":"test_network"}"#),
        (
            Request::SetNetworkSettings {
                mode: OutboundProxyMode::Manual,
                http_proxy: Some("http://u:***@proxy:3128".into()),
                https_proxy: Some(String::new()),
                no_proxy: Some(vec![".corp.com".into()]),
            },
            r#"{"type":"set_network_settings","mode":"manual","http_proxy":"http://u:***@proxy:3128","https_proxy":"","no_proxy":[".corp.com"]}"#,
        ),
        (
            Request::SetNetworkSettings {
                mode: OutboundProxyMode::Off,
                http_proxy: None,
                https_proxy: None,
                no_proxy: None,
            },
            r#"{"type":"set_network_settings","mode":"off"}"#,
        ),
    ] {
        let s = serde_json::to_string(&r).unwrap();
        assert_eq!(s, expected);
        assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
    }
}

#[test]
fn response_network_byte_shapes() {
    use yerd_core::network::{OutboundProxyMode, ProxySource};
    let settings = Response::NetworkSettings {
        settings: Box::new(yerd_ipc::NetworkSettings {
            mode: OutboundProxyMode::System,
            http_proxy: None,
            https_proxy: None,
            no_proxy: vec![],
            effective: Some(yerd_ipc::EffectiveProxy {
                mode: OutboundProxyMode::System,
                source: ProxySource::MacosSystemSettings,
                http_proxy: Some("http://proxy:8080".into()),
                https_proxy: None,
                bypass: vec!["localhost".into(), ".test".into()],
            }),
        }),
    };
    let s = serde_json::to_string(&settings).unwrap();
    assert_eq!(
        s,
        r#"{"type":"network_settings","settings":{"mode":"system","no_proxy":[],"effective":{"mode":"system","source":"macos_system_settings","http_proxy":"http://proxy:8080","bypass":["localhost",".test"]}}}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), settings);

    let test = Response::NetworkTest {
        result: Box::new(yerd_ipc::NetworkTestResult {
            ok: true,
            url: "https://files.yerd.app/latest.json".into(),
            status: Some(200),
            error: None,
            via: Some("http://u:***@proxy:3128".into()),
            source: ProxySource::Manual,
        }),
    };
    let s = serde_json::to_string(&test).unwrap();
    assert_eq!(
        s,
        r#"{"type":"network_test","result":{"ok":true,"url":"https://files.yerd.app/latest.json","status":200,"via":"http://u:***@proxy:3128","source":"manual"}}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), test);
}

#[test]
fn request_set_language_byte_shape() {
    let r = Request::SetLanguage {
        language: yerd_core::Language::Fr,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_language","language":"fr"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_site_lan_byte_shape() {
    let r = Request::SetSiteLan {
        site: "shop".into(),
        open: true,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_site_lan","site":"shop","open":true}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_tld_byte_shape_each_stage() {
    for (stage, text) in [
        (yerd_ipc::TldChangeStage::Check, "check"),
        (yerd_ipc::TldChangeStage::Prepare, "prepare"),
        (yerd_ipc::TldChangeStage::Commit, "commit"),
        (yerd_ipc::TldChangeStage::Abort, "abort"),
    ] {
        let r = Request::SetTld {
            tld: "yerd".into(),
            stage,
        };
        let s = serde_json::to_string(&r).unwrap();
        let expected = format!(r#"{{"type":"set_tld","tld":"yerd","stage":"{text}"}}"#);
        assert_eq!(s, expected, "stage = {stage:?}");
        assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
    }
}

#[test]
fn status_resolver_points_to_appears_only_when_set() {
    let mut report = sample_status_report();
    let s = serde_json::to_string(&report).unwrap();
    assert!(!s.contains("resolver_points_to"), "absent when None: {s}");

    report.resolver_points_to = Some("127.0.0.1:53".into());
    let s = serde_json::to_string(&report).unwrap();
    assert!(
        s.contains(r#""resolver_installed":true,"resolver_points_to":"127.0.0.1:53","#),
        "{s}"
    );
    let back: StatusReport = serde_json::from_str(&s).unwrap();
    assert_eq!(back, report);

    let legacy = serde_json::to_string(&sample_status_report()).unwrap();
    let decoded: StatusReport = serde_json::from_str(&legacy).unwrap();
    assert_eq!(decoded.resolver_points_to, None);
}

#[test]
fn request_list_lan_sites_byte_shape() {
    let s = serde_json::to_string(&Request::ListLanSites).unwrap();
    assert_eq!(s, r#"{"type":"list_lan_sites"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::ListLanSites
    );
}

#[test]
fn response_lan_site_byte_shape() {
    let r = Response::LanSite {
        site: yerd_ipc::LanSite {
            site: "shop".into(),
            port: 7400,
            url: Some("http://192.168.1.42:7400".into()),
            listening: true,
            warnings: vec![
                yerd_ipc::LanWarning::LocalEnvUrl {
                    key: "APP_URL".into(),
                },
                yerd_ipc::LanWarning::Vite,
            ],
        },
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"lan_site","site":{"site":"shop","port":7400,"url":"http://192.168.1.42:7400","listening":true,"warnings":[{"kind":"local_env_url","key":"APP_URL"},{"kind":"vite"}]}}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_lan_sites_omits_empty_url_and_warnings() {
    let r = Response::LanSites {
        active: false,
        running: true,
        sites: vec![yerd_ipc::LanSite {
            site: "shop".into(),
            port: 7400,
            url: None,
            listening: false,
            warnings: vec![],
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"lan_sites","active":false,"running":true,"sites":[{"site":"shop","port":7400,"listening":false}]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn site_entry_lan_port_is_omitted_when_none() {
    let mut entry = plain(Site::parked("foo", "/srv/foo", PhpVersion::new(8, 3)).unwrap());
    let s = serde_json::to_string(&entry).unwrap();
    assert!(!s.contains("lan_port"), "{s}");
    entry.lan_port = Some(7400);
    let s = serde_json::to_string(&entry).unwrap();
    assert!(s.ends_with(r#","lan_port":7400}"#), "{s}");
    assert_eq!(
        serde_json::from_str::<yerd_ipc::SiteEntry>(&s).unwrap(),
        entry
    );
}

#[test]
fn status_without_language_decodes_as_none() {
    let mut report = sample_status_report();
    report.language = Some(yerd_core::Language::Es);
    let mut value = serde_json::to_value(&report).unwrap();
    assert_eq!(value["language"], "es");
    value.as_object_mut().unwrap().remove("language");
    let back: StatusReport = serde_json::from_value(value).unwrap();
    assert_eq!(back.language, None);
    assert_eq!(back.lang(), yerd_core::Language::En);
    report.language = None;
    let s = serde_json::to_string(&report).unwrap();
    assert!(!s.contains("language"), "{s}");
}

#[test]
fn request_set_mcp_enabled_byte_shape() {
    let r = Request::SetMcpEnabled { enabled: true };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_mcp_enabled","enabled":true}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_mails_byte_shape() {
    let r = Response::Mails {
        mails: vec![MailSummary {
            id: "000001".into(),
            from: "Example <hello@example.com>".into(),
            to: vec!["test@test.com".into()],
            subject: "Hi".into(),
            date_epoch: 1_700_000_000,
            read: false,
            site: None,
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"mails","mails":[{"id":"000001","from":"Example <hello@example.com>","to":["test@test.com"],"subject":"Hi","date_epoch":1700000000,"read":false}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_mails_with_site_byte_shape() {
    let r = Response::Mails {
        mails: vec![MailSummary {
            id: "000001".into(),
            from: "Example <hello@example.com>".into(),
            to: vec!["test@test.com".into()],
            subject: "Hi".into(),
            date_epoch: 1_700_000_000,
            read: true,
            site: Some("blog".into()),
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"mails","mails":[{"id":"000001","from":"Example <hello@example.com>","to":["test@test.com"],"subject":"Hi","date_epoch":1700000000,"read":true,"site":"blog"}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_mails_legacy_without_read_decodes_default() {
    let legacy = r#"{"type":"mails","mails":[{"id":"000001","from":"Example <hello@example.com>","to":["test@test.com"],"subject":"Hi","date_epoch":1700000000}]}"#;
    match serde_json::from_str::<Response>(legacy).unwrap() {
        Response::Mails { mails } => {
            assert_eq!(mails.len(), 1);
            assert!(!mails[0].read);
        }
        other => panic!("expected Mails, got {other:?}"),
    }
}

#[test]
fn response_dumps_status_byte_shape() {
    let mut features = BTreeMap::new();
    features.insert("dumps".to_string(), true);
    features.insert("queries".to_string(), false);
    features.insert("jobs".to_string(), true);
    features.insert("views".to_string(), true);
    features.insert("requests".to_string(), true);
    features.insert("logs".to_string(), true);
    features.insert("cache".to_string(), true);
    features.insert("http".to_string(), true);
    let r = Response::DumpsStatus {
        enabled: true,
        port: 2304,
        running: true,
        persist: false,
        extensions: vec![DumpExtStatus {
            version: PhpVersion::new(8, 3),
            present: false,
            legacy: false,
        }],
        counts: DumpCounts::default(),
        features,
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"dumps_status","enabled":true,"port":2304,"running":true,"persist":false,"extensions":[{"version":"8.3","present":false}],"counts":{"dumps":0,"queries":0,"jobs":0,"views":0,"requests":0,"logs":0,"cache":0,"http":0},"features":{"cache":true,"dumps":true,"http":true,"jobs":true,"logs":true,"queries":false,"requests":true,"views":true}}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_mail_byte_shape() {
    let r = Response::Mail {
        mail: Box::new(MailDetail {
            id: "000001".into(),
            from: "Example <hello@example.com>".into(),
            to: vec!["test@test.com".into()],
            subject: "Hi".into(),
            date_epoch: 1_700_000_000,
            headers: vec![MailHeader {
                name: "Subject".into(),
                value: "Hi".into(),
            }],
            html_body: Some("<p>Hi</p>".into()),
            text_body: None,
            attachments: vec![],
        }),
    };
    let s = serde_json::to_string(&r).unwrap();
    // `attachments` is omitted from the wire when empty (`skip_serializing_if`).
    let expected = r#"{"type":"mail","mail":{"id":"000001","from":"Example <hello@example.com>","to":["test@test.com"],"subject":"Hi","date_epoch":1700000000,"headers":[{"name":"Subject","value":"Hi"}],"html_body":"<p>Hi</p>","text_body":null}}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_mail_with_attachment_byte_shape() {
    let r = Response::Mail {
        mail: Box::new(MailDetail {
            id: "000002".into(),
            from: "a@b.c".into(),
            to: vec!["d@e.f".into()],
            subject: "Invoice".into(),
            date_epoch: 1_700_000_000,
            headers: vec![],
            html_body: None,
            text_body: Some("See attached.".into()),
            attachments: vec![MailAttachment {
                filename: "invoice.pdf".into(),
                content_type: "application/pdf".into(),
                size: 8,
                data: "ZmFrZS1wZGY=".into(),
            }],
        }),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert!(
        s.contains(r#""attachments":[{"filename":"invoice.pdf","content_type":"application/pdf","size":8,"data":"ZmFrZS1wZGY="}]"#),
        "attachment must appear on the wire: {s}"
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_mail_legacy_without_attachments_decodes_default() {
    // An older daemon that does not emit `attachments` must decode to an empty vec.
    let legacy = r#"{"type":"mail","mail":{"id":"000001","from":"Example <hello@example.com>","to":["test@test.com"],"subject":"Hi","date_epoch":1700000000,"headers":[],"html_body":null,"text_body":null}}"#;
    match serde_json::from_str::<Response>(legacy).unwrap() {
        Response::Mail { mail } => {
            assert!(
                mail.attachments.is_empty(),
                "legacy mail without attachments field must decode as empty"
            );
        }
        other => panic!("expected Mail, got {other:?}"),
    }
}

#[test]
fn status_mail_appears_only_when_some() {
    let mut report = sample_status_report();
    let s = serde_json::to_string(&report).unwrap();
    assert!(!s.contains("mail"), "empty mail must be omitted: {s}");

    report.mail = Some(MailStatus {
        enabled: true,
        port: 2525,
        listening: true,
        count: 3,
        unread: 2,
    });
    let s = serde_json::to_string(&report).unwrap();
    assert!(
        s.contains(r#""mail":{"enabled":true,"port":2525,"listening":true,"count":3,"unread":2}"#),
        "{s}"
    );
    let back: StatusReport = serde_json::from_str(&s).unwrap();
    assert_eq!(back, report);
}

#[test]
fn status_mail_legacy_without_unread_decodes_default() {
    let legacy = r#"{"enabled":true,"port":2525,"listening":true,"count":3}"#;
    let mail: MailStatus = serde_json::from_str(legacy).unwrap();
    assert_eq!(mail.count, 3);
    assert_eq!(mail.unread, 0);
}

#[test]
fn status_dns_unbound_appears_only_when_some() {
    let mut report = sample_status_report();
    let s = serde_json::to_string(&report).unwrap();
    assert!(
        !s.contains("dns_unbound"),
        "empty dns_unbound must be omitted: {s}"
    );

    report.dns_unbound = Some(1053);
    let s = serde_json::to_string(&report).unwrap();
    assert!(s.contains(r#""dns_unbound":1053"#), "{s}");
    let back: StatusReport = serde_json::from_str(&s).unwrap();
    assert_eq!(back, report);
}

#[test]
fn status_shared_sites_appears_only_when_nonzero() {
    let mut report = sample_status_report();
    let s = serde_json::to_string(&report).unwrap();
    assert!(
        !s.contains("shared_sites"),
        "zero shared_sites must be omitted: {s}"
    );

    report.shared_sites = 3;
    let s = serde_json::to_string(&report).unwrap();
    assert!(s.contains(r#""shared_sites":3"#), "{s}");
    let back: StatusReport = serde_json::from_str(&s).unwrap();
    assert_eq!(back, report);
}

// ---------- Tools ----------

#[test]
fn request_list_tools_byte_shape() {
    let r = Request::ListTools;
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"list_tools"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_check_tool_updates_byte_shape() {
    let r = Request::CheckToolUpdates;
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"check_tool_updates"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_install_tool_byte_shape() {
    let r = Request::InstallTool {
        tool: "node".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"install_tool","tool":"node"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_uninstall_tool_byte_shape() {
    let r = Request::UninstallTool { tool: "bun".into() };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"uninstall_tool","tool":"bun"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_tools_byte_shape() {
    let r = Response::Tools {
        tools: vec![ToolStatus {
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
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"tools","tools":[{"id":"node","display_name":"Node.js","installed":true,"version":"v24.17.0","binaries":["node","npm","npx"]}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_tools_external_byte_shape() {
    let r = Response::Tools {
        tools: vec![ToolStatus {
            id: "node".into(),
            display_name: "Node.js".into(),
            installed: false,
            version: None,
            binaries: vec!["node".into(), "npm".into(), "npx".into()],
            external: true,
            external_path: Some("/opt/homebrew/bin/node".into()),
            update_available: None,
            components: Vec::new(),
            external_version: None,
            web_tool: None,
            default_toolchain: None,
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"tools","tools":[{"id":"node","display_name":"Node.js","installed":false,"version":null,"binaries":["node","npm","npx"],"external":true,"external_path":"/opt/homebrew/bin/node"}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_tools_update_available_byte_shape() {
    let r = Response::Tools {
        tools: vec![ToolStatus {
            id: "composer".into(),
            display_name: "Composer".into(),
            installed: true,
            version: Some("2.8.1".into()),
            binaries: vec!["composer".into()],
            external: false,
            external_path: None,
            update_available: Some("2.8.12".into()),
            components: Vec::new(),
            external_version: None,
            web_tool: None,
            default_toolchain: None,
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"tools","tools":[{"id":"composer","display_name":"Composer","installed":true,"version":"2.8.1","binaries":["composer"],"update_available":"2.8.12"}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_tools_components_byte_shape() {
    let r = Response::Tools {
        tools: vec![ToolStatus {
            id: "rustup".into(),
            display_name: "rustup".into(),
            installed: true,
            version: Some("1.29.0".into()),
            binaries: vec!["rustup".into(), "cargo".into(), "rustc".into()],
            external: false,
            external_path: None,
            update_available: None,
            components: vec![
                ToolComponent {
                    name: "cargo".into(),
                    version: Some("1.96.0".into()),
                },
                ToolComponent {
                    name: "rustc".into(),
                    version: None,
                },
            ],
            external_version: None,
            web_tool: None,
            default_toolchain: None,
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"tools","tools":[{"id":"rustup","display_name":"rustup","installed":true,"version":"1.29.0","binaries":["rustup","cargo","rustc"],"components":[{"name":"cargo","version":"1.96.0"},{"name":"rustc","version":null}]}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);

    let legacy = r#"{"type":"tools","tools":[{"id":"node","display_name":"Node.js","installed":true,"version":"v24.17.0","binaries":["node"]}]}"#;
    let Response::Tools { tools } = serde_json::from_str::<Response>(legacy).unwrap() else {
        panic!("expected tools");
    };
    assert!(tools[0].components.is_empty());
}

#[test]
fn response_tools_external_version_byte_shape() {
    let r = Response::Tools {
        tools: vec![ToolStatus {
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
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"tools","tools":[{"id":"go","display_name":"Go","installed":false,"version":null,"binaries":["go","gofmt"],"external":true,"external_path":"/usr/local/go/bin/go","external_version":"1.27.4"}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);

    let legacy = r#"{"type":"tools","tools":[{"id":"node","display_name":"Node.js","installed":false,"version":null,"binaries":["node"],"external":true,"external_path":"/opt/homebrew/bin/node"}]}"#;
    let Response::Tools { tools } = serde_json::from_str::<Response>(legacy).unwrap() else {
        panic!("expected tools");
    };
    assert_eq!(tools[0].external_version, None);
}

#[test]
fn response_tools_default_toolchain_appears_only_when_set() {
    let tool = |default: Option<&str>| ToolStatus {
        id: "rustup".into(),
        display_name: "rustup".into(),
        installed: true,
        version: Some("1.29.0".into()),
        binaries: vec!["rustup".into()],
        external: false,
        external_path: None,
        update_available: None,
        components: Vec::new(),
        external_version: None,
        web_tool: None,
        default_toolchain: default.map(str::to_owned),
    };
    let cases = [
        (
            None,
            r#"{"type":"tools","tools":[{"id":"rustup","display_name":"rustup","installed":true,"version":"1.29.0","binaries":["rustup"]}]}"#,
        ),
        (
            Some("1.85.0-aarch64-apple-darwin"),
            r#"{"type":"tools","tools":[{"id":"rustup","display_name":"rustup","installed":true,"version":"1.29.0","binaries":["rustup"],"default_toolchain":"1.85.0-aarch64-apple-darwin"}]}"#,
        ),
    ];
    for (default, expected) in cases {
        let r = Response::Tools {
            tools: vec![tool(default)],
        };
        let s = serde_json::to_string(&r).unwrap();
        assert_eq!(s, expected);
        assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
    }
}

#[test]
fn response_tools_web_tool_byte_shape() {
    let tool = |conflict: Option<&str>| ToolStatus {
        id: "adminer".into(),
        display_name: "Adminer".into(),
        installed: true,
        version: Some("v6.3.2".into()),
        binaries: Vec::new(),
        external: false,
        external_path: None,
        update_available: None,
        components: Vec::new(),
        external_version: None,
        web_tool: Some(WebToolStatus {
            domain: "adminer.test".into(),
            conflict: conflict.map(str::to_owned),
        }),
        default_toolchain: None,
    };
    let cases = [
        (
            None,
            r#"{"type":"tools","tools":[{"id":"adminer","display_name":"Adminer","installed":true,"version":"v6.3.2","binaries":[],"web_tool":{"domain":"adminer.test","conflict":null}}]}"#,
        ),
        (
            Some("adminer"),
            r#"{"type":"tools","tools":[{"id":"adminer","display_name":"Adminer","installed":true,"version":"v6.3.2","binaries":[],"web_tool":{"domain":"adminer.test","conflict":"adminer"}}]}"#,
        ),
    ];
    for (conflict, expected) in cases {
        let r = Response::Tools {
            tools: vec![tool(conflict)],
        };
        let s = serde_json::to_string(&r).unwrap();
        assert_eq!(s, expected);
        assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
    }

    let legacy = r#"{"type":"tools","tools":[{"id":"composer","display_name":"Composer","installed":true,"version":"2.8.12","binaries":["composer"]}]}"#;
    let Response::Tools { tools } = serde_json::from_str::<Response>(legacy).unwrap() else {
        panic!("expected tools");
    };
    assert_eq!(tools[0].web_tool, None);
}

#[test]
fn request_open_adminer_byte_shape() {
    let cases = [
        (
            Request::OpenAdminer {
                service: "mysql".into(),
                database: Some("app".into()),
            },
            r#"{"type":"open_adminer","service":"mysql","database":"app"}"#,
        ),
        (
            Request::OpenAdminer {
                service: "postgres".into(),
                database: None,
            },
            r#"{"type":"open_adminer","service":"postgres"}"#,
        ),
    ];
    for (r, expected) in cases {
        let s = serde_json::to_string(&r).unwrap();
        assert_eq!(s, expected);
        assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
    }
}

#[test]
fn request_set_web_tool_domain_byte_shape() {
    let r = Request::SetWebToolDomain {
        tool: "adminer".into(),
        domain: "db.test".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_web_tool_domain","tool":"adminer","domain":"db.test"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_adminer_url_byte_shape() {
    let r = Response::AdminerUrl {
        url: "http://adminer.test/?yerd_login_token=abc".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"adminer_url","url":"http://adminer.test/?yerd_login_token=abc"}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

// ---------- CreateSite / job model ----------

#[test]
fn request_create_site_byte_shape() {
    use yerd_ipc::{
        AuthProvider, CreateSiteSpec, Database, Framework, JsRuntime, LaravelOptions, StarterKit,
        Testing,
    };
    let r = Request::CreateSite {
        spec: CreateSiteSpec {
            name: "blog".into(),
            parent_dir: PathBuf::from("/srv"),
            php: PhpVersion::new(8, 4),
            secure: true,
            framework: Framework::Laravel {
                options: LaravelOptions {
                    starter_kit: StarterKit::React,
                    auth: AuthProvider::Laravel,
                    livewire_class_components: false,
                    teams: false,
                    testing: Testing::Pest,
                    database: Database::Sqlite,
                    js: JsRuntime::Npm,
                    git: true,
                    boost: false,
                    node: None,
                },
            },
        },
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"create_site","spec":{"name":"blog","parent_dir":"/srv","php":"8.4","secure":true,"framework":{"framework":"laravel","options":{"starter_kit":"react","auth":"laravel","livewire_class_components":false,"teams":false,"testing":"pest","database":"sqlite","js":"npm","git":true,"boost":false}}}}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn laravel_options_node_appears_only_when_set() {
    use yerd_ipc::{AuthProvider, Database, JsRuntime, LaravelOptions, StarterKit, Testing};
    let mut options = LaravelOptions {
        starter_kit: StarterKit::None,
        auth: AuthProvider::Laravel,
        livewire_class_components: false,
        teams: false,
        testing: Testing::Pest,
        database: Database::Sqlite,
        js: JsRuntime::Npm,
        git: false,
        boost: false,
        node: None,
    };
    let s = serde_json::to_string(&options).unwrap();
    assert!(!s.contains("node"), "{s}");
    options.node = Some("22.12.0".into());
    let s = serde_json::to_string(&options).unwrap();
    assert!(s.ends_with(r#""boost":false,"node":"22.12.0"}"#), "{s}");
    assert_eq!(serde_json::from_str::<LaravelOptions>(&s).unwrap(), options);
}

#[test]
fn js_runtime_byte_shapes() {
    use yerd_ipc::JsRuntime;
    let cases = [
        (JsRuntime::Npm, r#""npm""#),
        (JsRuntime::Bun, r#""bun""#),
        (JsRuntime::Pnpm, r#""pnpm""#),
        (JsRuntime::Skip, r#""skip""#),
    ];
    for (js, expected) in cases {
        assert_eq!(serde_json::to_string(&js).unwrap(), expected);
        assert_eq!(serde_json::from_str::<JsRuntime>(expected).unwrap(), js);
    }
}

#[test]
fn auth_provider_wire_tags() {
    use yerd_ipc::AuthProvider;
    let cases = [
        (AuthProvider::Laravel, r#""laravel""#),
        (AuthProvider::WorkOs, r#""work_os""#),
        (AuthProvider::None, r#""none""#),
    ];
    for (auth, expected) in cases {
        assert_eq!(serde_json::to_string(&auth).unwrap(), expected);
        assert_eq!(
            serde_json::from_str::<AuthProvider>(expected).unwrap(),
            auth
        );
    }
}

#[test]
fn request_create_site_community_kit_byte_shape() {
    use yerd_ipc::StarterKit;
    let s = serde_json::to_string(&StarterKit::Community("acme/kit".into())).unwrap();
    assert_eq!(s, r#"{"community":"acme/kit"}"#);
    assert_eq!(
        serde_json::from_str::<StarterKit>(&s).unwrap(),
        StarterKit::Community("acme/kit".into())
    );
}

#[test]
fn request_create_site_wordpress_byte_shape() {
    use yerd_ipc::{
        CreateSiteSpec, Framework, WordPressDatabase, WordPressDbEngine, WordPressOptions,
    };
    let r = Request::CreateSite {
        spec: CreateSiteSpec {
            name: "blog".into(),
            parent_dir: PathBuf::from("/srv"),
            php: PhpVersion::new(8, 3),
            secure: true,
            framework: Framework::Wordpress {
                options: WordPressOptions {
                    core_version: None,
                    locale: "en_GB".into(),
                    admin_user: "admin".into(),
                    admin_email: "admin@blog.test".into(),
                    admin_password: "hunter2hunter2".into(),
                    site_title: "My Blog".into(),
                    table_prefix: "wp_".into(),
                    database: WordPressDatabase {
                        engine: WordPressDbEngine::Mysql,
                        name: "blog".into(),
                    },
                },
            },
        },
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"create_site","spec":{"name":"blog","parent_dir":"/srv","php":"8.3","secure":true,"framework":{"framework":"wordpress","options":{"core_version":null,"locale":"en_GB","admin_user":"admin","admin_email":"admin@blog.test","admin_password":"hunter2hunter2","site_title":"My Blog","table_prefix":"wp_","database":{"engine":"mysql","name":"blog"}}}}}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_create_site_composer_frameworks_byte_shape() {
    use yerd_ipc::{CreateSiteSpec, Framework};
    for (framework, tag) in [
        (Framework::Codeigniter, "codeigniter"),
        (Framework::Cakephp, "cakephp"),
        (Framework::Slim, "slim"),
    ] {
        let r = Request::CreateSite {
            spec: CreateSiteSpec {
                name: "app".into(),
                parent_dir: PathBuf::from("/srv"),
                php: PhpVersion::new(8, 3),
                secure: false,
                framework,
            },
        };
        let s = serde_json::to_string(&r).unwrap();
        let expected = format!(
            r#"{{"type":"create_site","spec":{{"name":"app","parent_dir":"/srv","php":"8.3","secure":false,"framework":{{"framework":"{tag}"}}}}}}"#
        );
        assert_eq!(s, expected);
        assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
    }
}

#[test]
fn request_create_site_laravel_rust_byte_shape() {
    use yerd_ipc::{CreateSiteSpec, Framework, LaravelRustDatabase, LaravelRustOptions};
    for (database, tag) in [
        (LaravelRustDatabase::Sqlite, "sqlite"),
        (LaravelRustDatabase::Postgres, "postgres"),
        (LaravelRustDatabase::Mysql, "mysql"),
    ] {
        let r = Request::CreateSite {
            spec: CreateSiteSpec {
                name: "blog".into(),
                parent_dir: PathBuf::from("/srv"),
                php: PhpVersion::new(8, 4),
                secure: false,
                framework: Framework::LaravelRust {
                    options: LaravelRustOptions { database },
                },
            },
        };
        let s = serde_json::to_string(&r).unwrap();
        let expected = format!(
            r#"{{"type":"create_site","spec":{{"name":"blog","parent_dir":"/srv","php":"8.4","secure":false,"framework":{{"framework":"laravel_rust","options":{{"database":"{tag}"}}}}}}}}"#
        );
        assert_eq!(s, expected);
        assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
    }
}

#[test]
fn request_create_site_laravel_go_byte_shape() {
    use yerd_ipc::{CreateSiteSpec, Framework, LaravelGoOptions, LaravelRustDatabase};
    for (database, tag) in [
        (LaravelRustDatabase::Sqlite, "sqlite"),
        (LaravelRustDatabase::Postgres, "postgres"),
        (LaravelRustDatabase::Mysql, "mysql"),
    ] {
        let r = Request::CreateSite {
            spec: CreateSiteSpec {
                name: "blog".into(),
                parent_dir: PathBuf::from("/srv"),
                php: PhpVersion::new(8, 4),
                secure: false,
                framework: Framework::LaravelGo {
                    options: LaravelGoOptions { database },
                },
            },
        };
        let s = serde_json::to_string(&r).unwrap();
        let expected = format!(
            r#"{{"type":"create_site","spec":{{"name":"blog","parent_dir":"/srv","php":"8.4","secure":false,"framework":{{"framework":"laravel_go","options":{{"database":"{tag}"}}}}}}}}"#
        );
        assert_eq!(s, expected);
        assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
    }
}

#[test]
fn request_job_status_byte_shape() {
    let r = Request::JobStatus {
        job_id: "j1".into(),
        cursor: 7,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"job_status","job_id":"j1","cursor":7}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_job_cancel_byte_shape() {
    let r = Request::JobCancel {
        job_id: "j1".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"job_cancel","job_id":"j1"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_agent_job_status_byte_shape() {
    let r = Request::AgentJobStatus {
        job_id: "j1".into(),
        cursor: 7,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"agent_job_status","job_id":"j1","cursor":7}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_run_tinker_byte_shape() {
    let r = Request::RunTinker {
        site: "app".into(),
        code: "User::count()".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"run_tinker","site":"app","code":"User::count()"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_job_started_byte_shape() {
    let r = Response::JobStarted {
        job_id: "j1".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"job_started","job_id":"j1"}"#);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_job_progress_byte_shape() {
    use yerd_ipc::JobState;
    let r = Response::JobProgress {
        state: JobState::Running,
        phase: "Scaffolding".into(),
        log: vec!["line one".into()],
        next_cursor: 1,
        error: None,
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"job_progress","state":"running","phase":"Scaffolding","log":["line one"],"next_cursor":1,"error":null}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn request_install_tool_streamed_byte_shape() {
    let r = Request::InstallToolStreamed {
        tool: "laravel".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"install_tool_streamed","tool":"laravel"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

// ---------- Node ----------

fn assert_request(r: &Request, expected: &str) {
    let s = serde_json::to_string(r).unwrap();
    assert_eq!(s, expected);
    assert_eq!(&serde_json::from_str::<Request>(&s).unwrap(), r);
}

fn assert_response(r: &Response, expected: &str) {
    let s = serde_json::to_string(r).unwrap();
    assert_eq!(s, expected);
    assert_eq!(&serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn request_set_node_version_byte_shape() {
    assert_request(
        &Request::SetNodeVersion {
            version: "22.9.0".into(),
            site: Some("blog".into()),
        },
        r#"{"type":"set_node_version","version":"22.9.0","site":"blog"}"#,
    );
    assert_request(
        &Request::SetNodeVersion {
            version: "22.9.0".into(),
            site: None,
        },
        r#"{"type":"set_node_version","version":"22.9.0","site":null}"#,
    );
}

#[test]
fn request_node_unit_variants_byte_shape() {
    assert_request(&Request::ListNode, r#"{"type":"list_node"}"#);
    assert_request(&Request::AvailableNode, r#"{"type":"available_node"}"#);
}

#[test]
fn request_install_node_streamed_byte_shape() {
    assert_request(
        &Request::InstallNodeStreamed {
            version: "22".into(),
            update: false,
        },
        r#"{"type":"install_node_streamed","version":"22"}"#,
    );
    assert_request(
        &Request::InstallNodeStreamed {
            version: "22".into(),
            update: true,
        },
        r#"{"type":"install_node_streamed","version":"22","update":true}"#,
    );
}

#[test]
fn request_node_site_scoped_variants_byte_shape() {
    assert_request(
        &Request::UninstallNode {
            version: "22.9.0".into(),
        },
        r#"{"type":"uninstall_node","version":"22.9.0"}"#,
    );
    assert_request(
        &Request::ClearNodeVersion {
            site: "blog".into(),
        },
        r#"{"type":"clear_node_version","site":"blog"}"#,
    );
    assert_request(
        &Request::NodeSite {
            site: "blog".into(),
        },
        r#"{"type":"node_site","site":"blog"}"#,
    );
}

#[test]
fn request_node_sites_byte_shape() {
    assert_request(&Request::NodeSites, r#"{"type":"node_sites"}"#);
}

#[test]
fn response_node_sites_byte_shape() {
    assert_response(
        &Response::NodeSites {
            sites: vec![
                NodeSiteEntry {
                    site: "blog".into(),
                    preference: None,
                    project_file: Some(Box::new(NodeProjectFile {
                        kind: NodeSource::Nvmrc,
                        selector: "22".into(),
                    })),
                    effective: Some("22.9.0".into()),
                    source: Some(NodeSource::Nvmrc),
                    error: None,
                    missing: None,
                },
                NodeSiteEntry {
                    site: "shop".into(),
                    preference: None,
                    project_file: None,
                    effective: None,
                    source: None,
                    error: Some("Node 18 is not installed".into()),
                    missing: Some("18".into()),
                },
            ],
        },
        r#"{"type":"node_sites","sites":[{"site":"blog","project_file":{"kind":"nvmrc","selector":"22"},"effective":"22.9.0","source":"nvmrc"},{"site":"shop","error":"Node 18 is not installed","missing":"18"}]}"#,
    );
    assert_response(
        &Response::NodeSites { sites: vec![] },
        r#"{"type":"node_sites","sites":[]}"#,
    );
}

#[test]
fn request_release_notes_byte_shape() {
    assert_request(&Request::ReleaseNotes, r#"{"type":"release_notes"}"#);
}

#[test]
fn request_contributors_byte_shape() {
    assert_request(&Request::Contributors, r#"{"type":"contributors"}"#);
}

#[test]
fn response_release_notes_byte_shape() {
    let entry = |version: &str, prerelease: bool| ReleaseNotesEntry {
        version: version.into(),
        tag: format!("v{version}"),
        published_at: "2026-11-18T16:34:09Z".into(),
        prerelease,
        summary: "Support xdebug".into(),
        features: vec![ReleaseNoteItem {
            title: "Support xdebug".into(),
            author: Some("RichardAnderson".into()),
            url: Some("https://github.com/forjedio/yerd/pull/268".into()),
        }],
        fixes: vec![ReleaseNoteItem {
            title: "Bare".into(),
            author: None,
            url: None,
        }],
        others: vec![],
    };
    assert_response(
        &Response::ReleaseNotes {
            current: Some(Box::new(entry("2.1.0-rc.3", true))),
            earlier: vec![entry("2.0.4", false)],
        },
        r#"{"type":"release_notes","current":{"version":"2.1.0-rc.3","tag":"v2.1.0-rc.3","published_at":"2026-11-18T16:34:09Z","prerelease":true,"summary":"Support xdebug","features":[{"title":"Support xdebug","author":"RichardAnderson","url":"https://github.com/forjedio/yerd/pull/268"}],"fixes":[{"title":"Bare"}],"others":[]},"earlier":[{"version":"2.0.4","tag":"v2.0.4","published_at":"2026-11-18T16:34:09Z","prerelease":false,"summary":"Support xdebug","features":[{"title":"Support xdebug","author":"RichardAnderson","url":"https://github.com/forjedio/yerd/pull/268"}],"fixes":[{"title":"Bare"}],"others":[]}]}"#,
    );
    assert_response(
        &Response::ReleaseNotes {
            current: None,
            earlier: vec![],
        },
        r#"{"type":"release_notes","earlier":[]}"#,
    );
}

#[test]
fn response_contributors_byte_shape() {
    assert_response(
        &Response::Contributors {
            contributors: vec![Contributor {
                login: "RichardAnderson".into(),
                avatar_url: "https://avatars.githubusercontent.com/u/1?v=4".into(),
                commits: 240,
            }],
            total: 1,
        },
        r#"{"type":"contributors","contributors":[{"login":"RichardAnderson","avatar_url":"https://avatars.githubusercontent.com/u/1?v=4","commits":240}],"total":1}"#,
    );
    assert_response(
        &Response::Contributors {
            contributors: vec![],
            total: 0,
        },
        r#"{"type":"contributors","contributors":[],"total":0}"#,
    );
}

#[test]
fn response_node_versions_byte_shape() {
    assert_response(
        &Response::NodeVersions {
            installed: vec![
                NodeRelease {
                    version: "22.9.0".into(),
                    lts: true,
                    codename: Some("Jod".into()),
                    default: true,
                    uninstall_blocked: true,
                    clears_preferences: vec![
                        NodePreferenceRef {
                            root: "/srv/blog".into(),
                            site: Some("blog".into()),
                        },
                        NodePreferenceRef {
                            root: "/srv/old".into(),
                            site: None,
                        },
                    ],
                    update: Some("22.12.0".into()),
                },
                NodeRelease {
                    version: "25.0.0".into(),
                    lts: false,
                    codename: None,
                    default: false,
                    uninstall_blocked: false,
                    clears_preferences: vec![],
                    update: None,
                },
            ],
        },
        r#"{"type":"node_versions","installed":[{"version":"22.9.0","lts":true,"codename":"Jod","default":true,"uninstall_blocked":true,"clears_preferences":[{"root":"/srv/blog","site":"blog"},{"root":"/srv/old"}],"update":"22.12.0"},{"version":"25.0.0","lts":false,"default":false,"uninstall_blocked":false}]}"#,
    );
}

#[test]
fn response_available_node_byte_shape() {
    assert_response(
        &Response::AvailableNode {
            majors: vec![
                MajorLine {
                    major: 24,
                    latest: "24.1.0".into(),
                    codename: None,
                    eol: None,
                    installed_latest: None,
                    update_available: false,
                },
                MajorLine {
                    major: 22,
                    latest: "22.12.0".into(),
                    codename: Some("Jod".into()),
                    eol: Some(false),
                    installed_latest: Some("22.9.0".into()),
                    update_available: true,
                },
            ],
        },
        r#"{"type":"available_node","majors":[{"major":24,"latest":"24.1.0","update_available":false},{"major":22,"latest":"22.12.0","codename":"Jod","eol":false,"installed_latest":"22.9.0","update_available":true}]}"#,
    );
}

#[test]
fn response_node_site_byte_shape() {
    assert_response(
        &Response::NodeSite {
            preference: None,
            project_file: None,
            effective: None,
            source: None,
            error: None,
            missing: None,
        },
        r#"{"type":"node_site"}"#,
    );
    assert_response(
        &Response::NodeSite {
            preference: Some("24.1.0".into()),
            project_file: Some(Box::new(NodeProjectFile {
                kind: NodeSource::NodeVersion,
                selector: "22".into(),
            })),
            effective: Some("22.9.0".into()),
            source: Some(NodeSource::NodeVersion),
            error: None,
            missing: None,
        },
        r#"{"type":"node_site","preference":"24.1.0","project_file":{"kind":"node-version","selector":"22"},"effective":"22.9.0","source":"node-version"}"#,
    );
    assert_response(
        &Response::NodeSite {
            preference: None,
            project_file: None,
            effective: None,
            source: None,
            error: Some("no site named 'ghost'".into()),
            missing: None,
        },
        r#"{"type":"node_site","error":"no site named 'ghost'"}"#,
    );
    assert_response(
        &Response::NodeSite {
            preference: None,
            project_file: None,
            effective: None,
            source: None,
            error: Some("Node 18 is not installed".into()),
            missing: Some("18".into()),
        },
        r#"{"type":"node_site","error":"Node 18 is not installed","missing":"18"}"#,
    );
}

// ---------- Self-update (Channel / CheckUpdate / SetUpdateChannel / UpdateStatus) ----------

#[test]
fn channel_each_variant_byte_shape() {
    assert_eq!(
        serde_json::to_string(&Channel::Stable).unwrap(),
        r#""stable""#
    );
    assert_eq!(serde_json::to_string(&Channel::Edge).unwrap(), r#""edge""#);
    assert_eq!(
        serde_json::from_str::<Channel>(r#""stable""#).unwrap(),
        Channel::Stable
    );
    assert_eq!(
        serde_json::from_str::<Channel>(r#""edge""#).unwrap(),
        Channel::Edge
    );
}

#[test]
fn update_source_each_variant_byte_shape() {
    assert_eq!(
        serde_json::to_string(&UpdateSource::Live).unwrap(),
        r#""live""#
    );
    assert_eq!(
        serde_json::to_string(&UpdateSource::Cached).unwrap(),
        r#""cached""#
    );
    assert_eq!(
        serde_json::from_str::<UpdateSource>(r#""cached""#).unwrap(),
        UpdateSource::Cached
    );
    assert_eq!(
        serde_json::to_string(&UpdateSource::Unverified).unwrap(),
        r#""unverified""#
    );
    assert_eq!(
        serde_json::from_str::<UpdateSource>(r#""unverified""#).unwrap(),
        UpdateSource::Unverified
    );
}

#[test]
fn request_check_update_byte_shape() {
    let r = Request::CheckUpdate {
        channel: Some(Channel::Edge),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"check_update","channel":"edge"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);

    let none = Request::CheckUpdate { channel: None };
    let s = serde_json::to_string(&none).unwrap();
    assert_eq!(s, r#"{"type":"check_update","channel":null}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), none);
}

#[test]
fn request_cached_update_status_byte_shape() {
    let r = Request::CachedUpdateStatus;
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"cached_update_status"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_update_channel_byte_shape() {
    let r = Request::SetUpdateChannel {
        channel: Channel::Stable,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_update_channel","channel":"stable"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn staged_artifact_each_variant_byte_shape() {
    assert_eq!(
        serde_json::to_string(&StagedArtifact::AppTarGz).unwrap(),
        r#""app_tar_gz""#
    );
    assert_eq!(
        serde_json::to_string(&StagedArtifact::Deb).unwrap(),
        r#""deb""#
    );
    assert_eq!(
        serde_json::from_str::<StagedArtifact>(r#""deb""#).unwrap(),
        StagedArtifact::Deb
    );
    assert_eq!(
        serde_json::to_string(&StagedArtifact::Pacman).unwrap(),
        r#""pacman""#
    );
    assert_eq!(
        serde_json::from_str::<StagedArtifact>(r#""pacman""#).unwrap(),
        StagedArtifact::Pacman
    );
    assert_eq!(
        serde_json::to_string(&StagedArtifact::Rpm).unwrap(),
        r#""rpm""#
    );
    assert_eq!(
        serde_json::from_str::<StagedArtifact>(r#""rpm""#).unwrap(),
        StagedArtifact::Rpm
    );
    assert_eq!(
        serde_json::to_string(&StagedArtifact::HeadlessTarGz).unwrap(),
        r#""headless_tar_gz""#
    );
    assert_eq!(
        serde_json::from_str::<StagedArtifact>(r#""headless_tar_gz""#).unwrap(),
        StagedArtifact::HeadlessTarGz
    );
}

#[test]
fn request_stage_update_byte_shape() {
    let r = Request::StageUpdate {
        channel: Some(Channel::Stable),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"stage_update","channel":"stable"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_staged_byte_shape() {
    let r = Response::Staged {
        path: "/x/Yerd.app.tar.gz".into(),
        version: "2.0.5".into(),
        kind: StagedArtifact::AppTarGz,
        install_dir: None,
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected =
        r#"{"type":"staged","path":"/x/Yerd.app.tar.gz","version":"2.0.5","kind":"app_tar_gz"}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_staged_carries_the_install_dir_when_known() {
    let r = Response::Staged {
        path: "/x/Yerd_Linux_x86_64_v2-2-0.headless.tar.gz".into(),
        version: "2.2.0".into(),
        kind: StagedArtifact::HeadlessTarGz,
        install_dir: Some("/home/u/.yerd/bin".into()),
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"staged","path":"/x/Yerd_Linux_x86_64_v2-2-0.headless.tar.gz","version":"2.2.0","kind":"headless_tar_gz","install_dir":"/home/u/.yerd/bin"}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_update_status_byte_shape() {
    let r = Response::UpdateStatus {
        current: "2.0.2-rc.3".into(),
        latest_stable: Some("2.0.1".into()),
        latest_edge: Some("2.0.2-rc.3".into()),
        channel: Channel::Stable,
        available: false,
        target: None,
        ahead_of_stable: true,
        source: UpdateSource::Live,
        checked_at_epoch: None,
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"update_status","current":"2.0.2-rc.3","latest_stable":"2.0.1","latest_edge":"2.0.2-rc.3","channel":"stable","available":false,"target":null,"ahead_of_stable":true,"source":"live"}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);

    let with_ts = Response::UpdateStatus {
        current: "2.0.2-rc.3".into(),
        latest_stable: Some("2.0.1".into()),
        latest_edge: Some("2.0.2-rc.3".into()),
        channel: Channel::Stable,
        available: false,
        target: None,
        ahead_of_stable: true,
        source: UpdateSource::Cached,
        checked_at_epoch: Some(1_719_445_200),
    };
    let s = serde_json::to_string(&with_ts).unwrap();
    assert!(
        s.contains(r#""source":"cached","checked_at_epoch":1719445200"#),
        "{s}"
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), with_ts);
}

#[test]
fn request_install_cloudflared_streamed_byte_shape() {
    let s = serde_json::to_string(&Request::InstallCloudflaredStreamed).unwrap();
    assert_eq!(s, r#"{"type":"install_cloudflared_streamed"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::InstallCloudflaredStreamed
    );
}

#[test]
fn request_start_quick_tunnel_byte_shape() {
    let r = Request::StartQuickTunnel {
        site: "app".into(),
        provider: None,
        random_url: false,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"start_quick_tunnel","site":"app"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_stop_tunnel_byte_shape() {
    let r = Request::StopTunnel {
        site: "app".into(),
        provider: None,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"stop_tunnel","site":"app"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_start_and_stop_tunnel_with_provider_byte_shape() {
    use yerd_core::tunnel_provider::TunnelProvider;
    let start = Request::StartQuickTunnel {
        site: "app".into(),
        provider: Some(TunnelProvider::Ngrok),
        random_url: true,
    };
    let json = r#"{"type":"start_quick_tunnel","site":"app","provider":"ngrok","random_url":true}"#;
    assert_eq!(serde_json::to_string(&start).unwrap(), json);
    assert_eq!(serde_json::from_str::<Request>(json).unwrap(), start);

    let stop = Request::StopTunnel {
        site: "app".into(),
        provider: Some(TunnelProvider::Zrok),
    };
    let json = r#"{"type":"stop_tunnel","site":"app","provider":"zrok"}"#;
    assert_eq!(serde_json::to_string(&stop).unwrap(), json);
    assert_eq!(serde_json::from_str::<Request>(json).unwrap(), stop);
}

#[test]
fn tunnel_info_provider_and_static_domain_byte_shape() {
    use yerd_core::tunnel_provider::TunnelProvider;
    let info = TunnelInfo {
        site: "app".into(),
        kind: TunnelKind::Quick,
        state: TunnelRunState::Running,
        url: Some("https://demo.ngrok-free.app".into()),
        hostname: None,
        last_error: None,
        protected: false,
        warnings: Vec::new(),
        provider: TunnelProvider::Ngrok,
        static_domain: true,
    };
    let json = r#"{"site":"app","kind":"quick","state":"running","url":"https://demo.ngrok-free.app","provider":"ngrok","static_domain":true}"#;
    assert_eq!(serde_json::to_string(&info).unwrap(), json);
    assert_eq!(serde_json::from_str::<TunnelInfo>(json).unwrap(), info);

    let old: TunnelInfo =
        serde_json::from_str(r#"{"site":"app","kind":"quick","state":"running"}"#).unwrap();
    assert_eq!(old.provider, TunnelProvider::Cloudflare);
    assert!(!old.static_domain);
}

#[test]
fn request_tunnel_status_byte_shape() {
    let s = serde_json::to_string(&Request::TunnelStatus).unwrap();
    assert_eq!(s, r#"{"type":"tunnel_status"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::TunnelStatus
    );
}

#[test]
fn response_tunnels_byte_shape() {
    let r = Response::Tunnels {
        tunnels: vec![TunnelInfo {
            site: "app".into(),
            kind: TunnelKind::Quick,
            state: TunnelRunState::Running,
            url: Some("https://calm-river-1234.trycloudflare.com".into()),
            hostname: None,
            last_error: None,
            protected: false,
            warnings: Vec::new(),
            provider: yerd_core::tunnel_provider::TunnelProvider::Cloudflare,
            static_domain: false,
        }],
        cloudflared: CloudflaredStatus {
            installed: true,
            version: Some("2026.6.1".into()),
            source: Some(CloudflaredSource::Managed),
            logged_in: false,
            update_available: None,
        },
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"tunnels","tunnels":[{"site":"app","kind":"quick","state":"running","url":"https://calm-river-1234.trycloudflare.com"}],"cloudflared":{"installed":true,"version":"2026.6.1","source":"managed","logged_in":false}}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

/// A named tunnel omits `url` and includes `hostname`; an empty tunnel list and
/// uninstalled `cloudflared` round-trip too.
#[test]
fn response_tunnels_named_and_empty_byte_shape() {
    let named = Response::Tunnels {
        tunnels: vec![TunnelInfo {
            site: "shop".into(),
            kind: TunnelKind::Named,
            state: TunnelRunState::Running,
            url: None,
            hostname: Some("shop.example.com".into()),
            last_error: None,
            protected: false,
            warnings: Vec::new(),
            provider: yerd_core::tunnel_provider::TunnelProvider::Cloudflare,
            static_domain: false,
        }],
        cloudflared: CloudflaredStatus {
            installed: true,
            version: None,
            source: Some(CloudflaredSource::System),
            logged_in: true,
            update_available: None,
        },
    };
    let s = serde_json::to_string(&named).unwrap();
    assert!(s.contains(r#""kind":"named""#), "{s}");
    assert!(s.contains(r#""hostname":"shop.example.com""#), "{s}");
    assert!(!s.contains(r#""url""#), "{s}");
    assert!(s.contains(r#""source":"system""#), "{s}");
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), named);

    let empty = Response::Tunnels {
        tunnels: vec![],
        cloudflared: CloudflaredStatus {
            installed: false,
            version: None,
            source: None,
            logged_in: false,
            update_available: None,
        },
    };
    let s = serde_json::to_string(&empty).unwrap();
    assert_eq!(
        s,
        r#"{"type":"tunnels","tunnels":[],"cloudflared":{"installed":false,"logged_in":false}}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), empty);
}

#[test]
fn response_tunnels_cloudflared_update_byte_shape() {
    let r = Response::Tunnels {
        tunnels: vec![],
        cloudflared: CloudflaredStatus {
            installed: true,
            version: Some("2025.6.1".into()),
            source: Some(CloudflaredSource::Managed),
            logged_in: false,
            update_available: Some("2025.11.1".into()),
        },
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"tunnels","tunnels":[],"cloudflared":{"installed":true,"version":"2025.6.1","source":"managed","logged_in":false,"update_available":"2025.11.1"}}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn tunnel_run_state_each_variant_byte_shape() {
    for (st, expected) in [
        (TunnelRunState::Running, r#""running""#),
        (TunnelRunState::Failed, r#""failed""#),
        (TunnelRunState::Connecting, r#""connecting""#),
        (TunnelRunState::Reconnecting, r#""reconnecting""#),
    ] {
        assert_eq!(serde_json::to_string(&st).unwrap(), expected);
        assert_eq!(
            serde_json::from_str::<TunnelRunState>(expected).unwrap(),
            st
        );
    }
}

/// A tunnel carrying the additive health, protection, and preflight fields
/// emits them after `hostname`; their defaults are omitted (pinned above).
#[test]
fn response_tunnels_with_error_protected_and_warnings_byte_shape() {
    let r = Response::Tunnels {
        tunnels: vec![TunnelInfo {
            site: "app".into(),
            kind: TunnelKind::Quick,
            state: TunnelRunState::Reconnecting,
            url: Some("https://calm-river-1234.trycloudflare.com".into()),
            hostname: None,
            last_error: Some("process exited: exit status: 1".into()),
            protected: true,
            warnings: vec!["Vite dev server is running".into()],
            provider: yerd_core::tunnel_provider::TunnelProvider::Cloudflare,
            static_domain: false,
        }],
        cloudflared: CloudflaredStatus {
            installed: true,
            version: None,
            source: None,
            logged_in: false,
            update_available: None,
        },
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"tunnels","tunnels":[{"site":"app","kind":"quick","state":"reconnecting","url":"https://calm-river-1234.trycloudflare.com","last_error":"process exited: exit status: 1","protected":true,"warnings":["Vite dev server is running"]}],"cloudflared":{"installed":true,"logged_in":false}}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn site_hostname_protected_byte_shape() {
    let protected = SiteHostname {
        site: "app".into(),
        hostname: "app.example.com".into(),
        protected: true,
    };
    let s = serde_json::to_string(&protected).unwrap();
    assert_eq!(
        s,
        r#"{"site":"app","hostname":"app.example.com","protected":true}"#
    );
    assert_eq!(serde_json::from_str::<SiteHostname>(&s).unwrap(), protected);

    let legacy: SiteHostname =
        serde_json::from_str(r#"{"site":"app","hostname":"app.example.com"}"#).unwrap();
    assert!(!legacy.protected);
}

#[test]
fn request_set_tunnel_password_byte_shape() {
    let set = Request::SetTunnelPassword {
        site: "app".into(),
        password: Some("secret".into()),
    };
    let s = serde_json::to_string(&set).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_tunnel_password","site":"app","password":"secret"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), set);

    let clear = Request::SetTunnelPassword {
        site: "app".into(),
        password: None,
    };
    let s = serde_json::to_string(&clear).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_tunnel_password","site":"app","password":null}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), clear);
}

#[test]
fn tunnel_provider_requests_byte_shape() {
    use yerd_core::tunnel_provider::TunnelProvider;
    for (req, expected) in [
        (
            Request::ListTunnelProviders,
            r#"{"type":"list_tunnel_providers"}"#,
        ),
        (
            Request::SetNgrokAuthtoken {
                authtoken: Some("tok".into()),
            },
            r#"{"type":"set_ngrok_authtoken","authtoken":"tok"}"#,
        ),
        (
            Request::SetNgrokAuthtoken { authtoken: None },
            r#"{"type":"set_ngrok_authtoken","authtoken":null}"#,
        ),
        (
            Request::SetNgrokDomain {
                domain: Some("demo.ngrok-free.app".into()),
            },
            r#"{"type":"set_ngrok_domain","domain":"demo.ngrok-free.app"}"#,
        ),
        (
            Request::SetNgrokDomain { domain: None },
            r#"{"type":"set_ngrok_domain","domain":null}"#,
        ),
        (
            Request::EnableZrok { token: "t".into() },
            r#"{"type":"enable_zrok","token":"t"}"#,
        ),
        (Request::DisableZrok, r#"{"type":"disable_zrok"}"#),
        (
            Request::SetDefaultTunnelProvider {
                provider: TunnelProvider::Zrok,
            },
            r#"{"type":"set_default_tunnel_provider","provider":"zrok"}"#,
        ),
    ] {
        let s = serde_json::to_string(&req).unwrap();
        assert_eq!(s, expected);
        assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), req);
    }
}

#[test]
fn response_tunnel_providers_byte_shape() {
    use yerd_core::tunnel_provider::{ProviderReadiness, TunnelProvider};
    let r = Response::TunnelProviders {
        providers: vec![
            TunnelProviderStatus {
                provider: TunnelProvider::Ngrok,
                readiness: ProviderReadiness::Ready,
                version: Some("3.18.4".into()),
                source: Some(CloudflaredSource::System),
                path: Some("/opt/homebrew/bin/ngrok".into()),
                update_available: Some("3.19.0".into()),
                configured: true,
                authtoken_hint: Some("2fXk••••••••Qa".into()),
                domain: Some("demo.ngrok-free.app".into()),
            },
            TunnelProviderStatus {
                provider: TunnelProvider::Zrok,
                readiness: ProviderReadiness::NotInstalled,
                version: None,
                source: None,
                path: None,
                update_available: None,
                configured: false,
                authtoken_hint: None,
                domain: None,
            },
        ],
        default_provider: TunnelProvider::Ngrok,
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"tunnel_providers","providers":[{"provider":"ngrok","readiness":"ready","version":"3.18.4","source":"system","path":"/opt/homebrew/bin/ngrok","update_available":"3.19.0","configured":true,"authtoken_hint":"2fXk••••••••Qa","domain":"demo.ngrok-free.app"},{"provider":"zrok","readiness":"not_installed","configured":false}],"default_provider":"ngrok"}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn tunnel_kind_each_variant_byte_shape() {
    for (k, expected) in [
        (TunnelKind::Quick, r#""quick""#),
        (TunnelKind::Named, r#""named""#),
    ] {
        assert_eq!(serde_json::to_string(&k).unwrap(), expected);
    }
}

#[test]
fn cloudflared_source_each_variant_byte_shape() {
    for (src, expected) in [
        (CloudflaredSource::Managed, r#""managed""#),
        (CloudflaredSource::System, r#""system""#),
    ] {
        assert_eq!(serde_json::to_string(&src).unwrap(), expected);
    }
}

#[test]
fn request_cloudflared_login_byte_shape() {
    let s = serde_json::to_string(&Request::CloudflaredLogin).unwrap();
    assert_eq!(s, r#"{"type":"cloudflared_login"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::CloudflaredLogin
    );
}

#[test]
fn request_create_named_tunnel_byte_shape() {
    let r = Request::CreateNamedTunnel {
        name: "mysite".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"create_named_tunnel","name":"mysite"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_list_named_tunnels_byte_shape() {
    let s = serde_json::to_string(&Request::ListNamedTunnels).unwrap();
    assert_eq!(s, r#"{"type":"list_named_tunnels"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::ListNamedTunnels
    );
}

#[test]
fn request_route_tunnel_dns_byte_shape() {
    let r = Request::RouteTunnelDns {
        tunnel: "mysite".into(),
        hostname: "app.example.com".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"route_tunnel_dns","tunnel":"mysite","hostname":"app.example.com"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_site_tunnel_byte_shape() {
    let set = Request::SetSiteTunnel {
        site: "app".into(),
        hostname: Some("app.example.com".into()),
    };
    let s = serde_json::to_string(&set).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_site_tunnel","site":"app","hostname":"app.example.com"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), set);

    let clear = Request::SetSiteTunnel {
        site: "app".into(),
        hostname: None,
    };
    let s = serde_json::to_string(&clear).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_site_tunnel","site":"app","hostname":null}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), clear);
}

#[test]
fn request_start_named_tunnel_byte_shape() {
    let s = serde_json::to_string(&Request::StartNamedTunnel).unwrap();
    assert_eq!(s, r#"{"type":"start_named_tunnel"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::StartNamedTunnel
    );
}

#[test]
fn request_stop_named_tunnel_byte_shape() {
    let s = serde_json::to_string(&Request::StopNamedTunnel).unwrap();
    assert_eq!(s, r#"{"type":"stop_named_tunnel"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::StopNamedTunnel
    );
}

#[test]
fn request_delete_named_tunnel_byte_shape() {
    let r = Request::DeleteNamedTunnel {
        name: "mysite".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"delete_named_tunnel","name":"mysite"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

/// `zone: None` serializes to nothing (the field is skipped), preserving the
/// byte shape for older clients.
#[test]
fn response_named_tunnels_with_none_zone_skips_field() {
    let r = Response::NamedTunnels {
        tunnels: vec![NamedTunnelMeta {
            name: "mysite".into(),
            uuid: "uuid-123".into(),
        }],
        sites: vec![SiteHostname {
            site: "app".into(),
            hostname: "app.example.com".into(),
            protected: false,
        }],
        zone: None,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"named_tunnels","tunnels":[{"name":"mysite","uuid":"uuid-123"}],"sites":[{"site":"app","hostname":"app.example.com"}]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_named_tunnels_with_zone_byte_shape() {
    let r = Response::NamedTunnels {
        tunnels: vec![],
        sites: vec![],
        zone: Some("example.com".into()),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"named_tunnels","tunnels":[],"sites":[],"zone":"example.com"}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

// ---------- Groups ----------

#[test]
fn request_list_groups_byte_shape() {
    let s = serde_json::to_string(&Request::ListGroups).unwrap();
    assert_eq!(s, r#"{"type":"list_groups"}"#);
    assert_eq!(
        serde_json::from_str::<Request>(&s).unwrap(),
        Request::ListGroups
    );
}

#[test]
fn request_create_group_byte_shape() {
    let r = Request::CreateGroup {
        name: "Blog".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"create_group","name":"Blog"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_delete_group_byte_shape() {
    let r = Request::DeleteGroup {
        name: "Blog".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"delete_group","name":"Blog"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_group_order_byte_shape() {
    let r = Request::SetGroupOrder {
        order: vec!["Blog".into(), "Shop".into()],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"set_group_order","order":["Blog","Shop"]}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_set_site_group_byte_shape() {
    let some = Request::SetSiteGroup {
        site: "app".into(),
        group: Some("Blog".into()),
    };
    let s = serde_json::to_string(&some).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_site_group","site":"app","group":"Blog"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), some);

    let none = Request::SetSiteGroup {
        site: "app".into(),
        group: None,
    };
    let s = serde_json::to_string(&none).unwrap();
    assert_eq!(s, r#"{"type":"set_site_group","site":"app","group":null}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), none);
}

#[test]
fn request_set_site_favourite_byte_shape() {
    let r = Request::SetSiteFavourite {
        site: "blog".into(),
        favourite: true,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_site_favourite","site":"blog","favourite":true}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_rename_group_byte_shape() {
    let r = Request::RenameGroup {
        from: "Blog".into(),
        to: "Journal".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"rename_group","from":"Blog","to":"Journal"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_groups_byte_shape() {
    let r = Response::Groups {
        order: vec!["Blog".into(), "Shop".into()],
        members: BTreeMap::from([("app".to_string(), "Blog".to_string())]),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"groups","order":["Blog","Shop"],"members":{"app":"Blog"}}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_groups_empty_byte_shape() {
    let r = Response::Groups {
        order: vec![],
        members: BTreeMap::new(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"groups","order":[],"members":{}}"#);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

/// An uncustomised proxy carries no domain fields, so the wire bytes stay
/// identical to what daemons emitted before those fields existed.
#[test]
fn response_proxies_byte_shape() {
    let r = Response::Proxies {
        proxies: vec![ProxyEntry {
            name: "reverb".into(),
            target: "http://127.0.0.1:8080".into(),
            secure: false,
            primary_domain: None,
            domains: vec![],
        }],
        rules: vec![ProxyRuleEntry {
            site: "app".into(),
            prefix: "/app".into(),
            target: "http://127.0.0.1:9000".into(),
            managed_by: None,
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"proxies","proxies":[{"name":"reverb","target":"http://127.0.0.1:8080","secure":false}],"rules":[{"site":"app","prefix":"/app","target":"http://127.0.0.1:9000"}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

/// A service-managed rule appends `managed_by` after the pre-existing fields.
#[test]
fn response_proxies_managed_rule_byte_shape() {
    let r = Response::Proxies {
        proxies: vec![],
        rules: vec![ProxyRuleEntry {
            site: "app".into(),
            prefix: "/app".into(),
            target: "http://127.0.0.1:8080".into(),
            managed_by: Some("Reverb".into()),
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"proxies","proxies":[],"rules":[{"site":"app","prefix":"/app","target":"http://127.0.0.1:8080","managed_by":"Reverb"}]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

/// A customized proxy appends its primary and full FQDN set after the
/// pre-existing fields, leaving their order untouched.
#[test]
fn response_proxies_customized_domains_byte_shape() {
    let r = Response::Proxies {
        proxies: vec![ProxyEntry {
            name: "reverb".into(),
            target: "http://127.0.0.1:8080".into(),
            secure: false,
            primary_domain: Some("corp.test".into()),
            domains: vec!["corp.test".into(), "*.reverb.test".into()],
        }],
        rules: vec![],
    };
    let s = serde_json::to_string(&r).unwrap();
    let expected = r#"{"type":"proxies","proxies":[{"name":"reverb","target":"http://127.0.0.1:8080","secure":false,"primary_domain":"corp.test","domains":["corp.test","*.reverb.test"]}],"rules":[]}"#;
    assert_eq!(s, expected);
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn request_set_response_header_byte_shape() {
    let r = Request::SetResponseHeader {
        site: "api".into(),
        name: "Access-Control-Allow-Origin".into(),
        value: "https://app.test".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_response_header","site":"api","name":"Access-Control-Allow-Origin","value":"https://app.test"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_remove_response_header_byte_shape() {
    let r = Request::RemoveResponseHeader {
        site: "api".into(),
        name: "Access-Control-Allow-Origin".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"remove_response_header","site":"api","name":"Access-Control-Allow-Origin"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_list_response_headers_byte_shape() {
    let r = Request::ListResponseHeaders;
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"list_response_headers"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_response_headers_byte_shape() {
    let r = Response::ResponseHeaders {
        headers: vec![yerd_ipc::ResponseHeaderEntry {
            site: "api".into(),
            name: "Access-Control-Allow-Origin".into(),
            value: "https://app.test".into(),
        }],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"response_headers","headers":[{"site":"api","name":"Access-Control-Allow-Origin","value":"https://app.test"}]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn request_set_xdebug_byte_shape() {
    use yerd_core::{XdebugMode, XdebugStart};
    let full = Request::SetXdebug {
        version: Some(PhpVersion::new(8, 4)),
        enabled: Some(true),
        modes: Some(vec![XdebugMode::Debug, XdebugMode::Profile]),
        start: Some(XdebugStart::Trigger),
    };
    let s = serde_json::to_string(&full).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_xdebug","version":"8.4","enabled":true,"modes":["debug","profile"],"start":"trigger"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), full);

    let off = Request::SetXdebug {
        version: None,
        enabled: Some(false),
        modes: None,
        start: None,
    };
    let s = serde_json::to_string(&off).unwrap();
    assert_eq!(s, r#"{"type":"set_xdebug","enabled":false}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), off);

    let keep = Request::SetXdebug {
        version: Some(PhpVersion::new(8, 4)),
        enabled: None,
        modes: None,
        start: Some(XdebugStart::Always),
    };
    let s = serde_json::to_string(&keep).unwrap();
    assert_eq!(
        s,
        r#"{"type":"set_xdebug","version":"8.4","start":"always"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), keep);
    assert_eq!(
        serde_json::from_str::<Request>(
            r#"{"type":"set_xdebug","version":"8.4","enabled":null,"start":"always"}"#
        )
        .unwrap(),
        keep
    );
}

#[test]
fn response_php_versions_xdebug_byte_shape() {
    use yerd_core::{XdebugMode, XdebugSettings, XdebugStart};
    let r = Response::PhpVersions {
        installed: vec![PhpVersion::new(8, 4), PhpVersion::new(8, 5)],
        default: PhpVersion::new(8, 4),
        updates: Box::default(),
        settings: BTreeMap::new(),
        version_settings: Box::new(BTreeMap::new()),
        directives: Box::new(BTreeMap::new()),
        pool: Box::new(BTreeMap::new()),
        ffi_versions: Box::new(vec![]),
        libvips_found: None,
        xdebug: Box::new(BTreeMap::from([(
            PhpVersion::new(8, 4),
            XdebugSettings {
                enabled: true,
                modes: vec![XdebugMode::Debug, XdebugMode::Trace],
                start: XdebugStart::Trigger,
            },
        )])),
        xdebug_versions: Box::new(vec![PhpVersion::new(8, 4), PhpVersion::new(8, 5)]),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"php_versions","installed":["8.4","8.5"],"default":"8.4","xdebug":{"8.4":{"enabled":true,"modes":["debug","trace"],"start":"trigger"}},"xdebug_versions":["8.4","8.5"]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn request_update_proxy_byte_shape() {
    let r = Request::UpdateProxy {
        name: "grafana".into(),
        url: "http://localhost:3001".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"update_proxy","name":"grafana","url":"http://localhost:3001"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_update_proxy_rule_byte_shape() {
    let r = Request::UpdateProxyRule {
        site: "codestash".into(),
        prefix: "/live".into(),
        url: "http://127.0.0.1:8082".into(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"update_proxy_rule","site":"codestash","prefix":"/live","url":"http://127.0.0.1:8082"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

// ---------- Project file (.yerd.toml) ----------

#[test]
fn request_project_config_draft_byte_shape() {
    let r = Request::ProjectConfigDraft {
        path: PathBuf::from("/p/acme"),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"project_config_draft","path":"/p/acme"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_apply_project_config_without_contents_byte_shape() {
    let r = Request::ApplyProjectConfig {
        path: PathBuf::from("/p/acme"),
        contents: None,
        trust_processes: None,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"apply_project_config","path":"/p/acme"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_apply_project_config_with_contents_byte_shape() {
    let r = Request::ApplyProjectConfig {
        path: PathBuf::from("/p/acme"),
        contents: Some("php = \"8.4\"\n".into()),
        trust_processes: None,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"apply_project_config","path":"/p/acme","contents":"php = \"8.4\"\n"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_export_project_config_byte_shape() {
    let r = Request::ExportProjectConfig {
        site: "acme".into(),
        dir: None,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"export_project_config","site":"acme"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_export_project_config_with_dir_byte_shape() {
    let r = Request::ExportProjectConfig {
        site: "acme".into(),
        dir: Some(PathBuf::from("/p/acme")),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"export_project_config","site":"acme","dir":"/p/acme"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_project_config_byte_shape() {
    let r = Response::ProjectConfig {
        file: PathBuf::from("/p/acme/.yerd.toml"),
        exists: true,
        site: Some("acme".into()),
        name: Some("acme".into()),
        contents: "name = \"acme\"\n".into(),
        project_processes: Box::default(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"project_config","file":"/p/acme/.yerd.toml","exists":true,"site":"acme","name":"acme","contents":"name = \"acme\"\n"}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_project_config_draft_without_site_byte_shape() {
    let r = Response::ProjectConfig {
        file: PathBuf::from("/p/new/.yerd.toml"),
        exists: false,
        site: None,
        name: None,
        contents: String::new(),
        project_processes: Box::default(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"project_config","file":"/p/new/.yerd.toml","exists":false,"site":null,"name":null,"contents":""}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

fn assert_request_shape(r: &Request, want: &str) {
    let s = serde_json::to_string(r).unwrap();
    assert_eq!(s, want);
    assert_eq!(&serde_json::from_str::<Request>(&s).unwrap(), r);
}

fn assert_response_shape(r: &Response, want: &str) {
    let s = serde_json::to_string(r).unwrap();
    assert_eq!(s, want);
    assert_eq!(&serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn s3_request_byte_shapes() {
    let cases = [
        (Request::ListBuckets, r#"{"type":"list_buckets"}"#),
        (
            Request::CreateBucket {
                name: "assets".into(),
            },
            r#"{"type":"create_bucket","name":"assets"}"#,
        ),
        (
            Request::DropBucket {
                name: "assets".into(),
            },
            r#"{"type":"drop_bucket","name":"assets"}"#,
        ),
        (
            Request::BucketStats {
                name: "assets".into(),
            },
            r#"{"type":"bucket_stats","name":"assets"}"#,
        ),
        (
            Request::S3Credentials { show_secret: false },
            r#"{"type":"s3_credentials","show_secret":false}"#,
        ),
        (
            Request::S3Credentials { show_secret: true },
            r#"{"type":"s3_credentials","show_secret":true}"#,
        ),
    ];
    for (r, want) in &cases {
        assert_request_shape(r, want);
    }
}

#[test]
fn s3_response_byte_shapes() {
    let cases = [
        (
            Response::Buckets {
                buckets: vec![
                    BucketSummary {
                        name: "assets".into(),
                    },
                    BucketSummary {
                        name: "media".into(),
                    },
                ],
            },
            r#"{"type":"buckets","buckets":[{"name":"assets"},{"name":"media"}]}"#,
        ),
        (
            Response::Buckets { buckets: vec![] },
            r#"{"type":"buckets","buckets":[]}"#,
        ),
        (
            Response::BucketStats {
                objects: 1001,
                bytes: 5005,
            },
            r#"{"type":"bucket_stats","objects":1001,"bytes":5005}"#,
        ),
        (
            Response::BucketDropped { objects_removed: 3 },
            r#"{"type":"bucket_dropped","objects_removed":3}"#,
        ),
        (
            Response::S3Credentials {
                endpoint: "http://127.0.0.1:7070".into(),
                access_key: "yerd_x".into(),
                secret_key: None,
            },
            r#"{"type":"s3_credentials","endpoint":"http://127.0.0.1:7070","access_key":"yerd_x"}"#,
        ),
        (
            Response::S3Credentials {
                endpoint: "http://127.0.0.1:7070".into(),
                access_key: "yerd_x".into(),
                secret_key: Some("s3cr3t".into()),
            },
            r#"{"type":"s3_credentials","endpoint":"http://127.0.0.1:7070","access_key":"yerd_x","secret_key":"s3cr3t"}"#,
        ),
    ];
    for (r, want) in &cases {
        assert_response_shape(r, want);
    }
}

#[test]
fn request_apply_project_config_with_trust_byte_shape() {
    let r = Request::ApplyProjectConfig {
        path: PathBuf::from("/p/acme"),
        contents: None,
        trust_processes: Some("sha256:abc".into()),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"apply_project_config","path":"/p/acme","trust_processes":"sha256:abc"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_project_config_with_processes_byte_shape() {
    let r = Response::ProjectConfig {
        file: PathBuf::from("/p/acme/.yerd.toml"),
        exists: true,
        site: Some("acme".into()),
        name: None,
        contents: String::new(),
        project_processes: Box::new(yerd_ipc::ProjectProcesses {
            processes: vec![yerd_ipc::SiteProcessSpec {
                name: "vite".into(),
                command: "npm run dev".into(),
                cwd: None,
                kind: yerd_ipc::types::ProcessKind::Daemon,
                mode: yerd_ipc::types::ProcessMode::OnRequest,
                readiness: Some(yerd_ipc::types::Readiness::Tcp(5173)),
                stop_signal: yerd_ipc::types::StopSignal::Term,
                stop_grace_secs: None,
            }],
            processes_digest: Some("sha256:abc".into()),
            processes_trusted: true,
        }),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"project_config","file":"/p/acme/.yerd.toml","exists":true,"site":"acme","name":null,"contents":"","processes":[{"name":"vite","command":"npm run dev","kind":"daemon","mode":"on_request","readiness":{"tcp":5173},"stop_signal":"term"}],"processes_digest":"sha256:abc","processes_trusted":true}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

// ---------- Site processes ----------

fn vite_spec() -> yerd_ipc::SiteProcessSpec {
    yerd_ipc::SiteProcessSpec {
        name: "vite".into(),
        command: "npm run dev".into(),
        cwd: None,
        kind: yerd_ipc::types::ProcessKind::Daemon,
        mode: yerd_ipc::types::ProcessMode::OnRequest,
        readiness: None,
        stop_signal: yerd_ipc::types::StopSignal::Term,
        stop_grace_secs: None,
    }
}

#[test]
fn request_list_site_processes_byte_shape() {
    assert_request_shape(
        &Request::ListSiteProcesses,
        r#"{"type":"list_site_processes"}"#,
    );
}

#[test]
fn request_start_stop_site_processes_byte_shape() {
    assert_request_shape(
        &Request::StartSiteProcesses {
            site: "app".into(),
            name: None,
        },
        r#"{"type":"start_site_processes","site":"app"}"#,
    );
    assert_request_shape(
        &Request::StartSiteProcesses {
            site: "app".into(),
            name: Some("vite".into()),
        },
        r#"{"type":"start_site_processes","site":"app","name":"vite"}"#,
    );
    assert_request_shape(
        &Request::StopSiteProcesses {
            site: "app".into(),
            name: None,
        },
        r#"{"type":"stop_site_processes","site":"app"}"#,
    );
    assert_request_shape(
        &Request::StopSiteProcesses {
            site: "app".into(),
            name: Some("vite".into()),
        },
        r#"{"type":"stop_site_processes","site":"app","name":"vite"}"#,
    );
}

#[test]
fn request_restart_site_process_byte_shape() {
    assert_request_shape(
        &Request::RestartSiteProcess {
            site: "app".into(),
            name: "horizon".into(),
        },
        r#"{"type":"restart_site_process","site":"app","name":"horizon"}"#,
    );
}

#[test]
fn request_agent_site_process_byte_shapes() {
    assert_request_shape(
        &Request::AgentStartSiteProcesses {
            site: "app".into(),
            name: None,
        },
        r#"{"type":"agent_start_site_processes","site":"app"}"#,
    );
    assert_request_shape(
        &Request::AgentStartSiteProcesses {
            site: "app".into(),
            name: Some("vite".into()),
        },
        r#"{"type":"agent_start_site_processes","site":"app","name":"vite"}"#,
    );
    assert_request_shape(
        &Request::AgentRestartSiteProcess {
            site: "app".into(),
            name: "horizon".into(),
        },
        r#"{"type":"agent_restart_site_process","site":"app","name":"horizon"}"#,
    );
}

#[test]
fn request_site_process_logs_byte_shape() {
    assert_request_shape(
        &Request::SiteProcessLogs {
            site: "app".into(),
            name: "vite".into(),
            lines: 100,
        },
        r#"{"type":"site_process_logs","site":"app","name":"vite","lines":100}"#,
    );
}

#[test]
fn request_add_site_process_byte_shape() {
    assert_request_shape(
        &Request::AddSiteProcess {
            site: "app".into(),
            process: vite_spec(),
        },
        r#"{"type":"add_site_process","site":"app","process":{"name":"vite","command":"npm run dev","kind":"daemon","mode":"on_request","stop_signal":"term"}}"#,
    );
    let full = yerd_ipc::SiteProcessSpec {
        cwd: Some("frontend".into()),
        readiness: Some(yerd_ipc::types::Readiness::Tcp(5173)),
        stop_signal: yerd_ipc::types::StopSignal::Int,
        stop_grace_secs: Some(5),
        mode: yerd_ipc::types::ProcessMode::Always,
        ..vite_spec()
    };
    assert_request_shape(
        &Request::AddSiteProcess {
            site: "app".into(),
            process: full,
        },
        r#"{"type":"add_site_process","site":"app","process":{"name":"vite","command":"npm run dev","cwd":"frontend","kind":"daemon","mode":"always","readiness":{"tcp":5173},"stop_signal":"int","stop_grace_secs":5}}"#,
    );
}

#[test]
fn request_update_remove_site_process_byte_shape() {
    assert_request_shape(
        &Request::UpdateSiteProcess {
            site: "app".into(),
            name: "web".into(),
            process: yerd_ipc::SiteProcessSpec {
                kind: yerd_ipc::types::ProcessKind::Run,
                mode: yerd_ipc::types::ProcessMode::Manual,
                stop_signal: yerd_ipc::types::StopSignal::Quit,
                ..vite_spec()
            },
        },
        r#"{"type":"update_site_process","site":"app","name":"web","process":{"name":"vite","command":"npm run dev","kind":"run","mode":"manual","stop_signal":"quit"}}"#,
    );
    assert_request_shape(
        &Request::RemoveSiteProcess {
            site: "app".into(),
            name: "vite".into(),
        },
        r#"{"type":"remove_site_process","site":"app","name":"vite"}"#,
    );
}

#[test]
fn request_set_site_process_settings_byte_shape() {
    assert_request_shape(
        &Request::SetSiteProcessSettings {
            site: "app".into(),
            idle_timeout_minutes: None,
            wake_on_shared: None,
            reset_idle_timeout: false,
            reset_wake_on_shared: false,
        },
        r#"{"type":"set_site_process_settings","site":"app"}"#,
    );
    assert_request_shape(
        &Request::SetSiteProcessSettings {
            site: "app".into(),
            idle_timeout_minutes: Some(5),
            wake_on_shared: Some(false),
            reset_idle_timeout: true,
            reset_wake_on_shared: true,
        },
        r#"{"type":"set_site_process_settings","site":"app","idle_timeout_minutes":5,"wake_on_shared":false,"reset_idle_timeout":true,"reset_wake_on_shared":true}"#,
    );
}

#[test]
fn request_site_process_defaults_byte_shape() {
    assert_request_shape(
        &Request::GetSiteProcessDefaults,
        r#"{"type":"get_site_process_defaults"}"#,
    );
    assert_request_shape(
        &Request::SetSiteProcessDefaults {
            idle_minutes: None,
            hold_secs: None,
            failure_cooldown_secs: None,
            run_timeout_secs: None,
            alive_secs: None,
            stop_grace_secs: None,
            wake_on_shared: None,
            log_max_mb: None,
            reset: vec![],
        },
        r#"{"type":"set_site_process_defaults"}"#,
    );
    assert_request_shape(
        &Request::SetSiteProcessDefaults {
            idle_minutes: Some(20),
            hold_secs: Some(45),
            failure_cooldown_secs: Some(5),
            run_timeout_secs: Some(900),
            alive_secs: Some(2),
            stop_grace_secs: Some(15),
            wake_on_shared: Some(false),
            log_max_mb: Some(50),
            reset: vec![
                yerd_ipc::SiteProcessDefaultField::IdleMinutes,
                yerd_ipc::SiteProcessDefaultField::WakeOnShared,
            ],
        },
        r#"{"type":"set_site_process_defaults","idle_minutes":20,"hold_secs":45,"failure_cooldown_secs":5,"run_timeout_secs":900,"alive_secs":2,"stop_grace_secs":15,"wake_on_shared":false,"log_max_mb":50,"reset":["idle_minutes","wake_on_shared"]}"#,
    );
}

#[test]
fn response_site_processes_byte_shape() {
    assert_response_shape(
        &Response::SiteProcesses { sites: vec![] },
        r#"{"type":"site_processes","sites":[]}"#,
    );
    assert_response_shape(
        &Response::SiteProcesses {
            sites: vec![yerd_ipc::SiteProcessesEntry {
                site: "app".into(),
                idle_timeout_minutes: 15,
                idle_timeout_override: None,
                wake_on_shared: true,
                wake_on_shared_override: None,
                phase: yerd_ipc::SiteProcessPhase::Cold,
                last_error: None,
                processes: vec![yerd_ipc::SiteProcessStatus {
                    spec: vite_spec(),
                    state: yerd_ipc::ProcessRunState::Stopped,
                    pid: None,
                    exit_code: None,
                    restarts: 0,
                    last_error: None,
                    stop_grace_secs: 10,
                }],
            }],
        },
        r#"{"type":"site_processes","sites":[{"site":"app","idle_timeout_minutes":15,"wake_on_shared":true,"phase":"cold","processes":[{"spec":{"name":"vite","command":"npm run dev","kind":"daemon","mode":"on_request","stop_signal":"term"},"state":"stopped","restarts":0,"stop_grace_secs":10}]}]}"#,
    );
    assert_response_shape(
        &Response::SiteProcesses {
            sites: vec![yerd_ipc::SiteProcessesEntry {
                site: "app".into(),
                idle_timeout_minutes: 5,
                idle_timeout_override: Some(5),
                wake_on_shared: false,
                wake_on_shared_override: Some(false),
                phase: yerd_ipc::SiteProcessPhase::Failed,
                last_error: Some("vite exited with 1".into()),
                processes: vec![yerd_ipc::SiteProcessStatus {
                    spec: vite_spec(),
                    state: yerd_ipc::ProcessRunState::Failed,
                    pid: Some(4242),
                    exit_code: Some(1),
                    restarts: 3,
                    last_error: Some("gave up".into()),
                    stop_grace_secs: 10,
                }],
            }],
        },
        r#"{"type":"site_processes","sites":[{"site":"app","idle_timeout_minutes":5,"idle_timeout_override":5,"wake_on_shared":false,"wake_on_shared_override":false,"phase":"failed","last_error":"vite exited with 1","processes":[{"spec":{"name":"vite","command":"npm run dev","kind":"daemon","mode":"on_request","stop_signal":"term"},"state":"failed","pid":4242,"exit_code":1,"restarts":3,"last_error":"gave up","stop_grace_secs":10}]}]}"#,
    );
}

#[test]
fn site_process_phase_and_run_state_byte_shape() {
    for (phase, expected) in [
        (yerd_ipc::SiteProcessPhase::Cold, r#""cold""#),
        (yerd_ipc::SiteProcessPhase::WarmingUp, r#""warming_up""#),
        (yerd_ipc::SiteProcessPhase::Ready, r#""ready""#),
        (yerd_ipc::SiteProcessPhase::Failed, r#""failed""#),
        (yerd_ipc::SiteProcessPhase::Stopping, r#""stopping""#),
    ] {
        assert_eq!(serde_json::to_string(&phase).unwrap(), expected);
    }
    for (state, expected) in [
        (yerd_ipc::ProcessRunState::Stopped, r#""stopped""#),
        (yerd_ipc::ProcessRunState::Starting, r#""starting""#),
        (yerd_ipc::ProcessRunState::Running, r#""running""#),
        (yerd_ipc::ProcessRunState::Exited, r#""exited""#),
        (yerd_ipc::ProcessRunState::Failed, r#""failed""#),
        (yerd_ipc::ProcessRunState::Stopping, r#""stopping""#),
    ] {
        assert_eq!(serde_json::to_string(&state).unwrap(), expected);
    }
}

#[test]
fn response_site_process_logs_byte_shape() {
    assert_response_shape(
        &Response::SiteProcessLogs {
            lines: vec!["ready in 300ms".into()],
        },
        r#"{"type":"site_process_logs","lines":["ready in 300ms"]}"#,
    );
}

#[test]
fn response_site_process_defaults_byte_shape() {
    let built_in = yerd_ipc::SiteProcessDefaults::default();
    assert_response_shape(
        &Response::SiteProcessDefaults {
            defaults: yerd_ipc::SiteProcessDefaults {
                hold_secs: 45,
                ..built_in
            },
            built_in,
        },
        r#"{"type":"site_process_defaults","defaults":{"idle_minutes":15,"hold_secs":45,"failure_cooldown_secs":10,"run_timeout_secs":600,"alive_secs":3,"stop_grace_secs":10,"wake_on_shared":true,"log_max_mb":10},"built_in":{"idle_minutes":15,"hold_secs":30,"failure_cooldown_secs":10,"run_timeout_secs":600,"alive_secs":3,"stop_grace_secs":10,"wake_on_shared":true,"log_max_mb":10}}"#,
    );
}

#[test]
fn request_laravel_rust_byte_shape() {
    assert_request_shape(
        &Request::SetLaravelRustServer {
            site: "app".into(),
            enabled: true,
        },
        r#"{"type":"set_laravel_rust_server","site":"app","enabled":true}"#,
    );
    assert_request_shape(
        &Request::LaravelRustStatus { site: "app".into() },
        r#"{"type":"laravel_rust_status","site":"app"}"#,
    );
}

#[test]
fn response_laravel_rust_status_byte_shape() {
    assert_response_shape(
        &Response::LaravelRustStatus {
            status: yerd_ipc::LaravelRustStatus {
                site: "app".into(),
                port: 8100,
                managed: false,
                manual_command: "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev".into(),
                trust_proxies_hint: Some(
                    r#"middleware.trust_proxies(["127.0.0.1", "::1"]);"#.into(),
                ),
            },
        },
        r#"{"type":"laravel_rust_status","status":{"site":"app","port":8100,"managed":false,"manual_command":"SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev","trust_proxies_hint":"middleware.trust_proxies([\"127.0.0.1\", \"::1\"]);"}}"#,
    );
    assert_response_shape(
        &Response::LaravelRustStatus {
            status: yerd_ipc::LaravelRustStatus {
                site: "app".into(),
                port: 8100,
                managed: true,
                manual_command: "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev".into(),
                trust_proxies_hint: None,
            },
        },
        r#"{"type":"laravel_rust_status","status":{"site":"app","port":8100,"managed":true,"manual_command":"SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev"}}"#,
    );
}

#[test]
fn request_laravel_go_byte_shape() {
    assert_request_shape(
        &Request::SetLaravelGoServer {
            site: "shop".into(),
            enabled: true,
        },
        r#"{"type":"set_laravel_go_server","site":"shop","enabled":true}"#,
    );
    assert_request_shape(
        &Request::LaravelGoStatus {
            site: "shop".into(),
        },
        r#"{"type":"laravel_go_status","site":"shop"}"#,
    );
}

#[test]
fn response_laravel_go_status_byte_shape() {
    assert_response_shape(
        &Response::LaravelGoStatus {
            status: yerd_ipc::LaravelGoStatus {
                site: "shop".into(),
                port: 8101,
                managed: true,
                manual_command: "SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev".into(),
                trust_proxies_hint: Some(r#"m.Proxies = []string{"127.0.0.1", "::1"}"#.into()),
                go_problem: Some("Go isn't installed.".into()),
            },
        },
        r#"{"type":"laravel_go_status","status":{"site":"shop","port":8101,"managed":true,"manual_command":"SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev","trust_proxies_hint":"m.Proxies = []string{\"127.0.0.1\", \"::1\"}","go_problem":"Go isn't installed."}}"#,
    );
    assert_response_shape(
        &Response::LaravelGoStatus {
            status: yerd_ipc::LaravelGoStatus {
                site: "shop".into(),
                port: 8101,
                managed: false,
                manual_command: "SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev".into(),
                trust_proxies_hint: None,
                go_problem: None,
            },
        },
        r#"{"type":"laravel_go_status","status":{"site":"shop","port":8101,"managed":false,"manual_command":"SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev"}}"#,
    );
}

#[test]
fn site_framework_laravel_go_byte_shape() {
    assert_eq!(
        serde_json::to_string(&yerd_ipc::types::SiteFramework::LaravelGo).unwrap(),
        r#""laravel_go""#
    );
}

#[test]
fn site_framework_laravel_rust_byte_shape() {
    assert_eq!(
        serde_json::to_string(&yerd_ipc::types::SiteFramework::LaravelRust).unwrap(),
        r#""laravel_rust""#
    );
}

#[test]
fn request_migration_preview_byte_shape() {
    let r = Request::MigrationPreview {
        path: PathBuf::from("/p/acme"),
        tool: None,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"migration_preview","path":"/p/acme"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
    let r = Request::MigrationPreview {
        path: PathBuf::from("/p/acme"),
        tool: Some(yerd_ipc::MigrationTool::Envkit),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"migration_preview","path":"/p/acme","tool":"envkit"}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_migration_candidates_byte_shape() {
    let r = Request::MigrationCandidates { root: None };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"migration_candidates"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
    let r = Request::MigrationCandidates {
        root: Some(PathBuf::from("/u/Sites")),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"migration_candidates","root":"/u/Sites"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn request_migration_plan_byte_shape() {
    for (tool, wire) in [
        (yerd_ipc::MigrationTool::Herd, "herd"),
        (yerd_ipc::MigrationTool::Valet, "valet"),
        (yerd_ipc::MigrationTool::Lerd, "lerd"),
        (yerd_ipc::MigrationTool::Flock, "flock"),
        (yerd_ipc::MigrationTool::Envkit, "envkit"),
    ] {
        let r = Request::MigrationPlan { tool };
        let s = serde_json::to_string(&r).unwrap();
        assert_eq!(s, format!(r#"{{"type":"migration_plan","tool":"{wire}"}}"#));
        assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
        assert_eq!(tool.as_str(), wire);
    }
}

#[test]
fn request_apply_migration_byte_shape() {
    let r = Request::ApplyMigration {
        tool: yerd_ipc::MigrationTool::Herd,
        trust_processes: BTreeMap::new(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(s, r#"{"type":"apply_migration","tool":"herd"}"#);
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
    let mut trust = BTreeMap::new();
    trust.insert(PathBuf::from("/p/acme"), "sha256:ab".to_owned());
    let r = Request::ApplyMigration {
        tool: yerd_ipc::MigrationTool::Lerd,
        trust_processes: trust,
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"apply_migration","tool":"lerd","trust_processes":{"/p/acme":"sha256:ab"}}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&s).unwrap(), r);
}

#[test]
fn response_migration_preview_byte_shape() {
    let r = Response::MigrationPreview {
        file: PathBuf::from("/p/acme/.yerd.toml"),
        project_file_exists: false,
        site: None,
        detected: vec![yerd_ipc::MigrationTool::Herd],
        tool: Some(yerd_ipc::MigrationTool::Herd),
        translation: Box::new(yerd_ipc::MigrationTranslation {
            contents: Some("php = \"8.3\"\n".into()),
            unmapped: vec![yerd_ipc::MigrationNote {
                setting: "integrations".into(),
                value: String::new(),
                reason: "no key".into(),
            }],
            project_processes: yerd_ipc::ProjectProcesses {
                processes: vec![],
                processes_digest: Some("sha256:00".into()),
                processes_trusted: false,
            },
        }),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"migration_preview","file":"/p/acme/.yerd.toml","project_file_exists":false,"site":null,"detected":["herd"],"tool":"herd","contents":"php = \"8.3\"\n","unmapped":[{"setting":"integrations","value":"","reason":"no key"}],"processes_digest":"sha256:00"}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
    let r = Response::MigrationPreview {
        file: PathBuf::from("/p/acme/.yerd.toml"),
        project_file_exists: true,
        site: Some("acme".into()),
        detected: vec![],
        tool: None,
        translation: Box::default(),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"migration_preview","file":"/p/acme/.yerd.toml","project_file_exists":true,"site":"acme","detected":[],"tool":null,"contents":null,"unmapped":[]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_migration_candidates_byte_shape() {
    let r = Response::MigrationCandidates {
        candidates: vec![yerd_ipc::MigrationCandidate {
            site: "acme".into(),
            path: PathBuf::from("/p/acme"),
            tools: vec![yerd_ipc::MigrationTool::Lerd],
        }],
        bulk_available: vec![yerd_ipc::MigrationTool::Lerd],
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"migration_candidates","candidates":[{"site":"acme","path":"/p/acme","tools":["lerd"]}],"bulk_available":["lerd"]}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn response_migration_plan_byte_shape() {
    let r = Response::MigrationPlan {
        plan: Box::new(yerd_ipc::MigrationPlan {
            tool: yerd_ipc::MigrationTool::Flock,
            source_found: true,
            parked: vec![yerd_ipc::MigrationParkedDir {
                path: PathBuf::from("/u/Sites"),
                already_parked: true,
            }],
            sites: vec![yerd_ipc::MigrationPlanSite {
                name: "shop".into(),
                path: PathBuf::from("/p/shop"),
                action: yerd_ipc::MigrationSiteAction::Link,
                conflict: None,
                project_file_exists: false,
                contents: None,
                unmapped: vec![],
                processes: vec![],
                processes_digest: None,
            }],
            proxies: vec![yerd_ipc::MigrationPlanProxy {
                name: "minio".into(),
                url: "http://127.0.0.1:9000".into(),
                secure: true,
                conflict: Some("taken".into()),
                unmapped: vec![],
            }],
            unmapped: vec![],
        }),
    };
    let s = serde_json::to_string(&r).unwrap();
    assert_eq!(
        s,
        r#"{"type":"migration_plan","plan":{"tool":"flock","source_found":true,"parked":[{"path":"/u/Sites","already_parked":true}],"sites":[{"name":"shop","path":"/p/shop","action":"link","project_file_exists":false}],"proxies":[{"name":"minio","url":"http://127.0.0.1:9000","secure":true,"conflict":"taken"}]}}"#
    );
    assert_eq!(serde_json::from_str::<Response>(&s).unwrap(), r);
}

#[test]
fn request_external_apps_byte_shape() {
    assert_request_shape(&Request::GetExternalApps, r#"{"type":"get_external_apps"}"#);
    assert_request_shape(
        &Request::SetExternalApp {
            kind: yerd_ipc::AppKind::Terminal,
            site: None,
            choice: None,
        },
        r#"{"type":"set_external_app","kind":"terminal"}"#,
    );
    assert_request_shape(
        &Request::SetExternalApp {
            kind: yerd_ipc::AppKind::Editor,
            site: None,
            choice: Some(yerd_ipc::AppChoice::Known { id: "zed".into() }),
        },
        r#"{"type":"set_external_app","kind":"editor","choice":{"kind":"known","id":"zed"}}"#,
    );
    assert_request_shape(
        &Request::SetExternalApp {
            kind: yerd_ipc::AppKind::Editor,
            site: Some("blog".into()),
            choice: Some(yerd_ipc::AppChoice::Custom {
                target: "/Applications/Nova.app".into(),
                name: "Nova".into(),
            }),
        },
        r#"{"type":"set_external_app","kind":"editor","site":"blog","choice":{"kind":"custom","target":"/Applications/Nova.app","name":"Nova"}}"#,
    );
    assert_request_shape(
        &Request::SetExternalApp {
            kind: yerd_ipc::AppKind::Editor,
            site: Some("blog".into()),
            choice: None,
        },
        r#"{"type":"set_external_app","kind":"editor","site":"blog"}"#,
    );
}

#[test]
fn response_external_apps_byte_shape() {
    assert_response_shape(
        &Response::ExternalApps {
            prefs: Box::default(),
        },
        r#"{"type":"external_apps","prefs":{"editor":null,"terminal":null,"site_editors":{}}}"#,
    );
    let mut prefs = yerd_ipc::ExternalAppPrefs {
        editor: Some(yerd_ipc::AppChoice::Known {
            id: "phpstorm".into(),
        }),
        terminal: Some(yerd_ipc::AppChoice::System),
        ..yerd_ipc::ExternalAppPrefs::default()
    };
    prefs
        .site_editors
        .insert("blog".into(), yerd_ipc::AppChoice::System);
    assert_response_shape(
        &Response::ExternalApps {
            prefs: Box::new(prefs),
        },
        r#"{"type":"external_apps","prefs":{"editor":{"kind":"known","id":"phpstorm"},"terminal":{"kind":"system"},"site_editors":{"blog":{"kind":"system"}}}}"#,
    );
}

fn worktree_database() -> yerd_ipc::WorktreeDatabaseName {
    yerd_ipc::WorktreeDatabaseName {
        service: "mysql".into(),
        name: "shop_feature_a".into(),
    }
}

#[test]
fn site_entry_worktree_byte_shape() {
    let site = Site::linked("shop-feature-a", "/w/a", PhpVersion::new(8, 3)).unwrap();
    let mut entry = plain(site);
    entry.worktree = Some(yerd_ipc::SiteWorktree {
        parent: Some("shop".into()),
        branch: "feature/a".into(),
        state: yerd_ipc::WorktreeState::Ready,
        created_by_yerd: true,
        database: Some(worktree_database()),
    });
    assert_response_shape(
        &Response::Sites {
            sites: vec![entry.clone()],
        },
        r#"{"type":"sites","sites":[{"name":"shop-feature-a","document_root":"/w/a","php":"8.3","secure":false,"kind":"linked","uses_front_controller":false,"worktree":{"parent":"shop","branch":"feature/a","state":"ready","created_by_yerd":true,"database":{"service":"mysql","name":"shop_feature_a"}}}]}"#,
    );
    entry.worktree = Some(yerd_ipc::SiteWorktree {
        parent: None,
        branch: "b".into(),
        state: yerd_ipc::WorktreeState::NeedsSetup,
        created_by_yerd: false,
        database: None,
    });
    assert_response_shape(
        &Response::Sites { sites: vec![entry] },
        r#"{"type":"sites","sites":[{"name":"shop-feature-a","document_root":"/w/a","php":"8.3","secure":false,"kind":"linked","uses_front_controller":false,"worktree":{"branch":"b","state":"needs_setup","created_by_yerd":false}}]}"#,
    );
}

#[test]
fn request_list_worktrees_byte_shape() {
    assert_request_shape(
        &Request::ListWorktrees { site: None },
        r#"{"type":"list_worktrees"}"#,
    );
    assert_request_shape(
        &Request::ListWorktrees {
            site: Some("shop".into()),
        },
        r#"{"type":"list_worktrees","site":"shop"}"#,
    );
}

#[test]
fn request_worktree_add_byte_shape() {
    let minimal = yerd_ipc::WorktreeAddSpec {
        site: "shop".into(),
        branch: Some("feature/a".into()),
        base: None,
        git_args: vec![],
        build: yerd_ipc::WorktreeBuild::Auto,
        db: None,
        migrate: true,
        wait: true,
        timeout_seconds: yerd_ipc::DEFAULT_WORKTREE_TIMEOUT_SECONDS,
    };
    assert_request_shape(
        &Request::WorktreeAdd {
            spec: Box::new(minimal.clone()),
        },
        r#"{"type":"worktree_add","spec":{"site":"shop","branch":"feature/a","migrate":true,"wait":true,"timeout_seconds":300}}"#,
    );
    let defaulted: Request = serde_json::from_str(
        r#"{"type":"worktree_add","spec":{"site":"shop","branch":"feature/a"}}"#,
    )
    .unwrap();
    assert_eq!(
        defaulted,
        Request::WorktreeAdd {
            spec: Box::new(minimal.clone())
        }
    );
    assert_request_shape(
        &Request::WorktreeAdd {
            spec: Box::new(yerd_ipc::WorktreeAddSpec {
                branch: None,
                base: Some("main".into()),
                git_args: vec!["-b".into(), "feature/a".into()],
                build: yerd_ipc::WorktreeBuild::Script("build".into()),
                db: Some(yerd_ipc::WorktreeDbMode::CloneMain),
                migrate: false,
                wait: false,
                timeout_seconds: 60,
                ..minimal
            }),
        },
        r#"{"type":"worktree_add","spec":{"site":"shop","base":"main","git_args":["-b","feature/a"],"build":"script:build","db":"clone-main","migrate":false,"wait":false,"timeout_seconds":60}}"#,
    );
}

#[test]
fn request_worktree_wait_byte_shape() {
    let wait = Request::WorktreeWait {
        path: "/w/a".into(),
        timeout_seconds: 300,
    };
    assert_request_shape(
        &wait,
        r#"{"type":"worktree_wait","path":"/w/a","timeout_seconds":300}"#,
    );
    let defaulted: Request =
        serde_json::from_str(r#"{"type":"worktree_wait","path":"/w/a"}"#).unwrap();
    assert_eq!(defaulted, wait);
}

#[test]
fn request_worktree_setup_byte_shape() {
    assert_request_shape(
        &Request::WorktreeSetup {
            path: "/w/a".into(),
            build: None,
            db: None,
            migrate: None,
        },
        r#"{"type":"worktree_setup","path":"/w/a"}"#,
    );
    assert_request_shape(
        &Request::WorktreeSetup {
            path: "/w/a".into(),
            build: Some(yerd_ipc::WorktreeBuild::Skip),
            db: Some(yerd_ipc::WorktreeDbMode::CloneBranch("feature/b".into())),
            migrate: Some(true),
        },
        r#"{"type":"worktree_setup","path":"/w/a","build":"skip","db":"clone-feature/b","migrate":true}"#,
    );
}

#[test]
fn request_worktree_set_database_byte_shape() {
    assert_request_shape(
        &Request::WorktreeSetDatabase {
            path: "/w/a".into(),
            db: yerd_ipc::WorktreeDbMode::Share,
            migrate: None,
        },
        r#"{"type":"worktree_set_database","path":"/w/a","db":"share"}"#,
    );
    assert_request_shape(
        &Request::WorktreeSetDatabase {
            path: "/w/a".into(),
            db: yerd_ipc::WorktreeDbMode::Empty,
            migrate: Some(false),
        },
        r#"{"type":"worktree_set_database","path":"/w/a","db":"empty","migrate":false}"#,
    );
}

#[test]
fn request_worktree_remove_byte_shape() {
    assert_request_shape(
        &Request::WorktreeRemove {
            path: "/w/a".into(),
            force: false,
            drop_database: false,
        },
        r#"{"type":"worktree_remove","path":"/w/a"}"#,
    );
    assert_request_shape(
        &Request::WorktreeRemove {
            path: "/w/a".into(),
            force: true,
            drop_database: true,
        },
        r#"{"type":"worktree_remove","path":"/w/a","force":true,"drop_database":true}"#,
    );
}

#[test]
fn request_set_worktree_location_byte_shape() {
    assert_request_shape(
        &Request::SetWorktreeLocation {
            location: yerd_ipc::WorktreeLocation::Sibling,
        },
        r#"{"type":"set_worktree_location","location":"sibling"}"#,
    );
}

#[test]
fn response_worktrees_byte_shape() {
    assert_response_shape(
        &Response::Worktrees {
            worktrees: vec![],
            kept_databases: vec![],
            location: yerd_ipc::WorktreeLocation::Inside,
        },
        r#"{"type":"worktrees","worktrees":[],"location":"inside"}"#,
    );
    let worktree = yerd_ipc::SiteWorktree {
        parent: Some("shop".into()),
        branch: "feature/a".into(),
        state: yerd_ipc::WorktreeState::Failed,
        created_by_yerd: true,
        database: Some(worktree_database()),
    };
    assert_response_shape(
        &Response::Worktrees {
            worktrees: vec![
                yerd_ipc::WorktreeInfo {
                    path: "/w/a".into(),
                    site: Some("shop-feature-a".into()),
                    domain: "feature-a.shop.test".into(),
                    worktree: worktree.clone(),
                    failure: Some("interrupted".into()),
                },
                yerd_ipc::WorktreeInfo {
                    path: "/w/b".into(),
                    site: None,
                    domain: "b.shop.test".into(),
                    worktree: yerd_ipc::SiteWorktree {
                        parent: None,
                        branch: "b".into(),
                        state: yerd_ipc::WorktreeState::Missing,
                        database: None,
                        ..worktree
                    },
                    failure: None,
                },
            ],
            kept_databases: vec![yerd_ipc::KeptWorktreeDatabase {
                parent: Some("shop".into()),
                branch: "feature/c".into(),
                database: worktree_database(),
            }],
            location: yerd_ipc::WorktreeLocation::Sibling,
        },
        r#"{"type":"worktrees","worktrees":[{"path":"/w/a","site":"shop-feature-a","domain":"feature-a.shop.test","parent":"shop","branch":"feature/a","state":"failed","created_by_yerd":true,"database":{"service":"mysql","name":"shop_feature_a"},"failure":"interrupted"},{"path":"/w/b","domain":"b.shop.test","branch":"b","state":"missing","created_by_yerd":true}],"kept_databases":[{"parent":"shop","branch":"feature/c","database":{"service":"mysql","name":"shop_feature_a"}}],"location":"sibling"}"#,
    );
}

#[test]
fn response_worktree_provision_byte_shape() {
    assert_response_shape(
        &Response::WorktreeProvision {
            provision: Box::new(yerd_ipc::WorktreeProvision {
                provisioned: true,
                ready: true,
                state: yerd_ipc::WorktreeState::Ready,
                job_id: None,
                path: None,
                output: vec![],
                note: None,
            }),
        },
        r#"{"type":"worktree_provision","provisioned":true,"ready":true,"state":"ready"}"#,
    );
    assert_response_shape(
        &Response::WorktreeProvision {
            provision: Box::new(yerd_ipc::WorktreeProvision {
                provisioned: false,
                ready: false,
                state: yerd_ipc::WorktreeState::Pending,
                job_id: Some("job-1".into()),
                path: Some("/w/a".into()),
                output: vec!["composer install".into()],
                note: Some("still running".into()),
            }),
        },
        r#"{"type":"worktree_provision","provisioned":false,"ready":false,"state":"pending","job_id":"job-1","path":"/w/a","output":["composer install"],"note":"still running"}"#,
    );
}

#[test]
fn response_worktree_removed_byte_shape() {
    use yerd_ipc::WorktreeDatabaseOutcome as Outcome;
    let cases = [
        (
            Outcome::None,
            vec![],
            r#"{"type":"worktree_removed","database":{"outcome":"none"}}"#,
        ),
        (
            Outcome::Kept {
                database: worktree_database(),
            },
            vec!["the drop failed".to_owned()],
            r#"{"type":"worktree_removed","database":{"outcome":"kept","database":{"service":"mysql","name":"shop_feature_a"}},"warnings":["the drop failed"]}"#,
        ),
        (
            Outcome::Dropped {
                database: worktree_database(),
            },
            vec![],
            r#"{"type":"worktree_removed","database":{"outcome":"dropped","database":{"service":"mysql","name":"shop_feature_a"}}}"#,
        ),
    ];
    for (database, warnings, expected) in cases {
        assert_response_shape(&Response::WorktreeRemoved { database, warnings }, expected);
    }
}
