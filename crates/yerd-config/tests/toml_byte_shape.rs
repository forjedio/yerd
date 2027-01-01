//! Structural goldens and spot-check substring assertions on the TOML the
//! serialiser emits. Tests are chosen so they survive `to_string_pretty`'s
//! line-break and table-ordering choices.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::collections::BTreeSet;

use yerd_config::{Config, ServiceInstance, SiteOverride};
use yerd_core::{PhpVersion, ResponseHeader, RouteRule, Site, Tld};

fn populated() -> Config {
    let mut c = Config::default();
    c.tld = Tld::new("test").unwrap();
    c.ports.http = 8080;
    c.ports.https = 8443;
    c.php.default = PhpVersion::new(8, 2);
    c.parked.paths.insert("docroot-a".to_string());
    c.parked.paths.insert("docroot-b".to_string());
    let mut site = Site::linked("api", "docroot", PhpVersion::new(8, 3)).unwrap();
    site.set_secure(true);
    c.linked.push(site);
    c.overrides.insert(
        "docroot-a/blog".to_string(),
        SiteOverride {
            php: Some(PhpVersion::new(8, 4)),
            secure: Some(true),
            web_root: None,
            wp_auto_login: None,
            wp_auto_login_user: None,
            front_controller: None,
        },
    );
    c.services
        .instances
        .insert("mysql".to_string(), ServiceInstance::default());
    c.services.instances.insert(
        "redis".to_string(),
        ServiceInstance {
            version: Some("8".to_string()),
            port: Some(6380),
            ..ServiceInstance::default()
        },
    );
    c
}

#[test]
fn default_config_starts_with_version_line() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        s.starts_with("version = 46\n"),
        "expected first line `version = 46`; got: {s}"
    );
}

#[test]
fn default_config_omits_lan_ports() {
    let s = Config::default().to_toml().unwrap();
    assert!(!s.contains("lan_ports"), "got: {s}");
}

#[test]
fn lan_ports_table_is_emitted_last() {
    let mut c = Config::default();
    c.lan_ports.parked.insert("/srv/shop".to_owned(), 7401);
    let s = c.to_toml().unwrap();
    let default = Config::default().to_toml().unwrap();
    assert_eq!(
        s,
        format!("{default}\n[lan_ports.parked]\n\"/srv/shop\" = 7401\n"),
    );
}

fn populated_external_apps() -> Config {
    let mut c = Config::default();
    c.external_apps.editor = Some(yerd_core::AppChoice::Known {
        id: "phpstorm".to_owned(),
    });
    c.external_apps.terminal = Some(yerd_core::AppChoice::Custom {
        target: "/Applications/Ghostty.app".to_owned(),
        name: "Ghostty".to_owned(),
    });
    c.external_apps
        .site_editors
        .insert("blog".to_owned(), yerd_core::AppChoice::System);
    c
}

#[test]
fn default_config_omits_worktrees() {
    let s = Config::default().to_toml().unwrap();
    for key in ["worktree", "scanned_repos"] {
        assert!(!s.contains(key), "{key}: {s}");
    }
}

#[test]
fn worktree_scalars_precede_the_tables() {
    let mut c = Config::default();
    c.worktree_location = yerd_core::worktree::WorktreeLocation::Sibling;
    c.scanned_repos.insert("/code/shop".to_owned());
    let s = c.to_toml().unwrap();
    let added = "worktree_location = \"sibling\"\nscanned_repos = [\"/code/shop\"]\n";
    let at = s.find(added).expect("keys present");
    assert!(at < s.find("\n[").unwrap(), "got: {s}");
    assert_eq!(s.replace(added, ""), Config::default().to_toml().unwrap());
}

#[test]
fn worktree_tables_are_emitted_last() {
    use yerd_config::{WorktreeDatabase, WorktreeDatabaseRef, WorktreeEntry, WorktreeRequest};
    use yerd_core::worktree::{WorktreeAddition, WorktreeState};
    let database = WorktreeDatabaseRef {
        service: "mysql".to_owned(),
        name: "shop_a".to_owned(),
    };
    let mut c = Config::default();
    c.worktrees.insert(
        "/code/shop/shop-a".to_owned(),
        WorktreeEntry {
            repo: "/code/shop".to_owned(),
            branch: "a".to_owned(),
            domain: yerd_core::Domain::parse_subpart("a.shop").unwrap(),
            created: true,
            added: [
                WorktreeAddition::Link,
                WorktreeAddition::Domain,
                WorktreeAddition::Primary,
            ]
            .into(),
            state: WorktreeState::Failed,
            state_before_missing: None,
            failure: Some("interrupted".to_owned()),
            database: Some(database.clone()),
            request: WorktreeRequest {
                db: Some(yerd_core::worktree::plan::WorktreeDbMode::CloneMain),
                build: Some(yerd_core::worktree::deps::WorktreeBuild::Skip),
                migrate: Some(true),
                database_done: true,
                seed_done: false,
            },
        },
    );
    c.worktree_databases.push(WorktreeDatabase {
        database,
        repo: "/code/shop".to_owned(),
        branch: "a".to_owned(),
        complete: false,
    });
    let default = Config::default().to_toml().unwrap();
    let want = r#"
[worktrees."/code/shop/shop-a"]
repo = "/code/shop"
branch = "a"
domain = "a.shop"
created = true
added = [
    "link",
    "domain",
    "primary",
]
state = "failed"
failure = "interrupted"
service = "mysql"
database = "shop_a"
db = "clone-main"
build = "skip"
migrate = true
database_done = true

[[worktree_databases]]
service = "mysql"
name = "shop_a"
repo = "/code/shop"
branch = "a"
complete = false
"#;
    assert_eq!(c.to_toml().unwrap(), format!("{default}{want}"));
}

#[test]
fn default_config_omits_external_apps() {
    let s = Config::default().to_toml().unwrap();
    assert!(!s.contains("external_apps"), "got: {s}");
}

