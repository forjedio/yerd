<!-- i18n:seed -->
# Laravel Go

Laravel Go apps (Laravel for Go) are not PHP: each one runs its own HTTP
server. Like [Laravel Rust](./laravel-rust) apps, Yerd still gives them a
`.test` domain, HTTPS, extra domains, response headers, sharing and LAN access.
It forwards the site's requests to the app on a local port instead of to
PHP-FPM, and starts the app for you when you open the site.

## Create a new Laravel Go site

Yerd can create a new Laravel Go app for you with the official Laravel CLI
(`laravel new <name> --go`), set up its database, register it and serve it
straight away. There is nothing to run afterwards: the first visit builds and
starts the app (see [Running the app](#running-the-app)).

### What you need

- **Go 1.27 or newer.** Yerd checks the Go the create will use (Yerd's own Go
  first, then the first `go` on your login shell's `PATH`, see
  [Go 1.27](#go-1-27)) before it creates anything, and stops with a message
  when Go is missing, too old, or its version can't be read. Click
  **Install Go** (or **Update Go** for an older Yerd Go) in New site, use the
  Go row in [Tooling](./tooling), or run `yerd install tool go`.
- **Node.** Yerd installs it when it's missing.
- **The Laravel CLI, 0.5.0 or newer.** Yerd downloads the latest release on
  first use. When an older one is installed, New site shows
  **Update Laravel CLI**; `yerd install tool laravel-cli` does the same. It is
  not added to your `PATH`, and a Composer-installed `laravel` is left alone
  (see [Tooling](./tooling#laravel-cli)).

### In the desktop app

1. On the **Sites** page, click **New site** and pick the **Laravel** tile.
   Type the **Project name**: it must start with a letter and use only letters,
   digits and `-`. Then choose **Go** under **Language**. There is no PHP
   picker, since the app runs its own server. Choose the **Location** and whether to
   serve it over **HTTPS**, then **Next: Options**.

   <ThemedImage light="/images/create-laravel-go-1-light.png" dark="/images/create-laravel-go-1-dark.png" alt="The New site dialog's Project step with the Laravel tile selected and Go chosen under Language, the project name orders, the ~/Sites location and HTTPS on, and no PHP version picker" />

   If Go is missing or too old, or the installed Laravel CLI is older than
   0.5.0, a **Missing tools** step lists what needs attention with an
   **Install Go**, **Update Go** or **Update Laravel CLI** button
   (**Install missing tools** runs them all).

2. **Options** asks only for the **Database**. The **What Yerd will do** strip
   shows the commands the job runs. Click **Create site**.

   <ThemedImage light="/images/create-laravel-go-2-light.png" dark="/images/create-laravel-go-2-dark.png" alt="The New Laravel Go site Options step: the Database choice with SQLite selected (PostgreSQL and MySQL beside it), and the What Yerd will do strip listing laravel new orders --go, go mod tidy and laravel migrate" />

3. The progress view ticks off each phase with the latest output under the
   running one. **Scaffolding** downloads the starter app, runs `npm install`
   and compiles it. You can close the dialog: creating carries on in the
   background.

   <ThemedImage light="/images/create-laravel-go-3-light.png" dark="/images/create-laravel-go-3-dark.png" alt="The New site dialog creating orders.test after 25 seconds: Preflight done, Scaffolding running with the npm and Go module download output in the log below, then Configuring, Migrating, Registering with Yerd and Ready still to come" />

4. When it's done the dialog shows the site's address with **Open in editor**,
   **Finder** and **Open site**.

   <ThemedImage light="/images/create-laravel-go-4-light.png" dark="/images/create-laravel-go-4-dark.png" alt="The finished New Laravel Go site dialog: orders.test is ready at https://orders.test, Laravel Go with SQLite, took 48s, with Open in editor, Finder and Open site" />

### From the CLI

```sh
yerd laravel-go new shop
yerd laravel-go new storefront --path ~/Sites --database postgres --secure
```

The app is created in the current directory unless `--path` names another
folder; `--database` picks the database and `--secure` serves it over HTTPS. The
command follows the job's output until it finishes. See
[`yerd laravel-go new`](../reference/cli/laravel-go#create-a-site).

### The database

The **database** is **SQLite** by default: a file in the project's `storage/`
folder, nothing to run. **PostgreSQL** and **MySQL** use Yerd's own service,
installing and starting it when needed, and create a database named after the
site (hyphens become underscores). Yerd sets `DATABASE_URL` in `.env` to match;
the app picks its database driver from that URL, so there is no
`DB_CONNECTION`. The starter app is set up for PostgreSQL, so for SQLite and
MySQL Yerd also switches the driver in `bootstrap/app.go` (the import and the
`Drivers` entry, as the framework's installation guide describes) and runs
`go mod tidy`. Then it runs `laravel migrate` so the first page works.

### What happens

| Phase | What Yerd does |
| --- | --- |
| Preflight | Checks the name and folder, checks Go, installs Node if needed, and fetches or checks the Laravel CLI. Nothing is created yet. |
| Provisioning database | PostgreSQL and MySQL only: starts the service and creates the database. |
| Scaffolding | Runs `laravel new <name> --go`: downloads the starter, runs `npm install`, compiles it and generates `APP_KEY`. |
| Configuring | Sets `DATABASE_URL`, and for SQLite and MySQL switches the driver in `bootstrap/app.go` and runs `go mod tidy`. |
| Migrating | Runs `laravel migrate`. |
| Registering with Yerd | Serves the folder as a site. It is detected as Laravel Go, gets its port and the `laravel-go` process, and `APP_URL` is set to its address. |

`go mod tidy` runs with the same Go that Preflight checked, through Yerd's
[outbound proxy](./corporate-networks) settings; Yerd sets no `GOTOOLCHAIN` or `GOFLAGS`.
If a step up to and including migrating fails or is cancelled, Yerd removes the
new folder and drops a database it created. Once migrating has finished, a
cancel is too late: Yerd still registers the site and sets `APP_URL`. Yerd
refuses to create into a folder that already has files in it. With the CLI,
Ctrl-C cancels the create the same way.

## Detection

A parked or linked folder is a Laravel Go site when its root `go.mod` requires
`go.laravel.com`, or a major version of it such as `go.laravel.com/v2`, in a
single-line `require` or a `require ( ... )` block. Another module under that
path (such as `go.laravel.com/inertia`), a `replace` line, or a `go.work`
workspace doesn't count. Yerd labels the site
**Laravel Go** in the desktop app and `laravel-go` in the PHP column of
`yerd sites`, and never serves it with PHP. A new folder in a parked directory
is picked up as soon as it appears, and editing `go.mod` is noticed on the next
rescan.

In the desktop app, select the site on the **Sites** page. The inspector shows
the framework as **Laravel Go** and hides the PHP-only settings. Its
**Laravel Go** card shows the address Yerd forwards to, the **Run with Yerd**
switch, a warning when Go needs attention (see [Go 1.27](#go-1-27)), and a
warning when the app doesn't trust Yerd's proxy yet (see
[Trusting Yerd's proxy headers](#trusting-yerd-s-proxy-headers)).

## The port

Each Laravel Go site gets its own loopback port from the same range and rules
as Laravel Rust sites, `8100`-`8999`: a port that is free and that no other Yerd
setting or site uses. Yerd saves it in its config and keeps it across restarts.
Every request to the site's domains, over HTTP or HTTPS, is forwarded to
`127.0.0.1:<port>` with its `Host` header intact, `X-Forwarded-For`,
`X-Forwarded-Host` and `X-Forwarded-Proto` added, and WebSocket upgrades passed
through.

```sh
yerd laravel-go status shop
```

## Running the app

### Yerd runs it for you

When Yerd first detects a Laravel Go site it adds a
[site process](./site-processes) named `laravel-go` that runs

```sh
[ -d node_modules ] || npm install && SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev
```

in the site folder on the first request. The `npm install` runs once, when
`node_modules` is missing. The app's `npm run dev` starts air, which builds and
runs the Go server and rebuilds it when you save a `.go` file, `go.mod`,
`go.sum` or `.env`, alongside Vite.

Yerd shows the loading page while the app builds and starts. A first `go build`
downloads the app's modules, so the `laravel-go` process gets up to 20 minutes
to start listening on its port. Open **Show output** on the loading page to
watch it. Yerd keeps the app running while you use the site and stops it after
30 idle minutes (or the global idle timeout when that is longer). A per-site
idle timeout on the site's **Processes** card wins over both.

To run the app yourself instead, turn it off:

```sh
yerd laravel-go off shop
```

or switch off **Run with Yerd** on the site's **Laravel Go** card. Yerd
remembers the choice across rescans and restarts. `yerd laravel-go on shop`
turns it back on.

### Run it yourself

While Yerd is not running it, `yerd laravel-go status` and the desktop app show
the command to run in the site folder, with the site's port filled in:

```sh
SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev
```

### The skeleton's queue worker

The new-app skeleton's `npm run dev` also starts a queue worker, under
`concurrently --kill-others`. The skeleton's `.env` points at PostgreSQL, so
without a reachable database the worker can exit and take the server down with
it. Point `.env` at a database that is running (for example one of Yerd's
[services](./services)), or remove `dev:queue` from the `dev` script in
`package.json`.

### Logs

```sh
yerd processes logs shop laravel-go
```

or **Logs** on the `laravel-go` row of the site's **Processes** card.

## Go 1.27

Laravel Go needs Go 1.27 or newer. The `laravel-go` process runs the first `go`
on its `PATH`:

1. Yerd's own Go, when you have installed it from [Tooling](./tooling) or with
   `yerd install tool go`. It comes first.
2. Otherwise, the first `go` on your login shell's `PATH`.

Just before it starts the process, Yerd runs that same `go`'s `go version` in
the site folder with `GOTOOLCHAIN=local`, so a version manager (asdf, mise,
goenv) picks the Go your project pins, as it will for the server, and no
toolchain is downloaded. Yerd stops the start when Go is missing or too old. The loading page then
shows why, with the fix, and so do the **Processes** card, the **Laravel Go**
card and `yerd laravel-go status`:

| What Yerd found | Message |
| --- | --- |
| No Go at all | "Go isn't installed. Laravel Go needs Go 1.27 or newer: run `yerd install tool go`, or click Install on the Go card in Yerd's Tooling." |
| Your Go is older | "Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. Run `yerd install tool go`, or click Install Go on the Go card in Yerd's Tooling; Yerd's Go goes ahead of it on the PATH." |
| Yerd's Go is older | "Yerd's Go 1.26.1 is older than 1.27, which Laravel Go needs. Run `yerd install tool go` to update it (or use Update on the Go row in Yerd's Tooling once it shows an update)." |

Installing Yerd's Go leaves yours alone: it only goes ahead of it for the
processes Yerd runs. After a failure, the next request tries again once the
failure cooldown has passed.

Sometimes Yerd can't tell. When it can't read your login shell's `PATH`, or a
`go` doesn't report its version, the card and `yerd laravel-go status` say so,
but the process still starts. If it then fails, its output on the loading page
says why, and `yerd install tool go` gives you a Go that always comes first.

The **Laravel Go** card checks Go when you select the site. After installing Go,
select the site again to refresh it.

### GOTOOLCHAIN

Yerd leaves `GOTOOLCHAIN` alone: the process inherits yours, so a Go 1.27 or
newer can still download a newer toolchain that a project's `go.mod` asks for.
The version check, though, looks only at the Go that is installed
(`GOTOOLCHAIN=local`), and an older Go is stopped even if it could have
switched to a newer toolchain by itself. Whether it can depends on how it was
packaged (some Linux packages set `GOTOOLCHAIN=local`), on network access and
on the checksum database, and can't be checked safely without running `go` in
your project. Install Yerd's Go to be sure.

## Trusting Yerd's proxy headers

A Laravel Go app ignores `X-Forwarded-*` headers from proxies it doesn't list,
and there is no environment variable to change that. Without them it builds
`http://` links on an HTTPS site. The host is already right, because Yerd keeps
the original `Host` header.

When `bootstrap/app.go` has no `m.Proxies` line, `yerd laravel-go status` and
the desktop app show a warning with the line to add inside the `Middleware`
func:

```go
Middleware: func(m *laravel.Middleware, cfg *config.Config) {
	m.Proxies = []string{"127.0.0.1", "::1"}
	// ...
},
```

Yerd never edits your source.

## APP_URL

When the site's `.env` has an active `APP_URL=` line, Yerd keeps it in step with
the site's address: Yerd first detecting the site, turning HTTPS on or off,
changing the primary domain, or turning **Run with Yerd** on rewrites it to
`https://shop.test` (or the current scheme and domain). A commented-out or
missing `APP_URL` is left alone.

## Good to know

- Renaming the `laravel-go` process turns it into an ordinary process: it loses
  the 20-minute start allowance and the Go check, and `yerd laravel-go on`
  refuses while it waits on the site's port.
- Route rules (`yerd route add`) are refused on a Laravel Go site: its own
  server does all routing.
- The `laravel-go` process is never written to a
  [project file](./project-file) export.
- PHP settings, Xdebug and Insights do not apply to Laravel Go sites.

## See also

- [`yerd laravel-go`](../reference/cli/laravel-go) - the command reference.
- [Laravel Rust](./laravel-rust) - the same serving model for Laravel Rust apps.
- [Site Processes](./site-processes) - how on-demand processes start, wait and stop.
- [Tooling](./tooling) - installing Yerd's Go.
- [Configuration Reference](../reference/configuration#laravel-go) - the `[laravel_go]` table.
