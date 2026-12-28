//! Pure diagnosis and fix-planning for `yerd doctor`.
//!
//! This crate is runtime-free and does no I/O: [`diagnose`] turns a
//! [`StatusReport`] into a list of [`Diagnosis`] findings, and
//! [`plan_auto_fixes`] returns the safe, unprivileged [`FixAction`]s the daemon
//! may apply automatically. The daemon performs the actual I/O (status assembly,
//! restarting pools) and re-runs [`diagnose`] afterwards to compute what still
//! needs manual attention.
//!
//! ## Why `plan_auto_fixes(&StatusReport)` and not `auto_fix(&Diagnosis)`
//!
//! A wire [`Diagnosis`] carries only strings, so it cannot hand back the typed
//! [`yerd_core::PhpVersion`] a [`FixAction::RestartFpm`] needs. Planning fixes
//! from the typed report instead keeps the action list precise.

#![forbid(unsafe_code)]

use std::net::IpAddr;

use yerd_core::service_directives;
use yerd_core::{Language, PhpVersion};
use yerd_i18n::tr;
use yerd_ipc::{
    BrowserTrust, Diagnosis, DiagnosisCode, PoolRunState, ServiceRunState, Severity, StatusReport,
};

/// Ports below this are privileged (need elevation to bind).
const PRIVILEGED_PORT_CEILING: u16 = 1024;

/// A safe, fast, unprivileged fix the daemon may apply automatically.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FixAction {
    /// Restart the FPM pool for this PHP version.
    RestartFpm(PhpVersion),
    /// Rebuild the managed PHP CA bundle (`{data}/cacert.pem`) so the bundled
    /// PHP trusts the Yerd CA again. Unprivileged: writes only a user-owned file.
    RebuildPhpCaBundle,
    /// Drop a single-instance engine's leftover config entry (its wire id) so
    /// Add Service accepts the engine again. Unprivileged, and keeps all data:
    /// the datadir, credentials and logs stay.
    ClearStaleServiceEntry(String),
}

/// Run every check against `report` and return the findings.
///
/// `path_needs_setup` is an environment probe the daemon supplies (it can't be
/// read from the report): `Some(true)` when a dev tool is installed but Yerd's
/// `{data}/bin` isn't on the user's PATH, `Some(false)` when it's fine, `None`
/// when undeterminable.
///
/// `local_override_files` is the same kind of daemon-supplied input in file
/// form: one `(service_id, path, content)` per override-capable service whose
/// hand-edited `50-local.<ext>` exists. The daemon reads them because this crate
/// does no I/O; see [`service_override_findings`].
///
/// `outbound_proxy` is a third daemon-supplied side channel: the outbound
/// proxy's reachability and PAC state, which are not on the IPC wire. `None`
/// skips the outbound-proxy checks; see [`outbound_proxy_findings`].
///
/// Findings are emitted in a stable order. When no `Warn`/`Fail` finding is
/// produced, a single [`DiagnosisCode::AllGood`] `Ok` finding is appended so the
/// caller always has something to show. `Option<bool>` probes that are `None`
/// ("couldn't determine") emit no finding, never a false-alarm warning.
#[must_use]
pub fn diagnose(
    report: &StatusReport,
    path_needs_setup: Option<bool>,
    local_override_files: &[(String, String, String)],
    outbound_proxy: Option<&OutboundProxyProbe>,
) -> Vec<Diagnosis> {
    let lang = report.lang();
    let mut out = Vec::new();

    out.extend(port_findings(report));
    out.extend(legacy_redirect_finding(report));
    out.extend(trust_findings(report));
    out.extend(php_state_findings(report));
    out.extend(service_findings(report));
    out.extend(stale_service_findings(report));
    out.extend(service_override_findings(lang, local_override_files));
    out.extend(php_update_findings(report));
    out.extend(resolver_backup_finding(report));
    out.extend(symlink_protection_finding(report));
    out.extend(no_sites_finding(report));
    out.extend(shadow_findings(report));
    out.extend(
        outbound_proxy
            .map(|probe| outbound_proxy_findings(lang, probe))
            .unwrap_or_default(),
    );

    if path_needs_setup == Some(true) {
        out.push(warn(
            DiagnosisCode::BinDirNotOnPath,
            tr!(lang, "doctor-bin-not-on-path-title"),
            tr!(lang, "doctor-bin-not-on-path-detail"),
            "yerd path install",
        ));
    }

    if !out
        .iter()
        .any(|d| matches!(d.severity, Severity::Warn | Severity::Fail))
    {
        out.push(Diagnosis {
            code: DiagnosisCode::AllGood,
            severity: Severity::Ok,
            title: tr!(lang, "doctor-all-good-title"),
            detail: tr!(lang, "doctor-all-good-detail"),
            remedy: None,
        });
    }

    out
}

/// The daemon's outbound-proxy probe results for [`diagnose`]. Doctor-local:
/// it is never sent over IPC.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutboundProxyProbe {
    /// Pre-redacted label naming the proxy and its source, such as
    /// `http://u:***@proxy:8080 (macOS System Settings)`.
    pub proxy: Option<String>,
    /// Whether a TCP connection to the proxy succeeded; `None` when no proxy
    /// resolved or the probe did not run.
    pub reachable: Option<bool>,
    /// System mode found a PAC script or WPAD and no static proxy.
    pub pac_unsupported: bool,
}

/// Outbound-proxy findings: an unreachable proxy, and a PAC/WPAD setup Yerd
/// cannot evaluate.
fn outbound_proxy_findings(lang: Language, probe: &OutboundProxyProbe) -> Vec<Diagnosis> {
    let mut out = Vec::new();
    if probe.reachable == Some(false) {
        let proxy = probe
            .proxy
            .clone()
            .unwrap_or_else(|| tr!(lang, "doctor-proxy-unreachable-default"));
        out.push(warn(
            DiagnosisCode::OutboundProxyUnreachable,
            tr!(lang, "doctor-proxy-unreachable-title"),
            tr!(lang, "doctor-proxy-unreachable-detail", proxy = proxy),
            "yerd network proxy test",
        ));
    }
    if probe.pac_unsupported {
        out.push(warn(
            DiagnosisCode::OutboundProxyPacUnsupported,
            tr!(lang, "doctor-proxy-pac-title"),
            tr!(lang, "doctor-proxy-pac-detail"),
            "yerd network proxy set http://127.0.0.1:3128",
        ));
    }
    out
}

/// The daemon's TLD-resolution probe results for [`tld_findings`].
/// Doctor-local: it is never sent over IPC.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TldResolutionProbe {
    /// The scan for Yerd-owned resolver files on disk.
    pub resolvers: ResolverScan,
    /// What the probe name under the configured TLD resolved to through the
    /// system resolver.
    pub lookup: ProbeLookup,
    /// Addresses that count as "this machine" for the probe name.
    pub expected: Vec<IpAddr>,
}

/// The outcome of the scan for Yerd-owned resolver files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ResolverScan {
    /// `(tld, path)` for every Yerd-owned resolver file on disk, whatever
    /// address it points at.
    Listed(Vec<(String, String)>),
    /// The scan failed, even partly, so nothing is known about stale files
    /// and no stale-resolver finding is raised.
    #[default]
    Failed,
}

/// The outcome of the system lookup of the probe name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ProbeLookup {
    /// The name resolved to these addresses.
    Resolved(Vec<IpAddr>),
    /// The lookup completed without an address.
    Failed,
    /// No answer is known: the lookup was skipped, timed out, or an earlier
    /// one is still stuck. No finding is raised.
    #[default]
    Unknown,
}

/// Whether the probe-name lookup can change [`tld_findings`]: only while the
/// configured TLD's resolver is installed, points at Yerd and the DNS
/// responder is bound. The daemon skips the lookup otherwise.
#[must_use]
pub fn tld_lookup_needed(report: &StatusReport) -> bool {
    report.resolver_installed == Some(true)
        && report.resolver_points_to.is_none()
        && report.dns_unbound.is_none()
}

/// TLD-resolution findings the daemon appends to [`diagnose`]'s output: one
/// [`DiagnosisCode::StaleResolver`] per Yerd resolver left for another TLD
/// (none when the scan failed), and [`DiagnosisCode::TldNotResolving`] when
/// the configured TLD's resolver looks right but the probe name still does not
/// reach this machine.
#[must_use]
pub fn tld_findings(report: &StatusReport, probe: &TldResolutionProbe) -> Vec<Diagnosis> {
    let mut out = match &probe.resolvers {
        ResolverScan::Listed(resolvers) => stale_resolver_findings(report, resolvers),
        ResolverScan::Failed => Vec::new(),
    };
    let reaches_yerd = match &probe.lookup {
        ProbeLookup::Resolved(ips) => Some(ips.iter().any(|ip| probe.expected.contains(ip))),
        ProbeLookup::Failed => Some(false),
        ProbeLookup::Unknown => None,
    };
    if tld_lookup_needed(report) && reaches_yerd == Some(false) {
        let lang = report.lang();
        let host = format!("{}.{}", PROBE_LABEL, report.tld.as_str());
        out.push(warn(
            DiagnosisCode::TldNotResolving,
            tr!(lang, "doctor-tld-not-resolving-title"),
            tld_not_resolving_detail(lang, &host, report.tld.as_str()),
            tld_not_resolving_remedy(),
        ));
    }
    out
}

/// One [`DiagnosisCode::StaleResolver`] per listed resolver for a TLD other
/// than the configured one.
fn stale_resolver_findings(
    report: &StatusReport,
    resolvers: &[(String, String)],
) -> Vec<Diagnosis> {
    let lang = report.lang();
    let keep_nm_switch = resolvers
        .iter()
        .any(|(tld, path)| tld.as_str() == report.tld.as_str() && path.starts_with(NM_DNSMASQ_DIR));
    resolvers
        .iter()
        .filter(|(tld, _)| tld.as_str() != report.tld.as_str())
        .map(|(tld, path)| {
            warn(
                DiagnosisCode::StaleResolver,
                tr!(lang, "doctor-stale-resolver-title", tld = tld.as_str()),
                tr!(
                    lang,
                    "doctor-stale-resolver-detail",
                    tld = tld.as_str(),
                    path = path.as_str(),
                    current = report.tld.as_str()
                ),
                stale_resolver_remedy(path, keep_nm_switch),
            )
        })
        .collect()
}