#[test]
fn external_apps_table_is_emitted_last_as_nested_tables() {
    let s = populated_external_apps().to_toml().unwrap();
    let default = Config::default().to_toml().unwrap();
    assert_eq!(
        s,
        format!(
            "{default}\n[external_apps.editor]\nkind = \"known\"\nid = \"phpstorm\"\n\n[external_apps.terminal]\nkind = \"custom\"\ntarget = \"/Applications/Ghostty.app\"\nname = \"Ghostty\"\n\n[external_apps.site_editors.blog]\nkind = \"system\"\n"
        ),
    );
    assert_eq!(Config::from_toml(&s).unwrap(), populated_external_apps());
}

#[test]
fn default_config_emits_dns_port_scalar_before_tables() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        s.contains("dns_port = 1053\n"),
        "expected `dns_port = 1053` scalar; got: {s}"
    );
    let dns_at = s.find("dns_port = ").expect("dns_port present");
    let first_table = s.find("\n[").expect("at least one table");
    assert!(dns_at < first_table, "dns_port must precede tables in: {s}");
    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back.dns_port, 1053);
}

#[test]
fn dns_port_zero_round_trips() {
    let mut c = Config::default();
    c.dns_port = 0;
    let back = Config::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(back.dns_port, 0);
}

#[test]
fn default_config_emits_symlink_protection_scalar_before_tables() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        s.contains("symlink_protection = true\n"),
        "expected `symlink_protection = true` scalar; got: {s}"
    );
    let at = s.find("symlink_protection = ").expect("scalar present");
    let first_table = s.find("\n[").expect("at least one table");
    assert!(
        at < first_table,
        "symlink_protection must precede tables in: {s}"
    );
}

#[test]
fn symlink_protection_false_round_trips() {
    let mut c = Config::default();
    c.symlink_protection = false;
    let s = c.to_toml().unwrap();
    assert!(s.contains("symlink_protection = false\n"), "got: {s}");
    let back = Config::from_toml(&s).unwrap();
    assert!(!back.symlink_protection);
}

#[test]
fn default_config_emits_mcp_enabled_scalar_before_tables() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        s.contains("mcp_enabled = false\n"),
        "expected `mcp_enabled = false` scalar; got: {s}"
    );
    let at = s.find("mcp_enabled = ").expect("scalar present");
    let first_table = s.find("\n[").expect("at least one table");
    assert!(at < first_table, "mcp_enabled must precede tables in: {s}");
}

#[test]
fn mcp_enabled_true_round_trips() {
    let mut c = Config::default();
    c.mcp_enabled = true;
    let s = c.to_toml().unwrap();
    assert!(s.contains("mcp_enabled = true\n"), "got: {s}");
    let back = Config::from_toml(&s).unwrap();
    assert!(back.mcp_enabled);
}

#[test]
fn default_config_omits_language() {
    let s = Config::default().to_toml().unwrap();
    assert!(!s.contains("language"), "got: {s}");
}

#[test]
fn seeded_language_is_a_scalar_before_tables() {
    let mut c = Config::default();
    c.language = Some(yerd_core::Language::Fr);
    let s = c.to_toml().unwrap();
    assert!(s.contains("language = \"fr\"\n"), "got: {s}");
    let at = s.find("language = ").expect("scalar present");
    let first_table = s.find("\n[").expect("at least one table");
    assert!(at < first_table, "language must precede tables in: {s}");
}

#[test]
fn default_config_omits_web_tools() {
    let s = Config::default().to_toml().unwrap();
    assert!(!s.contains("web_tools"), "got: {s}");
}

#[test]
fn web_tools_table_is_appended_last() {
    let mut c = Config::default();
    c.web_tools.adminer.domain = Some(yerd_core::Domain::parse_subpart("db").unwrap());
    let s = c.to_toml().unwrap();
    let default = Config::default().to_toml().unwrap();
    assert_eq!(
        s,
        format!("{default}\n[web_tools.adminer]\ndomain = \"db\"\n")
    );
}

#[test]
fn default_config_omits_db_snapshot_keep() {
    let s = Config::default().to_toml().unwrap();
    assert!(!s.contains("db_snapshot_keep"), "got: {s}");
}

#[test]
fn db_snapshot_keep_is_a_scalar_before_tables() {
    let mut c = Config::default();
    c.db_snapshot_keep = Some(5);
    let s = c.to_toml().unwrap();
    assert!(s.contains("\ndb_snapshot_keep = 5\n"), "got: {s}");
    let at = s.find("db_snapshot_keep = ").expect("scalar present");
    let first_table = s.find("\n[").expect("at least one table");
    assert!(
        at < first_table,
        "db_snapshot_keep must precede tables in: {s}"
    );
    let default = Config::default().to_toml().unwrap();
    assert_eq!(s.replace("db_snapshot_keep = 5\n", ""), default);
}

#[test]
fn default_config_emits_lan_enabled_scalar_before_tables() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        s.contains("lan_enabled = false\n"),
        "expected `lan_enabled = false` scalar; got: {s}"
    );
    let at = s.find("lan_enabled = ").expect("scalar present");
    let first_table = s.find("\n[").expect("at least one table");
    assert!(at < first_table, "lan_enabled must precede tables in: {s}");
}

#[test]
fn default_config_emits_lan_setup_port_scalar_before_tables() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        s.contains("lan_setup_port = 7073\n"),
        "expected `lan_setup_port = 7073` scalar; got: {s}"
    );
    let at = s.find("lan_setup_port = ").expect("scalar present");
    let first_table = s.find("\n[").expect("at least one table");
    assert!(
        at < first_table,
        "lan_setup_port must precede tables in: {s}"
    );
}

#[test]
fn lan_enabled_true_round_trips() {
    let mut c = Config::default();
    c.lan_enabled = true;
    let s = c.to_toml().unwrap();
    assert!(s.contains("lan_enabled = true\n"), "got: {s}");
    let back = Config::from_toml(&s).unwrap();
    assert!(back.lan_enabled);
}

