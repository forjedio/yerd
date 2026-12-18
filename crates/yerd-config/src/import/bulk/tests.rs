use std::path::{Path, PathBuf};

use super::*;
use crate::import::{flock, lerd, valet, ParkedListing, FLOCKRC, HERD_YML, LERD_YAML, VALETRC};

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
            linked_children: children
                .iter()
                .enumerate()
                .filter(|(_, (n, d))| Path::new("/u/Herd").join(n) != Path::new(d))
                .map(|(i, _)| i)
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

fn mark_lerd_links(regs: &mut Registries) {
    for site in regs.lerd.iter_mut().flat_map(|r| r.sites.iter_mut()) {
        site.raw_is_link = site.canonical_path.as_ref() != Some(&site.path);
    }
}

fn mark_flock_links(regs: &mut Registries) {
    for site in regs.flock.iter_mut().flat_map(|r| r.sites.iter_mut()) {
        site.raw_is_link = site.canonical_path.as_ref() != Some(&site.path);
    }
    for listing in regs.parked.values_mut() {
        listing.linked_children = listing
            .children
            .iter()
            .enumerate()
            .filter(|(_, (n, d))| d.parent().map(|p| p.join(n)).as_ref() != Some(d))
            .map(|(i, _)| i)
            .collect();
    }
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

#[test]
fn served_by_parked_scan_table() {
    let root = Some(Path::new("/u/Herd"));
    let cases: [(&str, Option<&Path>, bool); 6] = [
        ("/u/Herd/app", root, true),
        ("/u/Herd/nested/app", root, false),
        ("/elsewhere/app", root, false),
        ("/u/Herd/.hidden", root, false),
        ("/u/Herdish/app", root, false),
        ("/anywhere/app", None, true),
    ];
    for (dir, root, want) in cases {
        assert_eq!(served_by_parked_scan(Path::new(dir), root), want, "{dir}");
    }
}

#[test]
fn a_child_symlinked_deeper_into_the_root_is_linked() {
    let child = ("app", "/u/Herd/nested/app");
    let roots = [("/u/Herd/nested/app", "/u/Herd")];
    for tool in [Tool::Herd, Tool::Valet, Tool::Flock] {
        let mut regs = if tool == Tool::Flock {
            let mut regs = Registries::default();
            regs.flock = Some(flock::Registry::parse(br#"{"parked":["/u/Herd"]}"#).unwrap());
            regs.parked.insert(
                Tool::Flock,
                ParkedListing {
                    roots: vec!["/u/Herd".into()],
                    children: vec![(child.0.to_owned(), child.1.into())],
                    ..ParkedListing::default()
                },
            );
            regs
        } else {
            family_registries(tool, &[], &[], &[child])
        };
        if let Some(listing) = regs.parked.get_mut(&tool) {
            for (dir, root) in roots {
                listing.child_roots.insert(dir.into(), root.into());
            }
        }
        let plan = plan_bulk(tool, &regs, &no_files, &ExistingYerd::default(), "test");
        assert_eq!(site(&plan, "app").action, SiteAction::Link, "{tool:?}");
    }
    let mut regs = lerd_registries(
        "sites:\n  - name: app\n    path: /home/u/Lerd/app\n",
        &["/home/u/Lerd"],
    );
    if let Some(reg) = regs.lerd.as_mut() {
        reg.sites[0].canonical_path = Some("/home/u/Lerd/nested/app".into());
    }
    let plan = plan_bulk(
        Tool::Lerd,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    assert_eq!(site(&plan, "app").action, SiteAction::Link);
}

#[test]
fn a_real_child_directory_is_served_by_parking() {
    let mut regs = family_registries(Tool::Herd, &[], &[], &[("app", "/u/Herd/app")]);
    if let Some(listing) = regs.parked.get_mut(&Tool::Herd) {
        listing
            .child_roots
            .insert("/u/Herd/app".into(), "/u/Herd".into());
    }
    let plan = plan_bulk(
        Tool::Herd,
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
    assert_eq!(site(&plan, "app").kind, SiteKind::Parked);
    assert_eq!(site(&plan, "app").action, SiteAction::Skip);
}

fn files_naming(names: &'static [(&'static str, &'static str)]) -> impl Fn(&Path) -> FolderInputs {
    move |dir: &Path| {
        let name = names
            .iter()
            .find(|(d, _)| Path::new(d) == dir)
            .map(|(_, n)| (*n).to_owned());
        FolderInputs {
            has_project_file: name.is_some(),
            project_name: name,
            ..FolderInputs::default()
        }
    }
}

#[test]
fn link_collisions_use_the_project_file_name() {
    let regs = lerd_registries(
        "sites:\n  - name: one\n    path: /p/a\n  - name: shared\n    path: /p/b\n  - name: shared\n    path: /p/c\n",
        &[],
    );
    let inputs = files_naming(&[("/p/a", "shared"), ("/p/c", "other")]);
    let plan = plan_bulk(Tool::Lerd, &regs, &inputs, &ExistingYerd::default(), "test");
    let by_dir = |dir: &str| plan.sites.iter().find(|s| s.dir == Path::new(dir)).unwrap();
    assert_eq!(by_dir("/p/a").action, SiteAction::Link);
    assert_eq!(by_dir("/p/a").project_name.as_deref(), Some("shared"));
    assert_eq!(
        by_dir("/p/b").conflict,
        Some(Conflict::NameTaken {
            by: "shared".to_owned()
        })
    );
    assert_eq!(by_dir("/p/c").action, SiteAction::Link);
    assert_eq!(by_dir("/p/c").conflict, None);
}

#[test]
fn a_project_file_naming_a_free_site_is_not_claimed() {
    let existing = ExistingYerd {
        parked_roots: Vec::new(),
        sites: vec![ExistingSite {
            name: "app".to_owned(),
            dir: Some("/elsewhere".into()),
            domains: Vec::new(),
        }],
    };
    let regs = lerd_registries("sites:\n  - name: app\n    path: /p/app\n", &[]);
    let renamed = files_naming(&[("/p/app", "app-two")]);
    let plan = plan_bulk(Tool::Lerd, &regs, &renamed, &existing, "test");
    assert_eq!(site(&plan, "app").conflict, None);
    assert_eq!(site(&plan, "app").action, SiteAction::Link);
    let same = files_naming(&[("/p/app", "app")]);
    let plan = plan_bulk(Tool::Lerd, &regs, &same, &existing, "test");
    assert_eq!(
        site(&plan, "app").conflict,
        Some(Conflict::NameTaken {
            by: "app".to_owned()
        })
    );
}

fn alias_note(name: &str, folder: &str) -> Unmapped {
    Unmapped::new(
        name,
        "",
        UnmappedReason::ParkedAlias {
            folder: folder.to_owned(),
        },
    )
}

fn alias_notes(plan: &BulkPlan) -> Vec<String> {
    let mut names: Vec<String> = plan
        .unmapped
        .iter()
        .filter(|u| matches!(u.reason, UnmappedReason::ParkedAlias { .. }))
        .map(|u| u.setting.clone())
        .collect();
    names.sort();
    names
}

fn valetrc_php(_: &Path) -> FolderInputs {
    FolderInputs {
        files: [(VALETRC.to_owned(), Ok(b"php=8.2\n".to_vec()))]
            .into_iter()
            .collect(),
        ..FolderInputs::default()
    }
}

#[test]
fn a_symlink_to_a_sibling_folder_is_noted_not_linked() {
    let orders: [[(&str, &str); 2]; 2] = [
        [("app", "/u/Herd/other"), ("other", "/u/Herd/other")],
        [("other", "/u/Herd/other"), ("app", "/u/Herd/other")],
    ];
    for tool in VALET_FAMILY {
        for children in orders {
            let regs = family_registries(tool, &[], &[], &children);
            let plan = plan_bulk(tool, &regs, &valetrc_php, &ExistingYerd::default(), "test");
            assert_eq!(plan.sites.len(), 1, "{tool:?} {children:?}");
            assert_eq!(plan.sites[0].name, "other", "{tool:?} {children:?}");
            assert_eq!(
                plan.sites[0].action,
                SiteAction::Skip,
                "{tool:?} {children:?}"
            );
            assert_eq!(
                plan.sites[0].translation.as_ref().unwrap().file.name,
                None,
                "{tool:?} {children:?}"
            );
            assert_eq!(
                plan.unmapped,
                vec![alias_note("app", "other")],
                "{tool:?} {children:?}"
            );
        }
    }
}

#[test]
fn a_lerd_symlink_to_a_sibling_folder_is_noted() {
    let mut regs = lerd_registries(
        "sites:\n  - name: app\n    path: /home/u/Lerd/app\n    php_version: '8.1'\n  - name: other\n    path: /home/u/Lerd/other\n    php_version: '8.1'\n",
        &["/home/u/Lerd"],
    );
    if let Some(reg) = regs.lerd.as_mut() {
        reg.sites[0].canonical_path = Some("/home/u/Lerd/other".into());
    }
    mark_lerd_links(&mut regs);
    let plan = plan_bulk(
        Tool::Lerd,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    assert_eq!(plan.sites.len(), 1);
    assert_eq!(plan.sites[0].name, "other");
    assert_eq!(plan.sites[0].action, SiteAction::Skip);
    assert!(plan.unmapped.iter().any(|u| u.setting == "app"
        && matches!(&u.reason, UnmappedReason::ParkedAlias { folder } if folder == "other")));
}

#[test]
fn proxies_conflict_with_the_name_a_project_file_links_under() {
    let mut regs = Registries::default();
    let mut reg = flock::Registry::parse(
        br#"{"sites":[{"name":"app","path":"/p/app"}],"proxies":[
            {"name":"api","upstream":"http://127.0.0.1:5173"},
            {"name":"app","upstream":"http://127.0.0.1:5175"}]}"#,
    )
    .unwrap();
    reg.sites[0].canonical_path = Some("/p/app".into());
    regs.flock = Some(reg);
    let inputs = files_naming(&[("/p/app", "api")]);
    let plan = plan_bulk(
        Tool::Flock,
        &regs,
        &inputs,
        &ExistingYerd::default(),
        "test",
    );
    assert_eq!(site(&plan, "app").action, SiteAction::Link);
    let conflict = |name: &str| {
        plan.proxies
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.conflict.clone())
    };
    assert_eq!(
        conflict("api"),
        Some(Some(Conflict::NameTaken {
            by: "api".to_owned()
        }))
    );
    assert_eq!(conflict("app"), Some(None));
}

fn lerd_sibling_alias(app_first: bool) -> Registries {
    let app = "  - name: app\n    path: /home/u/Lerd/app\n    php_version: '8.1'\n    domains: [app.test, app-x.test]\n";
    let other = "  - name: other\n    path: /home/u/Lerd/other\n    php_version: '8.2'\n";
    let sites = if app_first {
        format!("sites:\n{app}{other}")
    } else {
        format!("sites:\n{other}{app}")
    };
    let mut regs = lerd_registries(&sites, &["/home/u/Lerd"]);
    if let Some(reg) = regs.lerd.as_mut() {
        for site in &mut reg.sites {
            site.canonical_path = Some("/home/u/Lerd/other".into());
        }
    }
    mark_lerd_links(&mut regs);
    regs
}

#[test]
fn a_lerd_sibling_alias_never_supplies_the_folder_settings() {
    for app_first in [true, false] {
        let regs = lerd_sibling_alias(app_first);
        let plan = plan_bulk(
            Tool::Lerd,
            &regs,
            &no_files,
            &ExistingYerd::default(),
            "test",
        );
        assert_eq!(plan.sites.len(), 1, "{app_first}");
        assert_eq!(plan.sites[0].name, "other", "{app_first}");
        let file = &plan.sites[0].translation.as_ref().unwrap().file;
        assert_eq!(file.name, None, "{app_first}");
        assert_eq!(file.php.map(|v| v.to_string()).as_deref(), Some("8.2"));
        assert!(file.domains.is_empty(), "{app_first}");
        let entry = regs
            .lerd
            .as_ref()
            .unwrap()
            .entry_for(
                Path::new("/home/u/Lerd/other"),
                regs.parked.get(&Tool::Lerd),
            )
            .unwrap();
        assert_eq!(entry.name, "other", "{app_first}");
    }
}

#[test]
fn a_flock_sibling_alias_never_supplies_the_folder_settings() {
    for app_first in [true, false] {
        let app = r#"{"name":"app","path":"/u/Sites/app","php":"8.1"}"#;
        let other = r#"{"name":"other","path":"/u/Sites/other","php":"8.2"}"#;
        let sites = if app_first {
            format!("[{app},{other}]")
        } else {
            format!("[{other},{app}]")
        };
        let json = format!(r#"{{"parked":["/u/Sites"],"sites":{sites}}}"#);
        let mut reg = flock::Registry::parse(json.as_bytes()).unwrap();
        for site in &mut reg.sites {
            site.canonical_path = Some("/u/Sites/other".into());
            site.canonical_parent = Some("/u/Sites".into());
        }
        let mut regs = Registries::default();
        regs.flock = Some(reg);
        let mut children = vec![
            ("app".to_owned(), PathBuf::from("/u/Sites/other")),
            ("other".to_owned(), PathBuf::from("/u/Sites/other")),
        ];
        if !app_first {
            children.reverse();
        }
        regs.parked.insert(
            Tool::Flock,
            ParkedListing {
                roots: vec!["/u/Sites".into()],
                children,
                child_roots: [("/u/Sites/other".into(), "/u/Sites".into())]
                    .into_iter()
                    .collect(),
                ..ParkedListing::default()
            },
        );
        mark_flock_links(&mut regs);
        let plan = plan_bulk(
            Tool::Flock,
            &regs,
            &no_files,
            &ExistingYerd::default(),
            "test",
        );
        assert_eq!(plan.sites.len(), 1, "{app_first}");
        assert_eq!(plan.sites[0].name, "other", "{app_first}");
        let file = &plan.sites[0].translation.as_ref().unwrap().file;
        assert_eq!(file.name, None, "{app_first}");
        assert_eq!(file.php.map(|v| v.to_string()).as_deref(), Some("8.2"));
        assert!(
            plan.unmapped
                .iter()
                .any(|u| u.setting == "app"
                    && matches!(&u.reason, UnmappedReason::ParkedAlias { .. })),
            "{app_first}"
        );
    }
}

#[test]
fn a_folder_linked_elsewhere_keeps_its_conflict_and_notes_every_alias() {
    let orders: [[(&str, &str); 3]; 3] = [
        [
            ("other", "/u/Herd/other"),
            ("app", "/u/Herd/other"),
            ("app2", "/u/Herd/other"),
        ],
        [
            ("app", "/u/Herd/other"),
            ("other", "/u/Herd/other"),
            ("app2", "/u/Herd/other"),
        ],
        [
            ("app2", "/u/Herd/other"),
            ("app", "/u/Herd/other"),
            ("other", "/u/Herd/other"),
        ],
    ];
    for tool in VALET_FAMILY {
        for children in orders {
            let regs = family_registries(tool, &[("other", "/elsewhere/other")], &[], &children);
            let plan = plan_bulk(tool, &regs, &valetrc_php, &ExistingYerd::default(), "test");
            let folder = plan
                .sites
                .iter()
                .find(|s| s.dir == Path::new("/u/Herd/other"))
                .unwrap();
            assert_eq!(folder.name, "other", "{tool:?} {children:?}");
            assert_eq!(
                folder.conflict,
                Some(Conflict::LinkedElsewhere),
                "{tool:?} {children:?}"
            );
            assert_eq!(folder.action, SiteAction::Skip, "{tool:?} {children:?}");
            assert_eq!(
                alias_notes(&plan),
                vec!["app", "app2"],
                "{tool:?} {children:?}"
            );
        }
    }
}

#[test]
fn an_alias_only_flock_entry_gives_the_folder_nothing() {
    for app_first in [true, false] {
        let mut reg = flock::Registry::parse(
            br#"{"parked":["/u/Sites"],"sites":[{"name":"app","path":"/u/Sites/app","php":"8.1"}]}"#,
        )
        .unwrap();
        reg.sites[0].canonical_path = Some("/u/Sites/other".into());
        reg.sites[0].canonical_parent = Some("/u/Sites".into());
        let mut regs = Registries::default();
        regs.flock = Some(reg);
        let mut children = vec![
            ("app".to_owned(), PathBuf::from("/u/Sites/other")),
            ("other".to_owned(), PathBuf::from("/u/Sites/other")),
        ];
        if !app_first {
            children.reverse();
        }
        regs.parked.insert(
            Tool::Flock,
            ParkedListing {
                roots: vec!["/u/Sites".into()],
                children,
                ..ParkedListing::default()
            },
        );
        mark_flock_links(&mut regs);
        let bare = plan_bulk(
            Tool::Flock,
            &regs,
            &no_files,
            &ExistingYerd::default(),
            "test",
        );
        assert!(bare.sites.is_empty(), "{app_first}");
        assert_eq!(
            bare.unmapped,
            vec![alias_note("app", "other")],
            "{app_first}"
        );
        let own = |_: &Path| FolderInputs {
            files: [(FLOCKRC.to_owned(), Ok(b"php=8.3\n".to_vec()))]
                .into_iter()
                .collect(),
            ..FolderInputs::default()
        };
        let plan = plan_bulk(Tool::Flock, &regs, &own, &ExistingYerd::default(), "test");
        assert_eq!(plan.sites.len(), 1, "{app_first}");
        assert_eq!(plan.sites[0].name, "other", "{app_first}");
        let file = &plan.sites[0].translation.as_ref().unwrap().file;
        assert_eq!(file.name, None, "{app_first}");
        assert_eq!(file.php.map(|v| v.to_string()).as_deref(), Some("8.3"));
        assert_eq!(
            plan.unmapped,
            vec![alias_note("app", "other")],
            "{app_first}"
        );
    }
}

#[test]
fn an_alias_only_lerd_entry_gives_the_folder_nothing() {
    let mut regs = lerd_registries(
        "sites:\n  - name: app\n    path: /home/u/Lerd/app\n    php_version: '8.1'\n",
        &["/home/u/Lerd"],
    );
    if let Some(reg) = regs.lerd.as_mut() {
        reg.sites[0].canonical_path = Some("/home/u/Lerd/other".into());
    }
    mark_lerd_links(&mut regs);
    let bare = plan_bulk(
        Tool::Lerd,
        &regs,
        &no_files,
        &ExistingYerd::default(),
        "test",
    );
    assert!(bare.sites.is_empty());
    assert_eq!(bare.unmapped, vec![alias_note("app", "other")]);
    let own = |_: &Path| FolderInputs {
        files: [(LERD_YAML.to_owned(), Ok(b"php_version: '8.3'\n".to_vec()))]
            .into_iter()
            .collect(),
        ..FolderInputs::default()
    };
    let plan = plan_bulk(Tool::Lerd, &regs, &own, &ExistingYerd::default(), "test");
    assert_eq!(plan.sites.len(), 1);
    assert_eq!(plan.sites[0].name, "other");
    assert_eq!(plan.sites[0].kind, SiteKind::Parked);
    let file = &plan.sites[0].translation.as_ref().unwrap().file;
    assert_eq!(file.name, None);
    assert_eq!(file.php.map(|v| v.to_string()).as_deref(), Some("8.3"));
    assert_eq!(plan.unmapped, vec![alias_note("app", "other")]);
}

#[test]
fn a_linked_entry_symlinked_into_a_parked_folder_still_supplies_it() {
    let mut reg = flock::Registry::parse(
        br#"{"parked":["/u/Sites"],"sites":[{"name":"shop","path":"/p/shop","php":"8.1"}]}"#,
    )
    .unwrap();
    reg.sites[0].canonical_path = Some("/u/Sites/other".into());
    reg.sites[0].canonical_parent = Some("/p".into());
    let mut regs = Registries::default();
    regs.flock = Some(reg);
    regs.parked.insert(
        Tool::Flock,
        ParkedListing {
            roots: vec!["/u/Sites".into()],
            children: vec![("other".to_owned(), PathBuf::from("/u/Sites/other"))],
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
    assert_eq!(plan.sites[0].name, "shop");
    assert_eq!(plan.sites[0].kind, SiteKind::Parked);
    let file = &plan.sites[0].translation.as_ref().unwrap().file;
    assert_eq!(file.php.map(|v| v.to_string()).as_deref(), Some("8.1"));
    assert!(alias_notes(&plan).is_empty());
}

#[test]
fn entries_for_an_unserved_target_pick_one_name_whatever_the_order() {
    type Case<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)], &'a str);
    let cases: [Case<'_>; 3] = [
        ("a", "b", &[("a", "/elsewhere/a")], "b"),
        ("alias", "x", &[], "x"),
        ("m", "n", &[], "m"),
    ];
    for (first, second, links, want) in cases {
        for children in [
            [(first, "/p/x"), (second, "/p/x")],
            [(second, "/p/x"), (first, "/p/x")],
        ] {
            let mut regs = herd_registries(links, &[], &children);
            if let Some(listing) = regs.parked.get_mut(&Tool::Herd) {
                listing.child_roots.insert("/p/x".into(), "/u/Herd".into());
            }
            let plan = plan_bulk(
                Tool::Herd,
                &regs,
                &no_files,
                &ExistingYerd::default(),
                "test",
            );
            let folder = plan
                .sites
                .iter()
                .find(|s| s.dir == Path::new("/p/x"))
                .unwrap();
            assert_eq!(folder.name, want, "{children:?}");
            assert_eq!(folder.conflict, None, "{children:?}");
            assert!(alias_notes(&plan).is_empty(), "{children:?}");
            let primary = valet::identity(
                Path::new("/p/x"),
                regs.herd.as_ref(),
                regs.parked.get(&Tool::Herd),
            );
            assert_eq!(
                primary.first().map(String::as_str),
                Some(want),
                "{children:?}"
            );
        }
    }
}

#[test]
fn a_symlink_differing_only_in_case_is_an_alias() {
    let orders: [[(&str, &str); 2]; 2] = [
        [("Other", "/u/Herd/other"), ("other", "/u/Herd/other")],
        [("other", "/u/Herd/other"), ("Other", "/u/Herd/other")],
    ];
    for children in orders {
        let regs = herd_registries(&[], &[], &children);
        let plan = plan_bulk(
            Tool::Herd,
            &regs,
            &valetrc_php,
            &ExistingYerd::default(),
            "test",
        );
        assert_eq!(plan.sites.len(), 1, "{children:?}");
        assert_eq!(plan.sites[0].name, "other", "{children:?}");
        assert_eq!(
            plan.unmapped,
            vec![alias_note("Other", "other")],
            "{children:?}"
        );
    }
    let upper = "  - name: Other\n    path: /home/u/Lerd/Other\n    php_version: '8.1'\n";
    let lower = "  - name: other\n    path: /home/u/Lerd/other\n    php_version: '8.2'\n";
    for sites in [
        format!("sites:\n{upper}{lower}"),
        format!("sites:\n{lower}{upper}"),
    ] {
        let mut regs = lerd_registries(&sites, &["/home/u/Lerd"]);
        if let Some(reg) = regs.lerd.as_mut() {
            for site in &mut reg.sites {
                site.canonical_path = Some("/home/u/Lerd/other".into());
            }
        }
        mark_lerd_links(&mut regs);
        let plan = plan_bulk(
            Tool::Lerd,
            &regs,
            &no_files,
            &ExistingYerd::default(),
            "test",
        );
        assert_eq!(plan.sites.len(), 1, "{sites}");
        assert_eq!(plan.sites[0].name, "other", "{sites}");
        let file = &plan.sites[0].translation.as_ref().unwrap().file;
        assert_eq!(file.name, None, "{sites}");
        assert_eq!(file.php.map(|v| v.to_string()).as_deref(), Some("8.2"));
        assert_eq!(plan.unmapped, vec![alias_note("Other", "other")], "{sites}");
    }
}

#[test]
fn a_real_path_cased_differently_keeps_its_settings() {
    let mut lerd = lerd_registries(
        "sites:\n  - name: myapp\n    path: /home/u/Lerd/MyApp\n    php_version: '8.1'\n",
        &["/home/u/Lerd"],
    );
    if let Some(reg) = lerd.lerd.as_mut() {
        reg.sites[0].canonical_path = Some("/home/u/Lerd/myapp".into());
    }
    let mut flock_reg = flock::Registry::parse(
        br#"{"parked":["/home/u/Lerd"],"sites":[{"name":"myapp","path":"/home/u/Lerd/MyApp","php":"8.1"}]}"#,
    )
    .unwrap();
    flock_reg.sites[0].canonical_path = Some("/home/u/Lerd/myapp".into());
    flock_reg.sites[0].canonical_parent = Some("/home/u/Lerd".into());
    let mut flock = Registries::default();
    flock.flock = Some(flock_reg);
    flock.parked.insert(
        Tool::Flock,
        ParkedListing {
            roots: vec!["/home/u/Lerd".into()],
            children: vec![("myapp".to_owned(), PathBuf::from("/home/u/Lerd/myapp"))],
            ..ParkedListing::default()
        },
    );
    for (tool, regs) in [(Tool::Lerd, lerd), (Tool::Flock, flock)] {
        let plan = plan_bulk(tool, &regs, &no_files, &ExistingYerd::default(), "test");
        assert_eq!(plan.sites.len(), 1, "{tool:?}");
        let file = &plan.sites[0].translation.as_ref().unwrap().file;
        assert_eq!(
            file.php.map(|v| v.to_string()).as_deref(),
            Some("8.1"),
            "{tool:?}"
        );
        assert!(alias_notes(&plan).is_empty(), "{tool:?}");
    }
}

#[test]
fn entries_resolving_to_one_folder_prefer_the_one_named_like_it() {
    let old = "  - name: old\n    path: /u/proj\n    php_version: '8.1'\n";
    let proj = "  - name: proj\n    path: /U/Proj\n    php_version: '8.2'\n";
    for sites in [
        format!("sites:\n{old}{proj}"),
        format!("sites:\n{proj}{old}"),
    ] {
        let mut regs = lerd_registries(&sites, &[]);
        if let Some(reg) = regs.lerd.as_mut() {
            for site in &mut reg.sites {
                site.canonical_path = Some("/u/proj".into());
            }
        }
        let reg = regs.lerd.as_ref().unwrap();
        assert_eq!(
            reg.entry_for(Path::new("/u/proj"), None)
                .map(|e| e.name.as_str()),
            Some("proj"),
            "{sites}"
        );
        let plan = plan_bulk(
            Tool::Lerd,
            &regs,
            &no_files,
            &ExistingYerd::default(),
            "test",
        );
        assert_eq!(plan.sites.len(), 1, "{sites}");
        assert_eq!(plan.sites[0].name, "proj", "{sites}");
    }
}

#[test]
fn a_link_in_another_root_to_a_served_folder_is_the_only_alias() {
    let rc = |tool: Tool| {
        move |_: &Path| FolderInputs {
            files: [(
                if tool == Tool::Flock {
                    FLOCKRC
                } else {
                    VALETRC
                }
                .to_owned(),
                Ok(b"php=8.2\n".to_vec()),
            )]
            .into_iter()
            .collect(),
            ..FolderInputs::default()
        }
    };
    for tool in [Tool::Herd, Tool::Flock] {
        for real_first in [true, false] {
            let mut regs = if tool == Tool::Flock {
                let mut regs = Registries::default();
                regs.flock =
                    Some(flock::Registry::parse(br#"{"parked":["/h/A","/h/B"]}"#).unwrap());
                regs
            } else {
                herd_registries(&[], &[], &[])
            };
            let (children, linked) = if real_first {
                (["/h/A", "/h/B"], 1)
            } else {
                (["/h/B", "/h/A"], 0)
            };
            let listing = ParkedListing {
                roots: children.iter().map(PathBuf::from).collect(),
                children: vec![
                    ("app".to_owned(), PathBuf::from("/h/A/app")),
                    ("app".to_owned(), PathBuf::from("/h/A/app")),
                ],
                child_roots: [("/h/A/app".into(), "/h/A".into())].into_iter().collect(),
                linked_children: [linked].into_iter().collect(),
                ..ParkedListing::default()
            };
            regs.parked.insert(tool, listing);
            let plan = plan_bulk(tool, &regs, &rc(tool), &ExistingYerd::default(), "test");
            let label = format!("{tool:?} {real_first}");
            assert_eq!(plan.sites.len(), 1, "{label}");
            let app = &plan.sites[0];
            assert_eq!(app.name, "app", "{label}");
            assert_eq!(app.dir, Path::new("/h/A/app"), "{label}");
            assert_eq!(app.kind, SiteKind::Parked, "{label}");
            assert_ne!(app.action, SiteAction::Link, "{label}");
            assert_eq!(
                app.translation
                    .as_ref()
                    .and_then(|t| t.file.php)
                    .map(|v| v.to_string())
                    .as_deref(),
                Some("8.2"),
                "{label}"
            );
            assert_eq!(plan.unmapped, vec![alias_note("app", "app")], "{label}");
        }
    }
}
