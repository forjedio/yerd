//! The pure bulk planner: turns one tool's registry into the parked folders,
//! sites and proxies a bulk import would create, with conflicts and notes.
//!
//! Sites are keyed by canonical directory, one entry per folder. A folder the
//! tool parks is always `Parked` and never linked on its own, even when the
//! tool also has a linked entry for it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use yerd_core::{
    folder_site_name, normalize_site_name, parked_folder_site_name, validate_proxy_name,
    UpstreamTarget,
};

use super::{
    flock, lerd, translate_with, valet, Ctx, FolderInputs, ParkedListing, Registries, Tool,
    Translation, Unmapped, UnmappedReason,
};

/// A Yerd site or proxy as the planner sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExistingSite {
    /// The site or proxy name.
    pub name: String,
    /// The canonical folder; `None` for a proxy.
    pub dir: Option<PathBuf>,
    /// Extra domain sub-parts it claims.
    pub domains: Vec<String>,
}

/// What Yerd already has.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExistingYerd {
    /// Yerd's parked roots, canonical.
    pub parked_roots: Vec<PathBuf>,
    /// Every site and proxy.
    pub sites: Vec<ExistingSite>,
}

impl ExistingYerd {
    /// The owner of `label` (a name or domain sub-part) among sites at a
    /// folder other than `dir`, and proxies.
    #[must_use]
    pub fn claim(&self, label: &str, dir: &Path) -> Option<String> {
        self.sites
            .iter()
            .filter(|s| s.dir.as_deref() != Some(dir))
            .find(|s| s.name == label || s.domains.iter().any(|d| d == label))
            .map(|s| s.name.clone())
    }

    /// The Yerd site at `dir`, if any.
    #[must_use]
    pub fn site_at(&self, dir: &Path) -> Option<&str> {
        self.sites
            .iter()
            .find(|s| s.dir.as_deref() == Some(dir))
            .map(|s| s.name.as_str())
    }

    /// Whether `dir` sits directly in one of Yerd's parked roots.
    #[must_use]
    pub fn parks(&self, dir: &Path) -> bool {
        dir.parent()
            .is_some_and(|p| self.parked_roots.iter().any(|r| r == p))
    }
}

/// A parked folder the import would register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkParked {
    /// The canonical folder.
    pub path: PathBuf,
    /// Whether Yerd already parks it.
    pub already_parked: bool,
}

/// How the tool serves a site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteKind {
    /// Linked individually.
    Linked,
    /// Found in a parked folder.
    Parked,
}

/// What the import does for a site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SiteAction {
    /// Link the folder under the plan's name.
    Link,
    /// The folder is already a Yerd site.
    AlreadySite {
        /// Its Yerd name.
        yerd_name: String,
    },
    /// Nothing to link: parking covers it, or a conflict blocks it.
    Skip,
}

/// Why an item cannot be imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conflict {
    /// Another Yerd site or proxy has the name.
    NameTaken {
        /// The owner.
        by: String,
    },
    /// The folder no longer exists.
    FolderMissing,
    /// The name is not a valid Yerd site or proxy name.
    InvalidName,
    /// The proxy's upstream is not an `http(s)://host[:port]` URL.
    InvalidUpstream,
    /// A Herd or Valet link with the same name points at another folder, so
    /// the tool serves that folder under this name instead.
    LinkedElsewhere,
}

/// One site in the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkSite {
    /// The site name.
    pub name: String,
    /// The canonical folder (the raw path when it is missing).
    pub dir: PathBuf,
    /// Linked or parked in the tool.
    pub kind: SiteKind,
    /// For a parked site, the parked root it was found under (which a
    /// symlinked child's resolved `dir` is not inside).
    pub parked_root: Option<PathBuf>,
    /// What the import does.
    pub action: SiteAction,
    /// Why it is skipped, if it is.
    pub conflict: Option<Conflict>,
    /// Whether the folder already has a `.yerd.toml` (never overwritten).
    pub project_file_exists: bool,
    /// The settings to write; `None` when a `.yerd.toml` exists or the site
    /// conflicts.
    pub translation: Option<Translation>,
}

/// One whole-host proxy in the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkProxy {
    /// The proxy name.
    pub name: String,
    /// The upstream URL.
    pub url: String,
    /// Whether it is served over HTTPS.
    pub secure: bool,
    /// Why it is skipped, if it is.
    pub conflict: Option<Conflict>,
    /// Proxy settings that are not imported.
    pub unmapped: Vec<Unmapped>,
}

