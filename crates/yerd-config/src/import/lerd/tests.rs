use std::path::{Path, PathBuf};

use super::*;
use crate::import::test_support::{ctx, inputs, no_claims};
use crate::import::{detect, Registries, Tool};

const SPEC_LERD_YAML: &str = "domains:
  - shop
  - admin.shop.test
php_version: '8.3'
node_version: '20'
framework: laravel
public_dir: public
secured: true
services:
  - mysql
  - redis:
      preset: redis
      version: '7.2'
  - meilisearch:
      image: getmeili/meilisearch:v1.7
workers:
  - queue
  - schedule
  - reverb
custom_workers:
  dev-server:
    label: Dev Server
    command: npm run dev
    restart: always
db:
  name: shop
app_url: https://shop.test
";

fn registry(sites: &str, config: Option<&str>) -> Registry {
    let mut reg = Registry::parse(config.map(str::as_bytes), Some(sites.as_bytes())).unwrap();
    for site in &mut reg.sites {
        site.canonical_path = Some(site.path.clone());
        site.canonical_parent = site.path.parent().map(Path::to_path_buf);
    }
    reg
}

fn php(t: &Translation) -> Option<String> {
    t.file.php.map(|v| v.to_string())
}

#[test]
fn spec_example() {
    let c = ctx("shop", &no_claims);
    let t = translate(
        Path::new("/p/shop"),
        &inputs(&[(LERD_YAML, SPEC_LERD_YAML)]),
        None,
        None,
        &c,
    );
    assert_eq!(php(&t).as_deref(), Some("8.3"));
    assert_eq!(t.file.node.as_deref(), Some("20"));
    assert_eq!(t.file.secure, Some(true));
    assert_eq!(
        t.file
            .domains
            .iter()
            .map(|d| d.as_str())
            .collect::<Vec<_>>(),
        vec!["admin.shop"]
    );
    assert_eq!(t.file.services.get("mysql").map(String::as_str), Some("*"));
    assert_eq!(
        t.file.services.get("redis").map(String::as_str),
        Some("7.2")
    );
    let names: Vec<&str> = t.file.processes.iter().map(|p| p.name()).collect();
    assert_eq!(names, vec!["queue", "schedule", "dev-server"]);
    assert_eq!(
        t.file.processes[0].command(),
        "php artisan queue:work --queue=default --tries=3 --timeout=60"
    );
    let reasons: Vec<(&str, &UnmappedReason)> = t
        .unmapped
        .iter()
        .map(|u| (u.setting.as_str(), &u.reason))
        .collect();
    assert!(reasons.contains(&("services", &UnmappedReason::ServiceUnsupported)));
    assert!(reasons.contains(&("workers", &UnmappedReason::RuntimeUnsupported)));
    assert!(reasons.contains(&(
        "custom_workers.dev-server.restart",
        &UnmappedReason::ProcessFieldIgnored
    )));
    assert!(reasons.contains(&("public_dir", &UnmappedReason::NotInProjectFile)));
    assert!(reasons.contains(&("db", &UnmappedReason::DatabaseNotCreated)));
    assert!(reasons.contains(&("app_url", &UnmappedReason::NotInProjectFile)));
    t.file.validate().unwrap();
}

#[test]
fn local_overlay_merges_per_key() {
    let c = ctx("app", &no_claims);
    let t = translate(
        Path::new("/p/app"),
        &inputs(&[
            (LERD_YAML, "php_version: '8.2'\ndomains: [a, b]\n"),
            (LERD_LOCAL_YAML, "domains: [c]\n"),
        ]),
        None,
        None,
        &c,
    );
    assert_eq!(php(&t).as_deref(), Some("8.2"));
    assert_eq!(
        t.file
            .domains
            .iter()
            .map(|d| d.as_str())
            .collect::<Vec<_>>(),
        vec!["c"]
    );
}

