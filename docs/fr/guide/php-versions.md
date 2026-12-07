<!-- i18n:seed -->
# PHP Versions

Yerd runs **any number of PHP versions side by side** and lets you pick which one each site uses. PHP isn't bundled, so the install stays small. The first time you ask for a version, Yerd downloads a prebuilt, statically-linked PHP build that Yerd publishes itself (signed and checksummed) and supervises one PHP-FPM pool per version behind the [reverse proxy](./sites).

## In the desktop app

The fastest way to manage PHP is the **PHP** page (under the **Environment** group) in the [desktop app](./desktop-app#php). It's a live view of every installed version and the controls to change them, with no commands to remember.

<ThemedImage light="/images/php-light.png" dark="/images/php-dark.png" alt="The PHP page: Shared defaults and PHP 8.4, 8.3 and 7.4 in the list, an update banner for 8.3, and PHP 8.4's inspector with its settings grid, extra extensions, ini directives and Xdebug switch" />

- The list starts with a **Shared defaults** row, then your installed versions, newest first. Each version shows a **Default** or **Legacy** chip, its patch and live FPM pool state (running, idle or failed), **Xdebug on** when its pool loads [Xdebug](./xdebug), and either an update chip (e.g. `↑ 8.4.15`) or a faint **customised** tag when it has its own configuration. **Install another version** sits at the end. On a narrower window the list becomes a table (patch, FPM, memory (RSS), Xdebug and update columns) and picking a row opens its details in a drawer.

  <ThemedImage light="/images/php-compact-light.png" dark="/images/php-compact-dark.png" alt="The PHP page at a narrower window size: a table with patch, FPM, memory, Xdebug and update columns for each version" />

- **Check for updates** re-checks for patch updates. When any are pending, a banner under the list offers **Update** (one version) or **Update all** - [updates are notify-only](#updates-are-notify-only).
- **Install PHP** opens one list of installable versions: supported ones first, then the [legacy minors](#legacy-php-versions) (7.4 / 8.0 / 8.1), with installed versions marked. Picking a legacy version shows an out-of-support warning and an **I understand — install it anyway** checkbox that must be ticked before **Install** is enabled. A progress dialog shows the download; you can close it and Yerd keeps installing in the background (the sidebar shows the install, and a notification says when it's done).

  <ThemedImage light="/images/php-install-light.png" dark="/images/php-install-dark.png" alt="The Install PHP dialog: supported versions 8.5 to 8.2 above the legacy 8.1, 8.0 and 7.4, with legacy 8.1 picked and its out-of-support warning and confirmation checkbox" />

- Picking a version shows its inspector: its status, **Restart pool** (when the pool is running or failed), and a `···` menu with **Make default** (disabled for the default and for legacy versions), **Update to …** (when available) and **Uninstall PHP …**.
- The inspector's **Settings** grid overrides the [shared defaults](#tuning-php-settings) for that version (empty fields inherit them; see [Per-version configuration](#per-version-configuration)). Changed rows get a blue dot, and **Reset to shared** blanks them all. The grid also holds **FPM workers** (how many PHP workers that version may run at once) and, when the build includes FFI, **FFI in web requests**. **Save changes**, in a bar pinned to the bottom of the inspector, applies the fields you changed (anything set meanwhile from the CLI is kept) and restarts only that version's pool.

  <ThemedImage light="/images/php-version-settings-light.png" dark="/images/php-version-settings-dark.png" alt="PHP 8.3's inspector with two unsaved changes: Memory limit 1G and FPM workers 24 marked with blue dots, the other fields showing the inherited shared values, and the pinned Save changes bar" />

- Below the grid, **Extra extensions** registers [custom extensions](#custom-extensions) and **Other ini directives** edits free-form directives (e.g. `apc.shm_size = 128M`); both apply as you add, edit or remove. The **Xdebug** section holds the [bundled Xdebug](./xdebug) switch, its modes and its start trigger.
- The **Shared defaults** pane edits the [global ini defaults](#tuning-php-settings) applied to every version, plus the FFI switch and **Restart all pools**. Leave a field blank to use PHP's built-in default; **Save changes** (pinned at the bottom) applies only the fields you changed and restarts every running pool.

  <ThemedImage light="/images/php-shared-defaults-light.png" dark="/images/php-shared-defaults-dark.png" alt="The Shared defaults pane: memory, upload, execution and error settings applied to every version, the FFI in web requests switch and Restart all pools" />

- Unsaved edits are marked in the list and survive switching between versions; closing the drawer with unsaved edits asks first.

## From the command line

### Installing a version

```sh
yerd install php 8.5
```

Yerd detects your platform (`linux`/`macos`, `x86_64`/`aarch64`), fetches Yerd's signed `php.json` manifest, resolves the single published build for your platform and minor, downloads the CLI and FPM tarballs, verifies each against its published SHA-256, then atomically swaps them into place. The manifest is the source of truth for what's installable, so a new PHP patch becomes available as soon as Yerd's build pipeline publishes it.

Installs are **idempotent**: running it again replaces the directory with a fresh download of the current build. If the version isn't published for your platform, the install fails cleanly and writes nothing. The running daemon picks up a new version automatically, no restart required.

::: info A version is always a major.minor
A "PHP version" means a `major.minor` pair like `8.5`, never a full patch like `8.3.12`. Yerd installs and tracks the latest patch of the minor you ask for, and updates move you to a newer patch of that same minor. Input is `8.5` (or `php8.5`); major must be `5..=9`, minor `0..=99`.
:::

::: info Downloads are signed and hash-verified
The `php.json` manifest is signed with a dedicated minisign key whose public half is embedded in Yerd; the daemon verifies that signature before trusting the manifest, then verifies each downloaded tarball against the SHA-256 the manifest lists. Because PHP runs as you, this verification is on the install critical path, not just updates.
:::

### Legacy PHP versions

Yerd also serves three **out-of-support** minors - **7.4**, **8.0**, and **8.1** -
from a separate, independently-signed `php-legacy.json` manifest. It's the same
minisign key and the same per-tarball SHA-256 verification as `php.json`, just a
different listing.

These versions are past their upstream end of life and may contain **unpatched
security vulnerabilities**, so installing one requires an explicit opt-in:

```sh
yerd install php 7.4 --legacy
```

Running `yerd install php 7.4` without `--legacy` refuses and prints an
out-of-support warning instead of installing. In the desktop app, the
**Install PHP** dialog lists the legacy minors under their own **Legacy**
heading; picking one shows an out-of-support warning and a mandatory
confirmation checkbox ("I understand — install it anyway") before the Install
button is enabled.

A legacy version carries hard restrictions once installed:

- **Cannot be the global default.** `yerd use 7.4` is refused; the desktop app
  disables **Make default** for legacy versions.
- **No code coverage.** `phpcover`, `php7.4cover` / `php8.0cover` / `php8.1cover`,
  and `yerd coverage` all error rather than run - see [Code Coverage](./code-coverage).
- **Insights is timing only.** Requests are still timed, but there are no
  queries, dumps or cold starts; Insights settings marks legacy rows **TOO OLD:
  TIMING ONLY** - see [Insights](./laravel-dumps).
- **No `pcov` or `yerd-dump` `.so` builds.** Neither extension is built for EOL
  PHP, which is why coverage and Insights' extension data don't work on legacy versions.

A legacy version **can** still be assigned to an individual site
(`yerd use my-app 7.4`), just not as the global default. See
[Per-site versions](#per-site-versions).

### Bundled extensions

Yerd's builds ship the **bulk** extension set, so a real-world Laravel app has
what it needs out of the box - highlights include **`intl`** (ICU, required by
Laravel's `Number` helper), **`sodium`**, **`mysqli`**, **`gd`**, **`imagick`**,
**`redis`**, **`opcache`**, and **`swoole`**. Database access is covered by the
**`pdo_mysql`**, **`pdo_pgsql`**, and **`pdo_sqlite`** PDO drivers (so
`PDO::getAvailableDrivers()` returns all three) alongside the native `mysqli`,
`pgsql`, and `sqlite3` extensions. Coverage is provided separately by `pcov` - see
[Code Coverage](./code-coverage).

The authoritative list for any install is `php -m` (via the
[`php` shim](#the-global-default)); the full set for the current builds is below.
It rarely changes between patch updates.

<details>
<summary><b>Full bundled extension list</b> (PHP 8.5; 8.4 is identical minus <code>lexbor</code> and <code>uri</code>)</summary>

Entries marked *(core)* are part of every standard PHP build; the rest are the
extras Yerd's "bulk" build adds. Two extensions are **new in PHP 8.5** and absent
on 8.4, as noted.

| Extension | What it does |
| --- | --- |
| `apcu` | In-process shared-memory cache (APCu) for storing user data across a pool's requests. |
| `bcmath` | Arbitrary-precision decimal arithmetic for money and other exact-math needs. |
| `bz2` | bzip2 stream compression and decompression. |
| `calendar` | Conversions between calendar systems (Julian day count, Gregorian, Jewish, French). |
| `Core` | *(core)* The PHP engine itself: language constructs and built-in functions. |
| `ctype` | *(core)* Fast character-class checks such as `ctype_digit()` and `ctype_alpha()`. |
| `curl` | Network transfers via libcurl (HTTP/S, FTP, and more); the default backend for Guzzle. |
| `date` | *(core)* Date and time handling, including `DateTime` and timezone data. |
| `dba` | Key/value database abstraction over dbm-style engines (GDBM and friends). |
| `dom` | *(core)* Tree-based DOM API for reading and manipulating XML and HTML documents. |
| `event` | libevent bindings for event-driven, non-blocking I/O loops. |
| `exif` | Reads EXIF metadata (camera, orientation, GPS) embedded in image files. |
| `ffi` | Foreign Function Interface: call native C libraries from PHP, as php-vips does with libvips. See [FFI and php-vips](#ffi-and-php-vips). |
| `fileinfo` | *(core)* Detects a file's MIME type from its contents rather than its name. |
| `filter` | *(core)* Validates and sanitizes data with `filter_var()` (emails, URLs, ints, …). |
| `ftp` | Client-side FTP protocol support. |
| `gd` | Image creation and manipulation: resize, crop, draw, and convert common formats. |
| `gmp` | Arbitrary-precision integer arithmetic via GNU MP, faster than `bcmath` for big integers. |
| `hash` | *(core)* General hashing framework (`hash()`, HMAC) covering many algorithms. |
| `iconv` | *(core)* Character-set conversion between text encodings. |
| `imagick` | ImageMagick bindings for advanced image processing and a wide range of formats. |
| `imap` | Access to IMAP, POP3, and NNTP mailboxes. |
| `intl` | Unicode/ICU internationalization: number and date formatting, collation, transliteration - required by Laravel's `Number` helper. |
| `json` | *(core)* JSON encoding and decoding. |
| `ldap` | LDAP directory client (OpenLDAP), including paged-results controls for Active Directory and similar servers. |
| `lexbor` | **New in PHP 8.5.** The Lexbor HTML5 engine powering the new `\Dom\HTMLDocument` parser. |
| `libxml` | *(core)* The shared libxml2 foundation the other XML extensions build on. |
| `mbstring` | Multibyte-safe string functions for UTF-8 and other encodings. |
| `mysqli` | The improved, feature-complete MySQL/MariaDB driver. |
| `mysqlnd` | The native driver backend that `mysqli` and PDO's MySQL driver run on. |
| `openssl` | TLS, symmetric/asymmetric encryption, signatures, and X.509 certificate handling. |
| `opentelemetry` | Engine hooks that let OpenTelemetry auto-instrument code for tracing and metrics. |
| `pcntl` | Unix process control (fork, signals, `waitpid`) for CLI worker processes. |
| `pcre` | *(core)* Perl-compatible regular expressions, i.e. the `preg_*` functions. |
| `PDO` | *(core)* The database-access abstraction layer; the bundled drivers cover MySQL, PostgreSQL, and SQLite. |
| `pdo_mysql` | PDO driver for MySQL/MariaDB. |
| `pdo_pgsql` | PDO driver for PostgreSQL. |
| `pdo_sqlite` | PDO driver for SQLite. |
| `pgsql` | Native PostgreSQL client library (libpq-backed `pg_*` functions). |
| `Phar` | *(core)* PHP Archive support: bundle a whole application into one distributable file. |
| `posix` | POSIX system-call bindings (users, groups, process info) on Unix. |
| `protobuf` | Google Protocol Buffers runtime for compact, fast binary (de)serialization. |
| `random` | *(core)* The modern randomness API (`Randomizer` engines, `random_int()`). |
| `readline` | Interactive line editing and history for CLI and REPL programs. |
| `redis` | Client for the Redis / Valkey in-memory data store (phpredis). |
| `Reflection` | *(core)* Runtime introspection of classes, functions, and attributes. |
| `session` | *(core)* Server-side session state management. |
| `shmop` | Direct read/write access to shared-memory segments. |
| `SimpleXML` | *(core)* Simple object-oriented access to XML documents. |
| `soap` | SOAP client and server for XML web services. |
| `sockets` | Low-level BSD sockets API for building custom network protocols. |
| `sodium` | *(core)* Modern libsodium cryptography: authenticated encryption, signing, and hashing. |
| `SPL` | *(core)* Standard PHP Library: data-structure classes, iterators, and interfaces. |
| `sqlite3` | The self-contained, embedded SQLite database engine. |
| `standard` | *(core)* PHP's standard function library (strings, arrays, math, files, URLs, …). |
| `swoole` | Coroutine-based async runtime and high-performance server framework. |
| `sysvmsg` | System V message-queue inter-process communication. |
| `sysvsem` | System V semaphores for coordinating processes. |
| `sysvshm` | System V shared-memory inter-process communication. |
| `tokenizer` | *(core)* Tokenizes PHP source code; used by linters and static analysis tools. |
| `uri` | **New in PHP 8.5.** A built-in, spec-compliant URI parser (RFC 3986 and WHATWG). |
| `xml` | *(core)* Event-based (SAX/Expat) XML parsing. |
| `xmlreader` | *(core)* Pull-based streaming reader for large XML documents. |
| `xmlwriter` | *(core)* Streaming writer for generating XML. |
| `xsl` | XSLT 1.0 stylesheet transformations over the DOM. |
| `Zend OPcache` | Caches compiled PHP bytecode in shared memory so scripts aren't re-parsed each request (a Zend extension). The JIT works alongside `swoole`. |
| `zip` | Reading and writing ZIP archives. |
| `zlib` | gzip / deflate stream compression. |

</details>

Need something not in this set? Register your own with
[`yerd php ext`](#custom-extensions).

[Legacy versions](#legacy-php-versions) (7.4 / 8.0 / 8.1) ship a smaller, uniform
extension set built once across all three EOL minors, dropping `ffi` and a few
extensions that need PHP 8.0+ or a newer `swoole` than 7.4 can run.

<details>
<summary><b>Legacy build extension list</b> (7.4 / 8.0 / 8.1 - identical across all three)</summary>

| Extension | What it does |
| --- | --- |
| `apcu` | In-process shared-memory cache (APCu) for storing user data across a pool's requests. |
| `bcmath` | Arbitrary-precision decimal arithmetic for money and other exact-math needs. |
| `bz2` | bzip2 stream compression and decompression. |
| `calendar` | Conversions between calendar systems (Julian day count, Gregorian, Jewish, French). |
| `ctype` | Fast character-class checks such as `ctype_digit()` and `ctype_alpha()`. |
| `curl` | Network transfers via libcurl (HTTP/S, FTP, and more); the default backend for Guzzle. |
| `dba` | Key/value database abstraction over dbm-style engines (GDBM and friends). |
| `dom` | Tree-based DOM API for reading and manipulating XML and HTML documents. |
| `event` | libevent bindings for event-driven, non-blocking I/O loops. |
| `exif` | Reads EXIF metadata (camera, orientation, GPS) embedded in image files. |
| `fileinfo` | Detects a file's MIME type from its contents rather than its name. |
| `filter` | Validates and sanitizes data with `filter_var()` (emails, URLs, ints, …). |
| `ftp` | Client-side FTP protocol support. |
| `gd` | Image creation and manipulation: resize, crop, draw, and convert common formats. |
| `gmp` | Arbitrary-precision integer arithmetic via GNU MP, faster than `bcmath` for big integers. |
| `iconv` | Character-set conversion between text encodings. |
| `imagick` | ImageMagick bindings for advanced image processing and a wide range of formats. |
| `imap` | Access to IMAP, POP3, and NNTP mailboxes. |
| `intl` | Unicode/ICU internationalization: number and date formatting, collation, transliteration. |
| `ldap` | LDAP directory client (OpenLDAP), including paged-results controls for Active Directory and similar servers. |
| `mbregex` | Multibyte-aware regular expressions (the `mb_ereg*` functions). |
| `mbstring` | Multibyte-safe string functions for UTF-8 and other encodings. |
| `mysqli` | The improved, feature-complete MySQL/MariaDB driver. |
| `mysqlnd` | The native driver backend that `mysqli` and PDO's MySQL driver run on. |
| `opcache` | Caches compiled PHP bytecode in shared memory so scripts aren't re-parsed each request. |
| `openssl` | TLS, symmetric/asymmetric encryption, signatures, and X.509 certificate handling. |
| `pcntl` | Unix process control (fork, signals, `waitpid`) for CLI worker processes. |
| `pdo` | The database-access abstraction layer. |
| `pdo_mysql` | PDO driver for MySQL/MariaDB. |
| `pdo_pgsql` | PDO driver for PostgreSQL. |
| `pdo_sqlite` | PDO driver for SQLite. |
| `pgsql` | Native PostgreSQL client library (libpq-backed `pg_*` functions). |
| `phar` | PHP Archive support: bundle a whole application into one distributable file. |
| `posix` | POSIX system-call bindings (users, groups, process info) on Unix. |
| `protobuf` | Google Protocol Buffers runtime for compact, fast binary (de)serialization. |
| `readline` | Interactive line editing and history for CLI and REPL programs. |
| `redis` | Client for the Redis / Valkey in-memory data store (phpredis). |
| `session` | Server-side session state management. |
| `shmop` | Direct read/write access to shared-memory segments. |
| `simplexml` | Simple object-oriented access to XML documents. |
| `soap` | SOAP client and server for XML web services. |
| `sockets` | Low-level BSD sockets API for building custom network protocols. |
| `sodium` | Modern libsodium cryptography: authenticated encryption, signing, and hashing. |
| `sqlite3` | The self-contained, embedded SQLite database engine. |
| `sysvmsg` | System V message-queue inter-process communication. |
| `sysvsem` | System V semaphores for coordinating processes. |
| `sysvshm` | System V shared-memory inter-process communication. |
| `tokenizer` | Tokenizes PHP source code; used by linters and static analysis tools. |
| `xml` | Event-based (SAX/Expat) XML parsing. |
| `xmlreader` | Pull-based streaming reader for large XML documents. |
| `xmlwriter` | Streaming writer for generating XML. |
| `xsl` | XSLT 1.0 stylesheet transformations over the DOM. |
| `zip` | Reading and writing ZIP archives. |
| `zlib` | gzip / deflate stream compression. |

Dropped versus the stable builds:

- **`opentelemetry`** - requires PHP 8.0+, which breaks the 7.4 build outright.
- **`swoole`** - the pinned `swoole` build needs a newer PHP than 7.4 and would
  fragment across the three EOL minors, so it's dropped to keep one uniform
  legacy set.
- **`swoole-hook-mysql`** - depends on `swoole`.
- **`ffi`** - only the stable builds ship it, which is why the
  [Allow FFI in web requests](#ffi-and-php-vips) setting doesn't apply to legacy
  versions.
- **`pcov` and `yerd-dump`** - the external `.so` partners from
  [`forjedio/yerd-php-ext`](https://github.com/forjedio/yerd-php-ext) aren't
  built for EOL PHP, which is why [coverage](./code-coverage) and
  [Insights](./laravel-dumps) queries and dumps don't work on legacy versions.

</details>

### Custom extensions

When you need an extension Yerd's builds don't ship (a PECL module like `scrypt`,
or your own compiled `.so`), register it with `yerd php ext`. Yerd loads it into
**both** the web (FPM) runtime and the CLI for that version, so `extension_loaded()`
returns `true` on a `.test` route and `php -m` lists it - the two used to diverge.
Composer and the Laravel installer run with the same per-version CLI ini, so
Composer's platform check sees the extension too.

```sh
yerd php ext add 8.5 /opt/homebrew/lib/php/pecl/20250925/scrypt.so
yerd php ext list
yerd php ext remove 8.5 scrypt
```

In the desktop app, **Add extension** in a version's inspector does the same: choose the `.so`, optionally name it, and switch on **Load as a Zend extension** for Zend extensions.

<ThemedImage light="/images/php-add-extension-light.png" dark="/images/php-add-extension-dark.png" alt="The Add an extension to PHP 8.4 dialog, with a swoole.so path chosen, the name swoole and the Zend extension switch off" />

- **Extensions are tied to a PHP version.** A native `.so` is compiled against one
  PHP *minor*, so you register it under the version it was built for (`8.5` above);
  it loads only for that version.
- **Every add is load-probed.** Before saving, Yerd actually loads the `.so` into
  that version's PHP and rejects it if it can't load - a wrong-version build, a
  missing dependency, or a Zend extension registered without `--zend` fails with a
  clear message instead of silently breaking your pools.
- **Zend extensions** (opcache-style) use `--zend`:
  `yerd php ext add 8.5 /path/ioncube_loader.so --zend`.
- **Xdebug is built in.** Don't register your own `xdebug.so`: turn on the
  bundled one with `yerd xdebug on` (see [Debugging with Xdebug](./xdebug)).
  Yerd refuses to load Xdebug twice for the same version.
- **Naming.** The removal handle defaults to the `.so` filename (`scrypt` above);
  override it with `--name`.
- **Missing files** are handled gracefully: if a registered `.so` later disappears
  (e.g. Homebrew bumps its PECL directory on upgrade), Yerd skips it with a warning
  rather than failing to start the pool, and `yerd php ext list` marks it
  `(missing!)`.
- **Now bundled?** If you registered your own build of an extension Yerd now
  ships (such as `ldap` or `ffi`), remove it with `yerd php ext remove`. Loading
  it twice makes PHP warn `Module "ldap" is already loaded`.

Adding or removing an extension restarts that version's running FPM pool to apply
it. In the desktop app, the same registry lives in the **Extra extensions** card
of a version's inspector on the **PHP** page: pick the version in the list, then
**Add extension** and **Choose** to browse for a `.so`. An extension whose file has gone
missing is flagged, and its `⋯` menu can seed a matching ini directive. Registered
extensions are stored per version in the config file - see the
[Configuration Reference](../reference/configuration#php).

### How versions are stored

Each install lands under the per-user data directory:

```text
{data}/php/php-8.5/bin/php          # the CLI interpreter
{data}/php/php-8.5/sbin/php-fpm     # the FastCGI process manager
{data}/php/php-8.5/.yerd-version    # the exact patch installed, e.g. "8.5.6"
{data}/bin/php                      # the default-version CLI shim
{data}/bin/php8.5                   # a per-version CLI shim
```

The dir is named for the **major.minor** (`php-8.5`); `.yerd-version` records the exact patch (`8.5.6`). Update checks read that marker to decide whether a newer patch exists. The daemon discovers installed versions by walking this directory and finding each `sbin/php-fpm` at startup.

### The global default

Yerd has one **global default** version, used for the `php` shim at `{data}/bin/php` and as the fallback for any site that hasn't pinned its own. Set it with one argument:

```sh
yerd install php 8.5
yerd use 8.5
```

A fresh config defaults to **PHP 8.3**, but you'll usually set your own right after installing.

::: warning Legacy versions can't be the default
A [legacy version](#legacy-php-versions) (7.4 / 8.0 / 8.1) is ineligible as the
global default - `yerd use 7.4` is refused client-side, and the desktop app
disables **Make default** for legacy versions. It can still be pinned to an
individual site.
:::

::: tip Add the shim dir to your PATH
Put `{data}/bin` (Yerd prints the exact path) on your `PATH` so a bare `php` matches the version your sites run. The bare `php` shim resolves the current default at run time, so `yerd use` takes effect immediately with nothing to re-point.
:::

Alongside the default `php` shim, Yerd maintains a `php<version>` shim for each installed version (`php8.4`, `php8.3`, ...) so you can reach a specific version directly, plus `phpcover` / `php<version>cover` shims that run PHP with the pcov coverage driver enabled. See [Code Coverage](./code-coverage). Each shim runs the right PHP with that version's ini and any [custom extensions](#custom-extensions) you've registered.

### Per-site versions

Any site can pin its own version. Pass `yerd use` two arguments, a site name and a version:

```sh
yerd use my-app 8.3
```

Now `my-app.test` runs on 8.3 while every other site follows the global default.

| Site setting | Effective version |
|---|---|
| Pinned (`yerd use <site> 8.3`) | `8.3` |
| Not pinned | the global default |

Clearing a pin reverts the site to whatever the global default is at the time.

Check what each site resolves to with `yerd sites`, which lists every site with its kind, PHP version, HTTPS state, and document root. See [Sites](./sites) for parking and linking.

::: warning Pin a version you've installed
Pinning a site (or the default) to an uninstalled version means there's no FPM binary to start when a request arrives. Install it first (`yerd install php 8.3`), then pin. `yerd doctor` flags a pool that can't start.
:::

### Site-aware CLI: `yerd exec` and `yerd which`

A site's version governs how it is **served**, but the bare `php` and `composer` shims always use the **global default**. So inside a site on 8.3 while your default is 8.5, `php artisan` and `composer install` run on 8.5 - a different version than the site's own web requests.

`yerd exec` closes that gap. It runs a tool under the version of the site containing your current directory:

```sh
cd ~/Sites/my-app     # served on 8.3
yerd exec php -v      # PHP 8.3.x
yerd exec php artisan migrate
yerd exec composer install
```

Everything after the tool is passed straight through, so no `--` separator is needed - which also means yerd's own flags (`--site`, `--json`) must come **before** the tool:

```sh
yerd exec --site my-app php -v      # from anywhere
yerd exec composer show --json      # --json here belongs to Composer
```

`yerd which php` prints the absolute path of the binary `yerd exec` would use, resolved identically:

```sh
$ cd ~/Sites/my-app && yerd which php
/Users/you/Library/Application Support/io.yerd.Yerd/php/php-8.3/bin/php

$ yerd --json which php
{"path":"…/php-8.3/bin/php","version":"8.3","site":"my-app","source":"site"}
```

`source` is `site` when the version came from a site and `default` otherwise (with `site` then `null`), so scripts can tell the two apart.

How resolution falls out:

| Where you run it | Which PHP |
|---|---|
| Inside a registered site | that site's stored version |
| Outside every site | the global default |
| With `--site <name>` | that site's stored version, from anywhere |

::: warning A linked site's version doesn't follow the default
Every registered site resolves to a concrete version, so `source` is `site` even for one you never ran `yerd use <site> <version>` against - there is no "unpinned" state to report.

The two site kinds get that version differently, which matters when you change the global default:

- **Linked** sites **snapshot** the default at link time. Changing the default later does not move them.
- **Parked** sites follow the current default, unless you've pinned one explicitly.

```sh
yerd link my-app      # default is 8.4 → my-app stores 8.4
yerd use 8.5          # global default moves to 8.5
php -v                # 8.5 - the bare shim follows the default
yerd exec php -v      # 8.4 - my-app is still *served* on 8.4
```

`yerd exec` is right here: it matches how the site actually runs. But it is deliberately not the same as "inherits the default". To move a linked site too, pin it explicitly with `yerd use my-app 8.5`. `yerd sites` shows what each site currently resolves to.
:::

Two deliberate failure rules:

- **A stored-but-uninstalled version is an error**, not a silent fallback: running under an unrelated default PHP with no indication why is worse than stopping. Install it (`yerd install php 8.3`) and retry.
- **`--site` never falls back.** You named a site, so an unknown name - or a daemon that isn't running to resolve it - is an error rather than a quiet switch to the default. Without `--site`, an unreachable daemon just means "not inside a site", and the global default is used - with a warning on stderr, since inside a site that would otherwise silently run the wrong version.

`yerd exec composer` runs the same bundled phar the `composer` shim does, just under the site's PHP (and that version's CLI ini).

::: tip The shims are unchanged
`php`, `php<version>`, and `composer` behave exactly as before - `php` still means the global default everywhere. `yerd exec` is an addition, not a change in what your existing commands do.
:::

Because everything after the tool is forwarded, `-h`/`--help` reach the tool too: `yerd exec composer --help` prints Composer's help. Use `yerd help exec` for the command's own. See the [Exec and Which reference](../reference/cli/exec) for the full flag surface and exit codes.

### Listing versions

```sh
yerd list php
```

This shows every installed version, marks the default, and flags any with a newer patch available. Update flags come from the **daemon's cache** by default, so no network call is made and the command is instant.

| Command | What you get |
|---|---|
| `yerd list php` | Installed versions, default, cached update flags (no network) |
| `yerd list php --check` | Same, but polls the distribution now to refresh update flags |
| `yerd list php --available` | Versions installable from the distribution, tagging installed ones |

`--available` takes precedence over `--check`. Add `--json` (a global flag) for machine-readable output.

### Updates are notify-only

Yerd checks for newer **patches** of the minors you have and tells you about them, but never installs on its own. The daemon periodically polls the distribution, compares each installed minor's latest patch against its `.yerd-version` marker, and on a newer patch logs:

```text
a newer PHP patch is available (run `yerd update php`)
```

It records this in the cache `yerd list php` reads. The poll is failure-tolerant: a network or platform failure is logged quietly and your cached state is left untouched.

Update on your terms:

```sh
yerd update php 8.5     # update just 8.5 to its latest patch
yerd update php         # update every installed version
```

An update is the same atomic install flow: it moves `8.5.4` → `8.5.6` and never jumps to a different minor. To move minors, run `yerd install php 8.6` and `yerd use 8.6` explicitly.

::: tip Nothing updates behind your back
Updates are strictly notify-only. The only automatic network call is the lightweight update check, which downloads nothing but a directory listing. Yerd downloads or swaps a PHP version only when you run `yerd update php`.
:::

### Tuning PHP settings

Yerd keeps a small set of **global PHP ini defaults** that are applied to *every*
installed version's FPM pool. Set and clear them with `set` / `unset`:

```sh
yerd set php memory_limit 512M
yerd set php upload_max_filesize 64M
yerd unset php memory_limit          # reset to PHP's built-in default
```

Only an allowlisted set of directives is accepted (e.g. `memory_limit`,
`max_execution_time`, `upload_max_filesize`, `post_max_size`, `display_errors`,
`error_reporting`), and the value is validated client-side before it's sent, so a
typo is a clean error rather than a broken pool. The configured values are echoed
back by `yerd list php` under a `settings:` block. See the [PHP CLI
reference](../reference/cli/php#global-php-ini-settings) for the full list and the
[Configuration Reference](../reference/configuration#php) for how they're stored
and rendered into FPM config.

#### FFI and php-vips

The stable builds (8.2+) include the `ffi` extension, so FFI libraries such as
[php-vips](https://github.com/libvips/php-vips) work. PHP's default
`ffi.enable=preload` already allows FFI from the CLI (artisan, queue workers,
tests), but php-vips doesn't support preloading, so web requests fail until you
turn on **Allow FFI in web requests**:

```sh
yerd set php ffi.enable on               # every version whose build has FFI
yerd set php ffi.enable on --only 8.5    # just one version
yerd unset php ffi.enable                # back to PHP's preload default
```

It's off by default. When on, Yerd writes `php_admin_value[ffi.enable] = true`
into the FPM pools of 8.2+ versions that include FFI, and never into
[legacy](#legacy-php-versions) pools. Turning it on lets site code call native C
libraries, so leave it off unless you need it. The same switch is on the
**PHP** page of the desktop app, and agents can set it globally through the
MCP `set_php_setting` tool.

Native libraries aren't bundled. Install libvips yourself: `brew install vips`
on macOS, `libvips42` (or `libvips42t64`) on Debian/Ubuntu, `vips` on Fedora,
or `libvips` on Arch. The desktop app shows a hint when FFI is on but libvips
isn't found.

### Per-version configuration

Every setting can also be pinned for a **single** installed version with the
`--only` flag - the override wins over the global default for that version only,
and applies to both its FPM pool and its CLI:

```sh
yerd set php memory_limit 1G --only 8.3   # only PHP 8.3 gets 1G
yerd unset php memory_limit --only 8.3    # 8.3 inherits the global value again
```

Beyond the allowlist, `yerd php ini` sets **free-form ini directives** per
version - typically the settings of a custom extension. Loading and
configuring one is two commands:

```sh
yerd php ext add 8.3 /opt/php/pecl/mongodb.so   # load the extension
yerd php ini set 8.3 mongodb.debug stderr       # configure it
```

For Xdebug, use the built-in toggle instead: `yerd xdebug on 8.3` downloads and
loads it with sensible defaults, and `yerd php ini` is only needed to override
those (see [Debugging with Xdebug](./xdebug#changing-the-port-and-other-settings)).

Directive names and values are shape-checked so they can never corrupt the
generated config, but Yerd doesn't second-guess their meaning - a directive PHP
doesn't recognise is simply ignored by PHP. A per-version change restarts only
that version's pool, and per-version configuration survives uninstalling and
reinstalling the version.

#### Pool size

`yerd php pool` sets how many PHP workers a version may run at once - FPM's
`pm.max_children`, applied to that version's web pool only:

```sh
yerd php pool set 8.4 max_children 32   # raise the ceiling for PHP 8.4
yerd php pool unset 8.4 max_children    # back to the default of 16
```

The default is 16 and the range is 1 to 1024. Yerd runs pools on demand, so
workers start as requests arrive rather than being held open: a higher ceiling
costs nothing while the pool is idle. Raise it when requests start queueing
behind long-running work - queue workers, parallel test runs, or a lot of open
tabs hitting the same site. Note that `pm.*` names are pool settings rather than
ini directives, so `yerd php ini` refuses them and points here.

In the desktop app the same lives in a version's inspector on the PHP page: pick
a version from the list to get its **Settings** grid (empty fields inherit the
shared defaults, and **FPM workers** is the pool size), its **Extra extensions**
and its **Other ini directives**. A version that still has extensions
registered after being uninstalled stays in the list, so those registrations can
be removed. See the
[PHP CLI reference](../reference/cli/php#custom-ini-directives) for the rules
and the denylist of directives Yerd manages elsewhere.

### Command summary

| Command | What it does |
|---|---|
| `yerd install php <version>` | Download + install the latest patch of a minor. |
| `yerd use <version>` | Set the global default version (and the `php` shim). |
| `yerd use <site> <version>` | Pin one site to a version. |
| `yerd exec [--site <name>] <php\|composer> [args…]` | Run a tool under the site's own version instead of the global default. |
| `yerd which [--site <name>] php` | Print the PHP binary `yerd exec` would use. |
| `yerd list php [--check]` | List installed versions; `--check` refreshes update flags. |
| `yerd list php --available` | List versions installable from the distribution. |
| `yerd update php [<version>]` | Update one (or all) versions to the latest patch. |
| `yerd uninstall php <version>` | Remove a version's files (blocked if a site uses it). |
| `yerd restart php [<version>]` | Restart one (or all) running FPM pools. |
| `yerd set php <setting> <value> [--only <version>]` | Set a global PHP ini default, or a per-version override with `--only`. |
| `yerd unset php <setting> [--only <version>]` | Reset a global setting to PHP's built-in value. With `--only`, remove one version's override so the global value applies again. |
| `yerd php ini set <version> <name> <value>` | Set a free-form ini directive (e.g. `apc.shm_size`) for one version. |
| `yerd php ini unset <version> <name>` | Remove a free-form ini directive. |
| `yerd php ini list` | Show per-version overrides, directives, and pool sizes. |
| `yerd php pool set <version> max_children <n>` | Set how many PHP workers that version may run at once (1-1024, default 16). |
| `yerd php pool unset <version> max_children` | Reset the worker ceiling to the default. |
| `yerd php pool list` | Show per-version overrides, directives, and pool sizes. |
| `yerd php ext add <version> <path> [--zend] [--name <name>]` | Register a custom extension (load-probed) for a version. |
| `yerd php ext remove <version> <name>` | Remove a registered extension. |
| `yerd php ext list` | List registered custom extensions, grouped by version. |
| `yerd xdebug on [<version>] [--mode …] [--trigger\|--always]` | Turn on the [bundled Xdebug](./xdebug) for a version (default PHP when omitted). |
| `yerd xdebug off [<version>]` | Turn it off again. |
| `yerd xdebug status` | Show Xdebug state for every installed version. |

Add `--json` to any command for machine-readable output.

## Related

- [Sites](./sites) - parking, linking, and how a request reaches an FPM pool.
- [HTTPS & Certificates](./https) - trusted HTTPS per site.
- [Diagnostics](./diagnostics) - `yerd status` and `yerd doctor` for when a pool won't start.
- [CLI Reference](../reference/cli/) - every command and flag.
- [Configuration Reference](../reference/configuration) - where the default and per-site pins live on disk.
- [yerd-php crate](/developer/crates/yerd-php) - the supervisor, version resolution, and download internals.
