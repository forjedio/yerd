use super::*;
use std::time::Duration;

use yerd_config::import::REGISTRY_MAX_BYTES;
use yerd_platform::FakeImportFs;

use crate::test_support::state_in;

fn base(tmp: &tempfile::TempDir) -> PathBuf {
    std::fs::canonicalize(tmp.path()).unwrap()
}

fn real_dir(path: &Path) -> PathBuf {
    std::fs::create_dir_all(path).unwrap();
    path.to_path_buf()
}

fn state_with(tmp: &tempfile::TempDir, fs: FakeImportFs) -> Arc<DaemonState> {
    let mut state = state_in(tmp.path());
    state.import_fs = Arc::new(fs);
    Arc::new(state)
}

fn lerd_config(home: &Path) -> PathBuf {
    home.join(".config/lerd/config.yaml")
}

fn lerd_sites(home: &Path) -> PathBuf {
    home.join(".local/share/lerd/sites.yaml")
}

#[cfg(target_os = "macos")]
fn herd_root(home: &Path) -> PathBuf {
    home.join("Library/Application Support/Herd/config/valet")
}

#[cfg(target_os = "macos")]
fn valet_root(home: &Path) -> PathBuf {
    home.join(".config/valet")
}

async fn link_site(state: &DaemonState, name: &str, dir: &Path) {
    let resp = handle_mutation(
        Request::Link {
            name: name.to_owned(),
            path: dir.to_path_buf(),
        },
        state,
    )
    .await;
    assert_eq!(resp, Response::Ok);
}

async fn wait(state: &DaemonState, job_id: &str) -> (JobState, Vec<String>) {
    for _ in 0..500 {
        match state.jobs.poll(job_id, 0).await {
            Response::JobProgress {
                state: JobState::Running,
                ..
            } => tokio::time::sleep(Duration::from_millis(10)).await,
            Response::JobProgress { state, log, .. } => return (state, log),
            other => panic!("unexpected {other:?}"),
        }
    }
    panic!("job did not finish");
}

async fn run_bulk(
    state: &Arc<DaemonState>,
    tool: MigrationTool,
    trust: BTreeMap<PathBuf, String>,
) -> (JobState, Vec<String>) {
    let Response::JobStarted { job_id } = start_apply(tool, trust, state.clone()).await else {
        panic!("expected JobStarted");
    };
    wait(state, &job_id).await
}

struct Preview {
    detected: Vec<MigrationTool>,
    tool: Option<MigrationTool>,
    contents: Option<String>,
    exists: bool,
    unmapped: Vec<yerd_ipc::MigrationNote>,
}

async fn preview_of(dir: &Path, state: &DaemonState) -> Preview {
    let Response::MigrationPreview {
        detected,
        tool,
        project_file_exists,
        translation,
        ..
    } = preview(dir, None, state).await
    else {
        panic!("expected MigrationPreview");
    };
    Preview {
        detected,
        tool,
        contents: translation.contents,
        exists: project_file_exists,
        unmapped: translation.unmapped,
    }
}

#[test]
fn tool_mappings_round_trip() {
    for tool in MigrationTool::ALL {
        assert_eq!(to_wire(to_pure(tool)), tool);
    }
    for tool in Tool::ALL {
        assert_eq!(to_pure(to_wire(tool)), tool);
    }
    assert_eq!(MigrationTool::ALL.len(), Tool::ALL.len());
}

#[tokio::test]
async fn a_herd_yml_only_folder_previews_its_toml() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let dir = real_dir(&base.join("acme"));
    let fs = FakeImportFs::with_home(&base.join("home")).file(dir.join("herd.yml"), "php: '8.3'\n");
    let state = state_with(&tmp, fs);
    let p = preview_of(&dir, &state).await;
    assert_eq!(p.detected, vec![MigrationTool::Herd]);
    assert_eq!(p.tool, Some(MigrationTool::Herd));
    assert!(!p.exists);
    let contents = p.contents.unwrap();
    assert!(contents.contains("php = \"8.3\""), "{contents}");
}

