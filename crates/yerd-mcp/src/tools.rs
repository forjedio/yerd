//! The tool catalog: what agents may call, and how each call becomes exactly
//! one [`yerd_ipc::Request`].
//!
//! The catalog is curated rather than a mirror of the IPC surface. Two reasons:
//! a large tool list measurably degrades an agent's tool selection and costs
//! tokens on every turn, and the IPC surface includes destructive operations
//! (drop a database, uninstall PHP, unlink a site, clear captured mail) that an
//! unattended agent has no business reaching. Removing a proxy, a proxy rule, or
//! an added domain *is* included: those revert reversible config the agent
//! typically added itself, and the daemon already refuses to remove a site's
//! last domain.
//!
//! `remove_worktree` is the one destructive exception. Agents work in worktrees
//! they made themselves, and leaving those behind is the larger harm. The daemon
//! keeps it narrow: only a worktree Yerd created can be removed, uncommitted
//! changes are refused without `force`, the branch is always kept, and the
//! database is dropped only on request and only if Yerd created it for that
//! worktree. Starting a kept database over (`reset`, `reseed`) is not offered,
//! so an agent can't empty one by re-adding a branch.
//!
//! Starting and restarting services and site processes is included: it only
//! runs what Yerd would run on its own, and a restart is recoverable. `manual`
//! site processes are the exception: they are arbitrary user commands such as a
//! deploy, so these tools map to the agent-only requests
//! (`AgentStartSiteProcesses`, `AgentRestartSiteProcess`) that the daemon refuses
//! them for. A daemon too old to know those requests rejects them outright.
//! Stopping is not included, as it is the one way to take a working setup down.
//!
//! Snapshotting a database is included, restoring or deleting one is not.
//! `snapshot_database` writes only into Yerd's own snapshot folder, so unlike
//! a backup it takes no caller-chosen path that could overwrite a user's file.
//! Its snapshots are always unnamed: those rotate under the per-database
//! keep-count, while named ones are never pruned and an agent has no tool to
//! delete them, so a looping agent would grow the disk without bound.
//!
//! The other axis is **egress**: nothing here may send a developer's data off
//! the machine. That is why tunnels are absent and why proxy upstreams are
//! restricted to loopback (see [`req_local_url`]) even though the CLI allows
//! any host - an agent can be talked into things a user cannot.
//!
//! The catalog is pinned by `tests/tools.rs`. Treat a failure there as a
//! contract alarm: this list is what agents build their calls against.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::str::FromStr;

use serde_json::{json, Value};
use yerd_core::{PhpVersion, XdebugMode, XdebugStart};
use yerd_ipc::{
    InsightsRange, InsightsSort, Request, WorktreeAddSpec, WorktreeBuild, WorktreeDbMode,
    DEFAULT_WORKTREE_TIMEOUT_SECONDS,
};

use crate::ArgError;

/// One catalog entry. Schemas live in [`schema_for`] rather than here so they
/// can be built with `json!` instead of parsed from text at runtime.
struct ToolDef {
    name: &'static str,
    description: &'static str,
}

