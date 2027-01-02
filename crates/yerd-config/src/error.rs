//! Error types for `yerd-config`.
//!
//! [`ConfigError`] is the single error type exposed by every fallible public
//! API in this crate. Each non-foreign variant carries a typed `*Reason`
//! sub-enum so callers can match on precise failure modes without parsing
//! message strings.
//!
//! Every public error enum carries `#[non_exhaustive]` so additions are
//! semver-compatible.

use std::fmt;
use std::path::PathBuf;

use thiserror::Error;

/// Errors produced by `yerd-config`.
///
/// Not `Clone` / `Eq`: wraps `toml::de::Error`, `toml::ser::Error`, and
/// `std::io::Error`. Matches `yerd-ipc::IpcError` in that respect. Unlike
/// `yerd_ipc::IpcError::Io { kind: io::ErrorKind }` (which stores the kind
/// to preserve `Eq`), this crate stores the full `io::Error` and a
/// [`PathBuf`] because diagnostic detail matters for `load`/`save`
/// debugging.
///
/// Construction of every variant happens inside this crate only.
/// `#[non_exhaustive]` blocks external construction of new variants but
/// does not block external field access on existing variants.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ConfigError {
    /// TOML failed to lex/parse syntactically, or a per-field validator in
    /// `yerd-core` (via `serde::de::Error::custom`) rejected a domain value
    /// during deserialisation of the wire mirror.
    #[error("could not parse TOML: {0}")]
    Parse(#[from] toml::de::Error),

    /// TOML serialisation failed (always a bug - types in this crate must
    /// serialise cleanly).
    #[error("could not serialise TOML: {0}")]
    Serialize(#[from] toml::ser::Error),

    /// Cross-field or container-content invariant failed.
    #[error("config failed validation: {reason}")]
    Validate {
        /// Specific validation failure.
        reason: ValidateErrorReason,
    },

    /// A `yerd-core` validation failure surfaced when converting the parsed
    /// wire mirror into typed domain values (TLD, `PhpVersion`, `Site`).
    #[error("invalid domain value in config: {0}")]
    Core(#[from] yerd_core::CoreError),

    /// On-disk schema version is incompatible with `crate::CURRENT_VERSION`.
    /// Most commonly fired when `found > current`; also reachable if a
    /// `migrate::STEPS` misconfiguration leaves the version below current
    /// after `up()` returns.
    #[error("config schema version {found} is incompatible with supported version {current}")]
    UnsupportedVersion {
        /// The version found in the on-disk file.
        found: u32,
        /// The version this build of `yerd-config` supports
        /// (`crate::CURRENT_VERSION`).
        current: u32,
    },

    /// A forward migration failed.
    #[error("migration failed: {reason}")]
    Migration {
        /// Specific migration failure.
        reason: MigrationErrorReason,
    },

    /// I/O failed during [`crate::Config::load`] or [`crate::Config::save`].
    #[error("config I/O failed at {}: {source}", path.display())]
    Io {
        /// The destination/source path the caller passed (preserved as
        /// `PathBuf` so non-UTF-8 components on Windows survive into the
        /// error report).
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// An `[external_apps]` choice is malformed.
    #[error("config failed validation: {slot} is invalid: {reason}")]
    InvalidExternalApp {
        /// The dotted path of the slot, such as `external_apps.editor` or
        /// `external_apps.site_editors.blog`.
        slot: String,
        /// Why the choice was rejected.
        reason: yerd_core::AppChoiceErrorReason,
    },
}

/// Errors from parsing, validating, loading, saving or removing a `.yerd.toml`
/// project file ([`crate::ProjectFile`]) or its machine-local sibling
/// `.yerd.local.toml` ([`crate::LocalFile`]).
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ProjectError {
    /// Malformed TOML, a value of the wrong type, or an unknown key (the
    /// message names it).
    #[error("could not parse .yerd.toml: {0}")]
    Parse(#[from] toml::de::Error),

    /// A value failed validation.
    #[error("invalid `{field}` in .yerd.toml: {reason}")]
    Invalid {
        /// The top-level key holding the bad value.
        field: &'static str,
        /// Why the value was rejected.
        reason: String,
    },

    /// `.yerd.local.toml` is malformed TOML, holds a value of the wrong type,
    /// or uses a key it does not support (the message names it).
    #[error("could not parse .yerd.local.toml: {0}")]
    LocalParse(#[source] toml::de::Error),

    /// A value in `.yerd.local.toml` failed validation.
    #[error("invalid `{field}` in .yerd.local.toml: {reason}")]
    LocalInvalid {
        /// The top-level key holding the bad value.
        field: &'static str,
        /// Why the value was rejected.
        reason: String,
    },

    /// Reading, writing or removing a project file failed.
    #[error("project file I/O failed at {}: {source}", path.display())]
    Io {
        /// The project file's path.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// The file is larger than [`crate::PROJECT_FILE_MAX_BYTES`].
    #[error("{} is larger than {} bytes", path.display(), crate::PROJECT_FILE_MAX_BYTES)]
    TooLarge {
        /// The project file's path.
        path: PathBuf,
    },

    /// The path is a symlink, directory or other non-regular file.
    #[error("{} is not a regular file (symlinks are refused)", path.display())]
    NotRegularFile {
        /// The project file's path.
        path: PathBuf,
    },

    /// A no-replace save found a file already at the path.
    #[error("{} already exists", path.display())]
    AlreadyExists {
        /// The project file's path.
        path: PathBuf,
    },
}

/// Why another tool's settings file could not be read by the importer
/// (`crate::import`). A failing file never aborts a preview; callers turn it
/// into an `Unreadable` note.
#[cfg(feature = "import")]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum ImportError {
    /// The file is larger than the cap for its kind.
    #[error("{file} is larger than {limit} bytes")]
    TooLarge {
        /// The file's name.
        file: String,
        /// The cap, in bytes.
        limit: u64,
    },
    /// The file is not UTF-8 text.
    #[error("{file} is not UTF-8 text")]
    NotUtf8 {
        /// The file's name.
        file: String,
    },
    /// The YAML did not parse, or exceeded the parser's budget.
    #[error("could not parse {file}: {message}")]
    Yaml {
        /// The file's name.
        file: String,
        /// The parser's message.
        message: String,
    },
    /// The JSON did not parse.
    #[error("could not parse {file}: {message}")]
    Json {
        /// The file's name.
        file: String,
        /// The parser's message.
        message: String,
    },
}

/// Specific failure modes for [`crate::Config::validate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValidateErrorReason {
    /// Two linked sites share a `name()`.
    DuplicateLinkedSite,
    /// `ports.http == ports.https`.
    HttpHttpsPortsEqual,
    /// `ports.http == 0`.
    HttpPortZero,
    /// `ports.https == 0`.
    HttpsPortZero,
    /// `mail.port == 0` (a bindable loopback port must be non-zero).
    MailPortZero,
    /// `dumps.port == 0` (a bindable loopback port must be non-zero).
    DumpsPortZero,
    /// `[services]` contained an instance whose id is not in `KNOWN_SERVICES`.
    UnknownService,
    /// `parked.paths` contained an empty string.
    ParkedPathEmpty,
    /// `overrides` contained an empty-string key.
    OverridePathEmpty,
    /// `php.settings` contained an unsupported key or an invalid value.
    InvalidPhpSetting,
    /// A linked `web_subpath` or override `web_root` was not a plain relative
    /// path (absolute, or contained a `..`/root/prefix component) and could
    /// escape the document root.
    WebRootEscapes,
    /// `update_channel` was not one of the accepted values (`"stable"` / `"edge"`).
    InvalidUpdateChannel,
    /// Node preferences require numeric versions and absolute project roots.
    InvalidNodeSelection,
    /// A `ports.fallback_*` value is below the first unprivileged port (1024).
    /// The rootless fallback must not need elevation, so 80/443 is rejected.
    FallbackPortPrivileged,
    /// `ports.fallback_http == ports.fallback_https`.
    FallbackPortsEqual,
    /// `lan_setup_port` is below the first unprivileged port (1024). The
    /// bootstrap endpoint binds unprivileged, so a privileged port is rejected.
    LanSetupPortPrivileged,
    /// `[network] mode = "manual"` with neither `http_proxy` nor `https_proxy`.
    ManualProxyMissingUrl,
    /// A `[tunnel]` map contained an empty key or value.
    TunnelEntryEmpty,
    /// A `[tunnel.sites]` hostname was not a plausible DNS hostname (empty,
    /// whitespace, or no dot).
    TunnelHostnameInvalid,
    /// A `[tunnel]` key (site name, tunnel name) or a tunnel UUID contained
    /// characters outside the safe set, so it could escape a path or break the
    /// generated `config.yml` (e.g. `/`, `..`, whitespace, control bytes).
    TunnelKeyInvalid,
    /// `[tunnel.named]` held more than one tunnel. The daemon supports a single
    /// consolidated named tunnel and starts only the first entry, so more than
    /// one would silently drop the rest after load.
    TunnelMultipleNamed,
    /// Two `[tunnel.sites]` entries mapped to the same hostname. `start` emits
    /// one ingress rule per `(site, hostname)` pair, so a duplicate hostname
    /// would shadow all but the first matching site.
    TunnelDuplicateHostname,
    /// A `[tunnel.passwords]` value was empty, longer than 128 bytes, or
    /// contained an ASCII control character.
    TunnelPasswordInvalid,
    /// The `[tunnel.ngrok]` authtoken was empty, longer than 256 bytes, held
    /// whitespace or non-ASCII characters, or started with `-`.
    TunnelNgrokAuthtokenInvalid,
    /// The `[tunnel.ngrok]` domain was not a plausible DNS hostname.
    TunnelNgrokDomainInvalid,
    /// A `[groups]` order entry was an empty string.
    GroupNameEmpty,
    /// A `[groups]` order entry used the reserved name `Unallocated` (the GUI's
    /// synthetic ungrouped bucket), which must never be a real stored group.
    GroupNameReserved,
    /// Two `[groups.order]` entries were the same name (case-insensitively).
    GroupDuplicate,
    /// A `[groups.members]` value referenced a group name absent from
    /// `[groups.order]`.
    GroupMemberDangling,
    /// A `[php.extensions]` entry had an invalid name or path (per
    /// [`yerd_core::php_extensions`]: non-absolute, wrong suffix, or an
    /// ini/`-d` injection character).
    InvalidPhpExtension,
    /// Two `[php.extensions]` entries under the same version shared a `name`,
    /// which is the handle used to remove one.
    DuplicateExtensionName,
    /// A `[domains]` delta listed the same domain twice in `added`.
    DomainAddedDuplicate,
    /// A `[domains]` delta had a domain in both `added` and `suppressed`.
    DomainAddedSuppressedOverlap,
    /// A `[domains]` delta named a wildcard as its `primary` (a primary must be a
    /// concrete, exact domain).
    DomainPrimaryWildcard,
    /// A `[[proxies]]` name collides with a linked site or another proxy.
    ProxyNameCollision,
    /// Two `[proxy_rules]` entries for the same site share a path prefix.
    ProxyRuleDuplicatePrefix,
    /// A proxy/rule target points back at a `.tld` host (a routing loop into
    /// Yerd itself); targets must address the backing service directly.
    ProxyTargetLoop,
    /// A `[proxy_rules.linked.<name>]` key names a linked site that does not
    /// exist (a typo or a casing mismatch against the site's normalized name);
    /// the rule would silently never apply.
    ProxyRuleUnknownSite,
    /// Two `[route_rules]` entries for the same site share a path prefix, which
    /// would make the longest-prefix match ambiguous.
    RouteRuleDuplicatePrefix,
    /// A `[route_rules.linked.<name>]` key names a linked site that does not
    /// exist; the rule would silently never apply.
    RouteRuleUnknownSite,
    /// Two `[response_headers]` entries for the same site share a header name
    /// (compared case-insensitively), so one would silently replace the other.
    ResponseHeaderDuplicateName,
    /// A `[response_headers.linked.<name>]` key names a linked site that does
    /// not exist; the headers would silently never apply.
    ResponseHeaderUnknownSite,
    /// An `[insights.thresholds]` value was zero, or `duplicate_min` was below
    /// 2 (a single query is never a duplicate).
    InsightsThresholdInvalid,
    /// A `[site_processes.linked.<name>]` key names a linked site that does not
    /// exist; its processes would silently never run.
    SiteProcessUnknownSite,
    /// A `[laravel_rust.linked.<name>]` key names a linked site that does not
    /// exist.
    LaravelRustUnknownSite,
    /// A `[laravel_rust]` port is zero.
    LaravelRustPortZero,
    /// Two `[laravel_rust]` entries share a port, so both sites would be
    /// forwarded to the same app.
    LaravelRustDuplicatePort,
    /// A `[laravel_go.linked.<name>]` key names a linked site that does not
    /// exist.
    LaravelGoUnknownSite,
    /// A `[laravel_go]` port is zero.
    LaravelGoPortZero,
    /// A `[laravel_go]` port is shared with another Laravel Go or Laravel Rust
    /// site, so both would be forwarded to the same app.
    LaravelGoDuplicatePort,
    /// `db_snapshot_keep` is `0`, which would prune every unnamed snapshot.
    DbSnapshotKeepZero,
    /// A `[worktrees]` key, its `repo`, a `scanned_repos` entry or the `repo` of
    /// a `[[worktree_databases]]` entry is not an absolute path.
    WorktreePathNotAbsolute,
    /// A `[worktrees.*] domain` is a wildcard; a worktree answers one host.
    WorktreeWildcardDomain,
    /// A `[worktrees.*]` entry has only one of `service` and `database`, or one
    /// of them is empty.
    WorktreeDatabaseIncomplete,
    /// A `[[worktree_databases]]` entry has an empty `service` or `name`.
    WorktreeDatabaseUnnamed,
    /// Two `[[worktree_databases]]` entries record the same database.
    WorktreeDatabaseDuplicate,
    /// A `[web_tools.*] domain` is a wildcard; a web tool answers one host.
    WebToolWildcardDomain,
    /// A `[lan_ports.linked.<name>]` key names a linked site that does not
    /// exist.
    LanPortUnknownSite,
    /// A `[lan_ports]` port is below 1024, which the daemon can't bind
    /// without elevation.
    LanPortPrivileged,
    /// Two `[lan_ports]` entries share a port.
    LanPortDuplicate,
    /// A `[lan_ports]` port is one Yerd already uses for something else: a
    /// web, DNS, remote-setup, mail, dumps or service port, or a Laravel Rust
    /// or Laravel Go app port.
    LanPortConflict,
    /// A `[services.instances.*]` entry sets `secondary_port` equal to its
    /// explicit `port`, so the server could not bind both.
    ServiceSecondaryPortEqualsPort,
    /// A `[services.instances.*]` entry sets `secondary_port = 0`, which the
    /// server cannot bind.
    ServiceSecondaryPortZero,
}

impl fmt::Display for ValidateErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            Self::DuplicateLinkedSite => "two linked sites share a name",
            Self::HttpHttpsPortsEqual => "ports.http and ports.https must differ",
            Self::HttpPortZero => "ports.http must be non-zero",
            Self::HttpsPortZero => "ports.https must be non-zero",
            Self::MailPortZero => "mail.port must be non-zero",
            Self::DumpsPortZero => "dumps.port must be non-zero",
            Self::UnknownService => "services contains an unrecognised service id",
            Self::ParkedPathEmpty => "parked.paths contains an empty string",
            Self::OverridePathEmpty => "overrides contains an empty path key",
            Self::InvalidPhpSetting => "php.settings contains an unsupported key or invalid value",
            Self::WebRootEscapes => {
                "a web root must be a plain relative path (no leading '/' or '..')"
            }
            Self::InvalidNodeSelection => {
                "Node preferences require numeric versions and absolute project roots"
            }
            Self::InvalidUpdateChannel => "update_channel must be \"stable\" or \"edge\"",
            Self::FallbackPortPrivileged => {
                "ports.fallback_http and ports.fallback_https must be 1024 or higher"
            }
            Self::FallbackPortsEqual => "ports.fallback_http and ports.fallback_https must differ",
            Self::LanSetupPortPrivileged => "lan_setup_port must be 1024 or higher",
            Self::ManualProxyMissingUrl => {
                "network mode \"manual\" needs http_proxy or https_proxy"
            }
            Self::TunnelEntryEmpty => "tunnel entries must have non-empty names and values",
            Self::TunnelHostnameInvalid => "tunnel.sites hostnames must be valid DNS names",
            Self::TunnelKeyInvalid => "tunnel keys and UUIDs contain unsafe characters",
            Self::TunnelMultipleNamed => "only one named tunnel is supported",
            Self::TunnelDuplicateHostname => "tunnel.sites hostnames must be unique",
            Self::TunnelPasswordInvalid => {
                "tunnel.passwords values must be 1 to 128 bytes with no control characters"
            }
            Self::TunnelNgrokAuthtokenInvalid => {
                "tunnel.ngrok authtoken must be 1-256 printable characters"
            }
            Self::TunnelNgrokDomainInvalid => "tunnel.ngrok domain must be a valid DNS name",
            Self::GroupNameEmpty => "groups.order contains an empty group name",
            Self::GroupNameReserved => "\"Unallocated\" is reserved and cannot be a group name",
            Self::GroupDuplicate => "groups.order contains a duplicate group name",
            Self::GroupMemberDangling => "groups.members references an unknown group",
            Self::InvalidPhpExtension => {
                "php.extensions contains an entry with an invalid name or path"
            }
            Self::DuplicateExtensionName => {
                "php.extensions contains two entries with the same name for one version"
            }
            Self::DomainAddedDuplicate => "a domains delta lists the same domain twice in `added`",
            Self::DomainAddedSuppressedOverlap => {
                "a domains delta has a domain in both `added` and `suppressed`"
            }
            Self::DomainPrimaryWildcard => {
                "a domains primary must be an exact (non-wildcard) domain"
            }
            Self::ProxyNameCollision => "a proxy name collides with a linked site or another proxy",
            Self::ProxyRuleDuplicatePrefix => "two proxy rules for one site share a path prefix",
            Self::ProxyTargetLoop => {
                "a proxy target must not point at a host under the configured TLD (routing loop)"
            }
            Self::ProxyRuleUnknownSite => {
                "a proxy rule references a linked site that does not exist"
            }
            Self::RouteRuleDuplicatePrefix => {
                "two routing rules for the same site share a path prefix"
            }
            Self::RouteRuleUnknownSite => {
                "a routing rule references a linked site that does not exist"
            }
            Self::ResponseHeaderDuplicateName => {
                "two response headers for the same site share a name"
            }
            Self::ResponseHeaderUnknownSite => {
                "a response header references a linked site that does not exist"
            }
            Self::InsightsThresholdInvalid => {
                "insights thresholds must be at least 1, and duplicate_min at least 2"
            }
            Self::LaravelRustPortZero => "a laravel_rust port must be non-zero",
            Self::LaravelRustDuplicatePort => "two laravel_rust sites share a port",
            Self::LaravelGoPortZero => "a laravel_go port must be non-zero",
            Self::DbSnapshotKeepZero => "db_snapshot_keep must be 1 or higher",
            reason @ (Self::LaravelGoUnknownSite
            | Self::LaravelRustUnknownSite
            | Self::SiteProcessUnknownSite
            | Self::WorktreePathNotAbsolute
            | Self::WorktreeWildcardDomain
            | Self::WorktreeDatabaseIncomplete
            | Self::WorktreeDatabaseUnnamed
            | Self::WorktreeDatabaseDuplicate
            | Self::LaravelGoDuplicatePort
            | Self::WebToolWildcardDomain
            | Self::LanPortUnknownSite
            | Self::LanPortPrivileged
            | Self::LanPortDuplicate
            | Self::LanPortConflict
            | Self::ServiceSecondaryPortEqualsPort
            | Self::ServiceSecondaryPortZero) => later_reason_message(*reason),
        };
        f.write_str(msg)
    }
}

/// Messages for the newer reasons, kept out of `fmt` so it stays readable.
fn later_reason_message(reason: ValidateErrorReason) -> &'static str {
    match reason {
        ValidateErrorReason::SiteProcessUnknownSite => {
            "a site process references a linked site that does not exist"
        }
        ValidateErrorReason::LaravelRustUnknownSite => {
            "a laravel_rust port references a linked site that does not exist"
        }
        ValidateErrorReason::LaravelGoUnknownSite => {
            "a laravel_go port references a linked site that does not exist"
        }
        ValidateErrorReason::LaravelGoDuplicatePort => {
            "a laravel_go port is shared with another Laravel Go or Laravel Rust site"
        }
        ValidateErrorReason::WorktreePathNotAbsolute => {
            "a worktree or repository path must be absolute"
        }
        ValidateErrorReason::WorktreeWildcardDomain => "a worktree domain cannot be a wildcard",
        ValidateErrorReason::WorktreeDatabaseIncomplete => {
            "a worktree's service and database must be set together"
        }
        ValidateErrorReason::WorktreeDatabaseUnnamed => {
            "a worktree database needs a service and a name"
        }
        ValidateErrorReason::WorktreeDatabaseDuplicate => "a worktree database is recorded twice",
        ValidateErrorReason::WebToolWildcardDomain => "a web tool domain cannot be a wildcard",
        ValidateErrorReason::LanPortUnknownSite => {
            "a lan_ports port references a linked site that does not exist"
        }
        ValidateErrorReason::LanPortPrivileged => "a lan_ports port must be 1024 or higher",
        ValidateErrorReason::LanPortDuplicate => "two lan_ports sites share a port",
        ValidateErrorReason::ServiceSecondaryPortEqualsPort => {
            "a service's secondary_port must differ from its port"
        }
        ValidateErrorReason::ServiceSecondaryPortZero => {
            "a service's secondary_port must be non-zero"
        }
        _ => "a lan_ports port is already used by a web, DNS, remote-setup, mail, dumps, service or app port",
    }
}

