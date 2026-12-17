use super::*;
use std::collections::VecDeque;

use yerd_ipc::{
    MigrationCandidate, MigrationParkedDir, MigrationPlanProxy, MigrationTranslation,
    SiteProcessSpec,
};

#[derive(Default)]
struct Scripted {
    answers: VecDeque<&'static str>,
    said: Vec<String>,
}

impl Prompter for Scripted {
    fn ask(&mut self, _label: &str, _default: &str) -> io::Result<String> {
        self.answers
            .pop_front()
            .map(str::to_owned)
            .ok_or_else(|| io::Error::from(io::ErrorKind::UnexpectedEof))
    }

    fn confirm(&mut self, _label: &str, default: bool) -> io::Result<bool> {
        let answer = self
            .answers
            .pop_front()
            .ok_or_else(|| io::Error::from(io::ErrorKind::UnexpectedEof))?;
        Ok(if answer.is_empty() {
            default
        } else {
            answer == "y"
        })
    }

    fn say(&mut self, text: &str) -> io::Result<()> {
        self.said.push(text.to_owned());
        Ok(())
    }
}

fn preview(detected: Vec<MigrationTool>, exists: bool) -> Response {
    Response::MigrationPreview {
        file: PathBuf::from("/p/acme/.yerd.toml"),
        project_file_exists: exists,
        site: None,
        detected,
        tool: None,
        translation: Box::<MigrationTranslation>::default(),
    }
}

fn candidates(tools: &[&[MigrationTool]], bulk: Vec<MigrationTool>) -> Response {
    Response::MigrationCandidates {
        candidates: tools
            .iter()
            .enumerate()
            .map(|(n, t)| MigrationCandidate {
                site: format!("site{n}"),
                path: PathBuf::from(format!("/p/site{n}")),
                tools: t.to_vec(),
            })
            .collect(),
        bulk_available: bulk,
    }
}

fn spec(name: &str) -> SiteProcessSpec {
    SiteProcessSpec {
        name: name.into(),
        command: "npm run dev".into(),
        cwd: None,
        kind: yerd_ipc::types::ProcessKind::Daemon,
        mode: yerd_ipc::types::ProcessMode::OnRequest,
        readiness: None,
        stop_signal: yerd_ipc::types::StopSignal::Term,
        stop_grace_secs: None,
    }
}

fn site(name: &str, action: MigrationSiteAction) -> MigrationPlanSite {
    MigrationPlanSite {
        name: name.into(),
        path: PathBuf::from(format!("/p/{name}")),
        action,
        conflict: None,
        project_file_exists: false,
        contents: None,
        unmapped: vec![],
        processes: vec![],
        processes_digest: None,
    }
}

fn plan(sites: Vec<MigrationPlanSite>) -> MigrationPlan {
    MigrationPlan {
        tool: MigrationTool::Lerd,
        source_found: true,
        parked: vec![],
        sites,
        proxies: vec![],
        unmapped: vec![],
    }
}

#[test]
fn link_hint_names_the_path_and_every_tool() {
    let path = Path::new("/p/acme");
    assert_eq!(link_hint(&preview(vec![], false), path), None);
    assert_eq!(
        link_hint(&preview(vec![MigrationTool::Herd], true), path),
        None
    );
    let one = link_hint(&preview(vec![MigrationTool::Herd], false), path).unwrap();
    assert!(one.contains("/p/acme") && one.contains("Herd"), "{one}");
    let two = link_hint(
        &preview(vec![MigrationTool::Herd, MigrationTool::Envkit], false),
        path,
    )
    .unwrap();
    assert!(two.contains("Herd, EnvKit"), "{two}");
    let error = Response::Error {
        code: yerd_ipc::ErrorCode::Internal,
        message: "boom".into(),
    };
    assert_eq!(link_hint(&error, path), None);
}

#[test]
fn park_hint_offers_bulk_only_for_found_registries() {
    assert_eq!(park_hint(&candidates(&[], vec![])), None);
    let bulk = park_hint(&candidates(
        &[&[MigrationTool::Lerd], &[MigrationTool::Lerd]],
        vec![MigrationTool::Lerd],
    ))
    .unwrap();
    assert!(bulk.starts_with('2'), "{bulk}");
    assert!(bulk.contains("yerd migrate lerd"), "{bulk}");
    assert!(!bulk.contains("each project folder"), "{bulk}");
    let envkit = park_hint(&candidates(&[&[MigrationTool::Envkit]], vec![])).unwrap();
    assert!(!envkit.contains("yerd migrate"), "{envkit}");
    assert!(envkit.contains("each project folder"), "{envkit}");
    let absent = park_hint(&candidates(&[&[MigrationTool::Flock]], vec![])).unwrap();
    assert!(!absent.contains("yerd migrate"), "{absent}");
    let error = Response::Error {
        code: yerd_ipc::ErrorCode::Internal,
        message: "boom".into(),
    };
    assert_eq!(park_hint(&error), None);
}

