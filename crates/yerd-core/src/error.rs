//! Error types for `yerd-core`.
//!
//! `CoreError` is the single error type exposed by every fallible public API
//! in this crate. Each variant carries a typed `*Reason` sub-enum so callers
//! can match on precise failure modes without parsing message strings.
//!
//! Every public error enum carries `#[non_exhaustive]` so additions are
//! semver-compatible.

use std::fmt;

use thiserror::Error;

/// Errors produced by `yerd-core`.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CoreError {
    /// A string failed to parse as a [`PhpVersion`](crate::PhpVersion).
    #[error("invalid PHP version {input:?}: {reason}")]
    InvalidPhpVersion {
        /// The raw input that failed to parse.
        input: String,
        /// Why it failed.
        reason: PhpVersionErrorReason,
    },

    /// A string failed to validate as a [`Tld`](crate::Tld).
    #[error("invalid TLD {input:?}: {reason}")]
    InvalidTld {
        /// The raw input that failed validation.
        input: String,
        /// Why it failed.
        reason: TldErrorReason,
    },

    /// A site with this name is already present in the router.
    #[error("site {name:?} already exists in router")]
    DuplicateSite {
        /// The (lowercased) site name that collided.
        name: String,
    },

    /// No site with this name is present in the router.
    #[error("site {name:?} not found in router")]
    SiteNotFound {
        /// The (lowercased) site name that was looked up.
        name: String,
    },

    /// A site name failed validation.
    #[error("site name {name:?} is invalid: {reason}")]
    InvalidSiteName {
        /// The raw name that failed validation.
        name: String,
        /// Why it failed.
        reason: SiteNameErrorReason,
    },

    /// A string failed to validate as a [`Domain`](crate::Domain).
    #[error("invalid domain {input:?}: {reason}")]
    InvalidDomain {
        /// The raw input that failed validation.
        input: String,
        /// Why it failed.
        reason: DomainErrorReason,
    },

    /// Two sites in the router claim the same routable domain. A safety net
    /// mirroring [`Self::DuplicateSite`]: the daemon feeds a de-conflicted set,
    /// so this only surfaces for a direct [`SiteRouter`](crate::SiteRouter)
    /// caller (or a test) that inserts colliding domains.
    #[error("domain {domain:?} already routes to another site")]
    DuplicateDomain {
        /// The colliding domain sub-part (e.g. `"api.foo"` or `"*.foo"`).
        domain: String,
    },

    /// A string failed to parse as an
    /// [`UpstreamTarget`](crate::UpstreamTarget).
    #[error("invalid proxy target {input:?}: {reason}")]
    InvalidUpstreamTarget {
        /// The raw input that failed to parse.
        input: String,
        /// Why it failed.
        reason: UpstreamTargetErrorReason,
    },

    /// A whole-host proxy name failed validation.
    #[error("proxy name {name:?} is invalid: {reason}")]
    InvalidProxyName {
        /// The raw name that failed validation.
        name: String,
        /// Why it failed.
        reason: ProxyNameErrorReason,
    },

    /// A string failed to validate as a [`ProxyRule`](crate::ProxyRule) prefix.
    #[error("invalid proxy rule prefix {input:?}: {reason}")]
    InvalidProxyRule {
        /// The raw prefix that failed validation.
        input: String,
        /// Why it failed.
        reason: ProxyRuleErrorReason,
    },

    /// A string failed to validate as a [`RouteRule`](crate::RouteRule) prefix
    /// or target.
    #[error("invalid route rule {input:?}: {reason}")]
    InvalidRouteRule {
        /// The raw prefix or target that failed validation.
        input: String,
        /// Why it failed.
        reason: RouteRuleErrorReason,
    },

    /// A name or value failed to validate as a
    /// [`ResponseHeader`](crate::ResponseHeader).
    #[error("invalid response header {input:?}: {reason}")]
    InvalidResponseHeader {
        /// The raw name or value that failed validation.
        input: String,
        /// Why it failed.
        reason: ResponseHeaderErrorReason,
    },

    /// A string was not an
    /// [`OutboundProxyMode`](crate::network::OutboundProxyMode).
    #[error("invalid proxy mode {input:?}: expected system, manual, or off")]
    InvalidProxyMode {
        /// The raw input.
        input: String,
    },

    /// A string was not a [`Language`](crate::Language) code.
    #[error("invalid language {input:?}: expected en, fr, es, nl, de, or zh")]
    InvalidLanguage {
        /// The raw input.
        input: String,
    },

    /// A string failed to parse as an outbound
    /// [`ProxyUrl`](crate::network::ProxyUrl). Carries no input, so the message
    /// can never echo a proxy password.
    #[error("invalid proxy URL: {reason}")]
    InvalidProxyUrl {
        /// Why it failed.
        reason: ProxyUrlErrorReason,
    },

    /// A site-process definition, setting or global default failed validation
    /// (see [`crate::site_process`]).
    #[error("invalid site process {input:?}: {reason}")]
    InvalidSiteProcess {
        /// The raw value (or field name) that failed validation.
        input: String,
        /// Why it failed.
        reason: SiteProcessErrorReason,
    },

    /// A stored external-app choice (see [`crate::external_app`]) failed
    /// validation.
    #[error("invalid app choice {input:?}: {reason}")]
    InvalidAppChoice {
        /// The id, custom target or custom name that broke the rule.
        input: String,
        /// Why it failed.
        reason: AppChoiceErrorReason,
    },

    /// A worktree option, `git worktree list` output or an env override failed
    /// validation (see [`crate::worktree`]).
    #[error("invalid worktree value {input:?}: {reason}")]
    InvalidWorktree {
        /// The raw value that failed validation.
        input: String,
        /// Why it failed.
        reason: WorktreeErrorReason,
    },
}

