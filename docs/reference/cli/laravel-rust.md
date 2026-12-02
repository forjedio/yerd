# Laravel Rust

`yerd laravel-rust` controls how Yerd serves a [Laravel Rust](../../guide/laravel-rust)
site: whether Yerd runs the app's dev server for you, and what the site's port and
setup look like. Yerd runs it by default for every detected site, so `off` is only
needed to run the app yourself.

## Synopsis

```sh
yerd laravel-rust on <SITE>
yerd laravel-rust off <SITE>
yerd laravel-rust status <SITE>
```

| Command | Description |
| --- | --- |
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

## Errors

| Situation | Error |
| --- | --- |
| The site does not exist or is not a Laravel Rust site | `not_found` - "`<site>` is not a Laravel Rust site". |
| `on` while another process of the site already waits on its port | `invalid_path` - "process `<name>` already waits on port `<port>`; remove it or rename it back to laravel-rust". |
| An invalid site name | Usage error (exit code `2`), before contacting the daemon. |

## See also

- [Laravel Rust guide](../../guide/laravel-rust) - detection, the port, rebuilds and `APP_URL`.
- [Processes](./processes) - `yerd processes logs <SITE> laravel-rust` for the build output.
- [Configuration Reference](../configuration#laravel-rust) - the `[laravel_rust]` table.
