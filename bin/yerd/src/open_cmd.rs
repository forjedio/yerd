//! `yerd edit [site]` and `yerd term [site]`: open a site's folder in the
//! preferred editor or terminal.
//!
//! The preferences live in the daemon (`GetExternalApps`); detecting and
//! launching the app happen here, on the user's machine, through
//! [`yerd_platform::open_with_preference`], the same chain the desktop app
//! uses. [`run`] is the thin async edge; [`locate`] and [`launch`] are driven
//! by fakes in the tests.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use yerd_ipc::{AppKind, ExternalAppPrefs, Request, Response, SiteEntry};
use yerd_platform::{
    available_apps, open_with_preference, AppLauncher, LaunchOutcome, SystemOpener,
    TerminalLauncher,
};

use crate::map::Rendered;
use crate::transport;

/// Run `yerd edit` (`kind` = editor) or `yerd term` (`kind` = terminal). The
/// filesystem lookup, detection and launch run on blocking threads; only the
/// daemon exchanges stay on the async runtime.
pub async fn run(kind: AppKind, site: Option<&str>, json: bool) -> ExitCode {
    let sites = match transport::exchange(&Request::ListSites).await {
        Ok(Response::Sites { sites }) => sites,
        other => return report_failure(other),
    };
    let wanted = site.map(str::to_owned);
    let located = tokio::task::spawn_blocking(move || {
        let cwd = std::env::current_dir().ok();
        locate(&sites, wanted.as_deref(), cwd.as_deref())
    })
    .await;
    let (name, dir) = match located {
        Ok(Ok(found)) => found,
        Ok(Err(rendered)) => return print(&rendered),
        Err(_) => return unexpected(),
    };
    let prefs = match transport::exchange(&Request::GetExternalApps).await {
        Ok(Response::ExternalApps { prefs }) => *prefs,
        other => return report_failure(other),
    };
    let launched = tokio::task::spawn_blocking(move || {
        launch(
            kind,
            &name,
            &dir,
            &prefs,
            json,
            &yerd_platform::ActiveAppLauncher::new(),
            &yerd_platform::ActiveTerminalLauncher::new(),
            &yerd_platform::ActiveSystemOpener::new(),
        )
    })
    .await;
    match launched {
        Ok(rendered) => print(&rendered),
        Err(_) => unexpected(),
    }
}

/// The named site (matched case-insensitively), or the site containing `cwd`,
/// with its document root. An unknown name exits 1; a directory outside every
/// site exits 2. Paths are canonicalized on the filesystem, so call this off
/// the async runtime.
///
/// # Errors
/// The rendered message and exit code when no site matches.
pub fn locate(
    sites: &[SiteEntry],
    name: Option<&str>,
    cwd: Option<&Path>,
) -> Result<(String, PathBuf), Rendered> {
    locate_with(sites, name, cwd, |path| std::fs::canonicalize(path).ok())
}

/// [`locate`] with the canonicalization injected, so the selection is tested
/// without a filesystem. A path `canonicalize` can't resolve matches nothing.
///
/// # Errors
/// The rendered message and exit code when no site matches.
pub fn locate_with(
    sites: &[SiteEntry],
    name: Option<&str>,
    cwd: Option<&Path>,
    canonicalize: impl Fn(&Path) -> Option<PathBuf>,
) -> Result<(String, PathBuf), Rendered> {
    let found = if let Some(wanted) = name {
        sites
            .iter()
            .find(|entry| entry.site.name().eq_ignore_ascii_case(wanted))
            .ok_or_else(|| failure(crate::t!("cli-open-unknown-site", site = wanted), 1))?
    } else {
        let roots: Vec<(String, PathBuf)> = sites
            .iter()
            .filter_map(|entry| {
                Some((
                    entry.site.name().to_owned(),
                    canonicalize(entry.site.document_root())?,
                ))
            })
            .collect();
        let here = cwd
            .and_then(&canonicalize)
            .and_then(|dir| crate::tinker_cmd::site_for_dir(&roots, &dir).map(str::to_owned));
        here.and_then(|here| sites.iter().find(|entry| entry.site.name() == here))
            .ok_or_else(|| failure(crate::t!("cli-open-no-site-here"), 2))?
    };
    Ok((
        found.site.name().to_owned(),
        found.site.document_root().to_path_buf(),
    ))
}