/// Specific failure modes for [`crate::worktree`] parsing and rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WorktreeErrorReason {
    /// The location was not `inside` or `sibling`.
    UnknownLocation,
    /// The database mode was not recognised.
    UnknownDatabaseMode,
    /// The build choice was not recognised.
    UnknownBuild,
    /// A `script:` build named a script Yerd does not run.
    ScriptNotAllowed,
    /// A `worker:` build named an invalid process name.
    InvalidWorkerName,
    /// The output of `git worktree list --porcelain -z` could not be read.
    UnreadableList,
    /// An env override used a `{{placeholder}}` Yerd does not know.
    UnknownPlaceholder,
}

impl fmt::Display for WorktreeErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::UnknownLocation => "location must be inside or sibling",
            Self::UnknownDatabaseMode => {
                "database must be share, auto, empty, clone-main, clone-<branch>, reuse, reset or reseed"
            }
            Self::UnknownBuild => "build must be auto, skip, script:<name> or worker:<name>",
            Self::ScriptNotAllowed => {
                "build script must be build, prod, build:prod, build-prod or production"
            }
            Self::InvalidWorkerName => "worker must be a valid process name",
            Self::UnreadableList => "git's worktree list could not be read",
            Self::UnknownPlaceholder => {
                "placeholders are {{domain}}, {{scheme}}, {{branch}}, {{parent}} and {{site}}"
            }
        };
        f.write_str(msg)
    }
}

/// Specific failure modes for an [`AppChoice`](crate::AppChoice).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AppChoiceErrorReason {
    /// A catalogue choice had an empty id.
    EmptyId,
    /// A custom target is neither an absolute `.app` path nor a desktop-file id.
    InvalidTarget,
    /// A custom app name was empty.
    EmptyName,
    /// A custom app name was longer than
    /// [`MAX_CUSTOM_NAME_CHARS`](crate::external_app::MAX_CUSTOM_NAME_CHARS).
    NameTooLong,
}

impl fmt::Display for AppChoiceErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyId => f.write_str("app id must not be empty"),
            Self::InvalidTarget => {
                f.write_str("custom app target must be an absolute .app path or a .desktop id")
            }
            Self::EmptyName => f.write_str("custom app name must not be empty"),
            Self::NameTooLong => write!(
                f,
                "custom app name is longer than {} characters",
                crate::external_app::MAX_CUSTOM_NAME_CHARS
            ),
        }
    }
}

