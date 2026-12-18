//! Pure readers that turn another tool's per-site settings (Laravel Herd,
//! Laravel Valet, Lerd, Flock, `EnvKit`) into a `.yerd.toml` [`ProjectFile`], plus a note for every
//! setting that has no place in it.
//!
//! Nothing here touches the filesystem: the daemon gathers the bytes of the
//! files and registries through `yerd_platform::ImportFs` and passes them in.
//! Every parse is size-capped and, for YAML, bounded by a parser budget, so a
//! hostile file cannot exhaust memory or time. Nothing read is ever executed:
//! processes only ever become `[[processes]]` entries, which the apply job runs
//! only after the user trusts their exact commands.

pub mod bulk;
pub mod envkit;
pub mod flock;
pub mod herd;
pub mod lerd;
pub mod valet;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::de::DeserializeOwned;
use serde::Deserialize;
use yerd_core::site_process::{ProcessKind, ProcessMode, SiteProcess, StopSignal, MAX_NAME_LEN};
use yerd_core::{normalize_site_name, Domain, PhpVersion};

use crate::error::{ImportError, ProjectError};
use crate::project::ends_with_tld;
use crate::{ProjectFile, ANY_SERVICE_VERSION, PROJECT_FILE_MAX_BYTES};

/// A tool whose settings can be imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tool {
    /// Laravel Herd (macOS).
    Herd,
    /// Laravel Valet (macOS).
    Valet,
    /// Lerd.
    Lerd,
    /// Flock.
    Flock,
    /// `EnvKit` (project files only).
    Envkit,
}

impl Tool {
    /// Every tool, in the fixed order used for detection and display.
    pub const ALL: [Tool; 5] = [
        Tool::Herd,
        Tool::Valet,
        Tool::Lerd,
        Tool::Flock,
        Tool::Envkit,
    ];

    /// Whether the tool keeps a machine-wide site registry the bulk import
    /// can read. `EnvKit`'s registry is out of scope.
    #[must_use]
    pub fn has_registry(self) -> bool {
        !matches!(self, Tool::Envkit)
    }
}

/// Cap on a committed project file (`herd.yml`, `.lerd.yaml`, ...).
pub const COMMITTED_MAX_BYTES: u64 = PROJECT_FILE_MAX_BYTES;
/// Cap on a machine registry file (`sites.yaml`, `config.json`, `config.yaml`).
pub const REGISTRY_MAX_BYTES: u64 = 1024 * 1024;
/// How much of each Herd or Valet `Nginx/*` file is classified. The gatherer
/// reads one byte more, so a longer file is known to be cut short and is
/// never taken for a proxy (its `fastcgi_pass` could lie past the cut).
pub const NGINX_HEAD_BYTES: u64 = 8 * 1024;
/// Cap on the entries read from one directory listing.
pub const MAX_DIR_ENTRIES: usize = 5000;
/// How many parent folders are searched for `.flockrc`.
pub const MAX_ANCESTORS: usize = 32;

/// Herd's committed manifest.
pub const HERD_YML: &str = "herd.yml";
/// Valet's per-project settings.
pub const VALETRC: &str = ".valetrc";
/// Valet's per-project PHP pin.
pub const VALETPHPRC: &str = ".valetphprc";
/// A project's custom Valet driver.
pub const LOCAL_VALET_DRIVER: &str = "LocalValetDriver.php";
/// Lerd's committed project file.
pub const LERD_YAML: &str = ".lerd.yaml";
/// Lerd's personal overlay.
pub const LERD_LOCAL_YAML: &str = ".lerd.local.yaml";
/// The PHP pin file Lerd reads.
pub const PHP_VERSION_FILE: &str = ".php-version";
/// `EnvKit`'s committed project file.
pub const ENVKIT_JSON: &str = "envkit.json";
/// `EnvKit`'s personal overlay.
pub const ENVKIT_LOCAL_JSON: &str = "envkit.local.json";
/// Flock's per-project settings.
pub const FLOCKRC: &str = ".flockrc";

/// Every committed file the gatherer reads from a project folder.
pub const COMMITTED_FILES: [&str; 10] = [
    HERD_YML,
    VALETRC,
    VALETPHPRC,
    LOCAL_VALET_DRIVER,
    LERD_YAML,
    LERD_LOCAL_YAML,
    PHP_VERSION_FILE,
    ENVKIT_JSON,
    ENVKIT_LOCAL_JSON,
    FLOCKRC,
];

