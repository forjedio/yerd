//! Flock: the per-project `.flockrc` (searched upward, as Flock's `findKey`
//! does) and Flock's machine registry (`config.json`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::{
    add_domain, apply_node, finish, normalise_php, parse_json, read_text, Ctx, FolderInputs,
    ParkedListing, Translation, Unmapped, UnmappedReason, FLOCKRC, REGISTRY_MAX_BYTES,
};
use crate::error::ImportError;
use crate::ProjectFile;

const DEFAULT_TLD: &str = "test";

#[derive(Debug, Default, Deserialize)]
struct ConfigWire {
    tld: Option<String>,
    #[serde(default, deserialize_with = "null_as_empty")]
    parked: Vec<String>,
    #[serde(default, deserialize_with = "null_as_empty")]
    sites: Vec<SiteWire>,
    #[serde(default, deserialize_with = "null_as_empty")]
    proxies: Vec<ProxyWire>,
}

/// Reads a JSON `null` list as empty: Flock writes a nil Go slice as `null`.
fn null_as_empty<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Default, Deserialize)]
struct SiteWire {
    #[serde(default)]
    name: String,
    #[serde(default)]
    path: String,
    #[serde(default)]
    domain: String,
    #[serde(default, rename = "type")]
    kind: String,
    #[serde(default)]
    php: String,
    #[serde(default)]
    node: String,
    #[serde(default)]
    secured: bool,
    #[serde(default)]
    domains: Vec<String>,
    #[serde(default)]
    root: String,
    #[serde(default)]
    server: String,
    #[serde(default)]
    worker: String,
    #[serde(default)]
    reverb: bool,
}

#[derive(Debug, Default, Deserialize)]
struct ProxyWire {
    #[serde(default)]
    name: String,
    #[serde(default)]
    upstream: String,
    #[serde(default)]
    secured: bool,
    #[serde(default)]
    command: String,
    #[serde(default)]
    dir: String,
}

/// One Flock `sites[]` entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SiteEntry {
    /// The site name.
    pub name: String,
    /// The project path as written.
    pub path: PathBuf,
    /// The domain the site is served as when it is not `<name>.<tld>`.
    pub domain: String,
    /// `php`, `node`, `rust` or `go`; empty means PHP.
    pub kind: String,
    /// The PHP version set on this machine.
    pub php: String,
    /// The Node version set on this machine.
    pub node: String,
    /// Whether the site is served over HTTPS.
    pub secured: bool,
    /// Extra names: aliases ending in `.<tld>`, else subdomain labels.
    pub domains: Vec<String>,
    /// The document root set on this machine.
    pub root: String,
    /// The PHP server (`frankenphp` or empty).
    pub server: String,
    /// The `FrankenPHP` worker mode.
    pub worker: String,
    /// Whether Laravel Reverb runs for the site.
    pub reverb: bool,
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

    /// Whether the entry's own path sits directly in a parked root.
    #[must_use]
    pub fn is_parked(&self, parked: Option<&ParkedListing>) -> bool {
        match (&self.canonical_parent, parked) {
            (Some(parent), Some(p)) => p.roots.contains(parent),
            _ => false,
        }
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
}

/// A Flock whole-host proxy.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProxyEntry {
    /// The proxy's name.
    pub name: String,
    /// The upstream URL.
    pub upstream: String,
    /// Whether Flock serves it over HTTPS.
    pub secured: bool,
    /// The command Flock starts the server with, if any.
    pub command: String,
    /// The folder the command runs in.
    pub dir: String,
}

/// Flock's parsed `config.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Registry {
    /// Flock's TLD.
    pub tld: String,
    /// Parked directories, as written.
    pub parked: Vec<String>,
    /// Linked sites (and parked ones whose settings were changed).
    pub sites: Vec<SiteEntry>,
    /// Whole-host proxies.
    pub proxies: Vec<ProxyEntry>,
}

impl Registry {
    /// Parses `config.json`. Unknown keys are ignored.
    ///
    /// # Errors
    /// When the file is too large or does not parse.
    pub fn parse(bytes: &[u8]) -> Result<Self, ImportError> {
        let wire: ConfigWire = parse_json("config.json", bytes, REGISTRY_MAX_BYTES)?;
        Ok(Self {
            tld: wire
                .tld
                .filter(|t| !t.trim().is_empty())
                .unwrap_or_else(|| DEFAULT_TLD.to_owned())
                .to_ascii_lowercase(),
            parked: wire.parked,
            sites: wire
                .sites
                .into_iter()
                .map(|s| SiteEntry {
                    name: s.name,
                    path: PathBuf::from(s.path),
                    domain: s.domain,
                    kind: s.kind,
                    php: s.php,
                    node: s.node,
                    secured: s.secured,
                    domains: s.domains,
                    root: s.root,
                    server: s.server,
                    worker: s.worker,
                    reverb: s.reverb,
                    canonical_path: None,
                    canonical_parent: None,
                    raw_is_link: false,
                })
                .collect(),
            proxies: wire
                .proxies
                .into_iter()
                .map(|p| ProxyEntry {
                    name: p.name,
                    upstream: p.upstream,
                    secured: p.secured,
                    command: p.command,
                    dir: p.dir,
                })
                .collect(),
        })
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

/// Parses `.flockrc` lines as Flock does: `key=value`, keys lowercased,
/// values trimmed of spaces and quotes, `#` comments skipped.
#[must_use]
pub fn parse_rc(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let value = v.trim().trim_matches(['"', '\'']).to_owned();
            out.entry(k.trim().to_ascii_lowercase()).or_insert(value);
        }
    }
    out
}

