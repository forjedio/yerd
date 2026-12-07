//! Database administration ("Manage DBs"): list / create / drop databases in a
//! running SQL service.
//!
//! This is the I/O edge - it shells out to the **bundled client** for each
//! engine (`mysql`/`mariadb` over the Unix socket; `psql` over TCP loopback) and
//! captures its output. All the decision logic - name validation, SQL and `argv`
//! construction, output parsing - is pure and unit-tested in
//! `yerd_services::database`. SQL is passed as a single `argv` element and existing
//! identifiers are quoted for their engine (never a shell), so there is no injection
//! surface. Existing names use the engine-compatible validator; the strict creation
//! allowlist is only applied when Yerd creates a database.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;

use yerd_core::Language;
use yerd_i18n::tr;
use yerd_ipc::{DatabaseSummary, ErrorCode, Response};
use yerd_services::{database, version, ServiceRegistry, ServiceRunState, SqlEngine};

use crate::services::resolve_version;
use crate::state::DaemonState;

/// `list databases <svc>` - the user databases (system schemas filtered out).
pub async fn list(service_id: &str, state: &DaemonState) -> Response {
    let ctx = match prepare(service_id, state).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    match run_client(&ctx, database::list_sql(ctx.engine)).await {
        Ok(stdout) => match database::parse_db_list(ctx.engine, &stdout) {
            Ok(names) => Response::Databases {
                databases: names
                    .into_iter()
                    .map(|name| DatabaseSummary { name })
                    .collect(),
            },
            Err(e) => internal(e),
        },
        Err(r) => r,
    }
}

/// `create database <svc> <name>`.
pub async fn create(service_id: &str, name: &str, state: &DaemonState) -> Response {
    let ctx = match prepare(service_id, state).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if let Err(e) = database::validate_db_name(name) {
        return invalid_name(&e.to_string());
    }
    match run_client(&ctx, &database::create_sql(ctx.engine, name)).await {
        Ok(_) => Response::Ok,
        Err(r) => r,
    }
}

/// `drop database <svc> <name>` - refuses system databases.
pub async fn drop(service_id: &str, name: &str, state: &DaemonState) -> Response {
    let ctx = match prepare(service_id, state).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if let Err(e) = database::validate_existing_db_name(name) {
        return invalid_name(&e.to_string());
    }
    if database::is_system_database(ctx.engine, name) {
        return Response::Error {
            code: ErrorCode::InvalidPath,
            message: tr!(
                ctx.lang,
                "daemon-db-refuse-drop-system",
                name = format!("{name:?}")
            ),
        };
    }
    match run_client(&ctx, &database::drop_sql(ctx.engine, name)).await {
        Ok(_) => Response::Ok,
        Err(r) => r,
    }
}

/// `backup database <svc> <name> <path>` - stream a plain-SQL dump to `path`.
///
/// The dump tool writes to stdout; we stream that to a temp sibling of `path` and
/// atomically rename on success, so a failed dump never truncates an existing target.
/// The destination path is never passed to the dump tool - there is no path-injection
/// surface.
pub async fn backup(service_id: &str, name: &str, path: &Path, state: &DaemonState) -> Response {
    let ctx = match prepare(service_id, state).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if let Err(e) = database::validate_existing_db_name(name) {
        return invalid_name(&e.to_string());
    }
    let lang = ctx.lang;
    let dump_bin = ctx.engine.dump_binary();
    let dump_path = ctx.bin_dir.join(dump_bin);
    if !dump_path.is_file() {
        return internal(tr!(
            lang,
            "daemon-db-missing-tool",
            service = ctx.display_name.as_str(),
            tool = dump_bin
        ));
    }
    let args = database::dump_args(ctx.engine, &ctx.socket, ctx.port, name);

    let tmp = tmp_sibling(path);
    let mut file = match tokio::fs::File::create(&tmp).await {
        Ok(f) => f,
        Err(e) => {
            return internal(tr!(
                lang,
                "daemon-db-create-file-failed",
                path = tmp.display().to_string(),
                error = e.to_string()
            ))
        }
    };

    let mut child = match Command::new(&dump_path)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = tokio::fs::remove_file(&tmp).await;
            return internal(run_failed(lang, &dump_path, &e));
        }
    };

    let (Some(mut stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) else {
        let _ = tokio::fs::remove_file(&tmp).await;
        return internal(tr!(lang, "daemon-db-dump-no-pipes"));
    };
    let copy = async move {
        let res = tokio::io::copy(&mut stdout, &mut file).await;
        if res.is_ok() {
            let _ = file.flush().await;
        }
        res
    };
    let (copy_res, stderr_buf, wait_res) = tokio::join!(copy, read_all(&mut stderr), child.wait());

    let fail = |resp: Response| async {
        let _ = tokio::fs::remove_file(&tmp).await;
        resp
    };
    let status = match wait_res {
        Ok(s) => s,
        Err(e) => {
            return fail(internal(tr!(
                lang,
                "daemon-db-await-failed",
                tool = dump_bin,
                error = e.to_string()
            )))
            .await
        }
    };
    if let Err(e) = copy_res {
        return fail(internal(tr!(
            lang,
            "daemon-db-write-failed",
            path = tmp.display().to_string(),
            error = e.to_string()
        )))
        .await;
    }
    if !status.success() {
        return fail(map_stderr(lang, &stderr_buf)).await;
    }
    if let Err(e) = tokio::fs::rename(&tmp, path).await {
        return fail(internal(tr!(
            lang,
            "daemon-db-finalise-failed",
            path = path.display().to_string(),
            error = e.to_string()
        )))
        .await;
    }
    Response::Ok
}