#[tokio::test]
async fn two_detected_tools_choose_none() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let dir = real_dir(&base.join("acme"));
    let fs = FakeImportFs::with_home(&base.join("home"))
        .file(dir.join("herd.yml"), "php: '8.3'\n")
        .file(dir.join(".lerd.yaml"), "php_version: '8.2'\n");
    let state = state_with(&tmp, fs);
    let p = preview_of(&dir, &state).await;
    assert_eq!(p.detected, vec![MigrationTool::Herd, MigrationTool::Lerd]);
    assert_eq!(p.tool, None);
    assert_eq!(p.contents, None);
    let Response::MigrationPreview {
        tool, translation, ..
    } = preview(&dir, Some(MigrationTool::Lerd), &state).await
    else {
        panic!("expected MigrationPreview");
    };
    assert_eq!(tool, Some(MigrationTool::Lerd));
    assert!(translation.contents.unwrap().contains("php = \"8.2\""));
}

#[tokio::test]
async fn an_existing_project_file_wins() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let dir = real_dir(&base.join("acme"));
    let fs = FakeImportFs::with_home(&base.join("home"))
        .file(dir.join("herd.yml"), "php: '8.3'\n")
        .file(dir.join(".yerd.toml"), "php = \"8.4\"\n");
    let state = state_with(&tmp, fs);
    let p = preview_of(&dir, &state).await;
    assert!(p.exists);
    assert_eq!(p.detected, vec![MigrationTool::Herd]);
    assert_eq!(p.tool, None);
    assert_eq!(p.contents, None);
}

#[tokio::test]
async fn a_claimed_alias_is_dropped_with_a_note() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let dir = real_dir(&base.join("acme"));
    let other = real_dir(&base.join("shop"));
    let fs = FakeImportFs::with_home(&base.join("home"))
        .file(dir.join("herd.yml"), "aliases:\n  - shop\n  - acme-admin\n");
    let state = state_with(&tmp, fs);
    link_site(&state, "shop", &other).await;
    let p = preview_of(&dir, &state).await;
    let contents = p.contents.unwrap();
    assert!(contents.contains("acme-admin"), "{contents}");
    assert!(!contents.contains("\"shop\""), "{contents}");
    assert!(
        p.unmapped
            .iter()
            .any(|n| n.value == "shop" && n.reason.contains("shop")),
        "{:?}",
        p.unmapped
    );
}

#[tokio::test]
async fn an_oversize_registry_is_a_note_only_for_a_detected_tool() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let home = base.join("home");
    let with_lerd = real_dir(&base.join("acme"));
    let without = real_dir(&base.join("plain"));
    let oversize = vec![b'a'; usize::try_from(REGISTRY_MAX_BYTES).unwrap() + 1];
    let fs = FakeImportFs::with_home(&home)
        .file(lerd_sites(&home), oversize)
        .file(with_lerd.join(".lerd.yaml"), "php_version: '8.2'\n")
        .dir(without.clone());
    let state = state_with(&tmp, fs);
    let p = preview_of(&with_lerd, &state).await;
    assert_eq!(p.tool, Some(MigrationTool::Lerd));
    assert!(
        p.unmapped.iter().any(|n| n.setting == "sites.yaml"),
        "{:?}",
        p.unmapped
    );
    let p = preview_of(&without, &state).await;
    assert!(p.detected.is_empty());
    assert!(p.unmapped.is_empty());
}

#[tokio::test]
async fn envkit_has_no_bulk_plan() {
    let tmp = tempfile::tempdir().unwrap();
    let state = state_with(&tmp, FakeImportFs::default());
    let resp = plan(MigrationTool::Envkit, &state).await;
    assert!(matches!(
        resp,
        Response::Error {
            code: ErrorCode::InvalidSetting,
            ..
        }
    ));
    let resp = start_apply(MigrationTool::Envkit, BTreeMap::new(), state.clone()).await;
    assert!(matches!(resp, Response::Error { .. }));
}

