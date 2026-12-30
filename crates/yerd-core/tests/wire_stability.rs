//! Wire-stability gate for the IPC contract.
//!
//! Every assertion in this file pins a byte-exact JSON shape produced by
//! `yerd-core`'s public types. Renaming any public field, variant, or type
//! name fails this file - which fails CI before `yerd-ipc` sees a divergent
//! wire format.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use yerd_core::node::{MajorLine, NodeSource};
use yerd_core::{PhpVersion, RouterConfig, Site, SiteFramework, SiteKind};

#[test]
fn php_version_serialises_as_dotted_string() {
    let s = serde_json::to_string(&PhpVersion::new(8, 3)).unwrap();
    assert_eq!(s, r#""8.3""#);
}

#[test]
fn site_kind_serialises_as_snake_case_string() {
    assert_eq!(
        serde_json::to_string(&SiteKind::Parked).unwrap(),
        r#""parked""#
    );
    assert_eq!(
        serde_json::to_string(&SiteKind::Linked).unwrap(),
        r#""linked""#
    );
}

#[test]
fn site_framework_serialises_as_snake_case_string() {
    let cases = [
        (SiteFramework::Laravel, r#""laravel""#),
        (SiteFramework::Wordpress, r#""wordpress""#),
        (SiteFramework::Symfony, r#""symfony""#),
        (SiteFramework::Statamic, r#""statamic""#),
        (SiteFramework::Craft, r#""craft""#),
        (SiteFramework::Drupal, r#""drupal""#),
        (SiteFramework::LaravelRust, r#""laravel_rust""#),
        (SiteFramework::LaravelGo, r#""laravel_go""#),
        (SiteFramework::Other, r#""other""#),
    ];
    for (f, want) in cases {
        let s = serde_json::to_string(&f).unwrap();
        assert_eq!(s, want);
        assert_eq!(serde_json::from_str::<SiteFramework>(&s).unwrap(), f);
    }
}

#[test]
fn unknown_site_framework_decodes_as_other() {
    assert_eq!(
        serde_json::from_str::<SiteFramework>(r#""joomla""#).unwrap(),
        SiteFramework::Other
    );
}

#[test]
fn canonical_site_byte_shape_frozen() {
    let s = Site::parked("foo", "/srv/foo", PhpVersion::new(8, 3)).unwrap();
    let got = serde_json::to_string(&s).unwrap();
    let expected =
        r#"{"name":"foo","document_root":"/srv/foo","php":"8.3","secure":false,"kind":"parked"}"#;
    assert_eq!(got, expected);
}

#[test]
fn router_config_default_byte_shape_frozen() {
    let got = serde_json::to_string(&RouterConfig::default()).unwrap();
    assert_eq!(got, r#"{"tld":"test"}"#);
}

#[test]
fn node_source_serialises_as_kebab_case_string() {
    for (source, expected) in [
        (NodeSource::Nvmrc, r#""nvmrc""#),
        (NodeSource::NodeVersion, r#""node-version""#),
        (NodeSource::Site, r#""site""#),
        (NodeSource::Default, r#""default""#),
    ] {
        assert_eq!(serde_json::to_string(&source).unwrap(), expected);
    }
}

#[test]
fn major_line_byte_shape_frozen() {
    let full = MajorLine {
        major: 22,
        latest: "22.12.0".into(),
        codename: Some("Jod".into()),
        eol: Some(false),
        installed_latest: Some("22.9.0".into()),
        update_available: true,
    };
    assert_eq!(
        serde_json::to_string(&full).unwrap(),
        r#"{"major":22,"latest":"22.12.0","codename":"Jod","eol":false,"installed_latest":"22.9.0","update_available":true}"#
    );
    let bare = MajorLine {
        major: 25,
        latest: "25.1.0".into(),
        codename: None,
        eol: None,
        installed_latest: None,
        update_available: false,
    };
    assert_eq!(
        serde_json::to_string(&bare).unwrap(),
        r#"{"major":25,"latest":"25.1.0","update_available":false}"#
    );
}

#[test]
fn outbound_proxy_mode_serialises_as_snake_case_string() {
    use yerd_core::network::OutboundProxyMode;
    for (mode, expected) in [
        (OutboundProxyMode::System, r#""system""#),
        (OutboundProxyMode::Manual, r#""manual""#),
        (OutboundProxyMode::Off, r#""off""#),
    ] {
        assert_eq!(serde_json::to_string(&mode).unwrap(), expected);
        assert_eq!(
            serde_json::from_str::<OutboundProxyMode>(expected).unwrap(),
            mode
        );
    }
}

#[test]
fn language_serialises_as_lowercase_code() {
    use yerd_core::Language;
    for (language, expected) in [
        (Language::En, r#""en""#),
        (Language::Fr, r#""fr""#),
        (Language::Es, r#""es""#),
        (Language::Nl, r#""nl""#),
        (Language::De, r#""de""#),
        (Language::Zh, r#""zh""#),
    ] {
        assert_eq!(serde_json::to_string(&language).unwrap(), expected);
        assert_eq!(
            serde_json::from_str::<Language>(expected).unwrap(),
            language
        );
    }
}

#[test]
fn tunnel_provider_serialises_as_snake_case_string() {
    use yerd_core::tunnel_provider::TunnelProvider;
    for (provider, expected) in [
        (TunnelProvider::Cloudflare, r#""cloudflare""#),
        (TunnelProvider::Ngrok, r#""ngrok""#),
        (TunnelProvider::Zrok, r#""zrok""#),
    ] {
        assert_eq!(serde_json::to_string(&provider).unwrap(), expected);
        assert_eq!(
            serde_json::from_str::<TunnelProvider>(expected).unwrap(),
            provider
        );
    }
}

#[test]
fn provider_readiness_serialises_as_snake_case_string() {
    use yerd_core::tunnel_provider::ProviderReadiness;
    for (readiness, expected) in [
        (ProviderReadiness::NotInstalled, r#""not_installed""#),
        (ProviderReadiness::NeedsSetup, r#""needs_setup""#),
        (ProviderReadiness::Ready, r#""ready""#),
    ] {
        assert_eq!(serde_json::to_string(&readiness).unwrap(), expected);
        assert_eq!(
            serde_json::from_str::<ProviderReadiness>(expected).unwrap(),
            readiness
        );
    }
}

#[test]
fn proxy_source_serialises_as_snake_case_string() {
    use yerd_core::network::ProxySource;
    for (source, expected) in [
        (ProxySource::Manual, r#""manual""#),
        (ProxySource::DaemonEnv, r#""daemon_env""#),
        (
            ProxySource::MacosSystemSettings,
            r#""macos_system_settings""#,
        ),
        (ProxySource::GnomeSettings, r#""gnome_settings""#),
        (ProxySource::LoginShell, r#""login_shell""#),
        (ProxySource::None, r#""none""#),
    ] {
        assert_eq!(serde_json::to_string(&source).unwrap(), expected);
        assert_eq!(
            serde_json::from_str::<ProxySource>(expected).unwrap(),
            source
        );
    }
}

#[test]
fn xdebug_settings_default_byte_shape() {
    use yerd_core::XdebugSettings;
    assert_eq!(
        serde_json::to_string(&XdebugSettings::default()).unwrap(),
        r#"{"enabled":false,"modes":["debug"],"start":"always"}"#
    );
}

#[test]
fn xdebug_mode_and_start_serialise_as_snake_case_strings() {
    use yerd_core::{XdebugMode, XdebugStart};
    for (mode, expected) in [
        (XdebugMode::Debug, r#""debug""#),
        (XdebugMode::Develop, r#""develop""#),
        (XdebugMode::Coverage, r#""coverage""#),
        (XdebugMode::Profile, r#""profile""#),
        (XdebugMode::Trace, r#""trace""#),
        (XdebugMode::Gcstats, r#""gcstats""#),
    ] {
        assert_eq!(serde_json::to_string(&mode).unwrap(), expected);
    }
    for (start, expected) in [
        (XdebugStart::Always, r#""always""#),
        (XdebugStart::Trigger, r#""trigger""#),
    ] {
        assert_eq!(serde_json::to_string(&start).unwrap(), expected);
    }
}

#[test]
fn site_process_enums_serialise_as_snake_case() {
    use yerd_core::site_process::{ProcessKind, ProcessMode, StopSignal};
    for (kind, expected) in [
        (ProcessKind::Run, r#""run""#),
        (ProcessKind::Daemon, r#""daemon""#),
    ] {
        assert_eq!(serde_json::to_string(&kind).unwrap(), expected);
        assert_eq!(serde_json::from_str::<ProcessKind>(expected).unwrap(), kind);
    }
    for (mode, expected) in [
        (ProcessMode::OnRequest, r#""on_request""#),
        (ProcessMode::Always, r#""always""#),
        (ProcessMode::Manual, r#""manual""#),
    ] {
        assert_eq!(serde_json::to_string(&mode).unwrap(), expected);
        assert_eq!(serde_json::from_str::<ProcessMode>(expected).unwrap(), mode);
    }
    for (signal, expected) in [
        (StopSignal::Term, r#""term""#),
        (StopSignal::Int, r#""int""#),
        (StopSignal::Quit, r#""quit""#),
    ] {
        assert_eq!(serde_json::to_string(&signal).unwrap(), expected);
        assert_eq!(
            serde_json::from_str::<StopSignal>(expected).unwrap(),
            signal
        );
    }
}

#[test]
fn readiness_serialises_externally_tagged() {
    use yerd_core::site_process::Readiness;
    for (readiness, expected) in [
        (Readiness::Tcp(5173), r#"{"tcp":5173}"#),
        (
            Readiness::File("storage/ready".into()),
            r#"{"file":"storage/ready"}"#,
        ),
        (Readiness::Delay(5), r#"{"delay":5}"#),
    ] {
        assert_eq!(serde_json::to_string(&readiness).unwrap(), expected);
        assert_eq!(
            serde_json::from_str::<Readiness>(expected).unwrap(),
            readiness
        );
    }
}

#[test]
fn site_process_defaults_byte_shape() {
    use yerd_core::site_process::{SiteProcessDefaultField, SiteProcessDefaults};
    let s = serde_json::to_string(&SiteProcessDefaults::default()).unwrap();
    assert_eq!(
        s,
        r#"{"idle_minutes":15,"hold_secs":30,"failure_cooldown_secs":10,"run_timeout_secs":600,"alive_secs":3,"stop_grace_secs":10,"wake_on_shared":true,"log_max_mb":10}"#
    );
    assert_eq!(
        serde_json::from_str::<SiteProcessDefaults>(r#"{"idle_minutes":5}"#).unwrap(),
        SiteProcessDefaults {
            idle_minutes: 5,
            ..SiteProcessDefaults::default()
        }
    );
    for (field, expected) in [
        (SiteProcessDefaultField::IdleMinutes, r#""idle_minutes""#),
        (SiteProcessDefaultField::HoldSecs, r#""hold_secs""#),
        (
            SiteProcessDefaultField::FailureCooldownSecs,
            r#""failure_cooldown_secs""#,
        ),
        (
            SiteProcessDefaultField::RunTimeoutSecs,
            r#""run_timeout_secs""#,
        ),
        (SiteProcessDefaultField::AliveSecs, r#""alive_secs""#),
        (
            SiteProcessDefaultField::StopGraceSecs,
            r#""stop_grace_secs""#,
        ),
        (SiteProcessDefaultField::WakeOnShared, r#""wake_on_shared""#),
        (SiteProcessDefaultField::LogMaxMb, r#""log_max_mb""#),
    ] {
        assert_eq!(serde_json::to_string(&field).unwrap(), expected);
        assert_eq!(
            serde_json::from_str::<SiteProcessDefaultField>(expected).unwrap(),
            field
        );
    }
}

#[test]
fn external_app_choice_byte_shapes() {
    use yerd_core::{AppChoice, AppKind};
    let cases = [
        (AppChoice::System, r#"{"kind":"system"}"#),
        (
            AppChoice::Known {
                id: "zed".to_owned(),
            },
            r#"{"kind":"known","id":"zed"}"#,
        ),
        (
            AppChoice::Custom {
                target: "/Applications/Nova.app".to_owned(),
                name: "Nova".to_owned(),
            },
            r#"{"kind":"custom","target":"/Applications/Nova.app","name":"Nova"}"#,
        ),
    ];
    for (choice, expected) in cases {
        assert_eq!(serde_json::to_string(&choice).unwrap(), expected);
        assert_eq!(serde_json::from_str::<AppChoice>(expected).unwrap(), choice);
    }
    assert_eq!(
        serde_json::to_string(&AppKind::Editor).unwrap(),
        r#""editor""#
    );
    assert_eq!(
        serde_json::to_string(&AppKind::Terminal).unwrap(),
        r#""terminal""#
    );
}

#[test]
fn external_app_prefs_byte_shape() {
    use yerd_core::{AppChoice, ExternalAppPrefs};
    let mut prefs = ExternalAppPrefs {
        editor: Some(AppChoice::Known {
            id: "phpstorm".to_owned(),
        }),
        terminal: None,
        ..ExternalAppPrefs::default()
    };
    prefs
        .site_editors
        .insert("blog".to_owned(), AppChoice::System);
    assert_eq!(
        serde_json::to_string(&prefs).unwrap(),
        r#"{"editor":{"kind":"known","id":"phpstorm"},"terminal":null,"site_editors":{"blog":{"kind":"system"}}}"#
    );
    assert_eq!(
        serde_json::from_str::<ExternalAppPrefs>("{}").unwrap(),
        ExternalAppPrefs::default()
    );
}