/// The catalog, in the order agents see it.
const TOOLS: &[ToolDef] = &[
    ToolDef {
        name: "list_sites",
        description: "List every site Yerd serves, with its domains, PHP version, and HTTPS state.",
    },
    ToolDef {
        name: "create_site",
        description: "Create a new Laravel site (background job: poll job_status with the returned job_id).",
    },
    ToolDef {
        name: "link_site",
        description: "Serve an existing project directory as <name>.<tld>.",
    },
    ToolDef {
        name: "park_directory",
        description: "Park a directory so each child folder is served as its own <folder>.<tld> site.",
    },
    ToolDef {
        name: "list_parked",
        description: "List the parked directory roots.",
    },
    ToolDef {
        name: "set_site_php",
        description: "Pin one site to a PHP version (the version must already be installed).",
    },
    ToolDef {
        name: "set_site_secure",
        description: "Turn HTTPS on or off for one site.",
    },
    ToolDef {
        name: "add_domain",
        description:
            "Add an extra domain or wildcard to a site or whole-host proxy, e.g. api.foo.<tld>.",
    },
    ToolDef {
        name: "remove_domain",
        description:
            "Remove a domain from a site or whole-host proxy (the last domain cannot be removed).",
    },
    ToolDef {
        name: "add_proxy",
        description: "Route a whole host, <name>.<tld>, to a local upstream URL.",
    },
    ToolDef {
        name: "remove_proxy",
        description: "Remove a whole-host proxy.",
    },
    ToolDef {
        name: "add_proxy_rule",
        description: "Proxy one path prefix of a site to a local upstream URL, e.g. app.<tld>/reverb.",
    },
    ToolDef {
        name: "remove_proxy_rule",
        description: "Remove a path-prefix proxy rule from a site.",
    },
    ToolDef {
        name: "list_proxies",
        description: "List whole-host proxies and path-prefix proxy rules.",
    },
    ToolDef {
        name: "list_worktrees",
        description: "List the git worktrees Yerd serves with their domain, parent site, branch, setup state and database, and the databases kept from removed ones.",
    },
    ToolDef {
        name: "add_worktree",
        description: "Create a git worktree of a Laravel site and serve it as its own site at <branch>.<site>.<tld>, with its .env, dependencies, database and build set up; a reply with ready false is not an error, so follow its note.",
    },
    ToolDef {
        name: "remove_worktree",
        description: "Delete a worktree Yerd created, its folder and any SQLite file in it included, and stop serving it; its branch is kept, and so is its database unless drop_database is true.",
    },
    ToolDef {
        name: "wait_worktree",
        description: "Wait until a worktree is set up, also one made with plain git worktree add; running out of time is not an error.",
    },
    ToolDef {
        name: "isolate_worktree_database",
        description: "Give a worktree its own database (background job: poll job_status with the returned job_id).",
    },
    ToolDef {
        name: "share_worktree_database",
        description: "Point a worktree back at the main site's database, keeping its own (background job: poll job_status with the returned job_id).",
    },
    ToolDef {
        name: "list_php",
        description: "List installed PHP versions, the default, available updates, global ini settings, and per-version Xdebug state.",
    },
    ToolDef {
        name: "list_available_php",
        description: "List the PHP versions Yerd can install.",
    },
    ToolDef {
        name: "install_php",
        description: "Install a PHP version (background job: poll job_status with the returned job_id).",
    },
    ToolDef {
        name: "set_default_php",
        description: "Set the global default PHP version used by new sites and the terminal.",
    },
    ToolDef {
        name: "set_php_setting",
        description: "Set one global PHP ini setting, e.g. memory_limit; an empty value resets it.",
    },
    ToolDef {
        name: "set_xdebug",
        description: "Turn Xdebug on or off for one PHP version, or change its modes and always/trigger start; an omitted enabled, modes or start keeps its current value.",
    },
    ToolDef {
        name: "list_services",
        description: "List Yerd's managed services (databases, caches, search, app servers) with run state and ports.",
    },
    ToolDef {
        name: "list_databases",
        description: "List the databases in a running SQL service.",
    },
    ToolDef {
        name: "create_database",
        description: "Create a database in a running SQL service.",
    },
    ToolDef {
        name: "snapshot_database",
        description: "Save a gzip snapshot of a database into Yerd's own snapshot folder, e.g. before a risky migration (background job: poll job_status with the returned job_id); snapshots are unnamed, so the oldest unnamed ones beyond the keep-count are pruned.",
    },
    ToolDef {
        name: "start_service",
        description: "Start a managed service by id, e.g. mysql or redis.",
    },
    ToolDef {
        name: "restart_service",
        description: "Restart a managed service, interrupting its open connections.",
    },
    ToolDef {
        name: "list_site_processes",
        description: "List every site's background processes (queue workers, Vite, Horizon) with run state.",
    },
    ToolDef {
        name: "start_site_processes",
        description: "Start one of a site's on_request or always processes by name, or omit name to start all of them; manual processes are refused.",
    },
    ToolDef {
        name: "restart_site_process",
        description: "Restart one of a site's on_request or always processes, e.g. a queue worker after a code change; manual processes are refused.",
    },
    ToolDef {
        name: "read_logs",
        description: "Read the tail of a log: a service's, a site process's, or a PHP version's FPM log (fatal errors, timeouts and crashed workers that never reach the app).",
    },
    ToolDef {
        name: "set_mail_enabled",
        description: "Turn Yerd's mail-capture SMTP sink on or off (takes effect on the next daemon restart).",
    },
    ToolDef {
        name: "list_mails",
        description: "List captured emails, newest first, as metadata only.",
    },
    ToolDef {
        name: "get_mail",
        description: "Read one captured email in full, including its decoded text and HTML bodies.",
    },
    ToolDef {
        name: "set_dumps_enabled",
        description: "Turn extension telemetry capture (dumps, queries, jobs) on or off globally; per-site recording is enabled in Insights.",
    },
    ToolDef {
        name: "dumps_status",
        description: "Report whether dump telemetry is enabled and listening, with per-category counts.",
    },
    ToolDef {
        name: "list_dumps",
        description: "Page buffered dump/telemetry events; pass the previous latest_id as since_id when polling, as a full dump buffer can exceed the response size limit.",
    },
    ToolDef {
        name: "insights_requests",
        description: "List requests Insights recorded for a site, newest or slowest first, with timing, status and detected issues.",
    },
    ToolDef {
        name: "get_insights_request",
        description: "Read one recorded request: its queries, dumps, logs and other events (a long timeline is cut, with issues kept whole), using the id and ts_ms from insights_requests.",
    },
    ToolDef {
        name: "status",
        description: "Health snapshot: ports, DNS, CA trust, PHP pools, services, and mail capture.",
    },
    ToolDef {
        name: "diagnose",
        description: "Run Yerd's doctor checks and report findings with their remedies.",
    },
    ToolDef {
        name: "job_status",
        description: "Poll a background job for state, phase, and new log lines; jobs are in-memory, so an unknown job_id means it expired or the daemon restarted.",
    },
];

/// Build the `tools/list` result. The `inputSchema` key is camelCase per the MCP
/// spec; the golden test pins it.
pub(crate) fn list_result() -> Value {
    let tools: Vec<Value> = TOOLS
        .iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": schema_for(t.name),
                "annotations": annotations_for(t.name),
            })
        })
        .collect();
    json!({ "tools": tools })
}

/// Look a tool up and turn its arguments into the daemon request it maps to.
/// Returns the catalog name alongside the request so the caller can render the
/// answer without re-matching the client's (unvalidated) string.
///
/// An argument key the tool's schema does not declare is rejected rather than
/// ignored, matching the advertised `additionalProperties: false`: a misspelt
/// optional argument would otherwise fall back to its default without a word.
pub(crate) fn build(name: &str, args: &Value) -> Result<(&'static str, Request), ArgError> {
    let def = TOOLS
        .iter()
        .find(|t| t.name == name)
        .ok_or_else(|| ArgError::UnknownTool(name.to_owned()))?;
    reject_undeclared(def.name, args)?;
    let request = build_request(def.name, args)?;
    Ok((def.name, request))
}

/// Fail on the first key of an object `args` that is not among the tool's
/// schema `properties`. Non-object `args` carry no keys, so they pass here and
/// each builder reports what it is missing.
fn reject_undeclared(name: &str, args: &Value) -> Result<(), ArgError> {
    let Some(given) = args.as_object() else {
        return Ok(());
    };
    let schema = schema_for(name);
    let declared = schema.get("properties").and_then(Value::as_object);
    match given
        .keys()
        .find(|key| !declared.is_some_and(|props| props.contains_key(key.as_str())))
    {
        Some(key) => Err(ArgError::Unexpected(key.clone())),
        None => Ok(()),
    }
}