fn text<'a>(file: &str, bytes: &'a [u8], max: u64) -> Result<&'a str, ImportError> {
    if bytes.len() as u64 > max {
        return Err(ImportError::TooLarge {
            file: file.to_owned(),
            limit: max,
        });
    }
    std::str::from_utf8(bytes).map_err(|_| ImportError::NotUtf8 {
        file: file.to_owned(),
    })
}

/// Parses capped YAML with a strict parser budget, so alias bombs and deep
/// nesting fail fast instead of exhausting memory.
///
/// # Errors
/// [`ImportError::TooLarge`], [`ImportError::NotUtf8`] or [`ImportError::Yaml`].
pub fn parse_yaml<T: DeserializeOwned>(
    file: &str,
    bytes: &[u8],
    max: u64,
) -> Result<T, ImportError> {
    let input = text(file, bytes, max)?;
    let options = serde_saphyr::options! {
        budget: serde_saphyr::budget! {
            max_aliases: 64,
            max_anchors: 64,
            max_depth: 32,
            max_nodes: 50_000,
            max_events: 200_000,
            max_total_scalar_bytes: REGISTRY_MAX_BYTES as usize,
        },
        alias_limits: serde_saphyr::alias_limits! {
            max_total_replayed_events: 10_000,
            max_alias_expansions_per_anchor: 100,
        },
    };
    serde_saphyr::from_str_with_options(input, options).map_err(|e| ImportError::Yaml {
        file: file.to_owned(),
        message: e.to_string(),
    })
}

/// Parses capped JSON.
///
/// # Errors
/// [`ImportError::TooLarge`], [`ImportError::NotUtf8`] or [`ImportError::Json`].
pub fn parse_json<T: DeserializeOwned>(
    file: &str,
    bytes: &[u8],
    max: u64,
) -> Result<T, ImportError> {
    let input = text(file, bytes, max)?;
    serde_json::from_str(input).map_err(|e| ImportError::Json {
        file: file.to_owned(),
        message: e.to_string(),
    })
}

/// A YAML scalar read as the text it was written with, so an unquoted `8.0`
/// or `10.10` keeps its digits instead of passing through a float.
///
/// It asks the deserializer for a string: YAML hands over the source text of
/// a plain number or bool. A deserializer that can only offer a parsed float
/// (JSON, or serde's buffering for `flatten` and `untagged`) is refused rather
/// than guessed, so a wire struct holding a `Scalar` must not use either.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scalar(String);

impl Scalar {
    /// The value as written.
    #[must_use]
    pub fn text(&self) -> String {
        self.0.clone()
    }
}

struct ScalarVisitor;

impl serde::de::Visitor<'_> for ScalarVisitor {
    type Value = Scalar;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a string, an integer or a bool")
    }

    fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Scalar, E> {
        Ok(Scalar(v.to_owned()))
    }

    fn visit_string<E: serde::de::Error>(self, v: String) -> Result<Scalar, E> {
        Ok(Scalar(v))
    }

    fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<Scalar, E> {
        Ok(Scalar(v.to_string()))
    }

    fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Scalar, E> {
        Ok(Scalar(v.to_string()))
    }

    fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Scalar, E> {
        Ok(Scalar(v.to_string()))
    }
}

impl<'de> Deserialize<'de> for Scalar {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(ScalarVisitor)
    }
}

/// Normalises a PHP version as other tools write it (`8.2`, `8.2.12`,
/// `php@8.2`, `php8.2`, `php82`, `82`) to a [`PhpVersion`]. A patch is dropped.
#[must_use]
pub fn normalise_php(raw: &str) -> Option<PhpVersion> {
    let trimmed = raw.trim().trim_matches(|c| c == '"' || c == '\'').trim();
    let lowered = trimmed.to_ascii_lowercase();
    let bare = lowered
        .strip_prefix("php@")
        .or_else(|| lowered.strip_prefix("php"))
        .unwrap_or(&lowered);
    let mut parts = bare.split('.');
    let first = parts.next()?;
    if first.is_empty() || !first.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let candidate = match parts.next() {
        Some(minor) => {
            let patch_ok = parts.all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
            if minor.is_empty() || !minor.bytes().all(|b| b.is_ascii_digit()) || !patch_ok {
                return None;
            }
            format!("{first}.{minor}")
        }
        None if first.len() == 2 => {
            let (major, minor) = first.split_at(1);
            format!("{major}.{minor}")
        }
        None => return None,
    };
    PhpVersion::from_str(&candidate).ok()
}

