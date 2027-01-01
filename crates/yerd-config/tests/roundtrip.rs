//! TOML round-trip integration tests for `yerd-config`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use yerd_config::{Config, PhpSection, Ports, ServiceInstance, SiteOverride};
use yerd_core::{PhpVersion, ResponseHeader, RouteRule, Site, Tld};

const POPULATED: &str = r#"
version = 1
tld = "test"

[ports]
http = 8080
https = 8443

[php]
default = "8.2"

[parked]
paths = ["docroot-a", "docroot-b"]

[[linked]]
name = "api"
document_root = "docroot"
php = "8.3"
secure = true
kind = "linked"
front_controller = false

[[overrides]]
path = "docroot-a/blog"
php = "8.4"
secure = true
front_controller = true

[services]
enabled = ["mysql", "redis"]

[[route_rules.linked.api]]
prefix = "/api"
target = "api/index.php"

[[route_rules.parked."docroot-a"]]
prefix = "/"
target = "index.html"

[[response_headers.linked.api]]
name = "Access-Control-Allow-Origin"
value = "https://app.test"

[[response_headers.parked."docroot-a"]]
name = "X-Frame-Options"
value = "DENY"
"#;

/// `POPULATED` is a pre-v39 file, so it migrates with `language = "en"`.
fn populated_expected() -> Config {
    let mut c = Config::default();
    c.tld = Tld::new("test").unwrap();
    c.language = Some(yerd_core::Language::En);
    c.ports = Ports {
        http: 8080,
        https: 8443,
        fallback_http: 8080,
        fallback_https: 8443,
    };
    c.php = PhpSection {
        default: PhpVersion::new(8, 2),
        settings: std::collections::BTreeMap::new(),
        extensions: std::collections::BTreeMap::new(),
        version_settings: std::collections::BTreeMap::new(),
        directives: std::collections::BTreeMap::new(),
        pool: std::collections::BTreeMap::new(),
        xdebug: std::collections::BTreeMap::new(),
    };
    c.parked.paths.insert("docroot-a".to_string());
    c.parked.paths.insert("docroot-b".to_string());
    let mut site = Site::linked("api", "docroot", PhpVersion::new(8, 3)).unwrap();
    site.set_secure(true);
    site.set_front_controller(Some(false));
    c.linked.push(site);
    c.overrides.insert(
        "docroot-a/blog".to_string(),
        SiteOverride {
            php: Some(PhpVersion::new(8, 4)),
            secure: Some(true),
            web_root: None,
            wp_auto_login: None,
            wp_auto_login_user: None,
            front_controller: Some(true),
        },
    );
    c.services
        .instances
        .insert("mysql".to_string(), ServiceInstance::default());
    c.services
        .instances
        .insert("redis".to_string(), ServiceInstance::default());
    c.route_rules.linked.insert(
        "api".to_string(),
        vec![RouteRule::new("/api", "api/index.php").unwrap()],
    );
    c.route_rules.parked.insert(
        "docroot-a".to_string(),
        vec![RouteRule::new("/", "index.html").unwrap()],
    );
    c.response_headers.linked.insert(
        "api".to_string(),
        vec![ResponseHeader::new("Access-Control-Allow-Origin", "https://app.test").unwrap()],
    );
    c.response_headers.parked.insert(
        "docroot-a".to_string(),
        vec![ResponseHeader::new("X-Frame-Options", "DENY").unwrap()],
    );
    c.added.baseline_pending = c.parked.paths.clone();
    c
}

#[test]
fn default_round_trip() {
    let s = Config::default().to_toml().unwrap();
    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, Config::default());
}

#[test]
fn populated_round_trip() {
    let parsed = Config::from_toml(POPULATED).unwrap();
    assert_eq!(parsed, populated_expected());
    let s = parsed.to_toml().unwrap();
    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, parsed);
}

#[test]
fn populated_round_trip_passes_validate() {
    let parsed = Config::from_toml(POPULATED).unwrap();
    parsed.validate().unwrap();
}

#[test]
fn service_overrides_round_trip() {
    let mut c = Config::default();
    c.services.instances.insert(
        "mysql".to_string(),
        ServiceInstance {
            overrides: std::collections::BTreeMap::from([
                ("max_connections".to_string(), "500".to_string()),
                ("innodb_buffer_pool_size".to_string(), "1G".to_string()),
            ]),
            ..ServiceInstance::default()
        },
    );
    c.validate().unwrap();
    let s = c.to_toml().unwrap();
    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, c);
}

