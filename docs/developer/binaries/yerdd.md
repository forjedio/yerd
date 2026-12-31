# yerdd (daemon)

`yerdd` is Yerd's **unprivileged, long-running daemon**. It is the process that actually serves HTTP/HTTPS, answers DNS for the local TLD, supervises PHP-FPM pools and database/cache services, owns the local certificate authority, and exposes the IPC socket that the [`yerd` CLI](./yerd) and the [desktop app](../gui) drive.

The crate is deliberately **thin orchestration**: nearly all real logic lives in the libraries (`yerd-core`, `yerd-config`, `yerd-tls`, `yerd-dns`, `yerd-proxy`, `yerd-supervise`, `yerd-php`, `yerd-services`, `yerd-doctor`, `yerd-platform`, `yerd-ipc`). `yerdd` wires them together - it loads config, builds the router, binds sockets, spawns the subsystem tasks (proxy, DNS, PHP-FPM pools, database/cache services), dispatches IPC requests, and handles process lifecycle. For anything that requires elevated privileges (trust-store install, resolver config, privileged-port redirect) it does **not** elevate itself; it shells out to [`yerd-helper`](./yerd-helper) through the [`yerd-platform`](../crates/yerd-platform) layer.

For the user-facing operational view of the daemon, see [The Daemon](../../guide/daemon). For the request/response contract this binary serves, see the [IPC Protocol](../ipc-protocol).