/// The whole bulk import for one tool.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BulkPlan {
    /// Parked folders to register.
    pub parked: Vec<BulkParked>,
    /// Sites to link or configure.
    pub sites: Vec<BulkSite>,
    /// Proxies to recreate.
    pub proxies: Vec<BulkProxy>,
    /// Registry-level notes (missing parked roots, unreadable files).
    pub unmapped: Vec<Unmapped>,
}

fn missing_root_setting(tool: Tool) -> &'static str {
    match tool {
        Tool::Herd | Tool::Valet => "paths",
        Tool::Lerd => "parked_directories",
        Tool::Flock | Tool::Envkit => "parked",
    }
}

struct Candidate {
    name: String,
    dir: PathBuf,
    kind: SiteKind,
    conflict: Option<Conflict>,
    root: Option<PathBuf>,
}

type Candidates = BTreeMap<PathBuf, Candidate>;

fn parked_candidate(
    name: String,
    dir: &Path,
    conflict: Option<Conflict>,
    parked: Option<&ParkedListing>,
) -> Candidate {
    Candidate {
        name,
        dir: dir.to_path_buf(),
        kind: SiteKind::Parked,
        conflict,
        root: parked.and_then(|p| p.child_roots.get(dir)).cloned(),
    }
}

fn herd_candidates(reg: &valet::Registry, parked: Option<&ParkedListing>, out: &mut Candidates) {
    let children = parked.map(|p| p.children.as_slice()).unwrap_or_default();
    for (name, dir) in children {
        let conflict = reg
            .link_elsewhere(name, dir)
            .then_some(Conflict::LinkedElsewhere);
        out.insert(
            dir.clone(),
            parked_candidate(name.clone(), dir, conflict, parked),
        );
    }
    for dir in reg.linked_dirs().into_keys() {
        let primary = valet::identity(&dir, Some(reg), parked).into_iter().next();
        if let Some(c) = out.get_mut(&dir) {
            if c.conflict == Some(Conflict::LinkedElsewhere) {
                c.conflict = None;
                if let Some(primary) = primary {
                    c.name = primary;
                }
            }
            continue;
        }
        out.insert(
            dir.clone(),
            Candidate {
                name: primary.unwrap_or_default(),
                dir,
                kind: SiteKind::Linked,
                conflict: None,
                root: None,
            },
        );
    }
}

fn entry_dir(canonical: Option<&PathBuf>, raw: &Path) -> (PathBuf, Option<Conflict>) {
    match canonical {
        Some(c) => (c.clone(), None),
        None => (raw.to_path_buf(), Some(Conflict::FolderMissing)),
    }
}

fn lerd_candidates(reg: &lerd::Registry, parked: Option<&ParkedListing>, out: &mut Candidates) {
    for entry in &reg.sites {
        let (dir, conflict) = entry_dir(entry.canonical_path.as_ref(), &entry.path);
        let kind = if entry.is_parked(parked) {
            SiteKind::Parked
        } else {
            SiteKind::Linked
        };
        let root = (kind == SiteKind::Parked)
            .then(|| entry.canonical_parent.clone())
            .flatten();
        let candidate = out.entry(dir.clone()).or_insert(Candidate {
            name: entry.name.clone(),
            dir,
            kind,
            conflict,
            root: None,
        });
        if kind == SiteKind::Parked {
            candidate.kind = SiteKind::Parked;
            candidate.root = root;
        }
    }
}

fn flock_candidates(reg: &flock::Registry, parked: Option<&ParkedListing>, out: &mut Candidates) {
    let children = parked.map(|p| p.children.as_slice()).unwrap_or_default();
    for (name, dir) in children {
        out.insert(
            dir.clone(),
            parked_candidate(name.to_ascii_lowercase(), dir, None, parked),
        );
    }
    for entry in &reg.sites {
        let (dir, conflict) = entry_dir(entry.canonical_path.as_ref(), &entry.path);
        if let Some(c) = out.get_mut(&dir) {
            c.name.clone_from(&entry.name);
            continue;
        }
        out.insert(
            dir.clone(),
            Candidate {
                name: entry.name.clone(),
                dir,
                kind: SiteKind::Linked,
                conflict,
                root: None,
            },
        );
    }
}

