//! The machine-local sibling of `.yerd.toml`, `.yerd.local.toml`.
//!
//! Yerd writes per-site changes here instead of into the committed file. It
//! holds only what differs on this machine: values that win over the committed
//! ones, plus a `[removed]` table naming committed entries that stay off here.
//! It covers the seven settings Yerd writes back and, in a git worktree, whether
//! the database is isolated. Nothing else is allowed, so it cannot declare
//! `[[processes]]` or affect their trust digest.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use serde::Deserialize;
use yerd_core::{Domain, PhpVersion, ProxyRule, ResponseHeader};

use super::{
    array, check_domain_for_tld, invalid, normalise_prefix, ProjectFile, SyncDelta, Wire,
    WorktreeSettingsWire,
};
use crate::error::ProjectError;

/// The local overrides file's name, beside [`crate::PROJECT_FILE_NAME`].
pub const LOCAL_PROJECT_FILE_NAME: &str = ".yerd.local.toml";

const LOCAL_HEADER_COMMENT: &str =
    "# Yerd local overrides for this machine. Add .yerd.local.toml to .gitignore; do not commit it.\n\
     # These win over .yerd.toml. Reference: https://yerd.app/reference/project-file#local-overrides\n";

/// A parsed, validated `.yerd.local.toml`: this machine's differences from the
/// committed `.yerd.toml`. Collections are kept in the same canonical order as
/// [`ProjectFile`]'s.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocalFile {
    /// The PHP version used here instead of the committed one.
    pub php: Option<PhpVersion>,
    /// Whether the site is served over HTTPS here.
    pub secure: Option<bool>,
    /// The Node release selector used here.
    pub node: Option<String>,
    /// Domains added to the committed ones, as TLD-less sub-parts.
    pub domains: Vec<Domain>,
    /// The site's idle timeout override used here, in minutes.
    pub idle_timeout: Option<u32>,
    /// Headers added to the committed ones, or replacing the same name.
    pub headers: Vec<ResponseHeader>,
    /// Path rules added to the committed ones, or replacing the same prefix.
    pub proxy_rules: Vec<ProxyRule>,
    /// Whether this checkout, a git worktree, has its own database. Written by
    /// Yerd and not part of the committed file.
    pub db_isolated: bool,
    /// Committed entries that do not apply here.
    pub removed: Removed,
}

