//! Tool update polling and the daemon's tool update cache.
//!
//! The cache (`DaemonState::tool_updates`) maps a tool id to the newest version
//! published at the last poll. [`poll_and_refresh`] fills it on the same
//! 12-hour tick as the PHP and Node checks, and `ListTools` / `TunnelStatus`
//! compare it to what is installed without touching the network. Node is not
//! cached here: its updates come from `node_updates`. `cloudflared` is a tool
//! like any other, so `TunnelStatus` reads its entry under its tool id.
//! rustup has no marker, so it is polled whenever one is found on this
//! machine, and its entry is the latest stable Rust, compared with the default
//! `rustc`.
//!
//! The daemon also keeps the set of installed tools with a pending update
//! (`DaemonState::tool_update_ids`) so `Status` can report the count without
//! listing tools. [`publish`] overwrites it on every full listing, the 12-hour
//! tick refreshes it through the narrow [`recount`], and install or uninstall
//! success [`forget`]s one id. `DaemonState::tools_checked_at` records when a
//! poll last reached upstream (or had nothing to poll), so an offline tick
//! never moves "last checked".
//!
//! Notify-only: nothing is installed or updated by the poll.

use std::collections::BTreeSet;
use std::sync::atomic::Ordering;

use yerd_php::Downloader;

use crate::state::DaemonState;
use crate::tools::Tool;

/// Fetch the latest version of every installed managed tool and refresh the
/// cache. Uninstalled tools (including a `PATH`-only `cloudflared`) are never
/// fetched. A failed lookup keeps that tool's previous entry.
pub async fn poll_and_refresh(state: &DaemonState, dl: &dyn Downloader) {
    let rustup_present = crate::tools::rustup::present(&state.dirs).await;
    poll_with(state, dl, rustup_present).await;
}

/// Injectable core of [`poll_and_refresh`]: rustup is polled only when
/// `rustup_present`, every other tool when its marker exists.
async fn poll_with(state: &DaemonState, dl: &dyn Downloader, rustup_present: bool) {
    let mut attempted = 0_usize;
    let mut reached = 0_usize;
    for tool in Tool::ALL {
        let polled = match tool {
            Tool::Node => false,
            Tool::Rustup => rustup_present,
            _ => crate::tools::installed_version(&state.dirs, tool, None).is_some(),
        };
        if !polled {
            continue;
        }
        attempted += 1;
        match crate::tools::latest(tool, &state.dirs, dl).await {
            Ok(Some(latest)) => {
                reached += 1;
                store(state, tool.id(), latest).await;
            }
            Ok(None) => reached += 1,
            Err(e) => {
                tracing::debug!(tool = tool.id(), error = %e, "tool update poll failed, keeping cached entry");
            }
        }
    }
    if attempted == 0 || reached > 0 {
        state
            .tools_checked_at
            .store(crate::self_update::now_epoch(), Ordering::Relaxed);
    }
}

/// Poll upstream like [`poll_and_refresh`], then refresh the pending-update
/// set with the narrow [`recount`]. The 12-hour tick runs this.
pub async fn poll_and_recount(state: &DaemonState, dl: &dyn Downloader) {
    poll_and_refresh(state, dl).await;
    recount(state).await;
}

/// Refresh the pending-update set without a full listing: managed tools plus a
/// probed rustup (in `~/.cargo/bin`, else on the user `PATH`), with no
/// external-tool tagging. The user `PATH` lookup is normally a cache hit,
/// since [`crate::tools::rustup::present`] resolved it earlier in the tick.
pub async fn recount(state: &DaemonState) {
    let generation = generation(state);
    let data_bin = crate::tools::bin_dir(&state.dirs);
    let home = crate::tools::rustup::user_home();
    let in_home = crate::tools::rustup::locate(home.as_deref(), None, &data_bin, &state.dirs.data);
    let rustup = if let Some(found) = in_home {
        Some(found)
    } else {
        let dirs = crate::tools::external::resolve_user_path().await;
        crate::tools::rustup::locate(None, dirs.as_deref(), &data_bin, &state.dirs.data)
    };
    match rustup {
        Some(path) => {
            let versions = crate::tools::rustup::probe(&path, home.as_deref()).await;
            recount_with(state, generation, Some(&versions)).await;
        }
        None => {
            recount_with(state, generation, None).await;
        }
    }
}

