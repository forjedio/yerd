//! Pure model for the preferred external applications (editor and terminal).
//!
//! The daemon stores which app opens a project folder for each [`AppKind`],
//! plus optional per-site editor overrides ([`ExternalAppPrefs`]). A stored
//! choice ([`AppChoice`]) is the system default, a catalogue app by id, or a
//! custom app the user picked: a `.app` bundle path on macOS or a desktop-file
//! id on Linux.
//!
//! These serde types are deliberately permissive (no `deny_unknown_fields`) so
//! they are safe on the IPC wire; `yerd-config` keeps its own strict mirrors.
//! Validation never checks the host OS: a config can move between machines,
//! and a target that does not resolve here simply reads as "not installed".
//!
//! This module is pure: no I/O, no clock, no environment reads.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Longest accepted custom-app display name, in characters.
pub const MAX_CUSTOM_NAME_CHARS: usize = 128;

/// Which kind of external application a preference is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppKind {
    /// Opens a project folder for editing.
    Editor,
    /// Opens a shell in a project folder.
    Terminal,
}

impl AppKind {
    /// The wire and config spelling (`editor`, `terminal`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Editor => "editor",
            Self::Terminal => "terminal",
        }
    }
}

/// A stored choice for one preference slot.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AppChoice {
    /// The host's default handler: the folder opener for editors, the default
    /// terminal for terminals.
    System,
    /// A catalogue app, by its stable id.
    Known {
        /// Catalogue id, for example `phpstorm` or `iterm2`.
        id: String,
    },
    /// An app the user picked outside the catalogue.
    Custom {
        /// An absolute `.app` bundle path (macOS) or a desktop-file id (Linux).
        target: String,
        /// The name shown to the user.
        name: String,
    },
}

/// How a custom app's `target` is resolved on the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomTarget<'a> {
    /// An absolute path to a macOS `.app` bundle.
    Bundle(&'a str),
    /// A freedesktop desktop-file id such as `org.gnome.Ptyxis.desktop`.
    DesktopId(&'a str),
}

/// Why an [`AppChoice`] was rejected.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AppChoiceError {
    /// A catalogue choice had an empty id.
    #[error("app id must not be empty")]
    EmptyId,
    /// A custom target is neither an absolute `.app` path nor a desktop-file id.
    #[error("custom app target {0:?} must be an absolute .app path or a .desktop id")]
    InvalidTarget(String),
    /// A custom app name was empty.
    #[error("custom app name must not be empty")]
    EmptyName,
    /// A custom app name was longer than [`MAX_CUSTOM_NAME_CHARS`].
    #[error("custom app name is longer than {MAX_CUSTOM_NAME_CHARS} characters")]
    NameTooLong,
}

impl AppChoice {
    /// The resolvable form of a custom target, or `None` for any other choice
    /// or a target of neither shape.
    #[must_use]
    pub fn custom_target(&self) -> Option<CustomTarget<'_>> {
        match self {
            Self::Custom { target, .. } => classify_custom_target(target),
            Self::System | Self::Known { .. } => None,
        }
    }

    /// Check the choice's shape.
    ///
    /// # Errors
    /// [`AppChoiceError`] naming the first rule the choice breaks.
    pub fn validate(&self) -> Result<(), AppChoiceError> {
        match self {
            Self::Known { id } if id.trim().is_empty() => Err(AppChoiceError::EmptyId),
            Self::System | Self::Known { .. } => Ok(()),
            Self::Custom { target, name } => {
                if classify_custom_target(target).is_none() {
                    return Err(AppChoiceError::InvalidTarget(target.clone()));
                }
                validate_custom_name(name)
            }
        }
    }
}

/// Check a custom app display name: non-empty after trimming and at most
/// [`MAX_CUSTOM_NAME_CHARS`] characters.
///
/// # Errors
/// [`AppChoiceError::EmptyName`] or [`AppChoiceError::NameTooLong`].
pub fn validate_custom_name(name: &str) -> Result<(), AppChoiceError> {
    if name.trim().is_empty() {
        return Err(AppChoiceError::EmptyName);
    }
    if name.chars().count() > MAX_CUSTOM_NAME_CHARS {
        return Err(AppChoiceError::NameTooLong);
    }
    Ok(())
}

/// Whether `id` has the shape of a desktop-file id: no `/`, and a non-empty
/// stem before `.desktop`.
#[must_use]
pub fn is_desktop_id(id: &str) -> bool {
    !id.contains('/')
        && id
            .strip_suffix(".desktop")
            .is_some_and(|stem| !stem.is_empty())
}

fn ends_with_ignore_ascii_case(value: &str, suffix: &str) -> bool {
    value
        .len()
        .checked_sub(suffix.len())
        .and_then(|start| value.get(start..))
        .is_some_and(|tail| tail.eq_ignore_ascii_case(suffix))
}