#[test]
fn default_config_contains_each_section_header() {
    let s = Config::default().to_toml().unwrap();
    for header in ["\n[ports]\n", "\n[php]\n", "\n[parked]\n"] {
        assert!(
            s.contains(header),
            "missing section header `{header}` in: {s}"
        );
    }
    assert!(
        !s.contains("[services"),
        "default config must omit the services table; got: {s}"
    );
}

#[test]
fn populated_config_uses_double_bracket_linked_form() {
    let s = populated().to_toml().unwrap();
    assert!(
        s.contains("\n[[linked]]\n"),
        "missing `[[linked]]` header in: {s}"
    );
}

#[test]
fn linked_block_writes_php_only_when_pinned() {
    let cases: &[(bool, &str)] = &[
        (
            true,
            "[[linked]]\nname = \"api\"\ndocument_root = \"docroot\"\nphp = \"8.3\"\nsecure = false\nkind = \"linked\"\n",
        ),
        (
            false,
            "[[linked]]\nname = \"api\"\ndocument_root = \"docroot\"\nsecure = false\nkind = \"linked\"\n",
        ),
    ];
    for (pinned, want) in cases {
        let mut c = Config::default();
        let mut site = Site::linked("api", "docroot", PhpVersion::new(8, 3)).unwrap();
        site.set_php_pinned(*pinned);
        c.linked.push(site);
        let s = c.to_toml().unwrap();
        assert!(s.contains(want), "pinned={pinned}: {s}");
    }
}

#[test]
fn populated_config_uses_double_bracket_override_form() {
    let s = populated().to_toml().unwrap();
    assert!(
        s.contains("\n[[overrides]]\n"),
        "missing `[[overrides]]` header in: {s}"
    );
    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back.overrides, populated().overrides);
}

#[test]
fn empty_overrides_emit_no_table() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        !s.contains("[[overrides]]"),
        "empty overrides must omit the table; got: {s}"
    );
}

#[test]
fn default_config_emits_no_mail_table() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        !s.contains("[mail]"),
        "default mail section must omit the table; got: {s}"
    );
}

#[test]
fn override_with_only_php_omits_secure_key() {
    let mut c = Config::default();
    c.overrides.insert(
        "/srv/blog".to_string(),
        SiteOverride {
            php: Some(PhpVersion::new(8, 4)),
            secure: None,
            web_root: None,
            wp_auto_login: None,
            wp_auto_login_user: None,
            front_controller: None,
        },
    );
    let s = c.to_toml().unwrap();
    let v: toml::Value = toml::from_str(&s).unwrap();
    let table = &v.get("overrides").expect("override array")[0];
    assert!(table.get("php").is_some(), "php should be present: {s}");
    assert!(
        table.get("secure").is_none(),
        "secure should be omitted when None: {s}"
    );
}

#[test]
fn parked_paths_emitted_in_lex_order() {
    let mut c = Config::default();
    c.parked.paths.insert("b".to_string());
    c.parked.paths.insert("a".to_string());
    let s = c.to_toml().unwrap();
    let back = Config::from_toml(&s).unwrap();
    let got: Vec<&String> = back.parked.paths.iter().collect();
    assert_eq!(got, vec![&"a".to_string(), &"b".to_string()]);
}

#[test]
fn services_tables_emitted_in_lex_order_and_round_trip() {
    let mut c = Config::default();
    c.services
        .instances
        .insert("redis".to_string(), ServiceInstance::default());
    c.services
        .instances
        .insert("mysql".to_string(), ServiceInstance::default());
    let s = c.to_toml().unwrap();
    let mysql_at = s.find("[services.mysql]").expect("mysql table present");
    let redis_at = s.find("[services.redis]").expect("redis table present");
    assert!(
        mysql_at < redis_at,
        "services tables must be lex-ordered: {s}"
    );
    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, c);
}

#[test]
fn service_instance_wire_shape_is_per_service_table() {
    let mut c = Config::default();
    c.services.instances.insert(
        "redis".to_string(),
        ServiceInstance {
            version: Some("8".to_string()),
            port: Some(6380),
            ..ServiceInstance::default()
        },
    );
    let s = c.to_toml().unwrap();
    let v: toml::Value = toml::from_str(&s).unwrap();
    let redis = v
        .get("services")
        .and_then(|x| x.get("redis"))
        .and_then(|x| x.as_table())
        .unwrap_or_else(|| panic!("missing [services.redis] table in: {s}"));
    assert_eq!(redis.get("enabled"), Some(&toml::Value::Boolean(true)));
    assert_eq!(redis.get("version"), Some(&toml::Value::String("8".into())));
    assert_eq!(redis.get("port"), Some(&toml::Value::Integer(6380)));
    let mut c2 = Config::default();
    c2.services
        .instances
        .insert("mysql".to_string(), ServiceInstance::default());
    let s2 = c2.to_toml().unwrap();
    let v2: toml::Value = toml::from_str(&s2).unwrap();
    let mysql = v2
        .get("services")
        .and_then(|x| x.get("mysql"))
        .and_then(|x| x.as_table())
        .expect("expected [services.mysql] table");
    assert!(
        mysql.get("version").is_none(),
        "unset version must be omitted: {s2}"
    );
    assert!(
        mysql.get("port").is_none(),
        "unset port must be omitted: {s2}"
    );
    assert_eq!(mysql.get("enabled"), Some(&toml::Value::Boolean(true)));
}

