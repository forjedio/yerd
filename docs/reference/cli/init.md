# Init

`yerd init` applies the current directory's [`.yerd.toml`](../project-file),
or creates one with a short wizard and then applies it. With `--export` it writes
the site's current settings to that file instead. The
[Project File guide](../../guide/project-file) covers the workflow; this page is
the command reference.

## Commands

| Command | Description | Example |
| --- | --- | --- |
| `yerd init` | Apply `./.yerd.toml`, or run the wizard to create it when there is none. | `cd ~/code/shop && yerd init` |
| `yerd init --export` | Write the site's current settings to `./.yerd.toml` and delete `./.yerd.local.toml`. | `yerd init --export` |

```sh
# A teammate's clone: the file is committed, so this just applies it
git clone git@github.com:acme/shop.git && cd shop
yerd init

# Run it again at any time; anything already in place is "unchanged"
yerd init

# In CI or a script: apply and get one JSON object back
yerd --json init

# Share this machine's settings: write them to .yerd.toml, then commit it
yerd init --export
```

## `yerd init`

It always works on the current directory. The daemon reads,
writes and applies the file, so the result is the same as applying it from the
desktop app.

### With a `.yerd.toml`

Applies the file with this machine's
[local overrides](../project-file#local-overrides) from `.yerd.local.toml` on
top; the local file wins wherever they overlap.

Prints `Applying <path>`, then one line per item as the daemon applies it:

| Prefix | Meaning |
| --- | --- |
| `applied:` | The item was changed to match the file (including `linked <name>`). |
| `installed:` | A missing PHP version, Node release or service engine was installed. |
| `started:` | An installed service was started. |
| `unchanged:` | The item already matched. |
| `warning:` | The item was left alone, for example a domain another site serves (`...; skipped`), a service installed at another version, or a missing extension. The command still succeeds. |
| `failed:` | The item couldn't be applied, for example a download that failed. Other items still run. |

The last line is a summary such as
`done: 3 applied, 5 unchanged, 1 warning(s), 0 failed`. Any `failed:` item ends
the run with `yerd: N item(s) could not be applied` and exit code `1`. Many
lines carry the command that fixes them, such as
`yerd install php 8.1 --legacy`, `yerd service change-version mysql <version>`,
`yerd xdebug on 8.4` or `yerd php ext add 8.4 <path-to.so>`.

A `.yerd.toml` or `.yerd.local.toml` that is invalid, a symlink or over 64 KiB is
refused before anything is applied, with the reason (exit code `1`).

### Without a `.yerd.toml`

Runs a wizard in the terminal. Each question shows its default in brackets;
press Enter to keep it. Defaults come from the site already serving the folder,
or from the folder name and your default PHP version for a new one.

| Question | Accepts |
| --- | --- |
| `Site name` | A site name; it is normalised like a parked folder's name. |
| `PHP version` | `major.minor`, such as `8.4`. |
| `Serve over HTTPS?` | `y` or `n`. |
| ``Node version (blank = not managed, `none` clears)`` | A Node selector such as `22` or `lts/*`. Blank keeps the default; `none` leaves Node unmanaged. |
| `Services (comma list of engine[@version], e.g. mysql@8.4, redis)` | Engines with an optional version prefix; no version means any (`*`). |
| `Extra domains without the TLD (comma list, e.g. admin.acme, *.acme)` | Domains, subdomains and wildcards without `.test`; an answer that ends in your TLD is asked again. |
| `Required PHP extensions (comma list, e.g. redis, imagick)` | Module names. |

For every list, `none` clears the prefilled value. An invalid answer prints the
reason and asks again. When the folder has a `.nvmrc` or `.node-version`, a note
before the Node question says it wins over a version set here. The site's
existing response headers, path proxy rules and idle timeout are included
without a question.

The wizard then prints the file and asks `Write .yerd.toml and apply it? [Y/n]`.
Answering yes writes the file and applies it as above. Answering no prints
`Nothing written.` and exits `1`.

A `.yerd.local.toml` that is already in the folder is kept, and its overrides
still win over the new file after the wizard or an import.

### Importing another tool's settings

When the folder has no `.yerd.toml` but Herd, Valet, Lerd, Flock or EnvKit has settings for it,
`yerd init` offers to import them before the wizard. When more than one tool matches, it asks
which one first. It then prints the `.yerd.toml` the settings translate to and the settings that
are not imported, and asks `Import these settings? (no starts the wizard)`. Yes writes the file
and applies it as above, after asking about any processes it declares; no runs the wizard. See
[Importing from Other Tools](../../guide/importing-from-other-tools).

Without a terminal, or with `--json`, it prints
``yerd: no .yerd.toml here, but this folder has settings from <tools> - run `yerd init` in a terminal to import them, or `yerd migrate <tool>` to import every site a tool knows``
and exits `2`.

### Without a terminal

The wizard needs an interactive terminal. With stdin not a terminal, or with
`--json`, `yerd init` in a folder without a `.yerd.toml` prints
``yerd: no .yerd.toml here - run `yerd init` in a terminal to create one`` to
stderr and exits `2` (with `--json`, the failure object below is printed to
stdout too). Ending input early (Ctrl-D) aborts without writing
anything.

### Exporting a site

`yerd init --export` writes the current settings of the site serving the current
directory to `.yerd.toml`: its PHP version, HTTPS, domains, headers, path rules,
Node preference and idle timeout, which is left out when the site has none of its
own. It creates the file when there is none and keeps an existing file's `name`,
`services`, `extensions` and `[[processes]]`. It then deletes
`.yerd.local.toml`, asks nothing, and prints one line:

```text
$ yerd init --export
Exported the settings of shop to /Users/me/Code/shop/.yerd.toml
```

It exits `1` when no site serves the folder, or when either file is refused; in
both cases nothing is changed. If `.yerd.toml` is written but `.yerd.local.toml`
can't be deleted, it also exits `1` and names the local file. Running it again is
safe.

### JSON output

`yerd --json init` (only with an existing file) prints nothing while it runs,
then one object when the job ends:

```json
{
  "state": "succeeded",
  "log": [
    "unchanged: site shop",
    "unchanged: PHP 8.4",
    "done: 0 applied, 2 unchanged, 0 warning(s), 0 failed"
  ],
  "error": null
}
```

`state` is `succeeded`, `failed` or `cancelled`; `error` is the job's error
message or `null`. Every other failure also prints exactly one object, with
`state` `failed`, the reason in `error` and in `log` any lines received
before the failure (empty when the apply never started), then exits with the
code below. That covers reading the file (an invalid `.yerd.toml`, or a folder
that doesn't exist), the daemon not running or the connection dropping, no
`.yerd.toml` in the folder, and the daemon refusing to start or follow the
apply. The same reason is also printed to stderr as `yerd: <reason>`.

```json
{ "state": "failed", "log": [], "error": "<reason>" }
```

`yerd --json init --export` prints the same object, with its one success line in
`log`:

```json
{
  "state": "succeeded",
  "log": ["Exported the settings of shop to /Users/me/Code/shop/.yerd.toml"],
  "error": null
}
```

### Exit codes

| Code | Meaning |
| --- | --- |
| `0` | The file was applied (warnings included) or exported. |
| `1` | An item failed, the job was cancelled, the daemon refused a file (including an invalid `.yerd.toml` or `.yerd.local.toml`), the wizard was declined or aborted, or an export failed or found no site for the folder. |
| `2` | No `.yerd.toml` and no terminal to run the wizard or the import (or `--json`). |
| `69` | The daemon isn't running. |
| `74` | Another transport or I/O failure. |

## See also

- [Project File guide](../../guide/project-file) - workflow, local changes and limitations.
- [`.yerd.toml` reference](../project-file) - every key and rule.
- [Sites](./sites) - `yerd link` and friends.
