//! Test-only helpers shared across daemon unit tests.
//!
//! The signed-`php.json` fetch path (`php_install::fetch_verified_listing`)
//! verifies a **prehashed** minisign signature, so tests that exercise install /
//! update / available-versions need a validly-signed manifest. `minisign-verify`
//! only verifies, so we generate a throwaway keypair and sign at runtime with
//! the `minisign` crate (dev-dependency), handing the generated public key to
//! the code under test.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::{Mutex, RwLock};

use yerd_core::{RouterConfig, SiteRouter, Tld};
use yerd_platform::PlatformDirs;

use crate::state::DaemonState;

/// A [`yerd_php::CommandRunner`] that never spawns anything and reports a
/// module list without FFI, so daemon unit tests never exec a fake install's
/// `bin/php`.
pub struct NoFfiRunner;

#[async_trait::async_trait]
impl yerd_php::CommandRunner for NoFfiRunner {
    async fn run(&self, _cmd: std::process::Command) -> std::io::Result<yerd_php::ProbeOutput> {
        Ok(yerd_php::ProbeOutput {
            status_ok: true,
            stdout: "[PHP Modules]\nCore\n".to_owned(),
            stderr: String::new(),
        })
    }
}

/// A fixed, login-only `/bin/sh` for site processes, so tests never resolve
/// the real user's shell.
pub fn test_shell() -> crate::site_processes::spawn::LaunchShell {
    crate::site_processes::spawn::LaunchShell {
        path: "/bin/sh".to_owned(),
        interactive: false,
    }
}

/// A [`yerd_platform::FakeProcessTable`] whose chosen groups survive even a
/// forced signal, for cleanup paths that cannot finish.
pub struct UnkillableTable {
    fake: yerd_platform::FakeProcessTable,
    unkillable: std::sync::Mutex<std::collections::HashSet<u32>>,
}

impl UnkillableTable {
    /// Wrap `fake` with no unkillable groups.
    pub fn wrap(fake: yerd_platform::FakeProcessTable) -> Self {
        Self {
            fake,
            unkillable: std::sync::Mutex::new(std::collections::HashSet::new()),
        }
    }

    /// Make the group `pgid` survive every signal (`true`), or let it follow
    /// the fake again (`false`).
    pub fn set_unkillable(&self, pgid: u32, unkillable: bool) {
        let mut set = self.unkillable.lock().unwrap();
        if unkillable {
            set.insert(pgid);
        } else {
            set.remove(&pgid);
        }
    }
}

impl std::ops::Deref for UnkillableTable {
    type Target = yerd_platform::FakeProcessTable;

    fn deref(&self) -> &Self::Target {
        &self.fake
    }
}

impl yerd_platform::ProcessTable for UnkillableTable {
    fn command_line(&self, pid: u32) -> Option<String> {
        self.fake.command_line(pid)
    }

    fn signal_group(&self, pid: u32, force: bool) {
        self.fake.signal_group(pid, force);
    }

    fn is_alive(&self, pid: u32) -> bool {
        self.fake.is_alive(pid)
    }

    fn group_alive(&self, pgid: u32) -> bool {
        self.unkillable.lock().unwrap().contains(&pgid) || self.fake.group_alive(pgid)
    }
}

/// A [`yerd_php::Downloader`] serving fixed bodies by exact URL. Any other URL
/// fails like an offline network.
#[derive(Default)]
pub struct UrlDl(pub std::collections::HashMap<String, Vec<u8>>);

impl UrlDl {
    /// A downloader serving `body` at `url`, in addition to what it already serves.
    #[must_use]
    pub fn with(mut self, url: &str, body: &str) -> Self {
        self.0.insert(url.to_owned(), body.as_bytes().to_vec());
        self
    }
}

#[async_trait::async_trait]
impl yerd_php::Downloader for UrlDl {
    async fn download(&self, url: &str) -> Result<Vec<u8>, yerd_php::DownloadError> {
        self.0
            .get(url)
            .cloned()
            .ok_or_else(|| yerd_php::DownloadError::Transport {
                url: url.to_owned(),
                reason: "offline".into(),
            })
    }
}