#[test]
fn service_overrides_emit_a_sub_table_only_when_set() {
    let mut c = Config::default();
    c.services.instances.insert(
        "mysql".to_string(),
        ServiceInstance {
            overrides: std::collections::BTreeMap::from([(
                "max_connections".to_string(),
                "500".to_string(),
            )]),
            ..ServiceInstance::default()
        },
    );
    c.services
        .instances
        .insert("redis".to_string(), ServiceInstance::default());
    let s = c.to_toml().unwrap();
    assert!(
        s.contains("[services.mysql.overrides]"),
        "expected a mysql overrides sub-table; got: {s}"
    );
    assert!(
        !s.contains("[services.redis.overrides]"),
        "an empty overrides map must emit no sub-table; got: {s}"
    );
    let v: toml::Value = toml::from_str(&s).unwrap();
    let overrides = v
        .get("services")
        .and_then(|x| x.get("mysql"))
        .and_then(|x| x.get("overrides"))
        .and_then(toml::Value::as_table)
        .unwrap_or_else(|| panic!("missing [services.mysql.overrides] table in: {s}"));
    assert_eq!(
        overrides.get("max_connections"),
        Some(&toml::Value::String("500".into()))
    );
}

#[test]
fn structural_round_trip_matches_input() {
    let parsed = Config::from_toml(
        r#"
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

[services]
enabled = ["mysql", "redis"]
"#,
    )
    .unwrap();
    let s = parsed.to_toml().unwrap();
    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, parsed);
}

#[test]
fn default_config_emits_seeded_php_settings_subtable() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        s.contains("[php.settings]"),
        "default settings must emit the table; got: {s}"
    );
    assert!(
        s.contains("memory_limit = \"512M\""),
        "default settings must include memory_limit; got: {s}"
    );
}

#[test]
fn cleared_php_settings_emit_no_subtable() {
    let mut c = Config::default();
    c.php.settings.clear();
    let s = c.to_toml().unwrap();
    assert!(
        !s.contains("[php.settings]"),
        "empty settings must omit the table; got: {s}"
    );
}

#[test]
fn populated_php_settings_emit_subtable_after_default_and_round_trip() {
    let mut c = Config::default();
    c.php
        .settings
        .insert("memory_limit".to_string(), "512M".to_string());
    c.php
        .settings
        .insert("display_errors".to_string(), "On".to_string());
    let s = c.to_toml().unwrap();

    let php_at = s.find("\n[php]\n").expect("[php] table present");
    let settings_at = s.find("[php.settings]").expect("[php.settings] present");
    assert!(
        php_at < settings_at,
        "default scalar must precede [php.settings]; got: {s}"
    );

    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, c);
    assert_eq!(
        back.php.settings.get("memory_limit").map(String::as_str),
        Some("512M")
    );
}

#[test]
fn default_config_emits_no_version_settings_or_directives_tables() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        !s.contains("[php.version_settings"),
        "default config must omit version_settings; got: {s}"
    );
    assert!(
        !s.contains("[php.directives"),
        "default config must omit directives; got: {s}"
    );
    assert!(
        !s.contains("[php.pool"),
        "default config must omit pool; got: {s}"
    );
    assert!(
        !s.contains("xdebug"),
        "default config must omit xdebug; got: {s}"
    );
}

#[test]
fn populated_version_settings_and_directives_emit_between_settings_and_extensions() {
    let mut c = Config::default();
    let v83 = PhpVersion::new(8, 3);
    c.php.version_settings.insert(
        v83,
        std::collections::BTreeMap::from([("memory_limit".to_string(), "1G".to_string())]),
    );
    c.php.directives.insert(
        v83,
        std::collections::BTreeMap::from([("xdebug.mode".to_string(), "debug".to_string())]),
    );
    c.php.extensions.insert(
        v83,
        vec![yerd_config::ExtEntry {
            name: "xdebug".to_string(),
            path: "/a/xdebug.so".to_string(),
            zend: true,
        }],
    );
    let s = c.to_toml().unwrap();

    assert!(
        s.contains("[php.version_settings.\"8.3\"]"),
        "missing version_settings table; got: {s}"
    );
    assert!(
        s.contains("[php.directives.\"8.3\"]"),
        "missing directives table; got: {s}"
    );
    assert!(s.contains("memory_limit = \"1G\""), "got: {s}");
    assert!(s.contains("\"xdebug.mode\" = \"debug\""), "got: {s}");

    let settings_at = s.find("[php.settings]").expect("[php.settings] present");
    let vs_at = s
        .find("[php.version_settings.")
        .expect("version_settings present");
    let dir_at = s.find("[php.directives.").expect("directives present");
    let ext_at = s.find("[[php.extensions.").expect("extensions present");
    assert!(
        settings_at < vs_at && vs_at < dir_at && dir_at < ext_at,
        "expected settings < version_settings < directives < extensions; got: {s}"
    );

    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, c);
}

#[test]
fn populated_pool_emits_between_directives_and_extensions() {
    let mut c = Config::default();
    let v84 = PhpVersion::new(8, 4);
    c.php.directives.insert(
        v84,
        std::collections::BTreeMap::from([("xdebug.mode".to_string(), "debug".to_string())]),
    );
    c.php.pool.insert(
        v84,
        std::collections::BTreeMap::from([("max_children".to_string(), "32".to_string())]),
    );
    c.php.extensions.insert(
        v84,
        vec![yerd_config::ExtEntry {
            name: "xdebug".to_string(),
            path: "/a/xdebug.so".to_string(),
            zend: true,
        }],
    );
    let s = c.to_toml().unwrap();

    assert!(
        s.contains("[php.pool.\"8.4\"]"),
        "missing pool table; got: {s}"
    );
    assert!(s.contains("max_children = \"32\""), "got: {s}");

    let dir_at = s.find("[php.directives.").expect("directives present");
    let pool_at = s.find("[php.pool.").expect("pool present");
    let ext_at = s.find("[[php.extensions.").expect("extensions present");
    assert!(
        dir_at < pool_at && pool_at < ext_at,
        "expected directives < pool < extensions; got: {s}"
    );

    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, c);
}

#[test]
fn default_config_emits_no_groups_table() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        !s.contains("[groups]"),
        "default config must omit the groups table; got: {s}"
    );
}

