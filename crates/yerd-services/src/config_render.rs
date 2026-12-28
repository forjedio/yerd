//! Pure rendering of service config files.
//!
//! No I/O - each function takes the resolved values and returns the file body as
//! a string. The manager writes it. Covers Redis/Valkey (`redis.conf`), `MySQL` and
//! `MariaDB` (`my.cnf`), `PostgreSQL` (`postgresql.conf`), `ClickHouse`
//! (`clickhouse.conf`, XML) and Elasticsearch (`elasticsearch.yml`), plus the
//! include line(s) that pull in the user's override sidecar files
//! ([`render_include_lines`]) or, for Elasticsearch, the sidecars copied in
//! whole ([`render_inlined_sidecars`]).

use std::path::Path;

use yerd_core::service_directives::{file_ext, xml_escape, yaml_quote, OverrideDialect};

/// The environment variable `ClickHouse` reads its native TCP port from
/// (`<tcp_port from_env="..."/>` in [`render_clickhouse_config`]).
pub const CLICKHOUSE_TCP_PORT_ENV: &str = "YERD_CLICKHOUSE_TCP_PORT";

/// Render a Redis/Valkey config: loopback-only, no password, foreground.
///
/// Key invariants:
/// - `bind 127.0.0.1` + `protected-mode yes` → reachable only from localhost.
/// - **`daemonize no`** → the process stays in the foreground as the supervised
///   master (the supervisor treats an exit of the spawned process as a crash; a
///   daemonizing server would be mis-detected as crashed and respawned, racing a
///   still-running instance).
/// - no `requirepass` → empty/no password, as specified.
#[must_use]
pub fn render_redis_conf(port: u16, datadir: &Path, logfile: &Path) -> String {
    let dir = quote_conf_path(datadir);
    let log = quote_conf_path(logfile);
    format!(
        "# Managed by Yerd — do not edit by hand.\n\
         # Local development cache (Valkey, Redis-compatible).\n\
         bind 127.0.0.1\n\
         protected-mode yes\n\
         port {port}\n\
         daemonize no\n\
         dir {dir}\n\
         logfile {log}\n\
         appendonly no\n\
         save \"\"\n"
    )
}

