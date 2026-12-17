use std::path::{Path, PathBuf};

use super::*;
use crate::import::{flock, lerd, valet, ParkedListing, HERD_YML, VALETRC};

fn no_files(_: &Path) -> FolderInputs {
    FolderInputs::default()
}

const VALET_FAMILY: [Tool; 2] = [Tool::Herd, Tool::Valet];

fn herd_registries(
    links: &[(&str, &str)],
    nginx: &[(&str, &str)],
    children: &[(&str, &str)],
) -> Registries {
    family_registries(Tool::Herd, links, nginx, children)
}

fn family_registries(
    tool: Tool,
    links: &[(&str, &str)],
    nginx: &[(&str, &str)],
    children: &[(&str, &str)],
) -> Registries {
    let mut regs = Registries::default();
    let registry = Some(
        valet::Registry::parse(valet::RegistryInput {
            config_json: br#"{"tld":"test","paths":["/u/Herd"]}"#.to_vec(),
            links: links
                .iter()
                .map(|(n, t)| ((*n).to_owned(), PathBuf::from(t)))
                .collect(),
            certificates: Vec::new(),
            nginx: nginx
                .iter()
                .map(|(n, b)| ((*n).to_owned(), b.as_bytes().to_vec()))
                .collect(),
        })
        .unwrap(),
    );
    if tool == Tool::Valet {
        regs.valet = registry;
    } else {
        regs.herd = registry;
    }
    regs.parked.insert(
        tool,
        ParkedListing {
            roots: vec![PathBuf::from("/u/Herd")],
            children: children
                .iter()
                .map(|(n, d)| ((*n).to_owned(), PathBuf::from(d)))
                .collect(),
            missing: Vec::new(),
            ..ParkedListing::default()
        },
    );
    regs
}

fn lerd_registries(sites: &str, roots: &[&str]) -> Registries {
    let mut reg = lerd::Registry::parse(None, Some(sites.as_bytes())).unwrap();
    for site in &mut reg.sites {
        site.canonical_path = Some(site.path.clone());
        site.canonical_parent = site.path.parent().map(Path::to_path_buf);
    }
    let mut regs = Registries::default();
    regs.lerd = Some(reg);
    regs.parked.insert(
        Tool::Lerd,
        ParkedListing {
            roots: roots.iter().map(PathBuf::from).collect(),
            ..ParkedListing::default()
        },
    );
    regs
}

fn site<'a>(plan: &'a BulkPlan, name: &str) -> &'a BulkSite {
    plan.sites.iter().find(|s| s.name == name).unwrap()
}

#[test]
fn conflicts_by_kind() {
    let existing = ExistingYerd {
        parked_roots: Vec::new(),
        sites: vec![
            ExistingSite {
                name: "taken".to_owned(),
                dir: Some("/elsewhere".into()),
                domains: Vec::new(),
            },
            ExistingSite {
                name: "minio".to_owned(),
                dir: None,
                domains: Vec::new(),
            },
        ],
    };
    let mut regs = lerd_registries(
        "sites:\n  - name: taken\n    path: /p/taken\n  - name: gone\n    path: /p/gone\n  - name: 'Bad Name!!'\n    path: /p/bad\n",
        &[],
    );
    if let Some(reg) = regs.lerd.as_mut() {
        reg.sites[1].canonical_path = None;
    }
    let plan = plan_bulk(Tool::Lerd, &regs, &no_files, &existing, "test");
    assert_eq!(
        site(&plan, "taken").conflict,
        Some(Conflict::NameTaken {
            by: "taken".to_owned()
        })
    );
    assert_eq!(site(&plan, "gone").conflict, Some(Conflict::FolderMissing));
    assert_eq!(site(&plan, "bad-name").action, SiteAction::Link);

    let mut fregs = Registries::default();
    fregs.flock = Some(
        flock::Registry::parse(
            br#"{"proxies":[
                {"name":"minio","upstream":"http://127.0.0.1:9000"},
                {"name":"a.b","upstream":"http://127.0.0.1:1"},
                {"name":"bad","upstream":"ftp://x"},
                {"name":"ok","upstream":"http://127.0.0.1:3000","secured":true,"command":"npm start"}]}"#,
        )
        .unwrap(),
    );
    let plan = plan_bulk(Tool::Flock, &fregs, &no_files, &existing, "test");
    let conflicts: Vec<Option<Conflict>> =
        plan.proxies.iter().map(|p| p.conflict.clone()).collect();
    assert_eq!(
        conflicts,
        vec![
            Some(Conflict::NameTaken {
                by: "minio".to_owned()
            }),
            Some(Conflict::InvalidName),
            Some(Conflict::InvalidUpstream),
            None,
        ]
    );
    assert!(plan.proxies[3].secure);
    assert_eq!(
        plan.proxies[3].unmapped[0].reason,
        UnmappedReason::ProcessFieldIgnored
    );
}