#[test]
fn populated_groups_section_emits_after_defaults_and_round_trips() {
    let mut c = Config::default();
    c.groups.order.push("Blog".to_string());
    c.groups.order.push("Shop".to_string());
    c.groups
        .members
        .insert("api".to_string(), "Blog".to_string());
    let s = c.to_toml().unwrap();

    let php_at = s.find("\n[php]\n").expect("[php] table present");
    let groups_at = s.find("\n[groups]\n").expect("[groups] table present");
    assert!(
        php_at < groups_at,
        "existing tables must precede the trailing [groups] region; got: {s}"
    );
    assert!(
        s.contains("[groups.members]"),
        "membership must emit a subtable; got: {s}"
    );

    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, c);
}

#[test]
fn default_config_emits_no_route_rules_table() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        !s.contains("[route_rules"),
        "default config must omit the route_rules table; got: {s}"
    );
}

#[test]
fn populated_route_rules_section_emits_after_defaults_and_round_trips() {
    let mut c = Config::default();
    c.linked
        .push(Site::linked("api", "docroot", PhpVersion::new(8, 3)).unwrap());
    c.route_rules.linked.insert(
        "api".to_string(),
        vec![RouteRule::new("/api", "api/index.php").unwrap()],
    );
    c.route_rules.parked.insert(
        "docroot-a".to_string(),
        vec![RouteRule::new("/", "index.html").unwrap()],
    );
    let s = c.to_toml().unwrap();

    let php_at = s.find("\n[php]\n").expect("[php] table present");
    let routes_at = s
        .find("[route_rules")
        .expect("[route_rules] region present");
    assert!(
        php_at < routes_at,
        "existing tables must precede the trailing [route_rules] region; got: {s}"
    );
    assert!(
        s.contains("target = \"api/index.php\""),
        "the target must emit as a plain relative path; got: {s}"
    );

    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, c);
    c.validate().unwrap();
}

#[test]
fn default_config_emits_no_response_headers_table() {
    let s = Config::default().to_toml().unwrap();
    assert!(
        !s.contains("[response_headers"),
        "default config must omit the response_headers table; got: {s}"
    );
}

#[test]
fn populated_response_headers_section_emits_after_route_rules_and_round_trips() {
    let mut c = Config::default();
    c.linked
        .push(Site::linked("api", "docroot", PhpVersion::new(8, 3)).unwrap());
    c.route_rules.linked.insert(
        "api".to_string(),
        vec![RouteRule::new("/api", "api/index.php").unwrap()],
    );
    c.response_headers.linked.insert(
        "api".to_string(),
        vec![ResponseHeader::new("Access-Control-Allow-Origin", "https://app.test").unwrap()],
    );
    c.response_headers.parked.insert(
        "docroot-a".to_string(),
        vec![ResponseHeader::new("X-Frame-Options", "DENY").unwrap()],
    );
    let s = c.to_toml().unwrap();

    let php_at = s.find("\n[php]\n").expect("[php] table present");
    let routes_at = s
        .find("[route_rules")
        .expect("[route_rules] region present");
    let headers_at = s
        .find("[response_headers")
        .expect("[response_headers] region present");
    assert!(
        php_at < headers_at && routes_at < headers_at,
        "[response_headers] must trail [php] and [route_rules]; got: {s}"
    );
    assert!(
        s.contains("name = \"Access-Control-Allow-Origin\"\nvalue = \"https://app.test\""),
        "a header must emit as a name/value pair; got: {s}"
    );

    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, c);
    c.validate().unwrap();
}

#[test]
fn proxy_response_headers_emit_after_site_headers_and_round_trip() {
    let mut c = Config::default();
    c.linked
        .push(Site::linked("api", "docroot", PhpVersion::new(8, 3)).unwrap());
    c.proxies.push(
        yerd_core::ProxySite::new(
            "reverb",
            yerd_core::UpstreamTarget::from_url_str("http://127.0.0.1:8080").unwrap(),
        )
        .unwrap(),
    );
    c.response_headers.linked.insert(
        "api".to_string(),
        vec![ResponseHeader::new("X-Frame-Options", "DENY").unwrap()],
    );
    c.response_headers.proxy.insert(
        "reverb".to_string(),
        vec![ResponseHeader::new("Access-Control-Allow-Origin", "*").unwrap()],
    );
    let s = c.to_toml().unwrap();

    assert!(
        s.contains(
            "[[response_headers.proxy.reverb]]\nname = \"Access-Control-Allow-Origin\"\nvalue = \"*\"\n"
        ),
        "got: {s}"
    );
    let linked_at = s
        .find("[[response_headers.linked.api]]")
        .expect("linked headers present");
    let proxy_at = s
        .find("[[response_headers.proxy.reverb]]")
        .expect("proxy headers present");
    assert!(linked_at < proxy_at, "got: {s}");

    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, c);
    c.validate().unwrap();
}

#[test]
fn tunnel_passwords_emit_a_sub_table_only_when_set() {
    let mut c = Config::default();
    c.tunnel
        .sites
        .insert("app".to_string(), "app.example.com".to_string());
    let without = c.to_toml().unwrap();
    assert!(
        without.contains("[tunnel.sites]\napp = \"app.example.com\"\n"),
        "got: {without}"
    );
    assert!(!without.contains("[tunnel.passwords]"), "got: {without}");

    c.tunnel
        .passwords
        .insert("app".to_string(), "s3cret".to_string());
    let with = c.to_toml().unwrap();
    assert!(
        with.contains("[tunnel.passwords]\napp = \"s3cret\"\n"),
        "got: {with}"
    );
    let sites_at = with.find("[tunnel.sites]").expect("sites table present");
    let passwords_at = with
        .find("[tunnel.passwords]")
        .expect("passwords table present");
    assert!(sites_at < passwords_at, "got: {with}");
    assert_eq!(
        with.replace("\n[tunnel.passwords]\napp = \"s3cret\"\n", ""),
        without
    );

    let back = Config::from_toml(&with).unwrap();
    assert_eq!(back, c);
}