/// Injectable core of [`recount`]: list managed tools, apply a probed rustup
/// when given, fill `update_available` from the cache, publish the set unless
/// a tool changed since `generation`, and return the listing.
async fn recount_with(
    state: &DaemonState,
    generation: u64,
    rustup: Option<&crate::tools::rustup::RustupVersions>,
) -> Vec<yerd_ipc::ToolStatus> {
    let mut tools = crate::tools::list_status(&state.dirs, None);
    if rustup.is_some() {
        crate::tools::rustup::apply_detection(&mut tools, rustup);
    }
    fill_update_available(state, &mut tools).await;
    drop_pinned_rustup_update(&mut tools, rustup);
    publish_if_current(state, &tools, generation).await;
    tools
}

/// Clear rustup's `update_available` when its default toolchain is pinned off
/// stable: `rustup update stable` never moves such a default, so the update
/// could never be cleared. An unknown default leaves the flag alone.
pub(crate) fn drop_pinned_rustup_update(
    tools: &mut [yerd_ipc::ToolStatus],
    rustup: Option<&crate::tools::rustup::RustupVersions>,
) {
    if !rustup.is_some_and(crate::tools::rustup::RustupVersions::pins_non_stable) {
        return;
    }
    for t in tools.iter_mut().filter(|t| t.id == Tool::Rustup.id()) {
        t.update_available = None;
    }
}

/// Ids of installed tools with a known update, Node excluded (it has its own
/// count).
pub(crate) fn pending_ids(tools: &[yerd_ipc::ToolStatus]) -> BTreeSet<String> {
    tools
        .iter()
        .filter(|t| t.installed && t.update_available.is_some() && t.id != Tool::Node.id())
        .map(|t| t.id.clone())
        .collect()
}

/// The current tool-mutation generation. Read it before taking a tool
/// snapshot and hand it to [`publish_if_current`].
pub fn generation(state: &DaemonState) -> u64 {
    state.tool_generation.load(Ordering::SeqCst)
}

/// Overwrite the pending-update set from a listing whose snapshot was taken
/// at `generation`. Skipped (returning `false`) when a tool was installed or
/// uninstalled since, so a stale snapshot can't restore a forgotten id.
pub async fn publish_if_current(
    state: &DaemonState,
    tools: &[yerd_ipc::ToolStatus],
    generation: u64,
) -> bool {
    let mut ids = state.tool_update_ids.write().await;
    if state.tool_generation.load(Ordering::SeqCst) != generation {
        return false;
    }
    *ids = pending_ids(tools);
    true
}

/// Drop one tool from the pending-update set after it was installed or
/// uninstalled, and bump the generation so in-flight listings don't publish.
pub async fn forget(state: &DaemonState, id: &str) {
    let mut ids = state.tool_update_ids.write().await;
    state.tool_generation.fetch_add(1, Ordering::SeqCst);
    ids.remove(id);
}

async fn store(state: &DaemonState, key: &str, latest: String) {
    state
        .tool_updates
        .write()
        .await
        .insert(key.to_owned(), latest);
}

/// The cached latest version for `key`, if any (no network).
pub async fn cached(state: &DaemonState, key: &str) -> Option<String> {
    state.tool_updates.read().await.get(key).cloned()
}

/// Fill `update_available` on each managed, installed tool from the cache (no
/// network). Node is compared against the `node_updates` cache using the
/// default release's version.
pub async fn fill_update_available(state: &DaemonState, tools: &mut [yerd_ipc::ToolStatus]) {
    let cache = state.tool_updates.read().await.clone();
    for status in tools.iter_mut() {
        let Some(tool) = Tool::parse(&status.id) else {
            continue;
        };
        if !status.installed {
            continue;
        }
        status.update_available = if tool == Tool::Node {
            node_update(state, status.version.as_deref()).await
        } else {
            let installed = crate::tools::comparable_version(&state.dirs, tool, status);
            installed
                .zip(cache.get(tool.id()))
                .and_then(|(installed, latest)| crate::tools::newer_version(&installed, latest))
        };
    }
}

