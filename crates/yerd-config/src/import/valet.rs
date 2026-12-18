//! Laravel Valet (macOS), and the Valet-family registry it shares with Herd:
//! `config.json`, the `Sites` links, `Certificates` and the `Nginx` site
//! files, read the same way from Valet's home and from Herd's.
//!
//! Valet's live state wins over what `valet isolate` or `valet use` would read
//! from the project, so an isolation marker beats `.valetphprc`, which beats
//! `.valetrc`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::{
    add_domain, finish, normalise_php, parse_json, read_text, Ctx, FolderInputs, ParkedListing,
    Translation, Unmapped, UnmappedReason, LOCAL_VALET_DRIVER, NGINX_HEAD_BYTES,
    REGISTRY_MAX_BYTES, VALETPHPRC, VALETRC,
};
use crate::error::ImportError;
use crate::ProjectFile;

pub(crate) const DEFAULT_TLD: &str = "test";
const ISOLATION_PREFIX: &str = "# ISOLATED_PHP_VERSION";
const PROXY_STUBS: [&str; 2] = [
    "# valet stub: proxy.valet.conf",
    "# valet stub: secure.proxy.valet.conf",
];

#[derive(Debug, Default, Deserialize)]
struct ConfigWire {
    tld: Option<String>,
    #[serde(default)]
    paths: Vec<String>,
}

/// The raw pieces of a Valet-family registry, gathered by the daemon.
#[derive(Debug, Clone, Default)]
pub struct RegistryInput {
    /// `config.json`.
    pub config_json: Vec<u8>,
    /// Each `Sites/<name>` link and its canonical target directory.
    pub links: Vec<(String, PathBuf)>,
    /// File names in `Certificates`.
    pub certificates: Vec<String>,
    /// Each `Nginx/<file>` name with up to [`NGINX_HEAD_BYTES`] + 1 bytes of
    /// the file. A longer head marks a file that was cut short: its isolation
    /// marker is read, but it is never taken for a proxy.
    pub nginx: Vec<(String, Vec<u8>)>,
}

/// A whole-host proxy (`valet proxy` or `herd proxy`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryProxy {
    /// The proxy's name (its host without the TLD).
    pub name: String,
    /// The upstream URL from `proxy_pass`.
    pub url: String,
    /// Whether it is served over HTTPS.
    pub secure: bool,
}

/// A parsed Valet-family registry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Registry {
    /// The registry's TLD.
    pub tld: String,
    /// Parked paths from `config.json`, as written.
    pub paths: Vec<String>,
    /// `Sites` links: name to canonical target.
    pub links: Vec<(String, PathBuf)>,
    /// Site names with a certificate.
    pub secured: BTreeSet<String>,
    /// Site name to the raw isolated PHP version.
    pub isolation: BTreeMap<String, String>,
    /// Whole-host proxies: every `Nginx` site file that is not a link, has
    /// no isolation marker and holds a `proxy_pass http(s)://`, as Valet
    /// lists them (the stub header is optional, since users can replace the
    /// stubs). A file with `fastcgi_pass` is a PHP site, whose `proxy_pass` is
    /// only a sub-location, unless it carries a proxy stub header. HTTPS
    /// follows a certificate for the name, as in Valet, or a
    /// `secure.proxy.valet.conf` header.
    pub proxies: Vec<RegistryProxy>,
}