/// Double-quote a path for a Redis/Valkey config value, escaping `\` and `"`
/// (the only metacharacters its double-quoted-string parser honours). The same
/// double-quoted-value form is accepted by `MySQL`/`MariaDB` option files.
fn quote_conf_path(p: &Path) -> String {
    let s = p.display().to_string();
    let escaped = s.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

/// Render a `MySQL` / `MariaDB` option file: loopback-only, no password.
///
/// One renderer serves both engines - `mariadbd` reads the `[mysqld]` group as
/// well as `[mariadbd]`. Key invariants:
/// - `bind-address = 127.0.0.1` + `skip-name-resolve` → reachable only from
///   localhost.
/// - The empty root password is set by `mysqld --initialize-insecure` at init
///   time, so there is no password directive here.
/// - `init-file` points at the bootstrap SQL from [`render_my_bootstrap_sql`],
///   run on every start, which makes passwordless `root` reachable over TCP
///   loopback (`--initialize-insecure` creates only the socket-matching
///   `root@localhost`, so without this a TCP client on `127.0.0.1` is rejected
///   with `[1130] Host '127.0.0.1' is not allowed`).
/// - The server runs in the foreground (no `--daemonize`); see [`crate::manager`].
/// - `pid-file` lives inside the datadir, whose parent `--initialize` creates,
///   so its directory always exists at start.
/// - `log-error` names the same instance log the manager attaches the child's
///   stderr to. Both open it in append mode, and the stderr capture is what
///   catches an option-file error raised before this directive takes effect.
#[must_use]
pub fn render_my_cnf(
    port: u16,
    datadir: &Path,
    socket: &Path,
    log_path: &Path,
    init_file: &Path,
) -> String {
    let dir = quote_conf_path(datadir);
    let sock = quote_conf_path(socket);
    let log = quote_conf_path(log_path);
    let pid = quote_conf_path(&datadir.join("mysqld.pid"));
    let init = quote_conf_path(init_file);
    format!(
        "# Managed by Yerd — do not edit by hand.\n\
         # Local development database (MySQL / MariaDB).\n\
         [mysqld]\n\
         bind-address = 127.0.0.1\n\
         skip-name-resolve\n\
         port = {port}\n\
         datadir = {dir}\n\
         socket = {sock}\n\
         pid-file = {pid}\n\
         log-error = {log}\n\
         init-file = {init}\n"
    )
}

/// Render the `MySQL`/`MariaDB` bootstrap SQL the server runs on every start (via
/// the `init-file` directive - see [`render_my_cnf`]).
///
/// It makes the passwordless `root` account reachable over **TCP loopback** so
/// apps using `DB_HOST=127.0.0.1` (Laravel's default) connect out of the box.
/// `mysqld --initialize-insecure` creates only `root@localhost`, which - under
/// `skip-name-resolve` - matches the Unix socket but not a TCP client presenting
/// the literal host `127.0.0.1`; that mismatch is the `[1130]` rejection.
///
/// Invariants that keep this safe to run on every start:
/// - Every statement is **idempotent**: `CREATE USER IF NOT EXISTS` is a no-op
///   when the account exists (so it never clobbers `MariaDB`'s own `root@127.0.0.1`,
///   which `mariadb-install-db` already creates), and `GRANT` simply re-asserts
///   the privileges.
/// - **Any statement error aborts server startup** (the `init-file` runs on
///   every normal start, not just init), so every statement must be safe to
///   re-run - hence the `IF NOT EXISTS` guards and re-assertable `GRANT`s. The
///   reader is `;`-delimited and folds the leading `--` comments into the first
///   statement (the lexer then strips them); statements are kept one-per-line
///   here for legibility, not because the reader requires it.
/// - Only the IPv4 loopback host `127.0.0.1` gets an account, matching the
///   `bind-address = 127.0.0.1` listener (the server never accepts IPv6
///   loopback, so a `root@::1` account would be dead privileged surface).
#[must_use]
pub fn render_my_bootstrap_sql() -> &'static str {
    "-- Managed by Yerd — do not edit by hand.\n\
     -- Make passwordless root reachable over TCP loopback (apps use DB_HOST=127.0.0.1).\n\
     CREATE USER IF NOT EXISTS 'root'@'127.0.0.1' IDENTIFIED BY '';\n\
     GRANT ALL PRIVILEGES ON *.* TO 'root'@'127.0.0.1' WITH GRANT OPTION;\n"
}

/// Render a `postgresql.conf`: loopback TCP only, no Unix socket, no password.
///
/// Key invariants:
/// - `listen_addresses = '127.0.0.1'` → reachable only from localhost.
/// - **`unix_socket_directories = ''`** → no Unix socket at all; clients and the
///   readiness probe use TCP loopback. This avoids both creating a socket
///   directory and the macOS ~104-byte `sun_path` limit (the per-user state path
///   is long).
/// - `logging_collector = off` → Postgres logs to stderr, which the manager
///   redirects to the log file (so `yerd service logs postgres` works).
/// - **`hba_file` / `ident_file` are pinned to the datadir** that `initdb`
///   populated with `--auth=trust`, so passwordless loopback auth holds even
///   though this config file lives outside the datadir (`-c config_file=`).
///   `data_directory` itself comes from the `-D` command-line flag.
///
/// `preload_libraries` become a single `shared_preload_libraries` line, in the
/// given order (the caller lists `TimescaleDB` first, per upstream guidance), and
/// only when the slice is non-empty - a preload entry naming a library the
/// install does not ship makes the postmaster fail to start. The manager probes
/// the install tree and passes the resolved list; this file is regenerated in
/// full on every start (the whole config is Yerd-owned via `-c config_file=`),
/// so the line never duplicates or accumulates.
#[must_use]
pub fn render_postgresql_conf(port: u16, datadir: &Path, preload_libraries: &[&str]) -> String {
    let hba = quote_pg_string(&datadir.join("pg_hba.conf").display().to_string());
    let ident = quote_pg_string(&datadir.join("pg_ident.conf").display().to_string());
    let preload = render_preload_line(preload_libraries);
    format!(
        "# Managed by Yerd — do not edit by hand.\n\
         # Local development database (PostgreSQL).\n\
         listen_addresses = '127.0.0.1'\n\
         port = {port}\n\
         unix_socket_directories = ''\n\
         logging_collector = off\n\
         {preload}\
         hba_file = {hba}\n\
         ident_file = {ident}\n"
    )
}