#[tokio::test]
async fn candidates_list_sites_with_settings_and_bulk_tools() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let home = base.join("home");
    let acme = real_dir(&base.join("acme"));
    let plain = real_dir(&base.join("plain"));
    let fs = FakeImportFs::with_home(&home)
        .file(acme.join(".lerd.yaml"), "php_version: '8.2'\n")
        .file(lerd_sites(&home), "sites: []\n")
        .dir(plain.clone());
    let state = state_with(&tmp, fs);
    link_site(&state, "acme", &acme).await;
    link_site(&state, "plain", &plain).await;
    let Response::MigrationCandidates {
        candidates,
        bulk_available,
    } = super::candidates(None, &state).await
    else {
        panic!("expected MigrationCandidates");
    };
    assert_eq!(candidates.len(), 1, "{candidates:?}");
    assert_eq!(candidates[0].site, "acme");
    assert_eq!(candidates[0].tools, vec![MigrationTool::Lerd]);
    assert_eq!(bulk_available, vec![MigrationTool::Lerd]);
    let Response::MigrationCandidates { candidates, .. } =
        super::candidates(Some(&plain), &state).await
    else {
        panic!("expected MigrationCandidates");
    };
    assert!(candidates.is_empty());
}

#[test]
fn a_defaulted_lerd_root_is_silent_and_a_configured_one_is_reported() {
    let home = PathBuf::from("/h");
    let fs =
        FakeImportFs::with_home(&home).file(lerd_config(&home), "php:\n  default_version: '8.4'\n");
    let regs = gather::registries(&fs, Language::En);
    assert!(regs.lerd.is_some());
    assert!(regs.parked[&Tool::Lerd].missing.is_empty());
    let fs = FakeImportFs::with_home(&home)
        .file(lerd_config(&home), "parked_directories:\n  - /h/gone\n");
    let regs = gather::registries(&fs, Language::En);
    assert_eq!(
        regs.parked[&Tool::Lerd].missing,
        vec![PathBuf::from("/h/gone")]
    );
}

#[cfg(target_os = "macos")]
#[test]
fn herd_never_parks_its_own_links_folder() {
    let home = PathBuf::from("/h");
    let root = herd_root(&home);
    let config = format!(
        r#"{{"tld":"test","paths":["{}","/h/Sites"]}}"#,
        root.join("Sites").display()
    );
    let fs = FakeImportFs::with_home(&home)
        .file(root.join("config.json"), config)
        .dir(root.join("Sites"))
        .dir("/h/Sites/shop")
        .dir("/h/Sites/blog");
    let regs = gather::registries(&fs, Language::En);
    let listing = &regs.parked[&Tool::Herd];
    assert_eq!(listing.roots, vec![PathBuf::from("/h/Sites")]);
    let names: Vec<&str> = listing.children.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, vec!["blog", "shop"]);
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn a_herd_bulk_import_configures_a_parked_child() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let home = base.join("home");
    let sites = real_dir(&home.join("Sites"));
    let shop = real_dir(&sites.join("shop"));
    let root = herd_root(&home);
    let config = format!(r#"{{"tld":"test","paths":["{}"]}}"#, sites.display());
    let fs = FakeImportFs::with_home(&home)
        .file(root.join("config.json"), config)
        .file(shop.join("herd.yml"), "aliases:\n  - shop-admin\n");
    let state = state_with(&tmp, fs);
    let (job, log) = run_bulk(&state, MigrationTool::Herd, BTreeMap::new()).await;
    assert_eq!(job, JobState::Succeeded, "{log:?}");
    let written = std::fs::read_to_string(shop.join(PROJECT_FILE_NAME)).unwrap();
    assert!(written.contains("shop-admin"), "{written}");
    let cfg = state.config.lock().await;
    assert!(cfg
        .parked
        .paths
        .contains(&sites.to_string_lossy().into_owned()));
}

struct LerdFixture {
    tmp: tempfile::TempDir,
    parked: PathBuf,
    alpha: PathBuf,
    beta: PathBuf,
    gamma: PathBuf,
    fs: FakeImportFs,
}

