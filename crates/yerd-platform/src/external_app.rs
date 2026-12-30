//! External application detection and launching (editors and terminals).
//!
//! Detection resolves a launch target once; launching consumes that target and
//! never re-scans the host. The app identity is the `id` column of
//! [`crate::pure::external_app::APP_SPECS`], or the stored target of a custom
//! app the user picked.
//!
//! [`open_with_preference`] is the one place the stored preferences turn into
//! a launch. The GUI host and the CLI both call it, so neither reimplements the
//! fallback chain.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use yerd_core::{AppChoice, AppKind};

use crate::error::{IdeErrorReason, TerminalErrorReason};
use crate::opener::SystemOpener;
use crate::pure::external_app::{resolve, AppRef, DesktopApp, DetectedApp, LaunchTarget, Pick};
use crate::terminal::TerminalLauncher;
use crate::PlatformError;

/// Detect installed editors and terminals and open project folders in them.
pub trait AppLauncher {
    /// The known apps of `kind` available on this host, best first.
    fn detect(&self, kind: AppKind) -> Vec<DetectedApp>;

    /// Resolve a user-picked custom app, or `None` when its target is not of
    /// this host's shape or no longer exists.
    fn custom(&self, kind: AppKind, target: &str, name: &str) -> Option<DetectedApp>;

    /// Application entries the user can pick as a custom app. Empty on hosts
    /// that pick custom apps another way.
    fn desktop_apps(&self) -> Vec<DesktopApp>;

    /// Open `dir` in a previously detected or resolved app.
    fn launch(&self, app: &DetectedApp, dir: &Path) -> Result<(), PlatformError>;
}

/// The typed launch failure for `app`: a terminal error for terminals, an IDE
/// error for editors.
#[must_use]
pub fn launch_error(app: &DetectedApp, source: std::io::Error) -> PlatformError {
    match app.kind {
        AppKind::Editor => PlatformError::Ide {
            reason: IdeErrorReason::Launch {
                ide: app.display_name.clone(),
                source,
            },
        },
        AppKind::Terminal => PlatformError::Terminal {
            reason: TerminalErrorReason::Launch {
                terminal: app.display_name.clone(),
                source,
            },
        },
    }
}

/// Test fake with fixed detection lists and custom targets that records every
/// launch.
#[derive(Debug, Default)]
pub struct FakeAppLauncher {
    detected: Vec<DetectedApp>,
    customs: Vec<(String, PathBuf)>,
    desktop: Vec<DesktopApp>,
    launch_error: Option<std::io::ErrorKind>,
    launches: Mutex<Vec<(String, PathBuf)>>,
}

impl FakeAppLauncher {
    /// A fake that reports `detected` (both kinds, filtered per call) and
    /// launches successfully.
    #[must_use]
    pub fn new(detected: Vec<DetectedApp>) -> Self {
        Self {
            detected,
            ..Self::default()
        }
    }

    /// Make the custom `target` resolve to `launch`.
    #[must_use]
    pub fn with_custom(mut self, target: &str, launch: PathBuf) -> Self {
        self.customs.push((target.to_owned(), launch));
        self
    }

    /// Report `apps` from [`AppLauncher::desktop_apps`].
    #[must_use]
    pub fn with_desktop_apps(mut self, apps: Vec<DesktopApp>) -> Self {
        self.desktop = apps;
        self
    }

    /// Fail every launch with `kind`.
    #[must_use]
    pub fn with_launch_error(mut self, kind: std::io::ErrorKind) -> Self {
        self.launch_error = Some(kind);
        self
    }

    /// Every `(id or custom target, dir)` pair passed to
    /// [`AppLauncher::launch`], in order.
    #[must_use]
    pub fn launches(&self) -> Vec<(String, PathBuf)> {
        self.guard().clone()
    }