/// Probe label queried under the configured TLD; matches the label the
/// resolver install postcondition uses.
const PROBE_LABEL: &str = "yerd-resolver-probe";

/// systemd-resolved drop-in directory; files here need a resolved reload.
const RESOLVED_DROP_IN_DIR: &str = "/etc/systemd/resolved.conf.d/";

/// `NetworkManager` dnsmasq directory; files here need an NM DNS reload.
const NM_DNSMASQ_DIR: &str = "/etc/NetworkManager/dnsmasq.d/";

/// The shared `NetworkManager` switch that turns on its dnsmasq plugin for
/// every Yerd TLD file in [`NM_DNSMASQ_DIR`].
const NM_SWITCH_PATH: &str = "/etc/NetworkManager/conf.d/yerd-dnsmasq.conf";

/// Manual removal command for a stale resolver, chosen from where the file
/// lives so the matching service reloads (an `/etc/resolver` file needs none).
///
/// The helper keeps the shared `NetworkManager` switch while any Yerd TLD file
/// remains in `dnsmasq.d`, so a stale file would otherwise hold it forever.
/// Unless the configured TLD still routes through that directory
/// (`keep_nm_switch`), the remedy removes the switch too; `rm -f` keeps it
/// idempotent across several stale files.
fn stale_resolver_remedy(path: &str, keep_nm_switch: bool) -> String {
    if path.starts_with(RESOLVED_DROP_IN_DIR) {
        format!("sudo rm {path} && sudo systemctl reload-or-restart systemd-resolved")
    } else if path.starts_with(NM_DNSMASQ_DIR) && keep_nm_switch {
        format!("sudo rm {path} && sudo nmcli general reload conf,dns-full")
    } else if path.starts_with(NM_DNSMASQ_DIR) {
        format!("sudo rm -f {path} {NM_SWITCH_PATH} && sudo nmcli general reload conf,dns-full")
    } else {
        format!("sudo rm {path}")
    }
}

/// Detail for the TLD-not-resolving warning. The resolver file already points
/// at Yerd, so reinstalling it changes nothing: on macOS the usual causes are a
/// cached negative answer or a VPN/DNS profile, elsewhere a system resolver
/// that bypasses systemd-resolved or `NetworkManager`'s dnsmasq.
fn tld_not_resolving_detail(lang: Language, host: &str, tld: &str) -> String {
    if cfg!(target_os = "macos") {
        tr!(
            lang,
            "doctor-tld-not-resolving-detail-macos",
            host = host,
            tld = tld
        )
    } else {
        tr!(
            lang,
            "doctor-tld-not-resolving-detail-other",
            host = host,
            tld = tld
        )
    }
}

/// Remedy for the TLD-not-resolving warning: flush the macOS DNS cache, or
/// show which nameserver the system resolver uses elsewhere.
fn tld_not_resolving_remedy() -> &'static str {
    if cfg!(target_os = "macos") {
        "sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder"
    } else {
        "cat /etc/resolv.conf"
    }
}

/// CA-trust and resolver findings (each skipped when its probe is `None`).
/// A resolver aimed somewhere other than Yerd is reported instead of the plain
/// missing-resolver finding: a foreign file (Valet, Herd) or one left by an
/// older Yerd can route the TLD to another address, which reads as not
/// installed but needs a different fix.
fn trust_findings(report: &StatusReport) -> Vec<Diagnosis> {
    let lang = report.lang();
    let mut out = Vec::new();
    if report.ca.trusted_system == Some(false) {
        out.push(warn(
            DiagnosisCode::CaNotTrusted,
            tr!(lang, "doctor-ca-not-trusted-title"),
            tr!(lang, "doctor-ca-not-trusted-detail"),
            "sudo yerd elevate trust",
        ));
    }
    match report.ca.browser_trust {
        Some(BrowserTrust::Untrusted) => out.push(warn(
            DiagnosisCode::CaNotTrustedByBrowsers,
            tr!(lang, "doctor-browser-untrusted-title"),
            browser_untrusted_detail(lang, report.tld.as_str()),
            "yerd elevate trust",
        )),
        Some(BrowserTrust::ToolMissing) => out.push(warn(
            DiagnosisCode::CaNotTrustedByBrowsers,
            tr!(lang, "doctor-certutil-missing-title"),
            certutil_missing_detail(lang),
            "yerd elevate trust",
        )),
        _ => {}
    }
    if report.ca.php_trusts_ca == Some(false) {
        out.push(warn(
            DiagnosisCode::PhpCaNotTrusted,
            tr!(lang, "doctor-php-ca-title"),
            tr!(lang, "doctor-php-ca-detail", tld = report.tld.as_str()),
            "yerd doctor fix",
        ));
    }
    if let Some(actual) = &report.resolver_points_to {
        out.push(warn(
            DiagnosisCode::ResolverPointsElsewhere,
            tr!(lang, "doctor-resolver-elsewhere-title"),
            tr!(
                lang,
                "doctor-resolver-elsewhere-detail",
                tld = report.tld.as_str(),
                actual = actual.as_str(),
                addr = report.dns_addr.to_string()
            ),
            "sudo yerd elevate resolver",
        ));
    } else if report.resolver_installed == Some(false) {
        out.push(warn(
            DiagnosisCode::ResolverNotInstalled,
            tr!(lang, "doctor-resolver-missing-title"),
            tr!(
                lang,
                "doctor-resolver-missing-detail",
                tld = report.tld.as_str(),
                addr = report.dns_addr.to_string()
            ),
            "sudo yerd elevate resolver",
        ));
    }
    out
}

/// Detail for the browsers-don't-trust-the-CA warning. On macOS only Firefox
/// keeps its own NSS store; Chromium-family browsers there read the system
/// keychain, so naming them would send users looking for a problem they do not
/// have. Elsewhere all three keep separate stores.
fn browser_untrusted_detail(lang: Language, tld: &str) -> String {
    if cfg!(target_os = "macos") {
        tr!(lang, "doctor-browser-untrusted-detail-macos", tld = tld)
    } else {
        tr!(lang, "doctor-browser-untrusted-detail-other", tld = tld)
    }
}

/// Detail for the certutil-missing warning, leading with the install hint that
/// actually applies to the host: Homebrew or `MacPorts` on macOS, the distro
/// packages elsewhere.
fn certutil_missing_detail(lang: Language) -> String {
    if cfg!(target_os = "macos") {
        tr!(lang, "doctor-certutil-missing-detail-macos")
    } else {
        tr!(lang, "doctor-certutil-missing-detail-other")
    }
}

/// PHP install-state findings: a missing install (which suppresses the
/// default-not-installed finding), then one finding per failed FPM pool.
fn php_state_findings(report: &StatusReport) -> Vec<Diagnosis> {
    let lang = report.lang();
    let mut out = Vec::new();
    if report.php.is_empty() {
        out.push(fail(
            DiagnosisCode::NoPhpInstalled,
            tr!(lang, "doctor-no-php-title"),
            tr!(lang, "doctor-no-php-detail"),
            Some(format!("yerd install php {}", report.default_php)),
        ));
    } else if !report.php.iter().any(|p| p.version == report.default_php) {
        out.push(fail(
            DiagnosisCode::DefaultPhpNotInstalled,
            tr!(lang, "doctor-default-php-missing-title"),
            tr!(
                lang,
                "doctor-default-php-missing-detail",
                version = report.default_php.to_string()
            ),
            Some(format!("yerd install php {}", report.default_php)),
        ));
    }
    for pool in &report.php {
        if pool.state == PoolRunState::Failed {
            let version = pool.version.to_string();
            out.push(fail(
                DiagnosisCode::FpmPoolFailed,
                tr!(lang, "doctor-fpm-failed-title"),
                tr!(lang, "doctor-fpm-failed-detail", version = version.as_str()),
                Some(tr!(lang, "doctor-fpm-failed-remedy", version = version)),
            ));
        }
    }
    out
}

/// One finding per failed database/cache service.
fn service_findings(report: &StatusReport) -> Vec<Diagnosis> {
    let lang = report.lang();
    let mut out = Vec::new();
    for svc in &report.services {
        if svc.state == ServiceRunState::Failed {
            out.push(fail(
                DiagnosisCode::ServiceFailed,
                tr!(lang, "doctor-service-failed-title"),
                tr!(
                    lang,
                    "doctor-service-failed-detail",
                    service = svc.display_name.as_str()
                ),
                Some(tr!(
                    lang,
                    "doctor-service-failed-remedy",
                    id = svc.service.as_str()
                )),
            ));
        }
    }
    out
}

/// One `Warn` per single-instance service whose config entry outlived its last
/// installed version; such an entry blocks Add Service until cleared.
fn stale_service_findings(report: &StatusReport) -> Vec<Diagnosis> {
    let lang = report.lang();
    report
        .services
        .iter()
        .filter(|svc| svc.stale_entry)
        .map(|svc| {
            warn(
                DiagnosisCode::StaleServiceEntry,
                tr!(lang, "doctor-stale-service-title"),
                tr!(
                    lang,
                    "doctor-stale-service-detail",
                    service = svc.display_name.as_str()
                ),
                "yerd doctor fix",
            )
        })
        .collect()
}

