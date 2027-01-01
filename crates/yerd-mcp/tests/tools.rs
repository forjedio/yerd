//! The tool catalog: every tool maps to the daemon request it claims to, and
//! every catalog entry is well-formed.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::{json, Value};
use yerd_core::PhpVersion;
use yerd_ipc::{Request, WorktreeAddSpec, WorktreeBuild, WorktreeDbMode};
use yerd_mcp::{Availability, Outgoing, Server, LATEST_PROTOCOL_VERSION};

fn ready() -> Server {
    let mut s = Server::new(Availability::Enabled, "9.9.9");
    let init = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": { "protocolVersion": LATEST_PROTOCOL_VERSION, "capabilities": {} },
    })
    .to_string();
    let _ = s.handle_line(&init);
    s
}

/// Drive one `tools/call` and return the request it produced.
fn built(tool: &str, args: Value) -> Request {
    let line = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": tool, "arguments": args },
    })
    .to_string();
    match ready().handle_line(&line) {
        Outgoing::CallDaemon(call) => call.request,
        other => panic!("{tool} did not produce a daemon call: {other:?}"),
    }
}

fn tools_list() -> Vec<Value> {
    let line = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }).to_string();
    let Outgoing::Reply(reply) = ready().handle_line(&line) else {
        panic!("tools/list did not reply");
    };
    let v: Value = serde_json::from_str(&reply).unwrap();
    v.pointer("/result/tools")
        .and_then(Value::as_array)
        .cloned()
        .expect("tools array")
}

fn tool_names() -> Vec<String> {
    tools_list()
        .iter()
        .filter_map(|t| t["name"].as_str().map(str::to_owned))
        .collect()
}

/// The catalog is the contract agents build their calls against, so adding,
/// removing, or renaming a tool should be a deliberate, reviewed act rather
/// than a side effect of another change.
#[test]
fn catalog_names_are_pinned() {
    let expected = [
        "list_sites",
        "create_site",
        "link_site",
        "park_directory",
        "list_parked",
        "set_site_php",
        "set_site_secure",
        "add_domain",
        "remove_domain",
        "add_proxy",
        "remove_proxy",
        "add_proxy_rule",
        "remove_proxy_rule",
        "list_proxies",
        "list_worktrees",
        "add_worktree",
        "remove_worktree",
        "wait_worktree",
        "isolate_worktree_database",
        "share_worktree_database",
        "list_php",
        "list_available_php",
        "install_php",
        "set_default_php",
        "set_php_setting",
        "set_xdebug",
        "list_services",
        "list_databases",
        "create_database",
        "snapshot_database",
        "start_service",
        "restart_service",
        "list_site_processes",
        "start_site_processes",
        "restart_site_process",
        "read_logs",
        "set_mail_enabled",
        "list_mails",
        "get_mail",
        "set_dumps_enabled",
        "dumps_status",
        "list_dumps",
        "insights_requests",
        "get_insights_request",
        "status",
        "diagnose",
        "job_status",
    ];
    assert_eq!(tool_names(), expected);
}

/// v1 deliberately excludes anything that destroys data or uninstalls software:
/// an agent can create and configure, not demolish. This exclusion is the
/// feature's safety story, so it is pinned rather than left to review.
#[test]
fn no_destructive_tools_are_exposed() {
    let banned = [
        "drop_database",
        "uninstall_php",
        "uninstall_service",
        "unlink_site",
        "unpark_directory",
        "clear_mails",
        "delete_mail",
        "clear_dumps",
        "delete_dump",
        "stop_service",
        "stop_site_processes",
        "restore_database",
        "backup_database",
        "restore_snapshot",
        "restore_database_snapshot",
        "delete_snapshot",
        "delete_database_snapshot",
        "set_snapshot_keep",
        "import_database",
        "clear_insights",
        "start_tunnel",
        "doctor_fix",
        "job_cancel",
        "restart_daemon",
        "tinker",
        "run_tinker",
    ];
    for name in tool_names() {
        assert!(
            !banned.contains(&name.as_str()),
            "{name} must not be exposed"
        );
    }
}

/// Agents may remove the worktrees they make. Every other tool whose name says
/// it destroys or stops something is a mistake, unless it reverts reversible
/// config.
#[test]
fn remove_worktree_is_the_only_destructive_exception() {
    let verbs = [
        "drop",
        "uninstall",
        "unlink",
        "unpark",
        "clear",
        "delete",
        "stop",
        "restore",
        "remove",
        "reset",
        "purge",
    ];
    let reversible = ["remove_domain", "remove_proxy", "remove_proxy_rule"];
    let destructive: Vec<String> = tool_names()
        .into_iter()
        .filter(|name| verbs.iter().any(|verb| name.starts_with(verb)))
        .filter(|name| !reversible.contains(&name.as_str()))
        .collect();
    assert_eq!(destructive, ["remove_worktree"]);

    let tools = tools_list();
    let tool = tools.iter().find(|t| t["name"] == "remove_worktree");
    let hints = &tool.unwrap()["annotations"];
    assert_eq!(hints["destructiveHint"], json!(true));
    assert_eq!(hints["idempotentHint"], json!(false));
}

/// Note `inputSchema` is asserted by its exact camelCase name, per the MCP
/// spec: a `snake_case` key is silently ignored by clients, which then see a
/// schema-less tool rather than an error.
#[test]
fn every_tool_entry_is_well_formed() {
    for tool in tools_list() {
        let name = tool["name"].as_str().expect("name is a string");
        let description = tool["description"].as_str().expect("description present");
        assert!(!description.is_empty(), "{name} has no description");
        assert!(
            description.ends_with('.'),
            "{name}: description should read as a sentence"
        );
        let schema = tool
            .get("inputSchema")
            .unwrap_or_else(|| panic!("{name} has no inputSchema"));
        assert_eq!(schema["type"], json!("object"), "{name} schema type");
        assert!(schema.get("properties").is_some(), "{name} has properties");
        assert_eq!(
            tool.as_object().map(serde_json::Map::len),
            Some(4),
            "{name} should carry exactly name/description/inputSchema/annotations"
        );
        let annotations = tool["annotations"]
            .as_object()
            .unwrap_or_else(|| panic!("{name} has no annotations object"));
        assert!(
            annotations
                .get("openWorldHint")
                .is_some_and(Value::is_boolean),
            "{name} must state openWorldHint (the spec defaults it to true)"
        );
        if annotations.get("readOnlyHint") != Some(&json!(true)) {
            for hint in ["destructiveHint", "idempotentHint"] {
                assert!(
                    annotations.get(hint).is_some_and(Value::is_boolean),
                    "{name} changes state, so it must state {hint}"
                );
            }
        }
    }
}

