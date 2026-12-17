use std::path::Path;

use super::test_support::{ctx, inputs, no_claims};
use super::*;

#[test]
fn normalise_php_accepts_every_spelling() {
    let cases = [
        ("8.2", Some("8.2")),
        ("8.2.12", Some("8.2")),
        ("php@8.2", Some("8.2")),
        ("php8.2", Some("8.2")),
        ("php82", Some("8.2")),
        ("82", Some("8.2")),
        ("\"8.3\"", Some("8.3")),
        (" 8.4 ", Some("8.4")),
        ("latest", None),
        ("8", None),
        ("8.x", None),
        ("", None),
        ("php@", None),
    ];
    for (raw, want) in cases {
        let got = normalise_php(raw).map(|v| v.to_string());
        assert_eq!(got.as_deref(), want, "{raw}");
    }
}

#[test]
fn host_to_subpart_table() {
    let cases = [
        ("shop.test", "test", Ok("shop")),
        ("shop", "test", Ok("shop")),
        ("*.shop.test", "test", Ok("*.shop")),
        ("shop.test.", "test", Ok("shop")),
        ("API.Shop.test", "test", Ok("api.shop")),
        ("shop.local", "test", Ok("shop.local")),
        ("shop.local", "local", Ok("shop")),
        ("a.*.b", "test", Err(UnmappedReason::InvalidValue)),
        ("bücher.test", "test", Err(UnmappedReason::InvalidValue)),
    ];
    for (host, tld, want) in cases {
        let got = host_to_subpart(host, tld).map(|d| d.as_str().to_owned());
        assert_eq!(got, want.map(str::to_owned), "{host}");
    }
}

#[test]
fn map_service_table() {
    let cases = [
        ("mysql", Some("8.0.36"), Ok(("mysql", "8.0"))),
        ("mysql", None, Ok(("mysql", "*"))),
        ("postgresql", Some("16"), Ok(("postgres", "16"))),
        ("pgsql", None, Ok(("postgres", "*"))),
        ("valkey", Some("7.2"), Ok(("redis", "7.2"))),
        ("mariadb", Some("latest"), Ok(("mariadb", "*"))),
        ("meilisearch", None, Ok(("meilisearch", "*"))),
        ("mongodb", Some("7.0.1"), Ok(("mongodb", "7.0"))),
        ("typesense", None, Err(UnmappedReason::ServiceUnsupported)),
        ("minio", None, Err(UnmappedReason::ServiceUnsupported)),
        ("reverb", None, Err(UnmappedReason::ServiceUnsupported)),
        ("mailpit", None, Err(UnmappedReason::ServiceUnsupported)),
    ];
    for (name, version, want) in cases {
        let got = map_service(name, version);
        assert_eq!(
            got,
            want.map(|(e, v)| (e.to_owned(), v.to_owned())),
            "{name}"
        );
    }
}

fn claims_acme(label: &str) -> Option<String> {
    (label == "taken" || label == "owned.acme").then(|| "other".to_owned())
}

#[test]
fn finish_drops_claimed_apex_and_invalid_domains() {
    let mut file = ProjectFile::default();
    file.name = Some("acme".to_owned());
    file.domains = vec![
        Domain::parse_subpart("acme").unwrap(),
        Domain::parse_subpart("owned.acme").unwrap(),
        Domain::parse_subpart("api.acme").unwrap(),
        Domain::parse_subpart("api.acme.test").unwrap(),
        Domain::parse_subpart(&format!("{}.acme", vec!["a".repeat(61); 4].join("."))).unwrap(),
    ];
    let c = ctx("folder", &claims_acme);
    let t = finish(file, Vec::new(), &c);
    assert_eq!(t.file.name.as_deref(), Some("acme"));
    assert_eq!(
        t.file.domains,
        vec![Domain::parse_subpart("api.acme").unwrap()]
    );
    assert!(t.unmapped.iter().any(|u| u.value == "owned.acme"
        && u.reason
            == UnmappedReason::Claimed {
                by: "other".to_owned()
            }));
    assert!(t
        .unmapped
        .iter()
        .any(|u| u.value == "api.acme.test" && u.reason == UnmappedReason::InvalidValue));
    t.file.validate().unwrap();
    t.file.validate_for_tld("test").unwrap();
}

#[test]
fn finish_clears_a_claimed_name() {
    let mut file = ProjectFile::default();
    file.name = Some("taken".to_owned());
    file.php = Some(PhpVersion::from_str("8.3").unwrap());
    let c = ctx("folder", &claims_acme);
    let t = finish(file, Vec::new(), &c);
    assert_eq!(t.file.name, None);
    assert_eq!(
        t.unmapped,
        vec![Unmapped::new(
            "name",
            "taken",
            UnmappedReason::Claimed {
                by: "other".to_owned()
            }
        )]
    );
}