    /// A poisoned lock still holds the recorded calls, so recover rather than
    /// propagate: this is a test double, not a correctness boundary.
    fn guard(&self) -> MutexGuard<'_, Vec<(String, PathBuf)>> {
        self.launches.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl AppLauncher for FakeAppLauncher {
    fn detect(&self, kind: AppKind) -> Vec<DetectedApp> {
        self.detected
            .iter()
            .filter(|app| app.kind == kind)
            .cloned()
            .collect()
    }

    fn custom(&self, kind: AppKind, target: &str, name: &str) -> Option<DetectedApp> {
        self.customs
            .iter()
            .find(|(found, _)| found == target)
            .map(|(_, launch)| {
                DetectedApp::custom(
                    kind,
                    target,
                    name,
                    LaunchTarget::Application(launch.clone()),
                )
            })
    }

    fn desktop_apps(&self) -> Vec<DesktopApp> {
        self.desktop.clone()
    }

    fn launch(&self, app: &DetectedApp, dir: &Path) -> Result<(), PlatformError> {
        self.guard()
            .push((app.id.as_str().to_owned(), dir.to_path_buf()));
        match self.launch_error {
            None => Ok(()),
            Some(kind) => Err(launch_error(app, std::io::Error::from(kind))),
        }
    }
}

/// `detected` plus the resolution of every stored custom choice in `links`, so
/// [`resolve`] can find them. A custom app that no longer resolves is simply
/// left out and reads as missing.
#[must_use]
pub fn available_apps(
    launcher: &impl AppLauncher,
    kind: AppKind,
    detected: Vec<DetectedApp>,
    links: [Option<&AppChoice>; 2],
) -> Vec<DetectedApp> {
    let mut available = detected;
    for link in links.into_iter().flatten() {
        let AppChoice::Custom { target, name } = link else {
            continue;
        };
        if available
            .iter()
            .any(|app| matches!(&app.id, AppRef::Custom(found) if found == target))
        {
            continue;
        }
        if let Some(app) = launcher.custom(kind, target, name) {
            available.push(app);
        }
    }
    available
}

/// What [`open_with_preference`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaunchOutcome {
    /// Display name of the app that was launched, or `None` for the system
    /// default.
    pub app: Option<String>,
    /// Name of a stored choice that was skipped because it is not installed.
    pub missing: Option<String>,
}