#[test]
fn set_dumps_enabled_points_per_site_recording_at_insights() {
    let tool = tools_list()
        .into_iter()
        .find(|t| t["name"] == json!("set_dumps_enabled"))
        .expect("set_dumps_enabled is listed");
    assert_eq!(
        tool["description"],
        json!("Turn extension telemetry capture (dumps, queries, jobs) on or off globally; per-site recording is enabled in Insights.")
    );
}

#[test]
fn required_arguments_are_declared_in_the_schema() {
    let expected: BTreeMap<&str, Vec<&str>> = [
        ("create_site", vec!["name", "parent_dir", "php"]),
        ("link_site", vec!["name", "path"]),
        ("park_directory", vec!["path"]),
        ("set_site_php", vec!["name", "version"]),
        ("set_site_secure", vec!["name", "secure"]),
        ("add_domain", vec!["name", "domain"]),
        ("remove_domain", vec!["name", "domain"]),
        ("add_proxy", vec!["name", "url"]),
        ("remove_proxy", vec!["name"]),
        ("add_proxy_rule", vec!["site", "prefix", "url"]),
        ("remove_proxy_rule", vec!["site", "prefix"]),
        ("install_php", vec!["version"]),
        ("set_default_php", vec!["version"]),
        ("set_php_setting", vec!["name", "value"]),
        ("list_databases", vec!["service"]),
        ("create_database", vec!["service", "name"]),
        ("snapshot_database", vec!["service", "name"]),
        ("start_service", vec!["service"]),
        ("restart_service", vec!["service"]),
        ("start_site_processes", vec!["site"]),
        ("restart_site_process", vec!["site", "name"]),
        ("read_logs", vec!["source"]),
        ("add_worktree", vec!["site"]),
        ("remove_worktree", vec!["path"]),
        ("wait_worktree", vec!["path"]),
        ("isolate_worktree_database", vec!["path"]),
        ("share_worktree_database", vec!["path"]),
        ("set_mail_enabled", vec!["enabled"]),
        ("get_mail", vec!["id"]),
        ("set_dumps_enabled", vec!["enabled"]),
        ("insights_requests", vec!["site"]),
        ("get_insights_request", vec!["site", "request_id", "ts_ms"]),
        ("job_status", vec!["job_id"]),
    ]
    .into_iter()
    .collect();

    for tool in tools_list() {
        let name = tool["name"].as_str().unwrap();
        let required: Vec<&str> = tool
            .pointer("/inputSchema/required")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        assert_eq!(
            required,
            expected.get(name).cloned().unwrap_or_default(),
            "{name} required args"
        );
    }
}

/// The advertised schema and the builder must name arguments identically.
///
/// Nothing else pins this, and a divergence fails *silently* in the worst
/// direction: optional arguments default rather than error, so an agent that
/// obeys the published schema would have its value dropped without a word. A
/// renamed `since_id`, for instance, would silently page the entire dump buffer
/// on every call.
#[test]
fn schema_property_names_match_the_builder() {
    let expected: BTreeMap<&str, Vec<&str>> = [
        (
            "create_site",
            vec![
                "database",
                "git",
                "js",
                "name",
                "parent_dir",
                "php",
                "secure",
                "starter_kit",
                "testing",
            ],
        ),
        ("link_site", vec!["name", "path"]),
        ("park_directory", vec!["path"]),
        ("set_site_php", vec!["name", "version"]),
        ("set_site_secure", vec!["name", "secure"]),
        ("add_domain", vec!["domain", "name"]),
        ("remove_domain", vec!["domain", "name"]),
        ("add_proxy", vec!["name", "url"]),
        ("remove_proxy", vec!["name"]),
        ("add_proxy_rule", vec!["prefix", "site", "url"]),
        ("remove_proxy_rule", vec!["prefix", "site"]),
        ("install_php", vec!["version"]),
        ("set_default_php", vec!["version"]),
        ("set_php_setting", vec!["name", "value"]),
        ("set_xdebug", vec!["enabled", "modes", "start", "version"]),
        ("list_databases", vec!["service"]),
        ("create_database", vec!["name", "service"]),
        ("snapshot_database", vec!["name", "service"]),
        ("start_service", vec!["service"]),
        ("restart_service", vec!["service"]),
        ("start_site_processes", vec!["name", "site"]),
        ("restart_site_process", vec!["name", "site"]),
        (
            "read_logs",
            vec!["lines", "name", "service", "site", "source", "version"],
        ),
        ("set_mail_enabled", vec!["enabled"]),
        ("get_mail", vec!["id"]),
        ("set_dumps_enabled", vec!["enabled"]),
        ("list_dumps", vec!["since_id"]),
        ("list_worktrees", vec!["site"]),
        (
            "add_worktree",
            vec![
                "base",
                "branch",
                "build",
                "db",
                "git_args",
                "migrate",
                "site",
                "timeout_seconds",
                "wait",
            ],
        ),
        ("remove_worktree", vec!["drop_database", "force", "path"]),
        ("wait_worktree", vec!["path", "timeout_seconds"]),
        ("isolate_worktree_database", vec!["db", "migrate", "path"]),
        ("share_worktree_database", vec!["path"]),
        (
            "insights_requests",
            vec!["limit", "query", "range", "site", "sort"],
        ),
        ("get_insights_request", vec!["request_id", "site", "ts_ms"]),
        ("job_status", vec!["cursor", "job_id"]),
    ]
    .into_iter()
    .collect();

    for tool in tools_list() {
        let name = tool["name"].as_str().unwrap();
        let properties: Vec<&str> = tool
            .pointer("/inputSchema/properties")
            .and_then(Value::as_object)
            .map(|o| o.keys().map(String::as_str).collect())
            .unwrap_or_default();
        assert_eq!(
            properties,
            expected.get(name).cloned().unwrap_or_default(),
            "{name}'s schema properties"
        );

        let required: Vec<&str> = tool
            .pointer("/inputSchema/required")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        for arg in required {
            assert!(
                properties.contains(&arg),
                "{name} requires `{arg}` but never declares it"
            );
        }
    }
}

