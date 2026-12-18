//! Yerd self-update version checking (notify-only, Phase A).
//!
//! The daemon reads a signed release manifest from the Yerd CDN
//! (`https://files.yerd.app/latest.json`), caches the parsed releases
//! (`DaemonState::yerd_update`), and answers `CheckUpdate` by running the pure
//! [`yerd_update::select_target`] decision over them. Like the PHP checker this
//! is **notify-only**: it never installs anything (apply is a CLI/GUI-initiated,
//! interactively-elevated path - see the feature plan).
//!
//! The manifest's detached minisign signature is verified against
//! [`yerd_update::UPDATE_PUBLIC_KEY`] before it is trusted, so an attacker
//! cannot advertise a version we did not sign. (A minisign signature binds
//! content, not freshness, so it does not by itself defeat a replay of an older
//! *validly-signed* manifest; but the check is notify-only and artifacts are
//! still independently SHA-256 + minisign verified at stage time, so the bounded
//! worst case is a suppressed notification, never a bad install.)
//!
//! Network failure is tolerated: the periodic poll leaves the cache untouched,
//! and `CheckUpdate` falls back to the cache with [`UpdateSource::Cached`], or
//! [`UpdateSource::Unverified`] when the manifest failed its signature check.

use yerd_i18n::tr;
use yerd_ipc::{Response, StagedArtifact, UpdateSource};
use yerd_php::Downloader;
use yerd_platform::pure::install_receipt::{InstallMode, ReceiptError};
use yerd_platform::PlatformDirs;
use yerd_release_manifest::LatestManifest;
use yerd_update::{
    select_asset, select_target, verify_minisign, verify_sha256, ArtifactKind, Asset, Channel,
    PkgFormat, Platform, ReleaseMeta, VerifyError,
};

use crate::ipc_server::internal;
use crate::state::DaemonState;

/// The Yerd CDN origin that serves the release manifests and notes files.
pub(crate) const CDN_BASE: &str = "https://files.yerd.app";
/// The signed release manifest the daemon reads to learn about releases. Its
/// body is a [`LatestManifest`] (latest stable + RC); it is verified against
/// [`yerd_update::UPDATE_PUBLIC_KEY`] before it is trusted.
pub(crate) const LATEST_MANIFEST_URL: &str = "https://files.yerd.app/latest.json";
/// The detached minisign signature over [`LATEST_MANIFEST_URL`].
const LATEST_MANIFEST_SIG_URL: &str = "https://files.yerd.app/latest.json.minisig";

/// The running daemon version (compile-time). Falls back to `0.0.0` if the
/// crate version is ever not valid semver (it always is - the workspace pins it).
fn current_version() -> semver::Version {
    semver::Version::parse(env!("CARGO_PKG_VERSION"))
        .unwrap_or_else(|_| semver::Version::new(0, 0, 0))
}

/// Fetch, verify, and parse the signed release manifest from the CDN. On failure
/// returns the [`UpdateSource`] the caller reports with its cached fallback:
/// [`UpdateSource::Unverified`] for a signature mismatch (a stale CDN edge
/// serving a manifest and signature from different uploads), otherwise
/// [`UpdateSource::Cached`]. A signature body that does not parse at all, such as
/// a captive portal or proxy page, counts as an unreachable server.
///
/// The detached minisign signature is verified against `public_key` (production
/// passes [`yerd_update::UPDATE_PUBLIC_KEY`]) **before** the body is parsed,
/// mirroring the PHP listing's `fetch_verified_listing`, so a forged or tampered
/// manifest advertising a version we did not publish is rejected. The manifest
/// carries only the latest stable and RC releases - all the self-update decision
/// needs - which are flattened into a `Vec<ReleaseMeta>` for [`select_target`];
/// releases whose tag is not valid semver are dropped.
async fn fetch_releases(
    dl: &dyn Downloader,
    public_key: &str,
) -> Result<Vec<ReleaseMeta>, UpdateSource> {
    let body = match dl.download(LATEST_MANIFEST_URL).await {
        Ok(b) => b,
        Err(e) => {
            tracing::debug!(error = %e, "yerd self-update: manifest fetch failed");
            return Err(UpdateSource::Cached);
        }
    };
    let sig = match dl.download(LATEST_MANIFEST_SIG_URL).await {
        Ok(b) => b,
        Err(e) => {
            tracing::debug!(error = %e, "yerd self-update: manifest signature fetch failed");
            return Err(UpdateSource::Cached);
        }
    };
    let sig = String::from_utf8_lossy(&sig);
    if let Err(e) = verify_minisign(public_key, &sig, &body) {
        tracing::warn!(error = %e, "yerd self-update: manifest signature verification failed");
        return Err(match e {
            VerifyError::SignatureMismatch => UpdateSource::Unverified,
            _ => UpdateSource::Cached,
        });
    }
    let manifest: LatestManifest = match serde_json::from_slice(&body) {
        Ok(m) => m,
        Err(e) => {
            tracing::debug!(error = %e, "yerd self-update: manifest decode failed");
            return Err(UpdateSource::Cached);
        }
    };
    Ok(manifest_to_releases(manifest))
}