/// Turns a host another tool serves into a Yerd domain sub-part: lowercased,
/// one trailing dot and the tool's `.<source_tld>` stripped. A single-label
/// wildcard on the left (`*.shop`) is kept.
///
/// # Errors
/// [`UnmappedReason::InvalidValue`] for a host that is not a valid sub-part.
pub fn host_to_subpart(host: &str, source_tld: &str) -> Result<Domain, UnmappedReason> {
    let lowered = host.trim().to_ascii_lowercase();
    if !lowered.is_ascii() {
        return Err(UnmappedReason::InvalidValue);
    }
    let trimmed = lowered.strip_suffix('.').unwrap_or(&lowered);
    let suffix = format!(".{}", source_tld.to_ascii_lowercase());
    let sub = trimmed.strip_suffix(suffix.as_str()).unwrap_or(trimmed);
    Domain::parse_subpart(sub).map_err(|_| UnmappedReason::InvalidValue)
}

/// Maps another tool's service name and version to a Yerd engine id and a
/// version prefix (`major.minor`, or `"*"` when there is no version).
///
/// # Errors
/// [`UnmappedReason::ServiceUnsupported`] for an engine Yerd does not run.
pub fn map_service(name: &str, version: Option<&str>) -> Result<(String, String), UnmappedReason> {
    let engine = match name.trim().to_ascii_lowercase().as_str() {
        "mysql" => "mysql",
        "mariadb" => "mariadb",
        "postgres" | "postgresql" | "pgsql" => "postgres",
        "redis" | "valkey" => "redis",
        "meilisearch" => "meilisearch",
        "mongodb" => "mongodb",
        _ => return Err(UnmappedReason::ServiceUnsupported),
    };
    let prefix = version
        .map(str::trim)
        .filter(|v| !v.is_empty() && *v != "latest" && *v != ANY_SERVICE_VERSION)
        .map_or_else(
            || ANY_SERVICE_VERSION.to_owned(),
            |v| {
                let v = v.strip_prefix('v').unwrap_or(v);
                v.split('.').take(2).collect::<Vec<_>>().join(".")
            },
        );
    let valid = prefix == ANY_SERVICE_VERSION
        || prefix
            .split('.')
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric()));
    if !valid {
        return Err(UnmappedReason::InvalidValue);
    }
    Ok((engine.to_owned(), prefix))
}

/// Why a setting was not written to `.yerd.toml`. The note itself names the
/// setting and value, so each reason is generic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnmappedReason {
    /// `.yerd.toml` has no key for it (web root, php.ini, primary domain, web
    /// server, tasks, hooks, unknown keys).
    NotInProjectFile,
    /// A whole-host proxy, which the bulk import recreates instead.
    WholeHostProxy,
    /// A database the tool creates; Yerd only declares the service.
    DatabaseNotCreated,
    /// A service engine Yerd does not run.
    ServiceUnsupported,
    /// A runtime Yerd does not offer (containers, `FrankenPHP`, Octane, non-PHP
    /// sites, host proxies).
    RuntimeUnsupported,
    /// A process field Yerd has no equivalent for (env, restart policy, count).
    ProcessFieldIgnored,
    /// A token or command field that failed the safety check.
    UnsafeValue,
    /// A domain, name or version that does not parse or validate.
    InvalidValue,
    /// A name or domain already owned by another Yerd site or proxy.
    Claimed {
        /// The owner's name.
        by: String,
    },
    /// The project's `.nvmrc`/`.node-version` names another Node major, and
    /// Yerd follows the pin file.
    PinFileWins,
    /// Contradicts another setting (a Herd alias isolated to another PHP, or
    /// a second service that maps to an engine already declared).
    Conflicting,
    /// A parked entry that is a symlink to another folder in the same parked
    /// root: Yerd's parked scan serves that folder only under its own name,
    /// so this alias is not recreated.
    ParkedAlias {
        /// The folder name Yerd serves it under.
        folder: String,
    },
    /// The file could not be read or parsed.
    Unreadable {
        /// Why, for the log.
        message: String,
    },
}

