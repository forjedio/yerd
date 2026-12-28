# Tooling

Yerd can install the **developer tools** a typical PHP/Laravel/WordPress project
reaches for - [Composer](https://getcomposer.org), [Bun](https://bun.sh), [pnpm](https://pnpm.io), the **Laravel installer**,
**WP-CLI**, **cloudflared** (the Cloudflare Tunnel connector used for
[sharing](./sharing)), the **ngrok** and **zrok** tunnel agents, **Go**, and the
**Adminer** database manager - the same way it installs [PHP versions](./php-versions):
self-contained binaries fetched on demand (the Laravel installer and WP-CLI are
built via Composer) and dropped onto your `PATH`. No system package manager, no
global install, nothing to uninstall by hand. Already have one installed
elsewhere? Yerd [detects it](#external-tools) and, for most tools, uses it
instead.

Node.js has its own page with side-by-side versions, a global default and
per-site preferences: see [Node.js](./node).

| Tool | `id` | Provides | Source |
|---|---|---|---|
| Composer | `composer` | `composer` | getcomposer.org (phar) |
| Bun | `bun` | `bun`, `bunx` | github.com/oven-sh/bun |
| pnpm | `pnpm` | `pnpm`, `pnpx` | github.com/pnpm/pnpm |
| Laravel installer | `laravel` | `laravel` | Composer (`laravel/installer`) |
| WP-CLI | `wp-cli` | `wp` | Composer (`wp-cli/wp-cli-bundle`) |
| cloudflared | `cloudflared` | `cloudflared` | github.com/cloudflare/cloudflared |
| ngrok | `ngrok` | `ngrok` | ngrok.com (official download archive) |
| zrok | `zrok` | `zrok2` | github.com/openziti/zrok |
| rustup | `rustup` | `rustup`, `cargo`, `rustc` | static.rust-lang.org (official `rustup-init`, installs to `~/.cargo`) |
| Go | `go` | `go`, `gofmt` | go.dev (official release tarball) |
| Laravel CLI | `laravel-cli` | none (not on your `PATH`) | github.com/laravel/cli-releases |
| Adminer | `adminer` | none: a web page on `adminer.test` (see [Adminer](#adminer)) | github.com/vrana/adminer |

rustup provides the `cargo` that [Laravel Rust](./laravel-rust) sites build with.
Go is what [Laravel Go](./laravel-go) sites need, at version 1.27 or newer. Yerd's Go comes first on the `PATH` of the `laravel-go` process, ahead of any other Go you have.

::: tip Why bundle these?
A fresh machine that has Yerd shouldn't also need Homebrew, `nvm`, or a global
Composer just to run a Laravel app with a Vite front-end. Yerd keeps these tools
in its own data directory, isolated from anything else on your system, and
removes them cleanly on uninstall.
:::

## In the desktop app

Open the **Tooling** page from the sidebar. A toolbar sits above the tools, which are grouped into sections:

<ThemedImage light="/images/tooling-light.webp" dark="/images/tooling-dark.webp" alt="The Tooling page on the Installed tab: Composer (with an update to 2.9.1), the Laravel installer and WP-CLI under PHP, cloudflared, ngrok and zrok under Sharing Tunnels, and Adminer (on adminer.test) under General Tooling, with a 1 on the Tooling item in the sidebar" />

- The tabs **Installed**, **Updates**, **Available** and **All** each show how
  many tools they hold, with the **Updates** count in amber. The page always
  opens on **Installed**. **Filter tools** narrows the tiles by name.
- Tools sit in five sections, in this order: **PHP** (Composer, the Laravel
  installer, the Laravel CLI, WP-CLI), **JavaScript** (pnpm, Bun),
  **Languages** (Rust, Go), **Sharing Tunnels** (cloudflared, ngrok, zrok) and
  **General Tooling** (Adminer). A section with nothing to show on the current
  tab is hidden.
- An installed tile shows the tool's version and the commands it provides.
  When Yerd knows a newer version exists, the tile gets an amber border, the
  new version appears beside the current one in amber, and its **Update**
  button installs it. Otherwise **Update** waits in the tile's **…** menu,
  disabled, with the reason underneath (for example *Up to date*). The **…**
  menu also holds **Uninstall**, which removes the tool after a confirmation;
  `cloudflared` can't be uninstalled while a tunnel is running.
  `yerd install tool <id>` always fetches the latest release.
- **Rust** is rustup, which lives in `~/.cargo`. Its tile shows your default
  `rustc` version. When the update check finds a newer stable Rust than your
  default `rustc`, the tile turns amber and its **Update** button runs
  `rustup update stable --no-self-update`; otherwise **Update** waits disabled
  in the **…** menu like any other tool. The menu has no **Uninstall**: Yerd
  never updates rustup itself and never uninstalls it.
- **Adminer**'s tile shows its domain as a link that opens it in your browser,
  with **Change** to move it (see [Adminer](#adminer)).
- **Install tooling** switches to the **Available** tab, where each tool you
  haven't installed has an **Install** button that fetches the latest release.
- A tool you've installed yourself shows an **External** label, where it was
  found on your `PATH` (with a button to reveal it), and **Install Yerd's
  copy** - see [External tools](#external-tools) below.
- The Laravel installer and WP-CLI are built with Composer, so until Yerd's own
  Composer is installed their tile reads *Needs Composer - install it first*
  (which installs Composer) and **Install** stays disabled.
- While a tool installs its tile shows progress and **Show log**; if the install
  fails the tile shows the error with **Show log** and **Try again**. Closing
  the log doesn't stop the install.

  <ThemedImage light="/images/tooling-install-log-light.webp" dark="/images/tooling-install-log-dark.webp" alt="The Updating Composer log dialog streaming the download, checksum and install steps, with Keeps going if you close this" />

- Yerd checks your installed tools for new versions every 12 hours. **Check
  for updates** checks now, and **Update all** (shown when something has an
  update) updates each of those tools in turn. With nothing to update, the
  **Updates** tab says so, shows when tools were last checked and offers the
  same button.
- The **Tooling** item in the sidebar shows how many installed tools have an
  update waiting, and nothing when they are all up to date.

- Each tool except the Laravel CLI is placed on your `PATH` alongside PHP and
  managed entirely by Yerd, so it won't collide with a system install. The
  Laravel CLI has no `PATH` shim: `laravel` in your terminal is the Laravel
  installer, not this CLI (see [Laravel CLI](#laravel-cli)).

## From the command line

```sh
yerd tools                      # list the tools and their install status
yerd install tool bun
yerd install tool composer
yerd install tool laravel       # build the Laravel installer (needs Composer)
yerd install tool wp-cli        # build WP-CLI (needs Composer)
yerd install tool go            # go + gofmt
yerd install tool laravel-cli   # the official Laravel CLI, for New site
yerd install tool adminer       # the Adminer database manager, on adminer.test
yerd uninstall tool bun         # remove a tool and its PATH commands
```

`yerd install tool <id>` is idempotent - run it again to update to the current
latest. See the [Tooling CLI reference](../reference/cli/tooling) for the exact
command surface.

::: tip Updating WP-CLI
Because Yerd's `wp-cli` is a Composer install rather than a phar, WP-CLI's own
`wp cli update` (its phar self-update subcommand) isn't applicable and will
error - use `yerd install tool wp-cli` (or **Update** on the Tooling page)
instead, the same way you wouldn't run `composer self-update` on Yerd's managed
Composer.
:::

::: tip Updating Rust
Click **Update** on the rustup row, or run `yerd install tool rustup`, to bring
the stable Rust toolchain up to date. If your default toolchain is pinned or a
nightly, switch it with `rustup default stable` first; **Update** appears once
your default tracks stable and a newer stable exists.
:::

::: tip Updating ngrok
Update ngrok with **Update** on the Tooling page or `yerd install tool ngrok`,
not `ngrok update`: ngrok's self-update rewrites Yerd's managed binary behind
its back, so Tooling would keep showing the old version.
:::

::: tip Go
Yerd installs one Go, the latest stable release, and sets no `GOPATH`,
`GOMODCACHE`, `GOTOOLCHAIN` or `GOPROXY`. Modules and downloaded toolchains go
to `~/go` as usual, and a project whose `go.mod` asks for a newer Go makes `go`
fetch that toolchain itself. Update Yerd's Go with **Update** on the Tooling
page or `yerd install tool go`, not by replacing its files. Yerd's `go` and
`gofmt` ignore a `GOROOT` set in your shell, so an old `export GOROOT=...` from
another Go install can't point them at the wrong standard library.
:::

## Laravel CLI

The **Laravel CLI** (`laravel-cli`) is the official Laravel command line tool
that [New site](./sites#create-a-new-site) runs to create
[Laravel Rust](./laravel-rust) and [Laravel Go](./laravel-go) apps. Yerd
downloads it on first use, or when you install it here, and checks it against
the GitHub release `digest` and the release's `sha256.sum` before it is
installed. It is not put on your `PATH`, so `laravel` stays the
[Laravel installer](#from-the-command-line) (or your own Composer-installed
`laravel`); its Tooling row shows no commands and reads *Not on your PATH*.
Laravel Go needs 0.5.0 or newer: **Update** on its row, **Update Laravel CLI**
in New site, or `yerd install tool laravel-cli` fetches the latest release.
Uninstalling it removes it from Yerd's data folder; the next create downloads
it again.

## Adminer

[Adminer](https://www.adminer.org) is a web-based database manager. Install it
with **Install** on its Tooling card or `yerd install tool adminer`: Yerd
downloads the single-file release from GitHub and checks it against the
release's `sha256` digest. Yerd then serves it itself on **`adminer.test`**, on
your [default PHP version](./php-versions) (which must be installed), with no
site, folder or `PATH` command to manage.

- **Open a database.** In [Services](./services#in-the-desktop-app), a
  database's row menu has **Open in Adminer**, or run
  `yerd adminer open mysql app` (or `postgres`, `mariadb`; leave the database
  out for the server overview). Yerd opens your browser already signed in, as
  the service's passwordless superuser. The link is single-use and valid for
  30 seconds.
- **Only from this machine.** `adminer.test` answers loopback requests only: a
  device using [LAN access](../reference/cli/lan) or a [shared](./sharing) URL
  gets a `403`. Visiting `adminer.test` directly shows Adminer's normal login
  form, and Adminer refuses empty passwords there as usual, so use **Open in
  Adminer** for the passwordless Yerd services.
- **Your sites and proxies win.** If a site or proxy uses `adminer.test` (or a
  wildcard that covers it), that is what opens, and Adminer's Tooling row warns
  you. Move Adminer with **Change** on its row or
  `yerd adminer domain db.test`; `yerd adminer domain` shows the current
  domain. Setting `adminer.test` again restores the default.
- **Updates.** Yerd checks for new Adminer releases like any other tool; update
  with **Update** or `yerd install tool adminer`. Uninstalling removes Adminer
  and stops serving its domain.

## External tools

You don't have to let Yerd manage most of these tools. If you already have
`composer`, `node`, `bun`, `pnpm`, the `laravel` installer, `ngrok`, `zrok2`, or
`go` available on your `PATH` -
via Homebrew, `nvm`/`fnm`, a global `composer require`, etc. - Yerd **detects**
it and treats it as already available:

- On the **Tooling** page the tool shows an **External** chip and the location
  your terminal runs it from - it's yours to manage, not Yerd's. You can still
  press **Install Yerd's copy**, which goes ahead of yours on your `PATH` and
  which you'll need if you want Yerd to build the Laravel installer or WP-CLI.
- The [Laravel site wizard](./sites#create-a-new-laravel-site) and site scaffolding
  accept external Composer / Node / Bun / pnpm / Laravel as satisfying their
  prerequisites, so you won't be asked to install a second copy. Externally
  installed Composer and the Laravel installer still run under the **Yerd PHP
  version you select**, so versions stay consistent.

A couple of things to know:

- **WP-CLI is the exception: an external `wp` doesn't count.** Yerd runs WP-CLI
  by executing its own build directly rather than by calling `wp` on your `PATH`,
  so it always needs its own copy and never reports one you installed yourself as
  *External*. Your `wp` keeps working exactly as before; the
  [WordPress site wizard](./sites#create-a-new-wordpress-site) will simply offer
  to install Yerd's WP-CLI as a prerequisite.
- **Managed tools win.** If a tool is both Yerd-installed and on your `PATH`, the
  Yerd-managed one takes precedence (its `{data}/bin` shim is earlier on `PATH`).
  That includes `composer`, so installing Yerd's copy changes which `composer`
  your other projects get.
- **Building the *managed* Laravel installer or WP-CLI needs Yerd's own
  Composer.** An external Composer is fine for *scaffolding*, but it can't build
  Yerd's managed `laravel`/`wp-cli` tools - so their **Install** stays disabled
  until you install Yerd's Composer. For the Laravel installer you can skip that
  entirely and keep using your external copy; WP-CLI has no such fallback, per
  the exception above.
- **An external Go counts only at 1.27 or newer.** Yerd runs your `go version`
  to read it. An older Go isn't shown as *External*: its card says "Go 1.26.1
  installed at …, needs 1.27 or newer" and offers **Install Go**, or run
  `yerd install tool go`. Yerd's Go goes ahead of yours on your `PATH`, so your
  terminal's `go` becomes the new one; yours is left in place to update or
  remove yourself. This also applies when your `go env -w GOTOOLCHAIN` would
  select a newer toolchain: Yerd judges the `go` binary itself. `yerd tools`
  shows it as `not installed (found 1.26.1, needs 1.27+)`.
- **zrok is detected as `zrok2`.** zrok v2's official binary is `zrok2`, and
  that's the name Yerd looks for. Homebrew's `zrok` formula installs it as
  `zrok`, which isn't detected as External; install Yerd's copy to get `zrok2`.

::: tip How detection works
Because the daemon runs with a minimal environment, Yerd reads your login shell's
`PATH` to find tools your terminal can see (Homebrew, `fnm`, a global Composer
bin, …). It only looks **outside** its own `{data}/bin`, so a Yerd shim is never
mistaken for an external install.
:::

## How it works

The model mirrors [PHP versions](./php-versions) and [services](./services):

- **Self-contained binaries.** Each tool is a relocatable build - Bun, cloudflared, ngrok and zrok are single binaries, pnpm is a native
  binary with its bundled `dist/`, Go is the official toolchain tree, Composer is a phar run
  by Yerd's managed PHP. Nothing is compiled and nothing touches system paths.
- **Verified downloads.** Every artifact is checked against the publisher's
  `SHASUMS256.txt` (Bun), the GitHub release `digest` (pnpm, cloudflared, zrok),
  the SHA256 listed on ngrok's official download archive (ngrok), the sha256
  in go.dev's download feed (Go), or
  `composer.phar.sha256sum` (Composer) before it
  is installed. A missing checksum refuses the install.
- **Installed under Yerd's data dir.** Tools live in `{data}/tools/<id>/`
  (e.g. `~/Library/Application Support/io.yerd.Yerd/tools` on macOS), a sibling of
  your PHP installs - so a PHP update never disturbs them.
- **Exposed on `PATH`.** Their commands are symlinked into `{data}/bin`, the same
  directory that holds the `php`/`php<ver>` shims. Put that directory on your
  `PATH` once (see below) and `composer`, `node`, `npm`, `bun`, … just work.
- **Proxy-aware.** Each command runs through Yerd, which fills in the
  [outbound proxy](./corporate-networks) when your shell doesn't name a proxy
  of its own; that includes `ngrok`, `zrok2` and `go`. `cloudflared` is the exception: Yerd downloads it through the
  proxy, but its command links straight to the binary and tunnels run without
  proxy settings.
- **Rootless.** Everything runs as your user, no elevation.

## Put Yerd's bin directory on your PATH

The tool commands live in Yerd's `{data}/bin` directory. Installing your first
tool from the CLI **adds it to your shell automatically** - so usually there's
nothing to do. If you installed via the desktop app, or want to manage the entry
yourself, run it once:

```sh
yerd path install     # adds {data}/bin to your shell startup file
```

Open a new terminal afterwards (or `source` your shell file). Then:

```sh
which composer        # → …/io.yerd.Yerd/bin/composer
node --version
npm --version
bun --version
```

`yerd path install` writes a small, guarded block to your shell's startup file
(`.zshrc`, `config.fish`, or for Bash `.bashrc` plus the login file Bash
actually reads: `.bash_profile`, else `.bash_login`, else `.profile`, creating
`.bash_profile` only when none exists). `yerd path uninstall`
removes it; `yerd path print` shows the snippet without touching any file.

::: info Coexisting with Herd, Homebrew, or nvm
Yerd's `bin` directory is **prepended** to `PATH`, so its `node`/`composer` take
precedence over other copies on your machine. If you'd rather your existing
tools win, put their directories earlier in your shell file. Nothing Yerd
installs ever shadows a tool you didn't ask it to manage.
:::

## Composer needs PHP

Composer is a phar, so it runs under Yerd's managed PHP - `composer` resolves to
your [default PHP version](./php-versions). Install at least one PHP version
first (`yerd install php 8.4`); otherwise `composer` reports that no PHP is
available. Node, Bun, and pnpm are standalone and have no such dependency.

The `composer` shim always uses the **global default**, including inside a site
pinned to another version. To run Composer under a site's pinned version instead,
use `yerd exec composer …` - it runs the same phar under that site's PHP. See
[Site-aware CLI](./php-versions#site-aware-cli-yerd-exec-and-yerd-which). The
shim itself is unchanged.

::: tip ext-intl and friends
Yerd's PHP builds ship the **bulk** extension set, including
`intl`, `sodium`, `mysqli`, and more - so Composer packages that require them
install without extra steps. See [PHP Versions](./php-versions) for the bundled
extension list.
:::

## Where things live

| Path | Contents |
|---|---|
| `{data}/tools/composer/composer.phar` | The Composer phar. |
| `{data}/tools/bun/bun-<os>-<arch>/bun` | The Bun binary. |
| `{data}/tools/pnpm/pnpm-<os>-<arch>/pnpm` | The pnpm binary (`pnpx` beside it). |
| `{data}/tools/laravel/bin/laravel` | The Laravel installer (built via Composer). |
| `{data}/tools/wp-cli/vendor/wp-cli/wp-cli/php/boot-fs.php` | WP-CLI (built via Composer). |
| `{data}/tools/cloudflared/cloudflared` | The cloudflared binary. |
| `{data}/tools/ngrok/ngrok` | The ngrok binary. |
| `{data}/tools/zrok/zrok2` | The zrok binary. |
| `{data}/tools/go/go/bin/{go,gofmt}` | The Go toolchain. |
| `{data}/tools/laravel-cli/laravel` | The Laravel CLI (no `PATH` shim). |
| `{data}/tools/adminer/adminer.php` | The Adminer release. |
| `{data}/web-tools/adminer/` | The small entry script and plugin Yerd serves Adminer through, rewritten at every start. |
| `{data}/bin/{composer,bun,bunx,pnpm,pnpx,laravel,wp,cloudflared,ngrok,zrok2,go,gofmt}` | The `PATH` shims (Node's are on the [Node.js](./node#where-things-live) page). `cloudflared` links straight to the managed binary. |
| `{data}/bin/{mysql,mysqldump,mariadb,mariadb-dump,psql,pg_dump,pg_dumpall,pg_restore,createdb,valkey-cli}` | Service client commands, present while the engine is installed. See [Services & Databases](./services#client-commands-on-your-path). |

`{data}` is Yerd's per-user data directory (`yerd status` and
`yerd path print` both show the exact path for your platform).

## See also

- [Tooling CLI reference](../reference/cli/tooling) - every command and flag.
- [Node.js](./node) - Node versions, defaults and per-site preferences.
- [PHP Versions](./php-versions) - the version model these tools follow.
- [Services & Databases](./services) - the same install-on-demand approach for
  databases and caches.