#[test]
fn finish_drops_a_name_equal_to_the_derived_one() {
    let mut file = ProjectFile::default();
    file.name = Some("folder".to_owned());
    let c = ctx("folder", &no_claims);
    let t = finish(file, Vec::new(), &c);
    assert_eq!(t.file.name, None);
    assert!(!has_settings(&t.file));
}

#[test]
fn finish_makes_process_names_unique_and_clears_invalid_fields() {
    let mut file = ProjectFile::default();
    file.processes = vec![
        imported_process("queue", "php artisan queue:work", None).unwrap(),
        imported_process("queue", "php artisan queue:work --queue=b", None).unwrap(),
    ];
    file.node = Some("not a selector!".to_owned());
    let c = ctx("folder", &no_claims);
    let t = finish(file, Vec::new(), &c);
    let names: Vec<&str> = t.file.processes.iter().map(SiteProcess::name).collect();
    assert_eq!(names, vec!["queue", "queue-2"]);
    assert_eq!(t.file.node, None);
    assert!(t.unmapped.iter().any(|u| u.setting == "node"));
    t.file.validate().unwrap();
}

#[test]
fn pin_comparison_uses_the_shared_components() {
    assert!(!pin_differs("22", "v22.11"));
    assert!(pin_differs("20", "22"));
    assert!(pin_differs("lts/iron", "22"));
    assert!(!pin_differs("v18.1.0", "18"));
    assert!(pin_differs("22.12", "22.11"));
    assert!(!pin_differs("v22.11", "22.11"));
    assert!(!pin_differs("22.11.0", "22.11"));
    assert!(pin_differs("22.11.1", "22.11.0"));
}

#[test]
fn process_slug_table() {
    assert_eq!(process_slug("Dev Server"), "dev-server");
    assert_eq!(process_slug("emails"), "emails");
    assert_eq!(process_slug("--"), "process");
    assert_eq!(process_slug(&"x".repeat(40)).len(), MAX_NAME_LEN);
}

const BOMB: &str = "a: &a [\"lol\",\"lol\",\"lol\",\"lol\",\"lol\",\"lol\",\"lol\",\"lol\",\"lol\"]
b: &b [*a,*a,*a,*a,*a,*a,*a,*a,*a]
c: &c [*b,*b,*b,*b,*b,*b,*b,*b,*b]
d: &d [*c,*c,*c,*c,*c,*c,*c,*c,*c]
e: &e [*d,*d,*d,*d,*d,*d,*d,*d,*d]
f: &f [*e,*e,*e,*e,*e,*e,*e,*e,*e]
g: &g [*f,*f,*f,*f,*f,*f,*f,*f,*f]
h: &h [*g,*g,*g,*g,*g,*g,*g,*g,*g]
i: &i [*h,*h,*h,*h,*h,*h,*h,*h,*h]
";

#[test]
fn alias_bomb_is_rejected_by_the_budget() {
    let got = parse_yaml::<serde_json::Value>("bomb.yaml", BOMB.as_bytes(), COMMITTED_MAX_BYTES);
    assert!(matches!(got, Err(ImportError::Yaml { .. })), "{got:?}");
}

#[test]
fn oversize_input_is_too_large() {
    let big = vec![b'a'; (COMMITTED_MAX_BYTES + 1) as usize];
    let got = parse_yaml::<serde_json::Value>("big.yaml", &big, COMMITTED_MAX_BYTES);
    assert_eq!(
        got.unwrap_err(),
        ImportError::TooLarge {
            file: "big.yaml".to_owned(),
            limit: COMMITTED_MAX_BYTES
        }
    );
    let got = parse_json::<serde_json::Value>("big.json", &[0xff, 0xfe], COMMITTED_MAX_BYTES);
    assert!(matches!(got, Err(ImportError::NotUtf8 { .. })));
}

#[test]
fn unquoted_yaml_numbers_read_as_text() {
    #[derive(Deserialize)]
    struct W {
        php: Scalar,
    }
    for (yaml, want) in [
        ("php: 8.3\n", "8.3"),
        ("php: 8.0\n", "8.0"),
        ("php: 10.10\n", "10.10"),
        ("php: 1.10\n", "1.10"),
        ("php: '8.0'\n", "8.0"),
        ("php: 8\n", "8"),
    ] {
        let w: W = parse_yaml("x", yaml.as_bytes(), COMMITTED_MAX_BYTES).unwrap();
        assert_eq!(w.php.text(), want, "{yaml}");
    }
}

