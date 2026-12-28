//! Engine client tools exposed on the user's `PATH`.
//!
//! Each engine lists a curated set of client binaries (`mysql`, `pg_dump`,
//! `valkey-cli`, ...) through [`ServiceDefinition::client_tools`]. The daemon
//! links every listed name in `{data}/bin` to the `yerd` multi-call binary,
//! which on invocation picks the version Yerd runs, adds connection defaults the
//! user has not set, and `exec`s the real binary from that version's install.
//! Resolving at call time keeps the commands working across version changes.
//!
//! Pure: no I/O. Environment lookups are injected by the caller.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;
use std::sync::Arc;

use crate::service::{ServiceDefinition, ServiceRegistry};
use crate::version::ServiceVersion;

/// Valkey's default port; the shim leaves `valkey-cli` argv alone on it.
const VALKEY_DEFAULT_PORT: u16 = 6379;

/// Flags that tell `valkey-cli` where to connect, so the shim adds no `-p`.
const VALKEY_TARGET_FLAGS: [&str; 4] = ["-h", "-p", "-s", "-u"];

/// `MongoDB`'s default port; the shim leaves `mongosh` argv alone on it.
const MONGODB_DEFAULT_PORT: u16 = 27017;

/// URI schemes `mongosh` accepts as a connection string.
const MONGODB_URI_SCHEMES: [&str; 2] = ["mongodb://", "mongodb+srv://"];

/// Flags that tell `mongosh` where to connect, so the shim adds no `--port`.
const MONGOSH_TARGET_FLAGS: [&str; 2] = ["--host", "--port"];

/// `mongosh` flags whose next argument is their value (from `mongosh --help`
/// and mongosh's own option schema, plus the deprecated `--ssl*` aliases), so a
/// script, file path, URL or password containing `:` or `/` is never read as a
/// positional server address. Flags that may also be booleans (`--json`,
/// `--oidcDumpTokens`) take their value through `=` and are not listed.
const MONGOSH_VALUE_FLAGS: &[&str] = &[
    "-f",
    "--file",
    "--eval",
    "-u",
    "--username",
    "-p",
    "--password",
    "--authenticationDatabase",
    "--authenticationMechanism",
    "--awsIamSessionToken",
    "--gssapiServiceName",
    "--gssapiHostName",
    "--sspiHostnameCanonicalization",
    "--sspiRealmOverride",
    "--tlsCertificateKeyFile",
    "--tlsCertificateKeyFilePassword",
    "--tlsCAFile",
    "--tlsCertificateSelector",
    "--tlsCRLFile",
    "--tlsDisabledProtocols",
    "--sslPEMKeyFile",
    "--sslPEMKeyPassword",
    "--sslCAFile",
    "--sslCertificateSelector",
    "--sslCRLFile",
    "--sslDisabledProtocols",
    "--apiVersion",
    "--awsAccessKeyId",
    "--awsSecretAccessKey",
    "--awsSessionToken",
    "--keyVaultNamespace",
    "--kmsURL",
    "--cryptSharedLibPath",
    "--csfleLibraryPath",
    "--browser",
    "--db",
    "--locale",
    "--jsContext",
    "--oidcFlows",
    "--oidcRedirectUri",
    "--oidcRedirectUrl",
];

/// Value flags whose value `mongosh` lets you leave out (it prompts instead).
const MONGOSH_OPTIONAL_VALUE_FLAGS: [&str; 2] = ["-p", "--password"];

/// File name endings `mongosh` runs as scripts rather than reading as an address.
const MONGOSH_SCRIPT_SUFFIXES: [&str; 2] = [".js", ".mongodb"];

/// Flags that tell `clickhouse-client` where to connect, so the shim adds
/// neither `--host` nor `--port`.
const CLICKHOUSE_TARGET_FLAGS: [&str; 3] = ["--host", "--port", "--connection"];

/// `clickhouse-client` flags whose next argument is query text, which is never
/// read as a target flag.
const CLICKHOUSE_QUERY_FLAGS: [&str; 2] = ["--query", "-q"];

/// Prefixes of `clickhouse-client`'s query parameter flags
/// (`--param_<name> <value>`), whose bare form takes the next argument as the
/// value.
const CLICKHOUSE_PARAM_PREFIXES: [&str; 2] = ["--param_", "--param-"];

/// The scheme of a `clickhouse-client` connection string, accepted as its
/// first argument (`clickhouse://host:port`).
const CLICKHOUSE_URI_SCHEME: &str = "clickhouse:";

/// URI schemes libpq accepts as a connection string.
const POSTGRES_URI_SCHEMES: [&str; 2] = ["postgresql://", "postgres://"];