impl Registry {
    /// Parses the gathered registry pieces.
    ///
    /// # Errors
    /// When `config.json` is too large or does not parse.
    pub fn parse(input: RegistryInput) -> Result<Self, ImportError> {
        let config: ConfigWire = parse_json("config.json", &input.config_json, REGISTRY_MAX_BYTES)?;
        let tld = config
            .tld
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_TLD.to_owned())
            .to_ascii_lowercase();
        let dotted = format!(".{tld}");
        let cert_suffix = format!(".{tld}.crt");
        let secured: BTreeSet<String> = input
            .certificates
            .iter()
            .filter_map(|f| f.strip_suffix(cert_suffix.as_str()))
            .map(str::to_owned)
            .collect();
        let mut isolation = BTreeMap::new();
        let mut proxies = Vec::new();
        for (file, head) in &input.nginx {
            let Some(site) = file.strip_suffix(dotted.as_str()) else {
                continue;
            };
            let head = String::from_utf8_lossy(head);
            let first = head.lines().next().unwrap_or_default().trim();
            if let Some(rest) = first.strip_prefix(ISOLATION_PREFIX) {
                let value = rest.trim_start_matches(['=', ' ', ':']).trim();
                isolation.insert(site.to_owned(), value.to_owned());
                continue;
            }
            let linked = input.links.iter().any(|(name, _)| name == site);
            let truncated = head.len() > usize::try_from(NGINX_HEAD_BYTES).unwrap_or(usize::MAX);
            if linked || truncated {
                continue;
            }
            let stub = PROXY_STUBS.contains(&first);
            if !stub && has_fastcgi_pass(&head) {
                continue;
            }
            if let Some(url) = proxy_pass(&head) {
                let secure_stub = stub && first.contains("secure.");
                proxies.push(RegistryProxy {
                    name: site.to_owned(),
                    url,
                    secure: secured.contains(site) || secure_stub,
                });
            }
        }
        Ok(Self {
            tld,
            paths: config.paths,
            links: input.links,
            secured,
            isolation,
            proxies,
        })
    }

    /// Linked folders: canonical directory to the link names pointing at it.
    #[must_use]
    pub fn linked_dirs(&self) -> BTreeMap<PathBuf, Vec<String>> {
        let mut out: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
        for (name, target) in &self.links {
            out.entry(target.clone()).or_default().push(name.clone());
        }
        for names in out.values_mut() {
            names.sort();
        }
        out
    }

    /// Whether a link with `name` points somewhere other than `dir`.
    #[must_use]
    pub fn link_elsewhere(&self, name: &str, dir: &Path) -> bool {
        self.links.iter().any(|(n, t)| n == name && t != dir)
    }
}

/// Whether the config has an active `fastcgi_pass` directive, ignoring `#`
/// comments and longer names such as `fastcgi_pass_header`.
fn has_fastcgi_pass(conf: &str) -> bool {
    conf.lines().any(|line| {
        let code = line.split('#').next().unwrap_or_default();
        code.split(|c: char| c.is_whitespace() || c == '{' || c == ';')
            .any(|token| token == "fastcgi_pass")
    })
}

/// The upstream of the first active `proxy_pass http(s)://...;` directive,
/// ignoring `#` comments and longer names, as [`has_fastcgi_pass`] does.
fn proxy_pass(conf: &str) -> Option<String> {
    conf.lines().find_map(|line| {
        let code = line.split('#').next().unwrap_or_default();
        let mut tokens = code
            .split(|c: char| c.is_whitespace() || c == '{' || c == ';')
            .filter(|token| !token.is_empty());
        tokens.find(|token| *token == "proxy_pass")?;
        let url = tokens.next()?;
        (url.starts_with("http://") || url.starts_with("https://"))
            .then(|| url.trim_end_matches('/').to_owned())
    })
}

/// The `php=` value of a `.valetrc`.
pub(crate) fn valetrc_php(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        key.trim()
            .eq_ignore_ascii_case("php")
            .then(|| value.trim().trim_matches(['"', '\'']).to_owned())
    })
}

/// The folder's names in the registry: the primary first, then the others
/// sorted.
#[must_use]
pub fn identity(
    dir: &Path,
    registry: Option<&Registry>,
    parked: Option<&ParkedListing>,
) -> Vec<String> {
    let mut links: Vec<String> = registry
        .map(|r| {
            r.links
                .iter()
                .filter(|(_, t)| t == dir)
                .map(|(n, _)| n.clone())
                .collect()
        })
        .unwrap_or_default();
    links.sort();
    links.dedup();
    let parked_name = parked
        .and_then(|p| {
            p.parked_name(dir, |name| {
                !registry.is_some_and(|r| r.link_elsewhere(name, dir))
            })
        })
        .map(str::to_owned);
    let folder = dir.file_name().map(|f| f.to_string_lossy().into_owned());
    let primary = links
        .iter()
        .find(|l| Some(*l) == folder.as_ref())
        .cloned()
        .or_else(|| parked_name.clone())
        .or_else(|| links.first().cloned());
    let Some(primary) = primary else {
        return Vec::new();
    };
    let mut names = vec![primary.clone()];
    let mut others: Vec<String> = links.into_iter().filter(|l| *l != primary).collect();
    if let Some(p) = parked_name.filter(|p| *p != primary) {
        others.push(p);
    }
    others.sort();
    others.dedup();
    names.extend(others);
    names
}

