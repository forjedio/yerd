//! The user-interface language shared by the persisted config, the IPC wire and
//! every client.
//!
//! [`Language`] is the single global setting the daemon owns. Clients render
//! their own text in it, and [`Language::from_locale_tag`] maps an OS locale
//! tag (`fr_FR.UTF-8`, `es-419`, `nl_BE`, `C`) onto it for the first-run default. The
//! module does no I/O: callers read the OS locale and hand the tag in.

use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

/// A language Yerd's user interface can be shown in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    /// English, the source language and the fallback for missing text.
    #[default]
    En,
    /// French.
    Fr,
    /// Spanish.
    Es,
    /// Dutch.
    Nl,
    /// German.
    De,
    /// Simplified Chinese.
    Zh,
}

impl Language {
    /// Every language, in display order.
    pub const ALL: [Self; 6] = [Self::En, Self::Fr, Self::Es, Self::Nl, Self::De, Self::Zh];

    /// The wire and config spelling (`en`, `fr`, `es`, `nl`, `de`, `zh`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::Nl => "nl",
            Self::De => "de",
            Self::Zh => "zh",
        }
    }

    /// The language's own name for itself (`English`, `Français`, `Español`,
    /// `Nederlands`, `Deutsch`, `简体中文`).
    #[must_use]
    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::Nl => "Nederlands",
            Self::De => "Deutsch",
            Self::Zh => "简体中文",
        }
    }

    /// Maps an OS locale tag to a language.
    ///
    /// Unsupported locales, including `C`, `POSIX` and an empty tag, fall back
    /// to English. See [`Self::matching_locale_tag`] for the matching rules.
    #[must_use]
    pub fn from_locale_tag(tag: &str) -> Self {
        Self::matching_locale_tag(tag).unwrap_or(Self::En)
    }

    /// Matches the primary language subtag, returning `None` for unsupported locales.
    /// Only Simplified Chinese ships, so `zh` also checks the script or, when
    /// omitted, the region. A bare `zh` defaults to Simplified Chinese.
    #[must_use]
    pub fn matching_locale_tag(tag: &str) -> Option<Self> {
        let locale = tag.split(['.', '@']).next()?.trim().to_ascii_lowercase();
        let mut subtags = locale.split(['-', '_']);
        match subtags.next()? {
            "en" => Some(Self::En),
            "fr" => Some(Self::Fr),
            "es" => Some(Self::Es),
            "nl" => Some(Self::Nl),
            "de" => Some(Self::De),
            "zh" => match subtags.next() {
                None | Some("hans" | "cn" | "sg" | "my") => Some(Self::Zh),
                _ => None,
            },
            _ => None,
        }
    }
}

impl FromStr for Language {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "en" => Ok(Self::En),
            "fr" => Ok(Self::Fr),
            "es" => Ok(Self::Es),
            "nl" => Ok(Self::Nl),
            "de" => Ok(Self::De),
            "zh" => Ok(Self::Zh),
            _ => Err(CoreError::InvalidLanguage {
                input: s.to_owned(),
            }),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn from_locale_tag_cases() {
        for (tag, expected) in [
            ("fr_FR.UTF-8", Language::Fr),
            ("fr-CA", Language::Fr),
            ("fr", Language::Fr),
            ("FR_be@euro", Language::Fr),
            ("es_419", Language::Es),
            ("ES", Language::Es),
            ("es-ES", Language::Es),
            ("nl_NL.UTF-8", Language::Nl),
            ("nl-BE", Language::Nl),
            ("NL", Language::Nl),
            ("en_GB", Language::En),
            ("en-US", Language::En),
            ("de_DE", Language::De),
            ("de-AT", Language::De),
            ("de_CH.UTF-8", Language::De),
            ("DE", Language::De),
            ("zh_CN.UTF-8", Language::Zh),
            ("zh-Hans-SG", Language::Zh),
            ("zh-Hans-TW", Language::Zh),
            ("zh_TW.UTF-8", Language::En),
            ("zh-Hant-HK", Language::En),
            ("zh-Hant-CN", Language::En),
            ("ZH", Language::Zh),
            ("it_IT", Language::En),
            ("C", Language::En),
            ("C.UTF-8", Language::En),
            ("POSIX", Language::En),
            ("", Language::En),
            ("pt-BR", Language::En),
            ("french", Language::En),
        ] {
            assert_eq!(Language::from_locale_tag(tag), expected, "{tag:?}");
        }
    }

    #[test]
    fn matching_locale_tag_cases() {
        for (tag, expected) in [
            ("fr_FR.UTF-8", Some(Language::Fr)),
            ("es_419", Some(Language::Es)),
            ("nl_NL", Some(Language::Nl)),
            ("en_GB", Some(Language::En)),
            ("EN-us", Some(Language::En)),
            ("de_DE", Some(Language::De)),
            ("zh", Some(Language::Zh)),
            ("zh_CN.UTF-8", Some(Language::Zh)),
            ("zh-SG", Some(Language::Zh)),
            ("zh_MY", Some(Language::Zh)),
            ("zh-Hans", Some(Language::Zh)),
            ("zh-Hans-TW", Some(Language::Zh)),
            ("ZH_hAnS_hk.UTF-8", Some(Language::Zh)),
            ("zh-Hant", None),
            ("zh-Hant-CN", None),
            ("zh-Hant-HK", None),
            ("zh_TW.UTF-8", None),
            ("zh_HK", None),
            ("zh-MO", None),
            ("zh-US", None),
            ("pt-BR", None),
            ("C", None),
            ("C.UTF-8", None),
            ("POSIX", None),
            ("", None),
        ] {
            assert_eq!(Language::matching_locale_tag(tag), expected, "{tag:?}");
        }
    }

    #[test]
    fn as_str_native_name_and_from_str_agree() {
        for (lang, code, name) in [
            (Language::En, "en", "English"),
            (Language::Fr, "fr", "Français"),
            (Language::Es, "es", "Español"),
            (Language::Nl, "nl", "Nederlands"),
            (Language::De, "de", "Deutsch"),
            (Language::Zh, "zh", "简体中文"),
        ] {
            assert_eq!(lang.as_str(), code);
            assert_eq!(lang.native_name(), name);
            assert_eq!(code.parse::<Language>().unwrap(), lang);
        }
        assert_eq!(
            Language::ALL,
            [
                Language::En,
                Language::Fr,
                Language::Es,
                Language::Nl,
                Language::De,
                Language::Zh
            ]
        );
        assert_eq!(Language::default(), Language::En);
    }

    #[test]
    fn from_str_rejects_unknown_codes() {
        for input in ["", "it", "DE", "EN", "fr_FR", "english"] {
            assert!(input.parse::<Language>().is_err(), "{input:?}");
        }
    }
}
