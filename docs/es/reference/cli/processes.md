<!-- i18n:seed -->
# Processes

`yerd processes` manages a site's **on-demand processes**: commands such as
`npm run dev` or `php artisan horizon` that Yerd starts when the site is first
requested, holds the request until they are ready, and stops after the site has
been idle. The [Site Processes guide](../../guide/site-processes) explains how
they behave; this page lists every command and flag.

| Command | Description | Example |
| --- | --- | --- |
| `yerd processes list [SITE]` | List every site's processes with their state, or one site's. | `yerd processes list acme-shop` |
| `yerd processes add <SITE> <NAME> <COMMAND>` | Add a process to a site. | `yerd processes add acme-shop vite "npm run dev" --ready file:public/hot` |
| `yerd processes edit <SITE> <NAME>` | Change a process. Only the flags given change. | `yerd processes edit acme-shop vite --ready tcp:5173` |
| `yerd processes remove <SITE> <NAME>` | Remove a process, stopping it first. | `yerd processes remove acme-shop vite` |
| `yerd processes start <SITE> [NAME]` | Start a site's processes and wait until they are ready (up to two minutes). | `yerd processes start acme-shop` |
| `yerd processes stop <SITE> [NAME]` | Stop a site's processes. | `yerd processes stop acme-shop` |
| `yerd processes restart <SITE> <NAME>` | Restart one running process on its own. | `yerd processes restart acme-shop horizon` |
| `yerd processes logs <SITE> <NAME>` | Print the tail of a process's log. | `yerd processes logs acme-shop vite -n 50` |
| `yerd processes settings <SITE>` | Show or change a site's idle timeout and wake setting. | `yerd processes settings acme-shop --idle-timeout 60` |
| `yerd processes defaults` | Show or change the global defaults. | `yerd processes defaults --idle-minutes 30` |

Every command takes `--json` for machine-readable output.

```sh
$ yerd processes list
acme-shop: ready, idle timeout 15 min (default), tunnel/LAN wake on (default)
  NAME     KIND    MODE        STATE    PID    COMMAND
  vite     daemon  on_request  running  48213  npm run dev
    ready: file:public/hot
  horizon  daemon  on_request  running  48231  php artisan horizon
```

## add and edit

`add` takes the site, a process name and the command. The name is lowercase
letters, digits, `-` and `_` (starting with a letter or digit), at most 32
characters, and unique within the site. Quote the command: it runs through your
login shell as you, with Yerd's PHP, Node and Composer shims first on `PATH`.

`edit` takes the site and the current name, and changes only the flags you pass.

| Flag | `add` | `edit` | Meaning |
| --- | --- | --- | --- |
| `--kind <run\|daemon>` | yes | yes | `daemon` (default) keeps running while the site is warm; `run` must exit 0 before the site serves. |
| `--mode <on-request\|always\|manual>` | yes | yes | `on-request` (default) starts with the first request and stops when idle; `always` starts with Yerd; `manual` starts only with `yerd processes start`. |
| `--cwd <DIR>` | yes | yes | Working directory, relative to the site's root folder. |
| `--no-cwd` | | yes | Run from the site's root folder again. |
| `--ready <CHECK>` | yes | yes | How a daemon proves it is ready: `tcp:<port>`, `file:<path>`, `delay:<secs>`, or `default` (still running after the global `alive_secs`). |
| `--stop-signal <SIGNAL>` | yes | yes | The graceful stop signal: `term` (default), `int` or `quit`. Any case, `SIG` prefix optional. |
| `--stop-grace <SECS\|default>` | yes | yes | Seconds between the stop signal and a forced kill, or `default` for the global `stop_grace_secs`. |
| `--name <NEW_NAME>` | | yes | Rename the process. |
| `--command <COMMAND>` | | yes | Replace the command line. |

```sh
yerd processes add acme-shop migrate "php artisan migrate --force" --kind run
yerd processes add acme-shop horizon "php artisan horizon" --stop-grace 70
yerd processes add acme-shop vite "npm run dev" --cwd frontend --ready tcp:5173 --stop-signal int
yerd processes edit acme-shop vite --no-cwd --ready file:public/hot
```