/// `restore database <svc> <name> <path>` - replay a plain-SQL file into `name`.
///
/// The file is streamed into the restore client's stdin (the source path never
/// reaches its argv). The target database must already exist (single-db dumps carry
/// no `CREATE DATABASE`); a missing target surfaces as the engine's own error.
pub async fn restore(service_id: &str, name: &str, path: &Path, state: &DaemonState) -> Response {
    let ctx = match prepare(service_id, state).await {
        Ok(c) => c,
        Err(r) => return r,
    };
    if let Err(e) = database::validate_existing_db_name(name) {
        return invalid_name(&e.to_string());
    }
    let lang = ctx.lang;
    if database::is_system_database(ctx.engine, name) {
        return invalid_path(tr!(
            lang,
            "daemon-db-refuse-restore-system",
            name = format!("{name:?}")
        ));
    }
    let mut file = match tokio::fs::File::open(path).await {
        Ok(f) => f,
        Err(e) => {
            return invalid_path(tr!(
                lang,
                "daemon-db-open-failed",
                path = path.display().to_string(),
                error = e.to_string()
            ))
        }
    };
    let args = database::restore_args(ctx.engine, &ctx.socket, ctx.port, name);

    let mut child = match Command::new(&ctx.client_path)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => return internal(run_failed(lang, &ctx.client_path, &e)),
    };

    let (Some(mut stdin), Some(mut stderr)) = (child.stdin.take(), child.stderr.take()) else {
        return internal(tr!(lang, "daemon-db-restore-no-pipes"));
    };
    let feed = async move {
        let res = tokio::io::copy(&mut file, &mut stdin).await;
        let _ = stdin.shutdown().await;
        res
    };
    let (feed_res, stderr_buf, wait_res) = tokio::join!(feed, read_all(&mut stderr), child.wait());

    let status = match wait_res {
        Ok(s) => s,
        Err(e) => {
            return internal(tr!(
                lang,
                "daemon-db-await-restore-failed",
                error = e.to_string()
            ))
        }
    };
    if let Err(e) = feed_res {
        return internal(tr!(
            lang,
            "daemon-db-feed-failed",
            path = path.display().to_string(),
            error = e.to_string()
        ));
    }
    if !status.success() {
        return map_stderr(lang, &stderr_buf);
    }
    Response::Ok
}

// ── internals ────────────────────────────────────────────────────────────────

/// Everything `run_client` needs, resolved once per request.
struct DbCtx {
    engine: SqlEngine,
    /// The language error messages render in.
    lang: Language,
    /// The service's human-facing label, for error messages.
    display_name: String,
    /// The install's `bin/` dir, so backup can also resolve the dump binary.
    bin_dir: PathBuf,
    client_path: PathBuf,
    socket: PathBuf,
    port: u16,
}

