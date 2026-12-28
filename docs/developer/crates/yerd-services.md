# yerd-services

`yerd-services` owns Yerd's **local database and cache services**: installing
prebuilt service binaries, supervising one instance per engine, reporting their
live state, and performing SQL database administration (create / drop / list /
backup / restore / import / snapshots). It is the services counterpart to [`yerd-php`](./yerd-php) and
is structured the same way - every *decision* is pure and unit-testable; every
byte of I/O sits behind the [`yerd-supervise`](./yerd-supervise) trait seams.

The config-backed engines it models:

| Service | `id` | Display name | Kind | Default port | Server binary | Overrides |
|---|---|---|---|---|---|---|
| Redis | `redis` | `Redis (Valkey)` | Cache | 6379 | `valkey-server` | `RedisConf` |
| MySQL | `mysql` | `MySQL` | Database | 3306 | `mysqld` | `MyCnf` |
| MariaDB | `mariadb` | `MariaDB` | Database | 3306 | `mariadbd` | `MyCnf` |
| PostgreSQL | `postgres` | `PostgreSQL` | Database | 5432 | `postgres` | `PostgresConf` |

Two further types are supervised the same way but have **no config file**:
Meilisearch (`meilisearch`, `Search`) and Laravel Reverb (`reverb:<site>`,
`AppServer` - one instance per linked Laravel site, running against that site's
PHP rather than a downloaded binary). Both are argv/env driven, so both accept
no [configuration overrides](#configuration-overrides).

MongoDB (`mongodb`, `Document`, port 27017, server binary `mongod`) is
argv-driven too and accepts no overrides. It is the one engine whose builds do
not come from Yerd's own listing: its `release_source()` is
`ReleaseSource::MongoDbFeed`, and the pure [`mongodb.rs`](#mongodb-rs-mongodb-s-own-feeds-pure)
module reads MongoDB's downloads feeds instead. Its datadir is
`DatadirScope::ReleaseLine` (`data-<major>.<minor>`, for example `data-8.0`;
`data-<major>` for a label with no minor), one per release line, because mongod
only opens data whose `featureCompatibilityVersion` its own or the previous
release line wrote. Readiness is a TCP connect, and the
install bundles the official `mongosh` into the same `bin/` so the client-shim
machinery links it like any other engine's client. `ServiceKind::Document`
exists so it never claims the SQL `Database` surface (`as_database()` is `None`,
so `supports_databases` is false).

ClickHouse (`clickhouse`, `Database`, HTTP port 8123, server binary
`clickhouse`) also installs from upstream rather than Yerd's listing: its
`release_source()` is `ReleaseSource::ClickHouseReleases`, and the pure
[`clickhouse.rs`](#clickhouse-rs-clickhouse-s-github-releases-pure) module reads
ClickHouse's GitHub Releases. It is the one type that binds two ports:
`default_secondary_port()` returns `Some(9000)` for its native protocol port
(`None` for every other type), and the instance's `secondary_port` config key
overrides it. Its datadir is `DatadirScope::ReleaseLine` (`data-26.8`), like
MongoDB's, and readiness is a TCP connect on the HTTP port. It is
config-backed with the `ClickHouseXml` override dialect. `as_database()` returns
`SqlEngine::ClickHouse`, whose `client_binary()` is `clickhouse-client` (a
symlink to the multi-call binary the install creates, and the PATH shim) and
whose `dump_binary()` is `None`: its snapshots and backups are native `.zip`
archives (`SqlEngine::archive()` returns `ArchiveKind::NativeZip`, every other
engine `ArchiveKind::SqlDump`). `plan_launch` runs `clickhouse server` with the
watchdog off and passes the native port through the environment
(`YERD_CLICKHOUSE_TCP_PORT`, from `LaunchContext::secondary_port`), which the
rendered config reads with `from_env`, so `render_config` keeps the one-port
signature every engine shares. The backups `allowed_path` is written into the
config as escaped text from the `snapshots_root` argument of `render_config`,
because some ClickHouse builds do not escape `from_env` values.

Elasticsearch (`elasticsearch`, `Search`, port 9200, server binary
`elasticsearch`) installs from Elastic's own downloads: its `release_source()`
is `ReleaseSource::ElasticArtifacts`, and the pure
[`elasticsearch.rs`](#elasticsearch-rs-elastic-s-artifacts-pure) module reads
Elastic's artifacts API. Its datadir is `DatadirScope::Major` (`data-9`,
`data-8`), readiness is `ReadinessKind::ElasticsearchRoot` (`GET /` must answer
`200`), and it is config-backed with the `ElasticsearchYml` override dialect,
whose sidecars are copied into the rendered `elasticsearch.yml` because
Elasticsearch has no include directive. It is the one type whose
`uses_es_path_conf()` is true: its config path is
`{state}/services/elasticsearch/config/elasticsearch.yml`, and before each
start the manager lays out that directory as `ES_PATH_CONF` (`logs/` and `tmp/`
beside it, `jvm.options` and `log4j2.properties` copied from the install, and
`jvm.options.d/10-yerd-heap.options` with a 1 GiB heap), so the keystore and
logs never land in the install. `plan_launch` sets `ES_PATH_CONF` and
`ES_TMPDIR` and strips `ES_JAVA_HOME`, `ES_JAVA_OPTS` and `CLI_JAVA_OPTS`, so the
bundled JDK and the heap cap always apply. It has no client binary and carries
the `common-elasticsearch-license-notice` licence notice.

::: info Redis is served by Valkey
The "Redis" slot is filled by **Valkey** - the BSD-licensed fork - because Redis
7.4+ is SSPL/RSALv2 and not cleanly redistributable. It stays wire-compatible, so
clients are unaffected. The server binary is `valkey-server`; the user-facing
display name is `Redis (Valkey)`.
:::

::: info Crate metadata
`description`: *Local database / cache service supervision and version management
for Yerd.* `#![forbid(unsafe_code)]`. Internal deps:
[`yerd-platform`](./yerd-platform) (`PlatformDirs`, `PortBinder`),
[`yerd-supervise`](./yerd-supervise) (the trait seams + state machine). External:
`thiserror`, `async-trait`, `serde`, `serde_json`, `tokio`.
:::

See also the [Crates overview](../crates), [`yerd-supervise`](./yerd-supervise),
and the user-facing [Services guide](../../guide/services).

## Module map

```text
src/
├── lib.rs            # re-exports + a compile-time Send+'static guard
├── service.rs        # Service / ServiceKind - pure per-engine metadata
├── database.rs       # pure SQL-admin logic (name validation, quoting, argv)
├── config_render.rs  # pure config rendering (redis.conf / my.cnf / postgresql.conf)
├── release.rs        # pure artifact resolution from the hosted listing
├── mongodb.rs        # pure MongoDB feed parsing, build choice, SHA-256 check
├── clickhouse.rs     # pure ClickHouse GitHub Releases parsing, line selection, asset choice
├── elasticsearch.rs  # pure Elastic artifacts parsing, probe order, URLs, SHA-512 check, ES_PATH_CONF layout
├── version.rs        # version labels + on-disk path layout; discover_installed
├── port.rs           # candidate_ports - free-port selection for a new instance
├── health.rs         # readiness probes (Redis PING, MySQL/Postgres handshake)
├── manager.rs        # ServiceManager - the I/O driver that runs the state machine
└── error.rs          # ServiceError
```

Pure modules: `service`, `database`, `config_render`, `release`, `mongodb`, `clickhouse`, `elasticsearch`, plus the path
builders in `version` and `error`. I/O lives in `manager` (spawning, fs, ports),
`health` (sockets), and `version::discover_installed`.

[Browse the source on GitHub.](https://github.com/forjedio/yerd)

## `service.rs` - pure engine metadata

`Service` (`Redis`, `MySql`, `MariaDb`, `Postgres`) and `ServiceKind` (`Cache`,
`Database`) are compile-time facts about each engine - no I/O. `Service::ALL` is
the canonical 4-element iteration order. Beyond the table at the top of this page,
each `Service` exposes:

| Method | Redis | MySql | MariaDb | Postgres |
|---|---|---|---|---|
| `client_binary()` | `None` | `mysql` | `mariadb` | `psql` |
| `dump_binary()` | `None` | `mysqldump` | `mariadb-dump` | `pg_dump` |
| `needs_init()` | false | true | true | true |
| `init_binary()` | `None` | `mysqld --initialize-insecure` | `mariadb-install-db` | `initdb` |
| `kind()` | `Cache` | `Database` | `Database` | `Database` |
| `datadir_pinned_to_major()` | false | false | false | **true** |

MySQL and MariaDB share port 3306, so only one can run on it at a time
(the config layer allows a per-instance override). PostgreSQL pins its data
directory to its major version (`data-<major>`) and refuses to start against a
datadir written by a different major.

## `database.rs` - the SQL-admin security boundary (pure)

All database administration logic is pure and **constructs SQL that cannot be
injected**. The daemon's [`db_admin`](../binaries/yerdd) edge calls these
functions and passes the result to the engine's client as a single argv element -
never through a shell.

- **`validate_db_name(name)`** - strict allowlist: non-empty, ≤ 63 chars (the
  lowest engine cap), first char an ASCII letter or `_`, the rest
  `[A-Za-z0-9_]`. Returns `DbNameError` (`Empty`, `TooLong`, `BadStart`,
  `BadChar(char)`). This policy applies only to databases Yerd creates.
- **`validate_existing_db_name(name)`** - accepts engine-created names selected
  for drop, backup, restore, import, or snapshots, including whitespace,
  punctuation, Unicode, and quoting characters. It rejects only empty strings and
  embedded NUL characters. A restore or import that has to create a missing
  database still applies `validate_db_name` to it.
- **`is_system_database(service, name)`** - case-insensitive guard. MySQL/MariaDB:
  `information_schema`, `performance_schema`, `mysql`, `sys`; Postgres: `postgres`,
  `template0`, `template1`; ClickHouse: `system`, `information_schema`. System
  databases cannot be dropped, restored over (restore drops and recreates its
  target), or imported into.
- **`is_protected_database(service, name)`** - databases that are listed but can
  never be dropped or restored into: ClickHouse's `default` (exact match), and
  nothing for the other engines.
- **`quote_ident(service, name)`** - backticks for MySQL/MariaDB, double-quotes
  for Postgres (each doubling the quote char).
- **`create_sql` / `drop_sql` / `list_sql`** - per-engine statements. Postgres
  drop uses `DROP DATABASE <ident> WITH (FORCE);` (PG13+); Postgres list queries
  `pg_database WHERE datistemplate = false`. List queries return hexadecimal
  UTF-8 so line breaks and surrounding whitespace in names survive client output.
- **`native_backup_sql` / `native_restore_sql`** - ClickHouse's
  `BACKUP DATABASE <db> AS yerd_db TO File('<path>')` and
  `RESTORE DATABASE yerd_db AS <target> FROM File('<path>')`. Every archive
  stores its database as `NATIVE_ARCHIVE_DB` (`yerd_db`), so any Yerd archive
  restores into any target name. `None` for a non-UTF-8 path.
- **`client_args` / `dump_args` / `restore_args`** - build the argv for the
  interactive client / dump tool (`dump_args` and `restore_args` are `None` for
  ClickHouse, which has no dump tool). MySQL & MariaDB connect over the local **Unix
  socket** as a passwordless `root`; Postgres connects over **TCP loopback** as
  `postgres`. Restore reuses the *client* binary (replaying SQL on stdin), not the
  dump binary.
- **`parse_db_list(service, stdout)`** - decodes hexadecimal names, filters system
  DBs, sorts, and deduplicates without altering database names.
- **`format_for_path(path)` / `check_source_format(expected, head)`** - pick
  `SqlFileFormat::{Plain, Gzip}` from a `.gz` extension, and check a source file's
  first bytes against it (gzip magic `1f 8b`) so a mis-named file is refused
  before a restore drops anything (`SourceFormatError`). `looks_like_sql_text`
  then checks the first 8 KiB of decoded content: no NUL byte and no archive or
  compression magic, and not empty or all whitespace unless the caller allows it
  (only a replacing restore refuses such a file).

## `snapshot.rs` - database snapshot names, ids and retention (pure)

Snapshot files live at `<data>/snapshots/<service>/<db segment>/<id><ext>`, and the file
name is the only metadata. `ArchiveKind` picks the extension: `SqlDump`
(`.sql.gz`, a gzip SQL dump) for the engines with a dump tool, `NativeZip`
(`.zip`, a native `BACKUP` archive) for ClickHouse. `snapshot_file_name` and
`parse_snapshot_file` take the kind, so a directory's other-kind archives never
match, and `is_leftover` recognises what an interrupted job leaves behind (SQL
`.yerd-part` files, `.yerd-part.zip` archives, `.yerd-transfer-*.zip` staging
copies and ClickHouse's `.lock` files). `snapshot_id` / `format_stamp` build the id
(`YYYYMMDDTHHMMSSmmmZ` UTC from Unix milliseconds the daemon passes in, plus
`-<name>`; `SnapshotEntry::created_at` stays in seconds),
`validate_snapshot_name` enforces `[A-Za-z0-9_-]{1,64}` starting alphanumeric,
`db_dir_segment` / `snapshot_dir` make the database name a safe path segment
that stays unique on case- and normalisation-insensitive filesystems (names of
only `[a-z0-9_]` as is, any other name `x-` plus the lowercase hex of its UTF-8
bytes, or `h-` plus the hex SHA-256 when that would exceed 255 bytes; an empty
name is refused),
`parse_snapshot_file` / `parse_snapshot_id` reject anything that isn't a valid
finished snapshot (so `.yerd-part` files and traversal ids never match),
`sort_newest_first` orders entries, and `prune_victims(entries, keep, protect)`
picks the unnamed snapshots beyond the keep-count (named ones, and every id in
`protect`, are never returned: the snapshot just taken, or a restore's safety
snapshot and the snapshot being restored; protected ones still count toward
`keep`).
`format_utc_display` renders the CLI's CREATED column. Errors are
`SnapshotError`.

## `config_render.rs` - pure config rendering

One renderer per engine, all returning text the caller writes to disk (no I/O
here):

- **`render_redis_conf`** - loopback bind, `protected-mode`, `daemonize no`, no
  password (local-dev posture).
- **`render_my_cnf`** - one `[mysqld]` renderer for both MySQL and MariaDB: bind
  `127.0.0.1`, `skip-name-resolve`, a Unix socket, and a pid-file.
- **`render_postgresql_conf`** - `listen_addresses = '127.0.0.1'` and
  **`unix_socket_directories = ''`** (Postgres uses TCP loopback only; the macOS
  `sun_path` limit rules out a socket here), with hba/ident pinned to the datadir.
- **`render_clickhouse_config`** - XML starting with the `<clickhouse>` root
  (ClickHouse reads a `.conf` file as YAML otherwise): `listen_host` 127.0.0.1,
  the HTTP port, the native port and backups `allowed_path` from the
  environment, the data and log paths, a 2 GiB `max_server_memory_usage` with
  smaller mark, index-mark and uncompressed caches, crash reports off, and the
  passwordless `default` user inline, limited to loopback. The MySQL,
  PostgreSQL, interserver, HTTPS, gRPC and Prometheus listeners are never
  opened.
- **`render_elasticsearch_yml`** - a single-node cluster on `127.0.0.1` with
  the HTTP port, an ephemeral transport port, quoted data and log paths, and
  security, machine learning and the GeoIP downloader off. Every key it writes
  is reserved in the `ElasticsearchYml` dialect, because Elasticsearch refuses
  to start on a duplicate key.

`render_include_lines(dialect, confd_dir)` renders the include line(s) the
manager appends to each rendered config so the engine reads the
[override sidecars](#configuration-overrides) *after* Yerd's own settings. Each
dialect gets its native form: `!includedir` for `MyCnf` and `include_dir` for
`PostgresConf` (both read a directory in name order), while `RedisConf` has no
directory form at all, so both files are named explicitly with `50-local` last -
the order is what carries the precedence. `ClickHouseXml` renders nothing:
ClickHouse merges every `conf.d/*.xml` beside its main config by itself, in
name order, and a line after `</clickhouse>` would break the XML.
`ElasticsearchYml` renders nothing either: for a dialect whose
`inlines_sidecars` is true, the manager appends
`render_inlined_sidecars(managed, local)` instead, which copies `10-yerd.yml`
and then `50-local.yml` into the rendered file under a marker comment each.

::: warning `!includedir` has no quoting syntax
Unlike an option *value*, MySQL's `!includedir` directive cannot be quoted, so
the path is emitted raw. A real `mysqld` parses a spaced macOS state path
(`~/Library/Application Support/yerd/...`) that way, which is what makes this
safe; the other two dialects quote exactly as their values do. There are table
tests pinning all three against a spaced path.
:::

## Configuration overrides

An override-capable engine gets a `conf.d/` directory beside its rendered
config, holding two files:

| File | Written by | Rewritten? |
|---|---|---|
| `10-yerd.<ext>` | Yerd, from `[services.<id>.overrides]` | every start |
| `50-local.<ext>` | the user | **never** - created once from a stub |

`Service::override_capability() -> Option<OverrideDialect>` is the capability
descriptor, and its one body delegates to
[`yerd_core::service_directives::dialect_for`](./yerd-core#service-directives),
which the CLI and `yerd-config` also call - so no service type can declare a
capability that disagrees with theirs. `Some` reads as "accepts overrides", and
the dialect determines the line form, the file extension, and the include
directive alike. It surfaces on the wire as
[`ServiceStatus::supports_overrides`](../ipc-protocol#status-doctor-payloads).

Every override-capable engine sets `capture_output_to_log: true` in its launch
plan, including the ones that log to their own file via rendered config. An
invalid directive is reported while the option file is *still being parsed* -
before `mysqld` opens its configured `log-error`, or Valkey its `logfile` - so
without capture that complaint would land on the daemon's inherited stderr and
reach no file at all. The manager and the engine then both append to the same
path, so neither truncates the other's lines. A test asserts the invariant
directly: `override_capable_engines_capture_output_to_the_instance_log`.

## `release.rs` - artifact resolution (pure)

Yerd hosts its **own** multi-platform service distribution (the
`forjedio/yerd-services` build matrix) with a `services.json` listing
(`LISTING_SCHEMA = 1`). `SERVICES_BASE_URL` points at that GitHub release. The
pure functions here resolve a `(service, version, os, arch)` request against a
fetched listing body:

| Function | Purpose |
| --- | --- |
| `resolve_from_listing(...)` | Finds the build for an exact version, returning an `Artifact { service, version, url }`. Errors `VersionUnavailable` / `ListingParse` / `UnsupportedListingSchema`. |
| `available_versions(...)` | Every version published for the platform (infallible; empty on parse error). Feeds the GUI dropdown and `yerd service available`. |
| `artifact_url` / `listing_url` / `platform_token` | URL construction. |
| `current_os_arch()` | Resolves the host `(Os, Arch)`; errors on Windows / 32-bit. |

The daemon performs the actual HTTPS download (via the `Downloader` seam) and
hands the bytes back; integrity rests on HTTPS to the host (there is no separate
checksum sidecar for service builds).

### Release sources

Every `ServiceDefinition` names where its builds come from with
`release_source()`. The default, `ReleaseSource::YerdListing`, is the
`services.json` path above. `ReleaseSource::MongoDbFeed` (MongoDB only) sends
the daemon's version listing and install to `bin/yerdd/src/mongodb_install.rs`,
which uses the pure functions in `mongodb.rs`. `ReleaseSource::ClickHouseReleases`
(ClickHouse only) does the same through `bin/yerdd/src/clickhouse_install.rs`
and `clickhouse.rs`, and `ReleaseSource::ElasticArtifacts` (Elasticsearch only)
through `bin/yerdd/src/elasticsearch_install.rs` and `elasticsearch.rs`. A
definition can also carry a `license_notice_id()`: the `yerd-i18n` message id
of a licence notice (MongoDB's SSPL line, `common-mongodb-license-notice`, and
Elasticsearch's Elastic License 2.0 line,
`common-elasticsearch-license-notice`). The CLI, the GUI Add
Service dialog (via `AddableServiceType.license_notice`) and the `.yerd.toml`
apply job render it in the user's language and show it before an install.

## `mongodb.rs` - MongoDB's own feeds (pure)

Yerd hosts nothing for MongoDB. Versions come from MongoDB's downloads feed
(`MONGODB_FEED_URL`, `current.json`: the newest patch of each release line) and
the shell from the `mongosh` feed (`MONGOSH_FEED_URL`). The daemon fetches the
feeds and archives through `network::downloader`, reads `os-release`, and
unpacks; this module only parses and decides:

| Function | Purpose |
| --- | --- |
| `parse_os_release(text)` | `ID`, `ID_LIKE` and `VERSION_ID`, lowercased, from an `os-release` body. |
| `server_versions(feed, host)` | Production releases with a community build for `host`, ascending. Empty on a malformed feed. |
| `resolve_server(feed, version, host)` | The archive URL, SHA-256 and kind for an exact version. Errors `ListingParse` / `VersionUnavailable`. |
| `shell_candidates(feed, host)` | Stable `mongosh` archives, newest first: a zip on macOS, the self-contained (non `-openssl`) tarball on Linux. The installer takes the first of up to three whose digest matches, because the feed has shipped a wrong digest for its newest release. |
| `strip_archive_root` / `keep_server_member` / `keep_shell_member` | Map archive members under the install root, dropping `mongos` and `install_compass`. |
| `verify_sha256(bytes, want, what)` | Errors `ServiceError::Integrity` on a mismatch. |

Build choice: macOS takes the `base` `macos` build for the host arch. Linux takes
the `targeted` build for the distro family found by `ID`, then `ID_LIKE`
(Ubuntu, Debian, RHEL and rebuilds, Amazon Linux, SUSE), with RHEL hosts using
the highest `rhel{M}{d}` not above their minor. When the host has no build of
its own, the fallback is the lowest `ubuntuNNNN` at or above `ubuntu2204`, but
only where it can run: an unrecognised distro (or no `os-release`), Ubuntu
22.04 or later, Debian 12 or later (or Debian testing/unstable, which have no
`VERSION_ID`), and Ubuntu or Debian derivatives found through `ID_LIKE` (their
`VERSION_ID` is their own numbering). The RHEL family, Amazon Linux, SUSE and
older Ubuntu or Debian releases never fall back, so a release line without
their build is not listed and resolves `VersionUnavailable`. Enterprise and subscription
editions are never picked, and an entry is only eligible when it carries a
SHA-256 and its URL is on `SERVER_ARCHIVE_PREFIX` (or `SHELL_ARCHIVE_PREFIX`
for the shell), so a feed entry can never point an install at another host.

## `clickhouse.rs` - ClickHouse's GitHub Releases (pure)

Yerd hosts nothing for ClickHouse. The daemon reads one page of the upstream
releases API (`RELEASES_URL`, page 1 with `per_page=100`, which spans the last
few weeks and so holds every live release line) through `network::downloader`,
caches the parsed releases for 15 minutes with a stale fallback and one
single-flight refill, and downloads the asset; this module only parses and
decides:

| Function | Purpose |
| --- | --- |
| `parse_releases(body)` | The releases Yerd can offer: tags `v<a>.<b>.<c>.<d>-lts` or `-stable` (drafts, prereleases and other tags skipped), each with only its verifiable host assets. Errors `ListingParse`. |
| `pick(release, os, arch)` | The host build: `clickhouse-macos-aarch64` / `clickhouse-macos` (bare binaries, `ArtifactKind::Binary`) or `clickhouse-common-static-<version>-{amd64,arm64}.tgz` (`ArtifactKind::TarGz`). |
| `offered_versions(releases, os, arch)` | Every LTS line plus the newest stable line among releases with a host build, newest patch each, ascending. |
| `resolve(releases, version, os, arch)` | The `ClickHouseDownload` (URL, SHA-256, kind) for an exact version on an offered line, so a patch a stale picker still shows installs after a newer one appears. Errors `VersionUnavailable`. |
| `binary_member(member)` | Whether a tarball member is `<root>/usr/bin/clickhouse`; every other member is skipped. |

An asset is only kept when its URL is under `DOWNLOAD_PREFIX` and it carries a
`sha256:` digest of 64 hex characters, so a release entry can never point an
install at another host or an unverifiable file. The installer checks the
download against that digest (`ServiceError::Integrity` on a mismatch). On
macOS it then runs the bare binary once in a scratch directory, behind a
`Primer` trait, so it unpacks itself before placement. It places it as
`bin/clickhouse` with a `bin/clickhouse-client` symlink beside it.

## `elasticsearch.rs` - Elastic's artifacts (pure)

Yerd hosts nothing for Elasticsearch. The daemon reads Elastic's version list
(`VERSIONS_URL`), probes each candidate's `.sha512` beside its tarball under
`DOWNLOAD_BASE` through `network::downloader`, and downloads and unpacks the
tarball; this module only parses and decides:

| Function | Purpose |
| --- | --- |
| `platform(os, arch)` | Elastic's platform suffix: `darwin-aarch64`, `linux-x86_64` or `linux-aarch64`. `None` on Intel macOS, which has no build. |
| `parse_versions(body)` | The plain `major.minor.patch` entries of the artifacts API's `versions` array (snapshots dropped). Errors `ListingParse`. |
| `is_numeric_triple(v)` / `is_offered_line(v)` | A plain `major.minor.patch` (no `-SNAPSHOT`), and whether it belongs to an offered line (9.x or 8.19). |
| `probe_order(versions)` | The 9.x group and the 8.19 group, each newest first and capped at `PROBE_LIMIT` (3), so a version listed before it is uploaded is skipped in favour of the one before it. |
| `tarball_name` / `tarball_url` / `sha512_url` | The download for a version and platform. |
| `parse_sha512(body)` / `verify_sha512_hex(got, want)` | Read the `<hex>  <file>` sidecar and compare a computed digest (`ServiceError::Integrity` on a mismatch). |
| `logs_dir` / `tmp_dir` | The `ES_PATH_CONF` siblings, derived from the instance log path. |

## `version.rs` - layout & discovery

`ServiceVersion` is an opaque, validated version label (services don't share PHP's
major.minor shape). Labels may carry a **variant suffix** after a hyphen -
Postgres publishes both a lean base (`17`) and a PostGIS `17-full` under the same
service. The label is treated as opaque end to end: `release.rs` reads each
`version` string straight from the `services.json` listing (it never splits a
filename), so a hyphen in the label is safe by construction. Ordering
compares component-by-component and ranks a **plain** build above a suffixed one
at the same number (`"17.10" > "17.10-full"`), so `full` is never mistaken for the
"latest" build when resolving the newest version. `ServiceVersion::major()` ignores
the variant suffix (it splits on the first `.` or `-`), so a base and any variant of
the same major **share one datadir** (`data-<major>`) - which is what lets a
`change-version` between base and `full` preserve databases. For a variant install,
`manager.rs` also probes the install tree for `proj.db` / `gdalvrt.xsd` and, when
found, exports `PROJ_DATA` / `GDAL_DATA` into the postmaster environment (base
installs get neither) - what lets `PostGIS` `ST_Transform` / raster reprojection
resolve their runtime data. The on-disk layout under `PlatformDirs`:

```text
{data}/services/<id>/<version>/bin/<server_binary>   # the install (per version/label)
{data}/services/<id>/data                  (data-<major> for Postgres and Elasticsearch, data-<major>.<minor> for MongoDB and ClickHouse) # datadir
{state}/services/<id>/<id>.conf            # rendered config
{state}/services/<id>/<id>.log             # captured stdout/stderr
{state}/services/<id>/conf.d/10-yerd.<ext> # rendered overrides (rewritten every start)
{state}/services/<id>/conf.d/50-local.<ext> # hand edits (created once, never rewritten)
{runtime}/services/<id>/<id>.sock          # Unix socket (MySQL/MariaDB)
```

The `conf.d/` pair exists only for override-capable engines, and the rendered
config ends with the engine's native include directive pointing at it, so both
files are read after Yerd's own settings.

`discover_installed(&PlatformDirs)` scans for version directories that contain a
real server binary; the daemon calls it at startup.

## `health.rs` - readiness probes

`ReadinessProbe` (service-aware) and `ServiceProbes` (the production dispatcher)
implement [`yerd-supervise`](./yerd-supervise)'s address-only `HealthProbe`. A
bare TCP accept is not enough during datadir init, so each probe requires a real
protocol response:

- **`RedisProbe`** - sends `PING`, expects `+PONG`.
- **`MySqlProbe`** - reads the initial handshake packet (first byte `0x0a`
  greeting or `0xff` ERR). MariaDB reuses this probe (same wire protocol).
- **`PostgresProbe`** - sends a startup message, accepts an `R` (auth) or `E`
  (error) reply tag.
- **`ElasticsearchProbe`** - sends `GET /` and requires a `200` status line
  (`ReadinessKind::ElasticsearchRoot`), sharing the HTTP helper with the
  versitygw probe.

## `manager.rs` - the `ServiceManager` driver

`ServiceManager<S, C, P>` is generic over the `ProcessSpawner`, `Clock`, and
`ReadinessProbe` seams, and always drives the state machine under
`SupervisorPolicy::database()`. It holds one `Instance` per `Service` in a
`BTreeMap` (deterministic shutdown order).

| Method | Behaviour |
| --- | --- |
| `ensure(service, version, port)` | Idempotent. Fast path returns the cached `Listen` if already running; otherwise runs one-time datadir init (staging dir + atomic rename), pre-flights the port via `PortBinder` (→ `PortInUse`), renders + writes the config, and drives the supervisor to `Running`. |
| `restart` / `stop` | Drive the supervisor through a stop (then re-`ensure` for restart). |
| `shutdown()` | Stops every instance in `BTreeMap` order. |
| `snapshots()` | Read-only `ServiceSnapshot { service, version, state, pid, listen }` per instance. |

`ServiceRunState` is `Running` or `Failed` (the daemon fills in `Stopped` for an
engine with no live instance). Per-engine specifics live in `build_cmd` (Redis
`valkey-server <config>`; MySQL/MariaDB `--defaults-file=<config>`; Postgres
`-D <datadir> -c config_file=<config>`) and `stop_protocol` (Postgres →
`MasterInterrupt`, all others → `GroupTerm`).

## How the daemon wires it in

[`yerdd`](../binaries/yerdd) instantiates
`ServiceManager<TokioProcessSpawner, SystemClock, ServiceProbes>` and exposes the
crate over IPC:

- **`bin/yerdd/src/services.rs`** handles `ListServices`, `AvailableServices`
  (downloads the listing on demand), `InstallService` (download + unpack, then
  start), `ChangeServiceVersion` (install → restart → remove old,
  keeping the datadir), `UninstallService` (optional `--purge` deletes data, refused with
  `DatadirShared` while another installed version uses the same datadir),
  `StartService` / `StopService` (start or stop now and
  leave the `enabled` flag as it is; a missing entry is created with it on the
  first time any setting is saved, unless the operation sets it explicitly, as
  `SetServiceAutostart` does. Boot auto-start honours `enabled`, set with `SetServiceAutostart`), `RestartService`,
  `SetServicePort` (its `secondary` flag sets a type's second port, ClickHouse's
  native port, instead), and `ServiceLogs`. The per-service status reports
  `supports_databases` from `ServiceKind`.
- **`bin/yerdd/src/db_admin.rs`** is the I/O edge for database administration. It
  requires a *running* SQL engine with a client binary present, passes the pure
  SQL as a single argv element (no shell), streams `BackupDatabase` to a temp
  sibling and atomically renames it (never truncating the target), gzip-compressing
  when the path ends in `.gz`. `RestoreDatabase` drops and recreates the target
  (creating a missing one) and streams the file, gunzipped when it ends in `.gz`,
  into the client's stdin. `ImportDatabase`, `CreateDbSnapshot` and
  `RestoreDbSnapshot` run the same dump and replay core as `JobRegistry` jobs
  with byte progress and cancel; snapshot directories are created `0700`. A
  replacing restore (`RestoreDatabase` with `replace`, or `RestoreDbSnapshot`)
  first dumps an existing target into an unnamed safety snapshot (next
  millisecond on an id clash, a few times at most) unless `skip_snapshot`; a
  failure or cancel there removes the part file and drops nothing. Create
  uses the portable name allowlist; drop/backup/restore/import use exact existing
  names after empty/NUL checks.
  For a `NativeZip` engine (ClickHouse) it branches into
  **`bin/yerdd/src/db_native.rs`** only where archive bytes are produced or
  consumed: `BACKUP`/`RESTORE` run through the client, a user file is copied
  into the server's allowed backups path (the engine's snapshot directory)
  before a restore, and a backup is written there and copied out. `import` and
  Adminer are refused for it, and `is_protected_database` blocks drop and
  restore-into. Engine errors are classified into
  typed `ErrorCode`s (`AlreadyExists` / `NotFound` / `Internal`).

See [IPC Protocol](../ipc-protocol) for the full service/database message set.

## Error model

`ServiceError` (`#[non_exhaustive]`, not `Clone + Eq` - it wraps `io::Error` and
`PlatformError`) pins the failure surface: `Unsupported`, `VersionNotInstalled`,
`DiscoveryIo`, `Init`, `Spawn`, `ConfigWrite`, `HealthCheckTimedOut`,
`PermanentFailure`, `PortInUse`, `Bind`, `Kill`, `VersionUnavailable`,
`UnsupportedPlatform`, `ListingParse`, `UnsupportedListingSchema`,
`Download(DownloadError)`, `Extract`, `Integrity` (a downloaded archive's
SHA-256 doesn't match the one its feed published; MongoDB and ClickHouse only), `Credentials`,
and `DatadirShared` (a purge refused because another installed version still
uses the same datadir).

::: tip Engine availability is a distribution question, not a code one
All four engines are implemented end-to-end - supervision, init, config rendering,
health probing, and (for the SQL engines) database administration. Whether a given
engine/version installs depends only on whether a prebuilt build is published in
the hosted `services.json` listing for your platform. An unpublished build surfaces
as `VersionUnavailable` rather than a missing feature.
:::