/// Resolve the stored preferences for `kind` against `available` and open
/// `dir` in the pick. The system default is the folder opener for editors and
/// the default terminal for terminals.
///
/// A launch failure of the picked app is returned rather than falling back:
/// the app is installed, and quietly opening another one would hide the error.
///
/// The three launchers are separate traits so each stays fakeable on its own.
#[allow(clippy::too_many_arguments)]
pub fn open_with_preference(
    kind: AppKind,
    launcher: &impl AppLauncher,
    terminal: &impl TerminalLauncher,
    opener: &impl SystemOpener,
    available: &[DetectedApp],
    site_override: Option<&AppChoice>,
    global: Option<&AppChoice>,
    dir: &Path,
) -> Result<LaunchOutcome, PlatformError> {
    let resolution = resolve(kind, site_override, global, available);
    let app = match resolution.pick {
        Pick::App(app) => {
            launcher.launch(app, dir)?;
            Some(app.display_name.clone())
        }
        Pick::System => {
            match kind {
                AppKind::Editor => opener.open_path(dir)?,
                AppKind::Terminal => terminal.open_terminal(dir)?,
            }
            None
        }
    };
    Ok(LaunchOutcome {
        app,
        missing: resolution.missing,
    })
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

    use crate::opener::FakeSystemOpener;
    use crate::pure::external_app::spec_for;
    use crate::terminal::FakeTerminalLauncher;

    fn known(id: &'static str) -> DetectedApp {
        DetectedApp::known(
            spec_for(id).unwrap(),
            LaunchTarget::Cli(PathBuf::from(format!("/usr/bin/{id}"))),
        )
    }

    fn nova() -> AppChoice {
        AppChoice::Custom {
            target: "/Applications/Nova.app".to_owned(),
            name: "Nova".to_owned(),
        }
    }

    #[test]
    fn available_apps_appends_resolvable_customs_once() {
        let launcher = FakeAppLauncher::new(vec![]).with_custom(
            "/Applications/Nova.app",
            PathBuf::from("/Applications/Nova.app"),
        );
        let choice = nova();
        let missing = AppChoice::Custom {
            target: "/Applications/Gone.app".to_owned(),
            name: "Gone".to_owned(),
        };
        let available = available_apps(
            &launcher,
            AppKind::Editor,
            vec![known("zed")],
            [Some(&choice), Some(&choice)],
        );
        assert_eq!(available.len(), 2);
        assert_eq!(available[1].display_name, "Nova");

        let none = available_apps(&launcher, AppKind::Editor, vec![], [Some(&missing), None]);
        assert!(none.is_empty());
    }

    #[test]
    fn open_with_preference_launches_a_known_editor() {
        let launcher = FakeAppLauncher::new(vec![]);
        let terminal = FakeTerminalLauncher::new();
        let opener = FakeSystemOpener::new();
        let available = vec![known("zed")];
        let global = AppChoice::Known {
            id: "zed".to_owned(),
        };
        let outcome = open_with_preference(
            AppKind::Editor,
            &launcher,
            &terminal,
            &opener,
            &available,
            None,
            Some(&global),
            Path::new("/srv/blog"),
        )
        .unwrap();
        assert_eq!(
            outcome,
            LaunchOutcome {
                app: Some("Zed".to_owned()),
                missing: None
            }
        );
        assert_eq!(
            launcher.launches(),
            vec![("zed".to_owned(), PathBuf::from("/srv/blog"))]
        );
        assert!(opener.opened().is_empty());
    }

    #[test]
    fn open_with_preference_falls_back_to_the_opener_for_a_missing_custom() {
        let launcher = FakeAppLauncher::new(vec![]);
        let terminal = FakeTerminalLauncher::new();
        let opener = FakeSystemOpener::new();
        let choice = nova();
        let available = available_apps(&launcher, AppKind::Editor, vec![], [Some(&choice), None]);
        let outcome = open_with_preference(
            AppKind::Editor,
            &launcher,
            &terminal,
            &opener,
            &available,
            Some(&choice),
            None,
            Path::new("/srv/blog"),
        )
        .unwrap();
        assert_eq!(
            outcome,
            LaunchOutcome {
                app: None,
                missing: Some("Nova".to_owned())
            }
        );
        assert_eq!(opener.opened(), vec![PathBuf::from("/srv/blog")]);
        assert!(launcher.launches().is_empty());
        assert!(terminal.opened().is_empty());
    }

    #[test]
    fn open_with_preference_uses_the_default_terminal_when_unset() {
        let launcher = FakeAppLauncher::new(vec![known("kitty")]);
        let terminal = FakeTerminalLauncher::new();
        let opener = FakeSystemOpener::new();
        let available = launcher.detect(AppKind::Terminal);
        let outcome = open_with_preference(
            AppKind::Terminal,
            &launcher,
            &terminal,
            &opener,
            &available,
            None,
            None,
            Path::new("/srv/blog"),
        )
        .unwrap();
        assert_eq!(outcome, LaunchOutcome::default());
        assert_eq!(terminal.opened(), vec![PathBuf::from("/srv/blog")]);
        assert!(launcher.launches().is_empty());
        assert!(opener.opened().is_empty());
    }

    #[test]
    fn open_with_preference_returns_a_launch_failure() {
        let launcher =
            FakeAppLauncher::new(vec![]).with_launch_error(std::io::ErrorKind::PermissionDenied);
        let terminal = FakeTerminalLauncher::new();
        let opener = FakeSystemOpener::new();
        let available = vec![known("zed")];
        let global = AppChoice::Known {
            id: "zed".to_owned(),
        };
        let error = open_with_preference(
            AppKind::Editor,
            &launcher,
            &terminal,
            &opener,
            &available,
            None,
            Some(&global),
            Path::new("/srv/blog"),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            PlatformError::Ide {
                reason: IdeErrorReason::Launch { ref ide, .. }
            } if ide == "Zed"
        ));
        assert!(opener.opened().is_empty());
    }

    #[test]
    fn a_failing_terminal_launch_is_a_terminal_error() {
        let launcher = FakeAppLauncher::new(vec![]).with_launch_error(std::io::ErrorKind::NotFound);
        let error = launcher
            .launch(&known("kitty"), Path::new("/srv/blog"))
            .unwrap_err();
        assert!(matches!(
            error,
            PlatformError::Terminal {
                reason: TerminalErrorReason::Launch { ref terminal, .. }
            } if terminal == "Kitty"
        ));
    }

    #[test]
    fn fake_reports_detection_per_kind_and_desktop_apps() {
        let launcher =
            FakeAppLauncher::new(vec![known("zed"), known("kitty")]).with_desktop_apps(vec![
                DesktopApp {
                    id: "org.gnome.Ptyxis.desktop".to_owned(),
                    name: "Ptyxis".to_owned(),
                },
            ]);
        assert_eq!(launcher.detect(AppKind::Editor), vec![known("zed")]);
        assert_eq!(launcher.detect(AppKind::Terminal), vec![known("kitty")]);
        assert_eq!(launcher.desktop_apps().len(), 1);
        assert!(launcher
            .custom(AppKind::Editor, "/Applications/Nova.app", "Nova")
            .is_none());
    }
}