/// Specific failure modes for [`crate::site_process`] validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SiteProcessErrorReason {
    /// The process name was not `[a-z0-9][a-z0-9_-]{0,31}`.
    InvalidName,
    /// The command was empty after trimming.
    EmptyCommand,
    /// The command held a control, tab or invisible formatting character.
    CommandHiddenCharacter,
    /// The working directory was empty, not a safe relative path, or held a
    /// control or invisible formatting character.
    InvalidCwd,
    /// A `run` process carried a readiness check (only `daemon` may).
    ReadinessOnRun,
    /// A `tcp` readiness check named port 0.
    ZeroPort,
    /// A `file` readiness check was empty, not a safe relative path, or held a
    /// control or invisible formatting character.
    InvalidReadyFile,
    /// A `delay` readiness check was zero seconds.
    ZeroDelay,
    /// A stop grace period was zero seconds.
    ZeroStopGrace,
    /// An idle timeout was zero minutes.
    ZeroIdleTimeout,
    /// Two processes on one site share a name.
    DuplicateName,
    /// A stop signal was not `TERM`, `INT` or `QUIT`.
    UnknownStopSignal,
    /// A global default was zero.
    ZeroDefault,
    /// A global-default field name was not recognised.
    UnknownDefaultField,
}

impl fmt::Display for SiteProcessErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::InvalidName => {
                "name must be 1-32 characters of a-z, 0-9, '_' or '-', starting with a letter or digit"
            }
            Self::EmptyCommand => "command must not be empty",
            Self::CommandHiddenCharacter => {
                "command must not contain control, tab or invisible formatting characters"
            }
            Self::InvalidCwd => {
                "working directory must be a relative path inside the site with no '..' component"
            }
            Self::ReadinessOnRun => "only daemon processes can have a readiness check",
            Self::ZeroPort => "readiness port must be in 1..=65535",
            Self::InvalidReadyFile => {
                "readiness file must be a relative path with no '..' component"
            }
            Self::ZeroDelay => "readiness delay must be greater than zero",
            Self::ZeroStopGrace => "stop grace must be greater than zero",
            Self::ZeroIdleTimeout => "idle timeout must be greater than zero",
            Self::DuplicateName => "a process with this name already exists on the site",
            Self::UnknownStopSignal => "stop signal must be TERM, INT or QUIT",
            Self::ZeroDefault => "value must be greater than zero",
            Self::UnknownDefaultField => "unknown site-process default",
        };
        f.write_str(msg)
    }
}

/// Specific failure modes for outbound [`ProxyUrl`](crate::network::ProxyUrl)
/// parsing and merging.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProxyUrlErrorReason {
    /// Input was empty.
    Empty,
    /// Scheme was neither `http` nor `https` (SOCKS included).
    UnsupportedScheme,
    /// Input carried a path, query, or fragment.
    HasPathOrQuery,
    /// The `user[:password]@` part was malformed (empty user, whitespace).
    InvalidUserinfo,
    /// The host was empty.
    MissingHost,
    /// The host was not an IP address or a plain DNS hostname.
    InvalidHost,
    /// The port was non-numeric, zero, or out of `u16` range.
    InvalidPort,
    /// A redacted `***` password was submitted for a URL whose scheme, user,
    /// host, or port changed (or with nothing stored), so the real password
    /// must be re-entered.
    RedactedPasswordChanged,
}

impl fmt::Display for ProxyUrlErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::Empty => "proxy URL must not be empty",
            Self::UnsupportedScheme => {
                "proxy scheme must be http or https (SOCKS is not supported)"
            }
            Self::HasPathOrQuery => "proxy URL must not contain a path, query, or fragment",
            Self::InvalidUserinfo => "proxy credentials must be user[:password]@ with no spaces",
            Self::MissingHost => "proxy host must not be empty",
            Self::InvalidHost => "proxy host is not a valid IP or hostname",
            Self::InvalidPort => "proxy port must be a number in 1..=65535",
            Self::RedactedPasswordChanged => "re-enter the proxy password",
        };
        f.write_str(msg)
    }
}

/// Specific failure modes for [`UpstreamTarget`](crate::UpstreamTarget) parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UpstreamTargetErrorReason {
    /// Input was empty.
    Empty,
    /// Input had no `scheme://` separator.
    MissingScheme,
    /// Scheme was neither `http` nor `https`.
    UnsupportedScheme,
    /// Input carried `user:pass@` credentials.
    HasCredentials,
    /// Input carried a path, query, or fragment.
    HasPathOrQuery,
    /// The host was empty.
    MissingHost,
    /// The host was not an IP address or a plain DNS hostname (or an
    /// unbracketed IPv6 literal).
    InvalidHost,
    /// The port was absent-but-colon, non-numeric, zero, or out of `u16` range.
    InvalidPort,
}