/// Specific failure modes for the migration pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MigrationErrorReason {
    /// File has no top-level `version` key (or root is not a table at all).
    MissingVersion,
    /// `version` field is present but is not a non-negative integer fitting
    /// in `u32`.
    NonIntegerVersion,
    /// A forward migration step is required to bridge `from` → `from + 1`
    /// but is absent from `migrate::STEPS`. Indicates a STEPS
    /// misconfiguration (developer error), not a user-input error.
    MissingStep {
        /// The version we were trying to migrate up from.
        from: u32,
    },
}

impl fmt::Display for MigrationErrorReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingVersion => f.write_str("missing top-level `version` key"),
            Self::NonIntegerVersion => f.write_str("`version` must be a non-negative integer"),
            Self::MissingStep { from } => {
                write!(f, "no migration step registered for version {from}")
            }
        }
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
    use std::io::ErrorKind;
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn unknown_site_reasons_name_their_section() {
        for (reason, section) in [
            (ValidateErrorReason::SiteProcessUnknownSite, "site process"),
            (ValidateErrorReason::LaravelRustUnknownSite, "laravel_rust"),
            (ValidateErrorReason::LaravelGoUnknownSite, "laravel_go"),
            (ValidateErrorReason::LanPortUnknownSite, "lan_ports"),
        ] {
            let message = reason.to_string();
            assert!(
                message.contains(section) && message.contains("does not exist"),
                "{reason:?}: {message}"
            );
        }
    }

    #[test]
    fn display_validate_each_variant_non_empty() {
        for r in [
            ValidateErrorReason::DuplicateLinkedSite,
            ValidateErrorReason::HttpHttpsPortsEqual,
            ValidateErrorReason::HttpPortZero,
            ValidateErrorReason::HttpsPortZero,
            ValidateErrorReason::MailPortZero,
            ValidateErrorReason::DumpsPortZero,
            ValidateErrorReason::UnknownService,
            ValidateErrorReason::ParkedPathEmpty,
            ValidateErrorReason::OverridePathEmpty,
            ValidateErrorReason::InvalidPhpSetting,
            ValidateErrorReason::WebRootEscapes,
            ValidateErrorReason::InvalidUpdateChannel,
            ValidateErrorReason::FallbackPortPrivileged,
            ValidateErrorReason::FallbackPortsEqual,
            ValidateErrorReason::LanSetupPortPrivileged,
            ValidateErrorReason::ManualProxyMissingUrl,
            ValidateErrorReason::TunnelEntryEmpty,
            ValidateErrorReason::TunnelHostnameInvalid,
            ValidateErrorReason::TunnelKeyInvalid,
            ValidateErrorReason::TunnelMultipleNamed,
            ValidateErrorReason::TunnelDuplicateHostname,
            ValidateErrorReason::TunnelPasswordInvalid,
            ValidateErrorReason::TunnelNgrokAuthtokenInvalid,
            ValidateErrorReason::TunnelNgrokDomainInvalid,
            ValidateErrorReason::GroupNameEmpty,
            ValidateErrorReason::GroupNameReserved,
            ValidateErrorReason::GroupDuplicate,
            ValidateErrorReason::GroupMemberDangling,
            ValidateErrorReason::InvalidPhpExtension,
            ValidateErrorReason::DuplicateExtensionName,
            ValidateErrorReason::DomainAddedDuplicate,
            ValidateErrorReason::DomainAddedSuppressedOverlap,
            ValidateErrorReason::DomainPrimaryWildcard,
            ValidateErrorReason::ProxyNameCollision,
            ValidateErrorReason::ProxyRuleDuplicatePrefix,
            ValidateErrorReason::ProxyTargetLoop,
            ValidateErrorReason::ProxyRuleUnknownSite,
            ValidateErrorReason::InsightsThresholdInvalid,
            ValidateErrorReason::LaravelRustUnknownSite,
            ValidateErrorReason::LaravelRustPortZero,
            ValidateErrorReason::LaravelRustDuplicatePort,
            ValidateErrorReason::LaravelGoUnknownSite,
            ValidateErrorReason::LaravelGoPortZero,
            ValidateErrorReason::LaravelGoDuplicatePort,
            ValidateErrorReason::DbSnapshotKeepZero,
            ValidateErrorReason::WebToolWildcardDomain,
            ValidateErrorReason::LanPortUnknownSite,
            ValidateErrorReason::LanPortPrivileged,
            ValidateErrorReason::LanPortDuplicate,
            ValidateErrorReason::LanPortConflict,
            ValidateErrorReason::ServiceSecondaryPortEqualsPort,
            ValidateErrorReason::ServiceSecondaryPortZero,
        ] {
            assert!(!r.to_string().is_empty());
            let _ = format!("{r:?}");
        }
    }

    #[test]
    fn display_migration_each_variant_non_empty() {
        for r in [
            MigrationErrorReason::MissingVersion,
            MigrationErrorReason::NonIntegerVersion,
            MigrationErrorReason::MissingStep { from: 0 },
        ] {
            assert!(!r.to_string().is_empty());
            let _ = format!("{r:?}");
        }
    }

    #[test]
    fn display_config_error_parse_carries_input() {
        let err: toml::de::Error = toml::from_str::<toml::Value>("not = valid = toml").unwrap_err();
        let e = ConfigError::Parse(err);
        let s = e.to_string();
        assert!(s.contains("parse"), "missing 'parse' in {s}");
    }

    #[test]
    fn display_config_error_validate_includes_reason() {
        let e = ConfigError::Validate {
            reason: ValidateErrorReason::HttpPortZero,
        };
        let s = e.to_string();
        assert!(s.contains("non-zero"), "missing reason in {s}");
    }

    #[test]
    fn display_config_error_core_wraps_inner() {
        let core = yerd_core::Tld::new("").unwrap_err();
        let e = ConfigError::Core(core);
        let s = e.to_string();
        assert!(s.contains("invalid domain value"), "missing wrapper in {s}");
    }

    #[test]
    fn display_config_error_unsupported_version() {
        let e = ConfigError::UnsupportedVersion {
            found: 99,
            current: 3,
        };
        let s = e.to_string();
        assert!(s.contains("99"), "missing found in {s}");
        assert!(s.contains('3'), "missing current in {s}");
    }

    #[test]
    fn display_config_error_migration_includes_reason() {
        let e = ConfigError::Migration {
            reason: MigrationErrorReason::MissingStep { from: 0 },
        };
        let s = e.to_string();
        assert!(s.contains('0'), "missing from in {s}");
    }

    #[test]
    fn display_config_error_io_includes_path_and_source() {
        let e = ConfigError::Io {
            path: PathBuf::from("/tmp/yerd-test.toml"),
            source: std::io::Error::from(ErrorKind::NotFound),
        };
        let s = e.to_string();
        assert!(s.contains("/tmp/yerd-test.toml"), "missing path in {s}");
    }

    /// Constructs every `ConfigError` variant once. Acts as a tripwire: when
    /// a new variant is added without updating this test, coverage drops.
    #[test]
    fn construct_every_config_error_variant() {
        let _ = ConfigError::Parse(toml::from_str::<toml::Value>("x =").unwrap_err());
        let _ = ConfigError::Serialize(toml_ser_error());
        let _ = ConfigError::Validate {
            reason: ValidateErrorReason::HttpPortZero,
        };
        let _ = ConfigError::Core(yerd_core::Tld::new("").unwrap_err());
        let _ = ConfigError::UnsupportedVersion {
            found: 99,
            current: 3,
        };
        let _ = ConfigError::Migration {
            reason: MigrationErrorReason::MissingVersion,
        };
        let _ = ConfigError::Io {
            path: PathBuf::from("/x"),
            source: std::io::Error::from(ErrorKind::PermissionDenied),
        };
    }

    #[test]
    fn display_project_error_each_variant() {
        let cases: Vec<(ProjectError, &str)> = vec![
            (
                ProjectError::Parse(toml::from_str::<toml::Value>("x =").unwrap_err()),
                "parse",
            ),
            (
                ProjectError::Invalid {
                    field: "php",
                    reason: "bad".to_owned(),
                },
                "`php`",
            ),
            (
                ProjectError::LocalParse(toml::from_str::<toml::Value>("x =").unwrap_err()),
                "parse .yerd.local.toml",
            ),
            (
                ProjectError::LocalInvalid {
                    field: "removed",
                    reason: "bad".to_owned(),
                },
                "`removed` in .yerd.local.toml",
            ),
            (
                ProjectError::Io {
                    path: PathBuf::from("/p/.yerd.toml"),
                    source: std::io::Error::from(ErrorKind::PermissionDenied),
                },
                "project file I/O failed at /p/.yerd.toml",
            ),
            (
                ProjectError::TooLarge {
                    path: PathBuf::from("/p/.yerd.toml"),
                },
                "65536",
            ),
            (
                ProjectError::NotRegularFile {
                    path: PathBuf::from("/p/.yerd.toml"),
                },
                "symlinks",
            ),
            (
                ProjectError::AlreadyExists {
                    path: PathBuf::from("/p/.yerd.toml"),
                },
                "already exists",
            ),
        ];
        for (err, want) in cases {
            let s = err.to_string();
            assert!(s.contains(want), "{s:?} missing {want:?}");
        }
    }

    /// Construct a real `toml::ser::Error` by attempting to serialise a
    /// shape `toml` rejects (an integer key in a map). This exercises the
    /// `Serialize` variant via a genuine failure rather than synthesising it.
    fn toml_ser_error() -> toml::ser::Error {
        use std::collections::BTreeMap;
        let mut top = BTreeMap::new();
        top.insert("k".to_string(), 1i64);
        match toml::to_string(&42i64) {
            Ok(_) => panic!("expected toml::ser to reject non-table root"),
            Err(e) => e,
        }
    }
}
