//! `EnvKit`: the committed `envkit.json` with its `envkit.local.json` overlay.
//!
//! `EnvKit`'s machine registry is out of scope, so its hostnames are read
//! under `EnvKit`'s default TLD, `test`.
//!
//! `EnvKit`'s `node` only checks the running Node version; the project's
//! `.nvmrc` is what selects one. It is never written as `node`: `.yerd.toml`
//! has no version check, so it is reported `NotInProjectFile`, or
//! `PinFileWins` when it disagrees with the pin.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::Deserialize;
use serde_json::{Map, Value};

use super::{
    add_domain, finish, host_to_subpart, imported_process, normalise_php, parse_json, pin_differs,
    process_slug, report_keys, Ctx, FolderInputs, Translation, Unmapped, UnmappedReason,
    COMMITTED_MAX_BYTES, ENVKIT_JSON, ENVKIT_LOCAL_JSON,
};
use crate::ProjectFile;

const TLD: &str = "test";
const SCHEDULER: &str = "php artisan schedule:work";

#[derive(Debug, Default, Deserialize)]
struct EnvkitWire {
    #[serde(default, rename = "schema")]
    _schema: Option<Value>,
    #[serde(default, rename = "name")]
    _name: Option<Value>,
    php: Option<Value>,
    node: Option<Value>,
    web_server: Option<Value>,
    domain: Option<String>,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    databases: Vec<DatabaseWire>,
    scheduler: Option<bool>,
    #[serde(default)]
    queue_workers: Vec<Map<String, Value>>,
    #[serde(default)]
    processes: Vec<Map<String, Value>>,
    tasks: Option<Value>,
    hooks: Option<Value>,
    #[serde(flatten)]
    rest: BTreeMap<String, Value>,
}

#[derive(Debug, Default, Deserialize)]
struct DatabaseWire {
    #[serde(default)]
    engine: String,
    #[serde(default)]
    name: String,
}

fn merge_by_label(base: &mut Vec<Value>, local: Vec<Value>) {
    for item in local {
        let label = item.get("label").cloned();
        let existing = label
            .as_ref()
            .and_then(|l| base.iter_mut().find(|b| b.get("label") == Some(l)));
        match (existing, item) {
            (Some(Value::Object(b)), Value::Object(l)) => b.extend(l),
            (_, item) => base.push(item),
        }
    }
}

fn php_object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        other => {
            let mut map = Map::new();
            map.insert("version".to_owned(), other);
            map
        }
    }
}

fn merge_php(base: Value, local: Value) -> Value {
    let mut base = php_object(base);
    for (key, value) in php_object(local) {
        let merged = match (key.as_str(), base.remove(&key), value) {
            ("extensions", Some(Value::Array(mut b)), Value::Array(l)) => {
                b.extend(l);
                Value::Array(b)
            }
            ("ini", Some(Value::Object(mut b)), Value::Object(l)) => {
                b.extend(l);
                Value::Object(b)
            }
            (_, _, v) => v,
        };
        base.insert(key, merged);
    }
    Value::Object(base)
}

/// Applies the overlay: scalars replace; `aliases`, `extensions` and
/// `databases` append; workers and processes merge by `label`; `php.ini`
/// merges key by key.
fn overlay(base: Value, local: Value) -> Value {
    let (mut base, local) = match (base, local) {
        (Value::Object(b), Value::Object(l)) => (b, l),
        (base, _) => return base,
    };
    for (key, value) in local {
        let merged = match (key.as_str(), base.remove(&key), value) {
            ("aliases" | "databases", Some(Value::Array(mut b)), Value::Array(l)) => {
                b.extend(l);
                Value::Array(b)
            }
            ("processes" | "queue_workers", Some(Value::Array(mut b)), Value::Array(l)) => {
                merge_by_label(&mut b, l);
                Value::Array(b)
            }
            ("php", Some(b), l) => merge_php(b, l),
            (_, _, v) => v,
        };
        base.insert(key, merged);
    }
    Value::Object(base)
}

fn read(inputs: &FolderInputs, name: &str, unmapped: &mut Vec<Unmapped>) -> Option<Value> {
    match inputs.files.get(name)? {
        Ok(bytes) => match parse_json::<Value>(name, bytes, COMMITTED_MAX_BYTES) {
            Ok(v) => Some(v),
            Err(e) => {
                unmapped.push(Unmapped::unreadable(name, &e));
                None
            }
        },
        Err(message) => {
            unmapped.push(Unmapped::unreadable(name, message));
            None
        }
    }
}

