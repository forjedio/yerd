# Laravel Rust

Laravel Rust apps are not PHP: each one
runs its own HTTP server. Yerd still gives them a `.test` domain, HTTPS, extra
domains, response headers, sharing and LAN access. It forwards the site's
requests to the app on a local port instead of to PHP-FPM, and can start the app
for you when you open the site.

## Create a new Laravel Rust site

Yerd can create a new Laravel Rust app for you with the official Laravel CLI
(`laravel new <name> --rust`), register it, and serve it straight away.

- **Desktop app:** **New site** on the **Sites** page, then the **Laravel Rust**
  tile. There is no PHP picker, since the app runs its own server. **Options**
  asks only for the database.
- **CLI:** `yerd laravel-rust new <name>` creates the app in the current
  directory; `--path <dir>` picks another folder, `--database` picks the
  database and `--secure` serves it over HTTPS. See
  [`yerd laravel-rust new`](../reference/cli/laravel-rust#create-a-site).

```sh
yerd laravel-rust new storefront --path ~/Sites --database postgres
```

The **database** is **SQLite** by default: a file inside the project, nothing to
run. **PostgreSQL** and **MySQL** use Yerd's own service, installing and
starting it when needed, and create a database named after the site (hyphens
become underscores). Yerd switches the app's `laravel-rust` Cargo feature and
the `DB_CONNECTION` and `DATABASE_URL` lines in `.env` to match, then runs
`laravel migrate` so the first page works.

Creating an app needs **Rust 1.99 or newer**. Yerd checks first and stops with a
message when Rust is missing or older: install rustup from
[Tooling](./tooling), or run `rustup update stable`. Yerd installs Node when it
is missing and downloads the Laravel CLI into its own data folder on first use;
it is not added to your `PATH` and leaves a Composer-installed `laravel` alone.

The first create downloads the starter app, runs `npm install` and compiles it,
silently, so it can take a few minutes. When it's done the site is detected as
Laravel Rust, gets its port and the `laravel-rust` process, and `APP_URL` and
`APP_KEY` are set. If a step before registering fails or is cancelled, Yerd
removes the new folder and drops a database it created.

Building needs a C toolchain: on macOS the Xcode Command Line Tools
(`xcode-select --install`), on Linux a C linker (`cc`, for example from
`build-essential`) plus `curl` and `tar`. The Laravel CLI keeps a small update
check cache in `~/.laravel/latest-version`.

## Detection

A parked or linked folder is a Laravel Rust site when its `Cargo.toml` lists
`laravel-rust` under `[dependencies]`. Yerd labels the site **Laravel Rust** in
the desktop app and `laravel-rust` in the PHP column of `yerd sites`, and never
serves it with PHP. A new folder in a parked directory is picked up as soon as it
appears; a linked site, or a parked site Yerd already knows, is re-detected on the
next site change, rescan or daemon restart.

A renamed dependency (`framework = { package = "laravel-rust", ... }`) counts
too. A dependency declared only through `[workspace.dependencies]` is not
detected.

In the desktop app, select the site on the **Sites** page. The inspector shows the
framework as **Laravel Rust** and hides the PHP-only settings. Its **Laravel Rust**
card shows the address Yerd forwards to, the **Run with Yerd** switch, and a
warning when the app doesn't trust Yerd's proxy yet (see
[Trusting Yerd's proxy headers](#trusting-yerd-s-proxy-headers)).

<ThemedImage light="/images/laravel-rust-site-light.png" dark="/images/laravel-rust-site-dark.png" alt="The Sites page with storefront.test selected: the list labels it Laravel Rust with no PHP version, and the inspector shows Framework 'Laravel Rust, served by its own server', then a Laravel Rust card with the address 127.0.0.1:8100, the Run with Yerd switch turned on, and a 'Proxy not trusted' warning with the trust_proxies line to copy" />

## The port

Each Laravel Rust site gets its own loopback port from the range `8100`-`8999`.
Yerd picks a port that is free and that no other Yerd setting (services, mail,
web, DNS or LAN setup ports, or a local proxy target) uses, saves it in its config, and keeps it: the
site gets the same port after a restart. Every request to the site's domains,
over HTTP or HTTPS, is forwarded to `127.0.0.1:<port>` (or `[::1]:<port>` when
the app listens only on IPv6) with its `Host` header
intact, `X-Forwarded-For`, `X-Forwarded-Host` and `X-Forwarded-Proto` added, and
WebSocket upgrades passed through.

See the port with:

```sh
yerd laravel-rust status my-app
```

## Running the app

### Yerd runs it for you

There is nothing to set up. When Yerd first detects a Laravel Rust site it adds a
[site process](./site-processes) named `laravel-rust` that runs

```sh
[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev
```

in the site folder on the first request, so a fresh clone gets its `npm install`
once and an installed one starts straight away. Yerd shows the loading page while
the app builds and starts, keeps it running while you use the site, and stops it
after 30 idle minutes (or the global idle timeout when that is longer), since a
cold restart can mean a slow `cargo build`. A per-site idle timeout set on the
site's **Processes** card wins over both.

To run the app yourself instead, turn it off:

```sh
yerd laravel-rust off my-app
```

or switch off **Run with Yerd** in the site's **Laravel Rust** card in the desktop
app. Yerd remembers the choice: the process is not added back on a rescan or
restart. Removing the site (unlinking it, or unparking its folder) forgets it, so
adding the site again turns the server back on. `yerd laravel-rust on my-app`
turns it back on.

### Run it yourself

While Yerd is not running it, `yerd laravel-rust status` and the desktop app show
the command to run in the site folder, with the site's port filled in:

```sh
SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev
```

## The first build and rebuilds

A cold `cargo build` can take several minutes, so the managed `laravel-rust`
process gets up to 20 minutes to start listening on its port, instead of the
usual minute. Open **Show output** on the loading page to watch the build as it
happens. While the app is compiling, or restarting after you save a file,
nothing listens on the port. Yerd shows the self-refreshing loading page to a
browser in that gap, and a `503` with `Retry-After` to anything else, instead of
an error, and carries on to your page once the app is back.

<ThemedImage light="/images/laravel-rust-loading-light.png" dark="/images/laravel-rust-loading-dark.png" alt="The loading page for storefront.test: 'Starting processes 1:05', with Show output expanded to a panel of the current run's output: the server's cargo build compiling crates, labelled [server], and the Vite dev server's ready lines, labelled [vite]" />

The output panel follows the newest line as it arrives, unless you scroll up to
read something. It shows only on requests from this machine: a phone on your LAN
or a visitor to a shared link sees the loading page without it.

The loading page also appears when you run the app yourself and it is not
running. If it never goes away, check the build output:

```sh
yerd processes logs my-app laravel-rust
```

or **Logs** on the `laravel-rust` row of the site's **Processes** card.

## cargo and node

The process runs through your login shell like every site process. Yerd's
managed `node` and `npm` come first on `PATH`, and `~/.cargo/bin` (where rustup
installs `cargo`) is added at the end when it exists, so a `cargo` already on
your login `PATH` wins. You can install rustup from the desktop app's
[Tooling](./tooling) page.

## Trusting Yerd's proxy headers

The app only believes the `X-Forwarded-*` headers when it is told to trust the
proxy. Without that it builds `http://` links on an HTTPS site. When
`src/app.rs` has no `trust_proxies` call, `yerd laravel-rust status` and the
desktop app show a warning with the line to add to your middleware setup:

```rust
middleware.trust_proxies(["127.0.0.1", "::1"]);
```

Yerd never edits your source.

## APP_URL

When the site's `.env` has an active `APP_URL=` line, Yerd keeps it in step with
the site's address: Yerd first detecting the site, turning HTTPS on or off,
changing the primary domain, or turning **Run with Yerd** on rewrites it to
`https://my-app.test` (or the current scheme and domain). A commented-out or missing `APP_URL` is left alone.

## Good to know

- Renaming the `laravel-rust` process with `yerd processes edit` turns it into an
  ordinary process: it loses the 20-minute start allowance and the switch reads
  as off. `yerd laravel-rust on` then refuses while that process waits on the
  site's port; remove it or rename it back to `laravel-rust`.
- A process you named `laravel-rust` yourself is replaced by `on` and removed by
  `off`. Only the exact command Yerd writes gets the 20-minute start allowance.
- Route rules (`yerd route add`) are refused on a Laravel Rust site: its own server
  does all routing.
- The `laravel-rust` process is never written to a [project file](./project-file)
  export, because its command contains this machine's port.
- PHP settings, Xdebug and Insights do not apply to Laravel Rust sites.

## See also

- [`yerd laravel-rust`](../reference/cli/laravel-rust) - the command reference.
- [Create a new site](./sites#create-a-new-site) - the New site dialog.
- [Site Processes](./site-processes) - how on-demand processes start, wait and stop.
- [Configuration Reference](../reference/configuration#laravel-rust) - the `[laravel_rust]` table.
