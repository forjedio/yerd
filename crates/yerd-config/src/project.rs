//! The committed per-project file, `.yerd.toml`.
//!
//! A small, user-facing schema (not a copy of `yerd.toml`) that a project
//! commits so a teammate can run `yerd init` after a clone. This module is
//! pure: parse with typed [`ProjectError`]s, validate, render deterministically,
//! export a site's state into a [`ProjectFile`], merge a [`LocalFile`] over it,
//! and plan an apply. Loading and saving are the only I/O and live in `io.rs`.
//!
//! Later per-site changes never rewrite this file. Each is a [`SyncDelta`]
//! recorded in the machine-local `.yerd.local.toml` ([`LocalFile`]); only
//! creating the file and an explicit export write `.yerd.toml`.
//!
//! The file stores domains as TLD-less sub-parts so it stays portable across
//! machines with a different TLD. Comments a user adds are not preserved when
//! Yerd rewrites the file.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Component;
use std::str::FromStr;

use serde::Deserialize;
use yerd_core::dotenv::is_valid_env_key;
use yerd_core::site_process::{ProcessKind, ProcessMode, Readiness, SiteProcess, StopSignal};
use yerd_core::worktree::plan::validate_env_override;
use yerd_core::{
    normalize_site_name, Domain, PhpVersion, ProxyRule, ResponseHeader, UpstreamTarget,
};

use crate::error::ProjectError;
use crate::parse::{SiteProcessWire, KNOWN_SINGLE_SERVICES};

mod local;

pub use local::{LocalFile, Removed, LOCAL_PROJECT_FILE_NAME};

/// The project file's name, in a project's root directory.
pub const PROJECT_FILE_NAME: &str = ".yerd.toml";

/// The largest `.yerd.toml` [`ProjectFile::load`] reads or
/// [`ProjectFile::save`] writes, in bytes.
pub const PROJECT_FILE_MAX_BYTES: u64 = 64 * 1024;

/// The service version value that matches any installed or available version.
pub const ANY_SERVICE_VERSION: &str = "*";

const HEADER_COMMENT: &str = "# Yerd project file. Commit it, then teammates run `yerd init`.\n\
                              # Reference: https://yerd.app/reference/project-file\n";

/// A parsed, validated `.yerd.toml`.
///
/// Collections are kept in canonical order (domains and extensions sorted,
/// headers by case-insensitive name, rules by prefix), so two files that render
/// identically compare equal. Processes keep their declaration order, which is
/// their run order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectFile {
    /// The site name (`<name>.<tld>`); `None` means the folder slug.
    pub name: Option<String>,
    /// The site's PHP version; `None` leaves the site's PHP alone.
    pub php: Option<PhpVersion>,
    /// Whether the site is served over HTTPS; `None` leaves it as is.
    pub secure: Option<bool>,
    /// The Node release selector; `None` means Yerd does not manage Node here.
    pub node: Option<String>,
    /// Extra domains as TLD-less sub-parts (`admin.acme`, `*.acme`).
    pub domains: Vec<Domain>,
    /// Required PHP module names, lowercase.
    pub extensions: Vec<String>,
    /// Custom response headers.
    pub headers: Vec<ResponseHeader>,
    /// Path-prefix proxy rules.
    pub proxy_rules: Vec<ProxyRule>,
    /// Required services: engine id to a version prefix or `"*"`.
    pub services: BTreeMap<String, String>,
    /// The site's idle timeout override in minutes; `None` leaves it alone.
    pub idle_timeout: Option<u32>,
    /// Site process definitions (`[[processes]]`), in declaration order. They
    /// are imported only after the user confirms the exact commands.
    pub processes: Vec<SiteProcess>,
    /// What a new git worktree of the project gets (`[worktrees]`). Read only
    /// from the main checkout's file.
    pub worktrees: WorktreeSettings,
}

/// The `[worktrees]` table of a [`ProjectFile`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorktreeSettings {
    /// Extra files and folders to copy from the main checkout, relative to the
    /// project root.
    pub include: Vec<String>,
    /// `.env` values to write in a worktree (`[worktrees.env]`), which may use
    /// the `{{domain}}`, `{{scheme}}`, `{{branch}}`, `{{parent}}` and
    /// `{{site}}` placeholders.
    pub env: BTreeMap<String, String>,
}

/// Folders a worktree always gets its own copy of, so they can't be included.
const NEVER_INCLUDED: [&str; 3] = [".git", "vendor", "node_modules"];

impl WorktreeSettings {
    fn canonicalise(&mut self) {
        for path in &mut self.include {
            if let Some(clean) = clean_include(path) {
                *path = clean;
            }
        }
        self.include.sort();
        self.include.dedup();
    }

    fn validate(&self) -> Result<(), ProjectError> {
        for path in &self.include {
            if clean_include(path).as_deref() != Some(path) {
                return Err(invalid(
                    "worktrees",
                    format!(
                        "include path {path:?} must be a relative path inside the project, and not .git, vendor or node_modules"
                    ),
                ));
            }
        }
        for (key, value) in &self.env {
            if !is_valid_env_key(key) {
                return Err(invalid(
                    "worktrees",
                    format!("{key:?} is not an environment variable name"),
                ));
            }
            if value.contains(['\n', '\r', '\0']) {
                return Err(invalid(
                    "worktrees",
                    format!("the value of {key} must be a single line"),
                ));
            }
            validate_env_override(value)
                .map_err(|e| invalid("worktrees", format!("the value of {key}: {e}")))?;
        }
        Ok(())
    }

    fn render(&self) -> String {
        let mut out = String::new();
        if !self.include.is_empty() {
            let _ = write!(
                out,
                "\n[worktrees]\ninclude = {}\n",
                array(self.include.iter().map(String::as_str))
            );
        }
        render_table(
            &mut out,
            "worktrees.env",
            self.env.iter().map(|(k, v)| (k.clone(), v.clone())),
        );
        out
    }
}