/// Flatten the manifest's `stable` + `rc` entries into the daemon's release
/// model, dropping any whose tag is not valid semver. The two are distinct by
/// construction (the generator only surfaces an `rc` strictly newer than
/// `stable`), so no de-duplication is needed.
fn manifest_to_releases(manifest: LatestManifest) -> Vec<ReleaseMeta> {
    [manifest.stable, manifest.rc]
        .into_iter()
        .flatten()
        .filter_map(entry_to_meta)
        .collect()
}

/// Convert one manifest release entry into a [`ReleaseMeta`], or `None` if its
/// tag is not valid semver or it is a draft. The trusted producer never emits a
/// draft into `latest.json`; the draft skip is defensive parity with the old
/// GitHub-API path.
fn entry_to_meta(entry: yerd_release_manifest::ReleaseEntry) -> Option<ReleaseMeta> {
    if entry.draft {
        return None;
    }
    let version = yerd_update::parse_tag(&entry.tag_name)?;
    Some(ReleaseMeta {
        version,
        tag: entry.tag_name,
        prerelease: entry.prerelease,
        assets: entry
            .assets
            .into_iter()
            .map(|a| Asset {
                name: a.name,
                url: a.browser_download_url,
                size: a.size,
            })
            .collect(),
        notes: entry.body,
    })
}

/// The effective channel from persisted config (defaulting to stable).
async fn configured_channel(state: &DaemonState) -> Channel {
    let s = state.config.lock().await.update_channel.clone();
    Channel::parse(&s).unwrap_or_default()
}

/// Map the wire channel to the decision-logic channel. The wire enum is
/// `#[non_exhaustive]`; an unknown future value is treated as stable.
fn from_ipc(c: yerd_ipc::Channel) -> Channel {
    match c {
        yerd_ipc::Channel::Edge => Channel::Edge,
        _ => Channel::Stable,
    }
}

/// Map the decision-logic channel back to the wire channel.
fn to_ipc(c: Channel) -> yerd_ipc::Channel {
    match c {
        Channel::Stable => yerd_ipc::Channel::Stable,
        Channel::Edge => yerd_ipc::Channel::Edge,
    }
}

/// Build the `UpdateStatus` reply from a decision + freshness + timestamp.
fn status_response(
    decision: &yerd_update::UpdateDecision,
    source: UpdateSource,
    checked_at_epoch: Option<u64>,
) -> Response {
    Response::UpdateStatus {
        current: decision.current.to_string(),
        latest_stable: decision.latest_stable.as_ref().map(ToString::to_string),
        latest_edge: decision.latest_edge.as_ref().map(ToString::to_string),
        channel: to_ipc(decision.channel),
        available: decision.available,
        target: decision.target.as_ref().map(ToString::to_string),
        ahead_of_stable: decision.ahead_of_stable,
        source,
        checked_at_epoch,
    }
}