#[test]
fn project_secured_beats_the_registry() {
    let secured = "sites:\n  - name: app\n    path: /p/app\n    secured: true\n";
    let plain = "sites:\n  - name: app\n    path: /p/app\n    secured: false\n";
    let cases: [(Option<&str>, Option<&str>, Option<bool>); 6] = [
        (None, Some(secured), Some(true)),
        (None, Some(plain), None),
        (Some("secured: false\n"), Some(secured), Some(false)),
        (Some("secured: false\n"), None, Some(false)),
        (Some("secured: true\n"), Some(plain), Some(true)),
        (Some("framework: laravel\n"), Some(secured), Some(true)),
    ];
    let c = ctx("app", &no_claims);
    for (project, sites, want) in cases {
        let reg = sites.map(|s| registry(s, None));
        let files: Vec<(&str, &str)> = project.map(|p| (LERD_YAML, p)).into_iter().collect();
        let t = translate(Path::new("/p/app"), &inputs(&files), reg.as_ref(), None, &c);
        assert_eq!(t.file.secure, want, "{project:?} {sites:?}");
    }
}

#[test]
fn legacy_domain_and_ignored_sites() {
    let reg = registry(
        "sites:\n  - name: old\n    domain: old.test\n    path: /p/old\n    php_version: '8.1'\n  - name: gone\n    path: /p/gone\n    ignored: true\n    php_version: '8.1'\n",
        None,
    );
    assert_eq!(reg.sites.len(), 1);
    assert_eq!(reg.sites[0].domains, vec!["old.test".to_owned()]);
    let c = ctx("old", &no_claims);
    let t = translate(Path::new("/p/old"), &inputs(&[]), Some(&reg), None, &c);
    assert_eq!(php(&t).as_deref(), Some("8.1"));
}

#[test]
fn non_laravel_workers_are_reported() {
    let c = ctx("app", &no_claims);
    let t = translate(
        Path::new("/p/app"),
        &inputs(&[(LERD_YAML, "framework: symfony\nworkers: [queue]\n")]),
        None,
        None,
        &c,
    );
    assert!(t.file.processes.is_empty());
    assert_eq!(t.unmapped[0].reason, UnmappedReason::RuntimeUnsupported);
}

#[test]
fn php_version_file_falls_back() {
    let reg = registry("sites:\n  - name: app\n    path: /p/app\n    php_version: '8.5'\n    node_version: '22'\n    secured: false\n", None);
    let c = ctx("app", &no_claims);
    let t = translate(
        Path::new("/p/app"),
        &inputs(&[(PHP_VERSION_FILE, "8.5\n")]),
        Some(&reg),
        None,
        &c,
    );
    assert_eq!(php(&t).as_deref(), Some("8.5"));
    let t = translate(
        Path::new("/p/app"),
        &inputs(&[
            (LERD_YAML, "framework: laravel\n"),
            (PHP_VERSION_FILE, "8.2\n"),
        ]),
        None,
        None,
        &c,
    );
    assert_eq!(php(&t).as_deref(), Some("8.2"));
}

#[test]
fn defaults_are_not_settings() {
    let mut regs = Registries::default();
    regs.lerd = Some(registry(
        "sites:\n  - name: app\n    domains: [app.test]\n    path: /p/app\n    php_version: '8.5'\n    node_version: '22'\n    secured: false\n    framework: laravel\n    public_dir: public\n",
        None,
    ));
    let c = ctx("app", &no_claims);
    assert!(detect(Path::new("/p/app"), &inputs(&[]), &regs, &c).is_empty());
}

#[test]
fn node_pin_rules() {
    let mut regs = Registries::default();
    regs.lerd = Some(registry(
        "sites:\n  - name: app\n    path: /p/app\n    php_version: '8.5'\n    node_version: '20'\n",
        None,
    ));
    let c = ctx("app", &no_claims);
    let mut same = inputs(&[(".nvmrc", "20")]);
    same.node_pin = Some("20".to_owned());
    assert!(detect(Path::new("/p/app"), &same, &regs, &c).is_empty());
    let t = translate(Path::new("/p/app"), &same, regs.lerd.as_ref(), None, &c);
    assert_eq!(t.file.node, None);
    let mut other = inputs(&[(".nvmrc", "18")]);
    other.node_pin = Some("18".to_owned());
    let t = translate(Path::new("/p/app"), &other, regs.lerd.as_ref(), None, &c);
    assert_eq!(t.file.node, None);
    assert_eq!(t.unmapped[0].reason, UnmappedReason::PinFileWins);
    assert_eq!(
        detect(Path::new("/p/app"), &other, &regs, &c),
        vec![Tool::Lerd]
    );
}

