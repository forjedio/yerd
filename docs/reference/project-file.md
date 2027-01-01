# Project file reference (.yerd.toml)

`.yerd.toml` is the committed per-project file read by [`yerd init`](./cli/init)
and the desktop app. It lives in the project's root directory (the folder you
link, not its `public/` web root). This page lists every key and rule; the
[Project File guide](../guide/project-file) explains the workflow.

::: tip Not the same as `yerd.toml`
[`yerd.toml`](./configuration) is Yerd's own per-user state, owned by the
daemon. `.yerd.toml` is a small project file you commit. Applying it writes
into the site's state in `yerd.toml`; requests are always served from
`yerd.toml`, never from the project file.
:::

## Example

```toml
# Yerd project file. Commit it, then teammates run `yerd init`.
# Reference: https://yerd.app/reference/project-file

name = "acme"
php = "8.4"
secure = true
node = "22"
domains = ["*.acme", "admin.acme"]
extensions = ["imagick", "redis"]

[headers]
Access-Control-Allow-Origin = "*"

[proxy_rules]
"/app" = "http://127.0.0.1:3000"

[services]
mysql = "8.4"
redis = "*"

[[processes]]
name = "vite"
command = "npm run dev"
ready = { file = "public/hot" }
```

## Fields

Every key is optional. An empty file is valid and links the folder under its
folder name.