fn candidates(tool: Tool, registries: &Registries) -> Vec<Candidate> {
    let parked = registries.parked.get(&tool);
    let mut out = Candidates::new();
    match tool {
        Tool::Herd => {
            if let Some(reg) = &registries.herd {
                herd_candidates(reg, parked, &mut out);
            }
        }
        Tool::Valet => {
            if let Some(reg) = &registries.valet {
                herd_candidates(reg, parked, &mut out);
            }
        }
        Tool::Lerd => {
            if let Some(reg) = &registries.lerd {
                lerd_candidates(reg, parked, &mut out);
            }
        }
        Tool::Flock => {
            if let Some(reg) = &registries.flock {
                flock_candidates(reg, parked, &mut out);
            }
        }
        Tool::Envkit => {}
    }
    out.into_values().collect()
}

/// The name Yerd will serve a candidate under once imported: a parked child
/// is named after its folder, a linked site after the tool's name.
fn served_name(candidate: &Candidate) -> Option<String> {
    if candidate.conflict.is_some() {
        return None;
    }
    match candidate.kind {
        SiteKind::Parked => candidate
            .dir
            .file_name()
            .and_then(|f| parked_folder_site_name(&f.to_string_lossy())),
        SiteKind::Linked => normalize_site_name(&candidate.name),
    }
}

/// Whether a parked site's folder lies outside the root it was listed under:
/// a symlinked child, which Yerd's parked scan does not serve, so the import
/// links it instead.
fn outside_root(dir: &Path, root: Option<&Path>) -> bool {
    root.is_some_and(|root| !dir.starts_with(root))
}

fn plan_site(
    tool: Tool,
    candidate: Candidate,
    registries: &Registries,
    folder_inputs: &dyn Fn(&Path) -> FolderInputs,
    existing: &ExistingYerd,
    yerd_tld: &str,
) -> Option<BulkSite> {
    let Candidate {
        name,
        dir,
        kind,
        mut conflict,
        root: parked_root,
    } = candidate;
    let name = if let Some(n) = normalize_site_name(&name) {
        n
    } else {
        conflict = conflict.or(Some(Conflict::InvalidName));
        name
    };
    let yerd_name = existing.site_at(&dir).map(str::to_owned);
    let links = kind == SiteKind::Linked || outside_root(&dir, parked_root.as_deref());
    if conflict.is_none() && links && yerd_name.is_none() {
        if let Some(by) = existing.claim(&name, &dir) {
            conflict = Some(Conflict::NameTaken { by });
        }
    }
    let folder = dir
        .file_name()
        .map(|f| f.to_string_lossy().into_owned())
        .unwrap_or_default();
    let derived = yerd_name.clone().unwrap_or_else(|| {
        let derive = if kind == SiteKind::Parked || existing.parks(&dir) {
            parked_folder_site_name
        } else {
            folder_site_name
        };
        derive(&folder).unwrap_or_default()
    });
    let action = match (&conflict, &yerd_name) {
        (None, Some(y)) => SiteAction::AlreadySite {
            yerd_name: y.clone(),
        },
        (None, None) if links => SiteAction::Link,
        _ => SiteAction::Skip,
    };
    if conflict.is_some() {
        return Some(BulkSite {
            name,
            dir,
            kind,
            parked_root: parked_root.clone(),
            action,
            conflict,
            project_file_exists: false,
            translation: None,
        });
    }
    let inputs = folder_inputs(&dir);
    if inputs.has_project_file {
        return Some(BulkSite {
            name,
            dir,
            kind,
            parked_root: parked_root.clone(),
            action,
            conflict,
            project_file_exists: true,
            translation: None,
        });
    }
    let claims = |label: &str| existing.claim(label, &dir);
    let ctx = Ctx {
        yerd_tld,
        derived_name: &derived,
        claims: &claims,
    };
    let translation = translate_with(tool, &dir, &inputs, registries, &ctx, true);
    if !links && !super::has_settings(&translation.file) && translation.unmapped.is_empty() {
        return None;
    }
    Some(BulkSite {
        name,
        dir,
        kind,
        parked_root,
        action,
        conflict,
        project_file_exists: false,
        translation: Some(translation),
    })
}