/// One setting that was not written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unmapped {
    /// The tool's own name for the setting.
    pub setting: String,
    /// The value, as text.
    pub value: String,
    /// Why it was not written.
    pub reason: UnmappedReason,
}

impl Unmapped {
    /// Builds a note.
    #[must_use]
    pub fn new(
        setting: impl Into<String>,
        value: impl Into<String>,
        reason: UnmappedReason,
    ) -> Self {
        Self {
            setting: setting.into(),
            value: value.into(),
            reason,
        }
    }

    fn unreadable(setting: &str, err: &impl ToString) -> Self {
        Self::new(
            setting,
            String::new(),
            UnmappedReason::Unreadable {
                message: err.to_string(),
            },
        )
    }
}

/// The result of translating one folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Translation {
    /// The `.yerd.toml` to write. Always passes `validate` and
    /// `validate_for_tld` for the context's TLD.
    pub file: ProjectFile,
    /// Settings that were not written, with reasons.
    pub unmapped: Vec<Unmapped>,
}

impl Translation {
    /// Whether this is evidence that the tool knows the folder.
    #[must_use]
    pub fn is_evidence(&self) -> bool {
        has_settings(&self.file) || !self.unmapped.is_empty()
    }
}

/// What the translation needs to know about Yerd for one folder.
pub struct Ctx<'a> {
    /// Yerd's live TLD.
    pub yerd_tld: &'a str,
    /// The name Yerd would give the folder on its own (`folder_site_name`, or
    /// `parked_folder_site_name` inside a Yerd parked root).
    pub derived_name: &'a str,
    /// Looks up a name or domain sub-part owned by another Yerd site or proxy
    /// at a different folder, returning the owner's name.
    pub claims: &'a dyn Fn(&str) -> Option<String>,
}

/// Whether anything besides `name` is set.
#[must_use]
pub fn has_settings(file: &ProjectFile) -> bool {
    file.php.is_some()
        || file.secure.is_some()
        || file.node.is_some()
        || !file.domains.is_empty()
        || !file.extensions.is_empty()
        || !file.headers.is_empty()
        || !file.proxy_rules.is_empty()
        || !file.services.is_empty()
        || file.idle_timeout.is_some()
        || !file.processes.is_empty()
}

/// Finishes a raw translation so it always validates: the name is kept only
/// when it differs from Yerd's own and nobody else owns it; domains equal to
/// the apex, claimed, or invalid under the TLD are dropped with a note;
/// process names are made unique; any residual invalid field is cleared and
/// reported.
#[must_use]
pub fn finish(mut file: ProjectFile, mut unmapped: Vec<Unmapped>, ctx: &Ctx<'_>) -> Translation {
    if let Some(raw) = file.name.take() {
        match normalize_site_name(&raw) {
            None => unmapped.push(Unmapped::new("name", raw, UnmappedReason::InvalidValue)),
            Some(name) if name == ctx.derived_name => {}
            Some(name) => match (ctx.claims)(&name) {
                Some(by) => {
                    unmapped.push(Unmapped::new("name", name, UnmappedReason::Claimed { by }));
                }
                None => file.name = Some(name),
            },
        }
    }
    let apex = file
        .name
        .clone()
        .unwrap_or_else(|| ctx.derived_name.to_owned());
    let mut kept: Vec<Domain> = Vec::new();
    for domain in std::mem::take(&mut file.domains) {
        if domain.as_str() == apex || kept.contains(&domain) {
            continue;
        }
        if let Some(by) = (ctx.claims)(domain.as_str()) {
            unmapped.push(Unmapped::new(
                "domains",
                domain.as_str(),
                UnmappedReason::Claimed { by },
            ));
            continue;
        }
        let fits = !ends_with_tld(&domain, ctx.yerd_tld)
            && Domain::parse(&domain.to_fqdn(ctx.yerd_tld), ctx.yerd_tld).is_ok();
        if !fits {
            unmapped.push(Unmapped::new(
                "domains",
                domain.as_str(),
                UnmappedReason::InvalidValue,
            ));
            continue;
        }
        kept.push(domain);
    }
    file.domains = kept;
    file.processes = unique_processes(std::mem::take(&mut file.processes), &mut unmapped);
    for _ in 0..12 {
        match file.validate() {
            Err(ProjectError::Invalid { field, reason }) => {
                if !clear_field(&mut file, field) {
                    break;
                }
                unmapped.push(Unmapped::new(field, reason, UnmappedReason::InvalidValue));
            }
            Ok(()) | Err(_) => break,
        }
    }
    if file.validate_for_tld(ctx.yerd_tld).is_err() {
        file.domains.clear();
    }
    Translation { file, unmapped }
}