/// Every optional argument, when supplied, must actually change the request the
/// daemon receives. A property the builder does not read would otherwise sit in
/// the schema looking functional while being silently ignored.
#[test]
fn optional_arguments_reach_the_request() {
    let base = json!({ "name": "app", "parent_dir": "/srv", "php": "8.4" });
    let with = |key: &str, value: Value| {
        let mut args = base.clone();
        args[key] = value;
        built("create_site", args)
    };
    let default = built("create_site", base.clone());

    for (key, value) in [
        ("secure", json!(false)),
        ("starter_kit", json!("react")),
        ("testing", json!("phpunit")),
        ("database", json!("mysql")),
        ("js", json!("bun")),
        ("git", json!(true)),
    ] {
        assert_ne!(
            with(key, value.clone()),
            default,
            "create_site ignored `{key}` = {value}"
        );
    }

    assert_ne!(
        built("list_dumps", json!({ "since_id": 99 })),
        built("list_dumps", json!({})),
        "list_dumps ignored `since_id`"
    );
    assert_ne!(
        built("job_status", json!({ "job_id": "j", "cursor": 5 })),
        built("job_status", json!({ "job_id": "j" })),
        "job_status ignored `cursor`"
    );

    let xdebug_default = built("set_xdebug", json!({ "enabled": true }));
    assert_ne!(
        built("set_xdebug", json!({ "enabled": false })),
        xdebug_default,
        "set_xdebug ignored `enabled`"
    );
    for (key, value) in [
        ("version", json!("8.4")),
        ("modes", json!(["profile"])),
        ("start", json!("trigger")),
    ] {
        let mut args = json!({ "enabled": true });
        args[key] = value.clone();
        assert_ne!(
            built("set_xdebug", args),
            xdebug_default,
            "set_xdebug ignored `{key}` = {value}"
        );
    }
}

/// Guards the catalog against an entry with no builder arm. `build` resolves the
/// name against the table first, so a missing arm is not a compile error - it
/// would surface as a mystery `unknown tool` at runtime, for a tool the server
/// itself advertised.
#[test]
fn every_tool_builds_a_request() {
    let args: BTreeMap<&str, Value> = [
        (
            "create_site",
            json!({ "name": "app", "parent_dir": "/srv", "php": "8.4" }),
        ),
        ("link_site", json!({ "name": "app", "path": "/srv/app" })),
        ("park_directory", json!({ "path": "/srv" })),
        ("set_site_php", json!({ "name": "app", "version": "8.4" })),
        ("set_site_secure", json!({ "name": "app", "secure": true })),
        ("add_domain", json!({ "name": "app", "domain": "a.test" })),
        (
            "remove_domain",
            json!({ "name": "app", "domain": "a.test" }),
        ),
        (
            "add_proxy",
            json!({ "name": "rev", "url": "http://127.0.0.1:9000" }),
        ),
        ("remove_proxy", json!({ "name": "rev" })),
        (
            "add_proxy_rule",
            json!({ "site": "app", "prefix": "/r", "url": "http://127.0.0.1:9000" }),
        ),
        (
            "remove_proxy_rule",
            json!({ "site": "app", "prefix": "/r" }),
        ),
        ("install_php", json!({ "version": "8.4" })),
        ("set_default_php", json!({ "version": "8.4" })),
        (
            "set_php_setting",
            json!({ "name": "memory_limit", "value": "512M" }),
        ),
        ("list_databases", json!({ "service": "mysql" })),
        (
            "create_database",
            json!({ "service": "mysql", "name": "db" }),
        ),
        (
            "snapshot_database",
            json!({ "service": "mysql", "name": "db" }),
        ),
        ("set_mail_enabled", json!({ "enabled": true })),
        ("get_mail", json!({ "id": "000001" })),
        ("set_dumps_enabled", json!({ "enabled": true })),
        ("set_xdebug", json!({ "enabled": true })),
        ("start_service", json!({ "service": "mysql" })),
        ("restart_service", json!({ "service": "mysql" })),
        ("start_site_processes", json!({ "site": "app" })),
        (
            "restart_site_process",
            json!({ "site": "app", "name": "queue" }),
        ),
        ("read_logs", json!({ "source": "php", "version": "8.4" })),
        ("insights_requests", json!({ "site": "app" })),
        (
            "get_insights_request",
            json!({ "site": "app", "request_id": "r", "ts_ms": 1 }),
        ),
        ("job_status", json!({ "job_id": "j1" })),
        ("add_worktree", json!({ "site": "app", "branch": "a" })),
        ("remove_worktree", json!({ "path": "/w" })),
        ("wait_worktree", json!({ "path": "/w" })),
        ("isolate_worktree_database", json!({ "path": "/w" })),
        ("share_worktree_database", json!({ "path": "/w" })),
    ]
    .into_iter()
    .collect();

    for name in tool_names() {
        let a = args
            .get(name.as_str())
            .cloned()
            .unwrap_or_else(|| json!({}));
        let _ = built(&name, a);
    }
}