::: info Source
[`bin/yerdd`](https://github.com/forjedio/yerd/tree/main/bin/yerdd) on GitHub. The crate is published as both a binary (`src/main.rs`) and a library (`src/lib.rs`) - the lib shim exists only so the integration tests under `tests/` can reach internal entry points like `bring_up_with_dirs` and `run_with_daemon`.
:::

## Process model at a glance

```mermaid
flowchart TD
    BU["startup::bring_up (yerdd, one per user, single-instance)<br>InstanceLock (flock yerd.lock), load config, load/gen CA<br>build SiteRouter (parked scan + linked), bind HTTP/HTTPS/DNS<br>PhpManager, DaemonCertStore, IPC listener, DaemonState"]
    BU -->|"run_with_daemon spawns tasks, all watching one shutdown channel"| DNS
    BU --> PROXY
    BU --> IPC
    BU --> UPD
    BU --> WATCH

    DNS["DNS task (yerd-dns)"]
    PROXY["proxy task (yerd-proxy)"]
    IPC["IPC task (ipc_server)"]
    UPD["update-check task (PHP every 12h; Yerd self-update wall-clock-gated at 4h)"]
    WATCH["fs-watch task (re-scan parked roots on change)"]

    PROXY -->|"resolves backends,<br/>ensure() FPM pools"| HELPER
    DNS --> HELPER
    HELPER["privileged work<br/>yerd-helper via yerd-platform<br/>never in-process"]
```

## CLI surface

The daemon has a single subcommand, `serve`, which also runs when no subcommand is given (`src/args.rs`):

```rust
#[derive(clap::Subcommand, Debug)]
pub enum Command {
    /// Run the daemon in the foreground.
    Serve(ServeArgs),
}

#[derive(clap::Args, Debug, Default)]
pub struct ServeArgs {
    /// Increase log verbosity. `-v` → debug, `-vv` → trace.
    #[arg(short, long, action = clap::ArgAction::Count)]
    pub verbose: u8,
    /// Override the config file location.
    #[arg(short, long)]
    pub config: Option<PathBuf>,
}
```

| Flag | Effect |
| --- | --- |
| _(no subcommand)_ | Equivalent to `serve` with defaults. |
| `serve` | Run the daemon in the foreground. |
| `-v` / `-vv` | Raise the log level to `DEBUG` / `TRACE` (see [tracing](#tracing-init)). |
| `-c, --config <PATH>` | Override the config file path. Defaults to `<config-dir>/yerd.toml`. |

`yerdd` runs in the **foreground** - process supervision (launchd/systemd, or the desktop app's spawn) is the caller's responsibility. It does not daemonize itself.

## Entry point and exit codes

`main.rs` parses args, installs tracing, builds a multi-threaded tokio runtime, and blocks on `run(args)`. The result is an `Outcome`:

```rust
pub enum Outcome {
    Exit,    // normal shutdown - process should exit
    Restart, // re-exec the binary in place (same PID)
}
```

`Outcome::Restart` is produced by a `RestartDaemon` IPC request. `main` drops the runtime first (joining worker threads so no residual fd survives), then `restart_in_place()` re-execs the binary with the original argv via `CommandExt::exec` on Unix. On non-Unix the daemon refuses `RestartDaemon`, so `Restart` is unreachable there.

Errors are translated to **sysexits-style** exit codes by `error::exit_code` (`src/error.rs`):

| Code | Meaning | `DaemonError` variants |
| --- | --- | --- |
| `0` | Clean shutdown | - |
| `70` | `EX_SOFTWARE` (fallback) | DNS, Proxy, PHP, IPC, runtime-build failures |
| `71` | `EX_OSERR` | `Platform`, `Tls` |
| `74` | `EX_IOERR` | `Io` |
| `75` | `EX_TEMPFAIL` | `AlreadyRunning` (another instance holds the lock) |
| `78` | `EX_CONFIG` | `Config`, `Core` |

`DaemonError` is `#[non_exhaustive]` and uses `thiserror` with `#[from]` conversions for every library error type, so any subsystem failure funnels into one daemon error and one exit code.

## Module map

The daemon's modules (`src/lib.rs` re-exports each as `pub mod`):

| Module | Responsibility |
| --- | --- |
| `args` | clap-derived CLI surface (`serve`, `-v`, `--config`). |
| `startup` | Bring-up pipeline: dirs, config, CA, router, socket binds, `DaemonState`. |
| `state` | `DaemonState` - the shared config + router + lifecycle channel. |
| `ipc_server` | IPC accept loop and per-request dispatch. |
| `cert_store` | `DaemonCertStore` - per-SNI leaf issuance/cache for the proxy. |
| `codeigniter_url_sync` | Keeps an active `app.baseURL` in a `CodeIgniter` 4 site's `.env` in sync with its HTTPS toggle and primary domain. Left unchanged when the primary domain routes to a different site (a shadowed apex). |
| `backend_resolver` | `DaemonBackendResolver` - routes a `Site` to a live FPM pool. |
| `detect_cache` | `DetectCache` - memoises web-root detection per project, keyed on a freshness stamp. |
| `fs_watch` | Debounced filesystem watcher that re-scans parked roots as projects appear/change. |
| `mutate` | Pure, I/O-free config-mutation logic (`Park`/`Link`/`SetPhp`/… plus the four domain mutations, the proxy and routing rules, and the per-version PHP pool settings). |
| `site_domains` | Infallible, collision-resolving router builder (`build`) plus `collisions`, which reports the losing side of each domain clash (surfaced as `StatusReport.shadows`). Resolves domains for whole-host proxies as well as sites - every site is considered before any proxy. |
| `php_install` | Download + unpack prebuilt PHP builds; `reqwest` downloader. |
| `php_updates` | PHP update poller + cache (notify-only). |
| `node_updates` | Node update poller + cache (notify-only): newest patch per major, per-release updates for `ListNode`, and the `Status` count. |
| `public_url` | Site URLs mirroring the GUI's `siteUrl` (scheme, host, and the bound port on an unredirected rootless fallback): `site_url` for values written into projects, and `browser_url` for job-log links, which switches to the `http://localhost/~{host}` fallback when `.test` names don't resolve. |
| `self_update` | Yerd self-update poller: fetches the GitHub Releases API, decides via the pure `yerd-update` crate, and persists a snapshot (`checked_at` + decision) both to disk and in `DaemonState` (notify-only). |
| `dump_server` | Loopback TCP server reading newline-delimited JSON dump frames from the native `yerd-dump` extension into a bounded ring buffer (the Live feed); serves the ring to the GUI over IPC (`ListDumps`/`DumpsStatus`/…) and hands protocol-2 frames to the Insights aggregator. See [Insights wiring](#insights-wiring-insights-rs). |
| `insights` | Insights wiring: the shared `Insights` state (aggregator, store, proxy request tap), the startup load, the drain and tick tasks, and the `Insights*` IPC handlers. All behaviour lives in [`yerd-insights`](../crates/yerd-insights) and `yerd-proxy`'s tap. See [Insights wiring](#insights-wiring-insights-rs). |
| `ext_install` | Downloads + SHA-256-verifies native PHP extension `.so`s per installed PHP version (from the `forjedio/yerd-php-ext` releases) into `{data}/php-ext/php-<ver>/`. An `ExtSpec` abstraction drives one fetch loop for **both** `yerd-dump` (`DUMP_SPEC`, gated on dumps) and `pcov` (`PCOV_SPEC`, ungated) - two manifests, one release. `ensure_for_installed` returns the PHP versions whose `yerd-dump.so` was replaced, so the caller restarts only those pools. |
| `tools` | Dev-tool installers (Composer, Node, Bun, pnpm, the Laravel installer, WP-CLI, cloudflared, ngrok, zrok, rustup, Go, and the official Laravel CLI in `laravel_cli.rs`, which New site runs for Laravel Rust and Go and which gets no `{data}/bin` shim): download/build + verify into `{data}/tools/<id>/` and reconcile their `{data}/bin` shims. See [Dev-tool installers](../dev-tools). |
| `create_site` | Site-scaffolding job bodies for the GUI wizards (`laravel.rs`, `wordpress.rs`, `laravel_rust.rs` for `laravel new --rust` and `laravel_go.rs` for `laravel new --go`, both with the managed Laravel CLI from `tools/laravel_cli.rs`, and `composer_project.rs` for the CodeIgniter/CakePHP/Slim `composer create-project` templates) - see [WordPress support](#wordpress-support) below. |
| `wordpress_detect` | Narrow marker-file check for whether a site is a `WordPress` install (`wp-config.php`/`wp-load.php`). |
| `wordpress_login` | One-click `WordPress` admin login: token registry + the `auto_prepend_file` bootstrap script. |
| `wordpress_url_sync` | Keeps a `WordPress` site's own `siteurl`/`home` options in sync with its HTTP/HTTPS toggle. |
| `wordpress_users` | Lists a `WordPress` site's administrator accounts (`wp user list`) for the login-as-user picker. |
| `wordpress_versions` | Cached `WordPress` core-version list for the create-site wizard's version dropdown. |
| `services` | Service-instance lifecycle over IPC: add/remove/start/stop/restart, port and autostart changes, and the free-form [configuration overrides](../crates/yerd-services#configuration-overrides) (`SetServiceOverrides` / `ServiceOverrides`). |
| `service_install` | Download + unpack prebuilt service builds per engine and version. |
| `db_admin` | SQL database administration (`ListDatabases`, `CreateDatabase`, `DropDatabase`, backup/restore with `.sql.gz`, and the import and snapshot jobs). |
| `project_file` | `.yerd.toml` project files: the `ProjectConfigDraft` / `ExportProjectConfig` replies, the `ApplyProjectConfig` job, and the `sync` hook that records changes in `.yerd.local.toml`. See [Project files](#project-files-yerd-toml). |
| `jobs` | The background-job registry behind `JobStarted` / `JobStatus` (site creation, streamed installs). A job can be private, which `AgentJobStatus` reports as unknown. |
| `tinker` | `RunTinker`: runs a snippet through `php artisan tinker` as a private job, with the code on stdin and a fixed `--execute` driver that prints the last expression's value. |
| `lan_setup` | The one-time LAN remote-device bootstrap endpoint (serves the public CA + installer script). |
| `laravel_detect` | Narrow marker-file check for whether a site is a Laravel app (`artisan`), gating per-site Reverb instances. |
| `ansi` | ANSI stripping for captured subprocess output. |
| `secure_fs` | Filesystem hardening (`0o700` dirs, `0o600` secrets). |
| `signals` | Unified shutdown future (SIGTERM + Ctrl-C). |
| `single_instance` | `InstanceLock` - exclusive `flock` so only one daemon runs. |
| `tracing_init` | Idempotent tracing-subscriber install. |
| `error` | `DaemonError` + sysexits exit-code mapping. |

## Startup (`startup.rs`)

`bring_up(args)` resolves the per-user [`PlatformDirs`](../crates/yerd-platform) via `ActivePaths::new().resolve()`, computes the config path (`--config` override, else `<config>/yerd.toml`), loads the config, and delegates to `bring_up_with_dirs`. The latter is the shared pipeline used by both production and the lifecycle tests (which inject a `tempfile`-rooted `PlatformDirs`), and it runs in this order:

1. **Single-instance lock** - `InstanceLock::acquire(&dirs)` (see below).
2. **PHP discovery** - `yerd_php::discover_bundled(&dirs)` finds installed builds under the data dir, producing a `BTreeMap<PhpVersion, PathBuf>`. An empty map is a warning, not an error.
3. **CA load-or-generate** - `load_or_generate_ca`. If `ca.cert.pem` + `ca.key.pem` exist they are re-loaded and their modes re-asserted (`0o644` cert, `0o600` key); otherwise a fresh `CertAuthority` ("Yerd Local CA", ~10-year validity) is generated and persisted. The CA path and SHA-256 fingerprint are captured **before** the CA is moved into the cert store, because `yerd elevate trust` needs both.
4. **Router build** - `build_router(&config, &dirs, &detect_cache)`: `scan_sites` walks every parked root for child directories, then appends explicitly linked sites. The result becomes a `SharedRouter` (`Arc<RwLock<SiteRouter>>`). A shared `DetectCache` (`Arc`) is created just before this and threaded into the build so the mutation path and the filesystem watcher reuse cached web-root detection.
5. **Port binding** - `ActivePortBinder::bind_pair((http, https), (8080, 8443))`. If `80`/`443` need elevation, the daemon falls back to `8080`/`8443` and logs a warning. The std listeners are converted to non-blocking tokio listeners. The bound HTTPS port also seeds `DaemonState::redirect_https_port` - see [the run loop](#the-run-loop-lib-rs) for how that value can later change live, without a restart.
6. **PhpManager** - constructed with `TokioProcessSpawner`, `SystemClock`, `FastCgiProbe`, the dirs, a port binder, the **daemon PID** as `instance_id` (disambiguates concurrent daemons), and the discovered binaries. Global ini settings from `config.php.settings` are seeded so the first pool start renders the user's values.
7. **IPC listener** - `build_ipc_listener` (Unix socket `runtime/yerd.sock` on Unix, named pipe `yerd-<pid>` on Windows).
8. **DNS bind** - `yerd_dns::Bound::bind(127.0.0.1:<dns_port>)`. A **fixed** port is required so an installed resolver config (`DNS=127.0.0.1:<port>`) survives restarts; `dns_port = 0` requests an ephemeral port (dev/tests only), read back via `Bound::local_addr`.
9. **Mail-capture store + listener** (the Email Capture feature). A `yerd_mail::Store` is opened over `{data}/mail` **unconditionally** - so already-captured mail stays listable even when capture is off - and is a hard error if it can't open. The SMTP listener is then bound via `yerd_mail::bind(mail_port)` **only when `config.mail.enabled`**; a bind failure (e.g. the port is busy) is logged and degrades to not-listening (`mail_listener = None`) rather than aborting the daemon. The resulting `mail_listening` flag is recorded on `DaemonState` and surfaced by `Status`.
10. **Dump-extension wiring.** Before the manager is shared, `php_manager.set_dump_ext(..)` is called so any pool with a matching `yerd-dump.so` under `{data}/php-ext/php-<ver>/` starts with `-d extension=<so>` plus two ini defines: `yerd_dump.state_path={state}/dumps/state.json` and `yerd_dump.protocol=2` (`PROTOCOL_INI` / `PROTOCOL_VERSION` from `yerd_insights::pure::contract`). The protocol define puts a current extension in trace mode, where it never reads the state file and arms a request only when the proxy sends `YERD_TRACE_ID` ([contract C1](../crates/yerd-insights#c1-mode-selection-ini-set-by-yerd)). An older extension does not know the directive (PHP ignores unknown `-d` keys) and keeps reading `state.json`. The `.so` itself is fetched on demand (see [the run loop](#the-run-loop-lib-rs) / `ext_install`).
11. **DaemonState assembly** - everything the running tasks share (next section), including the `DumpStore` (the ring + rebind signal), the `Insights` state (built over a `yerd_insights::Store` rooted at `{state}/insights`, with a random boot nonce for request ids and a tap seeded from `[insights] sites` and `[dumps]`), and the mail store/runtime flag. After assembly, `state.json` is written from the persisted `[dumps]` config (best-effort). Its `enabled` is always `false` (see [Insights wiring](#insights-wiring-insights-rs)).

### Site discovery: `scan_sites` / `build_routing`

`scan_sites` reads each `cfg.parked.paths` root and turns each non-hidden child **directory** into a parked `Site`. Candidates are gathered root-major (roots in their stored, lexicographic order, folders sorted within each root) and named by `assign_parked_names`: a folder's legacy name is `yerd_core::normalize_site_name` and its preferred name `yerd_core::parked_folder_site_name`, which first strips a Public Suffix List suffix (`laravel.com` becomes `laravel`). A folder holding a claim (`[parked.claims]`, below) for its current preferred name keeps it first, unless a linked site, proxy or another claimant's explicitly added domain holds it. Then folders sharing a legacy name keep only the first (claimants first); the survivors' legacy names are reserved; unchanged folders keep their names unless another folder claims that name (the newcomer is hidden with a warning naming both paths); a preferred name wanted by two or more unclaimed changed folders is contested and goes to none of them; otherwise a changed folder takes its preferred name if no linked site, proxy, explicitly added exact domain (from another claimant's `[domains]` delta), reserved legacy name, claim or earlier pick holds it, else its legacy slug. The outcome depends only on the folder set and config, so it is stable across rescans and restarts. Linked sites always keep their names; a parked folder is skipped only when neither its preferred nor its legacy name is usable, or its legacy name is claimed by another folder. Persisted per-site overrides (`cfg.overrides`, keyed by the site's `document_root` stringified with `to_string_lossy`) are re-applied here - PHP version, `secure` flag, and `web_root` - **without promoting the site to linked**. A missing parked root is a warning, not an error.

**Name claims.** `[parked.claims]` records, by byte-exact document root, the suffix-stripped name each parked folder is served under. After every router build (startup, the filesystem watcher's recompute, and the IPC mutation path, where it is folded into the same atomic save) `reconcile_parked_claims` adds a claim for each parked site served under a name other than its legacy one and prunes claims whose folder is gone or whose site no longer has that name. Claims keep an existing site's short name when a new folder later wants it, so settings never move to a different project.

**Rename migration.** Right after the first `build_router`, `parked_renames` finds parked sites served under a new, unclaimed name whose legacy name is not a live site (the sites renamed by upgrading), and `rekey_parked_names` moves their name-keyed settings (`[favourites]`, `[groups]` membership, `[tunnel]` hostnames and passwords, per-site `[services]` instances, and the apex in the site's parked `[domains]` delta) to the new name without overwriting an existing entry (a skipped move is logged as a warning). When anything moved the router is rebuilt from the migrated config, so the first session already serves the migrated domains. The renamed sites' claims are created with `url_synced = false`; once the autostarted services are up (and unless shutdown was requested), each pending site still served from the same parked folder has its app-side URL (`WordPress` `siteurl`/`home` via WP-CLI, `CodeIgniter` `app.baseURL`, both through `public_url::site_url` so a rootless fallback port is kept) synced, and its claim is marked `url_synced = true` only when no hook failed. A failed sync is retried on the next start, as is one skipped because the web ports are unbound (its URL would lack the listener's port). A pending claim is kept while its folder is missing, so an unmounted drive does not drop the sync.

**Renames while running.** A parked site can also change name while the daemon runs: a contested name is freed when the other folder goes, or a linked site or proxy holding the name is removed. The watcher's recompute and the IPC mutation path both compare the previous router with the new one (`live_parked_renames`); a folder served under its legacy name before and its stripped name now gets the same settings move, claim and URL sync as an upgrade. A folder that is new to the router inherits nothing. Every URL sync, including the post-mutation one, runs under `DaemonState::url_sync` and reads the scheme and host from the live router, so concurrent syncs cannot leave a stale value.

**Web-root detection.** For each parked site, if the override pins a `web_root` it is used; otherwise the daemon detects one via the shared `DetectCache` - `yerd_platform::gather_project_signals` (I/O) feeds `yerd_core::detect` (pure). A site whose detection is **unresolved** (an empty folder with no framework evidence yet) serves the project root provisionally and its path is collected as a *watch target*. So `scan_sites` returns `(Vec<Site>, Vec<PathBuf>)`, and `build_routing(cfg, dirs, cache) -> (SiteRouter, Vec<PathBuf>)` exposes both; `build_router` is the thin wrapper that keeps only the router. Linked sites carry their `web_subpath` in the persisted `Site`, so they aren't re-detected on a scan (re-detection is on demand via `SetWebRoot { path: None }`).

::: tip Override-key invariant
`startup::scan_sites` and the `SetWebRoot`/`mutate` handlers both derive the overrides map key from the same `DirEntry::path()` via `to_string_lossy`, so the strings are byte-identical. Neither side canonicalises independently - that is what keeps a parked site's override matching across a re-scan.
:::

The unit tests in `startup.rs` pin this behaviour: parked-dir walking, missing-root tolerance, linked-wins-on-collision, PHP/secure override application, dormant orphan overrides, a linked collision leaving a parked override dormant, web-root detection collecting the unresolved roots, and a `web_root` override pinning the path without watching it.

### The detection cache (`detect_cache.rs`)

`DetectCache` memoises `Detection` per project root, keyed on a **freshness stamp** = `max(project-root dir mtime, composer.json mtime)`. Adding/removing a top-level entry (e.g. cloning in `public/`) bumps the dir mtime; editing `composer.json` in place bumps the file mtime - so the stamp invalidates exactly when the web root could change. Without it, every unrelated mutation (`yerd use`, `yerd secure`) would re-read every parked project's `composer.json` under the config lock. It uses a `std::sync::Mutex` (the critical section is a brief map lookup, no `.await`) and recovers from a poisoned lock rather than panicking.

### Filesystem watcher (`fs_watch.rs`)

Detection at scan time only fires at startup and on mutations, so a project cloned into a parked folder *afterwards* would serve from the wrong directory until something else triggered a re-scan. The watcher closes that gap. It uses `notify` + `notify-debouncer-mini` and watches **non-recursively**, so the descriptor count scales with the number of sites (not project size) and `vendor/`/`node_modules/` churn never reaches a parent watch. The live watch set is:

- **every parked root** - always, to notice child sites appearing/disappearing; plus
- **only the project roots of *unresolved* parked sites** (no framework detected yet, no manual override) - to catch a project being cloned in.

A site is dropped from the watch set once it resolves or is manually overridden - "don't watch what we already know" (the documented trade-off: deleting a resolved site's web root *in place* isn't noticed until the next scan from another trigger). On a debounced batch of events - or a ping on `state.watch_dirty` (sent after every mutation commits, so a freshly parked root is watched without waiting for an fs event) - the task rebuilds the router from the *current* config under the config lock (same `config → router-write` order as the mutation path, so it never races a mutation). It saves config only when the rebuild changes the parked name claims or moves a renamed site's settings (below), and retries a failed save on the next wake; an unchanged rebuild writes nothing, and the config file lives outside the watched directories, so a save cannot feed back into its own fs events. It is the fifth subsystem task (see [the run loop](#the-run-loop-lib-rs)).

## Shared state (`state.rs`)

`DaemonState` is the single `Arc`-shared struct the IPC dispatch and proxy read at runtime. The non-obvious fields:

| Field | Purpose |
| --- | --- |
| `config: Mutex<Config>` | Authoritative config, mirrored in memory; the mutex serializes concurrent mutations. |
| `router: SharedRouter` | Live routing table (`Arc<RwLock<SiteRouter>>`), replaced wholesale on a successful mutation; the proxy reads it. |
| `dirs`, `config_path` | For re-scanning parked roots and persisting on mutation. |
| `dns_addr`, `ca_path`, `ca_fingerprint` | Reported by `DaemonInfo` / `Status` (the resolver and trust installers consume them). |
| `php_updates: RwLock<HashMap<PhpVersion, String>>` | Update cache: installed minor → newest known patch. Served (no network) on `ListPhp`. |
| `node_updates: RwLock<BTreeMap<u32, String>>`, `node_update_count: AtomicU32` | Node update cache: major → newest installable patch, plus the pending-update count served on `Status`. Served (no network) on `ListNode`. |
| `tool_update_ids: RwLock<BTreeSet<String>>`, `tools_checked_at: AtomicU64` | Installed tools (Node excluded) with a pending update, whose length is `Status.tool_updates`, and the Unix time of the last tool update poll that reached upstream (`0` = never), served as `Status.tools_checked_at`. |
| `php_manager: Arc<Mutex<DaemonPhpManager>>` | The FPM supervisor, shared with the proxy backend resolver and update task. |
| `http`, `https: PortStatus` | Requested-vs-bound ports (drives the rootless-fallback diagnostics). |
| `redirect_https_port: Arc<AtomicU16>` | Port the HTTP→HTTPS redirect currently advertises. Seeded from `https.bound`; when `https.fell_back`, the redirect-probe task (see [the run loop](#the-run-loop-lib-rs)) flips it to `https.requested` once a privileged-port redirect (macOS port forwarder, `yerd elevate ports`) is live, and back when it isn't - so `yerd-proxy`'s `HttpsBinding::public_port` can change without restarting the proxy. |
| `started_at: Instant` | `Status` uptime. |
| `shutdown_tx: watch::Sender<bool>` | The one broadcast channel every task watches; `RestartDaemon` trips it directly. |
| `restart_requested: AtomicBool` | Set before tripping shutdown so `main` re-execs instead of exiting. |
| `detect_cache: Arc<DetectCache>` | Shared web-root detection cache (mutation path + watcher). |
| `watch_dirty: Notify` | Pinged after a mutation commits so the watcher reconciles its watch set without waiting for an fs event. |
| `shim_reconcile: Mutex<()>` | Serializes every `{data}/bin` reconcile: the PHP cover/clean shims (`php_install::reconcile_shims`), the dev-tool shims plus the `cloudflared` link (`tools::reconcile_tool_shims`), and the service client shims (`reconcile_client_shims_now`). IPC dispatch is `tokio::spawn`-per-connection, so two clients could rebuild the shims at once; this guard keeps the (sync) scan→prune from interleaving. |
| `wordpress_sites: Arc<RwLock<HashMap<String, bool>>>` | Cache of which sites are `WordPress` (site name → bool), refreshed on every router rebuild. Read by `ListSites` (badge), the login/user-listing handlers, `wordpress_url_sync`, and the proxy's `DaemonBackendResolver::allows_direct_script_execution` (see [Backend resolver](#backend-resolver-backend-resolver-rs)). |
| `wordpress_login_tokens: Arc<wordpress_login::LoginTokenRegistry>` | One-click admin-login token store, shared with `yerd-proxy` via `LoginTokenConsumer`. See [WordPress support](#wordpress-support). |
| `wordpress_login_prepend_script: Option<PathBuf>` | Path the auto-login bootstrap script was written to at startup, or `None` if that write failed - one-click login is then unavailable this boot (the ordinary `/wp-admin/` link still works). |
| `insights: Arc<insights::Insights>` | The Insights aggregator, on-disk store and proxy request tap, shared with the proxy resolver, the dump server and the IPC handlers. See [Insights wiring](#insights-wiring-insights-rs). |
| `wordpress_versions: RwLock<Option<(Instant, Vec<WordPressVersionInfo>)>>` | Last successful `WordPress` core-version fetch, plus when, so a request can decide whether to re-fetch. Served stale-on-failure. |

::: warning Lock order
The mutation path is the only place that holds two locks, and always in the order **config-mutex → router-write**. The proxy and `ListSites` take only a router *read* guard and never touch the config mutex, so there is no cross-lock cycle. The status assembler (`build_status_report`) takes each guard, drains it into owned data, and drops it before the next - never two at once, never a guard held across an `.await` that touches another lock.
:::

## The run loop (`lib.rs`)

`run(args)` calls `bring_up`, then `run_with_daemon`, which:

1. Clones `state.shutdown_tx` and subscribes a receiver.
2. Spawns `signals::wait_for_shutdown` on the sender.
3. Calls `run_until_shutdown`, which spawns the long-lived subsystem tasks - each watching a clone of the shutdown channel:
   - **DNS** (`yerd_dns::Bound::serve`),
   - **proxy** (`yerd_proxy::ProxyServer::serve` with the `DaemonBackendResolver` and an `HttpsBinding` carrying the cert store),
   - **IPC** (`ipc_server::run`),
   - the **dump-telemetry server** (`dump_server::run`) - a loopback TCP listener receiving newline-delimited JSON frames from the native PHP `yerd-dump` extension into a ring buffer; it rebinds on a port change and a bind failure is non-fatal (logged, retried on the next rebind),
   - the **Insights startup task** (`insights::spawn`) - loads the stored Insights data, then runs the drain task and the 1 s tick loop until shutdown, then a final forced flush (see [Insights wiring](#insights-wiring-insights-rs)),
   - an **update checker** covering two independent cadences in one task: a
     **PHP and Node checker** (poll once, then every 12h; the two polls run
     concurrently and a shutdown interrupts them; Node only while a release is
     installed) and a **Yerd self-update
     checker** (`self_update::poll_if_due`, woken every 15 minutes but only
     fetching when `yerd_update::is_check_due` says its own 4h wall-clock
     interval has elapsed - robust to the process being suspended, unlike a
     plain `tokio::time::interval`). Both are notify-only,
   - the **filesystem watcher** (`fs_watch::run`, see above),
   - conditionally, the **mail-capture SMTP task** (`yerd_mail::serve`) - spawned only when `daemon.mail_listener` is `Some` (mail capture enabled *and* the SMTP port bound at startup; a disabled or failed bind is non-fatal and already logged in `bring_up`), and
   - conditionally, the **redirect-port prober** (`spawn_redirect_probe`) - spawned only when the proxy is up *and* `state.https.fell_back` (the HTTPS listener bound the rootless fallback, e.g. `8443`). Every 5s it calls `yerd_platform::PortRedirector::is_active` (via `spawn_blocking`, since the probe does real loopback I/O) and stores `effective_redirect_port(state.https, active)` into `DaemonState::redirect_https_port` - flipping the HTTP→HTTPS redirect target to the well-known port once a macOS port forwarder (`yerd elevate ports`) is confirmed live, and back if it later disappears. On platforms/configs where `is_active` is always `None` (Linux, or a well-known-port bind that never fell back) this task is either unnecessary (not spawned) or a cheap no-op poll.

   That is **seven always-on tasks plus two conditional ones** (mail, redirect-probe). Four further spawns are fire-and-forget background work, deliberately *not* awaited so a slow boot can't delay the listeners: an **installed-services auto-start** (`services::auto_start_installed`) that brings up every instance whose persisted `enabled` flag is on (`stop` leaves the flag unchanged). It watches the shutdown channel and bails the moment shutdown is requested, so an instance torn down shortly after booting (an upgrade-restart bounce) never spawns DB engines it would only have to stop again - that 10s `stop_grace` would otherwise hold the instance lock and stall the next launch. When dumps are enabled in config (the default), an **extension-install** pass (`ext_install::ensure_for_installed`) that fetches the dump `.so` for installed PHP versions so on-demand pools pick it up, then restarts the started pools of only the versions whose `.so` was replaced (`dump_server::restart_started_pools`), since a running FPM keeps the old extension mapped until it restarts; an **always-on pcov + cover-shim** pass (`ipc_server::refresh_pcov_and_shims`) that bundles `pcov.so` for installed versions and (re)builds the `{data}/bin` cover/clean shims. This pass is where the **cover symlinks self-heal**: it re-points them at the current `yerd` binary, so a moved-binary install still resolves, and warm/offline starts skip the network (a local-presence check on the `.so`s) - see [cover-shim reconciliation](#cover-shim-reconciliation-and-pcov). The fourth spawn is a **dev-tool shim reconcile** (`reconcile_tool_shims_now`) that self-heals the `composer`/`node`/`bun` shims (re-pointing the `composer` multi-call link if the `yerd` binary moved) and the `cloudflared` link, and prunes shims for tools removed between runs; the same task then runs the **service client shim reconcile** (`reconcile_client_shims_now`), which links the client commands of installed engines (`mysql`, `psql`, `valkey-cli`, ...) into `{data}/bin` and prunes those of engines removed between runs.
4. Awaits the shutdown channel, then caps each task's join with a `timeout` (10s DNS/proxy, 5s IPC/dump/update/watch/Insights, and 5s for the mail and redirect-probe tasks when present) so a stuck task can't hang the exit.
5. Shuts down the PhpManager and the service manager, reads `restart_requested`, drops the instance lock, and returns `Outcome`.

After `run_until_shutdown` returns, the signal task is **aborted** rather than awaited - when shutdown came from a `RestartDaemon` IPC (which trips the channel directly with no OS signal), the signal task is still parked and awaiting it would hang the restart forever.

## IPC server (`ipc_server.rs`)

`ipc_server::run` is a `tokio::select!` accept loop (biased toward the shutdown branch) that spawns one `handle_client` task per connection. Each client task frames with `yerd_ipc`'s `FrameDecoder` / `read_message` / `write_message` (`DEFAULT_MAX_FRAME` cap) and loops request→`dispatch`→response. Decode errors close the connection quietly (common with mismatched-version clients).

`dispatch` is a single `match` over `yerd_ipc::Request` (which is `#[non_exhaustive]`, hence the catch-all arm returning `Internal`). It covers:

- **Read-only:** `Ping`, `ListSites`, `ListParked`, `DaemonInfo`, `Status`, `Diagnose`, `ListPhp`, `AvailablePhp`.
- **Mutations:** `Park`, `Link`, `Unlink`, `Unpark`, `SetPhp`, `SetSecure`, `SetWebRoot`, `AddDomain`, `RemoveDomain`, `SetPrimaryDomain`, `ResetDomains` → `handle_mutation`.
- **PHP lifecycle:** `InstallPhp`, `UpdatePhp`, `CheckPhpUpdates`, `SetDefaultPhp`, `SetPhpSettings`, `RestartPhp`, `RestartAllPhp`, `UninstallPhp`.
- **Doctor:** `Diagnose` (via `yerd_doctor::diagnose`), `DoctorFix` (runs `plan_auto_fixes`, applies FPM restarts, re-diagnoses).
- **Dumps (extension telemetry):** `ListDumps` (pages the ring), `ClearDumps`, `DeleteDump`, `DumpsStatus`, `SetDumpsEnabled` (the global capture switch; first enable fetches the `.so` and restarts started pools), `SetDumpsPort` (test-binds then triggers a hot rebind), `SetDumpsPersist`, `SetDumpFeature` → `dump_server::*`. Every successful `[dumps]` change is also mirrored into the Insights tap (port, capture switch, feature list).
- **Insights:** `InsightsStatus`, `SetInsightsEnabled`, `SetInsightsThresholds`, `InsightsOverview`, `ListInsightsRequests`, `GetInsightsRequest`, `DismissInsightsIssue`, `ClearInsights` → `insights::*` (see [Insights wiring](#insights-wiring-insights-rs)).
- **Mail capture:** `ListMails`, `GetMail`, `ClearMails`, `DeleteMails`, `MarkMailsRead` (marks the given mails read in the store), `SetMailPort`, `SetMailEnabled` (port/enabled persist to config and take effect on the next restart - no hot rebind) → the `mail_store` / `set_mail_*` handlers. `Status` reports the store's total and unread counts via `MailStatus`.
- **Dev tools:** `ListTools` (pure fs status), `CheckToolUpdates` (poll now, then list), `InstallTool`/`UninstallTool` → `tools::*` then a `{data}/bin` shim reconcile. See [Dev-tool installers](../dev-tools).
- **WordPress:** `CreateSite` (Laravel, Laravel Rust, Laravel Go, WordPress, CodeIgniter, CakePHP or Slim spec) → a background job under `create_site::*`, polled via `JobStatus`. `MintWordpressLoginToken`, `SetWordpressAutoLogin` → `handle_mutation`, `WordpressAdminUsers`, `AvailableWordpressVersions` → `wordpress_login::*` / `wordpress_users::*` / `wordpress_versions::*`. See [WordPress support](#wordpress-support) above.
- **Lifecycle:** `RestartDaemon` (Unix only).

The dispatch also routes the **services / database-admin** families (`ListServices`, `InstallService`, `StartService`/`StopService`/`RestartService`, `CreateDatabase`/`ListDatabases`/`DropDatabase`/`BackupDatabase`/`RestoreDatabase`, `ListDbSnapshots`/`DeleteDbSnapshot`/`SetDbSnapshotKeep`, …) to `services::*` / `db_admin::*`.

### The mutation pipeline

Mutations go through `handle_mutation`, which is strict **build → validate → commit** so a failed mutation leaves disk and the live router untouched:

```
1. canonicalize the path (Park/Link) OUTSIDE the config lock
2. take the config mutex; clone the config into `new`
3. compute the delta:
     - SetWebRoot → resolve_web_root_mutation (I/O: validate/detect; see below)
     - everything else → mutate::apply(&mut new, &*router.read(), &req, …) (pure)
4. new.validate()           - never persist an invalid config (incl. WebRootEscapes)
5. startup::build_router    - candidate router (re-scans parked roots, via DetectCache)
6. new.save(config_path)    - atomic write-temp-then-rename
7. *cfg_guard = new; *router.write() = candidate; drop guard; watch_dirty.notify_one()
```

The pure delta lives in `mutate::apply` (`mutate.rs`), which is deliberately I/O-free - paths arrive pre-canonicalised, the router and config are borrowed, and nothing touches the filesystem, clock, or environment. It lowercases the request `name` before every lookup (the router and `cfg.linked` are keyed by lowercased names). For a parked site, `SetPhp`/`SetSecure` record an override via `cfg.overrides.entry(key).or_default()` - using `.entry().or_default()` (never `.insert()`) so a co-existing override on the same path is preserved - and the site **stays parked**. `MutateError` maps to wire `ErrorCode`s (`NotFound`, `AlreadyExists`, `InvalidPath`).

`SetWebRoot` is handled outside the pure `apply` because it does I/O - it needs the target site's `document_root` (read from the router/`cfg.linked`) to validate the requested path or to re-detect. `resolve_web_root_mutation` resolves the path against the document root, **canonicalises both sides** (so a Windows `\\?\` verbatim prefix doesn't spuriously fail the containment check), requires the result be a directory *inside* the project, and stores the relative remainder: on the linked `Site`'s `web_subpath`, or in `cfg.overrides[..].web_root` for a parked site. `path: None` resets to auto-detect (re-detect now for a linked site; drop the override for a parked one). After commit, step 7 pings `watch_dirty` so the watcher reconciles.

### Project files (`.yerd.toml`)

`project_file.rs` is the daemon side of [`yerd init`](../../reference/cli/init);
the schema, plan, delta and merge logic is pure and lives in
[`yerd_config::ProjectFile`](../crates/yerd-config#the-project-file-project-rs).

- **Draft and export.** `draft` reads the folder's `.yerd.toml`, or renders one
  from the site serving the folder (`find_site_for_dir`, which prefers a linked
  site over a parked twin) or from defaults; it never reads `.yerd.local.toml`.
  `export` writes the site's current state to `.yerd.toml` under the
  `project_file_mutate` lock, keeping the file's `name`, services, extensions,
  processes and a still-matching `node` selector (the local one first), then
  deletes `.yerd.local.toml`. An invalid local file is refused before anything
  is written. If the delete fails, `.yerd.toml` is already written and the
  export replies with the error; exporting again is safe.
  With the optional `dir`, a site that no longer serves that folder is refused.
- **Apply job.** `start_apply` validates synchronously (writing wizard
  `contents` first, refused with `AlreadyExists` if a file is there) and merges
  the folder's `.yerd.local.toml` over the committed file
  (`ProjectFile::with_local`, all reads under `project_file_mutate`), then
  spawns a `jobs` job that reserves the site name in `reserved_names` and walks
  `yerd_config::plan`: link (or link a parked folder under the declared name),
  PHP (installing a missing non-legacy version), HTTPS, domains, headers, path
  rules (via `proxy_mutation`, which keeps the loop check), Node (installing a
  matching release, then `set_node_version`), then services
  (`services::add_service` / `start_service`, decided by
  `yerd_config::service_action`) and extensions (`yerd_php::probe_modules`
  through the `ffi_cache` runner). Each item logs one `applied:` /
  `installed:` / `started:` / `unchanged:` / `warning:` / `failed:` line; any
  `failed:` ends the job `Failed`. Auto-installing PHP and Node here is a
  deliberate exception to the notify-only install rule: it only happens on an
  explicit apply and never for legacy minors.
- **Write-back sync.** `handle_client` sends every request through
  `ipc_server::respond`, which computes `project_file::sync_target(&req)` before
  `dispatch` and, on `Response::Ok`, calls `project_file::sync`. `sync` resolves
  the site through the router and records that one request's `SyncDelta` in
  `<document_root>/.yerd.local.toml` as a difference from the committed file
  (`LocalFile::apply_delta`), under `project_file_mutate`, only when a
  `.yerd.toml` exists and the local file's parsed content changes. `.yerd.toml`
  is never written here. `SetPrimaryDomain` syncs as an added domain, since it
  can add one; the apex is never stored as an added domain. Failures are
  logged and never change the reply. The apply job, create-site registration and export call
  `handle_mutation` and friends directly, never `respond`, so applying a file
  cannot write it back (no loop, no churn).

### PHP install / update flows

PHP version operations are I/O at the daemon edge:

- **`install_php`** → `php_install::install`: resolve the latest patch from the distribution's live listing, download the CLI + FPM tarballs, safe-extract the single binary from each (tar-member safety via `yerd_php::is_safe_member`), and atomically swap a staging dir into `data/php/php-<minor>/`. A `.yerd-version` marker records the exact patch so it lands atomically with the binaries. **Integrity is TLS-only** - no checksum sidecars, no hash pinning (a deliberate decision). After install, `refresh_php_binaries` re-discovers and hands the updated map to the live `PhpManager` so the proxy can spawn the new pool **without a daemon restart**.
- **`update_php`** upgrades a given minor (or all installed) to the latest patch when `yerd_php::is_newer` says so, then refreshes the cache.
- **`php_updates::poll_and_refresh`** (the periodic task and `CheckPhpUpdates`) repopulates `state.php_updates` and logs notices; it is **failure-tolerant** (network errors log at `debug` and leave the cache untouched). `cached_updates` serves the annotations on `ListPhp` with no network access.
- **`tool_updates::poll_and_recount`** (the periodic task) polls every installed tool's upstream and stamps `tools_checked_at` unless every lookup failed, then `recount` refreshes `tool_update_ids` from managed tools plus a probed rustup, with no external-tool tagging. `CheckToolUpdates` runs the same poll followed by a full listing; every `ListTools` listing `publish`es the set, and a successful tool install or uninstall `forget`s that id.
- **`node_updates::poll_and_refresh`** (the periodic task, alongside the PHP poll) fetches the Node release index and refreshes `state.node_updates`; `AvailableNode` and every Node install refresh it too. Failure-tolerant like the PHP poll. `recount` keeps `node_update_count` (the `Status` field `node_updates`) current without touching the network.
- **`uninstall_php`** is guarded: blocked if the version is assigned to any site, if it is the last installed version while sites remain, or if it is the current default while others are installed. It stops the pool, removes the version dir, and refreshes the binary map.
- **`set_php_settings`** validates each ini key/value (`yerd_core::php_settings::validate_value` + `canonical_value`), persists, then under a single `php_manager` lock updates the settings and restarts every started pool so the new directives take effect. An empty-string value removes a key.

The `reqwest`-backed `ReqwestDownloader` (rustls, no OpenSSL, follows redirects) lives in `php_install.rs` so that `yerd-php` stays dependency-light.

Each of these flows also keeps the **cover shims** in step (next section): an install bundles pcov and reconciles, an uninstall drops the orphaned `pcov.so` and prunes the dangling shims, and `set_default_php` repoints `phpcover` / the versioned set at the new default.

### Cover-shim reconciliation and pcov

The pcov code-coverage launcher (the [`yerd` multi-call binary](./yerd#cover-shims-yerd-as-a-multi-call-binary-cover_shim-rs)) needs two things on the daemon side: the `pcov.so` for each installed PHP version, and a set of managed symlinks in `{data}/bin` for the CLI to be invoked under. Both live in `php_install.rs` and `ipc_server.rs`, and the whole feature is **Unix-only** (no-op elsewhere).

**The managed shim set.** `php_install::reconcile_shims(dirs, yerd_bin, default)` builds and prunes the symlinks under `{data}/bin` from a **single** `discover_bundled` snapshot (so a second scan can't straddle a concurrent install's atomic rename and prune a just-created link):

- `php` - the default (its CLI binary); created if installed and missing/stale, but left alone otherwise so it never fights `set_default_shim`.
- `phpcover` - points at `yerd_bin`; resolves the default version at run time.
- per installed version `v`: `php<v>` → that version's clean CLI binary, and `php<v>cover` → `yerd_bin`.
- it then **prunes** managed `php<X.Y>` / `php<X.Y>cover` symlinks whose version is no longer installed. `managed_shim_version` matches *only* canonical names (rejecting `php`, `phpcover`, leading-zero spellings, and foreign files like `phpunit`), so the pruner only ever removes links yerd created.
- **ownership** (`is_yerd_link`) - a link is Yerd's to replace or prune when it points at `yerd_bin`, at any file named like it (a moved app, macOS App Translocation, a dev build), or at an absolute path inside `{data}/php/` (older builds linked `php` and `php<v>` straight at a bundled binary, so those links migrate to the wrapper). Any other link or regular file is left alone with a warning.

`versioned_shim_name` emits the canonical dotted form; `set_default_shim` (used by `set_default_php`) atomically repoints just `php`. All link writes go through an atomic temp-then-rename `place_symlink`.

**pcov fetch.** `ext_install::ensure_pcov_for_installed` is **ungated** (pcov is always bundled, unlike the dumps `.so`) and best-effort. It short-circuits the network entirely when no PHP is installed or every installed version already has its `pcov.so` (`pcov_so_path`), so warm/offline starts never touch GitHub. The `.so` sits beside `yerd-dump.so` under `{data}/php-ext/php-<ver>/`, so a PHP patch update (which wipes `{data}/php/php-<ver>`) never deletes it.

**Wiring (`ipc_server.rs`).** `refresh_pcov_and_shims` fetches pcov for installed versions then reconciles; `reconcile_shims_for` / `reconcile_shims_now` run the reconcile serialized behind `state.shim_reconcile` (the per-daemon mutex), having released the config lock first. `yerd_sibling` derives the `yerd` binary as a sibling of the running `yerdd`. The hooks:

- **startup** - the best-effort background spawn (see [the run loop](#the-run-loop-lib-rs)); also self-heals the cover symlinks if the `yerd` binary moved between runs.
- **PHP install** (`InstallPhp`) - `refresh_pcov_and_shims` after `refresh_php_binaries`.
- **PHP uninstall** (`UninstallPhp`) - removes the orphaned `pcov.so` (file only; the dir is shared with `yerd-dump.so`), then `reconcile_shims_now` to prune the now-dangling shims.
- **set-default** (`SetDefaultPhp`) - `reconcile_shims_for(new_default)` so `phpcover` and the versioned set track the new default.
- **service clients** - `reconcile_client_shims_now` runs after every `InstallService`, `UninstallService`, `AddService` and `ChangeServiceVersion` (whether the handler succeeded or not; the reconcile is idempotent), after the WordPress wizard installs a database engine inline, and at startup. It links each installed engine's allowlisted clients (`ServiceDefinition::client_tools`) to the `yerd` multi-call binary via `service_install::reconcile_client_shims` and prunes the names of engines with nothing installed (symlinks only). `{data}/bin/cloudflared` is a tool shim, kept by `reconcile_tool_shims_now`.

::: info No new wire types
This is all daemon-internal: **no new IPC `Request`/`Response` variants were added** and `crates/yerd-ipc` was untouched. The shim reconciliation rides on the existing install / uninstall / set-default requests.
:::

## Outbound HTTP (`network.rs`)

Every external HTTP request the daemon makes goes through one factory in
`network.rs`: `network::downloader(&state)` (a `yerd_php::Downloader`) or
`network::client(&state)` (a raw `reqwest::Client`, used for the Cloudflare
API). `build_client` is the only `reqwest::Client::builder()` call in the crate.
It calls `.no_proxy()` first, so reqwest's implicit environment proxy never
applies, then adds the resolved proxy explicitly per scheme with the bypass
list. A builder failure does not panic or fall back: the downloader holds the
`Err`, and every download returns `DownloadError::Transport` with an
"outbound proxy configuration is invalid" message scrubbed of passwords.

`NetworkRuntime` (in `DaemonState::network`) caches the `ResolvedProxy` from
`yerd_core::network::resolve` for 60 s:

- **Sources.** The daemon env (`std::env`), the OS settings through
  `yerd_platform::SystemProxySource` (`scutil --proxy` on macOS, `gsettings` on
  Linux, both with a 3 s timeout), and the login shell's `*_proxy` exports
  (`tools::external::capture_user_proxy_env`).
- **Probe policy.** The login shell is only run by `refresh(LoginShell::Probe)`:
  once at startup (awaited before the update poller and extension install
  spawn), on `SetNetworkSettings`, and on `TestNetwork`. Every other refresh,
  including the 60 s refresher task, Diagnose, DoctorFix, site creation and
  tool installs, reuses the stored result. `invalidate()` drops only the
  snapshot.
- **`network.env`.** `refresh` is the only writer of `{data}/network.env`: it
  renders `child_env_plan` as `KEY=VALUE` lines, writes it 0600 when it changed,
  and removes it when there is nothing to export (Off, or no proxy).
- **Subprocesses.** `run_streamed` (site creation) calls
  `network::apply_child_env`; the Laravel installer and WP-CLI builds get a plan
  from `network::child_env_plan` and apply it with `network::apply_plan`. Off
  mode removes every inherited proxy variable; otherwise a scheme with no
  resolved proxy has both cases of its variable removed, so an inherited value
  can't route it elsewhere.
- **Long-lived work.** The update poller builds a fresh downloader on each tick,
  so a settings change applies without a restart.
- **Doctor.** Diagnose and DoctorFix run a 3 s TCP connect to the proxy
  (`probe_reachable`) and pass `outbound_proxy_probe(..)` to
  `yerd_doctor::diagnose` as a side channel.

Do not call the factory functions while holding `state.config`; a refresh takes
that lock. cloudflared is the documented exception: its tunnel edge traffic
can't use an HTTP proxy, and its management commands don't get the proxy
environment yet.

The `{data}/bin` links for `node`, `npm`, `npx`, `pnpm`, `pnpx`, `bun`,
`bunx`, `ngrok` and `zrok2` point at the `yerd` multi-call binary (like `composer`, `laravel` and
`wp`), so the CLI can add the proxy environment before it execs the real tool.
One edge: a user symlink such as `~/.local/bin/pnpm → {data}/bin/pnpm` now
canonicalises to the `yerd` binary outside `{data}`, so external-tool detection
can tag it External. The effect is cosmetic (it still runs Yerd's managed
tool), and the same edge already exists for `composer`, `laravel` and `wp`.

## Cert store (`cert_store.rs`)

`DaemonCertStore` implements `yerd_proxy::CertStore`. On the first SNI miss for a host it issues a fresh leaf via the in-memory `CertAuthority` (~395-day validity), persists the PEM under `data/leaves/<host>.{cert,key}.pem`, parses it into a `rustls::sign::CertifiedKey`, and caches it. SNI lookups are normalised (trailing dot stripped, lowercased) so `app.test`, `APP.TEST.`, and `app.test` share one cached `Arc`. The unit tests assert the issue-then-cache identity (`Arc::ptr_eq`), PEM persistence, and case-insensitive lookup.

## Insights wiring (`insights.rs`)

The `insights` module schedules [Insights](../../guide/laravel-dumps); the behaviour lives in [`yerd-insights`](../crates/yerd-insights) (aggregation, codec, store) and in `yerd-proxy`'s `RequestTap` / `RecordingBody`. `DaemonState.insights` is an `Arc<Insights>`:

```rust
pub struct Insights {
    pub agg: Mutex<Aggregator>,      // tokio mutex, never held across disk work
    pub store: Arc<Store>,           // used only from spawn_blocking
    pub tap: Arc<RequestTap>,        // the proxy's request tap
    pub flushing: Mutex<()>,         // held from take_flush to confirm, and for the startup load
    /* the tap receiver and the prune threshold */
}
```

`Insights::new` builds the tap (a bounded channel of 16,384 messages and a random boot nonce) and seeds it from config: the recording sites (`[insights] sites`), and, through `sync_tap`, the dump-server port, the capture switch (`[dumps] enabled`) and the resolved feature list. The aggregator gets the configured thresholds. `dump_server::apply_config` calls `sync_tap` again after every successful `[dumps]` change, and `dump_server::run` mirrors its bound state into `tap.set_bound`, so the proxy only sends trace params when capture is on and the dump server is listening.

**Tasks.** `insights::spawn` starts one startup task, which:

1. takes `flushing` and holds it for the whole load,
2. runs `store.load_all(now)` on `spawn_blocking` and calls `agg.load_site` for each stored site. The load never fails: a missing root, an unreadable site or a failed task logs a warning and that data starts empty,
3. releases `flushing`, then spawns the **drain task** and runs the **tick loop** itself.

While the load runs, proxy samples wait in the tap channel (overflow is counted as dropped) and dump-server frames land in the aggregator's `pending` joins, which are not site state, so they join their samples afterwards.

- **Drain task:** `recv_many(256)` on the tap channel, then one aggregator lock per batch: each `TapMessage::Sample` is mapped field for field (`sample_from_proxy`) into `on_sample`, and each `TapMessage::Static` into `note_static`.
- **Tick, every 1 s:** take `flushing`; under the aggregator lock fold the tap's dropped counters (`note_proxy_dropped`), `tick`, and `take_flush`; write each batch with `store.append_batch` on `spawn_blocking`; re-lock to `confirm_flush` on success or `flush_failed` on error (logged at `warn`). It then prunes, still under `flushing`, when a UTC hour boundary has passed since the last prune or when 128 MiB has been appended since then (`PRUNE_CHECK_BYTES`), and calls `on_pruned` for the removed hours. Sites whose dismissed set changed during a rollup prune get `save_dismissed`.
- **Shutdown:** the drain task ingests whatever is queued, and the startup task runs one final forced flush. `run_until_shutdown` awaits the startup handle with a 5 s timeout. A shutdown that arrives during the load skips the loop and flushes straight away.

Lock order is `flushing` then `agg`; `agg` is never held across an await of disk work, and the config mutex is never held while either is taken.

**IPC handlers.** One `dispatch` arm each:

| Request | Handler behaviour |
| --- | --- |
| `InsightsStatus` | Config sites, thresholds, `dumps.enabled` as `capture_enabled`, and `open_issues` summed over the recording sites from the aggregator's running open-issue sets (the GUI's sidebar badge). |
| `SetInsightsEnabled` | Persists the lowercased site in `[insights] sites` and mirrors the set into the tap. Disabling force-flushes that site under `flushing`. Enabling a site whose non-legacy PHP version has no `yerd-dump.so` yet spawns `dump_server::ensure_ext_and_restart` in the background. |
| `SetInsightsThresholds` | Validates (every value at least 1, duplicate minimum at least 2, else `invalid_setting`), persists, and applies to new requests. |
| `InsightsOverview` | Computed under the aggregator lock; `ext_available` is set from whether the site's PHP version is non-legacy. |
| `ListInsightsRequests` | `5m` is memory only. `1h` / `24h` merge the in-memory requests with the store's cached `scan_requests` (on `spawn_blocking`), de-duplicated by id. |
| `GetInsightsRequest` | Memory first, then `store.find_detail` for the hour of `ts_ms`; an unknown id is `not_found`. |
| `DismissInsightsIssue` | Takes `flushing`, updates the aggregator, then saves the site's dismissed keys still present in its dictionary. |
| `ClearInsights` | Takes `flushing`, resets the site in the aggregator, then `store.clear_site` (deletes the directory and invalidates the scan cache). |

Mutating handlers take `flushing` first, so they wait for the startup load and can never land between a batch being taken and confirmed. Read handlers never take `flushing` and never create site state; an unknown site returns empty data.

**Dump server changes.** `IncomingFrame` gained `#[serde(default)]` `v`, `seq` and `t_us` (contract C3). Every frame still goes to the live ring; a frame with `v >= 2` is also handed to the aggregator's `on_frame`. A protocol-2 `request` summary stays out of the ring while the `requests` feature is off, because trace mode always sends it. `write_state_file` always writes `"enabled": false` to `{state}/dumps/state.json` (contracts C1 and C5) with its byte shape unchanged: a protocol-2 extension never reads it, and an older extension that still does stays inert on every site instead of capturing all of them. `DumpsStatus.enabled` still reports the real `[dumps] enabled` switch.

## Backend resolver (`backend_resolver.rs`)

`DaemonBackendResolver` implements `yerd_proxy::BackendResolver`:

```rust
pub struct DaemonBackendResolver {
    pub php_manager: Arc<Mutex<DaemonPhpManager>>,
    pub wordpress_sites: Arc<RwLock<HashMap<String, bool>>>,
    pub tap: Arc<RequestTap>,
}
```

`tap` is the Insights request tap. The resolver hands it to the proxy through the trait's sync `request_tap()` method (default `None`), so the proxy can time PHP-FPM requests for Insights-enabled sites without the daemon touching `ProxyServer::serve`'s signature. The tunnel listener's resolver carries the same tap.

For a routed `&Site`, `backend_for` locks the `PhpManager` only for the duration of `ensure(site.php())` (which has a fast path for already-running pools), then maps the returned `yerd_php::Listen` to a proxy `Backend`:

```rust
match listen {
    yerd_php::Listen::UnixSocket(p) => Ok(Backend::PhpFpm { socket: p }),
    yerd_php::Listen::TcpLoopback(a) => Ok(Backend::PhpFpmTcp { addr: a }),
}
```

`allows_direct_script_execution` (the trait's other method - see [`yerd-proxy`'s trait seams](../crates/yerd-proxy#trait-seams-certstore-backendresolver-logintokenconsumer)) mirrors `DaemonState::wordpress_sites` directly:

```rust
async fn allows_direct_script_execution(&self, site: &yerd_core::Site) -> bool {
    self.wordpress_sites.read().await.get(site.name()).copied().unwrap_or(false)
}
```

`DaemonPhpManager` is the concrete `PhpManager<TokioProcessSpawner, SystemClock, FastCgiProbe>` used throughout the daemon.

## WordPress support {#wordpress-support}

The `wordpress_*` modules plus `create_site/wordpress.rs` and `tools/wp_cli.rs` back the GUI's "Create a new WordPress site" wizard and one-click admin login (see the user-facing [Sites guide](../../guide/sites#create-a-new-wordpress-site)).

**Detection (`wordpress_detect.rs`).** `detect(document_root)` is a narrow, synchronous marker-file check (`wp-config.php` or `wp-load.php` present) - deliberately not a deep framework probe like `yerd-core`'s web-root detection. `startup::build_routing` runs it for every site on each router rebuild and populates `DaemonState::wordpress_sites`; `ListSites` badges each site from that cache rather than re-checking the filesystem on every poll.

**Scaffolding (`create_site/wordpress.rs`).** `run` is the WordPress counterpart to `laravel.rs`'s `run` (both driven by the shared `create_site::run_streamed`/job-registry plumbing), reporting progress through seven phases in order - **Preflight → Provisioning database → Downloading WordPress → Configuring → Installing → Registering → Done** - mirrored exactly by the wizard's progress stepper. Notable pieces:

- `validate_admin_credentials` (server-side, mirroring `yerd_services::database::validate_db_name`'s "the daemon is the authority" pattern) rejects an empty/whitespace admin username, a password under `MIN_ADMIN_PASSWORD_LEN` (8), or a malformed email - independent of whatever the wizard already validated client-side.
- `resolve_db_name` derives a database name from the site name when the request left one unset, the same fallback the wizard itself uses.
- `apply_permalink_structure` runs `wp rewrite structure '/%postname%/'` after install (WordPress otherwise defaults to unfriendly `?p=123` URLs) - best-effort: a failure only logs a warning (`PermalinkOutcome::Applied`) and never fails or rolls back the job, unlike every earlier phase.
- `enable_default_admin_login` turns on one-click login by default for a wizard-created site (via the same `SetWordpressAutoLogin` mutation the Edit dialog uses) - never for a parked/pre-existing WordPress site, since yerd has no basis for assuming that's wanted for an arbitrary directory.

**One-click login (`wordpress_login.rs`).** `LoginTokenRegistry` mints a short-TTL (30s), single-use, 32-byte random token per `Request::MintWordpressLoginToken`, and implements `yerd_proxy::LoginTokenConsumer` so the proxy can validate/consume one without depending on this crate - see [`yerd-proxy`'s login-token section](../crates/yerd-proxy#one-click-wordpress-admin-login) for the consuming side. `mint_wordpress_login_token` refuses to mint at all (`NotFound`) unless the site exists, is WordPress, has `wp_auto_login` enabled, *and* `DaemonState::wordpress_login_prepend_script` is `Some` - the proxy only ever adds `auto_prepend_file` when both a consumed token and that path are present, so minting despite a missing prepend script would silently burn a token that could never log anyone in. `write_prepend_script` writes the bootstrap script (compiled into the binary via `include_str!`) to `{data}/wordpress-autologin-prepend.php` at every startup, treating a write failure as "one-click login unavailable this boot" rather than fatal.

**URL sync (`wordpress_url_sync.rs`).** After a mutation commits, `sync_site_url` runs `wp option update siteurl`/`home` against the site's *configured TLD* (not a hardcoded `.test`) if it's a WordPress site with WP-CLI and its pinned PHP both installed - best-effort and silent on failure, so a WP-CLI hiccup never fails the mutation it's attached to. `ipc_server`'s `site_needing_url_sync` decides *which* mutations trigger it: `SetSecure` (the scheme flips) plus all four domain mutations `AddDomain`/`RemoveDomain`/`SetPrimaryDomain`/`ResetDomains` (each can change the primary domain a WordPress install should advertise; `AddDomain` is included because re-adding a suppressed apex can flip the derived primary back). It re-reads the just-rebuilt router's primary, so re-running it when nothing changed is an idempotent no-op.

**Admin listing (`wordpress_users.rs`).** `admin_users` runs `wp user list --role=administrator --format=json` and parses the result for the "Sign in as" picker in the Edit dialog - same `NotFound`-if-not-WordPress gate as minting, `Internal` for a WP-CLI/PHP-missing or non-zero-exit/unparseable-JSON failure.

**Version list (`wordpress_versions.rs`).** Caches the wizard's "Core version" dropdown data (a remote `wordpress-versions.json` manifest) with a `(Instant, Vec<WordPressVersionInfo>)` freshness pair on `DaemonState`, served stale-on-fetch-failure rather than blocking the wizard on a flaky network.

**WP-CLI deprecation suppression (`tools/wp_cli.rs`).** WP-CLI's bundled Composer dependencies (`react/promise`, `wp-cli/php-cli-tools`) emit PHP `E_DEPRECATED` notices on newer PHP that would otherwise flood streamed job logs and break anything parsing `--format=json` output. `QUIET_DEPRECATIONS` (`-d error_reporting=E_ALL & ~E_DEPRECATED`) passed as leading `php` flags covers every `wp` invocation the daemon spawns directly - but not a PHP process WP-CLI spawns *internally* via `WP_CLI::launch_self()` (used by `rewrite structure` among other subcommands), since that re-invocation builds its own bare `php <script>` command line with none of the caller's flags. `ensure_quiet_deprecations_scan_dir` writes a tiny drop-in ini to `{data}/wp-cli-quiet.d/` applying the same suppression, and `quiet_deprecations_scan_dir_env` returns a `PHP_INI_SCAN_DIR` value (prefixed with `:` so PHP still scans its compiled-in default directory too) to set as an env var - unlike a CLI flag, an env var *is* inherited by a child process, so it still applies after a `launch_self()` re-exec. Wired into `create_site::run_streamed` (via a `quiet_wp_cli_deprecations: bool` parameter, `true` only for the WordPress scaffolding path, not Laravel's), `wordpress_url_sync.rs`, and `wordpress_users.rs`; duplicated (not shared - different binary) in [`bin/yerd/src/wp_shim.rs`](./yerd#cover-shims-yerd-as-a-multi-call-binary-cover_shim-rs) for the `wp` CLI shim.

## Signals & single instance

`signals::wait_for_shutdown` awaits whichever fires first - `SIGTERM` or `Ctrl-C` on Unix, `Ctrl-C` only elsewhere - then `send_replace(true)` on the shutdown channel so every watcher's `changed().await` resolves. If installing the SIGTERM handler fails it falls back to awaiting `Ctrl-C` so the daemon can't hang forever.

`single_instance::InstanceLock` takes an exclusive advisory lock on `runtime/yerd.lock` (`flock`-style via `fs4` on Unix, `LockFileEx` on Windows). `fs4`'s `try_lock_exclusive` returns `Ok(false)` when another process holds it - the daemon treats that as `DaemonError::AlreadyRunning` (exit `75`) rather than silently allowing a second daemon. The lock is held for the process lifetime and released on drop. Acquisition first hardens the runtime dir to `0o700`.

## Filesystem hardening (`secure_fs.rs`)

The daemon's only access control over the IPC socket is directory/socket permissions (the IPC server does **no peer-credential check**), and the Linux fallback when `XDG_RUNTIME_DIR` is unset is the world-traversable `/tmp/yerd-$UID`. So `secure_fs` enforces:

- `create_private_dir` → `0o700` on the runtime dir (fail-closed: if a different user pre-created it, the `chmod` fails and the daemon refuses to start).
- `restrict_to_owner` → `0o600` on the CA private key and the IPC socket.
- `restrict_writes_to_owner` → `0o644` on the **public** CA cert (world-readable is fine, but it must not be group/world-*writable* or the trust helper refuses to install it as a tamper guard).

On non-Unix targets these are no-ops (Windows ACL hardening is a later item); the directory is still created.

## Tracing (`tracing_init.rs`)

`init(verbose)` installs a compact stderr subscriber at `INFO`/`DEBUG`/`TRACE` for `verbose` `0`/`1`/`2+`. At the default level the embedded DNS server (`hickory_server`) is capped at `WARN` because it logs every inbound query at `INFO` - including routine `NXDomain` for non-`.test` names the OS resolver forwards - which would flood the log. Raising `-v` lifts that cap. The install is **idempotent**: the `try_init` error (fired when a subscriber already exists, e.g. test re-entry) is intentionally swallowed.

## Privilege boundary

`yerdd` runs **entirely unprivileged**. It never `sudo`s, never installs trust stores or resolver config itself, and never binds privileged ports by escalating. When a privileged operation is needed it is performed by [`yerd-helper`](./yerd-helper), invoked through the [`yerd-platform`](../crates/yerd-platform) abstractions (`TrustStore`, `ResolverInstaller`, `PortRedirector`, etc.). The daemon's role for those is read-only: `build_status_report` *probes* whether the CA is trusted, the resolver is installed, and the port redirect is active (each on a blocking thread, errors collapsing to `None`), so `Status`/`Diagnose` can report drift without ever holding elevated capability. See [Elevation & Privileges](../../guide/elevation) for the full model.

## Tests & invariants

- **`tests/lifecycle.rs`** (Unix) brings the daemon up against a tempdir `PlatformDirs` and exercises the real socket end-to-end: a `Ping`/`Pong` boot round-trip with clean shutdown; a `Park` round-trip that asserts the discovered child site appears in `ListSites` and the canonical path is persisted to `yerd.toml`; and a `SetSecure` round-trip asserting the parked site stays parked, is persisted under an `[[overrides]]` table, and is **not** promoted to `[[linked]]`.
- **`tests/no_runtime_deps.rs`** is a dependency-graph invariant: the daemon's default-features runtime graph must not pull `anyhow`, the OpenSSL/native-tls family (`openssl`, `openssl-sys`, `native-tls`, `hyper-tls`, `tokio-native-tls`), or the deprecated `fs2`; and `hyper`/`rustls`/`tokio`/`time` must each resolve to a single version. `webpki-roots` is explicitly allowed (the PHP-install client hits public hosts over rustls). This keeps the install path OpenSSL-free. (`notify` + `notify-debouncer-mini`, added for the watcher, pull none of the forbidden crates.) The actual graph walk is shared with five other crates/binaries - see [`yerd-depcheck`](../crates/yerd-depcheck).
- Module unit tests pin the site-scan/override/web-root-detection semantics (`startup`), the `SetWebRoot` dispatch paths (explicit/auto/escape/not-found, in `ipc_server`), the freshness-stamped detection cache (`detect_cache`), exit codes (`error`), cert issue/cache identity (`cert_store`), mode enforcement (`secure_fs`), lock acquisition (`single_instance`), and idempotent tracing (`tracing_init`).
- **`test_support.rs`** holds daemon-wide test fixtures shared across every module's own `#[cfg(test)]` block: `dirs_in`/`state_in` build a tempdir-rooted `PlatformDirs`/fully-populated `DaemonState` (previously copy-pasted per module - seven near-identical ~80-line copies before consolidation); `sign_manifest` mints a throwaway minisign keypair for tests exercising the signed-`php.json` fetch path. A test needing a non-default `DaemonState` field (e.g. a configured `wordpress_login_prepend_script`) mutates the returned value directly rather than this function growing per-caller parameters.

## See also

- [The Daemon](../../guide/daemon) - operational/user view.
- [IPC Protocol](../ipc-protocol) - the request/response wire contract this binary serves.
- [yerd (CLI)](./yerd) - the primary IPC client.
- [yerd-helper (privileged)](./yerd-helper) - where privileged work happens.
- [Architecture](../architecture) and [Cross-Platform Model](../cross-platform).
