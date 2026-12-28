//! `ClickHouse` install edge: list releases from GitHub's releases API, pick
//! this host's official build, download it unmodified from GitHub, check it
//! against the API's SHA-256 digest, and place it as `bin/clickhouse` with a
//! `bin/clickhouse-client` symlink beside it (the binary is multi-call and
//! dispatches on `argv[0]`).
//!
//! The decisions (release parsing, line selection, asset choice, tarball
//! member filter) are pure in [`yerd_services::clickhouse`]; this module only
//! does the I/O. Every request goes through the caller's [`Downloader`], which
//! the daemon builds with `crate::network::downloader`, so the outbound proxy
//! applies.
//!
//! Listing reads one API page, cached in [`ClickHouseFeedCache`] for
//! [`RELEASES_TTL`] with a stale fallback. A refill runs as a detached task
//! that every concurrent caller joins, so the parallel listing calls the GUI
//! makes cost one request, and a slow link still fills the cache after a caller
//! has stopped waiting. Install always fetches the page fresh.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::{watch, RwLock};
use yerd_platform::PlatformDirs;
use yerd_services::clickhouse::{self, ArtifactKind, ClickHouseDownload, Release, RELEASES_URL};
use yerd_services::{current_os_arch, mongodb, version, Arch, Os, ServiceError, ServiceVersion};
use yerd_supervise::{DownloadError, Downloader};

use crate::download::TempDownload;
use crate::service_install::{
    extract_msg, extract_tar_gz, fs_ctx, place_install, require_file, write_version_marker,
    InstallGuard,
};

const SERVICE_ID: &str = "clickhouse";

/// How long a fetched releases page is served without asking GitHub again.
pub const RELEASES_TTL: Duration = Duration::from_secs(15 * 60);

/// How long priming a macOS binary may take before the install gives up.
const PRIME_TIMEOUT: Duration = Duration::from_secs(180);

/// The outcome a refill shares with every caller waiting on it.
type RefillOutcome = Option<Result<(), FeedError>>;

/// Why the `ClickHouse` releases could not be listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeedError {
    /// GitHub refused the request with 403 or 429, its answer once the
    /// unauthenticated limit of 60 requests an hour is spent.
    RateLimited,
    /// The request or the parse failed for any other reason.
    Unreachable(String),
    /// No answer arrived within the caller's wait.
    Timeout,
}

/// The cached `ClickHouse` releases page and the one refill in flight.
///
/// Served while fresh, and as a stale fallback when a refill fails or is slow.
#[derive(Default)]
pub struct ClickHouseFeedCache {
    releases: RwLock<Option<(Instant, Vec<Release>)>>,
    refill: std::sync::Mutex<Option<watch::Receiver<RefillOutcome>>>,
}