async fn node_update(state: &DaemonState, version: Option<&str>) -> Option<String> {
    let bare = version?.trim_start_matches('v');
    let updates = crate::node_updates::cached_updates(state, &[bare]).await;
    updates
        .get(bare)
        .map(|latest| format!("v{}", latest.trim_start_matches('v')))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::test_support::{state_in, UrlDl};

    const COMPOSER_VERSIONS: &str = r#"{"stable":[{"path":"/download/2.8.12/composer.phar","version":"2.8.12","min-php":70205}]}"#;
    const CLOUDFLARED_RELEASE: &str = r#"{"tag_name":"2025.11.1","assets":[]}"#;

    fn mark_installed(state: &DaemonState, tool: Tool, version: &str) {
        crate::test_support::fake_php(&state.dirs, "8.4");
        let dir = state.dirs.data.join("tools").join(tool.id());
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(".version"), version).unwrap();
    }

    fn online() -> UrlDl {
        UrlDl::default()
            .with("https://getcomposer.org/versions", COMPOSER_VERSIONS)
            .with(
                "https://repo.packagist.org/p2/laravel/installer.json",
                r#"{"packages":{"laravel/installer":[{"version":"v5.33.0"}]}}"#,
            )
            .with(
                "https://api.github.com/repos/cloudflare/cloudflared/releases/latest",
                CLOUDFLARED_RELEASE,
            )
            .with(
                "https://ngrok.com/download/archive/ngrok/ngrok-v3/stable/ngrok_archive",
                crate::tools::ngrok::ARCHIVE_FIXTURE,
            )
            .with(
                "https://api.github.com/repos/openziti/zrok/releases?per_page=30",
                crate::tools::zrok::RELEASES_FIXTURE,
            )
    }

    async fn listed(state: &DaemonState) -> Vec<yerd_ipc::ToolStatus> {
        let mut tools = crate::tools::list_status(&state.dirs, None);
        fill_update_available(state, &mut tools).await;
        tools
    }

    fn by_id<'a>(tools: &'a [yerd_ipc::ToolStatus], id: &str) -> &'a yerd_ipc::ToolStatus {
        tools.iter().find(|t| t.id == id).unwrap()
    }

    #[tokio::test]
    async fn poll_reports_older_managed_installs_only() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::Composer, "2.8.1");
        poll_with(&state, &online(), false).await;

        assert_eq!(cached(&state, "composer").await.as_deref(), Some("2.8.12"));
        assert_eq!(cached(&state, "laravel").await, None);
        assert_eq!(cached(&state, "ngrok").await, None);
        assert_eq!(cached(&state, "zrok").await, None);
        let tools = listed(&state).await;
        assert_eq!(
            by_id(&tools, "composer").update_available.as_deref(),
            Some("2.8.12")
        );
        assert_eq!(by_id(&tools, "laravel").update_available, None);
        assert_eq!(by_id(&tools, "bun").update_available, None);

        mark_installed(&state, Tool::Composer, "2.8.12");
        let tools = listed(&state).await;
        assert_eq!(by_id(&tools, "composer").update_available, None);
    }

    #[tokio::test]
    async fn laravel_compares_installed_php_not_the_marker() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::Laravel, "installed");
        poll_with(&state, &online(), false).await;
        assert_eq!(
            by_id(&listed(&state).await, "laravel").update_available,
            None
        );

        let composer = state
            .dirs
            .data
            .join("tools")
            .join("laravel")
            .join("vendor")
            .join("composer");
        std::fs::create_dir_all(&composer).unwrap();
        std::fs::write(
            composer.join("installed.php"),
            "<?php return array(\n    'root' => array(\n        'pretty_version' => 'v5.32.0',\n    ),\n    'versions' => array(),\n);\n",
        )
        .unwrap();
        assert_eq!(
            by_id(&listed(&state).await, "laravel")
                .update_available
                .as_deref(),
            Some("v5.33.0")
        );
    }

    #[tokio::test]
    async fn failed_poll_keeps_the_previous_cache() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::Composer, "2.8.1");
        poll_with(&state, &online(), false).await;
        poll_with(&state, &UrlDl::default(), false).await;
        assert_eq!(cached(&state, "composer").await.as_deref(), Some("2.8.12"));
        assert_eq!(
            by_id(&listed(&state).await, "composer")
                .update_available
                .as_deref(),
            Some("2.8.12")
        );
    }

    #[tokio::test]
    async fn managed_cloudflared_reports_a_newer_release() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        crate::tools::cloudflared::install_binary_for_test(&state.dirs, "2024.6.1", b"bin");
        poll_with(&state, &online(), false).await;
        assert_eq!(
            cached(&state, "cloudflared").await.as_deref(),
            Some("2025.11.1")
        );
        assert_eq!(
            by_id(&listed(&state).await, "cloudflared")
                .update_available
                .as_deref(),
            Some("2025.11.1")
        );
        let status = crate::tunnel::cloudflared_status(&state).await;
        assert_eq!(status.update_available.as_deref(), Some("2025.11.1"));
    }

    #[tokio::test]
    async fn managed_ngrok_and_zrok_report_newer_releases() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::Ngrok, "3.39.12");
        mark_installed(&state, Tool::Zrok, "v2.0.10");
        poll_with(&state, &online(), false).await;
        let tools = listed(&state).await;
        for (id, want) in [("ngrok", "3.39.13"), ("zrok", "v2.0.11")] {
            assert_eq!(cached(&state, id).await.as_deref(), Some(want), "{id}");
            assert_eq!(
                by_id(&tools, id).update_available.as_deref(),
                Some(want),
                "{id}"
            );
        }
    }

    #[tokio::test]
    async fn managed_go_reports_a_newer_release() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::Go, "1.27.3");
        let dl = online().with(
            crate::tools::go::FEED_URL,
            &crate::tools::go::fixtures::feed(&"0".repeat(64)),
        );
        poll_and_refresh(&state, &dl).await;
        assert_eq!(cached(&state, "go").await.as_deref(), Some("1.27.4"));
        assert_eq!(
            by_id(&listed(&state).await, "go")
                .update_available
                .as_deref(),
            Some("1.27.4")
        );

        mark_installed(&state, Tool::Go, "1.27.4");
        assert_eq!(by_id(&listed(&state).await, "go").update_available, None);
    }

    #[tokio::test]
    async fn managed_laravel_cli_reports_a_newer_release() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::LaravelCli, "0.4.2");
        let dl = online().with(
            crate::tools::laravel_cli::fixtures::LATEST_URL,
            &crate::tools::laravel_cli::fixtures::release("v0.5.0", None),
        );
        poll_and_refresh(&state, &dl).await;
        assert_eq!(
            cached(&state, "laravel-cli").await.as_deref(),
            Some("0.5.0")
        );
        assert_eq!(
            by_id(&listed(&state).await, "laravel-cli")
                .update_available
                .as_deref(),
            Some("0.5.0")
        );

        mark_installed(&state, Tool::LaravelCli, "0.5.0");
        assert_eq!(
            by_id(&listed(&state).await, "laravel-cli").update_available,
            None
        );
    }

    #[tokio::test]
    async fn managed_adminer_reports_a_newer_release() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::Adminer, "v6.3.1");
        let dl = online().with(
            crate::tools::adminer::LATEST_API,
            crate::tools::adminer::RELEASE_FIXTURE,
        );
        poll_and_refresh(&state, &dl).await;
        assert_eq!(cached(&state, "adminer").await.as_deref(), Some("v6.3.2"));
        assert_eq!(
            by_id(&listed(&state).await, "adminer")
                .update_available
                .as_deref(),
            Some("v6.3.2")
        );

        mark_installed(&state, Tool::Adminer, "v6.3.2");
        assert_eq!(
            by_id(&listed(&state).await, "adminer").update_available,
            None
        );
    }

    #[tokio::test]
    async fn no_managed_cloudflared_is_never_fetched() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        poll_with(&state, &online(), false).await;
        assert_eq!(cached(&state, "cloudflared").await, None);
        let status = crate::tunnel::cloudflared_status(&state).await;
        assert_eq!(status.update_available, None);
    }

    fn rustup_status(rustc: Option<&str>) -> yerd_ipc::ToolStatus {
        yerd_ipc::ToolStatus {
            id: "rustup".to_owned(),
            display_name: "rustup".to_owned(),
            installed: true,
            version: Some("1.29.0".to_owned()),
            binaries: vec!["rustup".to_owned()],
            external: false,
            external_path: None,
            external_version: None,
            web_tool: None,
            default_toolchain: None,
            update_available: None,
            components: vec![yerd_ipc::ToolComponent {
                name: "rustc".to_owned(),
                version: rustc.map(str::to_owned),
            }],
        }
    }

    async fn rustup_update(state: &DaemonState, rustc: Option<&str>) -> Option<String> {
        let mut tools = vec![rustup_status(rustc)];
        fill_update_available(state, &mut tools).await;
        tools.into_iter().next().and_then(|t| t.update_available)
    }

    #[tokio::test]
    async fn rustup_reports_a_newer_stable_rust() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = online().with(
            crate::tools::rustup::CHANNEL_URL,
            crate::tools::rustup::CHANNEL_FIXTURE,
        );
        poll_with(&state, &dl, true).await;
        assert_eq!(cached(&state, "rustup").await.as_deref(), Some("1.100.1"));
        let cases = [
            (Some("1.95.0"), Some("1.100.1")),
            (Some("1.100.1"), None),
            (Some("1.101.0-nightly"), None),
            (None, None),
        ];
        for (rustc, want) in cases {
            assert_eq!(
                rustup_update(&state, rustc).await.as_deref(),
                want,
                "{rustc:?}"
            );
        }

        poll_with(&state, &UrlDl::default(), true).await;
        assert_eq!(cached(&state, "rustup").await.as_deref(), Some("1.100.1"));
    }

    fn fixture(id: &str, installed: bool, update: Option<&str>) -> yerd_ipc::ToolStatus {
        yerd_ipc::ToolStatus {
            id: id.to_owned(),
            installed,
            update_available: update.map(str::to_owned),
            ..rustup_status(None)
        }
    }

    #[test]
    fn pending_ids_counts_installed_updates_except_node() {
        let cases = [
            (fixture("composer", true, Some("2.8.12")), true),
            (fixture("bun", true, None), false),
            (fixture("pnpm", false, Some("10.0.0")), false),
            (fixture("node", true, Some("v24.2.0")), false),
            (fixture("rustup", true, Some("1.100.1")), true),
        ];
        for (tool, want) in &cases {
            let ids = pending_ids(std::slice::from_ref(tool));
            assert_eq!(ids.contains(&tool.id), *want, "{}", tool.id);
        }
        let all: Vec<_> = cases.into_iter().map(|(t, _)| t).collect();
        assert_eq!(
            pending_ids(&all).into_iter().collect::<Vec<_>>(),
            vec!["composer".to_owned(), "rustup".to_owned()]
        );
    }

    fn checked_at(state: &DaemonState) -> u64 {
        state.tools_checked_at.load(Ordering::Relaxed)
    }

    #[tokio::test]
    async fn poll_stamps_checked_at_on_success_and_not_when_offline() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::Composer, "2.8.1");
        poll_with(&state, &online(), false).await;
        assert!(checked_at(&state) > 0);

        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::Composer, "2.8.1");
        poll_with(&state, &UrlDl::default(), false).await;
        assert_eq!(checked_at(&state), 0);

        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        poll_with(&state, &UrlDl::default(), false).await;
        assert!(checked_at(&state) > 0);
    }

    #[tokio::test]
    async fn status_reports_published_tool_updates() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::Composer, "2.8.1");
        poll_with(&state, &online(), false).await;
        publish_if_current(&state, &listed(&state).await, generation(&state)).await;
        let report = crate::ipc_server::build_status_report(&state).await;
        assert_eq!(report.tool_updates, 1);
        assert!(report.tools_checked_at.is_some());

        forget(&state, "composer").await;
        let report = crate::ipc_server::build_status_report(&state).await;
        assert_eq!(report.tool_updates, 0);
    }

    #[tokio::test]
    async fn publish_skips_a_snapshot_taken_before_a_tool_changed() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::Composer, "2.8.1");
        poll_with(&state, &online(), false).await;

        let old_generation = generation(&state);
        let snapshot = listed(&state).await;
        forget(&state, "composer").await;
        assert!(!publish_if_current(&state, &snapshot, old_generation).await);
        assert!(state.tool_update_ids.read().await.is_empty());

        assert!(publish_if_current(&state, &snapshot, generation(&state)).await);
        assert_eq!(
            state.tool_update_ids.read().await.clone(),
            BTreeSet::from(["composer".to_owned()])
        );
    }

    #[tokio::test]
    async fn recount_with_skips_publish_after_a_tool_changed() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::Composer, "2.8.1");
        poll_with(&state, &online(), false).await;
        let old_generation = generation(&state);
        forget(&state, "composer").await;
        let tools = recount_with(&state, old_generation, None).await;
        assert!(state.tool_update_ids.read().await.is_empty());
        assert!(by_id(&tools, "composer").update_available.is_some());
    }

    #[tokio::test]
    async fn recount_with_publishes_installed_updates() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        mark_installed(&state, Tool::Composer, "2.8.1");
        poll_with(&state, &online(), false).await;
        recount_with(&state, generation(&state), None).await;
        assert_eq!(
            state.tool_update_ids.read().await.clone(),
            BTreeSet::from(["composer".to_owned()])
        );
    }

    #[tokio::test]
    async fn recount_with_counts_rustup_from_its_rustc() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        store(&state, "rustup", "1.100.1".to_owned()).await;
        for (rustc, want) in [("1.96.0", true), ("1.100.1", false)] {
            let fake = crate::tools::rustup::RustupVersions {
                rustup: Some("1.29.0".to_owned()),
                cargo: Some("1.96.0".to_owned()),
                rustc: Some(rustc.to_owned()),
                default_toolchain: None,
            };
            recount_with(&state, generation(&state), Some(&fake)).await;
            assert_eq!(
                state.tool_update_ids.read().await.contains("rustup"),
                want,
                "{rustc}"
            );
        }
    }

    #[tokio::test]
    async fn recount_with_skips_rustup_pinned_off_stable() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        store(&state, "rustup", "1.100.1".to_owned()).await;
        let host_stable = format!("stable-{}-apple-darwin", std::env::consts::ARCH);
        let cases = [
            (Some("1.85.0-aarch64-apple-darwin"), false),
            (Some(host_stable.as_str()), true),
            (None, true),
        ];
        for (default, want) in cases {
            let fake = crate::tools::rustup::RustupVersions {
                rustup: Some("1.29.0".to_owned()),
                cargo: Some("1.85.0".to_owned()),
                rustc: Some("1.85.0".to_owned()),
                default_toolchain: default.map(str::to_owned),
            };
            let tools = recount_with(&state, generation(&state), Some(&fake)).await;
            assert_eq!(
                state.tool_update_ids.read().await.contains("rustup"),
                want,
                "{default:?}"
            );
            assert_eq!(
                by_id(&tools, "rustup").update_available.is_some(),
                want,
                "{default:?}"
            );
        }
    }

    #[test]
    fn drop_pinned_rustup_update_clears_only_a_pinned_default() {
        let host_stable = format!("stable-{}-apple-darwin", std::env::consts::ARCH);
        let cases = [
            (Some("1.85.0-aarch64-apple-darwin"), None),
            (Some(host_stable.as_str()), Some("1.100.1")),
            (None, Some("1.100.1")),
        ];
        for (default, want) in cases {
            let versions = crate::tools::rustup::RustupVersions {
                default_toolchain: default.map(str::to_owned),
                ..crate::tools::rustup::RustupVersions::default()
            };
            let mut tools = vec![
                fixture("rustup", true, Some("1.100.1")),
                fixture("composer", true, Some("2.8.12")),
            ];
            drop_pinned_rustup_update(&mut tools, Some(&versions));
            assert_eq!(
                by_id(&tools, "rustup").update_available.as_deref(),
                want,
                "{default:?}"
            );
            assert_eq!(
                by_id(&tools, "composer").update_available.as_deref(),
                Some("2.8.12"),
                "{default:?}"
            );
        }
        let mut tools = vec![fixture("rustup", true, Some("1.100.1"))];
        drop_pinned_rustup_update(&mut tools, None);
        assert_eq!(
            by_id(&tools, "rustup").update_available.as_deref(),
            Some("1.100.1")
        );
    }

    #[tokio::test]
    async fn absent_rustup_is_never_fetched() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = online().with(
            crate::tools::rustup::CHANNEL_URL,
            crate::tools::rustup::CHANNEL_FIXTURE,
        );
        poll_with(&state, &dl, false).await;
        assert_eq!(cached(&state, "rustup").await, None);
    }
}
