use std::path::{Path, PathBuf};

use super::*;
use crate::import::test_support::{ctx, inputs, no_claims};
use crate::import::{has_settings, Tool};

fn registry(nginx: &[(&str, &str)], certs: &[&str], links: &[(&str, &str)]) -> Registry {
    Registry::parse(RegistryInput {
        config_json: br#"{"tld":"test","paths":["/u/.config/valet/Sites","/u/Sites"]}"#.to_vec(),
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
        roots: vec![PathBuf::from("/u/Sites")],
        children: children
            .iter()
            .map(|(n, d)| ((*n).to_owned(), PathBuf::from(d)))
            .collect(),
        ..ParkedListing::default()
    }
}

fn run(
    dir: &str,
    files: &[(&str, &str)],
    reg: Option<&Registry>,
    listing: Option<&ParkedListing>,
    derived: &str,
) -> Translation {
    let c = ctx(derived, &no_claims);
    translate(Path::new(dir), &inputs(files), reg, listing, false, &c)
}

fn php(t: &Translation) -> Option<String> {
    t.file.php.map(|v| v.to_string())
}

fn domains(t: &Translation) -> Vec<&str> {
    t.file.domains.iter().map(|d| d.as_str()).collect()
}

#[test]
fn isolation_marker_forms_win() {
    for marker in ["php@8.3", "83", "8.3"] {
        let head = format!("# ISOLATED_PHP_VERSION={marker}\nserver {{}}\n");
        let reg = registry(&[("app.test", &head)], &[], &[("app", "/p/app")]);
        let t = run(
            "/p/app",
            &[(VALETPHPRC, "8.1"), (VALETRC, "php=php@8.0\n")],
            Some(&reg),
            None,
            "app",
        );
        assert_eq!(php(&t).as_deref(), Some("8.3"), "{marker}");
    }
}

#[test]
fn a_php_at_marker_gives_the_bare_version() {
    let reg = registry(
        &[("app.test", "# ISOLATED_PHP_VERSION=php@8.1\n")],
        &[],
        &[("app", "/p/app")],
    );
    let t = run("/p/app", &[], Some(&reg), None, "app");
    assert_eq!(php(&t).as_deref(), Some("8.1"));
}

#[test]
fn valetphprc_beats_valetrc() {
    let t = run(
        "/p/app",
        &[(VALETRC, "PHP=php@8.1\n"), (VALETPHPRC, "php@8.2\n")],
        None,
        None,
        "app",
    );
    assert_eq!(php(&t).as_deref(), Some("8.2"));
    let t = run("/p/app", &[(VALETRC, "php=php@8.1\n")], None, None, "app");
    assert_eq!(php(&t).as_deref(), Some("8.1"));
}

#[test]
fn rc_files_are_herds_when_only_herd_knows_the_folder() {
    let c = ctx("app", &no_claims);
    let files = inputs(&[(VALETPHPRC, "8.2")]);
    let t = translate(Path::new("/p/app"), &files, None, None, true, &c);
    assert!(!t.is_evidence());
    let reg = registry(&[], &[], &[("app", "/p/app")]);
    let t = translate(Path::new("/p/app"), &files, Some(&reg), None, true, &c);
    assert_eq!(php(&t).as_deref(), Some("8.2"));
}

#[test]
fn isolated_alias_that_differs_is_conflicting() {
    let reg = registry(
        &[
            ("app.test", "# ISOLATED_PHP_VERSION=php@8.3\n"),
            ("alias.test", "# ISOLATED_PHP_VERSION=php@8.1\n"),
        ],
        &[],
        &[("app", "/p/app"), ("alias", "/p/app")],
    );
    let t = run("/p/app", &[], Some(&reg), None, "app");
    assert_eq!(php(&t).as_deref(), Some("8.3"));
    assert_eq!(domains(&t), vec!["alias"]);
    assert!(t
        .unmapped
        .iter()
        .any(|u| u.reason == UnmappedReason::Conflicting));
}

#[test]
fn alias_isolation_notes() {
    let cases: [(Option<&str>, &str, Option<UnmappedReason>); 5] = [
        (None, "latest", Some(UnmappedReason::InvalidValue)),
        (
            Some("php@8.3"),
            "latest",
            Some(UnmappedReason::InvalidValue),
        ),
        (None, "php@8.1", Some(UnmappedReason::Conflicting)),
        (
            Some("php@8.3"),
            "php@8.1",
            Some(UnmappedReason::Conflicting),
        ),
        (Some("php@8.3"), "8.3", None),
    ];
    for (primary, alias, want) in cases {
        let primary_head = primary.map(|v| format!("# ISOLATED_PHP_VERSION={v}\n"));
        let alias_head = format!("# ISOLATED_PHP_VERSION={alias}\n");
        let mut nginx = vec![("alias.test", alias_head.as_str())];
        if let Some(head) = &primary_head {
            nginx.push(("app.test", head.as_str()));
        }
        let reg = registry(&nginx, &[], &[("app", "/p/app"), ("alias", "/p/app")]);
        let t = run("/p/app", &[], Some(&reg), None, "app");
        let got: Vec<&UnmappedReason> = t
            .unmapped
            .iter()
            .filter(|u| u.setting == "isolation")
            .map(|u| &u.reason)
            .collect();
        assert_eq!(got, want.iter().collect::<Vec<_>>(), "{primary:?} {alias}");
    }
}

#[test]
fn certificate_only_https() {
    let reg = registry(&[], &["app.test.crt", "app.test.key"], &[("app", "/p/app")]);
    let t = run("/p/app", &[], Some(&reg), None, "app");
    assert_eq!(t.file.secure, Some(true));
    assert!(has_settings(&t.file));
    let plain = registry(&[], &[], &[("app", "/p/app")]);
    let t = run("/p/app", &[], Some(&plain), None, "app");
    assert_eq!(t.file.secure, None);
}

#[test]
fn parked_vs_linked_naming() {
    let reg = registry(&[], &[], &[("custom", "/u/Sites/folder")]);
    let listing = parked(&[("folder", "/u/Sites/folder")]);
    let names = identity(Path::new("/u/Sites/folder"), Some(&reg), Some(&listing));
    assert_eq!(names, vec!["folder".to_owned(), "custom".to_owned()]);
    let t = run("/u/Sites/folder", &[], Some(&reg), Some(&listing), "folder");
    assert_eq!(t.file.name, None);
    assert_eq!(domains(&t), vec!["custom"]);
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
        &[],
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
fn parked_name_linked_elsewhere_is_dropped() {
    let reg = registry(
        &[("folder.test", "# ISOLATED_PHP_VERSION=php@8.1\n")],
        &[],
        &[("folder", "/p/other")],
    );
    let listing = parked(&[("folder", "/u/Sites/folder")]);
    let names = identity(Path::new("/u/Sites/folder"), Some(&reg), Some(&listing));
    assert!(names.is_empty());
    let t = run("/u/Sites/folder", &[], Some(&reg), Some(&listing), "folder");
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
    let t = run(
        "/elsewhere/real-shop",
        &[],
        Some(&reg),
        Some(&listing),
        "real-shop",
    );
    assert_eq!(php(&t).as_deref(), Some("8.2"));
    assert_eq!(t.file.name.as_deref(), Some("shop"));
    assert!(Tool::Valet.has_registry());
}

#[test]
fn a_local_driver_is_noted_only_for_a_folder_valet_knows() {
    let reg = registry(&[], &[], &[("app", "/p/app")]);
    let t = run(
        "/p/app",
        &[(LOCAL_VALET_DRIVER, "<?php\n")],
        Some(&reg),
        None,
        "app",
    );
    assert!(t
        .unmapped
        .iter()
        .any(|u| u.setting == LOCAL_VALET_DRIVER && u.reason == UnmappedReason::NotInProjectFile));
    let t = run(
        "/p/app",
        &[(LOCAL_VALET_DRIVER, "<?php\n")],
        None,
        None,
        "app",
    );
    assert!(!t.is_evidence());
}

#[test]
fn a_proxy_without_a_stub_header_is_found_by_its_proxy_pass() {
    let bare = "server {\n    listen 80;\n    location / {\n        proxy_pass http://127.0.0.1:5173;\n    }\n}\n";
    let site =
        "server {\n    root /u/Sites/blog/public;\n    fastcgi_pass unix:/tmp/php.sock;\n}\n";
    let reg = registry(&[("vite.test", bare), ("blog.test", site)], &[], &[]);
    assert_eq!(
        reg.proxies,
        vec![RegistryProxy {
            name: "vite".to_owned(),
            url: "http://127.0.0.1:5173".to_owned(),
            secure: false
        }]
    );
    let reg = registry(&[("vite.test", bare)], &["vite.test.crt"], &[]);
    assert!(reg.proxies.iter().all(|p| p.secure));
    assert_eq!(reg.proxies.len(), 1);
}

#[test]
fn a_linked_site_with_a_proxy_pass_is_not_a_proxy() {
    let conf = "server {\n    proxy_pass http://127.0.0.1:8000;\n}\n";
    let reg = registry(&[("app.test", conf)], &[], &[("app", "/p/app")]);
    assert!(reg.proxies.is_empty());
}

#[test]
fn a_php_site_with_a_proxied_sub_location_is_not_a_proxy() {
    let site = "server {\n    root /u/Sites/chat/public;\n    location /app {\n        proxy_pass http://127.0.0.1:8080;\n    }\n    location ~ [^/]\\.php(/|$) {\n        fastcgi_pass \"unix:/u/.config/valet/valet.sock\";\n    }\n}\n";
    let reg = registry(&[("chat.test", site)], &["chat.test.crt"], &[]);
    assert!(reg.proxies.is_empty());
    let stub = format!("# valet stub: proxy.valet.conf\n{site}");
    let reg = registry(&[("chat.test", &stub)], &[], &[]);
    assert_eq!(reg.proxies.len(), 1);
}

#[test]
fn only_an_active_fastcgi_pass_directive_marks_a_php_site() {
    let cases = [
        ("    # fastcgi_pass unix:/old.sock;\n", 1),
        ("    fastcgi_pass_header X-Accel;\n", 1),
        ("    fastcgi_pass unix:/u/.config/valet/valet.sock;\n", 0),
        ("    location ~ \\.php$ {fastcgi_pass unix:/v.sock;}\n", 0),
    ];
    for (extra, proxies) in cases {
        let conf = format!("server {{\n    location / {{\n        proxy_pass http://127.0.0.1:3000;\n    }}\n{extra}}}\n");
        let reg = registry(&[("api.test", &conf)], &[], &[]);
        assert_eq!(reg.proxies.len(), proxies, "{extra}");
    }
}

#[test]
fn only_an_active_proxy_pass_directive_sets_the_upstream() {
    let cases = [
        (
            "# proxy_pass http://127.0.0.1:3000;\n        proxy_pass http://127.0.0.1:4000;",
            Some("http://127.0.0.1:4000"),
        ),
        (
            "proxy_pass http://127.0.0.1:4000; # proxy_pass http://127.0.0.1:3000;",
            Some("http://127.0.0.1:4000"),
        ),
        ("proxy_pass_header X-Up;", None),
        ("# proxy_pass http://127.0.0.1:3000;", None),
        ("proxy_pass $upstream;", None),
    ];
    for (directive, want) in cases {
        let conf = format!("server {{\n    location / {{\n        {directive}\n    }}\n}}\n");
        let reg = registry(&[("api.test", &conf)], &[], &[]);
        let got: Vec<&str> = reg.proxies.iter().map(|p| p.url.as_str()).collect();
        assert_eq!(got, want.into_iter().collect::<Vec<_>>(), "{directive}");
    }
}

#[test]
fn a_cut_short_nginx_file_is_never_a_proxy() {
    let limit = usize::try_from(crate::import::NGINX_HEAD_BYTES).unwrap();
    let head = "server {\n    location / {\n        proxy_pass http://127.0.0.1:3000;\n    }\n";
    let full = format!("{head}{}}}\n", " ".repeat(limit - head.len() - 2));
    assert_eq!(full.len(), limit);
    let reg = registry(&[("api.test", &full)], &[], &[]);
    assert_eq!(reg.proxies.len(), 1);
    let cut = format!("{full} ");
    let reg = registry(&[("api.test", &cut)], &[], &[]);
    assert!(reg.proxies.is_empty());
    let marker = format!("# ISOLATED_PHP_VERSION=php@8.2\n{cut}");
    let reg = registry(&[("app.test", &marker)], &[], &[]);
    assert_eq!(
        reg.isolation.get("app").map(String::as_str),
        Some("php@8.2")
    );
}
