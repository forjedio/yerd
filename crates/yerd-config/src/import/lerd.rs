//! Lerd: the committed `.lerd.yaml` with its `.lerd.local.yaml` overlay, the
//! `.php-version` pin, and Lerd's machine registry (`config.yaml` and
//! `sites.yaml`).
//!
//! `sites.yaml` always holds resolved values, so a PHP or Node version equal
//! to Lerd's global default and `secured: false` are not treated as choices.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

use super::{
    add_domain, add_service, apply_node, finish, imported_process, normalise_php, parse_yaml,
    process_slug, read_text, report_keys, unknown_yaml_keys, Ctx, FolderInputs, ParkedListing,
    Scalar, Translation, Unmapped, UnmappedReason, COMMITTED_MAX_BYTES, LERD_LOCAL_YAML, LERD_YAML,
    PHP_VERSION_FILE, REGISTRY_MAX_BYTES,
};
use crate::error::ImportError;
use crate::ProjectFile;

const DEFAULT_TLD: &str = "test";
const DEFAULT_PHP: &str = "8.5";
const DEFAULT_NODE: &str = "22";

#[derive(Debug, Default, Deserialize)]
struct GlobalWire {
    #[serde(default)]
    dns: DnsWire,
    parked_directories: Option<Vec<String>>,
    #[serde(default)]
    php: DefaultWire,
    #[serde(default)]
    node: DefaultWire,
}

#[derive(Debug, Default, Deserialize)]
struct DnsWire {
    tld: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct DefaultWire {
    default_version: Option<Scalar>,
}

/// Lerd's `config.yaml`, reduced to what the import needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalConfig {
    /// Lerd's TLD.
    pub tld: String,
    /// `parked_directories`, or `None` when the key is absent.
    pub parked_directories: Option<Vec<String>>,
    /// Lerd's default PHP version.
    pub php_default: String,
    /// Lerd's default Node version.
    pub node_default: String,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self {
            tld: DEFAULT_TLD.to_owned(),
            parked_directories: None,
            php_default: DEFAULT_PHP.to_owned(),
            node_default: DEFAULT_NODE.to_owned(),
        }
    }
}

impl GlobalConfig {
    /// Parses `config.yaml`. Unknown keys are ignored.
    ///
    /// # Errors
    /// When the file is too large or does not parse.
    pub fn parse(bytes: &[u8]) -> Result<Self, ImportError> {
        let wire: GlobalWire = parse_yaml("config.yaml", bytes, REGISTRY_MAX_BYTES)?;
        let text = |s: Option<Scalar>, default: &str| {
            s.map(|v| v.text())
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| default.to_owned())
        };
        Ok(Self {
            tld: wire
                .dns
                .tld
                .filter(|t| !t.trim().is_empty())
                .unwrap_or_else(|| DEFAULT_TLD.to_owned())
                .to_ascii_lowercase(),
            parked_directories: wire.parked_directories,
            php_default: text(wire.php.default_version, DEFAULT_PHP),
            node_default: text(wire.node.default_version, DEFAULT_NODE),
        })
    }

    /// The parked roots with `~/` expanded, and whether Lerd's default
    /// `$HOME/Lerd` was used because the key is absent.
    #[must_use]
    pub fn parked_roots(&self, home: &Path) -> (Vec<PathBuf>, bool) {
        match &self.parked_directories {
            Some(dirs) => (dirs.iter().map(|d| expand_home(d, home)).collect(), false),
            None => (vec![home.join("Lerd")], true),
        }
    }
}

fn expand_home(raw: &str, home: &Path) -> PathBuf {
    match raw.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None if raw == "~" => home.to_path_buf(),
        None => PathBuf::from(raw),
    }
}

#[derive(Debug, Default, Deserialize)]
struct SitesWire {
    #[serde(default)]
    sites: Vec<SiteWire>,
}

#[derive(Debug, Default, Deserialize)]
struct SiteWire {
    #[serde(default)]
    name: String,
    domain: Option<String>,
    #[serde(default)]
    domains: Vec<String>,
    #[serde(default)]
    path: String,
    php_version: Option<Scalar>,
    node_version: Option<Scalar>,
    #[serde(default)]
    secured: bool,
    #[serde(default)]
    ignored: bool,
    runtime: Option<String>,
    container_port: Option<u32>,
    host_port: Option<u32>,
    host_command: Option<String>,
}