| Key | Type | Validation | On apply | Saved to the local file by |
| --- | --- | --- | --- | --- |
| `name` | string | A [site name](../guide/sites#site-name-rules). It is normalised the way a parked folder's name is (lowercased, other characters turned into hyphens), and a name that leaves nothing valid is rejected. | Links a new folder under this name; absent means the folder name. A parked folder with another name is linked under this one. A folder already linked under another name is left as is, with a warning. | Never. It can't be set locally; export fills it only when absent. |
| `php` | string | A PHP version, `"major.minor"` (for example `"8.3"`). | Installs the version if missing (not legacy versions), then sets it on the site. Absent leaves the site's PHP alone. | `yerd use` |
| `secure` | boolean | | Turns HTTPS on or off. Absent leaves it as is. | `yerd secure` / `yerd unsecure` |
| `node` | string | A Node selector: a major (`"22"`), a minor or full version (`"22.12.0"`), `"node"` (newest), `"lts/*"` or `"lts/<codename>"`. | Installs a matching release if none is, then saves it as the site's Node preference. Absent means Yerd doesn't manage Node for the project. | `yerd node use <v> --site` sets it; `yerd node unset --site` removes it. |
| `domains` | array of strings | Domains **without the TLD**: `"admin.acme"`, `"*.acme"`, `"acme-api"`. Duplicates are dropped. One that ends in your TLD (`"admin.acme.test"`) is refused before anything is applied. | Each is added to the site with your TLD appended. One another site serves is a warning. | `yerd domain add` / `remove` / `reset`; `yerd domain primary` adds a new domain (which one is primary is not stored) |
| `extensions` | array of strings | PHP module names in lowercase letters, digits and `_`. Duplicates are dropped. | Checked only, against the site's PHP version. A missing one is a warning. | Not saved. |
| `[headers]` | table, name = value | Each must be a valid [response header](./cli/headers#validation); two names that differ only in case are rejected. | Each is set on the site, replacing a header of the same name. | `yerd header set` / `remove` |
| `[proxy_rules]` | table, path prefix = URL | A path prefix starting with `/` and an `http://` or `https://` upstream, as for [`yerd proxy add`](./cli/proxies). Two rules can't share a prefix. | Each is added; a prefix the site already has with another upstream is repointed. | `yerd proxy add` / `edit` / `remove` on a path rule |
| `[services]` | table, engine = version | Engine is one of `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `redis`, `meilisearch`, `elasticsearch`. Version is `"*"` or a dotted prefix such as `"8.4"`. | See [Service versions](#service-versions). | Not saved. |
| `idle_timeout` | integer | Minutes, at least 1. | Sets the site's [process](../guide/site-processes) idle timeout. Absent leaves it alone. | `yerd processes settings --idle-timeout <MINUTES>` sets it; `--idle-timeout default` removes it. |
| `[[processes]]` | array of tables | See [Processes](#processes). | Adds or updates each process after you confirm the commands, then puts them in the file's order, since `run` processes run in that order. Processes the site has that the file doesn't are left alone and go after them. | Not saved. Export keeps the ones the file already declares and doesn't add the site's own. |
| `[worktrees]` | table | See [Worktrees](#worktrees). | Not applied. Yerd reads it from the main checkout when it sets up a git worktree of the project. | Not saved. |

The last column names the commands (or the same change in the desktop app) that
save the key to [`.yerd.local.toml`](#local-overrides). They never change
`.yerd.toml` itself.

Any other key is an error naming that key, so a typo like `phpp` fails loudly
instead of being ignored. There is no schema version key.

### Service versions

A version is matched **part by part** against the exact published labels
(`8.4.9`, `17.10`):

| Value | Matches | Doesn't match |
| --- | --- | --- |
| `"8.4"` | `8.4.0`, `8.4.9` | `8.40.1`, `8.3.2` |
| `"8"` | `8.0.2`, `8.4.9` | `9.0.0` |
| `"*"` | anything | |

On apply, for each service:

- a matching version is installed: it is started when it isn't running;
- nothing is installed: the newest available version matching the value is
  installed and started;
- only non-matching versions are installed: a warning with the
  `yerd service change-version <engine> <version>` command, and nothing changes;
- the service is set to run a version that doesn't match: the same warning, even
  when a matching version is also on disk (only the version it runs counts);
- nothing is installed and no available version matches: the item fails.

MongoDB's available versions are only the current patch of each release line
(see [MongoDB](../guide/services#mongodb)), so pin a major or minor (`"8"`,
`"8.0"`), which resolves to the newest matching version, rather than a full
patch, which can't be newly installed once MongoDB ships the next one. A
matching version that is already installed still satisfies the pin, because
installed versions are checked before the feed. Installing MongoDB adds its SSPL licence notice to the apply output.

ClickHouse likewise offers only the newest patch of each release line it lists
(see [ClickHouse](../guide/services#clickhouse-versions)), so pin a release
line such as `clickhouse = "26.8"`.

Elasticsearch offers only the newest published 9.x and 8.19.x (see
[Elasticsearch](../guide/services#elasticsearch-versions)), so pin a major or
the 8.19 line: `elasticsearch = "9"` or `elasticsearch = "8.19"`. Installing
Elasticsearch adds its Elastic License 2.0 notice to the apply output.

### Processes

Each `[[processes]]` table is one [site process](../guide/site-processes), with
the same fields as [`yerd processes add`](./cli/processes#add-and-edit):

| Key | Type | Required | Meaning |
| --- | --- | --- | --- |
| `name` | string | yes | `[a-z0-9][a-z0-9_-]*`, at most 32 characters, unique in the file. |
| `command` | string | yes | The command line, run through the user's login shell. |
| `cwd` | string | | Working directory relative to the project root. Must stay inside it. |
| `kind` | string | | `"daemon"` (default) or `"run"`. |
| `mode` | string | | `"on_request"` (default), `"always"` or `"manual"`. |
| `ready` | inline table | | `{ tcp = 5173 }`, `{ file = "public/hot" }` or `{ delay = 5 }`. Absent means still running after the global alive check. |
| `stop_signal` | string | | `"term"` (default), `"int"` or `"quit"`. |
| `stop_grace` | integer | | Seconds between the stop signal and a forced kill. Absent uses the global default. |

```toml
idle_timeout = 30

[[processes]]
name = "migrate"
command = "php artisan migrate --force"
kind = "run"

[[processes]]
name = "horizon"
command = "php artisan horizon"
stop_grace = 70
```

Any other key in a process table is an error.

**Confirmation.** A project file's processes are commands that run on the
machine of whoever applies it, so they are never imported silently. `yerd init`
prints every process in full (name, kind, mode, working directory and the whole
command) and asks first; the desktop app shows the same list. Yerd stores a
digest of the block you approved, so a later apply of the same processes does not
ask again, and any change to them (a command, a flag, the order) asks again.
Declining, or running `yerd init` without a terminal, applies the rest of the
file and skips the processes with a warning.

### Worktrees

`[worktrees]` says what a new git worktree of the project gets besides its own
checkout. Yerd reads it only from the main checkout's `.yerd.toml`.

```toml
[worktrees]
include = ["auth.json", "storage/keys"]

[worktrees.env]
SESSION_DOMAIN = ".{{domain}}"
```

| Key | Type | Validation | Meaning |
| --- | --- | --- | --- |
| `include` | array of strings | Paths relative to the project root that stay inside it, and not `.git`, `vendor` or `node_modules`. | Git-ignored files and folders to copy from the main checkout. |
| `[worktrees.env]` | table, variable = value | A valid variable name, and a single-line value with no placeholder other than the ones below. | Values to write into the worktree's `.env`. |

Values can use these placeholders, shown for the branch `feature/a` of `shop.test`:

| Placeholder | Becomes | Example |
| --- | --- | --- |
| <code v-pre>{{domain}}</code> | The worktree's domain. | `feature-a.shop.test` |
| <code v-pre>{{scheme}}</code> | `http` or `https`. | `https` |
| <code v-pre>{{branch}}</code> | The branch as it appears in the domain. | `feature-a` |
| <code v-pre>{{parent}}</code> | The main site's name. | `shop` |
| <code v-pre>{{site}}</code> | The worktree's domain with `_` between its parts, safe in a database name. | `feature_a_shop_test` |

A `.yerd.toml` in a worktree applies there too, except for `name`, `domains` and
`processes`, which belong to the main site.

### Extensions

Module names are compared case-insensitively with spaces as `_` and a leading
`zend_` dropped, so `opcache` matches PHP's `Zend OPcache`. An extension counts
as available when it is compiled into the site's PHP build, is a
[custom extension](./cli/php) registered for that version, is `xdebug` with
Xdebug turned on for that version, or is `pcov` with Yerd's bundled pcov
present for that version. pcov is CLI-only: it loads through the `phpcover` /
`php<version>cover` commands, not in `php` or PHP-FPM, and apply notes that.
Extensions loaded any other way (an `extension=` line you added to a `php.ini`
yourself) aren't detected, because the check runs PHP without ini files.
Otherwise apply warns with the fix:
`yerd xdebug on <version>` for `xdebug`, or `yerd php ext add <version> <path-to.so>`.

## Local overrides

`.yerd.local.toml`, in the same folder, holds this machine's differences from
`.yerd.toml`. Yerd creates it when you change the site after the project has a
`.yerd.toml`, and you can edit it by hand. Keep it out of version control: add
`.yerd.local.toml` to your `.gitignore`.

This example shows every key. A real file has only what differs, and never both
`php` and `removed.php`:

```toml
# Yerd local overrides for this machine. Add .yerd.local.toml to .gitignore; do not commit it.
# These win over .yerd.toml. Reference: https://yerd.app/reference/project-file#local-overrides

db_isolated = true

php = "8.3"
secure = false
node = "20"
domains = ["api.acme"]
idle_timeout = 60

[headers]
X-Debug = "1"

[proxy_rules]
"/app" = "http://127.0.0.1:4000"

[removed]
php = true
node = true
domains = ["admin.acme"]
idle_timeout = true
headers = ["X-Frame-Options"]
proxy_rules = ["/ws"]
```

Values use the same syntax and validation as in `.yerd.toml`. Applying the
project merges the two files, starting from `.yerd.toml`:

| Key | Set in the local file | Listed under `[removed]` only |
| --- | --- | --- |
| `php`, `node`, `idle_timeout` | The local value is used. | Ignored, so apply leaves the site's value alone. |
| `secure` | The local value is used. | Can't be removed. |
| `domains` | Added to the committed domains. | Left out. |
| `db_isolated` | The checkout is a git worktree with its own database. Yerd writes this; don't set it by hand. | Can't be removed. |
| `[headers]` | Added, or replaces the committed header of that name (ignoring case). | Left out. |
| `[proxy_rules]` | Added, or replaces the committed rule for that prefix. | Left out. |

- An entry that is both set and listed under `[removed]` counts as set.
- A removal that matches nothing in `.yerd.toml` has no effect and is kept, so it
  still applies if the entry comes back, for example when you switch branches.
- A removal stops apply from adding the entry. It doesn't take the entry off a
  site that already has it.

Any other key is an error naming that key, both at the top level and under
`[removed]`. That includes `name`, `extensions`, `services`, `processes` and
`worktrees`, which only `.yerd.toml` can set. The local file therefore can't add or change a
[process](#processes), and it doesn't affect the confirmation.

A `.yerd.local.toml` without a `.yerd.toml` does nothing: `yerd init` treats the
folder as having no project file.

## How Yerd writes the files

Yerd writes `.yerd.toml` only when you ask it to: when the `yerd init` wizard or
an [import](../guide/importing-from-other-tools) creates it, and when you export
a site with [`yerd init --export`](./cli/init#exporting-a-site) or from the
desktop app. Every write renders the whole file the same way:

- the two-line header comment;
- `name`, `php`, `secure`, `node`, `domains`, `extensions`, `idle_timeout`, in
  that order;
- then the `[headers]`, `[proxy_rules]`, `[services]` and `[worktrees]` tables, and
  the `[[processes]]` tables last, in their declared order;
- arrays and table keys sorted, and empty keys and tables left out.

`.yerd.local.toml` is rendered the same way with its own header comment, and
`[removed]` last. Yerd writes it when a change to a site alters its parsed
content, and only when a `.yerd.toml` exists. A change that returns everything
to the committed values leaves an existing local file with just its header.
Export deletes the local file once `.yerd.toml` is written.

Comments and formatting of your own are not kept in either file. Files are
written atomically (a temporary file in the same folder, then a rename) with
mode `0644`.

## Refused files

Yerd neither reads nor writes a `.yerd.toml` or `.yerd.local.toml` that:

- is a symlink or anything other than a regular file;
- is larger than 64 KiB;
- fails to parse or validate.

`yerd init` and the desktop app report such a file as invalid with the reason.
A refused `.yerd.local.toml` stops both apply and export before anything is
changed, and while either file is refused, changes to the site aren't saved to
the local file.

## See also

- [Project File guide](../guide/project-file) - workflow, local changes and limitations.
- [`yerd init`](./cli/init) - the command.
- [Configuration reference](./configuration) - Yerd's own `yerd.toml`.