/// Detect the apps of `kind`, resolve `prefs` for `site` and open `dir`.
#[allow(clippy::too_many_arguments)]
pub fn launch(
    kind: AppKind,
    site: &str,
    dir: &Path,
    prefs: &ExternalAppPrefs,
    json: bool,
    launcher: &impl AppLauncher,
    terminal: &impl TerminalLauncher,
    opener: &impl SystemOpener,
) -> Rendered {
    let (site_override, global) = match kind {
        AppKind::Editor => (
            prefs.site_editors.get(&site.to_lowercase()),
            prefs.editor.as_ref(),
        ),
        AppKind::Terminal => (None, prefs.terminal.as_ref()),
    };
    let available = available_apps(
        launcher,
        kind,
        launcher.detect(kind),
        [site_override, global],
    );
    match open_with_preference(
        kind,
        launcher,
        terminal,
        opener,
        &available,
        site_override,
        global,
        dir,
    ) {
        Ok(outcome) => render(kind, &outcome, site, dir, json),
        Err(e) => failure(e.to_string(), 1),
    }
}

/// Render a successful launch. Human output names the app (or the system
/// default) and adds a stderr note when a chosen app was skipped as not
/// installed; `--json` prints `site`, `path`, `app` (`null` for the system
/// default) and `missing`.
#[must_use]
pub fn render(
    kind: AppKind,
    outcome: &LaunchOutcome,
    site: &str,
    dir: &Path,
    json: bool,
) -> Rendered {
    if json {
        let body = serde_json::json!({
            "site": site,
            "path": dir.display().to_string(),
            "app": outcome.app,
            "missing": outcome.missing,
        });
        return Rendered {
            stdout: serde_json::to_string_pretty(&body).unwrap_or_default(),
            stderr: String::new(),
            code: 0,
        };
    }
    let stdout = match (&outcome.app, kind) {
        (Some(app), _) => crate::t!("cli-open-opened", site = site, app = app.as_str()),
        (None, AppKind::Editor) => crate::t!("cli-open-opened-system-editor", site = site),
        (None, AppKind::Terminal) => crate::t!("cli-open-opened-system-terminal", site = site),
    };
    let stderr = outcome
        .missing
        .as_deref()
        .map_or_else(String::new, |missing| {
            let app = outcome
                .app
                .clone()
                .unwrap_or_else(|| crate::t!("cli-open-system-default"));
            format!(
                "yerd: {}",
                crate::t!("cli-open-fell-back", missing = missing, app = app)
            )
        });
    Rendered {
        stdout,
        stderr,
        code: 0,
    }
}

fn failure(message: String, code: u8) -> Rendered {
    Rendered {
        stdout: String::new(),
        stderr: format!("yerd: {message}"),
        code,
    }
}

/// Report a reply other than the expected one: 1 for a daemon error, 69 when
/// the daemon is down, 74 otherwise.
fn report_failure(reply: Result<Response, crate::ClientError>) -> ExitCode {
    match reply {
        Ok(Response::Error { message, .. }) => {
            eprintln!("yerd: {message}");
            ExitCode::from(1)
        }
        Ok(_) => unexpected(),
        Err(e) => {
            eprintln!("yerd: {}", e.user_message());
            ExitCode::from(if e.is_daemon_down() { 69 } else { 74 })
        }
    }
}

/// An unexpected daemon reply or a failed blocking task: exit 74.
fn unexpected() -> ExitCode {
    eprintln!("yerd: {}", crate::t!("cli-open-unexpected"));
    ExitCode::from(74)
}