/// One `sites.yaml` entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SiteEntry {
    /// The site name.
    pub name: String,
    /// FQDNs, the first being the primary.
    pub domains: Vec<String>,
    /// The project path as written.
    pub path: PathBuf,
    /// The resolved PHP version.
    pub php_version: String,
    /// The resolved Node version.
    pub node_version: String,
    /// Whether the site is served over HTTPS.
    pub secured: bool,
    /// Runtime settings Yerd does not offer, as `(setting, value)`.
    pub runtime: Vec<(String, String)>,
    /// `path` canonicalised by the gatherer; `None` when the folder is gone.
    pub canonical_path: Option<PathBuf>,
    /// Whether `path`'s own last component is a symlink, as the gatherer
    /// found it.
    pub raw_is_link: bool,
    /// `path`'s parent canonicalised by the gatherer.
    pub canonical_parent: Option<PathBuf>,
}

impl SiteEntry {
    /// Whether the entry's own path is named like `dir`'s folder.
    #[must_use]
    pub fn named_like(&self, dir: &Path) -> bool {
        self.path
            .file_name()
            .is_some_and(|f| super::is_folder_name(dir, &f.to_string_lossy()))
    }

    /// The last component of the entry's own path, as written.
    #[must_use]
    pub fn raw_name(&self) -> Option<String> {
        self.path
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
    }

    /// Whether the entry is an alias of `dir`: its own path is a symlink
    /// directly in a parked root, to a folder the parked scan serves under
    /// its own name.
    #[must_use]
    pub fn is_alias(&self, parked: Option<&ParkedListing>, dir: &Path) -> bool {
        self.is_parked(parked) && parked.is_some_and(|p| p.is_alias(self.raw_is_link, dir))
    }

    /// Sort key among several entries for one folder: a real path before a
    /// symlink, then an entry named like the folder, then one whose path is,
    /// then the smallest name.
    fn rank(&self, dir: &Path) -> (bool, bool, bool, &str) {
        (
            self.raw_is_link,
            !super::is_folder_name(dir, &self.name),
            !self.named_like(dir),
            self.name.as_str(),
        )
    }

    /// Whether the entry is for `dir`: by canonical path, else by the raw path.
    #[must_use]
    pub fn is_for(&self, dir: &Path) -> bool {
        match &self.canonical_path {
            Some(c) => c == dir,
            None => self.path == dir,
        }
    }

    /// Whether Lerd parks the entry: its raw path's parent is a parked root.
    #[must_use]
    pub fn is_parked(&self, parked: Option<&ParkedListing>) -> bool {
        match (&self.canonical_parent, parked) {
            (Some(parent), Some(p)) => p.roots.contains(parent),
            _ => false,
        }
    }
}

/// Lerd's parsed registry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Registry {
    /// `config.yaml`.
    pub global: GlobalConfig,
    /// `sites.yaml` entries, ignored ones skipped.
    pub sites: Vec<SiteEntry>,
}