fn lerd_fixture() -> LerdFixture {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let home = base.join("home");
    let parked = real_dir(&home.join("Lerd"));
    let alpha = real_dir(&base.join("proj/alpha"));
    let beta = real_dir(&base.join("proj/beta"));
    let gamma = real_dir(&base.join("proj/gamma"));
    let taken = real_dir(&base.join("proj/taken"));
    let sites = format!(
        "sites:\n\
         \x20 - name: alpha\n    path: {}\n    domains: [alpha.test, alpha-admin.test]\n\
         \x20 - name: beta\n    path: {}\n    domains: [beta.test, beta-api.test]\n\
         \x20 - name: gamma\n    path: {}\n\
         \x20 - name: taken\n    path: {}\n    domains: [taken.test, taken-x.test]\n",
        alpha.display(),
        beta.display(),
        gamma.display(),
        taken.display()
    );
    let config = format!("parked_directories:\n  - {}\n", parked.display());
    let fs = FakeImportFs::with_home(&home)
        .file(lerd_config(&home), config)
        .file(lerd_sites(&home), sites)
        .dir(parked.clone())
        .dir(alpha.clone())
        .dir(beta.clone())
        .dir(taken)
        .file(
            gamma.join(".lerd.yaml"),
            "custom_workers:\n  vite:\n    command: npm run dev\n",
        );
    LerdFixture {
        tmp,
        parked,
        alpha,
        beta,
        gamma,
        fs,
    }
}

#[tokio::test]
async fn a_lerd_bulk_import_parks_links_and_skips_a_conflict() {
    let f = lerd_fixture();
    let state = state_with(&f.tmp, f.fs.clone());
    let elsewhere = real_dir(&base(&f.tmp).join("elsewhere/taken"));
    link_site(&state, "taken", &elsewhere).await;
    let (job, log) = run_bulk(&state, MigrationTool::Lerd, BTreeMap::new()).await;
    assert_eq!(job, JobState::Succeeded, "{log:?}");
    for (dir, domain) in [(&f.alpha, "alpha-admin"), (&f.beta, "beta-api")] {
        let written = std::fs::read_to_string(dir.join(PROJECT_FILE_NAME)).unwrap();
        assert!(written.contains(domain), "{written}");
    }
    assert!(
        log.iter()
            .any(|l| l.starts_with(WARNING_PREFIX) && l.contains("taken")),
        "{log:?}"
    );
    let router = state.router.read().await;
    assert!(router.get("alpha").is_some());
    assert!(router.get("beta").is_some());
    drop(router);
    let cfg = state.config.lock().await;
    assert!(cfg
        .parked
        .paths
        .contains(&f.parked.to_string_lossy().into_owned()));
}

async fn gamma_digest(state: &DaemonState, gamma: &Path) -> String {
    let Response::MigrationPlan { plan: found } = plan(MigrationTool::Lerd, state).await else {
        panic!("expected MigrationPlan");
    };
    found
        .sites
        .iter()
        .find(|s| s.path == gamma)
        .and_then(|s| s.processes_digest.clone())
        .unwrap()
}

#[tokio::test]
async fn processes_need_a_matching_digest() {
    let f = lerd_fixture();
    let state = state_with(&f.tmp, f.fs.clone());
    let (job, log) = run_bulk(&state, MigrationTool::Lerd, BTreeMap::new()).await;
    assert_eq!(job, JobState::Succeeded, "{log:?}");
    assert!(
        log.iter().any(|l| l.starts_with("warning: gamma: ")),
        "{log:?}"
    );
    let cfg = state.config.lock().await;
    assert!(cfg
        .site_processes
        .linked
        .get("gamma")
        .is_none_or(|e| e.set.get("vite").is_none()));
}

#[tokio::test]
async fn processes_need_the_digest_of_the_same_command() {
    let f = lerd_fixture();
    let state = state_with(&f.tmp, f.fs.clone());
    let other = yerd_config::ProjectFile::from_toml(
        "[[processes]]\nname = \"vite\"\ncommand = \"npm run build\"\n",
    )
    .unwrap();
    let wrong = crate::project_file::processes_digest(&other).unwrap();
    assert_ne!(wrong, gamma_digest(&state, &f.gamma).await);
    let trust = BTreeMap::from([(f.gamma.clone(), wrong)]);
    let (job, log) = run_bulk(&state, MigrationTool::Lerd, trust).await;
    assert_eq!(job, JobState::Succeeded, "{log:?}");
    assert!(
        log.iter().any(|l| l.starts_with("warning: gamma: ")),
        "{log:?}"
    );
    assert!(state.router.read().await.get("gamma").is_some());
    let cfg = state.config.lock().await;
    assert!(cfg
        .site_processes
        .linked
        .get("gamma")
        .is_none_or(|e| e.set.get("vite").is_none()));
}

