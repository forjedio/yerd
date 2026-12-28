//! Pure validation for free-form service configuration overrides.
//!
//! Yerd regenerates each config-backed service's own config file on every
//! start, so a hand edit there is clobbered. Instead, users set overrides that
//! Yerd renders into a sidecar file (`conf.d/10-yerd.<ext>`) the engine
//! includes after Yerd's own settings. These are not typed: Yerd cannot know
//! the grammar of every directive of every engine, so a valid-shaped but
//! nonsensical entry is the engine's problem, not Yerd's. What this module does
//! guarantee is that an override can never corrupt a generated config file:
//! [`validate_name`] and [`validate_value`] are the **injection boundary**, run
//! when an override is set (CLI + daemon), when the config is loaded from disk
//! (`yerd-config`, leniently: bad entries are dropped), and again defensively
//! at render time ([`render_managed`]).
//!
//! Every engine spells its option file differently, so the shape rules,
//! rendering, and denylist are keyed by [`OverrideDialect`]; [`dialect_for`]
//! maps a service type id onto one, and is the single source of truth for
//! "does this service accept overrides at all".
//!
//! A per-dialect denylist ([`reserved`]) keeps overrides from colliding with
//! the directives Yerd manages through typed paths (the port, the data
//! directory, the socket, logging, the bootstrap init file, and the
//! loopback-only binding).
//!
//! Most dialects' engines include the sidecars natively. `elasticsearch.yml`
//! has no include directive, so for [`OverrideDialect::ElasticsearchYml`]
//! ([`inlines_sidecars`]) the manager copies both sidecars into the main
//! config instead.
//!
//! This module is pure: string validation and rendering only, hand-rolled
//! (no `regex` dependency), mirroring [`crate::php_directives`].

use std::collections::BTreeMap;
use std::fmt;

use thiserror::Error;

/// Longest accepted override name, in bytes. Real directive names are short
/// (`unix_socket_directories` is 23 bytes); 128 is a generous bound.
const MAX_NAME_LEN: usize = 128;

/// Longest accepted override value, in bytes. Twice
/// [`crate::php_directives`]' cap: a full `sql_mode` or `optimizer_switch`
/// list legitimately runs past 256 bytes.
const MAX_VALUE_LEN: usize = 512;

/// The option-file grammar of a service that accepts configuration overrides.
///
/// The dialect is the whole capability descriptor: the line form, the sidecar
/// file extension ([`file_ext`]) and the engine's native include directive are
/// all total functions of it, so they cannot disagree with one another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverrideDialect {
    /// `MySQL` / `MariaDB` option file: `name = value` lines under a
    /// `[mysqld]` group header.
    MyCnf,
    /// `postgresql.conf`: `name = 'value'` lines, single-quoted with `''`
    /// escaping.
    PostgresConf,
    /// Redis / Valkey config: bare `name value` lines.
    RedisConf,
    /// `ClickHouse` XML config: each override is a top-level element of the
    /// `<clickhouse>` root, in a file `ClickHouse` merges itself from the
    /// `conf.d` directory beside its main config.
    ClickHouseXml,
    /// Flat `name: value` settings of `elasticsearch.yml`. Elasticsearch has
    /// no include directive, so the sidecars are copied into that file after
    /// Yerd's own settings ([`inlines_sidecars`]).
    ElasticsearchYml,
}

/// The dialect a service type accepts overrides in, or `None` when it accepts
/// none at all (Meilisearch and Reverb are argv/env driven, and an unknown id
/// is never override-capable).
///
/// `type_id` is the service type part of a wire id, matching how
/// `ServicesSection` is keyed. This lives here rather than in `yerd-services`
/// so `yerd-config` and the CLI can learn the capability without depending on
/// that crate.
#[must_use]
pub fn dialect_for(type_id: &str) -> Option<OverrideDialect> {
    match type_id {
        "mysql" | "mariadb" => Some(OverrideDialect::MyCnf),
        "postgres" => Some(OverrideDialect::PostgresConf),
        "redis" => Some(OverrideDialect::RedisConf),
        "clickhouse" => Some(OverrideDialect::ClickHouseXml),
        "elasticsearch" => Some(OverrideDialect::ElasticsearchYml),
        _ => None,
    }
}

/// File extension for a dialect's sidecar override files.
///
/// `MyCnf` is `cnf` because `!includedir` reads only `*.cnf` on Unix, and
/// `ClickHouseXml` is `xml` because `ClickHouse` reads a `.conf` file in its
/// `conf.d` as YAML unless it starts with `<`; `ElasticsearchYml` is `yml`
/// like the config it is copied into; the other two are plain `conf`.
#[must_use]
pub const fn file_ext(dialect: OverrideDialect) -> &'static str {
    match dialect {
        OverrideDialect::MyCnf => "cnf",
        OverrideDialect::PostgresConf | OverrideDialect::RedisConf => "conf",
        OverrideDialect::ClickHouseXml => "xml",
        OverrideDialect::ElasticsearchYml => "yml",
    }
}

/// Whether the manager copies both sidecars into the main config instead of
/// emitting an include line: true only for `ElasticsearchYml`, because
/// `elasticsearch.yml` has no include directive.
#[must_use]
pub const fn inlines_sidecars(dialect: OverrideDialect) -> bool {
    matches!(dialect, OverrideDialect::ElasticsearchYml)
}

/// `MySQL`/`MariaDB` directives Yerd owns, paired with a hint naming the typed
/// path that manages each. Spelled with `-`; matching normalises `-` and `_`.
const RESERVED_MY_CNF: &[(&str, &str)] = &[
    (
        "port",
        "the port is managed with `yerd service set-port <service>`",
    ),
    ("datadir", "Yerd owns this service's data directory"),
    ("socket", "Yerd owns this service's socket path"),
    ("pid-file", "Yerd owns this service's pid file"),
    (
        "log-error",
        "Yerd owns the log path: read it with `yerd service logs <service>`",
    ),
    (
        "init-file",
        "Yerd runs its own bootstrap SQL from this file (passwordless root over loopback)",
    ),
    ("bind-address", "Yerd pins this service to loopback"),
    ("skip-name-resolve", "Yerd pins this service to loopback"),
];

/// `PostgreSQL` directives Yerd owns, paired with a hint naming the typed path
/// that manages each.
const RESERVED_POSTGRES_CONF: &[(&str, &str)] = &[
    (
        "port",
        "the port is managed with `yerd service set-port <service>`",
    ),
    ("listen_addresses", "Yerd pins this service to loopback"),
    (
        "unix_socket_directories",
        "Yerd owns this service's socket configuration",
    ),
    (
        "logging_collector",
        "Yerd owns the log path: read it with `yerd service logs <service>`",
    ),
    (
        "hba_file",
        "Yerd pins authentication to the data directory it initialised",
    ),
    (
        "ident_file",
        "Yerd pins authentication to the data directory it initialised",
    ),
    (
        "shared_preload_libraries",
        "Yerd resolves preloaded libraries from the install tree",
    ),
    ("data_directory", "Yerd owns this service's data directory"),
    ("config_file", "Yerd owns this service's config file"),
    ("include", INCLUDE_HINT),
    ("include_dir", INCLUDE_HINT),
    ("include_if_exists", INCLUDE_HINT),
];

/// Redis/Valkey directives Yerd owns, paired with a hint naming the typed path
/// that manages each.
const RESERVED_REDIS_CONF: &[(&str, &str)] = &[
    (
        "port",
        "the port is managed with `yerd service set-port <service>`",
    ),
    ("bind", "Yerd pins this service to loopback"),
    ("protected-mode", "Yerd pins this service to loopback"),
    ("dir", "Yerd owns this service's data directory"),
    (
        "logfile",
        "Yerd owns the log path: read it with `yerd service logs <service>`",
    ),
    (
        "daemonize",
        "Yerd supervises this service in the foreground",
    ),
    ("include", INCLUDE_HINT),
    ("unixsocket", "Yerd owns this service's socket path"),
];