/// The `shared_preload_libraries` line for the given libraries (comma-joined,
/// order preserved), or the empty string when there are none so no line is
/// emitted at all.
fn render_preload_line(libraries: &[&str]) -> String {
    if libraries.is_empty() {
        return String::new();
    }
    let value = quote_pg_string(&libraries.join(","));
    format!("shared_preload_libraries = {value}\n")
}

/// Single-quote a string for a `postgresql.conf` value, escaping embedded single
/// quotes by doubling them (the form Postgres' config parser expects).
fn quote_pg_string(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// Render a `ClickHouse` server config: loopback only, HTTP and native TCP
/// ports, no other listeners, a memory cap and smaller caches, and the default
/// user inline.
///
/// Key invariants:
/// - The file is named `clickhouse.conf`, which `ClickHouse` reads as YAML unless
///   its first non-blank character is `<`, so the body starts with the root tag.
/// - The native port comes from the environment ([`CLICKHOUSE_TCP_PORT_ENV`])
///   through `from_env`, so this keeps the one-port render signature every
///   engine shares; the launch plan sets it.
/// - The backups `allowed_path` is `snapshots_root` written as escaped body
///   text, not through `from_env`: builds differ on whether a substituted value
///   is escaped, and a path may hold `&` or `<`.
/// - The `mysql`, `postgresql`, `interserver`, `https`, `grpc` and
///   `prometheus` listeners are never opened: they come only from `ClickHouse`'s
///   embedded default config, which a config file replaces.
/// - With neither `users_config` nor `user_directories` set, `ClickHouse` reads
///   `<users>`, `<profiles>` and `<quotas>` from this main file. They follow
///   upstream's `embedded.xml`, with the passwordless `default` user limited to
///   loopback.
/// - Crash reports are switched off, keeping the server off the network.
/// - Query-level settings (`max_memory_usage`) belong under
///   `<profiles><default>`: at the top level the server refuses to start.
#[must_use]
pub fn render_clickhouse_config(
    http_port: u16,
    datadir: &Path,
    log_path: &Path,
    snapshots_root: &Path,
) -> String {
    let dir = |sub: &str| {
        let mut path = datadir.join(sub).display().to_string();
        if !path.ends_with('/') {
            path.push('/');
        }
        xml_escape(&path)
    };
    let path = dir("");
    let tmp = dir("tmp");
    let user_files = dir("user_files");
    let format_schemas = dir("format_schemas");
    let log = xml_escape(&log_path.display().to_string());
    let mut backups = snapshots_root.display().to_string();
    if !backups.ends_with('/') {
        backups.push('/');
    }
    let backups = xml_escape(&backups);
    format!(
        "<clickhouse>\n\
         \x20   <!-- Managed by Yerd: regenerated on every start; do not edit by hand. -->\n\
         \x20   <listen_host>127.0.0.1</listen_host>\n\
         \x20   <http_port>{http_port}</http_port>\n\
         \x20   <tcp_port from_env=\"{CLICKHOUSE_TCP_PORT_ENV}\"/>\n\
         \x20   <backups>\n\
         \x20       <allowed_path>{backups}</allowed_path>\n\
         \x20   </backups>\n\
         \x20   <path>{path}</path>\n\
         \x20   <tmp_path>{tmp}</tmp_path>\n\
         \x20   <user_files_path>{user_files}</user_files_path>\n\
         \x20   <format_schema_path>{format_schemas}</format_schema_path>\n\
         \x20   <logger>\n\
         \x20       <level>information</level>\n\
         \x20       <log>{log}</log>\n\
         \x20       <console>false</console>\n\
         \x20   </logger>\n\
         \x20   <max_server_memory_usage>2147483648</max_server_memory_usage>\n\
         \x20   <mark_cache_size>268435456</mark_cache_size>\n\
         \x20   <index_mark_cache_size>67108864</index_mark_cache_size>\n\
         \x20   <uncompressed_cache_size>16777216</uncompressed_cache_size>\n\
         \x20   <send_crash_reports>\n\
         \x20       <enabled>false</enabled>\n\
         \x20   </send_crash_reports>\n\
         \x20   <users>\n\
         \x20       <default>\n\
         \x20           <password></password>\n\
         \x20           <networks>\n\
         \x20               <ip>::1</ip>\n\
         \x20               <ip>127.0.0.1</ip>\n\
         \x20           </networks>\n\
         \x20           <profile>default</profile>\n\
         \x20           <quota>default</quota>\n\
         \x20           <access_management>1</access_management>\n\
         \x20           <named_collection_control>1</named_collection_control>\n\
         \x20       </default>\n\
         \x20   </users>\n\
         \x20   <profiles>\n\
         \x20       <default/>\n\
         \x20   </profiles>\n\
         \x20   <quotas>\n\
         \x20       <default/>\n\
         \x20   </quotas>\n\
         </clickhouse>\n"
    )
}

/// Render the include line(s) the manager appends to a service's Yerd-owned
/// config so the engine reads the override sidecar files in `confd_dir` after
/// Yerd's own settings.
///
/// Each dialect gets its native form:
/// - `MyCnf`: `!includedir`, which reads every `*.cnf` in the directory in name
///   order. The directive has **no quoting syntax** (unlike option *values*, cf.
///   [`quote_conf_path`]), so the path is emitted raw; a real `mysqld` parses a
///   spaced macOS state path that way, which is why this is safe.
/// - `PostgresConf`: `include_dir`, whose value is an ordinary quoted string and
///   which also reads its directory in name order.
/// - `RedisConf`: no directory form exists, so both files are named explicitly.
///   The order carries the precedence: `50-local` is read last and wins.
/// - `ClickHouseXml`: nothing. `ClickHouse` merges every `conf.d/*.xml` beside its
///   main config by itself, in name order, and text appended after the closing
///   `</clickhouse>` would break the XML.
/// - `ElasticsearchYml`: nothing. There is no include directive for
///   Elasticsearch; see [`render_inlined_sidecars`].
#[must_use]
pub fn render_include_lines(dialect: OverrideDialect, confd_dir: &Path) -> String {
    match dialect {
        OverrideDialect::MyCnf => format!("!includedir {}\n", confd_dir.display()),
        OverrideDialect::PostgresConf => {
            let dir = quote_pg_string(&confd_dir.display().to_string());
            format!("include_dir {dir}\n")
        }
        OverrideDialect::RedisConf => {
            let ext = file_ext(dialect);
            let managed = quote_conf_path(&confd_dir.join(format!("10-yerd.{ext}")));
            let local = quote_conf_path(&confd_dir.join(format!("50-local.{ext}")));
            format!("include {managed}\ninclude {local}\n")
        }
        OverrideDialect::ClickHouseXml | OverrideDialect::ElasticsearchYml => String::new(),
    }
}

/// Render the two override sidecars for copying into a config that has no
/// include directive (`elasticsearch.yml`): a marker naming each source, then
/// the managed `10-yerd` body and the user's `50-local` text, in that order,
/// each newline-terminated. The copied managed header says edits go in
/// `50-local.yml` beside "this file", so its marker says which file that is.
///
/// YAML document markers (`---`, `...`) are dropped: appended after Yerd's own
/// settings they would start a second document, which Elasticsearch refuses.
#[must_use]
pub fn render_inlined_sidecars(managed: &str, local: &str) -> String {
    let mut out = String::from(
        "# copied from conf.d/10-yerd.yml (yerd service set); \"this file\" below means that file\n",
    );
    push_terminated(&mut out, &without_document_markers(managed));
    out.push_str("# copied from conf.d/50-local.yml (your edits)\n");
    push_terminated(&mut out, &without_document_markers(local));
    out
}

fn without_document_markers(text: &str) -> String {
    text.split_inclusive('\n')
        .filter(|line| !is_document_marker(line))
        .collect()
}

fn is_document_marker(line: &str) -> bool {
    ["---", "..."].iter().any(|marker| {
        line.strip_prefix(marker).is_some_and(|rest| {
            let rest = rest.trim_start();
            rest.is_empty() || rest.starts_with('#')
        })
    })
}

fn push_terminated(out: &mut String, text: &str) {
    out.push_str(text);
    if !text.is_empty() && !text.ends_with('\n') {
        out.push('\n');
    }
}

/// Render Yerd's own `elasticsearch.yml` settings, which the manager writes
/// before the inlined sidecars.
///
/// Every key here is reserved for `ElasticsearchYml`, because Elasticsearch
/// refuses to start on a duplicate flat key:
/// - `cluster.name` / `node.name`: a fixed local name, so logs read the same
///   on every machine.
/// - `path.data` / `path.logs`: Yerd's datadir and the state dir's `logs/`,
///   quoted because the macOS data dir has a space.
/// - `network.host: "127.0.0.1"`: loopback only; `transport.port: 0` gives the
///   node-to-node layer an ephemeral loopback port, so it never clashes.
/// - `discovery.type: "single-node"`: the node elects itself and never looks
///   for peers.
/// - `xpack.security.enabled: false`: plain HTTP, no password (loopback only).
/// - `xpack.ml.enabled: false`: no ML native processes.
/// - `ingest.geoip.downloader.enabled: false`: the only outbound traffic a
///   stock node makes, and the JVM ignores proxy environment variables.
#[must_use]
pub fn render_elasticsearch_yml(port: u16, datadir: &Path, logs_dir: &Path) -> String {
    let data = yaml_quote(&datadir.display().to_string());
    let logs = yaml_quote(&logs_dir.display().to_string());
    format!(
        "# Managed by Yerd: regenerated on every start; do not edit by hand.\n\
         # Set overrides with `yerd service set elasticsearch <key> <value>`, or\n\
         # put your own settings in conf.d/50-local.yml.\n\
         cluster.name: \"yerd\"\n\
         node.name: \"yerd\"\n\
         path.data: {data}\n\
         path.logs: {logs}\n\
         network.host: \"127.0.0.1\"\n\
         http.port: {port}\n\
         transport.port: 0\n\
         discovery.type: \"single-node\"\n\
         xpack.security.enabled: false\n\
         xpack.ml.enabled: false\n\
         ingest.geoip.downloader.enabled: false\n"
    )
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn redis_conf_is_loopback_only_and_foreground() {
        let conf = render_redis_conf(
            6379,
            &PathBuf::from("/data/redis"),
            &PathBuf::from("/log/redis.log"),
        );
        assert!(conf.contains("bind 127.0.0.1"));
        assert!(!conf.contains("0.0.0.0"));
        assert!(conf.contains("protected-mode yes"));
        assert!(conf.contains("daemonize no"), "must run in foreground");
        assert!(!conf.contains("requirepass"), "no password");
        assert!(conf.contains("port 6379"));
        assert!(conf.contains("dir \"/data/redis\""));
        assert!(conf.contains("logfile \"/log/redis.log\""));
    }

    #[test]
    fn redis_conf_quotes_paths_with_spaces() {
        let conf = render_redis_conf(
            6379,
            &PathBuf::from("/Users/a b/Library/Application Support/yerd"),
            &PathBuf::from("/Users/a b/log.log"),
        );
        assert!(
            conf.contains("dir \"/Users/a b/Library/Application Support/yerd\""),
            "spaced path must be quoted intact: {conf}"
        );
    }

    #[test]
    fn redis_conf_honours_custom_port() {
        let conf = render_redis_conf(6380, &PathBuf::from("/d"), &PathBuf::from("/l.log"));
        assert!(conf.contains("port 6380"));
    }

    #[test]
    fn my_cnf_is_loopback_only_no_password() {
        let conf = render_my_cnf(
            3306,
            &PathBuf::from("/data/mysql"),
            &PathBuf::from("/run/mysql.sock"),
            &PathBuf::from("/log/mysql.log"),
            &PathBuf::from("/cfg/mysql-init.sql"),
        );
        assert!(conf.contains("[mysqld]"));
        assert!(conf.contains("bind-address = 127.0.0.1"));
        assert!(!conf.contains("0.0.0.0"));
        assert!(conf.contains("port = 3306"));
        assert!(conf.contains("datadir = \"/data/mysql\""));
        assert!(conf.contains("socket = \"/run/mysql.sock\""));
        assert!(conf.contains("log-error = \"/log/mysql.log\""));
        assert!(conf.contains("pid-file = \"/data/mysql/mysqld.pid\""));
        assert!(conf.contains("init-file = \"/cfg/mysql-init.sql\""));
        assert!(!conf.to_lowercase().contains("password"));
    }

    #[test]
    fn my_cnf_quotes_paths_with_spaces() {
        let conf = render_my_cnf(
            3306,
            &PathBuf::from("/Users/a b/Library/Application Support/yerd/data"),
            &PathBuf::from("/run/u/mysql.sock"),
            &PathBuf::from("/Users/a b/log.log"),
            &PathBuf::from("/Users/a b/mysql-init.sql"),
        );
        assert!(
            conf.contains("datadir = \"/Users/a b/Library/Application Support/yerd/data\""),
            "spaced datadir must be quoted intact: {conf}"
        );
        assert!(
            conf.contains("init-file = \"/Users/a b/mysql-init.sql\""),
            "spaced init-file path must be quoted intact: {conf}"
        );
    }

    #[test]
    fn my_bootstrap_sql_grants_passwordless_root_over_tcp_loopback() {
        let sql = render_my_bootstrap_sql();
        assert!(sql.contains("CREATE USER IF NOT EXISTS 'root'@'127.0.0.1' IDENTIFIED BY '';"));
        assert!(
            sql.contains("GRANT ALL PRIVILEGES ON *.* TO 'root'@'127.0.0.1' WITH GRANT OPTION;")
        );
        assert!(
            !sql.contains("::1"),
            "no IPv6-loopback account (listener is IPv4-only)"
        );
        for line in sql.lines() {
            if line.trim_start().starts_with("CREATE USER") {
                assert!(line.contains("IF NOT EXISTS"), "non-idempotent: {line}");
            }
        }
        for line in sql.lines() {
            let t = line.trim();
            if t.is_empty() || t.starts_with("--") {
                continue;
            }
            assert!(
                t.ends_with(';'),
                "statement not single-line/terminated: {line}"
            );
        }
    }

    #[test]
    fn postgresql_conf_is_loopback_tcp_only() {
        let conf = render_postgresql_conf(5432, &PathBuf::from("/data/pg/data-17"), &[]);
        assert!(conf.contains("listen_addresses = '127.0.0.1'"));
        assert!(!conf.contains("0.0.0.0"));
        assert!(conf.contains("port = 5432"));
        assert!(conf.contains("unix_socket_directories = ''"));
        assert!(conf.contains("logging_collector = off"));
        assert!(conf.contains("hba_file = '/data/pg/data-17/pg_hba.conf'"));
        assert!(conf.contains("ident_file = '/data/pg/data-17/pg_ident.conf'"));
    }

    #[test]
    fn postgresql_conf_escapes_single_quotes_in_paths() {
        let conf = render_postgresql_conf(5432, &PathBuf::from("/data/o'brien/data-17"), &[]);
        assert!(
            conf.contains("hba_file = '/data/o''brien/data-17/pg_hba.conf'"),
            "single quote must be doubled: {conf}"
        );
    }

    #[test]
    fn postgresql_conf_omits_preload_line_when_no_libraries() {
        let conf = render_postgresql_conf(5432, &PathBuf::from("/data/pg/data-17"), &[]);
        assert!(
            !conf.contains("shared_preload_libraries"),
            "base install must get no preload line: {conf}"
        );
    }

    #[test]
    fn postgresql_conf_emits_preload_line_when_libraries_present() {
        let conf =
            render_postgresql_conf(5432, &PathBuf::from("/data/pg/data-17"), &["timescaledb"]);
        assert!(
            conf.contains("shared_preload_libraries = 'timescaledb'"),
            "preload line must be present and quoted: {conf}"
        );
    }

    #[test]
    fn postgresql_conf_joins_preload_libraries_in_order() {
        let conf = render_postgresql_conf(
            5432,
            &PathBuf::from("/data/pg/data-17"),
            &["timescaledb", "pg_stat_statements"],
        );
        assert!(
            conf.contains("shared_preload_libraries = 'timescaledb,pg_stat_statements'"),
            "libraries must be comma-joined in order: {conf}"
        );
    }

    #[test]
    fn clickhouse_config_is_xml_loopback_only_with_users_inline() {
        let conf = render_clickhouse_config(
            8123,
            &PathBuf::from("/Users/a b/Library/Application Support/yerd/data-26.8"),
            &PathBuf::from("/logs/clickhouse & co.log"),
            &PathBuf::from("/Users/a b/R&D <x>/snapshots/clickhouse"),
        );
        assert!(conf.trim_start().starts_with('<'), "{conf}");
        let present = [
            "<listen_host>127.0.0.1</listen_host>",
            "<http_port>8123</http_port>",
            "<tcp_port from_env=\"YERD_CLICKHOUSE_TCP_PORT\"/>",
            "<allowed_path>/Users/a b/R&amp;D &lt;x&gt;/snapshots/clickhouse/</allowed_path>",
            "<path>/Users/a b/Library/Application Support/yerd/data-26.8/</path>",
            "<tmp_path>/Users/a b/Library/Application Support/yerd/data-26.8/tmp/</tmp_path>",
            "<user_files_path>/Users/a b/Library/Application Support/yerd/data-26.8/user_files/</user_files_path>",
            "<format_schema_path>/Users/a b/Library/Application Support/yerd/data-26.8/format_schemas/</format_schema_path>",
            "<log>/logs/clickhouse &amp; co.log</log>",
            "<console>false</console>",
            "<max_server_memory_usage>2147483648</max_server_memory_usage>",
            "<mark_cache_size>268435456</mark_cache_size>",
            "<index_mark_cache_size>67108864</index_mark_cache_size>",
            "<uncompressed_cache_size>16777216</uncompressed_cache_size>",
            "<enabled>false</enabled>",
            "<users>",
            "<profiles>",
            "<quotas>",
            "<ip>127.0.0.1</ip>",
            "<ip>::1</ip>",
        ];
        for fragment in present {
            assert!(conf.contains(fragment), "missing {fragment}: {conf}");
        }
        let absent = [
            "user_directories",
            "users_config",
            "mysql_port",
            "postgresql_port",
            "interserver_http_port",
            "https_port",
            "grpc_port",
            "prometheus",
            "errorlog",
            "::/0",
            "0.0.0.0",
            "YERD_CLICKHOUSE_BACKUPS_DIR",
        ];
        for fragment in absent {
            assert!(!conf.contains(fragment), "unexpected {fragment}: {conf}");
        }
        assert_eq!(CLICKHOUSE_TCP_PORT_ENV, "YERD_CLICKHOUSE_TCP_PORT");
    }

    #[test]
    fn include_lines_use_each_dialect_native_directive() {
        let confd = PathBuf::from("/s/services/mysql/conf.d");
        assert_eq!(
            render_include_lines(OverrideDialect::MyCnf, &confd),
            "!includedir /s/services/mysql/conf.d\n"
        );
        assert_eq!(
            render_include_lines(OverrideDialect::PostgresConf, &confd),
            "include_dir '/s/services/mysql/conf.d'\n"
        );
        assert_eq!(
            render_include_lines(OverrideDialect::ClickHouseXml, &confd),
            ""
        );
        assert_eq!(
            render_include_lines(OverrideDialect::ElasticsearchYml, &confd),
            ""
        );
    }

    #[test]
    fn inlined_sidecars_keep_managed_then_local_order() {
        const MANAGED_MARK: &str = "# copied from conf.d/10-yerd.yml (yerd service set); \"this file\" below means that file\n";
        const LOCAL_MARK: &str = "# copied from conf.d/50-local.yml (your edits)\n";
        let cases: &[(&str, &str, String)] = &[
            ("", "", format!("{MANAGED_MARK}{LOCAL_MARK}")),
            (
                "a: \"1\"\n",
                "b: 2",
                format!("{MANAGED_MARK}a: \"1\"\n{LOCAL_MARK}b: 2\n"),
            ),
            (
                "a: \"1\"",
                "b: 2\n",
                format!("{MANAGED_MARK}a: \"1\"\n{LOCAL_MARK}b: 2\n"),
            ),
        ];
        for (managed, local, want) in cases {
            assert_eq!(
                render_inlined_sidecars(managed, local),
                *want,
                "{managed:?} {local:?}"
            );
        }
    }

    #[test]
    fn inlined_sidecars_drop_yaml_document_markers() {
        let local = "---\nindices.memory.index_buffer_size: 20%\n--- # second doc\nnode.attr.tag: a\n...\n...  \n";
        let managed = "# header\n---\nthread_pool.write.queue_size: \"500\"\n";
        let out = render_inlined_sidecars(managed, local);
        for line in out.lines() {
            assert!(!is_document_marker(line), "{line:?} in {out}");
        }
        for key in [
            "indices.memory.index_buffer_size: 20%",
            "node.attr.tag: a",
            "thread_pool.write.queue_size: \"500\"",
            "# header",
        ] {
            assert!(out.contains(key), "{key} missing from {out}");
        }
    }

    #[test]
    fn document_marker_detection() {
        let cases: &[(&str, bool)] = &[
            ("---", true),
            ("---\n", true),
            ("...\n", true),
            ("---   \n", true),
            ("--- # doc\n", true),
            ("... #end", true),
            ("----\n", false),
            ("--- a: 1\n", false),
            ("...x\n", false),
            ("  ---\n", false),
            ("a: ---\n", false),
        ];
        for (line, want) in cases {
            assert_eq!(is_document_marker(line), *want, "{line:?}");
        }
    }

    #[test]
    fn elasticsearch_yml_is_loopback_single_node_and_quotes_paths() {
        let yml = render_elasticsearch_yml(
            9201,
            &PathBuf::from(
                "/Users/a b/Library/Application Support/yerd/services/elasticsearch/data-9",
            ),
            &PathBuf::from(
                "/Users/a b/Library/Application Support/yerd/services/elasticsearch/lo\"gs",
            ),
        );
        let present = [
            "http.port: 9201\n",
            "path.data: \"/Users/a b/Library/Application Support/yerd/services/elasticsearch/data-9\"\n",
            "path.logs: \"/Users/a b/Library/Application Support/yerd/services/elasticsearch/lo\\\"gs\"\n",
            "network.host: \"127.0.0.1\"\n",
            "transport.port: 0\n",
            "discovery.type: \"single-node\"\n",
            "xpack.security.enabled: false\n",
            "xpack.ml.enabled: false\n",
            "ingest.geoip.downloader.enabled: false\n",
        ];
        for fragment in present {
            assert!(yml.contains(fragment), "missing {fragment}: {yml}");
        }
        assert!(!yml.contains("0.0.0.0"), "{yml}");
    }

    #[test]
    fn elasticsearch_yml_escapes_line_breaks_in_paths() {
        let yml = render_elasticsearch_yml(
            9200,
            &PathBuf::from("/d\nata\tx"),
            &PathBuf::from("/lo\r\ngs"),
        );
        assert!(yml.contains("path.data: \"/d\\nata\\tx\"\n"), "{yml}");
        assert!(yml.contains("path.logs: \"/lo\\r\\ngs\"\n"), "{yml}");
        assert_eq!(yml.matches("path.").count(), 2, "{yml}");
    }

    #[test]
    fn every_elasticsearch_yml_key_yerd_writes_is_reserved() {
        let yml = render_elasticsearch_yml(9200, &PathBuf::from("/d"), &PathBuf::from("/l"));
        let keys: Vec<&str> = yml
            .lines()
            .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
            .map(|line| line.split_once(':').unwrap().0)
            .collect();
        assert_eq!(keys.len(), 11, "{yml}");
        for key in keys {
            assert!(
                yerd_core::service_directives::reserved(OverrideDialect::ElasticsearchYml, key)
                    .is_some(),
                "{key} is written by Yerd but not reserved"
            );
        }
    }

    #[test]
    fn redis_include_lines_name_both_files_local_last() {
        let confd = PathBuf::from("/s/services/redis/conf.d");
        assert_eq!(
            render_include_lines(OverrideDialect::RedisConf, &confd),
            "include \"/s/services/redis/conf.d/10-yerd.conf\"\n\
             include \"/s/services/redis/conf.d/50-local.conf\"\n"
        );
    }

    /// The macOS state dir contains a space. `!includedir` has no quoting
    /// syntax, and a real `mysqld` reads the raw spaced path, so the `MyCnf`
    /// line must stay unquoted; the other two dialects quote as their values do.
    #[test]
    fn include_lines_carry_spaced_paths_intact() {
        let confd = PathBuf::from("/Users/a b/Library/Application Support/yerd/services/x/conf.d");
        assert_eq!(
            render_include_lines(OverrideDialect::MyCnf, &confd),
            "!includedir /Users/a b/Library/Application Support/yerd/services/x/conf.d\n"
        );
        assert_eq!(
            render_include_lines(OverrideDialect::PostgresConf, &confd),
            "include_dir '/Users/a b/Library/Application Support/yerd/services/x/conf.d'\n"
        );
        assert_eq!(
            render_include_lines(OverrideDialect::RedisConf, &confd),
            "include \"/Users/a b/Library/Application Support/yerd/services/x/conf.d/10-yerd.conf\"\n\
             include \"/Users/a b/Library/Application Support/yerd/services/x/conf.d/50-local.conf\"\n"
        );
    }

    #[test]
    fn postgres_include_line_escapes_single_quotes_in_the_path() {
        let confd = PathBuf::from("/data/o'brien/conf.d");
        assert_eq!(
            render_include_lines(OverrideDialect::PostgresConf, &confd),
            "include_dir '/data/o''brien/conf.d'\n"
        );
    }
}
