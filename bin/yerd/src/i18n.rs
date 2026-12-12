//! The CLI's interface language.
//!
//! The language is read from `yerd.toml` before clap parses the arguments, so
//! it works with the daemon down and can later localise `--help`. When the
//! config has no `language` yet (the daemon has never started), the OS locale
//! decides, except on an install that predates translations (CA files but no
//! `yerd.toml`), which stays English. Under elevation (`SUDO_UID` set by sudo, osascript or pkexec) the
//! invoking user's config is read, not root's. A daemon started with the
//! dev-only `yerdd --config <path>` writes elsewhere, so its language is not
//! seen here.
//!
//! The current language lives in a process-wide [`LanguageCell`] that starts
//! as English, so in-process tests stay English; only `main` resolves it from
//! disk. The config and the locale environment are read up front because they
//! are cheap; the full OS lookup (on macOS a `defaults` subprocess) waits for
//! the first [`lang`] call, so a command that prints nothing never runs it.

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use yerd_core::Language;
use yerd_i18n::LanguageCell;
use yerd_platform::pure::locale::{is_neutral_locale, locale_from_env};
use yerd_platform::{ActiveLocaleSource, ActivePaths, LocaleSource, Paths, PlatformDirs};

static LANG: LanguageCell = LanguageCell::new(Language::En);
static RESOLVED: OnceLock<()> = OnceLock::new();
/// Set when neither the config nor the locale environment named a language,
/// so the first [`lang`] call asks the OS.
static OS_PENDING: AtomicBool = AtomicBool::new(false);
static OS_RESOLVED: OnceLock<()> = OnceLock::new();

/// The language CLI output renders in.
#[must_use]
pub fn lang() -> Language {
    if OS_PENDING.load(Ordering::Acquire) {
        OS_RESOLVED.get_or_init(|| {
            let os = ActiveLocaleSource::new().preferred_locale();
            LANG.set(yerd_i18n::resolve_language(None, os.as_deref()));
            OS_PENDING.store(false, Ordering::Release);
        });
    }
    LANG.get()
}

/// Sets the language CLI output renders in. Later [`ensure_init`] calls then
/// keep it rather than reading the disk again.
pub fn init(lang: Language) {
    OS_PENDING.store(false, Ordering::Release);
    LANG.set(lang);
    let _ = RESOLVED.set(());
}

/// Resolves the language from disk once: `main` calls it at startup, and the
/// multi-call shims only when they are about to print a message, so a shim's
/// happy path never reads `yerd.toml`. A no-op once [`init`] has run.
pub fn ensure_init() {
    RESOLVED.get_or_init(|| match resolve_from_disk() {
        Some(lang) => LANG.set(lang),
        None => OS_PENDING.store(true, Ordering::Release),
    });
}

/// The language `--help` renders in, for localising the clap tree before
/// parsing. While the language still waits on the OS lookup, only a command
/// line that may print help (see [`may_show_help`]) pays for it; any other
/// gets English, which only clap's own usage errors would show.
#[must_use]
pub fn help_language(args: &[OsString]) -> Language {
    if OS_PENDING.load(Ordering::Acquire) && !may_show_help(args) {
        return Language::En;
    }
    lang()
}

/// Whether a command line (program name first) may print help: no arguments,
/// or a `-h`, `--help` or `help` argument before any `--`.
#[must_use]
pub fn may_show_help(args: &[OsString]) -> bool {
    let rest = args.get(1..).unwrap_or_default();
    rest.is_empty()
        || rest
            .iter()
            .take_while(|arg| arg.as_os_str() != "--")
            .any(|arg| arg == "-h" || arg == "--help" || arg == "help")
}

/// Whether `answer` to a yes/no prompt means yes in `lang`. English `y` and
/// `yes` are always accepted; French adds `o`/`oui`, Spanish `s`/`sí`/`si`,
/// Dutch and German `j`/`ja`, Chinese `是`.
/// Case and surrounding whitespace are ignored.
#[must_use]
pub fn is_affirmative(lang: Language, answer: &str) -> bool {
    let answer = answer.trim().to_lowercase();
    let localised: &[&str] = match lang {
        Language::En => &[],
        Language::Fr => &["o", "oui"],
        Language::Es => &["s", "sí", "si"],
        Language::Nl | Language::De => &["j", "ja"],
        Language::Zh => &["是"],
    };
    matches!(answer.as_str(), "y" | "yes") || localised.contains(&answer.as_str())
}

