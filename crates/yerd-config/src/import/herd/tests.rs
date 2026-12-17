use std::path::{Path, PathBuf};

use super::*;
use crate::import::test_support::{ctx, inputs, no_claims};
use crate::import::valet::{RegistryInput, RegistryProxy};
use crate::import::{has_settings, Tool, UnmappedReason, VALETPHPRC, VALETRC};

const SPEC_HERD_YML: &str = "name: herd-website
php: '8.3'
secured: true
aliases:
  - herd-laravel
  - '*.herd-website.test'
services:
  mysql:
    version: 8.0.36
    port: 3306
  redis:
    version: 7.0.0
    port: 6379
  typesense:
    version: 27.0
    port: 8108
integrations:
  forge:
    server: 1
";

fn registry(nginx: &[(&str, &str)], certs: &[&str], links: &[(&str, &str)]) -> Registry {
    Registry::parse(RegistryInput {
        config_json: br#"{"tld":"test","paths":["/u/Library/Application Support/Herd/config/valet/Sites","/u/Herd"]}"#.to_vec(),
        links: links
            .iter()
            .map(|(n, t)| ((*n).to_owned(), PathBuf::from(t)))
            .collect(),
        certificates: certs.iter().map(|c| (*c).to_owned()).collect(),
        nginx: nginx
            .iter()
            .map(|(n, b)| ((*n).to_owned(), b.as_bytes().to_vec()))
            .collect(),
    })
    .unwrap()
}

fn parked(children: &[(&str, &str)]) -> ParkedListing {
    ParkedListing {
        roots: vec![PathBuf::from("/u/Herd")],
        children: children
            .iter()
            .map(|(n, d)| ((*n).to_owned(), PathBuf::from(d)))
            .collect(),
        missing: Vec::new(),
        ..ParkedListing::default()
    }
}

fn php(t: &Translation) -> Option<String> {
    t.file.php.map(|v| v.to_string())
}

#[test]
fn spec_manifest_translates() {
    let c = ctx("herd-website", &no_claims);
    let t = translate(
        Path::new("/p/herd-website"),
        &inputs(&[(HERD_YML, SPEC_HERD_YML)]),
        None,
        None,
        &c,
    );
    assert_eq!(t.file.name, None);
    assert_eq!(php(&t).as_deref(), Some("8.3"));
    assert_eq!(t.file.secure, Some(true));
    let domains: Vec<&str> = t.file.domains.iter().map(|d| d.as_str()).collect();
    assert_eq!(domains, vec!["herd-laravel", "*.herd-website"]);
    assert_eq!(
        t.file.services.get("mysql").map(String::as_str),
        Some("8.0")
    );
    assert_eq!(
        t.file.services.get("redis").map(String::as_str),
        Some("7.0")
    );
    assert!(t.unmapped.iter().any(
        |u| u.value.starts_with("typesense") && u.reason == UnmappedReason::ServiceUnsupported
    ));
    assert!(t
        .unmapped
        .iter()
        .any(|u| u.setting == "integrations" && u.reason == UnmappedReason::NotInProjectFile));
    for field in ["services.mysql.port", "services.redis.port"] {
        assert!(
            t.unmapped
                .iter()
                .any(|u| u.setting == field && u.reason == UnmappedReason::NotInProjectFile),
            "{field}"
        );
    }
    assert!(!t.unmapped.iter().any(|u| u.setting.ends_with(".version")));
    t.file.validate().unwrap();
    t.file.validate_for_tld("test").unwrap();
}

#[test]
fn services_mapping_to_one_engine_keep_the_first() {
    let c = ctx("app", &no_claims);
    let cases: [(&str, &str, bool); 3] = [
        ("services:\n  redis:\n    version: 7.2\n", "7.2", false),
        (
            "services:\n  redis:\n    version: 7.2\n  valkey:\n    version: 8.0\n",
            "7.2",
            true,
        ),
        (
            "services:\n  redis:\n    version: 7.2\n  valkey:\n    version: 7.2\n",
            "7.2",
            false,
        ),
    ];
    for (manifest, want, conflict) in cases {
        let t = translate(
            Path::new("/p/app"),
            &inputs(&[(HERD_YML, manifest)]),
            None,
            None,
            &c,
        );
        assert_eq!(
            t.file.services.get("redis").map(String::as_str),
            Some(want),
            "{manifest}"
        );
        assert_eq!(
            t.unmapped
                .iter()
                .any(|u| u.value == "valkey 8.0" && u.reason == UnmappedReason::Conflicting),
            conflict,
            "{manifest}"
        );
        assert!(
            !t.unmapped
                .iter()
                .any(|u| u.setting.starts_with("services.")),
            "{manifest}"
        );
    }
}

