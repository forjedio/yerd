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
//! Notify-only: nothing is installed or updated by the poll.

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
    for tool in Tool::ALL {
        let polled = match tool {
            Tool::Node => false,
            Tool::Rustup => rustup_present,
            _ => crate::tools::installed_version(&state.dirs, tool, None).is_some(),
        };
        if !polled {
            continue;
        }
        match crate::tools::latest(tool, &state.dirs, dl).await {
            Ok(Some(latest)) => store(state, tool.id(), latest).await,
            Ok(None) => {}
            Err(e) => {
                tracing::debug!(tool = tool.id(), error = %e, "tool update poll failed, keeping cached entry");
            }
        }
    }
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
