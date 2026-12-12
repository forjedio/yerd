//! The desktop app's interface language.
//!
//! The daemon owns the setting; this module keeps a process-wide copy so the
//! tray, the native menus and window titles render without a round trip. It
//! is seeded at startup from `yerd.toml`, else the OS locale, so the very first
//! screen is already localised, and then follows the daemon: the tray poller
//! reports each `StatusReport.language` through [`observe`]. A change rebuilds
//! the macOS app menu, retitles the auxiliary windows and emits
//! `language-changed` to every webview (the dumps and mails windows do not
//! poll the daemon themselves).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::{AppHandle, Emitter, Manager};
use yerd_core::Language;
use yerd_i18n::LanguageCell;
use yerd_platform::{ActiveLocaleSource, LocaleSource};

static LANG: LanguageCell = LanguageCell::new(Language::En);

/// The event every webview receives when the language changes; the payload is
/// the language code.
pub(crate) const CHANGED_EVENT: &str = "language-changed";

/// The language the desktop app renders in.
pub(crate) fn get() -> Language {
    LANG.get()
}

/// Set once the daemon or the user has chosen a language, so a late OS-locale
/// seed never overrides it.
static CHOSEN: AtomicBool = AtomicBool::new(false);

/// Seeds the language from the persisted config, or English for an install
/// that predates translations (CA files but no `yerd.toml`). Otherwise the app
/// starts in English and the OS locale is read off the main thread (the macOS
/// lookup can run `defaults` for up to a few seconds), then adopted unless the
/// daemon has reported a language first.
pub(crate) fn seed(app: &AppHandle) {
    let dirs = crate::autostart::resolve_dirs();
    let configured = dirs
        .as_ref()
        .and_then(|d| yerd_config::Config::load(&d.config.join("yerd.toml")).ok())
        .and_then(|cfg| cfg.language);
    let pre_translation = dirs.as_ref().is_some_and(|d| {
        yerd_i18n::is_pre_translation_install(
            d.config.join("yerd.toml").exists(),
            d.data.join("ca.cert.pem").exists(),
            d.data.join("ca.key.pem").exists(),
        )
    });
    if let Some(lang) = known_language(configured, pre_translation) {
        LANG.set(lang);
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let os = ActiveLocaleSource::new().preferred_locale();
        let lang = yerd_i18n::resolve_language(None, os.as_deref());
        if !CHOSEN.load(Ordering::Acquire) {
            adopt(&app, lang);
        }
    });
}

/// The language known without asking the OS: the configured one, else English
/// for an install that predates translations.
fn known_language(configured: Option<Language>, pre_translation: bool) -> Option<Language> {
    configured.or_else(|| pre_translation.then_some(Language::En))
}

/// A language the user picked while the daemon was down (first-run
/// onboarding). The tray poller saves it to the daemon once it answers.
static PENDING: Mutex<Option<Language>> = Mutex::new(None);

fn pending() -> MutexGuard<'static, Option<Language>> {
    PENDING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Adopts `lang` now and keeps it to save once the daemon is reachable.
pub(crate) fn queue(app: &AppHandle, lang: Language) {
    *pending() = Some(lang);
    observe(app, lang);
}

/// Takes the queued choice, if any.
pub(crate) fn take_pending() -> Option<Language> {
    pending().take()
}

/// Puts back a queued choice the daemon could not take yet, unless a newer one
/// was queued meanwhile.
pub(crate) fn requeue(lang: Language) {
    pending().get_or_insert(lang);
}

/// What the tray poller does with a queued choice, given the language the
/// daemon reported on this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PendingAction {
    /// Nothing queued.
    None,
    /// The daemon is unreachable: keep the choice for a later tick.
    Keep(Language),
    /// The daemon already has it.
    Done(Language),
    /// Send it to the daemon.
    Push(Language),
}

/// Decides [`PendingAction`] from the daemon's `reported` language (`None`
/// while it is down) and the `queued` choice.
pub(crate) fn pending_action(
    reported: Option<Language>,
    queued: Option<Language>,
) -> PendingAction {
    match (reported, queued) {
        (_, None) => PendingAction::None,
        (None, Some(chosen)) => PendingAction::Keep(chosen),
        (Some(daemon), Some(chosen)) if daemon == chosen => PendingAction::Done(chosen),
        (Some(_), Some(chosen)) => PendingAction::Push(chosen),
    }
}