/// Build the request one catalog tool maps to.
///
/// The trailing `UnknownTool` arm exists only to make the match total: [`build`]
/// resolves the name against [`TOOLS`] first, so it is reachable only if a
/// catalog entry has no arm here - which `tests/tools.rs::every_tool_builds_a_request`
/// rules out.
#[allow(clippy::too_many_lines)]
fn build_request(name: &'static str, args: &Value) -> Result<Request, ArgError> {
    let request = match name {
        "list_sites" => Request::ListSites,
        "create_site" => Request::CreateSite {
            spec: create_site_spec(args)?,
        },
        "link_site" => Request::Link {
            name: req_str(args, "name")?,
            path: PathBuf::from(req_str(args, "path")?),
        },
        "park_directory" => Request::Park {
            path: PathBuf::from(req_str(args, "path")?),
        },
        "list_parked" => Request::ListParked,
        "set_site_php" => Request::SetPhp {
            name: req_str(args, "name")?,
            version: req_php(args, "version")?,
        },
        "set_site_secure" => Request::SetSecure {
            name: req_str(args, "name")?,
            secure: req_bool(args, "secure")?,
        },
        "add_domain" => Request::AddDomain {
            name: req_str(args, "name")?,
            domain: req_str(args, "domain")?,
        },
        "remove_domain" => Request::RemoveDomain {
            name: req_str(args, "name")?,
            domain: req_str(args, "domain")?,
        },
        "add_proxy" => Request::AddProxy {
            name: req_str(args, "name")?,
            url: req_local_url(args, "url")?,
        },
        "remove_proxy" => Request::RemoveProxy {
            name: req_str(args, "name")?,
        },
        "add_proxy_rule" => Request::AddProxyRule {
            site: req_str(args, "site")?,
            prefix: req_str(args, "prefix")?,
            url: req_local_url(args, "url")?,
        },
        "remove_proxy_rule" => Request::RemoveProxyRule {
            site: req_str(args, "site")?,
            prefix: req_str(args, "prefix")?,
        },
        "list_proxies" => Request::ListProxies,
        "list_worktrees" => Request::ListWorktrees {
            site: opt_str(args, "site")?,
        },
        "add_worktree" => Request::WorktreeAdd {
            spec: Box::new(add_worktree_spec(args)?),
        },
        "remove_worktree" => Request::WorktreeRemove {
            path: PathBuf::from(req_str(args, "path")?),
            force: opt_bool(args, "force", false)?,
            drop_database: opt_bool(args, "drop_database", false)?,
        },
        "wait_worktree" => Request::WorktreeWait {
            path: PathBuf::from(req_str(args, "path")?),
            timeout_seconds: worktree_timeout(args)?,
        },
        "isolate_worktree_database" => isolate_worktree_request(args)?,
        "share_worktree_database" => Request::WorktreeSetDatabase {
            path: PathBuf::from(req_str(args, "path")?),
            db: WorktreeDbMode::Share,
            migrate: None,
        },
        "list_php" => Request::ListPhp,
        "list_available_php" => Request::AvailablePhp,
        "install_php" => Request::InstallPhpStreamed {
            version: req_php(args, "version")?,
            confirm_legacy: false,
        },
        "set_default_php" => Request::SetDefaultPhp {
            version: req_php(args, "version")?,
        },
        "set_php_setting" => {
            let mut settings = BTreeMap::new();
            settings.insert(req_str(args, "name")?, req_str(args, "value")?);
            Request::SetPhpSettings { settings }
        }
        "set_xdebug" => set_xdebug_request(args)?,
        "list_services" => Request::ListServices,
        "list_databases" => Request::ListDatabases {
            service: req_str(args, "service")?,
        },
        "create_database" => Request::CreateDatabase {
            service: req_str(args, "service")?,
            name: req_str(args, "name")?,
        },
        "snapshot_database" => Request::CreateDbSnapshot {
            service: req_str(args, "service")?,
            name: req_str(args, "name")?,
            snapshot_name: None,
        },
        "start_service" => Request::StartService {
            service: req_str(args, "service")?,
        },
        "restart_service" => Request::RestartService {
            service: req_str(args, "service")?,
        },
        "list_site_processes" => Request::ListSiteProcesses,
        "start_site_processes" => Request::AgentStartSiteProcesses {
            site: req_str(args, "site")?,
            name: opt_str(args, "name")?,
        },
        "restart_site_process" => Request::AgentRestartSiteProcess {
            site: req_str(args, "site")?,
            name: req_str(args, "name")?,
        },
        "read_logs" => read_logs_request(args)?,
        "insights_requests" => Request::ListInsightsRequests {
            site: req_str(args, "site")?,
            range: opt_mapped(args, "range", INSIGHTS_RANGES, InsightsRange::OneHour)?,
            query: opt_str(args, "query")?,
            sort: opt_mapped(
                args,
                "sort",
                &[
                    ("recent", InsightsSort::Recent),
                    ("slowest", InsightsSort::Slowest),
                ],
                InsightsSort::Recent,
            )?,
            limit: bounded_u32(args, "limit", DEFAULT_INSIGHTS_LIMIT, MAX_INSIGHTS_LIMIT)?,
        },
        "get_insights_request" => Request::GetInsightsRequest {
            site: req_str(args, "site")?,
            request_id: req_str(args, "request_id")?,
            ts_ms: req_u64(args, "ts_ms")?,
        },
        "set_mail_enabled" => Request::SetMailEnabled {
            enabled: req_bool(args, "enabled")?,
        },
        "list_mails" => Request::ListMails,
        "get_mail" => Request::GetMail {
            id: req_str(args, "id")?,
        },
        "set_dumps_enabled" => Request::SetDumpsEnabled {
            enabled: req_bool(args, "enabled")?,
        },
        "dumps_status" => Request::DumpsStatus,
        "list_dumps" => Request::ListDumps {
            since_id: opt_u64(args, "since_id", 0)?,
        },
        "status" => Request::Status,
        "diagnose" => Request::Diagnose,
        "job_status" => Request::AgentJobStatus {
            job_id: req_str(args, "job_id")?,
            cursor: opt_u64(args, "cursor", 0)?,
        },
        other => return Err(ArgError::UnknownTool(other.to_owned())),
    };
    Ok(request)
}