/// What Herd and Valet share in one folder's translation.
pub(crate) struct Shared {
    /// The file so far: name, PHP and link aliases as domains.
    pub file: ProjectFile,
    /// Notes so far.
    pub unmapped: Vec<Unmapped>,
    /// The folder's names in the registry, primary first.
    pub names: Vec<String>,
    /// Whether the primary name has a certificate.
    pub certified: bool,
}

/// Fills the parts Herd and Valet share. PHP follows the isolation marker,
/// then `manifest_php` (Herd's `herd.yml`), then `.valetphprc`, then
/// `.valetrc`; the rc files are read only with `use_rc`, so an unreadable
/// one is reported only when it counts.
pub(crate) fn shared(
    dir: &Path,
    inputs: &FolderInputs,
    registry: Option<&Registry>,
    parked: Option<&ParkedListing>,
    manifest_php: Option<(&'static str, String)>,
    use_rc: bool,
) -> Shared {
    let mut file = ProjectFile::default();
    let mut unmapped = Vec::new();
    let tld = registry.map_or(DEFAULT_TLD, |r| r.tld.as_str());
    let names = identity(dir, registry, parked);
    file.name = names.first().cloned();
    let marker = names
        .first()
        .and_then(|primary| registry.and_then(|r| r.isolation.get(primary)));
    let (valetphprc, valetrc) = if use_rc {
        (
            read_text(inputs, VALETPHPRC, &mut unmapped),
            read_text(inputs, VALETRC, &mut unmapped),
        )
    } else {
        (None, None)
    };
    let (manifest_setting, manifest_value) = manifest_php.unzip();
    let candidates = [
        ("isolation", marker.cloned()),
        (manifest_setting.unwrap_or("php"), manifest_value),
        (VALETPHPRC, valetphprc.map(|t| t.trim().to_owned())),
        (VALETRC, valetrc.as_deref().and_then(valetrc_php)),
    ];
    for (setting, value) in candidates {
        let Some(value) = value.filter(|v| !v.is_empty()) else {
            continue;
        };
        match normalise_php(&value) {
            Some(v) if file.php.is_none() => file.php = Some(v),
            Some(_) => {}
            None => unmapped.push(Unmapped::new(setting, value, UnmappedReason::InvalidValue)),
        }
    }
    if let Some(registry) = registry {
        for alias in names.iter().skip(1) {
            let Some(raw) = registry.isolation.get(alias) else {
                continue;
            };
            let reason = match normalise_php(raw) {
                None => UnmappedReason::InvalidValue,
                Some(v) if Some(v) != file.php => UnmappedReason::Conflicting,
                Some(_) => continue,
            };
            unmapped.push(Unmapped::new(
                "isolation",
                format!("{alias}: {raw}"),
                reason,
            ));
        }
    }
    let certified = names
        .first()
        .is_some_and(|p| registry.is_some_and(|r| r.secured.contains(p)));
    for alias in names.iter().skip(1) {
        add_domain(&mut file, &mut unmapped, "links", alias, tld);
    }
    Shared {
        file,
        unmapped,
        names,
        certified,
    }
}

/// Translates one folder for Valet. `herd_knows` says whether Herd's registry
/// or a `herd.yml` claims the folder: the rc files then belong to Herd unless
/// Valet's registry knows the folder too.
#[must_use]
pub fn translate(
    dir: &Path,
    inputs: &FolderInputs,
    registry: Option<&Registry>,
    parked: Option<&ParkedListing>,
    herd_knows: bool,
    ctx: &Ctx<'_>,
) -> Translation {
    let valet_knows = !identity(dir, registry, parked).is_empty();
    let Shared {
        mut file,
        mut unmapped,
        names,
        certified,
    } = shared(
        dir,
        inputs,
        registry,
        parked,
        None,
        valet_knows || !herd_knows,
    );
    if certified {
        file.secure = Some(true);
    }
    if !names.is_empty() && inputs.files.contains_key(LOCAL_VALET_DRIVER) {
        unmapped.push(Unmapped::new(
            LOCAL_VALET_DRIVER,
            "",
            UnmappedReason::NotInProjectFile,
        ));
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
