//! Wire types for importing per-site settings from another local PHP tool
//! (Laravel Herd, Laravel Valet, Lerd, Flock, `EnvKit`) into `.yerd.toml`.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// A tool whose settings Yerd can import.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MigrationTool {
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

impl MigrationTool {
    /// Every tool, in display order.
    pub const ALL: [MigrationTool; 5] = [
        Self::Herd,
        Self::Valet,
        Self::Lerd,
        Self::Flock,
        Self::Envkit,
    ];

    /// The wire spelling.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Herd => "herd",
            Self::Valet => "valet",
            Self::Lerd => "lerd",
            Self::Flock => "flock",
            Self::Envkit => "envkit",
        }
    }
}

/// A setting that was not imported, with a localised reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationNote {
    /// The tool's own name for the setting.
    pub setting: String,
    /// The value, as text (may be empty).
    pub value: String,
    /// Why it was not imported, in the daemon's language.
    pub reason: String,
}

/// A site with settings another tool can import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationCandidate {
    /// The Yerd site name.
    pub site: String,
    /// The site's folder.
    pub path: PathBuf,
    /// The tools that know it.
    pub tools: Vec<MigrationTool>,
}

/// A parked folder in a bulk import plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationParkedDir {
    /// The folder.
    pub path: PathBuf,
    /// Whether Yerd already parks it.
    pub already_parked: bool,
}

/// What a bulk import does for one site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MigrationSiteAction {
    /// Link the folder.
    Link,
    /// The folder is already a Yerd site.
    AlreadySite,
    /// Parking its folder covers it, or a conflict blocks it.
    Skip,
}

/// One site in a bulk import plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationPlanSite {
    /// The site name.
    pub name: String,
    /// The folder.
    pub path: PathBuf,
    /// What the import does.
    pub action: MigrationSiteAction,
    /// Why it is skipped, in the daemon's language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conflict: Option<String>,
    /// Whether the folder already has a `.yerd.toml` (never overwritten).
    #[serde(default)]
    pub project_file_exists: bool,
    /// The `.yerd.toml` the import writes, when it writes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contents: Option<String>,
    /// Settings that are not imported.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unmapped: Vec<MigrationNote>,
    /// The file's processes, shown before the user trusts them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub processes: Vec<crate::SiteProcessSpec>,
    /// The processes' digest to echo in `trust_processes`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub processes_digest: Option<String>,
}

/// One whole-host proxy in a bulk import plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationPlanProxy {
    /// The proxy name.
    pub name: String,
    /// The upstream URL.
    pub url: String,
    /// Whether it is served over HTTPS.
    pub secure: bool,
    /// Why it is skipped, in the daemon's language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conflict: Option<String>,
    /// Settings that are not imported.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unmapped: Vec<MigrationNote>,
}

/// A bulk import dry run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationPlan {
    /// The tool.
    pub tool: MigrationTool,
    /// Whether the tool's registry was found on this machine.
    pub source_found: bool,
    /// Parked folders to register.
    #[serde(default)]
    pub parked: Vec<MigrationParkedDir>,
    /// Sites to link or configure.
    #[serde(default)]
    pub sites: Vec<MigrationPlanSite>,
    /// Proxies to recreate.
    #[serde(default)]
    pub proxies: Vec<MigrationPlanProxy>,
    /// Notes about the registry itself.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unmapped: Vec<MigrationNote>,
}

/// The translated part of a `MigrationPreview` reply: flattened into it on
/// the wire.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationTranslation {
    /// The `.yerd.toml` text to write.
    pub contents: Option<String>,
    /// Settings that are not imported.
    #[serde(default)]
    pub unmapped: Vec<MigrationNote>,
    /// The translated `[[processes]]`, their digest and whether the site
    /// already trusts them.
    #[serde(flatten, default)]
    pub project_processes: crate::ProjectProcesses,
}