impl fmt::Display for UpstreamTargetErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::Empty => "target must not be empty",
            Self::MissingScheme => "target must start with http:// or https://",
            Self::UnsupportedScheme => "target scheme must be http or https",
            Self::HasCredentials => "target must not contain credentials",
            Self::HasPathOrQuery => "target must not contain a path, query, or fragment",
            Self::MissingHost => "target host must not be empty",
            Self::InvalidHost => "target host is not a valid IP or hostname",
            Self::InvalidPort => "target port must be a number in 1..=65535",
        };
        f.write_str(msg)
    }
}

/// Specific failure modes for whole-host proxy-name validation.
///
/// A proxy name is one or more dot-separated DNS labels, so its shape rules are
/// the domain sub-part rules: [`Self::Shape`] carries the underlying
/// [`DomainErrorReason`] verbatim rather than restating them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProxyNameErrorReason {
    /// The name was a wildcard pattern (leftmost `*` label).
    Wildcard,
    /// The name was not a valid domain sub-part.
    Shape(DomainErrorReason),
}

impl fmt::Display for ProxyNameErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wildcard => f.write_str("a proxy name must not be a wildcard"),
            Self::Shape(reason) => reason.fmt(f),
        }
    }
}

/// Specific failure modes for [`ProxyRule`](crate::ProxyRule) prefix validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProxyRuleErrorReason {
    /// Prefix was empty.
    Empty,
    /// Prefix did not begin with `/`.
    NotAbsolute,
    /// Prefix contained a `..` path component.
    ContainsDotDot,
    /// Prefix contained an ASCII/Unicode control character.
    ContainsControl,
}

impl fmt::Display for ProxyRuleErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::Empty => "prefix must not be empty",
            Self::NotAbsolute => "prefix must begin with '/'",
            Self::ContainsDotDot => "prefix must not contain a '..' component",
            Self::ContainsControl => "prefix must not contain control characters",
        };
        f.write_str(msg)
    }
}

/// Specific failure modes for [`RouteRule`](crate::RouteRule) validation.
///
/// The prefix reasons mirror [`ProxyRuleErrorReason`]; the two target reasons
/// have no proxy-rule equivalent, since a proxy rule's target is a URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RouteRuleErrorReason {
    /// Prefix was empty.
    EmptyPrefix,
    /// Prefix did not begin with `/`.
    PrefixNotAbsolute,
    /// Prefix contained an ASCII/Unicode control character.
    PrefixContainsControl,
    /// Prefix contained a `..` path component.
    PrefixContainsDotDot,
    /// Target was empty.
    EmptyTarget,
    /// Target was not a safe relative path: it was absolute, carried a drive or
    /// UNC prefix, contained a `..` component, or held a control character.
    InvalidTarget,
}

impl fmt::Display for RouteRuleErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::EmptyPrefix => "prefix must not be empty",
            Self::PrefixNotAbsolute => "prefix must begin with '/'",
            Self::PrefixContainsControl => "prefix must not contain control characters",
            Self::PrefixContainsDotDot => "prefix must not contain a '..' component",
            Self::EmptyTarget => "target must not be empty",
            Self::InvalidTarget => "target must be a relative path with no '..' component",
        };
        f.write_str(msg)
    }
}

/// Specific failure modes for [`ResponseHeader`](crate::ResponseHeader)
/// validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResponseHeaderErrorReason {
    /// Name was empty.
    EmptyName,
    /// Name was not an RFC 9110 token.
    InvalidName,
    /// Name is a header Yerd manages (hop-by-hop, framing, `Host`) or one whose
    /// replacement would break the response (`Set-Cookie`, `Location`, ...).
    ReservedName,
    /// Value was empty after trimming surrounding spaces and tabs.
    EmptyValue,
    /// Value contained a control character other than a tab.
    InvalidValue,
}

impl fmt::Display for ResponseHeaderErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::EmptyName => "name must not be empty",
            Self::InvalidName => "name must be a valid HTTP header name",
            Self::ReservedName => {
                "Yerd manages this header or replacing it would break responses, so it cannot be set"
            },
            Self::EmptyValue => "value must not be empty",
            Self::InvalidValue => "value must not contain control characters such as CR, LF or NUL",
        };
        f.write_str(msg)
    }
}