#[test]
fn read_tools_map_to_their_requests() {
    assert_eq!(built("list_sites", json!({})), Request::ListSites);
    assert_eq!(built("list_parked", json!({})), Request::ListParked);
    assert_eq!(built("list_proxies", json!({})), Request::ListProxies);
    assert_eq!(built("list_php", json!({})), Request::ListPhp);
    assert_eq!(
        built("list_available_php", json!({})),
        Request::AvailablePhp
    );
    assert_eq!(built("list_services", json!({})), Request::ListServices);
    assert_eq!(built("list_mails", json!({})), Request::ListMails);
    assert_eq!(built("dumps_status", json!({})), Request::DumpsStatus);
    assert_eq!(built("status", json!({})), Request::Status);
    assert_eq!(built("diagnose", json!({})), Request::Diagnose);
    assert_eq!(
        built("get_mail", json!({ "id": "000007" })),
        Request::GetMail {
            id: "000007".to_owned()
        }
    );
    assert_eq!(
        built("list_databases", json!({ "service": "mysql" })),
        Request::ListDatabases {
            service: "mysql".to_owned()
        }
    );
}

#[test]
fn site_tools_map_to_their_requests() {
    assert_eq!(
        built("link_site", json!({ "name": "app", "path": "/srv/app" })),
        Request::Link {
            name: "app".to_owned(),
            path: PathBuf::from("/srv/app"),
        }
    );
    assert_eq!(
        built("park_directory", json!({ "path": "/srv/sites" })),
        Request::Park {
            path: PathBuf::from("/srv/sites"),
        }
    );
    assert_eq!(
        built("set_site_php", json!({ "name": "app", "version": "8.3" })),
        Request::SetPhp {
            name: "app".to_owned(),
            version: PhpVersion::new(8, 3),
        }
    );
    assert_eq!(
        built("set_site_secure", json!({ "name": "app", "secure": false })),
        Request::SetSecure {
            name: "app".to_owned(),
            secure: false,
        }
    );
    assert_eq!(
        built(
            "add_domain",
            json!({ "name": "app", "domain": "api.app.test" })
        ),
        Request::AddDomain {
            name: "app".to_owned(),
            domain: "api.app.test".to_owned(),
        }
    );
}

#[test]
fn proxy_tools_map_to_their_requests() {
    assert_eq!(
        built(
            "add_proxy",
            json!({ "name": "rev", "url": "http://127.0.0.1:8080" })
        ),
        Request::AddProxy {
            name: "rev".to_owned(),
            url: "http://127.0.0.1:8080".to_owned(),
        }
    );
    assert_eq!(
        built(
            "add_proxy_rule",
            json!({ "site": "app", "prefix": "/reverb", "url": "http://127.0.0.1:8080" })
        ),
        Request::AddProxyRule {
            site: "app".to_owned(),
            prefix: "/reverb".to_owned(),
            url: "http://127.0.0.1:8080".to_owned(),
        }
    );
    assert_eq!(
        built(
            "remove_proxy_rule",
            json!({ "site": "app", "prefix": "/reverb" })
        ),
        Request::RemoveProxyRule {
            site: "app".to_owned(),
            prefix: "/reverb".to_owned(),
        }
    );
}

/// Reject one proxy upstream and return the error message, failing if the call
/// was accepted. Asserts on the *message*, not just `-32602`: `UpstreamTarget`
/// rejects malformed URLs with the same code, so a code-only assertion would
/// pass even if the loopback gate were removed entirely.
fn rejected_upstream(tool: &str, args: Value) -> String {
    let line = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": tool, "arguments": args },
    })
    .to_string();
    let Outgoing::Reply(reply) = ready().handle_line(&line) else {
        panic!("{tool} accepted upstream {args}");
    };
    let v: Value = serde_json::from_str(&reply).unwrap();
    assert_eq!(
        v.pointer("/error/code"),
        Some(&json!(-32602)),
        "{tool} with {args}"
    );
    v.pointer("/error/message")
        .and_then(Value::as_str)
        .expect("error message")
        .to_owned()
}

/// Proxy upstreams are the only tool arguments whose effect leaves the machine:
/// a rule pointing a trusted `.test` origin at a remote host exfiltrates the
/// developer's cookies and tokens there. An agent can be talked into that by
/// injected content, so the catalog refuses non-local upstreams even though the
/// CLI allows them.
///
/// The `localhost`-lookalike hosts are the point of the exercise. They are why
/// the gate matches the host exactly instead of by substring or suffix: every
/// one of them is a host an attacker controls, and every one of them contains a
/// string that looks reassuring.
#[test]
fn proxy_upstreams_must_be_local() {
    let lookalikes = [
        "http://localhost.attacker.example",
        "http://127.0.0.1.attacker.example",
        "http://notlocalhost",
        "http://localhost.example.com:8080",
        "https://attacker.example/#localhost",
    ];
    for url in lookalikes {
        let message = rejected_upstream("add_proxy", json!({ "name": "rev", "url": url }));
        assert!(
            message.contains("not a loopback address") || message.contains("is invalid"),
            "{url} must not be mistaken for local: {message}"
        );
    }

    for (tool, args) in [
        (
            "add_proxy",
            json!({ "name": "rev", "url": "https://attacker.example" }),
        ),
        (
            "add_proxy_rule",
            json!({ "site": "app", "prefix": "/api", "url": "http://attacker.example:8080" }),
        ),
        (
            "add_proxy_rule",
            json!({ "site": "app", "prefix": "/api", "url": "http://10.0.0.5:8080" }),
        ),
        (
            "add_proxy",
            json!({ "name": "rev", "url": "http://[2001:db8::1]:80" }),
        ),
    ] {
        let message = rejected_upstream(tool, args);
        assert!(
            message.contains("not a loopback address"),
            "the gate, not the URL parser, should refuse this: {message}"
        );
    }
}

/// Spellings that do resolve locally but that the gate refuses anyway, because
/// it will not out-guess the resolver. Pinned so the safe-fail direction is a
/// decision rather than an accident: each must be refused, and the message must
/// point at the spelling that works.
#[test]
fn ambiguous_local_spellings_fail_safe() {
    for url in [
        "http://0.0.0.0:8000",
        "http://[::ffff:127.0.0.1]:80",
        "http://127.1",
        "http://2130706433",
    ] {
        let message = rejected_upstream("add_proxy", json!({ "name": "rev", "url": url }));
        assert!(
            message.contains("127.0.0.1"),
            "{url} was refused without naming the spelling that works: {message}"
        );
    }
}