#[test]
fn already_parked_roots_and_missing_roots() {
    for tool in VALET_FAMILY {
        let mut regs = family_registries(tool, &[], &[], &[]);
        if let Some(listing) = regs.parked.get_mut(&tool) {
            listing.missing.push(PathBuf::from("/u/Gone"));
        }
        let existing = ExistingYerd {
            parked_roots: vec![PathBuf::from("/u/Herd")],
            sites: Vec::new(),
        };
        let plan = plan_bulk(tool, &regs, &no_files, &existing, "test");
        assert_eq!(
            plan.parked,
            vec![BulkParked {
                path: "/u/Herd".into(),
                already_parked: true
            }],
            "{tool:?}"
        );
        assert_eq!(plan.unmapped[0].setting, "paths", "{tool:?}");
        assert_eq!(plan.unmapped[0].value, "/u/Gone", "{tool:?}");
    }

    let mut lregs = lerd_registries("sites: []\n", &[]);
    lregs
        .parked
        .get_mut(&Tool::Lerd)
        .unwrap()
        .missing
        .push("/x".into());
    let plan = plan_bulk(
        Tool::Lerd,
        &lregs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    assert_eq!(plan.unmapped[0].setting, "parked_directories");

    let mut fregs = Registries::default();
    fregs.flock = Some(flock::Registry::default());
    fregs.parked.insert(
        Tool::Flock,
        ParkedListing {
            missing: vec!["/y".into()],
            ..ParkedListing::default()
        },
    );
    let plan = plan_bulk(
        Tool::Flock,
        &fregs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    assert_eq!(plan.unmapped[0].setting, "parked");
}

#[test]
fn unreadable_registry_is_a_plan_note() {
    let mut regs = Registries::default();
    regs.unreadable.insert(
        Tool::Lerd,
        vec![Unmapped::new(
            "sites.yaml",
            "",
            UnmappedReason::Unreadable {
                message: "bad".to_owned(),
            },
        )],
    );
    let plan = plan_bulk(
        Tool::Lerd,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    assert_eq!(plan.unmapped.len(), 1);
}

#[test]
fn existing_project_file_is_skipped() {
    let regs = lerd_registries(
        "sites:\n  - name: app\n    path: /p/app\n    php_version: '8.1'\n",
        &[],
    );
    let with_file = |_: &Path| FolderInputs {
        has_project_file: true,
        ..FolderInputs::default()
    };
    let plan = plan_bulk(
        Tool::Lerd,
        &regs,
        &with_file,
        &ExistingYerd::default(),
        "test",
    );
    assert!(site(&plan, "app").project_file_exists);
    assert!(site(&plan, "app").translation.is_none());
}

#[test]
fn herd_proxies_and_parked_isolation() {
    for tool in VALET_FAMILY {
        proxies_and_parked_isolation(tool);
    }
}

fn proxies_and_parked_isolation(tool: Tool) {
    let regs = family_registries(
        tool,
        &[],
        &[
            (
                "vite.test",
                "# valet stub: proxy.valet.conf\nproxy_pass http://127.0.0.1:5173;\n",
            ),
            ("shop.test", "# ISOLATED_PHP_VERSION=php@8.2\n"),
        ],
        &[("shop", "/u/Herd/shop"), ("plain", "/u/Herd/plain")],
    );
    let plan = plan_bulk(tool, &regs, &no_files, &ExistingYerd::default(), "test");
    assert_eq!(plan.proxies[0].name, "vite");
    assert_eq!(plan.sites.len(), 1);
    let shop = site(&plan, "shop");
    assert_eq!(shop.kind, SiteKind::Parked);
    assert_eq!(shop.action, SiteAction::Skip);
    assert_eq!(
        shop.translation
            .as_ref()
            .unwrap()
            .file
            .php
            .map(|v| v.to_string())
            .as_deref(),
        Some("8.2")
    );
}

#[test]
fn lerd_parked_entries_are_not_linked() {
    let regs = lerd_registries(
        "sites:\n  - name: app\n    path: /home/u/Lerd/app\n    php_version: '8.1'\n",
        &["/home/u/Lerd"],
    );
    let plan = plan_bulk(
        Tool::Lerd,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    assert_eq!(site(&plan, "app").kind, SiteKind::Parked);
    assert_eq!(site(&plan, "app").action, SiteAction::Skip);
}

#[test]
fn lerd_symlinked_entries_match_by_canonical_path() {
    let mut regs = lerd_registries(
        "sites:\n  - name: app\n    path: /home/u/Lerd/app\n    php_version: '8.1'\n  - name: app2\n    path: /p/link\n    php_version: '8.1'\n",
        &["/home/u/Lerd"],
    );
    if let Some(reg) = regs.lerd.as_mut() {
        reg.sites[0].canonical_path = Some("/real/app".into());
        reg.sites[1].canonical_path = Some("/real/app".into());
    }
    let plan = plan_bulk(
        Tool::Lerd,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    assert_eq!(plan.sites.len(), 1);
    assert_eq!(plan.sites[0].dir, PathBuf::from("/real/app"));
    assert_eq!(plan.sites[0].kind, SiteKind::Parked);
}

#[test]
fn herd_parked_child_named_like_a_link_elsewhere_conflicts() {
    for tool in VALET_FAMILY {
        parked_child_named_like_a_link_elsewhere_conflicts(tool);
    }
}

fn parked_child_named_like_a_link_elsewhere_conflicts(tool: Tool) {
    let regs = family_registries(
        tool,
        &[("shop", "/p/other")],
        &[],
        &[("shop", "/u/Herd/shop")],
    );
    let plan = plan_bulk(tool, &regs, &no_files, &ExistingYerd::default(), "test");
    let parked = plan
        .sites
        .iter()
        .find(|s| s.dir == Path::new("/u/Herd/shop"))
        .unwrap();
    assert_eq!(parked.conflict, Some(Conflict::LinkedElsewhere));
    let linked = plan
        .sites
        .iter()
        .find(|s| s.dir == Path::new("/p/other"))
        .unwrap();
    assert_eq!(linked.action, SiteAction::Link);
}

#[test]
fn herd_alias_into_parked_project_is_one_parked_site() {
    let regs = herd_registries(
        &[("alias", "/u/Herd/shop")],
        &[],
        &[("shop", "/u/Herd/shop")],
    );
    let plan = plan_bulk(
        Tool::Herd,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    assert_eq!(plan.sites.len(), 1);
    let shop = &plan.sites[0];
    assert_eq!(shop.kind, SiteKind::Parked);
    assert_ne!(shop.action, SiteAction::Link);
    let domains: Vec<&str> = shop
        .translation
        .as_ref()
        .unwrap()
        .file
        .domains
        .iter()
        .map(|d| d.as_str())
        .collect();
    assert_eq!(domains, vec!["alias"]);
}

#[test]
fn flock_entry_for_parked_folder_is_one_parked_site() {
    let mut regs = Registries::default();
    let mut reg = flock::Registry::parse(
        br#"{"parked":["/u/Sites"],"sites":[{"name":"app","path":"/u/Sites/app","php":"8.2"}]}"#,
    )
    .unwrap();
    reg.sites[0].canonical_path = Some("/u/Sites/app".into());
    regs.flock = Some(reg);
    regs.parked.insert(
        Tool::Flock,
        ParkedListing {
            roots: vec!["/u/Sites".into()],
            children: vec![("app".to_owned(), "/u/Sites/app".into())],
            missing: Vec::new(),
            ..ParkedListing::default()
        },
    );
    let plan = plan_bulk(
        Tool::Flock,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    assert_eq!(plan.sites.len(), 1);
    assert_eq!(plan.sites[0].kind, SiteKind::Parked);
    assert_eq!(
        plan.sites[0]
            .translation
            .as_ref()
            .unwrap()
            .file
            .php
            .map(|v| v.to_string())
            .as_deref(),
        Some("8.2")
    );
}

#[test]
fn linked_site_with_settings_and_committed_files() {
    let regs = herd_registries(&[("blog", "/p/blog")], &[], &[]);
    let files = |dir: &Path| {
        let mut inputs = FolderInputs::default();
        if dir == Path::new("/p/blog") {
            inputs
                .files
                .insert(HERD_YML.to_owned(), Ok(b"php: '8.3'\n".to_vec()));
        }
        inputs
    };
    let existing = ExistingYerd {
        parked_roots: Vec::new(),
        sites: vec![ExistingSite {
            name: "blog".to_owned(),
            dir: Some("/p/blog".into()),
            domains: Vec::new(),
        }],
    };
    let plan = plan_bulk(Tool::Herd, &regs, &files, &existing, "test");
    let blog = site(&plan, "blog");
    assert_eq!(
        blog.action,
        SiteAction::AlreadySite {
            yerd_name: "blog".to_owned()
        }
    );
    assert!(crate::import::has_settings(
        &blog.translation.as_ref().unwrap().file
    ));
}

#[test]
fn parked_site_with_only_notes_stays_in_the_plan() {
    let regs = lerd_registries(
        "sites:\n  - name: app\n    path: /home/u/Lerd/app\n    runtime: frankenphp\n",
        &["/home/u/Lerd"],
    );
    let plan = plan_bulk(
        Tool::Lerd,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    let app = site(&plan, "app");
    assert_eq!(app.action, SiteAction::Skip);
    let translation = app.translation.as_ref().unwrap();
    assert!(!crate::import::has_settings(&translation.file));
    assert!(translation
        .unmapped
        .iter()
        .any(|u| u.reason == UnmappedReason::RuntimeUnsupported));
}

#[test]
fn proxy_named_like_a_planned_site_conflicts() {
    let regs = herd_registries(
        &[],
        &[
            (
                "plain.test",
                "# valet stub: proxy.valet.conf\nproxy_pass http://127.0.0.1:5173;\n",
            ),
            (
                "api.test",
                "# valet stub: proxy.valet.conf\nproxy_pass http://127.0.0.1:5175;\n",
            ),
        ],
        &[("plain", "/u/Herd/plain")],
    );
    let plan = plan_bulk(
        Tool::Herd,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    let conflict = |name: &str| {
        plan.proxies
            .iter()
            .find(|p| p.name == name)
            .and_then(|p| p.conflict.clone())
    };
    assert_eq!(
        conflict("plain"),
        Some(Conflict::NameTaken {
            by: "plain".to_owned()
        })
    );
    assert_eq!(conflict("api"), None);
}

#[test]
fn flock_proxy_named_like_a_linked_site_conflicts() {
    let mut regs = Registries::default();
    let mut reg = flock::Registry::parse(
        br#"{"sites":[{"name":"blog","path":"/p/blog"}],"proxies":[{"name":"blog","upstream":"http://127.0.0.1:9000"},{"name":"minio","upstream":"http://127.0.0.1:9001"}]}"#,
    )
    .unwrap();
    reg.sites[0].canonical_path = Some("/p/blog".into());
    regs.flock = Some(reg);
    let plan = plan_bulk(
        Tool::Flock,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    let conflict = |name: &str| {
        plan.proxies
            .iter()
            .find(|p| p.name == name)
            .and_then(|p| p.conflict.clone())
    };
    assert_eq!(
        conflict("blog"),
        Some(Conflict::NameTaken {
            by: "blog".to_owned()
        })
    );
    assert_eq!(conflict("minio"), None);
}

#[test]
fn a_symlinked_parked_child_records_the_root_it_was_listed_under() {
    for tool in VALET_FAMILY {
        let mut regs = family_registries(tool, &[], &[], &[("app", "/elsewhere/app")]);
        if let Some(listing) = regs.parked.get_mut(&tool) {
            listing
                .child_roots
                .insert("/elsewhere/app".into(), "/u/Herd".into());
        }
        let plan = plan_bulk(
            tool,
            &regs,
            &|_: &Path| FolderInputs {
                files: [(VALETRC.to_owned(), Ok(b"php=8.2\n".to_vec()))]
                    .into_iter()
                    .collect(),
                ..FolderInputs::default()
            },
            &ExistingYerd::default(),
            "test",
        );
        assert_eq!(
            site(&plan, "app").parked_root,
            Some(PathBuf::from("/u/Herd")),
            "{tool:?}"
        );
        assert_eq!(site(&plan, "app").action, SiteAction::Link, "{tool:?}");
    }
}

#[test]
fn a_symlinked_lerd_parked_entry_is_linked() {
    let mut regs = lerd_registries(
        "sites:\n  - name: app\n    path: /home/u/Lerd/app\n  - name: real\n    path: /home/u/Lerd/real\n",
        &["/home/u/Lerd"],
    );
    if let Some(reg) = regs.lerd.as_mut() {
        reg.sites[0].canonical_path = Some("/elsewhere/app".into());
    }
    let plan = plan_bulk(
        Tool::Lerd,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    assert_eq!(site(&plan, "app").kind, SiteKind::Parked);
    assert_eq!(site(&plan, "app").action, SiteAction::Link);
    assert!(plan.sites.iter().all(|s| s.name != "real"));
}

#[test]
fn a_second_link_under_a_planned_name_conflicts() {
    let regs = lerd_registries(
        "sites:\n  - name: My_App\n    path: /p/one\n  - name: my-app\n    path: /p/two\n  - name: other\n    path: /p/three\n",
        &[],
    );
    let plan = plan_bulk(
        Tool::Lerd,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    let by_dir = |dir: &str| plan.sites.iter().find(|s| s.dir == Path::new(dir)).unwrap();
    assert_eq!(by_dir("/p/one").name, "my-app");
    assert_eq!(by_dir("/p/one").action, SiteAction::Link);
    assert_eq!(by_dir("/p/one").conflict, None);
    assert_eq!(by_dir("/p/two").action, SiteAction::Skip);
    assert_eq!(
        by_dir("/p/two").conflict,
        Some(Conflict::NameTaken {
            by: "my-app".to_owned()
        })
    );
    assert_eq!(by_dir("/p/three").action, SiteAction::Link);
}