impl Registry {
    /// Parses `config.yaml` and `sites.yaml`; a missing file uses defaults.
    ///
    /// # Errors
    /// When either file is too large or does not parse.
    pub fn parse(
        config_yaml: Option<&[u8]>,
        sites_yaml: Option<&[u8]>,
    ) -> Result<Self, ImportError> {
        let global = config_yaml
            .map(GlobalConfig::parse)
            .transpose()?
            .unwrap_or_default();
        let wire: SitesWire = match sites_yaml {
            Some(bytes) => parse_yaml("sites.yaml", bytes, REGISTRY_MAX_BYTES)?,
            None => SitesWire::default(),
        };
        let sites = wire
            .sites
            .into_iter()
            .filter(|s| !s.ignored)
            .map(|s| {
                let mut domains = s.domains;
                if domains.is_empty() {
                    domains.extend(s.domain.filter(|d| !d.trim().is_empty()));
                }
                let mut runtime = Vec::new();
                if let Some(r) = s.runtime.filter(|r| !r.trim().is_empty()) {
                    runtime.push(("runtime".to_owned(), r));
                }
                for (key, port) in [
                    ("container_port", s.container_port),
                    ("host_port", s.host_port),
                ] {
                    if let Some(p) = port.filter(|p| *p != 0) {
                        runtime.push((key.to_owned(), p.to_string()));
                    }
                }
                if let Some(c) = s.host_command.filter(|c| !c.trim().is_empty()) {
                    runtime.push(("host_command".to_owned(), c));
                }
                SiteEntry {
                    name: s.name,
                    domains,
                    path: PathBuf::from(s.path),
                    php_version: s.php_version.map(|v| v.text()).unwrap_or_default(),
                    node_version: s.node_version.map(|v| v.text()).unwrap_or_default(),
                    secured: s.secured,
                    runtime,
                    canonical_path: None,
                    canonical_parent: None,
                    raw_is_link: false,
                }
            })
            .collect();
        Ok(Self { global, sites })
    }

    /// The entry for `dir`. Aliases of a folder the parked scan serves are
    /// skipped; among the rest the order is fixed (see `SiteEntry::rank`),
    /// never registry order.
    #[must_use]
    pub fn entry_for(&self, dir: &Path, parked: Option<&ParkedListing>) -> Option<&SiteEntry> {
        self.sites
            .iter()
            .filter(|s| s.is_for(dir) && !s.is_alias(parked, dir))
            .min_by(|a, b| a.rank(dir).cmp(&b.rank(dir)))
    }
}

/// One of `.lerd.yaml` or `.lerd.local.yaml`, read straight from YAML (no
/// `serde_json::Value` in between) so versions keep the text they were
/// written with. `None` means the key is absent, for the overlay.
#[derive(Debug, Default, Deserialize)]
struct ProjectLayer {
    domains: Option<Vec<String>>,
    php_version: Option<Scalar>,
    node_version: Option<Scalar>,
    framework: Option<String>,
    public_dir: Option<String>,
    secured: Option<bool>,
    services: Option<Vec<ServiceWire>>,
    workers: Option<Vec<String>>,
    custom_workers: Option<BTreeMap<String, WorkerWire>>,
    proxy: Option<Value>,
    container: Option<Value>,
    runtime: Option<String>,
    db: Option<Value>,
}

const PROJECT_KEYS: [&str; 13] = [
    "domains",
    "php_version",
    "node_version",
    "framework",
    "public_dir",
    "secured",
    "services",
    "workers",
    "custom_workers",
    "proxy",
    "container",
    "runtime",
    "db",
];

#[derive(Debug, Default)]
struct ProjectWire {
    domains: Vec<String>,
    php_version: Option<Scalar>,
    node_version: Option<Scalar>,
    framework: Option<String>,
    public_dir: Option<String>,
    secured: Option<bool>,
    services: Vec<ServiceWire>,
    workers: Vec<String>,
    custom_workers: BTreeMap<String, WorkerWire>,
    proxy: Option<Value>,
    container: Option<Value>,
    runtime: Option<String>,
    db: Option<Value>,
    rest: Vec<String>,
}

/// A `services` entry: a bare name, or a map of names to a preset reference
/// or an inline custom definition.
#[derive(Debug)]
enum ServiceWire {
    Name(String),
    Entry(BTreeMap<String, ServiceBody>),
}

/// A service body: `preset` and `version` are read, anything else only marks
/// an inline custom definition.
#[derive(Debug, Default)]
struct ServiceBody {
    preset: Option<String>,
    version: Option<Scalar>,
}

struct ServiceVisitor;

impl<'de> serde::de::Visitor<'de> for ServiceVisitor {
    type Value = ServiceWire;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a service name or a map of services")
    }

    fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<ServiceWire, E> {
        Ok(ServiceWire::Name(v.to_owned()))
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<ServiceWire, A::Error> {
        let mut entries = BTreeMap::new();
        while let Some((name, body)) = map.next_entry::<String, ServiceBody>()? {
            entries.insert(name, body);
        }
        Ok(ServiceWire::Entry(entries))
    }
}