#[test]
fn valetphprc_beats_valetrc_only_when_herd_knows_the_folder() {
    let c = ctx("app", &no_claims);
    let dir = Path::new("/p/app");
    let rc_only = inputs(&[(VALETRC, "PHP=php@8.1\n"), (VALETPHPRC, "php@8.2\n")]);
    let t = translate(dir, &rc_only, None, None, &c);
    assert_eq!(php(&t), None);
    assert!(!t.is_evidence());
    let reg = registry(&[], &[], &[("app", "/p/app")]);
    let t = translate(dir, &rc_only, Some(&reg), None, &c);
    assert_eq!(php(&t).as_deref(), Some("8.2"));
    let t = translate(
        dir,
        &inputs(&[(VALETRC, "php=php@8.1\n")]),
        Some(&reg),
        None,
        &c,
    );
    assert_eq!(php(&t).as_deref(), Some("8.1"));
    let t = translate(
        dir,
        &inputs(&[(VALETPHPRC, "8.2"), (HERD_YML, "php: '8.4'\n")]),
        None,
        None,
        &c,
    );
    assert_eq!(php(&t).as_deref(), Some("8.4"));
}

#[test]
fn isolation_marker_forms_win() {
    let c = ctx("app", &no_claims);
    let dir = Path::new("/p/app");
    for marker in ["php@8.3", "83", "8.3"] {
        let head = format!("# ISOLATED_PHP_VERSION={marker}\nserver {{}}\n");
        let reg = registry(&[("app.test", &head)], &[], &[("app", "/p/app")]);
        let t = translate(
            dir,
            &inputs(&[(HERD_YML, "php: '8.1'\n")]),
            Some(&reg),
            None,
            &c,
        );
        assert_eq!(php(&t).as_deref(), Some("8.3"), "{marker}");
    }
}

#[test]
fn isolated_alias_that_differs_is_conflicting() {
    let c = ctx("app", &no_claims);
    let reg = registry(
        &[
            ("app.test", "# ISOLATED_PHP_VERSION=php@8.3\n"),
            ("alias.test", "# ISOLATED_PHP_VERSION=php@8.1\n"),
        ],
        &[],
        &[("app", "/p/app"), ("alias", "/p/app")],
    );
    let t = translate(Path::new("/p/app"), &inputs(&[]), Some(&reg), None, &c);
    assert_eq!(php(&t).as_deref(), Some("8.3"));
    assert_eq!(
        t.file
            .domains
            .iter()
            .map(|d| d.as_str())
            .collect::<Vec<_>>(),
        vec!["alias"]
    );
    assert!(t
        .unmapped
        .iter()
        .any(|u| u.reason == UnmappedReason::Conflicting));
}

#[test]
fn certificate_only_https() {
    let c = ctx("app", &no_claims);
    let reg = registry(&[], &["app.test.crt", "app.test.key"], &[("app", "/p/app")]);
    let t = translate(Path::new("/p/app"), &inputs(&[]), Some(&reg), None, &c);
    assert_eq!(t.file.secure, Some(true));
    assert!(has_settings(&t.file));
}

#[test]
fn parked_vs_linked_naming() {
    let c = ctx("folder", &no_claims);
    let reg = registry(&[], &[], &[("custom", "/u/Herd/folder")]);
    let listing = parked(&[("folder", "/u/Herd/folder")]);
    let names = identity(Path::new("/u/Herd/folder"), Some(&reg), Some(&listing));
    assert_eq!(names, vec!["folder".to_owned(), "custom".to_owned()]);
    let t = translate(
        Path::new("/u/Herd/folder"),
        &inputs(&[]),
        Some(&reg),
        Some(&listing),
        &c,
    );
    assert_eq!(t.file.name, None);
    assert_eq!(
        t.file
            .domains
            .iter()
            .map(|d| d.as_str())
            .collect::<Vec<_>>(),
        vec!["custom"]
    );
    let linked = identity(
        Path::new("/p/elsewhere"),
        Some(&registry(
            &[],
            &[],
            &[("b", "/p/elsewhere"), ("a", "/p/elsewhere")],
        )),
        None,
    );
    assert_eq!(linked, vec!["a".to_owned(), "b".to_owned()]);
}

