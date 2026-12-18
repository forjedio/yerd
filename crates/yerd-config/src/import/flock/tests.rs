use std::path::Path;

use super::*;
use crate::import::test_support::{ctx, inputs, no_claims};

const CONFIG: &str = r#"{
  "tld": "test",
  "parked": ["/home/u/Sites"],
  "sites": [
    {"name": "shop", "path": "/p/shop", "php": "8.3", "node": "22", "secured": true,
     "domains": ["api", "shop-alt.test", "*"]},
    {"name": "filament-ui", "path": "/p/filament", "domain": "filament.ui.test", "secured": false,
     "domains": ["api"], "type": "node", "server": "frankenphp", "worker": "octane", "reverb": true, "root": "src/www"}
  ],
  "proxies": [
    {"name": "minio", "upstream": "http://127.0.0.1:9000", "secured": true, "command": "minio server", "dir": "/srv"}
  ],
  "default_php": "8.4"
}"#;

fn registry() -> Registry {
    let mut reg = Registry::parse(CONFIG.as_bytes()).unwrap();
    for site in &mut reg.sites {
        site.canonical_path = Some(site.path.clone());
        site.canonical_parent = site.path.parent().map(Path::to_path_buf);
    }
    reg
}

fn domains(t: &Translation) -> Vec<String> {
    let mut d: Vec<String> = t
        .file
        .domains
        .iter()
        .map(|d| d.as_str().to_owned())
        .collect();
    d.sort();
    d
}

#[test]
fn linked_site_with_aliases_and_labels() {
    let reg = registry();
    let c = ctx("shop", &no_claims);
    let t = translate(
        Path::new("/p/shop"),
        &inputs(&[]),
        Some(&reg),
        None,
        &c,
        true,
    );
    assert_eq!(t.file.php.map(|v| v.to_string()).as_deref(), Some("8.3"));
    assert_eq!(t.file.node.as_deref(), Some("22"));
    assert_eq!(t.file.secure, Some(true));
    assert_eq!(domains(&t), vec!["*.shop", "api.shop", "shop-alt"]);
}

#[test]
fn labels_are_relative_to_domain_and_runtime_is_reported() {
    let reg = registry();
    let c = ctx("filament", &no_claims);
    let t = translate(
        Path::new("/p/filament"),
        &inputs(&[]),
        Some(&reg),
        None,
        &c,
        true,
    );
    assert_eq!(t.file.name.as_deref(), Some("filament-ui"));
    assert_eq!(domains(&t), vec!["api.filament.ui", "filament.ui"]);
    let settings: Vec<(&str, &UnmappedReason)> = t
        .unmapped
        .iter()
        .map(|u| (u.setting.as_str(), &u.reason))
        .collect();
    assert!(settings.contains(&("domain", &UnmappedReason::NotInProjectFile)));
    assert!(settings.contains(&("type", &UnmappedReason::RuntimeUnsupported)));
    assert!(settings.contains(&("server", &UnmappedReason::RuntimeUnsupported)));
    assert!(settings.contains(&("worker", &UnmappedReason::RuntimeUnsupported)));
    assert!(settings.contains(&("reverb", &UnmappedReason::RuntimeUnsupported)));
    assert!(settings.contains(&("root", &UnmappedReason::NotInProjectFile)));
}

#[test]
fn flockrc_upward_search_order_and_root_only_in_folder() {
    let c = ctx("app", &no_claims);
    let mut folder = inputs(&[(FLOCKRC, "# pinned\nnode=20\n")]);
    folder.ancestor_flockrc = vec![
        b"php=8.2\nroot=public\n".to_vec(),
        b"php=8.1\nnode=18\n".to_vec(),
    ];
    let t = translate(Path::new("/p/app"), &folder, None, None, &c, true);
    assert_eq!(t.file.php.map(|v| v.to_string()).as_deref(), Some("8.2"));
    assert_eq!(t.file.node.as_deref(), Some("20"));
    assert!(t.unmapped.iter().all(|u| u.setting != "root"));
}

#[test]
fn proxies_parse() {
    let reg = registry();
    assert_eq!(reg.proxies[0].name, "minio");
    assert_eq!(reg.proxies[0].command, "minio server");
    assert_eq!(reg.parked, vec!["/home/u/Sites".to_owned()]);
}

#[test]
fn parked_child_takes_its_lowercase_entry_name() {
    let listing = ParkedListing {
        roots: vec!["/home/u/Sites".into()],
        children: vec![("MyApp".to_owned(), "/home/u/Sites/MyApp".into())],
        missing: Vec::new(),
        ..ParkedListing::default()
    };
    let c = ctx("myapp", &no_claims);
    let t = translate(
        Path::new("/home/u/Sites/MyApp"),
        &inputs(&[(FLOCKRC, "php=8.4\n")]),
        None,
        Some(&listing),
        &c,
        true,
    );
    assert_eq!(t.file.name, None);
    assert_eq!(t.file.php.map(|v| v.to_string()).as_deref(), Some("8.4"));
}

#[test]
fn null_lists_read_as_empty() {
    let reg =
        Registry::parse(br#"{"tld":"test","parked":null,"sites":null,"proxies":null}"#).unwrap();
    assert_eq!(reg.tld, "test");
    assert!(reg.parked.is_empty());
    assert!(reg.sites.is_empty());
    assert!(reg.proxies.is_empty());
}