#[tokio::test]
async fn processes_import_with_the_confirmed_digest() {
    let f = lerd_fixture();
    let state = state_with(&f.tmp, f.fs.clone());
    let digest = gamma_digest(&state, &f.gamma).await;
    let trust = BTreeMap::from([(f.gamma.clone(), digest)]);
    let (job, log) = run_bulk(&state, MigrationTool::Lerd, trust).await;
    assert_eq!(job, JobState::Succeeded, "{log:?}");
    let cfg = state.config.lock().await;
    let entry = cfg.site_processes.linked.get("gamma").unwrap();
    assert!(entry.set.get("vite").is_some());
}

#[tokio::test]
async fn an_existing_project_file_is_applied_not_plain_linked() {
    let f = lerd_fixture();
    let own = "name = \"alpha-own\"\n";
    std::fs::write(f.alpha.join(PROJECT_FILE_NAME), own).unwrap();
    let fs = f.fs.clone().file(f.alpha.join(PROJECT_FILE_NAME), own);
    let state = state_with(&f.tmp, fs);
    let (job, log) = run_bulk(&state, MigrationTool::Lerd, BTreeMap::new()).await;
    assert_eq!(job, JobState::Succeeded, "{log:?}");
    assert_eq!(
        std::fs::read_to_string(f.alpha.join(PROJECT_FILE_NAME)).unwrap(),
        own
    );
    let router = state.router.read().await;
    assert!(router.get("alpha-own").is_some());
    assert!(router.get("alpha").is_none());
}

#[tokio::test]
async fn sites_under_a_parked_folder_that_failed_to_park_are_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let home = base.join("home");
    let parked = home.join("Lerd");
    let delta = parked.join("delta");
    let sites = format!(
        "sites:\n  - name: delta\n    path: {}\n    php_version: '8.1'\n",
        delta.display()
    );
    let config = format!("parked_directories:\n  - {}\n", parked.display());
    let fs = FakeImportFs::with_home(&home)
        .file(lerd_config(&home), config)
        .file(lerd_sites(&home), sites)
        .dir(parked.clone())
        .dir(delta.clone());
    let state = state_with(&tmp, fs);
    let (job, log) = run_bulk(&state, MigrationTool::Lerd, BTreeMap::new()).await;
    assert_eq!(job, JobState::Failed, "{log:?}");
    let skipped = tr!(Language::En, "daemon-migrate-skipped-park-failed");
    assert!(
        log.iter()
            .any(|l| l == &labelled(Some("delta"), WARNING_PREFIX, &skipped)),
        "{log:?}"
    );
    assert!(
        !log.iter()
            .any(|l| l.starts_with(&labelled(Some("delta"), FAILED_PREFIX, ""))),
        "{log:?}"
    );
}

#[tokio::test]
async fn a_preview_without_settings_offers_no_contents() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let dir = real_dir(&base.join("acme"));
    let fs = FakeImportFs::with_home(&base.join("home"))
        .file(dir.join("herd.yml"), "integrations:\n  forge: 1\n");
    let state = state_with(&tmp, fs);
    let p = preview_of(&dir, &state).await;
    assert_eq!(p.tool, Some(MigrationTool::Herd));
    assert_eq!(p.contents, None);
    assert!(!p.unmapped.is_empty());
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn a_linked_site_with_a_nameless_project_file_keeps_the_tools_name() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let home = base.join("home");
    let shop_app = real_dir(&base.join("x/shop-app"));
    let own = "php = \"8.3\"\n";
    std::fs::write(shop_app.join(PROJECT_FILE_NAME), own).unwrap();
    let root = herd_root(&home);
    let fs = FakeImportFs::with_home(&home)
        .file(root.join("config.json"), r#"{"tld":"test","paths":[]}"#)
        .file(shop_app.join(PROJECT_FILE_NAME), own)
        .link(root.join("Sites/shop"), shop_app.clone());
    let state = state_with(&tmp, fs);
    let (_, log) = run_bulk(&state, MigrationTool::Herd, BTreeMap::new()).await;
    let router = state.router.read().await;
    assert!(router.get("shop").is_some(), "{log:?}");
    assert!(router.get("shop-app").is_none(), "{log:?}");
}