impl<'de> Deserialize<'de> for ServiceWire {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ServiceVisitor)
    }
}

struct ServiceBodyVisitor;

impl<'de> serde::de::Visitor<'de> for ServiceBodyVisitor {
    type Value = ServiceBody;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a service definition")
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<ServiceBody, A::Error> {
        let mut body = ServiceBody::default();
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "preset" => body.preset = map.next_value()?,
                "version" => body.version = map.next_value()?,
                _ => {
                    map.next_value::<serde::de::IgnoredAny>()?;
                }
            }
        }
        Ok(body)
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<ServiceBody, E> {
        Ok(ServiceBody::default())
    }

    fn visit_str<E: serde::de::Error>(self, _: &str) -> Result<ServiceBody, E> {
        Ok(ServiceBody::default())
    }

    fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<ServiceBody, E> {
        Ok(ServiceBody::default())
    }

    fn visit_i64<E: serde::de::Error>(self, _: i64) -> Result<ServiceBody, E> {
        Ok(ServiceBody::default())
    }

    fn visit_u64<E: serde::de::Error>(self, _: u64) -> Result<ServiceBody, E> {
        Ok(ServiceBody::default())
    }

    fn visit_f64<E: serde::de::Error>(self, _: f64) -> Result<ServiceBody, E> {
        Ok(ServiceBody::default())
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<ServiceBody, A::Error> {
        while seq.next_element::<serde::de::IgnoredAny>()?.is_some() {}
        Ok(ServiceBody::default())
    }
}

impl<'de> Deserialize<'de> for ServiceBody {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ServiceBodyVisitor)
    }
}

#[derive(Debug, Default, Deserialize)]
struct WorkerWire {
    command: Option<String>,
    #[serde(flatten)]
    rest: BTreeMap<String, Value>,
}

/// Merges two JSON-ish values per key: maps merge, anything else replaces.
fn merge_value(base: Option<Value>, local: Option<Value>) -> Option<Value> {
    match (base, local) {
        (Some(Value::Object(mut b)), Some(Value::Object(l))) => {
            b.extend(l);
            Some(Value::Object(b))
        }
        (base, None) => base,
        (_, local) => local,
    }
}

/// Applies the `.lerd.local.yaml` layer: per top-level key, maps merge and
/// anything else (lists included) replaces.
fn overlay(base: ProjectLayer, local: ProjectLayer) -> ProjectLayer {
    let custom_workers = match (base.custom_workers, local.custom_workers) {
        (Some(mut b), Some(l)) => {
            b.extend(l);
            Some(b)
        }
        (b, l) => l.or(b),
    };
    ProjectLayer {
        domains: local.domains.or(base.domains),
        php_version: local.php_version.or(base.php_version),
        node_version: local.node_version.or(base.node_version),
        framework: local.framework.or(base.framework),
        public_dir: local.public_dir.or(base.public_dir),
        secured: local.secured.or(base.secured),
        services: local.services.or(base.services),
        workers: local.workers.or(base.workers),
        custom_workers,
        proxy: merge_value(base.proxy, local.proxy),
        container: merge_value(base.container, local.container),
        runtime: local.runtime.or(base.runtime),
        db: merge_value(base.db, local.db),
    }
}

fn read_layer(
    inputs: &FolderInputs,
    name: &str,
    unmapped: &mut Vec<Unmapped>,
) -> Option<ProjectLayer> {
    let bytes = match inputs.files.get(name)? {
        Ok(b) => b,
        Err(message) => {
            unmapped.push(Unmapped::unreadable(name, message));
            return None;
        }
    };
    match parse_yaml::<Option<ProjectLayer>>(name, bytes, COMMITTED_MAX_BYTES) {
        Ok(layer) => Some(layer.unwrap_or_default()),
        Err(e) => {
            unmapped.push(Unmapped::unreadable(name, &e));
            None
        }
    }
}

