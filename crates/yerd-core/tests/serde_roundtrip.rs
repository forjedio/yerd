//! Integration tests proving that `yerd-core` public types compose into the
//! shapes downstream crates need.
//!
//! - `ConfigShape` mirrors what `yerd-config` will load from TOML.
//! - `IpcSetPhp` mirrors a `yerd-ipc` request payload.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::path::PathBuf;

use yerd_core::node::{MajorLine, NodeSource};
use yerd_core::{PhpVersion, Site, Tld};

#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct ConfigShape {
    php: PhpVersion,
    tld: Tld,
    sites: Vec<Site>,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct IpcSetPhp {
    name: String,
    version: PhpVersion,
}

#[test]
fn toml_round_trip_config_shape() {
    let original = ConfigShape {
        php: PhpVersion::new(8, 3),
        tld: Tld::new("test").unwrap(),
        sites: vec![
            Site::parked("alpha", PathBuf::from("/srv/alpha"), PhpVersion::new(8, 3)).unwrap(),
            Site::linked("beta", PathBuf::from("/srv/beta"), PhpVersion::new(7, 4)).unwrap(),
        ],
    };

    let s = toml::to_string(&original).unwrap();
    assert!(s.contains("php = \"8.3\""), "missing top-level php: {s}");
    assert!(s.contains("tld = \"test\""), "missing top-level tld: {s}");

    let back: ConfigShape = toml::from_str(&s).unwrap();
    assert_eq!(back, original);
}

#[test]
fn json_round_trip_ipc_set_php() {
    let original = IpcSetPhp {
        name: "alpha".into(),
        version: PhpVersion::new(8, 3),
    };
    let s = serde_json::to_string(&original).unwrap();
    assert_eq!(s, r#"{"name":"alpha","version":"8.3"}"#);

    let back: IpcSetPhp = serde_json::from_str(&s).unwrap();
    assert_eq!(back, original);
}

#[test]
fn json_round_trip_node_source() {
    for source in [
        NodeSource::Nvmrc,
        NodeSource::NodeVersion,
        NodeSource::Site,
        NodeSource::Default,
    ] {
        let s = serde_json::to_string(&source).unwrap();
        let back: NodeSource = serde_json::from_str(&s).unwrap();
        assert_eq!(back, source);
    }
}

#[test]
fn json_round_trip_major_line() {
    for original in [
        MajorLine {
            major: 22,
            latest: "22.12.0".into(),
            codename: Some("Jod".into()),
            eol: Some(true),
            installed_latest: Some("22.9.0".into()),
            update_available: true,
        },
        MajorLine {
            major: 25,
            latest: "25.1.0".into(),
            codename: None,
            eol: None,
            installed_latest: None,
            update_available: false,
        },
    ] {
        let s = serde_json::to_string(&original).unwrap();
        let back: MajorLine = serde_json::from_str(&s).unwrap();
        assert_eq!(back, original);
    }
}

#[test]
fn language_round_trips_through_json_and_toml() {
    use yerd_core::Language;

    #[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    struct Shape {
        language: Language,
    }

    for language in Language::ALL {
        let s = serde_json::to_string(&language).unwrap();
        assert_eq!(serde_json::from_str::<Language>(&s).unwrap(), language);
        let shape = Shape { language };
        let toml_text = toml::to_string(&shape).unwrap();
        assert_eq!(toml::from_str::<Shape>(&toml_text).unwrap(), shape);
    }
    assert_eq!(
        serde_json::from_str::<Language>(r#""de""#).unwrap(),
        Language::De
    );
    assert!(serde_json::from_str::<Language>(r#""it""#).is_err());
}

#[test]
fn xdebug_types_round_trip() {
    use yerd_core::{XdebugMode, XdebugSettings, XdebugStart};
    for mode in XdebugMode::ALL {
        let s = serde_json::to_string(&mode).unwrap();
        assert_eq!(serde_json::from_str::<XdebugMode>(&s).unwrap(), mode);
    }
    let original = XdebugSettings {
        enabled: true,
        modes: vec![XdebugMode::Debug, XdebugMode::Profile],
        start: XdebugStart::Trigger,
    };
    let s = serde_json::to_string(&original).unwrap();
    assert_eq!(
        serde_json::from_str::<XdebugSettings>(&s).unwrap(),
        original
    );
}

#[test]
fn site_process_values_round_trip_through_toml() {
    use yerd_core::site_process::{ProcessKind, ProcessMode, Readiness, StopSignal};

    #[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    struct Shape {
        kind: ProcessKind,
        mode: ProcessMode,
        stop_signal: StopSignal,
        ready: Readiness,
    }

    for ready in [
        Readiness::Tcp(5173),
        Readiness::File("storage/ready".into()),
        Readiness::Delay(5),
    ] {
        let shape = Shape {
            kind: ProcessKind::Daemon,
            mode: ProcessMode::OnRequest,
            stop_signal: StopSignal::Quit,
            ready,
        };
        let text = toml::to_string(&shape).unwrap();
        assert_eq!(toml::from_str::<Shape>(&text).unwrap(), shape);
    }
    let parsed: Shape = toml::from_str(
        "kind = \"run\"\nmode = \"always\"\nstop_signal = \"int\"\nready = { tcp = 5173 }\n",
    )
    .unwrap();
    assert_eq!(parsed.ready, Readiness::Tcp(5173));
    assert_eq!(parsed.kind, ProcessKind::Run);
}

#[test]
fn external_app_prefs_round_trip() {
    use yerd_core::{AppChoice, ExternalAppPrefs};
    let mut prefs = ExternalAppPrefs {
        editor: Some(AppChoice::Custom {
            target: "/Applications/Nova.app".to_owned(),
            name: "Nova".to_owned(),
        }),
        terminal: Some(AppChoice::Known {
            id: "iterm2".to_owned(),
        }),
        ..ExternalAppPrefs::default()
    };
    prefs
        .site_editors
        .insert("blog".to_owned(), AppChoice::System);
    let json = serde_json::to_string(&prefs).unwrap();
    assert_eq!(
        serde_json::from_str::<ExternalAppPrefs>(&json).unwrap(),
        prefs
    );
    assert_eq!(
        serde_json::from_str::<AppChoice>(r#"{"kind":"system","extra":1}"#).unwrap(),
        AppChoice::System
    );
    let extra = r#"{"editor":{"kind":"known","id":"zed","extra":1},"future":true}"#;
    let parsed: ExternalAppPrefs = serde_json::from_str(extra).unwrap();
    assert_eq!(
        parsed.editor,
        Some(AppChoice::Known {
            id: "zed".to_owned()
        })
    );
}