/// `ClickHouse` top-level server settings Yerd owns, paired with a hint naming
/// the typed path that manages each. Matched case-insensitively.
const RESERVED_CLICKHOUSE_XML: &[(&str, &str)] = &[
    (
        "http_port",
        "the port is managed with `yerd service set-port <service>`",
    ),
    (
        "tcp_port",
        "the native port is managed with `yerd service set-port <service> <port> --native`",
    ),
    ("https_port", CLICKHOUSE_LISTENER_HINT),
    ("tcp_port_secure", CLICKHOUSE_LISTENER_HINT),
    ("mysql_port", CLICKHOUSE_LISTENER_HINT),
    ("postgresql_port", CLICKHOUSE_LISTENER_HINT),
    ("interserver_http_port", CLICKHOUSE_LISTENER_HINT),
    ("interserver_https_port", CLICKHOUSE_LISTENER_HINT),
    ("grpc_port", CLICKHOUSE_LISTENER_HINT),
    ("prometheus", CLICKHOUSE_LISTENER_HINT),
    (
        "keeper_server",
        "Yerd runs a single ClickHouse server without Keeper",
    ),
    ("listen_host", "Yerd pins this service to loopback"),
    ("interserver_listen_host", "Yerd pins this service to loopback"),
    ("path", "Yerd owns this service's data directory"),
    ("tmp_path", "Yerd owns this service's data directory"),
    ("user_files_path", "Yerd owns this service's data directory"),
    ("format_schema_path", "Yerd owns this service's data directory"),
    (
        "logger",
        "Yerd owns the log path: read it with `yerd service logs <service>`",
    ),
    ("users", CLICKHOUSE_USERS_HINT),
    ("users_config", CLICKHOUSE_USERS_HINT),
    ("user_directories", CLICKHOUSE_USERS_HINT),
    ("include_from", INCLUDE_HINT),
    (
        "backups",
        "Yerd points backups at its snapshots directory for `yerd db snapshot` and `yerd db backup`",
    ),
];

/// Elasticsearch settings Yerd owns, paired with a hint naming the typed path
/// that manages each. Matched case-insensitively. Every key Yerd's own
/// `elasticsearch.yml` writes is here, because Elasticsearch refuses to start
/// on a duplicate flat key; any name under `xpack.security.` is refused too
/// ([`reserved`]).
const RESERVED_ELASTICSEARCH_YML: &[(&str, &str)] = &[
    ("cluster.name", ELASTICSEARCH_NODE_HINT),
    ("node.name", ELASTICSEARCH_NODE_HINT),
    ("path.data", "Yerd owns this service's data directory"),
    (
        "path.logs",
        "Yerd owns the log path: read it with `yerd service logs <service>`",
    ),
    ("network.host", LOOPBACK_HINT),
    ("network.bind_host", LOOPBACK_HINT),
    ("network.publish_host", LOOPBACK_HINT),
    ("http.host", LOOPBACK_HINT),
    ("http.bind_host", LOOPBACK_HINT),
    ("http.publish_host", LOOPBACK_HINT),
    ("transport.host", LOOPBACK_HINT),
    ("transport.bind_host", LOOPBACK_HINT),
    ("transport.publish_host", LOOPBACK_HINT),
    (
        "http.port",
        "the port is managed with `yerd service set-port <service>`",
    ),
    (
        "transport.port",
        "Yerd binds the transport layer to an ephemeral loopback port",
    ),
    ("discovery.type", ELASTICSEARCH_SINGLE_NODE_HINT),
    ("discovery.seed_hosts", ELASTICSEARCH_SINGLE_NODE_HINT),
    ("cluster.initial_master_nodes", ELASTICSEARCH_SINGLE_NODE_HINT),
    ("xpack.security.enabled", ELASTICSEARCH_SECURITY_HINT),
    (
        "xpack.ml.enabled",
        "Yerd runs Elasticsearch with machine learning off",
    ),
    (
        "ingest.geoip.downloader.enabled",
        "Yerd keeps Elasticsearch from downloading GeoIP databases, so it makes no outbound connections",
    ),
];

/// Every setting under this prefix is refused for `ElasticsearchYml`.
const ELASTICSEARCH_SECURITY_PREFIX: &str = "xpack.security.";

/// Every transport profile (its own bind host and port) is refused for
/// `ElasticsearchYml`, since a profile could open a non-loopback listener.
const ELASTICSEARCH_TRANSPORT_PROFILES_PREFIX: &str = "transport.profiles.";

/// Shared hint for the Elasticsearch security settings.
const ELASTICSEARCH_SECURITY_HINT: &str =
    "Yerd runs Elasticsearch with security off: plain HTTP, no password, loopback only";

/// Shared hint for the Elasticsearch cluster and node names.
const ELASTICSEARCH_NODE_HINT: &str = "Yerd names the single local node";

/// Shared hint for the Elasticsearch discovery settings.
const ELASTICSEARCH_SINGLE_NODE_HINT: &str = "Yerd runs a single-node cluster";

/// Shared hint for every loopback-pinned host setting.
const LOOPBACK_HINT: &str = "Yerd pins this service to loopback";

/// Shared hint for the `ClickHouse` listeners Yerd leaves closed.
const CLICKHOUSE_LISTENER_HINT: &str = "Yerd opens only the HTTP and native ports, on loopback";

/// Shared hint for the `ClickHouse` user and access settings.
const CLICKHOUSE_USERS_HINT: &str =
    "Yerd configures the passwordless default user, reachable over loopback only";

/// Hint for a dotted `ClickHouse` override name whose first segment is not
/// itself reserved: managed overrides render top-level elements only.
const CLICKHOUSE_NESTED_HINT: &str = "Yerd's override file sets top-level server settings only; put nested settings such as merge_tree.parts_to_throw_insert, and query settings such as max_memory_usage under <profiles><default>, in 50-local.xml";

/// Shared hint for the include directives: chain-loading further files from a
/// managed override would reopen the injection boundary this module closes.
const INCLUDE_HINT: &str =
    "overrides may not load other config files; put hand edits in the 50-local file instead";

/// If `name` is a directive Yerd manages itself for this dialect, the
/// human-readable hint explaining where; `None` when the name is free for
/// custom use.
///
/// Covers the port, data directory, socket, pid file, logging, the
/// `MySQL`-family bootstrap init file, the loopback-only binding, and the
/// include directives. Directives Yerd merely happens to render a default for
/// are deliberately absent: an override is allowed to replace those.
///
/// Matching is **case-insensitive in every dialect**, and `MyCnf` additionally
/// normalises `-` and `_`, so neither `Bind_Address` nor `bind_address` can slip
/// past the `bind-address` entry. The case folding is load-bearing rather than
/// merely tidy: `PostgreSQL` GUC names and `Valkey`/Redis config directives are
/// both matched case-insensitively by their own parsers, so an entry spelled
/// `LISTEN_ADDRESSES` or `BIND` reaches the same setting as the lowercase form
/// and, because the sidecar is included after Yerd's own directives, would win.
/// An exact-match denylist would therefore let a managed override unpin the
/// loopback-only binding. `mysqld` matches option names case-sensitively, so
/// there the folding only turns a would-be "unknown variable" start failure into
/// a refusal at set time.
///
/// `ClickHouseXml` overrides render as top-level elements of `<clickhouse>`, so
/// a dotted name is always refused: when its first segment is reserved (such as
/// `logger.level`) the hint is that entry's, otherwise it points nested settings
/// at the hand-edited `50-local.xml`.
///
/// `ElasticsearchYml` refuses every key Yerd's own `elasticsearch.yml` writes
/// (a flat duplicate key stops Elasticsearch), the loopback host keys, and any
/// name starting with `xpack.security.`.
#[must_use]
pub fn reserved(dialect: OverrideDialect, name: &str) -> Option<&'static str> {
    match dialect {
        OverrideDialect::MyCnf => {
            let needle = name.replace('-', "_");
            RESERVED_MY_CNF
                .iter()
                .find(|(n, _)| n.replace('-', "_").eq_ignore_ascii_case(&needle))
                .map(|(_, hint)| *hint)
        }
        OverrideDialect::PostgresConf => lookup(RESERVED_POSTGRES_CONF, name),
        OverrideDialect::RedisConf => lookup(RESERVED_REDIS_CONF, name),
        OverrideDialect::ClickHouseXml => match name.split_once('.') {
            Some((first, _)) => {
                Some(lookup(RESERVED_CLICKHOUSE_XML, first).unwrap_or(CLICKHOUSE_NESTED_HINT))
            }
            None => lookup(RESERVED_CLICKHOUSE_XML, name),
        },
        OverrideDialect::ElasticsearchYml => {
            let base = without_index_segments(name);
            lookup(RESERVED_ELASTICSEARCH_YML, base)
                .or_else(|| {
                    starts_with_ignore_case(base, ELASTICSEARCH_SECURITY_PREFIX)
                        .then_some(ELASTICSEARCH_SECURITY_HINT)
                })
                .or_else(|| {
                    starts_with_ignore_case(base, ELASTICSEARCH_TRANSPORT_PROFILES_PREFIX)
                        .then_some(LOOPBACK_HINT)
                })
        }
    }
}

/// `name` without trailing `.<digits>` segments. Elasticsearch reads
/// `http.bind_host.0` as the first list item of `http.bind_host`, so an
/// indexed name must be checked against its base setting.
fn without_index_segments(name: &str) -> &str {
    let mut base = name;
    while let Some((head, tail)) = base.rsplit_once('.') {
        if tail.is_empty() || !tail.bytes().all(|b| b.is_ascii_digit()) {
            break;
        }
        base = head;
    }
    base
}