/// Reads a JSON value as text. A float prints as `serde_json` formats it, with
/// its written digits lost, so no version is taken from one.
fn text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn is_token(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b':' | b',' | b'-'))
}

fn queue_command(worker: &Map<String, Value>) -> Result<String, (String, String)> {
    let mut command = String::from("php artisan queue:work");
    for key in ["connection", "queue"] {
        if let Some(value) = worker.get(key) {
            let raw = text(value);
            if !is_token(&raw) {
                return Err((key.to_owned(), raw));
            }
            if key == "connection" {
                command.push(' ');
                command.push_str(&raw);
            } else {
                let _ = write!(command, " --queue={raw}");
            }
        }
    }
    for (key, flag) in [
        ("tries", "tries"),
        ("timeout", "timeout"),
        ("sleep", "sleep"),
        ("memory", "memory"),
        ("maxJobs", "max-jobs"),
    ] {
        if let Some(value) = worker.get(key) {
            match value.as_u64() {
                Some(n) => {
                    let _ = write!(command, " --{flag}={n}");
                }
                None => return Err((key.to_owned(), text(value))),
            }
        }
    }
    Ok(command)
}

fn add_queue_workers(
    file: &mut ProjectFile,
    unmapped: &mut Vec<Unmapped>,
    workers: &[Map<String, Value>],
) {
    for worker in workers {
        let label = worker.get("label").map_or_else(|| "queue".to_owned(), text);
        let setting = format!("queue_workers.{label}");
        if let Some(args) = worker.get("extraArgs") {
            unmapped.push(Unmapped::new(
                format!("{setting}.extraArgs"),
                text(args),
                UnmappedReason::UnsafeValue,
            ));
        }
        if let Some(count) = worker
            .get("processes")
            .filter(|c| c.as_u64().map_or(true, |n| n > 1))
        {
            unmapped.push(Unmapped::new(
                format!("{setting}.processes"),
                text(count),
                UnmappedReason::ProcessFieldIgnored,
            ));
        }
        match queue_command(worker) {
            Ok(command) => match imported_process(&process_slug(&label), &command, None) {
                Ok(p) => file.processes.push(p),
                Err(_) => {
                    unmapped.push(Unmapped::new(setting, command, UnmappedReason::UnsafeValue));
                }
            },
            Err((key, value)) => {
                unmapped.push(Unmapped::new(
                    format!("{setting}.{key}"),
                    value,
                    UnmappedReason::UnsafeValue,
                ));
            }
        }
    }
}

fn add_processes(
    file: &mut ProjectFile,
    unmapped: &mut Vec<Unmapped>,
    processes: &[Map<String, Value>],
) {
    for process in processes {
        let label = process
            .get("label")
            .map_or_else(|| "process".to_owned(), text);
        let setting = format!("processes.{label}");
        let command = process.get("command").map(text).unwrap_or_default();
        let cwd = process
            .get("cwd")
            .map(text)
            .filter(|c| !c.is_empty() && c != ".");
        match imported_process(&process_slug(&label), &command, cwd.as_deref()) {
            Ok(p) => file.processes.push(p),
            Err(_) => unmapped.push(Unmapped::new(
                setting.clone(),
                command,
                UnmappedReason::UnsafeValue,
            )),
        }
        for (field, value) in process
            .iter()
            .filter(|(k, _)| !matches!(k.as_str(), "label" | "command" | "cwd"))
        {
            unmapped.push(Unmapped::new(
                format!("{setting}.{field}"),
                text(value),
                UnmappedReason::ProcessFieldIgnored,
            ));
        }
    }
}

fn add_php(file: &mut ProjectFile, unmapped: &mut Vec<Unmapped>, php: &Value) {
    let (version, extensions, ini) = match php {
        Value::Object(map) => (map.get("version"), map.get("extensions"), map.get("ini")),
        other => (Some(other), None, None),
    };
    if let Some(version) = version {
        let raw = text(version);
        match normalise_php(&raw).filter(|_| !version.is_f64()) {
            Some(v) => file.php = Some(v),
            None => unmapped.push(Unmapped::new("php", raw, UnmappedReason::InvalidValue)),
        }
    }
    for ext in extensions.and_then(Value::as_array).into_iter().flatten() {
        let name = text(ext).trim().to_ascii_lowercase();
        let ok = !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        if ok {
            if !file.extensions.contains(&name) {
                file.extensions.push(name);
            }
        } else {
            unmapped.push(Unmapped::new(
                "php.extensions",
                text(ext),
                UnmappedReason::InvalidValue,
            ));
        }
    }
    for (key, value) in ini.and_then(Value::as_object).into_iter().flatten() {
        unmapped.push(Unmapped::new(
            format!("php.ini.{key}"),
            text(value),
            UnmappedReason::NotInProjectFile,
        ));
    }
}