/// Whether `answer` to a yes/no prompt means no in `lang`. English `n` and
/// `no` are always accepted; French adds `non`, Dutch `nee`, German `nein`, Chinese `否`.
/// Spanish `n`/`no` match English.
#[must_use]
pub fn is_negative(lang: Language, answer: &str) -> bool {
    let answer = answer.trim().to_lowercase();
    matches!(answer.as_str(), "n" | "no")
        || matches!(
            (lang, answer.as_str()),
            (Language::Fr, "non")
                | (Language::Nl, "nee")
                | (Language::De, "nein")
                | (Language::Zh, "否")
        )
}

/// Terminal columns occupied by labels in the shipped catalogs.
/// shortcut: covers Han and fullwidth punctuation, revisit for other wide scripts.
pub(crate) fn column_width(text: &str) -> usize {
    text.chars()
        .map(|c| match c {
            '\u{4e00}'..='\u{9fff}' | '\u{ff01}'..='\u{ff60}' => 2,
            _ => 1,
        })
        .sum()
}

/// Left-align a translated label in a terminal column.
pub(crate) fn padded_cell(text: &str, width: usize) -> String {
    let padding = width.saturating_sub(column_width(text));
    format!("{text}{:padding$}", "")
}

/// Translates a CLI message into the current language:
/// `t!("cli-...", name = value)`.
#[macro_export]
macro_rules! t {
    ($id:literal $(, $k:ident = $v:expr)* $(,)?) => {
        yerd_i18n::tr!($crate::i18n::lang(), $id $(, $k = $v)*)
    };
}

/// The configured language from the user's `yerd.toml`, else English for an
/// install that predates translations, else the one the locale environment
/// names (see [`eager_language`]); `None` leaves it to the OS lookup. Every
/// config error is swallowed: a broken config must never stop the CLI from
/// running.
fn resolve_from_disk() -> Option<Language> {
    let own = ActivePaths::new().resolve().ok();
    let dirs = user_dirs(invoking_user(), own);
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
    let read = |key: &str| std::env::var(key).ok();
    let env_tag = locale_from_env(
        read("LC_ALL").as_deref(),
        read("LC_MESSAGES").as_deref(),
        read("LANG").as_deref(),
    );
    eager_language(configured, pre_translation, env_tag.as_deref())
}

/// The language known without asking the OS: the configured one, else English
/// when `pre_translation` (an install that predates translations), else the
/// locale environment's `env_tag` unless it is the neutral `C`/`POSIX`.
#[must_use]
pub fn eager_language(
    configured: Option<Language>,
    pre_translation: bool,
    env_tag: Option<&str>,
) -> Option<Language> {
    configured
        .or_else(|| pre_translation.then_some(Language::En))
        .or_else(|| {
            env_tag
                .filter(|tag| !is_neutral_locale(tag))
                .map(Language::from_locale_tag)
        })
}

/// The invoking user's dirs when elevated (`sudo` or `pkexec` carries their
/// uid), else this process's own.
fn user_dirs(sudo: Option<(u32, PathBuf)>, own: Option<PlatformDirs>) -> Option<PlatformDirs> {
    match sudo {
        Some((uid, home)) => Some(PlatformDirs::for_user(&home, uid)),
        None => own,
    }
}

/// Where the language is read from: the invoking user's `yerd.toml` when
/// elevated (`sudo` or `pkexec` carries their uid), else this process's own.
#[must_use]
pub fn config_path(sudo: Option<(u32, PathBuf)>, own: Option<PlatformDirs>) -> Option<PathBuf> {
    Some(user_dirs(sudo, own)?.config.join("yerd.toml"))
}

/// The elevated caller's uid and home, when `SUDO_UID` (sudo) or
/// `PKEXEC_UID` (pkexec) names a known user.
#[cfg(unix)]
fn invoking_user() -> Option<(u32, PathBuf)> {
    use nix::unistd::{Uid, User};
    let pkexec = || std::env::var("PKEXEC_UID").ok()?.parse().ok();
    let uid = crate::elevate::sudo_uid().or_else(pkexec)?;
    let user = User::from_uid(Uid::from_raw(uid)).ok()??;
    Some((uid, user.dir))
}

/// Elevation via `SUDO_UID`/`PKEXEC_UID` is unix-only; elsewhere the own
/// config is used.
#[cfg(not(unix))]
fn invoking_user() -> Option<(u32, PathBuf)> {
    None
}

/// The root command's help key; subcommands use `help-<sub>[-<sub>...]`.
const ROOT_HELP_KEY: &str = "help-yerd";