#[test]
fn parked_classification_and_default_root() {
    let reg = registry("sites:\n  - name: app\n    path: /home/u/Lerd/app\n", None);
    let listing = ParkedListing {
        roots: vec![PathBuf::from("/home/u/Lerd")],
        ..ParkedListing::default()
    };
    assert!(reg.sites[0].is_parked(Some(&listing)));
    let (roots, defaulted) = reg.global.parked_roots(Path::new("/home/u"));
    assert_eq!(roots, vec![PathBuf::from("/home/u/Lerd")]);
    assert!(defaulted);
    let g = GlobalConfig::parse(b"parked_directories:\n  - ~/Sites\n  - /srv/www\ndns:\n  tld: lerd\nphp:\n  default_version: '8.4'\n").unwrap();
    let (roots, defaulted) = g.parked_roots(Path::new("/home/u"));
    assert_eq!(
        roots,
        vec![PathBuf::from("/home/u/Sites"), PathBuf::from("/srv/www")]
    );
    assert!(!defaulted);
    assert_eq!(g.tld, "lerd");
    assert_eq!(g.php_default, "8.4");
}

#[test]
fn registry_primary_that_is_not_the_name_is_kept_as_a_domain() {
    let reg = registry(
        "sites:\n  - name: app\n    domains: [shop.test, api.shop.test]\n    path: /p/app\n    php_version: '8.5'\n",
        None,
    );
    let c = ctx("app", &no_claims);
    let t = translate(Path::new("/p/app"), &inputs(&[]), Some(&reg), None, &c);
    let mut domains: Vec<&str> = t.file.domains.iter().map(|d| d.as_str()).collect();
    domains.sort_unstable();
    assert_eq!(domains, vec!["api.shop", "shop"]);
    assert!(t
        .unmapped
        .iter()
        .any(|u| u.value == "shop.test" && u.reason == UnmappedReason::NotInProjectFile));
}

#[test]
fn unquoted_versions_keep_their_digits() {
    let c = ctx("shop", &no_claims);
    let yaml = "php_version: 8.0\nservices:\n  - mariadb:\n      preset: mariadb\n      version: 10.10\n  - meilisearch:\n      preset: meilisearch\n      version: 1.10\n";
    let local = "node_version: 20\nextra_key: 1\n";
    let t = translate(
        Path::new("/p/shop"),
        &inputs(&[(LERD_YAML, yaml), (LERD_LOCAL_YAML, local)]),
        None,
        None,
        &c,
    );
    assert_eq!(php(&t).as_deref(), Some("8.0"));
    assert_eq!(t.file.node.as_deref(), Some("20"));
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
        .any(|u| u.setting == "extra_key" && u.reason == UnmappedReason::NotInProjectFile));
}

#[test]
fn a_sibling_alias_entry_never_translates_the_folder() {
    let app =
        "  - name: app\n    path: /home/u/Lerd/app\n    php_version: '8.1'\n    secured: true\n";
    let other = "  - name: other\n    path: /home/u/Lerd/other\n    php_version: '8.2'\n";
    let parked = ParkedListing {
        roots: vec!["/home/u/Lerd".into()],
        ..ParkedListing::default()
    };
    for (sites, want_php) in [
        (format!("sites:\n{app}{other}"), Some("8.2")),
        (format!("sites:\n{other}{app}"), Some("8.2")),
        (format!("sites:\n{app}"), None),
    ] {
        let mut reg = registry(&sites, None);
        for site in &mut reg.sites {
            site.raw_is_link = site.path != Path::new("/home/u/Lerd/other");
            site.canonical_path = Some("/home/u/Lerd/other".into());
        }
        let c = ctx("other", &no_claims);
        let t = translate(
            Path::new("/home/u/Lerd/other"),
            &inputs(&[]),
            Some(&reg),
            Some(&parked),
            &c,
        );
        assert_eq!(t.file.name, None, "{sites}");
        assert_eq!(php(&t).as_deref(), want_php, "{sites}");
        assert_eq!(t.file.secure, None, "{sites}");
    }
}
