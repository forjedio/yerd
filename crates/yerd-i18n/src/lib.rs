//! Compile-time embedded translation catalogs for Yerd's Rust surfaces: the
//! daemon, the CLI, the doctor and the desktop bridge.
//!
//! Catalogs are Project Fluent (`.ftl`) files under `locales/<lang>/`, embedded
//! with `include_str!` and parsed once into one bundle per [`Language`]. The
//! crate is pure: it does no I/O and keeps no global mutable language. Callers
//! pass the [`Language`] they render in; binaries that need a process-wide
//! current language own a [`LanguageCell`].
//!
//! Lookup never panics. A message missing from the requested language falls
//! back to English, and a message missing from English renders as its id.

#![forbid(unsafe_code)]

mod error;

use std::borrow::Cow;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

pub use error::I18nError;
pub use yerd_core::Language;

/// Declares the catalog file list and one embedded source array per language,
/// keeping the arrays in the same order as [`CATALOG_FILES`].
macro_rules! catalogs {
    ($($file:literal),* $(,)?) => {
        /// The catalog file names every language ships, one per surface area.
        /// Daemon messages are split by area so each file stays reviewable.
        pub const CATALOG_FILES: [&str; [$($file),*].len()] = [$($file),*];

        const EN: [&str; CATALOG_FILES.len()] =
            [$(include_str!(concat!("../locales/en/", $file, ".ftl"))),*];
        const FR: [&str; CATALOG_FILES.len()] =
            [$(include_str!(concat!("../locales/fr/", $file, ".ftl"))),*];
        const ES: [&str; CATALOG_FILES.len()] =
            [$(include_str!(concat!("../locales/es/", $file, ".ftl"))),*];
        const NL: [&str; CATALOG_FILES.len()] =
            [$(include_str!(concat!("../locales/nl/", $file, ".ftl"))),*];
        const DE: [&str; CATALOG_FILES.len()] =
            [$(include_str!(concat!("../locales/de/", $file, ".ftl"))),*];
        const ZH: [&str; CATALOG_FILES.len()] =
            [$(include_str!(concat!("../locales/zh/", $file, ".ftl"))),*];
    };
}

catalogs!(
    "common",
    "daemon",
    "daemon-sites",
    "daemon-services",
    "daemon-tools",
    "daemon-tunnel",
    "daemon-create",
    "doctor",
    "cli",
    "cli-map",
    "cli-system",
    "cli-commands",
    "cli-shims",
    "help",
    "desktop",
);

/// The embedded catalog sources for `lang`, in [`CATALOG_FILES`] order. Used
/// by the completeness tests; runtime callers use [`tr`].
#[must_use]
pub fn catalog_sources(lang: Language) -> [&'static str; CATALOG_FILES.len()] {
    match lang {
        Language::En => EN,
        Language::Fr => FR,
        Language::Es => ES,
        Language::Nl => NL,
        Language::De => DE,
        Language::Zh => ZH,
    }
}

/// A value interpolated into a message.
///
/// Ports, versions, PIDs and paths go in as [`Arg::Text`]; only counts that
/// select a plural form go in as [`Arg::Number`].
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    /// Text inserted verbatim.
    Text(String),
    /// A number, which Fluent can use to select a plural variant.
    Number(f64),
}

impl From<&str> for Arg {
    fn from(s: &str) -> Self {
        Self::Text(s.to_owned())
    }
}

impl From<String> for Arg {
    fn from(s: String) -> Self {
        Self::Text(s)
    }
}

impl From<&String> for Arg {
    fn from(s: &String) -> Self {
        Self::Text(s.clone())
    }
}

macro_rules! lossless_number {
    ($($t:ty),*) => {
        $(impl From<$t> for Arg {
            fn from(n: $t) -> Self {
                Self::Number(f64::from(n))
            }
        })*
    };
}

lossless_number!(u8, u16, u32);