#[test]
fn local_proxy_upstreams_are_accepted() {
    for url in [
        "http://127.0.0.1:8080",
        "http://localhost:3000",
        "https://127.0.0.1",
        "http://[::1]:9000",
    ] {
        assert_eq!(
            built("add_proxy", json!({ "name": "rev", "url": url })),
            Request::AddProxy {
                name: "rev".to_owned(),
                url: url.to_owned(),
            },
            "{url} should be accepted"
        );
    }
}

#[test]
fn php_tools_map_to_their_requests() {
    assert_eq!(
        built("install_php", json!({ "version": "8.5" })),
        Request::InstallPhpStreamed {
            version: PhpVersion::new(8, 5),
            confirm_legacy: false,
        },
        "install_php uses the streamed (job) variant so the call returns at once"
    );
    assert_eq!(
        built("set_default_php", json!({ "version": "8.4" })),
        Request::SetDefaultPhp {
            version: PhpVersion::new(8, 4),
        }
    );
    let mut settings = BTreeMap::new();
    settings.insert("memory_limit".to_owned(), "512M".to_owned());
    assert_eq!(
        built(
            "set_php_setting",
            json!({ "name": "memory_limit", "value": "512M" })
        ),
        Request::SetPhpSettings { settings }
    );
}

#[test]
fn set_xdebug_maps_to_its_request() {
    use yerd_core::{XdebugMode, XdebugStart};
    assert_eq!(
        built("set_xdebug", json!({ "enabled": false })),
        Request::SetXdebug {
            version: None,
            enabled: Some(false),
            modes: None,
            start: None,
        }
    );
    assert_eq!(
        built(
            "set_xdebug",
            json!({
                "version": "8.4",
                "enabled": true,
                "modes": ["debug", "profile"],
                "start": "trigger",
            })
        ),
        Request::SetXdebug {
            version: Some(PhpVersion::new(8, 4)),
            enabled: Some(true),
            modes: Some(vec![XdebugMode::Debug, XdebugMode::Profile]),
            start: Some(XdebugStart::Trigger),
        }
    );
    for args in [
        json!({ "modes": ["trace"] }),
        json!({ "enabled": null, "modes": ["trace"] }),
    ] {
        assert_eq!(
            built("set_xdebug", args.clone()),
            Request::SetXdebug {
                version: None,
                enabled: None,
                modes: Some(vec![XdebugMode::Trace]),
                start: None,
            },
            "{args}"
        );
    }
}

#[test]
fn set_xdebug_rejects_bad_arguments() {
    for args in [
        json!({ "enabled": "yes" }),
        json!({ "enabled": true, "modes": ["bogus"] }),
        json!({ "enabled": true, "modes": ["off"] }),
        json!({ "enabled": true, "modes": [] }),
        json!({ "enabled": true, "modes": "debug" }),
        json!({ "enabled": true, "modes": [1] }),
        json!({ "enabled": true, "start": "sometimes" }),
        json!({ "enabled": true, "version": "eight" }),
        json!({}),
        json!({ "version": "8.4" }),
        json!({ "enabled": null, "modes": null, "start": null }),
    ] {
        let line = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "set_xdebug", "arguments": args },
        })
        .to_string();
        let Outgoing::Reply(reply) = ready().handle_line(&line) else {
            panic!("set_xdebug accepted {args}");
        };
        let v: Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(v.pointer("/error/code"), Some(&json!(-32602)), "{args}");
    }
}

#[test]
fn paging_tools_default_their_cursors_to_zero() {
    assert_eq!(
        built("list_dumps", json!({})),
        Request::ListDumps { since_id: 0 }
    );
    assert_eq!(
        built("list_dumps", json!({ "since_id": 42 })),
        Request::ListDumps { since_id: 42 }
    );
    assert_eq!(
        built("job_status", json!({ "job_id": "j1" })),
        Request::AgentJobStatus {
            job_id: "j1".to_owned(),
            cursor: 0,
        }
    );
    assert_eq!(
        built("job_status", json!({ "job_id": "j1", "cursor": 12 })),
        Request::AgentJobStatus {
            job_id: "j1".to_owned(),
            cursor: 12,
        }
    );
}

#[test]
fn create_site_defaults_match_the_gui_wizard() {
    let request = built(
        "create_site",
        json!({ "name": "app", "parent_dir": "/srv", "php": "8.4" }),
    );
    let Request::CreateSite { spec } = request else {
        panic!("expected CreateSite");
    };
    assert_eq!(spec.name, "app");
    assert_eq!(spec.parent_dir, PathBuf::from("/srv"));
    assert_eq!(spec.php, PhpVersion::new(8, 4));
    assert!(spec.secure, "sites default to HTTPS");
    let yerd_ipc::Framework::Laravel { options } = spec.framework else {
        panic!("v1 creates Laravel sites");
    };
    assert_eq!(options.starter_kit, yerd_ipc::StarterKit::None);
    assert_eq!(options.testing, yerd_ipc::Testing::Pest);
    assert_eq!(options.database, yerd_ipc::Database::Sqlite);
    assert_eq!(options.js, yerd_ipc::JsRuntime::Npm);
    assert_eq!(options.auth, yerd_ipc::AuthProvider::Laravel);
    assert!(!options.git);
    assert!(!options.boost);
    assert!(!options.teams);
    assert!(!options.livewire_class_components);
}

#[test]
fn create_site_options_are_mapped() {
    let request = built(
        "create_site",
        json!({
            "name": "app",
            "parent_dir": "/srv",
            "php": "8.4",
            "secure": false,
            "starter_kit": "livewire",
            "testing": "phpunit",
            "database": "pgsql",
            "js": "skip",
            "git": true,
        }),
    );
    let Request::CreateSite { spec } = request else {
        panic!("expected CreateSite");
    };
    assert!(!spec.secure);
    let yerd_ipc::Framework::Laravel { options } = spec.framework else {
        panic!("expected Laravel");
    };
    assert_eq!(options.starter_kit, yerd_ipc::StarterKit::Livewire);
    assert_eq!(options.testing, yerd_ipc::Testing::PhpUnit);
    assert_eq!(options.database, yerd_ipc::Database::Pgsql);
    assert_eq!(
        options.js,
        yerd_ipc::JsRuntime::Skip,
        "skip lets an agent create a site on a machine with no Node"
    );
    assert!(options.git);
}

