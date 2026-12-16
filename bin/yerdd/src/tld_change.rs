//! `SetTld`: the daemon's side of changing the TLD Yerd serves.
//!
//! The elevated `yerd tld set` drives the stages around its privileged resolver
//! installs: `Check` validates with no side effects, `Prepare` also makes the
//! DNS responder answer the new TLD (the `NetworkManager` install probe needs
//! that), `Commit` persists the retargeted config and re-execs once both
//! resolver steps are proven, and `Abort` disarms `Prepare` after a failure.
//! The config, the resolvers and the running daemon stay on the old TLD until
//! `Commit` succeeds.

use yerd_ipc::{Response, TldChangeStage};

use crate::state::DaemonState;

/// Run one stage of a TLD change to `raw`.
#[cfg(unix)]
pub async fn set_tld(raw: &str, phase: TldChangeStage, state: &DaemonState) -> Response {
    unix::set_tld(raw, phase, state).await
}

/// TLD changes need the unix resolver flow; elsewhere they are refused.
#[cfg(not(unix))]
pub async fn set_tld(_raw: &str, _phase: TldChangeStage, state: &DaemonState) -> Response {
    crate::ipc_server::internal(yerd_i18n::tr!(state.lang(), "daemon-tld-unsupported"))
}

/// How long the doctor waits for the probe name to resolve.
const LOOKUP_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);

/// Gather the TLD-resolution inputs for [`yerd_doctor::tld_findings`]: Yerd's
/// resolver files on disk, what the probe name under the configured TLD
/// resolves to, and the addresses that count as this machine (loopback, plus
/// the LAN IP in LAN mode).
///
/// `report` is the status the findings are computed from. The lookup only
/// runs when [`yerd_doctor::tld_lookup_needed`] says its answer can matter;
/// otherwise it is [`yerd_doctor::ProbeLookup::Unknown`]. A resolver scan
/// that fails, even partly, is [`yerd_doctor::ResolverScan::Failed`].
pub async fn doctor_probe(
    state: &DaemonState,
    report: &yerd_ipc::StatusReport,
) -> yerd_doctor::TldResolutionProbe {
    let addr = state.dns_addr;
    let resolver = std::sync::Arc::clone(&state.resolver);
    let resolvers = match tokio::task::spawn_blocking(move || resolver.yerd_resolvers(addr)).await {
        Ok(Ok(found)) => yerd_doctor::ResolverScan::Listed(
            found
                .into_iter()
                .map(|r| (r.tld, r.path.display().to_string()))
                .collect(),
        ),
        _ => yerd_doctor::ResolverScan::Failed,
    };
    let lookup = if yerd_doctor::tld_lookup_needed(report) {
        let host = format!(
            "{}.{}",
            yerd_platform::pure::dns_probe::PROBE_LABEL,
            report.tld
        );
        probe_lookup(state, host).await
    } else {
        yerd_doctor::ProbeLookup::Unknown
    };
    let mut expected = vec![
        std::net::IpAddr::from(std::net::Ipv4Addr::LOCALHOST),
        std::net::IpAddr::from(std::net::Ipv6Addr::LOCALHOST),
    ];
    expected.extend(state.lan_ip.map(std::net::IpAddr::from));
    yerd_doctor::TldResolutionProbe {
        resolvers,
        lookup,
        expected,
    }
}

/// Look `host` up through the system resolver, at most one lookup at a time.
/// While an earlier lookup is still running (it outlives its timeout, since a
/// blocking `getaddrinfo` can't be cancelled) the result is
/// [`yerd_doctor::ProbeLookup::Unknown`] and no new lookup starts. A lookup
/// that times out is `Unknown` too, so a slow resolver is never reported as
/// broken; only a lookup that finished without an address is `Failed`.
async fn probe_lookup(state: &DaemonState, host: String) -> yerd_doctor::ProbeLookup {
    use std::sync::atomic::Ordering;
    if state.tld_lookup_in_flight.swap(true, Ordering::AcqRel) {
        return yerd_doctor::ProbeLookup::Unknown;
    }
    let in_flight = InFlight(std::sync::Arc::clone(&state.tld_lookup_in_flight));
    let resolver = std::sync::Arc::clone(&state.resolver);
    let task = tokio::task::spawn_blocking(move || {
        let _in_flight = in_flight;
        resolver.lookup(&host)
    });
    match tokio::time::timeout(LOOKUP_TIMEOUT, task).await {
        Ok(Ok(Some(ips))) if !ips.is_empty() => yerd_doctor::ProbeLookup::Resolved(ips),
        Ok(Ok(_)) => yerd_doctor::ProbeLookup::Failed,
        Ok(Err(_)) | Err(_) => yerd_doctor::ProbeLookup::Unknown,
    }
}