fn clear_field(file: &mut ProjectFile, field: &str) -> bool {
    match field {
        "name" => file.name = None,
        "php" => file.php = None,
        "node" => file.node = None,
        "domains" => file.domains.clear(),
        "extensions" => file.extensions.clear(),
        "headers" => file.headers.clear(),
        "proxy_rules" => file.proxy_rules.clear(),
        "services" => file.services.clear(),
        "idle_timeout" => file.idle_timeout = None,
        "processes" => file.processes.clear(),
        _ => return false,
    }
    true
}

fn unique_processes(processes: Vec<SiteProcess>, unmapped: &mut Vec<Unmapped>) -> Vec<SiteProcess> {
    let mut out: Vec<SiteProcess> = Vec::new();
    for process in processes {
        if !out.iter().any(|p| p.name() == process.name()) {
            out.push(process);
            continue;
        }
        let renamed = (2..100).find_map(|n| {
            let suffix = format!("-{n}");
            let base: String = process
                .name()
                .chars()
                .take(MAX_NAME_LEN.saturating_sub(suffix.len()))
                .collect();
            let name = format!("{}{suffix}", base.trim_end_matches('-'));
            if out.iter().any(|p| p.name() == name) {
                None
            } else {
                imported_process(&name, process.command(), process.cwd()).ok()
            }
        });
        match renamed {
            Some(p) => out.push(p),
            None => unmapped.push(Unmapped::new(
                "processes",
                process.name(),
                UnmappedReason::InvalidValue,
            )),
        }
    }
    out
}

/// Builds an imported process: kind `daemon`, mode `on_request`, no
/// readiness, default stop signal and grace. Never `always` or `run`.
///
/// # Errors
/// The core error when the name, command or cwd is invalid.
pub fn imported_process(
    name: &str,
    command: &str,
    cwd: Option<&str>,
) -> Result<SiteProcess, yerd_core::CoreError> {
    SiteProcess::new(
        name,
        command,
        cwd,
        ProcessKind::Daemon,
        ProcessMode::OnRequest,
        None,
        StopSignal::default(),
        None,
    )
}

/// Slugs a label into a process name (`[a-z0-9][a-z0-9_-]*`, at most
/// [`MAX_NAME_LEN`] bytes). Returns `"process"` when nothing is left.
#[must_use]
pub fn process_slug(raw: &str) -> String {
    let mut out = String::new();
    for c in raw.trim().chars() {
        let c = c.to_ascii_lowercase();
        if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let trimmed: String = out.trim_matches('-').chars().take(MAX_NAME_LEN).collect();
    let trimmed = trimmed.trim_end_matches('-').to_owned();
    match trimmed.chars().next() {
        Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit() => trimmed,
        _ => "process".to_owned(),
    }
}

/// Whether a Node pin file and a tool's Node value disagree on a component
/// both of them specify (`22` and `v22.11` agree, `22.11` and `22.12` do
/// not). A value that is not numeric (`lts/iron`) on either side counts as
/// differing.
#[must_use]
pub fn pin_differs(pin: &str, value: &str) -> bool {
    let parts = |s: &str| yerd_core::node::numeric_selector(s.trim()).ok();
    match (parts(pin), parts(value)) {
        (Some(a), Some(b)) => a.iter().zip(&b).any(|(x, y)| x != y),
        _ => true,
    }
}

/// Applies a tool's Node value under Yerd's pin-file rule: with a pin file no
/// `node` is written, and a differing value is reported `PinFileWins`.
pub(crate) fn apply_node(
    file: &mut ProjectFile,
    unmapped: &mut Vec<Unmapped>,
    setting: &str,
    value: Option<String>,
    pin: Option<&str>,
) {
    let Some(value) = value.filter(|v| !v.trim().is_empty()) else {
        return;
    };
    match pin {
        Some(pin) if pin_differs(pin, &value) => {
            unmapped.push(Unmapped::new(setting, value, UnmappedReason::PinFileWins));
        }
        Some(_) => {}
        None => file.node = Some(value.trim().to_owned()),
    }
}

/// The committed files found in one project folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FolderInputs {
    /// Each committed file present in the folder ([`COMMITTED_FILES`]): its
    /// bytes, or why it could not be read.
    pub files: BTreeMap<String, Result<Vec<u8>, String>>,
    /// `.flockrc` files from parent folders, nearest first.
    pub ancestor_flockrc: Vec<Vec<u8>>,
    /// The folder's Node pin (`.nvmrc`, else `.node-version`), parsed.
    pub node_pin: Option<String>,
    /// Whether the folder already has a `.yerd.toml`.
    pub has_project_file: bool,
    /// The `name` that `.yerd.toml` declares, when it parses and sets one.
    pub project_name: Option<String>,
}

