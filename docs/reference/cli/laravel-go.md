# Laravel Go

`yerd laravel-go` controls how Yerd serves [Laravel Go](../../guide/laravel-go)
sites: whether Yerd runs the app's dev server for you, and what the site's port,
setup and Go look like. Yerd runs it by default for every detected site, so
`off` is only needed to run the app yourself.

## Synopsis

```sh
yerd laravel-go on <SITE>
yerd laravel-go off <SITE>
yerd laravel-go status <SITE>
```

| Command | Description |
| --- | --- |
| `yerd laravel-go on <SITE>` | Add the site's `laravel-go` process back, which runs `npm install` when `node_modules` is missing and then `SERVER_HOST=127.0.0.1 SERVER_PORT=<port> npm run dev` in the site folder on the first request. Also brings an active `APP_URL=` in the site's `.env` in step. |
| `yerd laravel-go off <SITE>` | Remove the `laravel-go` process (stopping it) and keep it off across rescans and restarts. Run the app yourself afterwards. |
| `yerd laravel-go status <SITE>` | Show the site's port, whether Yerd runs the app, the manual command, a line when Go is missing, too old or can't be checked, and a warning when `bootstrap/app.go` has no `m.Proxies` line. |

`on` replaces an existing `laravel-go` process with the current port. `off` on a
site without the process succeeds and changes nothing.

```sh
$ yerd laravel-go status shop
shop: Laravel Go app on 127.0.0.1:8101
Go needs attention: Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. Run `yerd install tool go`, or click Install Go on the Go card in Yerd's Tooling; Yerd's Go goes ahead of it on the PATH.

Yerd runs `npm run dev` on the first request (process laravel-go), after a one-time `npm install` when node_modules is missing. Run it yourself instead: yerd laravel-go off shop

warning: bootstrap/app.go doesn't set m.Proxies, so the app ignores Yerd's X-Forwarded-* headers and builds http:// URLs on HTTPS. Add inside the Middleware func:
  m.Proxies = []string{"127.0.0.1", "::1"}
```

`status` runs the same Go check Yerd runs before starting the process; see
[Go 1.27](../../guide/laravel-go#go-1-27) for every message.

`--json` prints the daemon's reply: `on` and `off` reply `{"type":"ok"}`, and
`status` replies

```json
{
  "type": "laravel_go_status",
  "status": {
    "site": "shop",
    "port": 8101,
    "managed": true,
    "manual_command": "SERVER_HOST=127.0.0.1 SERVER_PORT=8101 npm run dev",
    "trust_proxies_hint": "m.Proxies = []string{\"127.0.0.1\", \"::1\"}",
    "go_problem": "Go 1.26.1 installed at /usr/local/go/bin/go, needs 1.27 or newer. ..."
  }
}
```

`trust_proxies_hint` is left out when `bootstrap/app.go` sets `m.Proxies` or
cannot be read, and `go_problem` when Go is fine.

## Errors

| Situation | Error |
| --- | --- |
| The site does not exist or is not a Laravel Go site | `not_found` - "`<site>` is not a Laravel Go site". |
| `on` while another process of the site already waits on its port | `invalid_path` - "process `<name>` already waits on port `<port>`; remove it or rename it back to laravel-go". |
| An invalid site name | Usage error (exit code `2`), before contacting the daemon. |

## See also

- [Laravel Go guide](../../guide/laravel-go) - detection, the port, Go 1.27 and `APP_URL`.
- [Processes](./processes) - `yerd processes logs <SITE> laravel-go` for the build output.
- [Tooling](./tooling) - `yerd install tool go`.
- [Configuration Reference](../configuration#laravel-go) - the `[laravel_go]` table.