macro_rules! lossy_number {
    ($($t:ty),*) => {
        $(impl From<$t> for Arg {
            #[allow(clippy::cast_precision_loss)]
            fn from(n: $t) -> Self {
                Self::Number(n as f64)
            }
        })*
    };
}

lossy_number!(u64, usize, i64);

/// Translates message `id` into `lang`, interpolating `args`.
///
/// Falls back to English when `lang` lacks the message, and to `id` itself
/// when English lacks it too. Formatting problems keep whatever text was
/// produced. Prefer the [`tr!`] macro, which keeps the id a literal.
#[must_use]
pub fn tr(lang: Language, id: &str, args: &[(&str, Arg)]) -> String {
    tr_with(bundles(), lang, id, args)
}

/// Whether `lang`'s own catalog has message `id` (no English fallback).
#[must_use]
pub fn has_message(lang: Language, id: &str) -> bool {
    bundles().get(lang).has_message(id)
}

/// The language to render in: the configured one, else the OS locale tag
/// mapped by [`Language::from_locale_tag`], else English.
#[must_use]
pub fn resolve_language(configured: Option<Language>, os_tag: Option<&str>) -> Language {
    configured
        .or_else(|| os_tag.map(Language::from_locale_tag))
        .unwrap_or_default()
}

/// Whether an install with no `yerd.toml` predates translations: its daemon
/// has run before (both CA files exist) but never saved a config. Such an
/// install renders in English rather than the OS language. A current daemon
/// saves `yerd.toml` on its first start before creating the CA, so a fresh
/// install never matches. Callers check the files; this only decides.
#[must_use]
pub fn is_pre_translation_install(
    config_exists: bool,
    ca_cert_exists: bool,
    ca_key_exists: bool,
) -> bool {
    !config_exists && ca_cert_exists && ca_key_exists
}

/// Translates a message: `tr!(lang, "message-id", name = value, ...)`.
///
/// The id must be a string literal so the key-usage test can find it. Each
/// `name = value` pair becomes a Fluent variable `$name`; values go through
/// [`Arg::from`].
#[macro_export]
macro_rules! tr {
    ($lang:expr, $id:literal $(, $k:ident = $v:expr)* $(,)?) => {
        $crate::tr(
            $lang,
            $id,
            &[$((stringify!($k), $crate::Arg::from($v))),*],
        )
    };
}

/// A thread-safe, lock-free holder for a process's current [`Language`].
///
/// The crate keeps no global itself: a binary that needs a process-wide
/// language declares its own `static` cell, and the daemon keeps one per
/// state so tests never share it.
#[derive(Debug)]
pub struct LanguageCell(AtomicU8);

impl LanguageCell {
    /// A cell holding `lang`.
    #[must_use]
    pub const fn new(lang: Language) -> Self {
        Self(AtomicU8::new(encode(lang)))
    }

    /// The current language.
    #[must_use]
    pub fn get(&self) -> Language {
        decode(self.0.load(Ordering::Relaxed))
    }

    /// Replaces the current language.
    pub fn set(&self, lang: Language) {
        self.0.store(encode(lang), Ordering::Relaxed);
    }
}

impl Default for LanguageCell {
    fn default() -> Self {
        Self::new(Language::En)
    }
}

const fn encode(lang: Language) -> u8 {
    match lang {
        Language::En => 0,
        Language::Fr => 1,
        Language::Es => 2,
        Language::Nl => 3,
        Language::De => 4,
        Language::Zh => 5,
    }
}

const fn decode(n: u8) -> Language {
    match n {
        1 => Language::Fr,
        2 => Language::Es,
        3 => Language::Nl,
        4 => Language::De,
        5 => Language::Zh,
        _ => Language::En,
    }
}

type Bundle = FluentBundle<FluentResource>;

/// One parsed bundle per language.
struct Bundles {
    en: Bundle,
    fr: Bundle,
    es: Bundle,
    nl: Bundle,
    de: Bundle,
    zh: Bundle,
}