fn print(r: &Rendered) -> ExitCode {
    if !r.stdout.is_empty() {
        println!("{}", r.stdout);
    }
    if !r.stderr.is_empty() {
        eprintln!("{}", r.stderr);
    }
    ExitCode::from(r.code)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    use yerd_core::PhpVersion;
    use yerd_ipc::AppChoice;
    use yerd_platform::pure::external_app::spec_for;
    use yerd_platform::{
        DetectedApp, FakeAppLauncher, FakeSystemOpener, FakeTerminalLauncher, LaunchTarget,
    };

    fn site_entry(name: &str, root: &Path) -> SiteEntry {
        SiteEntry {
            php_pinned: false,
            site: yerd_core::Site::linked(name, root.to_path_buf(), PhpVersion::new(8, 3))
                .expect("valid site"),
            is_wordpress: false,
            primary_domain: None,
            domains: Vec::new(),
            apex_shadowed_by: None,
            uses_front_controller: false,
            is_laravel: false,
            favourite: false,
            framework: None,
            added_at: None,
            lan_port: None,
            worktree: None,
        }
    }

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
    fn locate_finds_a_named_site_case_insensitively() {
        let sites = vec![
            site_entry("blog", Path::new("/srv/blog")),
            site_entry("shop", Path::new("/srv/shop")),
        ];
        assert_eq!(
            locate(&sites, Some("Shop"), None).unwrap(),
            ("shop".to_owned(), PathBuf::from("/srv/shop"))
        );
        let unknown = locate(&sites, Some("docs"), None).unwrap_err();
        assert_eq!(unknown.code, 1);
        assert!(unknown.stderr.contains("docs"), "{}", unknown.stderr);
    }

    #[test]
    fn locate_finds_the_deepest_site_containing_the_directory() {
        let sites = vec![
            site_entry("blog", Path::new("/link/blog")),
            site_entry("docs", Path::new("/srv/blog/docs")),
            site_entry("gone", Path::new("/missing/gone")),
        ];
        let canonicalize = |path: &Path| -> Option<PathBuf> {
            if path.starts_with("/missing") {
                return None;
            }
            Some(match path.strip_prefix("/link") {
                Ok(rest) => Path::new("/srv").join(rest),
                Err(_) => path.to_path_buf(),
            })
        };

        let cases = [
            (Some("/link/blog/routes"), Ok("blog")),
            (Some("/srv/blog/docs/guide"), Ok("docs")),
            (Some("/srv/elsewhere"), Err(2)),
            (Some("/missing/gone"), Err(2)),
            (None, Err(2)),
        ];
        for (cwd, want) in cases {
            let got = locate_with(&sites, None, cwd.map(Path::new), canonicalize)
                .map(|(name, _)| name)
                .map_err(|rendered| rendered.code);
            assert_eq!(got.as_deref().map_err(|code| *code), want, "{cwd:?}");
        }
    }

    #[test]
    fn edit_uses_the_site_override_before_the_global_editor() {
        let launcher = FakeAppLauncher::new(vec![known("zed"), known("cursor")]);
        let terminal = FakeTerminalLauncher::new();
        let opener = FakeSystemOpener::new();
        let prefs = ExternalAppPrefs {
            editor: Some(AppChoice::Known { id: "zed".into() }),
            site_editors: [(
                "blog".to_owned(),
                AppChoice::Known {
                    id: "cursor".into(),
                },
            )]
            .into_iter()
            .collect(),
            ..ExternalAppPrefs::default()
        };
        let dir = Path::new("/srv/blog");

        let rendered = launch(
            AppKind::Editor,
            "Blog",
            dir,
            &prefs,
            false,
            &launcher,
            &terminal,
            &opener,
        );

        assert_eq!(rendered.code, 0);
        assert!(rendered.stdout.contains("Cursor"), "{}", rendered.stdout);
        assert!(rendered.stderr.is_empty());
        assert_eq!(
            launcher.launches(),
            vec![("cursor".to_owned(), dir.to_path_buf())]
        );
        assert!(opener.opened().is_empty());
    }

    #[test]
    fn a_missing_custom_editor_falls_back_with_a_note() {
        let launcher = FakeAppLauncher::new(vec![]);
        let terminal = FakeTerminalLauncher::new();
        let opener = FakeSystemOpener::new();
        let prefs = ExternalAppPrefs {
            editor: Some(nova()),
            ..ExternalAppPrefs::default()
        };
        let dir = Path::new("/srv/blog");

        let rendered = launch(
            AppKind::Editor,
            "blog",
            dir,
            &prefs,
            false,
            &launcher,
            &terminal,
            &opener,
        );

        assert_eq!(rendered.code, 0);
        assert!(rendered.stderr.contains("Nova"), "{}", rendered.stderr);
        assert_eq!(opener.opened(), vec![dir.to_path_buf()]);
        assert!(launcher.launches().is_empty());
    }

    #[test]
    fn term_ignores_site_editors_and_uses_the_system_terminal_when_unset() {
        let launcher = FakeAppLauncher::new(vec![known("iterm2")]);
        let terminal = FakeTerminalLauncher::new();
        let opener = FakeSystemOpener::new();
        let prefs = ExternalAppPrefs {
            site_editors: [("blog".to_owned(), AppChoice::Known { id: "zed".into() })]
                .into_iter()
                .collect(),
            ..ExternalAppPrefs::default()
        };
        let dir = Path::new("/srv/blog");

        let rendered = launch(
            AppKind::Terminal,
            "blog",
            dir,
            &prefs,
            false,
            &launcher,
            &terminal,
            &opener,
        );

        assert_eq!(rendered.code, 0);
        assert_eq!(terminal.opened(), vec![dir.to_path_buf()]);
        assert!(launcher.launches().is_empty());
        assert!(opener.opened().is_empty());
    }

    #[test]
    fn a_failing_launch_exits_one() {
        let launcher = FakeAppLauncher::new(vec![known("iterm2")])
            .with_launch_error(std::io::ErrorKind::PermissionDenied);
        let terminal = FakeTerminalLauncher::new();
        let opener = FakeSystemOpener::new();
        let prefs = ExternalAppPrefs {
            terminal: Some(AppChoice::Known {
                id: "iterm2".into(),
            }),
            ..ExternalAppPrefs::default()
        };

        let rendered = launch(
            AppKind::Terminal,
            "blog",
            Path::new("/srv/blog"),
            &prefs,
            false,
            &launcher,
            &terminal,
            &opener,
        );

        assert_eq!(rendered.code, 1);
        assert!(rendered.stderr.starts_with("yerd: "), "{}", rendered.stderr);
        assert!(terminal.opened().is_empty());
    }

    #[test]
    fn render_table() {
        let dir = Path::new("/srv/blog");
        let cases = [
            (AppKind::Editor, Some("Zed"), None, "Zed", false),
            (AppKind::Editor, None, None, "blog", false),
            (AppKind::Terminal, None, None, "blog", false),
            (
                AppKind::Terminal,
                Some("iTerm2"),
                Some("Warp"),
                "iTerm2",
                true,
            ),
            (AppKind::Editor, None, Some("Nova"), "blog", true),
        ];
        for (kind, app, missing, expected_stdout, expects_note) in cases {
            let outcome = LaunchOutcome {
                app: app.map(str::to_owned),
                missing: missing.map(str::to_owned),
            };
            let rendered = render(kind, &outcome, "blog", dir, false);
            assert_eq!(rendered.code, 0);
            assert!(
                rendered.stdout.contains(expected_stdout),
                "{kind:?} {app:?}: {}",
                rendered.stdout
            );
            assert_eq!(
                !rendered.stderr.is_empty(),
                expects_note,
                "{kind:?} {app:?}"
            );
            if let Some(missing) = missing {
                assert!(rendered.stderr.contains(missing), "{}", rendered.stderr);
            }
        }
    }

    #[test]
    fn render_json_carries_the_outcome() {
        let outcome = LaunchOutcome {
            app: None,
            missing: Some("Nova".to_owned()),
        };
        let rendered = render(
            AppKind::Editor,
            &outcome,
            "blog",
            Path::new("/srv/blog"),
            true,
        );
        let value: serde_json::Value = serde_json::from_str(&rendered.stdout).unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "site": "blog",
                "path": "/srv/blog",
                "app": null,
                "missing": "Nova",
            })
        );
        assert!(rendered.stderr.is_empty());
        assert_eq!(rendered.code, 0);
    }
}
