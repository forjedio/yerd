# Tinker

`yerd tinker` runs PHP code once inside a Laravel site's application context,
the same context `php artisan tinker` gives you, and prints the result. The
desktop app has the same runner: open a Laravel site's `···` menu and choose
**Tinker**.

<ThemedImage light="/images/site-tinker-light.webp" dark="/images/site-tinker-dark.webp" alt="The Tinker dialog for acme-shop: an Order query grouped by status in the editor, and its result below, a collection of paid 18, pending 4 and refunded 1" />

```sh
yerd tinker [SITE] -e <CODE>
```

| Argument / flag | Description |
| --- | --- |
| `SITE` | Site name. Defaults to the site whose project contains the current directory. |
| `-e`, `--execute <CODE>` | The code to run, without `<?php`. Pass `-` to read it from stdin. |

```sh
cd ~/Sites/my-app
yerd tinker -e 'User::count()'
# 42

yerd tinker my-app -e 'config("app.env")'
# "local"

yerd tinker -e - < scripts/backfill.php
```

## What gets printed

- Anything the code prints itself (`echo`, `dump()`, `print_r`).
- The value of the **last expression**, the way the Tinker REPL shows it, using
  Laravel's `dump()` format. `User::count()` prints `42` with no `dump()`
  needed. A last statement that isn't an expression, such as a `foreach`,
  prints no value.

An exception, a parse error, a PHP error, or an `exit(n)` with a non-zero `n`
ends the run with exit code 1, and any message is printed. Ctrl-C cancels the
run; press it again to stop waiting.

With [`--json`](./#json-output), nothing streams: `yerd` waits for the run to
finish and prints the final `job_progress` response, with the output it
collected in `log`. The daemon keeps the most recent 5,000 lines of a run, so a
run that prints more than that between polls loses its earliest lines. The exit
code is the same as without `--json`.

## How it runs

The daemon runs `php artisan tinker` in the site's project root with the
**site's PHP version** and its CLI settings. The code is sent to PHP on stdin,
so the PHP process never has it in its arguments. With `-e '<code>'`, the
`yerd` process itself still has it in its arguments while the run lasts; use
`-e -` and pipe the code in when it must not show in the process list. A run is
stopped after 5 minutes, and code is limited to 256 KB.

The project needs `laravel/tinker` installed, which new Laravel apps include. If
it's missing, the run is refused with a hint to `composer require laravel/tinker`.

::: info Not available to AI agents
Tinker isn't exposed over [MCP](./mcp): agents already have a shell, and running
code through Yerd would be a new way in. A run's output can also hold config
values or user data, so the daemon hides Tinker runs from the agent's
`job_status` tool too.
:::

The desktop app keeps the last 20 snippets for each site in its own storage, so
you can rerun one from **History**. Snippets are stored as plain text, so
avoid pasting secrets you don't want kept. The CLI keeps no history; your
shell's history already has your commands.

<ThemedImage light="/images/site-tinker-history-light.webp" dark="/images/site-tinker-history-dark.webp" alt="The Tinker dialog's History menu open, listing the six most recent snippets for acme-shop, newest first" />
