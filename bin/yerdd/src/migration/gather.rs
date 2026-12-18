//! Reads other tools' registries and a project's committed files through
//! [`ImportFs`] into the pure translator inputs. Every read is capped and
//! contained in its tool root or project folder; nothing is executed. Sync:
//! callers run it on the blocking pool.

use std::path::{Path, PathBuf};

use yerd_config::import::{
    flock, lerd, valet, FolderInputs, ParkedListing, Registries, Tool, Unmapped, UnmappedReason,
    COMMITTED_FILES, COMMITTED_MAX_BYTES, FLOCKRC, MAX_ANCESTORS, MAX_DIR_ENTRIES,
    NGINX_HEAD_BYTES, REGISTRY_MAX_BYTES,
};
use yerd_config::{ImportError, PROJECT_FILE_NAME};
use yerd_core::Language;
use yerd_i18n::tr;
use yerd_platform::pure::import_roots::{source_roots, SourceRoots};
use yerd_platform::pure::shell_profile::HostOs;
use yerd_platform::{EntryKind, ImportFs, ReadOutcome};

/// Node pin files, in the order Yerd reads them.
const NODE_PIN_FILES: [&str; 2] = [".nvmrc", ".node-version"];

#[cfg(target_os = "macos")]
const HOST_OS: Option<HostOs> = Some(HostOs::MacOs);

#[cfg(target_os = "linux")]
const HOST_OS: Option<HostOs> = Some(HostOs::Linux);

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
const HOST_OS: Option<HostOs> = None;

/// The other tools' roots on this machine, or `None` without a home.
fn roots(fs: &dyn ImportFs) -> Option<(PathBuf, SourceRoots)> {
    let home = fs.home()?;
    let roots = source_roots(HOST_OS, &home, |key| fs.env(key));
    Some((home, roots))
}

/// The bytes of a read: `None` when missing, a localised reason when it is
/// unreadable.
fn bytes_of(lang: Language, outcome: ReadOutcome) -> Result<Option<Vec<u8>>, String> {
    match outcome {
        ReadOutcome::Missing => Ok(None),
        ReadOutcome::Bytes(bytes) => Ok(Some(bytes)),
        ReadOutcome::TooLarge => Err(tr!(lang, "daemon-migrate-read-too-large")),
        ReadOutcome::Refused => Err(tr!(lang, "daemon-migrate-read-refused")),
        ReadOutcome::Error(message) => Err(message),
    }
}

/// The committed files of project folder `dir`, its parents' `.flockrc` files
/// and its Node pin.
pub(crate) fn folder_inputs(fs: &dyn ImportFs, dir: &Path, lang: Language) -> FolderInputs {
    let mut inputs = FolderInputs::default();
    for name in COMMITTED_FILES {
        let outcome = fs.read_capped(dir, &dir.join(name), COMMITTED_MAX_BYTES);
        match bytes_of(lang, outcome) {
            Ok(None) => {}
            Ok(Some(bytes)) => {
                inputs.files.insert(name.to_owned(), Ok(bytes));
            }
            Err(message) => {
                inputs.files.insert(name.to_owned(), Err(message));
            }
        }
    }
    for parent in dir.ancestors().skip(1).take(MAX_ANCESTORS) {
        let outcome = fs.read_capped(parent, &parent.join(FLOCKRC), COMMITTED_MAX_BYTES);
        if let ReadOutcome::Bytes(bytes) = outcome {
            inputs.ancestor_flockrc.push(bytes);
        }
    }
    inputs.node_pin = NODE_PIN_FILES
        .iter()
        .find_map(
            |name| match fs.read_capped(dir, &dir.join(name), COMMITTED_MAX_BYTES) {
                ReadOutcome::Missing => None,
                other => Some(other),
            },
        )
        .and_then(|outcome| match outcome {
            ReadOutcome::Bytes(bytes) => String::from_utf8(bytes).ok(),
            _ => None,
        })
        .and_then(|text| yerd_core::node::parse_project_selector(&text).ok());
    let project_file = fs.read_capped(
        dir,
        &dir.join(PROJECT_FILE_NAME),
        yerd_config::PROJECT_FILE_MAX_BYTES,
    );
    inputs.has_project_file = !matches!(project_file, ReadOutcome::Missing);
    inputs.project_name = match project_file {
        ReadOutcome::Bytes(bytes) => String::from_utf8(bytes)
            .ok()
            .and_then(|text| yerd_config::ProjectFile::from_toml(&text).ok())
            .and_then(|file| file.name),
        _ => None,
    };
    inputs
}

