<!-- i18n:seed -->
# Site Processes

Most projects need more than PHP to work in the browser: a Vite dev server for
the front end, a Horizon or queue worker for jobs, maybe a scheduler. Site
processes let Yerd run those commands for you. Each one belongs to a site, starts
when you open that site, and stops again once you have left it alone for a
while, so a project you are not working on costs no memory or CPU.

A [Laravel Rust](./laravel-rust) site gets its server process, `laravel-rust`,
added automatically, and a [Laravel Go](./laravel-go) site gets `laravel-go`; you
don't need to add them here.

```sh
yerd processes add acme-shop vite "npm run dev" --ready file:public/hot
yerd processes add acme-shop horizon "php artisan horizon"
```

Open `https://acme-shop.test` and Yerd starts both, waits until they are ready,
then serves the page. Fifteen minutes after the last request it stops them.

## How it works

Every process has a **mode** that says when it runs:

| Mode | Starts | Stops |
| --- | --- | --- |
| **On request** (the default) | With the first request to the site. | After the site has been idle for the idle timeout (15 minutes by default). |
| **Always** | When Yerd starts. | Only when you stop it or Yerd stops. Never idle-stopped. |
| **Manual** | Only when you start it (`yerd processes start`, or the Play button). | When you stop it, or when Yerd stops. |

And a **kind** that says what Yerd waits for:

- A **daemon** (the default) is a long-running command such as `npm run dev` or
  `php artisan horizon`. It counts as ready when its readiness check passes, and
  Yerd restarts it if it crashes. One that keeps crashing is marked failed.
- A **run once** process is a step such as `php artisan migrate --force`. It must
  finish with exit code 0 before the site serves. Run-once processes go first,
  one at a time in the order you added them, and the daemons start together
  after them.

### The first request

When an on-request site is cold, the first browser page load starts its
processes and shows a loading page until they are ready. The page polls quietly
in the background and carries on to your page by itself, so there is nothing to
click.

**Show output** on the page expands a live view of what the site's on-request
processes have printed since they started (the last 200 lines of each, labelled
with the process name when there are several). It follows the newest line as it
arrives, unless you scroll up to read something. The panel only appears on this
machine: LAN devices and share visitors never see process output.

<ThemedImage light="/images/site-process-loading-light.png" dark="/images/site-process-loading-dark.png" alt="The loading page for acme-shop.test: the Yerd logo inside a spinning ring, 'Starting acme-shop.test', a 'Starting processes 0:04' status pill, and a 'Why am I seeing this?' section explaining that the site's processes start on the first request and stop when idle" />

Requests that are not page loads (`fetch()` calls, API clients, form posts, asset
requests) never get the loading page. Yerd holds them until the processes are
ready, for up to the hold time (30 seconds by default). If they are still
starting after that, the request gets a `503` with a `Retry-After` header and the
text `Site processes are starting, retry shortly.`

### When a process fails

If a run-once process exits with a non-zero code, or a daemon exits or never
becomes ready, the site shows a failure page instead. It names the process, shows
the end of its log, and offers a **Try again** button once the failure cooldown
(10 seconds by default) has passed.

<ThemedImage light="/images/site-process-failed-light.png" dark="/images/site-process-failed-dark.png" alt="The failure page: 'acme-shop.test couldn't start', 'The vite process failed: vite exited (exit 1)', the last 11 lines of the vite log ending in 'Cannot find module @vitejs/plugin-vue', a 'Try again in 7s' button, the command to print the full log, and an explanation of why the page is shown" />

The log usually says what went wrong: a missing `npm install`, a port already in
use, a typo in the command. Fix it, then try again.

Visitors through a [share](./sharing) or from another device on your
[network](./localhost-access) see a plain "is unavailable" page instead, with no
process name, command or log, so nothing about your machine leaves it.

## Managing processes in the desktop app

Open **Sites**, select the site, and scroll to **Processes** in the inspector.

<ThemedImage light="/images/site-processes-light.png" dark="/images/site-processes-dark.png" alt="The Processes card for acme-shop.test with the site Running: migrate (Run once, On request, Exited 0), vite (Daemon, On request, Running, ready on file public/hot), horizon (Daemon, On request, Running) and schedule (Daemon, Manual, Stopped), each with log, edit and remove buttons, plus Settings, Start all and Stop all in the header" />

- **Start all** and **Stop all** in the header start or stop the whole site.
  On-request processes always start and stop together, because the site needs
  them all to serve.
- **Restart** (the circular arrow) restarts one running daemon on its own and
  leaves the rest running. This is useful for Horizon or a queue worker, which
  load your code once and do not see later changes until restarted.
- **Start** and **Stop** on a row appear only for always and manual processes,
  which run on their own.
- **Logs**, **Edit** and **Remove** are on every row.

### Adding a process

**Add process** opens a dialog. **Start from** fills in a common command, which
you can then change: Vite, Horizon, Queue worker, Scheduler, Reverb or
Migrations. A preset the site already uses is greyed out.

<ThemedImage light="/images/site-process-add-light.png" dark="/images/site-process-add-dark.png" alt="The Add process dialog with the Queue worker preset selected: name 'queue', kind Daemon, command 'php artisan queue:work', working directory left at the site root, Starts set to On request, Ready when 'Still running after a few seconds', stop signal SIGTERM and a stop grace of 70 seconds" />