/// One `Warn` per line of a hand-edited `50-local.<ext>` file that names a
/// directive Yerd manages itself, or that reads as no directive at all.
///
/// Each entry is `(service_id, path, content)`; the daemon supplies the content
/// because this crate does no I/O. The dialect is resolved here from the service
/// id, and an id with no dialect is skipped, so an argv-driven or unknown
/// service is simply never scanned. Yerd never rewrites this file, which is the
/// whole point of it - so the remedy is the user's own editor, not a command
/// that would undo their work.
fn service_override_findings(lang: Language, files: &[(String, String, String)]) -> Vec<Diagnosis> {
    let mut out = Vec::new();
    for (service_id, path, content) in files {
        let Some(dialect) = service_directives::dialect_for(service_id) else {
            continue;
        };
        for issue in service_directives::scan_local(dialect, content) {
            let line = issue.line.to_string();
            let problem = issue.problem.to_string();
            let detail = match &issue.key {
                Some(key) => tr!(
                    lang,
                    "doctor-override-detail-key",
                    path = path,
                    line = line,
                    key = key.as_str(),
                    problem = problem
                ),
                None => tr!(
                    lang,
                    "doctor-override-detail",
                    path = path,
                    line = line,
                    problem = problem
                ),
            };
            out.push(warn(
                DiagnosisCode::ServiceOverrideInvalid,
                tr!(lang, "doctor-override-title"),
                detail,
                tr!(lang, "doctor-override-remedy", path = path, id = service_id),
            ));
        }
    }
    out
}

/// One informational finding per PHP version with a newer patch available.
fn php_update_findings(report: &StatusReport) -> Vec<Diagnosis> {
    let lang = report.lang();
    let mut out = Vec::new();
    for pool in &report.php {
        if let Some(latest) = &pool.update_available {
            out.push(Diagnosis {
                code: DiagnosisCode::PhpUpdateAvailable,
                severity: Severity::Ok,
                title: tr!(lang, "doctor-php-update-title"),
                detail: tr!(
                    lang,
                    "doctor-php-update-detail",
                    version = pool.version.to_string(),
                    latest = latest.as_str()
                ),
                remedy: Some(format!("yerd update php {}", pool.version)),
            });
        }
    }
    out
}

/// Informational finding when the global symlink-escape protection is off. `Ok`
/// severity with no remedy - it is a deliberate opt-in (a shared theme symlinked
/// from a sibling directory), surfaced only so the reduced posture is visible.
fn symlink_protection_finding(report: &StatusReport) -> Option<Diagnosis> {
    (!report.symlink_protection).then(|| Diagnosis {
        code: DiagnosisCode::SymlinkProtectionDisabled,
        severity: Severity::Ok,
        title: tr!(report.lang(), "doctor-symlink-off-title"),
        detail: tr!(report.lang(), "doctor-symlink-off-detail"),
        remedy: None,
    })
}

/// Informational finding when no sites are configured.
fn no_sites_finding(report: &StatusReport) -> Option<Diagnosis> {
    (report.sites.parked == 0 && report.sites.linked == 0).then(|| Diagnosis {
        code: DiagnosisCode::NoSites,
        severity: Severity::Ok,
        title: tr!(report.lang(), "doctor-no-sites-title"),
        detail: tr!(report.lang(), "doctor-no-sites-detail"),
        remedy: Some(tr!(report.lang(), "doctor-no-sites-remedy")),
    })
}

/// Informational finding when the daemon reports a recent backup of a replaced
/// `/etc/resolver/<tld>`. `Ok` severity with no remedy - the GUI renders
/// `remedy` as a copy-a-command chip, which would misrepresent this path/guidance
/// as a runnable command.
fn resolver_backup_finding(report: &StatusReport) -> Option<Diagnosis> {
    let path = report.resolver_backup.as_ref()?;
    Some(Diagnosis {
        code: DiagnosisCode::ResolverBackupSaved,
        severity: Severity::Ok,
        title: tr!(report.lang(), "doctor-resolver-backup-title"),
        detail: tr!(
            report.lang(),
            "doctor-resolver-backup-detail",
            tld = report.tld.as_str(),
            path = path
        ),
        remedy: None,
    })
}

/// Return the safe, unprivileged fixes the daemon may apply for `report`.
///
/// Conservative by design: only three fixes are automatic, all unprivileged:
/// restarting failed FPM pools, rebuilding the PHP CA bundle, and clearing a
/// single-instance service's leftover config entry (data is kept). Privileged
/// or slow remediation (CA trust, resolver, setcap, PHP install) is left for
/// the user to run.
#[must_use]
pub fn plan_auto_fixes(report: &StatusReport) -> Vec<FixAction> {
    let mut fixes: Vec<FixAction> = report
        .php
        .iter()
        .filter(|p| p.state == PoolRunState::Failed)
        .map(|p| FixAction::RestartFpm(p.version))
        .collect();
    if report.ca.php_trusts_ca == Some(false) {
        fixes.push(FixAction::RebuildPhpCaBundle);
    }
    fixes.extend(
        report
            .services
            .iter()
            .filter(|svc| svc.stale_entry)
            .map(|svc| FixAction::ClearStaleServiceEntry(svc.service.clone())),
    );
    fixes
}

/// Whether a finding with this `code` is one the daemon auto-fixes - used by the
/// daemon to drop already-handled findings from the "manual" remainder.
#[must_use]
pub fn is_auto_fixable(code: DiagnosisCode) -> bool {
    matches!(
        code,
        DiagnosisCode::FpmPoolFailed
            | DiagnosisCode::PhpCaNotTrusted
            | DiagnosisCode::StaleServiceEntry
    )
}

/// Findings about the privileged web ports (80/443), in stable order.
///
/// A non-Yerd process holding the port is the *cause* a plain fallback would
/// misattribute to "needs elevation", so when it's detected we surface that
/// instead and suppress the fallback advice (elevation can't bind a port
/// another process owns). On macOS the daemon still binds the rootless ports
/// even once elevated, so an active port forwarder (`port_redirect ==
/// Some(true)`) means 80/443 are in fact reachable - also suppressing the
/// fallback warning.
///
/// A launchd socket keeps accepting even when Yerd's forwarder can't deliver
/// (stale targets, the app moved, or only the LAN job installed, whose
/// forwarder drops loopback connections). The bare-connect foreign-listener
/// probe would then blame "another program", so while a Yerd redirect is
/// installed and not delivering, the stale or fallback finding is reported
/// instead. With only the LAN forwarder installed the probe can't tell it from
/// another web server, so the fallback finding names both possibilities.
fn port_findings(report: &StatusReport) -> Vec<Diagnosis> {
    let lang = report.lang();
    let mut out = Vec::new();
    if let Some(dns_port) = report.dns_unbound {
        out.push(warn(
            DiagnosisCode::DnsPortUnbound,
            tr!(lang, "doctor-dns-busy-title"),
            tr!(
                lang,
                "doctor-dns-busy-detail",
                port = dns_port.to_string(),
                tld = report.tld.as_str()
            ),
            tr!(lang, "doctor-dns-busy-remedy"),
        ));
    }
    let host_stale = redirect_stale_finding(report);
    let redirect_installed =
        report.port_redirect_targets.is_some() || report.lan_redirect_targets.is_some();
    let installed_not_delivering =
        redirect_installed && report.port_redirect != Some(true) && privileged_fallback(report);
    let foreign_listener = report.foreign_web_listener == Some(true)
        && host_stale.is_none()
        && !installed_not_delivering;
    if foreign_listener {
        out.push(warn(
            DiagnosisCode::ForeignWebListener,
            tr!(lang, "doctor-foreign-listener-title"),
            tr!(
                lang,
                "doctor-foreign-listener-detail",
                tld = report.tld.as_str()
            ),
            tr!(lang, "doctor-foreign-listener-remedy"),
        ));
    }
    if let Some(unbound) = report.web_unbound {
        out.push(fail(
            DiagnosisCode::WebPortsUnbound,
            tr!(lang, "doctor-web-unbound-title"),
            tr!(
                lang,
                "doctor-web-unbound-detail",
                http = unbound.http.to_string(),
                https = unbound.https.to_string(),
                tld = report.tld.as_str()
            ),
            Some(tr!(lang, "doctor-web-unbound-remedy")),
        ));
        return out;
    }
    let host_stale_present = host_stale.is_some();
    if let Some(finding) = host_stale {
        out.push(finding);
    }
    if let Some(finding) = lan_redirect_stale_finding(report) {
        out.push(finding);
    }
    if privileged_fallback(report)
        && report.port_redirect != Some(true)
        && !foreign_listener
        && !host_stale_present
    {
        let mut detail = tr!(
            lang,
            "doctor-fallback-detail",
            http_requested = report.http.requested.to_string(),
            http_bound = report.http.bound.to_string(),
            https_requested = report.https.requested.to_string(),
            https_bound = report.https.bound.to_string()
        );
        let remedy = if report.port_redirect_targets.is_some() {
            detail.push_str(&tr!(lang, "doctor-fallback-detail-redirect"));
            other_server_remedy(lang)
        } else if report.foreign_web_listener == Some(true) {
            detail.push_str(&tr!(lang, "doctor-fallback-detail-foreign"));
            other_server_remedy(lang)
        } else {
            port_fallback_remedy(lang, report.lan_enabled)
        };
        out.push(warn(
            DiagnosisCode::PortFallback,
            tr!(lang, "doctor-fallback-title"),
            detail,
            remedy,
        ));
    }
    out
}

/// Remedy when 80 isn't reaching Yerd and another web server may hold it.
fn other_server_remedy(lang: Language) -> String {
    tr!(lang, "doctor-other-server-remedy")
}

/// Warn when the installed macOS loopback port forwarder targets a
/// port the daemon is no longer serving, so on-host 80/443 are black-holed even
/// though the daemon is up. Not gated on `lan_enabled`: the loopback forwarder
/// governs host access regardless of LAN mode. `None` targets emit nothing (no
/// forwarder installed, unreadable, or this is not macOS).
fn redirect_stale_finding(report: &StatusReport) -> Option<Diagnosis> {
    let t = report.port_redirect_targets?;
    if t.http == report.http.bound && t.https == report.https.bound {
        return None;
    }
    let lang = report.lang();
    Some(warn(
        DiagnosisCode::PortRedirectStale,
        tr!(lang, "doctor-redirect-stale-title"),
        tr!(
            lang,
            "doctor-redirect-stale-detail",
            http_target = t.http.to_string(),
            https_target = t.https.to_string(),
            http = report.http.bound.to_string(),
            https = report.https.bound.to_string()
        ),
        tr!(lang, "doctor-redirect-stale-remedy"),
    ))
}