/// `path` without `.` parts or a trailing `/`. `None` when it is empty, could
/// leave the project, or starts in one of [`NEVER_INCLUDED`] (ignoring case,
/// since macOS volumes do).
fn clean_include(path: &str) -> Option<String> {
    if path.chars().any(char::is_control) {
        return None;
    }
    let parts = std::path::Path::new(path)
        .components()
        .filter(|part| !matches!(part, Component::CurDir))
        .map(|part| match part {
            Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let first = parts.first()?;
    if NEVER_INCLUDED
        .iter()
        .any(|name| first.eq_ignore_ascii_case(name))
    {
        return None;
    }
    Some(parts.join("/"))
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct WorktreeSettingsWire {
    include: Vec<String>,
    env: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire {
    name: Option<String>,
    php: Option<String>,
    secure: Option<bool>,
    node: Option<String>,
    #[serde(default)]
    domains: Vec<String>,
    #[serde(default)]
    extensions: Vec<String>,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    #[serde(default)]
    proxy_rules: BTreeMap<String, String>,
    #[serde(default)]
    services: BTreeMap<String, String>,
    idle_timeout: Option<u32>,
    #[serde(default)]
    processes: Vec<SiteProcessWire>,
    #[serde(default)]
    worktrees: WorktreeSettingsWire,
}

fn invalid(field: &'static str, reason: impl ToString) -> ProjectError {
    ProjectError::Invalid {
        field,
        reason: reason.to_string(),
    }
}

impl ProjectFile {
    /// Parses and validates `.yerd.toml` text. Unknown keys are rejected.
    ///
    /// # Errors
    /// [`ProjectError::Parse`] for malformed TOML, a wrong type or an unknown
    /// key; [`ProjectError::Invalid`] naming the field for a value that fails
    /// validation.
    pub fn from_toml(s: &str) -> Result<Self, ProjectError> {
        let wire: Wire = toml::from_str(s)?;
        let mut file = Self::try_from_wire(wire)?;
        file.canonicalise();
        file.validate()?;
        Ok(file)
    }

    fn try_from_wire(wire: Wire) -> Result<Self, ProjectError> {
        let name = wire
            .name
            .map(|raw| {
                normalize_site_name(&raw)
                    .ok_or_else(|| invalid("name", format!("{raw:?} is not a valid site name")))
            })
            .transpose()?;
        let php = wire
            .php
            .map(|raw| PhpVersion::from_str(&raw).map_err(|e| invalid("php", e)))
            .transpose()?;
        let domains = wire
            .domains
            .iter()
            .map(|raw| Domain::parse_subpart(raw).map_err(|e| invalid("domains", e)))
            .collect::<Result<Vec<_>, _>>()?;
        let headers = wire
            .headers
            .iter()
            .map(|(k, v)| ResponseHeader::new(k, v).map_err(|e| invalid("headers", e)))
            .collect::<Result<Vec<_>, _>>()?;
        let proxy_rules = wire
            .proxy_rules
            .iter()
            .map(|(prefix, url)| {
                UpstreamTarget::from_url_str(url)
                    .and_then(|target| ProxyRule::new(prefix, target))
                    .map_err(|e| invalid("proxy_rules", e))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let processes = wire
            .processes
            .into_iter()
            .map(|p| p.into_process().map_err(|e| invalid("processes", e)))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            name,
            php,
            secure: wire.secure,
            node: wire.node.map(|n| n.trim().to_owned()),
            domains,
            extensions: wire
                .extensions
                .iter()
                .map(|e| e.trim().to_ascii_lowercase())
                .collect(),
            headers,
            proxy_rules,
            services: wire.services,
            idle_timeout: wire.idle_timeout,
            processes,
            worktrees: WorktreeSettings {
                include: wire.worktrees.include,
                env: wire.worktrees.env,
            },
        })
    }

    /// Checks the invariants a hand-built value must meet to render and parse
    /// back: a valid site name and Node selector, no duplicate domain, header
    /// name (ignoring case), rule prefix, extension or process name, extension
    /// names in `[a-z0-9_]+`, services that are known engines with a `"*"` or
    /// dotted version prefix, a non-zero idle timeout, and `[worktrees]` include
    /// paths and env values that are safe to apply.
    ///
    /// # Errors
    /// [`ProjectError::Invalid`] naming the first offending field.
    pub fn validate(&self) -> Result<(), ProjectError> {
        if let Some(name) = &self.name {
            if normalize_site_name(name).as_deref() != Some(name.as_str()) {
                return Err(invalid(
                    "name",
                    format!("{name:?} is not a valid site name"),
                ));
            }
        }
        if let Some(node) = &self.node {
            yerd_core::node::validate_selector(node).map_err(|e| invalid("node", e))?;
        }
        if has_duplicate(self.domains.iter().map(Domain::as_str)) {
            return Err(invalid("domains", "a domain is listed twice"));
        }
        validate_extensions(&self.extensions)?;
        if has_duplicate(self.headers.iter().map(|h| h.name().to_ascii_lowercase())) {
            return Err(invalid(
                "headers",
                "a header name is listed twice (names ignore case)",
            ));
        }
        if has_duplicate(self.proxy_rules.iter().map(ProxyRule::prefix)) {
            return Err(invalid("proxy_rules", "two rules share a path prefix"));
        }
        if self.idle_timeout == Some(0) {
            return Err(invalid("idle_timeout", "must be at least 1 minute"));
        }
        if has_duplicate(self.processes.iter().map(SiteProcess::name)) {
            return Err(invalid("processes", "two processes share a name"));
        }
        self.worktrees.validate()?;
        validate_services(&self.services)
    }

    /// Checks that no declared domain already carries the live TLD (apply
    /// appends `.<tld>`, so `admin.acme.test` would become `admin.acme.test.test`)
    /// and that each `<domain>.<tld>` is itself a valid name, so an over-long
    /// domain fails here rather than mid-apply.
    ///
    /// # Errors
    /// [`ProjectError::Invalid`] on `domains` naming the first such domain.
    pub fn validate_for_tld(&self, tld: &str) -> Result<(), ProjectError> {
        self.domains
            .iter()
            .try_for_each(|d| check_domain_for_tld("domains", d, tld))
    }

    fn canonicalise(&mut self) {
        self.domains.sort();
        self.domains.dedup();
        self.extensions.sort();
        self.extensions.dedup();
        self.headers.sort_by(compare_headers);
        self.proxy_rules.sort_by(|a, b| a.prefix().cmp(b.prefix()));
        self.worktrees.canonicalise();
    }

    /// Renders the file: a two-line header comment, then scalars, arrays and
    /// tables in a fixed order with sorted keys. Deterministic for equal values.
    #[must_use]
    pub fn to_toml(&self) -> String {
        let mut canonical = self.clone();
        canonical.canonicalise();
        canonical.render()
    }

    fn render(&self) -> String {
        format!("{HEADER_COMMENT}{}", self.render_body())
    }

    /// Everything after the header comment; empty when no key is set.
    fn render_body(&self) -> String {
        let mut top = String::new();
        if let Some(name) = &self.name {
            let _ = writeln!(top, "name = {}", quote(name));
        }
        if let Some(php) = self.php {
            let _ = writeln!(top, "php = {}", quote(&php.to_string()));
        }
        if let Some(secure) = self.secure {
            let _ = writeln!(top, "secure = {secure}");
        }
        if let Some(node) = &self.node {
            let _ = writeln!(top, "node = {}", quote(node));
        }
        if !self.domains.is_empty() {
            let _ = writeln!(
                top,
                "domains = {}",
                array(self.domains.iter().map(Domain::as_str))
            );
        }
        if !self.extensions.is_empty() {
            let _ = writeln!(
                top,
                "extensions = {}",
                array(self.extensions.iter().map(String::as_str))
            );
        }
        if let Some(minutes) = self.idle_timeout {
            let _ = writeln!(top, "idle_timeout = {minutes}");
        }

        let mut out = String::new();
        if !top.is_empty() {
            out.push('\n');
            out.push_str(&top);
        }
        render_table(
            &mut out,
            "headers",
            self.headers
                .iter()
                .map(|h| (h.name().to_owned(), h.value().to_owned())),
        );
        render_table(
            &mut out,
            "proxy_rules",
            self.proxy_rules
                .iter()
                .map(|r| (r.prefix().to_owned(), r.target().to_string())),
        );
        render_table(
            &mut out,
            "services",
            self.services.iter().map(|(k, v)| (k.clone(), v.clone())),
        );
        out.push_str(&self.worktrees.render());
        if let Some(processes) = self.processes_toml() {
            out.push('\n');
            out.push_str(&processes);
        }
        out
    }

    /// The canonical rendering of just the `[[processes]]` tables, or `None`
    /// when there are none. Keys appear in a fixed order with defaults
    /// omitted, so two files declaring the same processes render identically
    /// whatever their key order or spelling; any change to a definition or to
    /// the order changes the text. This is the input to the trust digest.
    #[must_use]
    pub fn processes_toml(&self) -> Option<String> {
        if self.processes.is_empty() {
            return None;
        }
        let blocks: Vec<String> = self.processes.iter().map(render_process).collect();
        Some(blocks.join("\n"))
    }

    /// Builds the file for a site's current state, for export and the wizard
    /// draft. PHP, HTTPS, domains, headers, rules and the idle timeout come from
    /// `snapshot`; `name`, `services`, `extensions`, `processes` and `worktrees`
    /// are kept from `existing`, and `name` is filled from the snapshot only when absent. A
    /// site without an idle timeout override leaves the key out. The existing
    /// `node` selector is kept when `node_matches` (the caller checked the
    /// stored preference is an installed release the selector matches);
    /// otherwise the stored exact version is written.
    #[must_use]
    pub fn from_snapshot(
        snapshot: &SiteSnapshot,
        existing: Option<&ProjectFile>,
        node_matches: bool,
    ) -> Self {
        let mut file = existing.cloned().unwrap_or_default();
        if file.name.is_none() {
            file.name = Some(snapshot.name.clone());
        }
        file.php = Some(snapshot.php);
        file.secure = Some(snapshot.secure);
        let apex = Domain::apex(&snapshot.name);
        file.domains = snapshot
            .domains_added
            .iter()
            .filter(|d| **d != apex)
            .cloned()
            .collect();
        file.headers.clone_from(&snapshot.headers);
        file.proxy_rules.clone_from(&snapshot.proxy_rules);
        file.idle_timeout = snapshot.idle_timeout_override;
        file.node = match (node_matches, file.node.take()) {
            (true, Some(selector)) => Some(selector),
            _ => snapshot.node_pref.clone(),
        };
        file.canonicalise();
        file
    }

    /// The file as it applies to a git worktree: without `name`, `domains` and
    /// `processes`, which belong to the main checkout's site. Also returns the
    /// keys that were set and dropped, so the caller can report them.
    #[must_use]
    pub fn for_worktree(mut self) -> (Self, Vec<&'static str>) {
        let dropped = [
            ("name", self.name.take().is_some()),
            ("domains", !std::mem::take(&mut self.domains).is_empty()),
            ("processes", !std::mem::take(&mut self.processes).is_empty()),
        ]
        .into_iter()
        .filter_map(|(key, was_set)| was_set.then_some(key))
        .collect();
        (self, dropped)
    }

    /// Reads and parses the project file at `path`. Returns `Ok(None)` when
    /// nothing is there. A symlink or other non-regular file is refused, as is
    /// anything over [`PROJECT_FILE_MAX_BYTES`].
    ///
    /// # Errors
    /// [`ProjectError::NotRegularFile`], [`ProjectError::TooLarge`],
    /// [`ProjectError::Io`], or a parse/validation error.
    pub fn load(path: &std::path::Path) -> Result<Option<Self>, ProjectError> {
        crate::io::read_project_text(path)?
            .map(|text| Self::from_toml(&text))
            .transpose()
    }

    /// Validates, renders and writes the file atomically: a temp file in the
    /// same directory, mode 0644 on Unix, then a rename. The directory must
    /// exist, and an existing non-regular file at `path` is refused.
    ///
    /// # Errors
    /// A validation error, [`ProjectError::TooLarge`] when the rendered file
    /// exceeds [`PROJECT_FILE_MAX_BYTES`], [`ProjectError::NotRegularFile`] or
    /// [`ProjectError::Io`].
    pub fn save(&self, path: &std::path::Path) -> Result<(), ProjectError> {
        self.validate()?;
        crate::io::write_project_text(&self.to_toml(), path, true)
    }

    /// Like [`ProjectFile::save`], but never replaces an existing file, even
    /// one created after this call started.
    ///
    /// # Errors
    /// [`ProjectError::AlreadyExists`] when a file is already at `path`, or any
    /// error [`ProjectFile::save`] returns.
    pub fn save_new(&self, path: &std::path::Path) -> Result<(), ProjectError> {
        self.validate()?;
        crate::io::write_project_text(&self.to_toml(), path, false)
    }
}

fn check_domain_for_tld(
    field: &'static str,
    domain: &Domain,
    tld: &str,
) -> Result<(), ProjectError> {
    if ends_with_tld(domain, tld) {
        return Err(invalid(
            field,
            format!(
                "{} already ends in .{tld}; list domains without the TLD",
                domain.as_str()
            ),
        ));
    }
    Domain::parse(&domain.to_fqdn(tld), tld)
        .map(|_| ())
        .map_err(|e| invalid(field, e))
}

fn compare_headers(a: &ResponseHeader, b: &ResponseHeader) -> Ordering {
    a.name()
        .to_ascii_lowercase()
        .cmp(&b.name().to_ascii_lowercase())
        .then_with(|| a.name().cmp(b.name()))
}

fn normalise_prefix(prefix: &str) -> &str {
    let trimmed = prefix.trim_end_matches('/');
    if trimmed.is_empty() && prefix.starts_with('/') {
        "/"
    } else {
        trimmed
    }
}

fn has_duplicate<T: Ord>(items: impl Iterator<Item = T>) -> bool {
    let mut seen = BTreeSet::new();
    items.into_iter().any(|item| !seen.insert(item))
}

fn validate_extensions(extensions: &[String]) -> Result<(), ProjectError> {
    for ext in extensions {
        let ok = !ext.is_empty()
            && ext
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        if !ok {
            return Err(invalid(
                "extensions",
                format!("{ext:?} is not a module name (use lowercase letters, digits and _)"),
            ));
        }
    }
    if has_duplicate(extensions.iter()) {
        return Err(invalid("extensions", "an extension is listed twice"));
    }
    Ok(())
}

fn validate_services(services: &BTreeMap<String, String>) -> Result<(), ProjectError> {
    for (engine, version) in services {
        if !KNOWN_SINGLE_SERVICES.contains(&engine.as_str()) {
            return Err(invalid(
                "services",
                format!(
                    "unknown service {engine:?} (known: {})",
                    KNOWN_SINGLE_SERVICES.join(", ")
                ),
            ));
        }
        if !is_version_prefix(version) {
            return Err(invalid(
                "services",
                format!("{engine} version {version:?} must be \"*\" or a version such as \"8.4\""),
            ));
        }
    }
    Ok(())
}

fn is_version_prefix(version: &str) -> bool {
    version == ANY_SERVICE_VERSION
        || version.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
}

fn render_table(out: &mut String, title: &str, entries: impl Iterator<Item = (String, String)>) {
    let mut body = String::new();
    for (key, value) in entries {
        let _ = writeln!(body, "{} = {}", key_repr(&key), quote(&value));
    }
    if !body.is_empty() {
        let _ = write!(out, "\n[{title}]\n{body}");
    }
}

fn render_process(p: &SiteProcess) -> String {
    let mut out = String::from("[[processes]]\n");
    let _ = writeln!(out, "name = {}", quote(p.name()));
    let _ = writeln!(out, "command = {}", quote(p.command()));
    if let Some(cwd) = p.cwd() {
        let _ = writeln!(out, "cwd = {}", quote(cwd));
    }
    if p.kind() != ProcessKind::default() {
        let _ = writeln!(out, "kind = {}", quote(p.kind().as_str()));
    }
    if p.mode() != ProcessMode::default() {
        let _ = writeln!(out, "mode = {}", quote(p.mode().as_str()));
    }
    match p.readiness() {
        Some(Readiness::Tcp(port)) => {
            let _ = writeln!(out, "ready = {{ tcp = {port} }}");
        }
        Some(Readiness::File(path)) => {
            let _ = writeln!(out, "ready = {{ file = {} }}", quote(path));
        }
        Some(Readiness::Delay(secs)) => {
            let _ = writeln!(out, "ready = {{ delay = {secs} }}");
        }
        None => {}
    }
    if p.stop_signal() != StopSignal::default() {
        let _ = writeln!(out, "stop_signal = {}", quote(p.stop_signal().as_str()));
    }
    if let Some(grace) = p.stop_grace_secs() {
        let _ = writeln!(out, "stop_grace = {grace}");
    }
    out
}

fn array<'a>(items: impl Iterator<Item = &'a str>) -> String {
    let quoted: Vec<String> = items.map(quote).collect();
    format!("[{}]", quoted.join(", "))
}

fn key_repr(key: &str) -> String {
    let bare = !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if bare {
        key.to_owned()
    } else {
        quote(key)
    }
}

fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04X}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A site's current state as plain owned data, filled by the daemon for
/// [`ProjectFile::from_snapshot`] and [`plan`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteSnapshot {
    /// The site's name.
    pub name: String,
    /// The site's effective PHP version.
    pub php: PhpVersion,
    /// Whether `php` was chosen for the site rather than following the global
    /// default.
    pub php_pinned: bool,
    /// Whether the site is served over HTTPS.
    pub secure: bool,
    /// The domains the site's delta adds (TLD-less sub-parts).
    pub domains_added: Vec<Domain>,
    /// Whether the site's delta suppresses its default apex `<name>`, so the
    /// apex is not served until it is added back.
    pub apex_suppressed: bool,
    /// The site's custom response headers.
    pub headers: Vec<ResponseHeader>,
    /// The site's path proxy rules, excluding service-managed ones.
    pub proxy_rules: Vec<ProxyRule>,
    /// The stored exact Node version preference for the project, if any.
    pub node_pref: Option<String>,
    /// The site's process definitions, in declaration order.
    pub processes: Vec<SiteProcess>,
    /// The site's idle timeout override in minutes, if any.
    pub idle_timeout_override: Option<u32>,
}

/// One write-back change derived from a successful request, recorded by
/// [`LocalFile::apply_delta`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncDelta {
    /// Set `php`.
    Php(PhpVersion),
    /// Remove `php`.
    ClearPhp,
    /// Set `secure`.
    Secure(bool),
    /// Set `node` to the given selector, or remove it.
    Node(Option<String>),
    /// Set the `idle_timeout` override in minutes, or remove it.
    IdleTimeout(Option<u32>),
    /// Add a domain.
    AddDomain(Domain),
    /// Remove a domain.
    RemoveDomain(Domain),
    /// Clear `domains`.
    ResetDomains,
    /// Insert a header, replacing one with the same name (ignoring case).
    SetHeader(ResponseHeader),
    /// Remove the header with this name (ignoring case).
    RemoveHeader(String),
    /// Insert a rule, replacing one with the same prefix.
    SetRule(ProxyRule),
    /// Remove the rule with this prefix.
    RemoveRule(String),
}