/// The `[removed]` table of a [`LocalFile`]. An entry that is also set in the
/// same file counts as set, and one the committed file does not declare has no
/// effect.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Removed {
    /// Ignore the committed `php`.
    pub php: bool,
    /// Ignore the committed `node`.
    pub node: bool,
    /// Committed domains to leave out.
    pub domains: Vec<Domain>,
    /// Ignore the committed `idle_timeout`.
    pub idle_timeout: bool,
    /// Names of committed headers to leave out (compared ignoring case).
    pub headers: Vec<String>,
    /// Path prefixes of committed rules to leave out.
    pub proxy_rules: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LocalWire {
    php: Option<String>,
    secure: Option<bool>,
    node: Option<String>,
    #[serde(default)]
    domains: Vec<String>,
    idle_timeout: Option<u32>,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    #[serde(default)]
    proxy_rules: BTreeMap<String, String>,
    #[serde(default)]
    db_isolated: bool,
    #[serde(default)]
    removed: RemovedWire,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct RemovedWire {
    php: bool,
    node: bool,
    domains: Vec<String>,
    idle_timeout: bool,
    headers: Vec<String>,
    proxy_rules: Vec<String>,
}

/// Rewords an error raised by the shared `.yerd.toml` checks to name the local
/// file.
fn as_local(err: ProjectError) -> ProjectError {
    match err {
        ProjectError::Parse(source) => ProjectError::LocalParse(source),
        ProjectError::Invalid { field, reason } => ProjectError::LocalInvalid { field, reason },
        other => other,
    }
}

impl LocalFile {
    /// Parses and validates `.yerd.local.toml` text. Unknown keys are rejected,
    /// including the `.yerd.toml` keys that cannot be overridden locally.
    ///
    /// # Errors
    /// [`ProjectError::LocalParse`] for malformed TOML, a wrong type or an
    /// unknown key; [`ProjectError::LocalInvalid`] naming the field for a value
    /// that fails validation.
    pub fn from_toml(s: &str) -> Result<Self, ProjectError> {
        let wire: LocalWire = toml::from_str(s).map_err(ProjectError::LocalParse)?;
        Self::try_from_wire(wire).map_err(as_local)
    }

    fn try_from_wire(wire: LocalWire) -> Result<Self, ProjectError> {
        let values = ProjectFile::try_from_wire(Wire {
            name: None,
            php: wire.php,
            secure: wire.secure,
            node: wire.node,
            domains: wire.domains,
            extensions: Vec::new(),
            headers: wire.headers,
            proxy_rules: wire.proxy_rules,
            services: BTreeMap::new(),
            idle_timeout: wire.idle_timeout,
            processes: Vec::new(),
            worktrees: WorktreeSettingsWire::default(),
        })?;
        let removed = Removed {
            php: wire.removed.php,
            node: wire.removed.node,
            domains: wire
                .removed
                .domains
                .iter()
                .map(|raw| Domain::parse_subpart(raw).map_err(|e| invalid("removed", e)))
                .collect::<Result<_, _>>()?,
            idle_timeout: wire.removed.idle_timeout,
            headers: wire
                .removed
                .headers
                .iter()
                .map(|name| name.trim().to_owned())
                .collect(),
            proxy_rules: wire.removed.proxy_rules,
        };
        let mut file = Self {
            php: values.php,
            secure: values.secure,
            node: values.node,
            domains: values.domains,
            idle_timeout: values.idle_timeout,
            headers: values.headers,
            proxy_rules: values.proxy_rules,
            db_isolated: wire.db_isolated,
            removed,
        };
        file.canonicalise();
        file.validate()?;
        Ok(file)
    }

    /// The set values as a [`ProjectFile`], to share its rules and rendering.
    fn values(&self) -> ProjectFile {
        ProjectFile {
            php: self.php,
            secure: self.secure,
            node: self.node.clone(),
            domains: self.domains.clone(),
            idle_timeout: self.idle_timeout,
            headers: self.headers.clone(),
            proxy_rules: self.proxy_rules.clone(),
            ..ProjectFile::default()
        }
    }

    fn canonicalise(&mut self) {
        let mut values = self.values();
        values.canonicalise();
        self.domains = values.domains;
        self.headers = values.headers;
        self.proxy_rules = values.proxy_rules;
        self.removed.canonicalise();
    }

    fn validate(&self) -> Result<(), ProjectError> {
        self.values().validate()?;
        self.removed.validate()
    }

    /// Checks `domains` and `[removed] domains` under the live TLD, with the
    /// rules of [`ProjectFile::validate_for_tld`]. A removal written with the
    /// TLD would otherwise silently match nothing.
    ///
    /// # Errors
    /// [`ProjectError::LocalInvalid`] on `domains` or `removed`, naming the
    /// first bad domain.
    pub fn validate_for_tld(&self, tld: &str) -> Result<(), ProjectError> {
        self.values()
            .validate_for_tld(tld)
            .and_then(|()| {
                self.removed
                    .domains
                    .iter()
                    .try_for_each(|d| check_domain_for_tld("removed", d, tld))
            })
            .map_err(as_local)
    }

    /// Renders the file: a two-line header comment, `db_isolated`, the values in
    /// `.yerd.toml` order, then `[removed]`. Deterministic for equal values.
    #[must_use]
    pub fn to_toml(&self) -> String {
        let mut canonical = self.clone();
        canonical.canonicalise();
        format!(
            "{LOCAL_HEADER_COMMENT}{}{}{}",
            if canonical.db_isolated {
                "\ndb_isolated = true\n"
            } else {
                ""
            },
            canonical.values().render_body(),
            canonical.removed.render()
        )
    }

    /// Reads and parses the local file at `path`, with the same rules as
    /// [`ProjectFile::load`]. Returns `Ok(None)` when nothing is there.
    ///
    /// # Errors
    /// [`ProjectError::NotRegularFile`], [`ProjectError::TooLarge`],
    /// [`ProjectError::Io`], or a parse/validation error.
    pub fn load(path: &Path) -> Result<Option<Self>, ProjectError> {
        crate::io::read_project_text(path)
            .map_err(as_local)?
            .map(|text| Self::from_toml(&text))
            .transpose()
    }

    /// Validates, renders and atomically writes the file, with the same rules
    /// as [`ProjectFile::save`].
    ///
    /// # Errors
    /// A validation error, [`ProjectError::TooLarge`],
    /// [`ProjectError::NotRegularFile`] or [`ProjectError::Io`].
    pub fn save(&self, path: &Path) -> Result<(), ProjectError> {
        self.validate().map_err(as_local)?;
        crate::io::write_project_text(&self.to_toml(), path, true)
    }

    /// Deletes the local file at `path`. A missing file is success.
    ///
    /// # Errors
    /// [`ProjectError::NotRegularFile`] for a symlink, directory or other
    /// non-regular file, or [`ProjectError::Io`].
    pub fn remove(path: &Path) -> Result<(), ProjectError> {
        crate::io::remove_project_file(path)
    }

    /// Records one write-back change as the smallest difference from
    /// `committed`, and reports whether the model changed. A value equal to the
    /// committed one is dropped rather than stored, and removing a committed
    /// entry is recorded in `[removed]`. The site's `apex` is implicit, so it
    /// is never stored as an added domain or, on a reset, as a removed one.
    /// `tld` only keeps a reset from recording a committed domain that
    /// [`LocalFile::validate_for_tld`] would then refuse.
    pub fn apply_delta(
        &mut self,
        delta: SyncDelta,
        committed: &ProjectFile,
        apex: &Domain,
        tld: &str,
    ) -> bool {
        let before = self.clone();
        match delta {
            SyncDelta::Php(v) => {
                self.php = Some(v).filter(|_| committed.php != Some(v));
                self.removed.php = false;
            }
            SyncDelta::ClearPhp => {
                self.php = None;
                self.removed.php |= committed.php.is_some();
            }
            SyncDelta::Secure(b) => self.secure = Some(b).filter(|_| committed.secure != Some(b)),
            SyncDelta::Node(Some(selector)) => {
                self.node = Some(selector).filter(|s| committed.node.as_ref() != Some(s));
                self.removed.node = false;
            }
            SyncDelta::Node(None) => {
                self.node = None;
                self.removed.node |= committed.node.is_some();
            }
            SyncDelta::IdleTimeout(Some(minutes)) => {
                self.idle_timeout =
                    Some(minutes).filter(|_| committed.idle_timeout != Some(minutes));
                self.removed.idle_timeout = false;
            }
            SyncDelta::IdleTimeout(None) => {
                self.idle_timeout = None;
                self.removed.idle_timeout |= committed.idle_timeout.is_some();
            }
            SyncDelta::AddDomain(d) => {
                self.domains.retain(|x| *x != d);
                self.removed.domains.retain(|x| *x != d);
                if d != *apex && !committed.domains.contains(&d) {
                    self.domains.push(d);
                }
            }
            SyncDelta::RemoveDomain(d) => {
                self.domains.retain(|x| *x != d);
                if committed.domains.contains(&d) {
                    self.removed.domains.push(d);
                }
            }
            SyncDelta::ResetDomains => {
                self.domains.clear();
                self.removed.domains.extend(
                    committed
                        .domains
                        .iter()
                        .filter(|d| check_domain_for_tld("domains", d, tld).is_ok())
                        .cloned(),
                );
                self.removed.domains.retain(|d| d != apex);
            }
            SyncDelta::SetHeader(h) => {
                self.headers.retain(|x| !x.has_name(h.name()));
                self.removed.headers.retain(|n| !h.has_name(n));
                let same = committed
                    .headers
                    .iter()
                    .any(|x| x.has_name(h.name()) && x.value() == h.value());
                if !same {
                    self.headers.push(h);
                }
            }
            SyncDelta::RemoveHeader(name) => {
                self.headers.retain(|x| !x.has_name(&name));
                if let Some(h) = committed.headers.iter().find(|x| x.has_name(&name)) {
                    self.removed.headers.push(h.name().to_owned());
                }
            }
            SyncDelta::SetRule(rule) => {
                self.proxy_rules.retain(|r| r.prefix() != rule.prefix());
                self.removed.proxy_rules.retain(|p| p != rule.prefix());
                if !committed.proxy_rules.contains(&rule) {
                    self.proxy_rules.push(rule);
                }
            }
            SyncDelta::RemoveRule(prefix) => {
                let prefix = normalise_prefix(&prefix);
                self.proxy_rules.retain(|r| r.prefix() != prefix);
                if committed.proxy_rules.iter().any(|r| r.prefix() == prefix) {
                    self.removed.proxy_rules.push(prefix.to_owned());
                }
            }
        }
        self.canonicalise();
        *self != before
    }
}

impl Removed {
    fn canonicalise(&mut self) {
        self.domains.sort();
        self.domains.dedup();
        self.headers
            .sort_by_cached_key(|n| (n.to_ascii_lowercase(), n.clone()));
        self.headers.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        for prefix in &mut self.proxy_rules {
            *prefix = normalise_prefix(prefix).to_owned();
        }
        self.proxy_rules.sort();
        self.proxy_rules.dedup();
    }

    fn validate(&self) -> Result<(), ProjectError> {
        if self.headers.iter().any(String::is_empty) {
            return Err(invalid("removed", "a header name is empty"));
        }
        match self.proxy_rules.iter().find(|p| !p.starts_with('/')) {
            Some(prefix) => Err(invalid(
                "removed",
                format!("path prefix {prefix:?} must start with /"),
            )),
            None => Ok(()),
        }
    }

    fn render(&self) -> String {
        let mut body = String::new();
        if self.php {
            body.push_str("php = true\n");
        }
        if self.node {
            body.push_str("node = true\n");
        }
        if !self.domains.is_empty() {
            let _ = writeln!(
                body,
                "domains = {}",
                array(self.domains.iter().map(Domain::as_str))
            );
        }
        if self.idle_timeout {
            body.push_str("idle_timeout = true\n");
        }
        for (key, items) in [
            ("headers", &self.headers),
            ("proxy_rules", &self.proxy_rules),
        ] {
            if !items.is_empty() {
                let _ = writeln!(body, "{key} = {}", array(items.iter().map(String::as_str)));
            }
        }
        if body.is_empty() {
            body
        } else {
            format!("\n[removed]\n{body}")
        }
    }
}

impl ProjectFile {
    /// Overlays this machine's `local` differences: committed entries that
    /// `local` removes are dropped, then its values are added, replacing the
    /// committed one for the same setting, header name or rule prefix. The
    /// fields a local file cannot set, processes included, are untouched.
    #[must_use]
    pub fn with_local(mut self, local: &LocalFile) -> Self {
        let removed = &local.removed;
        self.php = local.php.or(self.php.filter(|_| !removed.php));
        self.secure = local.secure.or(self.secure);
        self.node = local
            .node
            .clone()
            .or(self.node.take().filter(|_| !removed.node));
        self.domains.retain(|d| !removed.domains.contains(d));
        self.domains.extend(local.domains.iter().cloned());
        self.idle_timeout = local
            .idle_timeout
            .or(self.idle_timeout.filter(|_| !removed.idle_timeout));
        self.headers.retain(|h| {
            !removed.headers.iter().any(|n| h.has_name(n))
                && !local.headers.iter().any(|x| h.has_name(x.name()))
        });
        self.headers.extend(local.headers.iter().cloned());
        self.proxy_rules.retain(|r| {
            !removed.proxy_rules.iter().any(|p| p == r.prefix())
                && !local.proxy_rules.iter().any(|x| x.prefix() == r.prefix())
        });
        self.proxy_rules.extend(local.proxy_rules.iter().cloned());
        self.canonicalise();
        self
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

    const COMMITTED: &str = "name = \"acme\"\nphp = \"8.4\"\nsecure = true\nnode = \"22\"\n\
        domains = [\"acme\", \"admin.acme\", \"api.acme\"]\nextensions = [\"redis\"]\n\
        idle_timeout = 30\n\n\
        [headers]\nX-Frame-Options = \"DENY\"\nX-Team = \"a\"\n\n\
        [proxy_rules]\n\"/app\" = \"http://127.0.0.1:3000\"\n\"/ws\" = \"http://127.0.0.1:6001\"\n\n\
        [services]\nmysql = \"8.4\"\n\n\
        [[processes]]\nname = \"vite\"\ncommand = \"npm run dev\"\n";

    fn committed() -> ProjectFile {
        ProjectFile::from_toml(COMMITTED).unwrap()
    }

    fn local(text: &str) -> LocalFile {
        LocalFile::from_toml(text).unwrap()
    }

    fn dom(s: &str) -> Domain {
        Domain::parse_subpart(s).unwrap()
    }

    fn php(s: &str) -> PhpVersion {
        s.parse().unwrap()
    }

    fn header(n: &str, v: &str) -> ResponseHeader {
        ResponseHeader::new(n, v).unwrap()
    }

    fn rule(prefix: &str, url: &str) -> ProxyRule {
        let target = yerd_core::UpstreamTarget::from_url_str(url).unwrap();
        ProxyRule::new(prefix, target).unwrap()
    }

    #[test]
    fn from_toml_rejects_invalid_values_naming_the_field() {
        let cases: &[(&str, &str)] = &[
            ("php = \"8\"", "php"),
            ("node = \"latest\"", "node"),
            ("domains = [\"a..b\"]", "domains"),
            ("idle_timeout = 0", "idle_timeout"),
            ("[headers]\nHost = \"x\"", "headers"),
            ("[headers]\nX-A = \"1\"\nx-a = \"2\"", "headers"),
            ("[proxy_rules]\n\"app\" = \"http://a:1\"", "proxy_rules"),
            ("[proxy_rules]\n\"/app\" = \"ftp://x\"", "proxy_rules"),
            ("[removed]\ndomains = [\"a..b\"]", "removed"),
            ("[removed]\nheaders = [\" \"]", "removed"),
            ("[removed]\nproxy_rules = [\"ws\"]", "removed"),
            ("[removed]\nproxy_rules = [\"\"]", "removed"),
        ];
        for (input, want) in cases {
            let err = LocalFile::from_toml(input).unwrap_err();
            assert!(
                matches!(&err, ProjectError::LocalInvalid { field, .. } if field == want),
                "{input:?} gave {err:?}"
            );
            assert!(err.to_string().contains(".yerd.local.toml"), "{err}");
        }
    }

    #[test]
    fn from_toml_rejects_keys_it_cannot_hold() {
        let cases: &[(&str, &str)] = &[
            ("name = \"acme\"", "name"),
            ("extensions = [\"redis\"]", "extensions"),
            ("[services]\nmysql = \"8.4\"", "services"),
            ("[[processes]]\nname = \"a\"\ncommand = \"x\"", "processes"),
            ("[worktrees]\ninclude = [\"a\"]", "worktrees"),
            ("colour = \"blue\"", "colour"),
            ("[removed]\nsecure = true", "secure"),
            ("[removed]\nname = true", "name"),
            ("secure = \"yes\"", "secure"),
        ];
        for (input, key) in cases {
            let err = LocalFile::from_toml(input).unwrap_err();
            assert!(
                matches!(err, ProjectError::LocalParse(_)),
                "{input:?} gave {err:?}"
            );
            let shown = err.to_string();
            assert!(shown.contains(".yerd.local.toml"), "{shown}");
            assert!(shown.contains(key), "{shown}");
        }
    }

    #[test]
    fn from_toml_normalises_removed() {
        let file = local(
            "[removed]\ndomains = [\"B.acme\", \"a.acme\", \"b.acme\"]\n\
             headers = [\"X-B\", \"x-a\", \"x-b\"]\nproxy_rules = [\"/ws/\", \"/\", \"/ws\"]",
        );
        assert_eq!(file.removed.domains, vec![dom("a.acme"), dom("b.acme")]);
        assert_eq!(file.removed.headers, vec!["x-a", "X-B"]);
        assert_eq!(file.removed.proxy_rules, vec!["/", "/ws"]);
    }

    #[test]
    fn empty_file_renders_only_its_header() {
        assert_eq!(local(""), LocalFile::default());
        assert_eq!(LocalFile::default().to_toml(), LOCAL_HEADER_COMMENT);
    }

    #[test]
    fn db_isolated_renders_above_every_table_and_is_not_merged() {
        let file = local("db_isolated = true\n[headers]\nX-A = \"1\"");
        assert_eq!(
            file.to_toml(),
            format!("{LOCAL_HEADER_COMMENT}\ndb_isolated = true\n\n[headers]\nX-A = \"1\"\n")
        );
        assert_eq!(
            committed().with_local(&local("db_isolated = true")),
            committed()
        );
    }

    #[test]
    fn validate_for_tld_covers_set_and_removed_domains() {
        let cases: &[(&str, Option<&str>)] = &[
            ("domains = [\"api.acme\"]", None),
            ("domains = [\"api.acme.test\"]", Some("domains")),
            ("[removed]\ndomains = [\"api.acme\"]", None),
            ("[removed]\ndomains = [\"api.acme.test\"]", Some("removed")),
        ];
        for (input, want) in cases {
            match (local(input).validate_for_tld("test"), want) {
                (Ok(()), None) => {}
                (Err(ProjectError::LocalInvalid { field, reason }), Some(want)) => {
                    assert_eq!(field, *want, "{input:?}");
                    assert!(reason.contains("api.acme.test"), "{reason}");
                }
                (got, _) => panic!("{input:?} gave {got:?}"),
            }
        }
    }

    type MergeCase = (&'static str, &'static str, fn(&mut ProjectFile));

    #[test]
    fn with_local_merges_each_field() {
        let cases: Vec<MergeCase> =
            vec![
            ("nothing", "", |_| {}),
            ("php set", "php = \"8.3\"", |f| f.php = Some(php("8.3"))),
            ("php removed", "[removed]\nphp = true", |f| f.php = None),
            ("php both", "php = \"8.3\"\n[removed]\nphp = true", |f| {
                f.php = Some(php("8.3"));
            }),
            ("secure set", "secure = false", |f| f.secure = Some(false)),
            ("node set", "node = \"20\"", |f| {
                f.node = Some("20".to_owned());
            }),
            ("node removed", "[removed]\nnode = true", |f| f.node = None),
            ("node both", "node = \"20\"\n[removed]\nnode = true", |f| {
                f.node = Some("20".to_owned());
            }),
            ("idle timeout set", "idle_timeout = 60", |f| {
                f.idle_timeout = Some(60);
            }),
            ("idle timeout removed", "[removed]\nidle_timeout = true", |f| {
                f.idle_timeout = None;
            }),
            (
                "idle timeout both",
                "idle_timeout = 60\n[removed]\nidle_timeout = true",
                |f| f.idle_timeout = Some(60),
            ),
            ("domain set", "domains = [\"*.acme\", \"api.acme\"]", |f| {
                f.domains.insert(0, dom("*.acme"));
            }),
            (
                "domain removed",
                "[removed]\ndomains = [\"admin.acme\"]",
                |f| f.domains.retain(|d| *d != dom("admin.acme")),
            ),
            (
                "domain both",
                "domains = [\"admin.acme\"]\n[removed]\ndomains = [\"admin.acme\"]",
                |_| {},
            ),
            (
                "header replaced ignoring case",
                "[headers]\nx-frame-options = \"SAMEORIGIN\"",
                |f| f.headers[0] = header("x-frame-options", "SAMEORIGIN"),
            ),
            ("header added", "[headers]\nX-Debug = \"1\"", |f| {
                f.headers.insert(0, header("X-Debug", "1"));
            }),
            (
                "header removed ignoring case",
                "[removed]\nheaders = [\"x-FRAME-options\"]",
                |f| {
                    f.headers.remove(0);
                },
            ),
            (
                "header both",
                "[headers]\nX-Team = \"b\"\n[removed]\nheaders = [\"X-Team\"]",
                |f| f.headers[1] = header("X-Team", "b"),
            ),
            (
                "rule replaced",
                "[proxy_rules]\n\"/app/\" = \"http://127.0.0.1:4000\"",
                |f| f.proxy_rules[0] = rule("/app", "http://127.0.0.1:4000"),
            ),
            (
                "rule added",
                "[proxy_rules]\n\"/zed\" = \"http://127.0.0.1:4000\"",
                |f| f.proxy_rules.push(rule("/zed", "http://127.0.0.1:4000")),
            ),
            ("rule removed", "[removed]\nproxy_rules = [\"/ws/\"]", |f| {
                f.proxy_rules.pop();
            }),
            (
                "rule both",
                "[proxy_rules]\n\"/ws\" = \"http://a:1\"\n[removed]\nproxy_rules = [\"/ws\"]",
                |f| f.proxy_rules[1] = rule("/ws", "http://a:1"),
            ),
            (
                "removals without a target",
                "[removed]\ndomains = [\"no.acme\"]\nheaders = [\"X-No\"]\nproxy_rules = [\"/no\"]",
                |_| {},
            ),
        ];
        for (label, text, edit) in cases {
            let mut want = committed();
            edit(&mut want);
            let got = committed().with_local(&local(text));
            assert_eq!(got, want, "{label}");
            assert_eq!(
                got.processes_toml(),
                committed().processes_toml(),
                "{label}"
            );
            got.validate().unwrap();
        }
    }

    #[test]
    fn with_local_adds_to_an_empty_committed_file() {
        let text = "php = \"8.3\"\nsecure = false\nnode = \"20\"\ndomains = [\"api.acme\"]\n\
                    idle_timeout = 60\n[headers]\nX-A = \"1\"\n[proxy_rules]\n\"/a\" = \"http://a:1\"\n\
                    [removed]\nphp = true\nnode = true\nidle_timeout = true";
        let merged = ProjectFile::default().with_local(&local(text));
        assert_eq!(merged, local(text).values());
    }

    struct DeltaCase {
        label: &'static str,
        start: &'static str,
        delta: SyncDelta,
        want: &'static str,
    }

    fn case(
        label: &'static str,
        start: &'static str,
        delta: SyncDelta,
        want: &'static str,
    ) -> DeltaCase {
        DeltaCase {
            label,
            start,
            delta,
            want,
        }
    }

    fn check(committed: &ProjectFile, cases: Vec<DeltaCase>) {
        for c in cases {
            let start = local(c.start);
            let mut file = start.clone();
            let changed = file.apply_delta(c.delta, committed, &dom("acme"), "test");
            assert_eq!(file, local(c.want), "{}", c.label);
            assert_eq!(changed, file != start, "{}", c.label);
            file.validate().unwrap();
            file.validate_for_tld("test").unwrap();
        }
    }

    #[test]
    fn apply_delta_scalars_against_declared_values() {
        let node = |s: &str| SyncDelta::Node(Some(s.to_owned()));
        check(
            &committed(),
            vec![
                case(
                    "php differs",
                    "",
                    SyncDelta::Php(php("8.3")),
                    "php = \"8.3\"",
                ),
                case(
                    "php returns",
                    "php = \"8.3\"\n[removed]\nphp = true",
                    SyncDelta::Php(php("8.4")),
                    "",
                ),
                case("php same", "", SyncDelta::Php(php("8.4")), ""),
                case(
                    "the worktree database marker survives",
                    "db_isolated = true",
                    SyncDelta::Php(php("8.3")),
                    "db_isolated = true\nphp = \"8.3\"",
                ),
                case(
                    "php set after a clear",
                    "[removed]\nphp = true",
                    SyncDelta::Php(php("8.3")),
                    "php = \"8.3\"",
                ),
                case(
                    "php cleared",
                    "php = \"8.3\"",
                    SyncDelta::ClearPhp,
                    "[removed]\nphp = true",
                ),
                case(
                    "secure differs",
                    "",
                    SyncDelta::Secure(false),
                    "secure = false",
                ),
                case(
                    "secure returns",
                    "secure = false",
                    SyncDelta::Secure(true),
                    "",
                ),
                case("node differs", "", node("20"), "node = \"20\""),
                case("node returns", "[removed]\nnode = true", node("22"), ""),
                case(
                    "node cleared",
                    "node = \"20\"",
                    SyncDelta::Node(None),
                    "[removed]\nnode = true",
                ),
                case(
                    "idle timeout differs",
                    "",
                    SyncDelta::IdleTimeout(Some(60)),
                    "idle_timeout = 60",
                ),
                case(
                    "idle timeout returns",
                    "idle_timeout = 60\n[removed]\nidle_timeout = true",
                    SyncDelta::IdleTimeout(Some(30)),
                    "",
                ),
                case(
                    "idle timeout set after a reset",
                    "[removed]\nidle_timeout = true",
                    SyncDelta::IdleTimeout(Some(60)),
                    "idle_timeout = 60",
                ),
                case(
                    "idle timeout reset",
                    "idle_timeout = 60",
                    SyncDelta::IdleTimeout(None),
                    "[removed]\nidle_timeout = true",
                ),
            ],
        );
    }

    #[test]
    fn apply_delta_scalars_against_undeclared_values() {
        check(
            &ProjectFile::default(),
            vec![
                case("php set", "", SyncDelta::Php(php("8.4")), "php = \"8.4\""),
                case("php cleared", "php = \"8.4\"", SyncDelta::ClearPhp, ""),
                case(
                    "php clear keeps an older removal",
                    "[removed]\nphp = true",
                    SyncDelta::ClearPhp,
                    "[removed]\nphp = true",
                ),
                case("secure set", "", SyncDelta::Secure(true), "secure = true"),
                case(
                    "node set",
                    "",
                    SyncDelta::Node(Some("22".to_owned())),
                    "node = \"22\"",
                ),
                case("node cleared", "node = \"22\"", SyncDelta::Node(None), ""),
                case(
                    "idle timeout set",
                    "",
                    SyncDelta::IdleTimeout(Some(30)),
                    "idle_timeout = 30",
                ),
                case(
                    "idle timeout reset",
                    "idle_timeout = 30",
                    SyncDelta::IdleTimeout(None),
                    "",
                ),
            ],
        );
    }

    #[test]
    fn apply_delta_domains() {
        let add = |d: &str| SyncDelta::AddDomain(dom(d));
        let remove = |d: &str| SyncDelta::RemoveDomain(dom(d));
        check(
            &committed(),
            vec![
                case("add new", "", add("x.acme"), "domains = [\"x.acme\"]"),
                case("add declared", "", add("api.acme"), ""),
                case(
                    "add back a removed one",
                    "[removed]\ndomains = [\"api.acme\"]",
                    add("api.acme"),
                    "",
                ),
                case(
                    "add back a removed apex",
                    "[removed]\ndomains = [\"acme\"]",
                    add("acme"),
                    "",
                ),
                case(
                    "remove declared",
                    "",
                    remove("api.acme"),
                    "[removed]\ndomains = [\"api.acme\"]",
                ),
                case(
                    "remove a declared apex",
                    "",
                    remove("acme"),
                    "[removed]\ndomains = [\"acme\"]",
                ),
                case(
                    "remove local",
                    "domains = [\"x.acme\"]",
                    remove("x.acme"),
                    "",
                ),
                case("remove unknown", "", remove("x.acme"), ""),
                case(
                    "reset",
                    "domains = [\"x.acme\"]\n[removed]\ndomains = [\"acme\", \"old.acme\"]",
                    SyncDelta::ResetDomains,
                    "[removed]\ndomains = [\"admin.acme\", \"api.acme\", \"old.acme\"]",
                ),
            ],
        );
        check(
            &ProjectFile::default(),
            vec![
                case("add apex", "", add("acme"), ""),
                case(
                    "reset",
                    "domains = [\"x.acme\"]",
                    SyncDelta::ResetDomains,
                    "",
                ),
            ],
        );
        check(
            &ProjectFile::from_toml("domains = [\"admin.acme.test\", \"api.acme\"]").unwrap(),
            vec![case(
                "reset skips a domain written with the TLD",
                "",
                SyncDelta::ResetDomains,
                "[removed]\ndomains = [\"api.acme\"]",
            )],
        );
    }

    #[test]
    fn apply_delta_headers_and_rules() {
        let set = |n: &str, v: &str| SyncDelta::SetHeader(header(n, v));
        let unset = |n: &str| SyncDelta::RemoveHeader(n.to_owned());
        let route = |p: &str, u: &str| SyncDelta::SetRule(rule(p, u));
        let unroute = |p: &str| SyncDelta::RemoveRule(p.to_owned());
        check(
            &committed(),
            vec![
                case(
                    "header value differs",
                    "[headers]\nx-team = \"c\"\n[removed]\nheaders = [\"x-team\"]",
                    set("X-Team", "b"),
                    "[headers]\nX-Team = \"b\"",
                ),
                case(
                    "header returns",
                    "[headers]\nX-Team = \"b\"",
                    set("x-team", "a"),
                    "",
                ),
                case(
                    "header new",
                    "",
                    set("X-New", "1"),
                    "[headers]\nX-New = \"1\"",
                ),
                case(
                    "header removed keeps the committed spelling",
                    "[headers]\nX-Team = \"b\"",
                    unset("x-TEAM"),
                    "[removed]\nheaders = [\"X-Team\"]",
                ),
                case(
                    "local header removed",
                    "[headers]\nX-New = \"1\"",
                    unset("x-new"),
                    "",
                ),
                case(
                    "rule upstream differs",
                    "[removed]\nproxy_rules = [\"/app\"]",
                    route("/app", "http://127.0.0.1:4000"),
                    "[proxy_rules]\n\"/app\" = \"http://127.0.0.1:4000\"",
                ),
                case(
                    "rule returns",
                    "[proxy_rules]\n\"/app\" = \"http://127.0.0.1:4000\"",
                    route("/app/", "http://127.0.0.1:3000"),
                    "",
                ),
                case(
                    "rule new",
                    "",
                    route("/new", "http://a:1"),
                    "[proxy_rules]\n\"/new\" = \"http://a:1\"",
                ),
                case(
                    "rule removed",
                    "[proxy_rules]\n\"/app\" = \"http://a:1\"",
                    unroute("/app/"),
                    "[removed]\nproxy_rules = [\"/app\"]",
                ),
                case(
                    "local rule removed",
                    "[proxy_rules]\n\"/new\" = \"http://a:1\"",
                    unroute("/new"),
                    "",
                ),
            ],
        );
    }

    #[test]
    fn removing_then_adding_back_leaves_an_empty_model() {
        let pairs: Vec<(SyncDelta, SyncDelta)> = vec![
            (SyncDelta::ClearPhp, SyncDelta::Php(php("8.4"))),
            (SyncDelta::Secure(false), SyncDelta::Secure(true)),
            (
                SyncDelta::Node(None),
                SyncDelta::Node(Some("22".to_owned())),
            ),
            (
                SyncDelta::IdleTimeout(None),
                SyncDelta::IdleTimeout(Some(30)),
            ),
            (
                SyncDelta::RemoveDomain(dom("acme")),
                SyncDelta::AddDomain(dom("acme")),
            ),
            (
                SyncDelta::RemoveDomain(dom("api.acme")),
                SyncDelta::AddDomain(dom("api.acme")),
            ),
            (
                SyncDelta::RemoveHeader("x-team".to_owned()),
                SyncDelta::SetHeader(header("X-Team", "a")),
            ),
            (
                SyncDelta::RemoveRule("/ws".to_owned()),
                SyncDelta::SetRule(rule("/ws", "http://127.0.0.1:6001")),
            ),
        ];
        for (away, back) in pairs {
            let label = format!("{away:?}");
            let mut file = LocalFile::default();
            assert!(
                file.apply_delta(away, &committed(), &dom("acme"), "test"),
                "{label}"
            );
            assert!(
                file.apply_delta(back, &committed(), &dom("acme"), "test"),
                "{label}"
            );
            assert_eq!(file, LocalFile::default(), "{label}");
        }
    }
}
