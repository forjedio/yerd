# CLI Reference

The `yerd` command is a thin client that talks to the `yerdd` daemon over a local IPC socket. Almost every subcommand maps to exactly one daemon request: `yerd` validates your arguments locally, sends the request, and renders the daemon's reply as either a human-readable block or machine-readable JSON.

This reference documents every command, subcommand, positional argument, and flag exactly as the CLI defines them. If a flag isn't listed here, it doesn't exist.

::: tip
`yerd --help` and `yerd <command> --help` always print the authoritative, version-matched usage for your installed build. This reference mirrors that surface and explains what each command does behind the scenes.
:::

## Synopsis

```sh
yerd [--json] <COMMAND> [ARGS...]
```

### Global flags

| Flag | Description |
| --- | --- |
| `--json` | Emit machine-readable JSON instead of human-readable text. Available on every command except [`coverage`](./coverage) and [`exec`](./exec), which forward everything after them (including `--json`) to the tool they run. |
| `--help`, `-h` | Print help for the command. |
| `--version`, `-V` | Print the `yerd` version. |

`--json` is a global flag, so you can place it before or after the subcommand: `yerd --json status` and `yerd status --json` are equivalent. In JSON mode the entire daemon response is printed as pretty JSON; the process exit code still reflects success or failure (see [Exit codes](#exit-codes)).

The exceptions are the two passthrough commands. Anything after [`coverage`](./coverage) - `--json` included - goes to PHP, and anything after [`exec`](./exec)'s tool goes to that tool, so `yerd exec composer show --json` produces Composer's JSON rather than a daemon response. `yerd which --json` is *not* an exception: `which` runs nothing, so `--json` is `yerd`'s there.

::: info
`yerd` is the command-line front end. The daemon (`yerdd`) does the real work: running the proxy, DNS responder, PHP-FPM pools, and certificate authority. See [The Daemon](../../guide/daemon) for how it runs, and the [IPC Protocol](../../developer/ipc-protocol) for the request/response wire format.
:::

## Commands

| Group | Commands |
| --- | --- |
| [Sites](./sites) | `sites`, `park`, `unpark`, `link`, `unlink`, `root`, `edit`, `term` |
| [Init](./init) | `init` (apply, create or export a project's `.yerd.toml`) |
| [Domains](./domains) | `domain list`, `domain add`, `domain remove`, `domain primary`, `domain reset` |
| [Proxies](./proxies) | `proxy add`, `proxy edit`, `proxy remove`, `proxy list` |
| [Routing rules](./routes) | `route add`, `route remove`, `route list` |
| [Response headers](./headers) | `header set`, `header remove`, `header list` |
| [Processes](./processes) | `processes list`, `add`, `edit`, `remove`, `start`, `stop`, `restart`, `logs`, `settings`, `defaults` |
| [Worktrees](./worktree) | `worktree add`, `worktree list`, `worktree remove`, `worktree wait`, `worktree setup`, `worktree db isolate`, `worktree db share`, `worktree location` |
| [Laravel Rust](./laravel-rust) | `laravel-rust new`, `laravel-rust on`, `laravel-rust off`, `laravel-rust status` |
| [Laravel Go](./laravel-go) | `laravel-go new`, `laravel-go on`, `laravel-go off`, `laravel-go status` |
| [HTTPS](./https) | `secure`, `unsecure` |
| [PHP](./php) | `use`, `install php`, `uninstall php`, `update php`, `restart php`, `list php`, `list parked`, `set php`, `unset php`, `php ext add`/`remove`/`list`, `php ini set`/`unset`/`list`, `php pool set`/`unset`/`list`, [`coverage`](./coverage) |
| [Xdebug](./xdebug) | `xdebug on`, `xdebug off`, `xdebug status`, plus the `phpdebug` / `php<version>debug` shims |
| [Exec and Which](./exec) | `exec php`, `exec composer`, `which php` |
| [Tinker](./tinker) | `tinker -e` |
| [Tooling](./tooling) | `tools`, `install tool`, `uninstall tool`, `adminer open`, `adminer domain`, `path install`, `path uninstall`, `path print` |
| [Services](./services) | `services`, `service available`, `service install`, `service change-version`, `service uninstall`, `service start`, `service stop`, `service restart`, `service set-port`, `service set`, `service unset`, `service overrides`, `service logs`, `service add`, `service remove`, `service set-autostart`, `service set-site` |
| [Databases](./db) | `db list`, `db create`, `db drop`, `db backup`, `db restore`, `db import`, `db snapshot create`/`list`/`restore`/`delete`/`keep` |
| [S3 storage](./s3) | `s3 buckets`, `s3 create-bucket`, `s3 drop-bucket`, `s3 bucket-stats`, `s3 creds` |
| [Mail](./mail) | `mail list`, `mail show`, `mail clear` |
| [LAN sharing](./lan) | `lan enable`, `lan disable`, `lan status`, `lan open`, `lan close`, `remote-setup` |
| [Network](./network) | `network proxy status`, `network proxy set`, `network proxy system`, `network proxy off`, `network proxy test` |
| [Language](./language) | `language` (show or set the interface language) |
| [Tunnel](./tunnel) | `tunnel share`, `tunnel stop`, `tunnel status`, `tunnel login`, `tunnel create`, `tunnel delete`, `tunnel list`, `tunnel route`, `tunnel set-host`, `tunnel password`, `tunnel publish`, `tunnel unpublish` |
| [Diagnostics](./diagnostics) | `ping`, `status`, `doctor`, `doctor fix` |
| [Elevation](./elevation) | `elevate`, `unelevate`, `tld set`, `tld reset` |
| [Daemon control](./daemon) | `restart daemon`, `daemon install`, `daemon start`, `daemon stop` |
| [Self-Update](./update) | `update` (check/apply a Yerd self-update) |
| [Uninstall](./uninstall) | `uninstall` (full self-uninstall), `uninstall php`, `uninstall tool` |

## Exit codes

`yerd` returns a meaningful process exit code so it composes cleanly in scripts and CI:

| Code | Meaning |
| --- | --- |
| `0` | Success. |
| `1` | The daemon returned an error response, or a `doctor` run had a `Fail`-severity finding. |
| `2` | Client-side usage error (bad site name, invalid domain, invalid PHP version, unknown/invalid PHP setting). |
| `69` | The daemon was unreachable (for non-`doctor` commands). |
| `74` | Other transport / I/O failure. |

`yerd worktree wait` adds three: `3` when the folder is not a worktree Yerd manages, `4` when its setup failed or has not been run, and `5` when the time is up; see [`worktree wait`](./worktree#wait).

For the `elevate`/`unelevate` path, additional codes can surface: `77` if not run as root, `69` if the daemon's facts can't be fetched, `74` if the helper/daemon sibling binaries can't be located, and `1` if any privileged step failed. `yerd tld` uses the same codes, plus `2` for an invalid TLD and `74` when the change's result needs checking; see [Changing the TLD](./elevation#changing-the-tld).

```sh
# Use the exit code in a script
if yerd doctor; then
  echo "yerd is healthy"
else
  echo "yerd reported problems (exit $?)"
fi
```

## JSON output

Pass `--json` to get the raw daemon response as pretty-printed JSON, ideal for scripting or for the [desktop app](../../guide/desktop-app) and other tooling:

```sh
yerd --json status
yerd --json list php --available
yerd --json sites
```

The exit code in JSON mode matches the human path exactly, including doctor's `Fail`-aware behaviour, so you can branch on the code and parse the body independently.

## See also

- [Sites](../../guide/sites): parking vs. linking
- [PHP Versions](../../guide/php-versions): installing, switching, and tuning PHP
- [Services & Databases](../../guide/services): native MySQL · MariaDB · Postgres · Redis
- [HTTPS & Certificates](../../guide/https): securing sites
- [Sharing Sites](../../guide/sharing): publishing a site over a public URL via Cloudflare Tunnel
- [Elevation & Privileges](../../guide/elevation): what `sudo yerd elevate` does
- [Configuration Reference](../configuration): config file keys and locations
- [IPC Protocol](../../developer/ipc-protocol): the request/response surface each command maps to
- Source: [`forjedio/yerd`](https://github.com/forjedio/yerd)