Horizon and `queue:work` finish their current job when they get `SIGTERM`, which
can take up to the queue's `timeout` (60 seconds by default). Give them a
`--stop-grace` longer than that so a stop never kills a job part way through.

Adding, changing or removing a process applies straight away. If the site's
on-request processes were running, the whole set stops and starts again with
the next request. A changed `always` process restarts, and a changed `manual`
process stops until you start it again.

## start, stop and restart

- `start <SITE>` warms the site up as its first request would, and also starts
  its `always` and `manual` processes. `start <SITE> <NAME>` starts one
  process; naming an `on_request` process starts the site's whole on-request set,
  because they warm up together. Both wait until the processes are ready, for up
  to two minutes, and fail with the process's error if one fails.
- `stop <SITE>` stops every process on the site. Naming an `on_request` process
  stops the whole on-request set; naming an `always` or `manual` process stops
  just that one.
- `restart <SITE> <NAME>` restarts one running process and leaves the rest of the
  site running, for example Horizon after a code change. A stopped process is
  started instead. A `run` process cannot be restarted, because it runs once per
  warm-up. It waits until the new process is ready.

## logs

```sh
yerd processes logs acme-shop vite        # last 100 lines
yerd processes logs acme-shop vite -n 500
```

`-n, --lines <LINES>` sets how many trailing lines to print (default 100). Logs
live in Yerd's state directory under `site-processes/<site>/<name>.log`, and are
rotated to `<name>.log.1` at the global `log_max_mb`.

## settings

With no flags, `settings` shows the site's processes and its two settings. Each
flag takes a value or `default`, which clears the site's override so the global
default applies.

| Flag | Meaning |
| --- | --- |
| `--idle-timeout <MINUTES\|default>` | Minutes without requests before `on_request` processes stop. Alias `--idle-minutes`. |
| `--wake-on-shared <on\|off\|default>` | Whether share and LAN requests may start stopped processes. Alias `--wake-on-share`. |

```sh
yerd processes settings acme-shop --idle-timeout 60 --wake-on-shared off
yerd processes settings acme-shop --idle-timeout default
```

## defaults

With no flags, `defaults` shows the global defaults and whether each is the
built-in value. Every flag takes a number (or `true`/`false`) or `default` to
restore the built-in value.

```sh
$ yerd processes defaults
Site process defaults:
  idle_minutes           15  (built-in)
  hold_secs              30  (built-in)
  failure_cooldown_secs  10  (built-in)
  run_timeout_secs       600  (built-in)
  alive_secs             3  (built-in)
  stop_grace_secs        10  (built-in)
  wake_on_shared         true  (built-in)
  log_max_mb             10  (built-in)
```

| Flag | Built-in | Meaning |
| --- | --- | --- |
| `--idle-minutes <N\|default>` | 15 | Idle minutes before `on_request` processes stop. |
| `--hold-secs <N\|default>` | 30 | Seconds a non-browser request is held while processes start. |
| `--failure-cooldown-secs <N\|default>` | 10 | Seconds a failed start shows its error before requests retry it. |
| `--run-timeout-secs <N\|default>` | 600 | Seconds one `run` process may take. |
| `--alive-secs <N\|default>` | 3 | Seconds a daemon with no readiness check must stay alive to count as ready. |
| `--stop-grace-secs <N\|default>` | 10 | Seconds between the stop signal and a forced kill. |
| `--log-max-mb <N\|default>` | 10 | MiB a process log may reach before it is rotated. |
| `--wake-on-shared <true\|false\|default>` | true | Whether share and LAN requests may start processes. |
| `--reset [<FIELD>]` | | Restore built-in values: every field with no value, or one field (`--reset idle-minutes`). Repeatable. |

A site's own idle timeout and wake setting (see [settings](#settings)) override
the matching default. Changes apply from the next start or stop.

## See also

- [Site Processes guide](../../guide/site-processes)
- [Project file `[[processes]]`](../project-file#processes) to commit processes
  with a project
- [Config file `[site_processes]`](../configuration#site-processes) for how they
  are stored
