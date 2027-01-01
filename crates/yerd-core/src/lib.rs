//! Pure domain types and host→site routing for Yerd.
//!
//! This crate is the foundation of the Yerd workspace: every other crate
//! depends on it. It is **pure**: no I/O, no async, no internal `yerd-*`
//! dependencies. Side effects belong behind traits in `yerd-platform` and
//! similar adapter crates.

#![forbid(unsafe_code)]

pub mod node;

pub mod detect;
mod domain;
pub mod dotenv;
mod error;
pub mod external_app;
mod host;
pub mod lan;
pub mod language;
pub mod laravel_app;
pub mod laravel_go;
pub mod laravel_rust;
mod net;
pub mod network;
mod php;
pub mod php_directives;
pub mod php_extensions;
pub mod php_pool;
pub mod php_settings;
pub mod php_xdebug;
mod proxy;
mod response_header;
mod route_rule;
mod router;
pub mod service_directives;
mod site;
pub mod site_process;
mod tld;
pub mod tunnel_provider;
mod web_tool;
pub mod worktree;

/// `Server` header value the proxy stamps on its own (synthetic, non-forwarded)
/// responses. It doubles as the signature the macOS privileged-port redirect
/// probe looks for: confirming a connection to `127.0.0.1:80` reaches *this*
/// daemon's proxy - rather than some other process or an undelivering forwarder holding
/// the port - instead of merely confirming *something* answers.
///
/// It is a cross-crate contract: `yerd-proxy` sets it (`server.rs`) and
/// `yerd-platform`'s redirect probe (`port_redirect.rs`) checks for it.
/// Changing the value means updating both ends.
pub const PROXY_SERVER_ID: &str = "yerd";

/// Subject Common Name of yerd's local development CA.
///
/// A cross-crate contract: `bin/yerdd` stamps it onto the generated CA
/// (`startup.rs`), and `yerd-helper` checks for it before removing a CA from
/// the system trust store - so the privileged helper only ever deletes a cert
/// it can confirm is yerd's, never an unrelated trusted root. Changing the
/// value means re-generating existing users' CAs, so treat it as frozen.
pub const CA_COMMON_NAME: &str = "Yerd Local CA";

pub use detect::{detect, detect_framework, Detection, ProjectSignals, SiteFramework};
pub use domain::{choose_primary, effective_domains, Domain};
pub use error::{
    AppChoiceErrorReason, CoreError, DomainErrorReason, PhpVersionErrorReason,
    ProxyNameErrorReason, ProxyRuleErrorReason, ProxyUrlErrorReason, ResponseHeaderErrorReason,
    RouteRuleErrorReason, SiteNameErrorReason, SiteProcessErrorReason, TldErrorReason,
    UpstreamTargetErrorReason, WorktreeErrorReason,
};
pub use external_app::{AppChoice, AppKind, CustomTarget, ExternalAppPrefs};
pub use host::normalise_host;
pub use language::Language;
pub use net::is_lan_source;
pub use php::{PhpVersion, FIRST_SUPPORTED_MINOR};
pub use php_directives::{DirectiveError, DirectiveNameErrorReason};
pub use php_extensions::{ExtError, NameErrorReason, PathErrorReason};
pub use php_pool::{PoolNameErrorReason, PoolSettingError, PoolValueErrorReason};
pub use php_settings::{PhpSettingError, ValueErrorReason};
pub use php_xdebug::{XdebugError, XdebugMode, XdebugSettings, XdebugStart};
pub use proxy::{match_rule, validate_proxy_name, ProxyRule, ProxySite, UpstreamTarget};
pub use response_header::ResponseHeader;
pub use route_rule::RouteRule;
pub use router::{Route, RouterConfig, SiteRouter};
pub use site::{
    folder_site_name, normalize_site_name, parked_folder_site_name, slugify_site_name, Site,
    SiteKind,
};
pub use tld::Tld;
pub use web_tool::{WebTool, WebToolBackend, WebToolKind};
