use yerd_config::Config;
use yerd_ipc::{JobState, WorktreeDbMode};

use super::*;
use crate::worktree::fakes::{git, kill_adds, write, FakeStep, World};
use crate::worktree::provision::{set_database, start_detected};

fn refusal(response: Response) -> (ErrorCode, String) {
    match response {
        Response::Error { code, message } => (code, message),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn removed(response: Response) -> (WorktreeDatabaseOutcome, Vec<String>) {
    match response {
        Response::WorktreeRemoved { database, warnings } => (database, warnings),
        other => panic!("expected a removal, got {other:?}"),
    }
}

fn shop_a() -> WorktreeDatabaseName {
    WorktreeDatabaseName {
        service: "mysql".to_owned(),
        name: "shop_a".to_owned(),
    }
}

async fn config(world: &World) -> Config {
    world.state.config.lock().await.clone()
}

#[tokio::test]
async fn removes_the_worktree_and_its_site_but_keeps_the_branch_and_database() {
    let world = World::new().await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    let (database, warnings) = removed(remove(&path, false, false, &world.state).await);
    assert_eq!(
        database,
        WorktreeDatabaseOutcome::Kept { database: shop_a() }
    );
    assert!(warnings.is_empty(), "{warnings:?}");
    assert!(world.databases.has("mysql", "shop_a"));
    assert!(!path.exists());
    assert!(world.listed().is_empty());
    assert!(world.entry(&path).await.is_none());
    let router = world.state.router.read().await;
    assert!(router.get("shop-a").is_none());
    assert!(router.get("shop").is_some());
    drop(router);
    assert!(git(&world.repo, &["branch"]).contains(" a\n"));
}

#[tokio::test]
async fn drops_its_own_database_when_asked() {
    let world = World::new().await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    let (database, _) = removed(remove(&path, false, true, &world.state).await);
    assert_eq!(
        database,
        WorktreeDatabaseOutcome::Dropped { database: shop_a() }
    );
    assert!(!world.databases.has("mysql", "shop_a"));
    assert!(world.databases.has("mysql", "shop"));
    assert!(config(&world).await.worktree_databases.is_empty());
}

#[tokio::test]
async fn a_shared_database_is_never_dropped() {
    let world = World::new().await;
    let path = world.add("a", None).await;
    let (database, _) = removed(remove(&path, false, true, &world.state).await);
    assert_eq!(database, WorktreeDatabaseOutcome::None);
    assert!(world.databases.calls().is_empty());
}

#[tokio::test]
async fn a_dirty_or_locked_worktree_is_refused_untouched() {
    let world = World::new().await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    let before = config(&world).await;
    write(&path.join("work.txt"), "precious");
    let (code, message) = refusal(remove(&path, false, true, &world.state).await);
    assert_eq!(code, ErrorCode::WorktreeDirty);
    assert!(message.contains('1'), "{message}");
    let shown = path.to_str().unwrap();
    git(
        &world.repo,
        &["worktree", "lock", "--reason", "usb disk", shown],
    );
    for force in [false, true] {
        let (_, message) = refusal(remove(&path, force, true, &world.state).await);
        assert!(message.contains("usb disk"), "{message}");
    }
    assert_eq!(config(&world).await, before);
    assert!(path.join("work.txt").is_file());
    assert!(world.databases.has("mysql", "shop_a"));

    git(&world.repo, &["worktree", "unlock", shown]);
    removed(remove(&path, true, false, &world.state).await);
    assert!(!path.exists());
}

#[tokio::test]
async fn force_does_not_bypass_ownership() {
    let world = World::new().await;
    let path = world.repo.with_file_name("my tree");
    let shown = path.to_str().unwrap();
    git(&world.repo, &["worktree", "add", "-q", "-b", "mine", shown]);
    let listed = world.state.worktrees.git.list(&world.repo, &world.state);
    let listed = listed.await.unwrap();
    let job = start_detected(&world.repo, &listed[1], &world.state).await;
    world.succeeds(&job.unwrap().unwrap()).await;
    let before = config(&world).await;
    for force in [false, true] {
        let (_, message) = refusal(remove(&path, force, true, &world.state).await);
        let command = format!("git worktree remove '{shown}'");
        assert!(message.contains(&command), "{message}");
    }
    assert_eq!(config(&world).await, before);
    assert!(path.join("artisan").is_file());
}

#[tokio::test]
async fn a_path_added_again_outside_yerd_is_refused_with_its_database() {
    let world = World::new().await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    let shown = path.to_str().unwrap();
    git(&world.repo, &["worktree", "remove", "--force", shown]);
    git(&world.repo, &["worktree", "add", "-q", shown, "a"]);
    let before = config(&world).await;
    for force in [false, true] {
        let (_, message) = refusal(remove(&path, force, true, &world.state).await);
        assert!(message.contains("git worktree remove"), "{message}");
    }
    assert_eq!(config(&world).await, before);
    assert!(path.join("artisan").is_file());
    assert!(world.databases.has("mysql", "shop_a"));
}

#[tokio::test]
async fn the_main_checkout_is_not_a_worktree() {
    let world = World::new().await;
    let (code, _) = refusal(remove(&world.repo, true, true, &world.state).await);
    assert_eq!(code, ErrorCode::NotFound);
    assert!(world.repo.join("artisan").is_file());
}

#[tokio::test]
async fn a_database_recreated_by_the_user_is_kept() {
    let world = World::new().await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    let databases = &world.state.worktrees.databases;
    databases
        .drop_database("mysql", "shop_a", &world.state)
        .await
        .unwrap();
    world.databases.insert("mysql", "shop_a");
    let (database, warnings) = removed(remove(&path, false, true, &world.state).await);
    assert_eq!(
        database,
        WorktreeDatabaseOutcome::Kept { database: shop_a() }
    );
    assert!(warnings[0].contains("shop_a"), "{warnings:?}");
    assert!(world.databases.has("mysql", "shop_a"));
}

#[tokio::test]
async fn a_database_another_worktree_uses_is_kept() {
    let world = World::new().await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    let other = world.add("b", None).await;
    let key = other.to_string_lossy().into_owned();
    world
        .configure(|cfg| {
            let used = cfg.worktrees[path.to_str().unwrap()].database.clone();
            cfg.worktrees.get_mut(&key).unwrap().database = used;
        })
        .await;
    let (database, warnings) = removed(remove(&path, false, true, &world.state).await);
    assert!(matches!(database, WorktreeDatabaseOutcome::Kept { .. }));
    assert_eq!(warnings.len(), 1);
    assert!(world.databases.has("mysql", "shop_a"));
}

#[tokio::test]
async fn a_failed_drop_is_a_warning() {
    let world = World::new().await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    world.databases.fail(Some("gone away"));
    let (database, warnings) = removed(remove(&path, false, true, &world.state).await);
    assert!(matches!(database, WorktreeDatabaseOutcome::Kept { .. }));
    assert!(warnings[0].contains("gone away"), "{warnings:?}");
    assert!(world.entry(&path).await.is_none());
}

#[tokio::test]
async fn a_missing_worktree_is_removed_without_a_check() {
    let world = World::new().await;
    let path = world.add("a", None).await;
    std::fs::remove_dir_all(&path).unwrap();
    let (_, warnings) = removed(remove(&path, false, false, &world.state).await);
    assert!(warnings[0].contains("uncommitted"), "{warnings:?}");
    assert!(world.listed().is_empty());
    assert!(world.entry(&path).await.is_none());
}

#[tokio::test]
async fn adding_the_branch_again_inherits_nothing() {
    let world = World::new().await;
    let path = world.add("a", None).await;
    let key = path.to_string_lossy().into_owned();
    world
        .configure(|cfg| {
            cfg.node.sites.insert(key.clone(), "20".to_owned());
            let site = cfg.linked.iter_mut().find(|site| site.name() == "shop-a");
            site.unwrap().set_php(yerd_core::PhpVersion::new(8, 3));
        })
        .await;
    removed(remove(&path, false, false, &world.state).await);
    assert!(!config(&world).await.node.sites.contains_key(&key));
    assert_eq!(world.add("a", None).await, path);
    let cfg = config(&world).await;
    assert!(!cfg.node.sites.contains_key(&key));
    let site = cfg.linked.iter().find(|site| site.name() == "shop-a");
    assert_eq!(site.unwrap().php(), yerd_core::PhpVersion::new(8, 2));
}

#[tokio::test]
async fn a_file_a_cancelled_job_wrote_last_is_found_by_the_second_check() {
    let world = World::new().await;
    let left = world.repo.join("shop-a/late.txt");
    let written = left.clone();
    world.steps.script(move |step| {
        if step.label.contains("composer") {
            FakeStep::UntilCancelled(Some(written.clone()))
        } else {
            FakeStep::Succeed
        }
    });
    let (path, job) = world.start_add(World::spec("a", None)).await;
    world.reaches("composer").await;
    let (code, _) = refusal(remove(&path, false, true, &world.state).await);
    assert_eq!(code, ErrorCode::WorktreeDirty);
    assert!(left.is_file());
    assert_eq!(world.wait(&job).await.0, JobState::Cancelled);
    let entry = world.entry(&path).await.unwrap();
    assert_eq!(entry.failure.as_deref(), Some("interrupted"));
}

#[tokio::test]
async fn removal_waits_for_a_cancelled_database_switch() {
    let world = World::new().await;
    let path = world.add("a", None).await;
    world.steps.clear();
    world.steps.script(|step| {
        if step.label.contains("artisan migrate") {
            FakeStep::UntilCancelled(None)
        } else {
            FakeStep::Succeed
        }
    });
    let job = World::job(set_database(&path, WorktreeDbMode::Empty, None, &world.state).await);
    world.reaches("artisan migrate").await;
    let (database, _) = removed(remove(&path, false, true, &world.state).await);
    assert_eq!(
        database,
        WorktreeDatabaseOutcome::Dropped { database: shop_a() }
    );
    assert!(world.entry(&path).await.is_none());
    assert_eq!(world.wait(&job).await.0, JobState::Cancelled);
}

#[tokio::test]
async fn the_site_stays_when_git_refuses() {
    let world = World::new().await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    let before = config(&world).await;
    let mode = |path: &Path, bits| {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(bits)).unwrap();
    };
    mode(&path.join("public"), 0o555);
    let (code, _) = refusal(remove(&path, false, true, &world.state).await);
    mode(&path.join("public"), 0o755);
    assert_eq!(code, ErrorCode::Internal);
    assert_eq!(config(&world).await, before);
    assert!(world.databases.has("mysql", "shop_a"));
    assert!(world.state.router.read().await.get("shop-a").is_some());
}

#[tokio::test]
async fn removing_during_the_add_waits_for_its_rollback() {
    let world = World::new().await;
    let started = world.tmp.path().join("started");
    let block = format!("touch '{}'; sleep 60", started.display());
    kill_adds(&world.repo, &block);
    let (path, job) = world.start_add(World::spec("a", None)).await;
    world.until(&job, || started.exists()).await;
    let (database, _) = removed(remove(&path, false, false, &world.state).await);
    assert_eq!(database, WorktreeDatabaseOutcome::None);
    assert!(world.listed().is_empty());
    assert!(!path.exists());
    assert!(world.entry(&path).await.is_none());
    assert_eq!(world.wait(&job).await.0, JobState::Cancelled);
}

#[tokio::test]
async fn removal_after_a_change_of_engine_data_keeps_the_same_name() {
    let world = World::new().await;
    let postgres = world.use_postgres().await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;

    let changed = postgres.change_to(&world.state, "17.2", "true").await;
    assert!(matches!(changed, Response::Ok), "{changed:?}");
    let (database, warnings) = removed(remove(&path, false, true, &world.state).await);

    assert!(matches!(database, WorktreeDatabaseOutcome::Kept { .. }));
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(world.databases.has("postgres", "shop_a"));
    crate::services::stop_service("postgres", &world.state).await;
}
