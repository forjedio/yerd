# Dev-tool installer subsystem

The **Tooling** feature lets a user install Composer, Node (`node`/`npm`/`npx`),
Bun (`bun`/`bunx`), pnpm (`pnpm`/`pnpx`), the Laravel installer, WP-CLI, cloudflared
(the Cloudflare Tunnel connector used by sharing), ngrok (`ngrok`), and zrok (`zrok2`) as self-contained binaries on their `PATH`, from the [desktop app](./gui) or the
[`yerd` CLI](./binaries/yerd). This page documents its implementation
end-to-end: the daemon subsystem that downloads/verifies/lays down the
binaries (or, for the Laravel installer and WP-CLI, builds them via Composer),
the `{data}/bin` shim reconciliation, the IPC contract, and the thin GUI/CLI
wiring.

It follows the same I/O-edge pattern as PHP installs and the
[cover-shim/pcov work](./binaries/yerdd#cover-shim-reconciliation-and-pcov):
all logic lives in the daemon and its libraries; the GUI is a
[thin IPC client](./binaries/yerd). Everything is **Unix-first** - the shim
symlinks and the `composer` multi-call exec are `#[cfg(unix)]`.

::: info Source
The subsystem is [`bin/yerdd/src/tools/`](https://github.com/forjedio/yerd/tree/main/bin/yerdd/src/tools)
(`mod.rs` + `composer.rs` / `node.rs` / `bun.rs`). The `composer` exec shim is
[`bin/yerd/src/composer_shim.rs`](https://github.com/forjedio/yerd/tree/main/bin/yerd/src/composer_shim.rs).
:::

## At a glance

```mermaid
flowchart TD
    GUI["Tooling view (Vue)"] -->|invoke| TC["Tauri command\nlist/install/uninstall_tool"]
    CLI["yerd tools / install tool"] -->|IPC| DISP
    TC -->|IPC| DISP["ipc_server::dispatch"]
    DISP --> INST["tools::install(tool, dirs, dl)"]
    INST --> DL["download + sha256 verify"]
    DL --> SWAP["stage_and_swap → {data}/tools/<id>/"]
    SWAP --> REC["reconcile_tool_shims_now\n(under shim_reconcile mutex)"]
    REC --> BIN["{data}/bin symlinks\ncomposer/node/npm/npx/bun/bunx/pnpm/pnpx/ngrok/zrok2"]
    BIN -.->|on PATH via `yerd path`| SHELL["user's shell"]
```

## The `Tool` registry (`tools/mod.rs`)

A small `Copy` enum drives everything; there is no per-tool trait - the variants
differ enough (phar vs multi-file tarball vs single-binary zip) that a `match`
into per-tool modules is clearer than an abstraction.

```rust
pub enum Tool { Composer, Node, Bun, Pnpm, Laravel, WpCli, Cloudflared, Ngrok, Zrok }

impl Tool {
    pub const ALL: [Tool; 9];
    pub const fn id(self) -> &'static str;            // "composer" | "node" | "bun" | "pnpm" | "laravel" | "wp-cli" | "cloudflared" | "ngrok" | "zrok"
    pub const fn display_name(self) -> &'static str;  // for the UI
    pub const fn primary_bin(self) -> &'static str;   // the command external detection looks for
    pub const fn exposed_bins(self) -> &'static [&'static str]; // commands on PATH
    pub const fn accepts_external(self) -> bool;      // may a PATH copy stand in?
    pub fn parse(id: &str) -> Option<Tool>;           // wire id → Tool
}
```

`exposed_bins` is the single source of truth for which `{data}/bin` names a tool
owns: `composer`; `node`/`npm`/`npx`; `bun`/`bunx`; `pnpm`/`pnpx`; `laravel`; `wp`; `cloudflared`; `ngrok`; `zrok2`. It drives
both shim creation and pruning.

`accepts_external` is the source of truth for whether a copy already on the
user's `PATH` can substitute for a managed install. It is `false` only for
`WpCli`, and that asymmetry is load-bearing: the Laravel flow resolves and execs
whatever `laravel`/`composer` it finds, whereas every WP-CLI caller (WordPress
scaffolding, the admin-user list, URL sync, the `wp` shim) execs the *managed*
`vendor/wp-cli/wp-cli/php/boot-fs.php` by path and can never use an external
`wp`. Reporting one as external is what caused
[#150](https://github.com/RichardAnderson/yerd/issues/150) - preflight passed,
then scaffolding failed spawning a `boot-fs.php` that was never installed. Keep
`ListTools` and any new preflight honest to this flag rather than re-deriving
the rule.

Failures are a binary-local `thiserror` enum (the tools subsystem has no library
crate of its own, so this mirrors `MutateError`/`DaemonError` rather than the
library `PhpError`/`ServiceError`):

```rust
pub enum ToolError {
    Download(String), Sha256Mismatch(String), Unpack(String),
    UnsupportedHost(&'static str), Io(String), Unknown(String),
}
```

`ipc_server::tool_error_code` maps it to a wire `ErrorCode` (mirrors
`php_error_code`): `Unknown → NotFound`, `UnsupportedHost → InvalidPath`, else
`Internal`.

## Status: pure filesystem reads

`status(dirs, tool)` and `list_status(dirs)` read a tool's `.version` marker
under `{data}/tools/<id>/` and return a `yerd_ipc::ToolStatus` (`id`,
`display_name`, `installed`, `version`, `binaries`). No marker → `installed:
false`. There is **no network or lock**, so `ListTools` is cheap and can never
block - unlike `ListServices`, which probes run-state.

## Install: download → verify → stage → swap

`install(tool, dirs, dl)` returns `Result<(), ToolError>` - a real Ok/Error so
the synchronous dispatch arm can report success or failure (it deliberately does
**not** reuse Composer's old error-swallowing `ensure_present` wrapper). The
shared helpers in `mod.rs`:

- **`sha_for_asset(sums_text, exact_filename)`** - Node and Bun publish a
  `SHASUMS256.txt` listing *many* assets (platforms, plus `-baseline`/`-musl`/
  `-profile` decoys). The parser tokenises each `"<hex>  <file>"` line
  (tolerating CRLF, a UTF-8 BOM on line 1, and a `*` binary-mode marker) and
  matches the filename **exactly** - never a `contains`/`ends_with`, which would
  pick a decoy.
- **`extract_root_dir(dir)`** - Node and Bun archives wrap their payload in one
  top-level, version-named directory (`node-v24.17.0-darwin-arm64/…`,
  `bun-darwin-aarch64/bun`). This resolves the *actual* single child dir (erroring
  unless exactly one), so the install never reconstructs the name from a version
  string that could drift upstream.
- **`stage_and_swap(dirs, tool, version, unpack)`** - mirrors
  `php_install::install`: unpack into a fresh `.staging-<id>-<pid>` dir, write the
  `.version` marker, remove any existing `{data}/tools/<id>`, then atomic
  `rename`. So a reinstall/update replaces in place and always leaves exactly one
  versioned child (keeping `extract_root_dir`'s invariant true across updates).
- **Trust boundary.** Node, pnpm and Go unpack through `tools::unpack_tar_gz`,
  which wraps the daemon's shared `service_install::extract_tar_gz`. Use it for
  any new full-tree tar tool. It keeps every member inside the staging dir:
  names can't traverse (`yerd_php::is_safe_member`), nothing is written through
  a symlink, symlink targets must stay in the tree
  (`yerd_php::is_safe_link_target`), and hard links must name a regular file
  already extracted there. In-tree symlinks are kept (Node needs its internal
  `bin/npm → ../lib/node_modules/npm/bin/npm-cli.js` links), but only when the
  target's `..` all come first: a target with `..` after a normal component,
  such as `../lib/../bin/tool-real`, is rejected and the whole archive fails to
  unpack rather than keeping that link. The zip unpacker
  (Bun) validates names and never creates links. The sha256 verification
  before unpack is the integrity boundary.

The `reqwest`-backed `ReqwestDownloader` (from `php_install`) is reused; it sets
a `User-Agent` (the GitHub API used for Bun rejects requests without one).

### Per-tool specifics

| Module | Version source | Artifact | Integrity | Layout |
|---|---|---|---|---|
| `composer.rs` | `getcomposer.org/versions` → newest stable the installed PHP can run (honours each entry's `min-php` `PHP_VERSION_ID`) | `…/download/<ver>/composer.phar` | `composer.phar.sha256sum` (single line) | `{data}/tools/composer/composer.phar` |
| `node.rs` | `nodejs.org/dist/index.json` → first entry with a string `lts` (newest LTS) | `node-<ver>-<os>-<arch>.tar.gz` | per-release `SHASUMS256.txt` | unpacked tree under a versioned dir |
| `bun.rs` | GitHub `releases/latest` → `tag_name` (`bun-v…`) | `bun-<os>-<arch>.zip` (plain, non-baseline) | per-release `SHASUMS256.txt` | `bun-<os>-<arch>/bun` |
| `pnpm.rs` | GitHub `releases/latest` → `tag_name` (`v…`) | `pnpm-<os>-<arch>.tar.gz` (glibc, non-musl; its hard-link members are resolved inside the install) | the release API's per-asset `digest` | `pnpm-<os>-<arch>/{pnpm,pnpx,dist}` |
| `cloudflared.rs` | GitHub `releases/latest` JSON → `tag_name` (`YYYY.M.N`) | `cloudflared-linux-<amd64\|arm64>` (bare binary) or `cloudflared-darwin-<amd64\|arm64>.tgz` | a compiled-in pinned hash when present, else the release API's per-asset `digest`; fail-closed, and the asset URL must be on a trusted GitHub host | `{data}/tools/cloudflared/cloudflared` |
| `ngrok.rs` | ngrok's official download archive page (`ngrok_archive`, HTML) → first `<h2>Version X.Y.Z` | `ngrok-v3-<ver>-<darwin\|linux>-<amd64\|arm64>.tar.gz` from `bin.ngrok.com`, single `ngrok` member | the SHA256 listed beside that link in the newest release block; fail-closed, and the link must be `https` on exactly `bin.ngrok.com` | `{data}/tools/ngrok/ngrok` |
| `zrok.rs` | GitHub `/releases?per_page=30` → highest stable `v2.x.y` tag (not `releases/latest`: v1 maintenance releases interleave) | `zrok_<ver>_<darwin\|linux>_<amd64\|arm64>.tar.gz`, single `zrok2` member | the release API's per-asset `digest`; fail-closed | `{data}/tools/zrok/zrok2` |

Each module has a pure host→asset mapper (`current_os_arch()` → `darwin-arm64` /
`linux-x64` / `bun-darwin-aarch64` / …) that returns a typed
`ToolError::UnsupportedHost` for a platform the publisher doesn't ship, rather
than building a URL that 404s. Bun's zip is unpacked with the `zip` crate
(`default-features = false, features = ["deflate"]`, pulling only the pure-Rust
flate2 backend - pinned to 2.x to stay within the workspace's MSRV-1.77
discipline; see the `Cargo.toml` MSRV-pin block).

### Node releases

Node is the one tool installed side by side: `install_version(dirs, dl, selector, progress)`
resolves a selector against `index.json` and unpacks into
`{data}/tools/node-versions/<exact>/` (a pre-existing single-version install in
`{data}/tools/node` stays discoverable). Beyond the table above:

- **Progress.** With a progress sink (the streamed `InstallNodeStreamed` job) it
  emits Resolving, Downloading (byte progress via `download_with_progress` and
  `php_install::emit_byte_progress`), Verifying SHA-256, Unpacking, and Installed
  lines. The blocking `InstallTool` / `InstallNode` paths pass `None`; the CLI
  uses the streamed requests (`map::streamed_install`) unless `--json` is set.
- **Selectors.** `yerd_core::node::validate_selector` accepts numeric selectors,
  `node`, `lts/*` and `lts/<codename>`; `select_release` takes any
  `Into<Candidate>` (version, LTS flag, codename). The installer matches
  `lts/<codename>` against each index entry's `lts` string and the installed
  resolver (`InstalledNode::candidate`) against the `.lts` marker, both ignoring
  case. A not-installed error carries `install_hint`, which single-quotes `lts/*`.
- **Codename.** The release's LTS codename is written into the `.lts` marker; an
  empty marker (older installs) still reads as LTS with no codename.
- **Installability filter.** `yerd_core::node::installable` keeps only releases
  whose `files` list the host build (`osx-arm64-tar`, `osx-x64-tar`, `linux-x64`,
  `linux-arm64`) and whose major is at least `MIN_LISTED_MAJOR` (9, because part
  of the 8.x line ships without `npx`). The same filter backs the install and the
  `AvailableNode` listing.
- **Listing.** `available(dl, installed, today)` fetches `index.json` (a failure is
  an error) and nodejs/Release `schedule.json` (a failure leaves every `eol` unset)
  and groups them with the pure `major_lines`.
- **Per-release uninstall.** `uninstall_version(dirs, installed, last)` removes one
  release dir, the legacy `tools/node` root when its `.version` names the same
  release, and `tools/node/.default` when it names the target or no release
  remains. The default/preference decisions are the pure `plan_uninstall`, run by
  the `UninstallNode` handler before any files are touched.
- **Update cache.** `latest_patches(dl)` fetches only the index and returns the
  newest installable patch per major; `install_release` returns the same map
  from the index the installer already fetched. `node_updates.rs` stores it in
  `DaemonState::node_updates` (refreshed by the 12h PHP update tick while a
  release is installed, by every `AvailableNode`, and by every Node install),
  derives per-release `update` for `ListNode` with the pure `release_updates`,
  and keeps `DaemonState::node_update_count` (served on `Status` as
  `node_updates`) in step via `recount`, which `reconcile_tool_shims_now` also
  calls after any install or uninstall.
- **Patch replacement.** An Update (`after_node_install` with `update`) and the
  one-time startup prune (`prune_superseded_node`, guarded by
  `{data}/.node-patches-pruned`, before the startup shim reconcile) both run
  `replace_superseded_node`: the pure `plan_update`/`plan_prune` pick the
  superseded patches and repoint pins that would otherwise resolve to nothing,
  config is saved first, then each patch goes through `uninstall_version`.
- **Create-site Node.** A Laravel create with `LaravelOptions.node` set (and
  frontend dependencies not skipped) resolves that installed release in
  preflight, puts its `bin` right after the per-job bin in the job `PATH`
  (`create_site::composed_path`), and saves it as the new site's Node preference
  after registration.
- **Legacy root.** The pre-side-by-side `{data}/tools/node` install is discovered
  as a normal release; it is always LTS (that installer only fetched the latest
  LTS) and, with no `[node] default`, is the effective default via
  `legacy_default`.
- **Tool-level install and uninstall.** A no-version `install tool node` keeps a
  configured `[node] default`; without one it persists the previous effective
  default (a legacy pointer), or the new release when there was none
  (`finish_tool_install`, shared by `InstallTool` and `InstallToolStreamed`).
  `uninstall tool node` removes every release and clears `[node] default` and
  `[node.sites]`.

Project-file discovery (`.nvmrc`, then `.node-version` per directory, nearest
directory wins) and selection live in `yerd_platform::node::{project_file, select}`,
shared by `yerd exec` / `yerd which` and the daemon's `NodeSite` handler; the
precedence rule itself (`SEARCH_ORDER`, `choose`) is pure in `yerd-core`.

### Composer-built tools: the Laravel installer and WP-CLI

`laravel.rs` and `wp_cli.rs` don't fit the download-a-release-asset shape above
- neither project publishes a standalone binary with a checksum sidecar worth
pinning to. Both instead run the managed **Composer** (`composer.rs`'s phar,
so Composer itself must already be installed) as a `create-project`:

| Module | Composer package | Entry point | Layout |
|---|---|---|---|
| `laravel.rs` | `laravel/installer` | `vendor/laravel/installer/bin/laravel` | `{data}/tools/laravel/` (the create-project root) |
| `wp_cli.rs` | `wp-cli/wp-cli-bundle` (a root project depending on `wp-cli/wp-cli`, not that package itself) | `vendor/wp-cli/wp-cli/php/boot-fs.php` | `{data}/tools/wp-cli/` |

`install(dirs, progress)` runs `php <composer.phar> create-project --prefer-dist --no-interaction --no-dev <package> <staging-dir>`, streaming output through the same `drain`/`stage_and_swap` helpers the download-based tools use - so a `create-project` failure never leaves a partial install in place. The installed version is read back out of the built `composer.lock` (`wp-cli/wp-cli`'s resolved version for WP-CLI, since `wp-cli-bundle`'s own `composer.lock` has no self-entry for the *root* package the way a dependency does for Laravel's installer). **Integrity is Composer's own** (its `composer.lock` hash pinning and Packagist's TLS), not a yerd-side checksum - consistent with the "Composer needs PHP" trust boundary already described in the [Tooling guide](../guide/tooling#composer-needs-php).

The `wp` shim execs WP-CLI's absolute `boot-fs.php` path from the caller's own working directory, adding an `auto_prepend_file` for WP-CLI releases before 3.0, which splice that path unescaped into their self-re-invocation and break on a space - see [`yerd`'s `wp` shim](./binaries/yerd#cover-shims-yerd-as-a-multi-call-binary-cover_shim-rs). The daemon-side WordPress helpers still exec the entry point under its bare file name with `cwd` set to that file's own directory, with `--path=` naming the install.

::: tip WP-CLI deprecation suppression
WP-CLI's bundled dependencies emit PHP deprecation notices on newer PHP that would otherwise flood streamed job logs. See [`yerdd`'s WordPress support section](./binaries/yerdd#wordpress-support) for `QUIET_DEPRECATIONS` and the `PHP_INI_SCAN_DIR`-based fix for subprocesses WP-CLI spawns internally via `launch_self()`.
:::

## Shims: `reconcile_tool_shims`

The commands a tool provides are symlinks in `{data}/bin` - the same directory as
the PHP `php`/`php<ver>`/`phpcover` shims. The two reconcilers partition the
namespace cleanly: the PHP reconcile only prunes `php<X.Y>*` names, and
`reconcile_tool_shims` owns `composer`/`node`/`npm`/`npx`/`bun`/`bunx`/`pnpm`/`pnpx`/`laravel`/`wp`/`cloudflared`/`ngrok`/`zrok2`.

For each installed tool it creates `(name → target)` links via the shared
`php_install::place_symlink` (atomic temp+rename); for each **uninstalled** tool
it prunes that tool's owned names. Pruning keys on **name-ownership** gated on
`symlink_metadata().is_symlink()` - never `target.exists()` - so a link left
dangling by an uninstall is still removed. Per-tool targets:

| Tool | Link → target |
|---|---|
| Composer | `composer` → the `yerd` binary (a multi-call shim, like `phpcover`) |
| Node | `node`/`npm`/`npx` → **absolute** `node_root/bin/{…}` |
| Bun | `bun` → `bun_root/bun`; `bunx` → `{data}/bin/bun` (sibling; Bun dispatches on argv0) |
| pnpm | `pnpm` → `pnpm_root/pnpm`; `pnpx` → `pnpm_root/pnpx`, a hard link of `pnpm` (pnpm dispatches on `current_exe`, which resolves symlinks on Linux) |
| cloudflared | `cloudflared` → `{data}/tools/cloudflared/cloudflared` directly (unversioned path, and the documented outbound-proxy exception, so no multi-call shim) |
| ngrok | `ngrok` → the `yerd` binary (multi-call shim resolving `{data}/tools/ngrok/ngrok`, with the outbound proxy env) |
| zrok | `zrok2` → the `yerd` binary (multi-call shim resolving `{data}/tools/zrok/zrok2`, with the outbound proxy env) |

::: tip Why npm points at an absolute path
Node's `bin/npm` and `bin/npx` are themselves *relative* symlinks into
`../lib/node_modules/npm`. Pointing `{data}/bin/npm` at the **absolute**
`node_root/bin/npm` lets the kernel resolve that inner relative link correctly
(each link resolves relative to its own directory). The npm-cli shebang
`#!/usr/bin/env node` then finds `{data}/bin/node` via `PATH`. Pointing
`{data}/bin/npm` straight at `npm-cli.js` would lose npm's own arg handling.
:::

### Concurrency

`{data}/bin` is written by both the PHP reconcile and the tool reconcile, and the
daemon serves IPC requests `tokio::spawn`-per-connection - so two clients could
mutate the directory at once. `reconcile_tool_shims_now` takes the **same**
`state.shim_reconcile` mutex as the PHP reconcile, serialising all `{data}/bin`
mutation. The slow download runs *before* the lock is taken; only the reconcile
holds it.

## The `composer` exec shim (`bin/yerd/src/composer_shim.rs`)

Composer is a phar, so its `composer` command can't be a direct symlink - it
needs a PHP interpreter. Like the [cover shims](./binaries/yerd#cover-shims-yerd-as-a-multi-call-binary-cover_shim-rs),
`{data}/bin/composer` symlinks to the `yerd` binary, which detects `argv[0] ==
"composer"` *before clap* (in `main.rs`, ahead of `cover_shim::dispatch`) and
`exec`s the default managed PHP against `{data}/tools/composer/composer.phar`,
pointing `PHPRC` at that version's CLI ini (`php-cli-<minor>.ini`, else the base
`php-cli.ini`) so per-version extensions and settings apply. Without it Composer
would inherit the base `php-cli.ini` exported by the shell profile, which has no
extension lines. If no PHP is installed it prints a clear "install a PHP version" message; if the
phar is absent it points the user at the Tooling page.

## IPC contract

Three additive variants (no `PROTOCOL_VERSION` bump - see
[IPC Protocol](./ipc-protocol)):

| Request | Response |
|---|---|
| `ListTools` | `Tools { tools: Vec<ToolStatus> }` |
| `InstallTool { tool: String }` | `Ok` / `Error` |
| `UninstallTool { tool: String }` | `Ok` / `Error` |

`ToolStatus` lives in `crates/yerd-ipc/src/status.rs` (alongside `ServiceStatus`/
`DatabaseSummary`); its field declaration order is the wire contract and is pinned
by `tests/wire_stability.rs`. The install/uninstall arms run the slow work with no
lock held, then call `reconcile_tool_shims_now`; the daemon also reconciles tool
shims once at startup (self-healing the `composer` link if the `yerd` binary
moved between runs).

**Update poll.** `tool_updates.rs` polls every installed tool's upstream on the
shared 12-hour tick (notify-only) and caches the newest version per tool, which
`ListTools` compares with what is installed. `CheckToolUpdates` runs the same
poll on demand and replies with a fresh `Tools` listing. The daemon also keeps
the set of tools with a pending update (`DaemonState::tool_update_ids`), served
on `Status` as `tool_updates` for the sidebar badge, together with
`tools_checked_at`, the time of the last poll that reached upstream. Every
listing republishes the set, the tick refreshes it with a narrow recount (no
external-tool tagging), and a successful install or uninstall drops that id.

## GUI & CLI wiring

- **Tauri** (`apps/yerd-gui/src-tauri/src/commands.rs`): `list_tools`,
  `check_tool_updates`, `install_tool(tool)`, `uninstall_tool(tool)` - each `finish(exchange(&Request::…))`,
  registered in `main.rs`'s `generate_handler!`. No capabilities edit (our
  `#[tauri::command]`s are permitted by registration).
- **Frontend**: `ipc/types.ts` (`ToolStatus` + the `tools` response), `ipc/client.ts`
  (`listTools`/`checkToolUpdates`/`installTool`/`uninstallTool`),
  `views/ToolingView.vue` (Installed / Updates / Available / All tabs, a filter,
  Check for updates, and tiles grouped into category sections by
  `lib/tooling.ts`; install/update/uninstall with a busy spinner and toasts), plus the `SideNav.vue` + `router.ts` entries that place
  **Tooling** between Sites and Services. The view filters Node out of the
  `ListTools` reply: Node has its own page, `/node` (`NodeView.vue`), which drives
  the [Node requests](./ipc-protocol) instead of `InstallTool` / `UninstallTool`.
- **CLI**: `yerd tools`, `yerd install tool <id>`, `yerd uninstall tool <id>` -
  install streams as a job (`InstallToolStreamed`, or `InstallNodeStreamed` for a
  Node selector) unless `--json` is set; a `Tool` variant on the `InstallTarget`/`UninstallTarget` enums and a `Tools`
  command, mapped in `map::to_request` (exhaustive, compile-checked) with an
  explicit `Response::Tools` arm in `map::render` (which has a wildcard, so a
  missing arm would silently misrender).

## Composer is opt-in

Composer was briefly auto-installed on daemon start; that was reverted when the
Tooling page landed. The startup/12h auto-fetch and the unconditional `composer`
shim were removed; Composer now installs only via `InstallTool` (or `yerd install
tool composer`), and its phar moved from `{data}/composer/` to
`{data}/tools/composer/`. A fresh daemon start performs no Composer network I/O.

## Tests

- **Pure helpers** (inline): the `sha_for_asset` exact-match against a multi-asset
  fixture with `-baseline`/`-musl`/`-profile` decoys and a CRLF line;
  `extract_root_dir`'s single-child invariant; Node's LTS pick from an
  `index.json` fixture; the host→asset mappers; Composer's `min-php` selection;
  Bun's zip unpack preserving the executable bit.
- **Subsystem**: `status` reflects the marker; `stage_and_swap` places then
  replaces in place; `reconcile_tool_shims` creates an installed tool's links,
  prunes an uninstalled tool's, and leaves PHP shims untouched.
- **Wire stability**: byte-shape goldens for `ListTools`/`InstallTool`/
  `UninstallTool` and `Tools` in `crates/yerd-ipc/tests/wire_stability.rs`.

## See also

- [Tooling guide](../guide/tooling) - the user-facing view.
- [yerdd (daemon)](./binaries/yerdd) - the host process and its
  [cover-shim/pcov](./binaries/yerdd#cover-shim-reconciliation-and-pcov) sibling.
- [yerd (CLI)](./binaries/yerd) - the multi-call binary that backs `composer`.
- [IPC Protocol](./ipc-protocol) - the additive wire contract.