/// Localises the clap `--help` tree for `lang`.
///
/// English returns `cmd` unchanged, so the derive doc comments render as
/// they always have. Otherwise every command's `about`/`long_about` and every
/// argument's `help`/`long_help` is replaced from its `help-<path>` catalog
/// entry where `lang` has one, and each command gets a help template with
/// translated section headings. Clap's own built-ins (`-h`/`-V`, the `help`
/// subcommand, parse errors, possible-value help and bracket labels) stay
/// English: clap 4.5 has no hook for them.
#[must_use]
pub fn localize_command(cmd: clap::Command, lang: Language) -> clap::Command {
    if lang == Language::En {
        return cmd;
    }
    localize_node(cmd, ROOT_HELP_KEY, lang)
}

fn localize_node(cmd: clap::Command, key: &str, lang: Language) -> clap::Command {
    let mut cmd = cmd;
    if let Some(about) = catalog_text(lang, key) {
        cmd = cmd.about(about);
    }
    if let Some(long) = catalog_text(lang, &format!("{key}-long")) {
        cmd = cmd.long_about(long);
    }
    cmd = cmd.mut_args(|arg| localize_arg(arg, key, lang));
    let template = help_template(&cmd, lang);
    cmd = cmd.help_template(template);
    for sub in cmd.get_subcommands_mut() {
        let child = child_key(key, sub.get_name());
        *sub = localize_node(std::mem::take(sub), &child, lang);
    }
    cmd
}

fn localize_arg(arg: clap::Arg, command_key: &str, lang: Language) -> clap::Arg {
    let key = arg_key(command_key, arg.get_id().as_str());
    let mut arg = arg;
    if let Some(help) = catalog_text(lang, &key) {
        arg = arg.help(help);
    }
    if let Some(long) = catalog_text(lang, &format!("{key}-long")) {
        arg = arg.long_help(long);
    }
    arg
}

fn catalog_text(lang: Language, key: &str) -> Option<String> {
    yerd_i18n::has_message(lang, key).then(|| yerd_i18n::tr(lang, key, &[]))
}

fn child_key(parent: &str, name: &str) -> String {
    if parent == ROOT_HELP_KEY {
        format!("help-{name}")
    } else {
        format!("{parent}-{name}")
    }
}

fn arg_key(command_key: &str, id: &str) -> String {
    format!("{command_key}--{id}")
}

/// Clap's default layout (commands, arguments, options) with translated
/// headings, keeping only the sections `cmd` has. Options is always present:
/// clap adds `--help` and the global `--json` after this runs.
fn help_template(cmd: &clap::Command, lang: Language) -> String {
    let heading = |id: &str| yerd_i18n::tr(lang, id, &[]);
    let mut sections = Vec::new();
    if cmd.get_subcommands().any(|s| !s.is_hide_set()) {
        sections.push(format!(
            "{}:\n{{subcommands}}",
            heading("help-heading-commands")
        ));
    }
    if cmd.get_positionals().any(|a| !a.is_hide_set()) {
        sections.push(format!(
            "{}:\n{{positionals}}",
            heading("help-heading-arguments")
        ));
    }
    sections.push(format!("{}:\n{{options}}", heading("help-heading-options")));
    format!(
        "{{before-help}}{{about-with-newline}}\n{}: {{usage}}\n\n{}{{after-help}}",
        heading("help-heading-usage"),
        sections.join("\n\n")
    )
}

/// Every `help-*` key the command tree implies, with its English text: one
/// per visible command's `about` and `long_about` and per visible argument's
/// `help` and `long_help`. Every translation must carry exactly this set.
#[must_use]
pub fn expected_help_keys(cmd: &clap::Command) -> Vec<(String, String)> {
    let mut keys = Vec::new();
    collect_help_keys(cmd, ROOT_HELP_KEY, &mut keys);
    keys
}

fn collect_help_keys(cmd: &clap::Command, key: &str, keys: &mut Vec<(String, String)>) {
    push_text(keys, key.to_owned(), cmd.get_about());
    push_text(keys, format!("{key}-long"), cmd.get_long_about());
    for arg in cmd.get_arguments().filter(|a| !a.is_hide_set()) {
        let arg_key = arg_key(key, arg.get_id().as_str());
        push_text(keys, arg_key.clone(), arg.get_help());
        push_text(keys, format!("{arg_key}-long"), arg.get_long_help());
    }
    for sub in cmd.get_subcommands().filter(|s| !s.is_hide_set()) {
        collect_help_keys(sub, &child_key(key, sub.get_name()), keys);
    }
}

