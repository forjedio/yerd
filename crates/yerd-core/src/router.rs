//! Site router and configuration.
//!
//! [`RouterConfig`] holds the TLD plus a cached `".{tld}"` suffix that
//! [`SiteRouter::resolve`] uses on the hot path. [`SiteRouter`] keeps two
//! identity maps (PHP sites keyed by `site.name()`, whole-host proxies keyed by
//! `proxy.name()`) plus two domain indices built from each claimant's
//! **effective domain set**: `exact` (sub-part → owner name) and `wildcards`
//! (`"*.rest"` → owner name).
//!
//! ## Name disjointness
//!
//! The indices store a bare owner name, which is unambiguous because no
//! inserted claimant shares a name with another: both insert paths reject a
//! name already held by a site or a proxy, and a dotted proxy name can never
//! equal a site name (site names are single labels). The daemon closes the one
//! hole it can see, a parked site sharing a name with a configured proxy, at
//! claim time. Under that invariant an owner name maps to exactly one of
//! `sites` / `proxy_sites`, so `route_for` resolves it without a typed tag.
//!
//! ## Routing model
//!
//! A site answers **only** the domains in its effective set. By default that is
//! just its apex (`{name}.{tld}`) - there is no implicit subdomain catch-all, so
//! `api.foo.test` does not route to `foo` unless `foo` explicitly holds
//! `api.foo` or the single-label wildcard `*.foo`. Resolution tries an exact
//! match first, then exactly one single-label wildcard candidate (the host with
//! its leftmost label replaced by `*`); exact always wins.
//!
//! ## Web tools
//!
//! Daemon-owned web tools ([`WebTool`]) are kept in their own list and are
//! never inserted into the domain indices. A host routes to a web tool only
//! after both the exact and the wildcard lookups miss, so any site or proxy
//! claim on the same host wins.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::domain::Domain;
use crate::error::CoreError;
use crate::host::{self, HostKind};
use crate::proxy::{ProxyRule, ProxySite};
use crate::response_header::ResponseHeader;
use crate::route_rule::RouteRule;
use crate::site::Site;
use crate::tld::Tld;
use crate::web_tool::{WebTool, WebToolKind};

/// Router configuration.
///
/// INVARIANT: `dotted_tld == format!(".{}", tld.as_str())`. Construct **only**
/// via [`Self::with_tld`], [`Self::new`], [`Self::default`], or `Deserialize`.
/// Never construct field-by-field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouterConfig {
    tld: Tld,
    dotted_tld: String,
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self::with_tld(Tld::default())
    }
}

impl RouterConfig {
    /// Validates the TLD string and returns a `RouterConfig`.
    pub fn new(tld: &str) -> Result<Self, CoreError> {
        Ok(Self::with_tld(Tld::new(tld)?))
    }

    /// Wraps an already-validated [`Tld`] and pre-computes the `dotted_tld`
    /// suffix used by `resolve`.
    #[must_use]
    pub fn with_tld(tld: Tld) -> Self {
        let mut dotted_tld = String::with_capacity(tld.as_str().len() + 1);
        dotted_tld.push('.');
        dotted_tld.push_str(tld.as_str());
        Self { tld, dotted_tld }
    }

    /// The TLD as a string slice.
    #[must_use]
    pub fn tld(&self) -> &str {
        self.tld.as_str()
    }

    /// The TLD as a typed [`Tld`].
    #[must_use]
    pub fn tld_typed(&self) -> &Tld {
        &self.tld
    }

    /// The pre-computed `".{tld}"` suffix used by `resolve`. Private to the
    /// crate; only [`SiteRouter::resolve`] (in this module) reads it.
    #[must_use]
    fn dotted_tld(&self) -> &str {
        &self.dotted_tld
    }
}

// Serialise emits exactly one field, `tld`. `dotted_tld` is the cache and is
// NEVER serialised.
impl serde::Serialize for RouterConfig {
    fn serialize<S: serde::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = ser.serialize_struct("RouterConfig", 1)?;
        s.serialize_field("tld", &self.tld)?;
        s.end()
    }
}

impl<'de> serde::Deserialize<'de> for RouterConfig {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            tld: String,
        }
        let w = Wire::deserialize(de)?;
        RouterConfig::new(&w.tld).map_err(serde::de::Error::custom)
    }
}

