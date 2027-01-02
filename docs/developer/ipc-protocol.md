# IPC Protocol

This page is the contributor-facing reference for the protocol spoken between the daemon (`yerdd`) and its clients - the `yerd` CLI and the Tauri desktop app. Everything here lives in the [`yerd-ipc`](./crates/yerd-ipc) crate (`crates/yerd-ipc/`), with socket/pipe binding deferred to the binaries.

The crate has three jobs, layered so they can be tested in isolation:

```
  message model      Request / Response / ErrorCode + status payloads   (always built)
  JSON codec         encode_message / decode_message (serde_json)        (always built)
  frame codec        encode_frame / FrameDecoder (4-byte length prefix)  (always built)
  ----------------------------------------------------------------------------------
  transport          read_frame / read_message / write_message (tokio)   (feature = "transport")
  socket / pipe      interprocess local-socket bind + connect            (lives in the binaries)
```

The top three layers are **pure**: no sockets, no async, no I/O. The `transport` feature pulls in `tokio` async helpers; the actual socket/named-pipe binding never enters the crate at all - it lives in `yerdd`, `yerd`, and the Tauri sidecar.

::: info Source map
`crates/yerd-ipc/src/`: `lib.rs` (re-exports + `PROTOCOL_VERSION`), `frame.rs` (framing), `message.rs` (JSON codec), `request.rs` / `response.rs` / `status.rs` (the wire types), `dump.rs` (the Laravel ▸ Dumps data model: `DumpCategory`, `DumpEvent`, `DumpCounts`, `DumpExtStatus`), `insights.rs` (the Insights payloads), `error.rs` (`FrameError` / `IpcError`), `transport.rs` (feature-gated async helpers). Tests: `tests/frame_codec.rs`, `tests/wire_stability.rs`, `tests/roundtrip.rs`. Browse them on [GitHub](https://github.com/forjedio/yerd).
:::

## Transport

The default build of `yerd-ipc` has no transport at all. Enable it explicitly:

```toml
# yerdd / yerd / the Tauri backend depend on it like this
yerd-ipc = { path = "../../crates/yerd-ipc", features = ["transport"] }
```

In the crate's own `Cargo.toml`, `tokio` is `optional = true` and the feature simply turns it on:

```toml
[features]
default   = []
transport = ["dep:tokio"]
```

Keeping the codec runtime-free means tests of framing and wire shapes compile and run with no async runtime, and any consumer that only needs the *types* (for example, to share `Request`/`Response` definitions) pays nothing for `tokio`.

The transport helpers in `transport.rs` are generic over `tokio::io::AsyncRead` / `AsyncWrite` - they never name a concrete socket type. The concrete binding is done in the binaries with the [`interprocess`](https://crates.io/crates/interprocess) crate's `local_socket`, which maps to:

- **Unix domain socket** on macOS and Linux - `<runtime>/yerd.sock`, where `<runtime>` is resolved by `yerd-platform` (with the `/tmp/yerd-$UID` fallback when `XDG_RUNTIME_DIR` is unset). The daemon removes any stale socket file, then `restrict_to_owner`s it (`0o700` runtime dir plus an owner-only socket) because the IPC server performs no peer-credential check - file permissions are the access boundary.
- **Named pipe** on Windows - currently `yerd-<pid>` via `GenericNamespaced`.

The daemon side (`bin/yerdd/src/startup.rs`) selects the name per OS:

```rust
#[cfg(unix)]
let socket_path = dirs.runtime.join("yerd.sock");
// ... to_fs_name::<GenericFilePath>() ...
#[cfg(windows)]
let name = {
    let pipe = format!("yerd-{}", std::process::id());
    pipe.clone().to_ns_name::<GenericNamespaced>()? // namespaced pipe
};
let listener = ListenerOptions::new().name(name).create_tokio()?;
```

::: warning Windows client is not wired up yet
The `yerd` CLI derives the Unix socket path *identically* to the daemon, so they always agree. The Windows pipe name is PID-based and therefore not derivable by a client; the CLI returns `ClientError::DaemonUnreachable` on non-Unix targets today. This is tracked as a follow-up - treat full Windows client support as roadmap. See [Cross-Platform Model](./cross-platform).
:::

The accept loop is one `tokio::spawn` per connection, and a connection is a long-lived request/response stream - the daemon reads a `Request`, dispatches it, writes a `Response`, and loops until EOF (`bin/yerdd/src/ipc_server.rs`). The CLI typically does a single exchange and drops the connection.

## Framing

Every message is one **length-prefixed frame**: a 4-byte big-endian `u32` length followed by exactly that many payload bytes. The codec is byte-agnostic - it takes and returns `&[u8]` / `Vec<u8>` and never inspects the payload - so framing and the JSON codec are fully orthogonal.

```
+----------------+--------------------------------+
| len: u32 (BE)  | payload: `len` bytes           |
+----------------+--------------------------------+
   4 bytes          0 .. DEFAULT_MAX_FRAME
```

The maximum frame size is **16 MiB**:

```rust
/// 16 MiB - the default maximum frame size on both sides.
pub const DEFAULT_MAX_FRAME: usize = 16 * 1024 * 1024;
```

### Encoding

`encode_frame` validates the payload length against a caller-supplied `max` (inclusive - `len == max` is allowed) and prepends the big-endian length:

```rust
pub fn encode_frame(payload: &[u8], max: usize) -> Result<Vec<u8>, FrameError>;
```

It fails with `FrameError::TooLarge { size, max }` if the payload exceeds `max`, or `FrameError::PayloadOverflowsLengthPrefix { size }` if the length does not fit in the 4-byte prefix (only reachable on 64-bit hosts). Both sides default to `DEFAULT_MAX_FRAME`; the sender's cap lets it reject an oversized payload before it ever hits the wire, while the receiver enforces its own cap independently.

### Decoding - `FrameDecoder`

`FrameDecoder` is the stateful read side. You feed it socket bytes and pull complete frames:

```rust
let mut dec = FrameDecoder::new();          // DEFAULT_MAX_FRAME cap
dec.extend_from_slice(&chunk);              // append raw socket bytes
match dec.next_frame()? {
    Some(payload) => { /* one full frame; surplus stays buffered */ }
    None          => { /* header or body incomplete - read more */ }
}
```

It is built to survive the realities of stream sockets, all pinned in `tests/frame_codec.rs`:

| Situation | Behaviour |
| --- | --- |
| **Partial header** (< 4 bytes) | `next_frame()` returns `Ok(None)` |
| **Partial body** (header read, body short) | `Ok(None)` |
| **Multiple frames in one buffer** (pipelined) | successive `next_frame()` calls drain them in order |
| **Trailing surplus bytes** | kept buffered for the next frame; `buffered()` reflects the count |
| **Slow-loris, one byte at a time** | reassembles correctly over many `extend_from_slice` calls |
| **Declared length > `max`** | `Err(FrameError::TooLarge { size, max })`, decoder is **poisoned** |

::: details Decoder poisoning
When `next_frame` rejects an oversized declared length, the decoder is *poisoned*: it clears (and shrinks) its internal buffer to release memory, every later `next_frame()` returns the same `TooLarge` error, and `extend_from_slice` becomes a no-op. Because `buffered()` then returns 0, a subsequent EOF on a poisoned decoder surfaces through the transport layer as `IpcError::UnexpectedEof { bytes: 0 }`. Tested by `decoder_stays_poisoned_after_oversized`.
:::

An empty payload is a valid frame - `encode_frame(b"", _)` yields exactly `[0, 0, 0, 0]`.

## JSON codec

`message.rs` is a thin pair of `serde_json` wrappers that map errors into the IPC error space:

```rust
pub fn encode_message<T: Serialize>(value: &T) -> Result<Vec<u8>, IpcError>;     // -> IpcError::Encode
pub fn decode_message<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, IpcError>; // -> IpcError::Decode
```

The framing layer carries this UTF-8 JSON; the two never depend on each other.

## Message model

Both envelopes are `enum`s, **internally tagged on `type`**, `snake_case`, and `#[non_exhaustive]`:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Request { /* ... */ }
```

`#[non_exhaustive]` means consumers in other crates cannot exhaustively match, so new variants are additive without a breaking change.

The two derives differ in one respect: `Request` derives `Eq`, but **`Response` does not** - it is `PartialEq` only. `Response::Dumps` carries `DumpEvent`s whose `payload` is an opaque `serde_json::Value` (which can hold floats, so it is `PartialEq` but not `Eq`). `PartialEq` is all the wire-stability round-trips need on the response side.

### Request (client → daemon)

The variant set is the daemon's whole RPC surface - liveness, site management, PHP version management, **database/cache service management**, **SQL database administration**, **mail capture**, **dump telemetry**, **Insights**, **Cloudflare Tunnel sharing**, status/doctor, and daemon lifecycle. A representative sample with its exact wire shape (the full list of tags lives in `request.rs`):

| Variant | Wire JSON |
| --- | --- |
| `Ping` | `{"type":"ping"}` |
| `ListSites` | `{"type":"list_sites"}` |
| `Park { path }` | `{"type":"park","path":"/srv/foo"}` |
| `Link { name, path }` | `{"type":"link","name":"foo","path":"/srv/foo"}` |
| `SetPhp { name, version }` | `{"type":"set_php","name":"foo","version":"8.3"}` (pins the site's version) |
| `ClearPhp { name }` | `{"type":"clear_php","name":"foo"}` (clears the pin so the site follows the global default: unpins a linked site, or drops `php` from a parked site's override; also recorded in the project's `.yerd.local.toml`, when it has a `.yerd.toml`) |
| `SetSecure { name, secure }` | `{"type":"set_secure","name":"foo","secure":true}` |
| `SetWebRoot { name, path: Option }` | `{"type":"set_web_root","name":"foo","path":"public"}` or `…,"path":null` (reset to auto-detect) |
| `AddDomain { name, domain }` | `{"type":"add_domain","name":"foo","domain":"api.foo.test"}` (exact host or single-label wildcard `*.foo.test`) |
| `RemoveDomain { name, domain }` | `{"type":"remove_domain","name":"foo","domain":"api.foo.test"}` (refused for a site's last exact domain) |
| `SetPrimaryDomain { name, domain }` | `{"type":"set_primary_domain","name":"foo","domain":"corp.foo.test"}` (exact host only, never a wildcard; auto-added if absent) |
| `ResetDomains { name }` | `{"type":"reset_domains","name":"foo"}` (back to apex only) |
| `InstallPhp { version, confirm_legacy }` | `{"type":"install_php","version":"8.5"}` (`confirm_legacy` defaults `false` and is skipped on the wire; `{"type":"install_php","version":"7.4","confirm_legacy":true}` to install a legacy minor) |
| `InstallPhpStreamed { version, confirm_legacy }` | `{"type":"install_php_streamed","version":"8.5"}` (same `confirm_legacy` convention; replies `JobStarted`; poll `JobStatus`) |
| `UpdatePhp { version: Option }` | `{"type":"update_php","version":"8.5"}` or `…,"version":null` |
| `SetPhpSettings { settings }` | `{"type":"set_php_settings","settings":{…}}` |
| `SetPhpVersionSettings { version, settings }` | `{"type":"set_php_version_settings","version":"8.3","settings":{…}}` (per-version overrides; `""` removes → falls back to global) |
| `SetPhpDirectives { version, directives }` | `{"type":"set_php_directives","version":"8.3","directives":{"xdebug.mode":"debug"}}` (free-form ini directives; `""` removes) |
| `SetPhpPoolSettings { version, settings }` | `{"type":"set_php_pool_settings","version":"8.4","settings":{"max_children":"32"}}` (FPM pool settings, currently only `max_children` at `1..=1024`; `""` resets to the default of 16; never reaches the CLI ini) |
| `SetXdebug { version: Option, enabled, modes: Option, start: Option }` | `{"type":"set_xdebug","version":"8.4","enabled":true,"modes":["debug","profile"],"start":"trigger"}` or minimally `{"type":"set_xdebug","enabled":false}` (the [bundled Xdebug](../guide/xdebug) toggle; an omitted `version` means the default PHP, omitted `modes`/`start` keep the version's current value; replies `PhpVersions`) |
| `AddPhpExtension { version, path, name: Option, zend }` | `{"type":"add_php_extension","version":"8.5","path":"/a/scrypt.so","name":null,"zend":false}` |
| `RemovePhpExtension { version, name }` | `{"type":"remove_php_extension","version":"8.5","name":"scrypt"}` |
| `ListPhpExtensions` | `{"type":"list_php_extensions"}` (replies `PhpExtensions { by_version }`) |
| `ListServices` / `AvailableServices` | `{"type":"list_services"}` / `{"type":"available_services"}` |
| `InstallService { service, version }` | `{"type":"install_service","service":"redis","version":"8"}` |
| `ChangeServiceVersion { service, version }` | `{"type":"change_service_version","service":"redis","version":"8.1"}` |
| `UpdateService { service }` | `{"type":"update_service","service":"redis"}` (moves to the newest patch label on the installed release line, keeping the datadir; restarts only if running; replies `Ok`, or `NotFound` when already on the newest patch) |
| `UninstallService { service, version, purge }` | `{"type":"uninstall_service","service":"redis","version":"8","purge":false}` |
| `StartService` / `StopService` / `RestartService` | `{"type":"start_service","service":"redis"}` (and `stop_`/`restart_`) |
| `SetServicePort { service, port, secondary }` | `{"type":"set_service_port","service":"redis","port":6380}` |
| `SetServiceOverrides { service, overrides }` | `{"type":"set_service_overrides","service":"mysql","overrides":{"max_connections":"500","sql_mode":""}}` (free-form engine config directives, merged into the instance; `""` removes a key; takes effect on the next start/restart, nothing is restarted implicitly) |
| `ServiceOverrides { service }` | `{"type":"service_overrides","service":"mysql"}` (replies `ServiceOverrides { overrides }`) |
| `AddRouteRule { site, prefix, target }` | `{"type":"add_route_rule","site":"portal","prefix":"/api","target":"api/index.php"}` (target is relative to the served root; never absolute, never containing `..`) |
| `RemoveRouteRule { site, prefix }` | `{"type":"remove_route_rule","site":"portal","prefix":"/api"}` |
| `ListRoutes` | `{"type":"list_routes"}` (replies `Routes { rules }`) |
| `SetResponseHeader { site, name, value }` | `{"type":"set_response_header","site":"api","name":"Access-Control-Allow-Origin","value":"https://app.test"}` (`site` names a site or whole-host proxy, a site winning over a same-named proxy; replaces its existing entry with that name, ignoring case; validated by the daemon) |
| `RemoveResponseHeader { site, name }` | `{"type":"remove_response_header","site":"api","name":"Access-Control-Allow-Origin"}` (`site` as for `SetResponseHeader`; name matched ignoring case) |
| `ListResponseHeaders` | `{"type":"list_response_headers"}` (replies `ResponseHeaders { headers }`) |
| `ServiceLogs { service, lines }` | `{"type":"service_logs","service":"redis","lines":100}` |
| `ListDatabases { service }` | `{"type":"list_databases","service":"mysql"}` |
| `CreateDatabase` / `DropDatabase` | `{"type":"create_database","service":"mysql","name":"app"}` (and `drop_database`) |
| `BackupDatabase { service, name, path }` | `{"type":"backup_database","service":"mysql","name":"app","path":"/tmp/app.sql"}` (gzip when `path` ends in `.gz`) |
| `RestoreDatabase { service, name, path, replace, skip_snapshot }` | `{"type":"restore_database","service":"mysql","name":"app","path":"/tmp/app.sql","replace":true}` (`replace` and `skip_snapshot` default `false` and are skipped; with `replace: true` an existing database is first saved as an unnamed safety snapshot unless `skip_snapshot`, then dropped and recreated, or created when missing, before the replay; without it, as older clients send, the file is replayed into the existing database with no drop or create; a `.gz` source is gunzipped and a source that is not SQL text is refused before anything runs) |
| `ImportDatabase { service, name, path }` | `{"type":"import_database","service":"mysql","name":"app","path":"/tmp/app.sql.gz"}` (creates the database when missing, never drops; replies `JobStarted`; poll `JobStatus`) |
| `CreateDbSnapshot { service, name, snapshot_name: Option }` | `{"type":"create_db_snapshot","service":"mysql","name":"app","snapshot_name":"before"}` (`snapshot_name` skipped when `None`; replies `JobStarted`) |
| `ListDbSnapshots { service, name }` | `{"type":"list_db_snapshots","service":"mysql","name":"app"}` (replies `DbSnapshots { snapshots, keep }`, newest first) |
| `RestoreDbSnapshot { service, name, id, skip_snapshot }` | `{"type":"restore_db_snapshot","service":"mysql","name":"app","id":"20261209T143005000Z"}` (safety snapshot unless `skip_snapshot`, then drop, recreate, replay; `skip_snapshot` defaults `false` and is skipped; replies `JobStarted`) |
| `DeleteDbSnapshot { service, name, id }` | `{"type":"delete_db_snapshot","service":"mysql","name":"app","id":"20261209T143005000Z"}` (replies `Ok`) |
| `SetDbSnapshotKeep { keep }` | `{"type":"set_db_snapshot_keep","keep":10}` (replies `Ok`; `0` is refused with `InvalidSetting`) |
| `OpenAdminer { service, database: Option }` | `{"type":"open_adminer","service":"mysql","database":"app"}` (`database` skipped when `None`; replies `AdminerUrl { url }`, a single-use login URL valid for 30 seconds; refused with `NotFound` when Adminer or the default PHP version isn't installed, `AlreadyExists` when a site or proxy uses Adminer's domain, `InvalidPath` for a bad database name, `InvalidSetting` when the web proxy isn't running or `.test` names don't resolve, and the `yerd db` errors for the service) |
| `SetWebToolDomain { tool, domain }` | `{"type":"set_web_tool_domain","tool":"adminer","domain":"db.test"}` (replies `Ok`; an unknown tool is `NotFound`, a wildcard or a domain outside the TLD is `InvalidSetting`, a domain a site or proxy uses is `AlreadyExists`; the tool's default domain restores it) |
| `ListBuckets` | `{"type":"list_buckets"}` (replies `Buckets { buckets }`) |
| `CreateBucket { name }` | `{"type":"create_bucket","name":"assets"}` (replies `Ok`) |
| `DropBucket { name }` | `{"type":"drop_bucket","name":"assets"}` (replies `BucketDropped { objects_removed }`) |
| `BucketStats { name }` | `{"type":"bucket_stats","name":"assets"}` (replies `BucketStats { objects, bytes }`) |
| `S3Credentials { show_secret }` | `{"type":"s3_credentials","show_secret":false}` (replies `S3Credentials`) |
| `Status` | `{"type":"status"}` |
| `Diagnose` / `DoctorFix` | `{"type":"diagnose"}` / `{"type":"doctor_fix"}` |
| `RestartDaemon` | `{"type":"restart_daemon"}` (Unix-only re-exec) |
| `ListMails` | `{"type":"list_mails"}` |
| `GetMail { id }` | `{"type":"get_mail","id":"000001"}` |
| `ClearMails` | `{"type":"clear_mails"}` |
| `DeleteMails { ids }` | `{"type":"delete_mails","ids":["000001"]}` |
| `MarkMailsRead { ids }` | `{"type":"mark_mails_read","ids":["000001"]}` |
| `SetMailPort { port }` | `{"type":"set_mail_port","port":2525}` |
| `SetMailEnabled { enabled }` | `{"type":"set_mail_enabled","enabled":true}` |
| `SetMcpEnabled { enabled }` | `{"type":"set_mcp_enabled","enabled":true}` |
| `SetLanguage { language }` | `{"type":"set_language","language":"fr"}` |
| `SetSiteLan { site, open }` | `{"type":"set_site_lan","site":"shop","open":true}` (`site` is a site name or one of its hosts; opening keeps the site's saved `[lan_ports]` port or takes the first free one in `7400-7599` and replies `LanSite`, a full range is `port_in_use`; closing replies `Ok` and is a no-op for a site that isn't open) |
| `ListLanSites` | `{"type":"list_lan_sites"}` (replies `LanSites { active, running, sites }`: every open site, sorted by name, whether LAN mode is serving them now, and whether the daemon started in LAN mode at all, which stays true when no LAN address was found) |
| `ListDumps { since_id }` | `{"type":"list_dumps","since_id":0}` |
| `ClearDumps` | `{"type":"clear_dumps"}` |
| `DeleteDump { id }` | `{"type":"delete_dump","id":1}` |
| `SetDumpsEnabled { enabled }` | `{"type":"set_dumps_enabled","enabled":true}` |
| `SetDumpsPort { port }` | `{"type":"set_dumps_port","port":2304}` |
| `SetDumpFeature { feature, enabled }` | `{"type":"set_dump_feature","feature":"queries","enabled":true}` |
| `SetDumpsPersist { persist }` | `{"type":"set_dumps_persist","persist":true}` |
| `DumpsStatus` | `{"type":"dumps_status"}` |
| `InsightsStatus` | `{"type":"insights_status"}` (replies `InsightsStatus`) |
| `SetInsightsEnabled { site, enabled }` | `{"type":"set_insights_enabled","site":"blog","enabled":true}` (starts or stops [Insights](../guide/laravel-dumps) recording for one site; disabling flushes that site first; replies `Ok`) |
| `SetInsightsThresholds { thresholds }` | `{"type":"set_insights_thresholds","thresholds":{"n_plus_one_min":5,"duplicate_min":2,"slow_query_ms":100,"large_read_rows":1000,"max_queries":50}}` (every value at least 1, `duplicate_min` at least 2; applies to new requests only; replies `Ok`) |
| `InsightsOverview { site, range }` | `{"type":"insights_overview","site":"blog","range":"1h"}` (`range` is `"5m"`, `"1h"` or `"24h"`; replies `InsightsOverview`) |
| `ListInsightsRequests { site, range, query: Option, sort, limit }` | `{"type":"list_insights_requests","site":"blog","range":"24h","query":"orders","sort":"slowest","limit":10}` (`query` skipped when `None`; `sort` is `"recent"` or `"slowest"`; `limit` is clamped to 500; replies `InsightsRequests`) |
| `GetInsightsRequest { site, request_id, ts_ms }` | `{"type":"get_insights_request","site":"blog","request_id":"0123456789abcdef0000000000000001","ts_ms":1}` (`ts_ms` picks the one hour file to read; an unknown id is `not_found`; replies `InsightsRequest`) |
| `DismissInsightsIssue { site, key, dismissed }` | `{"type":"dismiss_insights_issue","site":"blog","key":"00000000000000ff","dismissed":true}` (`key` is the 16-char hex issue key; replies `Ok`) |
| `ClearInsights { site }` | `{"type":"clear_insights","site":"blog"}` (deletes the site's recorded data in memory and on disk; replies `Ok`) |
| `ListTools` | `{"type":"list_tools"}` |
| `CheckToolUpdates` | `{"type":"check_tool_updates"}` (polls every installed tool for a newer release now, the same poll as the 12-hour tick; replies `Tools`) |
| `InstallTool { tool }` | `{"type":"install_tool","tool":"node"}` |
| `UninstallTool { tool }` | `{"type":"uninstall_tool","tool":"bun"}` |
| `InstallNode { version }` | `{"type":"install_node","version":"24"}` (blocking; major, minor, exact, `node`, `lts/*`, or `lts/<codename>`; the CLI sends it only with `--json`) |
| `SetNodeVersion { version, site: Option }` | `{"type":"set_node_version","version":"22.9.0","site":"blog"}` or `…,"site":null` (global default) |
| `ListNode` | `{"type":"list_node"}` (replies `NodeVersions { installed }`; disk only) |
| `AvailableNode` | `{"type":"available_node"}` (replies `AvailableNode { majors }`; fetches the nodejs.org index on demand) |
| `InstallNodeStreamed { version, update }` | `{"type":"install_node_streamed","version":"22"}` (`update` defaults `false` and is skipped; `…,"update":true` replaces older patches of that major when the new patch is the newest installed one; replies `JobStarted`) |
| `UninstallNode { version }` | `{"type":"uninstall_node","version":"22.9.0"}` (one exact release; replies `NodeVersions`) |
| `ClearNodeVersion { site }` | `{"type":"clear_node_version","site":"blog"}` (removes the saved preference; idempotent; replies `Ok`) |
| `NodeSite { site }` | `{"type":"node_site","site":"blog"}` (replies `NodeSite`) |
| `NodeSites` | `{"type":"node_sites"}` (replies `NodeSites { sites }`, one entry per routed site) |
| `ReleaseNotes` | `{"type":"release_notes"}` (replies `ReleaseNotes`; the running release's notes plus up to 5 earlier stable releases, read from the CDN `release-notes/<tag>.json` files and cached for 6 hours; a failed refresh serves the stale value, and `internal` is returned only with nothing cached) |
| `Contributors` | `{"type":"contributors"}` (replies `Contributors`; GitHub contributors with bots removed, cached for 24 hours, stale on failure like `ReleaseNotes`) |
| `SetSiteFavourite { site, favourite }` | `{"type":"set_site_favourite","site":"blog","favourite":true}` (stars or unstars a site in the GUI; idempotent, not validated against live sites; replies `Ok`) |
| `GetExternalApps` | `{"type":"get_external_apps"}` (replies `ExternalApps` with the stored editor and terminal preferences) |
| `SetExternalApp { kind, site: Option, choice: Option }` | `{"type":"set_external_app","kind":"editor","site":"blog","choice":{"kind":"custom","target":"/Applications/Nova.app","name":"Nova"}}` (`kind` is `editor` or `terminal`; `site` sets a per-site editor override and is refused for `terminal`; `choice` is an `AppChoice` tagged on `"kind"`: `{"kind":"system"}`, `{"kind":"known","id":"zed"}` or `{"kind":"custom","target","name"}`, validated by the daemon; `site` and `choice` are skipped when `None`, and a missing `choice` clears the slot; site keys are lowercased and not checked against live sites; replies `ExternalApps` with the new state) |
| `ListWorktrees { site: Option }` | `{"type":"list_worktrees","site":"shop"}` (`site` skipped when `None`; replies `Worktrees`) |
| `WorktreeAdd { spec }` | `{"type":"worktree_add","spec":{"site":"shop","branch":"feature/a","migrate":true,"wait":true,"timeout_seconds":300}}` (`spec` also takes `base`, `git_args`, `build` and `db`, each skipped when unset; `branch` and `git_args` can't be combined; replies `WorktreeProvision`) |
| `WorktreeWait { path, timeout_seconds }` | `{"type":"worktree_wait","path":"/w/a","timeout_seconds":300}` (`timeout_seconds` defaults to 300; replies `WorktreeProvision`) |
| `WorktreeSetup { path, build: Option, db: Option, migrate: Option }` | `{"type":"worktree_setup","path":"/w/a","build":"skip","db":"clone-main","migrate":true}` (an option left out keeps what the unfinished setup was asked for; replies `JobStarted`) |
| `WorktreeSetDatabase { path, db, migrate: Option }` | `{"type":"worktree_set_database","path":"/w/a","db":"share"}` (replies `JobStarted`) |
| `WorktreeRemove { path, force, drop_database }` | `{"type":"worktree_remove","path":"/w/a","force":true,"drop_database":true}` (both flags default `false` and are skipped; replies `WorktreeRemoved`) |
| `SetWorktreeLocation { location }` | `{"type":"set_worktree_location","location":"sibling"}` (`inside` or `sibling`; replies `Ok`) |
| `CreateSite { spec }` | `{"type":"create_site","spec":{"name":"blog","parent_dir":"/srv","php":"8.3","secure":false,"framework":{"framework":"wordpress",…}}}` (replies `JobStarted`; poll `JobStatus`) |
| `AvailableWordpressVersions` | `{"type":"available_wordpress_versions"}` |
| `MintWordpressLoginToken { site }` | `{"type":"mint_wordpress_login_token","site":"blog"}` |
| `SetWordpressAutoLogin { name, enabled, user: Option }` | `{"type":"set_wordpress_auto_login","name":"blog","enabled":true,"user":"admin"}` |
| `WordpressAdminUsers { site }` | `{"type":"wordpress_admin_users","site":"blog"}` |
| `ProjectConfigDraft { path }` | `{"type":"project_config_draft","path":"/p/acme"}` (replies `ProjectConfig`; the existing `.yerd.toml`, else a draft from the site at that folder, else defaults) |
| `ApplyProjectConfig { path, contents: Option }` | `{"type":"apply_project_config","path":"/p/acme"}` or `…,"contents":"php = \"8.4\"\n"}` (`contents` skipped when `None`; replies `JobStarted`; poll `JobStatus`) |
| `ExportProjectConfig { site, dir: Option }` | `{"type":"export_project_config","site":"acme"}` or `…,"dir":"/p/acme"}` (`dir` skipped when `None`; writes the site's settings to its `.yerd.toml`, then deletes its `.yerd.local.toml`; replies `ProjectConfig`) |
| `MigrationPreview { path, tool: Option }` | `{"type":"migration_preview","path":"/p/acme"}` or `…,"tool":"envkit"}` (another tool's settings for the folder as a `.yerd.toml`; replies `MigrationPreview`) |
| `MigrationCandidates { root: Option }` | `{"type":"migration_candidates"}` or `{"type":"migration_candidates","root":"/u/Sites"}` (sites another tool has settings for; replies `MigrationCandidates`) |
| `MigrationPlan { tool }` | `{"type":"migration_plan","tool":"lerd"}` (the bulk import dry run; replies `MigrationPlan`) |
| `ApplyMigration { tool, trust_processes }` | `{"type":"apply_migration","tool":"herd"}` or `{"type":"apply_migration","tool":"lerd","trust_processes":{"/p/acme":"sha256:ab"}}` (`trust_processes` skipped when empty; replies `JobStarted`; poll `JobStatus`) |
| `RunTinker { site, code }` | `{"type":"run_tinker","site":"app","code":"User::count()"}` (runs the code once through `php artisan tinker` in a Laravel site; the code goes to the child on stdin; replies `JobStarted` for a **private** job; poll `JobStatus`) |
| `AgentJobStatus { job_id, cursor }` | `{"type":"agent_job_status","job_id":"job-3","cursor":0}` (`JobStatus` for `yerd mcp`: a private job such as a Tinker run answers `NotFound`, exactly like an unknown id) |

Database `name` has operation-specific validation. `CreateDatabase` uses Yerd's
portable creation allowlist. `DropDatabase`, `BackupDatabase`, `RestoreDatabase`,
`ImportDatabase` and the snapshot requests address an existing engine database and
preserve the supplied name exactly; only an empty name or embedded NUL is
rejected. `RestoreDatabase` with `replace: true` and `RestoreDbSnapshot` drop and
recreate the target before replaying, and `ImportDatabase` never drops an existing
one; when the target is missing, these three create it, and then the name must
pass the strict creation allowlist. `RestoreDatabase` without `replace` neither
drops nor creates, and a missing target is refused with `NotFound`. A daemon
older than the `replace` field ignores it and replays without dropping, so the
CLI/GUI and the daemon must be upgraded together (Yerd ships them together). Drop, restore and import refuse engine system databases.
Before a replacing restore (`RestoreDatabase` with `replace: true`, or
`RestoreDbSnapshot`) drops an existing database, the daemon saves its current
state as an unnamed snapshot. If that fails the restore fails before anything is
dropped, and the error says nothing was changed. The safety snapshot counts
toward the keep-count, and its prune never removes it or the snapshot being
restored. `skip_snapshot: true` (the CLI's `--no-snapshot`) skips it; the GUI
never sends it. A daemon older than `skip_snapshot` ignores the field.
`ListDatabases` returns exact decoded names in `DatabaseSummary`, including
surrounding whitespace and line breaks. `DbSnapshotSummary` is
`{ id, name: Option, created_at, size_bytes }` (`name` skipped when `None`,
`created_at` in Unix seconds UTC); the snapshot id is the file stem
`YYYYMMDDTHHMMSSmmmZ[-<name>]` (UTC, with milliseconds) and is validated by the daemon, so a client cannot
address a path outside the snapshot directory.

Note `Unpark { path: String }` deliberately uses a `String`, not `PathBuf`: clients echo a value straight back from `Response::Parked`, and an exact-identity match avoids lossy path normalisation (the daemon does not canonicalise it).

::: info Legacy PHP support: an additive `confirm_legacy` field
`InstallPhp` and `InstallPhpStreamed` both gained `confirm_legacy: bool`
(`#[serde(default, skip_serializing_if = "std::ops::Not::not")]`, last field):
`false` is the default and is skipped on the wire, so an install of a supported
version is byte-identical to before the field existed, and an old client's
payload (missing the field entirely) decodes with `confirm_legacy: false`. The
daemon requires `confirm_legacy: true` to install an out-of-support [legacy
version](../guide/php-versions#legacy-php-versions) (7.4 / 8.0 / 8.1) and
otherwise replies `Response::Error { code: ErrorCode::LegacyRestricted, .. }`.
:::

`CreateSite { spec: CreateSiteSpec }` is the wizard's entry point (both Laravel and WordPress): `CreateSiteSpec` carries the shared fields (`name`, `parent_dir`, `php`, `secure`) plus a `framework: Framework` enum internally tagged on `"framework"` (`"laravel"` with `LaravelOptions` - including an optional `node` release to build frontend assets with and save as the site's Node preference, omitted for the default - `"wordpress"` with `WordPressOptions` - core version, locale, admin credentials, database engine/name/table-prefix). It replies `JobStarted { job_id }` immediately; the caller polls `Request::JobStatus { job_id }` (streamed via `Response::JobProgress`) the same way `InstallPhpStreamed`/`InstallToolStreamed` do. See [`yerdd`'s WordPress support section](./binaries/yerdd#wordpress-support) for what runs behind the job.

### Response (daemon → client)

```rust
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Response {
    Pong,
    Ok,                                           // generic mutation success
    Sites { sites: Vec<Site> },
    Error { code: ErrorCode, message: String },
    Parked { paths: Vec<String> },
    LanSite { site: LanSite },                    // SetSiteLan { open: true }
    LanSites { active: bool, running: bool, sites: Vec<LanSite> }, // sorted by site name
    Info { dns_addr, tld, ca_path, ca_fingerprint, http_port, https_port },
    PhpVersions { installed, default, updates, settings, version_settings, directives, pool, ffi_versions, libvips_found, xdebug, xdebug_versions },
    AvailablePhp { available, installed, legacy },
    PhpExtensions { by_version },                  // version → [PhpExtInfo{name,path,zend,present}]
    Status { report: Box<StatusReport> },         // boxed: large payload
    Diagnoses { items: Vec<Diagnosis> },
    DoctorFix { report: FixReport },
    Services { services: Vec<ServiceStatus> },
    AvailableServices { services: Vec<ServiceAvailability> },
    ServiceOverrides { overrides: BTreeMap<String, String> },  // name → value, in name order
    Routes { rules: Vec<RouteRuleEntry> },        // every site's path-prefix routing rules
    ResponseHeaders { headers: Vec<ResponseHeaderEntry> }, // every site's and whole-host proxy's custom response headers
    ServiceLogs { lines: Vec<String> },
    Databases { databases: Vec<DatabaseSummary> },
    Buckets { buckets: Vec<BucketSummary> },      // sorted by name
    BucketStats { objects: u64, bytes: u64 },
    BucketDropped { objects_removed: u64 },
    S3Credentials { endpoint, access_key, secret_key: Option<String> }, // secret skipped when None
    Mails { mails: Vec<MailSummary> },
    Mail { mail: Box<MailDetail> },               // boxed: large payload
    Tools { tools: Vec<ToolStatus> },             // installable dev tools
    NodeVersions { installed: Vec<NodeRelease> },  // ListNode / UninstallNode
    AvailableNode { majors: Vec<MajorLine> },     // newest major first
    NodeSite { preference, project_file, effective, source, error },
    NodeSites { sites: Vec<NodeSiteEntry> },      // NodeSite fields plus `site`, router order
    ReleaseNotes { current: Option<Box<ReleaseNotesEntry>>, earlier: Vec<ReleaseNotesEntry> }, // `current` skipped when absent
    Contributors { contributors: Vec<Contributor>, total: u32 }, // GitHub order, bots excluded
    WordpressVersions { versions: Vec<WordPressVersionInfo> },
    WordpressLoginToken { token: String },
    WordpressAdminUsers { users: Vec<WordPressAdminUser> },
    Dumps {
        events: Vec<DumpEvent>,
        removed_ids: Vec<u64>,
        counts: DumpCounts,
        latest_id: u64,
        min_live_id: u64,
    },
    DumpsStatus {
        enabled: bool,
        port: u16,
        running: bool,
        persist: bool,
        extensions: Vec<DumpExtStatus>,
        counts: DumpCounts,
        features: BTreeMap<String, bool>,
    },
    InsightsStatus { sites: Vec<String>, thresholds: InsightsThresholds, capture_enabled: bool, open_issues: u32 },
    InsightsOverview { overview: Box<InsightsOverview> },        // boxed: large payload
    InsightsRequests { requests: Vec<InsightsRequestSummary> },
    InsightsRequest { request: Box<InsightsRequestDetail> },     // boxed: large payload
    JobStarted { job_id: JobId },                 // CreateSite / InstallToolStreamed / InstallPhpStreamed / InstallNodeStreamed
    JobProgress { state: JobState, /* phase label, … */ },  // streamed updates
    AdminerUrl { url: String },                   // OpenAdminer: single-use login URL
    ExternalApps { prefs: Box<ExternalAppPrefs> }, // GetExternalApps / SetExternalApp
    Worktrees { worktrees: Vec<WorktreeInfo>, kept_databases: Vec<KeptWorktreeDatabase>, location: WorktreeLocation },
    WorktreeProvision { provision: Box<WorktreeProvision> }, // flattened: its fields sit beside "type"
    WorktreeRemoved { database: WorktreeDatabaseOutcome, warnings: Vec<String> },
}
```

`Response::Ok` is the generic success for mutating requests (`Park`, `Link`, `Unlink`, `SetPhp`, `SetSecure`, `SetWebRoot`, …). The large `StatusReport` is boxed so it does not bloat every `Response` value; `Box<T>` serializes transparently, so the wire bytes are unchanged.

::: info The `Site` payload gained a field additively
`Site` (inside `Response::Sites`) gained an optional `web_subpath` after `document_root`. It is **skipped when empty**, so a root-served site's JSON is byte-identical to before the field existed - the wire-stability goldens for the empty case are unchanged, and only the non-empty case (`"web_subpath":"public"`) added a new pin. Old clients ignore the field; no `PROTOCOL_VERSION` bump was needed.
:::

::: info WordPress fields on `Site` and `SiteEntry`
`Site` gained `wp_auto_login: bool` and `wp_auto_login_user: Option<String>`, both skipped on the wire when absent/`false` - same additive, no-bump pattern as `web_subpath`. `Response::Sites`'s per-entry payload (`SiteEntry`, `#[serde(flatten)]` over `Site`) separately gained `is_wordpress: bool`, also skipped when `false` - it's a runtime detection fact (see `wordpress_detect`, [`yerdd`'s WordPress support](./binaries/yerdd#wordpress-support)), not a persisted config field, so it lives on the response wrapper rather than the config-backed `Site` itself.
:::

::: info Domain fields on `SiteEntry`, and `StatusReport.shadows`
The multi-domain feature adds three more `SiteEntry` fields alongside `is_wordpress`: `primary_domain: Option<String>` (the canonical FQDN, populated only when it differs from the default `{name}.{tld}` apex), `domains: Vec<String>` (the full routable set, populated only for a customized site), and `apex_shadowed_by: Option<String>` (the other site claiming this apex, if any). All three are skipped when default/empty, so a default site's `Response::Sites` bytes are byte-identical to before - same additive, no-bump pattern as `web_subpath`. Separately, `StatusReport` gained `shadows: Vec<DomainShadow>` (skipped when empty): one `DomainShadow { site, shadowed_by }` per site that lost a domain to another when the router was built, which `yerd doctor` surfaces as a `DomainShadowed` warning. The four domain mutators (`AddDomain` / `RemoveDomain` / `SetPrimaryDomain` / `ResetDomains`) reply with the generic `Ok`.
:::

::: info Git worktrees
`SiteEntry` gained `worktree: Option<SiteWorktree>` (last field, skipped when `None`, so an ordinary site's bytes are unchanged): `{ parent: Option, branch, state, created_by_yerd, database: Option }`. `parent` is skipped once the main site is gone, `state` is `adding`, `pending`, `provisioned`, `ready`, `failed`, `needs_setup` or `missing`, and `database` (`{ service, name }`) is the worktree's own database on one of Yerd's services.

`WorktreeInfo` in `Worktrees` carries the same fields flattened between `path`, `site` (skipped while the folder is missing), `domain` and `failure` (why the last setup failed). `kept_databases` (skipped when empty) lists databases left behind by removed worktrees, as `{ parent: Option, branch, database }`.

`db` is one of `share`, `auto`, `empty`, `clone-main`, `clone-<branch>`, `reuse`, `reset` and `reseed`; `build` is `auto`, `skip`, `script:<name>` or `worker:<name>`. `WorktreeProvision` is `{ provisioned, ready, state, job_id: Option, path: Option, output, note: Option }`, where `path` is the worktree's folder; running out of time is this reply with `ready: false`, not an error. `WorktreeRemoved.database` is tagged on `"outcome"`: `{"outcome":"none"}`, or `kept` or `dropped` with the `database`.

Two error codes are returned only for these requests: `worktree_dirty` (removal without `force` of a worktree with uncommitted changes) and `database_kept` (the chosen mode would replace an existing isolated database). All of it is additive, with no `PROTOCOL_VERSION` bump.
:::

::: info Sites open on the LAN
`SetSiteLan` and `ListLanSites` serve [`yerd lan open`](../reference/cli/lan#opening-a-site-on-its-own-port). Both reply with `LanSite { site, port, url: Option, listening, warnings }`: `url` (`http://<lan-ip>:<port>`) is skipped while LAN mode is off or the LAN address is unknown, `listening` says whether the daemon holds the port right now, and `warnings` (skipped when empty) is a list of `LanWarning` values tagged on `"kind"`: `{"kind":"local_env_url","key":"APP_URL"}` when that `.env` key points at a host under the configured TLD, and `{"kind":"vite"}` when the site has a `vite.config.*`. `SiteEntry` gained `lan_port: Option<u16>` (last field, skipped when `None`) so site lists can mark open sites. All of it is additive, with no `PROTOCOL_VERSION` bump; byte shapes are pinned in `tests/wire_stability.rs`.

`ClearPhp` serves `yerd use <site> --default`. `SiteEntry` gained `php_pinned: bool` (skipped when `false`): `true` when the site's PHP version was chosen for it, `false` when it follows the global default. `Site`'s own serde shape has no pin, so decoding a `SiteEntry` copies `php_pinned` into the embedded `Site`. Both are additive, with no `PROTOCOL_VERSION` bump.
:::

::: info Favourites on `SiteEntry`
`SiteEntry` gained `favourite: bool` (last field, skipped when `false`): whether the user starred the site in the GUI, read from the config's `[favourites]` table. The matching mutator is `Request::SetSiteFavourite { site, favourite }`, which replies `Ok`. Same additive, no-bump pattern as `web_subpath`.
:::

::: info Framework on `SiteEntry`
`SiteEntry` gained `framework: Option<SiteFramework>` (after `favourite`, skipped when `None`): the framework detected at the site's project root, one of `"laravel"`, `"wordpress"`, `"symfony"`, `"statamic"`, `"craft"` or `"drupal"`. It is served from a daemon cache refreshed on every router rebuild, like `is_wordpress`, and a `WordPress` site always reports `"wordpress"`. A newer daemon may add values, so a strict older client decoding this enum fails closed; the GUI, CLI and daemon ship together.
:::

::: info Added time on `SiteEntry`
`SiteEntry` gained `added_at: Option<u64>` (after `framework`, skipped when `None`): when the site was added to Yerd, as Unix seconds - when it was linked or created, or when the daemon first found it in a parked folder. It is read from the config's `[added]` table, and a site that predates the record (stored as `0`) reports `None`, like a site with no entry. The GUI's Overview sorts its **Recently added** list by it. There is no matching mutator; the daemon stamps the time itself. Same additive, no-bump pattern as `web_subpath`.
:::

::: info Update availability on `ToolStatus` and `CloudflaredStatus`
`ToolStatus` (in `Response::Tools`) gained `update_available: Option<String>` (last field, skipped when `None`): the newer published version of a Yerd-managed, installed tool, matching `PhpPoolStatus::update_available`. Separately, the `cloudflared` status carried by `Response::Tunnels` (`CloudflaredStatus`) gained the same `update_available` field, set only for the Yerd-managed binary; a `cloudflared` found on `PATH` always omits it. Both are served from a daemon cache that a notify-only poll refreshes every 12 hours, so `ListTools` and `TunnelStatus` never touch the network. Same additive, no-bump pattern as `external_path`.
:::

::: info Tool update count and last check on `StatusReport`
`StatusReport` gained `tool_updates: u32` (skipped when `0`) and `tools_checked_at: Option<u64>` (skipped when `None`), after `node_updates`. `tool_updates` counts the installed, Yerd-managed tools (Node excluded) with a newer release, from the daemon's cached check with no network, for the sidebar's Tooling badge. `tools_checked_at` is the Unix time of the last tool update poll that reached upstream (or had nothing to poll), `None` until the first since the daemon started. `CheckToolUpdates` runs that poll on demand. Same additive, no-bump pattern as `node_updates`.
:::

::: info Service patch updates
`Request::UpdateService { service }` moves an installed engine to the newest published label on its release line (`17.10` to `17.12`, never `17` to `18`), keeping its datadir, and restarts it only if it was running. A failed start restores the previous label. It replies `Ok`, or `NotFound` when nothing newer is published. `ServiceStatus` gained `update_available: Option<String>` (last field, skipped when `None`): the newer label from the daemon's cached 12-hour check, with no network. `StatusReport` gained `service_updates: u32` (skipped when `0`, after `tool_updates`): the number of rows with `update_available`, for the sidebar's Services badge. All additive; no `PROTOCOL_VERSION` bump.

`Request::SetServicePort` gained `secondary: bool` (`#[serde(default, skip_serializing_if = "std::ops::Not::not")]`): when `true`, `port` sets the engine's second listener (ClickHouse's native TCP port) instead of its main port, and a service with no second port is refused. `ServiceStatus` gained `secondary_port: Option<u16>` (last field, skipped when `None`), reported only for ClickHouse. Both are additive and leave the byte shape unchanged for every other request and service; no `PROTOCOL_VERSION` bump.
:::

::: info External applications
`GetExternalApps` and `SetExternalApp` hold the preferred editor and terminal in the config's `[external_apps]` table. Both reply `Response::ExternalApps { prefs }`, where `prefs` is `ExternalAppPrefs { editor, terminal, site_editors }`: `editor` and `terminal` are `AppChoice` or `null`, and `site_editors` maps lowercased site names to an `AppChoice`, e.g. `{"type":"external_apps","prefs":{"editor":{"kind":"known","id":"phpstorm"},"terminal":{"kind":"system"},"site_editors":{"blog":{"kind":"system"}}}}`. The daemon only stores them: detection and launching stay in the clients (the GUI host and `yerd edit` / `yerd term`), through `yerd_platform::open_with_preference`. The core types are permissive on the wire (unknown fields are ignored), while the config file rejects them. All additive; no `PROTOCOL_VERSION` bump.
:::

::: info Bundled command versions on `ToolStatus`
`ToolStatus` gained `components: Vec<ToolComponent>` (last field, skipped when empty): the versions of the other commands a tool bundles, each a `ToolComponent { name, version }` with `version` `null` when it could not be read. Only `rustup` sets it today, listing `cargo` and `rustc`. Same additive, no-bump pattern as `update_available`; no `PROTOCOL_VERSION` bump.
:::

::: info Default toolchain on `ToolStatus`
`ToolStatus` gained `default_toolchain: Option<String>` (last field, skipped when `None`): the toolchain a detected rustup reports from `rustup default`, set only when it isn't a stable channel, such as `1.85.0-aarch64-apple-darwin` or `nightly-...`. Only `rustup` sets it. `rustup update stable` can't move such a default, so the daemon leaves rustup's `update_available` unset and the GUI says the old Rust is still the default. Same additive pattern; no `PROTOCOL_VERSION` bump.
:::

::: info External version on `ToolStatus`
`ToolStatus` gained `external_version: Option<String>` (last field, skipped when `None`): the version of a copy found on the user's `PATH`, set only for tools whose version Yerd checks. Only `go` sets it today: a Go found on `PATH` is tagged `external` only when it is 1.27 or newer, and an older one keeps `external: false` but still carries `external_path` and `external_version`, so clients can show what was found. Same additive, no-bump pattern as `components`; no `PROTOCOL_VERSION` bump.
:::

::: info Web tool on `ToolStatus`
`ToolStatus` gained `web_tool: Option<WebToolStatus>` (last field, skipped when `None`): for a tool the daemon serves as a web page, its full domain and the site or proxy that claims it, as `WebToolStatus { domain, conflict: Option<String> }` (`conflict` is always emitted, `null` when the tool is reachable). Only `adminer` sets it, installed or not. Same additive, no-bump pattern as `external_version`; no `PROTOCOL_VERSION` bump.
:::

::: info rustup updates through `InstallTool`
`InstallTool` / `InstallToolStreamed` with `tool: "rustup"` no longer fail with `already_exists` when a usable rustup is on the machine: they run `rustup update stable --no-self-update` instead, and still run `rustup-init` when there is none. For `rustup`, `update_available` is the latest stable Rust (read from rustup's stable channel manifest) when the default `rustc` component is older. Only the documented meaning changed; the wire shapes are unchanged and there is no `PROTOCOL_VERSION` bump.
:::

::: info The mail payloads gained read/unread fields additively
For read/unread tracking, `MailSummary` gained a `read: bool` (last field) and `MailStatus` gained an `unread: u32` (last field), both `#[serde(default)]`. A missing key decodes to `false`/`0`, so old daemons and old clients interoperate without a `PROTOCOL_VERSION` bump; the goldens grew a `,"read":false` / `,"unread":0` suffix. The matching mutator is the additive `Request::MarkMailsRead { ids }`.
:::

::: info Mail attribution on `MailSummary`
`MailSummary` gained `site: Option<String>` (last field, skipped when `None`): the site the mail was attributed to from the host the sender announced in SMTP `EHLO`/`HELO`, resolved through the daemon's live router exactly like an HTTP `Host:` header. It is absent when the host does not match a site, for example a mailer that sends `[127.0.0.1]`. The value is stored in the capture store's `index.json`, so older indexes decode it as absent. Same additive, no-bump pattern as `read`.
:::

::: info `AvailablePhp` and `DumpExtStatus` gained a `legacy` field additively
`Response::AvailablePhp` gained `legacy: Vec<PhpVersion>` (last field,
`#[serde(default)]`, skipped when empty) - the installable [legacy](../guide/php-versions#legacy-php-versions)
minors from `php-legacy.json`, ascending. Separately, `dump.rs`'s `DumpExtStatus`
gained `legacy: bool` (same `#[serde(default, skip_serializing_if = "std::ops::Not::not")]`
convention, `false`/omitted for supported versions and older daemons) marking
whether a PHP version's extension-presence row is a legacy version, so the Dumps
view can flag it as unsupported without a second round-trip. Same additive,
no-`PROTOCOL_VERSION`-bump pattern as `web_subpath`.
:::

::: info S3 storage requests
Five additive requests manage the buckets of the `versitygw` S3 storage service
(see [S3 storage](../reference/cli/s3)). They carry no `service` field: versitygw
is the only S3 engine. `ListBuckets` replies `Buckets { buckets }`, where
`BucketSummary { name }` is a struct so it can grow fields additively
(`{"type":"buckets","buckets":[{"name":"assets"},{"name":"media"}]}`).
`CreateBucket` validates the name against the S3 bucket rules
(`ErrorCode::InvalidPath` with the broken rule) and replies `Ok`; an existing
bucket is `AlreadyExists`. `BucketStats` replies
`{"type":"bucket_stats","objects":1001,"bytes":5005}` and `DropBucket`, which
deletes every object and then the bucket, replies
`{"type":"bucket_dropped","objects_removed":3}`; a missing bucket is `NotFound`
for both. These four need the gateway running and otherwise reply `Internal`
with `start S3 (versitygw) first - …`, the same `Internal` + message convention
as the database requests; a versitygw that isn't installed is `NotFound`.
`S3Credentials { show_secret }` only needs versitygw installed and replies
`{"type":"s3_credentials","endpoint":"http://127.0.0.1:7070","access_key":"yerd_x"}`;
`secret_key` is present only when `show_secret` is `true`
(`#[serde(default, skip_serializing_if = "Option::is_none")]`). The endpoint
uses the gateway's live listen port, falling back to the configured one while it
is stopped. No `PROTOCOL_VERSION` bump.
:::

::: info Reverse proxies are additive requests plus their own response variant
The proxy feature adds four mutators - `AddProxy { name, url }`, `RemoveProxy { name }`, `AddProxyRule { site, prefix, url }`, `RemoveProxyRule { site, prefix }` (all reply with the generic `Ok`) - and one query, `ListProxies`. Because a whole-host proxy is **not** a `Site`, it can't ride `Response::Sites`/`SiteEntry`; `ListProxies` gets a dedicated `Response::Proxies { proxies: Vec<ProxyEntry>, rules: Vec<ProxyRuleEntry> }` instead, where `ProxyEntry { name, target, secure, primary_domain, domains }` and `ProxyRuleEntry { site, prefix, target, managed_by }` (`managed_by` names the per-site service that owns the rule, omitted otherwise) are built from plain `String`/`bool`/`Option<String>`/`Vec<String>`, so they satisfy the `PartialEq` that `Response` derives (see above: `Response` is `PartialEq` only, never `Eq`). New variants are additive by serde tag, so existing pins are byte-identical and no `PROTOCOL_VERSION` bump is needed. `url` stays a `String` on the wire; the daemon parses and validates it (returning a typed error) rather than the client.

`ProxyEntry` later gained `primary_domain: Option<String>` and `domains: Vec<String>` (FQDNs) so a proxy can carry the extra domains, subdomains and wildcards [`yerd domain`](../reference/cli/domains) now gives it. Both use `#[serde(default, skip_serializing_if = ...)]` and are populated only for a **customised** proxy, so an uncustomised one serialises to the original three-field byte shape and an older client decodes it unchanged - the same additive, no-`PROTOCOL_VERSION`-bump pattern as `web_subpath` and `supports_overrides`. A proxy the router never inserted (one name-shadowed by a site) reports both as empty rather than the shadowing site's domains.
:::

::: info Routing rules are a separate surface from proxy rules
Per-site [routing rules](../reference/cli/routes) add three variants - `AddRouteRule { site, prefix, target }` and `RemoveRouteRule { site, prefix }` (both reply with the generic `Ok`) plus the `ListRoutes` query, which gets its own `Response::Routes { rules: Vec<RouteRuleEntry> }`.

`RouteRuleEntry { site, prefix, target }` is field-identical to `ProxyRuleEntry` and is deliberately **not** the same struct: `yerd-ipc` is a byte-pinned contract, so coupling two features' wire evolution to one type would make either one hard to change. The semantic difference is what the `target` is - a proxy rule's target is an HTTP upstream URL, a routing rule's target is a path relative to the site's *served root* (a nested `api/index.php`, or `index.html` for an SPA). The daemon validates it as a safe relative path; an absolute path or one containing `..` is refused.

All three variants are additive by serde tag, so existing pins are byte-identical and no `PROTOCOL_VERSION` bump was needed.

:::

::: info Node version management
Alongside `InstallNode { version }` and `SetNodeVersion { version, site }`, six additive requests back the GUI's Node page and site Node row (the CLI also uses `InstallNodeStreamed` for `yerd install tool node <selector>`, `UninstallNode` for `yerd node uninstall`, and `ClearNodeVersion` for `yerd node unset`): `ListNode`, `AvailableNode`, `InstallNodeStreamed { version, update }`, `UninstallNode { version }`, `ClearNodeVersion { site }`, and `NodeSite { site }`.

- `NodeVersions { installed }` carries one `NodeRelease { version, lts, codename, default, uninstall_blocked, clears_preferences, update }` per installed release, newest first. `default` marks the release the effective global default resolves to; `uninstall_blocked` and `clears_preferences` (a list of `NodePreferenceRef { root, site }`, `site` set when a registered site has that root) are the daemon's uninstall plan, so the GUI never reimplements the rule. `update` (omitted when none) is the newer patch of that major from the daemon's cached release-index check, set only on the highest installed patch; the cache is refreshed every 12 hours with the PHP update poll, by every `AvailableNode`, and by every Node install (from the index the installer already fetched). `StatusReport.node_updates` (omitted when `0`) counts those releases for the sidebar badge and the tray.
- `AvailableNode { majors }` is a list of `yerd_core::node::MajorLine { major, latest, codename, eol, installed_latest, update_available }`, re-exported from `yerd-core` like `PhpVersion`. `eol` is absent when the release schedule couldn't be fetched. Majors below 9 and releases without a build for the host are never listed.
- `NodeSite { preference, project_file, effective, source, error, missing }` reports a site's saved preference, its `NodeProjectFile { kind, selector }`, and the effective version with its `NodeSource`. A resolution failure (unknown site, invalid project file, release not installed) is the `error` field, not a `Response::Error`; when the chosen selector (project file, preference, or default) simply isn't installed, `missing` names it so the GUI can offer to install it.
- `NodeSource` serialises kebab-case: `nvmrc`, `node-version`, `site`, `default`, the same strings `yerd which --json` prints. `NodeProjectFile.kind` is only ever `nvmrc` or `node-version`.
- `InstallNodeStreamed`'s `update` flag (skipped when `false`) makes the install replace the older installed patches of the new patch's major, when the new patch is the newest installed patch of that major (otherwise nothing is removed): the global default and site preferences that would resolve only to a removed patch (an exact `22.9.0` or a minor `22.9`) are repointed to the new patch, selectors that still resolve (`22`, `lts/*`) are left as written, then the old patches are uninstalled. A plain install never removes or repoints anything. Separately, the first daemon start after upgrading keeps only the newest installed patch of each major, removing any older side-by-side install (not only ones left by Updates) and repointing affected pins to the kept patch the same way.
- `UninstallNode` is refused with `ErrorCode::InvalidPath` (the same code `uninstall_php` uses for the default) when other releases remain but the default selector would no longer resolve to any of them - for example an exact default pinned to the release being removed; a partial default such as `22` that still matches another 22.x is fine. An unknown or malformed version is `NotFound`.

Fields marked `skip_serializing_if` are omitted when empty: `NodeRelease.codename`, `.clears_preferences` and `.update`, `NodePreferenceRef.site`, the `MajorLine` options (`codename`, `eol`, `installed_latest`), every `NodeSite` field, `InstallNodeStreamed.update` (when `false`), `LaravelOptions.node`, `StatusReport.node_updates` and `.tool_updates` (when `0`), and `StatusReport.tools_checked_at` (when `None`). Others always serialise: `NodeVersions.installed` is `[]` when nothing is installed, and `SetNodeVersion.site` is `null` for the global default. No `PROTOCOL_VERSION` bump.
:::

::: info Response headers mirror routing rules
Per-site [response headers](../reference/cli/headers) follow the same pattern: `SetResponseHeader { site, name, value }` and `RemoveResponseHeader { site, name }` (both reply with the generic `Ok`) plus the `ListResponseHeaders` query, answered by `Response::ResponseHeaders { headers: Vec<ResponseHeaderEntry> }` where `ResponseHeaderEntry` is `{ site, name, value }`. The same requests manage a whole-host proxy's headers: `site` may name a proxy (resolved like the domain requests, a site winning over a same-named proxy), and `ListResponseHeaders` also returns proxy entries keyed by proxy name in the existing `site` field; no field was added for this. The daemon validates the name and value with `yerd_core::ResponseHeader` and replies `Error` for a malformed or reserved header. These are additive too, with no `PROTOCOL_VERSION` bump.
:::

::: info Project files: `.yerd.toml` requests
Three additive requests back [`yerd init`](../reference/cli/init) and the
desktop app's [project file](../guide/project-file) actions.
`ProjectConfigDraft { path }` and `ExportProjectConfig { site, dir }` reply
`Response::ProjectConfig { file, exists, site, name, contents }`: `file` is the
`.yerd.toml` path, `exists` whether it is on disk (always `true` after an
export), `site` the site serving the folder (`null` when none), `name` the
file's declared name (`null` when absent) and `contents` the TOML text (the
file itself, or a rendered draft). `site` and `name` always serialise, as
`null` when absent.

`ApplyProjectConfig { path, contents }` validates synchronously and then
replies `JobStarted`. With `contents` (the wizard's output) the daemon parses it
and writes `.yerd.toml` first, refusing with `AlreadyExists` when a file is
already there; without it, the existing file is applied and a folder without one
is `NotFound`. Either way the folder's `.yerd.local.toml` is merged on top. A file
that fails to parse or validate, is a symlink, or is over
64 KiB is `ErrorCode::ProjectFileInvalid`, for `.yerd.local.toml` as well (which
`ExportProjectConfig` also checks), as is invalid `contents`; a folder
whose name can't be slugged into a site name and a file without `name` is
`InvalidPath`. `ExportProjectConfig` for an unknown site is `NotFound`, and with the optional
`dir` it is refused as `InvalidPath` unless the site still serves that folder. The job's
log lines start with `applied:`, `installed:`, `started:`, `unchanged:`,
`warning:` or `failed:`, followed by a `done: …` summary; any `failed:` line
ends the job `Failed` with "N item(s) could not be applied". All additive, no
`PROTOCOL_VERSION` bump.
:::

::: info Importing from other tools: four `Migration*` requests
These back [Importing from Other Tools](../guide/importing-from-other-tools).
`MigrationTool` is `"herd"`, `"valet"`, `"lerd"`, `"flock"` or `"envkit"`. The daemon reads
the other tool's files through the `ImportFs` trait and never writes them.

`MigrationPreview { path, tool }` replies `Response::MigrationPreview { file,
project_file_exists, site, detected, tool, contents, unmapped }` plus the same
skip-when-empty `processes`, `processes_digest` and `processes_trusted` as
`ProjectConfig`. `detected` lists every tool with settings for the folder;
`tool` and `contents` are `null` when none was detected, when several were and
the request named none, or when the folder already has a `.yerd.toml`
(`project_file_exists`). `unmapped` lists `{setting, value, reason}` with the
reason localised. Accepting a preview is `ApplyProjectConfig` with its
`contents`, so the import reuses that job and its trust digest.

```json
{"type":"migration_preview","file":"/p/acme/.yerd.toml","project_file_exists":false,"site":null,"detected":["herd"],"tool":"herd","contents":"php = \"8.3\"\n","unmapped":[{"setting":"integrations","value":"","reason":"no key"}],"processes_digest":"sha256:00"}
```

`MigrationCandidates { root }` replies `Response::MigrationCandidates {
candidates, bulk_available }`: one `{site, path, tools}` per Yerd site (only those
under `root` when given) that has no `.yerd.toml` but another tool's settings,
and the tools whose machine registry was found, for which a bulk import is
offered.

`MigrationPlan { tool }` replies `Response::MigrationPlan { plan }` with `tool`,
`source_found`, `parked` (`{path, already_parked}`), `sites` (`{name, path,
action, conflict?, project_file_exists, contents?, unmapped?, processes?,
processes_digest?}`, `action` being `link`, `already_site` or `skip`),
`proxies` (`{name, url, secure, conflict?, unmapped?}`) and the registry-level
`unmapped?`; optional keys are skipped when empty. EnvKit has no machine
registry, so `MigrationPlan` and `ApplyMigration` with `envkit` are
`InvalidSetting`.

```json
{"type":"migration_plan","plan":{"tool":"flock","source_found":true,"parked":[{"path":"/u/Sites","already_parked":true}],"sites":[{"name":"shop","path":"/p/shop","action":"link","project_file_exists":false}],"proxies":[{"name":"minio","url":"http://127.0.0.1:9000","secure":true,"conflict":"taken"}]}}
```

`ApplyMigration { tool, trust_processes }` recomputes the plan and runs it as a
job: park, then each site (link, write and apply its `.yerd.toml`), then
`AddProxy` and `SetSecure` per proxy. `trust_processes` maps a folder to the
digest the user allowed; a site without an entry is imported without its
processes. A conflict skips its item with a `warning: <site>: …` line, and
lines from a site's apply carry the site after their status prefix
(`warning: acme: …`), so the `warning:`/`failed:` parsing clients already do
for `ApplyProjectConfig` works unchanged. All additive, no `PROTOCOL_VERSION`
bump.
:::

::: info Outbound proxy settings
`GetNetworkSettings` and `SetNetworkSettings { mode, http_proxy?, https_proxy?, no_proxy? }` both reply `Response::NetworkSettings { settings: NetworkSettings }` (`mode`, the redacted manual `http_proxy` / `https_proxy`, `no_proxy`, and `effective: Option<EffectiveProxy>` - the mode, `ProxySource`, redacted URLs and bypass list actually in use). `TestNetwork` replies `Response::NetworkTest { result: NetworkTestResult }` (`ok`, `url`, `status?`, `error?`, `via?`, `source`). In `SetNetworkSettings` an omitted field keeps the stored value and an empty one clears it; a URL whose password is the redacted `***` keeps the stored password only while scheme, user, host and port are unchanged, otherwise the daemon replies `ErrorCode::InvalidPath` ("re-enter the proxy password"). Every URL on the wire is redacted, and `OutboundProxyMode` / `ProxySource` are `yerd_core::network` enums serialised `snake_case`. `DiagnosisCode` gained `OutboundProxyUnreachable` and `OutboundProxyPacUnsupported`; reachability and PAC state are a Doctor side channel, not `StatusReport` fields. All additive, no `PROTOCOL_VERSION` bump.
:::

::: info Tunnel providers: six additive requests and `TunnelProviders`
`Request::ListTunnelProviders` replies `Response::TunnelProviders { providers, default_provider }`: one `TunnelProviderStatus` per provider (`cloudflare`, `ngrok`, `zrok`, in that order) with `provider`, `readiness` (`not_installed`, `needs_setup`, `ready`), `configured` (Cloudflare logged in, ngrok token saved, zrok environment enabled) and the optional `version`, `source`, `path` (a binary found on `PATH` only), `update_available` (Yerd's copy only), `authtoken_hint` (the ngrok token, masked) and `domain` (ngrok), each skipped when absent. The five mutations reply `Ok`: `SetNgrokAuthtoken { authtoken }` and `SetNgrokDomain { domain }` (`null` clears), `EnableZrok { token }`, `DisableZrok`, and `SetDefaultTunnelProvider { provider }`. Secrets travel only client to daemon and are never echoed back. `source` reuses `CloudflaredSource` (`managed`/`system`), whose meaning widens to "where a tunnel provider binary came from". `TunnelProvider` and `ProviderReadiness` live in `yerd-core::tunnel_provider`, shared with the config. All additive, no `PROTOCOL_VERSION` bump.
:::

::: info Sharing through a provider: optional `provider` and `random_url`
`Request::StartQuickTunnel` gained `provider: Option<TunnelProvider>` and `random_url: bool` (each skipped when absent or false): the share goes through `provider`, or the configured default provider when absent, and `random_url` makes an ngrok share ignore the saved static domain. `Request::StopTunnel` gained `provider: Option<TunnelProvider>`: absent stops every per-site share of the site (Cloudflare quick link, ngrok, zrok) and never touches the named tunnel. `TunnelInfo` gained `provider` (omitted for Cloudflare, so an absent field means Cloudflare) and `static_domain` (an ngrok share on the saved static domain, omitted when false). ngrok and zrok shares report `kind: "quick"`, since a new `TunnelKind` variant would break older clients' deserialisation. All additive on the wire, no `PROTOCOL_VERSION` bump: an old client's bytes are unchanged. `StartQuickTunnel` without `provider` keeps its meaning on a daemon whose default provider is Cloudflare. `StopTunnel` without `provider` does not: it now stops every per-site share of the site (Cloudflare quick link, ngrok and zrok), not just the quick link, so an old client's stop also ends that site's ngrok and zrok shares. A new client talking to an older daemon: requests are not `deny_unknown_fields`, so the older daemon ignores `provider` and `random_url`, shares through Cloudflare and stops only the quick link. A client that sends `StartQuickTunnel` with a non-Cloudflare `provider` must therefore check the reply for a share of that site with that provider and never report success without one. When it is missing, the client reads the tunnel list before the start (`TunnelStatus`, or a list it already holds) and, if the site had no Cloudflare quick link then, sends `StopTunnel { site, provider: "cloudflare" }` to undo the stray share; it then reports that the running daemon doesn't support that provider yet and should be restarted. The CLI and GUI both do this.
:::

::: info Bundled Xdebug: `SetXdebug` and two `PhpVersions` fields
`SetXdebug` is one shared operation behind `yerd xdebug on|off`, the GUI's Xdebug
section and the MCP `set_xdebug` tool. `version` (skipped when `None`, meaning the
daemon's default PHP), `modes` (a list of `debug` / `develop` / `coverage` /
`profile` / `trace` / `gcstats`, never `off` or empty) and `start` (`"always"` or
`"trigger"`) are all optional, and so is `enabled`: an omitted or `null`
`enabled` keeps the version's current on/off state, which is what the GUI's
**Apply** sends (with only the fields the user edited), while the switch and the
CLI send an explicit `true`/`false`. MCP's `set_xdebug` passes `enabled` through
when the agent gives it and omits it otherwise. The reply is the same
`PhpVersions` as `ListPhp`, which gained two boxed, skip-if-empty fields:
`xdebug` (a version → `{enabled, modes, start}` map holding only the versions
whose settings differ from the default; an absent version is off) and
`xdebug_versions` (installed versions with a bundled Xdebug published for this
host). Errors: `LegacyRestricted` for enabling on a legacy version,
`XdebugUnavailable` when nothing is published for the version/platform or the
download fails, `AlreadyExists` when a hand-registered Xdebug extension is
loaded for that version, `ExtensionLoadFailed` when the load-probe fails,
`NotFound` for a version that isn't installed, and `InvalidSetting` for a
rejected setting such as an empty mode list. The download and load-probe run
under a 90-second deadline; on expiry the daemon replies `XdebugUnavailable`
("timed out …, nothing changed") without saving, publishing or restarting
anything. The desktop app's bridge waits up to 120 seconds for the reply and
reloads the PHP state after a timeout. A request that changes nothing replies
without saving or restarting.
`AddPhpExtension` also refuses an Xdebug `.so` with `AlreadyExists` while that
version's managed Xdebug is on. All additive, no `PROTOCOL_VERSION` bump.
:::

### ErrorCode

Failures are a `Response::Error { code, message }` where `code` is machine-readable and `message` is for human display:

```rust
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ErrorCode {
    NotFound,             // "not_found"
    AlreadyExists,        // "already_exists"
    InvalidPath,          // "invalid_path"
    PortInUse,            // "port_in_use"
    ExtensionLoadFailed,  // "extension_load_failed" - a valid path whose .so failed its load-probe
    LegacyRestricted,     // "legacy_restricted" - a legacy version used somewhere it's disallowed
    XdebugUnavailable,    // "xdebug_unavailable" - no bundled Xdebug for that version/platform, or its download failed or timed out
    InvalidSetting,       // "invalid_setting" - a setting value failed validation (e.g. an empty Xdebug mode list)
    ProjectFileInvalid,   // "project_file_invalid" - a .yerd.toml, .yerd.local.toml or wizard contents failed to parse or validate
    Internal,             // "internal" - catch-all; expand the enum, don't overload this
}
```

`LegacyRestricted` is returned when a request tries to do something an [out-of-support legacy version](../guide/php-versions#legacy-php-versions)
(7.4 / 8.0 / 8.1) can't: setting it as the global default, or installing it
without `confirm_legacy: true`, or turning on Xdebug for it.

There is deliberately **no `#[serde(other)]` catch-all**. An unknown code from a newer daemon fails closed as `IpcError::Decode` rather than silently downgrading - the same signal as an unknown `type` tag, and the placeholder for a real version mismatch until a handshake lands.

### Status & doctor payloads

`status.rs` holds the nested payloads carried inside the status/doctor, service/database, and mail responses: `StatusReport`, `PortStatus`, `CaStatus`, `SiteCounts`, `PhpPoolStatus`, `PoolRunState`, `ServiceStatus`, `ServiceRunState`, `ServiceAvailability`, `DatabaseSummary`, `Diagnosis`, `Severity`, `DiagnosisCode`, `FixReport`, `FixResult`, and the mail-capture types `MailStatus`, `MailSummary`, `MailHeader`, and `MailDetail`. Same contract rules apply. `StatusReport` also carries an additive `services: Vec<ServiceStatus>` field alongside the PHP pools, plus an additive `mail: Option<MailStatus>`.

`ServiceStatus` gained `supports_overrides: bool` (last field, `#[serde(default, skip_serializing_if = "std::ops::Not::not")]`) - whether the engine accepts the free-form [configuration overrides](../guide/services#service-configuration-overrides) that `SetServiceOverrides` writes. It gates the GUI's **Override settings** dialog the way `supports_databases` gates "Create Database", and is `true` only for the config-backed engines (`mysql`, `mariadb`, `postgres`, `redis`, `clickhouse`, `elasticsearch`); Meilisearch and Reverb are argv/env driven, so both override requests are refused for them with `ErrorCode::InvalidPath`. Skipped on the wire when `false` and defaulted on decode, so the byte shape is unchanged for the services that don't and an older daemon's status reads as "no overrides" rather than failing - the same additive, no-`PROTOCOL_VERSION`-bump pattern as `web_subpath`. `DiagnosisCode` separately gained `ServiceOverrideInvalid` (`"service_override_invalid"`), the `Warn` `yerd doctor` raises per bad line of a hand-edited `50-local.<ext>` file.

`AddableServiceType` (one entry per type in the `AddableServices` reply to `AddableServiceTypes`, which feeds the GUI's **Add service** dialog) gained `license_notice: Option<String>` (last field, `#[serde(default, skip_serializing_if = "Option::is_none")]`): a one-line licence notice to show before installing the type. Only `mongodb` (its SSPL line) and `elasticsearch` (its Elastic License 2.0 line) carry one (rendered by the daemon in the configured language from `ServiceDefinition::license_notice_id()`); every other type omits the key, so their byte shape is unchanged and an older daemon's reply decodes as "no notice". Pinned in `tests/wire_stability.rs` with and without the field.

`StatusReport.language` (additive, `#[serde(default)]`, always emitted) carries the interface language from the daemon's config (`"en"`, `"fr"`, `"es"`, `"nl"`, `"de"` or `"zh"`); an older daemon's status, which lacks the key, decodes as `"en"`. `SetLanguage { language }` persists a new one and replies `Ok`. The daemon renders its own user-facing messages in this language, so `Response::Error.message` and job text are localised while the `code` stays the machine contract. No `PROTOCOL_VERSION` bump: both changes are additive. `"nl"`, `"de"` and `"zh"` were added the same way, as new values of an existing enum: a strict older client fails closed decoding a `StatusReport` from a newer daemon set to one of them (an older CLI's pre-parse `yerd.toml` read errors too, is swallowed, and it falls back to the OS locale, then English), and an older daemon answers a newer client's `SetLanguage` with such a value with a decode error and closes the connection. The GUI, CLI and daemon ship together.

`StatusReport` is also how the MCP gate is read back: `mcp_enabled: bool` (additive, `#[serde(default)]`, always emitted) reports whether `SetMcpEnabled` has been turned on. The daemon runs no MCP server itself - it persists the flag and reports it here, and each `yerd mcp` session reads it to decide whether to serve tools. See [yerd-mcp](./crates/yerd-mcp).

`dump.rs` holds the dump-telemetry payloads carried inside the `Dumps` / `DumpsStatus` responses: `DumpCategory` (the per-tab category enum), `DumpEvent` (one buffered event; its `payload` is an opaque `serde_json::Value`), `DumpCounts` (per-category buffered counts), and `DumpExtStatus` (per-PHP-version extension presence). Same contract rules apply.

`insights.rs` holds the [Insights](../guide/laravel-dumps) payloads: `InsightsRange` (`"5m"` / `"1h"` / `"24h"`), `InsightsSort` (`"recent"` / `"slowest"`), `InsightsThresholds`, `InsightsOverview` (with `InsightsKpis`, `InsightsPoint`, `InsightsSlice` / `InsightsTimePart`, `InsightsRoute` / `InsightsRouteKind`, `InsightsQuery`, and `InsightsIssue` / `InsightsIssueKind`), `InsightsRequestSummary`, and `InsightsRequestDetail` (with `InsightsEvent`, `InsightsRequestIssue` and the optional `InsightsLifecycle`). `InsightsRequestIssue.dismissed` is set by the daemon from the site's dismissed keys when the detail is fetched, and is skipped when false. Issue keys cross the wire as 16-char lowercase hex strings, not JSON numbers, because a `u64` does not survive a JavaScript `number`. Optional fields are skipped when absent and the enums are `#[non_exhaustive]`. The added `Request` and `Response` variants are pinned byte for byte in `tests/wire_stability.rs`, for example:

```json
{"type":"insights_status","sites":["blog"],"thresholds":{"n_plus_one_min":5,"duplicate_min":2,"slow_query_ms":100,"large_read_rows":1000,"max_queries":50},"capture_enabled":true,"open_issues":3}
{"type":"insights_overview","overview":{"range":"5m","kpis":{"requests":0,"per_minute":0.0,"static_skipped":0,"failed_pct":0.0,"s5xx":0,"s4xx":0,"queries_max":0},"cold":0,"dropped_requests":0,"dropped_frames":0,"ext_seen":false,"ext_available":true,"series":[],"breakdown":[],"routes":[],"queries":[],"issues":[]}}
{"type":"insights_requests","requests":[{"id":"0123456789abcdef0000000000000001","ts_ms":1700000000000,"method":"GET","path":"/orders/1042","route_label":"/orders/{order}","route_action":"OrderController@show","status":200,"duration_ms":48.5,"bytes":1024,"content_type":"text/html","cold":true,"traced":true,"queries":2,"dumps":0,"logs":1,"db_ms":1.5,"wait_ms":0.0,"app_ms":47.0}]}
```

The existing dump requests and their pins are unchanged, and no `PROTOCOL_VERSION` bump was needed. `capture_enabled` mirrors `[dumps] enabled`, which is now the global extension-capture switch; per-site recording is `SetInsightsEnabled`. See [yerd-insights](./crates/yerd-insights) for how the daemon computes these payloads.

::: tip Integer-encoded scalars (the load average)
`Request` derives `Eq`, but `Response` does **not** - the `Dumps` response carries arbitrary JSON dump payloads (a `serde_json::Value`, which may hold floats), so an `Eq` derive is impossible there. That float escape hatch is confined to opaque dump payloads, though: the daemon never interprets them. The daemon's *own* status scalars are still integer-encoded so they stay exact and comparable. The system load average therefore crosses as integer hundredths - `StatusReport::load_avg` is `Option<[u32; 3]>`, each value `load × 100` - and the CLI renders it back to `x.xx`.
:::

## Errors

Two layers, by design:

- **`FrameError`** - pure framing error, `Clone + Eq`. Variants: `TooLarge { size, max }` and `PayloadOverflowsLengthPrefix { size }`.
- **`IpcError`** - top-level, wraps framing and serde errors. Variants: `Encode`, `Decode`, `Frame(FrameError)`, `UnexpectedEof { bytes }`, and `Io { kind: std::io::ErrorKind }`. It is **not** `Clone`/`Eq` because `serde_json::Error` is not.

For GUI/Tauri command returns that need `Clone + Eq`, call `IpcError::kind()` to get the shadow enum `IpcErrorKind`, which mirrors every variant (dropping the non-cloneable `serde_json::Error` detail) and carries `std::io::ErrorKind` (which is `Copy + Eq`). A `frame_error_to_kind_is_exhaustive` test enforces that every `FrameError` variant has a paired `IpcErrorKind`, with a `FrameOther { description }` catch-all guarding against drift.

EOF is split from framing: the pure codec never synthesises EOF. The transport `read_frame` returns `Ok(None)` on a clean EOF with an empty buffer, and `Err(IpcError::UnexpectedEof { bytes })` on EOF mid-frame. I/O failures map to `IpcError::Io { kind }`, preserving only the OS error category.

## Transport helpers

With `--features transport`, three async helpers in `transport.rs` glue the codec to a `tokio` stream:

```rust
pub async fn write_message<W, T>(writer: &mut W, value: &T, max: usize) -> Result<(), IpcError>;
pub async fn read_frame<R>(reader: &mut R, decoder: &mut FrameDecoder)
    -> Result<Option<Vec<u8>>, IpcError>;
pub async fn read_message<R, T>(reader: &mut R, decoder: &mut FrameDecoder)
    -> Result<Option<T>, IpcError>;
```

`read_frame` loops: try `decoder.next_frame()`, and on `None` read another chunk (a 4 KiB scratch buffer) into the decoder. It returns the raw payload so a caller can inspect the `type` tag before fully decoding. `read_message` is `read_frame` then `decode_message`. The daemon's per-client loop drives exactly these (`bin/yerdd/src/ipc_server.rs`):

```rust
let mut decoder = FrameDecoder::new();
loop {
    let req = match read_message::<_, Request>(&mut reader, &mut decoder).await {
        Ok(Some(r)) => r,
        Ok(None)    => return,            // clean EOF - client hung up
        Err(_)      => return,            // decode/EOF error - close quietly
    };
    let resp = dispatch(req, &state).await;
    write_message(&mut writer, &resp, DEFAULT_MAX_FRAME).await?;
}
```

A decode error (unknown `type`, unknown `ErrorCode`, malformed JSON) closes the connection quietly at debug level - that is the common signature of a mismatched-version client.

## Wire-stability tests

The JSON shapes are the **published contract**, pinned three ways so a rename or reshape cannot land silently:

1. **`tests/wire_stability.rs`** asserts byte-exact JSON for *every* `Request`, `Response`, `ErrorCode`, and status sub-type, e.g.

   ```rust
   assert_eq!(serde_json::to_string(&Request::SetPhp {
       name: "foo".into(), version: PhpVersion::new(8, 3),
   }).unwrap(), r#"{"type":"set_php","name":"foo","version":"8.3"}"#);
   ```

   It also pins additive back-compat: `Response::Info` decodes legacy daemons that omit `http_port`/`https_port` (they default to 0), and `Response::PhpVersions` skips an empty `updates`/`settings`/`version_settings`/`directives`/`pool`/`ffi_versions` /`xdebug`/`xdebug_versions` and an absent `libvips_found` on the wire so the bytes match the pre-field shape.

2. **Inline `variant_name_pinning` modules** in `request.rs` and `response.rs` contain exhaustive `match` arms over the (in-crate, so matchable despite `#[non_exhaustive]`) enums. A renamed Rust variant fails to compile there - integration tests can't catch this across the crate boundary.

3. **A CI grep gate** forbids per-field `#[serde(rename = "...")]` in `crates/yerd-ipc/src/`. Casing is owned entirely by `rename_all = "snake_case"`. Pairing the no-rename rule with the byte pins means a Rust rename trips *both* the wire pin (changed JSON) and the compile-time match - you cannot mask a rename with a `serde` attribute.

`tests/roundtrip.rs` additionally pins an `encode_message` ∘ `decode_message` identity plus the deliberate envelope/inner asymmetry: the outer `Request`/`Response` envelope **accepts** unknown JSON fields (so additive changes stay compatible), while an inner `Site` is **strict** (`deny_unknown_fields`). So `{"type":"ping","__extra":42}` decodes as `Request::Ping`, but an unknown field on a `Site` inside `Response::Sites` is rejected.

## Contract rules

The invariants that keep the protocol forward-compatible:

1. **Additive only.** Add variants and fields; never rename or remove a variant, field, or `ErrorCode`. `#[non_exhaustive]` keeps additions out of the breaking-change category.
2. **No per-field serde renames.** Let `rename_all` handle casing; the grep gate enforces it.
3. **Expand `ErrorCode`, don't overload `Internal`.** New typed failure categories get their own variant rather than collapsing into the catch-all.
4. **Fail closed.** Unknown `type` tags and unknown `ErrorCode`s surface as `IpcError::Decode`, not a silent `Unknown` downgrade.
5. **Versioning.** `PROTOCOL_VERSION` (currently `1`) is exposed but is effectively dead until a `Hello`/`Welcome` handshake lands; bump it only alongside that handshake.

   ```rust
   /// The current IPC protocol version. Bump on any breaking change;
   /// add a handshake before doing so.
   pub const PROTOCOL_VERSION: u32 = 1;
   ```

   Until then, a newer client talking to an older daemon is detected only when an unknown tag arrives mid-conversation - adding the handshake is the roadmap for proper version negotiation.

## See also

- [yerd-ipc crate reference](./crates/yerd-ipc)
- [The Daemon](../guide/daemon) and [yerdd internals](./binaries/yerdd)
- [yerd CLI internals](./binaries/yerd) · [Desktop App Internals](./gui)
- [Cross-Platform Model](./cross-platform) · [Architecture](./architecture)