impl FolderInputs {
    fn get(&self, name: &str) -> Option<&Result<Vec<u8>, String>> {
        self.files.get(name)
    }
}

/// Per tool: its parked roots and the projects directly under them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParkedListing {
    /// Canonical parked roots.
    pub roots: Vec<PathBuf>,
    /// `(entry_name, canonical_dir)` for each project under a root (Herd and
    /// Flock). A symlinked child keeps its link name.
    pub children: Vec<(String, PathBuf)>,
    /// Configured roots that could not be canonicalised, as written.
    pub missing: Vec<PathBuf>,
    /// The root each child was listed under, keyed by its canonical dir, so
    /// a symlinked child still maps to the root it sits in.
    pub child_roots: BTreeMap<PathBuf, PathBuf>,
    /// Indexes into `children` of the entries that are symlinks in their
    /// root. Per entry, as one folder can be listed both as a real child of
    /// one root and through a link in another.
    pub linked_children: BTreeSet<usize>,
}

impl ParkedListing {
    /// Whether Yerd's parked scan would serve `dir` under its own name: a
    /// real, non-dot folder directly in one of the roots.
    #[must_use]
    pub fn serves(&self, dir: &Path) -> bool {
        dir.parent().is_some_and(|p| {
            self.roots.iter().any(|r| r == p) && served_by_parked_scan(dir, Some(p))
        })
    }

    /// Whether the child at `index` in `children` is a symlink in its root.
    #[must_use]
    pub fn is_link_child(&self, index: usize) -> bool {
        self.linked_children.contains(&index)
    }

    /// Whether an entry sitting directly in a parked root is an alias of
    /// `dir`: the entry is a symlink and `dir` is a folder the scan serves
    /// under its own name. An alias never names or configures the folder.
    #[must_use]
    pub fn is_alias(&self, is_link: bool, dir: &Path) -> bool {
        is_link && self.serves(dir)
    }

    /// Whether the child at `index` in `children` is an alias of `dir`.
    #[must_use]
    pub fn is_alias_child(&self, index: usize, dir: &Path) -> bool {
        self.is_alias(self.is_link_child(index), dir)
    }

    /// The parked entry name of `dir` among the children `usable` accepts.
    /// A folder the scan serves never takes an alias's name. Otherwise the
    /// order is [`entry_rank`], never listing order.
    #[must_use]
    pub fn parked_name(&self, dir: &Path, usable: impl Fn(&str) -> bool) -> Option<&str> {
        self.children
            .iter()
            .enumerate()
            .filter(|(i, (name, d))| d == dir && !self.is_alias_child(*i, dir) && usable(name))
            .map(|(i, (name, _))| (name.as_str(), self.is_link_child(i)))
            .min_by_key(|&(name, link)| entry_rank(dir, name, link))
            .map(|(name, _)| name)
    }
}

