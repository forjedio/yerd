# Services & Databases

Yerd installs and supervises local **database, cache, search, and S3 storage** engines as native,
per-user processes - the way [DBngin](https://dbngin.com) does, but folded into
the same [`yerdd` daemon](./daemon) that already runs your sites, PHP, HTTPS, and
DNS. No Docker, no containers, no VM. A single `yerd status` shows the whole
stack.

The nine engines:

| Service | `id` | Kind | Default port |
|---|---|---|---|
| Redis (Valkey) | `redis` | Cache / key-value | 6379 |
| MySQL | `mysql` | SQL database | 3306 |
| MariaDB | `mariadb` | SQL database | 3306 |
| PostgreSQL | `postgres` | SQL database | 5432 |
| MongoDB | `mongodb` | Document database | 27017 |
| ClickHouse | `clickhouse` | Analytical (column-oriented) database | 8123 (HTTP), 9000 (native) |
| Meilisearch | `meilisearch` | Search index | 7700 |
| Elasticsearch | `elasticsearch` | Search engine | 9200 |
| S3 (versitygw) | `versitygw` | S3-compatible object storage | 7070 |

::: info Redis is served by Valkey
The `redis` slot is filled by **Valkey**, the BSD-licensed fork, because recent
Redis releases are no longer cleanly redistributable. It is wire-compatible, so
your Redis clients work unchanged. Yerd shows it as `Redis (Valkey)`.
:::

::: tip Engine availability
All nine engines are implemented end-to-end. Whether a specific engine/version
installs depends on whether a prebuilt build is published for your platform in
Yerd's hosted distribution (or, for MongoDB, in
[MongoDB's own downloads](#mongodb), for ClickHouse, in
[ClickHouse's GitHub releases](#clickhouse), and for Elasticsearch, in
[Elastic's own downloads](#elasticsearch)) - run `yerd service available` to
see what you can install right now. MySQL/MariaDB share port 3306, so only one can be
enabled on it at a time.
:::

## How it works

Service support follows the same model as [PHP versions](./php-versions):

- **Native processes, not Docker.** Prebuilt binaries are downloaded on demand
  from Yerd's own hosted distribution, then run as your user on loopback.
  MongoDB, ClickHouse and Elasticsearch are the exceptions: Yerd downloads
  their official builds straight from MongoDB (see [MongoDB](#mongodb)), from
  ClickHouse's GitHub releases (see [ClickHouse](#clickhouse)) and from Elastic
  (see [Elasticsearch](#elasticsearch)).
- **Supervised.** `yerdd` runs one process per enabled service, restarts it on
  crash with backoff, and reports health - the same supervision substrate the PHP
  pools use ([`yerd-supervise`](../developer/crates/yerd-supervise)).
- **Rootless.** Everything runs as your user with no elevation. See the
  [privilege model](./elevation).
- **Local-dev posture.** Engines bind to loopback only, and the database and
  cache engines accept passwordless connections from your user. S3 storage is
  the exception: S3 requires signed requests, so it uses
  [generated access keys](#access-keys). This is convenient for local
  development and is not meant to be exposed to a network.

## In the desktop app

The [desktop app](./desktop-app) surfaces every engine on its **Services** page
in the sidebar.

<ThemedImage light="/images/services-light.webp" dark="/images/services-dark.webp" alt="The Services page in the Yerd desktop app" />

**Add service** opens a one-step
dialog: pick a tile (installed engines read *Added*), then the version (only
the newest patch of each line is offered) or, for Reverb, the Laravel site, the
port (the next free one is filled in) and whether
it starts with Yerd. The daemon auto-starts every engine set to start with Yerd,
so what you install stays running across reboots.

<ThemedImage light="/images/services-add-light.webp" dark="/images/services-add-dark.webp" alt="The Add a service dialog with MariaDB picked, its version, the next free port and Start with Yerd" />

The list groups services under **Databases**, **Cache & search**, **Storage**
and **Per-site**, each row showing its version, state, port and (for a running
SQL engine) how many databases it holds, or (for running S3 storage) how many
buckets. Selecting one opens its inspector:

- **Logs** opens a live tail of the service log (the last 500 lines, refreshed
  every two seconds, with Copy). **Start**, **Restart** and **Stop** appear when
  they apply.

  <ThemedImage light="/images/services-logs-light.webp" dark="/images/services-logs-dark.webp" alt="The MySQL logs dialog, a live tail of the service log with an error line in red" />

- The `···` menu holds **Uninstall** for an engine, with an *Also delete the
  stored data* option (without it your data stays on disk for a reinstall), or
  **Remove this instance** for a per-site Reverb.
- The facts strip shows the **Address** with **Edit port** (applies on next
  start; for ClickHouse the dialog also holds the native port), the **Version** with **Change** or, for Reverb, the **Site** with
  **Open**, and the **Start with Yerd** switch. **Change** installs the chosen
  version, restarts the engine onto it and removes the old binaries.
  Superseded patches are left out of the list. It preselects the newest version
  newer than the one you run, and doesn't offer older versions of MySQL, MariaDB
  or PostgreSQL, since an older engine can't read data a newer one wrote. MySQL, MariaDB and Redis keep their data across
  the change, as does PostgreSQL within one major. A new PostgreSQL major starts
  with an empty cluster: the old major's databases stay on disk (each major has
  its own data directory) and come back if you switch back to that major.
  MongoDB works the same way per release line (`8.0`, `8.2`, ...): each line
  has its own data directory (empty the first time you use that line), and the
  old line's data comes back if you switch back to it, so **Change** can move MongoDB to an
  older release line too. ClickHouse does the same per release line (`26.3`,
  `26.8`, ...). Meilisearch indexes don't carry over; rebuild them with
  Laravel Scout.

  <ThemedImage light="/images/services-change-version-light.webp" dark="/images/services-change-version-dark.webp" alt="The Change MySQL version dialog, preselecting a newer version" />

- When a newer patch of the version you run is published, the row shows an
  **Update** pill beside the version, the sidebar's **Services** row counts the
  engines with one, and the inspector shows a banner above the facts strip
  naming the new version, with an **Update** button. It moves the engine to
  that patch the way [`yerd service update`](#updating-a-service) does,
  keeping its data.

- **Databases** (SQL engines): **New database**, **Import**, a filter, and
  **Hide test copies**, which folds Laravel's parallel-testing copies
  (`app_test_1`, …) under the database they came from. Each row's `···` menu
  offers **Back up to file…**, **Restore from file…**, **Snapshots…**, **Use in
  Connect**, **Open in Adminer** (once [Adminer](./tooling#adminer) is
  installed: opens the database in your browser, already signed in) and
  **Delete database**; delete and restore confirm in the row itself. Restore saves a snapshot of the database's current state, then drops
  and recreates it before replaying the file.
  **Import** picks a `.sql` or `.sql.gz` file and asks which database to load it
  into, creating it when missing. **Snapshots…** (with the database's snapshot count)
  opens a dialog to take a snapshot (optionally named), restore or delete one, and set how many
  unnamed snapshots to keep. Imports and snapshots show their progress with a
  **Cancel** button, and the other database actions wait until they finish.
  ClickHouse has no **Import** button or **Open in Adminer** item, its backups
  are `.zip` archives, and its `default` database can't be deleted or restored
  over (see [ClickHouse](#clickhouse-databases)).

  <ThemedImage light="/images/manage-databases-light.webp" dark="/images/manage-databases-dark.webp" alt="The MySQL Databases card with a database's menu open: Back up to file, Restore from file, Snapshots…, Use in Connect, Open in Adminer and Delete database" />

  <ThemedImage light="/images/database-snapshots-light.webp" dark="/images/database-snapshots-dark.webp" alt="The Snapshots of crm dialog: a name field with Take snapshot, a list of named and unnamed snapshots with their date and size and restore and delete buttons, and the number of unnamed snapshots to keep" />

- **Connect a Laravel app**: the ready-made `.env` block for the engine, with a
  database picker that fills in `DB_DATABASE` for SQL engines, and **Copy for
  .env**. MongoDB shows a fixed block (see [MongoDB](#mongodb)), and ClickHouse a
  generic `CLICKHOUSE_*` block (see [ClickHouse](#clickhouse-laravel)). A Reverb instance shows its server and browser (Echo) halves side by
  side.

  <ThemedImage light="/images/services-reverb-light.webp" dark="/images/services-reverb-dark.webp" alt="A per-site Reverb instance in the Services inspector, with its server and browser .env blocks side by side" />

- **Config overrides**: your own engine config directives (config-backed engines
  only; see [below](#service-configuration-overrides)). They apply on the next
  restart.
- **Buckets** and **Credentials** (S3 storage only; see
  [S3 storage (versitygw)](#s3-storage-versitygw)).

In a narrow window the list becomes a table (version, port, status, details)
and the inspector slides in as a drawer when you click a row.

<ThemedImage light="/images/services-compact-light.webp" dark="/images/services-compact-dark.webp" alt="The Services page in a narrow window, listing services as a table with version, port, status and details" />

## From the command line

### Managing services

```sh
yerd service available            # versions installable for your platform
yerd service install redis 8      # download, install, and start
yerd service install postgres 17-full  # PostGIS build (see below)
yerd services                     # list everything: version, state, port

yerd service start redis        # start it now
yerd service stop redis         # stop now (auto-start unchanged; see set-autostart)
yerd service restart redis

yerd service set-port redis 6380   # change the loopback port (next start)
yerd service logs redis --lines 50 # tail the service log

yerd service set mysql max_allowed_packet 256M  # engine config directive (next start)
yerd service unset mysql max_allowed_packet     # drop it again
yerd service overrides mysql                    # what's currently set

yerd service change-version redis 8.1   # upgrade in place, keep data
yerd service uninstall redis 8          # remove binaries, keep data
yerd service uninstall redis 8 --purge  # remove binaries AND data
```

See the [Services CLI reference](../reference/cli/services) for every flag.

### Updating a service

```sh
yerd services               # the UPDATE column names a newer patch, or -
yerd service update redis   # move to the newest patch of its release line
```

`yerd service update` moves an installed engine to the newest published patch
of its own release line, for example Redis `9.1.0` to `9.1.5` or PostgreSQL
`17.10` to `17.12`. It never crosses a release line (MySQL 8.4 stays on 8.4,
PostgreSQL 17 on 17; use `change-version` for that), and a PostgreSQL `full`
build stays a `full` build.

- The data is kept: the new patch uses the same data directory.
- The engine restarts on the new patch only if it was running. A stopped engine
  stays stopped.
- If the new patch fails to start, Yerd restarts the previous version, removes
  the new one and shows why it failed.

Yerd checks for new patches every 12 hours, alongside its PHP, Node and tool
checks, and never installs them on its own. MongoDB patches come from MongoDB's
own downloads feed, ClickHouse patches from ClickHouse's GitHub releases, and
Elasticsearch patches from Elastic's downloads. Meilisearch is never offered an update, because each
Meilisearch version keeps its own data directory: use `change-version` and
rebuild the indexes.

### Managing databases

For the SQL engines (`mysql`, `mariadb`, `postgres`), Yerd can create, drop, list,
back up, restore, import, and snapshot databases without you reaching for a
separate client. The engine must be running. ClickHouse (`clickhouse`) supports
the same commands except `import`, with `.zip` archives instead of SQL dumps
(see [ClickHouse](#clickhouse-databases)).

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql.gz   # gzip dump (plain SQL without .gz)
yerd db restore mysql my_app ./my_app.sql.gz  # snapshot, drop, recreate, replay (asks first)
yerd db import mysql other ./dump.sql         # create if missing, never drops
yerd db snapshot create mysql my_app before-upgrade
yerd db snapshot list mysql my_app
yerd db drop mysql my_app
```

Database names are validated to a strict allowlist (letters, digits, and
underscores; must start with a letter or `_`; at most 63 characters) so the
generated SQL is injection-proof. Engine-internal databases are protected and
can't be dropped. `backup` writes to a temp file and atomically renames it, so a
failed dump never clobbers an existing one. `restore` replaces the database, so it
confirms first (pass `--yes` in scripts) and saves the current state as an
unnamed snapshot before dropping anything (`--no-snapshot` skips it). `import` never drops the database, but
the file's own `DROP` or `CREATE` statements still run. Snapshots are gzip dumps
stored under `<data>/snapshots/<service>/<database>/` (a name with characters other than
lowercase letters, digits and `_` is stored hex-encoded as `x-<hex>`, or as
`h-<sha256>` when that would be too long); the 10 newest unnamed snapshots of
each database are kept (configurable, and a restore's safety snapshot counts
toward them), named ones are never pruned, and a restore never prunes the
snapshot it restores from. See the
[Databases CLI reference](../reference/cli/db) for details.

To browse a database in [Adminer](./tooling#adminer), run
`yerd adminer open mysql my_app`: it opens your browser already signed in.

## S3 storage (versitygw)

The `versitygw` service is a local, S3-compatible object store for code that
talks to Amazon S3 - Laravel's `s3` filesystem disk, the AWS SDKs, or any other
S3 client. It runs the [Versity S3 Gateway](https://github.com/versity/versitygw)
with its POSIX backend: every bucket is a plain folder and every object a plain
file under the service's data directory.

```sh
yerd service available                  # find the published versitygw version
yerd service install versitygw 1.7.0    # download, generate keys, start
yerd s3 create-bucket user-uploads
yerd s3 creds --show-secret             # endpoint + keys for your .env
```

| | |
|---|---|
| Endpoint | `http://127.0.0.1:7070` (change it with `yerd service set-port versitygw <port>`) |
| Region | `us-east-1` |
| Addressing | Path-style (`http://127.0.0.1:7070/<bucket>/<key>`) |
| Buckets on disk | `<data>/services/versitygw/data/<bucket>/` |
| Access keys | `<state>/services/versitygw/credentials` |

`<data>` is `~/Library/Application Support/io.yerd.Yerd` on macOS and
`~/.local/share/yerd` on Linux; `<state>` is `~/Library/Application
Support/io.yerd.Yerd` on macOS and `~/.local/state/yerd` on Linux. The gateway
binds to `127.0.0.1` only and serves no web UI or admin port.

### Access keys

Yerd generates one access key (`yerd_` followed by 10 letters and digits) and a
40-character secret key the first time it starts the gateway, or the first time
you ask for them with `yerd s3 creds`. They are written to the `credentials`
file above, readable only by your user (mode `0600`), and are handed to the
gateway through its environment - they never appear in `yerd.toml`, on a
process command line, or in a log. The same pair is reused on every start,
restart and version change.

`yerd s3 creds` prints the endpoint and access key; add `--show-secret` to
include the secret. If you edit the file by hand and break it, Yerd refuses to
start the gateway and names the file rather than silently rotating the keys:
delete it and restart `versitygw` to generate a new pair.

### Connect a Laravel app

Laravel's S3 driver needs the Flysystem adapter:

```sh
composer require league/flysystem-aws-s3-v3 "^3.0"
```

Then point the `s3` disk at Yerd:

```ini
FILESYSTEM_DISK=s3
AWS_ACCESS_KEY_ID=yerd_7Kq2XH9PmA
AWS_SECRET_ACCESS_KEY=your_secret_key
AWS_DEFAULT_REGION=us-east-1
AWS_BUCKET=user-uploads
AWS_ENDPOINT=http://127.0.0.1:7070
AWS_USE_PATH_STYLE_ENDPOINT=true
```

`AWS_USE_PATH_STYLE_ENDPOINT=true` is required: a `<bucket>.127.0.0.1` host does
not resolve. Yerd does not create buckets for you, so create the one you name
in `AWS_BUCKET` first.

### Managing buckets

The [`yerd s3`](../reference/cli/s3) commands list, create and delete buckets
and show a bucket's object count and size. They talk to the gateway over the S3
API, so versitygw must be **running**; a stopped gateway gets
`start S3 (versitygw) first`. Deleting a bucket deletes every object in it first,
one at a time, so a bucket with many objects takes a while.

In the desktop app, the S3 inspector holds three cards:

- **Buckets**: **New bucket** (the name is checked as you type), a filter, and
  one row per bucket with its object count and size, plus a total in the
  footer. Each row's `···` menu offers **Use in Connect** and **Delete bucket**,
  which confirms in the row itself. When the gateway is stopped the card says
  so and offers **Start S3**; your buckets stay on disk.
- **Connect a Laravel app**: the `.env` block above with a bucket picker. The
  secret is masked on screen; **Copy for .env** copies it in full.
- **Credentials**: the endpoint, access key and secret key, each with a copy
  button. The secret stays masked until you reveal it.

### Uninstalling

`yerd service uninstall versitygw <version>` (or **Uninstall** in the inspector)
removes the binary and keeps your buckets and access keys, so reinstalling picks
both back up. `--purge` (*Also delete the stored buckets* in the app) also
deletes every bucket and the `credentials` file; the next install generates new
keys, so update any `.env` that used the old ones. If another installed version
of versitygw still uses the same buckets, the purge is refused and nothing is
removed.

::: info Filesystem requirements
The POSIX backend stores object metadata in extended attributes, so the data
directory must be on a filesystem that supports user xattrs (APFS, ext4, btrfs
and XFS all do; some tmpfs and network mounts don't). If it doesn't, the gateway
fails to start and `yerd service logs versitygw` shows why.
:::

## Client commands on your PATH

When an engine is installed, Yerd puts the command-line clients its build ships
in `{data}/bin`, the same directory as the managed `php` and `composer` commands:

| Service | Commands |
|---|---|
| MySQL | `mysql`, `mysqldump` |
| MariaDB | `mariadb`, `mariadb-dump` |
| PostgreSQL | `psql`, `pg_dump`, `pg_dumpall`, `pg_restore`, `createdb` |
| Redis (Valkey) | `valkey-cli` |
| MongoDB | `mongosh` |
| ClickHouse | `clickhouse-client` |

Each command runs the client from the version Yerd runs: the configured version
if it is installed, otherwise the newest installed version. Changing or
upgrading a service's version needs no relinking, and uninstalling an engine's
last version removes its commands. Run `yerd path install` once to add
`{data}/bin` to your `PATH`.

The clients connect to Yerd's instance by default:

- **MySQL / MariaDB** connect over Yerd's Unix socket (the shim sets
  `MYSQL_UNIX_PORT`), so they work on any port.
- **PostgreSQL** gets `PGHOST=127.0.0.1`, `PGPORT` set to the service's port,
  and `PGUSER=postgres` (the superuser Yerd creates), unless you name a host
  yourself (`-h`, a `host=` or `service=` connection string, a URI with a
  host, or `PGHOST`/`PGHOSTADDR`/`PGSERVICE` in your environment), in which
  case none of them is added.
- **Valkey** gets `-p <port>` when the service is not on the default 6379.
- **mongosh** gets `--port <port>` when the service is not on the default
  27017, unless you name a server yourself (`--host`, `--port`, or a
  `mongodb://` URI, `mongodb+srv://` URI or `host:port/db` address as the
  first argument that isn't a flag or a `.js`/`.mongodb` script). The
  value after a flag such as `--eval`, `--file` or `--password` is never read
  as an address, so `mongosh --eval 'db.t.find({a: 1})'` still reaches Yerd's
  port. `--nodb` also turns the port off. It also
  gets Yerd's [outbound proxy](./corporate-networks) settings, since it can reach
  remote servers.
- **clickhouse-client** gets `--host 127.0.0.1 --port <native port>` (9000 by
  default), unless you name a server yourself with `--host`, `-h`, `--port` or
  `--connection`. The text after `--query` or `-q` is never read as a flag, so
  `clickhouse-client --query 'SELECT 1'` still reaches Yerd's instance.

Your own settings always win: an explicit `-h`, `-S`, or `--protocol` flag, a
`[client]` `host` or `socket` in `~/.my.cnf`, a Postgres `-U`/`--username` or
a user in a connection string or URI, or your own `MYSQL_UNIX_PORT`, `PGHOST`,
`PGPORT`, or `PGUSER`. Note that pointing a MySQL/MariaDB client at TCP (with
`-h` or `MYSQL_HOST`) disables the socket default, so a non-default port then
also needs `-P` or `MYSQL_TCP_PORT`.

Passwords are never injected. MySQL and MariaDB take the user as usual, while
Postgres connects to Yerd's instance as the `postgres` superuser unless you pass
`-U` or set `PGUSER`:

```sh
mysql -u root my_app
mysqldump -u root my_app > my_app.sql
psql my_app
valkey-cli ping
mongosh --eval 'db.runCommand({ ping: 1 })'
clickhouse-client --query 'SELECT version()'
```

If you created a Postgres role matching your OS username and relied on
connecting as it by default, export `PGUSER` with that name to keep doing so.

::: warning Shadowing other clients
Once `{data}/bin` is on your `PATH`, Yerd's `mysql`, `psql`, and friends take
precedence over clients installed another way (for example with Homebrew)
wherever `{data}/bin` comes first.
:::

## Configuration

Installed services are recorded in your [config file](../reference/configuration)
under per-service `[services.<id>]` tables, each carrying the pinned `version`,
the `port`, and an `enabled` flag (whether the daemon starts it on boot; see
`yerd service set-autostart`):

```toml
[services.redis]
version = "8"
port = 6379
enabled = true
```

You normally don't hand-edit this - drive it through the CLI (or the
[desktop app](./desktop-app)), which keeps the config and the running processes in
sync. Your own engine directives live alongside it in a `[services.<id>.overrides]`
sub-table; see [Service configuration overrides](#service-configuration-overrides)
below.

### Auto-start on boot

The daemon auto-starts **every service whose auto-start (`enabled`) is on** when
it starts (in the background, so a slow database cold-boot never delays the proxy
or DNS). An engine's auto-start is on by default as soon as Yerd saves settings for it
(adding or installing it, a first start, or a port or override change), unless
you added it with `yerd service add --autostart off`. Per-site app servers
default to off when added, but a first start (or any other saved setting) on one
with no saved entry turns it on. `stop` leaves the setting unchanged: a stopped
service returns on the next daemon start only if its auto-start is on. To keep
one off, run `yerd service set-autostart <id> off`.

::: tip MySQL and MariaDB share port 3306
Only one can listen on `3306` at a time. If both are installed, whichever binds
first wins and the other logs a non-fatal "port in use" and stays down. Run a
single SQL engine, or give one a different `port`.
:::

## Service configuration overrides

Yerd owns each config-backed engine's config file and **regenerates it on every
start** - that is what keeps the port, the data directory, the socket, the log
path, and the loopback-only binding in step with the rest of Yerd. The cost used
to be that any directive you added to that file by hand vanished the next time
the service started.

It doesn't any more. Every engine that has a config file now reads two extra
files from a `conf.d/` directory beside it, and both are read **after** Yerd's own
settings:

```text
<state>/services/mysql/
├─ mysql.conf                # generated by Yerd on every start - don't edit
└─ conf.d/
   ├─ 10-yerd.cnf            # your `yerd service set` overrides - regenerated on every start
   └─ 50-local.cnf           # yours - created once, never rewritten
```

`<state>` is `~/Library/Application Support/io.yerd.Yerd` on macOS and
`~/.local/state/yerd` on Linux. The extension is `.cnf` for MySQL/MariaDB,
`.xml` for ClickHouse, `.yml` for Elasticsearch, and `.conf` for PostgreSQL and
Redis, because MySQL's include directive reads only `*.cnf`.

The generated config ends with the engine's own native include: `!includedir` for
MySQL/MariaDB, `include_dir` for PostgreSQL, and - since Redis/Valkey has no
directory form - two explicit `include` lines naming both files in order. Every
one of those reads its files last and in name order, which is where the
precedence comes from. ClickHouse needs no include line: it merges every
`conf.d/*.xml` beside its config by itself, in name order. Elasticsearch has no
include directive at all, so Yerd copies both files into the `elasticsearch.yml`
it generates, after its own settings (see
[Elasticsearch](#elasticsearch-overrides)).

**Precedence:** `50-local` beats `10-yerd`, which beats Yerd's own defaults.
Elasticsearch is the exception: it refuses to start when a setting appears
twice, so a setting belongs in only one of the two files (see
[Elasticsearch](#elasticsearch-overrides)).

::: info Which engines support this
`mysql`, `mariadb`, `postgres`, `redis`, `clickhouse` and `elasticsearch`
(ClickHouse takes top-level server settings only; see
[ClickHouse](#clickhouse-overrides); for Elasticsearch, see
[Elasticsearch](#elasticsearch-overrides)).
Meilisearch, MongoDB and S3 (versitygw) take their settings from command-line flags and environment
variables rather than a config file, so they refuse with `does not support configuration overrides` (the same goes for
per-site app servers such as Reverb). In the desktop app the **Config
overrides** card simply doesn't appear for them.
:::

### Setting an override

The common case - matching the settings of the production MySQL server your app
actually runs against:

```sh
yerd service set mysql max_allowed_packet 256M
yerd service set mysql max_connections 500
yerd service set mysql sql_mode STRICT_TRANS_TABLES,NO_ZERO_DATE

yerd service overrides mysql
#   max_allowed_packet = 256M
#   max_connections = 500
#   sql_mode = STRICT_TRANS_TABLES,NO_ZERO_DATE

yerd service restart mysql
```

`yerd service unset mysql sql_mode` drops one again. Each override is stored in
`yerd.toml` (so it survives a restart, an upgrade, and a `change-version`) and
rendered into `10-yerd.cnf` on every start. The desktop app has the same thing
in the **Config overrides** card of a service's inspector.

::: warning Restart to apply
Setting an override never restarts anything, exactly like
`yerd service set-port`. The engine picks it up the next time it starts - run
`yerd service restart <service>` when you're ready.
:::

### Which file should I edit?

| What you want | Where it goes |
|---|---|
| A directive with a name and a value - `max_connections`, `maxmemory`, `work_mem` | `yerd service set`, which renders it into `10-yerd.<ext>` |
| Comments, grouped stanzas, long blocks, or anything you want to keep formatted your way | your editor, in `conf.d/50-local.<ext>` |
| The port, data directory, socket, pid file, log path, or the loopback binding | nowhere - Yerd manages these (use `yerd service set-port` for the port) |

`50-local.<ext>` is created once, as an all-comments stub explaining the rules,
and **never rewritten** - it is yours, so what you put there survives every
restart. It is read last, so it also wins over anything set with
`yerd service set`. If you delete it, Yerd recreates the stub on the next start.

Directives Yerd manages itself are rejected when you set them through
`yerd service set` or the desktop app, with a hint naming the command that does
own them:

```sh
yerd service set mysql port 3307
# error: port is managed by Yerd: the port is managed with `yerd service set-port <service>`
```

The check folds letter case in every engine, and `-` against `_` for
MySQL/MariaDB, so `Bind_Address` is caught just as `bind-address` is - the engines
themselves are that lenient, and an override that slipped through could unpin the
loopback-only binding.

`50-local.<ext>` is a different matter. Yerd never rewrites that file and the
engine reads it directly, so nothing can *refuse* what you put there: a reserved
directive in it does take effect. `yerd doctor` is the safety net, reporting each
one with the file, the line, and the same hint:

```sh
yerd doctor
# ⚠ Service override needs attention
#     …/services/mysql/conf.d/50-local.cnf line 20: bind-address - this directive
#     is managed by Yerd: Yerd pins this service to loopback
```

Run it after hand-editing. It is a warning, not a block, so a directive that
unpins the loopback binding will stay in effect until you remove it and restart.

::: tip Some directives accumulate rather than replace
Last-wins holds for ordinary scalar directives. A few are additive: MySQL's
`plugin-load-add` and Redis' `save` / `client-output-buffer-limit` **append** to
Yerd's value instead of replacing it. And in PostgreSQL, anything written by
`ALTER SYSTEM` lands in `postgresql.auto.conf`, which is read after every include
and therefore outranks both files. The stub comments in `50-local.<ext>` repeat
the caveat for the engine you're looking at.
:::

### Getting a directive wrong

Yerd checks the **shape** of a name and value - a name starts with a letter or
`_` and uses only letters, digits, `.`, `_`, `-`; a value carries no control
characters, `;` or `#`, and stays under 512 bytes. It does not check the meaning:
Yerd holds no table of every directive of every engine, so a well-formed
directive the engine doesn't recognise is accepted here and rejected there.

Most engines refuse to start at all on an unknown option, and they say so while
parsing the file. So if a restart fails after an override, the error carries the
tail of the engine's own log and the path of the hand-edit file:

```sh
yerd service restart mysql
# error: mysql crashed repeatedly (last exit: exit status 1)
# last lines of the service log:
# [ERROR] [MY-000067] unknown variable 'max_allowd_packet=256M'
# check ~/Library/Application Support/io.yerd.Yerd/services/mysql/conf.d/50-local.cnf and `yerd service logs mysql`
```

The message always names the hand-edit file, since that is the one Yerd can't
inspect for you. If the offending line came from `yerd service set` instead,
`yerd service overrides mysql` lists what's set; drop it with
`yerd service unset` and restart again.

`yerd doctor` also reads `50-local.<ext>` for every override-capable engine and
raises a warning per line that names a directive Yerd manages or that isn't a
directive at all, with the file and line number. It never edits the file - that
one is yours, which is the whole point of it.

## MongoDB

The `mongodb` service runs **MongoDB Community Server** on `127.0.0.1:27017`,
with the `mongosh` shell on your PATH.

```sh
yerd service available               # MongoDB's current patch of each release line
yerd service install mongodb 8.0.38  # download, verify, install and start
mongosh                              # connects to Yerd's instance
```

::: info Licensing: SSPL, downloaded from MongoDB
MongoDB Community Server is licensed by MongoDB, Inc. under the
[Server Side Public License (SSPL)](https://www.mongodb.com/legal/licensing/server-side-public-license).
Yerd hosts and redistributes nothing for it: every install downloads MongoDB's
official, unmodified archives directly from MongoDB's servers
(`fastdl.mongodb.org` for the server, `downloads.mongodb.com` for `mongosh`),
through Yerd's [outbound proxy](./corporate-networks) settings, and checks each
one against the SHA-256 MongoDB publishes before unpacking it. If the newest
`mongosh` fails that check (MongoDB's feed has listed a wrong digest for a new
release before), Yerd tries up to two older `mongosh` releases instead of
skipping the check; a server archive that fails it stops the install. A one-line
notice says so when you install MongoDB: the CLI prints it for `install`,
`change-version` and `add`, the desktop app shows it in the **Add service**
dialog, and `yerd init` adds it to the apply output.
:::

<ThemedImage light="/images/services-add-mongodb-light.webp" dark="/images/services-add-mongodb-dark.webp" alt="The Add a service dialog with MongoDB picked, version 8.0.38, port 27017, Start with Yerd on and the SSPL licence notice below" />

### Versions

The version list comes from MongoDB's downloads feed, which lists only the
**current patch of each release line** (for example `8.0.38`, `7.0.48`). Once
MongoDB ships `8.0.39`, `8.0.38` can no longer be newly installed. A copy you
already have keeps running, and still satisfies a `.yerd.toml` pin that matches
it, because installed versions are checked before the feed. On the CLI,
`install`, `change-version` and `add` take an exact version from
`yerd service available`; a prefix such as `8` is not resolved there. In
[`.yerd.toml`](./project-file), pin a prefix instead:

```toml
[services]
mongodb = "8"   # or "8.0"
```

When nothing matching is installed, it resolves to the newest matching version
the feed offers. Release lines without a build for your platform are left out (for example,
MongoDB 6.0 has no macOS build in the feed).

### Which build Yerd picks

- **macOS**: the `arm64` or `x86_64` build for your Mac.
- **Linux**: Yerd reads `/etc/os-release` and uses MongoDB's build for your
  distribution and release when the feed has one: Ubuntu, Debian, RHEL and its
  rebuilds (CentOS, Rocky, AlmaLinux, Oracle Linux), Amazon Linux and SUSE.
  For RHEL-family hosts it picks the closest `rhel` build that isn't newer than
  your minor release. If every `rhel` build for your major is newer than your
  minor (for example only `rhel93` on a RHEL 9.1 host), it takes the lowest one
  for that major, which may expect newer system libraries than you have. On Ubuntu 22.04 or later and Debian 12 or later with no
  build of their own, on derivatives such as Linux Mint, and on any other
  distribution (Arch, Fedora, ...), it falls back to the **Ubuntu 22.04
  build**, or the oldest newer Ubuntu build the release line offers.
- **No fallback**: RHEL and its rebuilds, Amazon Linux, SUSE, Ubuntu before
  22.04 and Debian before 12 never get the Ubuntu build, since it needs a newer
  glibc and OpenSSL 3 than they ship. A release line MongoDB doesn't build for
  your release is simply not offered.

::: warning The Ubuntu fallback needs OpenSSL 3 and libcurl
MongoDB's Linux builds link against the system's OpenSSL and libcurl. The
Ubuntu fallback needs **OpenSSL 3** (`libssl.so.3`) and **libcurl** installed.
If they are missing, the install succeeds but `mongod` fails to start, and
`yerd service logs mongodb` shows the loader error.
:::

MongoDB's own hardware requirements apply too: MongoDB 5.0 and later need a CPU
with AVX on x86_64, and ARMv8.2-A on aarch64 (a Raspberry Pi 4 can't run it).

On Linux the shell is the self-contained `mongosh` build, so it runs whichever
server build was picked.

### Data and version changes

Data lives in one directory per release line (`data-8.0`, `data-8.2`,
`data-7.0`, ... under `<data>/services/mongodb/`), because a MongoDB data
directory is tied to its release line. Switching to another release line, newer
or older, uses that line's own data directory, which is empty unless you have
run that line before; the old line's data stays on disk and comes back if you switch back to that line, and the CLI and the
desktop app both say so when you switch. Yerd doesn't migrate data between
release lines or touch `featureCompatibilityVersion`; use `mongodump` and
`mongorestore` (MongoDB Database Tools, installed separately) to carry data
across. A newer patch of the same line keeps the data.

`yerd service uninstall mongodb <version>` keeps the data directory;
`--purge` deletes that release line's data directory, unless another installed
version of the same release line still uses it, in which case the purge is
refused and nothing is removed.

MongoDB has no SQL databases, so the `yerd db` commands and the desktop app's
**Databases** card don't apply to it: MongoDB creates a database the first time
you write to it. There is no authentication; `mongod` binds to `127.0.0.1`
only, like every other engine.

### Connect a Laravel app

Laravel talks to MongoDB through the
[`mongodb/laravel-mongodb`](https://www.mongodb.com/docs/drivers/php/laravel-mongodb/)
package, which needs the `mongodb` PHP extension. Yerd doesn't bundle that
extension: build or install `mongodb.so` (for example with PECL) and load it
into a PHP version with [`yerd php ext add`](./php-versions#custom-extensions):

```sh
yerd php ext add 8.4 /path/to/mongodb.so
composer require mongodb/laravel-mongodb
```

Laravel's default `config/database.php` has no `mongodb` connection, so add
one that reads the two variables below:

```php
'connections' => [
    // ...
    'mongodb' => [
        'driver' => 'mongodb',
        'dsn' => env('MONGODB_URI', 'mongodb://127.0.0.1:27017'),
        'database' => env('MONGODB_DATABASE', 'laravel'),
    ],
],
```

Then point Laravel at Yerd's instance (the desktop app's **Connect** card shows
this block with your port):

```ini
DB_CONNECTION=mongodb
MONGODB_URI=mongodb://127.0.0.1:27017
MONGODB_DATABASE=your_database
```

<ThemedImage light="/images/services-mongodb-light.webp" dark="/images/services-mongodb-dark.webp" alt="MongoDB 8.0.38 selected on the Services page, its inspector showing the address 127.0.0.1:27017 and the Connect card with the laravel-mongodb .env block" />

## ClickHouse

The `clickhouse` service runs the **ClickHouse** server, a column-oriented
database for analytics, on `127.0.0.1`: its HTTP interface on port `8123` and
its native protocol on port `9000`. The install puts `clickhouse-client` on your
PATH.

```sh
yerd service available                     # every LTS line plus the newest stable line
yerd service install clickhouse 26.8.78.4  # download, verify, install and start
clickhouse-client --query 'SELECT version()'
```

::: info Downloaded from ClickHouse's GitHub releases
Yerd hosts nothing for ClickHouse. Every install downloads ClickHouse's
official, unmodified build straight from its GitHub releases (`api.github.com`
for the release list, `github.com` and `release-assets.githubusercontent.com`
for the download), through Yerd's [outbound proxy](./corporate-networks)
settings, and checks it against the SHA-256 digest GitHub publishes for it
before installing. A build that fails the check stops the install.
:::

### Versions {#clickhouse-versions}

The version list offers **every LTS release line plus the newest stable line**,
each at its newest patch (for example `26.3` and `26.8` LTS and `26.12` stable).
Yerd reads it from the first page of ClickHouse's GitHub releases and caches it
for 15 minutes. GitHub allows 60 unauthenticated requests an hour from one
network; when that is used up, Yerd keeps showing the list it cached last, even
if it is older than 15 minutes, and only says the limit was hit when it has no
cached list. The first page covers roughly the last few weeks of releases, so a
line with no new patch in that time drops out of the list until its next patch.
A version you already have keeps running, and its data is untouched.

On the CLI, `install`, `change-version` and `add` take an exact version from
`yerd service available`. In [`.yerd.toml`](./project-file), pin a release line
instead:

```toml
[services]
clickhouse = "26.8"
```

Each installed version takes about **770 MB** on macOS and **550 MB** on Linux.
On macOS the downloaded binary unpacks itself the first time it runs, so Yerd
runs it once during the install, and the install briefly needs around
**1.7 GB** while it does.

### Ports {#clickhouse-ports}

ClickHouse listens on two loopback ports, and each is its own setting:

- **HTTP** (`8123`): the service's port, changed with
  `yerd service set-port clickhouse <port>`. Laravel apps and most HTTP client
  libraries use this one.
- **Native** (`9000`): the port `clickhouse-client` and the `yerd db` commands
  use, changed with `yerd service set-port clickhouse <port> --native`. It is
  stored as `secondary_port` in the
  [config file](../reference/configuration#services-id).

When you add ClickHouse and `9000` is already taken, Yerd picks the next free
port instead, as it does for the HTTP port. In the desktop app, **Edit port**
shows both. Like any port change, a new one applies on the next start.
`yerd services` shows both ports as `8123/9000`. ClickHouse's MySQL and
PostgreSQL wire-protocol ports are never opened.

### Data and version changes {#clickhouse-data}

Data lives in one directory per release line (`data-26.3`, `data-26.8`, ...
under `<data>/services/clickhouse/`). Switching to another release line, newer
or older, uses that line's own data directory, which is empty unless you have
run that line before; the old line's data stays on disk and comes back if you
switch back to it. Yerd doesn't migrate data between release lines. A newer
patch of the same line keeps the data.

`yerd service uninstall clickhouse <version>` keeps the data directory;
`--purge` deletes that release line's data directory.

### Memory {#clickhouse-memory}

ClickHouse sizes itself for a server by default, so Yerd caps it for a laptop:

| Setting | Yerd's default |
|---|---|
| `max_server_memory_usage` | 2 GiB (`2147483648`) |
| `mark_cache_size` | 256 MiB (`268435456`) |
| `index_mark_cache_size` | 64 MiB (`67108864`) |
| `uncompressed_cache_size` | 16 MiB (`16777216`) |

To give it more room, set a value in bytes and restart:

```sh
yerd service set clickhouse max_server_memory_usage 4294967296
yerd service restart clickhouse
```

### Configuration overrides {#clickhouse-overrides}

ClickHouse takes [configuration overrides](#service-configuration-overrides)
as XML: `yerd service set` renders into `conf.d/10-yerd.xml`, and your own
hand edits go in `conf.d/50-local.xml`. ClickHouse merges both itself, in that
order, after Yerd's config.

`yerd service set` takes **top-level server settings only**, each rendered as
one `<name>value</name>` element. A dotted name is refused: `logger.level` (and
anything else under `logger`) because Yerd manages the log, and any other, such
as `merge_tree.parts_to_throw_insert`, with a hint to put it in
`50-local.xml` as nested XML instead:

```xml
<clickhouse>
    <merge_tree>
        <parts_to_throw_insert>500</parts_to_throw_insert>
    </merge_tree>
    <profiles>
        <default>
            <max_threads>2</max_threads>
        </default>
    </profiles>
</clickhouse>
```

Query and user-level settings (`max_memory_usage`, `max_threads`, ...) go
under `<profiles><default>` in `50-local.xml`, as above: set at the top level,
they make ClickHouse refuse to start.

Yerd manages these top-level names, so `yerd service set` refuses them and
`yerd doctor` warns when `50-local.xml` sets one: `http_port`, `tcp_port`,
`https_port`, `tcp_port_secure`, `mysql_port`, `postgresql_port`,
`interserver_http_port`, `interserver_https_port`, `grpc_port`, `prometheus`,
`keeper_server`, `listen_host`, `interserver_listen_host`, `path`, `tmp_path`,
`user_files_path`, `format_schema_path`, `logger`, `users`, `users_config`,
`user_directories`, `include_from` and `backups`. `yerd doctor` also warns when
the nesting in `50-local.xml` doesn't balance.

### Databases and backups {#clickhouse-databases}

ClickHouse has no user or password to set up: Yerd's instance has the `default`
user with an empty password, reachable from `127.0.0.1` only.

::: warning Anything on this machine can query it
The HTTP port (`8123`) is bound to `127.0.0.1` and the `default` user has no
password, so any local process can run queries on it. A web page open in your
browser can send it requests too, because ClickHouse accepts SQL in a plain POST
body. Don't load production data or secrets you can't afford to lose, and keep
ClickHouse stopped when you aren't using it.
:::

The [`yerd db`](../reference/cli/db) commands and the desktop app's
**Databases** card list, create and drop ClickHouse databases. `system`,
`information_schema` and `INFORMATION_SCHEMA` are hidden. `default` is listed,
but it can't be dropped or restored over (you can snapshot it or back it up).
Names ending in `__yerd_old` are reserved for restores and refused for create
and restore; a leftover `<name>__yerd_old` from an interrupted restore is listed
like any other database and can be dropped normally.

Snapshots, backups to a file and restores from a file use ClickHouse's own
`BACKUP` and `RESTORE`, so they are `.zip` archives rather than SQL dumps:

```sh
yerd db snapshot create clickhouse app before-upgrade
yerd db backup clickhouse app ./app.zip
yerd db restore clickhouse app2 ./app.zip   # any Yerd archive restores under any name
```

A restore replaces the database after saving a snapshot of its current state, as
it does for the SQL engines. Yerd renames the existing database to
`<name>__yerd_old`, restores the archive under the real name, then drops the old
copy. If ClickHouse refuses the archive or the restore fails, Yerd drops the
partial copy and renames the old database back. If that rename fails (for
example because a database named `<name>` exists again), the old database stays
as `<name>__yerd_old` and the error names it. A restore refuses to reuse an
existing `<name>`, so a database that already exists under that name when the
restore creates it is left alone, but one that another client creates in the
brief moment between a failed restore and Yerd's cleanup can still be dropped:
don't create `<name>` while it is being restored. A snapshot restore (from the
desktop app or `yerd db snapshot restore`) runs as a job, and if dropping
`<name>__yerd_old` fails, the job log warns. A restore from a file
(**Restore from file…** in the desktop app or `yerd db restore`) has no job log:
it still reports success and the failure only appears in the daemon log, so
after a restore from a file, check the database list (or `yerd db list`) for a
leftover `<name>__yerd_old`. If a `<name>__yerd_old` already exists (a cancelled
restore names it in its warning), the next restore of `<name>` is refused before
any snapshot is saved; back it up with `yerd db backup` if you need its data,
then drop it with `yerd db drop` before retrying. A database whose engine can't
be renamed (such as `Memory`) can't be restored over, and nothing is changed. A
restore accepts only `.zip` archives made by Yerd's own ClickHouse backup or
snapshot: any other zip, such as a ClickHouse `BACKUP` made outside Yerd, is
refused before the database is touched. There is no `.sql` import
(`yerd db import` refuses ClickHouse), and [Adminer](./tooling#adminer) doesn't
open ClickHouse databases.

### Connect a Laravel app {#clickhouse-laravel}

Laravel has no built-in ClickHouse driver, so you talk to it through a
ClickHouse client package of your choice. The desktop app's **Connect** card
shows a generic block for the HTTP interface, with the database you pick:

```ini
CLICKHOUSE_HOST=127.0.0.1
CLICKHOUSE_PORT=8123
CLICKHOUSE_USERNAME=default
CLICKHOUSE_PASSWORD=
CLICKHOUSE_DATABASE=default
```

Check your package's documentation for the variable names it reads.

## Elasticsearch

The `elasticsearch` service runs **Elasticsearch** as a single-node cluster on
`127.0.0.1:9200`. Connect with any Elasticsearch client at
`http://127.0.0.1:9200`. Yerd installs no Laravel Scout driver or PHP client
for you, and Elasticsearch has no command-line client to put on your PATH.

```sh
yerd service available                        # the newest 9.x and the newest 8.19.x
yerd service install elasticsearch 9.6.0      # download, verify, install and start
curl -s http://127.0.0.1:9200/                # the node answers with its version
```

::: info Licensing: Elastic License 2.0, downloaded from Elastic
Elasticsearch is licensed by Elasticsearch B.V. under the
[Elastic License 2.0](https://www.elastic.co/licensing/elastic-license).
Yerd hosts and redistributes nothing for it: every install downloads Elastic's
official, unmodified tarball directly from Elastic's servers
(`artifacts-api.elastic.co` for the version list, `artifacts.elastic.co` for
the download), through Yerd's [outbound proxy](./corporate-networks) settings,
and checks it against the SHA-512 Elastic publishes beside it before unpacking
it. A tarball that fails the check stops the install. A one-line notice says so
when you install Elasticsearch: the CLI prints it for `install`,
`change-version`, `update` and `add`, the desktop app shows it in the **Add
service** dialog, and `yerd init` adds it to the apply output.
:::

### Versions {#elasticsearch-versions}

The version list offers **the newest published 9.x and the newest published
8.19.x**. Yerd reads Elastic's version list and checks that each candidate's
download is actually published for your platform before offering it, so a
version Elastic has announced but not yet uploaded is skipped in favour of the
one before it. Elastic publishes builds for **macOS on Apple silicon** and
**Linux on x86_64 and arm64** only; it stopped publishing builds for Intel
Macs, so Elasticsearch can't be installed on one.

On the CLI, `install`, `change-version` and `add` take an exact version from
`yerd service available`. In [`.yerd.toml`](./project-file), pin a major or the
8.19 line instead:

```toml
[services]
elasticsearch = "9"   # or "8.19"
```

The download is about **500-850 MB** depending on the version and platform,
each installed version takes about **950 MB**, and the install briefly needs
around **1.8 GB** free while the tarball and the unpacked copy both exist.

### Security {#elasticsearch-security}

::: danger Security is off
Yerd runs Elasticsearch with its security features turned off: plain HTTP, no
password and no TLS, bound to `127.0.0.1` only. Any program running on this
machine can read and change every index. Never forward or expose port `9200` (or the transport port) to a network, and
don't load production data or secrets into it.
:::

Turning security back on isn't supported: `yerd service set` refuses every
`xpack.security.` setting, and `yerd doctor` warns when `50-local.yml` sets one.

### Memory {#elasticsearch-memory}

Elasticsearch sizes its JVM heap at half of the machine's memory by default, so
Yerd caps it at **1 GiB** (`-Xms1g` and `-Xmx1g`), which comes to about
**1.5 GB** of memory in use. Machine learning is turned off, so no extra ML
processes start, and so is the GeoIP database downloader, so Elasticsearch
makes no outbound connections of its own.

To give it more heap, add your own file beside Yerd's in the Yerd config
directory's `jvm.options.d/` (`<state>/services/elasticsearch/config/jvm.options.d/`,
with `<state>` as in [Service configuration overrides](#service-configuration-overrides)),
for example `50-local.options`:

```text
-Xms2g
-Xmx2g
```

Elasticsearch reads the files there in name order and the later one wins, so
`50-local.options` beats Yerd's `10-yerd-heap.options`. Restart to apply:
`yerd service restart elasticsearch`. Yerd rewrites only its own file on each
start and never touches yours. Heap settings from `ES_JAVA_OPTS` in the
environment are ignored.

### Data and version changes {#elasticsearch-data}

Data lives in one directory per major version (`data-8` and `data-9` under
`<data>/services/elasticsearch/`). A newer 9.x patch or minor, such as 9.5 to
9.6, keeps the data: `yerd service update elasticsearch` offers it. Switching
between 8.19 and 9.x uses the other major's own data directory, which is empty
unless you have run that major before; the old major's indices stay on disk and
come back if you switch back, and the desktop app says so when you switch.
Elasticsearch refuses to open data written by a newer version, so Yerd refuses
to change to an older version on the same major (for example 9.6.0 to 9.5.9)
before stopping or installing anything: install a newer patch of that major, or
switch to the other major instead.

The node's own logs and temporary files sit beside its config in the state
directory, never inside the install, and `yerd service logs elasticsearch`
shows the node log. `yerd service uninstall elasticsearch <version>` keeps the
data directory; `--purge` deletes that major's data directory, and a purge of
the last installed version also removes the config directory (with its
keystore) and the logs.

### Configuration overrides {#elasticsearch-overrides}

Elasticsearch takes [configuration overrides](#service-configuration-overrides)
as `elasticsearch.yml` settings. For example, to stop Elasticsearch from making
indices read-only when your laptop's disk is nearly full:

```sh
yerd service set elasticsearch cluster.routing.allocation.disk.threshold_enabled false
yerd service restart elasticsearch
```

`yerd service set` renders into `conf.d/10-yerd.yml`, one `name: "value"`
line each, and your own hand edits go in `conf.d/50-local.yml`, where nested
YAML blocks work too. Elasticsearch has no include directive, so on every start
Yerd copies both files into the `elasticsearch.yml` it generates, after its own
settings. Each setting may appear only once across Yerd's settings,
`yerd service set` and `50-local.yml`: Elasticsearch refuses to start on a
duplicate key, and the service log says which one. So `50-local.yml` doesn't
override a `yerd service set` value the way it does for the other engines: to
move a setting into `50-local.yml`, first remove it with
`yerd service unset elasticsearch <name>` (or in the desktop app's **Config
overrides** card).

Yerd manages these settings, so `yerd service set` refuses them and
`yerd doctor` warns when `50-local.yml` sets one: `cluster.name`, `node.name`,
`path.data`, `path.logs`, `network.host`, `network.bind_host`,
`network.publish_host`, `http.host`, `http.bind_host`, `http.publish_host`,
`transport.host`, `transport.bind_host`, `transport.publish_host`,
`http.port`, `transport.port`, `discovery.type`, `discovery.seed_hosts`,
`cluster.initial_master_nodes`, `xpack.ml.enabled`,
`ingest.geoip.downloader.enabled`, every setting under `xpack.security.` and
`transport.profiles.`, and the list-item forms of these names, such as
`http.bind_host.0`.
`yerd doctor` reads `50-local.yml` line by line and doesn't check settings
written as nested YAML blocks.

## PostgreSQL: base and PostGIS (`full`) builds

PostgreSQL ships in **two flavours**, and you choose which one you install by its
version label. `full` is the PostGIS variant, appended to the version as a
`<version>-full` label:

| Label | What you get | Compressed size | License |
|---|---|---|---|
| `17` | The lean base build. | ≈ 6.5 MB | 100% PostgreSQL License (permissive) |
| `17-full` | The base plus **PostGIS** and its geospatial stack. | ≈ 60-64 MB | GPL-encumbered (see below) |

```sh
yerd service install postgres 17        # lean base
yerd service install postgres 17-full   # PostGIS build
```

Both show up as distinct installable versions in `yerd service available` and in
the desktop app's version picker. The build is downloaded once per install and
cached.

### What each build bundles

Both builds ship the standard contrib extensions - `pg_stat_statements`,
`pg_trgm`, `citext`, `unaccent`, `hstore`, `ltree`, `btree_gin`, `btree_gist`,
`fuzzystrmatch`, `tablefunc`, `intarray`, `cube`, `earthdistance`,
`postgres_fdw`, `dblink`, `pageinspect`, `amcheck`, `pgstattuple`,
`pg_buffercache` - plus **`pgvector`** (Linux and macOS).

The **`full`** build adds the geospatial and crypto stack on top:

- **PostGIS** with raster and topology: `postgis`, `postgis_raster`,
  `postgis_topology`, `postgis_tiger_geocoder`, `address_standardizer`.
- `pgcrypto`, `uuid-ossp`, `sslinfo`, and `xml2`.

### Base and `full` share one datadir - switch between them freely

`17` and `17-full` are separate *installs* but **share a single data directory**
(Postgres datadirs are pinned to the major version, and the `full` variant maps to
the same major). So you can install the base build, create databases, then switch
with `yerd service change-version postgres 17-full` (or back) **without losing your
data** - the databases carry across the switch.

One caveat: PostGIS objects created while running `full` need the PostGIS `.so` to
be *used*. The base build still starts against the shared datadir and your regular
tables are fine, but queries that touch PostGIS types or functions only work while
`full` is running - so enable `full` before you start using PostGIS.

Because both flavours share the datadir, `yerd service uninstall postgres <label>
--purge` is refused while the other flavour (or another version of that major) is
still installed, so its databases are never deleted from under it. Uninstall the
other one first, or uninstall without `--purge` to keep the data.

::: warning `full` is GPL-encumbered
The base build stays **100% PostgreSQL License** (permissive). The `full` build
bundles GPL/LGPL components - **PostGIS** is GPLv2 and **GEOS** is LGPL-2.1 (PROJ,
GDAL, json-c, and protobuf-c are permissive). Install `full` only if that
licensing suits your project. Each component's notice ships inside the downloaded
tarball (`LICENSE-postgis`, `LICENSE-geos`, `LICENSE-proj`, `LICENSE-gdal`, and
friends).
:::

Backup and restore are unchanged - both builds ship the same `pg_dump` /
`pg_restore` / `psql` tools, so [`yerd db backup` / `restore`](../reference/cli/db)
work identically. A dump that uses PostGIS objects only restores into a `full`
target, because those objects need the PostGIS `.so`.

## Windows and Redis licensing

[Windows service support is still on the roadmap](../developer/cross-platform)
alongside the rest of the Windows platform work. On macOS and Linux every
engine runs today (subject to a published build for your architecture).

## See also

- [Services CLI reference](../reference/cli/services), [Databases CLI reference](../reference/cli/db) and [S3 CLI reference](../reference/cli/s3)
- [PHP Versions](./php-versions) - the supervision model services share
- [Configuration Reference](../reference/configuration) - the `[services.<id>]` tables
- [yerd-services](../developer/crates/yerd-services) and [yerd-supervise](../developer/crates/yerd-supervise) - the crates behind this
