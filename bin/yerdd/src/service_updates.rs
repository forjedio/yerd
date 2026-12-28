//! Service patch-update polling and the daemon's update cache.
//!
//! The cache (`DaemonState::service_releases`) maps each service type id to
//! this platform's published labels at the last fetch. [`poll_and_refresh`]
//! refreshes it on the 12-hour listing timer. [`pending`] (no network) compares
//! it with what is on disk at read time, so an update or uninstall clears a
//! pending update with no extra bookkeeping.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use yerd_services::mongodb::MongoHost;
use yerd_services::{
    available_versions, client, current_os_arch, listing_url, newer_patch, version as svc_version,
    Arch, Os, ReleaseSource, ServiceDefinition, ServiceError, ServiceVersion,
};
use yerd_supervise::Downloader;

use crate::state::DaemonState;

/// Fetch Yerd's services listing and, when `MongoDB`, `ClickHouse` or
/// Elasticsearch is installed, its own release source, and refresh the cache. Skipped when no
/// versioned service is installed; a source that fails to fetch keeps its
/// previous entries.
pub(crate) async fn poll_and_refresh(state: &DaemonState, dl: &Arc<dyn Downloader>) {
    refresh(state, dl, crate::mongodb_install::host(), current_os_arch()).await;
}

/// The newer patch label `def` can move to, from the cache (no network). The
/// current version is `selected` when it is installed, otherwise the newest
/// installed one.
pub(crate) async fn pending(
    state: &DaemonState,
    def: &dyn ServiceDefinition,
    installed: &[ServiceVersion],
    selected: Option<&str>,
) -> Option<ServiceVersion> {
    let current = client::select_version(installed.to_vec(), selected)?;
    let cache = state.service_releases.read().await;
    newer_patch(def.datadir_scope(), &current, cache.get(def.id())?)
}

/// [`poll_and_refresh`] with the `MongoDB` and Elasticsearch hosts given, so
/// tests don't read the machine's `os-release` or architecture.
async fn refresh(
    state: &DaemonState,
    dl: &Arc<dyn Downloader>,
    host: Result<MongoHost, ServiceError>,
    elastic_host: Result<(Os, Arch), ServiceError>,
) {
    let reg = crate::services::registry();
    let installed = svc_version::discover_installed(&state.dirs, &reg).unwrap_or_default();
    if installed.is_empty() {
        return;
    }
    let installed_from = |source: ReleaseSource| {
        installed
            .keys()
            .any(|id| reg.get(id).is_some_and(|d| d.release_source() == source))
    };
    let wants_listing = installed_from(ReleaseSource::YerdListing);
    let wants_clickhouse = installed_from(ReleaseSource::ClickHouseReleases);
    let wants_elasticsearch = installed_from(ReleaseSource::ElasticArtifacts);
    let mongo_host = if installed_from(ReleaseSource::MongoDbFeed) {
        host.map_err(|e| tracing::debug!(error = %e, "no MongoDB host, skipping its update check"))
            .ok()
    } else {
        None
    };

    let (listing, mongodb, clickhouse, elasticsearch) = tokio::join!(
        async {
            if wants_listing {
                Some(listing_releases(dl.as_ref()).await)
            } else {
                None
            }
        },
        async {
            match &mongo_host {
                Some(h) => Some(crate::mongodb_install::available(dl.as_ref(), h).await),
                None => None,
            }
        },
        async {
            if wants_clickhouse {
                Some(
                    crate::clickhouse_install::available(
                        Arc::clone(&state.clickhouse_feed),
                        Arc::clone(dl),
                        Instant::now(),
                        crate::services::CLICKHOUSE_FEED_TIMEOUT,
                    )
                    .await,
                )
            } else {
                None
            }
        },
        elasticsearch_labels(dl.as_ref(), wants_elasticsearch, elastic_host)
    );

    let mut fresh: BTreeMap<String, Vec<ServiceVersion>> = BTreeMap::new();
    match listing {
        Some(Ok(entries)) => fresh.extend(entries),
        Some(Err(e)) => {
            tracing::debug!(error = %e, "service update poll failed, keeping cached listing");
        }
        None => {}
    }
    match mongodb {
        Some(Ok(versions)) => {
            for def in reg
                .iter()
                .filter(|d| d.release_source() == ReleaseSource::MongoDbFeed)
            {
                fresh.insert(def.id().to_owned(), versions.clone());
            }
        }
        Some(Err(e)) => {
            tracing::debug!(error = %e, "MongoDB update poll failed, keeping cached versions");
        }
        None => {}
    }
    match clickhouse {
        Some(Ok(versions)) => {
            for def in reg
                .iter()
                .filter(|d| d.release_source() == ReleaseSource::ClickHouseReleases)
            {
                fresh.insert(def.id().to_owned(), versions.clone());
            }
        }
        Some(Err(e)) => {
            tracing::debug!(error = ?e, "ClickHouse update poll failed, keeping cached versions");
        }
        None => {}
    }
    if let Some(versions) = elasticsearch {
        for def in reg
            .iter()
            .filter(|d| d.release_source() == ReleaseSource::ElasticArtifacts)
        {
            fresh.insert(def.id().to_owned(), versions.clone());
        }
    }
    state.service_releases.write().await.extend(fresh);
}

