<!-- i18n:seed -->
# Laravel Rust

`yerd laravel-rust` creates [Laravel Rust](../../guide/laravel-rust) sites and
controls how Yerd serves them: whether Yerd runs the app's dev server for you, and
what the site's port and setup look like. Yerd runs it by default for every
detected site, so `off` is only needed to run the app yourself.

## Synopsis

```sh
yerd laravel-rust new <NAME> [--path DIR] [--database sqlite|postgres|mysql] [--secure]
yerd laravel-rust on <SITE>
yerd laravel-rust off <SITE>
yerd laravel-rust status <SITE>
```

| Command | Description |
| --- | --- |
| `yerd laravel-rust new <NAME>` | Create a new Laravel Rust app with the official Laravel CLI and serve it. See [Create a site](#create-a-site). |
| `yerd laravel-rust on <SITE>` | Add the site's `laravel-rust` process back, which runs `npm install` when `node_modules` is missing and then `SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev` in the site folder on the first request. Also brings an active `APP_URL=` in the site's `.env` in step. |
| `yerd laravel-rust off <SITE>` | Remove the `laravel-rust` process (stopping it) and keep it off across rescans and restarts. Run the app yourself afterwards. |
| `yerd laravel-rust status <SITE>` | Show the site's port, whether Yerd runs the app, the manual command, and a warning when `src/app.rs` has no `trust_proxies` call. |

`on` replaces an existing `laravel-rust` process with the current port, so
running it again repairs a definition whose port was edited by hand. `off` on a
site without the process succeeds and changes nothing.

```sh
$ yerd laravel-rust status my-app
my-app: Laravel Rust app on 127.0.0.1:8100
Yerd does not run it. Start it in the site folder with:
  SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev
or let Yerd run it: yerd laravel-rust on my-app

warning: src/app.rs has no trust_proxies call, so the app will not trust Yerd's X-Forwarded-* headers (HTTPS and host). Add:
  middleware.trust_proxies(["127.0.0.1", "::1"]);
```

`--json` prints the daemon's reply: `on` and `off` reply `{"type":"ok"}`, and
`status` replies

```json
{
  "type": "laravel_rust_status",
  "status": {
    "site": "my-app",
    "port": 8100,
    "managed": false,
    "manual_command": "SERVER_HOST=127.0.0.1 SERVER_PORT=8100 npm run dev",
    "trust_proxies_hint": "middleware.trust_proxies([\"127.0.0.1\", \"::1\"]);"
  }
}
```

`trust_proxies_hint` is left out when `src/app.rs` calls `trust_proxies` or
cannot be read.

## Create a site

`yerd laravel-rust new <NAME>` runs `laravel new <NAME> --rust` in the target
folder, wires the app to the chosen database, runs `laravel migrate`, and
registers the site. It prints the job's log as it runs. `<NAME>` is the app and
site name: a letter, then letters, digits or `-`; it is lowercased, so `Blog`
creates `blog`. The build and migrate steps each get up to an hour.

| Option | Default | Description |
| --- | --- | --- |
| `--path <DIR>` | the current directory | The folder to create the project in. A parked folder serves it automatically; any other folder links it. |
| `--database <DB>` | `sqlite` | `sqlite`, `postgres` or `mysql`. `postgres` and `mysql` install and start Yerd's service when needed and create a database named after the site. |
| `--secure` | off | Serve the new site over HTTPS. |

```sh
$ yerd laravel-rust new storefront --path ~/Sites --database postgres
Creating storefront in /Users/me/Sites
$ laravel new storefront --rust
...
$ laravel migrate --no-interaction
...
serving http://storefront.test
```

`--json` prints one object, `{"state", "log", "error"}`, when the job ends, and
the same shape when the name is invalid or the folder can't be resolved. The
command exits `0` when the site is created, `1` when the job fails or is
cancelled, and `2` when the name is invalid or the folder can't be resolved.

Ctrl-C asks Yerd to cancel the create and keeps following it. Cancelled before
`laravel migrate` has finished, the create stops and the new folder and any
database it created are removed (exit `1`). Once migrating has finished the
cancel is too late: Yerd still registers the site and sets `APP_URL`, keeps the
folder and database, and the command exits `0`. A second Ctrl-C stops waiting
(exit `130`); the create carries on in the background either way.

## Errors

| Situation | Error |
| --- | --- |
| The site does not exist or is not a Laravel Rust site | `not_found` - "`<site>` is not a Laravel Rust site". |
| `on` while another process of the site already waits on its port | `invalid_path` - "process `<name>` already waits on port `<port>`; remove it or rename it back to laravel-rust". |
| An invalid site name | Usage error (exit code `2`), before contacting the daemon. |
| `new` with a name that doesn't start with a letter, or uses characters other than letters, digits and `-` | Usage error (exit code `2`), before contacting the daemon: "Laravel Rust app names must start with a letter ...". |
| `new` with Rust missing or older than 1.99 | "Laravel Rust needs Rust 1.99 or newer (found `<version>`): update it with Update on the rustup row in Tooling, or run `yerd install tool rustup`; if your default toolchain is pinned, then run `rustup default stable`" (or how to install rustup). |
| `new` when `rustc` is there but won't run (rustup with no default toolchain, or a pinned toolchain that isn't installed) | "rustc didn't run (`<rustc's message>`): set up the stable toolchain with the rustup row in Tooling or `yerd install tool rustup`, or install the toolchain it names". |
| `new` with `postgres`/`mysql` when a database with the site's name already exists | The database error; nothing is created. |
| `new` with a name a site already uses, or a non-empty target folder | "a site named ... already exists" or "... already exists and is not empty". |

## See also

- [Laravel Rust guide](../../guide/laravel-rust) - detection, the port, rebuilds and `APP_URL`.
- [Processes](./processes) - `yerd processes logs <SITE> laravel-rust` for the build output.
- [Configuration Reference](../configuration#laravel-rust) - the `[laravel_rust]` table.