fn starts_with_ignore_case(name: &str, prefix: &str) -> bool {
    name.get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

fn lookup(table: &[(&str, &'static str)], name: &str) -> Option<&'static str> {
    table
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, hint)| *hint)
}

/// Validate an override name: non-empty, bounded, first character `[A-Za-z_]`,
/// remaining characters `[A-Za-z0-9._-]`. This accepts every real directive
/// shape across the three dialects (`max_connections`, `protected-mode`,
/// `innodb_buffer_pool_size`) while keeping a name safe on the left of an
/// unescaped `name = value` line: `!` cannot start a name, so `!include`
/// injection is impossible, and `[` is rejected outright, so a group header
/// cannot be forged.
///
/// Reserved names ([`reserved`]) are not rejected here; callers on the set path
/// check that separately so they can surface the specific hint.
///
/// # Errors
/// [`OverrideError::Name`] with the specific [`OverrideNameErrorReason`].
pub fn validate_name(name: &str) -> Result<(), OverrideError> {
    let err = |reason| Err(OverrideError::Name { reason });
    let Some(first) = name.chars().next() else {
        return err(OverrideNameErrorReason::Empty);
    };
    if name.len() > MAX_NAME_LEN {
        return err(OverrideNameErrorReason::TooLong);
    }
    if !(first.is_ascii_alphabetic() || first == '_') {
        return err(OverrideNameErrorReason::IllegalStart);
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return err(OverrideNameErrorReason::IllegalCharacter);
    }
    Ok(())
}

/// Validate an override value for a dialect: non-empty, not all-whitespace,
/// `≤ MAX_VALUE_LEN`, no control characters (which would break the value out
/// of its line), and no `#` or `;` (comment starters in these files).
///
/// Spaces and `=` are allowed: `optimizer_switch = index_merge=on` and Redis'
/// `save 900 1` are ordinary values.
///
/// Quotes are the one per-dialect rule. `MyCnf` and `RedisConf` values render
/// bare, and Valkey's argument splitter aborts the *entire* config load on an
/// unbalanced quote, so both `'` and `"` are refused there rather than risk a
/// service that will not start. `PostgresConf` values always render
/// single-quoted with `''` escaping, `ClickHouseXml` values are XML-escaped
/// element text, and `ElasticsearchYml` values render double-quoted with
/// [`yaml_quote`], so a quote stays inert there and is accepted.
///
/// # Errors
/// [`OverrideError::Value`] with the specific [`OverrideValueErrorReason`].
pub fn validate_value(dialect: OverrideDialect, value: &str) -> Result<(), OverrideError> {
    let err = |reason| Err(OverrideError::Value { reason });
    if value.is_empty() || value.chars().all(char::is_whitespace) {
        return err(OverrideValueErrorReason::Empty);
    }
    if value.len() > MAX_VALUE_LEN {
        return err(OverrideValueErrorReason::TooLong);
    }
    if value
        .chars()
        .any(|c| c.is_control() || matches!(c, ';' | '#'))
    {
        return err(OverrideValueErrorReason::IllegalCharacter);
    }
    if dialect == OverrideDialect::ClickHouseXml && value.chars().any(is_xml_noncharacter) {
        return err(OverrideValueErrorReason::IllegalCharacter);
    }
    let quoted = match dialect {
        OverrideDialect::MyCnf | OverrideDialect::RedisConf => {
            value.chars().any(|c| matches!(c, '\'' | '"'))
        }
        OverrideDialect::PostgresConf
        | OverrideDialect::ClickHouseXml
        | OverrideDialect::ElasticsearchYml => false,
    };
    if quoted {
        return err(OverrideValueErrorReason::Quote);
    }
    Ok(())
}

/// U+FFFE and U+FFFF, which XML 1.0 forbids anywhere in a document. Its other
/// forbidden characters are C0 controls, refused for every dialect, and lone
/// surrogates, which a `str` cannot hold.
fn is_xml_noncharacter(c: char) -> bool {
    matches!(c, '\u{FFFE}' | '\u{FFFF}')
}

/// Render the managed sidecar (`10-yerd.<ext>`) body for a dialect: a header
/// comment, a `[mysqld]` group line for `MyCnf` (an included option file is a
/// full option file and needs its own group), then one line per override in
/// map (alphabetical) order.
///
/// Entries failing [`validate_name`] / [`validate_value`] or naming a
/// [`reserved`] directive are skipped defensively - this renderer runs after
/// the set-time and load-time checks, so nothing malformed can reach a
/// generated file even if a bad entry slips through. Values are trimmed.
///
/// `ClickHouseXml` renders an XML comment header and one escaped
/// `<name>value</name>` element per override inside a `<clickhouse>` root.
/// `ElasticsearchYml` renders `name: "value"` lines quoted with [`yaml_quote`],
/// so YAML never reinterprets a value.
#[must_use]
pub fn render_managed(dialect: OverrideDialect, overrides: &BTreeMap<String, String>) -> String {
    let ext = file_ext(dialect);
    let mut out = match dialect {
        OverrideDialect::ClickHouseXml => String::from(
            "<!-- Managed by Yerd: regenerated on every start; do not edit by hand.\n     \
             Set these with `yerd service set <service> <key> <value>`.\n     \
             Your own edits belong in 50-local.xml beside this file. -->\n\
             <clickhouse>\n",
        ),
        OverrideDialect::MyCnf
        | OverrideDialect::PostgresConf
        | OverrideDialect::RedisConf
        | OverrideDialect::ElasticsearchYml => {
            format!(
                "# Managed by Yerd — regenerated on every start; do not edit by hand.\n\
                 # Set these with `yerd service set <service> <key> <value>`.\n\
                 # Your own edits belong in 50-local.{ext} beside this file.\n"
            )
        }
    };
    if dialect == OverrideDialect::MyCnf {
        out.push_str("[mysqld]\n");
    }
    for (name, value) in overrides {
        if validate_name(name).is_err()
            || validate_value(dialect, value).is_err()
            || reserved(dialect, name).is_some()
        {
            continue;
        }
        let value = value.trim();
        match dialect {
            OverrideDialect::MyCnf => {
                out.push_str(name);
                out.push_str(" = ");
                out.push_str(value);
            }
            OverrideDialect::PostgresConf => {
                out.push_str(name);
                out.push_str(" = '");
                out.push_str(&value.replace('\'', "''"));
                out.push('\'');
            }
            OverrideDialect::RedisConf => {
                out.push_str(name);
                out.push(' ');
                out.push_str(value);
            }
            OverrideDialect::ClickHouseXml => {
                out.push_str("    <");
                out.push_str(name);
                out.push('>');
                out.push_str(&xml_escape(value));
                out.push_str("</");
                out.push_str(name);
                out.push('>');
            }
            OverrideDialect::ElasticsearchYml => {
                out.push_str(name);
                out.push_str(": ");
                out.push_str(&yaml_quote(value));
            }
        }
        out.push('\n');
    }
    if dialect == OverrideDialect::ClickHouseXml {
        out.push_str("</clickhouse>\n");
    }
    out
}

/// Escape text for use as XML element content: `&`, `<` and `>`.
#[must_use]
pub fn xml_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            other => out.push(other),
        }
    }
    out
}

/// Quote text as a YAML double-quoted scalar, escaping `\`, `"`, and line
/// breaks and tabs as `\n`, `\r`, `\t`, so a value such as a path round-trips
/// exactly instead of being folded by the YAML parser.
#[must_use]
pub fn yaml_quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// Render the one-time hand-edit sidecar (`50-local.<ext>`) body for a
/// dialect: an all-comment explanation of who owns the file and how it is
/// read, plus an uncommented `[mysqld]` group line for `MyCnf` (a directive
/// under no group applies to nothing).
///
/// Yerd writes this only when the file does not exist, so everything below the
/// header is the user's. The per-dialect closing note carries the caveat that
/// include ordering cannot deliver: last-wins holds for scalar directives, but
/// `plugin-load-add` and Redis' `save` accumulate instead of replacing, and for
/// `PostgresConf` an `ALTER SYSTEM` write outranks every included file.
///
/// `ClickHouseXml` gets the explanation as an XML comment plus an empty
/// `<clickhouse>` root, because `ClickHouse` refuses to start on an empty or
/// rootless file in `conf.d`. `ElasticsearchYml` gets its own all-comment
/// stub, because the file is copied into `elasticsearch.yml` rather than
/// included.
#[must_use]
pub fn render_local_stub(dialect: OverrideDialect) -> String {
    let ext = file_ext(dialect);
    let (syntax, notes) = match dialect {
        OverrideDialect::ClickHouseXml => return CLICKHOUSE_LOCAL_STUB.to_owned(),
        OverrideDialect::ElasticsearchYml => return ELASTICSEARCH_LOCAL_STUB.to_owned(),
        OverrideDialect::MyCnf => (
            "name = value",
            "# Accumulating directives (plugin-load-add) append rather than replace,\n\
             # so setting one here adds to Yerd's value.\n\
             \n\
             [mysqld]\n",
        ),
        OverrideDialect::PostgresConf => (
            "name = value",
            "# postgresql.auto.conf (written by ALTER SYSTEM) is read after every\n\
             # include, so a directive set there outranks this file.\n",
        ),
        OverrideDialect::RedisConf => (
            "name value",
            "# Accumulating directives (save, client-output-buffer-limit) append\n\
             # rather than replace, so setting one here adds to Yerd's value.\n",
        ),
    };
    format!(
        "# Your own overrides. This file belongs to you: Yerd created it once and\n\
         # never rewrites it, so hand edits survive restarts.\n\
         #\n\
         # It is read after Yerd's own settings and after 10-yerd.{ext}, so a\n\
         # directive here wins. One directive per line, `{syntax}`.\n\
         #\n\
         # Restart the service to apply: `yerd service restart <service>`\n\
         #\n\
         # Directives Yerd manages itself (the port, data directory, socket,\n\
         # logging, loopback binding) are still refused here: `yerd doctor`\n\
         # flags them.\n\
         {notes}"
    )
}

