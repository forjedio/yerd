//! French rendering of daemon replies in `map.rs`. A separate test binary, so
//! setting the process-wide language cell can never race the English
//! assertions in the unit tests.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use yerd_core::{Language, PhpVersion, Site};
use yerd_ipc::{Response, SiteEntry};

fn linked_site() -> SiteEntry {
    SiteEntry {
        php_pinned: false,
        site: Site::linked("foo", "/srv/foo", PhpVersion::new(8, 3)).unwrap(),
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
fn french_tables_keep_english_columns_with_french_prose_and_plurals() {
    yerd::i18n::init(Language::Fr);

    let sites = yerd::map::render(
        &Response::Sites {
            sites: vec![linked_site()],
        },
        false,
    );
    let header = sites.stdout.lines().next().unwrap();
    assert_eq!(
        header,
        "NAME\tKIND\tPHP\tSECURE\tSERVED\tDOCROOT\tFRONT-CTRL"
    );
    assert!(sites.stdout.contains("\tlinked\t"), "{}", sites.stdout);
    assert!(sites.stdout.contains("\tdirect"), "{}", sites.stdout);

    let empty = yerd::map::render(&Response::Sites { sites: vec![] }, false);
    assert_eq!(empty.stdout, "aucun site");

    let zero = yerd::map::render(
        &Response::BucketStats {
            objects: 0,
            bytes: 0,
        },
        false,
    );
    assert_eq!(zero.stdout, "0 objet, 0 B (0 octet)");

    let many = yerd::map::render(
        &Response::BucketStats {
            objects: 2,
            bytes: 2048,
        },
        false,
    );
    assert_eq!(many.stdout, "2 objets, 2 KiB (2048 octets)");

    let setup = yerd::map::render(
        &Response::RemoteSetup {
            code: "c".into(),
            url: "http://192.0.2.1:8080/remote-setup?code=c".into(),
            script_sha256: "ab".into(),
            expires_in_secs: 60,
        },
        false,
    );
    assert!(
        setup
            .stdout
            .starts_with("Exécutez ceci sur l'AUTRE appareil"),
        "{}",
        setup.stdout
    );
    assert!(
        setup
            .stdout
            .contains("Le code expire dans 1 minute et n'est utilisable qu'une fois.\nC'est"),
        "{}",
        setup.stdout
    );
    assert!(
        setup
            .stdout
            .ends_with("\nsur l'appareil :  sudo bash yerd-setup.sh uninstall"),
        "{}",
        setup.stdout
    );

    let json = yerd::map::render(&Response::Sites { sites: vec![] }, true);
    assert!(json.stdout.contains("\"sites\""), "{}", json.stdout);

    yerd::i18n::init(Language::En);
    let english = yerd::map::render(
        &Response::BucketStats {
            objects: 0,
            bytes: 0,
        },
        false,
    );
    assert_eq!(english.stdout, "0 objects, 0 B (0 bytes)");
}
