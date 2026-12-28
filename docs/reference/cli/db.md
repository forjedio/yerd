# Databases

The `yerd db` commands manage the databases *inside* a running SQL service. They
apply to the SQL engines - `mysql`, `mariadb`, and `postgres` - and to
`clickhouse`, which supports every command except `import` (see
[ClickHouse](#clickhouse)). (Redis is a cache and has no SQL databases.) To install, start, or stop the engines
themselves, see [Services](./services).

::: tip The engine must be running
Every `yerd db` command connects to a live server, so the target service must be
installed and started first (`yerd service start <svc>`). Database operations need
no elevation - they connect over the local socket / loopback as a passwordless
local-dev superuser.
:::

## Commands

| Command | Description |
| --- | --- |
| `yerd db list <SVC>` | List the databases in the service (system databases are filtered out). |
| `yerd db create <SVC> <NAME>` | Create a new database. |
| `yerd db drop <SVC> <NAME> [--yes]` | Drop a database (irreversible). |
| `yerd db backup <SVC> <NAME> <FILE>` | Dump a database to a `.sql` file, or a gzip-compressed one when `<FILE>` ends in `.gz`. |
| `yerd db restore <SVC> <NAME> <FILE> [--yes] [--no-snapshot]` | Replace a database with a `.sql` or `.sql.gz` file: save a snapshot of its current state, drop it, recreate it, then replay the file. |
| `yerd db import <SVC> <NAME> <FILE>` | Import a `.sql` or `.sql.gz` file into a database, creating the database when it is missing. |
| `yerd db snapshot create <SVC> <NAME> [SNAPSHOT_NAME]` | Take a gzip snapshot of a database, optionally named. |
| `yerd db snapshot list <SVC> <NAME>` | List a database's snapshots, newest first. |
| `yerd db snapshot restore <SVC> <NAME> <ID> [--yes] [--no-snapshot]` | Replace a database with one of its snapshots, saving a snapshot of its current state first. |
| `yerd db snapshot delete <SVC> <NAME> <ID> [--yes]` | Delete one snapshot. |
| `yerd db snapshot keep <COUNT>` | Set how many unnamed snapshots to keep per database. |

```sh
yerd db create mysql my_app
yerd db list mysql
yerd db backup mysql my_app ./my_app.sql.gz
yerd db restore mysql my_app ./my_app.sql.gz
yerd db snapshot create mysql my_app before-upgrade
yerd db drop mysql my_app
```

`drop` and `snapshot delete` can't be undone, so like `restore` they ask for confirmation first: on a terminal they prompt on stderr and only continue when you answer `yes`; without a terminal (scripts, CI) they refuse unless you pass `--yes` (`-y`).

## Database names

`create` uses Yerd's portable naming policy. The daemon validates the name before
building SQL. A newly created name must:

- be non-empty and at most **63 characters** (the lowest limit across the engines);
- start with an ASCII letter or underscore (`_`);
- contain only letters, digits, and underscores.

For `drop`, `backup`, `restore`, `import`, and `snapshot`, the name identifies a
database that usually already exists. Those operations accept engine-valid names exactly as listed, including
whitespace, punctuation, Unicode, quotes, backticks, periods, and leading hyphens.
Only empty names and names containing NUL are rejected. SQL identifiers are quoted
and escaped per engine, and backup/restore names are passed directly as one process
argument without a shell. When `restore`, `import`, or `snapshot restore` has to
create a database that doesn't exist yet, the new name must pass the creation
rules above.

::: warning System databases are protected
Engine-internal databases (`mysql`, `information_schema`, `performance_schema`,
`sys`, `postgres`, `template0`, `template1`, and ClickHouse's `system` and
`information_schema` / `INFORMATION_SCHEMA`) are filtered from `db list` and
cannot be dropped, restored over, or imported into. ClickHouse's `default`
database is listed but likewise can't be dropped or restored over. ClickHouse
names ending in `__yerd_old` are reserved for restores and refused for `create`
and `restore`.
:::

## Backup & restore

`backup` runs the engine's dump tool (`mysqldump`, `mariadb-dump`, or `pg_dump`)
and writes SQL. The output is streamed to a temporary file next to the
destination and atomically renamed into place, so a failed dump never truncates an
existing file. A relative `<FILE>` resolves against the current directory.

When `<FILE>` ends in `.gz` the dump is gzip-compressed as it is written;
any other name gets plain SQL.

`restore` **replaces** the database: it drops it, creates it again empty, then
replays the file through the engine's interactive client (`mysql`, `mariadb`, or
`psql`). The result is exactly what the file contains. A missing database is
simply created. A source ending in `.gz` is decompressed on the fly; the file is
checked against its extension, and its start must be SQL text, before anything is
dropped, so a mis-named, empty or binary file is refused without touching the
database. This check is a heuristic on the start of the file: it catches those
mistakes but doesn't prove the file is valid SQL. Invalid SQL later in the file
still makes the replay fail after the database has been dropped, and the error
then carries a warning that the database may be partially restored.

Because restore is destructive, it asks for confirmation:

- On a terminal it prompts (on stderr, so `--json` output stays clean) and only
  continues when you answer `yes`.
- Without a terminal (scripts, CI) it refuses unless you pass `--yes` (`-y`).

```sh
# round-trip a database
yerd db backup postgres shop ./shop-$(date +%F).sql.gz
yerd db restore postgres shop ./shop-2026-12-09.sql.gz --yes
```

Before it drops an existing database, `restore` saves its current state as an
unnamed [snapshot](#snapshots), so a restore from the wrong file can be undone
with `yerd db snapshot restore`: it is the newest unnamed snapshot in
`yerd db snapshot list`, and a restore that fails after taking it names it in the
error. If the snapshot can't be taken, the restore stops before anything is dropped and says
that nothing was changed. A missing database has nothing to save, so no snapshot
is taken. Pass `--no-snapshot` to skip it, for example for a large database you
have already backed up.

Dropping and recreating uses the server's defaults for the new database, so
database-level settings that differ from them (a MySQL default charset or
collation, a Postgres owner or encoding) are not carried over. Table-level
settings in the dump are.

## Import

`import` loads a `.sql` or `.sql.gz` file into a database. Yerd never drops the
database itself: a missing database is created first, and an existing one is
imported into as it is. The file's own statements still run, though, so any
`DROP` or `CREATE` it contains (such as mysqldump's `DROP TABLE IF EXISTS`)
replaces those tables.

```sh
yerd db import mysql shop ./shop-from-production.sql.gz
```

Import runs as a job: it prints progress (bytes read of the file's size) and can
be cancelled with Ctrl-C (a second Ctrl-C exits without waiting for the cancel to
finish). A cancelled or failed import may leave the database partly imported.

## Snapshots

A snapshot is a gzip-compressed dump that Yerd stores and tracks for you, so you
can save a database's state before a risky migration and roll back to it later.

```sh
yerd db snapshot create mysql shop                  # unnamed
yerd db snapshot create mysql shop before-upgrade   # named
yerd db snapshot list mysql shop
yerd db snapshot restore mysql shop 20261209T143005123Z-before-upgrade
yerd db snapshot delete mysql shop 20261209T143005123Z
yerd db snapshot keep 20
```

- **Ids.** A snapshot's id is its UTC creation time with milliseconds,
  `YYYYMMDDTHHMMSSmmmZ`, followed by `-<name>` when it has a name. `snapshot
  list` shows the id, the name, the creation time (UTC) and the compressed size.
  Two snapshots of the same database in the same millisecond are refused.
- **Names.** Optional; 1 to 64 characters of letters, digits, `-` and `_`,
  starting with a letter or digit.
- **Storage.** Snapshots live under the Yerd data directory, at
  `<data>/snapshots/<service>/<database>/<id>.sql.gz` (`<data>` is
  `~/Library/Application Support/io.yerd.Yerd` on macOS and
  `~/.local/share/yerd` on Linux). A database name made only of lowercase
  letters, digits and `_` is used as the folder name as is; any other name is
  stored as `x-` followed by the hex of its UTF-8 bytes (`App` becomes
  `x-417070`), or, when that would be longer than 255 bytes, as `h-` followed
  by the hex SHA-256 of the name. So names differing only in case never share a
  folder on a case-insensitive disk. The directories are private to your user.
  Deleting a database's last snapshot also removes its folder once the folder is
  empty. Any empty database folder that is left is removed the next time the
  daemon starts.
  Each file is an ordinary gzip SQL dump, so you can also restore it by hand
  (`gunzip -c <file> | mysql <db>`).
- **Retention.** After each successful `snapshot create`, and after the safety
  snapshot a restore takes, the oldest *unnamed* snapshots of that database
  beyond the keep-count are deleted. Safety snapshots are unnamed, so they count
  toward the keep-count. Named snapshots are never pruned, and neither is the
  snapshot being restored, even when it is the oldest. The keep-count is one global setting, `10` by default, set
  with `yerd db snapshot keep <COUNT>` (1 or more) or from the desktop app, and
  stored as [`db_snapshot_keep`](../configuration#db-snapshot-keep). A new value
  takes effect at the next snapshot.
- **Restore** works like `yerd db restore`: the current state is saved as an
  unnamed snapshot (skip it with `--no-snapshot`), then the database is
  dropped, recreated and replayed, and the same confirmation and `--yes` rules
  apply. System databases can't be restored over. You can snapshot a system
  database, though.
- **Jobs.** `snapshot create` and `snapshot restore` run as jobs with progress and
  Ctrl-C to cancel. A cancelled create leaves no file behind. A restore
  cancelled while it saves the safety snapshot leaves no file behind and the
  database untouched; one cancelled or failed later may leave the database partly
  restored, and the snapshot itself is untouched so you can run the restore
  again.

In the desktop app, open a database's `···` menu on the Databases card and choose
**Snapshots…** to take, restore and delete snapshots and change the keep-count.

## ClickHouse

ClickHouse has no dump tool, so its snapshots, backups and restores use
ClickHouse's own `BACKUP` and `RESTORE`, and every archive is a `.zip` file
rather than SQL:

```sh
yerd db create clickhouse app
yerd db list clickhouse                     # app and default
yerd db snapshot create clickhouse app before-upgrade
yerd db backup clickhouse app ./app.zip
yerd db restore clickhouse app2 ./app.zip   # restores under a new name
```

- **Archives.** Snapshots are stored as
  `<data>/snapshots/clickhouse/<database>/<id>.zip`. `backup` writes a `.zip`
  file, and `restore` reads one. Any archive Yerd wrote restores into any
  database name, so you can restore a backup as a copy under a new name.
  Archives made outside Yerd (with your own `BACKUP` statement, for example)
  aren't supported.
- **Restore** saves a snapshot of the database's current state, with the same
  confirmation, `--yes` and `--no-snapshot` rules as the SQL engines, then
  renames the database to `<name>__yerd_old`, restores the archive under the
  real name and drops the old copy. If ClickHouse refuses the archive or the
  restore fails, Yerd drops the partial copy and renames the old database back.
  If that rename fails (for example because a database named `<name>` exists
  again), the old database stays as `<name>__yerd_old` and the error names it. A
  restore refuses to reuse an existing `<name>`, so a database that already
  exists under that name when the restore creates it is left alone, but one that
  another client creates in the brief moment between a failed restore and Yerd's
  cleanup can still be dropped: don't create `<name>` while it is being
  restored. A snapshot restore (from the desktop app or
  `yerd db snapshot restore`) runs as a job, and if dropping `<name>__yerd_old`
  fails, the job log warns. A restore from a file (**Restore from file…** in the
  desktop app or `yerd db restore`) has no job log: it still reports success and
  the failure only appears in the daemon log, so after a restore from a file,
  check the database list (or `yerd db list`) for a leftover `<name>__yerd_old`.
  An existing `<name>__yerd_old` (a cancelled restore names it in its warning)
  makes the next restore of `<name>` fail before any snapshot is saved; `backup`
  it if you need its data, then `drop` it before retrying. A database whose
  engine can't be renamed (such as `Memory`) can't be restored over; nothing is
  changed.
- **`default`** is listed, and you can snapshot it or back it up, but it can't
  be dropped or restored over. `system`, `information_schema` and
  `INFORMATION_SCHEMA` are hidden. Names ending in `__yerd_old` are refused for
  `create` and `restore`; a leftover one is listed and can be dropped.
- **No import.** `import` is refused: there are no `.sql` dumps for ClickHouse.

See [ClickHouse](../../guide/services#clickhouse-databases) in the Services
guide.

## See also

- [Services](./services) - installing and supervising the engines
- [Services & Databases guide](../../guide/services) - the full model
- [yerd-services](../../developer/crates/yerd-services) - `database.rs`, the pure SQL-admin boundary