#[tokio::test]
async fn a_symlinked_child_of_a_root_that_failed_to_park_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let home = base.join("home");
    let parked = home.join("Lerd");
    let target = real_dir(&base.join("elsewhere/delta"));
    let sites = format!(
        "sites:\n  - name: delta\n    path: {}\n    php_version: '8.1'\n",
        parked.join("delta").display()
    );
    let config = format!("parked_directories:\n  - {}\n", parked.display());
    let fs = FakeImportFs::with_home(&home)
        .file(lerd_config(&home), config)
        .file(lerd_sites(&home), sites)
        .dir(parked.clone())
        .dir(target.clone())
        .link(parked.join("delta"), target.clone());
    let state = state_with(&tmp, fs);
    let (_, log) = run_bulk(&state, MigrationTool::Lerd, BTreeMap::new()).await;
    let skipped = tr!(Language::En, "daemon-migrate-skipped-park-failed");
    assert!(
        log.iter()
            .any(|l| l == &labelled(Some("delta"), WARNING_PREFIX, &skipped)),
        "{log:?}"
    );
    assert!(!target.join(PROJECT_FILE_NAME).exists(), "{log:?}");
}

#[cfg(target_os = "macos")]
#[test]
fn valet_never_parks_its_own_links_folder() {
    let home = PathBuf::from("/h");
    let root = valet_root(&home);
    let config = format!(
        r#"{{"tld":"test","paths":["{}","/h/Sites"]}}"#,
        root.join("Sites").display()
    );
    let fs = FakeImportFs::with_home(&home)
        .file(root.join("config.json"), config)
        .dir(root.join("Sites"))
        .dir("/h/Sites/shop")
        .dir("/h/Sites/blog");
    let regs = gather::registries(&fs, Language::En);
    assert!(regs.valet.is_some());
    let listing = &regs.parked[&Tool::Valet];
    assert_eq!(listing.roots, vec![PathBuf::from("/h/Sites")]);
    let names: Vec<&str> = listing.children.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, vec!["blog", "shop"]);
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn a_valet_bulk_import_configures_a_parked_child() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let home = base.join("home");
    let sites = real_dir(&home.join("Sites"));
    let shop = real_dir(&sites.join("shop"));
    let root = valet_root(&home);
    let config = format!(r#"{{"tld":"test","paths":["{}"]}}"#, sites.display());
    let fs = FakeImportFs::with_home(&home)
        .file(root.join("config.json"), config)
        .dir(shop.clone())
        .link(root.join("Sites/shop-admin"), shop.clone());
    let state = state_with(&tmp, fs);
    let (job, log) = run_bulk(&state, MigrationTool::Valet, BTreeMap::new()).await;
    assert_eq!(job, JobState::Succeeded, "{log:?}");
    let written = std::fs::read_to_string(shop.join(PROJECT_FILE_NAME)).unwrap();
    assert!(written.contains("shop-admin"), "{written}");
    let cfg = state.config.lock().await;
    assert!(cfg
        .parked
        .paths
        .contains(&sites.to_string_lossy().into_owned()));
}

#[tokio::test]
async fn a_valetrc_only_folder_previews_as_valet() {
    let tmp = tempfile::tempdir().unwrap();
    let base = base(&tmp);
    let dir = real_dir(&base.join("acme"));
    let fs =
        FakeImportFs::with_home(&base.join("home")).file(dir.join(".valetrc"), "php=php@8.3\n");
    let state = state_with(&tmp, fs);
    let p = preview_of(&dir, &state).await;
    assert_eq!(p.detected, vec![MigrationTool::Valet]);
    assert_eq!(p.tool, Some(MigrationTool::Valet));
    let contents = p.contents.unwrap();
    assert!(contents.contains("php = \"8.3\""), "{contents}");
}