/// Lines `read_logs` returns when `lines` is omitted.
const DEFAULT_LOG_LINES: u32 = 100;
/// Upper bound on `read_logs` lines: every line is paid for in tokens.
const MAX_LOG_LINES: u32 = 500;
/// Rows `insights_requests` returns when `limit` is omitted.
const DEFAULT_INSIGHTS_LIMIT: u32 = 50;
/// Upper bound on `insights_requests` rows. Lower than the daemon's own cap of
/// 500 so a full page stays a size an MCP client accepts in one result.
const MAX_INSIGHTS_LIMIT: u32 = 100;
const INSIGHTS_RANGES: &[(&str, InsightsRange)] = &[
    ("5m", InsightsRange::FiveMinutes),
    ("1h", InsightsRange::OneHour),
    ("24h", InsightsRange::OneDay),
];

/// The longest a worktree tool holds its reply, the daemon's own cap.
const MAX_WORKTREE_TIMEOUT: u32 = 1800;
/// The database modes an agent may ask for, for error messages and the schema.
const WORKTREE_DB_MODES: &str = "auto, empty, clone-main, clone-<branch>, reuse";

/// What `add_worktree` creates. `db` stays unset when it isn't given, so the
/// daemon can tell a default from a choice.
fn add_worktree_spec(args: &Value) -> Result<WorktreeAddSpec, ArgError> {
    let branch = opt_ref(args, "branch")?;
    let base = opt_ref(args, "base")?;
    let git_args = opt_strings(args, "git_args")?;
    if branch.is_none() && git_args.is_empty() {
        return Err(ArgError::NeedsOneOf("`branch` or `git_args`"));
    }
    let extra = if branch.is_some() { "branch" } else { "base" };
    if !git_args.is_empty() && (branch.is_some() || base.is_some()) {
        return Err(ArgError::Invalid {
            name: "git_args",
            reason: format!("it can't be combined with `{extra}`"),
        });
    }
    if yerd_core::worktree::git::overwrites(&git_args) {
        return Err(ArgError::Invalid {
            name: "git_args",
            reason: "-B, -f and --force can discard work, so only the user can use them, with \
                     `yerd worktree add`"
                .to_owned(),
        });
    }
    Ok(WorktreeAddSpec {
        site: req_str(args, "site")?,
        branch,
        base,
        git_args,
        build: opt_worktree_build(args)?,
        db: opt_worktree_db(args)?,
        migrate: opt_bool(args, "migrate", true)?,
        wait: opt_bool(args, "wait", true)?,
        timeout_seconds: worktree_timeout(args)?,
    })
}

/// What to build. A `worker:` is refused, because it starts a site process even
/// when that is `manual`, which agents may not do.
fn opt_worktree_build(args: &Value) -> Result<WorktreeBuild, ArgError> {
    match opt_parsed(args, "build")? {
        Some(WorktreeBuild::Worker(_)) => Err(ArgError::Invalid {
            name: "build",
            reason: "a worker can be any command, so only the user can start one this way, with \
                     `yerd worktree setup --build`"
                .to_owned(),
        }),
        build => Ok(build.unwrap_or(WorktreeBuild::Auto)),
    }
}

/// `isolate_worktree_database`, which refuses `share`: that has its own tool.
fn isolate_worktree_request(args: &Value) -> Result<Request, ArgError> {
    let db = opt_worktree_db(args)?.unwrap_or(WorktreeDbMode::Empty);
    if db == WorktreeDbMode::Share {
        return Err(ArgError::NotAllowed {
            name: "db",
            allowed: WORKTREE_DB_MODES.to_owned(),
        });
    }
    Ok(Request::WorktreeSetDatabase {
        path: PathBuf::from(req_str(args, "path")?),
        db,
        migrate: maybe_bool(args, "migrate")?,
    })
}

fn worktree_timeout(args: &Value) -> Result<u32, ArgError> {
    bounded_u32(
        args,
        "timeout_seconds",
        DEFAULT_WORKTREE_TIMEOUT_SECONDS,
        MAX_WORKTREE_TIMEOUT,
    )
}

/// An optional database mode. The ones that replace a database that may hold
/// data are refused here, so they never reach the daemon from an agent.
fn opt_worktree_db(args: &Value) -> Result<Option<WorktreeDbMode>, ArgError> {
    let mode = opt_parsed(args, "db")?;
    if matches!(mode, Some(WorktreeDbMode::Reset | WorktreeDbMode::Reseed)) {
        return Err(ArgError::Invalid {
            name: "db",
            reason: "it replaces what the database holds, so only the user can ask for it, with \
                     `yerd worktree setup --db`"
                .to_owned(),
        });
    }
    Ok(mode)
}

/// An optional git ref. One starting with `-` would be read as an option.
fn opt_ref(args: &Value, name: &'static str) -> Result<Option<String>, ArgError> {
    let value = opt_str(args, name)?;
    if value.as_ref().is_some_and(|value| value.starts_with('-')) {
        return Err(ArgError::Invalid {
            name,
            reason: "it must not start with `-`".to_owned(),
        });
    }
    Ok(value)
}

fn opt_parsed<T>(args: &Value, name: &'static str) -> Result<Option<T>, ArgError>
where
    T: FromStr,
    T::Err: std::fmt::Display,
{
    opt_str(args, name)?
        .map(|value| {
            value.parse().map_err(|e: T::Err| ArgError::Invalid {
                name,
                reason: e.to_string(),
            })
        })
        .transpose()
}

fn opt_strings(args: &Value, name: &'static str) -> Result<Vec<String>, ArgError> {
    let expected = || ArgError::Type {
        name,
        expected: "an array of strings",
    };
    match args.get(name) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| item.as_str().map(str::to_owned).ok_or_else(expected))
            .collect(),
        Some(_) => Err(expected()),
    }
}

/// `read_logs` maps to one of three log requests, chosen by `source`. Each
/// source needs its own identifying arguments; the others are ignored.
fn read_logs_request(args: &Value) -> Result<Request, ArgError> {
    #[derive(Clone, Copy)]
    enum Source {
        Service,
        SiteProcess,
        Php,
    }
    let source = req_mapped(
        args,
        "source",
        &[
            ("service", Source::Service),
            ("site_process", Source::SiteProcess),
            ("php", Source::Php),
        ],
    )?;
    let lines = bounded_u32(args, "lines", DEFAULT_LOG_LINES, MAX_LOG_LINES)?;
    Ok(match source {
        Source::Service => Request::ServiceLogs {
            service: req_str(args, "service")?,
            lines,
        },
        Source::SiteProcess => Request::SiteProcessLogs {
            site: req_str(args, "site")?,
            name: req_str(args, "name")?,
            lines,
        },
        Source::Php => Request::PhpLogs {
            version: req_php(args, "version")?,
            lines,
        },
    })
}

