//! Laravel Herd: the committed `herd.yml`, Valet's `.valetrc`/`.valetphprc`
//! (when Herd knows the folder), and Herd's copy of the Valet-family registry
//! (see [`super::valet`]).
//!
//! Herd's live state wins over what `herd init` would apply, so an isolation
//! marker beats `herd.yml php`, and a certificate beats `herd.yml secured`.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::valet::{identity, shared, Registry, Shared};
use super::{
    add_domain, add_service, finish, parse_yaml, read_yaml, report_keys, unknown_yaml_keys, Ctx,
    FolderInputs, ParkedListing, Scalar, Translation, COMMITTED_MAX_BYTES, HERD_YML,
};

#[derive(Debug, Default, Deserialize)]
struct ManifestWire {
    name: Option<String>,
    php: Option<Scalar>,
    secured: Option<bool>,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    services: BTreeMap<String, Option<ServiceWire>>,
}

const MANIFEST_KEYS: [&str; 5] = ["name", "php", "secured", "aliases", "services"];

#[derive(Debug, Default, Deserialize)]
struct ServiceWire {
    version: Option<Scalar>,
}

/// `services.<name>` as plain values, to find the fields besides `version`.
/// `ServiceWire` holds a [`Scalar`], so it cannot collect them with `flatten`.
#[derive(Debug, Default, Deserialize)]
struct ServiceFieldsWire {
    #[serde(default)]
    services: BTreeMap<String, Option<BTreeMap<String, serde_json::Value>>>,
}

/// `services.<name>.<field>` for every service field other than `version`.
fn extra_service_fields(inputs: &FolderInputs) -> Vec<String> {
    let Some(Ok(bytes)) = inputs.get(HERD_YML) else {
        return Vec::new();
    };
    parse_yaml::<Option<ServiceFieldsWire>>(HERD_YML, bytes, COMMITTED_MAX_BYTES)
        .ok()
        .flatten()
        .unwrap_or_default()
        .services
        .into_iter()
        .flat_map(|(name, fields)| {
            fields
                .unwrap_or_default()
                .into_keys()
                .filter(|field| field != "version")
                .map(move |field| format!("services.{name}.{field}"))
        })
        .collect()
}

/// Whether Herd knows `dir`: its registry names it, or it has a `herd.yml`.
/// Only then are `.valetrc`/`.valetphprc` read as Herd's.
#[must_use]
pub fn knows(
    dir: &Path,
    inputs: &FolderInputs,
    registry: Option<&Registry>,
    parked: Option<&ParkedListing>,
) -> bool {
    inputs.files.contains_key(HERD_YML) || !identity(dir, registry, parked).is_empty()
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
    let mut manifest_notes = Vec::new();
    let manifest: Option<ManifestWire> = read_yaml(inputs, HERD_YML, &mut manifest_notes);
    let manifest = manifest.unwrap_or_default();
    let use_rc = knows(dir, inputs, registry, parked);
    let Shared {
        mut file,
        unmapped: shared_notes,
        certified,
        ..
    } = shared(
        dir,
        inputs,
        registry,
        parked,
        manifest.php.as_ref().map(|p| ("php", p.text())),
        use_rc,
    );
    let mut unmapped = manifest_notes;
    unmapped.extend(shared_notes);
    let tld = registry.map_or(super::valet::DEFAULT_TLD, |r| r.tld.as_str());
    if file.name.is_none() {
        file.name.clone_from(&manifest.name);
    }
    file.secure = if certified {
        Some(true)
    } else {
        manifest.secured
    };
    for alias in &manifest.aliases {
        add_domain(&mut file, &mut unmapped, "aliases", alias, tld);
    }
    for (name, service) in &manifest.services {
        let version = service
            .as_ref()
            .and_then(|s| s.version.as_ref())
            .map(Scalar::text);
        add_service(
            &mut file,
            &mut unmapped,
            "services",
            name,
            version.as_deref(),
        );
    }
    let mut rest = extra_service_fields(inputs);
    rest.extend(unknown_yaml_keys(inputs, HERD_YML, &MANIFEST_KEYS));
    report_keys(rest.iter(), &mut unmapped);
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