/// Connection parameters that point libpq at a server: a host, or a service
/// file entry that may name one.
const POSTGRES_TARGET_KEYS: [&str; 3] = ["host", "hostaddr", "service"];

/// How a client shim points an engine's clients at Yerd's instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientDefaults {
    /// `MySQL`/`MariaDB`: export `MYSQL_UNIX_PORT` as Yerd's socket when unset.
    MySqlSocket,
    /// Postgres: export `PGHOST`, `PGPORT` and `PGUSER` (as `postgres`) when each is
    /// unset and no argument or env var names a host.
    Postgres,
    /// Valkey: prepend `-p <port>` on a non-default port when no target flag is given.
    Valkey,
    /// `mongosh`: prepend `--port <port>` on a non-default port when no argument
    /// names a target.
    Mongosh,
    /// `clickhouse-client`: prepend `--host 127.0.0.1 --port <port>` when no
    /// argument names a target. `127.0.0.1` because the server does not listen
    /// on `::1`, and `port` is the native port ([`target_port`]).
    ClickHouse,
}

/// The client binaries an engine exposes and how they default their connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientTools {
    /// Client executables in the install's `bin/` dir. Never server or init tools.
    pub binaries: &'static [&'static str],
    /// The connection-default rule applied to every binary in the set.
    pub defaults: ClientDefaults,
}

/// What a client shim adds before `exec`ing the real binary.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConnectionPlan {
    /// Arguments inserted ahead of the user's own.
    pub leading_args: Vec<String>,
    /// Environment variables to set on the child.
    pub env: Vec<(&'static str, OsString)>,
}

/// The `{data}/bin` names to link to the `yerd` binary and the ones to remove.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShimPlan {
    /// Client names of engines with at least one installed version.
    pub link: Vec<&'static str>,
    /// Client names of engines with nothing installed.
    pub prune: Vec<&'static str>,
}

/// The engine whose [`ClientTools`] lists `name`, if any.
#[must_use]
pub fn owning_engine(registry: &ServiceRegistry, name: &str) -> Option<Arc<dyn ServiceDefinition>> {
    registry
        .iter()
        .find(|def| {
            def.client_tools()
                .is_some_and(|tools| tools.binaries.contains(&name))
        })
        .map(Arc::clone)
}

/// The version Yerd runs: `configured` when it parses and is installed, else the
/// newest installed version. `None` when nothing is installed.
#[must_use]
pub fn select_version(
    installed: Vec<ServiceVersion>,
    configured: Option<&str>,
) -> Option<ServiceVersion> {
    if let Some(v) = configured.and_then(|c| c.parse::<ServiceVersion>().ok()) {
        if installed.contains(&v) {
            return Some(v);
        }
    }
    installed.into_iter().max()
}

/// The connection defaults for one client invocation. A default is added only
/// when the user has not already set the matching variable, or a flag naming the
/// target. Postgres `PGUSER` is added even alongside `-U` or a connection string
/// with a user, because libpq ranks those above environment variables. Either
/// way the user's own configuration always wins.
#[must_use]
pub fn connection_plan(
    defaults: ClientDefaults,
    port: u16,
    socket: &Path,
    args: &[OsString],
    env_is_set: &dyn Fn(&str) -> bool,
) -> ConnectionPlan {
    let mut plan = ConnectionPlan::default();
    match defaults {
        ClientDefaults::MySqlSocket => {
            if !env_is_set("MYSQL_UNIX_PORT") {
                plan.env
                    .push(("MYSQL_UNIX_PORT", socket.as_os_str().to_owned()));
            }
        }
        ClientDefaults::Postgres => add_postgres_defaults(&mut plan, port, args, env_is_set),
        ClientDefaults::Valkey => {
            if port != VALKEY_DEFAULT_PORT && !valkey_names_target(args) {
                plan.leading_args = vec!["-p".to_owned(), port.to_string()];
            }
        }
        ClientDefaults::Mongosh => {
            if port != MONGODB_DEFAULT_PORT && !mongosh_names_target(args) {
                plan.leading_args = vec!["--port".to_owned(), port.to_string()];
            }
        }
        ClientDefaults::ClickHouse => {
            if !clickhouse_names_target(args) {
                plan.leading_args = vec![
                    "--host".to_owned(),
                    "127.0.0.1".to_owned(),
                    "--port".to_owned(),
                    port.to_string(),
                ];
            }
        }
    }
    plan
}

