//! Daemon-owned web tools: today Adminer, served on its own `.test` domain
//! (default `adminer.test`) by the proxy's main listeners only.
//!
//! The daemon writes Adminer's `index.php` wrapper and the Yerd Adminer plugin
//! into `{data}/web-tools/adminer/` while Adminer is installed (on install and
//! at every startup, so a Yerd upgrade refreshes them) and removes them on
//! uninstall. The router learns the planned web tools from [`planned`] on
//! every rebuild; a site or proxy claiming the same host always wins.
//!
//! [`open_adminer`] mints a single-use login URL for a running SQL service,
//! and [`set_domain`] moves a web tool to another `.test` domain.

use std::path::{Path, PathBuf};

use yerd_config::Config;
use yerd_core::{Domain, WebTool, WebToolBackend, WebToolKind};
use yerd_i18n::tr;
use yerd_ipc::{ErrorCode, Response};
use yerd_platform::PlatformDirs;
use yerd_services::{database, SqlEngine};

use crate::state::DaemonState;
use crate::tools::Tool;

/// Adminer's entry point: every request to the web tool runs it.
pub const ADMINER_INDEX: &str = include_str!("../assets/adminer/index.php");

/// The Yerd Adminer plugin the entry point loads.
pub const ADMINER_PLUGIN: &str = include_str!("../assets/adminer/yerd-adminer-plugin.php");

const INDEX_FILE: &str = "index.php";
const PLUGIN_FILE: &str = "yerd-adminer-plugin.php";

/// `{data}/web-tools/adminer`, the directory the wrapper files live in.
#[must_use]
pub fn adminer_root(dirs: &PlatformDirs) -> PathBuf {
    dirs.data.join("web-tools").join("adminer")
}

/// Write Adminer's wrapper and plugin, overwriting stale copies. Each file is
/// replaced atomically, so a failed rewrite leaves the previous complete copy
/// in place. Returns whether both were written; a failure is logged rather
/// than failing the caller.
pub fn write_files(dirs: &PlatformDirs) -> bool {
    let root = adminer_root(dirs);
    let result = std::fs::create_dir_all(&root)
        .and_then(|()| write_atomic(&root, PLUGIN_FILE, ADMINER_PLUGIN))
        .and_then(|()| write_atomic(&root, INDEX_FILE, ADMINER_INDEX));
    match result {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!(
                error = %e,
                path = %root.display(),
                "couldn't write Adminer's web tool files; Adminer is not served"
            );
            false
        }
    }
}

/// Write `contents` to a temp file beside `root/name`, then rename it over the
/// target. A failure removes the temp file and leaves the target untouched.
fn write_atomic(root: &Path, name: &str, contents: &str) -> std::io::Result<()> {
    let tmp = root.join(temp_name(name));
    let result =
        std::fs::write(&tmp, contents).and_then(|()| std::fs::rename(&tmp, root.join(name)));
    if result.is_err() && tmp.is_file() {
        std::fs::remove_file(&tmp).ok();
    }
    result
}

fn temp_name(name: &str) -> String {
    format!(".{name}.tmp")
}

/// Remove `{data}/web-tools/adminer/`. A missing directory is fine; any other
/// failure is logged.
pub fn remove_files(dirs: &PlatformDirs) {
    let root = adminer_root(dirs);
    match std::fs::remove_dir_all(&root) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => tracing::warn!(
            error = %e,
            path = %root.display(),
            "couldn't remove Adminer's web tool files"
        ),
    }
}

/// Uninstall Adminer, taking its route down before its files go so no request
/// lands on a half-removed install. When removing the tool fails, the wrapper
/// files are restored if Adminer is still installed. Either way the route is
/// recomputed afterwards from what is left on disk.
pub async fn uninstall(state: &DaemonState) -> Result<(), crate::tools::ToolError> {
    remove_files(&state.dirs);
    refresh(state).await;
    let removed = crate::tools::uninstall(&state.dirs, Tool::Adminer);
    if removed.is_err() && adminer_installed(&state.dirs) {
        write_files(&state.dirs);
    }
    refresh(state).await;
    removed
}