/// Specific failure modes for [`PhpVersion`](crate::PhpVersion) parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PhpVersionErrorReason {
    /// Input was empty.
    Empty,
    /// Input parsed a major number but had no `.minor` part.
    MissingMinor,
    /// Major or minor contained non-digit bytes, was empty, or overflowed `u16`.
    NonNumeric,
    /// Input had a non-empty prefix that wasn't ASCII "php" (case-insensitive),
    /// or anything followed `php` other than digits.
    UnsupportedPrefix,
    /// Major parsed but fell outside the accepted `5..=9` range.
    MajorOutOfRange,
    /// Minor parsed but fell outside the accepted `0..=99` range.
    MinorOutOfRange,
}

impl fmt::Display for PhpVersionErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::Empty => "input is empty",
            Self::MissingMinor => "missing minor version",
            Self::NonNumeric => "version parts must be ASCII digits",
            Self::UnsupportedPrefix => "only the ASCII \"php\" prefix is accepted",
            Self::MajorOutOfRange => "major version must be 5..=9",
            Self::MinorOutOfRange => "minor version must be 0..=99",
        };
        f.write_str(msg)
    }
}

/// Specific failure modes for [`Tld`](crate::Tld) construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TldErrorReason {
    /// Input was empty (possibly after stripping one trailing dot).
    Empty,
    /// Input started with `.`, or still ended with `.` after the single trailing-dot strip.
    LeadingOrTrailingDot,
    /// Two adjacent dots produced an empty label.
    ConsecutiveDots,
    /// Input contained ASCII whitespace.
    ContainsWhitespace,
    /// Input contained a byte > 0x7F (non-ASCII).
    NonAscii,
    /// A label contained a character not in `[a-z0-9-]`.
    InvalidCharacter,
    /// A label exceeded 63 bytes.
    LabelTooLong,
    /// A label started or ended with `-`.
    LeadingOrTrailingHyphen,
    /// Total input length exceeded 253 bytes (RFC 1035).
    TooLong,
    /// A selectable TLD must be a single DNS label.
    MultiLabel,
    /// The label is reserved for other uses (`local`, `localhost`).
    Reserved,
    /// The label is a live public (ICANN) TLD.
    PublicSuffix,
    /// The label looks like a number (all digits, or `0x` plus hex digits),
    /// so URL parsers would read names under it as IPv4 addresses.
    Numeric,
    /// The label starts with the IDNA `xn--` prefix. Yerd has no Punycode
    /// decoder, and browsers refuse such a label unless it decodes, so every
    /// `xn--` label is refused for selection.
    Punycode,
}

impl fmt::Display for TldErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::Empty => "tld must not be empty",
            Self::LeadingOrTrailingDot => "tld must not have a leading or trailing dot",
            Self::ConsecutiveDots => "tld must not contain consecutive dots",
            Self::ContainsWhitespace => "tld must not contain whitespace",
            Self::NonAscii => "tld must be ASCII",
            Self::InvalidCharacter => "tld labels may only contain [a-z0-9-]",
            Self::LabelTooLong => "tld label exceeds 63 bytes",
            Self::LeadingOrTrailingHyphen => "tld labels must not start or end with '-'",
            Self::TooLong => "tld exceeds 253 bytes",
            Self::MultiLabel => "tld must be a single label",
            Self::Reserved => "tld is reserved (local, localhost)",
            Self::PublicSuffix => "tld is a public top-level domain",
            Self::Numeric => "tld must not look like a number",
            Self::Punycode => "tld must not be an xn-- (Punycode) label",
        };
        f.write_str(msg)
    }
}

/// Specific failure modes for site-name validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SiteNameErrorReason {
    /// Input was empty.
    Empty,
    /// Site names are single DNS labels and must not contain `.`.
    ContainsDot,
    /// A character was outside the DNS-safe alphabet `[a-z0-9-]`,
    /// or input was non-ASCII / contained whitespace.
    InvalidCharacter,
    /// Site name exceeded 63 bytes (RFC 1035 single label).
    LabelTooLong,
    /// Site name started or ended with `-`.
    LeadingOrTrailingHyphen,
}

impl fmt::Display for SiteNameErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::Empty => "site name must not be empty",
            Self::ContainsDot => "site name must not contain '.'",
            Self::InvalidCharacter => "site name may only contain [a-z0-9-]",
            Self::LabelTooLong => "site name exceeds 63 bytes",
            Self::LeadingOrTrailingHyphen => "site name must not start or end with '-'",
        };
        f.write_str(msg)
    }
}