/// The MCP `annotations` for a tool, so clients can auto-approve safe calls.
///
/// The spec defaults `destructiveHint` and `openWorldHint` to true, so every
/// hint is spelled out. A tool missing from these lists is reported as
/// changing existing state, the cautious default. "Destructive" follows the
/// spec's sense of anything beyond an additive update: setters and removals
/// replace or revert state, and a restart interrupts work in flight.
fn annotations_for(name: &str) -> Value {
    const READ_ONLY: &[&str] = &[
        "list_sites",
        "list_parked",
        "list_proxies",
        "list_worktrees",
        "wait_worktree",
        "list_php",
        "list_available_php",
        "list_services",
        "list_databases",
        "list_site_processes",
        "read_logs",
        "list_mails",
        "get_mail",
        "dumps_status",
        "list_dumps",
        "insights_requests",
        "get_insights_request",
        "status",
        "diagnose",
        "job_status",
    ];
    const ADDITIVE: &[&str] = &[
        "create_site",
        "park_directory",
        "add_domain",
        "add_proxy",
        "add_proxy_rule",
        "add_worktree",
        "install_php",
        "create_database",
        "start_service",
    ];
    const IDEMPOTENT: &[&str] = &[
        "set_site_php",
        "set_site_secure",
        "remove_domain",
        "remove_proxy",
        "remove_proxy_rule",
        "set_default_php",
        "set_php_setting",
        "set_xdebug",
        "start_service",
        "set_mail_enabled",
        "set_dumps_enabled",
    ];
    const OPEN_WORLD: &[&str] = &[
        "create_site",
        "add_worktree",
        "list_available_php",
        "install_php",
        "set_xdebug",
        "diagnose",
    ];

    let open_world = OPEN_WORLD.contains(&name);
    if READ_ONLY.contains(&name) {
        json!({ "readOnlyHint": true, "openWorldHint": open_world })
    } else {
        json!({
            "readOnlyHint": false,
            "destructiveHint": !ADDITIVE.contains(&name),
            "idempotentHint": IDEMPOTENT.contains(&name),
            "openWorldHint": open_world,
        })
    }
}

/// `set_xdebug` with at least one of `enabled`, `modes` or `start`: with none
/// (or all null) the call would change nothing, which is almost certainly a
/// malformed call rather than an intended no-op.
fn set_xdebug_request(args: &Value) -> Result<Request, ArgError> {
    let version = opt_php(args, "version")?;
    let enabled = maybe_bool(args, "enabled")?;
    let modes = opt_xdebug_modes(args, "modes")?;
    let start = opt_mapped(
        args,
        "start",
        &[
            ("always", Some(XdebugStart::Always)),
            ("trigger", Some(XdebugStart::Trigger)),
        ],
        None,
    )?;
    if enabled.is_none() && modes.is_none() && start.is_none() {
        return Err(ArgError::NeedsOneOf("`enabled`, `modes` or `start`"));
    }
    Ok(Request::SetXdebug {
        version,
        enabled,
        modes,
        start,
    })
}

/// Laravel-only in v1. The knobs an agent plausibly cares about are arguments;
/// the rest take the same defaults as the GUI's create-site wizard.
fn create_site_spec(args: &Value) -> Result<yerd_ipc::CreateSiteSpec, ArgError> {
    const STARTER_KITS: &[(&str, yerd_ipc::StarterKit)] = &[
        ("none", yerd_ipc::StarterKit::None),
        ("react", yerd_ipc::StarterKit::React),
        ("vue", yerd_ipc::StarterKit::Vue),
        ("livewire", yerd_ipc::StarterKit::Livewire),
        ("svelte", yerd_ipc::StarterKit::Svelte),
    ];
    const TESTING: &[(&str, yerd_ipc::Testing)] = &[
        ("pest", yerd_ipc::Testing::Pest),
        ("phpunit", yerd_ipc::Testing::PhpUnit),
    ];
    const DATABASES: &[(&str, yerd_ipc::Database)] = &[
        ("sqlite", yerd_ipc::Database::Sqlite),
        ("mysql", yerd_ipc::Database::Mysql),
        ("mariadb", yerd_ipc::Database::Mariadb),
        ("pgsql", yerd_ipc::Database::Pgsql),
    ];
    const JS_RUNTIMES: &[(&str, yerd_ipc::JsRuntime)] = &[
        ("npm", yerd_ipc::JsRuntime::Npm),
        ("bun", yerd_ipc::JsRuntime::Bun),
        ("pnpm", yerd_ipc::JsRuntime::Pnpm),
        ("skip", yerd_ipc::JsRuntime::Skip),
    ];

    Ok(yerd_ipc::CreateSiteSpec {
        name: req_str(args, "name")?,
        parent_dir: PathBuf::from(req_str(args, "parent_dir")?),
        php: req_php(args, "php")?,
        secure: opt_bool(args, "secure", true)?,
        framework: yerd_ipc::Framework::Laravel {
            options: yerd_ipc::LaravelOptions {
                starter_kit: opt_mapped(
                    args,
                    "starter_kit",
                    STARTER_KITS,
                    yerd_ipc::StarterKit::None,
                )?,
                auth: yerd_ipc::AuthProvider::Laravel,
                livewire_class_components: false,
                teams: false,
                testing: opt_mapped(args, "testing", TESTING, yerd_ipc::Testing::Pest)?,
                database: opt_mapped(args, "database", DATABASES, yerd_ipc::Database::Sqlite)?,
                js: opt_mapped(args, "js", JS_RUNTIMES, yerd_ipc::JsRuntime::Npm)?,
                git: opt_bool(args, "git", false)?,
                boost: false,
                node: None,
            },
        },
    })
}