/// Whether Adminer is installed (its `.version` marker exists).
#[must_use]
pub fn adminer_installed(dirs: &PlatformDirs) -> bool {
    crate::tools::installed_version(dirs, Tool::Adminer, None).is_some()
}

/// The web tools the router should serve: Adminer, when it is installed and
/// both its wrapper and plugin are in place (an incomplete pair would fail
/// every request), on its configured domain (else `adminer`) and the default
/// PHP version.
#[must_use]
pub fn planned(cfg: &Config, dirs: &PlatformDirs) -> Vec<WebTool> {
    let root = adminer_root(dirs);
    let entry = root.join(INDEX_FILE);
    if !adminer_installed(dirs) || !entry.is_file() || !root.join(PLUGIN_FILE).is_file() {
        return Vec::new();
    }
    vec![WebTool::new(
        WebToolKind::Adminer,
        adminer_domain(cfg),
        WebToolBackend::Php {
            entry,
            php: cfg.php.default,
        },
    )]
}

/// Adminer's configured domain sub-part, or its default.
#[must_use]
pub fn adminer_domain(cfg: &Config) -> yerd_core::Domain {
    cfg.web_tools
        .adminer
        .domain
        .clone()
        .unwrap_or_else(|| WebToolKind::Adminer.default_domain())
}

/// Recompute the planned web tools and install them in the live router. Takes
/// the config lock, then the router lock, the order every mutation uses.
pub async fn refresh(state: &DaemonState) {
    let cfg = state.config.lock().await;
    let tools = planned(&cfg, &state.dirs);
    state.router.write().await.set_web_tools(tools);
}

/// The JSON login the Adminer wrapper turns into its auth POST: the driver
/// (`server` for `MySQL`/`MariaDB`, `pgsql` for `PostgreSQL`), the loopback
/// server, the passwordless superuser Yerd's services ship with (matching
/// [`database::client_args`]) and the database to open (`""` for none).
/// `None` for an engine Adminer has no driver for (`ClickHouse`).
#[must_use]
pub fn adminer_login_payload(engine: SqlEngine, port: u16, db: Option<&str>) -> Option<String> {
    let (driver, username) = match engine {
        SqlEngine::MySql | SqlEngine::MariaDb => ("server", "root"),
        SqlEngine::Postgres => ("pgsql", "postgres"),
        SqlEngine::ClickHouse => return None,
    };
    Some(
        serde_json::json!({
            "driver": driver,
            "server": format!("127.0.0.1:{port}"),
            "username": username,
            "db": db.unwrap_or(""),
        })
        .to_string(),
    )
}