fn herd_parked_registries(dir: &Path) -> Registries {
    let mut regs = Registries::default();
    regs.herd = Some(
        valet::Registry::parse(valet::RegistryInput {
            config_json: br#"{"tld":"test","paths":["/home/u/Herd"]}"#.to_vec(),
            ..Default::default()
        })
        .unwrap(),
    );
    regs.parked.insert(
        Tool::Herd,
        ParkedListing {
            roots: vec![PathBuf::from("/home/u/Herd")],
            children: vec![("app".to_owned(), dir.to_path_buf())],
            missing: Vec::new(),
            ..ParkedListing::default()
        },
    );
    regs
}

#[test]
fn detect_table() {
    let dir = Path::new("/home/u/Herd/app");
    let c = ctx("app", &no_claims);
    let none = Registries::default();
    assert!(detect(dir, &inputs(&[]), &herd_parked_registries(dir), &c).is_empty());
    let mut pin_only = inputs(&[(".nvmrc", "20")]);
    pin_only.node_pin = Some("20".to_owned());
    assert!(detect(dir, &pin_only, &none, &c).is_empty());
    assert!(detect(dir, &inputs(&[(PHP_VERSION_FILE, "8.3")]), &none, &c).is_empty());
    let mut ancestor = inputs(&[]);
    ancestor.ancestor_flockrc = vec![b"php=8.3\n".to_vec()];
    assert!(detect(dir, &ancestor, &none, &c).is_empty());
    let mut unreadable = Registries::default();
    unreadable.unreadable.insert(
        Tool::Herd,
        vec![Unmapped::new(
            "config.json",
            "",
            UnmappedReason::Unreadable {
                message: "too large".to_owned(),
            },
        )],
    );
    assert!(detect(dir, &inputs(&[]), &unreadable, &c).is_empty());
    assert_eq!(
        detect(dir, &inputs(&[(FLOCKRC, "php=8.3\n")]), &none, &c),
        vec![Tool::Flock]
    );
    assert_eq!(
        detect(
            dir,
            &inputs(&[(FLOCKRC, "php=8.3\n"), (HERD_YML, "php: '8.2'\n")]),
            &none,
            &c
        ),
        vec![Tool::Herd, Tool::Flock]
    );
}

fn with_valet_link(mut regs: Registries, dir: &Path) -> Registries {
    regs.valet = Some(
        valet::Registry::parse(valet::RegistryInput {
            config_json: br#"{"tld":"test","paths":[]}"#.to_vec(),
            links: vec![("app".to_owned(), dir.to_path_buf())],
            ..Default::default()
        })
        .unwrap(),
    );
    regs
}

#[test]
fn valet_rc_files_belong_to_herd_only_when_herd_knows_the_folder() {
    let dir = Path::new("/home/u/Herd/app");
    let c = ctx("app", &no_claims);
    let rc = inputs(&[(VALETRC, "php=php@8.2\n")]);
    let rc_and_manifest = inputs(&[(VALETRC, "php=php@8.2\n"), (HERD_YML, "name: app\n")]);
    let none = Registries::default();
    let cases = [
        (&rc, none.clone(), vec![Tool::Valet]),
        (&rc_and_manifest, none.clone(), vec![Tool::Herd]),
        (&rc, herd_parked_registries(dir), vec![Tool::Herd]),
        (
            &rc,
            with_valet_link(Registries::default(), dir),
            vec![Tool::Valet],
        ),
        (
            &rc,
            with_valet_link(herd_parked_registries(dir), dir),
            vec![Tool::Herd, Tool::Valet],
        ),
    ];
    for (folder, regs, want) in cases {
        assert_eq!(detect(dir, folder, &regs, &c), want);
    }
}

#[test]
fn translate_uses_ancestor_flockrc_only_once_detected() {
    let dir = Path::new("/p/app");
    let c = ctx("app", &no_claims);
    let none = Registries::default();
    let mut both = inputs(&[(FLOCKRC, "root=public\n")]);
    both.ancestor_flockrc = vec![b"php=8.3\n".to_vec()];
    let t = translate(Tool::Flock, dir, &both, &none, &c).unwrap();
    assert_eq!(t.file.php.map(|v| v.to_string()).as_deref(), Some("8.3"));
    let mut only = inputs(&[]);
    only.ancestor_flockrc = vec![b"php=8.3\n".to_vec()];
    assert!(translate(Tool::Flock, dir, &only, &none, &c).is_none());
}