#[allow(clippy::too_many_lines)]
fn schema_for(name: &str) -> Value {
    match name {
        "create_site" => schema(
            &[
                ("name", string_prop("Site name: one DNS label, becomes <name>.<tld> and the new project directory")),
                ("parent_dir", string_prop("Absolute path of the directory to create the project inside")),
                ("php", string_prop("PHP version to serve the site with, e.g. \"8.4\"")),
                ("secure", bool_prop("Serve over HTTPS (default true)")),
                ("starter_kit", enum_prop("Laravel starter kit (default none)", &["none", "react", "vue", "livewire", "svelte"])),
                ("testing", enum_prop("Testing framework (default pest)", &["pest", "phpunit"])),
                ("database", enum_prop("Database driver written into .env (default sqlite)", &["sqlite", "mysql", "mariadb", "pgsql"])),
                ("js", enum_prop("Install and build frontend dependencies with this runtime; use skip when Node is unavailable (default npm)", &["npm", "bun", "pnpm", "skip"])),
                ("git", bool_prop("Initialise a git repository (default false)")),
            ],
            &["name", "parent_dir", "php"],
        ),
        "link_site" => schema(
            &[
                ("name", string_prop("Site name: one DNS label, becomes <name>.<tld>")),
                ("path", string_prop("Absolute path of the existing project directory")),
            ],
            &["name", "path"],
        ),
        "park_directory" => schema(
            &[("path", string_prop("Absolute path of the directory to park"))],
            &["path"],
        ),
        "set_site_php" => schema(
            &[
                ("name", string_prop("Site name")),
                ("version", string_prop("An installed PHP version, e.g. \"8.4\"")),
            ],
            &["name", "version"],
        ),
        "set_site_secure" => schema(
            &[
                ("name", string_prop("Site name")),
                ("secure", bool_prop("True to serve over HTTPS, false for HTTP")),
            ],
            &["name", "secure"],
        ),
        "add_domain" | "remove_domain" => schema(
            &[
                ("name", string_prop("Site or proxy name")),
                ("domain", string_prop("Full domain, e.g. api.foo.<tld> or *.foo.<tld>")),
            ],
            &["name", "domain"],
        ),
        "add_proxy" => schema(
            &[
                ("name", string_prop("Host label: serves <name>.<tld>")),
                ("url", string_prop("Upstream URL on this machine, e.g. http://127.0.0.1:8000; remote hosts are refused")),
            ],
            &["name", "url"],
        ),
        "remove_proxy" => schema(
            &[("name", string_prop("Host label of the proxy to remove"))],
            &["name"],
        ),
        "add_proxy_rule" => schema(
            &[
                ("site", string_prop("Site name the rule applies to")),
                ("prefix", string_prop("Path prefix starting with /, e.g. /reverb")),
                ("url", string_prop("Upstream URL on this machine, e.g. http://127.0.0.1:8080; remote hosts are refused")),
            ],
            &["site", "prefix", "url"],
        ),
        "remove_proxy_rule" => schema(
            &[
                ("site", string_prop("Site name the rule applies to")),
                ("prefix", string_prop("Path prefix of the rule to remove")),
            ],
            &["site", "prefix"],
        ),
        "install_php" | "set_default_php" => schema(
            &[("version", string_prop("PHP version, e.g. \"8.4\""))],
            &["version"],
        ),
        "set_php_setting" => schema(
            &[
                ("name", string_prop("Ini setting name, e.g. memory_limit")),
                ("value", string_prop("New value; an empty string resets the setting to PHP's default")),
            ],
            &["name", "value"],
        ),
        "set_xdebug" => schema(
            &[
                ("version", string_prop("An installed PHP version, e.g. \"8.4\"; omit for the default PHP")),
                ("enabled", bool_prop("True to load Xdebug into that version's FPM pool, false to stop loading it; omit to keep the current state")),
                ("modes", string_array_prop(
                    "Xdebug modes (non-empty); omit to keep the current modes (default debug)",
                    &XdebugMode::ALL.map(XdebugMode::as_str),
                )),
                ("start", enum_prop("When a debug session starts; omit to keep the current value (default always)", &["always", "trigger"])),
            ],
            &[],
        ),
        "list_databases" => schema(
            &[("service", string_prop("Service id, e.g. mysql, mariadb, or postgres"))],
            &["service"],
        ),
        "create_database" => schema(
            &[
                ("service", string_prop("Service id, e.g. mysql, mariadb, or postgres")),
                ("name", string_prop("Database name to create")),
            ],
            &["service", "name"],
        ),
        "snapshot_database" => schema(
            &[
                ("service", string_prop("Service id, e.g. mysql, mariadb, or postgres")),
                ("name", string_prop("Database name to snapshot")),
            ],
            &["service", "name"],
        ),
        "set_mail_enabled" | "set_dumps_enabled" => schema(
            &[("enabled", bool_prop("True to enable, false to disable"))],
            &["enabled"],
        ),
        "get_mail" => schema(
            &[("id", string_prop("Mail id from list_mails"))],
            &["id"],
        ),
        "list_dumps" => schema(
            &[("since_id", int_prop("Return only events newer than this id; 0 (the default) returns the whole buffer"))],
            &[],
        ),
        "start_service" | "restart_service" => schema(
            &[("service", string_prop("Service id from list_services, e.g. mysql or redis"))],
            &["service"],
        ),
        "start_site_processes" => schema(
            &[
                ("site", string_prop("Site name")),
                ("name", string_prop("Process name from list_site_processes; omit to start the site's set")),
            ],
            &["site"],
        ),
        "restart_site_process" => schema(
            &[
                ("site", string_prop("Site name")),
                ("name", string_prop("Process name from list_site_processes")),
            ],
            &["site", "name"],
        ),
        "read_logs" => schema(
            &[
                ("source", enum_prop("Which log to read", &["service", "site_process", "php"])),
                ("service", string_prop("Service id, required when source is service")),
                ("site", string_prop("Site name, required when source is site_process")),
                ("name", string_prop("Process name, required when source is site_process")),
                ("version", string_prop("Installed PHP version, e.g. \"8.4\", required when source is php; the FPM log covers the running daemon only")),
                ("lines", bounded_int_prop("Trailing lines to return (default 100)", MAX_LOG_LINES)),
            ],
            &["source"],
        ),
        "insights_requests" => schema(
            &[
                ("site", string_prop("Site name; Insights must be recording for it")),
                ("range", enum_prop("Time range (default 1h)", &["5m", "1h", "24h"])),
                ("sort", enum_prop("Order (default recent)", &["recent", "slowest"])),
                ("query", string_prop("Case-insensitive filter over method, path and route")),
                ("limit", bounded_int_prop("Maximum rows (default 50)", MAX_INSIGHTS_LIMIT)),
            ],
            &["site"],
        ),
        "list_worktrees" => schema(
            &[("site", string_prop("Only this site's worktrees"))],
            &[],
        ),
        "add_worktree" => schema(
            &[
                ("site", string_prop("The Laravel site served from the repository's main checkout")),
                ("branch", string_prop("Branch to check out, created when it doesn't exist; required unless git_args is given")),
                ("base", string_prop("What a new branch starts from (default: the main checkout's HEAD)")),
                ("git_args", json!({
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Arguments for git worktree add instead of branch and base; a path must be absolute and may be left out; -B, -f and --force are refused",
                })),
                ("build", string_prop("What to build: auto (default), skip or script:<name>")),
                ("db", string_prop("Database: share (default: the main site's), auto, empty, clone-main, clone-<branch> or reuse (the one kept for this branch)")),
                ("migrate", bool_prop("Run migrations on the worktree's own database (default true)")),
                ("wait", bool_prop("Wait until setup ends or timeout_seconds passes (default true); when false, use wait_worktree or job_status later")),
                ("timeout_seconds", bounded_int_prop("Longest to wait, in seconds (default 300)", MAX_WORKTREE_TIMEOUT)),
            ],
            &["site"],
        ),
        "remove_worktree" => schema(
            &[
                ("path", string_prop("The worktree's absolute folder, from list_worktrees")),
                ("force", bool_prop("Discard uncommitted changes, which are otherwise refused (default false)")),
                ("drop_database", bool_prop("Also drop the worktree's own database, if Yerd created it (default false)")),
            ],
            &["path"],
        ),
        "wait_worktree" => schema(
            &[
                ("path", string_prop("The worktree's absolute folder")),
                ("timeout_seconds", bounded_int_prop("Longest to wait, in seconds (default 300)", MAX_WORKTREE_TIMEOUT)),
            ],
            &["path"],
        ),
        "isolate_worktree_database" => schema(
            &[
                ("path", string_prop("The worktree's absolute folder, from list_worktrees")),
                ("db", string_prop("What it starts with: empty (default), clone-main, clone-<branch>, auto or reuse (the one kept for this branch)")),
                ("migrate", bool_prop("Run migrations on it")),
            ],
            &["path"],
        ),
        "share_worktree_database" => schema(
            &[("path", string_prop("The worktree's absolute folder, from list_worktrees"))],
            &["path"],
        ),
        "get_insights_request" => schema(
            &[
                ("site", string_prop("Site name")),
                ("request_id", string_prop("The id of a row from insights_requests")),
                ("ts_ms", int_prop("The request's ts_ms from insights_requests")),
            ],
            &["site", "request_id", "ts_ms"],
        ),
        "job_status" => schema(
            &[
                ("job_id", string_prop("Job id returned by create_site, install_php, snapshot_database or a worktree tool")),
                ("cursor", int_prop("Log cursor: pass the next_cursor from the previous poll to get only new lines (default 0)")),
            ],
            &["job_id"],
        ),
        _ => no_args(),
    }
}