/// The port a type's client shim connects to: the instance's effective second
/// port for a type with one (`ClickHouse`'s native port), else the primary
/// `port`.
#[must_use]
pub fn target_port(def: &dyn ServiceDefinition, port: u16, secondary_port: Option<u16>) -> u16 {
    def.default_secondary_port()
        .map_or(port, |default| secondary_port.unwrap_or(default))
}

/// Whether `clickhouse-client` arguments name the server: a leading
/// `clickhouse:` connection string, `--host`, `--port` or `--connection`
/// (bare or `=` form), or `-h` (also attached, `-hdb`). The value after
/// `--query`/`-q` is query text and the value after a bare `--param_<name>` is
/// a parameter value; both are skipped.
fn clickhouse_names_target(args: &[OsString]) -> bool {
    if args
        .first()
        .and_then(|a| a.to_str())
        .is_some_and(|a| a.starts_with(CLICKHOUSE_URI_SCHEME))
    {
        return true;
    }
    let mut skip_next = false;
    for arg in args {
        if std::mem::take(&mut skip_next) {
            continue;
        }
        let Some(arg) = arg.to_str() else {
            continue;
        };
        let bare_param = CLICKHOUSE_PARAM_PREFIXES
            .iter()
            .any(|prefix| arg.starts_with(prefix) && !arg.contains('='));
        if CLICKHOUSE_QUERY_FLAGS.contains(&arg) || bare_param {
            skip_next = true;
            continue;
        }
        let long_target = CLICKHOUSE_TARGET_FLAGS.iter().any(|flag| {
            arg == *flag
                || arg
                    .strip_prefix(flag)
                    .is_some_and(|rest| rest.starts_with('='))
        });
        if long_target || (arg.starts_with("-h") && !arg.starts_with("--")) {
            return true;
        }
    }
    false
}

fn add_postgres_defaults(
    plan: &mut ConnectionPlan,
    port: u16,
    args: &[OsString],
    env_is_set: &dyn Fn(&str) -> bool,
) {
    let env_host = env_is_set("PGHOST") || env_is_set("PGHOSTADDR") || env_is_set("PGSERVICE");
    if env_host || args.iter().any(names_postgres_host) {
        return;
    }
    plan.env.push(("PGHOST", OsString::from("127.0.0.1")));
    if !env_is_set("PGPORT") {
        plan.env.push(("PGPORT", OsString::from(port.to_string())));
    }
    if !env_is_set("PGUSER") {
        plan.env.push(("PGUSER", OsString::from("postgres")));
    }
}

fn valkey_names_target(args: &[OsString]) -> bool {
    args.iter()
        .any(|a| VALKEY_TARGET_FLAGS.iter().any(|f| a.as_os_str() == *f))
}

/// Whether `mongosh` arguments name the server, or ask for no server
/// (`--nodb`): a `--host`/`--port` flag (bare or `=` form), or a first
/// positional that is an address. Like `mongosh` itself, only the first
/// positional can be the connection target, and a first positional ending in
/// `.js`/`.mongodb` makes every positional a script. The value after a
/// [`MONGOSH_VALUE_FLAGS`] flag is skipped, so `--eval 'db.t.find({a: 1})'`
/// still gets Yerd's port, except that `-p`/`--password` followed by another
/// flag means the password was left out (`mongosh` prompts for it).
fn mongosh_names_target(args: &[OsString]) -> bool {
    let mut pending_flag: Option<&str> = None;
    let mut first_positional = None;
    for arg in args {
        let normalized = arg.to_str().map(long_flag);
        let text = normalized.as_deref();
        if let Some(flag) = pending_flag.take() {
            let omitted = MONGOSH_OPTIONAL_VALUE_FLAGS.contains(&flag)
                && text.is_some_and(|a| a.starts_with('-'));
            if !omitted {
                continue;
            }
        }
        if text.is_some_and(|a| a.starts_with('-')) {
            if text.is_some_and(|a| a == "--nodb" || is_mongosh_target_flag(a)) {
                return true;
            }
            pending_flag = text
                .and_then(|a| MONGOSH_VALUE_FLAGS.iter().find(|f| **f == a))
                .copied();
            continue;
        }
        first_positional.get_or_insert(arg.to_str());
    }
    first_positional.flatten().is_some_and(is_mongosh_address)
}

/// `arg` with a single-dash long option (`-eval`, `-host=x`) spelled with two
/// dashes, since `mongosh` turns off short-option grouping and reads both the
/// same. Single-letter flags (`-p`, `-f`) and everything else are unchanged.
fn long_flag(arg: &str) -> Cow<'_, str> {
    match arg.strip_prefix('-') {
        Some(rest) if !rest.starts_with('-') && rest.chars().nth(1).is_some() => {
            Cow::Owned(format!("--{rest}"))
        }
        _ => Cow::Borrowed(arg),
    }
}