/// A durable snapshot of the last successful update check, persisted to
/// `{state}/update-check.json` so the UI can pre-fill the Updates section on load
/// (and across daemon restarts / while offline) and show a "last checked …"
/// time. Mirrors the [`Response::UpdateStatus`] display fields plus the
/// timestamp. Lives in the daemon's *cache*, not `yerd.toml` - it is regenerable.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateSnapshot {
    /// Unix epoch (seconds) when the check completed.
    pub checked_at: u64,
    /// The running Yerd version at check time.
    pub current: String,
    /// Highest stable version seen, if any.
    pub latest_stable: Option<String>,
    /// Highest edge (pre-release-inclusive) version seen, if any.
    pub latest_edge: Option<String>,
    /// Channel the decision resolved against.
    pub channel: yerd_ipc::Channel,
    /// Whether a newer version was available on `channel`.
    pub available: bool,
    /// The version `channel` would update to, if newer.
    pub target: Option<String>,
    /// True when the running version was a pre-release ahead of latest stable.
    pub ahead_of_stable: bool,
}

/// Current wall-clock as Unix epoch seconds (`0` if the clock is before the
/// epoch, which never happens in practice).
pub(crate) fn now_epoch() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn snapshot_path(dirs: &PlatformDirs) -> std::path::PathBuf {
    dirs.state.join("update-check.json")
}