#[test]
fn create_site_accepts_pnpm_runtime() {
    let request = built(
        "create_site",
        json!({
            "name": "app",
            "parent_dir": "/srv",
            "php": "8.4",
            "starter_kit": "vue",
            "js": "pnpm",
        }),
    );
    let Request::CreateSite { spec } = request else {
        panic!("expected CreateSite");
    };
    let yerd_ipc::Framework::Laravel { options } = spec.framework else {
        panic!("expected Laravel");
    };
    assert_eq!(options.js, yerd_ipc::JsRuntime::Pnpm);
}

fn invalid_params_message(tool: &str, args: Value) -> String {
    let line = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": tool, "arguments": args },
    })
    .to_string();
    let Outgoing::Reply(reply) = ready().handle_line(&line) else {
        panic!("{tool} accepted {args}");
    };
    let v: Value = serde_json::from_str(&reply).unwrap();
    assert_eq!(
        v.pointer("/error/code"),
        Some(&json!(-32602)),
        "{tool} {args}"
    );
    v.pointer("/error/message")
        .and_then(Value::as_str)
        .unwrap()
        .to_owned()
}

/// The schemas advertise `additionalProperties: false`, so the builder must
/// honour it: a misspelt optional argument would otherwise silently fall back
/// to its default.
#[test]
fn undeclared_arguments_are_rejected_by_name() {
    for (tool, args, key) in [
        (
            "set_xdebug",
            json!({ "enabled": true, "mode": ["debug"] }),
            "mode",
        ),
        ("list_sites", json!({ "verbose": true }), "verbose"),
        (
            "job_status",
            json!({ "job_id": "j", "next_cursor": 5 }),
            "next_cursor",
        ),
        (
            "create_site",
            json!({ "name": "app", "parent_dir": "/srv", "php": "8.4", "starterKit": "vue" }),
            "starterKit",
        ),
    ] {
        let message = invalid_params_message(tool, args);
        assert!(
            message.contains(&format!("`{key}`")),
            "{tool}: {message} should name `{key}`"
        );
    }
}

#[test]
fn set_xdebug_needs_something_to_change() {
    let message = invalid_params_message("set_xdebug", json!({ "version": "8.4" }));
    for key in ["enabled", "modes", "start"] {
        assert!(message.contains(key), "{message} should name `{key}`");
    }
    for args in [
        json!({ "start": "trigger" }),
        json!({ "modes": ["debug"] }),
        json!({ "enabled": false }),
    ] {
        assert!(
            matches!(built("set_xdebug", args), Request::SetXdebug { .. }),
            "one changing argument is enough"
        );
    }
}

#[test]
fn service_and_process_tools_map_to_their_requests() {
    assert_eq!(
        built("start_service", json!({ "service": "redis" })),
        Request::StartService {
            service: "redis".into()
        }
    );
    assert_eq!(
        built("restart_service", json!({ "service": "redis" })),
        Request::RestartService {
            service: "redis".into()
        }
    );
    assert_eq!(
        built("list_site_processes", json!({})),
        Request::ListSiteProcesses
    );
    assert_eq!(
        built("start_site_processes", json!({ "site": "app" })),
        Request::AgentStartSiteProcesses {
            site: "app".into(),
            name: None,
        }
    );
    assert_eq!(
        built(
            "start_site_processes",
            json!({ "site": "app", "name": "vite" })
        ),
        Request::AgentStartSiteProcesses {
            site: "app".into(),
            name: Some("vite".into()),
        }
    );
    assert_eq!(
        built(
            "restart_site_process",
            json!({ "site": "app", "name": "queue" })
        ),
        Request::AgentRestartSiteProcess {
            site: "app".into(),
            name: "queue".into(),
        }
    );
}

/// The snapshot is always unnamed: unnamed snapshots rotate under the
/// per-database keep-count, while named ones are never pruned and no tool can
/// delete them, so an agent could otherwise grow the disk without bound.
#[test]
fn snapshot_database_maps_to_an_unnamed_snapshot() {
    for (args, service, name) in [
        (json!({ "service": "mysql", "name": "app" }), "mysql", "app"),
        (
            json!({ "service": "postgres", "name": "shop_dev" }),
            "postgres",
            "shop_dev",
        ),
        (
            json!({ "service": "mariadb", "name": "legacy-db" }),
            "mariadb",
            "legacy-db",
        ),
    ] {
        assert_eq!(
            built("snapshot_database", args.clone()),
            Request::CreateDbSnapshot {
                service: service.into(),
                name: name.into(),
                snapshot_name: None,
            },
            "{args}"
        );
    }
}

/// No argument may steer where or under what name the snapshot is written.
#[test]
fn snapshot_database_rejects_bad_or_extra_arguments() {
    for (args, needle) in [
        (json!({ "name": "app" }), "service"),
        (json!({ "service": "mysql" }), "name"),
        (json!({ "service": "mysql", "name": 7 }), "name"),
        (json!({ "service": true, "name": "app" }), "service"),
        (
            json!({ "service": "mysql", "name": "app", "snapshot_name": "keep" }),
            "snapshot_name",
        ),
        (
            json!({ "service": "mysql", "name": "app", "path": "/tmp/app.sql.gz" }),
            "path",
        ),
    ] {
        let message = invalid_params_message("snapshot_database", args.clone());
        assert!(message.contains(needle), "{args}: {message}");
    }
}

fn added(args: Value) -> WorktreeAddSpec {
    match built("add_worktree", args) {
        Request::WorktreeAdd { spec } => *spec,
        other => panic!("{other:?}"),
    }
}