/// Warn when LAN mode is on and the installed macOS LAN port forwarder targets
/// a port the daemon is no longer serving, so other devices reach a dead port.
/// Gated on `lan_enabled`: `yerd lan disable` leaves the forwarder in place (only `yerd unelevate lan` removes it), and a deliberately
/// disabled machine has no remote path left to break.
fn lan_redirect_stale_finding(report: &StatusReport) -> Option<Diagnosis> {
    if !report.lan_enabled {
        return None;
    }
    let t = report.lan_redirect_targets?;
    if t.http == report.http.bound && t.https == report.https.bound {
        return None;
    }
    let lang = report.lang();
    Some(warn(
        DiagnosisCode::LanRedirectStale,
        tr!(lang, "doctor-lan-stale-title"),
        tr!(
            lang,
            "doctor-lan-stale-detail",
            http_target = t.http.to_string(),
            https_target = t.https.to_string(),
            http = report.http.bound.to_string(),
            https = report.https.bound.to_string()
        ),
        tr!(lang, "doctor-lan-stale-remedy"),
    ))
}

/// Warn when a pf redirect from an older Yerd is still installed on macOS. It
/// may still work, so nothing else flags it, but other pf users (container
/// tools, Internet Sharing) can break it and it keeps iCloud Private Relay from
/// working. Re-running `elevate ports` removes it and installs the launchd
/// forwarder; that also removes a legacy LAN redirect, so LAN users need
/// `elevate lan` afterwards.
fn legacy_redirect_finding(report: &StatusReport) -> Option<Diagnosis> {
    if report.legacy_pf_redirect != Some(true) {
        return None;
    }
    let remedy = if report.lan_enabled {
        "sudo yerd elevate ports, then sudo yerd elevate lan"
    } else {
        "sudo yerd elevate ports"
    };
    Some(warn(
        DiagnosisCode::LegacyPortRedirect,
        tr!(report.lang(), "doctor-legacy-redirect-title"),
        tr!(report.lang(), "doctor-legacy-redirect-detail"),
        remedy.to_owned(),
    ))
}

/// Remediation for the privileged-ports-not-bound warning. The loopback probe
/// this warning is gated on measures `elevate ports`, so that is always the fix.
/// On macOS with LAN mode on, other devices additionally need the separate
/// `elevate lan` forwarder; on Linux `elevate lan` reuses the same `setcap` grant,
/// so `elevate ports` alone already covers LAN and mentioning both would be
/// redundant.
fn port_fallback_remedy(lang: Language, lan_enabled: bool) -> String {
    if cfg!(target_os = "macos") && lan_enabled {
        tr!(lang, "doctor-fallback-remedy-lan")
    } else {
        "sudo yerd elevate ports".to_owned()
    }
}

/// One `Warn` per site that lost a domain to another site (see
/// [`StatusReport::shadows`]). Empty on a healthy config, so it never fires for
/// the common single-claimant case.
fn shadow_findings(report: &StatusReport) -> Vec<Diagnosis> {
    let lang = report.lang();
    report
        .shadows
        .iter()
        .map(|s| {
            warn(
                DiagnosisCode::DomainShadowed,
                tr!(lang, "doctor-shadowed-title"),
                tr!(
                    lang,
                    "doctor-shadowed-detail",
                    site = s.site.as_str(),
                    other = s.shadowed_by.as_str()
                ),
                tr!(lang, "doctor-shadowed-remedy"),
            )
        })
        .collect()
}

fn privileged_fallback(report: &StatusReport) -> bool {
    (report.http.requested < PRIVILEGED_PORT_CEILING && report.http.fell_back)
        || (report.https.requested < PRIVILEGED_PORT_CEILING && report.https.fell_back)
}

fn warn(
    code: DiagnosisCode,
    title: String,
    detail: String,
    remedy: impl Into<String>,
) -> Diagnosis {
    Diagnosis {
        code,
        severity: Severity::Warn,
        title,
        detail,
        remedy: Some(remedy.into()),
    }
}