/// Specific failure modes for [`Domain`](crate::Domain) validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DomainErrorReason {
    /// Input was empty (possibly after stripping the TLD and one trailing dot).
    Empty,
    /// A label was empty (leading dot, trailing dot, or consecutive dots).
    EmptyLabel,
    /// The FQDN was not a strict subdomain of the configured TLD.
    NotUnderTld,
    /// A `*` appeared anywhere but as the leftmost label.
    MisplacedWildcard,
    /// A bare `*` with no following labels (a TLD-level catch-all is not allowed).
    BareWildcard,
    /// A label contained a character not in `[a-z0-9-]` (and was not the
    /// leftmost `*`), or the input was non-ASCII.
    InvalidCharacter,
    /// A label exceeded 63 bytes.
    LabelTooLong,
    /// A label started or ended with `-`.
    LeadingOrTrailingHyphen,
    /// The domain sub-part exceeded 253 bytes.
    TooLong,
}

impl fmt::Display for DomainErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::Empty => "domain must not be empty",
            Self::EmptyLabel => "domain must not contain an empty label",
            Self::NotUnderTld => "domain must be a subdomain of the configured TLD",
            Self::MisplacedWildcard => "'*' is only allowed as the leftmost label",
            Self::BareWildcard => "a bare '*' wildcard is not allowed",
            Self::InvalidCharacter => "domain labels may only contain [a-z0-9-]",
            Self::LabelTooLong => "domain label exceeds 63 bytes",
            Self::LeadingOrTrailingHyphen => "domain labels must not start or end with '-'",
            Self::TooLong => "domain exceeds 253 bytes",
        };
        f.write_str(msg)
    }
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

    #[test]
    fn display_invalid_php_contains_input_and_reason() {
        let e = CoreError::InvalidPhpVersion {
            input: "v8.3".into(),
            reason: PhpVersionErrorReason::UnsupportedPrefix,
        };
        let s = e.to_string();
        assert!(s.contains("v8.3"), "missing input in: {s}");
        assert!(s.contains("php"), "missing reason phrase in: {s}");
    }

    #[test]
    fn display_duplicate_site_contains_name() {
        let e = CoreError::DuplicateSite { name: "foo".into() };
        assert!(e.to_string().contains("foo"));
    }

    #[test]
    fn display_site_not_found_contains_name() {
        let e = CoreError::SiteNotFound { name: "bar".into() };
        assert!(e.to_string().contains("bar"));
    }

    #[test]
    fn error_is_send_sync_clone_eq() {
        fn assert_traits<T: Send + Sync + Clone + Eq>() {}
        assert_traits::<CoreError>();
        assert_traits::<PhpVersionErrorReason>();
        assert_traits::<TldErrorReason>();
        assert_traits::<SiteNameErrorReason>();
        assert_traits::<DomainErrorReason>();
    }

    /// Construct every variant of `CoreError` and every `*Reason` variant.
    /// Acts as a tripwire: when a new variant is added without updating this
    /// test, coverage drops and the omission becomes visible.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn construct_every_error_variant() {
        let _ = CoreError::InvalidPhpVersion {
            input: "x".into(),
            reason: PhpVersionErrorReason::Empty,
        };
        let _ = CoreError::InvalidTld {
            input: "x".into(),
            reason: TldErrorReason::Empty,
        };
        let _ = CoreError::DuplicateSite { name: "x".into() };
        let _ = CoreError::SiteNotFound { name: "x".into() };
        for reason in [
            AppChoiceErrorReason::EmptyId,
            AppChoiceErrorReason::InvalidTarget,
            AppChoiceErrorReason::EmptyName,
            AppChoiceErrorReason::NameTooLong,
        ] {
            let error = CoreError::InvalidAppChoice {
                input: "x".into(),
                reason,
            };
            assert!(error.to_string().contains(&reason.to_string()));
        }
        let _ = CoreError::InvalidSiteName {
            name: "x".into(),
            reason: SiteNameErrorReason::Empty,
        };
        let _ = CoreError::InvalidDomain {
            input: "x".into(),
            reason: DomainErrorReason::Empty,
        };
        let _ = CoreError::DuplicateDomain { domain: "x".into() };
        let _ = CoreError::InvalidProxyName {
            name: "x".into(),
            reason: ProxyNameErrorReason::Wildcard,
        };

        for r in [
            PhpVersionErrorReason::Empty,
            PhpVersionErrorReason::MissingMinor,
            PhpVersionErrorReason::NonNumeric,
            PhpVersionErrorReason::UnsupportedPrefix,
            PhpVersionErrorReason::MajorOutOfRange,
            PhpVersionErrorReason::MinorOutOfRange,
        ] {
            assert!(!r.to_string().is_empty());
            let _debug = format!("{r:?}");
        }

        for r in [
            TldErrorReason::Empty,
            TldErrorReason::LeadingOrTrailingDot,
            TldErrorReason::ConsecutiveDots,
            TldErrorReason::ContainsWhitespace,
            TldErrorReason::NonAscii,
            TldErrorReason::InvalidCharacter,
            TldErrorReason::LabelTooLong,
            TldErrorReason::LeadingOrTrailingHyphen,
            TldErrorReason::TooLong,
            TldErrorReason::MultiLabel,
            TldErrorReason::Reserved,
            TldErrorReason::PublicSuffix,
            TldErrorReason::Numeric,
            TldErrorReason::Punycode,
        ] {
            assert!(!r.to_string().is_empty());
            let _debug = format!("{r:?}");
        }

        for r in [
            SiteNameErrorReason::Empty,
            SiteNameErrorReason::ContainsDot,
            SiteNameErrorReason::InvalidCharacter,
            SiteNameErrorReason::LabelTooLong,
            SiteNameErrorReason::LeadingOrTrailingHyphen,
        ] {
            assert!(!r.to_string().is_empty());
            let _debug = format!("{r:?}");
        }

        for r in [
            DomainErrorReason::Empty,
            DomainErrorReason::EmptyLabel,
            DomainErrorReason::NotUnderTld,
            DomainErrorReason::MisplacedWildcard,
            DomainErrorReason::BareWildcard,
            DomainErrorReason::InvalidCharacter,
            DomainErrorReason::LabelTooLong,
            DomainErrorReason::LeadingOrTrailingHyphen,
            DomainErrorReason::TooLong,
        ] {
            assert!(!r.to_string().is_empty());
            let _debug = format!("{r:?}");
        }

        let _ = CoreError::InvalidProxyMode { input: "x".into() };
        let _ = CoreError::InvalidLanguage { input: "x".into() };
        let _ = CoreError::InvalidProxyUrl {
            reason: ProxyUrlErrorReason::Empty,
        };
        for r in [
            ProxyUrlErrorReason::Empty,
            ProxyUrlErrorReason::UnsupportedScheme,
            ProxyUrlErrorReason::HasPathOrQuery,
            ProxyUrlErrorReason::InvalidUserinfo,
            ProxyUrlErrorReason::MissingHost,
            ProxyUrlErrorReason::InvalidHost,
            ProxyUrlErrorReason::InvalidPort,
            ProxyUrlErrorReason::RedactedPasswordChanged,
        ] {
            assert!(!r.to_string().is_empty());
            let _debug = format!("{r:?}");
        }

        let _ = CoreError::InvalidSiteProcess {
            input: "x".into(),
            reason: SiteProcessErrorReason::InvalidName,
        };
        for r in [
            SiteProcessErrorReason::InvalidName,
            SiteProcessErrorReason::EmptyCommand,
            SiteProcessErrorReason::CommandHiddenCharacter,
            SiteProcessErrorReason::InvalidCwd,
            SiteProcessErrorReason::ReadinessOnRun,
            SiteProcessErrorReason::ZeroPort,
            SiteProcessErrorReason::InvalidReadyFile,
            SiteProcessErrorReason::ZeroDelay,
            SiteProcessErrorReason::ZeroStopGrace,
            SiteProcessErrorReason::ZeroIdleTimeout,
            SiteProcessErrorReason::DuplicateName,
            SiteProcessErrorReason::UnknownStopSignal,
            SiteProcessErrorReason::ZeroDefault,
            SiteProcessErrorReason::UnknownDefaultField,
        ] {
            assert!(!r.to_string().is_empty());
            let _debug = format!("{r:?}");
        }

        for r in [
            ProxyNameErrorReason::Wildcard,
            ProxyNameErrorReason::Shape(DomainErrorReason::Empty),
        ] {
            assert!(!r.to_string().is_empty());
            let _debug = format!("{r:?}");
        }
    }
}