#[test]
fn tunnel_ngrok_and_default_provider_emit_only_when_set() {
    let mut c = Config::default();
    c.tunnel
        .named
        .insert("yerd".to_string(), "uuid-1".to_string());
    c.tunnel
        .passwords
        .insert("app".to_string(), "s3cret".to_string());
    let without = c.to_toml().unwrap();
    assert!(!without.contains("default_provider"), "got: {without}");
    assert!(!without.contains("[tunnel.ngrok]"), "got: {without}");

    c.tunnel.default_provider = yerd_core::tunnel_provider::TunnelProvider::Ngrok;
    c.tunnel.ngrok.authtoken = Some("tok_abc".to_string());
    c.tunnel.ngrok.domain = Some("demo.ngrok-free.app".to_string());
    let with = c.to_toml().unwrap();
    assert!(
        with.contains("[tunnel]\ndefault_provider = \"ngrok\"\n\n[tunnel.named]\n"),
        "got: {with}"
    );
    assert!(
        with.contains(
            "[tunnel.ngrok]\nauthtoken = \"tok_abc\"\ndomain = \"demo.ngrok-free.app\"\n"
        ),
        "got: {with}"
    );
    let passwords_at = with
        .find("[tunnel.passwords]")
        .expect("passwords table present");
    let ngrok_at = with.find("[tunnel.ngrok]").expect("ngrok table present");
    assert!(passwords_at < ngrok_at, "got: {with}");

    let back = Config::from_toml(&with).unwrap();
    assert_eq!(back, c);
}

#[test]
fn empty_parked_emits_empty_array_and_services_omitted() {
    let c = Config::default();
    let s = c.to_toml().unwrap();
    let v: toml::Value = toml::from_str(&s).unwrap();
    let paths = v
        .get("parked")
        .and_then(|x| x.get("paths"))
        .and_then(|x| x.as_array())
        .expect("expected parked.paths array");
    assert!(paths.is_empty());
    assert!(
        v.get("services").is_none(),
        "empty services must be omitted; got: {s}"
    );

    let _: BTreeSet<String> = BTreeSet::new();
}

#[test]
fn ffi_enable_emits_quoted_key_and_round_trips() {
    let mut c = Config::default();
    c.php
        .settings
        .insert("ffi.enable".to_string(), "On".to_string());
    c.php
        .version_settings
        .entry(PhpVersion::new(8, 4))
        .or_default()
        .insert("ffi.enable".to_string(), "Off".to_string());
    let s = c.to_toml().unwrap();

    let settings_at = s.find("[php.settings]").expect("[php.settings] present");
    let version_at = s
        .find("[php.version_settings.\"8.4\"]")
        .expect("[php.version_settings.\"8.4\"] present");
    let global_line = s.find("\"ffi.enable\" = \"On\"").expect("global ffi line");
    let version_line = s
        .find("\"ffi.enable\" = \"Off\"")
        .expect("per-version ffi line");
    assert!(settings_at < global_line, "got: {s}");
    assert!(version_at < version_line, "got: {s}");

    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, c);

    let default = Config::default().to_toml().unwrap();
    assert!(!default.contains("ffi"), "got: {default}");
}

#[test]
fn manual_network_section_emits_last_and_round_trips() {
    use yerd_core::network::{OutboundProxyMode, ProxyUrl};
    let mut c = Config::default();
    c.network.mode = OutboundProxyMode::Manual;
    c.network.http_proxy = Some(ProxyUrl::parse("http://u:pw@proxy.corp:3128").unwrap());
    c.network.no_proxy = vec![".corp.com".to_string()];
    let s = c.to_toml().unwrap();
    let expected = "\n[network]\nmode = \"manual\"\nhttp_proxy = \"http://u:pw@proxy.corp:3128\"\nno_proxy = [\".corp.com\"]\n";
    assert!(s.ends_with(expected), "got: {s}");
    assert_eq!(Config::from_toml(&s).unwrap(), c);

    let default = Config::default().to_toml().unwrap();
    assert!(!default.contains("[network]"), "got: {default}");
}

#[test]
fn populated_xdebug_emits_exact_table_and_round_trips() {
    let mut c = Config::default();
    c.php.xdebug.insert(
        PhpVersion::new(8, 4),
        yerd_core::XdebugSettings {
            enabled: true,
            ..yerd_core::XdebugSettings::default()
        },
    );
    let s = c.to_toml().unwrap();
    assert!(
        s.contains(
            "[php.xdebug.\"8.4\"]\nenabled = true\nmodes = [\"debug\"]\nstart = \"always\"\n"
        ),
        "got: {s}"
    );
    let back = Config::from_toml(&s).unwrap();
    assert_eq!(back, c);
}

#[test]
fn default_xdebug_entry_is_not_written() {
    let mut c = Config::default();
    c.php
        .xdebug
        .insert(PhpVersion::new(8, 3), yerd_core::XdebugSettings::default());
    c.php.xdebug.insert(
        PhpVersion::new(8, 4),
        yerd_core::XdebugSettings {
            enabled: true,
            ..yerd_core::XdebugSettings::default()
        },
    );
    let s = c.to_toml().unwrap();
    assert!(!s.contains("[php.xdebug.\"8.3\"]"), "got: {s}");
    assert!(s.contains("[php.xdebug.\"8.4\"]"), "got: {s}");

    let mut only_default = Config::default();
    only_default
        .php
        .xdebug
        .insert(PhpVersion::new(8, 3), yerd_core::XdebugSettings::default());
    let s = only_default.to_toml().unwrap();
    assert!(!s.contains("xdebug"), "got: {s}");
}

#[test]
fn default_config_emits_no_favourites_table() {
    let s = Config::default().to_toml().unwrap();
    assert!(!s.contains("[favourites]"), "got: {s}");
}