fn plan_proxy(
    name: &str,
    url: &str,
    secure: bool,
    unmapped: Vec<Unmapped>,
    existing: &ExistingYerd,
    planned: &[String],
) -> BulkProxy {
    let lowered = name.to_ascii_lowercase();
    let conflict = if lowered.contains('.') || validate_proxy_name(&lowered).is_err() {
        Some(Conflict::InvalidName)
    } else if UpstreamTarget::from_url_str(url).is_err() {
        Some(Conflict::InvalidUpstream)
    } else {
        existing
            .sites
            .iter()
            .find(|s| s.name == lowered || s.domains.contains(&lowered))
            .map(|s| Conflict::NameTaken { by: s.name.clone() })
            .or_else(|| {
                planned.contains(&lowered).then(|| Conflict::NameTaken {
                    by: lowered.clone(),
                })
            })
    };
    BulkProxy {
        name: lowered,
        url: url.to_owned(),
        secure,
        conflict,
        unmapped,
    }
}

fn proxies(
    tool: Tool,
    registries: &Registries,
    existing: &ExistingYerd,
    planned: &[String],
) -> Vec<BulkProxy> {
    match tool {
        Tool::Herd => registries
            .herd
            .iter()
            .flat_map(|r| r.proxies.iter())
            .map(|p| plan_proxy(&p.name, &p.url, p.secure, Vec::new(), existing, planned))
            .collect(),
        Tool::Valet => registries
            .valet
            .iter()
            .flat_map(|r| r.proxies.iter())
            .map(|p| plan_proxy(&p.name, &p.url, p.secure, Vec::new(), existing, planned))
            .collect(),
        Tool::Flock => registries
            .flock
            .iter()
            .flat_map(|r| r.proxies.iter())
            .map(|p| {
                let mut notes = Vec::new();
                for (setting, value) in [("command", &p.command), ("dir", &p.dir)] {
                    if !value.is_empty() {
                        notes.push(Unmapped::new(
                            setting,
                            value,
                            UnmappedReason::ProcessFieldIgnored,
                        ));
                    }
                }
                plan_proxy(&p.name, &p.upstream, p.secured, notes, existing, planned)
            })
            .collect(),
        Tool::Lerd | Tool::Envkit => Vec::new(),
    }
}

/// Marks every site the plan would link under a name an earlier site in the
/// plan already links under as `NameTaken`, so the dry run shows the clash
/// instead of the job failing on it. The first site in plan order keeps the
/// name.
fn skip_repeated_links(sites: &mut [BulkSite]) {
    let mut linked: Vec<String> = Vec::new();
    for site in sites
        .iter_mut()
        .filter(|s| s.action == SiteAction::Link && s.conflict.is_none())
    {
        if linked.contains(&site.name) {
            site.conflict = Some(Conflict::NameTaken {
                by: site.name.clone(),
            });
            site.action = SiteAction::Skip;
            site.project_file_exists = false;
            site.translation = None;
        } else {
            linked.push(site.name.clone());
        }
    }
}

/// Plans a bulk import of every site `tool` knows. `folder_inputs` returns
/// the committed files of a folder; `existing` is Yerd's current state with
/// canonical paths on both sides.
#[must_use]
pub fn plan_bulk(
    tool: Tool,
    registries: &Registries,
    folder_inputs: &dyn Fn(&Path) -> FolderInputs,
    existing: &ExistingYerd,
    yerd_tld: &str,
) -> BulkPlan {
    let mut plan = BulkPlan::default();
    if let Some(listing) = registries.parked.get(&tool) {
        for root in &listing.roots {
            if plan.parked.iter().any(|p| p.path == *root) {
                continue;
            }
            plan.parked.push(BulkParked {
                path: root.clone(),
                already_parked: existing.parked_roots.contains(root),
            });
        }
        for missing in &listing.missing {
            plan.unmapped.push(Unmapped::new(
                missing_root_setting(tool),
                missing.to_string_lossy(),
                UnmappedReason::Unreadable {
                    message: String::new(),
                },
            ));
        }
    }
    if let Some(notes) = registries.unreadable.get(&tool) {
        plan.unmapped.extend(notes.iter().cloned());
    }
    let candidates = candidates(tool, registries);
    let mut planned: Vec<String> = candidates.iter().filter_map(served_name).collect();
    plan.sites = candidates
        .into_iter()
        .filter_map(|c| plan_site(tool, c, registries, folder_inputs, existing, yerd_tld))
        .collect();
    skip_repeated_links(&mut plan.sites);
    for site in plan.sites.iter().filter(|s| s.conflict.is_none()) {
        if let Some(t) = &site.translation {
            planned.extend(t.file.name.iter().cloned());
            planned.extend(t.file.domains.iter().map(|d| d.as_str().to_owned()));
        }
    }
    plan.proxies = proxies(tool, registries, existing, &planned);
    plan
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