/// The hand-edit sidecar for `ClickHouseXml`. The comment must never contain
/// `--`, which XML forbids inside a comment.
const CLICKHOUSE_LOCAL_STUB: &str = "<!--
  Your own overrides. This file belongs to you: Yerd created it once and
  never rewrites it, so hand edits survive restarts.

  ClickHouse merges it after its main config and after 10-yerd.xml, so a
  setting here wins. Put server settings as elements inside the clickhouse
  root below. Query and user settings (max_memory_usage, max_threads) belong
  under profiles, then default, inside that root.

  Restart the service to apply: `yerd service restart <service>`

  Settings Yerd manages itself (the ports, data paths, logging, users,
  backups, loopback binding) are still refused here: `yerd doctor` flags them.
-->
<clickhouse>
</clickhouse>
";

/// The hand-edit sidecar for `ElasticsearchYml`.
const ELASTICSEARCH_LOCAL_STUB: &str = "\
# Your own overrides. This file belongs to you: Yerd created it once and
# never rewrites it, so hand edits survive restarts.
#
# Yerd copies it into elasticsearch.yml after its own settings and after
# 10-yerd.yml. One `name: value` setting per line; nested YAML blocks work.
#
# Each setting may appear only once across Yerd's settings, `yerd service
# set` overrides and this file: Elasticsearch refuses to start on a
# duplicate key.
#
# Restart the service to apply: `yerd service restart <service>`
#
# Settings Yerd manages itself (the port, data and log paths, loopback
# binding, security) are still refused here: `yerd doctor` flags them.
";

/// Scan a hand-edited `50-local.<ext>` file for entries `yerd doctor` should
/// flag: a directive Yerd manages itself, or a line that is not a directive at
/// all for this dialect.
///
/// Blank lines, comments (`#`, plus `;` for `MyCnf`), and `MyCnf` group
/// headers and `!include` lines are skipped. Semantic validity is still the
/// engine's problem: this reports shape, not meaning.
///
/// `ClickHouseXml` files are scanned as XML instead: a reserved element that
/// is a direct child of the root is flagged at its line, and unbalanced
/// nesting is reported once as malformed.
///
/// `ElasticsearchYml` files are scanned flat: an indented line (inside a
/// nested block), a list item, a `---` or `...` document marker and a
/// valueless `key:` block opener are skipped, so nested forms are not checked.
#[must_use]
pub fn scan_local(dialect: OverrideDialect, content: &str) -> Vec<LocalOverrideIssue> {
    if dialect == OverrideDialect::ClickHouseXml {
        return scan_local_xml(content);
    }
    let mut issues = Vec::new();
    for (index, raw) in content.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if dialect == OverrideDialect::MyCnf
            && (line.starts_with(';') || line.starts_with('[') || line.starts_with('!'))
        {
            continue;
        }
        if dialect == OverrideDialect::ElasticsearchYml && is_unscanned_yaml_line(raw, line) {
            continue;
        }
        let line_number = index + 1;
        let Some(key) = local_line_key(dialect, line) else {
            issues.push(LocalOverrideIssue {
                line: line_number,
                key: None,
                problem: LocalOverrideProblem::Malformed,
            });
            continue;
        };
        if let Some(hint) = reserved(dialect, key) {
            issues.push(LocalOverrideIssue {
                line: line_number,
                key: Some(key.to_owned()),
                problem: LocalOverrideProblem::Reserved { hint },
            });
        }
    }
    issues
}

/// A line of a hand-edited `50-local.yml` the flat scan does not read: one
/// inside a nested block (indented), a list item, a document marker, or a
/// valueless `key:` that opens a nested block.
fn is_unscanned_yaml_line(raw: &str, line: &str) -> bool {
    raw.starts_with(char::is_whitespace)
        || line.starts_with("- ")
        || line == "-"
        || line.starts_with("---")
        || line.starts_with("...")
        || line.strip_suffix(':').is_some_and(|key| !key.contains(':'))
}

/// The directive name on a non-comment line of a hand-edited file, or `None`
/// when the line does not read as a directive for this dialect.
///
/// `MyCnf` accepts a valueless line because bare flags (`skip-name-resolve`)
/// are ordinary there; `PostgresConf` accepts either `name = value` or
/// `name value`, both of which its parser reads.
fn local_line_key(dialect: OverrideDialect, line: &str) -> Option<&str> {
    let (key, value) = match dialect {
        OverrideDialect::MyCnf => line
            .split_once('=')
            .map_or((line, ""), |(key, value)| (key.trim(), value.trim())),
        OverrideDialect::PostgresConf => {
            let (key, value) = line
                .split_once('=')
                .or_else(|| line.split_once(char::is_whitespace))?;
            (key.trim(), value.trim())
        }
        OverrideDialect::RedisConf => {
            let (key, value) = line.split_once(char::is_whitespace)?;
            (key.trim(), value.trim())
        }
        OverrideDialect::ElasticsearchYml => {
            let (key, value) = line.split_once(':')?;
            (key.trim(), value.trim())
        }
        OverrideDialect::ClickHouseXml => return None,
    };
    if validate_name(key).is_err() {
        return None;
    }
    if value.is_empty() && dialect != OverrideDialect::MyCnf {
        return None;
    }
    Some(key)
}

/// A minimal tag scan of a hand-edited `50-local.xml`: comments, `<?...?>`
/// and other `<!...>` markup are skipped, a self-closing tag never changes the
/// depth, and a reserved element opened as a direct child of the root is
/// flagged. There is no CDATA handling or close-tag matching: one `Malformed`
/// is reported when the nesting does not balance.
fn scan_local_xml(content: &str) -> Vec<LocalOverrideIssue> {
    let mut issues = Vec::new();
    let mut depth: usize = 0;
    let mut underflow_line = None;
    let mut line = 1;
    let mut rest = content;
    while let Some(open) = rest.find('<') {
        let (before, tag_start) = rest.split_at(open);
        line += before.matches('\n').count();
        let (skipped, after) = match markup_end(tag_start) {
            Some(end) => tag_start.split_at(end),
            None => (tag_start, ""),
        };
        let tag_line = line;
        line += skipped.matches('\n').count();
        rest = after;
        if skipped.starts_with("<!") || skipped.starts_with("<?") {
            continue;
        }
        if let Some(closing) = skipped.strip_prefix("</") {
            if closing.is_empty() {
                continue;
            }
            match depth.checked_sub(1) {
                Some(next) => depth = next,
                None => {
                    underflow_line.get_or_insert(tag_line);
                }
            }
            continue;
        }
        let body = skipped.trim_start_matches('<').trim_end_matches('>');
        let name: String = body
            .chars()
            .take_while(|c| !c.is_whitespace() && *c != '/')
            .collect();
        if name.is_empty() {
            continue;
        }
        if depth == 1 {
            if let Some(hint) = reserved(OverrideDialect::ClickHouseXml, &name) {
                issues.push(LocalOverrideIssue {
                    line: tag_line,
                    key: Some(name),
                    problem: LocalOverrideProblem::Reserved { hint },
                });
            }
        }
        if !body.ends_with('/') {
            depth += 1;
        }
    }
    let malformed_line = match underflow_line {
        Some(at) => Some(at),
        None if depth != 0 => Some(content.lines().count().max(1)),
        None => None,
    };
    if let Some(line) = malformed_line {
        issues.push(LocalOverrideIssue {
            line,
            key: None,
            problem: LocalOverrideProblem::Malformed,
        });
    }
    issues
}

