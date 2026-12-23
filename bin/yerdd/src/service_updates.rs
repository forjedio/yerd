//! Service patch-update polling and the daemon's update cache.
//!
//! The cache (`DaemonState::service_releases`) maps each service type id to
//! this platform's published labels at the last fetch. [`poll_and_refresh`]
//! refreshes it on the 12-hour listing timer. [`pending`] (no network) compares
//! it with what is on disk at read time, so an update or uninstall clears a
//! pending update with no extra bookkeeping.

use std::collections::BTreeMap;

use yerd_services::mongodb::MongoHost;
use yerd_services::{
    available_versions, client, current_os_arch, listing_url, newer_patch, version as svc_version,
    ReleaseSource, ServiceDefinition, ServiceError, ServiceVersion,
};
use yerd_supervise::Downloader;

use crate::state::DaemonState;

/// Fetch Yerd's services listing and, when `MongoDB` is installed, its feed,
/// and refresh the cache. Skipped when no versioned service is installed; a
/// source that fails to fetch keeps its previous entries.
pub(crate) async fn poll_and_refresh(state: &DaemonState, dl: &dyn Downloader) {
    refresh(state, dl, crate::mongodb_install::host()).await;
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

/// [`poll_and_refresh`] with the `MongoDB` host given, so tests don't read the
/// machine's `os-release`.
async fn refresh(state: &DaemonState, dl: &dyn Downloader, host: Result<MongoHost, ServiceError>) {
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
    let mongo_host = if installed_from(ReleaseSource::MongoDbFeed) {
        host.map_err(|e| tracing::debug!(error = %e, "no MongoDB host, skipping its update check"))
            .ok()
    } else {
        None
    };

    let (listing, mongodb) = tokio::join!(
        async {
            if wants_listing {
                Some(listing_releases(dl).await)
            } else {
                None
            }
        },
        async {
            match &mongo_host {
                Some(h) => Some(crate::mongodb_install::available(dl, h).await),
                None => None,
            }
        }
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
    state.service_releases.write().await.extend(fresh);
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
        let dl =
            UrlDl::default().with(&listing_url(), &redis_listing(&["9.1.0", "9.1.1", "9.2.2"]));

        poll_and_refresh(&state, &dl).await;

        assert_eq!(redis_pending(&state).await, Some(v("9.1.1")));
    }

    #[tokio::test]
    async fn an_offline_poll_keeps_the_cache() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        install_fake(&state, "9.1.0");
        let online = UrlDl::default().with(&listing_url(), &redis_listing(&["9.1.0", "9.1.1"]));
        poll_and_refresh(&state, &online).await;

        poll_and_refresh(&state, &UrlDl::default()).await;

        assert_eq!(redis_pending(&state).await, Some(v("9.1.1")));
    }

    #[tokio::test]
    async fn nothing_installed_fetches_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let dl = CountingDl::default();

        poll_and_refresh(&state, &dl).await;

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
}