fn push_text(
    keys: &mut Vec<(String, String)>,
    key: String,
    text: Option<&clap::builder::StyledStr>,
) {
    if let Some(text) = text {
        keys.push((key, text.to_string()));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use clap::CommandFactory;

    use super::*;

    fn own_dirs() -> PlatformDirs {
        PlatformDirs {
            config: PathBuf::from("/own/config"),
            data: PathBuf::from("/own/data"),
            state: PathBuf::from("/own/state"),
            cache: PathBuf::from("/own/cache"),
            runtime: PathBuf::from("/own/runtime"),
        }
    }

    #[test]
    fn terminal_columns_align_chinese_and_latin_labels() {
        for (label, expected) in [
            ("版本", "版本    "),
            ("状态：", "状态：  "),
            ("守护进程", "守护进程"),
            ("PHP", "PHP     "),
            ("État", "État    "),
        ] {
            assert_eq!(padded_cell(label, 8), expected);
        }
    }

    #[test]
    fn eager_language_cases() {
        for (configured, pre_translation, env_tag, expected) in [
            (
                Some(Language::Es),
                false,
                Some("fr_FR.UTF-8"),
                Some(Language::Es),
            ),
            (Some(Language::Fr), false, None, Some(Language::Fr)),
            (None, false, Some("fr_FR.UTF-8"), Some(Language::Fr)),
            (None, false, Some("es_419"), Some(Language::Es)),
            (None, false, Some("nl_BE"), Some(Language::Nl)),
            (None, false, Some("de_DE"), Some(Language::De)),
            (None, false, Some("zh_CN.UTF-8"), Some(Language::Zh)),
            (None, false, Some("pt_BR"), Some(Language::En)),
            (None, false, Some("C"), None),
            (None, false, Some("POSIX"), None),
            (None, false, None, None),
            (None, true, Some("fr_FR.UTF-8"), Some(Language::En)),
            (None, true, None, Some(Language::En)),
            (Some(Language::De), true, Some("fr_FR"), Some(Language::De)),
        ] {
            assert_eq!(
                eager_language(configured, pre_translation, env_tag),
                expected,
                "{configured:?} {pre_translation} {env_tag:?}"
            );
        }
    }

    #[test]
    fn may_show_help_cases() {
        for (args, expected) in [
            (vec!["yerd"], true),
            (vec!["yerd", "--help"], true),
            (vec!["yerd", "site", "-h"], true),
            (vec!["yerd", "help", "site"], true),
            (vec!["yerd", "status"], false),
            (vec!["yerd", "site", "list", "--json"], false),
            (vec!["yerd", "php", "run", "--", "--help"], false),
        ] {
            let args: Vec<OsString> = args.iter().map(OsString::from).collect();
            assert_eq!(may_show_help(&args), expected, "{args:?}");
        }
    }

    #[test]
    fn config_path_cases() {
        let sudo_home = PathBuf::from("/home/alice");
        let user_config = PlatformDirs::for_user(&sudo_home, 501)
            .config
            .join("yerd.toml");
        for (sudo, own, expected) in [
            (
                Some((501, sudo_home.clone())),
                Some(own_dirs()),
                Some(user_config.clone()),
            ),
            (Some((501, sudo_home.clone())), None, Some(user_config)),
            (
                None,
                Some(own_dirs()),
                Some(PathBuf::from("/own/config/yerd.toml")),
            ),
            (None, None, None),
        ] {
            assert_eq!(config_path(sudo.clone(), own.clone()), expected, "{sudo:?}");
        }
        assert!(PlatformDirs::for_user(&sudo_home, 501)
            .config
            .starts_with(Path::new("/home/alice")));
    }

    #[test]
    fn affirmative_and_negative_answers_per_language() {
        for (lang, answer, yes, no) in [
            (Language::En, "y", true, false),
            (Language::En, "YES", true, false),
            (Language::En, " yes ", true, false),
            (Language::En, "oui", false, false),
            (Language::En, "s", false, false),
            (Language::En, "n", false, true),
            (Language::En, "No", false, true),
            (Language::En, "", false, false),
            (Language::Fr, "o", true, false),
            (Language::Fr, "Oui", true, false),
            (Language::Fr, "y", true, false),
            (Language::Fr, "non", false, true),
            (Language::Fr, "n", false, true),
            (Language::Fr, "si", false, false),
            (Language::Es, "s", true, false),
            (Language::Es, "sí", true, false),
            (Language::Es, "SÍ", true, false),
            (Language::Es, "si", true, false),
            (Language::Es, "yes", true, false),
            (Language::Es, "no", false, true),
            (Language::Es, "oui", false, false),
            (Language::Nl, "j", true, false),
            (Language::Nl, "JA", true, false),
            (Language::Nl, "nee", false, true),
            (Language::Nl, "n", false, true),
            (Language::Nl, "oui", false, false),
            (Language::De, "j", true, false),
            (Language::De, "Ja", true, false),
            (Language::De, "y", true, false),
            (Language::De, "nein", false, true),
            (Language::De, "n", false, true),
            (Language::De, "oui", false, false),
            (Language::Zh, " 是 ", true, false),
            (Language::Zh, "否", false, true),
            (Language::Zh, "yes", true, false),
            (Language::Zh, "n", false, true),
            (Language::Zh, "是的", false, false),
        ] {
            assert_eq!(is_affirmative(lang, answer), yes, "{lang:?} {answer:?}");
            assert_eq!(is_negative(lang, answer), no, "{lang:?} {answer:?}");
        }
    }

    fn catalog_help_ids(lang: Language) -> BTreeSet<String> {
        yerd_i18n::catalog_sources(lang)
            .iter()
            .flat_map(|source| source.lines())
            .filter_map(|line| line.split_once(" ="))
            .map(|(id, _)| id)
            .filter(|id| id.starts_with("help-") && !id.starts_with("help-heading-"))
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn help_keys_match_command_tree() {
        let expected = expected_help_keys(&crate::cli::Cli::command());
        let expected_ids: BTreeSet<String> = expected.iter().map(|(k, _)| k.clone()).collect();
        assert_eq!(expected_ids.len(), expected.len(), "duplicate help keys");
        assert!(catalog_help_ids(Language::En).is_empty());
        for lang in Language::ALL
            .into_iter()
            .filter(|&lang| lang != Language::En)
        {
            let have = catalog_help_ids(lang);
            let missing: Vec<String> = expected
                .iter()
                .filter(|(k, _)| !have.contains(k))
                .map(|(k, en)| format!("{k} = {en}"))
                .collect();
            let stale: Vec<&String> = have.difference(&expected_ids).collect();
            assert!(
                missing.is_empty() && stale.is_empty(),
                "{lang:?} help keys out of date.\nmissing:\n{}\nstale: {stale:?}",
                missing.join("\n")
            );
            for key in &expected_ids {
                assert!(yerd_i18n::has_message(lang, key), "{lang:?} {key}");
            }
        }
    }

    #[test]
    fn english_help_is_the_derive_tree() {
        let plain = crate::cli::Cli::command().render_long_help().to_string();
        let localized = localize_command(crate::cli::Cli::command(), Language::En)
            .render_long_help()
            .to_string();
        assert_eq!(plain, localized);
    }

    #[test]
    fn french_help_translates_about_args_and_headings() {
        let mut cmd = localize_command(crate::cli::Cli::command(), Language::Fr);
        let root = cmd.render_help().to_string();
        assert!(
            root.starts_with(&yerd_i18n::tr(Language::Fr, "help-yerd", &[])),
            "{root}"
        );
        assert!(
            root.contains(&yerd_i18n::tr(Language::Fr, "help-sites", &[])),
            "{root}"
        );
        assert!(root.contains("Utilisation: yerd"), "{root}");
        assert!(root.contains("\nCommandes:\n"), "{root}");
        assert!(root.contains("\nOptions:\n"), "{root}");
        assert!(!root.contains("Usage:"), "{root}");
        let update = cmd
            .find_subcommand_mut("update")
            .map(|c| c.render_long_help().to_string())
            .unwrap_or_default();
        let long = yerd_i18n::tr(Language::Fr, "help-update-long", &[]);
        assert!(long.contains("\n\n"), "{long:?}");
        assert!(update.contains(&long), "{update}");
    }

    #[test]
    fn german_help_translates_about_args_and_headings() {
        let mut cmd = localize_command(crate::cli::Cli::command(), Language::De);
        let root = cmd.render_help().to_string();
        assert!(
            root.starts_with(&yerd_i18n::tr(Language::De, "help-yerd", &[])),
            "{root}"
        );
        assert!(
            root.contains(&yerd_i18n::tr(Language::De, "help-sites", &[])),
            "{root}"
        );
        assert!(root.contains("Verwendung: yerd"), "{root}");
        assert!(root.contains("\nBefehle:\n"), "{root}");
        assert!(root.contains("\nOptionen:\n"), "{root}");
        assert!(!root.contains("Usage:"), "{root}");
        let update = cmd
            .find_subcommand_mut("update")
            .map(|c| c.render_long_help().to_string())
            .unwrap_or_default();
        let long = yerd_i18n::tr(Language::De, "help-update-long", &[]);
        assert!(long.contains("\n\n"), "{long:?}");
        assert!(update.contains(&long), "{update}");
    }

    #[test]
    fn the_cell_starts_english() {
        assert_eq!(lang(), Language::En);
    }
}