fn schema(props: &[(&str, Value)], required: &[&str]) -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in props {
        map.insert((*key).to_owned(), value.clone());
    }
    let mut root = serde_json::Map::new();
    root.insert("type".to_owned(), json!("object"));
    root.insert("properties".to_owned(), Value::Object(map));
    if !required.is_empty() {
        root.insert("required".to_owned(), json!(required));
    }
    root.insert("additionalProperties".to_owned(), json!(false));
    Value::Object(root)
}

fn no_args() -> Value {
    json!({ "type": "object", "properties": {}, "additionalProperties": false })
}

fn string_prop(description: &str) -> Value {
    json!({ "type": "string", "description": description })
}

fn bool_prop(description: &str) -> Value {
    json!({ "type": "boolean", "description": description })
}

fn int_prop(description: &str) -> Value {
    json!({ "type": "integer", "minimum": 0, "description": description })
}

fn bounded_int_prop(description: &str, maximum: u32) -> Value {
    json!({ "type": "integer", "minimum": 1, "maximum": maximum, "description": description })
}

fn enum_prop(description: &str, values: &[&str]) -> Value {
    json!({ "type": "string", "enum": values, "description": description })
}

fn string_array_prop(description: &str, values: &[&str]) -> Value {
    json!({
        "type": "array",
        "items": { "type": "string", "enum": values },
        "minItems": 1,
        "description": description,
    })
}

fn req_str(args: &Value, name: &'static str) -> Result<String, ArgError> {
    match args.get(name) {
        None | Some(Value::Null) => Err(ArgError::Missing(name)),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(ArgError::Type {
            name,
            expected: "a string",
        }),
    }
}

fn req_bool(args: &Value, name: &'static str) -> Result<bool, ArgError> {
    maybe_bool(args, name)?.ok_or(ArgError::Missing(name))
}

/// An optional boolean with no default: `None` when absent or null.
fn maybe_bool(args: &Value, name: &'static str) -> Result<Option<bool>, ArgError> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(ArgError::Type {
            name,
            expected: "a boolean",
        }),
    }
}

fn opt_bool(args: &Value, name: &'static str, default: bool) -> Result<bool, ArgError> {
    Ok(maybe_bool(args, name)?.unwrap_or(default))
}

fn opt_u64(args: &Value, name: &'static str, default: u64) -> Result<u64, ArgError> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v.as_u64().ok_or(ArgError::Type {
            name,
            expected: "a non-negative integer",
        }),
    }
}

fn req_u64(args: &Value, name: &'static str) -> Result<u64, ArgError> {
    match args.get(name) {
        None | Some(Value::Null) => Err(ArgError::Missing(name)),
        Some(_) => opt_u64(args, name, 0),
    }
}