#[test]
fn service_secondary_port_round_trips_and_is_omitted_when_unset() {
    for secondary_port in [Some(9001), None] {
        let mut c = Config::default();
        c.services.instances.insert(
            "clickhouse".to_string(),
            ServiceInstance {
                port: Some(8123),
                secondary_port,
                ..ServiceInstance::default()
            },
        );
        c.validate().unwrap();
        let s = c.to_toml().unwrap();
        assert_eq!(
            s.contains("secondary_port = 9001"),
            secondary_port.is_some(),
            "{s}"
        );
        assert_eq!(
            s.contains("secondary_port"),
            secondary_port.is_some(),
            "{s}"
        );
        assert_eq!(Config::from_toml(&s).unwrap(), c);
    }
}

#[test]
fn a_v43_service_without_secondary_port_loads_as_none() {
    let old = "version = 43\n\n[services.clickhouse]\nversion = \"26.8.78.4\"\nport = 8123\nenabled = true\n";
    let c = Config::from_toml(old).unwrap();
    let inst = c.services.instances.get("clickhouse").unwrap();
    assert_eq!(inst.port, Some(8123));
    assert_eq!(inst.secondary_port, None);
}

#[test]
fn default_to_toml_then_from_toml_pins_php_version_default() {
    let s = Config::default().to_toml().unwrap();
    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back.php.default, PhpVersion::new(8, 3));
}

#[test]
fn node_preferences_round_trip_and_old_configs_default_to_none() {
    let mut cfg = Config::default();
    cfg.node.default = Some("24.1.0".to_owned());
    cfg.node
        .sites
        .insert("/srv/example".to_owned(), "22.9.0".to_owned());
    let text = cfg.to_toml().unwrap();
    assert!(text.contains("[node.sites]"));
    assert_eq!(Config::from_toml(&text).unwrap(), cfg);
    let old = Config::from_toml("version = 23\n").unwrap();
    assert_eq!(old.node, yerd_config::NodeSection::default());
    for invalid in ["../24", "latest", "24.x"] {
        cfg.node.default = Some(invalid.to_owned());
        assert!(cfg.validate().is_err());
    }
}

const SITE_PROCESSES: &str = r#"
version = 36

[[linked]]
name = "app"
document_root = "/srv/app"
php = "8.3"
secure = false
kind = "linked"

[site_processes.linked.app]
idle_timeout = 20

[[site_processes.linked.app.processes]]
name = "vite"
command = "npm run dev"
ready = { tcp = 5173 }
stop_signal = "SIGINT"