/// Every tool's registry found on this machine.
pub(crate) fn registries(fs: &dyn ImportFs, lang: Language) -> Registries {
    let mut out = Registries::default();
    let Some((home, roots)) = roots(fs) else {
        return out;
    };
    if let Some(root) = &roots.herd {
        out.herd = valet_family_registry(fs, root, Tool::Herd, lang, &mut out);
    }
    if let Some(root) = &roots.valet {
        out.valet = valet_family_registry(fs, root, Tool::Valet, lang, &mut out);
    }
    lerd_registry(fs, &roots, &home, lang, &mut out);
    if let Some(root) = &roots.flock {
        flock_registry(fs, root, &home, lang, &mut out);
    }
    out
}

fn unreadable(out: &mut Registries, tool: Tool, file: &str, message: String) {
    out.unreadable.entry(tool).or_default().push(Unmapped::new(
        file,
        String::new(),
        UnmappedReason::Unreadable { message },
    ));
}

fn error_file(e: &ImportError) -> String {
    match e {
        ImportError::TooLarge { file, .. }
        | ImportError::NotUtf8 { file }
        | ImportError::Yaml { file, .. }
        | ImportError::Json { file, .. } => file.clone(),
        _ => String::new(),
    }
}

fn expand_home(raw: &str, home: &Path) -> PathBuf {
    match raw.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None if raw == "~" => home.to_path_buf(),
        None => PathBuf::from(raw),
    }
}

/// Canonical parked roots and, with `children`, the project folders directly
/// under them: directories, and symlinks that resolve to directories.
fn listing(
    fs: &dyn ImportFs,
    configured: Vec<PathBuf>,
    silent_missing: bool,
    children: bool,
    skip_dot: bool,
) -> ParkedListing {
    let mut out = ParkedListing::default();
    for raw in configured {
        let Some(root) = fs.canonicalize(&raw) else {
            if !silent_missing {
                out.missing.push(raw);
            }
            continue;
        };
        if out.roots.contains(&root) {
            continue;
        }
        if children {
            for entry in fs.list_dir(&root, MAX_DIR_ENTRIES) {
                if skip_dot && entry.name.starts_with('.') {
                    continue;
                }
                let child = root.join(&entry.name);
                let dir = match entry.kind {
                    EntryKind::Dir => fs.canonicalize(&child),
                    EntryKind::Symlink => fs.resolve_dir_link(&child),
                    EntryKind::File => None,
                };
                if let Some(dir) = dir {
                    if entry.kind == EntryKind::Symlink {
                        out.linked_children.insert(out.children.len());
                        out.child_roots
                            .entry(dir.clone())
                            .or_insert_with(|| root.clone());
                    } else {
                        out.child_roots.insert(dir.clone(), root.clone());
                    }
                    out.children.push((entry.name, dir));
                }
            }
        }
        out.roots.push(root);
    }
    out
}

