# PHP

Yerd downloads prebuilt static PHP builds and runs an FPM pool per installed version. The [PHP Versions guide](../../guide/php-versions) covers this in depth.

## Choosing the version

The `use` command is overloaded by argument count:

| Command | Description | Example |
| --- | --- | --- |
| `yerd use <VERSION>` | Set the **global** default: the terminal `php` shim and the per-site fallback. | `yerd use 8.5` |
| `yerd use <SITE> <VERSION>` | Set the PHP version for a single named site. | `yerd use blog 8.3` |
| `yerd use <SITE> --default` | Clear a site's pin, so it follows the global default. | `yerd use blog --default` |

```sh
yerd use 8.5          # global default for the `php` shim and new sites
yerd use blog 8.3     # pin one site to 8.3
```

After a successful global `yerd use <version>` (human output only), `yerd` prints a hint telling you which directory holds the managed `php` shim and warns if a different `php` is found earlier on your `PATH` and would shadow it.

::: warning `yerd use` refuses a legacy version as the default
`yerd use <VERSION>` is refused for an out-of-support [legacy version](../../guide/php-versions#legacy-php-versions)
(7.4 / 8.0 / 8.1) - legacy versions can't be the global default. `yerd use <SITE> <VERSION>`
still accepts one, pinning it to that site only.
:::

## Managing installed versions

| Command | Description | Example |
| --- | --- | --- |
| `yerd install php <VERSION> [--legacy]` | Install a PHP version (downloads a prebuilt static build). | `yerd install php 8.5` |
| `yerd uninstall php <VERSION>` | Uninstall a PHP version (removes its files; blocked if in use). | `yerd uninstall php 8.3` |
| `yerd update php [VERSION]` | Update a PHP version to the latest release. Omit the version to update every installed version. | `yerd update php` |
| `yerd restart php [VERSION]` | Restart a PHP FPM pool. Omit the version to restart every running pool. | `yerd restart php 8.5` |
| `yerd list php [--check] [--available]` | List installed PHP versions and the global default. | `yerd list php` |

```sh
yerd install php 8.5      # download + run an 8.5 FPM pool
yerd update php           # update all installed versions to latest
yerd update php 8.5       # update just 8.5
yerd restart php          # restart every running pool
yerd uninstall php 8.3    # remove 8.3 (refused if a site still uses it)
```

### The `--legacy` flag

`7.4`, `8.0`, and `8.1` are out-of-support [legacy versions](../../guide/php-versions#legacy-php-versions)
served from a separate manifest. Installing one requires the explicit `--legacy` flag:

```sh
yerd install php 7.4 --legacy
```

Without `--legacy`, `yerd install php 7.4` prints an out-of-support warning and
refuses to install. `--legacy` is a no-op (accepted but unnecessary) for a
supported version.

### `yerd list php` flags

| Flag | Description |
| --- | --- |
| `--check` | Poll the distribution now to refresh "update available" status. Without it, status is served from the daemon's cache (no network). |
| `--available` | List the versions installable from the distribution instead, tagging ones already installed. **Takes precedence over `--check`.** |

```sh
yerd list php                 # installed versions, from cache (no network)
yerd list php --check         # installed versions, freshly checking for updates
yerd list php --available     # everything installable, tagging what you have
```

Installed versions are printed one per line; the current default is marked `(default)`, and any version with a newer release shows `update available: <installed> -> <latest>`. Each installed version then gets a `PHP <version>:` section listing its per-version overrides, custom ini directives, and its [FPM pool size](#fpm-pool-size) - the pool line always prints, showing `(default)` for a version you have not changed. If nothing is installed, `yerd list php` suggests `yerd install php <default>`.

`yerd list php --available` also prints a trailing **Legacy (out of support - no
coverage, no dumps, cannot be default)** section listing the installable
[legacy versions](../../guide/php-versions#legacy-php-versions), tagging any
already installed - the section is omitted when there are none.

## Global PHP ini settings

`set` and `unset` manage global PHP ini defaults that are applied to **every** installed version. `set` writes a value; `unset` resets a setting back to PHP's built-in default (the wire convention is an empty value).

| Command | Description | Example |
| --- | --- | --- |
| `yerd set php <SETTING> <VALUE> [--only <VERSION>]` | Set a PHP ini default. With `--only`, only that installed version is affected (a per-version override). | `yerd set php memory_limit 512M` |
| `yerd unset php <SETTING> [--only <VERSION>]` | Reset a setting to PHP's built-in value. With `--only`, only that version's override is removed (the global default applies again). | `yerd unset php memory_limit` |

```sh
yerd set php memory_limit 512M
yerd set php display_errors On
yerd unset php memory_limit
yerd set php memory_limit 1G --only 8.3    # only PHP 8.3 gets 1G
yerd unset php memory_limit --only 8.3     # 8.3 inherits the global value again
```

**Precedence:** a version's effective value is its `--only` override when set, else
the global value, else PHP's built-in default. Changing a per-version value
restarts **only** that version's pool; a global change restarts every running
pool. Per-version values survive uninstalling and reinstalling the version.

The setting name (and, for `set`, the value) is validated client-side before connecting, so a typo or an out-of-shape value is a clean usage error rather than a round-trip. The supported settings are:

| Setting | Shape |
| --- | --- |
| `memory_limit` | byte size (e.g. `512M`), or `-1` for unlimited |
| `max_execution_time` | integer |
| `max_input_time` | integer |
| `max_file_uploads` | integer |
| `upload_max_filesize` | byte size (e.g. `64M`) |
| `post_max_size` | byte size (e.g. `64M`) |
| `display_errors` | boolean flag (e.g. `On` / `Off`) |
| `error_reporting` | an `error_reporting` expression |
| `ffi.enable` | on/off (e.g. `on` / `off`); off by default. Web (FPM) only: `on` writes `php_admin_value[ffi.enable] = true` so FFI works in web requests (needed for php-vips); `off` or unset keeps PHP's `preload` default. The CLI already allows FFI. libvips is installed separately |

::: tip
The configured settings are echoed back by `yerd list php` under a `settings:` block, and each version's overrides, directives, and pool size follow in a `PHP <version>:` section, so you can confirm what's currently applied. See the [Configuration Reference](../configuration) for how these are stored and rendered into FPM config.
:::

## Custom extensions

`yerd php ext` registers extra PHP extensions (`.so`) that Yerd's builds don't
ship. A registered extension loads into **both** the FPM (web) runtime and the CLI
for its version. Native extensions are ABI-bound to a PHP minor, so each is
registered under one version.

| Command | Description | Example |
| --- | --- | --- |
| `yerd php ext add <VERSION> <PATH> [--zend] [--name <NAME>]` | Register an extension for a version. | `yerd php ext add 8.5 /opt/php/pecl/scrypt.so` |
| `yerd php ext remove <VERSION> <NAME>` | Remove a registered extension by name. | `yerd php ext remove 8.5 scrypt` |
| `yerd php ext list` | List registered extensions, grouped by version. | `yerd php ext list` |

```sh
yerd php ext add 8.5 /opt/homebrew/lib/php/pecl/20250925/scrypt.so
yerd php ext add 8.5 /opt/php/ioncube_loader.so --zend --name ioncube
yerd php ext list
yerd php ext remove 8.5 scrypt
```

- `VERSION` is a `major.minor` (e.g. `8.5`) and must be installed.
- `PATH` must be an absolute path ending in `.so`, with no control characters,
  NUL, `"`, or `$` (spaces are allowed). It is validated client-side before
  connecting, so a bad path is a clean usage error rather than a round-trip.
- `--zend` loads it as a `zend_extension` (opcache-style) rather than a
  plain `extension`.
- `--name` sets the removal/display handle; it defaults to the `.so` basename.

On `add`, the daemon **load-probes** the `.so` against that version's PHP and
rejects it if it can't load (wrong-version build, missing dependency, or a Zend
extension registered without `--zend`), so a bad extension is a clear error rather
than a broken pool. `add`/`remove` restart that version's running FPM pool.

::: tip Xdebug is built in
You don't need to register Xdebug yourself: Yerd ships it for PHP 8.2-8.5 and
turns it on per version with [`yerd xdebug on`](./xdebug). While a version's
managed Xdebug is on, `add` refuses an `xdebug.so` for that version, and
`yerd xdebug on` refuses while a hand-registered Xdebug is loaded, so it is
never loaded twice. See [Debugging with Xdebug](../../guide/xdebug).
:::
`yerd php ext list` tags any extension whose `.so` is missing on disk with
`(missing!)`. See the [Configuration Reference](../configuration#php) for how the
registry is stored.

## Custom ini directives

`yerd php ini` sets free-form ini directives for **one** installed version - the
directives Yerd's typed allowlist doesn't cover, typically extension settings
like `apc.shm_size` or `opcache.jit_buffer_size`. They apply to that version's
FPM (web) pool and its CLI.

| Command | Description | Example |
| --- | --- | --- |
| `yerd php ini set <VERSION> <NAME> <VALUE>` | Set a directive for one installed version. | `yerd php ini set 8.3 apc.shm_size 128M` |
| `yerd php ini unset <VERSION> <NAME>` | Remove a directive. | `yerd php ini unset 8.3 apc.shm_size` |
| `yerd php ini list` | List per-version overrides, directives, and pool sizes (same output as `yerd list php`). | `yerd php ini list` |

```sh
yerd php ext add 8.3 /opt/php/pecl/mongodb.so          # 1. load the extension
yerd php ini set 8.3 mongodb.debug stderr               # 2. configure it
yerd php ini list
yerd php ini unset 8.3 mongodb.debug
```

Names and values are **shape-validated** (no control characters or the ini
metacharacters `[ ] = ; #`), but not semantically: a well-formed directive PHP
doesn't recognise is simply ignored by PHP. Directives Yerd manages through
typed paths are refused with a pointer to the right command: the eight
[allowlisted settings](#global-php-ini-settings) (use `yerd set php`,
optionally with `--only`), `extension`/`zend_extension` (use `yerd php ext`),
and `openssl.cafile`/`curl.cainfo` (Yerd manages the CA bundle).

In the FPM pool config a directive renders as `php_value[name] = value`
(FPM coerces boolean-valued directives); in the version's CLI ini it renders as
a plain `name = value` line. Setting or removing a directive restarts only that
version's pool, and directives survive uninstalling and reinstalling the
version.

While a version's [managed Xdebug](./xdebug) is on, the directives
`xdebug.mode`, `xdebug.start_with_request` and `opcache.jit` set here are not
rendered into that version's pool (Yerd sets them on the FPM command line).
Any other `xdebug.*` directive, such as `xdebug.client_port`, still applies and
overrides Yerd's value.

FPM's own pool-block settings (anything starting with `pm.`) are **not** ini
directives and are refused here with a pointer at
[`yerd php pool`](#fpm-pool-size).

## FPM pool size

`yerd php pool` sets how many PHP workers one installed version may run at
once. This is FPM's `pm.max_children`, and it applies to that version's web
(FPM) pool only - never its CLI.

| Command | Description | Example |
| --- | --- | --- |
| `yerd php pool set <VERSION> max_children <N>` | Set the worker ceiling for one installed version. | `yerd php pool set 8.4 max_children 32` |
| `yerd php pool unset <VERSION> max_children` | Reset the ceiling to the default of 16. | `yerd php pool unset 8.4 max_children` |
| `yerd php pool list` | List per-version overrides, directives, and pool sizes (same output as `yerd list php`). | `yerd php pool list` |

```sh
yerd php pool set 8.4 max_children 32
yerd php pool list
#   pm.max_children = 32  (overrides default 16)
yerd php pool unset 8.4 max_children
```

The default is **16** and the accepted range is **1 to 1024**. Yerd runs each
pool in FPM's `ondemand` mode, so workers are spawned as requests arrive rather
than preallocated: raising the ceiling costs nothing while the pool is idle.
An idle worker is kept for ten minutes before it exits, so pages reloaded during
a working session reuse a warm worker.
Raise it when requests start queueing behind long-running work - queue workers,
parallel test runs, or many open browser tabs against the same site.

Setting or resetting the ceiling restarts only that version's pool, and the
value survives uninstalling and reinstalling the version. In the desktop app
the same control lives in the **Per-version configuration** card, under **FPM
pool size**.

## FPM log {#fpm-log}

`yerd php logs` prints the tail of one version's FPM log. It holds what PHP
writes itself rather than what your app logs: fatal and parse errors,
"Allowed memory size exhausted", `max_execution_time` timeouts, warnings,
crashed workers, and FPM's own pool messages. It is the place to look when a
page returns a blank 500 and nothing shows up in your app's log or in
[Insights](../../guide/laravel-dumps).

| Command | Description | Example |
| --- | --- | --- |
| `yerd php logs <VERSION> [-n N]` | Print the last `N` lines (default 100). | `yerd php logs 8.4 -n 50` |

The log covers the running daemon process: each fresh daemon start writes a
new file, so lines from an earlier run don't appear. `yerd restart daemon`
restarts in place and keeps writing to the same file. Lines come from the last
64 KiB of the file, so a large `-n` can print fewer lines than asked. A version
whose pool hasn't started yet prints `no log output`. In the desktop app, open a
PHP site's **···** menu and choose **PHP log** to follow the log for that site's
version live (Laravel Rust and Laravel Go sites don't have one).