#[tokio::test]
async fn a_bulk_import_fails_when_the_source_is_gone() {
    let tmp = tempfile::tempdir().unwrap();
    let home = base(&tmp).join("home");
    let state = state_with(&tmp, FakeImportFs::with_home(&home));
    let (job, log) = run_bulk(&state, MigrationTool::Lerd, BTreeMap::new()).await;
    assert_eq!(job, JobState::Failed, "{log:?}");
    assert!(log.iter().any(|l| l.starts_with("error: ")), "{log:?}");
}

#[tokio::test]
async fn the_dry_run_reads_the_name_an_existing_project_file_declares() {
    let f = lerd_fixture();
    let own = "name = \"beta\"\n";
    std::fs::write(f.alpha.join(PROJECT_FILE_NAME), own).unwrap();
    let fs = f.fs.clone().file(f.alpha.join(PROJECT_FILE_NAME), own);
    let state = state_with(&f.tmp, fs);
    let Response::MigrationPlan { plan: found } = plan(MigrationTool::Lerd, &state).await else {
        panic!("expected MigrationPlan");
    };
    let alpha = found.sites.iter().find(|s| s.path == f.alpha).unwrap();
    assert!(alpha.conflict.is_none(), "{alpha:?}");
    let beta = found.sites.iter().find(|s| s.path == f.beta).unwrap();
    assert!(beta.conflict.is_some(), "{beta:?}");
}

#[test]
fn the_gatherer_records_which_entries_are_symlinks() {
    let home = PathBuf::from("/h");
    let flock_root = if cfg!(target_os = "macos") {
        home.join("Library/Application Support/Flock")
    } else {
        home.join(".local/share/flock")
    };
    let fs = FakeImportFs::with_home(&home)
        .file(lerd_config(&home), "parked_directories:\n  - /h/Sites\n")
        .file(
            lerd_sites(&home),
            "sites:\n  - name: other\n    path: /h/Sites/other\n  - name: app\n    path: /h/Sites/app\n",
        )
        .file(
            flock_root.join("config.json"),
            r#"{"parked":["/h/Sites"],"sites":[{"name":"app","path":"/h/Sites/app"}]}"#,
        )
        .dir("/h/Sites/other")
        .link("/h/Sites/app", "/h/Sites/other");
    let regs = gather::registries(&fs, Language::En);
    let lerd: Vec<(&str, bool)> = regs
        .lerd
        .as_ref()
        .unwrap()
        .sites
        .iter()
        .map(|s| (s.name.as_str(), s.raw_is_link))
        .collect();
    assert_eq!(lerd, vec![("other", false), ("app", true)]);
    assert!(regs.flock.as_ref().unwrap().sites[0].raw_is_link);
    let listing = &regs.parked[&Tool::Flock];
    let link = |name: &str| {
        listing
            .children
            .iter()
            .position(|(n, _)| n == name)
            .is_some_and(|i| listing.is_link_child(i))
    };
    assert!(link("app"));
    assert!(!link("other"));
}

#[test]
fn a_folder_real_in_one_root_and_linked_from_another_keeps_its_root() {
    let home = PathBuf::from("/h");
    let flock_root = if cfg!(target_os = "macos") {
        home.join("Library/Application Support/Flock")
    } else {
        home.join(".local/share/flock")
    };
    for parked in [r#"["/h/A","/h/B"]"#, r#"["/h/B","/h/A"]"#] {
        let fs = FakeImportFs::with_home(&home)
            .file(
                flock_root.join("config.json"),
                format!(r#"{{"parked":{parked}}}"#),
            )
            .dir("/h/A/app")
            .link("/h/B/app", "/h/A/app");
        let regs = gather::registries(&fs, Language::En);
        let listing = &regs.parked[&Tool::Flock];
        assert_eq!(
            listing.child_roots.get(Path::new("/h/A/app")),
            Some(&PathBuf::from("/h/A")),
            "{parked}"
        );
        assert_eq!(listing.children.len(), 2, "{parked}");
        assert_eq!(listing.linked_children.len(), 1, "{parked}");
        let real = listing
            .children
            .iter()
            .enumerate()
            .filter(|(i, _)| !listing.is_link_child(*i))
            .count();
        assert_eq!(real, 1, "{parked}");
        assert_eq!(
            listing.parked_name(Path::new("/h/A/app"), |_| true),
            Some("app"),
            "{parked}"
        );
    }
}