fn project(inputs: &FolderInputs, unmapped: &mut Vec<Unmapped>) -> Option<ProjectWire> {
    let base = read_layer(inputs, LERD_YAML, unmapped);
    let local = read_layer(inputs, LERD_LOCAL_YAML, unmapped);
    let merged = match (base, local) {
        (None, None) => return None,
        (Some(b), None) => b,
        (None, Some(l)) => l,
        (Some(b), Some(l)) => overlay(b, l),
    };
    let mut rest = unknown_yaml_keys(inputs, LERD_YAML, &PROJECT_KEYS);
    for key in unknown_yaml_keys(inputs, LERD_LOCAL_YAML, &PROJECT_KEYS) {
        if !rest.contains(&key) {
            rest.push(key);
        }
    }
    rest.sort();
    Some(ProjectWire {
        domains: merged.domains.unwrap_or_default(),
        php_version: merged.php_version,
        node_version: merged.node_version,
        framework: merged.framework,
        public_dir: merged.public_dir,
        secured: merged.secured,
        services: merged.services.unwrap_or_default(),
        workers: merged.workers.unwrap_or_default(),
        custom_workers: merged.custom_workers.unwrap_or_default(),
        proxy: merged.proxy,
        container: merged.container,
        runtime: merged.runtime,
        db: merged.db,
        rest,
    })
}

fn laravel_worker(name: &str) -> Option<&'static str> {
    match name {
        "queue" => Some("php artisan queue:work --queue=default --tries=3 --timeout=60"),
        "schedule" => Some("php artisan schedule:work"),
        "horizon" => Some("php artisan horizon"),
        _ => None,
    }
}

fn value_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn add_services(file: &mut ProjectFile, unmapped: &mut Vec<Unmapped>, services: &[ServiceWire]) {
    for service in services {
        match service {
            ServiceWire::Name(name) => add_service(file, unmapped, "services", name, None),
            ServiceWire::Entry(map) => {
                for (name, body) in map {
                    match body.preset.as_deref() {
                        Some(preset) => {
                            let version = body.version.as_ref().map(Scalar::text);
                            let engine = if preset.is_empty() {
                                name.as_str()
                            } else {
                                preset
                            };
                            add_service(file, unmapped, "services", engine, version.as_deref());
                        }
                        None => unmapped.push(Unmapped::new(
                            "services",
                            name.clone(),
                            UnmappedReason::ServiceUnsupported,
                        )),
                    }
                }
            }
        }
    }
}

fn add_workers(file: &mut ProjectFile, unmapped: &mut Vec<Unmapped>, project: &ProjectWire) {
    let laravel = project
        .framework
        .as_deref()
        .is_some_and(|f| f.eq_ignore_ascii_case("laravel"));
    for worker in &project.workers {
        match laravel_worker(worker).filter(|_| laravel) {
            Some(command) => match imported_process(worker, command, None) {
                Ok(p) => file.processes.push(p),
                Err(_) => unmapped.push(Unmapped::new(
                    "workers",
                    worker.clone(),
                    UnmappedReason::InvalidValue,
                )),
            },
            None => unmapped.push(Unmapped::new(
                "workers",
                worker.clone(),
                UnmappedReason::RuntimeUnsupported,
            )),
        }
    }
    for (key, worker) in &project.custom_workers {
        let setting = format!("custom_workers.{key}");
        match worker.command.as_deref() {
            Some(command) => match imported_process(&process_slug(key), command, None) {
                Ok(p) => file.processes.push(p),
                Err(_) => unmapped.push(Unmapped::new(
                    &setting,
                    command,
                    UnmappedReason::UnsafeValue,
                )),
            },
            None => unmapped.push(Unmapped::new(&setting, "", UnmappedReason::InvalidValue)),
        }
        for (field, value) in worker.rest.iter().filter(|(f, _)| f.as_str() != "label") {
            unmapped.push(Unmapped::new(
                format!("{setting}.{field}"),
                value_text(value),
                UnmappedReason::ProcessFieldIgnored,
            ));
        }
    }
}

fn not_default(value: &str, default: &str) -> Option<String> {
    let v = value.trim();
    (!v.is_empty() && v != default.trim()).then(|| v.to_owned())
}