/// Read the persisted snapshot, if present and parseable. Best-effort: any I/O
/// or decode error yields `None` (treated as "never checked").
pub fn load_snapshot(dirs: &PlatformDirs) -> Option<UpdateSnapshot> {
    let bytes = std::fs::read(snapshot_path(dirs)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Write the snapshot to disk. Best-effort: a failure is logged at `debug` and
/// otherwise ignored (the in-memory copy still serves this session).
fn persist_snapshot(dirs: &PlatformDirs, snap: &UpdateSnapshot) {
    let path = snapshot_path(dirs);
    let write = || -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_vec_pretty(snap).map_err(std::io::Error::other)?;
        std::fs::write(&path, json)
    };
    if let Err(e) = write() {
        tracing::debug!(error = %e, path = %path.display(), "could not persist update-check cache");
    }
}

/// Build a snapshot from a fresh decision, stamped at `checked_at`.
fn snapshot_from(decision: &yerd_update::UpdateDecision, checked_at: u64) -> UpdateSnapshot {
    UpdateSnapshot {
        checked_at,
        current: decision.current.to_string(),
        latest_stable: decision.latest_stable.as_ref().map(ToString::to_string),
        latest_edge: decision.latest_edge.as_ref().map(ToString::to_string),
        channel: to_ipc(decision.channel),
        available: decision.available,
        target: decision.target.as_ref().map(ToString::to_string),
        ahead_of_stable: decision.ahead_of_stable,
    }
}

/// Build an `UpdateStatus` reply from a persisted snapshot, reconciled against
/// the `effective` channel the caller is answering for.
fn response_from_snapshot(
    snap: &UpdateSnapshot,
    effective: yerd_ipc::Channel,
    source: UpdateSource,
) -> Response {
    let running = current_version().to_string();
    let drifted = snap.current != running || snap.channel != effective;
    Response::UpdateStatus {
        current: running,
        latest_stable: snap.latest_stable.clone(),
        latest_edge: snap.latest_edge.clone(),
        channel: effective,
        available: !drifted && snap.available,
        target: if drifted { None } else { snap.target.clone() },
        ahead_of_stable: !drifted && snap.ahead_of_stable,
        source,
        checked_at_epoch: Some(snap.checked_at),
    }
}

/// Persist a fresh snapshot to disk and store it in `state` for this session.
async fn store_snapshot(state: &DaemonState, snap: UpdateSnapshot) {
    persist_snapshot(&state.dirs, &snap);
    *state.update_snapshot.write().await = Some(snap);
}

/// `CachedUpdateStatus` handler: return the last persisted result without any
/// network access (for pre-filling the UI on load). When nothing was ever
/// checked, report the running version with no remote figures.
pub async fn cached_update_status(state: &DaemonState) -> Response {
    if let Some(snap) = state.update_snapshot.read().await.clone() {
        let effective = to_ipc(configured_channel(state).await);
        return response_from_snapshot(&snap, effective, UpdateSource::Cached);
    }
    Response::UpdateStatus {
        current: current_version().to_string(),
        latest_stable: None,
        latest_edge: None,
        channel: to_ipc(configured_channel(state).await),
        available: false,
        target: None,
        ahead_of_stable: false,
        source: UpdateSource::Cached,
        checked_at_epoch: None,
    }
}

/// Poll only if the wall-clock interval (`yerd_update::CHECK_INTERVAL_SECS`,
/// 4h) has elapsed since the last recorded check. Robust across daemon
/// restarts, since `state.update_snapshot` is seeded from the persisted
/// snapshot at startup, and across OS sleep, since this compares epoch time
/// rather than trusting the caller's tick cadence.
pub async fn poll_if_due(state: &DaemonState, dl: &dyn Downloader, public_key: &str) {
    let last_checked = state
        .update_snapshot
        .read()
        .await
        .as_ref()
        .map(|s| s.checked_at);
    if yerd_update::is_check_due(last_checked, now_epoch()) {
        poll_and_refresh(state, dl, public_key).await;
    }
}

/// Poll GitHub once and refresh `state.yerd_update`. **Failure-tolerant**: a
/// fetch error logs at `debug` and leaves the cache untouched. Notify-only: logs
/// (does not install) when a newer version is available on the configured
/// channel. Called by [`poll_if_due`] on its wall-clock-gated cadence.
pub async fn poll_and_refresh(state: &DaemonState, dl: &dyn Downloader, public_key: &str) {
    let Ok(releases) = fetch_releases(dl, public_key).await else {
        return;
    };
    let channel = configured_channel(state).await;
    let decision = select_target(&releases, channel, &current_version());
    if let Some(target) = &decision.target {
        tracing::info!(
            current = %decision.current,
            latest = %target,
            channel = %channel,
            "a newer Yerd version is available (run `yerd update`)"
        );
    }
    store_snapshot(state, snapshot_from(&decision, now_epoch())).await;
    *state.yerd_update.write().await = releases;
}

/// `CheckUpdate` handler: do a live fetch (refreshing the cache) and report; on
/// fetch failure, serve the cache marked [`UpdateSource::Cached`] (or
/// [`UpdateSource::Unverified`] for a signature mismatch). `channel`
/// overrides the configured preference for this check only.
pub async fn check_update(
    channel_override: Option<yerd_ipc::Channel>,
    state: &DaemonState,
    dl: &dyn Downloader,
    public_key: &str,
) -> Response {
    let current = current_version();
    let channel = match channel_override {
        Some(c) => from_ipc(c),
        None => configured_channel(state).await,
    };
    let fallback = match fetch_releases(dl, public_key).await {
        Ok(releases) => {
            let decision = select_target(&releases, channel, &current);
            *state.yerd_update.write().await = releases;
            let snap = snapshot_from(&decision, now_epoch());
            store_snapshot(state, snap.clone()).await;
            return response_from_snapshot(&snap, to_ipc(channel), UpdateSource::Live);
        }
        Err(source) => source,
    };
    if let Some(snap) = state.update_snapshot.read().await.clone() {
        response_from_snapshot(&snap, to_ipc(channel), fallback)
    } else {
        let cache = state.yerd_update.read().await;
        let decision = select_target(&cache, channel, &current);
        status_response(&decision, fallback, None)
    }
}

/// `StageUpdate` handler: resolve the target on `channel`, download its
/// artifact + signature + checksums, verify (SHA-256 against `SHA256SUMS` and a
/// minisign signature against `public_key`), and write the verified artifact
/// into the cache dir. Returns [`Response::Staged`] with the on-disk path.
///
/// `public_key` is [`yerd_update::UPDATE_PUBLIC_KEY`] in production and a test
/// key in unit tests; it verifies both the release manifest (in
/// [`fetch_releases`]) and the artifact signature here. The privileged
/// install/swap is the applier's job, not the daemon's - this only produces a
/// verified local file.
///
/// `install_mode` (production passes [`yerd_platform::install_mode::detect`]) picks the headless tarball
/// over the compiled package format; it is injected so tests don't depend on the
/// test binary's directory. An `Err` refuses before anything is fetched. A
/// manifest failing its signature check is reported apart from an unreachable
/// server, so the GUI's Update button doesn't claim the user is offline.
#[allow(clippy::too_many_lines)]
pub async fn stage_update(
    channel_override: Option<yerd_ipc::Channel>,
    state: &DaemonState,
    dl: &dyn Downloader,
    public_key: &str,
    install_mode: Result<InstallMode, ReceiptError>,
) -> Response {
    let lang = state.lang();
    let mode = match install_mode {
        Ok(m) => m,
        Err(e) => {
            return internal(tr!(
                lang,
                "daemon-update-install-mode-unknown",
                error = e.to_string()
            ))
        }
    };
    let current = current_version();
    let channel = match channel_override {
        Some(c) => from_ipc(c),
        None => configured_channel(state).await,
    };

    let releases = match fetch_releases(dl, public_key).await {
        Ok(r) => r,
        Err(UpdateSource::Unverified) => return internal(tr!(lang, "daemon-update-unverified")),
        Err(_) => return internal(tr!(lang, "daemon-update-fetch-failed")),
    };
    let decision = select_target(&releases, channel, &current);
    let Some(target_ver) = decision.target.clone() else {
        return internal(tr!(lang, "daemon-update-up-to-date"));
    };
    let Some(target_rel) = releases.iter().find(|r| r.version == target_ver) else {
        return internal(tr!(lang, "daemon-update-target-vanished"));
    };
    let sel = match select_asset(
        target_rel,
        Platform::current(),
        PkgFormat::resolve(mode == InstallMode::Headless, PkgFormat::current()),
    ) {
        Ok(s) => s,
        Err(e) => {
            return internal(tr!(
                lang,
                "daemon-update-no-artifact",
                error = e.to_string()
            ))
        }
    };

    let artifact = match dl.download(&sel.artifact.url).await {
        Ok(b) => b,
        Err(e) => {
            return internal(tr!(
                lang,
                "daemon-update-artifact-download-failed",
                error = e.to_string()
            ))
        }
    };
    let sig = match dl.download(&sel.signature.url).await {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) => {
            return internal(tr!(
                lang,
                "daemon-update-signature-download-failed",
                error = e.to_string()
            ))
        }
    };
    let sums = match dl.download(&sel.checksums.url).await {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) => {
            return internal(tr!(
                lang,
                "daemon-update-checksums-download-failed",
                error = e.to_string()
            ))
        }
    };

    if let Err(e) = verify_sha256(&artifact, &sums, &sel.artifact.name) {
        return internal(tr!(
            lang,
            "daemon-update-checksum-failed",
            error = e.to_string()
        ));
    }
    if let Err(e) = verify_minisign(public_key, &sig, &artifact) {
        return internal(tr!(
            lang,
            "daemon-update-signature-failed",
            error = e.to_string()
        ));
    }

    if !is_safe_filename(&sel.artifact.name) {
        return internal(tr!(
            lang,
            "daemon-update-unsafe-filename",
            name = format!("{:?}", sel.artifact.name)
        ));
    }

    let dir = state.dirs.cache.join("update");
    if let Err(e) = tokio::fs::create_dir_all(&dir).await {
        return internal(tr!(
            lang,
            "daemon-update-staging-dir-failed",
            error = e.to_string()
        ));
    }
    let path = dir.join(&sel.artifact.name);
    if let Err(e) = tokio::fs::write(&path, &artifact).await {
        return internal(tr!(
            lang,
            "daemon-update-write-artifact-failed",
            error = e.to_string()
        ));
    }
    let sig_path = dir.join(format!("{}.minisig", sel.artifact.name));
    if let Err(e) = tokio::fs::write(&sig_path, sig.as_bytes()).await {
        return internal(tr!(
            lang,
            "daemon-update-write-signature-failed",
            error = e.to_string()
        ));
    }

    let kind = match sel.kind {
        ArtifactKind::AppTarGz => StagedArtifact::AppTarGz,
        ArtifactKind::Deb => StagedArtifact::Deb,
        ArtifactKind::Pacman => StagedArtifact::Pacman,
        ArtifactKind::Rpm => StagedArtifact::Rpm,
        ArtifactKind::HeadlessTarGz => StagedArtifact::HeadlessTarGz,
    };
    tracing::info!(version = %target_ver, path = %path.display(), "staged verified update artifact");
    let install_dir = tokio::task::spawn_blocking(yerd_platform::install_mode::current_exe_dir)
        .await
        .ok()
        .flatten()
        .map(|dir| dir.to_string_lossy().into_owned());
    Response::Staged {
        path: path.to_string_lossy().into_owned(),
        version: target_ver.to_string(),
        kind,
        install_dir,
    }
}