/// Resolve the service, verify it's a running SQL engine with a usable client
/// binary, and gather the connection details. Holds the config / service-manager
/// locks only briefly and never across the (later) client spawn.
async fn prepare(service_id: &str, state: &DaemonState) -> Result<DbCtx, Response> {
    let lang = state.lang();
    let Some(def) = ServiceRegistry::builtin().get(service_id) else {
        return Err(Response::Error {
            code: ErrorCode::NotFound,
            message: tr!(
                lang,
                "daemon-db-unknown-service",
                id = format!("{service_id:?}")
            ),
        });
    };
    let Some(engine) = def.as_database() else {
        return Err(Response::Error {
            code: ErrorCode::InvalidPath,
            message: tr!(lang, "daemon-db-not-sql", service = def.display_name()),
        });
    };
    let client = engine.client_binary();

    let configured = {
        let cfg = state.config.lock().await;
        cfg.services
            .instances
            .get(def.id())
            .and_then(|i| i.version.clone())
    };
    let ver = resolve_version(lang, &def, configured.as_deref(), &state.dirs)?;
    let bin_dir = version::install_dir(&state.dirs, def.id(), &ver).join("bin");
    let client_path = bin_dir.join(client);
    if !client_path.is_file() {
        return Err(Response::Error {
            code: ErrorCode::Internal,
            message: tr!(
                lang,
                "daemon-db-missing-tool",
                service = def.display_name(),
                tool = client
            ),
        });
    }

    let running = {
        let mut mgr = state.service_manager.lock().await;
        mgr.snapshots()
            .into_iter()
            .any(|s| s.service == def.id() && s.state == ServiceRunState::Running)
    };
    if !running {
        return Err(Response::Error {
            code: ErrorCode::Internal,
            message: tr!(lang, "daemon-db-start-first", id = def.id()),
        });
    }

    let port = {
        let cfg = state.config.lock().await;
        cfg.services
            .instances
            .get(def.id())
            .and_then(|i| i.port)
            .unwrap_or(def.default_port())
    };
    Ok(DbCtx {
        engine,
        lang,
        display_name: def.display_name().to_owned(),
        bin_dir,
        client_path,
        socket: version::socket_path(&state.dirs, def.id()),
        port,
    })
}

/// Run one SQL statement through the bundled client, returning stdout on a clean
/// exit or a mapped [`Response::Error`] otherwise.
async fn run_client(ctx: &DbCtx, sql: &str) -> Result<String, Response> {
    let args = database::client_args(ctx.engine, &ctx.socket, ctx.port, sql);
    let output = Command::new(&ctx.client_path)
        .args(&args)
        .output()
        .await
        .map_err(|e| internal(run_failed(ctx.lang, &ctx.client_path, &e)))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    Err(map_stderr(ctx.lang, &output.stderr))
}

/// The message for a client or dump binary that could not be spawned.
fn run_failed(lang: Language, path: &Path, e: &std::io::Error) -> String {
    tr!(
        lang,
        "daemon-db-run-failed",
        path = path.display().to_string(),
        error = e.to_string()
    )
}

/// Read an async reader fully into a buffer, ignoring read errors (best-effort
/// capture of a child's stderr for diagnostics).
async fn read_all<R: AsyncReadExt + Unpin>(reader: &mut R) -> Vec<u8> {
    let mut buf = Vec::new();
    let _ = reader.read_to_end(&mut buf).await;
    buf
}

/// A sibling temp path for atomic backup writes (`<name>.yerd-part`).
fn tmp_sibling(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(std::ffi::OsStr::to_os_string)
        .unwrap_or_default();
    name.push(".yerd-part");
    path.with_file_name(name)
}

/// Map a child's stderr bytes to a typed [`Response::Error`], keying the code off the
/// first non-empty line (the message preserves the engine's exact wording).
fn map_stderr(lang: Language, stderr: &[u8]) -> Response {
    let stderr = String::from_utf8_lossy(stderr);
    let detail = stderr
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map_or_else(|| tr!(lang, "daemon-db-client-failed"), str::to_owned);
    Response::Error {
        code: classify(&detail),
        message: detail,
    }
}

/// A daemon-side failure that doesn't fit a typed code.
fn internal(message: impl Into<String>) -> Response {
    Response::Error {
        code: ErrorCode::Internal,
        message: message.into(),
    }
}

/// A rejected path / unsupported operation.
fn invalid_path(message: impl Into<String>) -> Response {
    Response::Error {
        code: ErrorCode::InvalidPath,
        message: message.into(),
    }
}

/// Best-effort mapping of a client error line to a typed code (the message still
/// carries the engine's exact wording).
fn classify(detail: &str) -> ErrorCode {
    let d = detail.to_ascii_lowercase();
    if d.contains("already exists") || d.contains("database exists") {
        ErrorCode::AlreadyExists
    } else if d.contains("does not exist")
        || d.contains("doesn't exist")
        || d.contains("unknown database")
    {
        ErrorCode::NotFound
    } else {
        ErrorCode::Internal
    }
}