impl Bundles {
    fn build(en: &[&str], fr: &[&str], es: &[&str], nl: &[&str], de: &[&str], zh: &[&str]) -> Self {
        Self {
            en: build_bundle(Language::En, en),
            fr: build_bundle(Language::Fr, fr),
            es: build_bundle(Language::Es, es),
            nl: build_bundle(Language::Nl, nl),
            de: build_bundle(Language::De, de),
            zh: build_bundle(Language::Zh, zh),
        }
    }

    fn get(&self, lang: Language) -> &Bundle {
        match lang {
            Language::En => &self.en,
            Language::Fr => &self.fr,
            Language::Es => &self.es,
            Language::Nl => &self.nl,
            Language::De => &self.de,
            Language::Zh => &self.zh,
        }
    }
}

fn bundles() -> &'static Bundles {
    static BUNDLES: OnceLock<Bundles> = OnceLock::new();
    BUNDLES.get_or_init(|| Bundles::build(&EN, &FR, &ES, &NL, &DE, &ZH))
}

fn langid(lang: Language) -> Result<LanguageIdentifier, I18nError> {
    lang.as_str()
        .parse()
        .map_err(|_| I18nError::InvalidLanguageTag {
            tag: lang.as_str().to_owned(),
        })
}

/// Builds a bundle from `sources`. Parse errors keep the partial resource and
/// duplicate ids keep the first definition; the completeness tests make both
/// impossible for the shipped catalogs.
fn build_bundle(lang: Language, sources: &[&str]) -> Bundle {
    let mut bundle = FluentBundle::new_concurrent(vec![langid(lang).unwrap_or_default()]);
    bundle.set_use_isolating(false);
    for source in sources {
        let resource = FluentResource::try_new((*source).to_owned()).unwrap_or_else(|(r, _)| r);
        let _ = bundle.add_resource(resource);
    }
    bundle
}

fn format(bundle: &Bundle, id: &str, args: Option<&FluentArgs>) -> Option<String> {
    let message = bundle.get_message(id)?;
    let pattern = message.value()?;
    let mut errors = Vec::new();
    Some(
        bundle
            .format_pattern(pattern, args, &mut errors)
            .into_owned(),
    )
}