#[test]
fn populated_favourites_section_emits_last_and_round_trips() {
    use yerd_core::network::OutboundProxyMode;
    let mut c = Config::default();
    c.network.mode = OutboundProxyMode::Off;
    c.favourites.sites.insert("blog".to_string());
    let s = c.to_toml().unwrap();
    let network_at = s.find("\n[network]\n").expect("[network] table present");
    let favourites_at = s.find("\n[favourites]\n").expect("[favourites] present");
    assert!(network_at < favourites_at, "got: {s}");
    assert!(
        s.ends_with("\n[favourites]\nsites = [\"blog\"]\n"),
        "got: {s}"
    );
    assert_eq!(Config::from_toml(&s).unwrap(), c);
}

#[test]
fn default_config_emits_no_added_table() {
    let s = Config::default().to_toml().unwrap();
    assert!(!s.contains("[added"), "got: {s}");
}

#[test]
fn populated_added_section_emits_last_and_round_trips() {
    let mut c = Config::default();
    c.favourites.sites.insert("blog".to_string());
    c.added.baseline_pending.insert("/srv".to_string());
    c.added.linked.insert("blog".to_string(), 1_764_100_000);
    c.added.parked.insert("/srv/api".to_string(), 0);
    let s = c.to_toml().unwrap();
    let favourites_at = s.find("\n[favourites]\n").expect("[favourites] present");
    let added_at = s.find("\n[added]\n").expect("[added] present");
    assert!(favourites_at < added_at, "got: {s}");
    assert!(
        s.ends_with(
            "\n[added]\nbaseline_pending = [\"/srv\"]\n\n[added.linked]\nblog = 1764100000\n\n[added.parked]\n\"/srv/api\" = 0\n"
        ),
        "got: {s}"
    );
    assert_eq!(Config::from_toml(&s).unwrap(), c);
}

#[test]
fn default_config_emits_no_parked_claims() {
    let s = Config::default().to_toml().unwrap();
    assert!(!s.contains("claims"), "got: {s}");
}

#[test]
fn populated_parked_claims_emit_under_parked_and_round_trip() {
    let mut c = Config::default();
    c.parked.paths.insert("/srv".to_string());
    c.parked.claims.insert(
        "/srv/laravel.com".to_string(),
        yerd_config::ParkedClaim {
            name: "laravel".to_string(),
            url_synced: false,
        },
    );
    let s = c.to_toml().unwrap();
    assert!(
        s.contains(
            "[parked]\npaths = [\"/srv\"]\n\n[parked.claims.\"/srv/laravel.com\"]\nname = \"laravel\"\nurl_synced = false\n"
        ),
        "got: {s}"
    );
    assert_eq!(Config::from_toml(&s).unwrap(), c);
}

fn site_process(
    name: &str,
    command: &str,
    kind: yerd_core::site_process::ProcessKind,
    readiness: Option<yerd_core::site_process::Readiness>,
) -> yerd_core::site_process::SiteProcess {
    yerd_core::site_process::SiteProcess::new(
        name,
        command,
        None,
        kind,
        yerd_core::site_process::ProcessMode::OnRequest,
        readiness,
        yerd_core::site_process::StopSignal::Term,
        None,
    )
    .unwrap()
}

#[test]
fn default_config_emits_no_site_process_tables() {
    let s = Config::default().to_toml().unwrap();
    assert!(!s.contains("site_process"), "got: {s}");
}

#[test]
fn populated_site_processes_emit_last_with_defaults_omitted() {
    use yerd_config::SiteProcessesConfigEntry;
    use yerd_core::site_process::{
        ProcessKind, ProcessMode, Readiness, SiteProcess, SiteProcessSet, StopSignal,
    };
    let mut c = Config::default();
    c.linked
        .push(Site::linked("app", "/srv/app", PhpVersion::new(8, 3)).unwrap());
    c.favourites.sites.insert("app".to_string());
    let vite = SiteProcess::new(
        "vite",
        "npm run dev",
        Some("frontend"),
        ProcessKind::Daemon,
        ProcessMode::Always,
        Some(Readiness::Tcp(5173)),
        StopSignal::Int,
        Some(5),
    )
    .unwrap();
    c.site_processes.linked.insert(
        "app".to_string(),
        SiteProcessesConfigEntry {
            set: SiteProcessSet::new(
                Some(5),
                Some(false),
                vec![
                    site_process("migrate", "php artisan migrate", ProcessKind::Run, None),
                    vite,
                ],
            )
            .unwrap(),
            project_trust: Some("sha256:abc".to_string()),
        },
    );
    c.site_processes.parked.insert(
        "/srv/blog".to_string(),
        SiteProcessesConfigEntry {
            set: SiteProcessSet::new(
                None,
                None,
                vec![site_process(
                    "horizon",
                    "php artisan horizon",
                    ProcessKind::Daemon,
                    None,
                )],
            )
            .unwrap(),
            project_trust: None,
        },
    );
    c.site_processes.parked.insert(
        "/srv/empty".to_string(),
        SiteProcessesConfigEntry::default(),
    );
    let s = c.to_toml().unwrap();
    let favourites_at = s.find("\n[favourites]\n").expect("[favourites] present");
    let processes_at = s
        .find("\n[site_processes.linked.app]\n")
        .expect("[site_processes] present");
    assert!(favourites_at < processes_at, "got: {s}");
    assert!(!s.contains("/srv/empty"), "empty entry pruned: {s}");
    assert!(
        s.ends_with(concat!(
            "\n[site_processes.linked.app]\n",
            "idle_timeout = 5\n",
            "wake_on_shared = false\n",
            "project_trust = \"sha256:abc\"\n",
            "\n[[site_processes.linked.app.processes]]\n",
            "name = \"migrate\"\n",
            "command = \"php artisan migrate\"\n",
            "kind = \"run\"\n",
            "\n[[site_processes.linked.app.processes]]\n",
            "name = \"vite\"\n",
            "command = \"npm run dev\"\n",
            "cwd = \"frontend\"\n",
            "mode = \"always\"\n",
            "stop_signal = \"int\"\n",
            "stop_grace = 5\n",
            "\n[site_processes.linked.app.processes.ready]\n",
            "tcp = 5173\n",
            "\n[[site_processes.parked.\"/srv/blog\".processes]]\n",
            "name = \"horizon\"\n",
            "command = \"php artisan horizon\"\n",
        )),
        "got: {s}"
    );
    c.site_processes.parked.remove("/srv/empty");
    assert_eq!(Config::from_toml(&s).unwrap(), c);
}