fn fail(code: DiagnosisCode, title: String, detail: String, remedy: Option<String>) -> Diagnosis {
    Diagnosis {
        code,
        severity: Severity::Fail,
        title,
        detail,
        remedy,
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
    use yerd_ipc::{
        CaStatus, PhpPoolStatus, PortRedirectTargets, PortStatus, SiteCounts, StatusReport,
    };

    /// A fully-healthy baseline report: privileged ports bound, CA trusted,
    /// resolver installed, default PHP running, one site.
    fn healthy() -> StatusReport {
        StatusReport {
            daemon_pid: 1,
            uptime_secs: 10,
            daemon_rss_bytes: Some(2048),
            tld: "test".into(),
            http: PortStatus {
                requested: 80,
                bound: 80,
                fell_back: false,
            },
            https: PortStatus {
                requested: 443,
                bound: 443,
                fell_back: false,
            },
            dns_addr: "127.0.0.1:1053".parse().unwrap(),
            ca: CaStatus {
                path: "/x/ca.cert.pem".into(),
                fingerprint: "ab".repeat(32),
                trusted_system: Some(true),
                php_trusts_ca: Some(true),
                browser_trust: Some(BrowserTrust::Trusted),
            },
            resolver_installed: Some(true),
            resolver_points_to: None,
            port_redirect: None,
            foreign_web_listener: None,
            resolver_backup: None,
            default_php: PhpVersion::new(8, 5),
            php: vec![PhpPoolStatus {
                version: PhpVersion::new(8, 5),
                installed_patch: Some("8.5.6".into()),
                state: PoolRunState::Running,
                pid: Some(99),
                listen: Some("/run/fpm.sock".into()),
                rss_bytes: Some(1024),
                update_available: None,
            }],
            sites: SiteCounts {
                parked: 1,
                linked: 0,
                secured: 0,
            },
            load_avg: Some([10, 5, 1]),
            daemon_version: "2.0.1".into(),
            services: vec![],
            mail: None,
            web_unbound: None,
            dns_unbound: None,
            boot_id: None,
            shared_sites: 0,
            symlink_protection: true,
            shadows: vec![],
            mcp_enabled: false,
            lan_enabled: false,
            lan_ip: None,
            lan_setup_bound: None,
            port_redirect_targets: None,
            lan_redirect_targets: None,
            legacy_pf_redirect: None,
            node_updates: 0,
            tool_updates: 0,
            service_updates: 0,
            tools_checked_at: None,
            language: Some(yerd_core::Language::En),
        }
    }

    fn codes(ds: &[Diagnosis]) -> Vec<DiagnosisCode> {
        ds.iter().map(|d| d.code).collect()
    }

    fn svc(id: &str, installed: &[&str], stale: bool) -> yerd_ipc::ServiceStatus {
        yerd_ipc::ServiceStatus {
            service: id.into(),
            display_name: id.to_uppercase(),
            installed_versions: installed.iter().map(|v| (*v).to_owned()).collect(),
            selected_version: None,
            state: ServiceRunState::Stopped,
            pid: None,
            listen: None,
            port: 3306,
            enabled: true,
            supports_databases: true,
            type_id: id.into(),
            site: None,
            error: None,
            supports_overrides: false,
            update_available: None,
            stale_entry: stale,
            secondary_port: None,
        }
    }

    #[test]
    fn stale_service_entries_warn_and_plan_a_clear() {
        let cases: Vec<(Vec<yerd_ipc::ServiceStatus>, Vec<&str>)> = vec![
            (vec![], vec![]),
            (vec![svc("mariadb", &[], true)], vec!["mariadb"]),
            (vec![svc("mysql", &["9.7"], false)], vec![]),
            (
                vec![svc("mariadb", &[], true), svc("meilisearch", &[], true)],
                vec!["mariadb", "meilisearch"],
            ),
        ];
        for (services, stale) in cases {
            let mut report = healthy();
            report.services = services;
            let ds = diagnose(&report, None, &[], None);
            let found: Vec<&Diagnosis> = ds
                .iter()
                .filter(|d| d.code == DiagnosisCode::StaleServiceEntry)
                .collect();
            assert_eq!(found.len(), stale.len(), "{stale:?}");
            for (d, id) in found.iter().zip(&stale) {
                assert_eq!(d.severity, Severity::Warn);
                assert_eq!(d.remedy.as_deref(), Some("yerd doctor fix"));
                assert!(d.detail.contains(&id.to_uppercase()), "{}", d.detail);
            }
            let expected: Vec<FixAction> = stale
                .iter()
                .map(|id| FixAction::ClearStaleServiceEntry((*id).to_owned()))
                .collect();
            assert_eq!(plan_auto_fixes(&report), expected);
            assert_eq!(
                ds.iter().any(|d| d.code == DiagnosisCode::AllGood),
                stale.is_empty(),
                "{stale:?}"
            );
        }
        assert!(is_auto_fixable(DiagnosisCode::StaleServiceEntry));
    }

    #[test]
    fn healthy_report_is_all_good_only() {
        let ds = diagnose(&healthy(), None, &[], None);
        assert_eq!(codes(&ds), vec![DiagnosisCode::AllGood]);
        assert!(plan_auto_fixes(&healthy()).is_empty());
    }

    /// One `50-local.<ext>` entry as the daemon hands it over.
    fn local_file(service_id: &str, file_name: &str, content: &str) -> (String, String, String) {
        (
            service_id.to_owned(),
            format!("/s/services/{service_id}/conf.d/{file_name}"),
            content.to_owned(),
        )
    }

    fn override_findings(files: &[(String, String, String)]) -> Vec<Diagnosis> {
        diagnose(&healthy(), None, files, None)
            .into_iter()
            .filter(|d| d.code == DiagnosisCode::ServiceOverrideInvalid)
            .collect()
    }

    #[test]
    fn a_clean_local_override_file_produces_no_finding() {
        assert!(override_findings(&[]).is_empty());
        assert!(override_findings(&[local_file(
            "mysql",
            "50-local.cnf",
            "# my notes\n[mysqld]\nmax_connections = 500\n\nsql_mode = STRICT_ALL_TABLES\n"
        )])
        .is_empty());
    }

    #[test]
    fn a_reserved_key_warns_and_carries_its_hint() {
        let ds = override_findings(&[local_file(
            "mysql",
            "50-local.cnf",
            "[mysqld]\nbind-address = 0.0.0.0\n",
        )]);
        assert_eq!(ds.len(), 1);
        let finding = &ds[0];
        assert_eq!(finding.severity, Severity::Warn);
        assert!(finding.detail.contains("line 2"), "{}", finding.detail);
        assert!(
            finding.detail.contains("bind-address"),
            "{}",
            finding.detail
        );
        let hint = service_directives::reserved(
            service_directives::OverrideDialect::MyCnf,
            "bind-address",
        )
        .unwrap();
        assert!(finding.detail.contains(hint), "{}", finding.detail);
        let remedy = finding.remedy.as_deref().unwrap();
        assert!(remedy.contains("50-local.cnf"), "{remedy}");
        assert!(remedy.contains("yerd service restart mysql"), "{remedy}");
        assert!(!is_auto_fixable(DiagnosisCode::ServiceOverrideInvalid));
    }

    #[test]
    fn a_reserved_clickhouse_key_warns() {
        let ds = override_findings(&[local_file(
            "clickhouse",
            "50-local.xml",
            "<clickhouse>\n  <listen_host>0.0.0.0</listen_host>\n</clickhouse>\n",
        )]);
        assert_eq!(ds.len(), 1);
        let finding = &ds[0];
        assert!(finding.detail.contains("line 2"), "{}", finding.detail);
        assert!(finding.detail.contains("listen_host"), "{}", finding.detail);
        let remedy = finding.remedy.as_deref().unwrap();
        assert!(remedy.contains("50-local.xml"), "{remedy}");
        assert!(
            remedy.contains("yerd service restart clickhouse"),
            "{remedy}"
        );
    }

    #[test]
    fn a_reserved_elasticsearch_key_warns() {
        let ds = override_findings(&[local_file(
            "elasticsearch",
            "50-local.yml",
            "# mine\nhttp.host: 0.0.0.0\n",
        )]);
        assert_eq!(ds.len(), 1);
        let finding = &ds[0];
        assert!(finding.detail.contains("line 2"), "{}", finding.detail);
        assert!(finding.detail.contains("http.host"), "{}", finding.detail);
        let remedy = finding.remedy.as_deref().unwrap();
        assert!(remedy.contains("50-local.yml"), "{remedy}");
        assert!(
            remedy.contains("yerd service restart elasticsearch"),
            "{remedy}"
        );
    }

    #[test]
    fn a_garbage_line_warns_and_names_the_line() {
        let ds = override_findings(&[local_file(
            "mysql",
            "50-local.cnf",
            "[mysqld]\n@@@ nonsense\n",
        )]);
        assert_eq!(ds.len(), 1);
        assert!(ds[0].detail.contains("line 2"), "{}", ds[0].detail);
    }

    /// An id with no dialect is never scanned, so a Meilisearch-shaped entry
    /// (or a stale one for a service Yerd no longer knows) stays silent.
    #[test]
    fn a_service_without_a_dialect_is_skipped() {
        assert!(
            override_findings(&[local_file("meilisearch", "50-local.cnf", "@@@ nonsense")])
                .is_empty()
        );
        assert!(
            override_findings(&[local_file("nope", "50-local.cnf", "@@@ nonsense")]).is_empty()
        );
    }

    #[test]
    fn an_override_finding_suppresses_the_all_good_line() {
        let ds = diagnose(
            &healthy(),
            None,
            &[local_file(
                "mysql",
                "50-local.cnf",
                "[mysqld]\nport = 3307\n",
            )],
            None,
        );
        assert!(codes(&ds).contains(&DiagnosisCode::ServiceOverrideInvalid));
        assert!(!codes(&ds).contains(&DiagnosisCode::AllGood));
    }

    #[test]
    fn resolver_backup_surfaces_as_ok_finding_with_no_remedy() {
        let mut r = healthy();
        assert!(
            !codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::ResolverBackupSaved)
        );

        r.resolver_backup =
            Some("/Library/Application Support/io.yerd.Yerd/resolver-backups/test-1.conf".into());
        let ds = diagnose(&r, None, &[], None);
        let finding = ds
            .iter()
            .find(|d| d.code == DiagnosisCode::ResolverBackupSaved)
            .expect("backup finding present");
        assert_eq!(finding.severity, Severity::Ok);
        assert!(
            finding.remedy.is_none(),
            "info finding must not render a command chip"
        );
        assert!(finding.detail.contains("resolver-backups/test-1.conf"));
        assert!(codes(&ds).contains(&DiagnosisCode::AllGood));
        assert!(!is_auto_fixable(DiagnosisCode::ResolverBackupSaved));
    }

    #[test]
    fn symlink_protection_off_surfaces_as_ok_finding_with_no_remedy() {
        let mut r = healthy();
        assert!(
            !codes(&diagnose(&r, None, &[], None))
                .contains(&DiagnosisCode::SymlinkProtectionDisabled),
            "on by default surfaces nothing"
        );

        r.symlink_protection = false;
        let ds = diagnose(&r, None, &[], None);
        let finding = ds
            .iter()
            .find(|d| d.code == DiagnosisCode::SymlinkProtectionDisabled)
            .expect("disabled finding present");
        assert_eq!(finding.severity, Severity::Ok);
        assert!(
            finding.remedy.is_none(),
            "info finding must not render a command chip"
        );
        assert!(codes(&ds).contains(&DiagnosisCode::AllGood));
        assert!(!is_auto_fixable(DiagnosisCode::SymlinkProtectionDisabled));
    }

    #[test]
    fn shadowed_domain_warns_once_per_losing_site() {
        let mut r = healthy();
        assert!(!codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::DomainShadowed));

        r.shadows = vec![yerd_ipc::DomainShadow {
            site: "blog".into(),
            shadowed_by: "shop".into(),
        }];
        let ds = diagnose(&r, None, &[], None);
        let finding = ds
            .iter()
            .find(|d| d.code == DiagnosisCode::DomainShadowed)
            .expect("shadow finding present");
        assert_eq!(finding.severity, Severity::Warn);
        assert!(finding.detail.contains("blog"));
        assert!(finding.detail.contains("shop"));
        assert!(finding.remedy.is_some());
        // A warning suppresses the AllGood finding.
        assert!(!codes(&ds).contains(&DiagnosisCode::AllGood));
        assert!(!is_auto_fixable(DiagnosisCode::DomainShadowed));
    }

    #[test]
    fn shadowed_domain_renders_proxy_labels_verbatim() {
        let mut r = healthy();
        r.shadows = vec![
            yerd_ipc::DomainShadow {
                site: "proxy:reverb".into(),
                shadowed_by: "app".into(),
            },
            yerd_ipc::DomainShadow {
                site: "app".into(),
                shadowed_by: "proxy:reverb".into(),
            },
        ];
        let ds = diagnose(&r, None, &[], None);
        let details: Vec<&str> = ds
            .iter()
            .filter(|d| d.code == DiagnosisCode::DomainShadowed)
            .map(|d| d.detail.as_str())
            .collect();
        assert_eq!(details.len(), 2);
        assert!(details[0].starts_with("proxy:reverb's domain is also claimed by app,"));
        assert!(details[1].starts_with("app's domain is also claimed by proxy:reverb,"));
    }

    #[test]
    fn privileged_fallback_warns_but_high_ports_do_not() {
        let mut r = healthy();
        r.http.requested = 80;
        r.http.bound = 8080;
        r.http.fell_back = true;
        assert!(codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::PortFallback));

        let mut r2 = healthy();
        r2.http.requested = 8080;
        r2.http.bound = 8081;
        r2.http.fell_back = true;
        assert!(!codes(&diagnose(&r2, None, &[], None)).contains(&DiagnosisCode::PortFallback));
    }

    #[test]
    fn port_fallback_warning_uses_elevate_ports_remedy() {
        let mut r = healthy();
        r.http.requested = 80;
        r.http.bound = 8080;
        r.http.fell_back = true;
        let remedy = diagnose(&r, None, &[], None)
            .into_iter()
            .find(|d| d.code == DiagnosisCode::PortFallback)
            .and_then(|d| d.remedy)
            .expect("port fallback warning with remedy");
        assert!(remedy.contains("sudo yerd elevate ports"));
    }

    #[test]
    fn port_fallback_remedy_is_platform_aware_in_lan_mode() {
        assert_eq!(
            port_fallback_remedy(Language::En, false),
            "sudo yerd elevate ports"
        );
        let lan = port_fallback_remedy(Language::En, true);
        assert!(lan.contains("sudo yerd elevate ports"));
        #[cfg(target_os = "macos")]
        assert!(
            lan.contains("elevate lan"),
            "macOS LAN needs the separate LAN forwarder"
        );
        #[cfg(not(target_os = "macos"))]
        assert!(
            !lan.contains("elevate lan"),
            "on Linux `elevate lan` == `elevate ports`; don't tell users to run both"
        );
    }

    #[test]
    fn web_unbound_fails_and_supersedes_fallback() {
        let mut r = healthy();
        r.http.requested = 80;
        r.http.bound = 0;
        r.http.fell_back = true;
        r.https.requested = 443;
        r.https.bound = 0;
        r.https.fell_back = true;
        r.web_unbound = Some(yerd_ipc::UnboundWeb {
            http: 8080,
            https: 8443,
        });
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(cs.contains(&DiagnosisCode::WebPortsUnbound));
        assert!(!cs.contains(&DiagnosisCode::PortFallback));
        assert!(!cs.contains(&DiagnosisCode::AllGood));
    }

    /// Build the rootless-serving fallback state: the daemon requested 80/443 but
    /// bound the rootless pair, with the port forwarder live.
    fn rootless_fallback() -> StatusReport {
        let mut r = healthy();
        r.http = PortStatus {
            requested: 80,
            bound: 8080,
            fell_back: true,
        };
        r.https = PortStatus {
            requested: 443,
            bound: 8443,
            fell_back: true,
        };
        r.port_redirect = Some(true);
        r
    }

    #[test]
    fn matching_redirect_targets_stay_silent() {
        let mut r = rootless_fallback();
        r.port_redirect_targets = Some(PortRedirectTargets {
            http: 8080,
            https: 8443,
        });
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(!cs.contains(&DiagnosisCode::PortRedirectStale));
        assert!(!cs.contains(&DiagnosisCode::LanRedirectStale));
    }

    #[test]
    fn stale_loopback_target_warns_and_suppresses_port_fallback() {
        let mut r = rootless_fallback();
        r.port_redirect = Some(false);
        r.port_redirect_targets = Some(PortRedirectTargets {
            http: 9090,
            https: 9443,
        });
        let ds = diagnose(&r, None, &[], None);
        let cs = codes(&ds);
        assert!(cs.contains(&DiagnosisCode::PortRedirectStale));
        assert!(!cs.contains(&DiagnosisCode::PortFallback));
        assert!(!cs.contains(&DiagnosisCode::AllGood));
        let remedy = ds
            .iter()
            .find(|d| d.code == DiagnosisCode::PortRedirectStale)
            .and_then(|d| d.remedy.as_deref())
            .expect("stale finding has a remedy");
        assert!(remedy.contains("elevate ports"));
        assert!(remedy.contains("elevate lan"));
    }

    /// The exact M2 transition state: host loopback anchor already matches the
    /// bound rootless ports (so PortRedirectStale/PortFallback stay silent), but
    /// the LAN identity anchor still points 80/443 at themselves.
    #[test]
    fn legacy_pf_redirect_warns_with_scope_aware_remedy() {
        let cases = [
            (None, false, None),
            (Some(false), true, None),
            (Some(true), false, Some("sudo yerd elevate ports")),
            (
                Some(true),
                true,
                Some("sudo yerd elevate ports, then sudo yerd elevate lan"),
            ),
        ];
        for (legacy, lan_enabled, want) in cases {
            let mut r = healthy();
            r.legacy_pf_redirect = legacy;
            r.lan_enabled = lan_enabled;
            let ds = diagnose(&r, None, &[], None);
            let got = ds
                .iter()
                .find(|d| d.code == DiagnosisCode::LegacyPortRedirect)
                .map(|d| (d.severity, d.remedy.as_deref()));
            assert_eq!(
                got,
                want.map(|remedy| (Severity::Warn, Some(remedy))),
                "legacy={legacy:?} lan={lan_enabled}"
            );
            assert_eq!(
                codes(&ds).contains(&DiagnosisCode::AllGood),
                want.is_none(),
                "legacy={legacy:?} lan={lan_enabled}"
            );
        }
    }

    #[test]
    fn lan_identity_anchor_warns_only_lan_stale() {
        let mut r = rootless_fallback();
        r.lan_enabled = true;
        r.port_redirect_targets = Some(PortRedirectTargets {
            http: 8080,
            https: 8443,
        });
        r.lan_redirect_targets = Some(PortRedirectTargets {
            http: 80,
            https: 443,
        });
        let ds = diagnose(&r, None, &[], None);
        let cs = codes(&ds);
        assert!(cs.contains(&DiagnosisCode::LanRedirectStale));
        assert!(!cs.contains(&DiagnosisCode::PortRedirectStale));
        assert!(!cs.contains(&DiagnosisCode::PortFallback));
        let remedy = ds
            .iter()
            .find(|d| d.code == DiagnosisCode::LanRedirectStale)
            .and_then(|d| d.remedy.as_deref())
            .expect("lan stale finding has a remedy");
        assert!(remedy.contains("elevate lan"));
    }

    #[test]
    fn lan_stale_is_gated_on_lan_enabled() {
        let mut r = rootless_fallback();
        r.lan_enabled = false;
        r.port_redirect_targets = Some(PortRedirectTargets {
            http: 8080,
            https: 8443,
        });
        r.lan_redirect_targets = Some(PortRedirectTargets {
            http: 80,
            https: 443,
        });
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(!cs.contains(&DiagnosisCode::LanRedirectStale));
    }

    #[test]
    fn dns_unbound_warns_independently_of_web() {
        let mut r = healthy();
        r.dns_unbound = Some(1053);
        let ds = diagnose(&r, None, &[], None);
        let cs = codes(&ds);
        assert!(cs.contains(&DiagnosisCode::DnsPortUnbound));
        assert!(!cs.contains(&DiagnosisCode::AllGood));
        let dns = ds
            .iter()
            .find(|d| d.code == DiagnosisCode::DnsPortUnbound)
            .expect("dns finding present");
        assert_eq!(dns.severity, Severity::Warn);
    }

    #[test]
    fn port_and_trust_details_name_the_configured_tld() {
        let mut r = healthy();
        r.tld = "yerd".into();
        r.dns_unbound = Some(1053);
        r.web_unbound = Some(yerd_ipc::UnboundWeb {
            http: 8080,
            https: 8443,
        });
        r.ca.php_trusts_ca = Some(false);
        r.ca.browser_trust = Some(BrowserTrust::Untrusted);
        let ds = diagnose(&r, None, &[], None);
        for code in [
            DiagnosisCode::DnsPortUnbound,
            DiagnosisCode::WebPortsUnbound,
            DiagnosisCode::PhpCaNotTrusted,
            DiagnosisCode::CaNotTrustedByBrowsers,
        ] {
            let d = ds
                .iter()
                .find(|d| d.code == code)
                .unwrap_or_else(|| panic!("{code:?} present"));
            assert!(d.detail.contains(".yerd"), "{code:?}: {}", d.detail);
            assert!(!d.detail.contains(".test"), "{code:?}: {}", d.detail);
        }
    }

    #[test]
    fn dns_unbound_surfaces_even_when_web_unbound() {
        let mut r = healthy();
        r.dns_unbound = Some(1053);
        r.web_unbound = Some(yerd_ipc::UnboundWeb {
            http: 8080,
            https: 8443,
        });
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(cs.contains(&DiagnosisCode::DnsPortUnbound));
        assert!(cs.contains(&DiagnosisCode::WebPortsUnbound));
    }

    #[test]
    fn active_port_redirect_suppresses_fallback_warning() {
        let mut r = healthy();
        r.http.requested = 80;
        r.http.bound = 8080;
        r.http.fell_back = true;
        r.port_redirect = Some(true);
        assert!(!codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::PortFallback));

        r.port_redirect = Some(false);
        assert!(codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::PortFallback));

        r.port_redirect = None;
        assert!(codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::PortFallback));
    }

    #[test]
    fn foreign_web_listener_warns_and_suppresses_fallback() {
        let mut r = healthy();
        r.http.requested = 80;
        r.http.bound = 8080;
        r.http.fell_back = true;
        r.foreign_web_listener = Some(true);
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(cs.contains(&DiagnosisCode::ForeignWebListener));
        assert!(
            !cs.contains(&DiagnosisCode::PortFallback),
            "foreign-listener finding supersedes the elevate-ports advice"
        );
        assert!(!cs.contains(&DiagnosisCode::AllGood));

        r.foreign_web_listener = Some(false);
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(!cs.contains(&DiagnosisCode::ForeignWebListener));
        assert!(cs.contains(&DiagnosisCode::PortFallback));

        r.foreign_web_listener = None;
        assert!(codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::PortFallback));
    }

    #[test]
    fn installed_redirect_suppresses_foreign_listener() {
        let bound = PortRedirectTargets {
            http: 8080,
            https: 8443,
        };
        let stale = PortRedirectTargets {
            http: 9080,
            https: 9443,
        };

        let mut r = rootless_fallback();
        r.port_redirect = Some(false);
        r.foreign_web_listener = Some(true);
        r.port_redirect_targets = Some(stale);
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(cs.contains(&DiagnosisCode::PortRedirectStale));
        assert!(!cs.contains(&DiagnosisCode::ForeignWebListener));
        assert!(!cs.contains(&DiagnosisCode::PortFallback));

        r.port_redirect_targets = Some(bound);
        let ds = diagnose(&r, None, &[], None);
        let fallback = ds
            .iter()
            .find(|d| d.code == DiagnosisCode::PortFallback)
            .expect("installed but not delivering -> fallback");
        assert!(fallback
            .detail
            .contains("A Yerd port redirect is installed"));
        assert!(fallback
            .remedy
            .as_deref()
            .is_some_and(|m| m.contains("Apache")));
        assert!(!codes(&ds).contains(&DiagnosisCode::ForeignWebListener));

        r.port_redirect_targets = None;
        r.lan_redirect_targets = Some(bound);
        r.lan_enabled = true;
        let ds = diagnose(&r, None, &[], None);
        let fallback = ds
            .iter()
            .find(|d| d.code == DiagnosisCode::PortFallback)
            .expect("only LAN installed -> fallback naming both possibilities");
        assert!(!fallback
            .detail
            .contains("A Yerd port redirect is installed"));
        assert!(fallback.detail.contains("LAN forwarder"));
        assert!(fallback.detail.contains("another web server"));
        assert_eq!(
            fallback.remedy.as_deref(),
            Some(other_server_remedy(Language::En).as_str())
        );
        assert!(!codes(&ds).contains(&DiagnosisCode::ForeignWebListener));

        r.foreign_web_listener = Some(false);
        let ds = diagnose(&r, None, &[], None);
        let fallback = ds
            .iter()
            .find(|d| d.code == DiagnosisCode::PortFallback)
            .expect("only LAN installed, nothing on 80 -> plain fallback");
        assert!(!fallback.detail.contains("isn't Yerd"));
        assert_eq!(
            fallback.remedy.as_deref(),
            Some(port_fallback_remedy(Language::En, true).as_str())
        );
        r.foreign_web_listener = Some(true);

        r.lan_redirect_targets = None;
        r.lan_enabled = false;
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(cs.contains(&DiagnosisCode::ForeignWebListener));
        assert!(!cs.contains(&DiagnosisCode::PortFallback));
    }

    #[test]
    fn installed_redirect_without_fallback_keeps_foreign_listener() {
        let mut r = healthy();
        r.lan_enabled = true;
        r.port_redirect = Some(false);
        r.foreign_web_listener = Some(true);
        r.lan_redirect_targets = Some(PortRedirectTargets {
            http: r.http.bound,
            https: r.https.bound,
        });
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(cs.contains(&DiagnosisCode::ForeignWebListener));
        assert!(!cs.contains(&DiagnosisCode::AllGood));
    }

    #[test]
    fn foreign_web_listener_warns_even_without_fallback() {
        let mut r = healthy();
        r.foreign_web_listener = Some(true);
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(cs.contains(&DiagnosisCode::ForeignWebListener));
        assert!(!cs.contains(&DiagnosisCode::AllGood));
    }

    #[test]
    fn ca_and_resolver_unknown_is_silent() {
        let mut r = healthy();
        r.ca.trusted_system = None;
        r.resolver_installed = None;
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(!cs.contains(&DiagnosisCode::CaNotTrusted));
        assert!(!cs.contains(&DiagnosisCode::ResolverNotInstalled));
    }

    #[test]
    fn ca_and_resolver_false_warns() {
        let mut r = healthy();
        r.ca.trusted_system = Some(false);
        r.resolver_installed = Some(false);
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(cs.contains(&DiagnosisCode::CaNotTrusted));
        assert!(cs.contains(&DiagnosisCode::ResolverNotInstalled));
    }

    #[test]
    fn missing_vs_points_elsewhere_table() {
        let cases: [(Option<&str>, Option<bool>, &[DiagnosisCode]); 4] = [
            (None, Some(false), &[DiagnosisCode::ResolverNotInstalled]),
            (
                Some("127.0.0.1:53"),
                Some(false),
                &[DiagnosisCode::ResolverPointsElsewhere],
            ),
            (
                Some("127.0.0.1:53"),
                Some(true),
                &[DiagnosisCode::ResolverPointsElsewhere],
            ),
            (None, Some(true), &[DiagnosisCode::AllGood]),
        ];
        for (points_to, installed, expected) in cases {
            let mut r = healthy();
            r.resolver_points_to = points_to.map(str::to_owned);
            r.resolver_installed = installed;
            assert_eq!(
                codes(&diagnose(&r, None, &[], None)),
                expected,
                "{points_to:?} {installed:?}"
            );
        }
    }

    #[test]
    fn points_elsewhere_names_the_configured_tld_and_both_addresses() {
        let mut r = healthy();
        r.tld = "yerd".into();
        r.resolver_points_to = Some("127.0.0.1:53".to_owned());
        let ds = diagnose(&r, None, &[], None);
        let finding = ds.first().unwrap();
        assert_eq!(finding.code, DiagnosisCode::ResolverPointsElsewhere);
        assert!(finding.detail.contains("*.yerd"), "{}", finding.detail);
        assert!(
            finding.detail.contains("127.0.0.1:53"),
            "{}",
            finding.detail
        );
        assert!(
            finding.detail.contains("127.0.0.1:1053"),
            "{}",
            finding.detail
        );
        assert_eq!(
            finding.remedy.as_deref(),
            Some("sudo yerd elevate resolver")
        );
    }

    fn loopback() -> Vec<IpAddr> {
        vec![
            IpAddr::from([127, 0, 0, 1]),
            IpAddr::from([0, 0, 0, 0, 0, 0, 0, 1]),
        ]
    }

    fn resolving_probe() -> TldResolutionProbe {
        TldResolutionProbe {
            resolvers: ResolverScan::Listed(vec![]),
            lookup: ProbeLookup::Resolved(vec![IpAddr::from([127, 0, 0, 1])]),
            expected: loopback(),
        }
    }

    #[test]
    fn stale_resolver_remedy_follows_the_path_kind() {
        let nm_stale = "/etc/NetworkManager/dnsmasq.d/yerd-test.conf";
        let nm_active = "/etc/NetworkManager/dnsmasq.d/yerd-yerd.conf";
        let cases: [(&str, Option<&str>, &str); 5] = [
            ("/etc/resolver/test", Some("/etc/resolver/yerd"), "sudo rm /etc/resolver/test"),
            (
                "/etc/systemd/resolved.conf.d/yerd-test.conf",
                Some("/etc/systemd/resolved.conf.d/yerd-yerd.conf"),
                "sudo rm /etc/systemd/resolved.conf.d/yerd-test.conf && sudo systemctl reload-or-restart systemd-resolved",
            ),
            (
                nm_stale,
                Some(nm_active),
                "sudo rm /etc/NetworkManager/dnsmasq.d/yerd-test.conf && sudo nmcli general reload conf,dns-full",
            ),
            (
                nm_stale,
                None,
                "sudo rm -f /etc/NetworkManager/dnsmasq.d/yerd-test.conf /etc/NetworkManager/conf.d/yerd-dnsmasq.conf && sudo nmcli general reload conf,dns-full",
            ),
            (
                nm_stale,
                Some("/etc/systemd/resolved.conf.d/yerd-yerd.conf"),
                "sudo rm -f /etc/NetworkManager/dnsmasq.d/yerd-test.conf /etc/NetworkManager/conf.d/yerd-dnsmasq.conf && sudo nmcli general reload conf,dns-full",
            ),
        ];
        for (path, active, remedy) in cases {
            let mut r = healthy();
            r.tld = "yerd".into();
            let mut resolvers = vec![("test".to_owned(), path.to_owned())];
            resolvers.extend(active.map(|a| ("yerd".to_owned(), a.to_owned())));
            let probe = TldResolutionProbe {
                resolvers: ResolverScan::Listed(resolvers),
                ..resolving_probe()
            };
            let ds = tld_findings(&r, &probe);
            assert_eq!(codes(&ds), vec![DiagnosisCode::StaleResolver], "{path}");
            let finding = ds.first().unwrap();
            assert_eq!(finding.remedy.as_deref(), Some(remedy), "{path} {active:?}");
            assert!(finding.detail.contains(path), "{}", finding.detail);
            assert!(finding.title.contains(".test"), "{}", finding.title);
        }
    }

    #[test]
    fn tld_findings_table() {
        let unresolved = TldResolutionProbe {
            lookup: ProbeLookup::Failed,
            ..resolving_probe()
        };
        let outside = TldResolutionProbe {
            lookup: ProbeLookup::Resolved(vec![IpAddr::from([10, 0, 0, 5])]),
            ..resolving_probe()
        };
        let lan_ip = IpAddr::from([192, 168, 1, 20]);
        let lan = TldResolutionProbe {
            lookup: ProbeLookup::Resolved(vec![lan_ip]),
            expected: [loopback(), vec![lan_ip]].concat(),
            ..resolving_probe()
        };
        let own_resolver = TldResolutionProbe {
            resolvers: ResolverScan::Listed(vec![(
                "test".to_owned(),
                "/etc/resolver/test".to_owned(),
            )]),
            ..resolving_probe()
        };
        let stale = TldResolutionProbe {
            resolvers: ResolverScan::Listed(vec![(
                "dev".to_owned(),
                "/etc/resolver/dev".to_owned(),
            )]),
            ..resolving_probe()
        };
        let scan_failed = TldResolutionProbe {
            resolvers: ResolverScan::Failed,
            ..resolving_probe()
        };
        let scan_failed_unresolved = TldResolutionProbe {
            resolvers: ResolverScan::Failed,
            lookup: ProbeLookup::Failed,
            ..resolving_probe()
        };
        let unknown = TldResolutionProbe {
            lookup: ProbeLookup::Unknown,
            ..resolving_probe()
        };
        let installed = healthy();
        let mut elsewhere = healthy();
        elsewhere.resolver_points_to = Some("127.0.0.1:53".to_owned());
        let mut missing = healthy();
        missing.resolver_installed = Some(false);
        let mut unbound = healthy();
        unbound.dns_unbound = Some(1053);
        let cases: [(&StatusReport, &TldResolutionProbe, &[DiagnosisCode]); 12] = [
            (&installed, &resolving_probe(), &[]),
            (&installed, &own_resolver, &[]),
            (&installed, &stale, &[DiagnosisCode::StaleResolver]),
            (&installed, &scan_failed, &[]),
            (
                &installed,
                &scan_failed_unresolved,
                &[DiagnosisCode::TldNotResolving],
            ),
            (&installed, &unresolved, &[DiagnosisCode::TldNotResolving]),
            (&elsewhere, &unresolved, &[]),
            (&missing, &unresolved, &[]),
            (&unbound, &unresolved, &[]),
            (&installed, &outside, &[DiagnosisCode::TldNotResolving]),
            (&installed, &lan, &[]),
            (&installed, &unknown, &[]),
        ];
        for (i, (report, probe, expected)) in cases.into_iter().enumerate() {
            assert_eq!(codes(&tld_findings(report, probe)), expected, "case {i}");
        }
    }

    #[test]
    fn tld_lookup_needed_table() {
        let mut elsewhere = healthy();
        elsewhere.resolver_points_to = Some("127.0.0.1:53".to_owned());
        let mut missing = healthy();
        missing.resolver_installed = Some(false);
        let mut unknown = healthy();
        unknown.resolver_installed = None;
        let mut unbound = healthy();
        unbound.dns_unbound = Some(1053);
        let cases = [
            (healthy(), true),
            (elsewhere, false),
            (missing, false),
            (unknown, false),
            (unbound, false),
        ];
        for (i, (report, expected)) in cases.into_iter().enumerate() {
            assert_eq!(tld_lookup_needed(&report), expected, "case {i}");
        }
    }

    #[test]
    fn tld_not_resolving_names_the_probe_host() {
        let mut r = healthy();
        r.tld = "yerd".into();
        let probe = TldResolutionProbe {
            lookup: ProbeLookup::Failed,
            ..resolving_probe()
        };
        let ds = tld_findings(&r, &probe);
        let finding = ds.first().unwrap();
        assert!(
            finding.detail.contains("yerd-resolver-probe.yerd"),
            "{}",
            finding.detail
        );
        let remedy = finding.remedy.as_deref().unwrap();
        if cfg!(target_os = "macos") {
            assert!(remedy.contains("dscacheutil -flushcache"), "{remedy}");
            assert!(finding.detail.contains("VPN"), "{}", finding.detail);
        } else {
            assert_eq!(remedy, "cat /etc/resolv.conf");
            assert!(finding.detail.contains("127.0.0.53"), "{}", finding.detail);
        }
    }

    #[test]
    fn browser_untrusted_warns() {
        let mut r = healthy();
        r.ca.browser_trust = Some(BrowserTrust::Untrusted);
        let ds = diagnose(&r, None, &[], None);
        assert!(ds.iter().any(
            |d| d.code == DiagnosisCode::CaNotTrustedByBrowsers && d.severity == Severity::Warn
        ));
        assert!(!is_auto_fixable(DiagnosisCode::CaNotTrustedByBrowsers));
    }

    #[test]
    fn browser_tool_missing_warns_with_install_hint() {
        let mut r = healthy();
        r.ca.browser_trust = Some(BrowserTrust::ToolMissing);
        let d = diagnose(&r, None, &[], None)
            .into_iter()
            .find(|d| d.code == DiagnosisCode::CaNotTrustedByBrowsers)
            .expect("tool-missing warns");
        assert!(d.detail.contains("certutil"));
        assert!(d.detail.contains("brew install nss"));
    }

    #[test]
    fn browser_trust_details_are_platform_aware() {
        let untrusted = browser_untrusted_detail(Language::En, "test");
        let missing = certutil_missing_detail(Language::En);
        assert!(untrusted.contains("Firefox"));
        #[cfg(target_os = "macos")]
        {
            assert!(
                !untrusted.contains("Chrome") && !untrusted.contains("Brave"),
                "macOS Chromium-family browsers read the system keychain, not NSS"
            );
            assert!(
                missing.starts_with(
                    "Browsers won't trust the local CA until certutil is installed: \
                     `brew install nss`"
                ),
                "macOS hint must lead with Homebrew"
            );
            assert!(!missing.contains("libnss3-tools"));
        }
        #[cfg(not(target_os = "macos"))]
        {
            assert!(
                untrusted.contains("Chrome") && untrusted.contains("Brave"),
                "Linux Chromium-family browsers keep their own NSS store"
            );
            assert!(missing.contains("libnss3-tools"));
        }
    }

    #[test]
    fn browser_trusted_or_unknown_is_silent() {
        let mut r = healthy();
        r.ca.browser_trust = Some(BrowserTrust::Trusted);
        assert!(
            !codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::CaNotTrustedByBrowsers)
        );
        r.ca.browser_trust = None;
        assert!(
            !codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::CaNotTrustedByBrowsers)
        );
    }

    #[test]
    fn no_php_suppresses_default_not_installed() {
        let mut r = healthy();
        r.php.clear();
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(cs.contains(&DiagnosisCode::NoPhpInstalled));
        assert!(!cs.contains(&DiagnosisCode::DefaultPhpNotInstalled));
    }

    #[test]
    fn default_not_installed_when_other_versions_present() {
        let mut r = healthy();
        r.php[0].version = PhpVersion::new(8, 4);
        let cs = codes(&diagnose(&r, None, &[], None));
        assert!(cs.contains(&DiagnosisCode::DefaultPhpNotInstalled));
        assert!(!cs.contains(&DiagnosisCode::NoPhpInstalled));
    }

    #[test]
    fn failed_pool_is_fail_and_auto_fixable() {
        let mut r = healthy();
        r.php[0].state = PoolRunState::Failed;
        let ds = diagnose(&r, None, &[], None);
        assert!(codes(&ds).contains(&DiagnosisCode::FpmPoolFailed));
        assert!(ds
            .iter()
            .any(|d| d.code == DiagnosisCode::FpmPoolFailed && d.severity == Severity::Fail));
        assert_eq!(
            plan_auto_fixes(&r),
            vec![FixAction::RestartFpm(PhpVersion::new(8, 5))]
        );
        assert!(is_auto_fixable(DiagnosisCode::FpmPoolFailed));
        assert!(!is_auto_fixable(DiagnosisCode::CaNotTrusted));
    }

    #[test]
    fn php_ca_untrusted_warns_and_plans_rebuild() {
        let mut r = healthy();
        r.ca.php_trusts_ca = Some(false);
        let ds = diagnose(&r, None, &[], None);
        assert!(ds
            .iter()
            .any(|d| d.code == DiagnosisCode::PhpCaNotTrusted && d.severity == Severity::Warn));
        assert!(plan_auto_fixes(&r).contains(&FixAction::RebuildPhpCaBundle));
        assert!(is_auto_fixable(DiagnosisCode::PhpCaNotTrusted));
    }

    #[test]
    fn php_ca_none_or_true_emits_no_finding() {
        let mut r = healthy();
        r.ca.php_trusts_ca = None;
        assert!(!codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::PhpCaNotTrusted));
        r.ca.php_trusts_ca = Some(true);
        assert!(!codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::PhpCaNotTrusted));
        assert!(!plan_auto_fixes(&r).contains(&FixAction::RebuildPhpCaBundle));
    }

    #[test]
    fn update_available_is_informational_and_still_all_good() {
        let mut r = healthy();
        r.php[0].update_available = Some("8.5.7".into());
        let ds = diagnose(&r, None, &[], None);
        let cs = codes(&ds);
        assert!(cs.contains(&DiagnosisCode::PhpUpdateAvailable));
        assert!(cs.contains(&DiagnosisCode::AllGood));
    }

    #[test]
    fn no_sites_is_informational() {
        let mut r = healthy();
        r.sites = SiteCounts::default();
        assert!(codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::NoSites));
    }

    #[test]
    fn problems_suppress_all_good() {
        let mut r = healthy();
        r.ca.trusted_system = Some(false);
        assert!(!codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::AllGood));
    }

    #[test]
    fn bin_dir_not_on_path_warns_only_on_some_true() {
        let r = healthy();
        let on = codes(&diagnose(&r, Some(true), &[], None));
        assert!(on.contains(&DiagnosisCode::BinDirNotOnPath));
        assert!(!on.contains(&DiagnosisCode::AllGood));
        assert!(
            !codes(&diagnose(&r, Some(false), &[], None)).contains(&DiagnosisCode::BinDirNotOnPath)
        );
        assert!(!codes(&diagnose(&r, None, &[], None)).contains(&DiagnosisCode::BinDirNotOnPath));
    }

    #[test]
    fn outbound_proxy_findings_table() {
        let label = Some("http://u:***@proxy:8080 (manual setting)".to_owned());
        let cases: [(Option<OutboundProxyProbe>, &[DiagnosisCode]); 6] = [
            (None, &[DiagnosisCode::AllGood]),
            (
                Some(OutboundProxyProbe {
                    proxy: label.clone(),
                    reachable: Some(true),
                    pac_unsupported: false,
                }),
                &[DiagnosisCode::AllGood],
            ),
            (
                Some(OutboundProxyProbe {
                    proxy: label.clone(),
                    reachable: Some(false),
                    pac_unsupported: false,
                }),
                &[DiagnosisCode::OutboundProxyUnreachable],
            ),
            (
                Some(OutboundProxyProbe {
                    proxy: label.clone(),
                    reachable: None,
                    pac_unsupported: false,
                }),
                &[DiagnosisCode::AllGood],
            ),
            (
                Some(OutboundProxyProbe {
                    proxy: None,
                    reachable: None,
                    pac_unsupported: true,
                }),
                &[DiagnosisCode::OutboundProxyPacUnsupported],
            ),
            (
                Some(OutboundProxyProbe {
                    proxy: None,
                    reachable: None,
                    pac_unsupported: false,
                }),
                &[DiagnosisCode::AllGood],
            ),
        ];
        for (probe, expected) in cases {
            let ds = diagnose(&healthy(), None, &[], probe.as_ref());
            assert_eq!(codes(&ds), expected, "{probe:?}");
        }
        let probe = OutboundProxyProbe {
            proxy: label,
            reachable: Some(false),
            pac_unsupported: false,
        };
        let ds = diagnose(&healthy(), None, &[], Some(&probe));
        let finding = ds.first().unwrap();
        assert!(finding.detail.contains("http://u:***@proxy:8080"));
        assert_eq!(finding.remedy.as_deref(), Some("yerd network proxy test"));
    }

    /// A report whose language is French renders every finding in French,
    /// while command remedies stay as typed.
    #[test]
    fn a_french_report_yields_french_findings() {
        let mut report = healthy();
        report.language = Some(Language::Fr);
        let ds = diagnose(&report, None, &[], None);
        assert_eq!(
            ds.first().unwrap().title,
            "Toutes les vérifications ont réussi"
        );

        report.php.clear();
        report.ca.trusted_system = Some(false);
        let ds = diagnose(&report, Some(true), &[], None);
        let titles: Vec<&str> = ds.iter().map(|d| d.title.as_str()).collect();
        assert!(
            titles.contains(&"Autorité de certification locale non approuvée"),
            "{titles:?}"
        );
        assert!(
            titles.contains(&"Aucune version de PHP installée"),
            "{titles:?}"
        );
        let path = ds
            .iter()
            .find(|d| d.code == DiagnosisCode::BinDirNotOnPath)
            .unwrap();
        assert_eq!(path.remedy.as_deref(), Some("yerd path install"));

        report.language = Some(Language::En);
        let ds = diagnose(&report, None, &[], None);
        let titles: Vec<&str> = ds.iter().map(|d| d.title.as_str()).collect();
        assert!(titles.contains(&"Local CA not trusted"), "{titles:?}");
    }
}