/// Byte length of the markup starting at `tag` (which begins with `<`),
/// through its terminator, or `None` when it never ends.
fn markup_end(tag: &str) -> Option<usize> {
    let terminator = if tag.starts_with("<!--") {
        "-->"
    } else if tag.starts_with("<?") {
        "?>"
    } else {
        ">"
    };
    tag.get(1..)
        .and_then(|t| t.find(terminator))
        .map(|at| at + 1 + terminator.len())
}

/// One thing wrong with a line of a hand-edited `50-local.<ext>` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalOverrideIssue {
    /// 1-based line number, as an editor shows it.
    pub line: usize,
    /// The offending directive name, when the line yielded one. `None` for a
    /// line with no readable name.
    pub key: Option<String>,
    /// What is wrong with the line.
    pub problem: LocalOverrideProblem,
}

/// Why a line of a hand-edited override file was flagged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LocalOverrideProblem {
    /// Names a directive Yerd manages itself.
    Reserved {
        /// The [`reserved`] hint naming the typed path that manages it.
        hint: &'static str,
    },
    /// Not a directive line for this dialect.
    Malformed,
}

impl fmt::Display for LocalOverrideProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reserved { hint } => write!(f, "this directive is managed by Yerd: {hint}"),
            Self::Malformed => f.write_str("this line is not a directive"),
        }
    }
}

/// Failure to validate a service configuration override.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OverrideError {
    /// The override name was rejected.
    #[error("invalid config override name: {reason}")]
    Name {
        /// Why the name was rejected.
        reason: OverrideNameErrorReason,
    },
    /// The override value was rejected.
    #[error("invalid config override value: {reason}")]
    Value {
        /// Why the value was rejected.
        reason: OverrideValueErrorReason,
    },
}

/// Specific failure modes for an override name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum OverrideNameErrorReason {
    /// Empty string.
    Empty,
    /// Longer than the accepted maximum.
    TooLong,
    /// First character was not a letter or underscore.
    IllegalStart,
    /// Contained a character outside `[A-Za-z0-9._-]`.
    IllegalCharacter,
}

impl fmt::Display for OverrideNameErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::Empty => "name must not be empty",
            Self::TooLong => "name is too long",
            Self::IllegalStart => "name must start with a letter or '_'",
            Self::IllegalCharacter => "name may only contain letters, digits, '.', '_' and '-'",
        };
        f.write_str(msg)
    }
}

/// Specific failure modes for an override value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum OverrideValueErrorReason {
    /// Empty or all-whitespace.
    Empty,
    /// Longer than the accepted maximum.
    TooLong,
    /// Contained a control character or a comment starter (`;`, `#`).
    IllegalCharacter,
    /// Contained a quote in a dialect whose values render bare.
    Quote,
}