/// Whether Yerd's parked scan serves `dir` from `root`.
///
/// The scan serves only real directories directly in the root (no symlinks,
/// no dot names), so a symlinked child whose target is anywhere else, even
/// deeper inside the root, is not served and the import links it instead.
/// A parked site whose root is unknown is taken as served.
pub(crate) fn served_by_parked_scan(dir: &Path, root: Option<&Path>) -> bool {
    let Some(root) = root else {
        return true;
    };
    let visible = dir
        .file_name()
        .is_some_and(|name| !name.to_string_lossy().starts_with('.'));
    dir.parent() == Some(root) && visible
}

/// Whether `name` is `dir`'s own folder name, ASCII case ignored. Only a
/// preference among entries, so a name cased differently on a
/// case-insensitive filesystem still counts.
pub(crate) fn is_folder_name(dir: &Path, name: &str) -> bool {
    dir.file_name()
        .is_some_and(|f| f.to_string_lossy().eq_ignore_ascii_case(name))
}

/// Sort key among several entries for one folder, so the pick never depends
/// on listing order: a real entry before a symlink, then the folder's own
/// name, then the smallest name.
pub(crate) fn entry_rank<'a>(dir: &Path, name: &'a str, is_link: bool) -> (bool, bool, &'a str) {
    (is_link, !is_folder_name(dir, name), name)
}

/// The machine registries of every tool, as found.
#[derive(Debug, Clone, Default)]
pub struct Registries {
    /// Herd's Valet registry (macOS).
    pub herd: Option<valet::Registry>,
    /// Valet's own registry (macOS).
    pub valet: Option<valet::Registry>,
    /// Lerd's `config.yaml` and `sites.yaml`.
    pub lerd: Option<lerd::Registry>,
    /// Flock's `config.json`.
    pub flock: Option<flock::Registry>,
    /// Parked roots and children, per tool.
    pub parked: BTreeMap<Tool, ParkedListing>,
    /// Registry files that exist but could not be read, per tool. Never
    /// detection evidence.
    pub unreadable: BTreeMap<Tool, Vec<Unmapped>>,
}

impl Registries {
    /// Whether the tool's registry was found and parsed.
    #[must_use]
    pub fn found(&self, tool: Tool) -> bool {
        match tool {
            Tool::Herd => self.herd.is_some(),
            Tool::Valet => self.valet.is_some(),
            Tool::Lerd => self.lerd.is_some(),
            Tool::Flock => self.flock.is_some(),
            Tool::Envkit => false,
        }
    }

    fn parked(&self, tool: Tool) -> Option<&ParkedListing> {
        self.parked.get(&tool)
    }
}

/// The tools that know `dir`, in [`Tool::ALL`] order. A tool counts only when
/// its translation sets something or carries notes; pin files alone and an
/// ancestor-only `.flockrc` never count.
#[must_use]
pub fn detect(
    dir: &Path,
    inputs: &FolderInputs,
    registries: &Registries,
    ctx: &Ctx<'_>,
) -> Vec<Tool> {
    Tool::ALL
        .into_iter()
        .filter(|tool| translate_with(*tool, dir, inputs, registries, ctx, false).is_evidence())
        .collect()
}

/// Translates `dir` for `tool`, or `None` when the tool does not know it.
#[must_use]
pub fn translate(
    tool: Tool,
    dir: &Path,
    inputs: &FolderInputs,
    registries: &Registries,
    ctx: &Ctx<'_>,
) -> Option<Translation> {
    if !translate_with(tool, dir, inputs, registries, ctx, false).is_evidence() {
        return None;
    }
    Some(translate_with(tool, dir, inputs, registries, ctx, true))
}

/// Translates `dir` for `tool`. `ancestors` lets Flock use `.flockrc` values
/// from parent folders (yes for translation, no for detection).
#[must_use]
pub fn translate_with(
    tool: Tool,
    dir: &Path,
    inputs: &FolderInputs,
    registries: &Registries,
    ctx: &Ctx<'_>,
    ancestors: bool,
) -> Translation {
    match tool {
        Tool::Herd => herd::translate(
            dir,
            inputs,
            registries.herd.as_ref(),
            registries.parked(Tool::Herd),
            ctx,
        ),
        Tool::Valet => valet::translate(
            dir,
            inputs,
            registries.valet.as_ref(),
            registries.parked(Tool::Valet),
            herd::knows(
                dir,
                inputs,
                registries.herd.as_ref(),
                registries.parked(Tool::Herd),
            ),
            ctx,
        ),
        Tool::Lerd => lerd::translate(
            dir,
            inputs,
            registries.lerd.as_ref(),
            registries.parked(Tool::Lerd),
            ctx,
        ),
        Tool::Flock => flock::translate(
            dir,
            inputs,
            registries.flock.as_ref(),
            registries.parked(Tool::Flock),
            ctx,
            ancestors,
        ),
        Tool::Envkit => envkit::translate(inputs, ctx),
    }
}