/// What one planned apply step does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlannedAction {
    /// Link the folder, under the file's name (`None` means the folder slug).
    Link {
        /// The declared site name, if any.
        name: Option<String>,
    },
    /// Set the site's PHP version.
    Php(PhpVersion),
    /// Set HTTPS on or off.
    Secure(bool),
    /// Add a domain.
    Domain(Domain),
    /// Set a response header.
    Header(ResponseHeader),
    /// Add a path rule, or update its upstream when `update`.
    ProxyRule {
        /// The declared rule.
        rule: ProxyRule,
        /// The site already has this prefix with another upstream.
        update: bool,
    },
    /// Pin the Node selector for the project.
    Node(String),
    /// Add a process definition, or replace the same-named one when `update`.
    /// Applied only when the user trusts the file's `[[processes]]` block.
    Process {
        /// The declared definition.
        process: SiteProcess,
        /// The site already has a process with this name and another definition.
        update: bool,
    },
    /// Set the site's idle timeout override, in minutes.
    IdleTimeout(u32),
}

/// One apply step and whether it changes anything; unchanged steps are still
/// listed so apply can report them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedStep {
    /// The step.
    pub action: PlannedAction,
    /// Whether the step changes the site.
    pub needed: bool,
}

/// Plans the site-scoped part of applying `file` to the site in `snapshot`
/// (`None` when the folder is not a site yet). Order: link, PHP, HTTPS,
/// domains, headers, path rules, Node, processes, idle timeout. `node_unchanged` is the caller's check
/// that the stored preference is an installed release the selector matches. A
/// declared apex counts as present only while the snapshot does not suppress it.
#[must_use]
pub fn plan(
    file: &ProjectFile,
    snapshot: Option<&SiteSnapshot>,
    node_unchanged: bool,
) -> Vec<PlannedStep> {
    let step = |action, needed| PlannedStep { action, needed };
    let mut steps = vec![step(
        PlannedAction::Link {
            name: file.name.clone(),
        },
        snapshot.is_none(),
    )];
    if let Some(v) = file.php {
        steps.push(step(
            PlannedAction::Php(v),
            snapshot.map_or(true, |s| !s.php_pinned || s.php != v),
        ));
    }
    if let Some(b) = file.secure {
        steps.push(step(
            PlannedAction::Secure(b),
            snapshot.map_or(true, |s| s.secure != b),
        ));
    }
    let apex = snapshot
        .map(|s| s.name.as_str())
        .or(file.name.as_deref())
        .map(Domain::apex);
    let apex_served = !snapshot.is_some_and(|s| s.apex_suppressed);
    for d in &file.domains {
        let present = (apex_served && apex.as_ref() == Some(d))
            || snapshot.is_some_and(|s| s.domains_added.contains(d));
        steps.push(step(PlannedAction::Domain(d.clone()), !present));
    }
    for h in &file.headers {
        let present = snapshot.is_some_and(|s| {
            s.headers
                .iter()
                .any(|x| x.has_name(h.name()) && x.value() == h.value())
        });
        steps.push(step(PlannedAction::Header(h.clone()), !present));
    }
    for rule in &file.proxy_rules {
        let current =
            snapshot.and_then(|s| s.proxy_rules.iter().find(|r| r.prefix() == rule.prefix()));
        let (update, needed) = match current {
            None => (false, true),
            Some(r) if r.target() == rule.target() => (false, false),
            Some(_) => (true, true),
        };
        steps.push(step(
            PlannedAction::ProxyRule {
                rule: rule.clone(),
                update,
            },
            needed,
        ));
    }
    if let Some(selector) = &file.node {
        steps.push(step(PlannedAction::Node(selector.clone()), !node_unchanged));
    }
    for process in &file.processes {
        let current =
            snapshot.and_then(|s| s.processes.iter().find(|p| p.name() == process.name()));
        let (update, needed) = match current {
            None => (false, true),
            Some(p) if p == process => (false, false),
            Some(_) => (true, true),
        };
        steps.push(step(
            PlannedAction::Process {
                process: process.clone(),
                update,
            },
            needed,
        ));
    }
    if let Some(minutes) = file.idle_timeout {
        steps.push(step(
            PlannedAction::IdleTimeout(minutes),
            snapshot.map_or(true, |s| s.idle_timeout_override != Some(minutes)),
        ));
    }
    steps
}