/// `SetUpdateChannel` handler: persist the channel preference. Mirrors the
/// established build → validate → save → commit set-pattern.
pub async fn set_update_channel(channel: yerd_ipc::Channel, state: &DaemonState) -> Response {
    let value = from_ipc(channel).as_str().to_owned();
    let mut cfg_guard = state.config.lock().await;
    let mut new = cfg_guard.clone();
    new.update_channel.clone_from(&value);
    if let Err(e) = new.validate() {
        return internal(tr!(
            state.lang(),
            "daemon-update-config-invalid",
            error = e.to_string()
        ));
    }
    if let Err(e) = new.save(&state.config_path) {
        return internal(tr!(
            state.lang(),
            "daemon-update-config-save-failed",
            error = e.to_string()
        ));
    }
    *cfg_guard = new;
    tracing::info!(channel = %value, "set update channel");
    Response::Ok
}

/// True if `name` is a single normal path component - no separators, `..`, root,
/// or drive prefix - so joining it onto a directory can't escape that directory.
fn is_safe_filename(name: &str) -> bool {
    use std::path::Component;
    let mut comps = std::path::Path::new(name).components();
    matches!(
        (comps.next(), comps.next()),
        (Some(Component::Normal(_)), None)
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn channel_wire_mapping_round_trips() {
        assert_eq!(from_ipc(yerd_ipc::Channel::Stable), Channel::Stable);
        assert_eq!(from_ipc(yerd_ipc::Channel::Edge), Channel::Edge);
        assert_eq!(to_ipc(Channel::Stable), yerd_ipc::Channel::Stable);
        assert_eq!(to_ipc(Channel::Edge), yerd_ipc::Channel::Edge);
    }

    #[test]
    fn current_version_parses() {
        assert_ne!(current_version(), semver::Version::new(0, 0, 0));
    }

    #[test]
    fn manifest_to_releases_maps_and_drops_bad_entries() {
        use yerd_release_manifest::{AssetEntry, ReleaseEntry};
        let entry = |tag: &str, prerelease: bool, draft: bool| ReleaseEntry {
            tag_name: tag.to_owned(),
            prerelease,
            draft,
            body: Some("notes".to_owned()),
            assets: vec![AssetEntry {
                name: "a.deb".to_owned(),
                browser_download_url: "https://cdn.test/a.deb".to_owned(),
                size: 4,
            }],
        };

        // Valid stable is kept and mapped; an unparseable-tag rc is dropped.
        let out = manifest_to_releases(LatestManifest {
            schema: 1,
            stable: Some(entry("v2.0.5", false, false)),
            rc: Some(entry("not-semver", true, false)),
        });
        assert_eq!(out.len(), 1);
        let kept = out.first().unwrap();
        assert_eq!(kept.tag, "v2.0.5");
        assert_eq!(kept.version, semver::Version::parse("2.0.5").unwrap());
        assert!(!kept.prerelease);
        assert_eq!(kept.assets.len(), 1);
        assert_eq!(kept.notes.as_deref(), Some("notes"));

        // A draft entry (never emitted by the trusted producer) is dropped.
        let out = manifest_to_releases(LatestManifest {
            schema: 1,
            stable: Some(entry("v2.0.5", false, true)),
            rc: None,
        });
        assert!(out.is_empty());
    }

    #[test]
    fn safe_filename_accepts_plain_names_rejects_traversal() {
        assert!(is_safe_filename("Yerd_Linux_x86_64_v2-0-2.deb"));
        assert!(is_safe_filename("SHA256SUMS"));
        assert!(!is_safe_filename(""));
        assert!(!is_safe_filename("../evil"));
        assert!(!is_safe_filename("a/b"));
        assert!(!is_safe_filename("/etc/passwd"));
        assert!(!is_safe_filename(".."));
    }

    #[test]
    fn status_response_maps_decision_fields() {
        let decision = yerd_update::UpdateDecision {
            current: semver::Version::parse("2.0.0").unwrap(),
            latest_stable: Some(semver::Version::parse("2.0.5").unwrap()),
            latest_edge: Some(semver::Version::parse("2.1.0-rc.1").unwrap()),
            channel: Channel::Stable,
            target: Some(semver::Version::parse("2.0.5").unwrap()),
            available: true,
            ahead_of_stable: false,
        };
        match status_response(&decision, UpdateSource::Live, Some(1_719_445_200)) {
            Response::UpdateStatus {
                current,
                latest_stable,
                latest_edge,
                channel,
                available,
                target,
                ahead_of_stable,
                source,
                checked_at_epoch,
            } => {
                assert_eq!(current, "2.0.0");
                assert_eq!(latest_stable.as_deref(), Some("2.0.5"));
                assert_eq!(latest_edge.as_deref(), Some("2.1.0-rc.1"));
                assert_eq!(channel, yerd_ipc::Channel::Stable);
                assert!(available);
                assert_eq!(target.as_deref(), Some("2.0.5"));
                assert!(!ahead_of_stable);
                assert_eq!(source, UpdateSource::Live);
                assert_eq!(checked_at_epoch, Some(1_719_445_200));
            }
            other => panic!("expected UpdateStatus, got {other:?}"),
        }
    }

    #[test]
    fn snapshot_response_suppresses_stale_decision_after_version_drift() {
        let snap = UpdateSnapshot {
            checked_at: 1_719_445_200,
            current: "0.0.1".into(),
            latest_stable: Some("2.0.5".into()),
            latest_edge: Some("2.1.0-rc.1".into()),
            channel: yerd_ipc::Channel::Stable,
            available: true,
            target: Some("9.9.9".into()),
            ahead_of_stable: true,
        };
        match response_from_snapshot(&snap, yerd_ipc::Channel::Stable, UpdateSource::Cached) {
            Response::UpdateStatus {
                current,
                available,
                target,
                ahead_of_stable,
                latest_stable,
                checked_at_epoch,
                ..
            } => {
                assert_eq!(current, current_version().to_string());
                assert!(!available);
                assert_eq!(target, None);
                assert!(!ahead_of_stable);
                assert_eq!(latest_stable.as_deref(), Some("2.0.5"));
                assert_eq!(checked_at_epoch, Some(1_719_445_200));
            }
            other => panic!("expected UpdateStatus, got {other:?}"),
        }
    }

    #[test]
    fn snapshot_response_preserves_decision_when_version_matches() {
        let snap = UpdateSnapshot {
            checked_at: 1_719_445_200,
            current: current_version().to_string(),
            latest_stable: Some("99.0.0".into()),
            latest_edge: Some("99.0.0".into()),
            channel: yerd_ipc::Channel::Stable,
            available: true,
            target: Some("99.0.0".into()),
            ahead_of_stable: false,
        };
        match response_from_snapshot(&snap, yerd_ipc::Channel::Stable, UpdateSource::Cached) {
            Response::UpdateStatus {
                available, target, ..
            } => {
                assert!(available);
                assert_eq!(target.as_deref(), Some("99.0.0"));
            }
            other => panic!("expected UpdateStatus, got {other:?}"),
        }
    }

    #[test]
    fn snapshot_response_suppresses_stale_decision_after_channel_switch() {
        let snap = UpdateSnapshot {
            checked_at: 1_719_445_200,
            current: current_version().to_string(),
            latest_stable: Some("2.0.5".into()),
            latest_edge: Some("2.1.0-rc.1".into()),
            channel: yerd_ipc::Channel::Stable,
            available: true,
            target: Some("2.1.0-rc.1".into()),
            ahead_of_stable: true,
        };
        match response_from_snapshot(&snap, yerd_ipc::Channel::Edge, UpdateSource::Cached) {
            Response::UpdateStatus {
                channel,
                available,
                target,
                ahead_of_stable,
                latest_edge,
                checked_at_epoch,
                ..
            } => {
                assert_eq!(channel, yerd_ipc::Channel::Edge);
                assert!(!available);
                assert_eq!(target, None);
                assert!(!ahead_of_stable);
                assert_eq!(latest_edge.as_deref(), Some("2.1.0-rc.1"));
                assert_eq!(checked_at_epoch, Some(1_719_445_200));
            }
            other => panic!("expected UpdateStatus, got {other:?}"),
        }
    }
}