fn add_hosts_and_databases(
    wire: &EnvkitWire,
    file: &mut ProjectFile,
    unmapped: &mut Vec<Unmapped>,
) {
    if let Some(domain) = wire.domain.as_deref().filter(|d| !d.is_empty()) {
        match host_to_subpart(domain, TLD) {
            Ok(d) if !d.as_str().contains('.') && !d.is_wildcard() => {
                file.name = Some(d.as_str().to_owned());
            }
            Ok(_) => {
                unmapped.push(Unmapped::new(
                    "domain",
                    domain,
                    UnmappedReason::NotInProjectFile,
                ));
                add_domain(file, unmapped, "domain", domain, TLD);
            }
            Err(reason) => unmapped.push(Unmapped::new("domain", domain, reason)),
        }
    }
    for alias in &wire.aliases {
        add_domain(file, unmapped, "aliases", alias, TLD);
    }
    for db in &wire.databases {
        let engine = db.engine.trim().to_ascii_lowercase();
        if matches!(engine.as_str(), "mysql" | "postgres" | "mongodb") {
            file.services
                .insert(engine, crate::ANY_SERVICE_VERSION.to_owned());
            unmapped.push(Unmapped::new(
                "databases",
                &db.name,
                UnmappedReason::DatabaseNotCreated,
            ));
        } else {
            unmapped.push(Unmapped::new(
                "databases",
                &db.engine,
                UnmappedReason::ServiceUnsupported,
            ));
        }
    }
}

/// Translates one folder from its `envkit.json` and `envkit.local.json`.
#[must_use]
pub fn translate(inputs: &FolderInputs, ctx: &Ctx<'_>) -> Translation {
    let mut file = ProjectFile::default();
    let mut unmapped = Vec::new();
    let base = read(inputs, ENVKIT_JSON, &mut unmapped);
    let local = read(inputs, ENVKIT_LOCAL_JSON, &mut unmapped);
    let merged = match (base, local) {
        (None, None) => return finish(file, unmapped, ctx),
        (Some(b), None) => b,
        (None, Some(l)) => l,
        (Some(b), Some(l)) => overlay(b, l),
    };
    let wire: EnvkitWire = match serde_json::from_value(merged) {
        Ok(w) => w,
        Err(e) => {
            unmapped.push(Unmapped::unreadable(ENVKIT_JSON, &e));
            return finish(file, unmapped, ctx);
        }
    };
    if let Some(php) = &wire.php {
        add_php(&mut file, &mut unmapped, php);
    }
    if let Some(node) = wire.node.as_ref().map(text).filter(|n| !n.is_empty()) {
        match inputs.node_pin.as_deref() {
            Some(pin) if pin_differs(pin, &node) => {
                unmapped.push(Unmapped::new("node", node, UnmappedReason::PinFileWins));
            }
            Some(_) => {}
            None => unmapped.push(Unmapped::new(
                "node",
                node,
                UnmappedReason::NotInProjectFile,
            )),
        }
    }
    add_hosts_and_databases(&wire, &mut file, &mut unmapped);
    if wire.scheduler == Some(true) {
        match imported_process("scheduler", SCHEDULER, None) {
            Ok(p) => file.processes.push(p),
            Err(_) => unmapped.push(Unmapped::new(
                "scheduler",
                "true",
                UnmappedReason::InvalidValue,
            )),
        }
    }
    add_queue_workers(&mut file, &mut unmapped, &wire.queue_workers);
    add_processes(&mut file, &mut unmapped, &wire.processes);
    for (setting, value) in [
        ("web_server", &wire.web_server),
        ("tasks", &wire.tasks),
        ("hooks", &wire.hooks),
    ] {
        if let Some(v) = value.as_ref().filter(|v| !v.is_null()) {
            let shown = if v.is_string() {
                text(v)
            } else {
                String::new()
            };
            unmapped.push(Unmapped::new(
                setting,
                shown,
                UnmappedReason::NotInProjectFile,
            ));
        }
    }
    report_keys(wire.rest.keys(), &mut unmapped);
    finish(file, unmapped, ctx)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::field_reassign_with_default,
    clippy::redundant_closure_for_method_calls
)]
mod tests;