fn tr_with(bundles: &Bundles, lang: Language, id: &str, args: &[(&str, Arg)]) -> String {
    let fluent_args = (!args.is_empty()).then(|| {
        let mut out = FluentArgs::new();
        for (key, value) in args {
            let value = match value {
                Arg::Text(s) => FluentValue::String(Cow::Owned(s.clone())),
                Arg::Number(n) => FluentValue::from(*n),
            };
            out.set(*key, value);
        }
        out
    });
    format(bundles.get(lang), id, fluent_args.as_ref())
        .or_else(|| format(bundles.get(Language::En), id, fluent_args.as_ref()))
        .unwrap_or_else(|| id.to_owned())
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

    fn synthetic() -> Bundles {
        Bundles::build(
            &["only-en = English only\nshared = Shared { $name }\n"],
            &["shared = Partagé { $name }\n"],
            &["shared = Compartido { $name }\n"],
            &["shared = Gedeeld { $name }\n"],
            &["shared = Geteilt { $name }\n"],
            &["shared = 已共享 { $name }\n"],
        )
    }

    #[test]
    fn pre_translation_install_needs_no_config_and_both_ca_files() {
        for (config, cert, key, expected) in [
            (true, true, true, false),
            (false, true, false, false),
            (false, false, true, false),
            (false, true, true, true),
            (false, false, false, false),
        ] {
            assert_eq!(
                is_pre_translation_install(config, cert, key),
                expected,
                "{config} {cert} {key}"
            );
        }
    }

    #[test]
    fn falls_back_to_english_then_to_the_id() {
        let b = synthetic();
        assert_eq!(tr_with(&b, Language::Fr, "only-en", &[]), "English only");
        assert_eq!(
            tr_with(&b, Language::Fr, "shared", &[("name", Arg::from("x"))]),
            "Partagé x"
        );
        assert_eq!(tr_with(&b, Language::Es, "missing-id", &[]), "missing-id");
    }

    #[test]
    fn duplicate_ids_keep_the_first_definition_and_parse_errors_keep_the_rest() {
        let b = Bundles::build(
            &["a = first\na = second\n!!! broken\nb = still here\n"],
            &[""],
            &[""],
            &[""],
            &[""],
            &[""],
        );
        assert_eq!(tr_with(&b, Language::En, "a", &[]), "first");
        assert_eq!(tr_with(&b, Language::En, "b", &[]), "still here");
    }

    #[test]
    fn output_has_no_unicode_isolation_marks() {
        let b = synthetic();
        let out = tr_with(&b, Language::En, "shared", &[("name", Arg::from("v"))]);
        assert_eq!(out, "Shared v");
        assert!(!out.contains(['\u{2068}', '\u{2069}']));
    }

    #[test]
    fn french_zero_selects_the_singular_variant() {
        let source =
            "n = { $count ->\n    [one] { $count } site\n   *[other] { $count } sites\n}\n";
        let b = Bundles::build(
            &[source],
            &[source],
            &[source],
            &[source],
            &[source],
            &[source],
        );
        for (lang, count, expected) in [
            (Language::Fr, 0_u32, "0 site"),
            (Language::Fr, 1, "1 site"),
            (Language::Fr, 2, "2 sites"),
            (Language::En, 0, "0 sites"),
            (Language::En, 1, "1 site"),
            (Language::Es, 0, "0 sites"),
            (Language::Nl, 0, "0 sites"),
            (Language::Nl, 1, "1 site"),
            (Language::De, 0, "0 sites"),
            (Language::Zh, 2, "2 sites"),
        ] {
            assert_eq!(
                tr_with(&b, lang, "n", &[("count", Arg::from(count))]),
                expected,
                "{lang:?} {count}"
            );
        }
    }

    #[test]
    fn numbers_render_without_grouping() {
        let b = Bundles::build(&["p = port { $port }\n"], &[""], &[""], &[""], &[""], &[""]);
        assert_eq!(
            tr_with(&b, Language::En, "p", &[("port", Arg::from(8080_u16))]),
            "port 8080"
        );
    }

    #[test]
    fn resolve_language_cases() {
        for (configured, os, expected) in [
            (Some(Language::Es), Some("fr_FR.UTF-8"), Language::Es),
            (None, Some("fr_FR.UTF-8"), Language::Fr),
            (None, Some("es-419"), Language::Es),
            (None, Some("nl_NL.UTF-8"), Language::Nl),
            (None, Some("de_DE"), Language::De),
            (None, Some("zh_CN"), Language::Zh),
            (None, Some("pt_BR"), Language::En),
            (None, Some("C"), Language::En),
            (None, None, Language::En),
            (Some(Language::En), Some("fr"), Language::En),
        ] {
            assert_eq!(
                resolve_language(configured, os),
                expected,
                "{configured:?} {os:?}"
            );
        }
    }

    #[test]
    fn language_cell_round_trips_every_language() {
        let cell = LanguageCell::default();
        assert_eq!(cell.get(), Language::En);
        for lang in Language::ALL {
            cell.set(lang);
            assert_eq!(cell.get(), lang);
        }
        assert_eq!(LanguageCell::new(Language::Fr).get(), Language::Fr);
        assert_eq!(LanguageCell::new(Language::De).get(), Language::De);
    }

    #[test]
    fn tr_macro_passes_named_args() {
        assert_eq!(
            tr!(Language::En, "cli-language-set"),
            tr(Language::En, "cli-language-set", &[])
        );
        assert!(has_message(Language::Fr, "cli-language-set"));
        assert!(!has_message(Language::Fr, "no-such-message"));
    }

    #[test]
    fn langid_parses_every_language() {
        for lang in Language::ALL {
            assert_eq!(langid(lang).unwrap().to_string(), lang.as_str());
        }
    }
}
