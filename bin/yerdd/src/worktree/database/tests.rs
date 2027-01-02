use yerd_core::worktree::WorktreeState;
use yerd_ipc::WorktreeAddSpec;

use super::*;
use crate::worktree::fakes::{git, write, World};
use crate::worktree::provision::{add, set_database};

const SQLITE_ENV: &str = "APP_URL=http://shop.test\nDB_CONNECTION=sqlite\n";
const SQLITE_FILE: &str = "database/database.sqlite";
const MIGRATE: &str = "php artisan migrate --force --no-interaction";

async fn switch(world: &World, path: &Path, mode: WorktreeDbMode) -> String {
    World::job(set_database(path, mode, None, &world.state).await)
}

async fn switched(world: &World, path: &Path, mode: WorktreeDbMode) -> Vec<String> {
    let job = switch(world, path, mode).await;
    world.succeeds(&job).await
}

async fn refused(world: &World, path: &Path, mode: WorktreeDbMode) -> (ErrorCode, String) {
    match set_database(path, mode, None, &world.state).await {
        Response::Error { code, message } => (code, message),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn migrated(world: &World) -> bool {
    world.steps.labels().contains(&MIGRATE.to_owned())
}

fn is_isolated(path: &Path) -> bool {
    LocalFile::load(&path.join(LOCAL_PROJECT_FILE_NAME))
        .unwrap()
        .is_some_and(|file| file.db_isolated)
}

fn contents(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

/// A project whose main checkout uses a `SQLite` file, with `extra` lines in
/// its `.env`.
async fn sqlite_world(extra: &str) -> World {
    let world = World::new().await;
    write(&world.repo.join(".env"), &format!("{SQLITE_ENV}{extra}"));
    write(&world.repo.join(SQLITE_FILE), "main data");
    world
}

#[tokio::test]
async fn sqlite_is_copied_unless_the_worktree_has_a_file() {
    for mode in [
        None,
        Some(WorktreeDbMode::Auto),
        Some(WorktreeDbMode::Reuse),
        Some(WorktreeDbMode::CloneMain),
    ] {
        let world = sqlite_world("").await;
        write(&world.repo.join(format!("{SQLITE_FILE}-wal")), "log");
        let path = world.add("a", mode.clone()).await;
        let file = path.join(SQLITE_FILE);
        assert_eq!(contents(&file), "main data", "{mode:?}");
        assert_eq!(contents(&path.join(format!("{SQLITE_FILE}-wal"))), "log");
        assert!(is_isolated(&path));
        assert!(!migrated(&world));
        assert_eq!(World::env(&path, "DB_DATABASE"), None);

        write(&file, "mine");
        switched(&world, &path, WorktreeDbMode::CloneMain).await;
        assert_eq!(contents(&file), "mine");
    }
}

#[tokio::test]
async fn sqlite_is_cloned_from_another_branchs_worktree() {
    let world = sqlite_world("").await;
    let source = world.add("source", None).await;
    write(&source.join(SQLITE_FILE), "source data");
    let mode = WorktreeDbMode::CloneBranch("source".to_owned());
    let path = world.add("a", Some(mode)).await;
    assert_eq!(contents(&path.join(SQLITE_FILE)), "source data");

    let unknown = WorktreeDbMode::CloneBranch("nobody".to_owned());
    assert_eq!(refused(&world, &path, unknown).await.0, ErrorCode::NotFound);
}

#[tokio::test]
async fn fresh_sqlite_modes_start_over_and_migrate() {
    for mode in [WorktreeDbMode::Reset, WorktreeDbMode::Reseed] {
        let world = sqlite_world("").await;
        let path = world.add("a", None).await;
        let (code, message) = refused(&world, &path, WorktreeDbMode::Empty).await;
        assert_eq!(code, ErrorCode::DatabaseKept);
        assert!(message.contains("reset"), "{message}");
        assert_eq!(contents(&path.join(SQLITE_FILE)), "main data");

        switched(&world, &path, mode.clone()).await;
        assert_eq!(contents(&path.join(SQLITE_FILE)), "");
        assert!(migrated(&world));
        let seeded = world.steps.labels().iter().any(|l| l.contains("db:seed"));
        assert_eq!(seeded, mode == WorktreeDbMode::Reseed);
        assert_eq!(contents(&world.repo.join(SQLITE_FILE)), "main data");
    }
    let world = sqlite_world("").await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    assert_eq!(contents(&path.join(SQLITE_FILE)), "");
    assert!(migrated(&world));
}

#[tokio::test]
async fn sqlite_share_points_at_the_main_checkouts_file_and_back() {
    let world = sqlite_world("").await;
    let path = world.add("a", None).await;
    write(&path.join(SQLITE_FILE), "mine");
    switched(&world, &path, WorktreeDbMode::Share).await;
    let main = world.repo.join(SQLITE_FILE);
    assert_eq!(
        World::env(&path, "DB_DATABASE"),
        Some(main.display().to_string())
    );
    assert!(!is_isolated(&path));
    assert!(!migrated(&world));

    switched(&world, &path, WorktreeDbMode::Reset).await;
    assert_eq!(
        World::env(&path, "DB_DATABASE"),
        Some(path.join(SQLITE_FILE).display().to_string())
    );
    assert!(is_isolated(&path));
    assert_eq!(contents(&main), "main data");
}

#[tokio::test]
async fn an_absolute_sqlite_path_in_the_main_checkout_moves_to_the_worktree() {
    let world = World::new().await;
    let main = world.repo.join("storage/db.sqlite");
    write(&main, "main data");
    write(
        &world.repo.join(".env"),
        &format!("{SQLITE_ENV}DB_DATABASE={}\n", main.display()),
    );
    let path = world.add("a", None).await;
    let own = path.join("storage/db.sqlite");
    assert_eq!(contents(&own), "main data");
    assert_eq!(
        World::env(&path, "DB_DATABASE"),
        Some(own.display().to_string())
    );
}

#[tokio::test]
async fn a_sqlite_file_outside_stays_shared_and_refuses_fresh_modes() {
    let world = World::new().await;
    let outside = world.tmp.path().join("outside.sqlite");
    write(&outside, "outside data");
    write(
        &world.repo.join(".env"),
        &format!("{SQLITE_ENV}DB_DATABASE={}\n", outside.display()),
    );
    let path = world.add("a", None).await;
    assert!(!is_isolated(&path));
    let job = switch(&world, &path, WorktreeDbMode::Reset).await;
    let message = world.fails(&job).await;
    assert!(message.contains("outside the worktree"), "{message}");
    assert_eq!(contents(&outside), "outside data");
    assert!(!migrated(&world));
    let entry = world.entry(&path).await.unwrap();
    assert_eq!(entry.state, WorktreeState::Ready);
}

#[tokio::test]
async fn a_sqlite_folder_that_links_outside_is_never_emptied() {
    let world = sqlite_world("").await;
    let path = world.add("a", None).await;
    std::fs::remove_dir_all(path.join("database")).unwrap();
    std::os::unix::fs::symlink(world.repo.join("database"), path.join("database")).unwrap();
    let job = switch(&world, &path, WorktreeDbMode::Reset).await;
    world.fails(&job).await;
    assert_eq!(contents(&world.repo.join(SQLITE_FILE)), "main data");
    assert!(!migrated(&world));
}

#[tokio::test]
async fn switching_rewrites_the_env_and_the_flag() {
    let world = World::new().await;
    let path = world.add("a", None).await;
    let env = path.join(".env");
    write(&env, &format!("{}SECRET=mine\n", contents(&env)));
    switched(&world, &path, WorktreeDbMode::Empty).await;
    assert_eq!(World::env(&path, "DB_DATABASE").as_deref(), Some("shop_a"));
    assert_eq!(World::env(&path, "SECRET").as_deref(), Some("mine"));
    assert!(is_isolated(&path));
    assert!(migrated(&world));

    switched(&world, &path, WorktreeDbMode::Share).await;
    assert_eq!(World::env(&path, "DB_DATABASE").as_deref(), Some("shop"));
    assert!(!is_isolated(&path));
    assert_eq!(world.entry(&path).await.unwrap().database, None);
    assert!(world.databases.has("mysql", "shop_a"));

    world.steps.clear();
    switched(&world, &path, WorktreeDbMode::Reuse).await;
    assert_eq!(World::env(&path, "DB_DATABASE").as_deref(), Some("shop_a"));
    assert!(!migrated(&world));
    assert_eq!(world.databases.calls(), ["create shop_a"]);
}

#[tokio::test]
async fn a_kept_database_is_never_replaced_by_empty_or_a_clone() {
    let world = World::new().await;
    world.add("other", None).await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    let calls = world.databases.calls();
    for shared in [false, true] {
        if shared {
            switched(&world, &path, WorktreeDbMode::Share).await;
        }
        for mode in [
            WorktreeDbMode::Empty,
            WorktreeDbMode::CloneMain,
            WorktreeDbMode::CloneBranch("other".to_owned()),
        ] {
            let (code, message) = refused(&world, &path, mode).await;
            assert_eq!(code, ErrorCode::DatabaseKept);
            assert!(message.contains("shop_a"), "{message}");
        }
    }
    assert_eq!(world.databases.calls(), calls);
    switched(&world, &path, WorktreeDbMode::Reset).await;
    assert_eq!(
        world.databases.calls()[1..],
        ["drop shop_a", "create shop_a"]
    );
}

#[tokio::test]
async fn a_kept_database_is_offered_to_an_add_on_the_same_branch() {
    let world = World::new().await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    crate::worktree::remove::remove(&path, false, false, &world.state).await;
    let refused = add(World::spec("a", Some(WorktreeDbMode::Empty)), &world.state);
    assert!(matches!(
        refused.await,
        Response::Error {
            code: ErrorCode::DatabaseKept,
            ..
        }
    ));
    assert!(world.listed().is_empty());
    let path = world.add("a", Some(WorktreeDbMode::Reuse)).await;
    assert_eq!(World::env(&path, "DB_DATABASE").as_deref(), Some("shop_a"));
    let other = World::spec("b", Some(WorktreeDbMode::Reuse));
    assert!(matches!(
        add(other, &world.state).await,
        Response::Error {
            code: ErrorCode::NotFound,
            ..
        }
    ));
}

#[tokio::test]
async fn reuse_and_reset_are_refused_while_another_worktree_uses_it() {
    let world = World::new().await;
    let first = world.add("a", Some(WorktreeDbMode::Empty)).await;
    git(&first, &["checkout", "-q", "--detach"]);
    let second = world.tmp.path().join("second");
    let spec = WorktreeAddSpec {
        branch: None,
        git_args: vec![
            "-B".to_owned(),
            "a".to_owned(),
            second.display().to_string(),
        ],
        ..World::spec("a", None)
    };
    let (second, job) = world.start_add(spec).await;
    world.succeeds(&job).await;
    let calls = world.databases.calls();
    for mode in [
        WorktreeDbMode::Reuse,
        WorktreeDbMode::Reset,
        WorktreeDbMode::Reseed,
    ] {
        let (_, message) = refused(&world, &second, mode).await;
        assert!(message.contains("another worktree uses"), "{message}");
    }
    assert_eq!(world.databases.calls(), calls);
    assert_eq!(World::env(&second, "DB_DATABASE").as_deref(), Some("shop"));
}

#[tokio::test]
async fn an_unfinished_record_is_not_offered_and_a_foreign_name_is_not_taken() {
    let world = World::new().await;
    world.databases.insert("mysql", "shop_a");
    let path = world.add("a", None).await;
    let owner = DatabaseOwner {
        repo: world.repo.to_string_lossy().into_owned(),
        branch: "a".to_owned(),
    };
    db_clone::record(&world.state, "mysql", "shop_a", &owner, false)
        .await
        .unwrap();
    let (code, _) = refused(&world, &path, WorktreeDbMode::Reuse).await;
    assert_eq!(code, ErrorCode::NotFound);
    switched(&world, &path, WorktreeDbMode::Empty).await;
    assert_eq!(world.databases.calls(), ["create shop_a_2"]);
    assert_eq!(
        World::env(&path, "DB_DATABASE").as_deref(),
        Some("shop_a_2")
    );
}

#[tokio::test]
async fn isolation_needs_a_service_on_the_envs_port() {
    let world = World::new().await;
    write(
        &world.repo.join(".env"),
        "DB_CONNECTION=mysql\nDB_HOST=127.0.0.1\nDB_PORT=3999\nDB_DATABASE=shop\n",
    );
    let (path, job) = world
        .start_add(World::spec("a", Some(WorktreeDbMode::Empty)))
        .await;
    let message = world.fails(&job).await;
    assert!(message.contains("3999"), "{message}");
    let entry = world.entry(&path).await.unwrap();
    assert_eq!(entry.failure.as_deref(), Some("Preparing database"));
    assert!(world.databases.calls().is_empty());
}

#[tokio::test]
async fn a_failed_switch_leaves_a_ready_worktree_ready() {
    let world = World::new().await;
    let path = world.add("a", None).await;
    world.databases.fail(Some("no space"));
    let job = switch(&world, &path, WorktreeDbMode::CloneMain).await;
    assert_eq!(world.fails(&job).await, "no space");
    let entry = world.entry(&path).await.unwrap();
    assert_eq!(entry.state, WorktreeState::Ready);
    assert_eq!(entry.failure, None);
    assert_eq!(World::env(&path, "DB_DATABASE").as_deref(), Some("shop"));
}

#[tokio::test]
async fn export_keeps_the_flag_and_the_committed_name_and_domains() {
    let world = World::new().await;
    world.commit_on(
        "a",
        &[(".yerd.toml", "name = \"shop\"\ndomains = [\"www.shop\"]\n")],
    );
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    let exported = crate::project_file::export("shop-a", Some(&path), &world.state).await;
    assert!(!matches!(exported, Response::Error { .. }), "{exported:?}");
    assert!(is_isolated(&path));
    let file = yerd_config::ProjectFile::load(&path.join(".yerd.toml"))
        .unwrap()
        .unwrap();
    assert_eq!(file.name.as_deref(), Some("shop"));
    let text = contents(&path.join(".yerd.toml"));
    assert!(text.contains("www.shop"), "{text}");
    assert!(
        !text.contains("shop-a") && !text.contains("a.shop"),
        "{text}"
    );
}

#[tokio::test]
async fn a_reset_after_a_change_of_engine_data_never_drops() {
    let world = World::new().await;
    let postgres = world.use_postgres().await;
    let path = world.add("a", Some(WorktreeDbMode::Empty)).await;
    assert!(world.databases.has("postgres", "shop_a"));

    let changed = postgres.change_to(&world.state, "17.2", "true").await;
    assert!(matches!(changed, Response::Ok), "{changed:?}");
    switched(&world, &path, WorktreeDbMode::Reset).await;

    let calls = world.databases.calls();
    assert!(
        !calls.iter().any(|call| call.starts_with("drop")),
        "{calls:?}"
    );
    assert!(world.databases.has("postgres", "shop_a"));
    let entry = world.entry(&path).await.unwrap();
    assert_ne!(entry.database.unwrap().name, "shop_a");
    crate::services::stop_service("postgres", &world.state).await;
}