#[test]
fn render_plan_table() {
    assert_eq!(render_plan(&plan(vec![])), "Nothing to import.");
    let mut taken = site("blog", MigrationSiteAction::Skip);
    taken.conflict = Some("the name is already used by \"blog\"".into());
    let mut linked = site("shop", MigrationSiteAction::Link);
    linked.contents = Some("php = \"8.3\"\n".into());
    linked.unmapped = vec![MigrationNote {
        setting: "integrations".into(),
        value: String::new(),
        reason: "no key".into(),
    }];
    let mut with_file = site("docs", MigrationSiteAction::AlreadySite);
    with_file.project_file_exists = true;
    let mut full = plan(vec![taken, linked, with_file]);
    full.parked = vec![MigrationParkedDir {
        path: PathBuf::from("/u/Sites"),
        already_parked: true,
    }];
    full.proxies = vec![MigrationPlanProxy {
        name: "minio".into(),
        url: "http://127.0.0.1:9000".into(),
        secure: true,
        conflict: None,
        unmapped: vec![],
    }];
    let text = render_plan(&full);
    for expected in [
        "Parked folders:",
        "/u/Sites (already parked)",
        "skipped: the name is already used by \"blog\"",
        "will be linked; writes .yerd.toml",
        "integrations: no key",
        "already has .yerd.toml, left unchanged",
        "minio  http://127.0.0.1:9000 (HTTPS)",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in\n{text}");
    }
}

#[test]
fn trust_map_lists_only_imported_sites_with_processes() {
    let mut with = site("shop", MigrationSiteAction::Link);
    with.processes = vec![spec("vite")];
    with.processes_digest = Some("sha256:aa".into());
    let mut conflicted = with.clone();
    conflicted.name = "blog".into();
    conflicted.path = PathBuf::from("/p/blog");
    conflicted.conflict = Some("taken".into());
    let without = site("docs", MigrationSiteAction::Link);
    let map = trust_map(&plan(vec![with, conflicted, without]));
    assert_eq!(
        map,
        BTreeMap::from([(PathBuf::from("/p/shop"), "sha256:aa".to_owned())])
    );
}

#[test]
fn confirm_plan_asks_about_processes_only_when_declared() {
    let mut p = Scripted {
        answers: VecDeque::from([""]),
        ..Scripted::default()
    };
    let found = plan(vec![site("docs", MigrationSiteAction::Link)]);
    assert_eq!(confirm_plan(&mut p, &found).unwrap(), Some(BTreeMap::new()));
    let mut with = site("shop", MigrationSiteAction::Link);
    with.processes = vec![spec("vite")];
    with.processes_digest = Some("sha256:aa".into());
    let found = plan(vec![with]);
    let mut p = Scripted {
        answers: VecDeque::from(["", "y"]),
        ..Scripted::default()
    };
    let trust = confirm_plan(&mut p, &found).unwrap().unwrap();
    assert_eq!(trust.len(), 1);
    assert!(
        p.said.iter().any(|l| l.contains("npm run dev")),
        "{:?}",
        p.said
    );
    let mut p = Scripted {
        answers: VecDeque::from(["", ""]),
        ..Scripted::default()
    };
    assert_eq!(confirm_plan(&mut p, &found).unwrap(), Some(BTreeMap::new()));
    let mut p = Scripted {
        answers: VecDeque::from(["n"]),
        ..Scripted::default()
    };
    assert_eq!(confirm_plan(&mut p, &found).unwrap(), None);
}

#[test]
fn a_link_site_with_a_project_file_counts_and_says_it_is_applied() {
    let mut with_file = site("shop", MigrationSiteAction::Link);
    with_file.project_file_exists = true;
    let mut parked_with_file = site("docs", MigrationSiteAction::Skip);
    parked_with_file.project_file_exists = true;
    let found = plan(vec![with_file, parked_with_file]);
    assert_eq!(counts(&found), (2, 0, 0));
    let text = render_plan(&found);
    assert!(
        text.contains("will be linked; has a .yerd.toml, it will be applied"),
        "{text}"
    );
    assert!(
        text.contains("served from its parked folder; has a .yerd.toml, it will be applied"),
        "{text}"
    );
}

#[test]
fn a_registry_that_cannot_be_read_is_not_reported_missing() {
    let mut missing = plan(vec![]);
    missing.source_found = false;
    assert_eq!(
        render_not_found(&missing, MigrationTool::Lerd),
        "No Lerd setup found on this machine."
    );
    missing.unmapped = vec![MigrationNote {
        setting: "sites.yaml".into(),
        value: String::new(),
        reason: "could not be read: bad yaml".into(),
    }];
    let text = render_not_found(&missing, MigrationTool::Lerd);
    assert!(
        text.contains("found on this machine but couldn't be read"),
        "{text}"
    );
    assert!(
        text.contains("sites.yaml: could not be read: bad yaml"),
        "{text}"
    );
}

#[test]
fn park_hint_offers_the_valet_bulk_import() {
    let hint = park_hint(&candidates(
        &[&[MigrationTool::Valet]],
        vec![MigrationTool::Valet],
    ))
    .unwrap();
    assert!(hint.contains("Valet"), "{hint}");
    assert!(hint.contains("yerd migrate valet"), "{hint}");
}
