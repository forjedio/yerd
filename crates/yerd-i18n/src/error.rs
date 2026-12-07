//! Typed errors for `yerd-i18n`.

use thiserror::Error;

/// Something went wrong building a translation bundle.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum I18nError {
    /// A language code did not parse as a BCP 47 language identifier.
    #[error("invalid language tag {tag:?}")]
    InvalidLanguageTag {
        /// The tag that failed to parse.
        tag: String,
    },
}