| Field | Meaning |
| --- | --- |
| **Name** | Lowercase letters, digits, `-` and `_`, up to 32 characters, unique within the site. |
| **Daemon / Run once** | The kind, described above. |
| **Command** | The command line, run through your login shell (see [The environment](#the-environment)). |
| **Working directory** | Relative to the site's root folder. Leave it empty to use the root. |
| **Starts** | The mode: On request, Always or Manual. |
| **Ready when** | How a daemon proves it is ready (see [Readiness checks](#readiness-checks)). |
| **Stop signal** | What Yerd sends to stop it: `SIGTERM`, `SIGINT` or `SIGQUIT`. |
| **Stop grace** | Seconds to wait after the stop signal before killing it. Empty uses the global default. |

::: tip Queue workers and Horizon
Horizon and `queue:work` take `SIGTERM` as "finish the current job, then exit".
Horizon waits up to its longest supervisor `timeout` for that, 60 seconds by
default, so the Horizon and Queue worker presets set a stop grace of 70 seconds
rather than killing a job part way through. An idle worker still exits at once.
If you raise a queue's `timeout`, raise the stop grace to match.
:::

### Logs

**Logs** on a row shows the last 200 lines of that process's output. **Refresh**
reloads them.

<ThemedImage light="/images/site-process-logs-light.png" dark="/images/site-process-logs-dark.png" alt="The vite logs dialog showing Vite's startup banner, the local URL, the Laravel plugin's APP_URL line and three hot-module-reload updates" />

Logs live in Yerd's state directory under `site-processes/<site>/<name>.log`. When
one reaches the log rotation size (10 MB by default) it is moved to
`<name>.log.1`, replacing the previous one, and a fresh log starts.

### Site settings

**Settings** in the card header holds the two values a site can override:

<ThemedImage light="/images/site-process-settings-light.png" dark="/images/site-process-settings-dark.png" alt="The Process settings dialog: 'Stop when idle for (minutes)' showing 15 (default), and 'Wake from shares and LAN' set to Default (on)" />

- **Stop when idle for** is the site's idle timeout in minutes. Leave it empty to
  follow the global default.
- **Wake from shares and LAN** decides whether a request through a share or from
  another device can start stopped processes. When it is off, those requests are
  served without starting anything, so start the processes yourself before you
  share the site.

### Global defaults

**Settings → General → Site processes** sets the defaults every site uses unless
it overrides them. Each field shows its built-in value until you change it.

<ThemedImage light="/images/site-process-defaults-light.png" dark="/images/site-process-defaults-dark.png" alt="The Site processes card in General settings with every field at its default: idle timeout 15 minutes, request hold 30 s, failure cooldown 10 s, run timeout 600 s, alive check 3 s, stop grace 10 s, log rotation 10 MB, and Wake from shares and LAN on" />

| Setting | Default | Meaning |
| --- | --- | --- |
| Idle timeout | 15 min | How long a site can go without a request before its on-request processes stop. |
| Request hold | 30 s | How long a non-page request waits for processes to start before it gets a `503`. |
| Failure cooldown | 10 s | How long a failure is shown before the next request tries again. |
| Run timeout | 600 s | How long one run-once process may take before it counts as failed. |
| Alive check | 3 s | How long a daemon with no other readiness check must keep running to count as ready. |
| Stop grace | 10 s | Seconds between the stop signal and a forced kill. |
| Log rotation | 10 MB | The size at which a process log is rotated. |
| Wake from shares and LAN | On | Whether shared and LAN requests may start processes. |

Changes apply from the next start or stop; running processes are not restarted.

## Readiness checks

Yerd only serves the site once every daemon is ready. Pick the check that matches
what the command does:

| Check | CLI | Ready when |
| --- | --- | --- |
| Default | `--ready default` | The process is still running after the alive check (3 seconds). Fine for workers such as Horizon. |
| Port | `--ready tcp:5173` | Something accepts connections on that local port. |
| File | `--ready file:public/hot` | The file exists, relative to the working directory. The Laravel Vite plugin writes `public/hot` once the dev server is up, which makes this the best check for Vite. |
| Delay | `--ready delay:5` | That many seconds have passed and the process is still running. |

## The environment

Each command runs as you, through your login shell, so it sees the same `PATH`
and variables as a terminal would. Yerd's own `php`, `composer`, `node`, `npm`
and the other [tooling](./tooling) shims come first on `PATH`, so `php artisan`
uses the site's PHP version and `npm` uses the site's [Node version](./node).
[Outbound proxy](./corporate-networks) settings are passed through as well.

Each process runs in its own process group. Stopping it sends the stop signal to
the whole group, waits for the stop grace, then kills whatever is left, so child
processes such as esbuild do not linger.

## Sharing processes with your team

A project's [`.yerd.toml`](./project-file) can declare its processes so that
`yerd init` sets them up for everyone:

```toml
idle_timeout = 30

[[processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }

[[processes]]
name = "horizon"
command = "php artisan horizon"
```

Because these are commands Yerd will run on your machine, `yerd init` prints
every one of them in full and asks before importing them. The desktop app asks
the same way. Yerd remembers exactly what you approved; if the file's processes
change later, it asks again. If you decline, or run `yerd init` without a
terminal, the rest of the file is applied and the processes are skipped with a
warning. See the [project file reference](../reference/project-file#processes)
for every key.

## From the command line

Everything above is available through [`yerd processes`](../reference/cli/processes):

```sh
yerd processes list                       # every site's processes and state
yerd processes start acme-shop            # warm the site up now
yerd processes restart acme-shop horizon  # pick up code changes
yerd processes logs acme-shop vite -n 50  # last 50 lines
yerd processes settings acme-shop --idle-timeout 60
yerd processes defaults --idle-minutes 30
```