/// An optional count in `1..=max`. Zero is refused because it would return an
/// empty answer that reads as "nothing there".
fn bounded_u32(args: &Value, name: &'static str, default: u32, max: u32) -> Result<u32, ArgError> {
    let value = opt_u32(args, name, default)?;
    if value == 0 || value > max {
        return Err(ArgError::Invalid {
            name,
            reason: format!("must be between 1 and {max}"),
        });
    }
    Ok(value)
}

fn opt_u32(args: &Value, name: &'static str, default: u32) -> Result<u32, ArgError> {
    let wide = opt_u64(args, name, u64::from(default))?;
    u32::try_from(wide).map_err(|_| ArgError::Type {
        name,
        expected: "an integer no larger than 4294967295",
    })
}

/// An optional string with no default: `None` when absent or null.
fn opt_str(args: &Value, name: &'static str) -> Result<Option<String>, ArgError> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => req_str(args, name).map(Some),
    }
}

/// A proxy upstream, restricted to this machine.
///
/// Proxies are the one thing in the catalog whose blast radius leaves the box.
/// A rule pointing `app.test/api` at a remote host makes the developer's browser
/// send that site's cookies and bearer tokens there, over an origin their system
/// already trusts, with no TLS warning - and the rule outlives the agent session
/// that added it. An agent acting on instructions injected into a page or file
/// it read is exactly the case that matters, and it is the same egress risk that
/// kept tunnels out of the catalog, so the two are treated alike.
///
/// This costs no real capability: these tools exist to wire up local dev
/// services (Vite, Reverb, a local API), which is what their descriptions
/// advertise. A genuine off-box upstream is still one `yerd proxy add` away, by
/// a human who meant it.
fn req_local_url(args: &Value, name: &'static str) -> Result<String, ArgError> {
    let raw = req_str(args, name)?;
    let target = yerd_core::UpstreamTarget::from_url_str(&raw).map_err(|e| ArgError::Invalid {
        name,
        reason: e.to_string(),
    })?;
    if !is_loopback_host(target.host()) {
        return Err(ArgError::Invalid {
            name,
            reason: format!(
                "`{}` is not a loopback address. Proxy upstreams must name this machine \
                 explicitly: localhost, 127.0.0.0/8, or ::1. A dev server that advertises \
                 0.0.0.0:PORT is reachable at 127.0.0.1:PORT. If a genuinely remote upstream is \
                 wanted, ask the user to add it themselves with `yerd proxy add`.",
                target.host()
            ),
        });
    }
    Ok(raw)
}

/// Whether a host names this machine.
///
/// Matches the literal host rather than resolving it: resolution is I/O (which
/// this crate does not do), and a name that resolves to `127.0.0.1` today can
/// resolve elsewhere tomorrow. The accepted set is therefore closed and exact -
/// `localhost`, `127.0.0.0/8`, `::1` - with no suffix or substring matching that
/// `localhost.attacker.com` could slip through.
///
/// Anything it cannot recognise is refused, so the gate never has to out-guess
/// the resolver. That costs a few odd-but-local spellings (`0.0.0.0`, `127.1`,
/// `::ffff:127.0.0.1`), which fail in the safe direction and are covered by the
/// error text.
///
/// Takes the host as [`yerd_core::UpstreamTarget`] parsed it: already
/// lowercased and with IPv6 brackets stripped, so this sees `localhost` and
/// `::1`, never `LOCALHOST` or `[::1]`.
fn is_loopback_host(host: &str) -> bool {
    host == "localhost"
        || host
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

fn req_php(args: &Value, name: &'static str) -> Result<PhpVersion, ArgError> {
    let raw = req_str(args, name)?;
    PhpVersion::from_str(&raw).map_err(|e| ArgError::Invalid {
        name,
        reason: e.to_string(),
    })
}

fn opt_php(args: &Value, name: &'static str) -> Result<Option<PhpVersion>, ArgError> {
    match args.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => req_php(args, name).map(Some),
    }
}

/// An optional array of Xdebug mode names. An unknown mode, `off`, or an empty
/// array is rejected here so the agent gets `-32602` rather than a daemon error.
fn opt_xdebug_modes(args: &Value, name: &'static str) -> Result<Option<Vec<XdebugMode>>, ArgError> {
    let items = match args.get(name) {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Array(items)) => items,
        Some(_) => {
            return Err(ArgError::Type {
                name,
                expected: "an array of strings",
            })
        }
    };
    let modes = items
        .iter()
        .map(|item| {
            let raw = item.as_str().ok_or(ArgError::Type {
                name,
                expected: "an array of strings",
            })?;
            XdebugMode::from_str(raw).map_err(|e| ArgError::Invalid {
                name,
                reason: e.to_string(),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if modes.is_empty() {
        return Err(ArgError::Invalid {
            name,
            reason: yerd_core::XdebugError::EmptyModes.to_string(),
        });
    }
    Ok(Some(modes))
}

/// Resolve an optional string argument against a table of accepted values,
/// returning the mapped variant. Table-driven so there is no unreachable
/// "validated but unmapped" arm.
fn opt_mapped<T: Clone>(
    args: &Value,
    name: &'static str,
    table: &[(&str, T)],
    default: T,
) -> Result<T, ArgError> {
    Ok(maybe_mapped(args, name, table)?.unwrap_or(default))
}

/// A required argument resolved against a table of accepted values.
fn req_mapped<T: Clone>(
    args: &Value,
    name: &'static str,
    table: &[(&str, T)],
) -> Result<T, ArgError> {
    maybe_mapped(args, name, table)?.ok_or(ArgError::Missing(name))
}

/// [`opt_mapped`] without a default: `None` when absent or null.
fn maybe_mapped<T: Clone>(
    args: &Value,
    name: &'static str,
    table: &[(&str, T)],
) -> Result<Option<T>, ArgError> {
    let raw = match args.get(name) {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::String(s)) => s.clone(),
        Some(_) => {
            return Err(ArgError::Type {
                name,
                expected: "a string",
            })
        }
    };
    table
        .iter()
        .find(|(key, _)| *key == raw)
        .map(|(_, value)| Some(value.clone()))
        .ok_or_else(|| ArgError::NotAllowed {
            name,
            allowed: table
                .iter()
                .map(|(key, _)| *key)
                .collect::<Vec<_>>()
                .join(", "),
        })
}
