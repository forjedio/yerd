use super::*;
use crate::import::test_support::{ctx, inputs, no_claims};

const DOCS_EXAMPLE: &str = r#"{
  "schema": 3,
  "name": "shop",
  "php": {
    "version": "8.4",
    "extensions": ["intl", "pdo_pgsql"],
    "ini": { "memory_limit": "512M", "max_execution_time": 120 }
  },
  "node": "22",
  "domain": "shop.test",
  "aliases": ["*.shop.test"],
  "databases": [
    { "engine": "mysql", "name": "shop" },
    { "engine": "postgres", "name": "shop_analytics" }
  ],
  "scheduler": true,
  "queue_workers": [
    { "label": "emails", "queue": "emails", "tries": 3, "processes": 2 }
  ],
  "processes": [
    { "label": "vite", "command": "npm run dev", "restart": "on-failure" }
  ],
  "tasks": {
    "setup": {
      "description": "Install and migrate",
      "commands": ["composer install", "php artisan migrate --seed", "npm ci"]
    }
  },
  "hooks": { "post-setup": ["setup"] }
}"#;

const LOCAL_EXAMPLE: &str = r#"{
  "php": { "ini": { "memory_limit": "1G" } },
  "aliases": ["shop-ana.test"]
}"#;

fn reasons(t: &Translation) -> Vec<(String, UnmappedReason)> {
    t.unmapped
        .iter()
        .map(|u| (u.setting.clone(), u.reason.clone()))
        .collect()
}

#[test]
fn docs_example_verbatim() {
    let c = ctx("shop", &no_claims);
    let t = translate(&inputs(&[(ENVKIT_JSON, DOCS_EXAMPLE)]), &c);
    assert_eq!(t.file.name, None);
    assert_eq!(t.file.php.map(|v| v.to_string()).as_deref(), Some("8.4"));
    assert_eq!(
        t.file.extensions,
        vec!["intl".to_owned(), "pdo_pgsql".to_owned()]
    );
    assert_eq!(
        t.file
            .domains
            .iter()
            .map(|d| d.as_str())
            .collect::<Vec<_>>(),
        vec!["*.shop"]
    );
    assert_eq!(t.file.services.get("mysql").map(String::as_str), Some("*"));
    assert_eq!(
        t.file.services.get("postgres").map(String::as_str),
        Some("*")
    );
    let commands: Vec<(&str, &str)> = t
        .file
        .processes
        .iter()
        .map(|p| (p.name(), p.command()))
        .collect();
    assert_eq!(
        commands,
        vec![
            ("scheduler", "php artisan schedule:work"),
            ("emails", "php artisan queue:work --queue=emails --tries=3"),
            ("vite", "npm run dev"),
        ]
    );
    let r = reasons(&t);
    assert!(r.contains(&("node".to_owned(), UnmappedReason::NotInProjectFile)));
    assert!(r.contains(&(
        "php.ini.memory_limit".to_owned(),
        UnmappedReason::NotInProjectFile
    )));
    assert!(r.contains(&("databases".to_owned(), UnmappedReason::DatabaseNotCreated)));
    assert!(r.contains(&(
        "queue_workers.emails.processes".to_owned(),
        UnmappedReason::ProcessFieldIgnored
    )));
    assert!(r.contains(&(
        "processes.vite.restart".to_owned(),
        UnmappedReason::ProcessFieldIgnored
    )));
    assert!(r.contains(&("tasks".to_owned(), UnmappedReason::NotInProjectFile)));
    assert!(r.contains(&("hooks".to_owned(), UnmappedReason::NotInProjectFile)));
    t.file.validate().unwrap();
}

#[test]
fn local_overlay_example() {
    let c = ctx("shop", &no_claims);
    let t = translate(
        &inputs(&[
            (ENVKIT_JSON, DOCS_EXAMPLE),
            (ENVKIT_LOCAL_JSON, LOCAL_EXAMPLE),
        ]),
        &c,
    );
    let mut d: Vec<&str> = t.file.domains.iter().map(|d| d.as_str()).collect();
    d.sort_unstable();
    assert_eq!(d, vec!["*.shop", "shop-ana"]);
    assert_eq!(t.file.extensions.len(), 2);
    assert!(t
        .unmapped
        .iter()
        .any(|u| u.setting == "php.ini.memory_limit" && u.value == "1G"));
}

#[test]
fn schema_one_string_php() {
    let c = ctx("app", &no_claims);
    let t = translate(&inputs(&[(ENVKIT_JSON, r#"{"schema":1,"php":"8.3"}"#)]), &c);
    assert_eq!(t.file.php.map(|v| v.to_string()).as_deref(), Some("8.3"));
}

#[test]
fn unsafe_queue_name_and_unknown_key() {
    let c = ctx("app", &no_claims);
    let t = translate(
        &inputs(&[(
            ENVKIT_JSON,
            r#"{"schema":1,"queue_workers":[{"label":"q","queue":"a; rm -rf /"}],"future_key":1}"#,
        )]),
        &c,
    );
    assert!(t.file.processes.is_empty());
    let r = reasons(&t);
    assert!(r.contains(&(
        "queue_workers.q.queue".to_owned(),
        UnmappedReason::UnsafeValue
    )));
    assert!(r.contains(&("future_key".to_owned(), UnmappedReason::NotInProjectFile)));
}

#[test]
fn node_three_cases() {
    let c = ctx("app", &no_claims);
    let body = r#"{"schema":1,"node":"20"}"#;
    let t = translate(&inputs(&[(ENVKIT_JSON, body)]), &c);
    assert_eq!(
        reasons(&t),
        vec![("node".to_owned(), UnmappedReason::NotInProjectFile)]
    );
    let mut same = inputs(&[(ENVKIT_JSON, body)]);
    same.node_pin = Some("20".to_owned());
    assert!(translate(&same, &c).unmapped.is_empty());
    let mut other = inputs(&[(ENVKIT_JSON, body)]);
    other.node_pin = Some("22".to_owned());
    assert_eq!(
        reasons(&translate(&other, &c)),
        vec![("node".to_owned(), UnmappedReason::PinFileWins)]
    );
}

#[test]
fn a_json_float_php_version_is_refused_not_guessed() {
    let c = ctx("app", &no_claims);
    let t = translate(
        &inputs(&[(ENVKIT_JSON, r#"{"schema":2,"php":{"version":8.0}}"#)]),
        &c,
    );
    assert_eq!(t.file.php, None);
    assert!(reasons(&t).contains(&("php".to_owned(), UnmappedReason::InvalidValue)));
}