/// Whether service version `label` (an exact published label such as `8.4.9`)
/// matches `prefix` component-wise: `"8.4"` matches `8.4.9` but not `8.40.1`,
/// `"8"` matches `8.0.2`, and `"*"` matches anything.
#[must_use]
pub fn service_prefix_matches(prefix: &str, label: &str) -> bool {
    if prefix == ANY_SERVICE_VERSION {
        return true;
    }
    if prefix.is_empty() {
        return false;
    }
    let mut parts = label.split('.');
    prefix.split('.').all(|want| parts.next() == Some(want))
}

/// What apply does for one declared service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceAction {
    /// A matching version is installed; `start` when it is not running.
    Satisfied {
        /// The service must be started.
        start: bool,
    },
    /// Nothing is installed: install this label, the newest matching one.
    Install(String),
    /// Only versions outside the declared prefix are installed.
    Mismatch,
    /// Nothing is installed and no available version matches.
    Unavailable,
}

/// Decides how to satisfy a declared service from its `installed` and
/// `available` version labels. When the instance has a `selected` version, only
/// that one counts: another matching version on disk is not the one it runs.
/// An installed or selected version outside `prefix` is never switched
/// automatically.
#[must_use]
pub fn service_action(
    prefix: &str,
    installed: &[String],
    selected: Option<&str>,
    available: &[String],
    running: bool,
) -> ServiceAction {
    if let Some(selected) = selected {
        return if service_prefix_matches(prefix, selected) {
            ServiceAction::Satisfied { start: !running }
        } else {
            ServiceAction::Mismatch
        };
    }
    if installed.iter().any(|l| service_prefix_matches(prefix, l)) {
        return ServiceAction::Satisfied { start: !running };
    }
    if !installed.is_empty() {
        return ServiceAction::Mismatch;
    }
    newest_matching(prefix, available).map_or(ServiceAction::Unavailable, |l| {
        ServiceAction::Install(l.to_owned())
    })
}

/// The newest of `labels` that `prefix` matches, comparing numeric components
/// as numbers.
#[must_use]
pub fn newest_matching<'a>(prefix: &str, labels: &'a [String]) -> Option<&'a str> {
    labels
        .iter()
        .filter(|l| service_prefix_matches(prefix, l))
        .max_by(|a, b| compare_labels(a, b))
        .map(String::as_str)
}