/// A name that failed the validator appropriate to its operation.
fn invalid_name(detail: &str) -> Response {
    Response::Error {
        code: ErrorCode::InvalidPath,
        message: detail.to_owned(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::test_support::state_in;

    /// Pull `(code, message)` out of a `Response::Error`, panicking otherwise.
    fn err_parts(r: Response) -> (ErrorCode, String) {
        match r {
            Response::Error { code, message } => (code, message),
            other => panic!("expected Response::Error, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn prepare_rejects_unknown_service() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (code, msg) = err_parts(list("nonsense", &state).await);
        assert_eq!(code, ErrorCode::NotFound);
        assert!(msg.contains("nonsense"));
    }

    #[tokio::test]
    async fn prepare_rejects_non_sql_engine() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (code, msg) = err_parts(list("redis", &state).await);
        assert_eq!(code, ErrorCode::InvalidPath);
        assert!(msg.contains("does not host SQL databases"));
    }

    #[tokio::test]
    async fn prepare_errors_when_engine_not_installed() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (code, _) = err_parts(list("mysql", &state).await);
        assert_eq!(code, ErrorCode::NotFound);
    }

    #[tokio::test]
    async fn every_db_op_propagates_prepare_error() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let p = std::path::Path::new("/tmp/x.sql");
        assert_eq!(
            err_parts(create("mysql", "blog", &state).await).0,
            ErrorCode::NotFound
        );
        assert_eq!(
            err_parts(drop("mysql", "blog", &state).await).0,
            ErrorCode::NotFound
        );
        assert_eq!(
            err_parts(backup("mysql", "blog", p, &state).await).0,
            ErrorCode::NotFound
        );
        assert_eq!(
            err_parts(restore("mysql", "blog", p, &state).await).0,
            ErrorCode::NotFound
        );
    }

    #[test]
    fn classify_maps_already_exists() {
        assert_eq!(
            classify("ERROR 1007: Can't create database 'x'; database exists"),
            ErrorCode::AlreadyExists,
            "MySQL's duplicate-database phrasing maps to AlreadyExists"
        );
        assert_eq!(
            classify("database \"foo\" already exists"),
            ErrorCode::AlreadyExists
        );
        assert_eq!(classify("Already Exists"), ErrorCode::AlreadyExists);
    }

    #[test]
    fn classify_maps_not_found_variants() {
        assert_eq!(
            classify("database \"foo\" does not exist"),
            ErrorCode::NotFound
        );
        assert_eq!(
            classify("ERROR 1008: Can't drop database 'x'; doesn't exist"),
            ErrorCode::NotFound
        );
        assert_eq!(classify("Unknown database 'bar'"), ErrorCode::NotFound);
    }

    #[test]
    fn classify_defaults_to_internal() {
        assert_eq!(classify("some other failure"), ErrorCode::Internal);
        assert_eq!(classify(""), ErrorCode::Internal);
    }

    #[test]
    fn tmp_sibling_appends_part_suffix() {
        let p = Path::new("/tmp/dumps/blog.sql");
        let sib = tmp_sibling(p);
        assert_eq!(sib, Path::new("/tmp/dumps/blog.sql.yerd-part"));
        assert_eq!(sib.parent(), p.parent());
    }

    #[test]
    fn tmp_sibling_handles_pathless_name() {
        let sib = tmp_sibling(Path::new("/"));
        assert!(sib.to_string_lossy().ends_with(".yerd-part"));
    }

    #[test]
    fn map_stderr_uses_first_non_empty_trimmed_line() {
        let (code, msg) = err_parts(map_stderr(
            Language::En,
            b"\n   \n  ERROR: database \"x\" already exists  \nignored second line\n",
        ));
        assert_eq!(msg, "ERROR: database \"x\" already exists");
        assert_eq!(code, ErrorCode::AlreadyExists);
    }

    #[test]
    fn map_stderr_empty_falls_back_to_default_message() {
        let (code, msg) = err_parts(map_stderr(Language::En, b""));
        assert_eq!(msg, "the database client exited with an error");
        assert_eq!(code, ErrorCode::Internal);
    }

    #[test]
    fn map_stderr_default_message_follows_the_language() {
        let (_, msg) = err_parts(map_stderr(Language::Fr, b""));
        assert_eq!(
            msg,
            "le client de base de données s'est terminé avec une erreur"
        );
        let (_, msg) = err_parts(map_stderr(Language::Es, b""));
        assert_eq!(msg, "el cliente de base de datos terminó con un error");
    }

    #[test]
    fn map_stderr_lossy_decodes_invalid_utf8() {
        let (_code, msg) = err_parts(map_stderr(Language::En, &[0xff, 0xfe, b'\n']));
        assert!(!msg.is_empty());
    }

    #[test]
    fn constructors_set_expected_codes() {
        assert_eq!(err_parts(internal("boom")).0, ErrorCode::Internal);
        assert_eq!(err_parts(invalid_path("nope")).0, ErrorCode::InvalidPath);
        let (code, msg) = err_parts(invalid_name("bad name"));
        assert_eq!(code, ErrorCode::InvalidPath);
        assert_eq!(msg, "bad name");
    }
}