/// A `PostgreSQL` whose server is a script, for version changes through the
/// real install, start and save.
#[cfg(unix)]
pub struct FakePostgres {
    /// The port it is configured on.
    pub port: u16,
    marker: PathBuf,
}

#[cfg(unix)]
impl FakePostgres {
    /// Configures the service at `version`, on a free port and not running.
    pub async fn configure(state: &DaemonState, version: &str) -> Self {
        let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut cfg = state.config.lock().await;
        cfg.services.instances.insert(
            "postgres".to_owned(),
            yerd_config::ServiceInstance {
                version: Some(version.to_owned()),
                port: Some(port),
                ..Default::default()
            },
        );
        cfg.save(&state.config_path).unwrap();
        Self {
            port,
            marker: state.dirs.data.join("postgres-started"),
        }
    }

    /// Whether a server was ever started.
    pub fn started(&self) -> bool {
        self.marker.exists()
    }

    /// Downloads and changes to `version`, whose server runs the shell command
    /// `on_start` and then answers readiness checks
    /// until the change is done.
    pub async fn change_to(
        &self,
        state: &DaemonState,
        version: &str,
        on_start: &str,
    ) -> yerd_ipc::Response {
        let parsed: yerd_services::ServiceVersion = version.parse().unwrap();
        let datadir = yerd_services::version::datadir(
            &state.dirs,
            "postgres",
            yerd_services::DatadirScope::Major,
            &parsed,
        );
        std::fs::create_dir_all(&datadir).unwrap();
        std::fs::write(datadir.join("PG_VERSION"), parsed.major()).unwrap();

        let (os, arch) = yerd_services::current_os_arch().unwrap();
        let listing = format!(
            r#"{{"schema":1,"services":{{"postgres":{{"versions":[{{"version":"{version}","platforms":["{}"]}}]}}}}}}"#,
            yerd_services::platform_token(os, arch)
        );
        let server = format!(
            "#!/bin/sh\n{on_start}\ntouch '{}'\nexec sleep 30\n",
            self.marker.display()
        );
        let mut dl = UrlDl::default().with(&yerd_services::listing_url(), &listing);
        dl.0.insert(
            yerd_services::artifact_url("postgres", &parsed, os, arch),
            tar_gz_program("bin/postgres", server.as_bytes()),
        );
        let change = crate::services::change_service_version("postgres", version, state, &dl);
        tokio::select! {
            response = change => response,
            () = self.answer() => unreachable!(),
        }
    }

    async fn answer(&self) {
        use tokio::io::AsyncWriteExt as _;
        while !self.started() {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        let address = (std::net::Ipv4Addr::LOCALHOST, self.port);
        let listener = tokio::net::TcpListener::bind(address).await.unwrap();
        loop {
            let (mut client, _) = listener.accept().await.unwrap();
            let _ = client.write_all(b"R").await;
        }
    }
}

/// A `.tar.gz` holding the executable `name`.
#[cfg(unix)]
fn tar_gz_program(name: &str, body: &[u8]) -> Vec<u8> {
    let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    let mut builder = tar::Builder::new(gz);
    let mut header = tar::Header::new_gnu();
    header.set_size(body.len() as u64);
    header.set_mode(0o755);
    builder.append_data(&mut header, name, body).unwrap();
    builder.into_inner().unwrap().finish().unwrap()
}

/// A tempdir-rooted [`PlatformDirs`] for a daemon unit test - five short,
/// disjoint subdirectories, none of which need to exist on disk beforehand.
#[must_use]
pub fn dirs_in(tmp: &Path) -> PlatformDirs {
    PlatformDirs {
        config: tmp.join("c"),
        data: tmp.join("d"),
        state: tmp.join("s"),
        cache: tmp.join("ca"),
        runtime: tmp.join("r"),
    }
}

/// Seed `id`'s config, log and init-SQL files plus a `data/ibdata1` the way
/// macOS lays them out (`state` is `data`, so they share the service root
/// with the version dirs). Returns the `ibdata1` path.
pub fn seed_macos_service_files(dirs: &PlatformDirs, id: &str) -> PathBuf {
    let mac = PlatformDirs {
        state: dirs.data.clone(),
        ..dirs.clone()
    };
    let files = [
        yerd_services::version::config_path(&mac, id),
        yerd_services::version::log_path(&mac, id),
        yerd_services::version::init_file_path(&mac, id),
    ];
    for file in files {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, b"x").unwrap();
    }
    let ibdata = yerd_services::version::service_root(&mac, id)
        .join("data")
        .join("ibdata1");
    std::fs::create_dir_all(ibdata.parent().unwrap()).unwrap();
    std::fs::write(&ibdata, b"rows").unwrap();
    ibdata
}

