# Sites

A directory tree is served in one of two ways: **park** a parent directory so each child folder automatically becomes a `<child>.test` site, or **link** a single directory under an explicit name. See the [Sites guide](../../guide/sites) for the full model.

| Command | Description | Example |
| --- | --- | --- |
| `yerd sites` | List every parked or linked site. | `yerd sites` |
| `yerd park <PATH>` | Park a directory: each of its child directories becomes a `.test` site. | `yerd park ~/Sites` |
| `yerd unpark <PATH>` | Un-park a directory so its children stop being served. Linked sites are untouched. | `yerd unpark ~/Sites` |
| `yerd link` | Link the current directory, named after its folder. | `yerd link` |
| `yerd link <NAME>` | Link the current directory under an explicit name. | `yerd link blog` |
| `yerd link <PATH>` | Link a directory, named after its folder. | `yerd link ~/code/blog` |
| `yerd link <NAME> <PATH>` | Link a directory under an explicit name. | `yerd link blog ~/code/blog` |
| `yerd unlink <NAME>` | Remove a linked site by name. | `yerd unlink blog` |
| `yerd root <NAME> <PATH>` | Set the served directory (web root) for a site, relative to its folder. | `yerd root blog public` |
| `yerd root <NAME> --auto` | Reset a site to automatic web-root detection. | `yerd root blog --auto` |
| `yerd migrate <TOOL>` | Import every site Herd, Valet, Lerd or Flock knows on this machine. | `yerd migrate lerd` |
| `yerd edit [NAME]` | Open a site's folder in your preferred editor. Without a name, the site containing the current directory. | `yerd edit blog` |
| `yerd term [NAME]` | Open a terminal at a site's folder in your preferred terminal. | `yerd term` |

```sh
# Park a folder of projects: every subdirectory is reachable at <name>.test
yerd park ~/Sites

# Link one project under a specific name (serves https://blog.test once secured)
yerd link blog ~/code/blog

# Link the current project, named after its folder
cd ~/code/blog && yerd link

# See everything yerd is serving
yerd sites
```

`yerd sites` prints a table with the columns `NAME`, `KIND` (`parked` or `linked`), `PHP` (the version, followed by ` (default)` when the site follows the global default instead of a pinned version), `SECURE`, `SERVED`, and `DOCROOT`. `SERVED` is the web root relative to the document root (`/` means the project root itself is served). When there are no sites it prints `no sites`. A `DOMAIN` column appears only when at least one site has a customised primary domain or a shadowed apex; each cell holds the site's primary FQDN, or `apex shadowed by <site>` when another site claims its apex, or `-`. Use [`yerd domain list`](./domains) to see the full per-site domain set (including subdomains and wildcards).