[[site_processes.linked.app.processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[site_processes.parked."/srv/blog".processes]]
name = "horizon"
command = "php artisan horizon"
cwd = "."
mode = "manual"
ready = { delay = 4 }

[site_process_defaults]
idle_minutes = 30
alive_secs = 5
log_max_mb = 25
"#;

#[test]
fn site_processes_round_trip_linked_and_parked() {
    use yerd_core::site_process::{ProcessKind, ProcessMode, Readiness, StopSignal};
    let parsed = Config::from_toml(SITE_PROCESSES).unwrap();
    let app = &parsed.site_processes.linked["app"].set;
    assert_eq!(app.idle_timeout_minutes(), Some(20));
    assert_eq!(app.wake_on_shared(), None);
    let names: Vec<&str> = app
        .processes()
        .iter()
        .map(yerd_core::site_process::SiteProcess::name)
        .collect();
    assert_eq!(names, ["vite", "migrate"]);
    assert_eq!(app.processes()[0].readiness(), Some(&Readiness::Tcp(5173)));
    assert_eq!(app.processes()[0].stop_signal(), StopSignal::Int);
    assert_eq!(app.processes()[1].kind(), ProcessKind::Run);
    let blog = &parsed.site_processes.parked["/srv/blog"].set;
    assert_eq!(blog.processes()[0].mode(), ProcessMode::Manual);
    assert_eq!(blog.processes()[0].readiness(), Some(&Readiness::Delay(4)));
    assert_eq!(parsed.site_process_defaults.idle_minutes, 30);
    assert_eq!(parsed.site_process_defaults.alive_secs, 5);
    assert_eq!(parsed.site_process_defaults.hold_secs, 30);
    assert_eq!(parsed.site_process_defaults.log_max_mb, 25);
    let s = parsed.to_toml().unwrap();
    assert_eq!(Config::from_toml(&s).unwrap(), parsed);
}

fn site_processes_error(toml: &str) -> yerd_config::ConfigError {
    Config::from_toml(toml).unwrap_err()
}

#[test]
fn site_processes_parse_errors() {
    use yerd_config::{ConfigError, ValidateErrorReason};
    use yerd_core::{CoreError, SiteProcessErrorReason};
    let linked = "version = 36\n[[linked]]\nname = \"app\"\ndocument_root = \"/srv/app\"\nphp = \"8.3\"\nsecure = false\nkind = \"linked\"\n";
    let cases: [(&str, String, Option<SiteProcessErrorReason>); 6] = [
        (
            "duplicate name",
            format!("{linked}[[site_processes.linked.app.processes]]\nname = \"web\"\ncommand = \"a\"\n[[site_processes.linked.app.processes]]\nname = \"web\"\ncommand = \"b\"\n"),
            Some(SiteProcessErrorReason::DuplicateName),
        ),
        (
            "readiness on run",
            format!("{linked}[[site_processes.linked.app.processes]]\nname = \"web\"\ncommand = \"a\"\nkind = \"run\"\nready = {{ delay = 3 }}\n"),
            Some(SiteProcessErrorReason::ReadinessOnRun),
        ),
        (
            "bad stop signal",
            format!("{linked}[[site_processes.linked.app.processes]]\nname = \"web\"\ncommand = \"a\"\nstop_signal = \"HUP\"\n"),
            Some(SiteProcessErrorReason::UnknownStopSignal),
        ),
        (
            "zero default",
            format!("{linked}[site_process_defaults]\nhold_secs = 0\n"),
            Some(SiteProcessErrorReason::ZeroDefault),
        ),
        (
            "zero log limit",
            format!("{linked}[site_process_defaults]\nlog_max_mb = 0\n"),
            Some(SiteProcessErrorReason::ZeroDefault),
        ),
        (
            "unknown linked site",
            format!("{linked}[[site_processes.linked.nope.processes]]\nname = \"web\"\ncommand = \"a\"\n"),
            None,
        ),
    ];
    for (label, toml, want) in cases {
        match (site_processes_error(&toml), want) {
            (ConfigError::Core(CoreError::InvalidSiteProcess { reason, .. }), Some(want)) => {
                assert_eq!(reason, want, "{label}");
            }
            (
                ConfigError::Validate {
                    reason: ValidateErrorReason::SiteProcessUnknownSite,
                },
                None,
            ) => {}
            (other, _) => panic!("{label}: unexpected {other:?}"),
        }
    }
    assert!(Config::from_toml(&format!("{linked}[site_process_defaults]\nidle = 3\n")).is_err());
}

#[test]
fn v35_config_migrates_to_v36_unchanged_otherwise() {
    let v35 = "version = 35\ntld = \"test\"\n\n[ports]\nhttp = 8080\nhttps = 8443\n";
    let v36 = v35.replace("version = 35", "version = 36");
    let migrated = Config::from_toml(v35).unwrap();
    assert_eq!(migrated, Config::from_toml(&v36).unwrap());
    assert!(migrated.site_processes.is_empty());
    assert_eq!(
        migrated.site_process_defaults,
        yerd_core::site_process::SiteProcessDefaults::default()
    );
    assert!(migrated.to_toml().unwrap().starts_with("version = 46\n"));
}

#[test]
fn v36_config_migrates_to_v37_unchanged_otherwise() {
    let v36 = "version = 36\ntld = \"test\"\n\n[ports]\nhttp = 8080\nhttps = 8443\n";
    let v37 = v36.replace("version = 36", "version = 37");
    let migrated = Config::from_toml(v36).unwrap();
    assert_eq!(migrated, Config::from_toml(&v37).unwrap());
    assert!(migrated.laravel_rust.is_empty());
    assert!(migrated.to_toml().unwrap().starts_with("version = 46\n"));
}

#[test]
fn v37_config_migrates_to_v38_unchanged_otherwise() {
    let v37 = "version = 37\ntld = \"test\"\n\n[laravel_rust.parked]\n\"/srv/blog\" = 8100\n";
    let v38 = v37.replace("version = 37", "version = 38");
    let migrated = Config::from_toml(v37).unwrap();
    assert_eq!(migrated, Config::from_toml(&v38).unwrap());
    assert!(migrated.laravel_go.is_empty());
    assert_eq!(migrated.laravel_rust.parked["/srv/blog"], 8100);
    assert!(migrated.to_toml().unwrap().starts_with("version = 46\n"));
}

#[test]
fn v38_config_migrates_to_v39_pinned_to_english() {
    let v38 = "version = 38\ntld = \"test\"\n\n[ports]\nhttp = 8080\nhttps = 8443\n";
    let v39 = v38.replace("version = 38\n", "version = 39\nlanguage = \"en\"\n");
    let migrated = Config::from_toml(v38).unwrap();
    assert_eq!(migrated, Config::from_toml(&v39).unwrap());
    assert_eq!(migrated.language, Some(yerd_core::Language::En));
    let s = migrated.to_toml().unwrap();
    assert!(s.starts_with("version = 46\n"));
    assert!(s.contains("language = \"en\"\n"), "got: {s}");
}

#[test]
fn v39_config_migrates_to_v40_with_no_keep() {
    let v39 = "version = 39\ntld = \"test\"\nlanguage = \"fr\"\n";
    let v40 = v39.replace("version = 39", "version = 40");
    let migrated = Config::from_toml(v39).unwrap();
    assert_eq!(migrated, Config::from_toml(&v40).unwrap());
    assert_eq!(migrated.db_snapshot_keep, None);
    let s = migrated.to_toml().unwrap();
    assert!(s.starts_with("version = 46\n"));
    assert!(!s.contains("db_snapshot_keep"), "got: {s}");
}

#[test]
fn v40_config_migrates_to_v41_with_no_web_tools() {
    let v40 = "version = 40\ntld = \"test\"\nlanguage = \"fr\"\n";
    let v41 = v40.replace("version = 40", "version = 41");
    let migrated = Config::from_toml(v40).unwrap();
    assert_eq!(migrated, Config::from_toml(&v41).unwrap());
    assert!(migrated.web_tools.is_empty());
    let s = migrated.to_toml().unwrap();
    assert!(s.starts_with("version = 46\n"));
    assert!(!s.contains("web_tools"), "got: {s}");
}

#[test]
fn web_tools_absent_is_none() {
    let c = Config::from_toml("version = 41\n").unwrap();
    assert_eq!(c.web_tools.adminer.domain, None);
}

#[test]
fn web_tool_domain_round_trips() {
    for sub in ["db", "db.adminer", "adminer"] {
        let mut c = Config::default();
        c.web_tools.adminer.domain = Some(yerd_core::Domain::parse_subpart(sub).unwrap());
        let s = c.to_toml().unwrap();
        assert!(
            s.contains(&format!("[web_tools.adminer]\ndomain = \"{sub}\"\n")),
            "got: {s}"
        );
        assert_eq!(Config::from_toml(&s).unwrap(), c);
    }
}

#[test]
fn web_tool_config_errors() {
    let wildcard = "version = 41\n\n[web_tools.adminer]\ndomain = \"*.db\"\n";
    match Config::from_toml(wildcard) {
        Err(yerd_config::ConfigError::Validate {
            reason: yerd_config::ValidateErrorReason::WebToolWildcardDomain,
        }) => {}
        other => panic!("expected WebToolWildcardDomain, got {other:?}"),
    }
    let unknown_key = "version = 41\n\n[web_tools.adminer]\ndomain = \"db\"\nport = 1\n";
    assert!(matches!(
        Config::from_toml(unknown_key),
        Err(yerd_config::ConfigError::Parse(_))
    ));
    let unknown_tool = "version = 41\n\n[web_tools.phpmyadmin]\ndomain = \"db\"\n";
    assert!(matches!(
        Config::from_toml(unknown_tool),
        Err(yerd_config::ConfigError::Parse(_))
    ));
    let bad_domain = "version = 41\n\n[web_tools.adminer]\ndomain = \"bad domain\"\n";
    assert!(matches!(
        Config::from_toml(bad_domain),
        Err(yerd_config::ConfigError::Core(_))
    ));
}

#[test]
fn v41_config_migrates_to_v42_with_no_lan_ports() {
    let v41 = "version = 41\ntld = \"test\"\ndb_snapshot_keep = 5\n";
    let v42 = v41.replace("version = 41", "version = 42");
    let migrated = Config::from_toml(v41).unwrap();
    assert_eq!(migrated, Config::from_toml(&v42).unwrap());
    assert!(migrated.lan_ports.is_empty());
    let s = migrated.to_toml().unwrap();
    assert!(s.starts_with("version = 46\n"));
    assert!(!s.contains("lan_ports"), "got: {s}");
}

#[test]
fn v44_config_migrates_to_v45_with_empty_external_apps() {
    let v44 = "version = 44\ntld = \"test\"\n";
    let migrated = Config::from_toml(v44).unwrap();
    assert!(migrated.external_apps.is_empty());
    let s = migrated.to_toml().unwrap();
    assert!(s.starts_with("version = 46\n"));
    assert!(!s.contains("external_apps"), "got: {s}");
}

#[test]
fn v45_config_migrates_to_v46_with_no_worktrees() {
    let v45 = "version = 45\ntld = \"test\"\n";
    let migrated = Config::from_toml(v45).unwrap();
    assert_eq!(migrated, Config::from_toml("version = 46\n").unwrap());
    let s = migrated.to_toml().unwrap();
    assert!(s.starts_with("version = 46\n"));
    for key in ["worktree", "scanned_repos"] {
        assert!(!s.contains(key), "{key}: {s}");
    }
}

#[test]
fn worktrees_round_trip() {
    use yerd_config::{WorktreeDatabase, WorktreeDatabaseRef, WorktreeEntry, WorktreeRequest};
    use yerd_core::worktree::deps::WorktreeBuild;
    use yerd_core::worktree::plan::WorktreeDbMode;
    use yerd_core::worktree::{WorktreeAddition, WorktreeLocation, WorktreeState};

    let database = WorktreeDatabaseRef {
        service: "mysql".to_owned(),
        name: "shop_feature_a".to_owned(),
    };
    let ready = WorktreeEntry {
        repo: "/code/shop".to_owned(),
        branch: "feature/a".to_owned(),
        domain: yerd_core::Domain::parse_subpart("feature-a.shop").unwrap(),
        created: true,
        added: [WorktreeAddition::Link, WorktreeAddition::Domain].into(),
        state: WorktreeState::Ready,
        state_before_missing: None,
        failure: None,
        database: Some(database.clone()),
        request: WorktreeRequest::default(),
    };
    let unfinished = WorktreeEntry {
        created: false,
        added: [].into(),
        state: WorktreeState::Missing,
        state_before_missing: Some(WorktreeState::Failed),
        failure: Some("interrupted".to_owned()),
        database: None,
        request: WorktreeRequest {
            db: Some(WorktreeDbMode::CloneBranch("feature/a".to_owned())),
            build: Some(WorktreeBuild::Script("prod".to_owned())),
            migrate: Some(false),
            database_done: true,
            seed_done: true,
        },
        ..ready.clone()
    };
    let mut config = Config::default();
    config.worktree_location = WorktreeLocation::Sibling;
    config.scanned_repos.insert("/code/shop".to_owned());
    config
        .worktrees
        .insert("/code/shop/shop-feature-a".to_owned(), ready);
    config
        .worktrees
        .insert("/code/shop b".to_owned(), unfinished);
    config.worktree_databases.push(WorktreeDatabase {
        database,
        repo: "/code/shop".to_owned(),
        branch: "feature/a".to_owned(),
        complete: true,
    });
    let s = config.to_toml().unwrap();
    assert_eq!(Config::from_toml(&s).unwrap(), config, "{s}");
}

#[test]
fn worktree_validation_table() {
    use yerd_config::ValidateErrorReason as R;
    let entry = |extra: &str| {
        format!("[worktrees.\"/w\"]\nrepo = \"/r\"\nbranch = \"a\"\nstate = \"ready\"\n{extra}")
    };
    let record = |service: &str, name: &str| {
        format!(
            "[[worktree_databases]]\nservice = \"{service}\"\nname = \"{name}\"\nrepo = \"/r\"\nbranch = \"a\"\n"
        )
    };
    let cases = [
        (
            "scanned_repos = [\"shop\"]\n".to_owned(),
            R::WorktreePathNotAbsolute,
        ),
        (
            entry("domain = \"a.shop\"\n").replace("\"/w\"", "\"w\""),
            R::WorktreePathNotAbsolute,
        ),
        (
            entry("domain = \"a.shop\"\n").replace("\"/r\"", "\"r\""),
            R::WorktreePathNotAbsolute,
        ),
        (entry("domain = \"*.shop\"\n"), R::WorktreeWildcardDomain),
        (
            entry("domain = \"a.shop\"\nservice = \"mysql\"\n"),
            R::WorktreeDatabaseIncomplete,
        ),
        (
            entry("domain = \"a.shop\"\nservice = \"mysql\"\ndatabase = \"\"\n"),
            R::WorktreeDatabaseIncomplete,
        ),
        (record("mysql", ""), R::WorktreeDatabaseUnnamed),
        (
            format!("{}{}", record("mysql", "x"), record("mysql", "x")),
            R::WorktreeDatabaseDuplicate,
        ),
    ];
    for (body, want) in cases {
        match Config::from_toml(&format!("version = 46\n{body}")) {
            Err(yerd_config::ConfigError::Validate { reason }) => {
                assert_eq!(reason, want, "{body}");
            }
            other => panic!("expected {want:?} for {body}, got {other:?}"),
        }
    }
    for body in [
        entry("domain = \"a.shop\"\ndb = \"drop\"\n"),
        entry("domain = \"a.shop\"\nbuild = \"script:deploy\"\n"),
        entry("domain = \"a shop\"\n"),
    ] {
        assert!(
            matches!(
                Config::from_toml(&format!("version = 46\n{body}")),
                Err(yerd_config::ConfigError::Core(_))
            ),
            "{body}"
        );
    }
    assert!(matches!(
        Config::from_toml(&format!(
            "version = 46\n{}",
            entry("domain = \"a.shop\"\nport = 1\n")
        )),
        Err(yerd_config::ConfigError::Parse(_))
    ));
}

#[test]
fn worktree_database_without_complete_is_incomplete() {
    let src = "version = 46\n[[worktree_databases]]\nservice = \"mysql\"\nname = \"x\"\nrepo = \"/r\"\nbranch = \"a\"\n";
    let c = Config::from_toml(src).unwrap();
    assert!(!c.worktree_databases[0].complete);
}

#[test]
fn external_apps_round_trip_and_canonicalise_site_keys() {
    let src = "version = 45\n[external_apps.editor]\nkind = \"custom\"\ntarget = \"/Applications/Nova.app\"\nname = \"Nova\"\n[external_apps.terminal]\nkind = \"known\"\nid = \"iterm2\"\n[external_apps.site_editors.\" Blog \"]\nkind = \"known\"\nid = \"zed\"\n[external_apps.site_editors.\" \"]\nkind = \"system\"\n";
    let c = Config::from_toml(src).unwrap();
    assert_eq!(
        c.external_apps.editor,
        Some(yerd_core::AppChoice::Custom {
            target: "/Applications/Nova.app".to_owned(),
            name: "Nova".to_owned(),
        })
    );
    assert_eq!(
        c.external_apps.terminal,
        Some(yerd_core::AppChoice::Known {
            id: "iterm2".to_owned()
        })
    );
    assert_eq!(
        c.external_apps.site_editors.keys().collect::<Vec<_>>(),
        vec!["blog"]
    );
    let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(back, c);
}

#[test]
fn external_apps_reject_unknown_keys_on_every_variant() {
    for entry in [
        "kind = \"system\"\nextra = 1\n",
        "kind = \"known\"\nid = \"zed\"\nextra = 1\n",
        "kind = \"custom\"\ntarget = \"/Applications/Nova.app\"\nname = \"Nova\"\nextra = 1\n",
    ] {
        let src = format!("version = 45\n[external_apps.editor]\n{entry}");
        assert!(
            matches!(
                Config::from_toml(&src),
                Err(yerd_config::ConfigError::Parse(_))
            ),
            "{entry}"
        );
    }
    let unknown_table = "version = 45\n[external_apps]\nbrowser = 1\n";
    assert!(matches!(
        Config::from_toml(unknown_table),
        Err(yerd_config::ConfigError::Parse(_))
    ));
}

#[test]
fn external_apps_invalid_choices_name_the_slot_and_reason() {
    use yerd_core::AppChoiceErrorReason;
    let cases = [
        (
            "[external_apps.terminal]\nkind = \"custom\"\ntarget = \"Applications/Nova.app\"\nname = \"Nova\"\n",
            "external_apps.terminal",
            AppChoiceErrorReason::InvalidTarget,
        ),
        (
            "[external_apps.editor]\nkind = \"custom\"\ntarget = \"/Applications/Nova.app\"\nname = \"\"\n",
            "external_apps.editor",
            AppChoiceErrorReason::EmptyName,
        ),
        (
            "[external_apps.site_editors.blog]\nkind = \"known\"\nid = \"\"\n",
            "external_apps.site_editors.blog",
            AppChoiceErrorReason::EmptyId,
        ),
    ];
    for (table, want_slot, want_reason) in cases {
        let src = format!("version = 45\n{table}");
        match Config::from_toml(&src) {
            Err(yerd_config::ConfigError::InvalidExternalApp { slot, reason }) => {
                assert_eq!((slot.as_str(), reason), (want_slot, want_reason), "{table}");
            }
            other => panic!("{table}: unexpected {other:?}"),
        }
    }
}

#[test]
fn linked_php_is_written_only_when_pinned() {
    let entry = "\n[[linked]]\nname = \"demo\"\ndocument_root = \"/srv/demo\"\nsecure = false\nkind = \"linked\"\n";
    let follows = Config::from_toml(&format!(
        "version = 44\n\n[php]\ndefault = \"8.5\"\n{entry}"
    ))
    .unwrap();
    assert!(!follows.linked[0].php_pinned());
    assert_eq!(follows.linked[0].php(), yerd_core::PhpVersion::new(8, 5));
    assert!(!follows.to_toml().unwrap().contains("php = \"8.5\"\nsecure"));

    let v42 = format!(
        "version = 42\n{}",
        entry.replace("secure", "php = \"8.3\"\nsecure")
    );
    let pinned = Config::from_toml(&v42).unwrap();
    assert!(pinned.linked[0].php_pinned());
    assert_eq!(
        Config::from_toml(&pinned.to_toml().unwrap()).unwrap(),
        pinned
    );
}

fn linked_site(name: &str) -> yerd_core::Site {
    yerd_core::Site::linked(
        name,
        std::path::PathBuf::from(format!("/srv/{name}")),
        yerd_core::PhpVersion::new(8, 3),
    )
    .unwrap()
}

#[test]
fn lan_ports_round_trip() {
    let mut c = Config::default();
    c.linked.push(linked_site("api"));
    c.lan_ports.linked.insert("api".to_owned(), 7400);
    c.lan_ports.parked.insert("/srv/shop".to_owned(), 7401);
    let s = c.to_toml().unwrap();
    assert!(s.contains("[lan_ports.linked]\napi = 7400\n"), "got: {s}");
    assert_eq!(Config::from_toml(&s).unwrap(), c);
}

#[test]
fn invalid_lan_ports_are_rejected() {
    use yerd_config::ValidateErrorReason as R;
    let cases: [(&str, &str, R); 9] = [
        (
            "default mail port",
            "[lan_ports.parked]\n\"/srv/a\" = 2525\n",
            R::LanPortConflict,
        ),
        (
            "default dumps port",
            "[lan_ports.parked]\n\"/srv/a\" = 2304\n",
            R::LanPortConflict,
        ),
        (
            "explicit service port",
            "[services.redis]\nport = 7402\n\n[lan_ports.parked]\n\"/srv/a\" = 7402\n",
            R::LanPortConflict,
        ),
        (
            "unknown linked site",
            "[lan_ports.linked]\nghost = 7400\n",
            R::LanPortUnknownSite,
        ),
        (
            "privileged",
            "[lan_ports.parked]\n\"/srv/a\" = 80\n",
            R::LanPortPrivileged,
        ),
        (
            "duplicate",
            "[lan_ports.parked]\n\"/srv/a\" = 7400\n\"/srv/b\" = 7400\n",
            R::LanPortDuplicate,
        ),
        (
            "rootless web port",
            "[lan_ports.parked]\n\"/srv/a\" = 8080\n",
            R::LanPortConflict,
        ),
        (
            "remote-setup port",
            "[lan_ports.parked]\n\"/srv/a\" = 7073\n",
            R::LanPortConflict,
        ),
        (
            "app port",
            "[laravel_rust.parked]\n\"/srv/b\" = 8100\n\n[lan_ports.parked]\n\"/srv/a\" = 8100\n",
            R::LanPortConflict,
        ),
    ];
    for (label, tables, want) in cases {
        let toml = format!("version = 42\n\n{tables}");
        match Config::from_toml(&toml) {
            Err(yerd_config::ConfigError::Validate { reason }) => {
                assert_eq!(reason, want, "{label}");
            }
            other => panic!("{label}: expected {want:?}, got {other:?}"),
        }
    }
}

#[test]
fn db_snapshot_keep_round_trips() {
    for keep in [1, 10, 250] {
        let mut c = Config::default();
        c.db_snapshot_keep = Some(keep);
        let s = c.to_toml().unwrap();
        assert!(
            s.contains(&format!("db_snapshot_keep = {keep}\n")),
            "got: {s}"
        );
        assert_eq!(Config::from_toml(&s).unwrap(), c);
    }
}

#[test]
fn zero_db_snapshot_keep_is_rejected() {
    match Config::from_toml("version = 40\ndb_snapshot_keep = 0\n") {
        Err(yerd_config::ConfigError::Validate {
            reason: yerd_config::ValidateErrorReason::DbSnapshotKeepZero,
        }) => {}
        other => panic!("expected DbSnapshotKeepZero, got {other:?}"),
    }
}

#[test]
fn language_round_trips_for_every_value() {
    for language in yerd_core::Language::ALL {
        let mut c = Config::default();
        c.language = Some(language);
        let s = c.to_toml().unwrap();
        assert!(
            s.contains(&format!("language = \"{}\"\n", language.as_str())),
            "got: {s}"
        );
        assert_eq!(Config::from_toml(&s).unwrap(), c);
    }
}

#[test]
fn unknown_language_value_is_a_parse_error() {
    let text = "version = 39\nlanguage = \"it\"\n";
    assert!(Config::from_toml(text).is_err());
}

const LARAVEL_GO: &str = r#"
version = 38

[[linked]]
name = "app"
document_root = "/srv/app"
php = "8.3"
secure = false
kind = "linked"

[laravel_rust.parked]
"/srv/blog" = 8100

[laravel_go.linked]
app = 8101

[laravel_go.parked]
"/srv/shop" = 8102
"#;

#[test]
fn laravel_go_round_trip_linked_and_parked() {
    let parsed = Config::from_toml(LARAVEL_GO).unwrap();
    assert_eq!(parsed.laravel_go.linked["app"], 8101);
    assert_eq!(parsed.laravel_go.parked["/srv/shop"], 8102);
    assert_eq!(parsed.laravel_rust.parked["/srv/blog"], 8100);
    let s = parsed.to_toml().unwrap();
    assert_eq!(Config::from_toml(&s).unwrap(), parsed);
}

#[test]
fn laravel_go_validation_errors() {
    use yerd_config::{ConfigError, ValidateErrorReason};
    let cases: [(&str, String, ValidateErrorReason); 5] = [
        (
            "go and go share a port",
            LARAVEL_GO.replace("= 8102", "= 8101"),
            ValidateErrorReason::LaravelGoDuplicatePort,
        ),
        (
            "go shares a port with rust",
            LARAVEL_GO.replace("= 8102", "= 8100"),
            ValidateErrorReason::LaravelGoDuplicatePort,
        ),
        (
            "zero port",
            LARAVEL_GO.replace("= 8102", "= 0"),
            ValidateErrorReason::LaravelGoPortZero,
        ),
        (
            "unknown linked site",
            LARAVEL_GO.replace("app = 8101", "nope = 8101"),
            ValidateErrorReason::LaravelGoUnknownSite,
        ),
        (
            "rust duplicate still reports rust",
            format!("{LARAVEL_GO}\n[laravel_rust.linked]\napp = 8100\n"),
            ValidateErrorReason::LaravelRustDuplicatePort,
        ),
    ];
    for (label, toml, want) in cases {
        match Config::from_toml(&toml) {
            Err(ConfigError::Validate { reason }) => assert_eq!(reason, want, "{label}"),
            other => panic!("{label}: unexpected {other:?}"),
        }
    }
    assert!(Config::from_toml(&format!("{LARAVEL_GO}\n[laravel_go.other]\nx = 1\n")).is_err());
}

const LARAVEL_RUST: &str = r#"
version = 37

[[linked]]
name = "app"
document_root = "/srv/app"
php = "8.3"
secure = false
kind = "linked"

[laravel_rust.linked]
app = 8100

[laravel_rust.parked]
"/srv/blog" = 8101
"#;

#[test]
fn laravel_rust_round_trip_linked_and_parked() {
    let parsed = Config::from_toml(LARAVEL_RUST).unwrap();
    assert_eq!(parsed.laravel_rust.linked["app"], 8100);
    assert_eq!(parsed.laravel_rust.parked["/srv/blog"], 8101);
    let s = parsed.to_toml().unwrap();
    assert_eq!(Config::from_toml(&s).unwrap(), parsed);
}

#[test]
fn laravel_rust_validation_errors() {
    use yerd_config::{ConfigError, ValidateErrorReason};
    let cases: [(&str, String, ValidateErrorReason); 4] = [
        (
            "duplicate port across maps",
            LARAVEL_RUST.replace("= 8101", "= 8100"),
            ValidateErrorReason::LaravelRustDuplicatePort,
        ),
        (
            "duplicate port within parked",
            format!("{LARAVEL_RUST}\"/srv/other\" = 8101\n"),
            ValidateErrorReason::LaravelRustDuplicatePort,
        ),
        (
            "zero port",
            LARAVEL_RUST.replace("= 8101", "= 0"),
            ValidateErrorReason::LaravelRustPortZero,
        ),
        (
            "unknown linked site",
            LARAVEL_RUST.replace("app = 8100", "nope = 8100"),
            ValidateErrorReason::LaravelRustUnknownSite,
        ),
    ];
    for (label, toml, want) in cases {
        match Config::from_toml(&toml) {
            Err(ConfigError::Validate { reason }) => assert_eq!(reason, want, "{label}"),
            other => panic!("{label}: unexpected {other:?}"),
        }
    }
    assert!(Config::from_toml(&format!("{LARAVEL_RUST}\n[laravel_rust.other]\nx = 1\n")).is_err());
}

#[test]
fn insights_sites_and_thresholds_round_trip() {
    let mut c = Config::default();
    c.insights.sites.insert("api".to_string());
    c.insights.sites.insert("blog".to_string());
    c.insights.thresholds.duplicate_min = 3;
    c.insights.thresholds.max_queries = 80;
    c.validate().unwrap();
    let s = c.to_toml().unwrap();
    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, c);
}