/// Adopts `lang` as the daemon's or the user's choice: see [`adopt`].
pub(crate) fn observe(app: &AppHandle, lang: Language) {
    CHOSEN.store(true, Ordering::Release);
    adopt(app, lang);
}

/// Adopts `lang` when it differs from the current language: updates the cell,
/// retitles the auxiliary windows, rebuilds the macOS app menu and tells every
/// webview.
fn adopt(app: &AppHandle, lang: Language) {
    if LANG.get() == lang {
        return;
    }
    LANG.set(lang);
    apply_window_titles(app, lang);
    rebuild_app_menu(app, lang);
    let _ = app.emit(CHANGED_EVENT, lang.as_str());
}

/// The dumps window title in `lang`.
pub(crate) fn dumps_title(lang: Language) -> String {
    yerd_i18n::tr!(lang, "desktop-window-dumps")
}

/// The mails window title in `lang`.
pub(crate) fn mails_title(lang: Language) -> String {
    yerd_i18n::tr!(lang, "desktop-window-mails")
}

/// Retitles whichever auxiliary windows exist. `tauri.conf.json` keeps the
/// English titles as the build-time defaults.
pub(crate) fn apply_window_titles(app: &AppHandle, lang: Language) {
    if let Some(win) = app.get_webview_window("dumps") {
        let _ = win.set_title(&dumps_title(lang));
    }
    if let Some(win) = app.get_webview_window("mails") {
        let _ = win.set_title(&mails_title(lang));
    }
}

#[cfg(target_os = "macos")]
fn rebuild_app_menu(app: &AppHandle, lang: Language) {
    if let Ok(menu) = crate::build_app_menu(app, lang) {
        let _ = app.set_menu(menu);
    }
}

/// Only macOS has an app menu bar; elsewhere there is nothing to rebuild.
#[cfg(not(target_os = "macos"))]
fn rebuild_app_menu(_app: &AppHandle, _lang: Language) {}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn window_titles_follow_the_language() {
        assert_eq!(dumps_title(Language::En), "Yerd Dumps");
        assert_eq!(mails_title(Language::En), "Mails");
        assert_eq!(dumps_title(Language::Fr), "Dumps Yerd");
        assert_eq!(mails_title(Language::Es), "Correos");
    }

    #[test]
    fn pending_action_cases() {
        use Language::{En, Fr};
        for (reported, queued, expected) in [
            (Some(En), None, PendingAction::None),
            (None, None, PendingAction::None),
            (None, Some(Fr), PendingAction::Keep(Fr)),
            (Some(Fr), Some(Fr), PendingAction::Done(Fr)),
            (Some(En), Some(Fr), PendingAction::Push(Fr)),
        ] {
            assert_eq!(
                pending_action(reported, queued),
                expected,
                "{reported:?} {queued:?}"
            );
        }
    }

    #[test]
    fn known_language_prefers_config_then_pins_pre_translation_installs() {
        for (configured, pre_translation, expected) in [
            (Some(Language::Fr), false, Some(Language::Fr)),
            (Some(Language::Fr), true, Some(Language::Fr)),
            (None, true, Some(Language::En)),
            (None, false, None),
        ] {
            assert_eq!(
                known_language(configured, pre_translation),
                expected,
                "{configured:?} {pre_translation}"
            );
        }
    }

    #[test]
    fn seed_resolution_prefers_config_then_os() {
        for (configured, os, expected) in [
            (Some(Language::Es), Some("fr_FR.UTF-8"), Language::Es),
            (None, Some("nl_NL.UTF-8"), Language::Nl),
            (None, Some("fr_FR.UTF-8"), Language::Fr),
            (None, Some("de_CH.UTF-8"), Language::De),
            (None, Some("zh-Hans-CN"), Language::Zh),
            (None, Some("C"), Language::En),
            (None, None, Language::En),
        ] {
            assert_eq!(
                yerd_i18n::resolve_language(configured, os),
                expected,
                "{configured:?} {os:?}"
            );
        }
    }
}