#[test]
fn proxy_stub_parsing() {
    let plain = "# valet stub: proxy.valet.conf\n\nserver {\n    location / {\n        proxy_pass http://127.0.0.1:3000/;\n    }\n}\n";
    let secure = "# valet stub: secure.proxy.valet.conf\n\nserver {\n        proxy_pass https://localhost:8443;\n}\n";
    let reg = registry(
        &[
            ("vite.test", plain),
            ("api.test", secure),
            ("other.test", "server {}\n"),
        ],
        &["api.test.crt"],
        &[],
    );
    assert_eq!(
        reg.proxies,
        vec![
            RegistryProxy {
                name: "vite".to_owned(),
                url: "http://127.0.0.1:3000".to_owned(),
                secure: false
            },
            RegistryProxy {
                name: "api".to_owned(),
                url: "https://localhost:8443".to_owned(),
                secure: true
            },
        ]
    );
}

#[test]
fn unknown_keys_are_reported() {
    let c = ctx("app", &no_claims);
    let t = translate(
        Path::new("/p/app"),
        &inputs(&[(HERD_YML, "workspaces: [a]\napp_server: octane\n")]),
        None,
        None,
        &c,
    );
    let settings: Vec<&str> = t.unmapped.iter().map(|u| u.setting.as_str()).collect();
    assert_eq!(settings, vec!["app_server", "workspaces"]);
}

#[test]
fn parked_name_linked_elsewhere_is_dropped() {
    let reg = registry(
        &[("folder.test", "# ISOLATED_PHP_VERSION=php@8.1\n")],
        &[],
        &[("folder", "/p/other")],
    );
    let listing = parked(&[("folder", "/u/Herd/folder")]);
    let names = identity(Path::new("/u/Herd/folder"), Some(&reg), Some(&listing));
    assert!(names.is_empty());
    let c = ctx("folder", &no_claims);
    let t = translate(
        Path::new("/u/Herd/folder"),
        &inputs(&[]),
        Some(&reg),
        Some(&listing),
        &c,
    );
    assert_eq!(t.file.php, None);
    assert!(!t.is_evidence());
}

#[test]
fn symlinked_parked_child_uses_its_entry_name() {
    let reg = registry(
        &[("shop.test", "# ISOLATED_PHP_VERSION=php@8.2\n")],
        &[],
        &[],
    );
    let listing = parked(&[("shop", "/elsewhere/real-shop")]);
    let c = ctx("real-shop", &no_claims);
    let t = translate(
        Path::new("/elsewhere/real-shop"),
        &inputs(&[]),
        Some(&reg),
        Some(&listing),
        &c,
    );
    assert_eq!(php(&t).as_deref(), Some("8.2"));
    assert_eq!(t.file.name.as_deref(), Some("shop"));
    assert!(Tool::Herd.has_registry());
}

#[test]
fn unquoted_versions_keep_their_digits() {
    let c = ctx("app", &no_claims);
    let manifest = "php: 8.0\nservices:\n  mariadb:\n    version: 10.10\n  meilisearch:\n    version: 1.10\nworkspaces: 2\n";
    let t = translate(
        Path::new("/p/app"),
        &inputs(&[(HERD_YML, manifest)]),
        None,
        None,
        &c,
    );
    assert_eq!(php(&t).as_deref(), Some("8.0"));
    assert_eq!(
        t.file.services.get("mariadb").map(String::as_str),
        Some("10.10")
    );
    assert_eq!(
        t.file.services.get("meilisearch").map(String::as_str),
        Some("1.10")
    );
    assert!(t
        .unmapped
        .iter()
        .any(|u| u.setting == "workspaces" && u.reason == UnmappedReason::NotInProjectFile));
}