/// Lay down a fake bundled PHP-FPM binary so `discover_bundled` reports
/// `version` as installed.
pub fn fake_php(dirs: &PlatformDirs, version: &str) {
    let sbin = dirs
        .data
        .join("php")
        .join(format!("php-{version}"))
        .join("sbin");
    std::fs::create_dir_all(&sbin).unwrap();
    std::fs::write(sbin.join("php-fpm"), b"x").unwrap();
}

/// A fully-populated [`DaemonState`] for a daemon unit test: an empty router,
/// a fresh `PhpManager` over `dirs_in(tmp)`, and every other field at its
/// harmless default (no mail listening, no tunnels, an empty `wordpress_sites`
/// cache, `wordpress_login_prepend_script: None`). A test that needs a
/// non-default value mutates the returned `DaemonState` directly - every
/// field is `pub` within the crate - rather than this function growing an
/// ever-longer parameter list for every caller's one differing field.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn state_in(tmp: &Path) -> DaemonState {
    let dirs = dirs_in(tmp);
    let router = SiteRouter::new(RouterConfig::with_tld(Tld::new("test").unwrap()));
    let ca_path = dirs.data.join("ca.cert.pem");
    let insights_root = crate::insights::Insights::store_root(&dirs.state);
    let php_manager = php_manager_in(&dirs);
    DaemonState {
        config: Mutex::new(yerd_config::Config::default()),
        router: Arc::new(RwLock::new(router)),
        config_path: dirs.config.join("yerd.toml"),
        dirs: dirs.clone(),
        dns_addr: "127.0.0.1:1053".parse().unwrap(),
        ca_path,
        ca_fingerprint: yerd_platform::CaFingerprint::new([0u8; 32]),
        php_ca_bundle: None,
        php_updates: RwLock::new(std::collections::HashMap::new()),
        node_updates: RwLock::new(std::collections::BTreeMap::new()),
        node_update_count: std::sync::atomic::AtomicU32::new(0),
        tool_updates: RwLock::new(std::collections::BTreeMap::new()),
        tool_update_ids: RwLock::new(std::collections::BTreeSet::new()),
        service_releases: RwLock::new(std::collections::BTreeMap::new()),
        service_update_lock: tokio::sync::Mutex::new(()),
        tools_checked_at: std::sync::atomic::AtomicU64::new(0),
        tool_generation: std::sync::atomic::AtomicU64::new(0),
        release_notes_cache: RwLock::new(None),
        contributors_cache: RwLock::new(None),
        clickhouse_feed: std::sync::Arc::new(crate::clickhouse_install::ClickHouseFeedCache::new()),
        yerd_update: RwLock::new(Vec::new()),
        update_snapshot: RwLock::new(None),
        php_manager,
        service_manager: Arc::new(Mutex::new(crate::services::new_manager(dirs))),
        mail_store: Arc::new(yerd_mail::Store::open(tmp.join("mail")).unwrap()),
        mail: crate::state::MailRuntime { listening: false },
        http: yerd_ipc::PortStatus {
            requested: 80,
            bound: 8080,
            fell_back: true,
        },
        https: yerd_ipc::PortStatus {
            requested: 443,
            bound: 8443,
            fell_back: true,
        },
        redirect_https_port: Arc::new(std::sync::atomic::AtomicU16::new(8443)),
        symlink_protection: Arc::new(std::sync::atomic::AtomicBool::new(true)),
        language: yerd_i18n::LanguageCell::default(),
        web_unbound: None,
        dns_unbound: None,
        boot_id: 1,
        started_at: std::time::Instant::now(),
        shutdown_tx: tokio::sync::watch::channel(false).0,
        restart_requested: std::sync::atomic::AtomicBool::new(false),
        detect_cache: Arc::new(crate::detect_cache::DetectCache::new()),
        ffi_cache: Arc::new(crate::ffi_cache::FfiCache::new(Arc::new(NoFfiRunner))),
        libvips_probe: Arc::new(yerd_platform::FakeLibvipsProbe { found: None }),
        import_fs: Arc::new(yerd_platform::FakeImportFs::default()),
        resolver: Arc::new(yerd_platform::FakeResolverInstaller {
            installed: std::collections::BTreeSet::from(["test".to_owned()]),
            lookup: Some(vec![std::net::IpAddr::from([127, 0, 0, 1])]),
            ..yerd_platform::FakeResolverInstaller::default()
        }),
        dns_pending_tld: yerd_dns::PendingTld::default(),
        tld_lookup_in_flight: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        network: crate::network::NetworkRuntime::new(
            Arc::new(yerd_platform::FakeSystemProxySource::default()),
            false,
            crate::network::no_env,
            Arc::new(|| Box::pin(async { None })),
        ),
        watch_dirty: tokio::sync::Notify::new(),
        config_unsaved: std::sync::atomic::AtomicBool::new(false),
        dumps: Arc::new(crate::dump_server::DumpStore::new()),
        insights: Arc::new(crate::insights::Insights::new(
            yerd_insights::Store::new(insights_root),
            1,
            &yerd_config::Config::default(),
        )),
        shim_reconcile: Mutex::new(()),
        tunnel_manager: Arc::new(Mutex::new(crate::tunnel::new_manager())),
        site_processes: Arc::new(crate::site_processes::new_registry(test_shell())),
        cloudflared_resolution: RwLock::new(None),
        tunnel_origin_port: None,
        tunnel_routes: Arc::new(RwLock::new(std::collections::HashMap::new())),
        tunnel_routes_rebuild: Mutex::new(()),
        share_warnings: Mutex::new(std::collections::HashMap::new()),
        named_stop_epoch: std::sync::atomic::AtomicU64::new(0),
        tunnel_metrics_addr: Arc::new(crate::tunnel::pick_metrics_addr),
        tool_mutate: Mutex::new(()),
        tunnel_mutate: Mutex::new(()),
        zrok_mutate: Mutex::new(()),
        php_mutate: Mutex::new(()),
        php_settings_mutate: Mutex::new(()),
        jobs: crate::jobs::JobRegistry::default(),
        worktrees: crate::worktree::fakes::manager(Arc::default(), Arc::default()),
        db_ops: crate::db_admin::DbOpLocks::default(),
        reserved_names: Mutex::new(std::collections::HashSet::new()),
        project_file_mutate: Mutex::new(()),
        url_sync: Mutex::new(()),
        wordpress_versions: RwLock::new(None),
        wordpress_login_tokens: Arc::new(crate::wordpress_login::LoginTokenRegistry::new()),
        wordpress_login_prepend_script: None,
        wordpress_sites: Arc::new(RwLock::new(std::collections::HashMap::new())),
        laravel_sites: Arc::new(RwLock::new(std::collections::HashMap::new())),
        framework_sites: Arc::new(RwLock::new(std::collections::HashMap::new())),
        app_ports: Arc::new(RwLock::new(std::collections::HashMap::new())),
        favourite_sites: RwLock::new(std::collections::BTreeSet::new()),
        site_added: RwLock::new(yerd_config::AddedSection::default()),
        worktree_sites: RwLock::default(),
        lan_ip: None,
        lan_mode: false,
        lan_setup_bound: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        remote_setup_code: tokio::sync::Mutex::new(None),
        lan_setup_script_sha256: tokio::sync::Mutex::new(None),
        lan_listeners: crate::lan_sites::LanListeners::default(),
    }
}

