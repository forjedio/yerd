# Services

Yerd installs and supervises local database, cache, search, and S3 storage engines
as native, per-user processes - no Docker. Each service is identified by a short `id`:
`redis`, `mysql`, `mariadb`, `postgres`, `mongodb`, `clickhouse`, `meilisearch`, `elasticsearch`, `versitygw`, or - per site -
`reverb:<site>` (see [Instances](#instances)). The [Services & Databases
guide](../../guide/services) covers the model in depth; this page is the command
reference. For creating and managing the databases *inside* a SQL engine, see
[Databases](./db); for the buckets inside S3 storage, see [S3 storage](./s3).

::: info Redis is Valkey
The `redis` slot is served by **Valkey** (the BSD-licensed, wire-compatible fork).
It is displayed as `Redis (Valkey)` and your clients are unaffected.
:::

## Listing

| Command | Description |
| --- | --- |
| `yerd services` | List every known service: installed version, run state (running / stopped / failed), port (ClickHouse shows its HTTP and native ports as `8123/9000`), and whether it hosts databases. The `UPDATE` column names a newer patch of the installed release line when one is published, or `-`. |
| `yerd service available` | List the versions installable from Yerd's hosted distribution for your platform (MongoDB's come from MongoDB's own downloads feed, ClickHouse's from its GitHub releases, Elasticsearch's from Elastic's downloads), tagging any already installed. |

```sh
yerd services             # what's installed and running
yerd service available    # what you could install
```

## Installing & versioning