/// What a host resolves to: a PHP [`Site`] or a whole-host [`ProxySite`].
///
/// Returned by [`SiteRouter::resolve_route`]. The dispatcher forwards a
/// `Proxy` host straight to its upstream (never touching PHP-FPM), and serves a
/// `Php` host as today (subject to any per-site path rule; see
/// [`SiteRouter::rules_for`]).
#[derive(Debug)]
pub enum Route<'a> {
    /// A PHP-served site.
    Php(&'a Site),
    /// A whole-host reverse proxy.
    Proxy(&'a ProxySite),
    /// A daemon-owned web tool. Matched only when no site or proxy claims the
    /// host, exact or wildcard.
    WebTool(&'a WebTool),
}

/// Host→site router.
///
/// `Default` is deliberately not derived - callers should pass a
/// [`RouterConfig`] consciously rather than relying on implicit `"test"`.
#[derive(Debug, Clone)]
pub struct SiteRouter {
    config: RouterConfig,
    sites: BTreeMap<String, Site>,
    /// Effective domain set per claimant, keyed by site **or** proxy name (the
    /// two namespaces are disjoint; see the module docs).
    domains: BTreeMap<String, Vec<Domain>>,
    /// Primary (canonical) domain per claimant, keyed like [`Self::domains`].
    primaries: BTreeMap<String, Domain>,
    /// Exact domain sub-part → owning site or proxy name.
    exact: HashMap<String, String>,
    /// Wildcard domain sub-part (`"*.rest"`) → owning site or proxy name.
    wildcards: HashMap<String, String>,
    /// Whole-host proxies, keyed by name (like [`Self::sites`]). Their domains
    /// are indexed into [`Self::exact`] / [`Self::wildcards`] so
    /// [`Self::resolve_route`] finds them and insertion detects collisions with
    /// PHP sites.
    proxy_sites: BTreeMap<String, ProxySite>,
    /// Per-site path-prefix proxy rules, keyed by PHP-site name (like
    /// [`Self::domains`]). Populated by the daemon at build time from config.
    proxy_rules: BTreeMap<String, Vec<ProxyRule>>,
    /// Per-site path-prefix routing rules (prefix → local target), keyed by
    /// PHP-site name like [`Self::proxy_rules`]. Populated by the daemon at
    /// build time from config. Distinct from [`Self::proxy_rules`]: those
    /// forward to an HTTP upstream, these resolve to a file under the served
    /// root.
    route_rules: BTreeMap<String, Vec<RouteRule>>,
    /// Custom response headers, keyed by PHP-site or whole-host proxy name (the
    /// two namespaces are disjoint). Populated by the daemon at build time from
    /// config and applied by the proxy to every response it produces for the
    /// site or proxy. Shared so the proxy can take a per-request handle without
    /// copying.
    response_headers: BTreeMap<String, Arc<[ResponseHeader]>>,
    /// Daemon-owned web tools, ranked below every site and proxy claim. Never
    /// part of the domain indices.
    web_tools: Vec<WebTool>,
}

impl SiteRouter {
    /// Constructs an empty router under the given configuration.
    #[must_use]
    pub fn new(config: RouterConfig) -> Self {
        Self {
            config,
            sites: BTreeMap::new(),
            domains: BTreeMap::new(),
            primaries: BTreeMap::new(),
            exact: HashMap::new(),
            wildcards: HashMap::new(),
            proxy_sites: BTreeMap::new(),
            proxy_rules: BTreeMap::new(),
            route_rules: BTreeMap::new(),
            response_headers: BTreeMap::new(),
            web_tools: Vec::new(),
        }
    }

    /// Inserts each site with the default apex-only domain set. The first
    /// duplicate name aborts with [`CoreError::DuplicateSite`].
    pub fn from_sites(
        config: RouterConfig,
        sites: impl IntoIterator<Item = Site>,
    ) -> Result<Self, CoreError> {
        let mut r = Self::new(config);
        for s in sites {
            r.insert(s)?;
        }
        Ok(r)
    }

    /// Inserts a site with its **default** domain set (apex only, primary =
    /// apex). Errors with [`CoreError::DuplicateSite`] if the name is taken or
    /// [`CoreError::DuplicateDomain`] if the apex is already claimed.
    pub fn insert(&mut self, site: Site) -> Result<(), CoreError> {
        let apex = Domain::apex(site.name());
        self.insert_with_domains(site, vec![apex.clone()], apex)
    }

    /// Inserts a site with an explicit effective domain set and primary. The
    /// daemon computes these (defaults ± delta) and feeds a de-conflicted set.
    ///
    /// Errors (safety nets - the daemon pre-resolves so these do not fire in
    /// production):
    /// - [`CoreError::DuplicateSite`] if the name is already present;
    /// - [`CoreError::DuplicateDomain`] if any domain key is already claimed by
    ///   another site. No partial state is left on error.
    pub fn insert_with_domains(
        &mut self,
        site: Site,
        effective: Vec<Domain>,
        primary: Domain,
    ) -> Result<(), CoreError> {
        if self.sites.contains_key(site.name()) || self.proxy_sites.contains_key(site.name()) {
            return Err(CoreError::DuplicateSite {
                name: site.name().to_owned(),
            });
        }
        for d in &effective {
            let index = if d.is_wildcard() {
                &self.wildcards
            } else {
                &self.exact
            };
            if index.contains_key(d.as_str()) {
                return Err(CoreError::DuplicateDomain {
                    domain: d.as_str().to_owned(),
                });
            }
        }

        let name = site.name().to_owned();
        for d in &effective {
            if d.is_wildcard() {
                self.wildcards.insert(d.as_str().to_owned(), name.clone());
            } else {
                self.exact.insert(d.as_str().to_owned(), name.clone());
            }
        }
        self.primaries.insert(name.clone(), primary);
        self.domains.insert(name.clone(), effective);
        self.sites.insert(name, site);
        Ok(())
    }

    /// Removes a site by name, together with its domain-index entries. Errors
    /// with [`CoreError::SiteNotFound`] if missing. Returns the removed [`Site`].
    pub fn remove(&mut self, name: &str) -> Result<Site, CoreError> {
        let site = self
            .sites
            .remove(name)
            .ok_or_else(|| CoreError::SiteNotFound {
                name: name.to_owned(),
            })?;
        if let Some(domains) = self.domains.remove(name) {
            for d in domains {
                let index = if d.is_wildcard() {
                    &mut self.wildcards
                } else {
                    &mut self.exact
                };
                if index.get(d.as_str()).is_some_and(|owner| owner == name) {
                    index.remove(d.as_str());
                }
            }
        }
        self.primaries.remove(name);
        self.proxy_rules.remove(name);
        self.route_rules.remove(name);
        self.response_headers.remove(name);
        Ok(site)
    }

    /// Borrows a site by name.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Site> {
        self.sites.get(name)
    }

    /// Mutably borrows a site by name. Invariant-safe because [`Site::name`] is
    /// private with no setter and domains are keyed separately, so neither the
    /// routing key nor the domain indices can drift.
    pub fn get_mut(&mut self, name: &str) -> Option<&mut Site> {
        self.sites.get_mut(name)
    }

    /// Borrows a whole-host proxy by name, the [`Self::get`] counterpart.
    ///
    /// `None` for a proxy the daemon planned but never inserted, such as one
    /// name-shadowed by a parked site. Callers reading the shared domain and
    /// primary maps under a proxy name must check this first: those maps are
    /// keyed by claimant name across both namespaces, so an absent proxy's key
    /// may be held by the site that shadowed it.
    #[must_use]
    pub fn proxy(&self, name: &str) -> Option<&ProxySite> {
        self.proxy_sites.get(name)
    }

    /// The site's primary (canonical, displayed) domain, if the site exists.
    #[must_use]
    pub fn primary_domain(&self, name: &str) -> Option<&Domain> {
        self.primaries.get(name)
    }

    /// The site's primary domain as a full FQDN under the router's TLD, falling
    /// back to `<name>.<tld>` when the site has no stored primary. Centralizes the
    /// host every `{name}.{tld}` address producer needs (`WordPress` URL sync,
    /// tunnel origin) so the fallback lives in one place.
    #[must_use]
    pub fn primary_fqdn(&self, name: &str) -> String {
        let tld = self.config.tld();
        self.primary_domain(name)
            .map_or_else(|| format!("{name}.{tld}"), |d| d.to_fqdn(tld))
    }

    /// The site's effective routable domain set (primary first), if it exists.
    #[must_use]
    pub fn effective_domains(&self, name: &str) -> Option<&[Domain]> {
        self.domains.get(name).map(Vec::as_slice)
    }

    /// The name of the site **or whole-host proxy** that currently owns `domain`
    /// (in the effective routing indices), or `None` if unclaimed. The two
    /// namespaces are disjoint, so a bare name is unambiguous. Used by mutation
    /// handlers to reject a domain that already routes to a different claimant.
    #[must_use]
    pub fn domain_owner(&self, domain: &Domain) -> Option<&str> {
        let index = if domain.is_wildcard() {
            &self.wildcards
        } else {
            &self.exact
        };
        index.get(domain.as_str()).map(String::as_str)
    }

    /// If the site's apex label is claimed in the exact index by a **different**
    /// claimant, returns that claimant's name (the shadow) - which may be a
    /// whole-host proxy, not only another site. `None` when the site owns its own
    /// apex or nobody claims it.
    #[must_use]
    pub fn apex_shadowed_by(&self, name: &str) -> Option<&str> {
        self.exact
            .get(name)
            .filter(|owner| owner.as_str() != name)
            .map(String::as_str)
    }

    /// Iterates sites in lexicographic name order (BTreeMap-backed).
    pub fn iter(&self) -> impl Iterator<Item = &Site> + '_ {
        self.sites.values()
    }

    /// Number of registered sites.
    #[must_use]
    pub fn len(&self) -> usize {
        self.sites.len()
    }

    /// `true` if no sites are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sites.is_empty()
    }

    /// The router's configuration.
    #[must_use]
    pub fn config(&self) -> &RouterConfig {
        &self.config
    }

    /// Resolves a `Host:` header value to a PHP site.
    ///
    /// A thin Php-only wrapper over [`Self::resolve_route`]: a host that routes
    /// to a whole-host proxy returns `None` here. Existing callers that only
    /// serve PHP (`WordPress` shadow lookups, tunnel origin) keep this shape.
    #[must_use]
    pub fn resolve(&self, host: &str) -> Option<&Site> {
        match self.resolve_route(host)? {
            Route::Php(site) => Some(site),
            Route::Proxy(_) | Route::WebTool(_) => None,
        }
    }

    /// Replace the routed web tools with `tools`, stored as given.
    pub fn set_web_tools(&mut self, tools: Vec<WebTool>) {
        self.web_tools = tools;
    }

    /// The routed web tool of `kind`, if any.
    #[must_use]
    pub fn web_tool(&self, kind: WebToolKind) -> Option<&WebTool> {
        self.web_tools.iter().find(|t| t.kind() == kind)
    }

    /// Resolves a `Host:` header value to a [`Route`] (PHP site or whole-host
    /// proxy).
    ///
    /// Exact domain match first; then a single-label wildcard match (the host
    /// with its leftmost label replaced by `*`); then a web tool whose domain
    /// is exactly the host. No implicit catch-all: a host matching none of
    /// these is unresolved.
    #[must_use]
    pub fn resolve_route(&self, host: &str) -> Option<Route<'_>> {
        let host = match host::normalise(host) {
            HostKind::Hostname(c) => c,
            HostKind::Unroutable => return None,
        };
        let tld = self.config.tld();
        let dotted = self.config.dotted_tld();

        if host.as_ref() == tld {
            return None;
        }

        let sub = host.as_ref().strip_suffix(dotted)?;
        if sub.is_empty() {
            return None;
        }

        if let Some(name) = self.exact.get(sub) {
            return self.route_for(name);
        }

        if let Some((_, rest)) = sub.split_once('.') {
            let mut key = String::with_capacity(rest.len() + 2);
            key.push_str("*.");
            key.push_str(rest);
            if let Some(name) = self.wildcards.get(&key) {
                return self.route_for(name);
            }
        }
        self.web_tools
            .iter()
            .find(|t| t.domain().as_str() == sub)
            .map(Route::WebTool)
    }

    /// Maps an already-resolved routing key to its `Route`. A key indexes at
    /// most one of `sites`/`proxy_sites` (insertion rejects cross-namespace
    /// collisions), so PHP is tried first, then proxy.
    fn route_for(&self, name: &str) -> Option<Route<'_>> {
        if let Some(site) = self.sites.get(name) {
            return Some(Route::Php(site));
        }
        self.proxy_sites.get(name).map(Route::Proxy)
    }

    /// Inserts a whole-host proxy with its **default** domain set (apex only,
    /// primary = apex). A thin wrapper over [`Self::insert_proxy_with_domains`].
    pub fn insert_proxy(&mut self, proxy: ProxySite) -> Result<(), CoreError> {
        let apex = Domain::apex(proxy.name());
        self.insert_proxy_with_domains(proxy, vec![apex.clone()], apex)
    }

    /// Inserts a whole-host proxy with an explicit effective domain set and
    /// primary, mirroring [`Self::insert_with_domains`] for PHP sites. The
    /// daemon computes these (defaults ± delta) and feeds a de-conflicted set.
    ///
    /// Errors (safety nets - the daemon pre-resolves so these do not fire in
    /// production):
    /// - [`CoreError::DuplicateSite`] if the name is already taken by a site or
    ///   another proxy;
    /// - [`CoreError::DuplicateDomain`] if any domain key is already claimed. No
    ///   partial state is left on error.
    pub fn insert_proxy_with_domains(
        &mut self,
        proxy: ProxySite,
        effective: Vec<Domain>,
        primary: Domain,
    ) -> Result<(), CoreError> {
        if self.sites.contains_key(proxy.name()) || self.proxy_sites.contains_key(proxy.name()) {
            return Err(CoreError::DuplicateSite {
                name: proxy.name().to_owned(),
            });
        }
        for d in &effective {
            let index = if d.is_wildcard() {
                &self.wildcards
            } else {
                &self.exact
            };
            if index.contains_key(d.as_str()) {
                return Err(CoreError::DuplicateDomain {
                    domain: d.as_str().to_owned(),
                });
            }
        }

        let name = proxy.name().to_owned();
        for d in &effective {
            if d.is_wildcard() {
                self.wildcards.insert(d.as_str().to_owned(), name.clone());
            } else {
                self.exact.insert(d.as_str().to_owned(), name.clone());
            }
        }
        self.primaries.insert(name.clone(), primary);
        self.domains.insert(name.clone(), effective);
        self.proxy_sites.insert(name, proxy);
        Ok(())
    }

    /// Removes a whole-host proxy by name, together with its domain-index,
    /// primary and response-header entries. Errors with [`CoreError::SiteNotFound`] if missing.
    pub fn remove_proxy(&mut self, name: &str) -> Result<ProxySite, CoreError> {
        let proxy = self
            .proxy_sites
            .remove(name)
            .ok_or_else(|| CoreError::SiteNotFound {
                name: name.to_owned(),
            })?;
        if let Some(domains) = self.domains.remove(name) {
            for d in domains {
                let index = if d.is_wildcard() {
                    &mut self.wildcards
                } else {
                    &mut self.exact
                };
                if index.get(d.as_str()).is_some_and(|owner| owner == name) {
                    index.remove(d.as_str());
                }
            }
        }
        self.primaries.remove(name);
        self.response_headers.remove(name);
        Ok(proxy)
    }

    /// Iterates whole-host proxies in lexicographic name order.
    pub fn proxy_iter(&self) -> impl Iterator<Item = &ProxySite> + '_ {
        self.proxy_sites.values()
    }

    /// The path-prefix proxy rules attached to `site` (empty slice if none).
    #[must_use]
    pub fn rules_for(&self, site: &str) -> &[ProxyRule] {
        self.proxy_rules.get(site).map_or(&[], Vec::as_slice)
    }

    /// Sets (or clears, when `rules` is empty) the path-prefix proxy rules for a
    /// PHP site. Called by the daemon while building the router from config.
    pub fn set_proxy_rules(&mut self, site: &str, rules: Vec<ProxyRule>) {
        if rules.is_empty() {
            self.proxy_rules.remove(site);
        } else {
            self.proxy_rules.insert(site.to_owned(), rules);
        }
    }

    /// The path-prefix routing rules attached to `site` (empty slice if none).
    #[must_use]
    pub fn route_rules_for(&self, site: &str) -> &[RouteRule] {
        self.route_rules.get(site).map_or(&[], Vec::as_slice)
    }

    /// Sets (or clears, when `rules` is empty) the path-prefix routing rules for
    /// a PHP site. Called by the daemon while building the router from config.
    pub fn set_route_rules(&mut self, site: &str, rules: Vec<RouteRule>) {
        if rules.is_empty() {
            self.route_rules.remove(site);
        } else {
            self.route_rules.insert(site.to_owned(), rules);
        }
    }

    /// The custom response headers attached to the site or whole-host proxy
    /// `site` (empty slice if none).
    #[must_use]
    pub fn response_headers_for(&self, site: &str) -> &[ResponseHeader] {
        self.response_headers.get(site).map_or(&[], |h| h)
    }

    /// A shared handle to the custom response headers of the site or
    /// whole-host proxy `site`, or `None` when it has none. Cloning the handle is a reference-count bump, so the proxy
    /// can hold the list for a request after releasing the router lock.
    #[must_use]
    pub fn shared_response_headers(&self, site: &str) -> Option<Arc<[ResponseHeader]>> {
        self.response_headers.get(site).cloned()
    }

    /// Sets (or clears, when `headers` is empty) the custom response headers
    /// for a PHP site or whole-host proxy. Called by the daemon while building
    /// the router from config.
    pub fn set_response_headers(&mut self, site: &str, headers: Vec<ResponseHeader>) {
        if headers.is_empty() {
            self.response_headers.remove(site);
        } else {
            self.response_headers
                .insert(site.to_owned(), headers.into());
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
    use super::*;
    use crate::php::PhpVersion;
    use crate::site::SiteKind;

    fn v83() -> PhpVersion {
        PhpVersion::new(8, 3)
    }

    fn parked(name: &str) -> Site {
        Site::parked(name, format!("/srv/{name}"), v83()).unwrap()
    }

    fn dom(sub: &str) -> Domain {
        Domain::parse_subpart(sub).unwrap()
    }

    /// Insert a site with an explicit effective set (primary = first exact).
    fn insert_domains(r: &mut SiteRouter, name: &str, subs: &[&str]) {
        let effective: Vec<Domain> = subs.iter().map(|s| dom(s)).collect();
        let primary = effective
            .iter()
            .find(|d| !d.is_wildcard())
            .cloned()
            .unwrap_or_else(|| Domain::apex(name));
        r.insert_with_domains(parked(name), effective, primary)
            .unwrap();
    }

    fn router_with(tld: &str, sites: &[&str]) -> SiteRouter {
        let cfg = RouterConfig::new(tld).unwrap();
        let mut r = SiteRouter::new(cfg);
        for n in sites {
            r.insert(parked(n)).unwrap();
        }
        r
    }

    fn proxy(name: &str) -> crate::proxy::ProxySite {
        let target = crate::proxy::UpstreamTarget::from_url_str("http://127.0.0.1:8080").unwrap();
        crate::proxy::ProxySite::new(name, target).unwrap()
    }

    /// Insert a proxy with an explicit effective set (primary = first exact).
    fn insert_proxy_domains(
        r: &mut SiteRouter,
        name: &str,
        subs: &[&str],
    ) -> Result<(), CoreError> {
        let effective: Vec<Domain> = subs.iter().map(|s| dom(s)).collect();
        let primary = effective
            .iter()
            .find(|d| !d.is_wildcard())
            .cloned()
            .unwrap_or_else(|| Domain::apex(name));
        r.insert_proxy_with_domains(proxy(name), effective, primary)
    }

    /// The proxy a host routes to, panicking if it routes to PHP instead.
    fn proxy_route<'a>(r: &'a SiteRouter, host: &str) -> Option<&'a str> {
        match r.resolve_route(host) {
            Some(Route::Proxy(p)) => Some(p.name()),
            Some(Route::Php(s)) => panic!("host {host:?} routed to PHP site {}", s.name()),
            Some(Route::WebTool(t)) => panic!("host {host:?} routed to web tool {:?}", t.kind()),
            None => None,
        }
    }

    fn web_tool(sub: &str) -> WebTool {
        WebTool::new(
            WebToolKind::Adminer,
            dom(sub),
            crate::web_tool::WebToolBackend::Php {
                entry: std::path::PathBuf::from("/d/web-tools/adminer/index.php"),
                php: v83(),
            },
        )
    }

    /// What a host routes to, as `php:<name>`, `proxy:<name>`, `tool:<domain>`
    /// or `none`.
    fn route_label(r: &SiteRouter, host: &str) -> String {
        match r.resolve_route(host) {
            Some(Route::Php(s)) => format!("php:{}", s.name()),
            Some(Route::Proxy(p)) => format!("proxy:{}", p.name()),
            Some(Route::WebTool(t)) => format!("tool:{}", t.domain().as_str()),
            None => "none".to_owned(),
        }
    }

    #[test]
    fn web_tools_rank_below_every_site_and_proxy_claim() {
        type Setup = fn(&mut SiteRouter);
        let cases: &[(&str, Setup, &str, &str, &str)] = &[
            (
                "free domain",
                |_| {},
                "adminer",
                "adminer.test",
                "tool:adminer",
            ),
            (
                "site apex wins",
                |r| r.insert(parked("adminer")).unwrap(),
                "adminer",
                "adminer.test",
                "php:adminer",
            ),
            (
                "proxy wins",
                |r| r.insert_proxy(proxy("adminer")).unwrap(),
                "adminer",
                "adminer.test",
                "proxy:adminer",
            ),
            (
                "a site wildcard below the tool leaves it alone",
                |r| insert_domains(r, "shop", &["shop", "*.adminer"]),
                "adminer",
                "adminer.test",
                "tool:adminer",
            ),
            (
                "a site wildcard over a moved tool wins",
                |r| insert_domains(r, "shop", &["shop", "*.shop"]),
                "db.shop",
                "db.shop.test",
                "php:shop",
            ),
            (
                "moved tool on a free host",
                |_| {},
                "db",
                "DB.test.",
                "tool:db",
            ),
            (
                "old default host no longer routes",
                |_| {},
                "db",
                "adminer.test",
                "none",
            ),
        ];
        for (name, setup, tool_sub, host, want) in cases {
            let mut r = router_with("test", &[]);
            setup(&mut r);
            r.set_web_tools(vec![web_tool(tool_sub)]);
            assert_eq!(route_label(&r, host), *want, "{name}");
        }
    }

    #[test]
    fn web_tools_stay_out_of_site_accessors() {
        let mut r = router_with("test", &["app"]);
        r.set_web_tools(vec![web_tool("adminer")]);
        assert!(r.resolve("adminer.test").is_none());
        assert!(r.get("adminer").is_none());
        assert_eq!(r.len(), 1);
        assert_eq!(r.iter().count(), 1);
        assert_eq!(
            r.web_tool(WebToolKind::Adminer)
                .map(|t| t.domain().as_str()),
            Some("adminer")
        );
    }

    #[test]
    fn set_web_tools_replaces_the_previous_list() {
        let mut r = router_with("test", &[]);
        r.set_web_tools(vec![web_tool("adminer")]);
        r.set_web_tools(vec![web_tool("db")]);
        assert_eq!(route_label(&r, "adminer.test"), "none");
        assert_eq!(route_label(&r, "db.test"), "tool:db");
        r.set_web_tools(Vec::new());
        assert!(r.web_tool(WebToolKind::Adminer).is_none());
        assert_eq!(route_label(&r, "db.test"), "none");
    }

    #[test]
    fn resolve_route_distinguishes_php_and_proxy() {
        let mut r = router_with("test", &["app"]);
        r.insert_proxy(proxy("reverb")).unwrap();
        assert!(matches!(r.resolve_route("app.test"), Some(Route::Php(s)) if s.name() == "app"));
        assert!(
            matches!(r.resolve_route("reverb.test"), Some(Route::Proxy(p)) if p.name() == "reverb")
        );
        assert!(r.resolve("reverb.test").is_none());
        assert!(r.resolve_route("nope.test").is_none());
    }

    #[test]
    fn insert_proxy_rejects_name_and_apex_collisions() {
        let mut r = router_with("test", &["app"]);
        assert!(matches!(
            r.insert_proxy(proxy("app")),
            Err(CoreError::DuplicateSite { .. })
        ));
        r.insert_proxy(proxy("reverb")).unwrap();
        assert!(matches!(
            r.insert_proxy(proxy("reverb")),
            Err(CoreError::DuplicateSite { .. })
        ));
    }

    #[test]
    fn remove_proxy_clears_apex_index() {
        let mut r = router_with("test", &[]);
        r.insert_proxy(proxy("reverb")).unwrap();
        assert!(r.resolve_route("reverb.test").is_some());
        let removed = r.remove_proxy("reverb").unwrap();
        assert_eq!(removed.name(), "reverb");
        assert!(r.resolve_route("reverb.test").is_none());
        r.insert_proxy(proxy("reverb")).unwrap();
        assert!(matches!(
            r.remove_proxy("missing"),
            Err(CoreError::SiteNotFound { .. })
        ));
    }

    /// A proxy with an explicit effective set answers every domain in it,
    /// through both indices, and never as a PHP site.
    #[test]
    fn proxy_with_domains_routes_exact_and_wildcard() {
        let mut r = router_with("test", &[]);
        insert_proxy_domains(
            &mut r,
            "account-dev",
            &["account-dev", "custom-domain", "*.account-dev"],
        )
        .unwrap();

        let cases: &[(&str, Option<&str>)] = &[
            ("account-dev.test", Some("account-dev")),
            ("custom-domain.test", Some("account-dev")),
            ("api.account-dev.test", Some("account-dev")),
            ("x.y.account-dev.test", None),
            ("other.test", None),
        ];
        for (host, want) in cases {
            assert_eq!(proxy_route(&r, host), *want, "host {host:?}");
            assert!(r.resolve(host).is_none(), "host {host:?}");
        }
    }

    #[test]
    fn exact_site_domain_beats_proxy_wildcard() {
        let mut r = router_with("test", &[]);
        insert_proxy_domains(&mut r, "account-dev", &["account-dev", "*.account-dev"]).unwrap();
        insert_domains(&mut r, "api", &["api", "api.account-dev"]);
        assert_eq!(
            r.resolve("api.account-dev.test").map(Site::name),
            Some("api")
        );
        assert_eq!(proxy_route(&r, "x.account-dev.test"), Some("account-dev"));
    }

    #[test]
    fn remove_proxy_clears_every_domain_key() {
        let mut r = router_with("test", &[]);
        insert_proxy_domains(
            &mut r,
            "account-dev",
            &["account-dev", "custom-domain", "*.account-dev"],
        )
        .unwrap();
        assert_eq!(r.primary_domain("account-dev"), Some(&dom("account-dev")));
        assert!(r.proxy("account-dev").is_some());
        assert!(r.proxy("never-inserted").is_none());

        let removed = r.remove_proxy("account-dev").unwrap();
        assert_eq!(removed.name(), "account-dev");
        assert!(r.proxy("account-dev").is_none());
        for host in [
            "account-dev.test",
            "custom-domain.test",
            "api.account-dev.test",
        ] {
            assert!(r.resolve_route(host).is_none(), "host {host:?}");
        }
        assert_eq!(r.primary_domain("account-dev"), None);
        assert_eq!(r.effective_domains("account-dev"), None);

        insert_domains(&mut r, "custom-domain", &["custom-domain"]);
        assert_eq!(
            r.resolve("custom-domain.test").map(Site::name),
            Some("custom-domain")
        );
    }

    /// Sites and proxies share one index space, so each insert path rejects a
    /// key (or name) the other namespace already holds, leaving no partial state.
    #[test]
    fn insert_rejects_cross_namespace_claims() {
        let mut r = router_with("test", &[]);
        insert_proxy_domains(&mut r, "reverb", &["reverb", "shared", "*.reverb"]).unwrap();

        match r.insert_with_domains(
            parked("blog"),
            vec![dom("blog"), dom("shared")],
            dom("blog"),
        ) {
            Err(CoreError::DuplicateDomain { domain }) => assert_eq!(domain, "shared"),
            other => panic!("expected DuplicateDomain, got {other:?}"),
        }
        assert!(r.get("blog").is_none());
        assert_eq!(proxy_route(&r, "shared.test"), Some("reverb"));

        match r.insert_with_domains(
            parked("wild"),
            vec![dom("wild"), dom("*.reverb")],
            dom("wild"),
        ) {
            Err(CoreError::DuplicateDomain { domain }) => assert_eq!(domain, "*.reverb"),
            other => panic!("expected DuplicateDomain, got {other:?}"),
        }

        insert_domains(&mut r, "shop", &["shop", "corp"]);
        match insert_proxy_domains(&mut r, "other", &["other", "corp"]) {
            Err(CoreError::DuplicateDomain { domain }) => assert_eq!(domain, "corp"),
            other => panic!("expected DuplicateDomain, got {other:?}"),
        }
        assert!(r.resolve_route("other.test").is_none());

        match insert_proxy_domains(&mut r, "shop", &["shop-alias"]) {
            Err(CoreError::DuplicateSite { name }) => assert_eq!(name, "shop"),
            other => panic!("expected DuplicateSite, got {other:?}"),
        }
    }

    #[test]
    fn domain_owner_reports_proxy_name() {
        let mut r = router_with("test", &[]);
        insert_proxy_domains(&mut r, "reverb", &["reverb", "custom-domain", "*.reverb"]).unwrap();
        assert_eq!(r.domain_owner(&dom("custom-domain")), Some("reverb"));
        assert_eq!(r.domain_owner(&dom("*.reverb")), Some("reverb"));
        assert_eq!(r.domain_owner(&dom("reverb")), Some("reverb"));
        assert_eq!(r.domain_owner(&dom("nobody")), None);
    }

    #[test]
    fn dotted_proxy_name_routes_its_apex() {
        let mut r = router_with("test", &["account"]);
        r.insert_proxy(proxy("api.account")).unwrap();
        assert_eq!(proxy_route(&r, "api.account.test"), Some("api.account"));
        assert_eq!(r.resolve("account.test").map(Site::name), Some("account"));
        assert_eq!(
            r.effective_domains("api.account"),
            Some(&[dom("api.account")][..])
        );
        r.remove_proxy("api.account").unwrap();
        assert!(r.resolve_route("api.account.test").is_none());
    }

    #[test]
    fn proxy_rules_set_get_and_clear() {
        let mut r = router_with("test", &["app"]);
        assert!(r.rules_for("app").is_empty());
        let target = crate::proxy::UpstreamTarget::from_url_str("http://127.0.0.1:8080").unwrap();
        let rule = crate::proxy::ProxyRule::new("/ws", target).unwrap();
        r.set_proxy_rules("app", vec![rule]);
        assert_eq!(r.rules_for("app").len(), 1);
        assert_eq!(r.rules_for("app")[0].prefix(), "/ws");
        r.set_proxy_rules("app", vec![]);
        assert!(r.rules_for("app").is_empty());
    }

    #[test]
    fn route_rules_set_get_and_clear() {
        let mut r = router_with("test", &["app"]);
        assert!(r.route_rules_for("app").is_empty());
        let rule = crate::route_rule::RouteRule::new("/api", "api/index.php").unwrap();
        r.set_route_rules("app", vec![rule]);
        assert_eq!(r.route_rules_for("app").len(), 1);
        assert_eq!(r.route_rules_for("app")[0].target(), "api/index.php");
        r.set_route_rules("app", vec![]);
        assert!(r.route_rules_for("app").is_empty());
    }

    #[test]
    fn removing_a_site_clears_its_route_rules() {
        let mut r = router_with("test", &["app"]);
        let rule = crate::route_rule::RouteRule::new("/api", "api/index.php").unwrap();
        r.set_route_rules("app", vec![rule]);
        r.remove("app").unwrap();
        assert!(r.route_rules_for("app").is_empty());
    }

    #[test]
    fn response_headers_set_get_and_clear() {
        let mut r = router_with("test", &["app"]);
        assert!(r.response_headers_for("app").is_empty());
        assert!(r.shared_response_headers("app").is_none());
        let header = ResponseHeader::new("Access-Control-Allow-Origin", "*").unwrap();
        r.set_response_headers("app", vec![header]);
        assert_eq!(r.response_headers_for("app").len(), 1);
        assert_eq!(r.response_headers_for("app")[0].value(), "*");
        let shared = r.shared_response_headers("app").unwrap();
        assert_eq!(&*shared, r.response_headers_for("app"));
        r.set_response_headers("app", vec![]);
        assert!(r.response_headers_for("app").is_empty());
        assert!(r.shared_response_headers("app").is_none());
    }

    #[test]
    fn removing_a_proxy_clears_its_response_headers() {
        let mut r = SiteRouter::new(RouterConfig::new("test").unwrap());
        r.insert_proxy(proxy("reverb")).unwrap();
        let header = ResponseHeader::new("Access-Control-Allow-Origin", "*").unwrap();
        r.set_response_headers("reverb", vec![header]);
        assert!(r.shared_response_headers("reverb").is_some());
        r.remove_proxy("reverb").unwrap();
        assert!(r.response_headers_for("reverb").is_empty());
    }

    #[test]
    fn removing_a_site_clears_its_response_headers() {
        let mut r = router_with("test", &["app"]);
        let header = ResponseHeader::new("Access-Control-Allow-Origin", "*").unwrap();
        r.set_response_headers("app", vec![header]);
        r.remove("app").unwrap();
        assert!(r.response_headers_for("app").is_empty());
    }

    /// Default (apex-only) resolution: exact apex resolves, subdomains do not.
    #[test]
    fn resolve_apex_only_default() {
        let r = router_with("test", &["foo", "api-foo"]);
        let cases: &[(&str, Option<&str>)] = &[
            ("foo.test", Some("foo")),
            ("foo.test:8443", Some("foo")),
            ("foo.test.", Some("foo")),
            ("FOO.TEST", Some("foo")),
            ("api-foo.test", Some("api-foo")),
            ("api.foo.test", None), // NO implicit catch-all
            ("a.b.foo.test", None), // NO implicit catch-all
            ("bar.test", None),
            ("test", None),
            ("test.", None),
            ("", None),
            ("föö.test", None),
            ("foo.example", None),
            ("foo.notthetest", None),
            ("foo..test", None),
            ("[::1]", None),
        ];
        for (host, want) in cases {
            assert_eq!(r.resolve(host).map(Site::name), *want, "host {host:?}");
        }
    }

    /// Single-label wildcard: `*.foo` matches one label, not deeper; exact wins.
    #[test]
    fn resolve_wildcard_single_label_and_precedence() {
        let cfg = RouterConfig::new("test").unwrap();
        let mut r = SiteRouter::new(cfg);
        insert_domains(&mut r, "foo", &["foo"]); // apex A
        insert_domains(&mut r, "wild", &["wild", "*.foo"]); // wildcard site B
        insert_domains(&mut r, "api", &["api", "api.foo"]); // exact carve-out C

        let cases: &[(&str, Option<&str>)] = &[
            ("foo.test", Some("foo")),      // exact apex A
            ("xyz.foo.test", Some("wild")), // wildcard *.foo -> B
            ("api.foo.test", Some("api")),  // exact beats wildcard -> C
            ("x.api.foo.test", None),       // single-label: *.foo does NOT match 2 labels
            ("wild.test", Some("wild")),
            ("api.test", Some("api")),
        ];
        for (host, want) in cases {
            assert_eq!(r.resolve(host).map(Site::name), *want, "host {host:?}");
        }
    }

    /// Nested wildcard resolves its own level; `foo.test` and `*.foo.test` are
    /// independent sites (the user's core requirement).
    #[test]
    fn resolve_nested_wildcard_and_independent_sites() {
        let cfg = RouterConfig::new("test").unwrap();
        let mut r = SiteRouter::new(cfg);
        insert_domains(&mut r, "a", &["foo"]); // foo.test -> A
        insert_domains(&mut r, "b", &["b", "*.foo"]); // *.foo.test -> B
        insert_domains(&mut r, "c", &["c", "*.api.foo"]); // *.api.foo.test -> C

        assert_eq!(r.resolve("foo.test").map(Site::name), Some("a"));
        assert_eq!(r.resolve("x.foo.test").map(Site::name), Some("b"));
        assert_eq!(r.resolve("x.api.foo.test").map(Site::name), Some("c"));
        // api.foo.test: exact? no. wildcard *.foo -> B (one label `api`).
        assert_eq!(r.resolve("api.foo.test").map(Site::name), Some("b"));
    }

    #[test]
    fn multi_label_tld_resolution() {
        let cfg = RouterConfig::new("dev.local").unwrap();
        let mut r = SiteRouter::new(cfg);
        insert_domains(&mut r, "foo", &["foo", "*.foo"]);
        assert_eq!(r.resolve("foo.dev.local").map(Site::name), Some("foo"));
        assert_eq!(r.resolve("api.foo.dev.local").map(Site::name), Some("foo"));
        assert_eq!(r.resolve("a.b.foo.dev.local").map(Site::name), None);
    }

    #[test]
    fn insert_rejects_duplicate_name() {
        let mut r = SiteRouter::new(RouterConfig::default());
        r.insert(parked("foo")).unwrap();
        let dup = Site::parked("FOO", "/srv/foo", v83()).unwrap();
        match r.insert(dup) {
            Err(CoreError::DuplicateSite { name }) => assert_eq!(name, "foo"),
            other => panic!("expected DuplicateSite, got {other:?}"),
        }
    }

    #[test]
    fn insert_rejects_duplicate_domain() {
        let cfg = RouterConfig::new("test").unwrap();
        let mut r = SiteRouter::new(cfg);
        insert_domains(&mut r, "a", &["a", "shared"]);
        // A different site claiming the same exact domain collides.
        let effective = vec![dom("b"), dom("shared")];
        match r.insert_with_domains(parked("b"), effective, dom("b")) {
            Err(CoreError::DuplicateDomain { domain }) => assert_eq!(domain, "shared"),
            other => panic!("expected DuplicateDomain, got {other:?}"),
        }
        // ... and no partial state was left: `b` is absent, `shared` still -> a.
        assert!(r.get("b").is_none());
        assert_eq!(r.resolve("shared.test").map(Site::name), Some("a"));
    }

    #[test]
    fn exact_and_wildcard_same_base_coexist() {
        // foo (exact) and *.foo (wildcard) on different sites: no collision.
        let cfg = RouterConfig::new("test").unwrap();
        let mut r = SiteRouter::new(cfg);
        insert_domains(&mut r, "a", &["foo"]);
        insert_domains(&mut r, "b", &["b", "*.foo"]);
        assert_eq!(r.resolve("foo.test").map(Site::name), Some("a"));
        assert_eq!(r.resolve("x.foo.test").map(Site::name), Some("b"));
    }

    #[test]
    fn remove_clears_domain_indices() {
        let cfg = RouterConfig::new("test").unwrap();
        let mut r = SiteRouter::new(cfg);
        insert_domains(&mut r, "foo", &["foo", "corp", "*.foo"]);
        assert_eq!(r.resolve("corp.test").map(Site::name), Some("foo"));
        let removed = r.remove("foo").unwrap();
        assert_eq!(removed.name(), "foo");
        assert!(r.is_empty());
        assert_eq!(r.resolve("corp.test"), None);
        assert_eq!(r.resolve("x.foo.test"), None);
        // The freed key can be re-claimed by a new site.
        insert_domains(&mut r, "corp", &["corp"]);
        assert_eq!(r.resolve("corp.test").map(Site::name), Some("corp"));
    }

    #[test]
    fn remove_errors_when_missing() {
        let mut r = SiteRouter::new(RouterConfig::default());
        match r.remove("nope") {
            Err(CoreError::SiteNotFound { name }) => assert_eq!(name, "nope"),
            other => panic!("expected SiteNotFound, got {other:?}"),
        }
    }

    #[test]
    fn primary_and_effective_accessors() {
        let cfg = RouterConfig::new("test").unwrap();
        let mut r = SiteRouter::new(cfg);
        r.insert_with_domains(parked("foo"), vec![dom("corp"), dom("*.foo")], dom("corp"))
            .unwrap();
        assert_eq!(r.primary_domain("foo"), Some(&dom("corp")));
        assert_eq!(
            r.effective_domains("foo"),
            Some(&[dom("corp"), dom("*.foo")][..])
        );
        assert_eq!(r.primary_domain("missing"), None);
    }

    #[test]
    fn apex_shadowed_by_reports_claimant() {
        let cfg = RouterConfig::new("test").unwrap();
        let mut r = SiteRouter::new(cfg);
        // shop explicitly claims exact `blog`; site blog's apex was dropped.
        insert_domains(&mut r, "shop", &["shop", "blog"]);
        insert_domains(&mut r, "blog", &["*.blog"]); // apex suppressed -> only wildcard... but normalization is a daemon concern; here we feed it directly
        assert_eq!(r.apex_shadowed_by("blog"), Some("shop"));
        assert_eq!(r.apex_shadowed_by("shop"), None);
    }

    #[test]
    fn get_mut_allows_field_update_without_rename() {
        let cfg = RouterConfig::new("test").unwrap();
        let mut r = SiteRouter::new(cfg);
        insert_domains(&mut r, "foo", &["foo", "*.foo"]);
        r.get_mut("foo").unwrap().set_php(PhpVersion::new(8, 4));
        assert_eq!(r.get("foo").unwrap().php(), PhpVersion::new(8, 4));
        assert_eq!(r.resolve("foo.test").map(Site::name), Some("foo"));
        assert_eq!(r.resolve("x.foo.test").map(Site::name), Some("foo"));
    }

    #[test]
    fn iter_yields_sites_in_name_order() {
        let r = router_with("test", &["charlie", "alpha", "bravo"]);
        let names: Vec<&str> = r.iter().map(Site::name).collect();
        assert_eq!(names, vec!["alpha", "bravo", "charlie"]);
    }

    #[test]
    fn from_sites_returns_first_duplicate_name_in_error() {
        let res = SiteRouter::from_sites(
            RouterConfig::default(),
            [parked("a"), parked("b"), parked("a"), parked("c")],
        );
        match res {
            Err(CoreError::DuplicateSite { name }) => assert_eq!(name, "a"),
            other => panic!("expected DuplicateSite, got {other:?}"),
        }
    }

    #[test]
    fn linked_and_parked_route_alike() {
        let cfg = RouterConfig::default();
        let mut r = SiteRouter::new(cfg);
        r.insert(Site::linked("foo", "/srv/foo", v83()).unwrap())
            .unwrap();
        assert_eq!(
            r.resolve("foo.test").map(Site::kind),
            Some(SiteKind::Linked)
        );
    }

    #[test]
    fn new_creates_empty_router() {
        let r = SiteRouter::new(RouterConfig::default());
        assert_eq!(r.len(), 0);
        assert!(r.is_empty());
    }

    #[test]
    fn routerconfig_new_validates() {
        assert!(RouterConfig::new("").is_err());
        assert!(RouterConfig::new("..").is_err());
        assert!(RouterConfig::new("test").is_ok());
    }

    #[test]
    fn routerconfig_default_is_test() {
        assert_eq!(RouterConfig::default().tld(), "test");
    }

    #[test]
    fn routerconfig_with_tld_caches_dotted_tld() {
        let cfg = RouterConfig::with_tld(Tld::default());
        assert_eq!(cfg.dotted_tld(), ".test");
        let cfg2 = RouterConfig::with_tld(Tld::new("dev.local").unwrap());
        assert_eq!(cfg2.dotted_tld(), ".dev.local");
    }

    #[test]
    fn routerconfig_serde_round_trip_toml() {
        let cfg = RouterConfig::default();
        let s = toml::to_string(&cfg).unwrap();
        assert!(s.contains("tld = \"test\""), "got: {s}");
        let back: RouterConfig = toml::from_str(&s).unwrap();
        assert_eq!(back, cfg);
    }

    #[test]
    fn routerconfig_serialize_omits_dotted_tld() {
        let json = serde_json::to_string(&RouterConfig::default()).unwrap();
        assert_eq!(json, r#"{"tld":"test"}"#);
    }

    #[test]
    fn routerconfig_deserialize_rejects_unknown_field() {
        let res: Result<RouterConfig, _> = toml::from_str("tld = \"test\"\nextra = \"x\"");
        assert!(res.is_err(), "expected unknown-field rejection");
    }
}