fn php_manager_in(dirs: &PlatformDirs) -> Arc<Mutex<crate::backend_resolver::DaemonPhpManager>> {
    Arc::new(Mutex::new(yerd_php::PhpManager::new(
        yerd_php::TokioProcessSpawner,
        yerd_php::SystemClock,
        yerd_php::io::FastCgiProbe,
        dirs.clone(),
        yerd_platform::ActivePortBinder::new(),
        std::process::id(),
        std::collections::BTreeMap::new(),
    )))
}

/// A `php.json` body plus its detached minisign signature and the public key it
/// was signed with. Feed `public_key` to `fetch_verified_listing`, and serve
/// `manifest` / `minisig` from a fake `Downloader`.
pub struct SignedManifest {
    /// Base64 public-key line accepted by `yerd_update::verify_minisign`.
    pub public_key: String,
    /// The `php.json` body.
    pub manifest: String,
    /// The detached `php.json.minisig` file contents.
    pub minisig: String,
}

/// Sign `manifest` with a freshly generated keypair (prehashed, as yerd
/// requires) and return it with its signature and public key. Panics on any
/// crypto error - test-only.
///
/// Before returning, the signature is re-checked with the **production**
/// `verify_minisign` so that if the signing crate ever stops producing a
/// prehashed/non-legacy signature this fails loudly here, rather than turning
/// every downstream test red for an opaque reason.
#[must_use]
pub fn sign_manifest(manifest: &str) -> SignedManifest {
    let kp = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
    let sig_box = minisign::sign(
        Some(&kp.pk),
        &kp.sk,
        std::io::Cursor::new(manifest.as_bytes()),
        Some("test manifest"),
        Some("yerd test"),
    )
    .unwrap();
    let out = SignedManifest {
        public_key: kp.pk.to_base64(),
        manifest: manifest.to_owned(),
        minisig: sig_box.into_string(),
    };
    yerd_update::verify_minisign(&out.public_key, &out.minisig, out.manifest.as_bytes())
        .expect("freshly signed manifest must verify with the production verifier");
    out
}