#[test]
fn a_secondary_port_equal_to_the_explicit_port_is_rejected() {
    let toml = |secondary: u16| {
        format!(
            "version = 44\n[services.clickhouse]\nversion = \"26.8\"\nport = 8123\nsecondary_port = {secondary}\n"
        )
    };
    match Config::from_toml(&toml(8123)) {
        Err(yerd_config::ConfigError::Validate {
            reason: yerd_config::ValidateErrorReason::ServiceSecondaryPortEqualsPort,
        }) => {}
        other => panic!("expected ServiceSecondaryPortEqualsPort, got {other:?}"),
    }
    let ok = Config::from_toml(&toml(9001)).unwrap();
    let inst = ok.services.instances.get("clickhouse").unwrap();
    assert_eq!((inst.port, inst.secondary_port), (Some(8123), Some(9001)));
}

#[test]
fn a_zero_secondary_port_is_rejected() {
    let toml = "version = 44\n[services.clickhouse]\nversion = \"26.8\"\nsecondary_port = 0\n";
    match Config::from_toml(toml) {
        Err(yerd_config::ConfigError::Validate {
            reason: yerd_config::ValidateErrorReason::ServiceSecondaryPortZero,
        }) => {}
        other => panic!("expected ServiceSecondaryPortZero, got {other:?}"),
    }
}