| Command | Description | Example |
| --- | --- | --- |
| `yerd service install <SVC> <VERSION>` | Download and install a service build, then start and enable it. | `yerd service install redis 8` |
| `yerd service change-version <SVC> <VERSION>` | Switch an installed service to a different version. The data directory is kept, except across PostgreSQL and Elasticsearch majors and MongoDB and ClickHouse release lines: each PostgreSQL or Elasticsearch major and each MongoDB or ClickHouse release line (`8.0`, `26.8`) has its own, so a new one starts empty and the old one stays on disk for switching back (the CLI prints a note when a MongoDB switch crosses release lines). Engines can't open data written by a newer version, so don't downgrade MySQL, MariaDB or PostgreSQL; Yerd refuses an Elasticsearch change to an older version on the same major. | `yerd service change-version postgres 16.2` |
| `yerd service update <SVC>` | Move an installed service to the newest patch of its release line, keeping its data. It restarts only if it was running, and if the new patch fails to start the previous version is restored. It never crosses a release line, and Meilisearch is never updated this way. Updates are checked every 12 hours and never installed automatically. See [Updating a service](../../guide/services#updating-a-service). | `yerd service update redis` |
| `yerd service uninstall <SVC> <VERSION> [--purge]` | Remove an installed version. Add `--purge` to also delete the engine's stored data (destructive); the purge is refused, with nothing changed, while another installed version still uses the same data directory. | `yerd service uninstall mysql 8.4 --purge` |

```sh
yerd service install redis 8           # install + start + enable
yerd service change-version redis 8.1  # upgrade in place, keep data
yerd service update redis              # newest patch of the same line, keep data
yerd service uninstall redis 8         # remove binaries, keep data
yerd service uninstall redis 8 --purge # remove binaries AND data
```

::: warning `--purge` deletes data
Without `--purge`, uninstalling keeps the data directory so a later reinstall
picks up where you left off. With `--purge` the engine's stored data is deleted -
there is no undo. For `versitygw`, `--purge` also deletes the generated access
keys, so a reinstall gets new ones. A purge is refused, with nothing changed,
while another installed version of the service still uses the same data
directory; uninstall that version first, or uninstall without `--purge`.
Uninstalling an engine's last installed version also removes its settings
(port, autostart, config overrides), and with `--purge` its logs and config
files too.
:::

::: info MongoDB comes from MongoDB, under the SSPL
`mongodb` installs MongoDB Community Server straight from MongoDB's servers;
Yerd hosts nothing for it. `install`, `change-version`, `update` and `add --type mongodb`
print a one-line SSPL licence notice to stderr before the download (stderr, so
`--json` output stays clean). Only the current patch of each release line
exists, and `install`, `change-version` and `add` take an exact version from
`yerd service available` (a prefix such as `8` is not resolved on the CLI). To
pin a release line in a project, use a `.yerd.toml` `[services]` table with
`mongodb = "8"`, which resolves to the newest matching version. The install also
puts `mongosh` on your PATH. See
[MongoDB](../../guide/services#mongodb) for build selection on Linux and the
system libraries it needs.
:::

::: info ClickHouse comes from ClickHouse's GitHub releases
`clickhouse` installs ClickHouse's official, unmodified build straight from its
GitHub releases and checks it against the SHA-256 digest GitHub publishes;
Yerd hosts nothing for it. `yerd service available` offers every LTS line plus
the newest stable line, at the newest patch of each, from a list cached for 15
minutes (GitHub allows 60 unauthenticated requests an hour). `install`,
`change-version` and `add` take an exact version from `yerd service available`;
in a project, pin a line with `clickhouse = "26.8"` in `.yerd.toml`. It listens
on HTTP port `8123` and native port `9000` (change the native one with
`set-port --native`), and the install puts `clickhouse-client` on your PATH. See
[ClickHouse](../../guide/services#clickhouse) for memory defaults, overrides and
backups.
:::

::: info Elasticsearch comes from Elastic, under the Elastic License 2.0
`elasticsearch` installs Elastic's official, unmodified tarball straight from
Elastic's servers and checks it against the SHA-512 Elastic publishes beside
it; Yerd hosts nothing for it. `install`, `change-version`, `update` and
`add --type elasticsearch` print a one-line Elastic License 2.0 notice to
stderr before the download. `yerd service available` offers the newest
published 9.x and 8.19.x, for macOS on Apple silicon and Linux on x86_64 and
arm64 only (Elastic no longer publishes Intel Mac builds for current releases). `install`, `change-version`
and `add` take an exact version; in a project, pin `elasticsearch = "9"` or
`"8.19"` in `.yerd.toml`. It listens on port `9200` with security off (plain
HTTP, no password), so never expose that port. See
[Elasticsearch](../../guide/services#elasticsearch) for the heap, the data
directories and overrides.
:::

::: info PostgreSQL has a `full` (PostGIS) variant
`postgres` publishes two builds per major: the lean base (`17`) and a PostGIS
build (`17-full`). Install either by its label, e.g.
`yerd service install postgres 17-full`. The two are separate installs that
**share one data directory** (pinned to the numeric major), so `change-version`
between them preserves your databases; see
[PostgreSQL: base and PostGIS builds](../../guide/services#postgresql-base-and-postgis-full-builds)
for the extension lists, the shared-datadir behaviour, and the GPL posture of
`full`.
:::

## Lifecycle

| Command | Description |
| --- | --- |
| `yerd service start <SVC>` | Start the service now. |
| `yerd service stop <SVC>` | Stop the service now. Auto-start is unchanged, so an engine set to start with Yerd comes back on the next daemon start; `yerd service set-autostart <SVC> off` keeps it off. |
| `yerd service restart <SVC>` | Restart the running service. |

```sh
yerd service start postgres
yerd service stop postgres
yerd service restart postgres
```

## Configuration

| Command | Description | Example |
| --- | --- | --- |
| `yerd service set-port <SVC> <PORT> [--native]` | Set the loopback port the service listens on. Applies on the next start/restart. `--native` sets ClickHouse's native-protocol port instead of its HTTP port; any other service refuses it. | `yerd service set-port clickhouse 9100 --native` |
| `yerd service set <SVC> <KEY> <VALUE>` | Set a free-form config directive for the engine. Applies on the next start/restart. | `yerd service set mysql max_allowed_packet 256M` |
| `yerd service unset <SVC> <KEY>` | Remove a directive Yerd is overriding, so the engine's own default applies again. | `yerd service unset mysql max_allowed_packet` |
| `yerd service overrides <SVC>` | List the directives currently set for a service (`no overrides` when there are none). | `yerd service overrides mysql` |
| `yerd service logs <SVC> [--lines <N>]` | Print the tail of the service's log. `--lines` defaults to 100. | `yerd service logs mysql --lines 200` |

`set-port`, `set` / `unset` and `set-autostart` need the engine installed first: on an engine with no installed version they are refused with the `yerd service install` command to run.

```sh
yerd service set-port redis 6380
yerd service set-port clickhouse 9100 --native  # ClickHouse's native port
yerd service logs mysql              # last 100 lines
yerd service logs mysql --lines 50
```

Default ports: Redis `6379`, MySQL / MariaDB `3306` (they share the port, so only
one can be enabled on it at a time), PostgreSQL `5432`, MongoDB `27017`, ClickHouse
`8123` (HTTP) and `9000` (native), Meilisearch `7700`, Elasticsearch `9200`. When you add ClickHouse
and `9000` is taken, Yerd picks the next free port for the native port.

### Configuration overrides

`set` / `unset` / `overrides` manage free-form directives for the engine's *own*
config file - the way `yerd php ini` does for a PHP version. Yerd renders them
into a sidecar the engine reads after Yerd's own settings, so an override wins:

```sh
yerd service set mysql max_allowed_packet 256M
yerd service set mysql sql_mode STRICT_TRANS_TABLES,NO_ZERO_DATE
yerd service overrides mysql
#   max_allowed_packet = 256M
#   sql_mode = STRICT_TRANS_TABLES,NO_ZERO_DATE
yerd service unset mysql sql_mode
yerd service restart mysql           # overrides apply on the next start
```

Supported by the config-backed engines only: `mysql`, `mariadb`, `postgres`,
`redis`, `clickhouse` and `elasticsearch`. ClickHouse takes top-level server settings only, so a
dotted name such as `merge_tree.parts_to_throw_insert` is refused with a pointer
to `conf.d/50-local.xml` (see
[ClickHouse](../../guide/services#clickhouse-overrides)). Elasticsearch takes
`elasticsearch.yml` settings, which Yerd copies into the config it generates
(see [Elasticsearch](../../guide/services#elasticsearch-overrides)). Meilisearch, MongoDB and Reverb are argv/env driven, so they answer
`does not support configuration overrides`.

Names and values are **shape-validated** client-side before connecting (and again
by the daemon), but not semantically: whether the engine accepts a directive is
the engine's business, and a bad one surfaces when the service next starts.
Directives Yerd manages through typed paths are refused with a pointer to the
right command - the port (use `yerd service set-port`), the data directory, the
socket, the pid file, logging (read it with `yerd service logs`), the
MySQL/MariaDB bootstrap `init-file`, the loopback binding, and the engines' own
`include` directives. The check folds case in every dialect, and `-`/`_` for
MySQL/MariaDB, so `Bind_Address` is refused just as `bind-address` is.

::: warning Restart to apply
Like `set-port`, setting an override never restarts anything. Run
`yerd service restart <SVC>` when you're ready for it to take effect. If the
engine then refuses to start, the error carries the tail of its own log plus the
path to the hand-edit file - see the
[Services & Databases guide](../../guide/services#getting-a-directive-wrong).
:::

Hand edits that Yerd must never touch go in the service's `conf.d/50-local.<ext>`
file instead, which is created once and never rewritten. `yerd doctor` scans it
and warns about reserved or malformed lines. See
[Service configuration overrides](../../guide/services#service-configuration-overrides)
for the two-file model, and the [Configuration
Reference](../configuration#services-id) for how overrides are stored.

## Instances

The commands above address a service by its **wire id**. For an engine that only
ever has one instance, the id is just the type (`mysql`, `redis`). Per-site types
- Laravel Reverb today - can have one instance per site, and their ids carry the
site: `reverb:blog`.

| Command | Description | Example |
| --- | --- | --- |
| `yerd service add --type <TYPE> [--site <SITE>] [--port <PORT>] [--version <VERSION>] [--autostart on\|off]` | Add a new instance of a service type. | `yerd service add --type reverb --site blog` |
| `yerd service remove <SVC> [--purge]` | Remove a per-site instance. Add `--purge` to delete its stored state too. | `yerd service remove reverb:blog` |
| `yerd service set-autostart <SVC> on\|off` | Set whether the instance starts with Yerd. | `yerd service set-autostart redis off` |
| `yerd service set-site <SVC> <SITE>` | Re-link a per-site instance to a different site. | `yerd service set-site reverb:blog shop` |

```sh
yerd service add --type reverb --site blog     # reverb:blog, on the next free port
yerd service add --type postgres --version 17  # an engine instance, explicit version
yerd service set-autostart reverb:blog on
yerd service set-site reverb:blog shop         # becomes reverb:shop
yerd service remove reverb:blog --purge
```

- `--type` is a type id (`redis`, `mysql`, `mariadb`, `postgres`, `mongodb`,
  `clickhouse`, `meilisearch`, `elasticsearch`, `versitygw`, `reverb`), not a wire id.
- `--site` is **required** for a per-site type, and must name a **linked Laravel**
  site (one with an `artisan` file). The instance runs against that site's PHP and
  document root, which is why `--version` doesn't apply to it.
- `--version` is required for a versioned type - `add` installs that version as
  part of the call.
- `--port` defaults to the next free loopback port at or above the type's default.
  An explicit port already reserved by another instance is refused.
- `--autostart` defaults per type: engines start with Yerd, per-site app servers
  do not.
- `remove` is for per-site instances. Removing an engine's *installed version* is
  [`yerd service uninstall`](#installing-versioning).

## See also

- [Services & Databases guide](../../guide/services) - the supervision model and posture
- [Databases](./db) - creating, dropping, backing up databases inside a SQL engine
- [S3 storage](./s3) - managing the buckets inside `versitygw`
- [Configuration Reference](../configuration) - the `[services.<id>]` config tables
- [yerd-services](../../developer/crates/yerd-services) - the crate behind these commands