fn is_bundle_path(target: &str) -> bool {
    target.starts_with('/')
        && target.len() > ".app".len() + 1
        && ends_with_ignore_ascii_case(target, ".app")
}

/// Classify a custom app target as a bundle path or a desktop-file id, or
/// `None` when it is neither.
#[must_use]
pub fn classify_custom_target(target: &str) -> Option<CustomTarget<'_>> {
    if is_bundle_path(target) {
        Some(CustomTarget::Bundle(target))
    } else if is_desktop_id(target) {
        Some(CustomTarget::DesktopId(target))
    } else {
        None
    }
}

/// The stored external-app preferences. `None` means "auto": the best detected
/// editor, or the system default terminal.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExternalAppPrefs {
    /// Global editor choice.
    pub editor: Option<AppChoice>,
    /// Global terminal choice.
    pub terminal: Option<AppChoice>,
    /// Per-site editor overrides, keyed by lowercase site name.
    pub site_editors: BTreeMap<String, AppChoice>,
}

impl ExternalAppPrefs {
    /// Whether no slot holds a choice.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.editor.is_none() && self.terminal.is_none() && self.site_editors.is_empty()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn custom(target: &str, name: &str) -> AppChoice {
        AppChoice::Custom {
            target: target.to_owned(),
            name: name.to_owned(),
        }
    }

    #[test]
    fn validate_accepts_and_rejects_by_rule() {
        let long_name = "x".repeat(MAX_CUSTOM_NAME_CHARS + 1);
        let max_name = "x".repeat(MAX_CUSTOM_NAME_CHARS);
        let cases = [
            (AppChoice::System, Ok(())),
            (
                AppChoice::Known {
                    id: "zed".to_owned(),
                },
                Ok(()),
            ),
            (
                AppChoice::Known { id: String::new() },
                Err(AppChoiceError::EmptyId),
            ),
            (custom("/Applications/Nova.app", "Nova"), Ok(())),
            (custom("/Applications/Nova.APP", "Nova"), Ok(())),
            (custom("org.gnome.Ptyxis.desktop", "Ptyxis"), Ok(())),
            (
                custom("Applications/Nova.app", "Nova"),
                Err(AppChoiceError::InvalidTarget(
                    "Applications/Nova.app".to_owned(),
                )),
            ),
            (
                custom("foo.desktop/x", "Foo"),
                Err(AppChoiceError::InvalidTarget("foo.desktop/x".to_owned())),
            ),
            (
                custom("foo.txt", "Foo"),
                Err(AppChoiceError::InvalidTarget("foo.txt".to_owned())),
            ),
            (
                custom(".desktop", "Foo"),
                Err(AppChoiceError::InvalidTarget(".desktop".to_owned())),
            ),
            (
                custom("", "Foo"),
                Err(AppChoiceError::InvalidTarget(String::new())),
            ),
            (
                custom("/Applications/Nova.app", ""),
                Err(AppChoiceError::EmptyName),
            ),
            (
                custom("/Applications/Nova.app", "   "),
                Err(AppChoiceError::EmptyName),
            ),
            (custom("/Applications/Nova.app", &max_name), Ok(())),
            (
                custom("/Applications/Nova.app", &long_name),
                Err(AppChoiceError::NameTooLong),
            ),
        ];
        for (choice, expected) in cases {
            assert_eq!(choice.validate(), expected, "{choice:?}");
        }
    }

    #[test]
    fn custom_target_classifies_bundles_and_desktop_ids() {
        assert_eq!(
            custom("/Applications/Nova.app", "Nova").custom_target(),
            Some(CustomTarget::Bundle("/Applications/Nova.app"))
        );
        assert_eq!(
            custom("org.gnome.Ptyxis.desktop", "Ptyxis").custom_target(),
            Some(CustomTarget::DesktopId("org.gnome.Ptyxis.desktop"))
        );
        assert_eq!(custom("foo.txt", "Foo").custom_target(), None);
        assert_eq!(AppChoice::System.custom_target(), None);
        assert_eq!(
            AppChoice::Known {
                id: "zed".to_owned()
            }
            .custom_target(),
            None
        );
    }

    #[test]
    fn app_kind_spellings() {
        assert_eq!(AppKind::Editor.as_str(), "editor");
        assert_eq!(AppKind::Terminal.as_str(), "terminal");
    }

    #[test]
    fn prefs_is_empty_tracks_every_slot() {
        let mut prefs = ExternalAppPrefs::default();
        assert!(prefs.is_empty());
        prefs.terminal = Some(AppChoice::System);
        assert!(!prefs.is_empty());
        prefs.terminal = None;
        prefs
            .site_editors
            .insert("blog".to_owned(), AppChoice::System);
        assert!(!prefs.is_empty());
    }
}
