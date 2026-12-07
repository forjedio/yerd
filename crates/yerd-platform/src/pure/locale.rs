//! Pure helpers for reading the user's preferred locale: POSIX environment
//! precedence and the macOS `AppleLanguages` preference.

/// The first non-empty value among `LC_ALL`, `LC_MESSAGES` and `LANG`, in that
/// POSIX precedence order.
///
/// `C` and `POSIX` count as values, so an explicit `LC_ALL=C` stops the search
/// rather than falling through to `LANG`.
#[must_use]
pub fn locale_from_env(
    lc_all: Option<&str>,
    lc_messages: Option<&str>,
    lang: Option<&str>,
) -> Option<String> {
    [lc_all, lc_messages, lang]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|v| !v.is_empty())
        .map(str::to_owned)
}

/// The first entry of `defaults read -g AppleLanguages` output, quoted or bare.
///
/// The output is an old-style plist array such as `(\n    "fr-FR",\n    en\n)`.
/// Output that doesn't start with `(` (such as the "does not exist" error
/// text) or that has no entry yields `None`.
#[must_use]
pub fn parse_apple_languages(stdout: &str) -> Option<String> {
    let body = stdout.trim_start().strip_prefix('(')?;
    let body = body.split(')').next().unwrap_or_default();
    body.split(',')
        .map(|entry| entry.trim().trim_matches('"').trim())
        .find(|entry| !entry.is_empty())
        .map(str::to_owned)
}

/// Whether `tag` is the POSIX default locale (`C`, `C.UTF-8`, `POSIX`), which
/// says nothing about the user's language.
#[must_use]
pub fn is_neutral_locale(tag: &str) -> bool {
    let primary = tag
        .trim()
        .split(['-', '_', '.', '@'])
        .next()
        .unwrap_or_default();
    primary.eq_ignore_ascii_case("c") || primary.eq_ignore_ascii_case("posix")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn is_neutral_locale_cases() {
        for (tag, expected) in [
            ("C", true),
            ("c", true),
            ("C.UTF-8", true),
            ("POSIX", true),
            ("posix", true),
            ("fr_FR.UTF-8", false),
            ("en_US", false),
            ("ca_ES", false),
            ("es-419", false),
        ] {
            assert_eq!(is_neutral_locale(tag), expected, "{tag:?}");
        }
    }

    #[test]
    fn locale_from_env_precedence() {
        for (lc_all, lc_messages, lang, expected) in [
            (
                Some("fr_FR.UTF-8"),
                Some("es_ES"),
                Some("en_US"),
                Some("fr_FR.UTF-8"),
            ),
            (None, Some("es_ES"), Some("en_US"), Some("es_ES")),
            (None, None, Some("en_US"), Some("en_US")),
            (Some(""), Some(""), Some("fr_CA"), Some("fr_CA")),
            (Some("  "), None, Some("es"), Some("es")),
            (Some("C"), None, Some("fr_FR"), Some("C")),
            (None, Some("POSIX"), Some("fr_FR"), Some("POSIX")),
            (None, None, None, None),
            (Some(""), Some(""), Some(""), None),
        ] {
            assert_eq!(
                locale_from_env(lc_all, lc_messages, lang).as_deref(),
                expected,
                "{lc_all:?} {lc_messages:?} {lang:?}"
            );
        }
    }

    #[test]
    fn parse_apple_languages_cases() {
        for (input, expected) in [
            ("(\n    \"fr-FR\",\n    \"en-GB\"\n)\n", Some("fr-FR")),
            ("(\n    en,\n    fr\n)\n", Some("en")),
            ("(\n    \"es-419\"\n)", Some("es-419")),
            ("(\"pt-BR\")", Some("pt-BR")),
            ("(\n)\n", None),
            ("()", None),
            ("", None),
            ("The domain/default pair of (kCFPreferencesAnyApplication, AppleLanguages) does not exist", None),
            ("garbage", None),
        ] {
            assert_eq!(parse_apple_languages(input).as_deref(), expected, "{input:?}");
        }
    }
}