/// `--host`/`--port`, bare or in `=` form.
fn is_mongosh_target_flag(arg: &str) -> bool {
    MONGOSH_TARGET_FLAGS.iter().any(|flag| {
        arg == *flag
            || arg
                .strip_prefix(flag)
                .is_some_and(|rest| rest.starts_with('='))
    })
}

fn is_mongosh_script(arg: &str) -> bool {
    MONGOSH_SCRIPT_SUFFIXES
        .iter()
        .any(|suffix| arg.ends_with(suffix))
}

/// A `mongodb://`/`mongodb+srv://` URI (checked first, so a URI whose query
/// ends in `.js` still counts), or a `host:port/db` style address that isn't a
/// script file.
fn is_mongosh_address(arg: &str) -> bool {
    MONGODB_URI_SCHEMES
        .iter()
        .any(|scheme| arg.starts_with(scheme))
        || (!is_mongosh_script(arg) && arg.contains([':', '/']))
}

/// Whether a Postgres client argument names the server host: `-h`/`--host`, a
/// `host=`/`hostaddr=`/`service=` connection string (bare, or after `--dbname=`
/// or an attached `-d`), or a URI with a host or one of those query keys. The
/// shim then adds none of `PGHOST`, `PGPORT` or `PGUSER`, since libpq would
/// apply Yerd's port and user to the user's host.
fn names_postgres_host(arg: &OsString) -> bool {
    let Some(arg) = arg.to_str() else {
        return false;
    };
    if arg == "--host" || arg.starts_with("--host=") || arg.starts_with("-h") {
        return true;
    }
    let value = arg
        .strip_prefix("--dbname=")
        .or_else(|| arg.strip_prefix("-d"))
        .unwrap_or(arg);
    conninfo_names_target(value) || uri_names_host(value)
}

/// Whether a `key=value` conninfo string sets a [`POSTGRES_TARGET_KEYS`] key.
/// Follows libpq's grammar: whitespace may surround `=`, and a value may be
/// single-quoted with backslash escapes, so `application_name='a host=b'` does
/// not count. Input that is not a conninfo string (no `=` after the first
/// word) yields `false`.
fn conninfo_names_target(value: &str) -> bool {
    let mut chars = value.chars().peekable();
    loop {
        skip_whitespace(&mut chars);
        if chars.peek().is_none() {
            return false;
        }
        let mut key = String::new();
        while let Some(c) = chars.next_if(|c| *c != '=' && !c.is_whitespace()) {
            key.push(c);
        }
        skip_whitespace(&mut chars);
        if chars.next_if_eq(&'=').is_none() {
            return false;
        }
        if POSTGRES_TARGET_KEYS.contains(&key.as_str()) {
            return true;
        }
        skip_whitespace(&mut chars);
        skip_conninfo_value(&mut chars);
    }
}

fn skip_whitespace(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    while chars.next_if(|c| c.is_whitespace()).is_some() {}
}

fn skip_conninfo_value(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    if chars.next_if_eq(&'\'').is_some() {
        while let Some(c) = chars.next() {
            match c {
                '\\' => {
                    chars.next();
                }
                '\'' => return,
                _ => {}
            }
        }
        return;
    }
    while let Some(c) = chars.next_if(|c| !c.is_whitespace()) {
        if c == '\\' {
            chars.next();
        }
    }
}

/// Whether a URI query `key=value` pair sets a [`POSTGRES_TARGET_KEYS`] key.
fn is_target_key(kv: &str) -> bool {
    kv.split_once('=')
        .is_some_and(|(key, _)| POSTGRES_TARGET_KEYS.contains(&key))
}

fn uri_names_host(value: &str) -> bool {
    let Some(rest) = POSTGRES_URI_SCHEMES
        .iter()
        .find_map(|scheme| value.strip_prefix(scheme))
    else {
        return false;
    };
    let authority = rest.split(['/', '?']).next().unwrap_or_default();
    let host_port = authority.rsplit('@').next().unwrap_or_default();
    let has_host = !host_port.is_empty() && !host_port.starts_with(':');
    let query_host = rest
        .split_once('?')
        .is_some_and(|(_, query)| query.split('&').any(is_target_key));
    has_host || query_host
}