/// Elasticsearch's offered labels for `host` when `wants` (an Elastic-sourced
/// engine is installed), or `None` when not wanted or the poll failed
/// (logged), so the cached entry is kept.
async fn elasticsearch_labels(
    dl: &dyn Downloader,
    wants: bool,
    host: Result<(Os, Arch), ServiceError>,
) -> Option<Vec<ServiceVersion>> {
    if !wants {
        return None;
    }
    let host = host
        .map_err(
            |e| tracing::debug!(error = %e, "no Elasticsearch host, skipping its update check"),
        )
        .ok()?;
    match tokio::time::timeout(
        crate::services::ELASTICSEARCH_FEED_TIMEOUT,
        crate::elasticsearch_install::available(dl, host),
    )
    .await
    {
        Ok(Ok(versions)) => Some(versions),
        Ok(Err(e)) => {
            tracing::debug!(error = %e, "Elasticsearch update poll failed, keeping cached versions");
            None
        }
        Err(_) => {
            tracing::debug!("Elasticsearch update poll timed out, keeping cached versions");
            None
        }
    }
}

/// Every listing-sourced versioned engine's labels for this platform.
async fn listing_releases(
    dl: &dyn Downloader,
) -> Result<BTreeMap<String, Vec<ServiceVersion>>, ServiceError> {
    let (os, arch) = current_os_arch()?;
    let bytes = dl.download(&listing_url()).await?;
    let listing = String::from_utf8_lossy(&bytes);
    Ok(crate::services::registry()
        .iter()
        .filter(|d| d.requires_version() && d.release_source() == ReleaseSource::YerdListing)
        .map(|d| {
            (
                d.id().to_owned(),
                available_versions(&listing, d.id(), os, arch),
            )
        })
        .collect())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::test_support::{state_in, UrlDl};

    fn v(s: &str) -> ServiceVersion {
        s.parse().unwrap()
    }

    fn install_fake(state: &DaemonState, version: &str) {
        let bin = svc_version::install_dir(&state.dirs, "redis", &v(version)).join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("valkey-server"), b"#!fake").unwrap();
    }

    fn redis_listing(versions: &[&str]) -> String {
        let (os, arch) = current_os_arch().unwrap();
        let token = yerd_services::platform_token(os, arch);
        let rows: Vec<String> = versions
            .iter()
            .map(|ver| format!(r#"{{"version":"{ver}","platforms":["{token}"]}}"#))
            .collect();
        format!(
            r#"{{"schema":1,"services":{{"redis":{{"versions":[{}]}}}}}}"#,
            rows.join(",")
        )
    }

    async fn redis_pending(state: &DaemonState) -> Option<ServiceVersion> {
        let def = crate::services::registry().get("redis").unwrap();
        let installed = svc_version::discover_installed(&state.dirs, &crate::services::registry())
            .unwrap()
            .remove("redis")
            .unwrap_or_default();
        pending(state, def.as_ref(), &installed, None).await
    }

    #[derive(Default)]
    struct CountingDl(AtomicUsize);

    #[async_trait::async_trait]
    impl Downloader for CountingDl {
        async fn download(&self, url: &str) -> Result<Vec<u8>, yerd_supervise::DownloadError> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Err(yerd_supervise::DownloadError::Transport {
                url: url.to_owned(),
                reason: "offline".into(),
            })
        }
    }

    #[tokio::test]
    async fn poll_finds_a_newer_patch_on_the_installed_line() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state, "9.1.0");
        let dl: Arc<dyn Downloader> = Arc::new(
            UrlDl::default().with(&listing_url(), &redis_listing(&["9.1.0", "9.1.1", "9.2.2"])),
        );

        poll_and_refresh(&state, &dl).await;

        assert_eq!(redis_pending(&state).await, Some(v("9.1.1")));
    }

    #[tokio::test]
    async fn an_offline_poll_keeps_the_cache() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state, "9.1.0");
        let online: Arc<dyn Downloader> =
            Arc::new(UrlDl::default().with(&listing_url(), &redis_listing(&["9.1.0", "9.1.1"])));
        poll_and_refresh(&state, &online).await;

        let offline: Arc<dyn Downloader> = Arc::new(UrlDl::default());
        poll_and_refresh(&state, &offline).await;

        assert_eq!(redis_pending(&state).await, Some(v("9.1.1")));
    }

    #[tokio::test]
    async fn nothing_installed_fetches_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = Arc::new(CountingDl::default());
        let shared: Arc<dyn Downloader> = dl.clone();

        poll_and_refresh(&state, &shared).await;

        assert_eq!(dl.0.load(Ordering::SeqCst), 0);
        assert!(state.service_releases.read().await.is_empty());
    }

    #[tokio::test]
    async fn pending_prefers_the_selected_installed_version() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        state
            .service_releases
            .write()
            .await
            .insert("redis".to_owned(), vec![v("9.1.0"), v("9.1.1"), v("9.2.2")]);
        let def = crate::services::registry().get("redis").unwrap();
        let installed = [v("9.1.0"), v("9.2.2")];

        assert_eq!(
            pending(&state, def.as_ref(), &installed, Some("9.1.0")).await,
            Some(v("9.1.1"))
        );
        assert_eq!(pending(&state, def.as_ref(), &installed, None).await, None);
        assert_eq!(pending(&state, def.as_ref(), &[], None).await, None);
    }

    fn clickhouse_page(versions: &[&str]) -> String {
        let releases: Vec<serde_json::Value> = versions
            .iter()
            .map(|version| {
                let tag = format!("v{version}-lts");
                let assets: Vec<serde_json::Value> = [
                    "clickhouse-macos".to_owned(),
                    "clickhouse-macos-aarch64".to_owned(),
                    format!("clickhouse-common-static-{version}-amd64.tgz"),
                    format!("clickhouse-common-static-{version}-arm64.tgz"),
                ]
                .iter()
                .map(|name| {
                    serde_json::json!({
                        "name": name,
                        "browser_download_url": format!("{}{tag}/{name}", yerd_services::clickhouse::DOWNLOAD_PREFIX),
                        "digest": format!("sha256:{}", "b".repeat(64)),
                    })
                })
                .collect();
                serde_json::json!({"tag_name": tag, "assets": assets})
            })
            .collect();
        serde_json::to_string(&releases).unwrap()
    }

    fn install_clickhouse(state: &DaemonState, version: &str) {
        let bin = svc_version::install_dir(&state.dirs, "clickhouse", &v(version)).join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("clickhouse"), b"#!fake").unwrap();
    }

    async fn clickhouse_pending(state: &DaemonState) -> Option<ServiceVersion> {
        let def = crate::services::registry().get("clickhouse").unwrap();
        pending(state, def.as_ref(), &[v("26.8.70.13")], None).await
    }

    #[tokio::test]
    async fn poll_finds_a_newer_clickhouse_patch_and_keeps_it_when_offline() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_clickhouse(&state, "26.8.70.13");
        let online: Arc<dyn Downloader> = Arc::new(UrlDl::default().with(
            yerd_services::clickhouse::RELEASES_URL,
            &clickhouse_page(&["26.8.78.4", "26.8.70.13"]),
        ));

        poll_and_refresh(&state, &online).await;
        assert_eq!(clickhouse_pending(&state).await, Some(v("26.8.78.4")));

        let fresh = Arc::new(crate::clickhouse_install::ClickHouseFeedCache::new());
        let state = DaemonState {
            clickhouse_feed: fresh,
            ..state
        };
        let offline: Arc<dyn Downloader> = Arc::new(UrlDl::default());
        poll_and_refresh(&state, &offline).await;
        assert_eq!(clickhouse_pending(&state).await, Some(v("26.8.78.4")));
    }

    /// Elastic's version API plus a published `.sha512` for each offered
    /// version on every CI host.
    /// A host Elastic publishes builds for, so the test doesn't depend on the
    /// machine running it.
    const ES_HOST: (Os, Arch) = (Os::Linux, Arch::X86_64);

    fn elastic_routes() -> UrlDl {
        let mut dl = UrlDl::default().with(
            yerd_services::elasticsearch::VERSIONS_URL,
            r#"{"versions":["8.19.26","8.19.27","9.5.9","9.6.0"]}"#,
        );
        for platform in ["darwin-aarch64", "linux-x86_64", "linux-aarch64"] {
            for version in ["8.19.27", "9.6.0"] {
                dl = dl.with(
                    &yerd_services::elasticsearch::sha512_url(&v(version), platform),
                    "digest",
                );
            }
        }
        dl
    }

    #[tokio::test]
    async fn poll_finds_newer_elasticsearch_patches_on_each_major() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        for version in ["9.5.9", "8.19.26"] {
            let bin =
                svc_version::install_dir(&state.dirs, "elasticsearch", &v(version)).join("bin");
            std::fs::create_dir_all(&bin).unwrap();
            std::fs::write(bin.join("elasticsearch"), b"#!fake").unwrap();
        }
        let dl: Arc<dyn Downloader> = Arc::new(elastic_routes());

        refresh(&state, &dl, crate::mongodb_install::host(), Ok(ES_HOST)).await;

        let def = crate::services::registry().get("elasticsearch").unwrap();
        let installed = [v("8.19.26"), v("9.5.9")];
        assert_eq!(
            pending(&state, def.as_ref(), &installed, Some("9.5.9")).await,
            Some(v("9.6.0"))
        );
        assert_eq!(
            pending(&state, def.as_ref(), &installed, Some("8.19.26")).await,
            Some(v("8.19.27"))
        );

        let offline: Arc<dyn Downloader> = Arc::new(UrlDl::default());
        refresh(
            &state,
            &offline,
            crate::mongodb_install::host(),
            Ok(ES_HOST),
        )
        .await;
        assert_eq!(
            pending(&state, def.as_ref(), &installed, Some("9.5.9")).await,
            Some(v("9.6.0"))
        );
    }
}