/// Reads a Valet-family registry (Herd's or Valet's) under `root`, records
/// its parked listing and any unreadable file under `tool`, and returns it.
fn valet_family_registry(
    fs: &dyn ImportFs,
    root: &Path,
    tool: Tool,
    lang: Language,
    out: &mut Registries,
) -> Option<valet::Registry> {
    let config = root.join("config.json");
    let config_json = match bytes_of(lang, fs.read_capped(root, &config, REGISTRY_MAX_BYTES)) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return None,
        Err(message) => {
            unreadable(out, tool, "config.json", message);
            return None;
        }
    };
    let sites_dir = root.join("Sites");
    let links = fs
        .list_dir(&sites_dir, MAX_DIR_ENTRIES)
        .into_iter()
        .filter_map(|e| {
            let target = fs.resolve_dir_link(&sites_dir.join(&e.name))?;
            Some((e.name, target))
        })
        .collect();
    let certificates = fs
        .list_dir(&root.join("Certificates"), MAX_DIR_ENTRIES)
        .into_iter()
        .filter(|e| e.kind == EntryKind::File)
        .map(|e| e.name)
        .collect();
    let nginx_dir = root.join("Nginx");
    let nginx = fs
        .list_dir(&nginx_dir, MAX_DIR_ENTRIES)
        .into_iter()
        .filter(|e| e.kind == EntryKind::File)
        .filter_map(|e| {
            let max = NGINX_HEAD_BYTES.saturating_add(1);
            match fs.read_head(root, &nginx_dir.join(&e.name), max) {
                ReadOutcome::Bytes(bytes) => Some((e.name, bytes)),
                _ => None,
            }
        })
        .collect();
    let input = valet::RegistryInput {
        config_json,
        links,
        certificates,
        nginx,
    };
    match valet::Registry::parse(input) {
        Ok(reg) => {
            let sites_canonical = fs.canonicalize(&sites_dir);
            let configured = reg
                .paths
                .iter()
                .map(PathBuf::from)
                .filter(|p| {
                    *p != sites_dir
                        && (sites_canonical.is_none() || fs.canonicalize(p) != sites_canonical)
                })
                .collect();
            out.parked
                .insert(tool, listing(fs, configured, false, true, false));
            Some(reg)
        }
        Err(e) => {
            unreadable(out, tool, &error_file(&e), e.to_string());
            None
        }
    }
}

fn read_registry_file(
    fs: &dyn ImportFs,
    root: Option<&PathBuf>,
    name: &str,
    lang: Language,
) -> Result<Option<Vec<u8>>, String> {
    match root {
        Some(root) => bytes_of(
            lang,
            fs.read_capped(root, &root.join(name), REGISTRY_MAX_BYTES),
        ),
        None => Ok(None),
    }
}

fn lerd_registry(
    fs: &dyn ImportFs,
    roots: &SourceRoots,
    home: &Path,
    lang: Language,
    out: &mut Registries,
) {
    let config = read_registry_file(fs, roots.lerd_config.as_ref(), "config.yaml", lang);
    let sites = read_registry_file(fs, roots.lerd_data.as_ref(), "sites.yaml", lang);
    let (config, sites) = match (config, sites) {
        (Ok(None), Ok(None)) => return,
        (Err(message), _) => {
            unreadable(out, Tool::Lerd, "config.yaml", message);
            return;
        }
        (_, Err(message)) => {
            unreadable(out, Tool::Lerd, "sites.yaml", message);
            return;
        }
        (Ok(config), Ok(sites)) => (config, sites),
    };
    match lerd::Registry::parse(config.as_deref(), sites.as_deref()) {
        Ok(mut reg) => {
            for site in &mut reg.sites {
                site.canonical_path = fs.canonicalize(&site.path);
                site.canonical_parent = site.path.parent().and_then(|p| fs.canonicalize(p));
                site.raw_is_link = fs.resolve_dir_link(&site.path).is_some();
            }
            let (dirs, defaulted) = reg.global.parked_roots(home);
            out.parked
                .insert(Tool::Lerd, listing(fs, dirs, defaulted, false, false));
            out.lerd = Some(reg);
        }
        Err(e) => unreadable(out, Tool::Lerd, &error_file(&e), e.to_string()),
    }
}

fn flock_registry(
    fs: &dyn ImportFs,
    root: &Path,
    home: &Path,
    lang: Language,
    out: &mut Registries,
) {
    let config = root.join("config.json");
    let bytes = match bytes_of(lang, fs.read_capped(root, &config, REGISTRY_MAX_BYTES)) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return,
        Err(message) => {
            unreadable(out, Tool::Flock, "config.json", message);
            return;
        }
    };
    match flock::Registry::parse(&bytes) {
        Ok(mut reg) => {
            for site in &mut reg.sites {
                site.canonical_path = fs.canonicalize(&site.path);
                site.canonical_parent = site.path.parent().and_then(|p| fs.canonicalize(p));
                site.raw_is_link = fs.resolve_dir_link(&site.path).is_some();
            }
            let dirs = reg.parked.iter().map(|p| expand_home(p, home)).collect();
            out.parked
                .insert(Tool::Flock, listing(fs, dirs, false, true, true));
            out.flock = Some(reg);
        }
        Err(e) => unreadable(out, Tool::Flock, &error_file(&e), e.to_string()),
    }
}