fn read_text(inputs: &FolderInputs, name: &str, unmapped: &mut Vec<Unmapped>) -> Option<String> {
    match inputs.get(name)? {
        Ok(bytes) => match text(name, bytes, COMMITTED_MAX_BYTES) {
            Ok(s) => Some(s.to_owned()),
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

fn read_yaml<T: DeserializeOwned>(
    inputs: &FolderInputs,
    name: &str,
    unmapped: &mut Vec<Unmapped>,
) -> Option<T> {
    read_parsed(inputs, name, unmapped, parse_yaml)
}

/// The top-level keys of a YAML mapping that are not in `known`. A file that
/// does not parse yields none; reading it for its settings reports that.
fn unknown_yaml_keys(inputs: &FolderInputs, name: &str, known: &[&str]) -> Vec<String> {
    let Some(Ok(bytes)) = inputs.get(name) else {
        return Vec::new();
    };
    parse_yaml::<Option<BTreeMap<String, serde_json::Value>>>(name, bytes, COMMITTED_MAX_BYTES)
        .ok()
        .flatten()
        .map(|keys| {
            keys.into_keys()
                .filter(|k| !known.contains(&k.as_str()))
                .collect()
        })
        .unwrap_or_default()
}

fn read_parsed<T>(
    inputs: &FolderInputs,
    name: &str,
    unmapped: &mut Vec<Unmapped>,
    parse: fn(&str, &[u8], u64) -> Result<T, ImportError>,
) -> Option<T> {
    match inputs.get(name)? {
        Ok(bytes) => match parse(name, bytes, COMMITTED_MAX_BYTES) {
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

fn report_keys<'a>(keys: impl Iterator<Item = &'a String>, unmapped: &mut Vec<Unmapped>) {
    for key in keys {
        unmapped.push(Unmapped::new(
            key.clone(),
            String::new(),
            UnmappedReason::NotInProjectFile,
        ));
    }
}

fn add_domain(
    file: &mut ProjectFile,
    unmapped: &mut Vec<Unmapped>,
    setting: &str,
    host: &str,
    tld: &str,
) {
    match host_to_subpart(host, tld) {
        Ok(d) => file.domains.push(d),
        Err(reason) => unmapped.push(Unmapped::new(setting, host, reason)),
    }
}

/// Maps one service. The first service that maps to an engine wins; a later
/// one asking that engine for another version is reported `Conflicting`.
fn add_service(
    file: &mut ProjectFile,
    unmapped: &mut Vec<Unmapped>,
    setting: &str,
    name: &str,
    version: Option<&str>,
) {
    let value = || version.map_or_else(|| name.to_owned(), |v| format!("{name} {v}"));
    match map_service(name, version) {
        Ok((engine, prefix)) => match file.services.get(&engine) {
            Some(kept) if *kept != prefix => {
                unmapped.push(Unmapped::new(setting, value(), UnmappedReason::Conflicting));
            }
            Some(_) => {}
            None => {
                file.services.insert(engine, prefix);
            }
        },
        Err(reason) => unmapped.push(Unmapped::new(setting, value(), reason)),
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::{Ctx, FolderInputs};

    pub(crate) fn no_claims(_: &str) -> Option<String> {
        None
    }

    pub(crate) fn ctx<'a>(derived: &'a str, claims: &'a dyn Fn(&str) -> Option<String>) -> Ctx<'a> {
        Ctx {
            yerd_tld: "test",
            derived_name: derived,
            claims,
        }
    }

    pub(crate) fn inputs(files: &[(&str, &str)]) -> FolderInputs {
        let mut out = FolderInputs::default();
        for (name, body) in files {
            out.files
                .insert((*name).to_owned(), Ok(body.as_bytes().to_vec()));
        }
        out
    }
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