fn compare_labels(a: &str, b: &str) -> Ordering {
    let mut left = a.split('.');
    let mut right = b.split('.');
    loop {
        match (left.next(), right.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) => {
                let ord = match (x.parse::<u64>(), y.parse::<u64>()) {
                    (Ok(nx), Ok(ny)) => nx.cmp(&ny),
                    _ => x.cmp(y),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

/// Whether domain sub-part `domain` ends in `.<tld>` (ignoring case), so it
/// was written with the TLD that Yerd appends itself.
#[must_use]
pub fn ends_with_tld(domain: &Domain, tld: &str) -> bool {
    let tld = tld.trim_matches('.');
    if tld.is_empty() {
        return false;
    }
    domain
        .as_str()
        .to_ascii_lowercase()
        .ends_with(&format!(".{}", tld.to_ascii_lowercase()))
}

/// Normalises a PHP module name for comparison: trimmed, lowercased, spaces to
/// `_`, and a leading `zend_` dropped, so `Zend OPcache` becomes `opcache`.
#[must_use]
pub fn normalise_module(name: &str) -> String {
    let lowered = name.trim().to_ascii_lowercase().replace(' ', "_");
    match lowered.strip_prefix("zend_") {
        Some(rest) if !rest.is_empty() => rest.to_owned(),
        _ => lowered,
    }
}

/// Whether required extension `name` is available for a PHP version: compiled
/// into the build (`compiled`, raw `php -m` names), registered as a custom
/// extension (`custom` names), or `xdebug` with Xdebug enabled.
#[must_use]
pub fn extension_satisfied(
    name: &str,
    compiled: &BTreeSet<String>,
    custom: &[String],
    xdebug_on: bool,
) -> bool {
    let wanted = normalise_module(name);
    (wanted == "xdebug" && xdebug_on)
        || compiled.iter().any(|m| normalise_module(m) == wanted)
        || custom.iter().any(|m| normalise_module(m) == wanted)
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

    #[test]
    fn worktrees_table_parses_and_renders() {
        let file = ProjectFile::from_toml(
            "[worktrees]\ninclude = [\"storage/keys/\", \"./auth.json\", \"auth.json\"]\n\
             [worktrees.env]\nSESSION_DOMAIN = \".{{domain}}\"\nCACHE_STORE = \"redis\"\n",
        )
        .unwrap();
        assert_eq!(file.worktrees.include, ["auth.json", "storage/keys"]);
        assert_eq!(
            file.worktrees.env.get("SESSION_DOMAIN").map(String::as_str),
            Some(".{{domain}}")
        );
        assert_eq!(
            file.to_toml(),
            format!(
                "{HEADER_COMMENT}\n[worktrees]\ninclude = [\"auth.json\", \"storage/keys\"]\n\n\
                 [worktrees.env]\nCACHE_STORE = \"redis\"\nSESSION_DOMAIN = \".{{{{domain}}}}\"\n"
            )
        );
    }

    #[test]
    fn worktrees_include_validation_table() {
        let cases = [
            ("auth.json", true),
            ("storage/vendor", true),
            (".env.testing", true),
            ("/etc/passwd", false),
            ("../secrets", false),
            ("storage/../../secrets", false),
            (".git", false),
            (".git/config", false),
            (".GIT/config", false),
            ("./vendor", false),
            ("node_modules/x", false),
            (".", false),
            ("", false),
        ];
        for (path, ok) in cases {
            let got = ProjectFile::from_toml(&format!("[worktrees]\ninclude = [\"{path}\"]"));
            match got {
                Ok(_) => assert!(ok, "{path:?} was accepted"),
                Err(ProjectError::Invalid { field, reason }) => {
                    assert!(!ok, "{path:?}: {reason}");
                    assert_eq!(field, "worktrees");
                }
                Err(other) => panic!("{path:?} gave {other:?}"),
            }
        }
    }

    #[test]
    fn worktrees_env_validation_table() {
        let cases = [
            ("A = \"{{scheme}}://{{domain}}\"", true),
            ("A = \"\"", true),
            ("A = \"{{port}}\"", false),
            ("A = \"x\\ny\"", false),
            ("A = \"x\\ry\"", false),
            ("\"A B\" = \"x\"", false),
            ("1A = \"x\"", false),
        ];
        for (entry, ok) in cases {
            let got = ProjectFile::from_toml(&format!("[worktrees.env]\n{entry}"));
            assert_eq!(got.is_ok(), ok, "{entry}: {got:?}");
        }
        assert!(matches!(
            ProjectFile::from_toml("[worktrees]\nlocation = \"inside\""),
            Err(ProjectError::Parse(_))
        ));
    }

    #[test]
    fn for_worktree_drops_and_reports_parent_keys() {
        let full = "name = \"acme\"\nphp = \"8.4\"\ndomains = [\"admin.acme\"]\n\
                    [proxy_rules]\n\"/app\" = \"http://127.0.0.1:8080\"\n\
                    [[processes]]\nname = \"vite\"\ncommand = \"npm run dev\"\n";
        let kept = "php = \"8.4\"\n[proxy_rules]\n\"/app\" = \"http://127.0.0.1:8080\"\n";
        let cases: [(&str, &str, &[&str]); 3] = [
            (full, kept, &["name", "domains", "processes"]),
            (kept, kept, &[]),
            ("domains = [\"x.acme\"]", "", &["domains"]),
        ];
        for (input, want, dropped) in cases {
            let (file, got) = ProjectFile::from_toml(input).unwrap().for_worktree();
            assert_eq!(file, ProjectFile::from_toml(want).unwrap(), "{input}");
            assert_eq!(got, dropped, "{input}");
        }
    }

    fn php(s: &str) -> PhpVersion {
        s.parse().unwrap()
    }

    fn dom(s: &str) -> Domain {
        Domain::parse_subpart(s).unwrap()
    }

    fn header(n: &str, v: &str) -> ResponseHeader {
        ResponseHeader::new(n, v).unwrap()
    }

    fn rule(prefix: &str, url: &str) -> ProxyRule {
        ProxyRule::new(prefix, UpstreamTarget::from_url_str(url).unwrap()).unwrap()
    }

    fn labels(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    type ServiceCase = (
        &'static str,
        Vec<String>,
        Option<&'static str>,
        Vec<String>,
        bool,
        ServiceAction,
    );

    fn snapshot() -> SiteSnapshot {
        SiteSnapshot {
            name: "acme".to_owned(),
            php: php("8.4"),
            php_pinned: true,
            secure: true,
            domains_added: vec![dom("admin.acme")],
            apex_suppressed: false,
            headers: vec![header("X-Frame-Options", "DENY")],
            proxy_rules: vec![rule("/app", "http://127.0.0.1:3000")],
            node_pref: Some("22.11.0".to_owned()),
            processes: vec![],
            idle_timeout_override: None,
        }
    }

    fn file_for_snapshot() -> ProjectFile {
        ProjectFile {
            name: Some("acme".to_owned()),
            php: Some(php("8.4")),
            secure: Some(true),
            node: Some("22".to_owned()),
            domains: vec![dom("admin.acme")],
            headers: vec![header("x-frame-options", "DENY")],
            proxy_rules: vec![rule("/app", "http://127.0.0.1:3000")],
            ..ProjectFile::default()
        }
    }

    #[test]
    fn from_toml_rejects_invalid_input_naming_the_field() {
        let cases: &[(&str, Option<&str>)] = &[
            ("php = \"8\"", Some("php")),
            ("php = \"banana\"", Some("php")),
            ("name = \"---\"", Some("name")),
            ("node = \"latest\"", Some("node")),
            ("domains = [\"a..b\"]", Some("domains")),
            ("domains = [\"acme.*\"]", Some("domains")),
            ("[headers]\nX-A = \"1\"\nx-a = \"2\"", Some("headers")),
            ("[headers]\nHost = \"x\"", Some("headers")),
            (
                "[proxy_rules]\n\"app\" = \"http://127.0.0.1:3000\"",
                Some("proxy_rules"),
            ),
            ("[proxy_rules]\n\"/app\" = \"ftp://x\"", Some("proxy_rules")),
            (
                "[proxy_rules]\n\"/app\" = \"http://a:1\"\n\"/app/\" = \"http://b:1\"",
                Some("proxy_rules"),
            ),
            ("[services]\ncouchdb = \"3\"", Some("services")),
            ("[services]\nreverb = \"*\"", Some("services")),
            ("[services]\nmysql = \"\"", Some("services")),
            ("[services]\nmysql = \"8..4\"", Some("services")),
            ("extensions = [\"Zend OPcache\"]", Some("extensions")),
            ("extensions = [\"\"]", Some("extensions")),
            ("colour = \"blue\"", None),
            ("secure = \"yes\"", None),
            ("domains = \"acme\"", None),
            ("not toml at all", None),
        ];
        for (input, field) in cases {
            let err = ProjectFile::from_toml(input).unwrap_err();
            match (field, &err) {
                (Some(want), ProjectError::Invalid { field, .. }) => {
                    assert_eq!(field, want, "{input:?}");
                }
                (None, ProjectError::Parse(_)) => {}
                _ => panic!("{input:?} gave unexpected {err:?}"),
            }
        }
    }

    #[test]
    fn services_accept_mongodb() {
        let file = ProjectFile::from_toml("[services]\nmongodb = \"7\"").unwrap();
        assert_eq!(file.services.get("mongodb").map(String::as_str), Some("7"));
    }

    #[test]
    fn services_accept_clickhouse() {
        let file = ProjectFile::from_toml("[services]\nclickhouse = \"26.8\"").unwrap();
        assert_eq!(
            file.services.get("clickhouse").map(String::as_str),
            Some("26.8")
        );
    }

    #[test]
    fn services_accept_elasticsearch() {
        let file = ProjectFile::from_toml("[services]\nelasticsearch = \"9\"").unwrap();
        assert_eq!(
            file.services.get("elasticsearch").map(String::as_str),
            Some("9")
        );
    }

    #[test]
    fn unknown_key_error_names_the_key() {
        let err = ProjectFile::from_toml("colour = \"blue\"").unwrap_err();
        assert!(err.to_string().contains("colour"), "{err}");
    }

    #[test]
    fn from_toml_normalises_values() {
        let cases: &[(&str, &str)] = &[
            ("name = \"Acme\"", "name = \"acme\""),
            ("php = \"php8.3\"", "php = \"8.3\""),
            ("node = \" 22 \"", "node = \"22\""),
            (
                "domains = [\"b.acme\", \"A.acme\", \"b.acme\"]",
                "domains = [\"a.acme\", \"b.acme\"]",
            ),
            (
                "extensions = [\"redis\", \"Imagick\", \"Redis\"]",
                "extensions = [\"imagick\", \"redis\"]",
            ),
            (
                "[proxy_rules]\n\"/app/\" = \"http://localhost\"",
                "\"/app\" = \"http://localhost:80\"",
            ),
        ];
        for (input, want) in cases {
            let rendered = ProjectFile::from_toml(input).unwrap().to_toml();
            assert!(rendered.contains(want), "{input:?} rendered {rendered}");
        }
    }

    #[test]
    fn empty_file_is_default() {
        assert_eq!(ProjectFile::from_toml("").unwrap(), ProjectFile::default());
        assert_eq!(ProjectFile::default().to_toml(), HEADER_COMMENT);
    }

    #[test]
    fn render_quotes_awkward_keys_and_values() {
        let file = ProjectFile {
            headers: vec![header("X-Quote", "say \"hi\" \\ there")],
            ..ProjectFile::default()
        };
        let rendered = file.to_toml();
        assert!(
            rendered.contains(r#"X-Quote = "say \"hi\" \\ there""#),
            "{rendered}"
        );
        assert_eq!(ProjectFile::from_toml(&rendered).unwrap(), file);
    }

    #[test]
    fn validate_rejects_hand_built_invalid_values() {
        let cases: Vec<(ProjectFile, &str)> = vec![
            (
                ProjectFile {
                    name: Some("Acme".to_owned()),
                    ..ProjectFile::default()
                },
                "name",
            ),
            (
                ProjectFile {
                    node: Some("nope".to_owned()),
                    ..ProjectFile::default()
                },
                "node",
            ),
            (
                ProjectFile {
                    domains: vec![dom("a.acme"), dom("a.acme")],
                    ..ProjectFile::default()
                },
                "domains",
            ),
            (
                ProjectFile {
                    headers: vec![header("X-A", "1"), header("x-a", "2")],
                    ..ProjectFile::default()
                },
                "headers",
            ),
            (
                ProjectFile {
                    proxy_rules: vec![rule("/a", "http://x:1"), rule("/a", "http://y:1")],
                    ..ProjectFile::default()
                },
                "proxy_rules",
            ),
            (
                ProjectFile {
                    extensions: vec!["Redis".to_owned()],
                    ..ProjectFile::default()
                },
                "extensions",
            ),
        ];
        for (file, want) in cases {
            match file.validate() {
                Err(ProjectError::Invalid { field, .. }) => assert_eq!(field, want),
                other => panic!("{file:?} gave {other:?}"),
            }
        }
        file_for_snapshot().validate().unwrap();
    }

    #[test]
    fn plan_new_site_needs_every_step() {
        let steps = plan(&file_for_snapshot(), None, false);
        assert_eq!(steps.len(), 7);
        assert!(steps.iter().all(|s| s.needed), "{steps:?}");
        assert_eq!(
            steps[0].action,
            PlannedAction::Link {
                name: Some("acme".to_owned())
            }
        );
    }

    #[test]
    fn plan_identical_snapshot_needs_nothing() {
        let steps = plan(&file_for_snapshot(), Some(&snapshot()), true);
        assert_eq!(steps.len(), 7);
        assert!(steps.iter().all(|s| !s.needed), "{steps:?}");
    }

    #[test]
    fn plan_reports_each_difference() {
        let mut file = file_for_snapshot();
        file.php = Some(php("8.3"));
        file.secure = Some(false);
        file.domains = vec![dom("*.acme"), dom("acme"), dom("admin.acme")];
        file.headers = vec![header("X-FRAME-OPTIONS", "SAMEORIGIN")];
        file.proxy_rules = vec![
            rule("/app", "http://127.0.0.1:4000"),
            rule("/ws", "http://127.0.0.1:6001"),
        ];
        let got: Vec<(PlannedAction, bool)> = plan(&file, Some(&snapshot()), false)
            .into_iter()
            .map(|s| (s.action, s.needed))
            .collect();
        let want = vec![
            (
                PlannedAction::Link {
                    name: Some("acme".to_owned()),
                },
                false,
            ),
            (PlannedAction::Php(php("8.3")), true),
            (PlannedAction::Secure(false), true),
            (PlannedAction::Domain(dom("*.acme")), true),
            (PlannedAction::Domain(dom("acme")), false),
            (PlannedAction::Domain(dom("admin.acme")), false),
            (
                PlannedAction::Header(header("X-FRAME-OPTIONS", "SAMEORIGIN")),
                true,
            ),
            (
                PlannedAction::ProxyRule {
                    rule: rule("/app", "http://127.0.0.1:4000"),
                    update: true,
                },
                true,
            ),
            (
                PlannedAction::ProxyRule {
                    rule: rule("/ws", "http://127.0.0.1:6001"),
                    update: false,
                },
                true,
            ),
            (PlannedAction::Node("22".to_owned()), true),
        ];
        assert_eq!(got, want);
    }

    #[test]
    fn plan_apex_domain_respects_a_suppressed_apex() {
        let cases: &[(Option<bool>, bool)] =
            &[(None, false), (Some(false), false), (Some(true), true)];
        for (suppressed, want) in cases {
            let file = ProjectFile {
                name: Some("acme".to_owned()),
                domains: vec![dom("acme")],
                ..ProjectFile::default()
            };
            let snap = suppressed.map(|apex_suppressed| SiteSnapshot {
                apex_suppressed,
                ..snapshot()
            });
            let needed = plan(&file, snap.as_ref(), false)
                .into_iter()
                .find(|s| s.action == PlannedAction::Domain(dom("acme")))
                .map(|s| s.needed);
            assert_eq!(needed, Some(*want), "{suppressed:?}");
        }
    }

    #[test]
    fn plan_php_pins_an_unpinned_site_even_at_the_same_version() {
        let cases: &[(&str, bool, bool)] = &[
            ("8.4", true, false),
            ("8.4", false, true),
            ("8.3", true, true),
            ("8.3", false, true),
        ];
        for (declared, pinned, want) in cases {
            let file = ProjectFile {
                php: Some(php(declared)),
                ..ProjectFile::default()
            };
            let snap = SiteSnapshot {
                php_pinned: *pinned,
                ..snapshot()
            };
            let needed = plan(&file, Some(&snap), false)
                .into_iter()
                .find(|s| s.action == PlannedAction::Php(php(declared)))
                .map(|s| s.needed);
            assert_eq!(needed, Some(*want), "{declared} pinned={pinned}");
        }
    }

    #[test]
    fn plan_omits_undeclared_scalars() {
        let file = ProjectFile::default();
        let steps = plan(&file, Some(&snapshot()), false);
        assert_eq!(
            steps,
            vec![PlannedStep {
                action: PlannedAction::Link { name: None },
                needed: false
            }]
        );
    }

    #[test]
    fn service_prefix_matching() {
        let cases: &[(&str, &str, bool)] = &[
            ("8.4", "8.4.9", true),
            ("8.4", "8.40.1", false),
            ("8.4", "8.5.0", false),
            ("8", "8.0.2", true),
            ("8", "80.0.2", false),
            ("8.4.9", "8.4.9", true),
            ("8.4.9", "8.4", false),
            ("17", "17.10", true),
            ("*", "1.2.3", true),
            ("*", "anything", true),
            ("", "8.4.9", false),
        ];
        for (prefix, label, want) in cases {
            assert_eq!(
                service_prefix_matches(prefix, label),
                *want,
                "{prefix} {label}"
            );
        }
    }

    #[test]
    fn newest_matching_cases() {
        let installed = labels(&["7.2.4", "8.0.1", "8.0.10", "8.1.0"]);
        let cases: &[(&str, Option<&str>)] = &[
            ("7", Some("7.2.4")),
            ("8.0", Some("8.0.10")),
            ("8", Some("8.1.0")),
            ("*", Some("8.1.0")),
            ("9", None),
        ];
        for (prefix, want) in cases {
            assert_eq!(newest_matching(prefix, &installed), *want, "{prefix}");
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn service_action_matrix() {
        let available = labels(&["8.0.42", "8.4.2", "8.4.10", "9.1.0"]);
        let cases: Vec<ServiceCase> = vec![
            (
                "8.4",
                vec![],
                None,
                available.clone(),
                false,
                ServiceAction::Install("8.4.10".to_owned()),
            ),
            (
                "*",
                vec![],
                None,
                available.clone(),
                false,
                ServiceAction::Install("9.1.0".to_owned()),
            ),
            (
                "7",
                vec![],
                None,
                available.clone(),
                false,
                ServiceAction::Unavailable,
            ),
            (
                "8.4",
                vec![],
                None,
                vec![],
                false,
                ServiceAction::Unavailable,
            ),
            (
                "8.4",
                labels(&["8.4.2"]),
                None,
                available.clone(),
                true,
                ServiceAction::Satisfied { start: false },
            ),
            (
                "8",
                labels(&["8.4.2"]),
                None,
                available.clone(),
                false,
                ServiceAction::Satisfied { start: true },
            ),
            (
                "8.4",
                labels(&["8.0.42"]),
                None,
                available.clone(),
                false,
                ServiceAction::Mismatch,
            ),
            (
                "8.4",
                labels(&["8.0.42", "8.4.2"]),
                Some("8.0.42"),
                available.clone(),
                true,
                ServiceAction::Mismatch,
            ),
            (
                "8.4",
                labels(&["8.0.42", "8.4.2"]),
                Some("8.4.2"),
                available.clone(),
                false,
                ServiceAction::Satisfied { start: true },
            ),
            (
                "*",
                labels(&["8.0.42"]),
                Some("8.0.42"),
                available.clone(),
                true,
                ServiceAction::Satisfied { start: false },
            ),
            (
                "8.4",
                vec![],
                Some("8.0.42"),
                available.clone(),
                false,
                ServiceAction::Mismatch,
            ),
        ];
        for (prefix, installed, selected, avail, running, want) in cases {
            assert_eq!(
                service_action(prefix, &installed, selected, &avail, running),
                want,
                "{prefix} {installed:?} {selected:?}"
            );
        }
    }

    #[test]
    fn normalise_module_cases() {
        let cases: &[(&str, &str)] = &[
            ("Zend OPcache", "opcache"),
            ("redis", "redis"),
            ("  Imagick ", "imagick"),
            ("FFI", "ffi"),
            ("Xdebug", "xdebug"),
            ("zend_", "zend_"),
            ("pdo_mysql", "pdo_mysql"),
        ];
        for (input, want) in cases {
            assert_eq!(normalise_module(input), *want, "{input:?}");
        }
    }

    #[test]
    fn ends_with_tld_cases() {
        let cases: &[(&str, &str, bool)] = &[
            ("admin.acme.test", "test", true),
            ("*.acme.test", "test", true),
            ("admin.acme", "test", false),
            ("test", "test", false),
            ("acme.testing", "test", false),
            ("admin.acme.local", "test", false),
            ("admin.acme.test", "", false),
        ];
        for (domain, tld, want) in cases {
            let parsed = Domain::parse_subpart(domain).unwrap();
            assert_eq!(ends_with_tld(&parsed, tld), *want, "{domain} {tld}");
        }
    }

    #[test]
    fn validate_for_tld_rejects_a_domain_with_the_tld() {
        let ok = ProjectFile::from_toml("domains = [\"admin.acme\"]\n").unwrap();
        assert!(ok.validate_for_tld("test").is_ok());
        let bad = ProjectFile::from_toml("domains = [\"admin.acme.test\"]\n").unwrap();
        let err = bad.validate_for_tld("test").unwrap_err();
        assert!(
            matches!(&err, ProjectError::Invalid { field: "domains", reason } if reason.contains("admin.acme.test")),
            "{err:?}"
        );
        assert!(bad.validate_for_tld("local").is_ok());
    }

    #[test]
    fn validate_for_tld_rejects_a_domain_too_long_with_the_tld() {
        let label = "a".repeat(63);
        let base = format!("{label}.{label}.{label}");
        let cases: &[(usize, bool)] = &[(248, true), (249, false)];
        for (len, want_ok) in cases {
            let tail = "b".repeat(len - base.len() - 1);
            let sub = format!("{base}.{tail}");
            let file = ProjectFile {
                domains: vec![Domain::parse_subpart(&sub).unwrap()],
                ..ProjectFile::default()
            };
            let result = file.validate_for_tld("test");
            assert_eq!(result.is_ok(), *want_ok, "{len}: {result:?}");
            if let Err(err) = result {
                assert!(
                    matches!(
                        err,
                        ProjectError::Invalid {
                            field: "domains",
                            ..
                        }
                    ),
                    "{err:?}"
                );
            }
        }
    }

    #[test]
    fn extension_satisfied_cases() {
        let compiled: BTreeSet<String> = ["Core", "Zend OPcache", "redis"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let custom = labels(&["imagick"]);
        let cases: &[(&str, bool, bool)] = &[
            ("opcache", false, true),
            ("redis", false, true),
            ("imagick", false, true),
            ("xdebug", true, true),
            ("xdebug", false, false),
            ("swoole", true, false),
        ];
        for (name, xdebug_on, want) in cases {
            assert_eq!(
                extension_satisfied(name, &compiled, &custom, *xdebug_on),
                *want,
                "{name}"
            );
        }
    }

    fn proc(name: &str, command: &str) -> SiteProcess {
        SiteProcess::new(
            name,
            command,
            None,
            ProcessKind::Daemon,
            ProcessMode::OnRequest,
            None,
            StopSignal::Term,
            None,
        )
        .unwrap()
    }

    const PROCESSES_SRC: &str = "idle_timeout = 30\n\
        [[processes]]\n\
        name = \"migrate\"\n\
        command = \"php artisan migrate --force\"\n\
        kind = \"run\"\n\
        \n\
        [[processes]]\n\
        name = \"vite\"\n\
        command = \"npm run dev\"\n\
        cwd = \"frontend\"\n\
        ready = { tcp = 5173 }\n\
        stop_signal = \"SIGINT\"\n\
        stop_grace = 5\n\
        \n\
        [[processes]]\n\
        name = \"horizon\"\n\
        command = \"php artisan horizon\"\n\
        mode = \"always\"\n\
        ready = { file = \"storage/ready\" }\n\
        \n\
        [[processes]]\n\
        name = \"queue\"\n\
        command = \"php artisan queue:work\"\n\
        mode = \"manual\"\n\
        ready = { delay = 2 }\n";

    #[test]
    fn processes_round_trip_in_declaration_order() {
        let file = ProjectFile::from_toml(PROCESSES_SRC).unwrap();
        assert_eq!(file.idle_timeout, Some(30));
        let names: Vec<&str> = file.processes.iter().map(SiteProcess::name).collect();
        assert_eq!(names, vec!["migrate", "vite", "horizon", "queue"]);
        let vite = &file.processes[1];
        assert_eq!(vite.cwd(), Some("frontend"));
        assert_eq!(vite.readiness(), Some(&Readiness::Tcp(5173)));
        assert_eq!(vite.stop_signal(), StopSignal::Int);
        assert_eq!(vite.stop_grace_secs(), Some(5));
        assert_eq!(
            file.processes[2].readiness(),
            Some(&Readiness::File("storage/ready".to_owned()))
        );
        assert_eq!(file.processes[3].readiness(), Some(&Readiness::Delay(2)));
        let rendered = file.to_toml();
        assert!(rendered.contains("idle_timeout = 30\n"), "{rendered}");
        assert!(
            rendered.contains("ready = { tcp = 5173 }\nstop_signal = \"int\"\nstop_grace = 5\n"),
            "{rendered}"
        );
        assert_eq!(ProjectFile::from_toml(&rendered).unwrap(), file);
    }

    #[test]
    fn processes_render_after_services() {
        let file = ProjectFile {
            services: BTreeMap::from([("mysql".to_owned(), "8.4".to_owned())]),
            processes: vec![proc("vite", "npm run dev")],
            ..ProjectFile::default()
        };
        let rendered = file.to_toml();
        let services = rendered.find("[services]").unwrap();
        let processes = rendered.find("[[processes]]").unwrap();
        assert!(services < processes, "{rendered}");
        assert!(
            rendered.ends_with("\n[[processes]]\nname = \"vite\"\ncommand = \"npm run dev\"\n"),
            "{rendered}"
        );
    }

    #[test]
    fn processes_toml_is_none_without_processes() {
        assert_eq!(ProjectFile::default().processes_toml(), None);
        let file = ProjectFile {
            idle_timeout: Some(5),
            ..ProjectFile::default()
        };
        assert_eq!(file.processes_toml(), None);
    }

    #[test]
    fn processes_toml_ignores_key_order_and_explicit_defaults() {
        let a = "[[processes]]\nname = \"vite\"\ncommand = \"npm run dev\"\n";
        let b = "[[processes]]\ncommand = \"npm run dev\"\nkind = \"daemon\"\n\
                 mode = \"on_request\"\nstop_signal = \"TERM\"\nname = \"vite\"\n";
        let left = ProjectFile::from_toml(a).unwrap().processes_toml();
        let right = ProjectFile::from_toml(b).unwrap().processes_toml();
        assert!(left.is_some());
        assert_eq!(left, right);
    }

    #[test]
    fn processes_toml_changes_with_any_edit() {
        let base = ProjectFile::from_toml(PROCESSES_SRC).unwrap();
        let digest = base.processes_toml().unwrap();
        let edits: &[(&str, &str)] = &[
            ("npm run dev", "npm run dev -- --host"),
            ("name = \"vite\"", "name = \"vite2\""),
            ("cwd = \"frontend\"", "cwd = \"web\""),
            ("kind = \"run\"", "kind = \"daemon\""),
            ("mode = \"always\"", "mode = \"manual\""),
            ("tcp = 5173", "tcp = 5174"),
            ("storage/ready", "storage/up"),
            ("delay = 2", "delay = 3"),
            ("SIGINT", "QUIT"),
            ("stop_grace = 5", "stop_grace = 6"),
        ];
        for (from, to) in edits {
            let edited = ProjectFile::from_toml(&PROCESSES_SRC.replacen(from, to, 1)).unwrap();
            assert_ne!(edited.processes_toml().unwrap(), digest, "{from} -> {to}");
        }
        let mut reordered = base.clone();
        reordered.processes.swap(0, 1);
        assert_ne!(reordered.processes_toml().unwrap(), digest);
        let mut retimed = base;
        retimed.idle_timeout = Some(99);
        assert_eq!(retimed.processes_toml().unwrap(), digest);
    }

    #[test]
    fn from_toml_rejects_invalid_processes() {
        let cases: &[(&str, Option<&str>)] = &[
            ("idle_timeout = 0", Some("idle_timeout")),
            (
                "[[processes]]\nname = \"a\"\ncommand = \"x\"\n[[processes]]\nname = \"a\"\ncommand = \"y\"",
                Some("processes"),
            ),
            (
                "[[processes]]\nname = \"a\"\ncommand = \"npm\\trun dev\"",
                Some("processes"),
            ),
            (
                "[[processes]]\nname = \"a\"\ncommand = \"echo ok \\u202Erm -rf ~\"",
                Some("processes"),
            ),
            (
                "[[processes]]\nname = \"a\"\ncommand = \"echo\\u200Bhi\"",
                Some("processes"),
            ),
            (
                "[[processes]]\nname = \"a\"\ncommand = \"   \"",
                Some("processes"),
            ),
            (
                "[[processes]]\nname = \"Bad Name\"\ncommand = \"x\"",
                Some("processes"),
            ),
            (
                "[[processes]]\nname = \"a\"\ncommand = \"x\"\nkind = \"run\"\nready = { tcp = 1 }",
                Some("processes"),
            ),
            (
                "[[processes]]\nname = \"a\"\ncommand = \"x\"\ncwd = \"../up\"",
                Some("processes"),
            ),
            (
                "[[processes]]\nname = \"a\"\ncommand = \"x\"\nstop_signal = \"HUP\"",
                Some("processes"),
            ),
            (
                "[[processes]]\nname = \"a\"\ncommand = \"x\"\nenv = \"y\"",
                None,
            ),
            ("wake_on_shared = false", None),
        ];
        for (input, field) in cases {
            let err = ProjectFile::from_toml(input).unwrap_err();
            match (field, &err) {
                (Some(want), ProjectError::Invalid { field, .. }) => {
                    assert_eq!(field, want, "{input:?}");
                }
                (None, ProjectError::Parse(_)) => {}
                _ => panic!("{input:?} gave unexpected {err:?}"),
            }
        }
    }

    #[test]
    fn validate_rejects_hand_built_process_errors() {
        let cases: Vec<(ProjectFile, &str)> = vec![
            (
                ProjectFile {
                    idle_timeout: Some(0),
                    ..ProjectFile::default()
                },
                "idle_timeout",
            ),
            (
                ProjectFile {
                    processes: vec![proc("a", "x"), proc("a", "y")],
                    ..ProjectFile::default()
                },
                "processes",
            ),
        ];
        for (file, want) in cases {
            match file.validate() {
                Err(ProjectError::Invalid { field, .. }) => assert_eq!(field, want),
                other => panic!("{file:?} gave {other:?}"),
            }
        }
    }

    #[test]
    fn from_snapshot_keeps_processes_and_takes_the_idle_timeout() {
        for site_override in [Some(5), None] {
            let mut snap = snapshot();
            snap.processes = vec![proc("other", "echo")];
            snap.idle_timeout_override = site_override;
            for declared in [Some(30), None] {
                let existing = ProjectFile {
                    idle_timeout: declared,
                    processes: vec![proc("vite", "npm run dev")],
                    ..ProjectFile::default()
                };
                let file = ProjectFile::from_snapshot(&snap, Some(&existing), false);
                assert_eq!(file.processes, existing.processes);
                assert_eq!(file.idle_timeout, site_override, "declared {declared:?}");
            }
            let fresh = ProjectFile::from_snapshot(&snap, None, false);
            assert!(fresh.processes.is_empty());
            assert_eq!(fresh.idle_timeout, site_override);
        }
    }

    #[test]
    fn plan_processes_and_idle_timeout() {
        let file = ProjectFile {
            idle_timeout: Some(30),
            processes: vec![
                proc("same", "npm run dev"),
                proc("changed", "php artisan horizon"),
                proc("new", "php artisan queue:work"),
            ],
            ..ProjectFile::default()
        };
        let mut snap = snapshot();
        snap.processes = vec![
            proc("changed", "php artisan old"),
            proc("same", "npm run dev"),
        ];
        let got: Vec<(PlannedAction, bool)> = plan(&file, Some(&snap), false)
            .into_iter()
            .skip(1)
            .map(|s| (s.action, s.needed))
            .collect();
        let want = vec![
            (
                PlannedAction::Process {
                    process: proc("same", "npm run dev"),
                    update: false,
                },
                false,
            ),
            (
                PlannedAction::Process {
                    process: proc("changed", "php artisan horizon"),
                    update: true,
                },
                true,
            ),
            (
                PlannedAction::Process {
                    process: proc("new", "php artisan queue:work"),
                    update: false,
                },
                true,
            ),
            (PlannedAction::IdleTimeout(30), true),
        ];
        assert_eq!(got, want);

        snap.idle_timeout_override = Some(30);
        let idle = plan(&file, Some(&snap), false)
            .into_iter()
            .find(|s| s.action == PlannedAction::IdleTimeout(30))
            .map(|s| s.needed);
        assert_eq!(idle, Some(false));
        let new_site = plan(&file, None, false);
        assert!(new_site.iter().all(|s| s.needed), "{new_site:?}");
    }

    #[test]
    fn from_snapshot_keeps_matching_node_selector() {
        let existing = file_for_snapshot();
        let cases: &[(Option<&ProjectFile>, bool, Option<&str>)] = &[
            (Some(&existing), true, Some("22")),
            (Some(&existing), false, Some("22.11.0")),
            (None, true, Some("22.11.0")),
            (None, false, Some("22.11.0")),
        ];
        for (existing, matches, want) in cases {
            let file = ProjectFile::from_snapshot(&snapshot(), *existing, *matches);
            assert_eq!(file.node.as_deref(), *want, "{matches}");
        }
    }

    #[test]
    fn from_snapshot_replaces_site_state_and_keeps_the_rest() {
        let existing = ProjectFile {
            name: Some("declared".to_owned()),
            php: Some(php("8.1")),
            domains: vec![dom("old.acme")],
            extensions: vec!["redis".to_owned()],
            services: BTreeMap::from([("mysql".to_owned(), "8.4".to_owned())]),
            worktrees: WorktreeSettings {
                include: vec!["auth.json".to_owned()],
                ..WorktreeSettings::default()
            },
            ..ProjectFile::default()
        };
        let mut snap = snapshot();
        snap.domains_added.push(dom("acme"));
        snap.node_pref = None;
        let file = ProjectFile::from_snapshot(&snap, Some(&existing), false);
        assert_eq!(file.name.as_deref(), Some("declared"));
        assert_eq!(file.php, Some(php("8.4")));
        assert_eq!(file.secure, Some(true));
        assert_eq!(file.domains, vec![dom("admin.acme")]);
        assert_eq!(file.headers, snap.headers);
        assert_eq!(file.proxy_rules, snap.proxy_rules);
        assert_eq!(file.extensions, existing.extensions);
        assert_eq!(file.services, existing.services);
        assert_eq!(file.worktrees, existing.worktrees);
        assert_eq!(file.node, None);

        let fresh = ProjectFile::from_snapshot(&snap, None, false);
        assert_eq!(fresh.name.as_deref(), Some("acme"));
        assert!(fresh.services.is_empty());
    }
}
