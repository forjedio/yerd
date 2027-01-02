use yerd_core::worktree::WorktreeAddition;
use yerd_core::PhpVersion;

use super::*;
use crate::worktree::deps::LARAVEL_ENV;
use crate::worktree::fakes::{git, kill_adds, write, FakeStep, World, SHOP_ENV};
use crate::worktree::git::has_marker;

const COMPOSER: &str = "composer install --no-interaction --no-ansi";
const MIGRATE: &str = "php artisan migrate --force --no-interaction";
const SEED: &str = "php artisan db:seed --force --no-interaction";

fn artisan_ran(world: &World) -> bool {
    let labels = world.steps.labels();
    labels.iter().any(|label| label.contains("artisan"))
}

fn fail_at(world: &World, label: &'static str) {
    world.steps.script(move |step| {
        if step.label.contains(label) {
            FakeStep::Fail("boom".to_owned())
        } else {
            FakeStep::Succeed
        }
    });
}

/// Blocks every step named `label` until its job is cancelled.
fn block_at(world: &World, label: &'static str) {
    world.steps.script(move |step| {
        if step.label.contains(label) {
            FakeStep::UntilCancelled(None)
        } else {
            FakeStep::Succeed
        }
    });
}

async fn state_of(world: &World, path: &Path) -> (WorktreeState, Option<String>) {
    let entry = world.entry(path).await.unwrap();
    (entry.state, entry.failure)
}

async fn setup_again(world: &World, path: &Path) -> JobId {
    World::job(setup(path, None, None, None, &world.state).await)
}

async fn switch(world: &World, path: &Path, mode: WorktreeDbMode) -> JobId {
    World::job(set_database(path, mode, None, &world.state).await)
}