/// Sign two manifest bodies with a **single** freshly generated keypair, so both
/// share one public key - mirroring production, where `php.json` and
/// `php-legacy.json` are signed with the same embedded key. Returns the two
/// [`SignedManifest`]s (their `public_key` fields are identical).
#[must_use]
pub fn sign_manifest_pair(first: &str, second: &str) -> (SignedManifest, SignedManifest) {
    let kp = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
    let public_key = kp.pk.to_base64();
    let sign_one = |body: &str| {
        let sig_box = minisign::sign(
            Some(&kp.pk),
            &kp.sk,
            std::io::Cursor::new(body.as_bytes()),
            Some("test manifest"),
            Some("yerd test"),
        )
        .unwrap();
        let out = SignedManifest {
            public_key: public_key.clone(),
            manifest: body.to_owned(),
            minisig: sig_box.into_string(),
        };
        yerd_update::verify_minisign(&out.public_key, &out.minisig, out.manifest.as_bytes())
            .expect("freshly signed manifest must verify with the production verifier");
        out
    };
    (sign_one(first), sign_one(second))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_through_production_verifier() {
        let s = sign_manifest(r#"{"schema":1,"builds":[]}"#);
        assert!(
            yerd_update::verify_minisign(&s.public_key, &s.minisig, s.manifest.as_bytes()).is_ok()
        );
        assert!(yerd_update::verify_minisign(&s.public_key, &s.minisig, b"tampered").is_err());
    }
}