/// Split every engine's client names into those to link and those to prune. A
/// name is linked when its engine has an installed version and `has_client`
/// reports the binary in at least one of them, so a build that lacks a client
/// never shadows one installed another way. With nothing installed, `link` is
/// empty. `has_client(engine id, client name)` is the caller's I/O seam.
#[must_use]
pub fn shim_plan(
    registry: &ServiceRegistry,
    installed: &BTreeMap<String, Vec<ServiceVersion>>,
    has_client: &dyn Fn(&str, &str) -> bool,
) -> ShimPlan {
    let mut plan = ShimPlan::default();
    for def in registry.iter() {
        let Some(tools) = def.client_tools() else {
            continue;
        };
        let present = installed.get(def.id()).is_some_and(|v| !v.is_empty());
        for &name in tools.binaries {
            if present && has_client(def.id(), name) {
                plan.link.push(name);
            } else {
                plan.prune.push(name);
            }
        }
    }
    plan
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    type PostgresCase = (&'static [&'static str], Vec<(&'static str, OsString)>);

    fn ver(s: &str) -> ServiceVersion {
        s.parse().unwrap()
    }

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    fn env_of(set: &'static [&'static str]) -> impl Fn(&str) -> bool {
        move |k: &str| set.contains(&k)
    }

    fn sock() -> PathBuf {
        PathBuf::from("/run/yerd/services/mysql/mysql.sock")
    }

    #[test]
    fn mysql_socket_exports_socket_and_never_touches_argv() {
        let cases: &[&[&str]] = &[
            &[],
            &["-u", "root", "db"],
            &["-h", "127.0.0.1"],
            &["--defaults-file=x"],
        ];
        for a in cases {
            let plan = connection_plan(
                ClientDefaults::MySqlSocket,
                3306,
                &sock(),
                &args(a),
                &env_of(&[]),
            );
            assert_eq!(
                plan,
                ConnectionPlan {
                    leading_args: vec![],
                    env: vec![("MYSQL_UNIX_PORT", sock().into_os_string())],
                },
                "args {a:?}"
            );
        }
    }

    #[test]
    fn mysql_socket_keeps_user_value() {
        let plan = connection_plan(
            ClientDefaults::MySqlSocket,
            3307,
            &sock(),
            &args(&["-u", "root"]),
            &env_of(&["MYSQL_UNIX_PORT"]),
        );
        assert_eq!(plan, ConnectionPlan::default());
    }

    #[test]
    fn postgres_env_host_suppresses_all_defaults() {
        let host = ("PGHOST", OsString::from("127.0.0.1"));
        let port = ("PGPORT", OsString::from("5433"));
        let user = ("PGUSER", OsString::from("postgres"));
        let cases: &[PostgresCase] = &[
            (&[], vec![host.clone(), port.clone(), user.clone()]),
            (&["PGHOST"], vec![]),
            (&["PGHOSTADDR"], vec![]),
            (&["PGPORT"], vec![host.clone(), user.clone()]),
            (&["PGHOST", "PGPORT"], vec![]),
            (&["PGUSER"], vec![host.clone(), port.clone()]),
            (&["PGPORT", "PGUSER"], vec![host.clone()]),
            (&["PGHOST", "PGUSER"], vec![]),
            (&["PGSERVICE"], vec![]),
        ];
        for (set, want) in cases {
            let plan = connection_plan(
                ClientDefaults::Postgres,
                5433,
                &sock(),
                &args(&["-p", "9999"]),
                &env_of(set),
            );
            assert!(plan.leading_args.is_empty(), "set {set:?}");
            assert_eq!(&plan.env, want, "set {set:?}");
        }
    }

    #[test]
    fn valkey_prepends_port_only_off_default_and_untargeted() {
        let p = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
        let cases: &[(u16, &[&str], Vec<String>)] = &[
            (6379, &[], vec![]),
            (6379, &["ping"], vec![]),
            (6380, &[], p(&["-p", "6380"])),
            (6380, &["ping"], p(&["-p", "6380"])),
            (6380, &["-h", "10.0.0.1"], vec![]),
            (6380, &["-p", "7000"], vec![]),
            (6380, &["-s", "/tmp/v.sock"], vec![]),
            (6380, &["-u", "redis://x"], vec![]),
        ];
        for (port, a, want) in cases {
            let plan = connection_plan(
                ClientDefaults::Valkey,
                *port,
                &sock(),
                &args(a),
                &env_of(&[]),
            );
            assert_eq!(&plan.leading_args, want, "port {port} args {a:?}");
            assert!(plan.env.is_empty());
        }
    }

    #[test]
    fn clickhouse_prepends_host_and_port_only_when_untargeted() {
        let both = |port: &str| {
            ["--host", "127.0.0.1", "--port", port]
                .iter()
                .map(|s| (*s).to_owned())
                .collect::<Vec<String>>()
        };
        let cases: &[(u16, &[&str], Vec<String>)] = &[
            (9000, &[], both("9000")),
            (9100, &[], both("9100")),
            (9000, &["--query", "SELECT 1"], both("9000")),
            (9000, &["--query", "--host"], both("9000")),
            (9000, &["-q", "--port=1"], both("9000")),
            (9000, &["--multiline"], both("9000")),
            (9000, &["--host", "x"], vec![]),
            (9000, &["--host=x"], vec![]),
            (9000, &["--port=9000"], vec![]),
            (9000, &["--port", "9"], vec![]),
            (9000, &["-hfoo"], vec![]),
            (9000, &["-h", "foo"], vec![]),
            (9000, &["--connection", "c"], vec![]),
            (9000, &["--connection=c"], vec![]),
            (9000, &["--param_label", "--host"], both("9000")),
            (9000, &["--param_label=--host"], both("9000")),
            (9000, &["--param-label", "-hx"], both("9000")),
            (9000, &["--param_label", "v", "--host", "x"], vec![]),
            (9000, &["clickhouse://db:9440"], vec![]),
            (9000, &["clickhouse:"], vec![]),
            (9000, &["--multiline", "clickhouse://db"], both("9000")),
        ];
        for (port, args, want) in cases {
            let args: Vec<OsString> = args.iter().map(OsString::from).collect();
            let plan = connection_plan(
                ClientDefaults::ClickHouse,
                *port,
                Path::new("/s.sock"),
                &args,
                &|_| false,
            );
            assert_eq!(&plan.leading_args, want, "{args:?}");
            assert!(plan.env.is_empty(), "{args:?}");
        }
    }

    #[test]
    fn target_port_uses_the_secondary_port_only_for_types_with_one() {
        type Case<'a> = (&'a Arc<dyn ServiceDefinition>, u16, Option<u16>, u16);
        let registry = ServiceRegistry::builtin();
        let clickhouse = registry.get("clickhouse").unwrap();
        let redis = registry.get("redis").unwrap();
        let cases: &[Case] = &[
            (&clickhouse, 8123, None, 9000),
            (&clickhouse, 8123, Some(9100), 9100),
            (&redis, 6380, None, 6380),
            (&redis, 6380, Some(9100), 6380),
        ];
        for (def, port, secondary, want) in cases {
            assert_eq!(
                target_port(def.as_ref(), *port, *secondary),
                *want,
                "{} {port} {secondary:?}",
                def.id()
            );
        }
    }

    #[test]
    fn mongosh_prepends_port_only_off_default_and_untargeted() {
        let p = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
        let cases: &[(u16, &[&str], Vec<String>)] = &[
            (27017, &[], vec![]),
            (27017, &["--eval", "db.version()"], vec![]),
            (27018, &[], p(&["--port", "27018"])),
            (27018, &["app"], p(&["--port", "27018"])),
            (27018, &["--eval", "db.version()"], p(&["--port", "27018"])),
            (27018, &["--quiet"], p(&["--port", "27018"])),
            (27018, &["--host", "10.0.0.1"], vec![]),
            (27018, &["--host=10.0.0.1"], vec![]),
            (27018, &["--port", "27019"], vec![]),
            (27018, &["--port=27019"], vec![]),
            (27018, &["mongodb://db.example.com/app"], vec![]),
            (27018, &["mongodb+srv://cluster.example.net"], vec![]),
            (27018, &["localhost:27018/app"], vec![]),
            (27018, &["db.example.com/app"], vec![]),
            (27018, &["--hostname"], p(&["--port", "27018"])),
            (
                27018,
                &["--eval", "db.t.find({a: 1})"],
                p(&["--port", "27018"]),
            ),
            (
                27018,
                &["--quiet", "--eval", "db.adminCommand({ping:1})"],
                p(&["--port", "27018"]),
            ),
            (27018, &["-f", "scripts/seed.js"], p(&["--port", "27018"])),
            (27018, &["-p", "pa:ss/word", "app"], p(&["--port", "27018"])),
            (27018, &["--eval", "1", "localhost:27019/app"], vec![]),
            (27018, &["--nodb"], vec![]),
            (27018, &["scripts/seed.js"], p(&["--port", "27018"])),
            (27018, &["./seed.js"], p(&["--port", "27018"])),
            (27018, &["queries/report.mongodb"], p(&["--port", "27018"])),
            (27018, &["app", "migrations/x.js"], p(&["--port", "27018"])),
            (
                27018,
                &["--cryptSharedLibPath", "/opt/x.so"],
                p(&["--port", "27018"]),
            ),
            (
                27018,
                &["--sslPEMKeyFile", "/etc/ssl/client.pem", "app"],
                p(&["--port", "27018"]),
            ),
            (27018, &["--json=relaxed", "app"], p(&["--port", "27018"])),
            (
                27018,
                &["seed.js", "localhost:27019/app"],
                p(&["--port", "27018"]),
            ),
            (27018, &["-p", "--host", "10.0.0.1"], vec![]),
            (27018, &["--password", "--quiet"], p(&["--port", "27018"])),
            (
                27018,
                &["-p", "--eval", "db.t.find({a: 1})"],
                p(&["--port", "27018"]),
            ),
            (
                27018,
                &["mongodb://db.example.com/app?appName=x.js"],
                vec![],
            ),
            (
                27018,
                &["mongodb://db.example.com/app?appName=x.js", "seed.js"],
                vec![],
            ),
            (
                27018,
                &["app", "localhost:27019/other"],
                p(&["--port", "27018"]),
            ),
            (27018, &["app", "--host", "10.0.0.1"], vec![]),
        ];
        for (port, a, want) in cases {
            let plan = connection_plan(
                ClientDefaults::Mongosh,
                *port,
                &sock(),
                &args(a),
                &env_of(&[]),
            );
            assert_eq!(&plan.leading_args, want, "port {port} args {a:?}");
            assert!(plan.env.is_empty());
        }
    }

    #[test]
    fn mongosh_reads_single_dash_long_flags_and_oidc_values() {
        let p = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
        let cases: &[(u16, &[&str], Vec<String>)] = &[
            (
                27018,
                &["-eval", "db.t.find({a: 1})"],
                p(&["--port", "27018"]),
            ),
            (27018, &["-host", "10.0.0.1"], vec![]),
            (27018, &["-port=27019"], vec![]),
            (27018, &["-nodb"], vec![]),
            (
                27018,
                &[
                    "--oidcRedirectUri",
                    "http://localhost:27097/callback",
                    "--eval",
                    "1",
                ],
                p(&["--port", "27018"]),
            ),
            (
                27018,
                &["--oidcRedirectUrl", "http://localhost:27097/callback"],
                p(&["--port", "27018"]),
            ),
            (
                27018,
                &["--oidcFlows", "auth-code,device-auth", "app"],
                p(&["--port", "27018"]),
            ),
        ];
        for (port, a, want) in cases {
            let plan = connection_plan(
                ClientDefaults::Mongosh,
                *port,
                &sock(),
                &args(a),
                &env_of(&[]),
            );
            assert_eq!(&plan.leading_args, want, "port {port} args {a:?}");
        }
    }

    #[test]
    fn select_version_prefers_configured_then_newest() {
        let installed = || vec![ver("8.0.1"), ver("8.4.2"), ver("9.1.0")];
        let cases: &[(Vec<ServiceVersion>, Option<&str>, Option<&str>)] = &[
            (installed(), Some("8.4.2"), Some("8.4.2")),
            (installed(), Some("5.7.0"), Some("9.1.0")),
            (installed(), Some("not a version!"), Some("9.1.0")),
            (installed(), None, Some("9.1.0")),
            (vec![], Some("8.4.2"), None),
            (vec![], None, None),
        ];
        for (list, configured, want) in cases {
            assert_eq!(
                select_version(list.clone(), *configured),
                want.map(ver),
                "configured {configured:?}"
            );
        }
    }

    #[test]
    fn shim_plan_prunes_everything_when_nothing_installed() {
        let reg = ServiceRegistry::builtin();
        let plan = shim_plan(&reg, &BTreeMap::new(), &|_, _| true);
        assert!(plan.link.is_empty());
        for name in ["mysql", "mariadb-dump", "psql", "createdb", "valkey-cli"] {
            assert!(plan.prune.contains(&name), "{name} pruned");
        }
    }

    #[test]
    fn shim_plan_links_installed_engines_and_prunes_the_rest() {
        let reg = ServiceRegistry::builtin();
        let mut installed = BTreeMap::new();
        installed.insert("mysql".to_owned(), vec![ver("8.4.2")]);
        installed.insert("postgres".to_owned(), vec![ver("17.0")]);
        installed.insert("redis".to_owned(), vec![]);
        let plan = shim_plan(&reg, &installed, &|_, _| true);
        let mut link = plan.link.clone();
        link.sort_unstable();
        assert_eq!(
            link,
            vec![
                "createdb",
                "mysql",
                "mysqldump",
                "pg_dump",
                "pg_dumpall",
                "pg_restore",
                "psql"
            ]
        );
        let mut prune = plan.prune.clone();
        prune.sort_unstable();
        assert_eq!(
            prune,
            vec![
                "clickhouse-client",
                "mariadb",
                "mariadb-dump",
                "mongosh",
                "valkey-cli"
            ]
        );
    }

    #[test]
    fn shim_plan_prunes_clients_missing_from_every_installed_build() {
        let reg = ServiceRegistry::builtin();
        let mut installed = BTreeMap::new();
        installed.insert("postgres".to_owned(), vec![ver("17.0")]);
        let plan = shim_plan(&reg, &installed, &|id, name| {
            id == "postgres" && name != "createdb"
        });
        let mut link = plan.link.clone();
        link.sort_unstable();
        assert_eq!(link, vec!["pg_dump", "pg_dumpall", "pg_restore", "psql"]);
        assert!(plan.prune.contains(&"createdb"));
    }

    #[test]
    fn postgres_exports_user_even_when_an_argument_names_one() {
        let user = ("PGUSER", OsString::from("postgres"));
        let cases: &[&[&str]] = &[
            &[],
            &["my_app"],
            &["-U", "alice", "app"],
            &["-Ualice"],
            &["--username=alice"],
            &["app", "alice"],
            &["postgresql://alice@/app"],
            &["postgresql://alice@:5433/app"],
            &["user=alice dbname=app"],
        ];
        for a in cases {
            let plan = connection_plan(
                ClientDefaults::Postgres,
                5433,
                &sock(),
                &args(a),
                &env_of(&[]),
            );
            assert!(plan.leading_args.is_empty(), "args {a:?}");
            assert!(plan.env.contains(&user), "args {a:?}");
        }
    }

    #[test]
    fn postgres_adds_nothing_when_an_argument_names_a_host() {
        let cases: &[(&[&str], bool)] = &[
            (&["-h", "db.example.com"], true),
            (&["-hdb.example.com"], true),
            (&["--host", "db.example.com"], true),
            (&["--host=db.example.com"], true),
            (&["host=db.example.com dbname=app"], true),
            (&["--dbname=hostaddr=10.0.0.1 dbname=app"], true),
            (&["postgresql://user@db.example.com/app"], true),
            (&["postgres://db.example.com:5432"], true),
            (&["postgresql:///app?host=db.example.com"], true),
            (&["postgresql:///app?hostaddr=192.0.2.10"], true),
            (
                &["postgresql:///app?sslmode=disable&host=db.example.com"],
                true,
            ),
            (&["service=prod"], true),
            (&["--dbname=service=prod dbname=app"], true),
            (&["postgresql:///app?service=prod"], true),
            (&["-dpostgresql://db.example.com/app"], true),
            (&["-dhost=db.example.com dbname=app"], true),
            (&["-dmy_app"], false),
            (&["host = db.example.com dbname=app"], true),
            (&["dbname = app"], false),
            (&["dbname='my app' host=db.example.com"], true),
            (&["application_name='x service=nightly' dbname=app"], false),
            (&["application_name='x' service=nightly"], true),
            (&["application_name='it\\'s host=x' dbname=app"], false),
            (&["application_name=a\\ host=x dbname=app"], false),
            (&["postgresql:///hostaddr=archive"], false),
            (&["postgresql:///host=archive"], false),
            (&["postgresql:///app"], false),
            (&["postgresql://user@:5433/app"], false),
            (&["-U", "postgres", "app"], false),
            (&["--help"], false),
            (&["-c", "select 'host=x'"], false),
        ];
        for (a, targeted) in cases {
            let plan = connection_plan(
                ClientDefaults::Postgres,
                5433,
                &sock(),
                &args(a),
                &env_of(&[]),
            );
            assert_eq!(plan.env.is_empty(), *targeted, "args {a:?}");
        }
    }

    #[test]
    fn owning_engine_maps_client_names() {
        let reg = ServiceRegistry::builtin();
        let cases = [
            ("mysql", Some("mysql")),
            ("mysqldump", Some("mysql")),
            ("mariadb", Some("mariadb")),
            ("mariadb-dump", Some("mariadb")),
            ("psql", Some("postgres")),
            ("pg_restore", Some("postgres")),
            ("valkey-cli", Some("redis")),
            ("mongosh", Some("mongodb")),
            ("mongod", None),
            ("mysqld", None),
            ("valkey-server", None),
            ("meilisearch", None),
            ("php", None),
        ];
        for (name, want) in cases {
            assert_eq!(
                owning_engine(&reg, name).map(|d| d.id()),
                want,
                "name {name}"
            );
        }
    }
}