impl ClickHouseFeedCache {
    /// An empty cache with no refill in flight.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The parsed releases page: the cached copy while it is younger than
/// [`RELEASES_TTL`], else the result of a shared refill awaited for at most
/// `wait`. A failed or slow refill falls back to the stale copy when there is
/// one. A refill outlives a caller that stops waiting and still fills the
/// cache.
///
/// # Errors
/// The refill's [`FeedError`], or [`FeedError::Timeout`] after `wait`, when
/// nothing is cached.
pub async fn releases(
    cache: Arc<ClickHouseFeedCache>,
    dl: Arc<dyn Downloader>,
    now: Instant,
    wait: Duration,
) -> Result<Vec<Release>, FeedError> {
    let cached = cache.releases.read().await.clone();
    if let Some((at, releases)) = &cached {
        if now.saturating_duration_since(*at) < RELEASES_TTL {
            return Ok(releases.clone());
        }
    }
    let mut rx = join_or_start_refill(&cache, dl, now);
    let outcome: Result<(), FeedError> =
        match tokio::time::timeout(wait, rx.wait_for(Option::is_some)).await {
            Ok(Ok(value)) => value.clone().unwrap_or_else(|| Err(ended_without_result())),
            Ok(Err(_)) => Err(ended_without_result()),
            Err(_) => Err(FeedError::Timeout),
        };
    let fresh = match outcome {
        Ok(()) => cache
            .releases
            .read()
            .await
            .as_ref()
            .map(|(_, releases)| releases.clone())
            .ok_or_else(ended_without_result),
        Err(e) => Err(e),
    };
    match (fresh, cached) {
        (Ok(releases), _) => Ok(releases),
        (Err(e), Some((_, stale))) => {
            tracing::debug!(error = ?e, "ClickHouse releases refresh failed, serving stale");
            Ok(stale)
        }
        (Err(e), None) => Err(e),
    }
}

/// Every `ClickHouse` version the picker offers on this host, ascending: the
/// newest patch of each LTS line and of the newest stable line.
///
/// # Errors
/// As [`releases`]; an unsupported host is [`FeedError::Unreachable`].
pub async fn available(
    cache: Arc<ClickHouseFeedCache>,
    dl: Arc<dyn Downloader>,
    now: Instant,
    wait: Duration,
) -> Result<Vec<ServiceVersion>, FeedError> {
    let (os, arch) = current_os_arch().map_err(|e| FeedError::Unreachable(e.to_string()))?;
    available_for(cache, dl, now, wait, (os, arch)).await
}

async fn available_for(
    cache: Arc<ClickHouseFeedCache>,
    dl: Arc<dyn Downloader>,
    now: Instant,
    wait: Duration,
    (os, arch): (Os, Arch),
) -> Result<Vec<ServiceVersion>, FeedError> {
    let releases = releases(cache, dl, now, wait).await?;
    Ok(clickhouse::offered_versions(&releases, os, arch))
}

fn ended_without_result() -> FeedError {
    FeedError::Unreachable("the releases refresh ended without a result".to_owned())
}

/// The receiver of the refill in flight, or of a new one spawned now.
fn join_or_start_refill(
    cache: &Arc<ClickHouseFeedCache>,
    dl: Arc<dyn Downloader>,
    now: Instant,
) -> watch::Receiver<RefillOutcome> {
    let mut slot = cache.refill.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(rx) = slot.as_ref() {
        return rx.clone();
    }
    let (tx, rx) = watch::channel(None);
    *slot = Some(rx.clone());
    drop(slot);
    let task_cache = Arc::clone(cache);
    let own = rx.clone();
    tokio::spawn(async move {
        let _clear = ClearRefillSlot {
            cache: Arc::clone(&task_cache),
            own,
        };
        let outcome = match fetch_releases(dl.as_ref()).await {
            Ok(releases) => {
                *task_cache.releases.write().await = Some((now, releases));
                Ok(())
            }
            Err(e) => Err(e),
        };
        let _ = tx.send(Some(outcome));
    });
    rx
}

/// Empties the refill slot when its task ends, however it ends, so the next
/// stale read starts a new refill.
struct ClearRefillSlot {
    cache: Arc<ClickHouseFeedCache>,
    own: watch::Receiver<RefillOutcome>,
}

impl Drop for ClearRefillSlot {
    fn drop(&mut self) {
        let mut slot = self
            .cache
            .refill
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if slot.as_ref().is_some_and(|rx| rx.same_channel(&self.own)) {
            *slot = None;
        }
    }
}

async fn fetch_releases(dl: &dyn Downloader) -> Result<Vec<Release>, FeedError> {
    let body = dl.download(RELEASES_URL).await.map_err(|e| classify(&e))?;
    clickhouse::parse_releases(&body).map_err(|e| FeedError::Unreachable(e.to_string()))
}

/// [`FeedError::RateLimited`] for a 403 or 429 answer, else
/// [`FeedError::Unreachable`]. [`DownloadError`] carries no status code, but
/// the daemon's downloader fails on a non-success status with reqwest's text,
/// `HTTP status client error (403 Forbidden) for url (...)`.
fn classify(e: &DownloadError) -> FeedError {
    match e {
        DownloadError::Transport { reason, .. }
            if reason.contains("(403 ") || reason.contains("(429 ") =>
        {
            FeedError::RateLimited
        }
        other => FeedError::Unreachable(other.to_string()),
    }
}

/// Makes a freshly downloaded macOS binary ready to run before it is placed.
///
/// The macOS build unpacks itself on its first run; doing that at install
/// keeps the first service start inside the readiness window.
#[async_trait::async_trait]
pub trait Primer: Send + Sync {
    /// Prime the executable at `binary`.
    ///
    /// # Errors
    /// A run that fails or does not finish in time.
    async fn prime(&self, binary: &Path) -> Result<(), ServiceError>;
}

/// The real [`Primer`]: runs `<binary> --version` once.
pub struct RunVersion;

#[async_trait::async_trait]
impl Primer for RunVersion {
    async fn prime(&self, binary: &Path) -> Result<(), ServiceError> {
        let what = binary.display().to_string();
        let run = tokio::process::Command::new(binary)
            .arg("--version")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(true)
            .status();
        match tokio::time::timeout(PRIME_TIMEOUT, run).await {
            Ok(Ok(status)) if status.success() => Ok(()),
            Ok(Ok(status)) => Err(extract_msg(
                &what,
                format!("first run exited with {status}"),
            )),
            Ok(Err(e)) => Err(extract_msg(&what, format!("first run failed: {e}"))),
            Err(_) => Err(extract_msg(
                &what,
                format!("first run took longer than {}s", PRIME_TIMEOUT.as_secs()),
            )),
        }
    }
}

/// Install `ClickHouse` `version` for `host` into
/// `data/services/clickhouse/<version>/`, replacing any previous install of it.
///
/// The releases page is fetched fresh (the listing cache is not used). The
/// download is verified against its digest, and a macOS binary is primed,
/// before anything is placed; any failure leaves no partial install. On
/// success the install lock is returned still held, as
/// [`crate::mongodb_install::install`] does.
///
/// # Errors
/// [`ServiceError::VersionUnavailable`] when the page has no offered build of
/// `version` for `host`, [`ServiceError::Integrity`] on a digest mismatch, and
/// download, priming or placement failures.
pub(crate) async fn install(
    version: &ServiceVersion,
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
    (os, arch): (Os, Arch),
    primer: &dyn Primer,
) -> Result<InstallGuard, ServiceError> {
    let page = dl.download(RELEASES_URL).await?;
    let releases = clickhouse::parse_releases(&page)?;
    let download = clickhouse::resolve(&releases, version, os, arch)?;
    let fetched = fetch_verified(dl, dirs, &download).await?;
    let payload = match download.kind {
        ArtifactKind::Binary => {
            Payload::Primed(prime_binary(dirs, version, fetched, primer).await?)
        }
        ArtifactKind::TarGz => Payload::Tarball(fetched),
    };

    let guard = crate::service_install::install_lock().await;
    let url = download.url.clone();
    let version = version.clone();
    let dirs = dirs.clone();
    tokio::task::spawn_blocking(move || {
        place(&guard, &version, &dirs, &payload, &download.url)?;
        drop(payload);
        Ok(guard)
    })
    .await
    .map_err(|e| extract_msg(&url, e.to_string()))?
}

/// Place `payload` as the install of `version`, holding `guard`. Runs on a
/// blocking thread: unpacking a tarball is synchronous file work.
fn place(
    guard: &InstallGuard,
    version: &ServiceVersion,
    dirs: &PlatformDirs,
    payload: &Payload,
    url: &str,
) -> Result<(), ServiceError> {
    place_install(guard, SERVICE_ID, version, dirs, |staging| {
        let bin = staging.join("bin");
        fs_ctx(std::fs::create_dir_all(&bin), &bin)?;
        match payload {
            Payload::Primed(prime) => {
                let target = bin.join("clickhouse");
                fs_ctx(std::fs::rename(prime.binary(), &target), &target)?;
            }
            Payload::Tarball(archive) => unpack(archive, staging, url)?,
        }
        link_client(&bin)?;
        require_file(staging, "bin/clickhouse", url)?;
        write_version_marker(staging)
    })
}

/// What [`install`] places: a primed macOS binary or a Linux tarball.
enum Payload {
    Primed(PrimeDir),
    Tarball(TempDownload),
}

/// Stream `download` into a temp file and check it against its published
/// digest, hashing on a blocking thread; a mismatch drops (and so removes)
/// the file.
async fn fetch_verified(
    dl: &dyn Downloader,
    dirs: &PlatformDirs,
    download: &ClickHouseDownload,
) -> Result<TempDownload, ServiceError> {
    let file = crate::download::fetch(
        dl,
        &crate::download::downloads_dir(dirs),
        &download.url,
        &crate::download::no_progress,
    )
    .await?;
    let path = file.path().to_path_buf();
    let got =
        tokio::task::spawn_blocking(move || fs_ctx(crate::download::sha256_file(&path), &path))
            .await
            .map_err(|e| extract_msg(&download.url, e.to_string()))??;
    mongodb::verify_sha256_hex(&got, &download.sha256, &download.url)?;
    Ok(file)
}

/// Sequence for unique prime dir names, so two installs of one version never
/// share a dir.
static PRIME_SEQ: AtomicU64 = AtomicU64::new(0);

/// A scratch dir under the service root holding the binary being primed,
/// removed when dropped whether or not the binary was placed.
struct PrimeDir {
    dir: PathBuf,
}

impl PrimeDir {
    fn binary(&self) -> PathBuf {
        self.dir.join("clickhouse")
    }
}

impl Drop for PrimeDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Move the verified binary into a fresh prime dir, make it executable and
/// prime it. The prime dir is on the same filesystem as the staging dir, so
/// placement is a rename.
async fn prime_binary(
    dirs: &PlatformDirs,
    version: &ServiceVersion,
    fetched: TempDownload,
    primer: &dyn Primer,
) -> Result<PrimeDir, ServiceError> {
    let root = version::service_root(dirs, SERVICE_ID);
    fs_ctx(std::fs::create_dir_all(&root), &root)?;
    let seq = PRIME_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = root.join(format!(".prime-{version}-{}-{seq}", std::process::id()));
    fs_ctx(std::fs::create_dir(&dir), &dir)?;
    let prime = PrimeDir { dir };
    let binary = prime.binary();
    fs_ctx(fetched.persist(&binary), &binary)?;
    make_executable(&binary)?;
    primer.prime(&binary).await?;
    Ok(prime)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), ServiceError> {
    use std::os::unix::fs::PermissionsExt;
    fs_ctx(
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)),
        path,
    )
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> Result<(), ServiceError> {
    Ok(())
}