fn rc_lookup<'a>(
    own: &'a BTreeMap<String, String>,
    ancestors: &'a [BTreeMap<String, String>],
    key: &str,
) -> Option<&'a String> {
    std::iter::once(own)
        .chain(ancestors.iter())
        .find_map(|rc| rc.get(key).filter(|v| !v.is_empty()))
}

fn apply_entry(entry: &SiteEntry, tld: &str, file: &mut ProjectFile, unmapped: &mut Vec<Unmapped>) {
    if entry.secured {
        file.secure = Some(true);
    }
    let dotted = format!(".{tld}");
    let domain_sub = entry
        .domain
        .to_ascii_lowercase()
        .strip_suffix(dotted.as_str())
        .map(str::to_owned);
    if !entry.domain.is_empty() && domain_sub.as_deref() != Some(entry.name.as_str()) {
        unmapped.push(Unmapped::new(
            "domain",
            &entry.domain,
            UnmappedReason::NotInProjectFile,
        ));
        add_domain(file, unmapped, "domain", &entry.domain, tld);
    }
    let base = domain_sub.unwrap_or_else(|| entry.name.clone());
    for domain in &entry.domains {
        if domain.to_ascii_lowercase().ends_with(dotted.as_str()) {
            add_domain(file, unmapped, "domains", domain, tld);
        } else {
            add_domain(file, unmapped, "domains", &format!("{domain}.{base}"), tld);
        }
    }
    if !entry.kind.is_empty() && !entry.kind.eq_ignore_ascii_case("php") {
        unmapped.push(Unmapped::new(
            "type",
            &entry.kind,
            UnmappedReason::RuntimeUnsupported,
        ));
    }
    for (setting, value) in [("server", &entry.server), ("worker", &entry.worker)] {
        if !value.is_empty() {
            unmapped.push(Unmapped::new(
                setting,
                value,
                UnmappedReason::RuntimeUnsupported,
            ));
        }
    }
    if entry.reverb {
        unmapped.push(Unmapped::new(
            "reverb",
            "true",
            UnmappedReason::RuntimeUnsupported,
        ));
    }
    if !entry.root.is_empty() {
        unmapped.push(Unmapped::new(
            "root",
            &entry.root,
            UnmappedReason::NotInProjectFile,
        ));
    }
}

/// Translates one folder. `ancestors` allows `.flockrc` values from parent
/// folders (translation), or ignores them (detection).
#[must_use]
pub fn translate(
    dir: &Path,
    inputs: &FolderInputs,
    registry: Option<&Registry>,
    parked: Option<&ParkedListing>,
    ctx: &Ctx<'_>,
    ancestors: bool,
) -> Translation {
    let mut file = ProjectFile::default();
    let mut unmapped = Vec::new();
    let own = read_text(inputs, FLOCKRC, &mut unmapped)
        .map(|t| parse_rc(&t))
        .unwrap_or_default();
    let parents: Vec<BTreeMap<String, String>> = if ancestors {
        inputs
            .ancestor_flockrc
            .iter()
            .map(|b| parse_rc(&String::from_utf8_lossy(b)))
            .collect()
    } else {
        Vec::new()
    };
    let tld = registry.map_or(DEFAULT_TLD, |r| r.tld.as_str());
    let entry = registry.and_then(|r| r.entry_for(dir, parked));
    let parked_name = parked.and_then(|p| p.parked_name(dir, |_| true));

    file.name = entry
        .map(|e| e.name.clone())
        .or_else(|| parked_name.map(str::to_ascii_lowercase));
    let php = entry
        .map(|e| e.php.clone())
        .filter(|v| !v.is_empty())
        .map(|v| ("php", v))
        .or_else(|| rc_lookup(&own, &parents, "php").map(|v| (FLOCKRC, v.clone())));
    if let Some((setting, value)) = php {
        match normalise_php(&value) {
            Some(v) => file.php = Some(v),
            None => unmapped.push(Unmapped::new(setting, value, UnmappedReason::InvalidValue)),
        }
    }
    let node = entry
        .map(|e| e.node.clone())
        .filter(|v| !v.is_empty())
        .or_else(|| rc_lookup(&own, &parents, "node").cloned());
    apply_node(
        &mut file,
        &mut unmapped,
        "node",
        node,
        inputs.node_pin.as_deref(),
    );
    if let Some(root) = own.get("root").filter(|r| !r.is_empty()) {
        unmapped.push(Unmapped::new(
            "root",
            root,
            UnmappedReason::NotInProjectFile,
        ));
    }
    if let Some(entry) = entry {
        apply_entry(entry, tld, &mut file, &mut unmapped);
    }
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