#[test]
fn populated_laravel_rust_emits_last() {
    let mut c = Config::default();
    c.linked
        .push(Site::linked("app", "/srv/app", PhpVersion::new(8, 3)).unwrap());
    c.favourites.sites.insert("app".to_string());
    c.laravel_rust.linked.insert("app".to_string(), 8100);
    c.laravel_rust.parked.insert("/srv/blog".to_string(), 8101);
    let s = c.to_toml().unwrap();
    assert!(
        s.ends_with(concat!(
            "\n[laravel_rust.linked]\n",
            "app = 8100\n",
            "\n[laravel_rust.parked]\n",
            "\"/srv/blog\" = 8101\n",
        )),
        "got: {s}"
    );
    assert_eq!(Config::from_toml(&s).unwrap(), c);
}

#[test]
fn default_config_emits_no_laravel_rust_table() {
    let s = Config::default().to_toml().unwrap();
    assert!(!s.contains("laravel_rust"), "got: {s}");
    assert!(!s.contains("laravel_go"), "got: {s}");
}

#[test]
fn populated_laravel_go_emits_after_laravel_rust() {
    let mut c = Config::default();
    c.linked
        .push(Site::linked("app", "/srv/app", PhpVersion::new(8, 3)).unwrap());
    c.laravel_rust.parked.insert("/srv/blog".to_string(), 8100);
    c.laravel_go.linked.insert("app".to_string(), 8101);
    c.laravel_go.parked.insert("/srv/shop".to_string(), 8102);
    let s = c.to_toml().unwrap();
    assert!(
        s.ends_with(concat!(
            "\n[laravel_rust.parked]\n",
            "\"/srv/blog\" = 8100\n",
            "\n[laravel_go.linked]\n",
            "app = 8101\n",
            "\n[laravel_go.parked]\n",
            "\"/srv/shop\" = 8102\n",
        )),
        "got: {s}"
    );
    assert_eq!(Config::from_toml(&s).unwrap(), c);
}

#[test]
fn laravel_rust_only_config_emits_no_laravel_go_table() {
    let mut c = Config::default();
    c.laravel_rust.parked.insert("/srv/blog".to_string(), 8100);
    let s = c.to_toml().unwrap();
    assert!(!s.contains("laravel_go"), "got: {s}");
    assert_eq!(Config::from_toml(&s).unwrap().to_toml().unwrap(), s);
}

#[test]
fn default_config_emits_no_dumps_or_insights_table() {
    let s = Config::default().to_toml().unwrap();
    assert!(!s.contains("[dumps"), "got: {s}");
    assert!(!s.contains("[insights"), "got: {s}");
}

#[test]
fn dumps_capture_off_emits_explicit_false() {
    let mut c = Config::default();
    c.dumps.enabled = false;
    let s = c.to_toml().unwrap();
    assert!(
        s.ends_with("\n[dumps]\nenabled = false\nport = 2304\npersist = false\n"),
        "got: {s}"
    );
    assert_eq!(Config::from_toml(&s).unwrap(), c);
}

#[test]
fn site_process_defaults_emit_only_changed_keys() {
    use yerd_core::site_process::SiteProcessDefaults;
    let mut c = Config::default();
    c.site_process_defaults = SiteProcessDefaults::default();
    assert!(!c.to_toml().unwrap().contains("site_process_defaults"));
    c.site_process_defaults.hold_secs = 45;
    c.site_process_defaults.wake_on_shared = false;
    c.site_process_defaults.log_max_mb = 50;
    let s = c.to_toml().unwrap();
    assert!(
        s.ends_with(
            "\n[site_process_defaults]\nhold_secs = 45\nwake_on_shared = false\nlog_max_mb = 50\n"
        ),
        "got: {s}"
    );
    assert_eq!(Config::from_toml(&s).unwrap(), c);
    c.site_process_defaults.hold_secs = 30;
    c.site_process_defaults.wake_on_shared = true;
    c.site_process_defaults.log_max_mb = 10;
    assert_eq!(
        c.to_toml().unwrap(),
        Config::default().to_toml().unwrap(),
        "resetting every default returns to a byte-identical config"
    );
}

#[test]
fn populated_insights_section_emits_last_and_round_trips() {
    let mut c = Config::default();
    c.added.linked.insert("blog".to_string(), 1);
    c.insights.sites.insert("blog".to_string());
    c.insights.thresholds.slow_query_ms = 250;
    let s = c.to_toml().unwrap();
    let added_at = s.find("\n[added.linked]\n").expect("[added] present");
    let insights_at = s.find("\n[insights]\n").expect("[insights] present");
    assert!(added_at < insights_at, "got: {s}");
    assert!(
        s.ends_with(
            "\n[insights]\nsites = [\"blog\"]\n\n[insights.thresholds]\nn_plus_one_min = 5\nduplicate_min = 2\nslow_query_ms = 250\nlarge_read_rows = 1000\nmax_queries = 50\n"
        ),
        "got: {s}"
    );
    assert_eq!(Config::from_toml(&s).unwrap(), c);
}

#[test]
fn insights_sites_with_default_thresholds_emit_no_thresholds_table() {
    let mut c = Config::default();
    c.insights.sites.insert("blog".to_string());
    let s = c.to_toml().unwrap();
    assert!(
        s.ends_with("\n[insights]\nsites = [\"blog\"]\n"),
        "got: {s}"
    );
    assert_eq!(Config::from_toml(&s).unwrap(), c);
}