/// Unpack only the server binary of a Linux tarball to `bin/clickhouse`.
fn unpack(archive: &TempDownload, staging: &Path, what: &str) -> Result<(), ServiceError> {
    let file = fs_ctx(archive.open(), archive.path())?;
    let map = |name: &Path| {
        name.to_str()
            .filter(|member| clickhouse::binary_member(member))
            .map(|_| PathBuf::from("bin/clickhouse"))
    };
    extract_tar_gz(file, staging, what, &map)
}

/// Link `bin/clickhouse-client` to the multi-call `clickhouse` beside it.
#[cfg(unix)]
fn link_client(bin: &Path) -> Result<(), ServiceError> {
    let link = bin.join("clickhouse-client");
    fs_ctx(std::os::unix::fs::symlink("clickhouse", &link), &link)
}

/// Off Unix there is no symlink to dispatch the client through.
#[cfg(not(unix))]
fn link_client(_bin: &Path) -> Result<(), ServiceError> {
    Err(ServiceError::Unsupported {
        service: SERVICE_ID.to_owned(),
        detail: "the ClickHouse client link needs a Unix host".into(),
    })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use std::collections::HashMap;
    use std::io::Write;
    use std::sync::atomic::AtomicUsize;
    use std::sync::Mutex;

    use yerd_services::clickhouse::DOWNLOAD_PREFIX;
    use yerd_services::s3::sigv4::sha256_hex;

    use super::*;

    const LTS: &str = "26.8.78.4";
    const MAC_ARM: &str = "clickhouse-macos-aarch64";

    fn asset_url(tag: &str, name: &str) -> String {
        format!("{DOWNLOAD_PREFIX}{tag}/{name}")
    }

    fn release_json(
        version: &str,
        channel: &str,
        assets: &[(String, Vec<u8>)],
    ) -> serde_json::Value {
        let tag = format!("v{version}-{channel}");
        let assets: Vec<serde_json::Value> = assets
            .iter()
            .map(|(name, body)| {
                serde_json::json!({
                    "name": name,
                    "browser_download_url": asset_url(&tag, name),
                    "digest": format!("sha256:{}", sha256_hex(body)),
                })
            })
            .collect();
        serde_json::json!({"tag_name": tag, "draft": false, "prerelease": false, "assets": assets})
    }

    fn tgz_name(version: &str) -> String {
        format!("clickhouse-common-static-{version}-amd64.tgz")
    }

    fn linux_tgz(version: &str) -> Vec<u8> {
        let root = format!("clickhouse-common-static-{version}");
        let mut builder = tar::Builder::new(Vec::new());
        for (name, body) in [
            (format!("{root}/usr/bin/clickhouse"), &b"server"[..]),
            (
                format!("{root}/usr/bin/clickhouse-extract-from-config"),
                &b"x"[..],
            ),
            (
                format!("{root}/usr/share/clickhouse/protos/a.proto"),
                &b"p"[..],
            ),
        ] {
            let mut header = tar::Header::new_gnu();
            header.set_size(body.len() as u64);
            header.set_mode(0o755);
            header.set_cksum();
            builder.append_data(&mut header, name, body).unwrap();
        }
        let tar = builder.into_inner().unwrap();
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(&tar).unwrap();
        gz.finish().unwrap()
    }

    #[derive(Default)]
    struct Routes(HashMap<String, Vec<u8>>);

    impl Routes {
        fn page(mut self, releases: &[serde_json::Value]) -> Self {
            self.0.insert(
                RELEASES_URL.to_owned(),
                serde_json::to_vec(&serde_json::Value::Array(releases.to_vec())).unwrap(),
            );
            self
        }

        fn file(mut self, tag: &str, name: &str, body: &[u8]) -> Self {
            self.0.insert(asset_url(tag, name), body.to_vec());
            self
        }
    }

    #[async_trait::async_trait]
    impl Downloader for Routes {
        async fn download(&self, url: &str) -> Result<Vec<u8>, DownloadError> {
            self.0
                .get(url)
                .cloned()
                .ok_or_else(|| DownloadError::Transport {
                    url: url.to_owned(),
                    reason: "no route".into(),
                })
        }
    }

    /// Serves one releases page and counts the requests, after an optional
    /// delay or once released through a gate.
    struct FeedDl {
        body: Option<Vec<u8>>,
        calls: AtomicUsize,
        delay: Duration,
        gate: Option<tokio::sync::Semaphore>,
    }

    impl FeedDl {
        fn serving(releases: &[serde_json::Value]) -> Self {
            Self {
                body: Some(
                    serde_json::to_vec(&serde_json::Value::Array(releases.to_vec())).unwrap(),
                ),
                calls: AtomicUsize::new(0),
                delay: Duration::ZERO,
                gate: None,
            }
        }

        fn failing() -> Self {
            Self {
                body: None,
                ..Self::serving(&[])
            }
        }

        fn calls(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }
    }

    #[async_trait::async_trait]
    impl Downloader for FeedDl {
        async fn download(&self, url: &str) -> Result<Vec<u8>, DownloadError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if let Some(gate) = &self.gate {
                let _permit = gate.acquire().await.unwrap();
            }
            tokio::time::sleep(self.delay).await;
            self.body.clone().ok_or_else(|| DownloadError::Transport {
                url: url.to_owned(),
                reason: "offline".into(),
            })
        }
    }

    struct PanicDl;

    #[async_trait::async_trait]
    impl Downloader for PanicDl {
        async fn download(&self, _url: &str) -> Result<Vec<u8>, DownloadError> {
            panic!("refill task dies before sending")
        }
    }

    #[derive(Default)]
    struct FakePrimer {
        seen: Mutex<Vec<PathBuf>>,
        fail: bool,
    }

    #[async_trait::async_trait]
    impl Primer for FakePrimer {
        async fn prime(&self, binary: &Path) -> Result<(), ServiceError> {
            self.seen.lock().unwrap().push(binary.to_path_buf());
            tokio::task::yield_now().await;
            if self.fail {
                return Err(extract_msg("prime", "boom".into()));
            }
            std::fs::write(binary, b"primed").unwrap();
            Ok(())
        }
    }

    fn dirs_in(root: &Path) -> PlatformDirs {
        crate::test_support::dirs_in(root)
    }

    fn ver(s: &str) -> ServiceVersion {
        s.parse().unwrap()
    }

    fn lts_routes(mac: &[u8], tgz: &[u8]) -> Routes {
        let tag = format!("v{LTS}-lts");
        Routes::default()
            .page(&[release_json(
                LTS,
                "lts",
                &[
                    (MAC_ARM.to_owned(), mac.to_vec()),
                    (tgz_name(LTS), tgz.to_vec()),
                ],
            )])
            .file(&tag, MAC_ARM, mac)
            .file(&tag, &tgz_name(LTS), tgz)
    }

    fn root_entries(dirs: &PlatformDirs) -> Vec<String> {
        match std::fs::read_dir(version::service_root(dirs, SERVICE_ID)) {
            Ok(rd) => rd
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    fn downloads_left(dirs: &PlatformDirs) -> usize {
        std::fs::read_dir(crate::download::downloads_dir(dirs)).map_or(0, Iterator::count)
    }

    const MAC_HOST: (Os, Arch) = (Os::Macos, Arch::Aarch64);
    const LINUX_HOST: (Os, Arch) = (Os::Linux, Arch::X86_64);

    #[tokio::test]
    async fn macos_install_primes_the_binary_and_links_the_client() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let dl = lts_routes(b"mach-o", &linux_tgz(LTS));
        let primer = FakePrimer::default();

        install(&ver(LTS), &dirs, &dl, MAC_HOST, &primer)
            .await
            .unwrap();

        let bin = version::install_dir(&dirs, SERVICE_ID, &ver(LTS)).join("bin");
        assert_eq!(std::fs::read(bin.join("clickhouse")).unwrap(), b"primed");
        assert_eq!(primer.seen.lock().unwrap().len(), 1);
        #[cfg(unix)]
        assert_eq!(
            std::fs::read_link(bin.join("clickhouse-client")).unwrap(),
            PathBuf::from("clickhouse")
        );
        assert_eq!(root_entries(&dirs), vec![LTS.to_owned()]);
        assert_eq!(downloads_left(&dirs), 0);
    }

    #[tokio::test]
    async fn linux_install_unpacks_only_the_server_binary() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let dl = lts_routes(b"mach-o", &linux_tgz(LTS));
        let primer = FakePrimer::default();

        install(&ver(LTS), &dirs, &dl, LINUX_HOST, &primer)
            .await
            .unwrap();

        let root = version::install_dir(&dirs, SERVICE_ID, &ver(LTS));
        assert_eq!(
            std::fs::read(root.join("bin/clickhouse")).unwrap(),
            b"server"
        );
        let mut names: Vec<String> = std::fs::read_dir(root.join("bin"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, vec!["clickhouse", "clickhouse-client"]);
        assert!(!root.join("usr").exists());
        assert!(primer.seen.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_digest_mismatch_installs_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let tag = format!("v{LTS}-lts");
        let dl = lts_routes(b"mach-o", b"tgz").file(&tag, MAC_ARM, b"tampered");

        let err = install(&ver(LTS), &dirs, &dl, MAC_HOST, &FakePrimer::default())
            .await
            .unwrap_err();

        assert!(matches!(err, ServiceError::Integrity { .. }), "{err:?}");
        assert!(root_entries(&dirs).is_empty());
        assert_eq!(downloads_left(&dirs), 0);
    }

    #[tokio::test]
    async fn a_failed_prime_installs_nothing_and_removes_the_prime_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let dl = lts_routes(b"mach-o", b"tgz");
        let primer = FakePrimer {
            fail: true,
            ..FakePrimer::default()
        };

        install(&ver(LTS), &dirs, &dl, MAC_HOST, &primer)
            .await
            .unwrap_err();

        assert_eq!(primer.seen.lock().unwrap().len(), 1);
        assert!(root_entries(&dirs).is_empty(), "{:?}", root_entries(&dirs));
        assert_eq!(downloads_left(&dirs), 0);
    }

    #[tokio::test]
    async fn an_unknown_version_is_unavailable() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let dl = lts_routes(b"mach-o", b"tgz");

        let err = install(
            &ver("26.8.1.1"),
            &dirs,
            &dl,
            MAC_HOST,
            &FakePrimer::default(),
        )
        .await
        .unwrap_err();

        assert!(
            matches!(err, ServiceError::VersionUnavailable { .. }),
            "{err:?}"
        );
    }

    #[tokio::test]
    async fn concurrent_installs_prime_in_distinct_dirs() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let dl = lts_routes(b"mach-o", b"tgz");
        let primer = FakePrimer::default();
        let version = ver(LTS);

        let (a, b) = tokio::join!(
            async {
                install(&version, &dirs, &dl, MAC_HOST, &primer)
                    .await
                    .map(drop)
            },
            async {
                install(&version, &dirs, &dl, MAC_HOST, &primer)
                    .await
                    .map(drop)
            }
        );
        a.unwrap();
        b.unwrap();

        let seen = primer.seen.lock().unwrap().clone();
        assert_eq!(seen.len(), 2);
        assert_ne!(seen[0].parent(), seen[1].parent());
        assert_eq!(root_entries(&dirs), vec![LTS.to_owned()]);
    }

    fn page() -> Vec<serde_json::Value> {
        vec![
            release_json(LTS, "lts", &[(MAC_ARM.to_owned(), b"a".to_vec())]),
            release_json(
                "26.11.2.5",
                "stable",
                &[(MAC_ARM.to_owned(), b"b".to_vec())],
            ),
        ]
    }

    fn arc(dl: &Arc<FeedDl>) -> Arc<dyn Downloader> {
        dl.clone()
    }

    #[tokio::test]
    async fn available_offers_the_lts_and_newest_stable_lines() {
        let cache = Arc::new(ClickHouseFeedCache::new());
        let dl = Arc::new(FeedDl::serving(&page()));
        let got = available_for(
            cache,
            arc(&dl),
            Instant::now(),
            Duration::from_secs(5),
            MAC_HOST,
        )
        .await
        .unwrap();
        assert_eq!(got, vec![ver("26.8.78.4"), ver("26.11.2.5")]);
    }

    #[tokio::test]
    async fn a_fresh_cache_answers_without_a_request_and_expires() {
        let cache = Arc::new(ClickHouseFeedCache::new());
        let dl = Arc::new(FeedDl::serving(&page()));
        let now = Instant::now();
        let wait = Duration::from_secs(5);

        releases(cache.clone(), arc(&dl), now, wait).await.unwrap();
        releases(cache.clone(), arc(&dl), now + Duration::from_secs(60), wait)
            .await
            .unwrap();
        assert_eq!(dl.calls(), 1);

        releases(
            cache.clone(),
            arc(&dl),
            now + RELEASES_TTL + Duration::from_secs(1),
            wait,
        )
        .await
        .unwrap();
        assert_eq!(dl.calls(), 2);
    }

    #[tokio::test]
    async fn a_failed_refresh_serves_the_stale_cache() {
        let cache = Arc::new(ClickHouseFeedCache::new());
        let now = Instant::now();
        let wait = Duration::from_secs(5);
        let online = Arc::new(FeedDl::serving(&page()));
        let first = releases(cache.clone(), arc(&online), now, wait)
            .await
            .unwrap();

        let offline = Arc::new(FeedDl::failing());
        let stale = releases(cache.clone(), arc(&offline), now + RELEASES_TTL * 2, wait)
            .await
            .unwrap();

        assert_eq!(stale, first);
        assert_eq!(offline.calls(), 1);
    }

    #[tokio::test]
    async fn no_cache_and_a_failure_is_an_error() {
        let cache = Arc::new(ClickHouseFeedCache::new());
        let dl = Arc::new(FeedDl::failing());
        let err = releases(cache, arc(&dl), Instant::now(), Duration::from_secs(5))
            .await
            .unwrap_err();
        assert!(matches!(err, FeedError::Unreachable(_)), "{err:?}");
    }

    #[test]
    fn rate_limits_are_classified_from_the_status_text() {
        let url = "https://api.github.com/repos/ClickHouse/ClickHouse/releases?per_page=100";
        let cases = [
            ("HTTP status client error (403 Forbidden) for url (https://api.github.com/x)", true),
            ("HTTP status client error (429 Too Many Requests) for url (https://api.github.com/x)", true),
            ("HTTP status client error (404 Not Found) for url (https://api.github.com/x)", false),
            ("HTTP status server error (500 Internal Server Error) for url (https://api.github.com/x)", false),
            ("error sending request for url (https://api.github.com/x): connection refused", false),
        ];
        for (reason, limited) in cases {
            let got = classify(&DownloadError::Transport {
                url: url.to_owned(),
                reason: reason.to_owned(),
            });
            assert_eq!(got == FeedError::RateLimited, limited, "{reason}");
            if !limited {
                assert!(matches!(got, FeedError::Unreachable(_)), "{reason}");
            }
        }
        assert!(matches!(
            classify(&DownloadError::Write {
                url: url.to_owned(),
                reason: "(403 ".to_owned(),
            }),
            FeedError::Unreachable(_)
        ));
    }

    #[tokio::test]
    async fn a_refill_that_dies_is_unreachable_and_frees_the_slot() {
        let cache = Arc::new(ClickHouseFeedCache::new());
        let err = releases(
            cache.clone(),
            Arc::new(PanicDl),
            Instant::now(),
            Duration::from_secs(5),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, FeedError::Unreachable(_)), "{err:?}");
        tokio::time::timeout(Duration::from_secs(5), async {
            while cache.refill.lock().unwrap().is_some() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn concurrent_callers_share_one_request() {
        let cache = Arc::new(ClickHouseFeedCache::new());
        let dl = Arc::new(FeedDl {
            delay: Duration::from_millis(50),
            ..FeedDl::serving(&page())
        });
        let now = Instant::now();
        let wait = Duration::from_secs(5);

        let (a, b) = tokio::join!(
            releases(cache.clone(), arc(&dl), now, wait),
            releases(cache.clone(), arc(&dl), now, wait)
        );

        assert_eq!(a.unwrap(), b.unwrap());
        assert_eq!(dl.calls(), 1);
    }

    #[tokio::test]
    async fn a_refill_outlives_a_caller_that_gave_up() {
        let cache = Arc::new(ClickHouseFeedCache::new());
        let dl = Arc::new(FeedDl {
            gate: Some(tokio::sync::Semaphore::new(0)),
            ..FeedDl::serving(&page())
        });
        let now = Instant::now();

        let err = releases(cache.clone(), arc(&dl), now, Duration::from_millis(20))
            .await
            .unwrap_err();
        assert_eq!(err, FeedError::Timeout);

        dl.gate.as_ref().unwrap().add_permits(1);
        tokio::time::timeout(Duration::from_secs(5), async {
            while cache.releases.read().await.is_none() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();

        let got = releases(cache.clone(), arc(&dl), now, Duration::from_millis(20))
            .await
            .unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(dl.calls(), 1);
    }
}