When the folder you link, or a project in the folder you park, has settings from Herd, Valet,
Lerd, Flock or EnvKit, `link` and `park` print a hint after succeeding. `link` points to
[`yerd init`](./init#importing-another-tool-s-settings) in that folder; `park` counts the
projects and also names `yerd migrate <tool>` when that tool's setup was found on this machine.
The hint is never printed with `--json`.

::: details How site names are validated
`link`, `unlink`, `secure`, `unsecure`, and `root` validate the name client-side before connecting: a name must be a single valid DNS label. A bad name (e.g. `bad name` or `bad/name`) fails immediately with a usage error and exit code `2`, before any request reaches the daemon.

`link` accepts a single positional argument as either a name or a path: an argument containing a path separator (or `.`/`..`) is treated as a directory, and the site name is derived from its folder name (a trailing public suffix such as `.com` or `.co.uk` dropped, then lowercased, with runs of invalid characters collapsed to a single `-`, so `laravel.com` links as `laravel`); a bare word is always treated as a name, even if a same-named subdirectory happens to exist. With no arguments at all, the current directory is linked and named after its own folder.
:::

::: tip Web root detection
Yerd auto-detects the directory each site is served from (e.g. `public/` for Laravel, the project root for WordPress). For a **parked** site it re-detects continuously as the project changes. For a **linked** site detection runs once, when the site is first linked; it isn't re-run automatically afterward. `yerd root <name> <path>` pins it explicitly for either kind. `yerd root <name> --auto` (or with no path) returns to auto-detection: for a linked site this re-runs the one-shot detection immediately and pins the fresh result; for a parked site it clears the pin and hands the site back to the continuous watched detection. The path must resolve to a directory inside the site's folder. See the [Sites guide](../../guide/sites#web-root-the-served-directory).
:::

::: warning About `unpark`
The daemon stores parked roots by their canonical path and matches `unpark` against that stored string **exactly**. `yerd` best-effort canonicalises the path you type (resolving symlinks and relative paths) so it matches. If the directory has been deleted from disk it can't be canonicalised, so pass the exact stored path instead. Run `yerd list parked` to see the canonical paths the daemon holds, including empty roots that produce no sites and therefore don't show up in `yerd sites`.
:::

## `yerd edit` and `yerd term`

```sh
yerd edit            # the site containing the current directory
yerd edit blog       # a named site
yerd term
yerd term blog
```

`yerd edit` opens a site's folder in your preferred editor, and `yerd term` opens a terminal at it in your preferred terminal. Both use the choices you made in the desktop app's [Settings › External applications](../../guide/desktop-app#settings), which the daemon stores (see [`[external_apps]`](../configuration#external-apps)); there are no CLI commands to change them.

| Argument | Meaning |
| --- | --- |
| `NAME` | The site to open, matched without regard to case. Without it, the site whose folder contains the current directory (the deepest one when sites nest). |

The editor is picked the way the desktop app's **Editor** button picks it: the site's own editor override, then the preferred editor, then the best editor Yerd detects, then your file manager. The terminal is the preferred terminal, or the system default terminal when none is set. The app is started on your machine by the CLI, detached from your shell, so closing the shell or pressing Ctrl-C leaves it open.

If a chosen app is no longer installed, the next one in that order opens and a note on stderr names the missing app, for example `yerd: Nova is not installed, so Zed was used instead; choose another app in Settings`.

With `--json`, it prints the site, its folder, the app that opened (`null` for the system default) and the missing app, if any:

```json
{
  "site": "blog",
  "path": "/Users/you/code/blog",
  "app": "Zed",
  "missing": null
}
```

| Code | Meaning |
| --- | --- |
| `0` | Opened. |
| `1` | No site has that name, the daemon returned an error, or the app failed to start. |
| `2` | No name was given and the current directory is not inside a site. |
| `69` | The daemon isn't running. |
| `74` | Another transport or I/O failure. |

## `yerd migrate`

```sh
yerd migrate herd          # macOS only
yerd migrate valet         # macOS only
yerd migrate lerd
yerd migrate flock --yes   # import without asking
```

Imports every site the tool knows on this machine: parks its parked folders, links its linked
sites, writes each project's settings to a new `.yerd.toml` and applies it, and recreates its
whole-host proxies (with HTTPS when the tool served them securely). The other tool's files are
only read. See [Importing from Other Tools](../../guide/importing-from-other-tools) for what each
tool's import reads.

It first prints the plan: the parked folders, every site with what happens to it (linked, already
a Yerd site, or served from its parked folder; and whether a `.yerd.toml` is written, or the one
already in the folder is applied), the proxies, any conflict that skips an item, and the settings that
are not imported. Then it asks `Import N site(s), N parked folder(s) and N proxy(ies)?`. When
sites declare processes, it lists their commands and asks `Allow these commands to run?`
(default no); declining still imports the rest without them.

| Flag | Meaning |
| --- | --- |
| `--yes` | Import without asking. Processes are never allowed this way. |

Without a terminal and without `--yes`, it prints the plan and ends with
``Dry run: nothing was changed.``. With `--json`, the plan is printed as one JSON object, or, with
`--yes`, the job's result as for [`yerd init`](./init#json-output). While the import runs, each
line is printed as it happens, with `warning:` for a skipped item such as a name another site
already uses.

| Code | Meaning |
| --- | --- |
| `0` | Imported (warnings included), or a dry run. |
| `1` | An item failed, the plan was declined, or the daemon refused the import. |
| `69` | The daemon isn't running. |
| `74` | Another transport or I/O failure. |
