//! Daemon-owned web tools: browser UIs such as Adminer that Yerd serves on
//! their own `.test` domain.
//!
//! A web tool is not a [`Site`](crate::Site). It is never listed among sites,
//! never reachable through a tunnel, and its domain ranks below every site and
//! proxy claim (see [`SiteRouter::resolve_route`](crate::SiteRouter::resolve_route)),
//! so a user's own site or proxy always wins.

use std::path::{Path, PathBuf};

use crate::domain::Domain;
use crate::php::PhpVersion;

/// Which web tool this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WebToolKind {
    /// Adminer, the single-file database manager.
    Adminer,
}

impl WebToolKind {
    /// Stable id used on the wire and in config (`[web_tools.<id>]`).
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            WebToolKind::Adminer => "adminer",
        }
    }

    /// The domain the tool answers when the user has not configured one
    /// (`adminer`, i.e. `adminer.test`).
    #[must_use]
    pub fn default_domain(self) -> Domain {
        Domain::apex(self.id())
    }

    /// The scope one-click login tokens for this tool are minted under. It
    /// contains `:`, which site names cannot, so a site's `WordPress` token and
    /// a web-tool token can never be redeemed for each other.
    #[must_use]
    pub const fn token_scope(self) -> &'static str {
        match self {
            WebToolKind::Adminer => "web-tool:adminer",
        }
    }

    /// Parse a wire id back to a kind.
    #[must_use]
    pub fn parse(id: &str) -> Option<Self> {
        match id {
            "adminer" => Some(WebToolKind::Adminer),
            _ => None,
        }
    }
}

/// How a web tool's requests are served.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum WebToolBackend {
    /// Every request runs `entry` on the FPM pool of `php`. A reverse-proxied
    /// `Proxy { port }` variant is planned for UIs that run their own server
    /// and is intentionally not built yet.
    Php {
        /// The entry script every request runs.
        entry: PathBuf,
        /// The PHP version whose FPM pool serves it.
        php: PhpVersion,
    },
}

/// A routed web tool: its kind, the domain it answers, and its backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebTool {
    kind: WebToolKind,
    domain: Domain,
    backend: WebToolBackend,
}

impl WebTool {
    /// A web tool answering `domain`, served by `backend`.
    #[must_use]
    pub fn new(kind: WebToolKind, domain: Domain, backend: WebToolBackend) -> Self {
        Self {
            kind,
            domain,
            backend,
        }
    }

    /// Which tool this is.
    #[must_use]
    pub fn kind(&self) -> WebToolKind {
        self.kind
    }

    /// The domain sub-part the tool answers (`adminer`).
    #[must_use]
    pub fn domain(&self) -> &Domain {
        &self.domain
    }

    /// How its requests are served.
    #[must_use]
    pub fn backend(&self) -> &WebToolBackend {
        &self.backend
    }

    /// The entry script, for a PHP backend.
    #[must_use]
    pub fn entry(&self) -> Option<&Path> {
        match &self.backend {
            WebToolBackend::Php { entry, .. } => Some(entry),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn kind_metadata_table() {
        let cases = [(
            WebToolKind::Adminer,
            "adminer",
            "adminer",
            "web-tool:adminer",
        )];
        for (kind, id, domain, scope) in cases {
            assert_eq!(kind.id(), id);
            assert_eq!(kind.default_domain().as_str(), domain);
            assert_eq!(kind.token_scope(), scope);
            assert!(kind.token_scope().contains(':'));
            assert_eq!(WebToolKind::parse(id), Some(kind));
        }
    }

    #[test]
    fn parse_rejects_unknown_ids() {
        for id in ["", "Adminer", "phpmyadmin", "web-tool:adminer"] {
            assert_eq!(WebToolKind::parse(id), None, "{id}");
        }
    }

    #[test]
    fn web_tool_getters() {
        let php = PhpVersion::new(8, 4);
        let tool = WebTool::new(
            WebToolKind::Adminer,
            Domain::parse_subpart("db").unwrap(),
            WebToolBackend::Php {
                entry: PathBuf::from("/data/web-tools/adminer/index.php"),
                php,
            },
        );
        assert_eq!(tool.kind(), WebToolKind::Adminer);
        assert_eq!(tool.domain().as_str(), "db");
        assert_eq!(
            tool.entry(),
            Some(Path::new("/data/web-tools/adminer/index.php"))
        );
        assert!(matches!(tool.backend(), WebToolBackend::Php { php: p, .. } if *p == php));
    }
}