fn refusal(response: Response) -> (ErrorCode, String) {
    match response {
        Response::Error { code, message } => (code, message),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn env_file(path: &Path) -> String {
    std::fs::read_to_string(path.join(".env")).unwrap()
}

/// A worktree made with git alone.
fn manual_worktree(world: &World, folder: &str, branch: &str) -> PathBuf {
    let path = world.repo.with_file_name(folder);
    let shown = path.to_str().unwrap();
    git(&world.repo, &["worktree", "add", "-q", "-b", branch, shown]);
    path
}

async fn detect(world: &World, path: &Path) -> JobId {
    let listed = world.state.worktrees.git.list(&world.repo, &world.state);
    let listed = listed.await.unwrap();
    let found = listed.iter().find(|w| w.path == path).unwrap();
    let started = start_detected(&world.repo, found, &world.state).await;
    started.unwrap().unwrap()
}

#[tokio::test]
async fn sets_a_worktree_up_in_order() {
    let world = World::new().await;
    let path = world.add("feature/a", Some(WorktreeDbMode::Empty)).await;
    assert_eq!(path, world.repo.join("shop-feature-a"));
    assert_eq!(
        world.steps.labels(),
        [COMPOSER, "npm ci", MIGRATE, "npm run build"]
    );
    assert_eq!(world.databases.calls(), ["create shop_feature_a"]);

    let entry = world.entry(&path).await.unwrap();
    assert_eq!(entry.state, WorktreeState::Ready);
    assert!(entry.created);
    assert_eq!(entry.branch, "feature/a");
    assert_eq!(entry.request, WorktreeRequest::default());
    assert_eq!(entry.database.unwrap().name, "shop_feature_a");
    assert!(has_marker(&world.repo, &path));

    let site = served_at(&*world.state.router.read().await, &path).unwrap();
    assert_eq!(site.name(), "shop-feature-a");
    assert_eq!(site.php(), PhpVersion::new(8, 2));
    let router = world.state.router.read().await;
    let host = router.resolve("feature-a.shop.test").unwrap();
    assert_eq!(host.name(), "shop-feature-a");
    drop(router);

    let url = crate::public_url::site_url(&world.state, "feature-a.shop.test", false).await;
    assert_eq!(World::env(&path, "APP_URL"), Some(url));
    assert_eq!(
        World::env(&path, "DB_DATABASE").as_deref(),
        Some("shop_feature_a")
    );
    assert_eq!(
        World::env(&path, "REDIS_PREFIX").as_deref(),
        Some("feature-a.shop_database_")
    );
    assert_eq!(env_file(&world.repo), SHOP_ENV);
    let local = std::fs::read_to_string(path.join(".yerd.local.toml")).unwrap();
    assert!(local.contains("db_isolated = true"), "{local}");
    for checkout in [&world.repo, &path] {
        assert_eq!(git(checkout, &["status", "--porcelain"]), "");
    }
}

#[tokio::test]
async fn a_shared_database_is_neither_created_nor_migrated() {
    let world = World::new().await;
    let path = world.add("a", None).await;
    assert!(world.databases.calls().is_empty());
    assert!(!artisan_ran(&world));
    assert_eq!(World::env(&path, "DB_DATABASE").as_deref(), Some("shop"));
}

#[tokio::test]
async fn a_failure_names_its_step_and_keeps_the_worktree() {
    for (label, phase) in [
        ("composer", "Installing dependencies"),
        ("migrate", "Migrating"),
        ("run build", "Building"),
    ] {
        let world = World::new().await;
        fail_at(&world, label);
        let spec = World::spec("a", Some(WorktreeDbMode::Empty));
        let (path, job) = world.start_add(spec).await;
        assert_eq!(world.fails(&job).await, "boom");
        assert_eq!(
            state_of(&world, &path).await,
            (WorktreeState::Failed, Some(phase.to_owned()))
        );
        assert!(path.join("artisan").is_file());
        assert!(path.join(".env").is_file());
        assert!(world.databases.has("mysql", "shop_a"));
    }
}

#[tokio::test]
async fn an_add_git_refuses_leaves_nothing() {
    let world = World::new().await;
    let spec = WorktreeAddSpec {
        base: Some("no-such-base".to_owned()),
        ..World::spec("a", None)
    };
    let (path, job) = world.start_add(spec).await;
    world.fails(&job).await;
    assert!(world.entry(&path).await.is_none());
    assert!(world.listed().is_empty());
    assert!(!path.exists());
}

#[tokio::test]
async fn an_add_killed_mid_checkout_is_rolled_back_but_keeps_its_branch() {
    let world = World::new().await;
    kill_adds(&world.repo, "true");
    let (path, job) = world.start_add(World::spec("a", None)).await;
    world.fails(&job).await;
    assert!(world.entry(&path).await.is_none());
    assert!(world.listed().is_empty());
    assert!(!path.exists());
    assert!(git(&world.repo, &["branch"]).contains(" a\n"));
}

#[tokio::test]
async fn an_unfinished_worktree_with_a_file_that_is_not_gits_is_left() {
    let world = World::new().await;
    let note = world.repo.join("shop-a/note.txt");
    kill_adds(&world.repo, &format!("echo mine > '{}'", note.display()));
    let (path, job) = world.start_add(World::spec("a", None)).await;
    let message = world.fails(&job).await;
    assert!(message.contains("note.txt"), "{message}");
    assert_eq!(std::fs::read_to_string(&note).unwrap(), "mine\n");
    assert_eq!(world.listed(), [path]);
}

#[tokio::test]
async fn a_checkout_whose_hook_failed_is_complete() {
    let world = World::new().await;
    let hook = world.repo.join(".git/hooks/post-checkout");
    crate::db_admin::tests::write_script(&hook, "echo hook broke >&2; exit 1");
    let (path, job) = world.start_add(World::spec("a", None)).await;
    let log = world.succeeds(&job).await;
    assert!(log.iter().any(|line| line.starts_with("warning: ")));
    assert_eq!(state_of(&world, &path).await, (WorktreeState::Ready, None));
}

#[tokio::test]
async fn a_cancel_after_the_checkout_keeps_the_worktree() {
    let world = World::new().await;
    let started = world.tmp.path().join("hook-started");
    let hook = world.repo.join(".git/hooks/post-checkout");
    crate::db_admin::tests::write_script(
        &hook,
        &format!("touch '{}'; exec sleep 60", started.display()),
    );
    let (path, job) = world.start_add(World::spec("a", None)).await;
    world.until(&job, || started.exists()).await;
    world.state.jobs.cancel(&job).await;
    assert_eq!(world.wait(&job).await.0, JobState::Cancelled);
    assert_eq!(
        state_of(&world, &path).await,
        (WorktreeState::Failed, Some(INTERRUPTED.to_owned()))
    );
    assert!(path.join("artisan").is_file());
    world.succeeds(&setup_again(&world, &path).await).await;
    assert_eq!(state_of(&world, &path).await.0, WorktreeState::Ready);
}

#[tokio::test]
async fn an_existing_worktree_with_untracked_work_is_refused_and_intact() {
    let world = World::new().await;
    let path = manual_worktree(&world, "mine", "mine");
    write(&path.join("work.txt"), "precious");
    let spec = WorktreeAddSpec {
        branch: None,
        git_args: vec![
            "-b".to_owned(),
            "other".to_owned(),
            path.to_string_lossy().into_owned(),
        ],
        ..World::spec("x", None)
    };
    let (code, _) = refusal(add(spec, &world.state).await);
    assert_eq!(code, ErrorCode::AlreadyExists);
    assert!(world.entry(&path).await.is_none());
    assert_eq!(world.listed(), std::slice::from_ref(&path));
    assert_eq!(
        std::fs::read_to_string(path.join("work.txt")).unwrap(),
        "precious"
    );
}

#[tokio::test]
async fn a_worktree_that_appears_at_the_target_is_never_rolled_back() {
    let world = World::new().await;
    let path = world.repo.join("shop-a");
    let plan = AddPlan {
        repo: world.repo.clone(),
        target: path.clone(),
        git: GitArgs::Branch {
            name: "a".to_owned(),
            base: None,
        },
    };
    let shown = path.to_str().unwrap();
    git(&world.repo, &["worktree", "add", "-q", "-b", "b", shown]);
    write(&path.join("work.txt"), "precious");
    let (id, cancel) = world.state.jobs.create().await;
    let manager = &world.state.worktrees;
    let claim = manager.claim(&path, Some(id.clone()), false).unwrap();
    spawn(Work::Add(plan), claim, id.clone(), cancel, &world.state);
    world.fails(&id).await;
    assert_eq!(world.listed(), std::slice::from_ref(&path));
    assert!(path.join("work.txt").is_file());
}

#[tokio::test]
async fn branches_with_the_same_label_get_two_folders() {
    let world = World::new().await;
    let first = world.add("feature/a", None).await;
    let second = world.add("feature-a", None).await;
    assert_eq!(first, world.repo.join("shop-feature-a"));
    assert_eq!(second, world.repo.join("shop-feature-a-2"));
    let domain = |entry: WorktreeEntry| entry.domain.as_str().to_owned();
    assert_eq!(domain(world.entry(&first).await.unwrap()), "feature-a.shop");
    assert_eq!(
        domain(world.entry(&second).await.unwrap()),
        "feature-a-2.shop"
    );
}

#[tokio::test]
async fn refuses_requests_git_should_not_see() {
    let world = World::new().await;
    let spec = World::spec("a", None);
    let args = |args: &[&str]| WorktreeAddSpec {
        branch: None,
        git_args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        ..spec.clone()
    };
    let cases = [
        World::spec("--force", None),
        WorktreeAddSpec {
            base: Some("-b".to_owned()),
            ..spec.clone()
        },
        WorktreeAddSpec {
            git_args: vec!["x".to_owned()],
            ..spec.clone()
        },
        args(&[]),
        args(&["../relative"]),
        WorktreeAddSpec {
            site: "nobody".to_owned(),
            ..spec.clone()
        },
    ];
    for case in cases {
        refusal(add(case.clone(), &world.state).await);
    }
    assert!(world.listed().is_empty());
    assert!(world.state.config.lock().await.worktrees.is_empty());
}

/// Git would pass the `-f` or `-D` on to `git branch`, which moves or deletes
/// `victim`. The refusal
/// starts no job, and only a job runs `git worktree add`.
#[tokio::test]
async fn refuses_a_name_git_would_read_as_an_option() {
    let world = World::new().await;
    world.commit_on("victim", &[("victim.txt", "x")]);
    let refs = || git(&world.repo, &["for-each-ref"]);
    let before = refs();
    let target = world.tmp.path().join("w");
    let target = target.to_str().unwrap();
    let upstream = world.tmp.path().join("--set-upstream-to=victim");
    let upstream = upstream.to_str().unwrap();
    let config = std::fs::read_to_string(world.repo.join(".git/config")).unwrap();
    for args in [
        vec!["-b", "-f", target, "victim"],
        vec!["-b", "-D", target, "victim"],
        vec!["-b-D", target, "victim"],
        vec!["-qb", "-D", target, "victim"],
        vec!["-B", "-D", target, "victim"],
        vec!["-b", "-D"],
        vec!["-b", "victim", "--", target, "-D"],
        vec!["-b", "victim", "--", target, "-f"],
        vec!["-b", "victim", "--end-of-options", target, "-D"],
        vec!["-b", "victim", "--end-of-options", "-D"],
        vec!["--", "-D", "victim"],
        vec![upstream],
        vec!["-b", "x", upstream, "main"],
    ] {
        let spec = WorktreeAddSpec {
            branch: None,
            git_args: args.iter().map(|arg| (*arg).to_owned()).collect(),
            ..World::spec("x", None)
        };
        let (code, message) = refusal(add(spec, &world.state).await);
        assert_eq!(code, ErrorCode::InvalidPath, "{args:?}");
        assert!(message.contains("start with"), "{args:?}: {message}");
    }
    assert_eq!(refs(), before);
    let after = std::fs::read_to_string(world.repo.join(".git/config")).unwrap();
    assert_eq!(after, config);
    assert!(world.listed().is_empty());
    assert!(world.state.config.lock().await.worktrees.is_empty());
}

#[tokio::test]
async fn an_existing_branch_is_checked_out_and_git_args_pass_through() {
    let world = World::new().await;
    world.commit_on("old", &[("old.txt", "old")]);
    let path = world.add("old", None).await;
    assert!(path.join("old.txt").is_file());

    let target = world.tmp.path().join("elsewhere");
    let spec = WorktreeAddSpec {
        branch: None,
        git_args: vec![
            "--detach".to_owned(),
            target.to_string_lossy().into_owned(),
            "old".to_owned(),
        ],
        ..World::spec("x", None)
    };
    let (path, job) = world.start_add(spec).await;
    world.succeeds(&job).await;
    assert_eq!(path, std::fs::canonicalize(&target).unwrap());
    assert_eq!(world.entry(&path).await.unwrap().branch, "elsewhere");
}

/// Stores the `adding` entry an add saves before it runs git.
async fn adding_entry(world: &World, path: &Path, db: WorktreeDbMode) {
    let entry = WorktreeEntry {
        repo: world.repo.to_string_lossy().into_owned(),
        branch: "a".to_owned(),
        domain: Domain::parse_subpart("a.shop").unwrap(),
        created: true,
        added: std::collections::BTreeSet::new(),
        state: WorktreeState::Adding,
        state_before_missing: None,
        failure: None,
        database: None,
        request: WorktreeRequest {
            db: Some(db),
            build: Some(WorktreeBuild::Skip),
            migrate: Some(true),
            ..WorktreeRequest::default()
        },
    };
    let key = path.to_string_lossy().into_owned();
    edit_registry(&world.state, |worktrees| {
        worktrees.insert(key, entry);
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn a_daemon_that_died_after_the_checkout_resumes_with_the_stored_request() {
    let world = World::new().await;
    let path = world.repo.with_file_name("resumed");
    adding_entry(&world, &path, WorktreeDbMode::CloneMain).await;
    assert_eq!(manual_worktree(&world, "resumed", "a"), path);
    let job = settle_adding(&path, &world.state).await.unwrap().unwrap();
    world.succeeds(&job).await;
    assert_eq!(world.databases.calls(), ["copy shop shop_a"]);
    assert_eq!(world.steps.labels(), [COMPOSER, "npm ci", MIGRATE]);
    let entry = world.entry(&path).await.unwrap();
    assert!(entry.created);
    assert_eq!(entry.state, WorktreeState::Ready);
    assert_eq!(World::env(&path, "DB_DATABASE").as_deref(), Some("shop_a"));
}

#[tokio::test]
async fn a_daemon_that_died_during_the_checkout_rolls_back() {
    let world = World::new().await;
    kill_adds(&world.repo, "true");
    let path = world.repo.with_file_name("half");
    adding_entry(&world, &path, WorktreeDbMode::CloneMain).await;
    let _ = std::process::Command::new("git")
        .args(["worktree", "add", "-b", "a"])
        .arg(&path)
        .current_dir(&world.repo)
        .output()
        .unwrap();
    assert_eq!(world.listed(), std::slice::from_ref(&path));
    assert_eq!(settle_adding(&path, &world.state).await, Ok(None));
    assert!(world.listed().is_empty());
    assert!(!path.exists());
    assert!(world.entry(&path).await.is_none());
}

#[tokio::test]
async fn an_existing_untracked_env_keeps_all_but_what_it_shares_with_the_parent() {
    let world = World::new().await;
    write(
        &world.repo.join(".env"),
        &format!("{SHOP_ENV}REDIS_PREFIX=shop_\nHORIZON_PREFIX=shop_h:\n"),
    );
    let same = manual_worktree(&world, "same", "same");
    write(
        &same.join(".env"),
        "APP_URL=http://shop.test\nSECRET=mine\nREDIS_PREFIX=shop_\nDB_DATABASE=other\n",
    );
    let own = manual_worktree(&world, "own", "own");
    let kept = "APP_URL=http://my.test\nREDIS_PREFIX=mine_\nHORIZON_PREFIX=mine:\n";
    write(&own.join(".env"), kept);
    for path in [&same, &own] {
        world.succeeds(&detect(&world, path).await).await;
    }
    let url = crate::public_url::site_url(&world.state, "same.shop.test", false).await;
    assert_eq!(World::env(&same, "APP_URL"), Some(url));
    assert_eq!(World::env(&same, "SECRET").as_deref(), Some("mine"));
    assert_eq!(World::env(&same, "DB_DATABASE").as_deref(), Some("other"));
    assert_eq!(
        World::env(&same, "REDIS_PREFIX").as_deref(),
        Some("same.shop_database_")
    );
    assert_eq!(
        World::env(&same, "HORIZON_PREFIX").as_deref(),
        Some("same.shop_horizon:")
    );
    assert_eq!(env_file(&own), kept);
}

#[tokio::test]
async fn a_tracked_env_is_never_edited_and_refuses_isolation() {
    let world = World::new().await;
    world.commit_on("tracked", &[(".env", SHOP_ENV)]);
    write(&world.repo.join(".env"), SHOP_ENV);
    let spec = World::spec("tracked", Some(WorktreeDbMode::Empty));
    let (path, job) = world.start_add(spec).await;
    let message = world.fails(&job).await;
    assert!(message.contains("committed to git"), "{message}");
    assert_eq!(env_file(&path), SHOP_ENV);
    assert!(world.databases.calls().is_empty());
    assert!(!artisan_ran(&world));

    let job = switch(&world, &path, WorktreeDbMode::Share).await;
    let log = world.succeeds(&job).await;
    assert!(log.iter().any(|line| line.contains("committed to git")));
    assert_eq!(env_file(&path), SHOP_ENV);
    assert!(!artisan_ran(&world));
}

#[tokio::test]
async fn packages_are_seeded_only_for_the_same_lockfile() {
    let world = World::new().await;
    world.commit_on(
        "bumped",
        &[
            ("composer.lock", "{\"new\":1}"),
            ("package-lock.json", "[]"),
        ],
    );
    for file in [
        "vendor/composer/installed.json",
        "vendor/pkg/a.php",
        "node_modules/.package-lock.json",
        "node_modules/pkg/a.js",
    ] {
        write(&world.repo.join(file), "{}");
    }
    let same = world.add("same", None).await;
    assert!(same.join("vendor/pkg/a.php").is_file());
    assert!(same.join("node_modules/pkg/a.js").is_file());
    assert_eq!(world.steps.labels(), [COMPOSER, "npm run build"]);

    world.steps.clear();
    let bumped = world.add("bumped", None).await;
    assert!(!bumped.join("vendor").exists());
    assert!(!bumped.join("node_modules").exists());
    assert_eq!(world.steps.labels(), [COMPOSER, "npm ci", "npm run build"]);
}

#[tokio::test]
async fn packages_that_no_longer_match_the_main_checkouts_are_installed_again() {
    let world = World::new().await;
    for file in ["node_modules/.package-lock.json", "node_modules/pkg/a.js"] {
        write(&world.repo.join(file), "{}");
    }
    let path = world.add("a", None).await;
    for (marker, installs) in [("{}", false), ("{\"old\":1}", true)] {
        write(&path.join("node_modules/.package-lock.json"), marker);
        world.steps.clear();
        world.succeeds(&setup_again(&world, &path).await).await;
        let ran = world.steps.labels().contains(&"npm ci".to_owned());
        assert_eq!(ran, installs, "{marker}");
    }
}

#[tokio::test]
async fn packages_are_not_seeded_when_the_checkouts_use_different_lockfiles() {
    let world = World::new().await;
    world.commit_on("shrunk", &[("npm-shrinkwrap.json", "{\"new\":1}")]);
    write(&world.repo.join("node_modules/.package-lock.json"), "{}");
    let path = world.add("shrunk", None).await;
    assert!(!path.join("node_modules").exists());
    assert!(world.steps.labels().contains(&"npm ci".to_owned()));
}

#[tokio::test]
async fn a_copy_that_fails_leaves_no_partial_folder() {
    let world = World::new().await;
    write(&world.repo.join("vendor/composer/installed.json"), "{}");
    let blocked = world.repo.join("vendor/blocked");
    write(&blocked.join("a.php"), "x");
    let mode = |bits| {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(bits)).unwrap();
    };
    mode(0o000);
    let (path, job) = world.start_add(World::spec("a", None)).await;
    let log = world.succeeds(&job).await;
    mode(0o755);
    assert!(log
        .iter()
        .any(|line| line.contains("could not copy vendor")));
    assert!(!path.join("vendor").exists());
    let left = std::fs::read_dir(&path).unwrap().flatten();
    let left: Vec<_> = left
        .map(|entry| entry.file_name().into_string().unwrap())
        .filter(|name| name.contains("yerd-partial"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[tokio::test]
async fn includes_are_copied_but_never_from_or_to_outside() {
    let world = World::new().await;
    let secret = world.tmp.path().join("outside/secret.txt");
    write(&secret, "secret");
    write(&world.repo.join("auth.json"), "{}");
    write(&world.repo.join("storage/keys/a.key"), "key");
    write(&world.repo.join("exported/b.txt"), "b");
    let link = |from: &Path, to: &Path| std::os::unix::fs::symlink(from, to).unwrap();
    link(secret.parent().unwrap(), &world.repo.join("linked"));
    write(
        &world.repo.join(".yerd.toml"),
        "[worktrees]\ninclude = [\"auth.json\", \"storage/keys\", \"linked/secret.txt\", \
         \"exported/b.txt\", \"gone.txt\"]\n",
    );
    git(&world.repo, &["checkout", "-q", "-b", "escape"]);
    std::fs::rename(world.repo.join("exported"), world.tmp.path().join("kept")).unwrap();
    link(secret.parent().unwrap(), &world.repo.join("exported"));
    git(&world.repo, &["add", "exported"]);
    git(&world.repo, &["commit", "-q", "-m", "link"]);
    git(&world.repo, &["checkout", "-q", "main"]);
    std::fs::rename(world.tmp.path().join("kept"), world.repo.join("exported")).unwrap();

    let (path, job) = world.start_add(World::spec("escape", None)).await;
    let log = world.succeeds(&job).await;
    assert!(path.join("auth.json").is_file());
    assert!(path.join("storage/keys/a.key").is_file());
    assert!(!path.join("linked").exists());
    assert!(!world.tmp.path().join("outside/b.txt").exists());
    let warned = |name: &str| {
        log.iter()
            .any(|line| line.starts_with("warning: ") && line.contains(name))
    };
    for name in ["linked/secret.txt", "exported/b.txt", "gone.txt"] {
        assert!(warned(name), "{name}: {log:#?}");
    }
}

/// Installs a fake Node release that discovery accepts.
fn fake_node(world: &World, version: &str) -> PathBuf {
    let root = yerd_platform::node::versions_dir(&world.state.dirs).join(version);
    write(&root.join(".version"), version);
    for name in ["node", "npm", "npx"] {
        write(&root.join("dist/bin").join(name), "");
    }
    root.join("dist/bin")
}

#[tokio::test]
async fn php_and_node_come_from_the_parent_until_the_branch_says_otherwise() {
    let world = World::new().await;
    let old_node = fake_node(&world, "20.0.0");
    let new_node = fake_node(&world, "22.0.0");
    let key = world.repo.to_string_lossy().into_owned();
    world
        .configure(|cfg| {
            cfg.node.sites.insert(key, "20.0.0".to_owned());
        })
        .await;
    world.commit_on(
        "newer",
        &[(
            ".yerd.toml",
            "name = \"shop\"\nphp = \"8.3\"\nnode = \"22.0.0\"\ndomains = [\"www.shop\"]\n[proxy_rules]\n\"/app\" = \"http://127.0.0.1:8090\"\n",
        )],
    );
    for (branch, php, node) in [("plain", "8.2", old_node), ("newer", "8.3", new_node)] {
        world.steps.clear();
        let (path, job) = world.start_add(World::spec(branch, None)).await;
        let log = world.succeeds(&job).await;
        let site = served_at(&*world.state.router.read().await, &path).unwrap();
        assert_eq!(site.php().to_string(), php, "{branch}");
        assert_eq!(site.name(), format!("shop-{branch}"));
        let steps = world.steps.steps();
        let composer = steps.iter().find(|s| s.label == COMPOSER).unwrap();
        let program = composer.program.to_string_lossy();
        assert!(program.contains(&format!("php-{php}/")), "{program}");
        let path_env = composer.env.iter().find(|(key, _)| key == "PATH").unwrap();
        let on_path = std::env::split_paths(&path_env.1).any(|dir| dir == node);
        assert!(on_path, "{branch}: {path_env:?}");
        let ignored = log
            .iter()
            .filter(|l| l.contains("belongs to the main site"));
        assert_eq!(ignored.count(), if branch == "newer" { 2 } else { 0 });
        let shared = log.iter().filter(|l| l.contains("path rule /app"));
        assert_eq!(shared.count(), usize::from(branch == "newer"));
    }
    let cfg = world.state.config.lock().await;
    assert_eq!(cfg.linked[0].name(), "shop");
    assert!(!cfg.domains.linked.contains_key("shop"));
}

#[tokio::test]
async fn artisan_gets_none_of_the_daemons_database_settings() {
    let world = World::new().await;
    world.add("a", Some(WorktreeDbMode::Reseed)).await;
    let steps = world.steps.steps();
    let artisan: Vec<_> = steps
        .iter()
        .filter(|step| step.label.contains("artisan"))
        .collect();
    assert_eq!(artisan.len(), 2);
    for step in artisan {
        for name in LARAVEL_ENV {
            assert!(step.remove_env.contains(&name), "{name}");
            assert!(step.env.iter().all(|(key, _)| key != name), "{name}");
        }
    }
    assert_eq!(world.steps.labels()[2..4], [MIGRATE, SEED]);
}

#[tokio::test]
async fn artisan_never_runs_when_env_changed_after_the_database_step() {
    let world = World::new().await;
    let env = world.repo.join("shop-a/.env");
    world.steps.script(move |step| {
        if step.label.contains("composer") {
            std::fs::write(&env, SHOP_ENV).unwrap();
        }
        FakeStep::Succeed
    });
    let spec = World::spec("a", Some(WorktreeDbMode::Empty));
    let (path, job) = world.start_add(spec).await;
    let message = world.fails(&job).await;
    assert!(message.contains("\"shop\""), "{message}");
    assert!(!artisan_ran(&world));
    assert_eq!(
        state_of(&world, &path).await.1.as_deref(),
        Some("Migrating")
    );
}

#[tokio::test]
async fn artisan_never_seeds_when_env_changed_during_the_migration() {
    let world = World::new().await;
    let env = world.repo.join("shop-a/.env");
    world.steps.script(move |step| {
        if step.label == MIGRATE {
            std::fs::write(&env, SHOP_ENV).unwrap();
        }
        FakeStep::Succeed
    });
    let spec = World::spec("a", Some(WorktreeDbMode::Reseed));
    let (_, job) = world.start_add(spec).await;
    world.fails(&job).await;
    assert!(!world.steps.labels().contains(&SEED.to_owned()));
}

#[tokio::test]
async fn artisan_never_runs_when_an_override_points_elsewhere() {
    let world = World::new().await;
    for override_line in [
        "DB_URL = \"mysql://root@127.0.0.1:3306/shop\"",
        "DATABASE_URL = \"mysql://root@127.0.0.1:3306/shop\"",
        "DB_HOST = \"db.example.com\"",
        "DB_PORT = \"3307\"",
        "DB_SOCKET = \"/tmp/other.sock\"",
    ] {
        write(
            &world.repo.join(".yerd.toml"),
            &format!("[worktrees.env]\n{override_line}\n"),
        );
        let branch = override_line.split(' ').next().unwrap();
        let spec = World::spec(branch, Some(WorktreeDbMode::Empty));
        let (path, job) = world.start_add(spec).await;
        world.fails(&job).await;
        assert!(!artisan_ran(&world), "{override_line}");
        assert_eq!(
            state_of(&world, &path).await.1.as_deref(),
            Some("Preparing database")
        );
        let unmigrated = WorktreeAddSpec {
            migrate: false,
            ..World::spec(&format!("{branch}-2"), Some(WorktreeDbMode::CloneMain))
        };
        let (path, job) = world.start_add(unmigrated).await;
        world.fails(&job).await;
        assert_eq!(world.entry(&path).await.unwrap().database, None);
        assert!(world.databases.calls().is_empty(), "{override_line}");
    }
}

#[tokio::test]
async fn a_sqlite_copy_is_refused_when_the_worktree_uses_an_engine() {
    let world = World::new().await;
    let path = world.add("a", None).await;
    write(&world.repo.join(".env"), "DB_CONNECTION=sqlite\n");
    write(&world.repo.join("database/database.sqlite"), "main");
    for mode in [WorktreeDbMode::CloneMain, WorktreeDbMode::Reset] {
        let message = world.fails(&switch(&world, &path, mode).await).await;
        assert!(message.contains("\"shop\""), "{message}");
        assert!(!path.join("database/database.sqlite").exists());
        assert_eq!(state_of(&world, &path).await, (WorktreeState::Ready, None));
    }
}

#[tokio::test]
async fn a_switch_that_fails_after_recording_the_database_is_finished_by_setup() {
    let world = World::new().await;
    let path = world.add("a", None).await;
    let env = path.join(".env");
    let outside = world.tmp.path().join("outside.env");
    std::fs::rename(&env, &outside).unwrap();
    std::os::unix::fs::symlink(&outside, &env).unwrap();
    let job = switch(&world, &path, WorktreeDbMode::CloneMain).await;
    world.fails(&job).await;
    let entry = world.entry(&path).await.unwrap();
    assert_eq!(entry.state, WorktreeState::Failed);
    assert_eq!(entry.request.db, Some(WorktreeDbMode::CloneMain));
    let untouched = std::fs::read_to_string(&outside).unwrap();
    assert!(untouched.contains("DB_DATABASE=shop\n"), "{untouched}");

    std::fs::remove_file(&env).unwrap();
    std::fs::rename(&outside, &env).unwrap();
    world.succeeds(&setup_again(&world, &path).await).await;
    assert_eq!(World::env(&path, "DB_DATABASE").as_deref(), Some("shop_a"));
    assert_eq!(world.databases.calls(), ["copy shop shop_a"]);
    assert_eq!(state_of(&world, &path).await, (WorktreeState::Ready, None));
}

#[tokio::test]
async fn a_database_override_is_ignored_only_while_isolated() {
    let world = World::new().await;
    write(
        &world.repo.join(".yerd.toml"),
        "[worktrees.env]\nDB_DATABASE = \"fixed\"\nAPP_NAME = \"{{branch}} of {{parent}}\"\n",
    );
    let (path, job) = world
        .start_add(World::spec("own", Some(WorktreeDbMode::Empty)))
        .await;
    let log = world.succeeds(&job).await;
    assert!(log.iter().any(|line| line.contains("DB_DATABASE under")));
    assert_eq!(
        World::env(&path, "DB_DATABASE").as_deref(),
        Some("shop_own")
    );
    assert_eq!(
        World::env(&path, "APP_NAME").as_deref(),
        Some("own of shop")
    );
    let shared = world.add("shared", None).await;
    assert_eq!(World::env(&shared, "DB_DATABASE").as_deref(), Some("fixed"));
}

#[tokio::test]
async fn nothing_is_created_or_dropped_while_the_config_is_cached() {
    let world = World::new().await;
    let shared = world.add("shared", None).await;
    let own = world.add("own", Some(WorktreeDbMode::Empty)).await;
    let calls = world.databases.calls();
    world.steps.clear();
    for (path, mode) in [
        (&shared, WorktreeDbMode::Empty),
        (&own, WorktreeDbMode::Reset),
    ] {
        write(&path.join("bootstrap/cache/config.php"), "");
        let before = env_file(path);
        let message = world.fails(&switch(&world, path, mode).await).await;
        assert!(message.contains("config:clear"), "{message}");
        assert_eq!(world.databases.calls(), calls);
        assert_eq!(env_file(path), before);
        assert!(!artisan_ran(&world));
        assert_eq!(state_of(&world, path).await, (WorktreeState::Ready, None));
    }
}

#[tokio::test]
async fn setup_retries_a_clone_that_failed() {
    let world = World::new().await;
    world.databases.fail(Some("no space"));
    let spec = World::spec("a", Some(WorktreeDbMode::CloneMain));
    let (path, job) = world.start_add(spec).await;
    assert_eq!(world.fails(&job).await, "no space");
    assert_eq!(World::env(&path, "DB_DATABASE").as_deref(), Some("shop"));
    world.databases.fail(None);
    world.succeeds(&setup_again(&world, &path).await).await;
    assert!(world.databases.has("mysql", "shop_a"));
    assert_eq!(World::env(&path, "DB_DATABASE").as_deref(), Some("shop_a"));
    assert!(world.steps.labels().contains(&MIGRATE.to_owned()));
}

#[tokio::test]
async fn setup_still_migrates_after_a_cancel_during_composer() {
    let world = World::new().await;
    block_at(&world, "composer");
    let spec = World::spec("a", Some(WorktreeDbMode::Empty));
    let (path, job) = world.start_add(spec).await;
    world.reaches("composer").await;
    world.state.jobs.cancel(&job).await;
    assert_eq!(world.wait(&job).await.0, JobState::Cancelled);
    world.steps.succeed();
    world.steps.clear();
    world.succeeds(&setup_again(&world, &path).await).await;
    assert_eq!(world.databases.calls(), ["create shop_a"]);
    assert_eq!(
        world.steps.labels(),
        [COMPOSER, "npm ci", MIGRATE, "npm run build"]
    );
}

#[tokio::test]
async fn setup_keeps_the_build_and_migrate_choices_of_a_failed_add() {
    let world = World::new().await;
    world.commit_on(
        "a",
        &[("package.json", r#"{"scripts":{"prod":"x","build":"y"}}"#)],
    );
    fail_at(&world, "npm ci");
    let spec = WorktreeAddSpec {
        migrate: false,
        build: "script:prod".parse().unwrap(),
        ..World::spec("a", Some(WorktreeDbMode::Empty))
    };
    let (path, job) = world.start_add(spec).await;
    world.fails(&job).await;
    world.steps.succeed();
    world.steps.clear();
    world.succeeds(&setup_again(&world, &path).await).await;
    assert_eq!(world.steps.labels(), [COMPOSER, "npm ci", "npm run prod"]);
}

#[tokio::test]
async fn share_after_a_failed_isolated_add_ends_on_the_parents_database() {
    let world = World::new().await;
    fail_at(&world, "composer");
    let spec = World::spec("a", Some(WorktreeDbMode::Empty));
    let (path, job) = world.start_add(spec).await;
    world.fails(&job).await;
    assert_eq!(World::env(&path, "DB_DATABASE").as_deref(), Some("shop_a"));
    world.steps.succeed();
    world.steps.clear();
    world
        .succeeds(&switch(&world, &path, WorktreeDbMode::Share).await)
        .await;
    let entry = world.entry(&path).await.unwrap();
    assert_eq!(entry.state, WorktreeState::Ready);
    assert_eq!(entry.database, None);
    assert_eq!(World::env(&path, "DB_DATABASE").as_deref(), Some("shop"));
    assert!(world.databases.has("mysql", "shop_a"));
    assert!(world.steps.labels().contains(&COMPOSER.to_owned()));
    assert!(!artisan_ran(&world));
    assert!(!path.join(".yerd.local.toml").exists());
}

#[tokio::test]
async fn a_second_add_and_a_setup_are_refused_while_a_job_runs() {
    let world = World::new().await;
    block_at(&world, "composer");
    let (path, job) = world.start_add(World::spec("a", None)).await;
    world.reaches("composer").await;
    let refusals = [
        add(World::spec("a", None), &world.state).await,
        setup(&path, None, None, None, &world.state).await,
        set_database(&path, WorktreeDbMode::Empty, None, &world.state).await,
    ];
    for response in refusals {
        let (code, message) = refusal(response);
        assert_eq!(code, ErrorCode::AlreadyExists);
        assert!(message.contains("yerd worktree wait"), "{message}");
    }
    world.state.jobs.cancel(&job).await;
    world.wait(&job).await;
}

#[tokio::test]
async fn user_jobs_pass_and_replace_the_watchers_queue() {
    let world = World::new().await;
    let detected: Vec<PathBuf> = ["d1", "d2", "d3", "d4"]
        .iter()
        .map(|name| manual_worktree(&world, name, name))
        .collect();
    let busy = [detected[0].clone(), detected[1].clone()];
    world.steps.script(move |step| {
        if step.label.contains("composer") && busy.contains(&step.cwd) {
            FakeStep::UntilCancelled(None)
        } else {
            FakeStep::Succeed
        }
    });
    let mut jobs = Vec::new();
    for path in &detected[..2] {
        jobs.push(detect(&world, path).await);
    }
    world
        .until(&jobs[1], || world.steps.labels().len() >= 2)
        .await;
    for path in &detected[2..] {
        jobs.push(detect(&world, path).await);
        let served = served_at(&*world.state.router.read().await, path);
        assert!(served.is_some());
        assert_eq!(state_of(&world, path).await.0, WorktreeState::Pending);
    }

    world.add("mine", None).await;
    world.steps.clear();
    world
        .succeeds(&setup_again(&world, &detected[2]).await)
        .await;
    assert_eq!(world.steps.labels(), [COMPOSER, "npm ci"]);
    world.steps.clear();
    let job = switch(&world, &detected[3], WorktreeDbMode::Empty).await;
    world.succeeds(&job).await;
    assert_eq!(world.steps.labels(), [COMPOSER, "npm ci", MIGRATE]);
    for replaced in &jobs[2..] {
        assert_eq!(world.wait(replaced).await.0, JobState::Cancelled);
    }
    for path in &detected[2..] {
        assert_eq!(state_of(&world, path).await, (WorktreeState::Ready, None));
    }
    for running in &jobs[..2] {
        world.state.jobs.cancel(running).await;
        world.wait(running).await;
    }
}

#[tokio::test]
async fn a_switch_on_a_worktree_that_needs_setup_installs_dependencies() {
    let world = World::new().await;
    let path = manual_worktree(&world, "old", "old");
    world.succeeds(&detect(&world, &path).await).await;
    edit_entry(&world.state, path.to_str().unwrap(), |entry| {
        entry.state = WorktreeState::NeedsSetup;
    })
    .await
    .unwrap();
    world.steps.clear();
    let job = switch(&world, &path, WorktreeDbMode::Empty).await;
    world.succeeds(&job).await;
    assert!(world.steps.labels().contains(&COMPOSER.to_owned()));
    assert!(world.steps.labels().contains(&MIGRATE.to_owned()));
}

#[tokio::test]
async fn a_detected_worktree_is_served_but_not_built_or_owned() {
    let world = World::new().await;
    let path = manual_worktree(&world, "found", "found");
    world.succeeds(&detect(&world, &path).await).await;
    assert_eq!(world.steps.labels(), [COMPOSER, "npm ci"]);
    let entry = world.entry(&path).await.unwrap();
    assert!(!entry.created);
    assert_eq!(entry.state, WorktreeState::Ready);
}

#[tokio::test]
async fn processes_are_copied_with_an_own_vite_port_and_replace_the_build() {
    let world = World::new().await;
    let process = |name: &str, command: &str| {
        yerd_core::site_process::SiteProcess::new(
            name,
            command,
            None,
            yerd_core::site_process::ProcessKind::Daemon,
            yerd_core::site_process::ProcessMode::OnRequest,
            None,
            yerd_core::site_process::StopSignal::default(),
            None,
        )
        .unwrap()
    };
    let set = yerd_core::site_process::SiteProcessSet::new(
        None,
        None,
        vec![
            process("vite", "npm run dev"),
            process("queue", "php artisan queue:work"),
        ],
    )
    .unwrap();
    world
        .configure(|cfg| {
            let entry = yerd_config::SiteProcessesConfigEntry {
                set,
                project_trust: None,
            };
            cfg.site_processes.linked.insert("shop".to_owned(), entry);
        })
        .await;
    let first = world.add("a", None).await;
    world.add("b", None).await;
    assert!(!world.steps.labels().contains(&"npm run build".to_owned()));
    let added = world.entry(&first).await.unwrap().added;
    assert!(added.contains(&WorktreeAddition::Processes));
    let cfg = world.state.config.lock().await;
    let command = |site: &str| {
        let set = &cfg.site_processes.linked[site].set;
        set.get("vite").unwrap().command().to_owned()
    };
    assert!(command("shop-a").contains("--strictPort"));
    assert_ne!(command("shop-a"), command("shop-b"));
    let queue = cfg.site_processes.linked["shop-a"]
        .set
        .get("queue")
        .unwrap();
    assert_eq!(queue.mode(), yerd_core::site_process::ProcessMode::Manual);
}

#[tokio::test]
async fn an_unknown_worker_fails_the_build_step() {
    let world = World::new().await;
    let spec = WorktreeAddSpec {
        build: "worker:nope".parse().unwrap(),
        ..World::spec("a", None)
    };
    let (path, job) = world.start_add(spec).await;
    world.fails(&job).await;
    assert_eq!(state_of(&world, &path).await.1.as_deref(), Some("Building"));
}

/// A worktree whose setup, asked to start the manual process `queue`, failed
/// before it got there. The process creates the returned file.
async fn failed_before_its_worker(world: &World) -> (PathBuf, PathBuf) {
    let started = world.tmp.path().join("started");
    let queue = yerd_core::site_process::SiteProcess::new(
        "queue",
        &format!("/usr/bin/touch {}", started.display()),
        None,
        yerd_core::site_process::ProcessKind::Run,
        yerd_core::site_process::ProcessMode::Manual,
        None,
        yerd_core::site_process::StopSignal::default(),
        None,
    )
    .unwrap();
    let set = yerd_core::site_process::SiteProcessSet::new(None, None, vec![queue]).unwrap();
    world
        .configure(|cfg| {
            let entry = yerd_config::SiteProcessesConfigEntry {
                set,
                project_trust: None,
            };
            cfg.site_processes.linked.insert("shop".to_owned(), entry);
        })
        .await;
    fail_at(world, COMPOSER);
    let spec = WorktreeAddSpec {
        build: "worker:queue".parse().unwrap(),
        ..World::spec("a", None)
    };
    let (path, job) = world.start_add(spec).await;
    world.fails(&job).await;
    world.steps.script(|_| FakeStep::Succeed);
    (path, started)
}

#[tokio::test]
async fn a_database_change_never_starts_a_stored_worker() {
    for mode in [WorktreeDbMode::Share, WorktreeDbMode::Empty] {
        let world = World::new().await;
        let (path, started) = failed_before_its_worker(&world).await;
        let job = switch(&world, &path, mode).await;
        let log = world.succeeds(&job).await;
        assert!(
            log.iter()
                .any(|line| line.contains("yerd worktree setup --build worker:queue")),
            "{log:#?}"
        );
        assert_eq!(state_of(&world, &path).await, (WorktreeState::Ready, None));
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        assert!(!started.exists());
    }
}

#[tokio::test]
async fn a_plain_setup_starts_the_stored_worker() {
    let world = World::new().await;
    let (path, started) = failed_before_its_worker(&world).await;
    fail_at(&world, COMPOSER);
    let job = switch(&world, &path, WorktreeDbMode::Share).await;
    world.fails(&job).await;
    world.steps.script(|_| FakeStep::Succeed);
    world.succeeds(&setup_again(&world, &path).await).await;
    let limit = std::time::Duration::from_secs(10);
    let ran = async {
        while !started.exists() {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    };
    tokio::time::timeout(limit, ran).await.unwrap();
}

#[tokio::test]
async fn auto_follows_the_migrations() {
    let world = World::new().await;
    world.commit_on("same", &[("readme.txt", "x")]);
    world.commit_on("ahead", &[("database/migrations/2_new.php", "")]);
    git(&world.repo, &["checkout", "-q", "-b", "behind"]);
    git(
        &world.repo,
        &["rm", "-q", "database/migrations/1_users.php"],
    );
    git(&world.repo, &["commit", "-q", "-m", "drop"]);
    git(&world.repo, &["checkout", "-q", "main"]);
    for branch in ["same", "ahead", "behind"] {
        world.add(branch, Some(WorktreeDbMode::Auto)).await;
    }
    assert_eq!(
        world.databases.calls(),
        ["copy shop shop_ahead", "create shop_behind"]
    );
}