impl fmt::Display for OverrideValueErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::Empty => "value must not be empty",
            Self::TooLong => "value is too long",
            Self::IllegalCharacter => "value may not contain control characters, ';' or '#'",
            Self::Quote => "value may not contain quote characters",
        };
        f.write_str(msg)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    const DIALECTS: [OverrideDialect; 3] = [
        OverrideDialect::MyCnf,
        OverrideDialect::PostgresConf,
        OverrideDialect::RedisConf,
    ];

    #[test]
    fn dialect_is_known_for_config_backed_services_only() {
        let cases: &[(&str, Option<OverrideDialect>)] = &[
            ("mysql", Some(OverrideDialect::MyCnf)),
            ("mariadb", Some(OverrideDialect::MyCnf)),
            ("postgres", Some(OverrideDialect::PostgresConf)),
            ("redis", Some(OverrideDialect::RedisConf)),
            ("meilisearch", None),
            ("versitygw", None),
            ("reverb", None),
            ("", None),
            ("MySQL", None),
            ("postgresql", None),
        ];
        for (type_id, want) in cases {
            assert_eq!(dialect_for(type_id), *want, "{type_id:?}");
        }
    }

    #[test]
    fn file_ext_is_cnf_only_for_the_mysql_family() {
        assert_eq!(file_ext(OverrideDialect::MyCnf), "cnf");
        assert_eq!(file_ext(OverrideDialect::PostgresConf), "conf");
        assert_eq!(file_ext(OverrideDialect::RedisConf), "conf");
    }

    #[test]
    fn valid_names_pass() {
        for name in [
            "max_connections",
            "innodb_buffer_pool_size",
            "protected-mode",
            "maxmemory",
            "work_mem",
            "_private",
            "a",
        ] {
            assert!(validate_name(name).is_ok(), "{name}");
        }
    }

    #[test]
    fn invalid_names_are_rejected() {
        let cases: &[(&str, OverrideNameErrorReason)] = &[
            ("", OverrideNameErrorReason::Empty),
            ("1st", OverrideNameErrorReason::IllegalStart),
            ("-dash", OverrideNameErrorReason::IllegalStart),
            ("!includedir", OverrideNameErrorReason::IllegalStart),
            ("[mysqld]", OverrideNameErrorReason::IllegalStart),
            ("has space", OverrideNameErrorReason::IllegalCharacter),
            ("semi;colon", OverrideNameErrorReason::IllegalCharacter),
            ("brack[et", OverrideNameErrorReason::IllegalCharacter),
            ("eq=uals", OverrideNameErrorReason::IllegalCharacter),
            ("new\nline", OverrideNameErrorReason::IllegalCharacter),
        ];
        for (name, want) in cases {
            assert!(
                matches!(validate_name(name), Err(OverrideError::Name { reason }) if reason == *want),
                "{name:?}"
            );
        }
        assert!(matches!(
            validate_name(&"x".repeat(MAX_NAME_LEN + 1)),
            Err(OverrideError::Name {
                reason: OverrideNameErrorReason::TooLong
            })
        ));
    }

    #[test]
    fn valid_values_pass_in_every_dialect() {
        for dialect in DIALECTS {
            for value in [
                "500",
                "256M",
                "index_merge=on,index_merge_union=off",
                "900 1",
                "/var/lib/data",
                "ON",
            ] {
                assert!(
                    validate_value(dialect, value).is_ok(),
                    "{dialect:?} {value}"
                );
            }
        }
        assert!(validate_value(OverrideDialect::MyCnf, &"9".repeat(MAX_VALUE_LEN)).is_ok());
    }

    #[test]
    fn invalid_values_are_rejected_in_every_dialect() {
        let cases: &[(&str, OverrideValueErrorReason)] = &[
            ("", OverrideValueErrorReason::Empty),
            ("   ", OverrideValueErrorReason::Empty),
            ("a\nb", OverrideValueErrorReason::IllegalCharacter),
            ("a\rb", OverrideValueErrorReason::IllegalCharacter),
            ("a;b", OverrideValueErrorReason::IllegalCharacter),
            ("a#b", OverrideValueErrorReason::IllegalCharacter),
        ];
        for dialect in DIALECTS {
            for (value, want) in cases {
                assert!(
                    matches!(validate_value(dialect, value), Err(OverrideError::Value { reason }) if reason == *want),
                    "{dialect:?} {value:?}"
                );
            }
            assert!(matches!(
                validate_value(dialect, &"9".repeat(MAX_VALUE_LEN + 1)),
                Err(OverrideError::Value {
                    reason: OverrideValueErrorReason::TooLong
                })
            ));
        }
    }

    #[test]
    fn quotes_are_rejected_except_in_postgres_values() {
        for value in ["it's", "\"quoted\"", "a'b\"c"] {
            for dialect in [OverrideDialect::MyCnf, OverrideDialect::RedisConf] {
                assert!(
                    matches!(
                        validate_value(dialect, value),
                        Err(OverrideError::Value {
                            reason: OverrideValueErrorReason::Quote
                        })
                    ),
                    "{dialect:?} {value:?}"
                );
            }
            assert!(
                validate_value(OverrideDialect::PostgresConf, value).is_ok(),
                "{value:?}"
            );
        }
    }

    #[test]
    fn every_reserved_name_has_a_hint() {
        let cases: &[(OverrideDialect, &[&str])] = &[
            (
                OverrideDialect::MyCnf,
                &[
                    "port",
                    "datadir",
                    "socket",
                    "pid-file",
                    "log-error",
                    "init-file",
                    "bind-address",
                    "skip-name-resolve",
                ],
            ),
            (
                OverrideDialect::PostgresConf,
                &[
                    "port",
                    "listen_addresses",
                    "unix_socket_directories",
                    "logging_collector",
                    "hba_file",
                    "ident_file",
                    "shared_preload_libraries",
                    "data_directory",
                    "config_file",
                    "include",
                    "include_dir",
                    "include_if_exists",
                ],
            ),
            (
                OverrideDialect::RedisConf,
                &[
                    "port",
                    "bind",
                    "protected-mode",
                    "dir",
                    "logfile",
                    "daemonize",
                    "include",
                    "unixsocket",
                ],
            ),
            (
                OverrideDialect::ElasticsearchYml,
                &[
                    "cluster.name",
                    "node.name",
                    "path.data",
                    "path.logs",
                    "network.host",
                    "network.bind_host",
                    "network.publish_host",
                    "http.host",
                    "http.bind_host",
                    "http.publish_host",
                    "transport.host",
                    "transport.bind_host",
                    "transport.publish_host",
                    "http.port",
                    "transport.port",
                    "discovery.type",
                    "discovery.seed_hosts",
                    "cluster.initial_master_nodes",
                    "xpack.security.enabled",
                    "xpack.ml.enabled",
                    "ingest.geoip.downloader.enabled",
                ],
            ),
        ];
        for (dialect, names) in cases {
            for name in *names {
                let hint = reserved(*dialect, name).unwrap_or_default();
                assert!(!hint.is_empty(), "{dialect:?} {name}");
            }
        }
    }

    #[test]
    fn settable_names_are_not_reserved() {
        let cases: &[(OverrideDialect, &[&str])] = &[
            (
                OverrideDialect::MyCnf,
                &[
                    "max_connections",
                    "innodb_buffer_pool_size",
                    "sql_mode",
                    "bind",
                    "logfile",
                ],
            ),
            (
                OverrideDialect::PostgresConf,
                &["work_mem", "max_connections", "datadir", "bind-address"],
            ),
            (
                OverrideDialect::RedisConf,
                &[
                    "save",
                    "appendonly",
                    "maxmemory",
                    "maxmemory-policy",
                    "datadir",
                    "listen_addresses",
                ],
            ),
        ];
        for (dialect, names) in cases {
            for name in *names {
                assert!(reserved(*dialect, name).is_none(), "{dialect:?} {name}");
            }
        }
    }

    #[test]
    fn mycnf_reservations_ignore_dash_underscore_spelling() {
        for name in [
            "bind-address",
            "bind_address",
            "pid_file",
            "pid-file",
            "log_error",
            "init_file",
            "skip_name_resolve",
        ] {
            assert!(reserved(OverrideDialect::MyCnf, name).is_some(), "{name}");
        }
        assert!(reserved(OverrideDialect::PostgresConf, "listen-addresses").is_none());
        assert!(reserved(OverrideDialect::RedisConf, "protected_mode").is_none());
    }

    /// `PostgreSQL` GUC names and Valkey config directives are matched
    /// case-insensitively by their own parsers, so an exact-match denylist would
    /// let `LISTEN_ADDRESSES` or `BIND` through and unpin the loopback binding.
    /// Verified against the real engines: Valkey given `BIND 0.0.0.0` listens on
    /// every interface, and `postgres -C listen_addresses` reports `0.0.0.0`
    /// when the file carries `LISTEN_ADDRESSES`.
    #[test]
    fn reservations_ignore_letter_case_in_every_dialect() {
        for name in ["BIND-ADDRESS", "Bind_Address", "PORT", "Init-File"] {
            assert!(reserved(OverrideDialect::MyCnf, name).is_some(), "{name}");
        }
        for name in [
            "LISTEN_ADDRESSES",
            "Listen_Addresses",
            "Port",
            "Data_Directory",
        ] {
            assert!(
                reserved(OverrideDialect::PostgresConf, name).is_some(),
                "{name}"
            );
        }
        for name in ["BIND", "Protected-Mode", "PORT", "Logfile"] {
            assert!(
                reserved(OverrideDialect::RedisConf, name).is_some(),
                "{name}"
            );
        }
        assert!(reserved(OverrideDialect::RedisConf, "SAVE").is_none());
        assert!(reserved(OverrideDialect::MyCnf, "MAX_CONNECTIONS").is_none());
    }

    #[test]
    fn render_managed_uses_the_dialect_line_form() {
        let overrides = BTreeMap::from([
            ("max_connections".to_owned(), "500".to_owned()),
            ("maxmemory".to_owned(), " 256mb ".to_owned()),
        ]);
        let my = render_managed(OverrideDialect::MyCnf, &overrides);
        assert!(my.contains("[mysqld]\n"), "{my}");
        assert!(my.contains("max_connections = 500\n"), "{my}");
        assert!(my.contains("maxmemory = 256mb\n"), "{my}");

        let redis = render_managed(OverrideDialect::RedisConf, &overrides);
        assert!(!redis.contains("[mysqld]"), "{redis}");
        assert!(redis.contains("maxmemory 256mb\n"), "{redis}");

        let pg = render_managed(OverrideDialect::PostgresConf, &overrides);
        assert!(pg.contains("max_connections = '500'\n"), "{pg}");
    }

    #[test]
    fn render_managed_single_quotes_are_doubled_for_postgres() {
        let overrides = BTreeMap::from([("search_path".to_owned(), "it's mine".to_owned())]);
        let pg = render_managed(OverrideDialect::PostgresConf, &overrides);
        assert!(pg.contains("search_path = 'it''s mine'\n"), "{pg}");
    }

    #[test]
    fn render_managed_skips_invalid_and_reserved_entries() {
        let overrides = BTreeMap::from([
            ("max_connections".to_owned(), "500".to_owned()),
            ("bind_address".to_owned(), "0.0.0.0".to_owned()),
            ("datadir".to_owned(), "/tmp/x".to_owned()),
            ("bad name".to_owned(), "1".to_owned()),
            ("bad_value".to_owned(), "a\nb".to_owned()),
            ("quoted".to_owned(), "\"x".to_owned()),
        ]);
        let rendered = render_managed(OverrideDialect::MyCnf, &overrides);
        let directives: Vec<&str> = rendered
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with('['))
            .collect();
        assert_eq!(directives, vec!["max_connections = 500"]);
    }

    #[test]
    fn render_managed_of_an_empty_map_is_header_only() {
        for dialect in DIALECTS {
            let rendered = render_managed(dialect, &BTreeMap::new());
            assert!(
                rendered
                    .lines()
                    .all(|l| l.starts_with('#') || l == "[mysqld]"),
                "{dialect:?} {rendered}"
            );
            assert!(rendered.starts_with("# Managed by Yerd"), "{dialect:?}");
        }
    }

    #[test]
    fn local_stub_is_all_comments_apart_from_the_mysql_group() {
        for dialect in DIALECTS {
            let stub = render_local_stub(dialect);
            for line in stub.lines().filter(|l| !l.trim().is_empty()) {
                let allowed = line.starts_with('#')
                    || (dialect == OverrideDialect::MyCnf && line == "[mysqld]");
                assert!(allowed, "{dialect:?}: {line}");
            }
            assert!(stub.contains("yerd service restart"), "{dialect:?}");
            assert!(stub.contains("never rewrites it"), "{dialect:?}");
        }
        assert!(render_local_stub(OverrideDialect::MyCnf).contains("\n[mysqld]\n"));
        assert!(render_local_stub(OverrideDialect::PostgresConf).contains("postgresql.auto.conf"));
        assert!(render_local_stub(OverrideDialect::RedisConf).contains("save"));
    }

    #[test]
    fn scan_local_accepts_a_clean_file() {
        let cases: &[(OverrideDialect, &str)] = &[
            (
                OverrideDialect::MyCnf,
                "# a comment\n; another\n[mysqld]\n!includedir /x\n\nmax_connections = 500\nskip-external-locking\n",
            ),
            (
                OverrideDialect::PostgresConf,
                "# a comment\n\nwork_mem = 8MB\nmax_connections 200\n",
            ),
            (
                OverrideDialect::RedisConf,
                "# a comment\n\nmaxmemory 256mb\nsave 900 1\n",
            ),
        ];
        for (dialect, content) in cases {
            assert!(scan_local(*dialect, content).is_empty(), "{dialect:?}");
        }
        for dialect in DIALECTS {
            assert!(scan_local(dialect, "").is_empty(), "{dialect:?}");
            assert!(
                scan_local(dialect, &render_local_stub(dialect)).is_empty(),
                "{dialect:?}"
            );
        }
    }

    #[test]
    fn scan_local_flags_reserved_directives_with_their_hint() {
        let cases: &[(OverrideDialect, &str, usize, &str)] = &[
            (
                OverrideDialect::MyCnf,
                "bind_address = 0.0.0.0\n",
                1,
                "bind_address",
            ),
            (
                OverrideDialect::MyCnf,
                "# note\nskip-name-resolve\n",
                2,
                "skip-name-resolve",
            ),
            (OverrideDialect::PostgresConf, "\nport = 6000\n", 2, "port"),
            (
                OverrideDialect::RedisConf,
                "maxmemory 1gb\ndaemonize yes\n",
                2,
                "daemonize",
            ),
        ];
        for (dialect, content, line, key) in cases {
            let issues = scan_local(*dialect, content);
            assert_eq!(issues.len(), 1, "{dialect:?} {content:?}");
            let issue = issues.first().unwrap();
            assert_eq!(issue.line, *line);
            assert_eq!(issue.key.as_deref(), Some(*key));
            assert!(
                matches!(issue.problem, LocalOverrideProblem::Reserved { hint } if !hint.is_empty()),
                "{dialect:?} {content:?}"
            );
        }
    }

    #[test]
    fn scan_local_flags_lines_that_are_not_directives() {
        let cases: &[(OverrideDialect, &str, usize)] = &[
            (OverrideDialect::MyCnf, "this is not valid\n", 1),
            (OverrideDialect::MyCnf, "1bad = 2\n", 1),
            (OverrideDialect::PostgresConf, "just_a_key\n", 1),
            (OverrideDialect::PostgresConf, "[mysqld]\n", 1),
            (OverrideDialect::RedisConf, "maxmemory\n", 1),
            (OverrideDialect::RedisConf, "= 5\n", 1),
        ];
        for (dialect, content, line) in cases {
            let issues = scan_local(*dialect, content);
            assert_eq!(issues.len(), 1, "{dialect:?} {content:?}");
            let issue = issues.first().unwrap();
            assert_eq!(issue.line, *line, "{content:?}");
            assert_eq!(issue.key, None, "{content:?}");
            assert_eq!(
                issue.problem,
                LocalOverrideProblem::Malformed,
                "{content:?}"
            );
        }
    }

    #[test]
    fn clickhouse_xml_dialect_facts() {
        assert_eq!(
            dialect_for("clickhouse"),
            Some(OverrideDialect::ClickHouseXml)
        );
        assert_eq!(dialect_for("ClickHouse"), None);
        assert_eq!(file_ext(OverrideDialect::ClickHouseXml), "xml");
    }

    #[test]
    fn clickhouse_xml_reservations() {
        let cases: &[(&str, Option<&str>)] = &[
            ("http_port", Some("set-port <service>`")),
            ("HTTP_PORT", Some("set-port <service>`")),
            ("tcp_port", Some("--native")),
            ("mysql_port", Some("only the HTTP and native ports")),
            ("Listen_Host", Some("loopback")),
            ("path", Some("data directory")),
            ("logger", Some("yerd service logs")),
            ("logger.level", Some("yerd service logs")),
            ("LOGGER.level", Some("yerd service logs")),
            ("users", Some("default user")),
            ("user_directories", Some("default user")),
            ("include_from", Some("50-local file")),
            ("backups", Some("snapshots directory")),
            ("merge_tree.parts_to_throw_insert", Some("50-local.xml")),
            ("profiles.default", Some("50-local.xml")),
            ("max_server_memory_usage", None),
            ("mark_cache_size", None),
            ("max_concurrent_queries", None),
        ];
        for (name, want) in cases {
            let got = reserved(OverrideDialect::ClickHouseXml, name);
            match want {
                Some(fragment) => assert!(
                    got.is_some_and(|hint| hint.contains(fragment)),
                    "{name}: {got:?}"
                ),
                None => assert!(got.is_none(), "{name}: {got:?}"),
            }
        }
    }

    #[test]
    fn clickhouse_xml_values_accept_quotes() {
        for value in ["it's", "\"quoted\"", "a<b&c>d"] {
            assert!(
                validate_value(OverrideDialect::ClickHouseXml, value).is_ok(),
                "{value:?}"
            );
        }
    }

    #[test]
    fn clickhouse_xml_values_refuse_xml_forbidden_characters() {
        for value in ["a\u{FFFE}b", "\u{FFFF}", "a\u{1}b", "a\u{85}b"] {
            assert_eq!(
                validate_value(OverrideDialect::ClickHouseXml, value),
                Err(OverrideError::Value {
                    reason: OverrideValueErrorReason::IllegalCharacter
                }),
                "{value:?}"
            );
        }
        assert!(validate_value(OverrideDialect::PostgresConf, "a\u{FFFE}b").is_ok());
        assert!(validate_value(OverrideDialect::ClickHouseXml, "caf\u{e9} \u{FFFD}").is_ok());
    }

    #[test]
    fn xml_escape_escapes_markup_characters() {
        let cases: &[(&str, &str)] = &[
            ("plain", "plain"),
            ("a<b", "a&lt;b"),
            ("a>b", "a&gt;b"),
            ("a&b", "a&amp;b"),
            ("&lt;", "&amp;lt;"),
            ("'\"", "'\""),
        ];
        for (input, want) in cases {
            assert_eq!(xml_escape(input), *want, "{input:?}");
        }
    }

    #[test]
    fn render_managed_clickhouse_xml_escapes_and_skips() {
        let overrides = BTreeMap::from([
            (
                "max_server_memory_usage".to_owned(),
                " 3000000000 ".to_owned(),
            ),
            ("display_name".to_owned(), "a<b&c>".to_owned()),
            ("http_port".to_owned(), "9999".to_owned()),
            ("logger.level".to_owned(), "debug".to_owned()),
            (
                "merge_tree.parts_to_throw_insert".to_owned(),
                "500".to_owned(),
            ),
        ]);
        let xml = render_managed(OverrideDialect::ClickHouseXml, &overrides);
        assert!(xml.starts_with("<!--"), "{xml}");
        assert!(
            xml.contains(
                "<clickhouse>\n    <display_name>a&lt;b&amp;c&gt;</display_name>\n    <max_server_memory_usage>3000000000</max_server_memory_usage>\n</clickhouse>\n"
            ),
            "{xml}"
        );
        assert!(!xml.contains("http_port"), "{xml}");
        assert!(!xml.contains("logger"), "{xml}");
        assert!(!xml.contains("merge_tree"), "{xml}");
    }

    #[test]
    fn render_managed_clickhouse_xml_of_an_empty_map() {
        let xml = render_managed(OverrideDialect::ClickHouseXml, &BTreeMap::new());
        assert!(xml.contains("<clickhouse>\n</clickhouse>"), "{xml}");
        let comment = xml.split("-->").next().unwrap().trim_start_matches("<!--");
        assert!(!comment.contains("--"), "{xml}");
    }

    #[test]
    fn clickhouse_local_stub_is_valid_xml_with_an_empty_root() {
        let stub = render_local_stub(OverrideDialect::ClickHouseXml);
        assert!(stub.starts_with("<!--"), "{stub}");
        assert!(stub.ends_with("<clickhouse>\n</clickhouse>\n"), "{stub}");
        let (comment, _) = stub.trim_start_matches("<!--").split_once("-->").unwrap();
        assert!(!comment.contains("--"), "{stub}");
        assert!(stub.contains("yerd service restart"));
        assert!(stub.contains("never rewrites it"));
        assert!(scan_local(OverrideDialect::ClickHouseXml, &stub).is_empty());
    }

    #[test]
    fn scan_local_xml_flags_reserved_children_and_bad_nesting() {
        type Case<'a> = (&'a str, &'a [(usize, Option<&'a str>)]);
        let cases: &[Case] = &[
            ("<clickhouse>\n</clickhouse>\n", &[]),
            ("", &[]),
            (
                "<clickhouse>\n  <http_port>1</http_port>\n</clickhouse>\n",
                &[(2, Some("http_port"))],
            ),
            (
                "<clickhouse>\n  <logger>\n    <level>debug</level>\n  </logger>\n</clickhouse>\n",
                &[(2, Some("logger"))],
            ),
            (
                "<clickhouse>\n  <merge_tree>\n    <path>x</path>\n  </merge_tree>\n</clickhouse>\n",
                &[],
            ),
            (
                "<clickhouse>\n  <!-- <http_port>1</http_port>\n  -->\n</clickhouse>\n",
                &[],
            ),
            (
                "<?xml version=\"1.0\"?>\n<clickhouse>\n  <tcp_port>9001</tcp_port>\n</clickhouse>\n",
                &[(3, Some("tcp_port"))],
            ),
            (
                "<clickhouse>\n  <remote_servers/>\n  <listen_host />\n  <max_threads>2</max_threads>\n</clickhouse>\n",
                &[(3, Some("listen_host"))],
            ),
            (
                "<clickhouse>\n  <max_threads>2</max_threads>\n",
                &[(2, None)],
            ),
            ("</clickhouse>\n", &[(1, None)]),
        ];
        for (content, want) in cases {
            let issues = scan_local(OverrideDialect::ClickHouseXml, content);
            let got: Vec<(usize, Option<&str>)> = issues
                .iter()
                .map(|issue| (issue.line, issue.key.as_deref()))
                .collect();
            assert_eq!(got, *want, "{content:?}");
            for issue in &issues {
                let reserved_with_hint = matches!(issue.problem, LocalOverrideProblem::Reserved { hint } if !hint.is_empty());
                assert_eq!(reserved_with_hint, issue.key.is_some(), "{content:?}");
            }
        }
    }

    #[test]
    fn elasticsearch_yml_dialect_facts() {
        let cases: &[(OverrideDialect, &str, bool)] = &[
            (OverrideDialect::MyCnf, "cnf", false),
            (OverrideDialect::PostgresConf, "conf", false),
            (OverrideDialect::RedisConf, "conf", false),
            (OverrideDialect::ClickHouseXml, "xml", false),
            (OverrideDialect::ElasticsearchYml, "yml", true),
        ];
        for (dialect, ext, inlines) in cases {
            assert_eq!(file_ext(*dialect), *ext, "{dialect:?}");
            assert_eq!(inlines_sidecars(*dialect), *inlines, "{dialect:?}");
        }
        assert_eq!(
            dialect_for("elasticsearch"),
            Some(OverrideDialect::ElasticsearchYml)
        );
        assert_eq!(dialect_for("Elasticsearch"), None);
        assert_eq!(dialect_for("opensearch"), None);
    }

    #[test]
    fn elasticsearch_yml_reservations() {
        let cases: &[(&str, Option<&str>)] = &[
            ("http.port", Some("set-port <service>`")),
            ("HTTP.Port", Some("set-port <service>`")),
            ("network.host", Some("loopback")),
            ("transport.port", Some("ephemeral loopback port")),
            ("path.data", Some("data directory")),
            ("path.logs", Some("yerd service logs")),
            ("discovery.type", Some("single-node")),
            ("cluster.name", Some("single local node")),
            ("xpack.security.enabled", Some("security off")),
            ("XPACK.Security.Enabled", Some("security off")),
            ("xpack.security.http.ssl.enabled", Some("security off")),
            ("xpack.ml.enabled", Some("machine learning off")),
            ("ingest.geoip.downloader.enabled", Some("outbound")),
            ("indices.memory.index_buffer_size", None),
            ("cluster.routing.allocation.disk.threshold_enabled", None),
            ("xpack.security", None),
            ("xpack.monitoring.enabled", None),
            ("http.bind_host.0", Some("loopback")),
            ("network.host.1", Some("loopback")),
            ("network.host.0.1", Some("loopback")),
            ("discovery.seed_hosts.0", Some("single-node")),
            ("HTTP.Bind_Host.0", Some("loopback")),
            (
                "xpack.security.transport.ssl.enabled.0",
                Some("security off"),
            ),
            ("transport.profiles.default.bind_host", Some("loopback")),
            ("transport.profiles.client.port", Some("loopback")),
            ("Transport.Profiles.client.port", Some("loopback")),
            ("foo.0", None),
            ("http.bind_host.x", None),
            ("transport.profiles", None),
        ];
        for (name, want) in cases {
            let got = reserved(OverrideDialect::ElasticsearchYml, name);
            match want {
                Some(fragment) => assert!(
                    got.is_some_and(|hint| hint.contains(fragment)),
                    "{name}: {got:?}"
                ),
                None => assert!(got.is_none(), "{name}: {got:?}"),
            }
        }
    }

    #[test]
    fn elasticsearch_yml_values_accept_quotes_and_render_escaped() {
        for value in ["it's", "\"quoted\"", "a\"b\\c"] {
            assert!(
                validate_value(OverrideDialect::ElasticsearchYml, value).is_ok(),
                "{value:?}"
            );
        }
        let overrides = BTreeMap::from([("node.attr.tag".to_owned(), "a\"b\\c".to_owned())]);
        let rendered = render_managed(OverrideDialect::ElasticsearchYml, &overrides);
        assert!(
            rendered.contains("node.attr.tag: \"a\\\"b\\\\c\"\n"),
            "{rendered}"
        );
    }

    #[test]
    fn yaml_quote_escapes_backslash_and_double_quote() {
        let cases: &[(&str, &str)] = &[
            ("a\nb", "\"a\\nb\""),
            ("a\rb", "\"a\\rb\""),
            ("a\tb", "\"a\\tb\""),
            ("/data\n/x", "\"/data\\n/x\""),
            ("plain", "\"plain\""),
            ("", "\"\""),
            ("20%", "\"20%\""),
            ("a\"b", "\"a\\\"b\""),
            ("a\\b", "\"a\\\\b\""),
            ("it's", "\"it's\""),
            (
                "/Users/x/Library/Application Support",
                "\"/Users/x/Library/Application Support\"",
            ),
        ];
        for (input, want) in cases {
            assert_eq!(yaml_quote(input), *want, "{input:?}");
        }
    }

    #[test]
    fn render_managed_elasticsearch_yml_skips_reserved_and_invalid_entries() {
        let overrides = BTreeMap::from([
            (
                "indices.memory.index_buffer_size".to_owned(),
                " 20% ".to_owned(),
            ),
            ("http.port".to_owned(), "9300".to_owned()),
            (
                "xpack.security.http.ssl.enabled".to_owned(),
                "true".to_owned(),
            ),
            ("bad name".to_owned(), "1".to_owned()),
            ("bad_value".to_owned(), "a\nb".to_owned()),
        ]);
        let rendered = render_managed(OverrideDialect::ElasticsearchYml, &overrides);
        assert!(rendered.starts_with("# Managed by Yerd"), "{rendered}");
        let settings: Vec<&str> = rendered.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(settings, vec!["indices.memory.index_buffer_size: \"20%\""]);
        assert!(rendered.contains("50-local.yml"), "{rendered}");
    }

    #[test]
    fn elasticsearch_local_stub_is_all_comments() {
        let stub = render_local_stub(OverrideDialect::ElasticsearchYml);
        for line in stub.lines().filter(|l| !l.trim().is_empty()) {
            assert!(line.starts_with('#'), "{line}");
        }
        assert!(stub.contains("yerd service restart"));
        assert!(stub.contains("never rewrites it"));
        assert!(stub.contains("duplicate key"));
        assert!(scan_local(OverrideDialect::ElasticsearchYml, &stub).is_empty());
    }

    #[test]
    fn scan_local_elasticsearch_yml_reads_flat_settings_only() {
        type Case<'a> = (&'a str, &'a [(usize, Option<&'a str>)]);
        let cases: &[Case] = &[
            ("", &[]),
            ("# mine\nhttp.port: 9300\n", &[(2, Some("http.port"))]),
            (
                "xpack.security.http.ssl.enabled: true\n",
                &[(1, Some("xpack.security.http.ssl.enabled"))],
            ),
            ("indices.memory.index_buffer_size: 20%\n", &[]),
            ("xpack:\n  security:\n    enabled: true\n", &[]),
            ("foo:\n  http.port: 1\n", &[]),
            ("tags:\n- a\n- b\n", &[]),
            ("---\nnode.attr.x: y\n...\n", &[]),
            ("# http.port: 1\n", &[]),
            ("garbage\n", &[(1, None)]),
            ("1bad: x\n", &[(1, None)]),
        ];
        for (content, want) in cases {
            let issues = scan_local(OverrideDialect::ElasticsearchYml, content);
            let got: Vec<(usize, Option<&str>)> = issues
                .iter()
                .map(|issue| (issue.line, issue.key.as_deref()))
                .collect();
            assert_eq!(got, *want, "{content:?}");
            for issue in &issues {
                let reserved_with_hint = matches!(issue.problem, LocalOverrideProblem::Reserved { hint } if !hint.is_empty());
                assert_eq!(reserved_with_hint, issue.key.is_some(), "{content:?}");
            }
        }
    }

    #[test]
    fn error_display_non_empty() {
        for r in [
            OverrideNameErrorReason::Empty,
            OverrideNameErrorReason::TooLong,
            OverrideNameErrorReason::IllegalStart,
            OverrideNameErrorReason::IllegalCharacter,
        ] {
            assert!(!r.to_string().is_empty());
        }
        for r in [
            OverrideValueErrorReason::Empty,
            OverrideValueErrorReason::TooLong,
            OverrideValueErrorReason::IllegalCharacter,
            OverrideValueErrorReason::Quote,
        ] {
            assert!(!r.to_string().is_empty());
        }
        for p in [
            LocalOverrideProblem::Reserved { hint: "hint" },
            LocalOverrideProblem::Malformed,
        ] {
            assert!(!p.to_string().is_empty());
        }
        assert!(!OverrideError::Name {
            reason: OverrideNameErrorReason::Empty
        }
        .to_string()
        .is_empty());
        assert!(!OverrideError::Value {
            reason: OverrideValueErrorReason::Quote
        }
        .to_string()
        .is_empty());
    }
}