/// Clears the single-flight flag when the blocking lookup ends, including by
/// a panic.
struct InFlight(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl Drop for InFlight {
    fn drop(&mut self) {
        self.0.store(false, std::sync::atomic::Ordering::Release);
    }
}

/// Add the TLD findings to a `diagnose` result. `diagnose` appends its
/// all-good line when it saw no problem, so that line goes once a TLD finding
/// joins.
pub fn merge_doctor_findings(
    items: &mut Vec<yerd_ipc::Diagnosis>,
    extra: Vec<yerd_ipc::Diagnosis>,
) {
    if extra.is_empty() {
        return;
    }
    items.retain(|d| d.code != yerd_ipc::DiagnosisCode::AllGood);
    items.extend(extra);
}

#[cfg(unix)]
mod unix {
    use std::net::SocketAddr;
    use std::sync::Arc;

    use yerd_core::{CoreError, Tld, TldErrorReason};
    use yerd_i18n::tr;
    use yerd_ipc::{ErrorCode, Response, TldChangeStage};

    use crate::state::DaemonState;

    pub(super) async fn set_tld(raw: &str, phase: TldChangeStage, state: &DaemonState) -> Response {
        if phase == TldChangeStage::Abort {
            return abort(raw, state).await;
        }
        let new = match Tld::new_selectable(raw) {
            Ok(tld) => tld,
            Err(e) => return invalid(rejection_message(state, raw, &e)),
        };
        let mut cfg = state.config.lock().await;
        let old = cfg.tld.clone();
        if new == old {
            return invalid(tr!(
                state.lang(),
                "daemon-tld-unchanged",
                tld = new.as_str()
            ));
        }
        if cfg.dns_port != state.dns_addr.port() {
            return invalid(tr!(
                state.lang(),
                "daemon-tld-dns-port-pending",
                saved = cfg.dns_port.to_string(),
                running = state.dns_addr.port().to_string()
            ));
        }
        if let Some(port) = state.dns_unbound {
            return invalid(tr!(
                state.lang(),
                "daemon-tld-dns-unbound",
                port = port.to_string()
            ));
        }
        let candidate = match cfg.with_tld(&new) {
            Ok(candidate) => candidate,
            Err(e) => {
                return invalid(tr!(
                    state.lang(),
                    "daemon-tld-config-conflict",
                    error = e.to_string()
                ))
            }
        };
        if phase == TldChangeStage::Commit {
            if state.dns_pending_tld.get().as_ref() != Some(&new) {
                return elevation_required(tr!(
                    state.lang(),
                    "daemon-tld-not-prepared",
                    tld = new.as_str()
                ));
            }
            let new_installed = probe_installed(state, &new).await;
            if new_installed != Some(true) {
                return elevation_required(tr!(
                    state.lang(),
                    "daemon-tld-resolver-missing",
                    tld = new.as_str()
                ));
            }
            let old_installed = probe_installed(state, &old).await;
            if old_installed != Some(false) {
                return elevation_required(tr!(
                    state.lang(),
                    "daemon-tld-old-resolver-present",
                    tld = old.as_str()
                ));
            }
            if let Err(e) = candidate.save(&state.config_path) {
                return crate::ipc_server::internal(tr!(
                    state.lang(),
                    "daemon-ipc-config-save-failed",
                    error = e.to_string()
                ));
            }
            *cfg = candidate;
            drop(cfg);
            state
                .restart_requested
                .store(true, std::sync::atomic::Ordering::Release);
            tracing::info!(old = %old, new = %new, "tld changed, restarting");
            return Response::Ok;
        }
        if old == Tld::default() && probe_installed(state, &old).await != Some(true) {
            return elevation_required(tr!(
                state.lang(),
                "daemon-tld-not-elevated",
                tld = old.as_str()
            ));
        }
        if phase == TldChangeStage::Prepare {
            state.dns_pending_tld.set(Some(new));
        }
        drop(cfg);
        Response::Ok
    }

    /// Clears the pending TLD only when it still holds the one being aborted,
    /// so a stale abort cannot disarm a different change in flight. Holds the
    /// config lock like `Commit` does, so once an `Abort` has returned a
    /// delayed `Commit` for the same TLD finds the slot empty and refuses. A
    /// change that already committed keeps its pending TLD: the CLI aborts
    /// after a lost `Commit` reply, and the responder must keep answering the
    /// new TLD until the restart.
    async fn abort(raw: &str, state: &DaemonState) -> Response {
        let Ok(target) = Tld::new(raw) else {
            return Response::Ok;
        };
        let cfg = state.config.lock().await;
        if cfg.tld != target {
            state.dns_pending_tld.clear_if(&target);
        }
        drop(cfg);
        Response::Ok
    }

    async fn probe_installed(state: &DaemonState, tld: &Tld) -> Option<bool> {
        let resolver = Arc::clone(&state.resolver);
        let tld = tld.as_str().to_owned();
        let addr: SocketAddr = state.dns_addr;
        tokio::task::spawn_blocking(move || resolver.is_installed(&tld, addr).ok())
            .await
            .ok()
            .flatten()
    }

    fn rejection_message(state: &DaemonState, raw: &str, e: &CoreError) -> String {
        match e {
            CoreError::InvalidTld {
                reason: TldErrorReason::PublicSuffix,
                ..
            } => tr!(state.lang(), "daemon-tld-public", tld = raw),
            CoreError::InvalidTld {
                reason: TldErrorReason::Reserved,
                ..
            } => tr!(state.lang(), "daemon-tld-reserved", tld = raw),
            CoreError::InvalidTld {
                reason: TldErrorReason::Numeric,
                ..
            } => tr!(state.lang(), "daemon-tld-numeric", tld = raw),
            CoreError::InvalidTld {
                reason: TldErrorReason::Punycode,
                ..
            } => tr!(state.lang(), "daemon-tld-punycode", tld = raw),
            _ => tr!(state.lang(), "daemon-tld-invalid", tld = raw),
        }
    }

    fn invalid(message: String) -> Response {
        Response::Error {
            code: ErrorCode::InvalidSetting,
            message,
        }
    }

    fn elevation_required(message: String) -> Response {
        Response::Error {
            code: ErrorCode::TldElevationRequired,
            message,
        }
    }
}

#[cfg(all(test, unix))]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::atomic::Ordering;
    use std::sync::Arc;

    use yerd_core::Tld;
    use yerd_ipc::{ErrorCode, Request, Response, TldChangeStage};
    use yerd_platform::FakeResolverInstaller;

    use crate::ipc_server::respond;
    use crate::state::DaemonState;
    use crate::test_support::state_in;

    fn installed(tlds: &[&str]) -> Arc<FakeResolverInstaller> {
        Arc::new(FakeResolverInstaller {
            installed: tlds
                .iter()
                .map(|t| (*t).to_owned())
                .collect::<BTreeSet<_>>(),
            ..FakeResolverInstaller::default()
        })
    }

    async fn send(state: DaemonState, tld: &str, phase: TldChangeStage) -> (Response, DaemonState) {
        let state = Arc::new(state);
        let resp = respond(
            Request::SetTld {
                tld: tld.to_owned(),
                stage: phase,
            },
            &state,
        )
        .await;
        (resp, Arc::into_inner(state).unwrap())
    }

    fn code(resp: &Response) -> Option<ErrorCode> {
        match resp {
            Response::Error { code, .. } => Some(*code),
            _ => None,
        }
    }

    async fn on_tld(state: &DaemonState, tld: &str) {
        let mut cfg = state.config.lock().await;
        cfg.tld = Tld::new(tld).unwrap();
        cfg.save(&state.config_path).unwrap();
    }

    #[tokio::test]
    async fn check_from_test_needs_its_resolver() {
        let tmp = tempfile::tempdir().unwrap();
        let mut state = state_in(tmp.path());
        state.resolver = installed(&[]);
        let (resp, _) = send(state, "yerd", TldChangeStage::Check).await;
        assert_eq!(code(&resp), Some(ErrorCode::TldElevationRequired));
    }

    #[tokio::test]
    async fn reset_to_test_skips_the_gate_from_a_custom_tld() {
        let tmp = tempfile::tempdir().unwrap();
        let mut state = state_in(tmp.path());
        state.resolver = installed(&[]);
        on_tld(&state, "yerd").await;
        let (resp, _) = send(state, "test", TldChangeStage::Check).await;
        assert_eq!(resp, Response::Ok);
    }

    #[tokio::test]
    async fn invalid_public_reserved_and_unchanged_are_invalid_setting() {
        for tld in [
            "com",
            "localhost",
            "local",
            "dev.test",
            "a_b",
            "test",
            "123",
            "0x1f",
            "xn--zz",
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let state = state_in(tmp.path());
            let (resp, state) = send(state, tld, TldChangeStage::Check).await;
            assert_eq!(code(&resp), Some(ErrorCode::InvalidSetting), "{tld}");
            assert_eq!(state.dns_pending_tld.get(), None, "{tld}");
        }
    }

    #[tokio::test]
    async fn config_conflict_is_invalid_setting() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        state.config.lock().await.proxies.push(
            yerd_core::ProxySite::new(
                "api",
                yerd_core::UpstreamTarget::from_url_str("http://api.yerd:8080").unwrap(),
            )
            .unwrap(),
        );
        let (resp, _) = send(state, "yerd", TldChangeStage::Check).await;
        assert_eq!(code(&resp), Some(ErrorCode::InvalidSetting));
    }

    #[tokio::test]
    async fn check_has_no_side_effects_and_prepare_arms_pending() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        let (resp, state) = send(state, "yerd", TldChangeStage::Check).await;
        assert_eq!(resp, Response::Ok);
        assert_eq!(state.dns_pending_tld.get(), None);

        let (resp, state) = send(state, "yerd", TldChangeStage::Prepare).await;
        assert_eq!(resp, Response::Ok);
        assert_eq!(state.dns_pending_tld.get(), Some(Tld::new("yerd").unwrap()));
    }

    #[tokio::test]
    async fn abort_clears_only_a_matching_pending_tld() {
        let tmp = tempfile::tempdir().unwrap();
        let state = state_in(tmp.path());
        state.dns_pending_tld.set(Some(Tld::new("yerd").unwrap()));

        let (resp, state) = send(state, "other", TldChangeStage::Abort).await;
        assert_eq!(resp, Response::Ok);
        assert_eq!(state.dns_pending_tld.get(), Some(Tld::new("yerd").unwrap()));

        let (resp, state) = send(state, "yerd", TldChangeStage::Abort).await;
        assert_eq!(resp, Response::Ok);
        assert_eq!(state.dns_pending_tld.get(), None);
    }

    #[tokio::test]
    async fn abort_after_a_commit_keeps_the_committed_tld_answering() {
        let tmp = tempfile::tempdir().unwrap();
        let mut state = state_in(tmp.path());
        state.dns_pending_tld.set(Some(Tld::new("yerd").unwrap()));
        state.resolver = installed(&["yerd"]);
        let (resp, state) = send(state, "yerd", TldChangeStage::Commit).await;
        assert_eq!(resp, Response::Ok);

        let (resp, state) = send(state, "yerd", TldChangeStage::Abort).await;
        assert_eq!(resp, Response::Ok);
        assert_eq!(state.dns_pending_tld.get(), Some(Tld::new("yerd").unwrap()));
        assert_eq!(state.config.lock().await.tld.as_str(), "yerd");
    }

    #[tokio::test]
    async fn commit_refused_unless_prepared_and_after_abort() {
        let tmp = tempfile::tempdir().unwrap();
        let mut state = state_in(tmp.path());
        state.config.lock().await.save(&state.config_path).unwrap();
        state.resolver = installed(&["yerd"]);
        let (resp, state) = send(state, "yerd", TldChangeStage::Commit).await;
        assert_eq!(code(&resp), Some(ErrorCode::TldElevationRequired));

        state.dns_pending_tld.set(Some(Tld::new("yerd").unwrap()));
        let (resp, state) = send(state, "yerd", TldChangeStage::Abort).await;
        assert_eq!(resp, Response::Ok);
        let (resp, state) = send(state, "yerd", TldChangeStage::Commit).await;
        assert_eq!(code(&resp), Some(ErrorCode::TldElevationRequired));
        let on_disk = yerd_config::Config::load(&state.config_path).unwrap();
        assert_eq!(on_disk.tld.as_str(), "test");
        assert!(!state.restart_requested.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn a_pending_dns_port_change_refuses_every_stage() {
        for phase in [
            TldChangeStage::Check,
            TldChangeStage::Prepare,
            TldChangeStage::Commit,
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let mut state = state_in(tmp.path());
            state.resolver = installed(&["yerd"]);
            state.dns_pending_tld.set(Some(Tld::new("yerd").unwrap()));
            state.config.lock().await.dns_port = state.dns_addr.port() + 1;
            let (resp, state) = send(state, "yerd", phase).await;
            assert_eq!(code(&resp), Some(ErrorCode::InvalidSetting), "{phase:?}");
            assert!(
                !state.restart_requested.load(Ordering::Acquire),
                "{phase:?}"
            );
        }
    }

    struct BlockingLookup {
        release: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
        calls: std::sync::atomic::AtomicUsize,
    }

    impl yerd_platform::ResolverInstaller for BlockingLookup {
        fn install(
            &self,
            _: &str,
            _: std::net::SocketAddr,
        ) -> Result<(), yerd_platform::PlatformError> {
            Ok(())
        }

        fn uninstall(&self, _: &str) -> Result<(), yerd_platform::PlatformError> {
            Ok(())
        }

        fn is_installed(
            &self,
            _: &str,
            _: std::net::SocketAddr,
        ) -> Result<bool, yerd_platform::PlatformError> {
            Ok(true)
        }

        fn lookup(&self, _: &str) -> Option<Vec<std::net::IpAddr>> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let _ = self.release.lock().unwrap().recv();
            Some(vec![std::net::IpAddr::from([127, 0, 0, 1])])
        }
    }

    #[tokio::test]
    async fn a_stuck_probe_lookup_is_never_started_twice() {
        let tmp = tempfile::tempdir().unwrap();
        let mut state = state_in(tmp.path());
        let (release, rx) = std::sync::mpsc::channel();
        let fake = Arc::new(BlockingLookup {
            release: std::sync::Mutex::new(rx),
            calls: std::sync::atomic::AtomicUsize::new(0),
        });
        state.resolver =
            Arc::clone(&fake) as Arc<dyn yerd_platform::ResolverInstaller + Send + Sync>;

        let report = crate::ipc_server::build_status_report(&state).await;
        assert!(yerd_doctor::tld_lookup_needed(&report));

        let first = super::doctor_probe(&state, &report).await;
        assert_eq!(first.lookup, yerd_doctor::ProbeLookup::Unknown);
        assert!(state.tld_lookup_in_flight.load(Ordering::Acquire));

        let second = super::doctor_probe(&state, &report).await;
        assert_eq!(second.lookup, yerd_doctor::ProbeLookup::Unknown);
        assert_eq!(fake.calls.load(Ordering::SeqCst), 1);

        release.send(()).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while state.tld_lookup_in_flight.load(Ordering::Acquire) {
            assert!(std::time::Instant::now() < deadline, "flag never cleared");
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }

        release.send(()).unwrap();
        let third = super::doctor_probe(&state, &report).await;
        assert_eq!(
            third.lookup,
            yerd_doctor::ProbeLookup::Resolved(vec![std::net::IpAddr::from([127, 0, 0, 1])])
        );
        assert_eq!(fake.calls.load(Ordering::SeqCst), 2);
        assert!(!state.tld_lookup_in_flight.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn doctor_probe_skips_the_lookup_unless_it_can_matter_and_keeps_scan_failures() {
        let tmp = tempfile::tempdir().unwrap();
        let mut state = state_in(tmp.path());
        let fake = Arc::new(CountingLookup::default());
        state.resolver =
            Arc::clone(&fake) as Arc<dyn yerd_platform::ResolverInstaller + Send + Sync>;
        let mut report = crate::ipc_server::build_status_report(&state).await;
        let cases = [
            (Some(true), None, None, true),
            (Some(false), None, None, false),
            (None, None, None, false),
            (Some(true), Some("127.0.0.1:53".to_owned()), None, false),
            (Some(true), None, Some(1053), false),
        ];
        for (installed, points_to, unbound, runs) in cases {
            report.resolver_installed = installed;
            report.resolver_points_to = points_to;
            report.dns_unbound = unbound;
            let before = fake.calls.load(Ordering::SeqCst);
            let probe = super::doctor_probe(&state, &report).await;
            let ran = fake.calls.load(Ordering::SeqCst) > before;
            assert_eq!(ran, runs, "{installed:?}");
            let expected = if runs {
                yerd_doctor::ProbeLookup::Failed
            } else {
                yerd_doctor::ProbeLookup::Unknown
            };
            assert_eq!(probe.lookup, expected, "{installed:?}");
            assert_eq!(probe.resolvers, yerd_doctor::ResolverScan::Failed);
        }
    }

    #[derive(Default)]
    struct CountingLookup {
        calls: std::sync::atomic::AtomicUsize,
    }

    impl yerd_platform::ResolverInstaller for CountingLookup {
        fn install(
            &self,
            _: &str,
            _: std::net::SocketAddr,
        ) -> Result<(), yerd_platform::PlatformError> {
            Ok(())
        }

        fn uninstall(&self, _: &str) -> Result<(), yerd_platform::PlatformError> {
            Ok(())
        }

        fn is_installed(
            &self,
            _: &str,
            _: std::net::SocketAddr,
        ) -> Result<bool, yerd_platform::PlatformError> {
            Ok(true)
        }

        fn yerd_resolvers(
            &self,
            _: std::net::SocketAddr,
        ) -> Result<Vec<yerd_platform::InstalledResolver>, yerd_platform::PlatformError> {
            Err(yerd_platform::PlatformError::Unsupported {
                operation: yerd_platform::error::ops::YERD_RESOLVERS,
            })
        }

        fn lookup(&self, _: &str) -> Option<Vec<std::net::IpAddr>> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Some(Vec::new())
        }
    }

    #[tokio::test]
    async fn an_unbound_dns_responder_refuses_every_stage() {
        for phase in [
            TldChangeStage::Check,
            TldChangeStage::Prepare,
            TldChangeStage::Commit,
        ] {
            let tmp = tempfile::tempdir().unwrap();
            let mut state = state_in(tmp.path());
            state.resolver = installed(&["test", "yerd"]);
            state.dns_unbound = Some(1053);
            let (resp, state) = send(state, "yerd", phase).await;
            assert_eq!(code(&resp), Some(ErrorCode::InvalidSetting), "{phase:?}");
            let Response::Error { message, .. } = &resp else {
                panic!("{phase:?}: {resp:?}");
            };
            assert!(message.contains("1053"), "{message}");
            assert_eq!(state.dns_pending_tld.get(), None, "{phase:?}");
            assert!(
                !state.restart_requested.load(Ordering::Acquire),
                "{phase:?}"
            );
        }
    }

    #[tokio::test]
    async fn commit_refused_when_new_resolver_missing() {
        let tmp = tempfile::tempdir().unwrap();
        let mut state = state_in(tmp.path());
        state.dns_pending_tld.set(Some(Tld::new("yerd").unwrap()));
        state.resolver = installed(&[]);
        let (resp, state) = send(state, "yerd", TldChangeStage::Commit).await;
        assert_eq!(code(&resp), Some(ErrorCode::TldElevationRequired));
        assert!(!state.restart_requested.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn commit_refused_while_old_resolver_present() {
        let tmp = tempfile::tempdir().unwrap();
        let mut state = state_in(tmp.path());
        state.dns_pending_tld.set(Some(Tld::new("yerd").unwrap()));
        state.config.lock().await.save(&state.config_path).unwrap();
        state.resolver = installed(&["test", "yerd"]);
        let (resp, state) = send(state, "yerd", TldChangeStage::Commit).await;
        assert_eq!(code(&resp), Some(ErrorCode::TldElevationRequired));
        let on_disk = yerd_config::Config::load(&state.config_path).unwrap();
        assert_eq!(on_disk.tld.as_str(), "test");
        assert_eq!(state.config.lock().await.tld.as_str(), "test");
        assert!(!state.restart_requested.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn successful_commit_persists_rewrites_and_requests_restart() {
        let tmp = tempfile::tempdir().unwrap();
        let mut state = state_in(tmp.path());
        state.dns_pending_tld.set(Some(Tld::new("yerd").unwrap()));
        state.config.lock().await.tunnel.passwords = BTreeMap::from([
            ("blog.test".to_owned(), "secret-one".to_owned()),
            ("shop".to_owned(), "secret-two".to_owned()),
        ]);
        state.resolver = installed(&["yerd"]);
        let (resp, state) = send(state, "yerd", TldChangeStage::Commit).await;
        assert_eq!(resp, Response::Ok);
        let on_disk = yerd_config::Config::load(&state.config_path).unwrap();
        assert_eq!(on_disk.tld.as_str(), "yerd");
        assert_eq!(
            on_disk.tunnel.passwords,
            BTreeMap::from([
                ("blog.yerd".to_owned(), "secret-one".to_owned()),
                ("shop".to_owned(), "secret-two".to_owned()),
            ])
        );
        assert_eq!(state.config.lock().await.tld.as_str(), "yerd");
        assert!(state.restart_requested.load(Ordering::Acquire));
    }
}
