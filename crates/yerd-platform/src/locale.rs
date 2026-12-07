//! `LocaleSource` - the user's preferred OS locale, used to seed Yerd's
//! interface language on first run.
//!
//! Parsing lives in [`crate::pure::locale`]; the per-OS impls in `os/` only
//! gather the raw readings, exposed as [`crate::ActiveLocaleSource`].

/// Read the user's preferred OS locale.
pub trait LocaleSource {
    /// The preferred locale tag (`fr_FR.UTF-8`, `es-419`, `C`), or `None` when
    /// nothing is readable.
    fn preferred_locale(&self) -> Option<String>;
}

/// Test fake returning a fixed locale.
#[derive(Debug, Default, Clone)]
pub struct FakeLocaleSource {
    /// The tag [`LocaleSource::preferred_locale`] returns.
    pub locale: Option<String>,
}

impl FakeLocaleSource {
    /// A fake that reports `tag`.
    #[must_use]
    pub fn with(tag: &str) -> Self {
        Self {
            locale: Some(tag.to_owned()),
        }
    }
}

impl LocaleSource for FakeLocaleSource {
    fn preferred_locale(&self) -> Option<String> {
        self.locale.clone()
    }
}