fn apply_entry(entry: &SiteEntry, tld: &str, file: &mut ProjectFile, unmapped: &mut Vec<Unmapped>) {
    let mut domains = entry.domains.iter();
    if let Some(primary) = domains.next() {
        let label = primary
            .to_ascii_lowercase()
            .trim_end_matches('.')
            .strip_suffix(&format!(".{tld}"))
            .map(str::to_owned);
        if label.as_deref() != Some(entry.name.as_str()) {
            unmapped.push(Unmapped::new(
                "domains",
                primary.clone(),
                UnmappedReason::NotInProjectFile,
            ));
            add_domain(file, unmapped, "domains", primary, tld);
        }
    }
    for domain in domains {
        add_domain(file, unmapped, "domains", domain, tld);
    }
    for (setting, value) in &entry.runtime {
        unmapped.push(Unmapped::new(
            setting,
            value,
            UnmappedReason::RuntimeUnsupported,
        ));
    }
}

fn project_notes(project: &ProjectWire, unmapped: &mut Vec<Unmapped>) {
    if let Some(dir) = project.public_dir.as_ref().filter(|d| !d.is_empty()) {
        unmapped.push(Unmapped::new(
            "public_dir",
            dir,
            UnmappedReason::NotInProjectFile,
        ));
    }
    for (setting, value) in [
        ("runtime", project.runtime.clone().map(Value::String)),
        ("container", project.container.clone()),
        ("proxy", project.proxy.clone()),
    ] {
        if let Some(v) = value.filter(|v| !v.is_null()) {
            unmapped.push(Unmapped::new(
                setting,
                value_text(&v),
                UnmappedReason::RuntimeUnsupported,
            ));
        }
    }
    if let Some(db) = project.db.as_ref().filter(|v| !v.is_null()) {
        unmapped.push(Unmapped::new(
            "db",
            value_text(db),
            UnmappedReason::DatabaseNotCreated,
        ));
    }
    report_keys(project.rest.iter(), unmapped);
}

/// Translates one folder.
#[must_use]
pub fn translate(
    dir: &Path,
    inputs: &FolderInputs,
    registry: Option<&Registry>,
    parked: Option<&ParkedListing>,
    ctx: &Ctx<'_>,
) -> Translation {
    let mut file = ProjectFile::default();
    let mut unmapped = Vec::new();
    let global = registry.map(|r| r.global.clone()).unwrap_or_default();
    let entry = registry.and_then(|r| r.entry_for(dir, parked));
    let project = project(inputs, &mut unmapped);
    if entry.is_none() && project.is_none() {
        return finish(file, unmapped, ctx);
    }
    let pin = read_text(inputs, PHP_VERSION_FILE, &mut unmapped)
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty());
    let project = project.unwrap_or_default();

    if let Some(entry) = entry {
        file.name = Some(entry.name.clone());
    }
    let php = project
        .php_version
        .as_ref()
        .map(|v| ("php_version", v.text()))
        .or_else(|| pin.map(|p| (PHP_VERSION_FILE, p)))
        .or_else(|| {
            entry
                .and_then(|e| not_default(&e.php_version, &global.php_default))
                .map(|v| ("php_version", v))
        });
    if let Some((setting, value)) = php {
        match normalise_php(&value) {
            Some(v) => file.php = Some(v),
            None => unmapped.push(Unmapped::new(setting, value, UnmappedReason::InvalidValue)),
        }
    }
    let node = project
        .node_version
        .as_ref()
        .map(Scalar::text)
        .or_else(|| entry.and_then(|e| not_default(&e.node_version, &global.node_default)));
    apply_node(
        &mut file,
        &mut unmapped,
        "node_version",
        node,
        inputs.node_pin.as_deref(),
    );
    file.secure = project
        .secured
        .or_else(|| entry.is_some_and(|e| e.secured).then_some(true));
    if let Some(entry) = entry {
        apply_entry(entry, &global.tld, &mut file, &mut unmapped);
    }
    for domain in &project.domains {
        add_domain(&mut file, &mut unmapped, "domains", domain, &global.tld);
    }
    add_services(&mut file, &mut unmapped, &project.services);
    add_workers(&mut file, &mut unmapped, &project);
    project_notes(&project, &mut unmapped);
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