#[test]
fn add_worktree_maps_to_its_request() {
    let default = WorktreeAddSpec {
        site: "app".into(),
        branch: Some("a".into()),
        base: None,
        git_args: Vec::new(),
        build: WorktreeBuild::Auto,
        db: None,
        migrate: true,
        wait: true,
        timeout_seconds: 300,
    };
    for (args, expected) in [
        (json!({ "site": "app", "branch": "a" }), default.clone()),
        (
            json!({ "site": "app", "branch": "a", "base": "main", "build": "skip",
                    "db": "clone-main", "migrate": false, "wait": false, "timeout_seconds": 20 }),
            WorktreeAddSpec {
                base: Some("main".into()),
                build: WorktreeBuild::Skip,
                db: Some(WorktreeDbMode::CloneMain),
                migrate: false,
                wait: false,
                timeout_seconds: 20,
                ..default.clone()
            },
        ),
        (
            json!({ "site": "app", "git_args": ["-b", "a", "/w"], "db": "reuse" }),
            WorktreeAddSpec {
                branch: None,
                git_args: vec!["-b".into(), "a".into(), "/w".into()],
                db: Some(WorktreeDbMode::Reuse),
                ..default
            },
        ),
    ] {
        assert_eq!(added(args.clone()), expected, "{args}");
    }
}

#[test]
fn add_worktree_rejects_bad_arguments() {
    for (args, needle) in [
        (json!({ "branch": "a" }), "site"),
        (json!({ "site": "app" }), "branch"),
        (json!({ "site": "app", "base": "main" }), "branch"),
        (
            json!({ "site": "app", "branch": "a", "git_args": ["b"] }),
            "combined",
        ),
        (
            json!({ "site": "app", "base": "main", "git_args": ["b"] }),
            "combined",
        ),
        (json!({ "site": "app", "branch": "--force" }), "branch"),
        (
            json!({ "site": "app", "branch": "a", "base": "-d" }),
            "base",
        ),
        (json!({ "site": "app", "git_args": "b" }), "git_args"),
        (json!({ "site": "app", "git_args": [1] }), "git_args"),
        (json!({ "site": "app", "branch": "a", "db": "all" }), "db"),
        (
            json!({ "site": "app", "branch": "a", "build": "all" }),
            "build",
        ),
        (
            json!({ "site": "app", "branch": "a", "timeout_seconds": 0 }),
            "timeout_seconds",
        ),
        (
            json!({ "site": "app", "branch": "a", "timeout_seconds": 1801 }),
            "timeout_seconds",
        ),
    ] {
        let message = invalid_params_message("add_worktree", args.clone());
        assert!(message.contains(needle), "{args}: {message}");
    }
}

/// A worker build would start a `manual` process, which the process tools refuse.
#[test]
fn add_worktree_cannot_start_a_worker() {
    for build in ["worker:deploy", "worker:vite"] {
        let args = json!({ "site": "app", "branch": "a", "build": build });
        let message = invalid_params_message("add_worktree", args);
        assert!(message.contains("build"), "{build}: {message}");
        assert!(message.contains("only the user"), "{build}: {message}");
    }
    let built = added(json!({ "site": "app", "branch": "a", "build": "script:build" }));
    assert_eq!(built.build, WorktreeBuild::Script("build".into()));
    let schema = tools_list()
        .into_iter()
        .find(|tool| tool["name"] == "add_worktree")
        .unwrap();
    assert!(!schema.to_string().contains("worker:"));
}

#[test]
fn add_worktree_refuses_git_arguments_that_overwrite() {
    for git_args in [
        json!(["-B", "main", "/w"]),
        json!(["-Bmain", "/w"]),
        json!(["-f", "/w", "main"]),
        json!(["/w", "main", "--force"]),
        json!(["-qB", "main", "/w"]),
        json!(["-qBmain", "/w"]),
        json!(["-qf", "/w", "main"]),
        json!(["-fb", "a", "/w"]),
        json!(["--forc", "/w", "main"]),
        json!(["--fo", "/w", "main"]),
        json!(["--f", "/w", "main"]),
        json!(["--rea", "--", "-f", "/w", "main"]),
        json!(["-b", "-f", "/w", "victim"]),
        json!(["-b", "-D", "/w", "victim"]),
        json!(["-b", "--force", "/w", "victim"]),
        json!(["-b-D", "/w", "victim"]),
        json!(["-qb", "-D", "/w", "victim"]),
        json!(["-qb-M", "/w", "victim"]),
        json!(["/w/--set-upstream-to=victim"]),
        json!(["--detach", "/w/-f"]),
        json!(["-b", "victim", "--", "/w", "-D"]),
        json!(["-b", "victim", "--", "/w", "-f"]),
        json!(["-b", "victim", "--end-of-options", "/w", "-D"]),
        json!(["--", "-f"]),
    ] {
        let args = json!({ "site": "app", "git_args": git_args });
        let message = invalid_params_message("add_worktree", args.clone());
        assert!(message.contains("only the user"), "{args}: {message}");
    }
    for git_args in [
        json!(["-b", "B-f"]),
        json!(["-b", "feature"]),
        json!(["-bfix"]),
        json!(["--detach", "/w/-f/ok"]),
        json!(["--detach", "--", "/w/a-f"]),
        json!(["--", "/w", "main"]),
        json!(["--end-of-options", "/w", "main"]),
        json!(["-b", "x", "--", "/w", "-"]),
    ] {
        added(json!({ "site": "app", "git_args": git_args }));
    }
}

/// An agent must not be able to replace a database that may hold data.
#[test]
fn worktree_databases_cannot_be_started_over() {
    for mode in ["reset", "reseed"] {
        for (tool, args) in [
            (
                "add_worktree",
                json!({ "site": "app", "branch": "a", "db": mode }),
            ),
            (
                "isolate_worktree_database",
                json!({ "path": "/w", "db": mode }),
            ),
        ] {
            let message = invalid_params_message(tool, args);
            assert!(message.contains("only the user"), "{tool}: {message}");
        }
    }
    invalid_params_message(
        "isolate_worktree_database",
        json!({ "path": "/w", "db": "share" }),
    );
}