/// `OpenAdminer`: check, in order, that Adminer is installed and routed, that
/// no site or proxy shadows its domain, that the PHP version the routed tool
/// runs on (the proxy's backend, not the live config default) is installed,
/// that `database` is a usable name, that the web proxy is up and `.test`
/// names aren't known to fail (an unknown resolver status passes), and that
/// `service` is a running SQL engine; then mint a 30-second login URL for it.
pub async fn open_adminer(service: &str, database: Option<&str>, state: &DaemonState) -> Response {
    let lang = state.lang();
    if !adminer_installed(&state.dirs) {
        return error(
            ErrorCode::NotFound,
            tr!(lang, "daemon-adminer-not-installed"),
        );
    }
    let routed = {
        let router = state.router.read().await;
        router.web_tool(WebToolKind::Adminer).and_then(|tool| {
            let php = match tool.backend() {
                WebToolBackend::Php { php, .. } => *php,
                _ => return None,
            };
            Some((
                tool.domain().to_fqdn(router.config().tld()),
                crate::site_domains::web_tool_conflict(&router, tool.domain()),
                php,
            ))
        })
    };
    let Some((fqdn, conflict, php)) = routed else {
        return error(ErrorCode::Internal, tr!(lang, "daemon-adminer-not-routed"));
    };
    if let Some(owner) = conflict {
        return error(
            ErrorCode::AlreadyExists,
            tr!(
                lang,
                "daemon-adminer-domain-in-use",
                domain = fqdn,
                owner = owner
            ),
        );
    }
    if !crate::ext_install::installed_versions(&state.dirs).contains(&php) {
        return error(
            ErrorCode::NotFound,
            tr!(lang, "daemon-adminer-php-missing", php = php.to_string()),
        );
    }
    if let Some(db) = database {
        if let Err(e) = database::validate_existing_db_name(db) {
            return error(
                ErrorCode::InvalidPath,
                tr!(
                    lang,
                    "daemon-adminer-invalid-database",
                    name = format!("{db:?}"),
                    detail = e.to_string()
                ),
            );
        }
    }
    if state.web_unbound.is_some() || crate::public_url::names_known_unresolvable(state).await {
        let tld = state.router.read().await.config().tld().to_owned();
        return error(
            ErrorCode::InvalidSetting,
            tr!(lang, "daemon-adminer-unreachable", tld = tld),
        );
    }
    let ctx = match crate::db_admin::prepare(service, state).await {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    mint_login_url(state, &fqdn, ctx.engine, ctx.port, database).await
}

async fn mint_login_url(
    state: &DaemonState,
    fqdn: &str,
    engine: SqlEngine,
    port: u16,
    db: Option<&str>,
) -> Response {
    let Some(payload) = adminer_login_payload(engine, port, db) else {
        return error(
            ErrorCode::InvalidPath,
            tr!(state.lang(), "daemon-adminer-unsupported"),
        );
    };
    let token = state
        .wordpress_login_tokens
        .mint(WebToolKind::Adminer.token_scope(), Some(&payload));
    let base = crate::public_url::site_url(state, fqdn, false).await;
    Response::AdminerUrl {
        url: format!("{base}/?yerd_login_token={token}"),
    }
}

/// `SetWebToolDomain`: move a web tool to `domain` (a full name under the
/// configured TLD, never a wildcard, and not one a site or proxy already
/// answers). Persists to config and updates the live router under the config
/// lock. Setting the tool's default domain restores it.
pub async fn set_domain(tool: &str, domain: &str, state: &DaemonState) -> Response {
    let lang = state.lang();
    let unknown = || {
        error(
            ErrorCode::NotFound,
            tr!(lang, "daemon-ipc-unknown-tool", tool = format!("{tool:?}")),
        )
    };
    let Some(kind) = WebToolKind::parse(tool) else {
        return unknown();
    };
    let mut cfg_guard = state.config.lock().await;
    let invalid = |detail: String| {
        error(
            ErrorCode::InvalidSetting,
            tr!(
                lang,
                "daemon-web-tool-invalid-domain",
                domain = domain.to_owned(),
                detail = detail
            ),
        )
    };
    let parsed = match Domain::parse(domain, cfg_guard.tld.as_str()) {
        Ok(d) => d,
        Err(e) => return invalid(e.to_string()),
    };
    if parsed.is_wildcard() {
        return invalid(tr!(lang, "daemon-web-tool-wildcard-domain"));
    }
    let fqdn = parsed.to_fqdn(cfg_guard.tld.as_str());
    if let Some(owner) =
        crate::site_domains::web_tool_conflict(&*state.router.read().await, &parsed)
    {
        return error(
            ErrorCode::AlreadyExists,
            tr!(
                lang,
                "daemon-web-tool-domain-claimed",
                domain = fqdn,
                owner = owner
            ),
        );
    }
    let mut new = cfg_guard.clone();
    let settings = match kind {
        WebToolKind::Adminer => &mut new.web_tools.adminer,
        _ => return unknown(),
    };
    settings.domain = (parsed != kind.default_domain()).then_some(parsed);
    if let Err(e) = new.validate() {
        return error(
            ErrorCode::Internal,
            tr!(
                lang,
                "daemon-ipc-config-validation-failed",
                error = e.to_string()
            ),
        );
    }
    if let Err(e) = new.save(&state.config_path) {
        return error(
            ErrorCode::Internal,
            tr!(lang, "daemon-ipc-config-save-failed", error = e.to_string()),
        );
    }
    *cfg_guard = new;
    let tools = planned(&cfg_guard, &state.dirs);
    state.router.write().await.set_web_tools(tools);
    tracing::info!(tool = kind.id(), domain = %fqdn, "set web tool domain");
    Response::Ok
}

/// Adminer's [`yerd_ipc::WebToolStatus`] for `ListTools`, reported whether or
/// not Adminer is installed: its full domain and the site or proxy that
/// shadows it.
pub async fn adminer_status(state: &DaemonState) -> yerd_ipc::WebToolStatus {
    let domain = adminer_domain(&*state.config.lock().await);
    let router = state.router.read().await;
    yerd_ipc::WebToolStatus {
        domain: domain.to_fqdn(router.config().tld()),
        conflict: crate::site_domains::web_tool_conflict(&router, &domain),
    }
}

fn error(code: ErrorCode, message: String) -> Response {
    Response::Error { code, message }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::test_support::{dirs_in, fake_php, state_in};
    use yerd_core::{PhpVersion, Route, Site};
    use yerd_i18n::Language;
    use yerd_proxy::LoginTokenConsumer;

    fn install_marker(dirs: &PlatformDirs) {
        crate::tools::stage_and_swap(dirs, Tool::Adminer, "v6.3.2", |s| {
            std::fs::write(s.join("adminer.php"), "<?php").unwrap();
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn planned_table() {
        type Prep = fn(&PlatformDirs);
        let cases: &[(&str, Prep, Option<&str>, Option<&str>)] = &[
            ("not installed", |d| assert!(write_files(d)), None, None),
            ("installed, no files", install_marker, None, None),
            (
                "installed, plugin missing",
                |d| {
                    install_marker(d);
                    assert!(write_files(d));
                    std::fs::remove_file(adminer_root(d).join(PLUGIN_FILE)).unwrap();
                },
                None,
                None,
            ),
            (
                "installed, index missing",
                |d| {
                    install_marker(d);
                    assert!(write_files(d));
                    std::fs::remove_file(adminer_root(d).join(INDEX_FILE)).unwrap();
                },
                None,
                None,
            ),
            (
                "installed with files",
                |d| {
                    install_marker(d);
                    assert!(write_files(d));
                },
                None,
                Some("adminer"),
            ),
            (
                "configured domain",
                |d| {
                    install_marker(d);
                    assert!(write_files(d));
                },
                Some("db"),
                Some("db"),
            ),
        ];
        for (name, prep, configured, want) in cases {
            let tmp = tempfile::tempdir().unwrap();
            let dirs = dirs_in(tmp.path());
            prep(&dirs);
            let mut cfg = Config::default();
            cfg.php.default = PhpVersion::new(8, 3);
            cfg.web_tools.adminer.domain = configured.map(|d| Domain::parse_subpart(d).unwrap());
            let tools = planned(&cfg, &dirs);
            assert_eq!(tools.first().map(|t| t.domain().as_str()), *want, "{name}");
            if let Some(tool) = tools.first() {
                assert_eq!(tool.kind(), WebToolKind::Adminer);
                assert!(
                    matches!(tool.backend(), WebToolBackend::Php { entry, php }
                        if *php == PhpVersion::new(8, 3) && entry == &adminer_root(&dirs).join("index.php")),
                    "{name}"
                );
            }
        }
    }

    #[test]
    fn write_files_writes_both_and_overwrites_stale_copies() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let root = adminer_root(&dirs);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(INDEX_FILE), "stale").unwrap();
        std::fs::write(root.join(PLUGIN_FILE), "stale").unwrap();
        assert!(write_files(&dirs));
        assert_eq!(
            std::fs::read_to_string(root.join(INDEX_FILE)).unwrap(),
            ADMINER_INDEX
        );
        assert_eq!(
            std::fs::read_to_string(root.join(PLUGIN_FILE)).unwrap(),
            ADMINER_PLUGIN
        );
    }

    #[test]
    fn write_files_reports_failure() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        std::fs::create_dir_all(&dirs.data).unwrap();
        std::fs::write(dirs.data.join("web-tools"), "a file, not a dir").unwrap();
        assert!(!write_files(&dirs));
    }

    #[test]
    fn write_files_leaves_no_temp_files_behind() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        assert!(write_files(&dirs));
        let mut names: Vec<String> = std::fs::read_dir(adminer_root(&dirs))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, [INDEX_FILE, PLUGIN_FILE]);
    }

    #[test]
    fn a_failed_rewrite_keeps_the_previous_complete_files_routable() {
        for blocked in [PLUGIN_FILE, INDEX_FILE] {
            let tmp = tempfile::tempdir().unwrap();
            let dirs = dirs_in(tmp.path());
            install_marker(&dirs);
            let root = adminer_root(&dirs);
            std::fs::create_dir_all(&root).unwrap();
            std::fs::write(root.join(INDEX_FILE), "<?php // old index").unwrap();
            std::fs::write(root.join(PLUGIN_FILE), "<?php // old plugin").unwrap();
            std::fs::create_dir(root.join(temp_name(blocked))).unwrap();

            assert!(!write_files(&dirs), "{blocked}");

            let want_plugin = if blocked == PLUGIN_FILE {
                "<?php // old plugin"
            } else {
                ADMINER_PLUGIN
            };
            assert_eq!(
                std::fs::read_to_string(root.join(INDEX_FILE)).unwrap(),
                "<?php // old index",
                "{blocked}"
            );
            assert_eq!(
                std::fs::read_to_string(root.join(PLUGIN_FILE)).unwrap(),
                want_plugin,
                "{blocked}"
            );
            let temps: Vec<String> = std::fs::read_dir(&root)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .filter(|n| n != INDEX_FILE && n != PLUGIN_FILE)
                .collect();
            assert_eq!(temps, [temp_name(blocked)], "{blocked}");
            assert_eq!(planned(&Config::default(), &dirs).len(), 1, "{blocked}");
        }
    }

    #[test]
    fn remove_files_removes_the_dir_and_tolerates_its_absence() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        assert!(write_files(&dirs));
        remove_files(&dirs);
        assert!(!adminer_root(&dirs).exists());
        remove_files(&dirs);
        assert!(!adminer_root(&dirs).exists());
    }

    fn first_statement(php: &str) -> &str {
        php.lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && *l != "<?php")
            .unwrap()
    }

    #[test]
    fn wrapper_reads_the_login_param_first_and_defines_adminer_object() {
        assert!(
            first_statement(ADMINER_INDEX).contains("$_SERVER['YERD_WEB_TOOL_LOGIN']"),
            "{}",
            first_statement(ADMINER_INDEX)
        );
        assert!(ADMINER_INDEX.contains("unset($_SERVER['YERD_WEB_TOOL_LOGIN']);"));
        assert!(ADMINER_INDEX.contains("function adminer_object()"));
        assert!(ADMINER_INDEX.contains("json_decode($yerdLogin, true)"));
        assert!(ADMINER_INDEX.contains("'password' => ''"));
        assert!(ADMINER_INDEX.contains("__DIR__ . '/../../tools/adminer/adminer.php'"));
        assert!(!ADMINER_INDEX.contains("adminer-plugins.php'"));
        assert!(!ADMINER_INDEX.contains("$_GET"));
        assert!(!ADMINER_INDEX.contains("getenv"));
    }

    #[test]
    fn plugin_defines_only_its_three_hooks_and_defers_with_null() {
        let functions: Vec<&str> = ADMINER_PLUGIN
            .lines()
            .filter_map(|l| l.trim().strip_prefix("public function "))
            .filter_map(|l| l.split('(').next())
            .collect();
        assert_eq!(functions, ["__construct", "verifyLoginToken", "login"]);
        assert!(ADMINER_PLUGIN.contains("extends \\Adminer\\Plugin"));
        assert!(ADMINER_PLUGIN.contains("yerd_passwordless"));
        assert!(ADMINER_PLUGIN.contains("defined('YERD_TOKEN_LOGIN') ? false : null"));
        assert!(ADMINER_PLUGIN.contains("return null;"));
        assert!(ADMINER_PLUGIN.contains("$password === ''"));
        assert!(ADMINER_PLUGIN.contains(
            "$authRuns = !empty($_POST['auth']) && (defined('YERD_TOKEN_LOGIN') || \\Adminer\\verify_token());"
        ));
        assert!(ADMINER_PLUGIN.contains(
            "if (!$authRuns && !empty($_POST['logout']) && (empty($_SESSION['token']) || \\Adminer\\verify_token()))"
        ));
        assert!(!ADMINER_PLUGIN.contains("if (isset($_POST['logout']))"));
        assert!(!ADMINER_PLUGIN.contains("return false"));
    }

    #[test]
    fn adminer_login_payload_table() {
        let cases = [
            (SqlEngine::MySql, 3306, Some("app"), "server", "root", "app"),
            (SqlEngine::MySql, 3306, None, "server", "root", ""),
            (
                SqlEngine::MariaDb,
                3307,
                Some("shop"),
                "server",
                "root",
                "shop",
            ),
            (SqlEngine::MariaDb, 3307, None, "server", "root", ""),
            (
                SqlEngine::Postgres,
                5432,
                Some("blog"),
                "pgsql",
                "postgres",
                "blog",
            ),
            (SqlEngine::Postgres, 5432, None, "pgsql", "postgres", ""),
            (
                SqlEngine::MySql,
                3306,
                Some("a\"b"),
                "server",
                "root",
                "a\"b",
            ),
        ];
        for (engine, port, db, driver, username, want_db) in cases {
            let raw = adminer_login_payload(engine, port, db).unwrap();
            let json: serde_json::Value = serde_json::from_str(&raw).unwrap();
            assert_eq!(
                json,
                serde_json::json!({
                    "driver": driver,
                    "server": format!("127.0.0.1:{port}"),
                    "username": username,
                    "db": want_db,
                }),
                "{engine:?} {db:?}"
            );
        }
        assert!(adminer_login_payload(SqlEngine::MySql, 3306, Some("a\"b"))
            .unwrap()
            .contains(r#""a\"b""#));
        assert_eq!(
            adminer_login_payload(SqlEngine::ClickHouse, 9000, Some("app")),
            None
        );
    }

    async fn routed_state(tmp: &std::path::Path) -> DaemonState {
        let state = state_in(tmp);
        install_marker(&state.dirs);
        assert!(write_files(&state.dirs));
        refresh(&state).await;
        state
    }

    async fn add_site(state: &DaemonState, name: &str) {
        let cfg = state.config.lock().await;
        let site = Site::linked(name, format!("/srv/{name}"), cfg.php.default).unwrap();
        *state.router.write().await =
            crate::site_domains::build(&cfg, vec![site], planned(&cfg, &state.dirs));
    }

    fn expect_error(resp: &Response, code: ErrorCode, message: &str, name: &str) {
        match resp {
            Response::Error {
                code: c,
                message: m,
            } => {
                assert_eq!(*c, code, "{name}: {m}");
                assert_eq!(m, message, "{name}");
            }
            other => panic!("{name}: expected an error, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn open_adminer_checks_its_gates_in_order() {
        let en = Language::En;
        let unreachable = tr!(en, "daemon-adminer-unreachable", tld = "test");

        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        expect_error(
            &open_adminer("mysql", None, &state).await,
            ErrorCode::NotFound,
            &tr!(en, "daemon-adminer-not-installed"),
            "not installed",
        );

        install_marker(&state.dirs);
        refresh(&state).await;
        expect_error(
            &open_adminer("mysql", None, &state).await,
            ErrorCode::Internal,
            &tr!(en, "daemon-adminer-not-routed"),
            "files missing",
        );

        let tmp = tempfile::tempdir().unwrap();
        let state = routed_state(tmp.path()).await;
        add_site(&state, "adminer").await;
        expect_error(
            &open_adminer("mysql", None, &state).await,
            ErrorCode::AlreadyExists,
            &tr!(
                en,
                "daemon-adminer-domain-in-use",
                domain = "adminer.test",
                owner = "adminer"
            ),
            "shadowed",
        );

        let tmp = tempfile::tempdir().unwrap();
        let state = routed_state(tmp.path()).await;
        expect_error(
            &open_adminer("mysql", None, &state).await,
            ErrorCode::NotFound,
            &tr!(en, "daemon-adminer-php-missing", php = "8.3"),
            "no default php",
        );

        fake_php(&state.dirs, "8.3");
        expect_error(
            &open_adminer("mysql", Some("a\0b"), &state).await,
            ErrorCode::InvalidPath,
            &tr!(
                en,
                "daemon-adminer-invalid-database",
                name = format!("{:?}", "a\0b"),
                detail = database::validate_existing_db_name("a\0b")
                    .unwrap_err()
                    .to_string()
            ),
            "bad database",
        );

        let tmp = tempfile::tempdir().unwrap();
        let mut state = routed_state(tmp.path()).await;
        fake_php(&state.dirs, "8.3");
        state.web_unbound = Some(yerd_ipc::UnboundWeb {
            http: 8080,
            https: 8443,
        });
        expect_error(
            &open_adminer("mysql", Some("app"), &state).await,
            ErrorCode::InvalidSetting,
            &unreachable,
            "web proxy unbound",
        );

        state.web_unbound = None;
        state.dns_unbound = Some(1053);
        expect_error(
            &open_adminer("mysql", Some("app"), &state).await,
            ErrorCode::InvalidSetting,
            &unreachable,
            "names don't resolve",
        );
    }

    #[tokio::test]
    async fn open_adminer_gates_on_the_routed_php_version() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        state.config.lock().await.php.default = PhpVersion::new(8, 4);
        install_marker(&state.dirs);
        assert!(write_files(&state.dirs));
        refresh(&state).await;
        state.config.lock().await.php.default = PhpVersion::new(8, 3);
        fake_php(&state.dirs, "8.3");
        expect_error(
            &open_adminer("mysql", None, &state).await,
            ErrorCode::NotFound,
            &tr!(Language::En, "daemon-adminer-php-missing", php = "8.4"),
            "routed on 8.4, config default 8.3",
        );
    }

    #[tokio::test]
    async fn mint_login_url_hands_out_a_single_use_adminer_token() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let resp = mint_login_url(
            &state,
            "adminer.test",
            SqlEngine::Postgres,
            5432,
            Some("app"),
        )
        .await;
        let Response::AdminerUrl { url } = resp else {
            panic!("expected AdminerUrl, got {resp:?}");
        };
        assert!(url.starts_with("http://adminer.test"), "{url}");
        let (_, token) = url.split_once("/?yerd_login_token=").unwrap();
        assert_eq!(token.len(), 64, "{url}");
        assert_eq!(
            state.wordpress_login_tokens.consume("adminer", token),
            None,
            "a site name never redeems a web tool token"
        );

        let resp = mint_login_url(
            &state,
            "adminer.test",
            SqlEngine::Postgres,
            5432,
            Some("app"),
        )
        .await;
        let Response::AdminerUrl { url } = resp else {
            panic!("expected AdminerUrl, got {resp:?}");
        };
        let (_, token) = url.split_once("/?yerd_login_token=").unwrap();
        let scope = WebToolKind::Adminer.token_scope();
        assert_eq!(
            state.wordpress_login_tokens.consume(scope, token),
            adminer_login_payload(SqlEngine::Postgres, 5432, Some("app"))
        );
        assert_eq!(state.wordpress_login_tokens.consume(scope, token), None);
    }

    fn served(state_router: &yerd_core::SiteRouter, host: &str) -> bool {
        matches!(state_router.resolve_route(host), Some(Route::WebTool(_)))
    }

    #[tokio::test]
    async fn set_domain_moves_and_restores_adminer() {
        let tmp = tempfile::tempdir().unwrap();
        let state = routed_state(tmp.path()).await;

        assert_eq!(set_domain("adminer", "db.test", &state).await, Response::Ok);
        assert_eq!(adminer_status(&state).await.domain, "db.test");
        assert!(served(&*state.router.read().await, "db.test"));
        assert!(!served(&*state.router.read().await, "adminer.test"));
        let saved = Config::load(&state.config_path).unwrap();
        assert_eq!(
            saved
                .web_tools
                .adminer
                .domain
                .map(|d| d.as_str().to_owned()),
            Some("db".to_owned())
        );

        for (input, fqdn, stored) in [
            ("db.adminer.test", "db.adminer.test", Some("db.adminer")),
            ("ADMINER.TEST.", "adminer.test", None),
            ("db.test", "db.test", Some("db")),
            ("adminer.test", "adminer.test", None),
        ] {
            assert_eq!(
                set_domain("adminer", input, &state).await,
                Response::Ok,
                "{input}"
            );
            assert_eq!(adminer_status(&state).await.domain, fqdn, "{input}");
            assert!(served(&*state.router.read().await, fqdn), "{input}");
            assert_eq!(
                state
                    .config
                    .lock()
                    .await
                    .web_tools
                    .adminer
                    .domain
                    .as_ref()
                    .map(Domain::as_str),
                stored,
                "{input}"
            );
        }
    }

    #[tokio::test]
    async fn set_domain_refusals() {
        let tmp = tempfile::tempdir().unwrap();
        let state = routed_state(tmp.path()).await;
        add_site(&state, "shop").await;
        for (tool, input, code) in [
            ("adminer", "*.x.test", ErrorCode::InvalidSetting),
            ("adminer", "adminer.dev", ErrorCode::InvalidSetting),
            ("adminer", "test", ErrorCode::InvalidSetting),
            ("adminer", "shop.test", ErrorCode::AlreadyExists),
            ("phpmyadmin", "db.test", ErrorCode::NotFound),
        ] {
            match set_domain(tool, input, &state).await {
                Response::Error { code: c, .. } => assert_eq!(c, code, "{input}"),
                other => panic!("{input}: expected an error, got {other:?}"),
            }
        }
        assert_eq!(
            set_domain("adminer", "*.x.test", &state).await,
            Response::Error {
                code: ErrorCode::InvalidSetting,
                message: tr!(
                    Language::En,
                    "daemon-web-tool-invalid-domain",
                    domain = "*.x.test",
                    detail = tr!(Language::En, "daemon-web-tool-wildcard-domain")
                ),
            }
        );
        assert_eq!(state.config.lock().await.web_tools.adminer.domain, None);
        assert_eq!(adminer_status(&state).await.domain, "adminer.test");
    }

    #[tokio::test]
    async fn status_reports_a_site_added_after_the_setting() {
        let tmp = tempfile::tempdir().unwrap();
        let state = routed_state(tmp.path()).await;
        assert_eq!(set_domain("adminer", "db.test", &state).await, Response::Ok);
        assert_eq!(adminer_status(&state).await.conflict, None);
        add_site(&state, "db").await;
        assert_eq!(
            adminer_status(&state).await,
            yerd_ipc::WebToolStatus {
                domain: "db.test".into(),
                conflict: Some("db".into()),
            }
        );
    }
}