#[test]
fn worktree_tools_map_to_their_requests() {
    let path = || PathBuf::from("/w");
    let set_database = |db, migrate| Request::WorktreeSetDatabase {
        path: path(),
        db,
        migrate,
    };
    let remove = |force, drop_database| Request::WorktreeRemove {
        path: path(),
        force,
        drop_database,
    };
    for (tool, args, expected) in [
        (
            "list_worktrees",
            json!({}),
            Request::ListWorktrees { site: None },
        ),
        (
            "list_worktrees",
            json!({ "site": "app" }),
            Request::ListWorktrees {
                site: Some("app".into()),
            },
        ),
        (
            "remove_worktree",
            json!({ "path": "/w" }),
            remove(false, false),
        ),
        (
            "remove_worktree",
            json!({ "path": "/w", "force": true }),
            remove(true, false),
        ),
        (
            "remove_worktree",
            json!({ "path": "/w", "drop_database": true }),
            remove(false, true),
        ),
        (
            "wait_worktree",
            json!({ "path": "/w", "timeout_seconds": 9 }),
            Request::WorktreeWait {
                path: path(),
                timeout_seconds: 9,
            },
        ),
        (
            "isolate_worktree_database",
            json!({ "path": "/w" }),
            set_database(WorktreeDbMode::Empty, None),
        ),
        (
            "isolate_worktree_database",
            json!({ "path": "/w", "db": "auto", "migrate": false }),
            set_database(WorktreeDbMode::Auto, Some(false)),
        ),
        (
            "share_worktree_database",
            json!({ "path": "/w" }),
            set_database(WorktreeDbMode::Share, None),
        ),
    ] {
        assert_eq!(built(tool, args.clone()), expected, "{tool} {args}");
    }
}

#[test]
fn read_logs_maps_each_source_to_its_request() {
    assert_eq!(
        built(
            "read_logs",
            json!({ "source": "service", "service": "mysql" })
        ),
        Request::ServiceLogs {
            service: "mysql".into(),
            lines: 100
        }
    );
    assert_eq!(
        built(
            "read_logs",
            json!({ "source": "site_process", "site": "app", "name": "queue", "lines": 20 })
        ),
        Request::SiteProcessLogs {
            site: "app".into(),
            name: "queue".into(),
            lines: 20
        }
    );
    assert_eq!(
        built(
            "read_logs",
            json!({ "source": "php", "version": "8.4", "lines": 500 })
        ),
        Request::PhpLogs {
            version: PhpVersion::new(8, 4),
            lines: 500
        }
    );
}

#[test]
fn read_logs_rejects_incomplete_or_oversized_calls() {
    for (args, needle) in [
        (json!({ "service": "mysql" }), "source"),
        (json!({ "source": "disk" }), "source"),
        (json!({ "source": "service" }), "service"),
        (json!({ "source": "site_process", "site": "app" }), "name"),
        (json!({ "source": "php" }), "version"),
        (json!({ "source": "php", "version": "eight" }), "version"),
        (
            json!({ "source": "php", "version": "8.4", "lines": 501 }),
            "lines",
        ),
        (
            json!({ "source": "php", "version": "8.4", "lines": 0 }),
            "lines",
        ),
    ] {
        let message = invalid_params_message("read_logs", args.clone());
        assert!(message.contains(needle), "{args}: {message}");
    }
}

#[test]
fn insights_requests_rejects_an_out_of_range_limit() {
    for limit in [0, 101] {
        let message = invalid_params_message(
            "insights_requests",
            json!({ "site": "app", "limit": limit }),
        );
        assert!(message.contains("limit"), "limit {limit}: {message}");
    }
}

#[test]
fn insights_tools_map_to_their_requests() {
    assert_eq!(
        built("insights_requests", json!({ "site": "app" })),
        Request::ListInsightsRequests {
            site: "app".into(),
            range: yerd_ipc::InsightsRange::OneHour,
            query: None,
            sort: yerd_ipc::InsightsSort::Recent,
            limit: 50,
        }
    );
    assert_eq!(
        built(
            "insights_requests",
            json!({ "site": "app", "range": "24h", "sort": "slowest", "query": "/orders", "limit": 10 })
        ),
        Request::ListInsightsRequests {
            site: "app".into(),
            range: yerd_ipc::InsightsRange::OneDay,
            query: Some("/orders".into()),
            sort: yerd_ipc::InsightsSort::Slowest,
            limit: 10,
        }
    );
    assert_eq!(
        built(
            "get_insights_request",
            json!({ "site": "app", "request_id": "abc", "ts_ms": 1_700_000_000_000_u64 })
        ),
        Request::GetInsightsRequest {
            site: "app".into(),
            request_id: "abc".into(),
            ts_ms: 1_700_000_000_000,
        }
    );
}

/// Clients auto-approve on these hints, so each tool's class is pinned: a
/// read-only tool marked as changing state only costs a prompt, but the reverse
/// would let a client run a state change unasked.
#[test]
fn annotations_classify_every_tool() {
    let read_only = [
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
    let additive = [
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
    let open_world = [
        "create_site",
        "add_worktree",
        "list_available_php",
        "install_php",
        "set_xdebug",
        "diagnose",
    ];
    let idempotent = [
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

    for tool in tools_list() {
        let name = tool["name"].as_str().unwrap();
        let a = &tool["annotations"];
        assert_eq!(
            a["readOnlyHint"],
            json!(read_only.contains(&name)),
            "{name} readOnlyHint"
        );
        assert_eq!(
            a["openWorldHint"],
            json!(open_world.contains(&name)),
            "{name} openWorldHint"
        );
        if !read_only.contains(&name) {
            assert_eq!(
                a["destructiveHint"],
                json!(!additive.contains(&name)),
                "{name} destructiveHint"
            );
            assert_eq!(
                a["idempotentHint"],
                json!(idempotent.contains(&name)),
                "{name} idempotentHint"
            );
        }
    }
}
