//! `yerd elevate` / `yerd unelevate` - one-shot privileged setup, run via sudo.
//!
//! The CLI runs as root **only to orchestrate**: it fetches read-only facts
//! from the invoking user's running daemon (over that user's socket, located
//! from `SUDO_UID`), then spawns the audited `yerd-helper` for each privileged
//! operation. The helper independently re-validates every argument; this module
//! additionally (a) derives the `yerdd` binary from its own trusted
//! `current_exe` sibling - never from the daemon - and (b) owner-checks the CA
//! path before trusting it. The daemon itself is never restarted as root.

#[cfg(not(unix))]
pub async fn run_elevate(
    _target: Option<crate::cli::ElevateTarget>,
    _undo: bool,
) -> std::process::ExitCode {
    eprintln!("yerd: {}", crate::t!("cli-system-elevate-unix-only"));
    std::process::ExitCode::from(78)
}

#[cfg(unix)]
pub use unix_impl::run_elevate;

/// `yerd tld set|reset` needs the Unix resolver flow.
#[cfg(not(unix))]
pub async fn run_tld_change(_action: &crate::cli::TldAction) -> std::process::ExitCode {
    eprintln!("yerd: {}", crate::t!("cli-system-elevate-unix-only"));
    std::process::ExitCode::from(78)
}

#[cfg(unix)]
pub use unix_impl::run_tld_change;

// Small Unix helpers reused by `crate::uninstall` (root detection, the invoking
// user's uid under sudo, sibling-binary resolution, and the audited helper
// spawn) so the full-uninstall flow can revert the elevated system changes
// without a running daemon.
#[cfg(unix)]
pub(crate) use unix_impl::{is_root, sibling_binaries, spawn_helper, sudo_uid};

#[cfg(unix)]
mod unix_impl {
    use std::net::SocketAddr;
    use std::path::{Path, PathBuf};
    use std::process::{Command, ExitCode};

    use yerd_ipc::{Request, Response, TldChangeStage};
    use yerd_platform::{CaFingerprint, HelperInvocation};

    use crate::cli::{ElevateTarget, TldAction};
    use crate::error::ClientError;
    use crate::transport;

    /// Read-only daemon facts needed to drive the helper.
    struct Facts {
        dns_addr: SocketAddr,
        /// Configured DNS port when the daemon is running without a bound DNS
        /// responder.
        dns_unbound: Option<u16>,
        /// Status lookup failure, scoped to resolver installation so unrelated
        /// elevation targets can still proceed.
        dns_health_error: Option<String>,
        tld: String,
        ca_path: PathBuf,
        ca_fingerprint: String,
        /// Rootless ports the daemon bound; the macOS port forwarder maps
        /// 80 → `http_port` and 443 → `https_port`. Unused on Linux (setcap
        /// binds the privileged ports directly).
        #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
        http_port: u16,
        #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
        https_port: u16,
        /// The host's LAN IPv4 when LAN mode is on. The macOS `elevate lan`
        /// arm requires it as proof LAN mode is on; unused on Linux (setcap
        /// covers the wildcard privileged bind directly).
        #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
        lan_ip: Option<std::net::Ipv4Addr>,
        /// The user who ran sudo (from `SUDO_UID`), whom the macOS port
        /// forwarder runs as. Unused on Linux.
        #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
        invoking_uid: Option<u32>,
        /// The invoking user's daemon socket that answered, so a multi-step
        /// flow keeps talking to the same daemon.
        sock: PathBuf,
        /// The daemon's `boot_id` from the `Status` reply, when it was fetched.
        boot_id: Option<u64>,
    }

    /// Expand an optional target into the concrete list (None = all, in
    /// trust → resolver → ports order).
    fn targets(target: Option<ElevateTarget>) -> Vec<ElevateTarget> {
        match target {
            Some(t) => vec![t],
            None => vec![
                ElevateTarget::Trust,
                ElevateTarget::Resolver,
                ElevateTarget::Ports,
            ],
        }
    }

    /// Entry point. Returns the process exit code; prints progress/errors.
    pub async fn run_elevate(target: Option<ElevateTarget>, undo: bool) -> ExitCode {
        if !is_root() {
            eprintln!("yerd: {}", crate::t!("cli-system-elevate-needs-root"));
            return ExitCode::from(77);
        }

        let concrete_targets = targets(target);
        let needs_dns_health = !undo && concrete_targets.contains(&ElevateTarget::Resolver);
        let facts = match fetch_facts(needs_dns_health).await {
            Ok(f) => f,
            Err(e) => {
                eprintln!("yerd: {e}");
                return ExitCode::from(69);
            }
        };

        let (helper, yerdd) = match sibling_binaries() {
            Ok(pair) => pair,
            Err(e) => {
                eprintln!("yerd: {e}");
                return ExitCode::from(74);
            }
        };

        let mut any_failed = false;
        let mut trust_applied = false;
        for t in concrete_targets {
            match run_one(t, &facts, &helper, &yerdd, undo) {
                Ok(()) => {
                    if t == ElevateTarget::Trust {
                        trust_applied = true;
                    }
                }
                Err(e) => {
                    eprintln!(
                        "    {}",
                        crate::t!("cli-system-elevate-failed", error = e.to_string())
                    );
                    any_failed = true;
                }
            }
        }
        if trust_applied {
            report_browser_trust(undo).await;
        }
        if any_failed {
            ExitCode::from(1)
        } else {
            ExitCode::SUCCESS
        }
    }

    /// A TLD change from `old` to `new`, with Yerd's DNS responder at `addr`.
    #[derive(Debug, Clone)]
    pub(crate) struct TldChange {
        pub(crate) old: String,
        pub(crate) new: String,
        pub(crate) addr: SocketAddr,
    }

    /// One forward step of a TLD change, in the order it runs.
    #[derive(Debug, Clone)]
    pub(crate) enum TldStep {
        /// `SetTld { Check }`: validate with no side effects.
        Check,
        /// `SetTld { Prepare }`: make the DNS responder also answer the new TLD.
        Prepare,
        /// Install the resolver for the new TLD.
        InstallNew(HelperInvocation),
        /// Remove the resolver for the old TLD.
        UninstallOld(HelperInvocation),
        /// `SetTld { Commit }`: save and re-exec on the new TLD.
        Commit,
    }

    /// Which forward step failed, and for an ambiguous commit what the
    /// follow-up `DaemonInfo` poll saw.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum TldFailure {
        /// `Prepare` failed or its reply was lost.
        Prepare,
        /// The new resolver's install failed.
        InstallNew,
        /// The old resolver's removal failed.
        UninstallOld,
        /// The daemon refused `Commit` with an explicit error.
        CommitRejected,
        /// The `Commit` reply was lost; `Abort` then `DaemonInfo` found the
        /// daemon on this TLD.
        CommitAmbiguous(CommitPoll),
    }

    /// What `DaemonInfo` reported after a lost `Commit` reply and an
    /// acknowledged `Abort`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum CommitPoll {
        /// The daemon reports the new TLD: the commit landed.
        ReportsNew,
        /// The daemon reports the old TLD. The `Abort` already cleared the
        /// pending slot under the config lock, so a delayed `Commit` can no
        /// longer apply.
        ReportsOld,
        /// No proof before the deadline (or a third TLD): unknown.
        Unknown,
    }

    /// One undo step after a failure.
    #[derive(Debug, Clone)]
    pub(crate) enum RollbackStep {
        /// Run this helper invocation.
        Helper(HelperInvocation),
        /// `SetTld { Abort }`: disarm `Prepare`.
        Abort,
    }

    /// Pure: the forward steps of a TLD change.
    pub(crate) fn plan_tld_change(change: &TldChange) -> Vec<TldStep> {
        vec![
            TldStep::Check,
            TldStep::Prepare,
            TldStep::InstallNew(HelperInvocation::InstallResolver {
                tld: change.new.clone(),
                addr: change.addr,
            }),
            TldStep::UninstallOld(HelperInvocation::UninstallResolver {
                tld: change.old.clone(),
            }),
            TldStep::Commit,
        ]
    }

    /// Pure: how to undo the steps before `failure`.
    ///
    /// A failed install on Linux removes the new resolver first, because the
    /// systemd-resolved path writes its drop-in before the reload that can
    /// fail. macOS skips that: `install_resolver` backs up a pre-existing
    /// `/etc/resolver/<new>` only best-effort, so an uninstall could delete a
    /// user's file. Once the install has succeeded every OS uninstalls the new
    /// resolver, since that is what undoes it. Reinstalling the old resolver is
    /// idempotent and also repairs a partial Linux uninstall. A commit that
    /// landed, or whose outcome is unknown, is never rolled back; after an
    /// ambiguous commit the `Abort` has already been sent.
    pub(crate) fn rollback_for(
        change: &TldChange,
        failure: TldFailure,
        macos: bool,
    ) -> Vec<RollbackStep> {
        let install_old = RollbackStep::Helper(HelperInvocation::InstallResolver {
            tld: change.old.clone(),
            addr: change.addr,
        });
        let uninstall_new = RollbackStep::Helper(HelperInvocation::UninstallResolver {
            tld: change.new.clone(),
        });
        match failure {
            TldFailure::Prepare => vec![RollbackStep::Abort],
            TldFailure::InstallNew if macos => vec![RollbackStep::Abort],
            TldFailure::InstallNew => vec![uninstall_new, RollbackStep::Abort],
            TldFailure::UninstallOld | TldFailure::CommitRejected => {
                vec![install_old, uninstall_new, RollbackStep::Abort]
            }
            TldFailure::CommitAmbiguous(CommitPoll::ReportsOld) => vec![install_old, uninstall_new],
            TldFailure::CommitAmbiguous(CommitPoll::ReportsNew | CommitPoll::Unknown) => Vec::new(),
        }
    }

    /// Pure: classify the TLD `DaemonInfo` reported after a lost `Commit`
    /// reply and an acknowledged `Abort`. `None` means keep polling.
    fn classify_commit_poll(reported: Option<&str>, change: &TldChange) -> Option<CommitPoll> {
        let tld = reported?;
        Some(if tld == change.new {
            CommitPoll::ReportsNew
        } else if tld == change.old {
            CommitPoll::ReportsOld
        } else {
            CommitPoll::Unknown
        })
    }

    /// How long to keep trying `Abort` then `DaemonInfo` after a lost
    /// `Commit` reply.
    const COMMIT_POLL_DEADLINE: std::time::Duration = std::time::Duration::from_secs(15);

    /// Pause between attempts.
    const COMMIT_POLL_STEP: std::time::Duration = std::time::Duration::from_millis(200);

    /// `yerd tld set <new>` / `yerd tld reset`: switch the TLD Yerd serves,
    /// run as root. Every daemon call, including the `boot_id` read and the
    /// restart wait, goes over the invoking user's socket, never root's.
    pub async fn run_tld_change(action: &TldAction) -> ExitCode {
        if !is_root() {
            eprintln!("yerd: {}", needs_root_message(action));
            return ExitCode::from(77);
        }
        let raw = action.target();
        let new = match yerd_core::Tld::new_selectable(raw) {
            Ok(tld) => tld,
            Err(e) => {
                eprintln!("yerd: {}", tld_rejection(raw, &e));
                return ExitCode::from(2);
            }
        };
        let facts = match fetch_facts(true).await {
            Ok(f) => f,
            Err(e) => {
                eprintln!("yerd: {e}");
                return ExitCode::from(69);
            }
        };
        if let Some(error) = &facts.dns_health_error {
            eprintln!(
                "yerd: {}",
                crate::t!("cli-system-elevate-dns-health-unknown", error = error)
            );
            return ExitCode::from(69);
        }
        if let Some(message) = dns_unbound_refusal(&facts) {
            eprintln!("yerd: {message}");
            return ExitCode::from(1);
        }
        let (helper, _) = match sibling_binaries() {
            Ok(pair) => pair,
            Err(e) => {
                eprintln!("yerd: {e}");
                return ExitCode::from(74);
            }
        };
        let change = TldChange {
            old: facts.tld.clone(),
            new: new.as_str().to_owned(),
            addr: facts.dns_addr,
        };
        let sock = facts.sock.as_path();
        for step in plan_tld_change(&change) {
            match run_tld_step(step, sock, &helper, &change).await {
                Ok(None) => {}
                Ok(Some(failure)) => return finish_failed(sock, &helper, &change, failure).await,
                Err(code) => return code,
            }
        }
        match crate::await_boot_change_at(sock, facts.boot_id).await {
            Ok(()) => {
                println!("{}", crate::t!("cli-system-tld-done", tld = &change.new));
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!(
                    "yerd: {}",
                    crate::t!(
                        "cli-system-tld-restart-unconfirmed",
                        tld = &change.new,
                        cause = e.user_message()
                    )
                );
                ExitCode::from(74)
            }
        }
    }

    /// The not-root refusal for `action`, naming the command to re-run.
    fn needs_root_message(action: &TldAction) -> String {
        match action {
            TldAction::Set { .. } => crate::t!("cli-system-tld-needs-root"),
            TldAction::Reset => crate::t!("cli-system-tld-reset-needs-root"),
        }
    }

    /// Run one forward step. `Ok(None)` when it succeeded, `Ok(Some(_))` when
    /// it failed and needs a rollback, `Err` to exit at once (a failed `Check`
    /// has nothing to undo).
    async fn run_tld_step(
        step: TldStep,
        sock: &Path,
        helper: &Path,
        change: &TldChange,
    ) -> Result<Option<TldFailure>, ExitCode> {
        match step {
            TldStep::Check => {
                println!(
                    "==> {}",
                    crate::t!("cli-system-tld-checking", tld = &change.new)
                );
                match send_stage(sock, &change.new, TldChangeStage::Check).await {
                    Ok(Response::Ok) => Ok(None),
                    Ok(Response::Error { message, .. }) => {
                        eprintln!("yerd: {message}");
                        Err(ExitCode::from(1))
                    }
                    Ok(other) => {
                        eprintln!(
                            "yerd: {}",
                            crate::t!(
                                "cli-lib-unexpected-response",
                                response = format!("{other:?}")
                            )
                        );
                        Err(ExitCode::from(1))
                    }
                    Err(e) => {
                        eprintln!("yerd: {e}");
                        Err(ExitCode::from(69))
                    }
                }
            }
            TldStep::Prepare => {
                match send_stage(sock, &change.new, TldChangeStage::Prepare).await {
                    Ok(Response::Ok) => Ok(None),
                    other => {
                        report_stage_failure(other);
                        Ok(Some(TldFailure::Prepare))
                    }
                }
            }
            TldStep::InstallNew(inv) => {
                println!(
                    "==> {}",
                    crate::t!(
                        "cli-system-tld-install",
                        tld = &change.new,
                        addr = change.addr.to_string()
                    )
                );
                Ok((!run_tld_helper(helper, inv).await).then_some(TldFailure::InstallNew))
            }
            TldStep::UninstallOld(inv) => {
                println!(
                    "==> {}",
                    crate::t!("cli-system-tld-uninstall", tld = &change.old)
                );
                Ok((!run_tld_helper(helper, inv).await).then_some(TldFailure::UninstallOld))
            }
            TldStep::Commit => {
                println!(
                    "==> {}",
                    crate::t!("cli-system-tld-commit", tld = &change.new)
                );
                Ok(commit(sock, change).await)
            }
        }
    }

    /// Send `Commit`. `None` when it landed; otherwise the failure to roll
    /// back from (or an unknown outcome, which rolls back nothing).
    ///
    /// A lost reply is ambiguous: the daemon may have saved and then failed to
    /// write the reply, in which case `handle_client` returns on the write
    /// error before it checks `restart_requested`. The re-exec then fires after
    /// the reply to the next request on the socket, which is the first `Abort`
    /// sent here. Keep those follow-up requests: without them a committed
    /// daemon would never restart onto the new TLD. The commit may also still
    /// be queued, which is why `Abort` goes first: see [`abort_then_read_tld`].
    async fn commit(sock: &Path, change: &TldChange) -> Option<TldFailure> {
        match send_stage(sock, &change.new, TldChangeStage::Commit).await {
            Ok(Response::Ok) => None,
            Ok(Response::Error { message, .. }) => {
                eprintln!(
                    "    {}",
                    crate::t!("cli-system-elevate-failed", error = message)
                );
                Some(TldFailure::CommitRejected)
            }
            _ => match abort_then_read_tld(sock, change).await {
                CommitPoll::ReportsNew => None,
                poll => Some(TldFailure::CommitAmbiguous(poll)),
            },
        }
    }

    /// Resolve a lost `Commit` reply: send `Abort`, and once the daemon has
    /// acknowledged it, read its TLD with `DaemonInfo`. `Abort` clears the
    /// pending slot under the config lock and `Commit` refuses without it, so
    /// after an acknowledged `Abort` an old TLD means the commit can never
    /// apply and a new one means it already did. Retries until an absolute
    /// deadline, each exchange bounded by the time left; no proof by then is
    /// [`CommitPoll::Unknown`].
    async fn abort_then_read_tld(sock: &Path, change: &TldChange) -> CommitPoll {
        let deadline = tokio::time::Instant::now() + COMMIT_POLL_DEADLINE;
        let abort = Request::SetTld {
            tld: change.new.clone(),
            stage: TldChangeStage::Abort,
        };
        while tokio::time::Instant::now() < deadline {
            let aborted = matches!(
                exchange_before(sock, &abort, deadline).await,
                Some(Ok(Response::Ok))
            );
            if aborted {
                let reported = match exchange_before(sock, &Request::DaemonInfo, deadline).await {
                    Some(Ok(Response::Info { tld, .. })) => Some(tld),
                    _ => None,
                };
                if let Some(poll) = classify_commit_poll(reported.as_deref(), change) {
                    return poll;
                }
            }
            tokio::time::sleep_until(std::cmp::min(
                tokio::time::Instant::now() + COMMIT_POLL_STEP,
                deadline,
            ))
            .await;
        }
        CommitPoll::Unknown
    }

    /// One exchange on `sock`, abandoned at `deadline`. `None` when time ran
    /// out.
    async fn exchange_before(
        sock: &Path,
        req: &Request,
        deadline: tokio::time::Instant,
    ) -> Option<Result<Response, ClientError>> {
        tokio::time::timeout_at(deadline, transport::exchange_at(sock, req))
            .await
            .ok()
    }

    /// Roll back after `failure` and pick the exit code: 1 when the change was
    /// undone, 74 when the commit's outcome is unknown or a rollback step
    /// failed, so the system state needs checking with `yerd doctor`.
    async fn finish_failed(
        sock: &Path,
        helper: &Path,
        change: &TldChange,
        failure: TldFailure,
    ) -> ExitCode {
        if failure == TldFailure::CommitAmbiguous(CommitPoll::Unknown) {
            eprintln!("yerd: {}", crate::t!("cli-system-tld-outcome-unknown"));
            return ExitCode::from(74);
        }
        println!(
            "==> {}",
            crate::t!("cli-system-tld-rolling-back", tld = &change.old)
        );
        let mut clean = true;
        for step in rollback_for(change, failure, cfg!(target_os = "macos")) {
            let ok = match step {
                RollbackStep::Helper(inv) => run_tld_helper(helper, inv).await,
                RollbackStep::Abort => matches!(
                    send_stage(sock, &change.new, TldChangeStage::Abort).await,
                    Ok(Response::Ok)
                ),
            };
            clean &= ok;
        }
        if !clean {
            eprintln!("yerd: {}", crate::t!("cli-system-tld-rollback-incomplete"));
            return ExitCode::from(74);
        }
        eprintln!(
            "yerd: {}",
            crate::t!("cli-system-tld-rolled-back", tld = &change.old)
        );
        ExitCode::from(1)
    }

    async fn send_stage(
        sock: &Path,
        tld: &str,
        stage: TldChangeStage,
    ) -> Result<Response, ClientError> {
        transport::exchange_at(
            sock,
            &Request::SetTld {
                tld: tld.to_owned(),
                stage,
            },
        )
        .await
    }

    fn report_stage_failure(outcome: Result<Response, ClientError>) {
        let error = match outcome {
            Ok(Response::Error { message, .. }) => message,
            Ok(other) => crate::t!(
                "cli-lib-unexpected-response",
                response = format!("{other:?}")
            ),
            Err(e) => e.to_string(),
        };
        eprintln!(
            "    {}",
            crate::t!("cli-system-elevate-failed", error = error)
        );
    }

    /// Run one helper invocation for the TLD flow, printing its outcome.
    /// Anything but exit 0 is a failure here, including "unsupported". The
    /// helper's blocking wait runs off the async executor.
    async fn run_tld_helper(helper: &Path, inv: HelperInvocation) -> bool {
        let helper = helper.to_path_buf();
        let outcome = tokio::task::spawn_blocking(move || spawn_helper(&helper, &inv))
            .await
            .unwrap_or_else(|e| Err(ClientError::Usage(e.to_string())));
        let error = match outcome {
            Ok(Some(0)) => {
                println!("    {}", crate::t!("cli-system-step-ok"));
                return true;
            }
            Ok(Some(code)) => {
                crate::t!("cli-system-elevate-helper-exited", code = code.to_string())
            }
            Ok(None) => crate::t!("cli-system-elevate-helper-signal"),
            Err(e) => e.to_string(),
        };
        eprintln!(
            "    {}",
            crate::t!("cli-system-elevate-failed", error = error)
        );
        false
    }

    fn tld_rejection(raw: &str, e: &yerd_core::CoreError) -> String {
        use yerd_core::{CoreError, TldErrorReason};
        match e {
            CoreError::InvalidTld {
                reason: TldErrorReason::PublicSuffix,
                ..
            } => crate::t!("cli-system-tld-public", tld = raw),
            CoreError::InvalidTld {
                reason: TldErrorReason::Reserved,
                ..
            } => crate::t!("cli-system-tld-reserved", tld = raw),
            CoreError::InvalidTld {
                reason: TldErrorReason::Numeric,
                ..
            } => crate::t!("cli-system-tld-numeric", tld = raw),
            _ => crate::t!("cli-system-tld-invalid", tld = raw),
        }
    }

    /// Ask the user's daemon to add (or remove) the CA in the per-user browser
    /// NSS stores and print the outcome. The daemon runs unprivileged as the
    /// user, so the NSS databases stay user-owned even though this CLI is root.
    async fn report_browser_trust(undo: bool) {
        println!("==> {}", crate::t!("cli-system-elevate-browser-trust"));
        let req = Request::TrustBrowsers { uninstall: undo };
        for sock in socket_candidates() {
            match transport::exchange_at(&sock, &req).await {
                Ok(Response::BrowserTrust {
                    attempted,
                    succeeded,
                    certutil_missing,
                }) => {
                    if certutil_missing {
                        println!("    {}", crate::t!("cli-system-elevate-certutil-missing"));
                        println!("    {}", crate::t!("cli-system-elevate-certutil-install"));
                        println!("      Debian/Ubuntu/Zorin:  sudo apt install libnss3-tools");
                        println!("      Fedora:               sudo dnf install nss-tools");
                        println!("      Arch:                 sudo pacman -S nss");
                    } else if undo {
                        println!(
                            "    {}",
                            crate::t!(
                                "cli-system-elevate-browser-removed",
                                succeeded = succeeded.to_string(),
                                attempted = attempted
                            )
                        );
                    } else if attempted == 0 {
                        println!("    {}", crate::t!("cli-system-elevate-browser-none"));
                    } else {
                        println!(
                            "    {}",
                            crate::t!(
                                "cli-system-elevate-browser-trusted",
                                succeeded = succeeded.to_string(),
                                attempted = attempted
                            )
                        );
                    }
                    return;
                }
                Ok(other) => {
                    eprintln!(
                        "    {}",
                        crate::t!(
                            "cli-system-elevate-browser-unexpected",
                            response = format!("{other:?}")
                        )
                    );
                    return;
                }
                Err(_) => {}
            }
        }
        eprintln!(
            "    {}",
            crate::t!("cli-system-elevate-browser-unreachable")
        );
    }

    /// Run a single target: build the invocation, spawn the helper (or print
    /// guidance), and classify the outcome by exit code.
    fn run_one(
        target: ElevateTarget,
        facts: &Facts,
        helper: &Path,
        yerdd: &Path,
        undo: bool,
    ) -> Result<(), ClientError> {
        #[cfg(not(target_os = "macos"))]
        if undo && forwards_ports(target) {
            print_caps_guidance(target, yerdd);
            return Ok(());
        }

        if target == ElevateTarget::Trust && !undo {
            require_user_owned(&facts.ca_path, invoking_uid())?;
        }

        let inv = plan_invocation(target, facts, yerdd, undo)?;
        println!("==> {}", describe(target, undo, facts));

        #[cfg(target_os = "macos")]
        let notices = legacy_removal_notices(target, legacy_redirects_present());

        match spawn_helper(helper, &inv)? {
            Some(0) => {
                println!("    {}", crate::t!("cli-system-step-ok"));
                #[cfg(target_os = "macos")]
                for notice in notices {
                    println!("    {notice}");
                }
                if !undo && forwards_ports(target) {
                    print_forwarding_ready(target, facts);
                }
                Ok(())
            }
            Some(78) => {
                print_skipped_unsupported(target);
                Ok(())
            }
            Some(65) => Err(ClientError::Refused(declined_message(target))),
            Some(code) => Err(ClientError::Usage(crate::t!(
                "cli-system-elevate-helper-exited",
                code = code.to_string()
            ))),
            None => Err(ClientError::Usage(crate::t!(
                "cli-system-elevate-helper-signal"
            ))),
        }
    }

    fn forwards_ports(target: ElevateTarget) -> bool {
        target == ElevateTarget::Ports || target == ElevateTarget::Lan
    }

    #[cfg(not(target_os = "macos"))]
    fn print_caps_guidance(target: ElevateTarget, yerdd: &Path) {
        println!(
            "==> {target:?}: {}",
            crate::t!("cli-system-elevate-caps-not-dropped")
        );
        println!(
            "    {}",
            crate::t!(
                "cli-system-elevate-caps-manual",
                yerdd = yerdd.display().to_string()
            )
        );
    }

    #[cfg(not(target_os = "macos"))]
    fn print_forwarding_ready(_target: ElevateTarget, _facts: &Facts) {
        println!("    {}", crate::t!("cli-system-elevate-restart-for-ports"));
        println!("    {}", crate::t!("cli-system-elevate-setcap-reset-note"));
    }

    #[cfg(target_os = "macos")]
    fn print_forwarding_ready(target: ElevateTarget, facts: &Facts) {
        if target != ElevateTarget::Ports {
            println!(
                "    {}",
                crate::t!(
                    "cli-system-elevate-lan-forwarder-live",
                    ip = facts.lan_ip.map_or_else(
                        || crate::t!("cli-system-elevate-your-lan-ip"),
                        |ip| ip.to_string()
                    )
                )
            );
            return;
        }
        if forwarder_reaches_yerd() {
            println!("    {}", crate::t!("cli-system-elevate-forwarder-live"));
            println!(
                "    {}",
                crate::t!(
                    "cli-system-elevate-redirects-drop-port",
                    port = facts.https_port.to_string()
                )
            );
        } else {
            println!(
                "    {}",
                crate::t!("cli-system-elevate-forwarder-not-reaching")
            );
        }
    }

    fn print_skipped_unsupported(target: ElevateTarget) {
        println!(
            "    {}",
            crate::t!("cli-system-elevate-skipped-unsupported")
        );
        if target == ElevateTarget::Resolver {
            println!(
                "    {}",
                crate::t!("cli-system-elevate-linux-resolver-needs")
            );
        }
    }

    /// Pure: map a target to the helper invocation. On Linux this is never
    /// called for `ports`+undo (`run_one` short-circuits that as guidance); on
    /// macOS `ports`+undo maps to `UninstallPortRedirect`.
    fn plan_invocation(
        target: ElevateTarget,
        facts: &Facts,
        yerdd: &Path,
        undo: bool,
    ) -> Result<HelperInvocation, ClientError> {
        #[cfg(target_os = "macos")]
        let _ = yerdd;
        let fp =
            || CaFingerprint::from_hex(&facts.ca_fingerprint).map_err(ClientError::Fingerprint);
        Ok(match (target, undo) {
            (ElevateTarget::Trust, false) => HelperInvocation::InstallCa {
                ca_pem_path: facts.ca_path.clone(),
                fp: fp()?,
            },
            (ElevateTarget::Trust, true) => HelperInvocation::UninstallCa { fp: fp()? },
            (ElevateTarget::Resolver, false) => {
                if let Some(error) = &facts.dns_health_error {
                    return Err(ClientError::Usage(crate::t!(
                        "cli-system-elevate-dns-health-unknown",
                        error = error
                    )));
                }
                if let Some(message) = dns_unbound_refusal(facts) {
                    return Err(ClientError::Usage(message));
                }
                HelperInvocation::InstallResolver {
                    tld: facts.tld.clone(),
                    addr: facts.dns_addr,
                }
            }
            (ElevateTarget::Resolver, true) => HelperInvocation::UninstallResolver {
                tld: facts.tld.clone(),
            },
            #[cfg(not(target_os = "macos"))]
            (ElevateTarget::Ports, false) => HelperInvocation::Setcap {
                daemon_binary: yerdd.to_path_buf(),
            },
            #[cfg(not(target_os = "macos"))]
            (ElevateTarget::Ports, true) => {
                return Err(ClientError::Usage(crate::t!(
                    "cli-system-elevate-ports-no-revert"
                )))
            }
            #[cfg(target_os = "macos")]
            (ElevateTarget::Ports, false) => {
                if facts.http_port == 0 || facts.https_port == 0 {
                    return Err(ClientError::Usage(crate::t!(
                        "cli-system-elevate-no-web-ports-fallback"
                    )));
                }
                require_rootless_web_facts(facts, &crate::t!("cli-system-elevate-ports-remedy"))?;
                HelperInvocation::InstallPortRedirect {
                    http_from: 80,
                    http_to: facts.http_port,
                    https_from: 443,
                    https_to: facts.https_port,
                    uid: forwarder_uid(facts)?,
                }
            }
            #[cfg(target_os = "macos")]
            (ElevateTarget::Ports, true) => HelperInvocation::UninstallPortRedirect,
            #[cfg(not(target_os = "macos"))]
            (ElevateTarget::Lan, false) => HelperInvocation::Setcap {
                daemon_binary: yerdd.to_path_buf(),
            },
            #[cfg(not(target_os = "macos"))]
            (ElevateTarget::Lan, true) => {
                return Err(ClientError::Usage(crate::t!(
                    "cli-system-elevate-lan-no-revert"
                )))
            }
            #[cfg(target_os = "macos")]
            (ElevateTarget::Lan, false) => {
                if facts.http_port == 0 || facts.https_port == 0 {
                    return Err(ClientError::Usage(crate::t!(
                        "cli-system-elevate-no-web-ports"
                    )));
                }
                require_rootless_web_facts(facts, &crate::t!("cli-system-elevate-lan-remedy"))?;
                if facts.lan_ip.is_none() {
                    return Err(ClientError::Usage(crate::t!(
                        "cli-system-elevate-lan-ip-unknown"
                    )));
                }
                HelperInvocation::InstallLanPortRedirect {
                    http_from: 80,
                    http_to: facts.http_port,
                    https_from: 443,
                    https_to: facts.https_port,
                    uid: forwarder_uid(facts)?,
                }
            }
            #[cfg(target_os = "macos")]
            (ElevateTarget::Lan, true) => HelperInvocation::UninstallLanPortRedirect,
        })
    }

    /// Pure: why a resolver must not be pointed at Yerd's DNS port right now,
    /// because the daemon could not bind its DNS responder there. Shared by
    /// `elevate resolver` and `tld set`, which would otherwise route the TLD to
    /// a dead port.
    fn dns_unbound_refusal(facts: &Facts) -> Option<String> {
        facts
            .dns_unbound
            .map(|port| crate::t!("cli-system-elevate-dns-unbound", port = port.to_string()))
    }

    /// Ports below this are privileged on every supported OS.
    #[cfg(target_os = "macos")]
    const PRIVILEGED_PORT_CEILING: u16 = 1024;

    /// The non-root user the macOS port forwarder runs as. Elevation must come
    /// from a user account via sudo (or the app, which sets `SUDO_UID`), never
    /// from a root login, so the forwarder is never root.
    #[cfg(target_os = "macos")]
    fn forwarder_uid(facts: &Facts) -> Result<u32, ClientError> {
        facts
            .invoking_uid
            .filter(|uid| *uid != 0)
            .ok_or_else(|| ClientError::Usage(crate::t!("cli-system-elevate-needs-user-account")))
    }

    /// Why the helper declined (exit 65). Its own stderr line, printed just
    /// above, names the exact cause.
    fn declined_message(target: ElevateTarget) -> String {
        if target == ElevateTarget::Trust {
            crate::t!("cli-system-elevate-declined-trust")
        } else {
            crate::t!("cli-system-elevate-declined")
        }
    }

    /// Which pf redirects from an older Yerd are installed, as
    /// `(loopback, lan)`.
    #[cfg(target_os = "macos")]
    fn legacy_redirects_present() -> (bool, bool) {
        use yerd_platform::pure::pf_anchor;
        let exists = |path: &str| Path::new(path).exists();
        (
            exists(pf_anchor::PLIST_PATH) || exists(pf_anchor::ANCHOR_PATH),
            exists(pf_anchor::LAN_PLIST_PATH) || exists(pf_anchor::LAN_ANCHOR_PATH),
        )
    }

    /// Pure: what to tell the user after a successful `ports` or `lan` op.
    /// The helper removes every legacy pf redirect on either op, so a run that
    /// doesn't reinstall a scope names the command that restores it.
    #[cfg(target_os = "macos")]
    fn legacy_removal_notices(target: ElevateTarget, (loopback, lan): (bool, bool)) -> Vec<String> {
        let mut out = Vec::new();
        if !matches!(target, ElevateTarget::Ports | ElevateTarget::Lan) {
            return out;
        }
        if loopback && target != ElevateTarget::Ports {
            out.push(crate::t!("cli-system-elevate-legacy-ports-removed"));
        }
        if lan && target != ElevateTarget::Lan {
            out.push(crate::t!("cli-system-elevate-legacy-lan-removed"));
        }
        out
    }

    /// launchd can load a job whose bind failed (another server on `*:80`), so
    /// confirm port 80 reaches Yerd and port 443 accepts before calling the
    /// forwarder live (443 only needs reachability; confirming it would need a
    /// TLS handshake). Polls for up to two seconds to cover the forwarder's
    /// on-demand spawn.
    #[cfg(target_os = "macos")]
    fn forwarder_reaches_yerd() -> bool {
        use yerd_platform::port_redirect::{
            loopback_port_reachable, loopback_redirect_reaches_proxy,
        };
        (0..10).any(|attempt| {
            if attempt > 0 {
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            loopback_redirect_reaches_proxy(80) && loopback_port_reachable(443)
        })
    }

    /// Refuse to install the macOS port forwarder while the daemon is holding a
    /// privileged web port directly. `facts.http_port`/`https_port` are the
    /// daemon's *bound* ports; a forwarder whose target is the privileged port
    /// itself would loop into its own socket and black-hole traffic once the
    /// daemon moves to its rootless ports. Only reachable while a pre-fix
    /// daemon still squats 80/443; `remedy` names the arm's own recovery.
    #[cfg(target_os = "macos")]
    fn require_rootless_web_facts(facts: &Facts, remedy: &str) -> Result<(), ClientError> {
        if facts.http_port < PRIVILEGED_PORT_CEILING || facts.https_port < PRIVILEGED_PORT_CEILING {
            return Err(ClientError::Usage(crate::t!(
                "cli-system-elevate-privileged-port-held",
                http = facts.http_port.to_string(),
                https = facts.https_port.to_string(),
                remedy = remedy
            )));
        }
        Ok(())
    }

    fn describe(target: ElevateTarget, undo: bool, facts: &Facts) -> String {
        match (target, undo) {
            (ElevateTarget::Trust, false) => {
                format!("trust: {}", crate::t!("cli-system-elevate-describe-trust"))
            }
            (ElevateTarget::Trust, true) => {
                format!(
                    "trust: {}",
                    crate::t!("cli-system-elevate-describe-untrust")
                )
            }
            (ElevateTarget::Resolver, false) => format!(
                "resolver: {}",
                crate::t!(
                    "cli-system-elevate-describe-resolver",
                    tld = &facts.tld,
                    addr = facts.dns_addr.to_string()
                )
            ),
            #[cfg(target_os = "macos")]
            (ElevateTarget::Resolver, true) => format!(
                "resolver: {}",
                crate::t!(
                    "cli-system-elevate-describe-resolver-restore",
                    tld = &facts.tld
                )
            ),
            #[cfg(not(target_os = "macos"))]
            (ElevateTarget::Resolver, true) => format!(
                "resolver: {}",
                crate::t!(
                    "cli-system-elevate-describe-resolver-remove",
                    tld = &facts.tld
                )
            ),
            #[cfg(not(target_os = "macos"))]
            (ElevateTarget::Ports, false) => {
                format!("ports: {}", crate::t!("cli-system-elevate-describe-setcap"))
            }
            #[cfg(not(target_os = "macos"))]
            (ElevateTarget::Ports, true) => {
                format!("ports: {}", crate::t!("cli-system-elevate-describe-noop"))
            }
            #[cfg(target_os = "macos")]
            (ElevateTarget::Ports, false) => format!(
                "ports: {}",
                crate::t!(
                    "cli-system-elevate-describe-forwarder",
                    http = facts.http_port.to_string(),
                    https = facts.https_port.to_string()
                )
            ),
            #[cfg(target_os = "macos")]
            (ElevateTarget::Ports, true) => format!(
                "ports: {}",
                crate::t!("cli-system-elevate-describe-forwarder-remove")
            ),
            #[cfg(not(target_os = "macos"))]
            (ElevateTarget::Lan, false) => {
                format!(
                    "lan: {}",
                    crate::t!("cli-system-elevate-describe-lan-setcap")
                )
            }
            #[cfg(not(target_os = "macos"))]
            (ElevateTarget::Lan, true) => {
                format!("lan: {}", crate::t!("cli-system-elevate-describe-noop"))
            }
            #[cfg(target_os = "macos")]
            (ElevateTarget::Lan, false) => format!(
                "lan: {}",
                crate::t!(
                    "cli-system-elevate-describe-lan-forwarder",
                    http = facts.http_port.to_string(),
                    https = facts.https_port.to_string()
                )
            ),
            #[cfg(target_os = "macos")]
            (ElevateTarget::Lan, true) => format!(
                "lan: {}",
                crate::t!("cli-system-elevate-describe-lan-forwarder-remove")
            ),
        }
    }

    /// Connect to the invoking user's daemon socket and fetch `DaemonInfo`.
    async fn fetch_facts(needs_dns_health: bool) -> Result<Facts, ClientError> {
        let mut last_err: Option<ClientError> = None;
        for sock in socket_candidates() {
            match transport::exchange_at(&sock, &Request::DaemonInfo).await {
                Ok(Response::Info {
                    dns_addr,
                    tld,
                    ca_path,
                    ca_fingerprint,
                    http_port,
                    https_port,
                    lan_ip,
                    ..
                }) => {
                    let (dns_unbound, dns_health_error, boot_id) = if needs_dns_health {
                        match transport::exchange_at(&sock, &Request::Status).await {
                            Ok(Response::Status { report }) => {
                                (report.dns_unbound, None, report.boot_id)
                            }
                            Ok(other) => (
                                None,
                                Some(format!("unexpected Status response: {other:?}")),
                                None,
                            ),
                            Err(error) => (None, Some(error.to_string()), None),
                        }
                    } else {
                        (None, None, None)
                    };
                    return Ok(Facts {
                        dns_addr,
                        dns_unbound,
                        dns_health_error,
                        tld,
                        ca_path,
                        ca_fingerprint,
                        http_port,
                        https_port,
                        lan_ip,
                        invoking_uid: sudo_uid(),
                        sock,
                        boot_id,
                    });
                }
                Ok(other) => {
                    return Err(ClientError::Usage(format!(
                        "unexpected response to DaemonInfo: {other:?}"
                    )))
                }
                Err(e) => last_err = Some(e),
            }
        }
        Err(last_err.unwrap_or_else(|| {
            ClientError::DaemonUnreachable(crate::t!("cli-system-elevate-start-daemon-first"))
        }))
    }

    /// Candidate socket paths for the invoking user's daemon. Under sudo the
    /// process env points at root, so reconstruct from `SUDO_UID` (uid-based,
    /// home-independent); fall back to the normal resolution for logged-in root.
    fn socket_candidates() -> Vec<PathBuf> {
        use yerd_platform::{ActivePaths, Paths};
        if let Some(uid) = sudo_uid() {
            return user_socket_candidates(uid);
        }
        match ActivePaths::new().resolve() {
            Ok(dirs) => vec![dirs.runtime.join("yerd.sock")],
            Err(_) => Vec::new(),
        }
    }

    /// Pure: the uid-based socket paths the daemon would use (XDG runtime dir,
    /// then the `/tmp` fallback), mirroring `yerd_platform`'s Linux resolution.
    fn user_socket_candidates(uid: u32) -> Vec<PathBuf> {
        vec![
            PathBuf::from(format!("/run/user/{uid}/yerd/yerd.sock")),
            PathBuf::from(format!("/tmp/yerd-{uid}/yerd.sock")),
        ]
    }

    pub(crate) fn sudo_uid() -> Option<u32> {
        std::env::var("SUDO_UID").ok()?.parse().ok()
    }

    /// The uid that should own user-owned artefacts (the invoking user under
    /// sudo, else the current root).
    fn invoking_uid() -> u32 {
        sudo_uid().unwrap_or(0)
    }

    /// Locate `yerd-helper` and `yerdd` as siblings of the running `yerd`
    /// binary. Deriving `yerdd` here (not from IPC) means a forged daemon can't
    /// point root's setcap at an arbitrary binary.
    pub(crate) fn sibling_binaries() -> Result<(PathBuf, PathBuf), ClientError> {
        let exe = std::env::current_exe().map_err(|e| {
            ClientError::Usage(crate::t!(
                "cli-system-elevate-no-current-exe",
                error = e.to_string()
            ))
        })?;
        let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
        let dir = exe
            .parent()
            .ok_or_else(|| ClientError::Usage(crate::t!("cli-system-elevate-exe-no-parent")))?;
        Ok((dir.join("yerd-helper"), dir.join("yerdd")))
    }

    /// Require `path` to be owned by `uid` and not group/other-writable.
    fn require_user_owned(path: &Path, uid: u32) -> Result<(), ClientError> {
        use std::os::unix::fs::MetadataExt;
        let md = std::fs::metadata(path).map_err(|e| {
            ClientError::Usage(crate::t!(
                "cli-system-elevate-stat-failed",
                path = path.display().to_string(),
                error = e.to_string()
            ))
        })?;
        if md.uid() != uid {
            return Err(ClientError::Usage(crate::t!(
                "cli-system-elevate-not-owned",
                path = path.display().to_string(),
                uid = uid.to_string()
            )));
        }
        if md.mode() & 0o022 != 0 {
            return Err(ClientError::Usage(crate::t!(
                "cli-system-elevate-world-writable",
                path = path.display().to_string()
            )));
        }
        Ok(())
    }

    pub(crate) fn spawn_helper(
        helper: &Path,
        inv: &HelperInvocation,
    ) -> Result<Option<i32>, ClientError> {
        let status = Command::new(helper)
            .env_clear()
            .args(inv.to_argv())
            .status()
            .map_err(|e| {
                ClientError::Usage(crate::t!(
                    "cli-system-elevate-run-failed",
                    path = helper.display().to_string(),
                    error = e.to_string()
                ))
            })?;
        Ok(status.code())
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn is_root() -> bool {
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| {
                s.lines().find_map(|l| {
                    let rest = l.strip_prefix("Uid:")?;
                    rest.split_whitespace().nth(1)?.parse::<u32>().ok()
                })
            })
            .is_some_and(|euid| euid == 0)
    }

    #[cfg(all(unix, not(target_os = "linux")))]
    pub(crate) fn is_root() -> bool {
        Command::new("id")
            .arg("-u")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.trim().parse::<u32>().ok())
            .is_some_and(|euid| euid == 0)
    }

    #[cfg(test)]
    #[allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
    mod tests {
        use super::*;

        fn facts() -> Facts {
            Facts {
                dns_addr: "127.0.0.1:1053".parse().unwrap(),
                dns_unbound: None,
                dns_health_error: None,
                tld: "test".into(),
                ca_path: PathBuf::from("/home/u/.local/share/yerd/ca.cert.pem"),
                ca_fingerprint: "ab".repeat(32),
                http_port: 8080,
                https_port: 8443,
                lan_ip: Some("192.168.1.42".parse().unwrap()),
                invoking_uid: Some(501),
                sock: PathBuf::from("/run/user/501/yerd/yerd.sock"),
                boot_id: Some(7),
            }
        }

        fn argv(inv: &HelperInvocation) -> Vec<String> {
            inv.to_argv()
                .into_iter()
                .map(|s| s.to_string_lossy().into_owned())
                .collect()
        }

        #[test]
        fn user_socket_candidates_are_uid_based() {
            let c = user_socket_candidates(1000);
            assert_eq!(c[0], PathBuf::from("/run/user/1000/yerd/yerd.sock"));
            assert_eq!(c[1], PathBuf::from("/tmp/yerd-1000/yerd.sock"));
        }

        #[test]
        fn trust_install_maps_to_install_ca() {
            let f = facts();
            let inv =
                plan_invocation(ElevateTarget::Trust, &f, Path::new("/x/yerdd"), false).unwrap();
            let a = argv(&inv);
            assert_eq!(a[0], "install-ca");
            assert!(a.contains(&"--pem".to_string()));
            assert!(a.contains(&f.ca_path.to_string_lossy().into_owned()));
            assert!(a.contains(&"--fingerprint".to_string()));
            assert!(a.contains(&"ab".repeat(32)));
        }

        #[test]
        fn trust_uninstall_maps_to_uninstall_ca() {
            let inv = plan_invocation(ElevateTarget::Trust, &facts(), Path::new("/x/yerdd"), true)
                .unwrap();
            assert_eq!(argv(&inv)[0], "uninstall-ca");
        }

        #[test]
        fn resolver_maps_to_install_resolver_with_addr() {
            let inv = plan_invocation(
                ElevateTarget::Resolver,
                &facts(),
                Path::new("/x/yerdd"),
                false,
            )
            .unwrap();
            let a = argv(&inv);
            assert_eq!(a[0], "install-resolver");
            assert!(a.contains(&"test".to_string()));
            assert!(a.contains(&"127.0.0.1:1053".to_string()));
        }

        #[test]
        fn resolver_install_rejects_unbound_dns_with_actionable_port() {
            let mut f = facts();
            f.dns_unbound = Some(1053);
            let error = plan_invocation(ElevateTarget::Resolver, &f, Path::new("/x/yerdd"), false)
                .unwrap_err();
            let message = error.to_string();
            assert!(message.contains("couldn't bind port 1053"));
            assert!(message.contains("restart Yerd"));
        }

        #[test]
        fn resolver_status_failure_is_scoped_to_resolver_install() {
            let mut f = facts();
            f.dns_health_error = Some("status timed out".to_owned());
            assert!(
                plan_invocation(ElevateTarget::Resolver, &f, Path::new("/x/yerdd"), false,)
                    .is_err()
            );
            assert!(
                plan_invocation(ElevateTarget::Trust, &f, Path::new("/x/yerdd"), false,).is_ok()
            );
        }

        #[cfg(not(target_os = "macos"))]
        #[test]
        fn ports_maps_to_setcap_on_local_yerdd() {
            let inv = plan_invocation(ElevateTarget::Ports, &facts(), Path::new("/x/yerdd"), false)
                .unwrap();
            let a = argv(&inv);
            assert_eq!(a[0], "setcap");
            assert!(a.contains(&"/x/yerdd".to_string()));
        }

        #[cfg(target_os = "macos")]
        #[test]
        fn ports_maps_to_port_redirect_with_bound_ports() {
            let inv = plan_invocation(ElevateTarget::Ports, &facts(), Path::new("/x/yerdd"), false)
                .unwrap();
            let a = argv(&inv);
            assert_eq!(a[0], "install-port-redirect");
            assert!(a.contains(&"80".to_string()));
            assert!(a.contains(&"8080".to_string()));
            assert!(a.contains(&"443".to_string()));
            assert!(a.contains(&"8443".to_string()));
            assert!(a.windows(2).any(|w| w[0] == "--uid" && w[1] == "501"));

            let undo = plan_invocation(ElevateTarget::Ports, &facts(), Path::new("/x/yerdd"), true)
                .unwrap();
            assert_eq!(argv(&undo)[0], "uninstall-port-redirect");
        }

        #[cfg(target_os = "macos")]
        #[test]
        fn macos_forwarder_install_needs_a_non_root_invoking_user() {
            for uid in [None, Some(0)] {
                let mut f = facts();
                f.invoking_uid = uid;
                for target in [ElevateTarget::Ports, ElevateTarget::Lan] {
                    let err = plan_invocation(target, &f, Path::new("/x/yerdd"), false)
                        .unwrap_err()
                        .to_string();
                    assert!(err.contains("user account"), "{target:?} {uid:?}: {err}");
                    assert!(plan_invocation(target, &f, Path::new("/x/yerdd"), true).is_ok());
                }
            }
        }

        #[cfg(target_os = "macos")]
        #[test]
        fn legacy_removal_notices_name_the_scope_not_reinstalled() {
            use ElevateTarget::{Lan, Ports, Resolver};
            let ports = |n: &[String]| n.iter().any(|m| m.contains("elevate ports"));
            let lan = |n: &[String]| n.iter().any(|m| m.contains("elevate lan"));

            let n = legacy_removal_notices(Lan, (true, true));
            assert!(ports(&n) && !lan(&n));
            let n = legacy_removal_notices(Ports, (true, true));
            assert!(!ports(&n) && lan(&n));
            assert!(legacy_removal_notices(Ports, (true, false)).is_empty());
            assert!(legacy_removal_notices(Lan, (false, true)).is_empty());
            assert!(legacy_removal_notices(Resolver, (true, true)).is_empty());
        }

        #[test]
        fn declined_message_only_mentions_certificates_for_trust() {
            assert!(declined_message(ElevateTarget::Trust).contains("certificate"));
            for target in [
                ElevateTarget::Ports,
                ElevateTarget::Lan,
                ElevateTarget::Resolver,
            ] {
                assert!(!declined_message(target).contains("certificate"));
            }
        }

        #[cfg(target_os = "macos")]
        #[test]
        fn macos_lan_needs_lan_mode_and_passes_no_ip() {
            let inv = plan_invocation(ElevateTarget::Lan, &facts(), Path::new("/x/yerdd"), false)
                .unwrap();
            let a = argv(&inv);
            assert_eq!(a[0], "install-lan-port-redirect");
            assert!(!a.iter().any(|s| s == "--lan-ip" || s == "192.168.1.42"));
            assert!(a.windows(2).any(|w| w[0] == "--uid" && w[1] == "501"));

            let mut off = facts();
            off.lan_ip = None;
            let err = plan_invocation(ElevateTarget::Lan, &off, Path::new("/x/yerdd"), false)
                .unwrap_err()
                .to_string();
            assert!(err.contains("yerd lan enable"), "{err}");
        }

        #[cfg(target_os = "macos")]
        #[test]
        fn macos_elevate_rejects_privileged_bound_ports() {
            let mut f = facts();
            f.http_port = 80;
            f.https_port = 443;

            let ports_err = plan_invocation(ElevateTarget::Ports, &f, Path::new("/x/yerdd"), false)
                .unwrap_err();
            let ports_msg = ports_err.to_string();
            assert!(ports_msg.contains("privileged port"), "{ports_msg}");
            assert!(ports_msg.contains("elevate ports"), "{ports_msg}");

            let lan_err =
                plan_invocation(ElevateTarget::Lan, &f, Path::new("/x/yerdd"), false).unwrap_err();
            let lan_msg = lan_err.to_string();
            assert!(lan_msg.contains("privileged port"), "{lan_msg}");
            assert!(lan_msg.contains("elevate lan"), "{lan_msg}");
        }

        fn change() -> TldChange {
            TldChange {
                old: "test".to_owned(),
                new: "yerd".to_owned(),
                addr: "127.0.0.1:1053".parse().unwrap(),
            }
        }

        fn rollback_shape(steps: &[RollbackStep]) -> Vec<String> {
            steps
                .iter()
                .map(|step| match step {
                    RollbackStep::Helper(inv) => argv(inv).join(" "),
                    RollbackStep::Abort => "abort".to_owned(),
                })
                .collect()
        }

        #[test]
        fn plan_tld_change_runs_check_prepare_install_uninstall_commit() {
            let shape: Vec<String> = plan_tld_change(&change())
                .iter()
                .map(|step| match step {
                    TldStep::Check => "check".to_owned(),
                    TldStep::Prepare => "prepare".to_owned(),
                    TldStep::InstallNew(inv) | TldStep::UninstallOld(inv) => argv(inv).join(" "),
                    TldStep::Commit => "commit".to_owned(),
                })
                .collect();
            assert_eq!(
                shape,
                vec![
                    "check",
                    "prepare",
                    "install-resolver --tld yerd --addr 127.0.0.1:1053",
                    "uninstall-resolver --tld test",
                    "commit",
                ]
            );
        }

        #[test]
        fn rollback_for_table() {
            let full = vec![
                "install-resolver --tld test --addr 127.0.0.1:1053",
                "uninstall-resolver --tld yerd",
                "abort",
            ];
            let cases: [(TldFailure, bool, Vec<&str>); 10] = [
                (TldFailure::Prepare, false, vec!["abort"]),
                (
                    TldFailure::InstallNew,
                    false,
                    vec!["uninstall-resolver --tld yerd", "abort"],
                ),
                (TldFailure::InstallNew, true, vec!["abort"]),
                (TldFailure::UninstallOld, false, full.clone()),
                (TldFailure::UninstallOld, true, full.clone()),
                (TldFailure::CommitRejected, true, full.clone()),
                (
                    TldFailure::CommitAmbiguous(CommitPoll::ReportsOld),
                    false,
                    vec![
                        "install-resolver --tld test --addr 127.0.0.1:1053",
                        "uninstall-resolver --tld yerd",
                    ],
                ),
                (
                    TldFailure::CommitAmbiguous(CommitPoll::ReportsNew),
                    false,
                    vec![],
                ),
                (
                    TldFailure::CommitAmbiguous(CommitPoll::Unknown),
                    false,
                    vec![],
                ),
                (
                    TldFailure::CommitAmbiguous(CommitPoll::Unknown),
                    true,
                    vec![],
                ),
            ];
            for (failure, macos, expected) in cases {
                assert_eq!(
                    rollback_shape(&rollback_for(&change(), failure, macos)),
                    expected,
                    "{failure:?} macos={macos}"
                );
            }
        }

        #[test]
        fn commit_poll_classifies_the_reported_tld() {
            let c = change();
            assert_eq!(classify_commit_poll(None, &c), None);
            assert_eq!(
                classify_commit_poll(Some("yerd"), &c),
                Some(CommitPoll::ReportsNew)
            );
            assert_eq!(
                classify_commit_poll(Some("test"), &c),
                Some(CommitPoll::ReportsOld)
            );
            assert_eq!(
                classify_commit_poll(Some("other"), &c),
                Some(CommitPoll::Unknown)
            );
        }

        #[test]
        fn dns_unbound_refusal_only_when_the_responder_is_unbound() {
            assert_eq!(dns_unbound_refusal(&facts()), None);
            let mut f = facts();
            f.dns_unbound = Some(1053);
            let message = dns_unbound_refusal(&f).unwrap();
            assert!(message.contains("couldn't bind port 1053"), "{message}");
        }

        #[test]
        fn needs_root_message_names_the_command_to_rerun() {
            let cases = [
                (
                    TldAction::Set {
                        name: "yerd".to_owned(),
                    },
                    "sudo yerd tld set <name>",
                ),
                (TldAction::Reset, "sudo yerd tld reset"),
            ];
            for (action, command) in cases {
                let message = needs_root_message(&action);
                assert!(message.ends_with(command), "{message}");
            }
        }

        #[test]
        fn tld_rejection_names_the_reason() {
            let reject =
                |raw: &str| tld_rejection(raw, &yerd_core::Tld::new_selectable(raw).unwrap_err());
            assert!(reject("com").contains("public"), "{}", reject("com"));
            assert!(reject("local").contains("reserved"), "{}", reject("local"));
            assert!(reject("a_b").contains("valid TLD"), "{}", reject("a_b"));
            assert!(reject("123").contains("number"), "{}", reject("123"));
            assert!(reject("0x1f").contains("number"), "{}", reject("0x1f"));
        }

        #[test]
        fn targets_none_expands_to_all_three_in_order() {
            assert_eq!(
                targets(None),
                vec![
                    ElevateTarget::Trust,
                    ElevateTarget::Resolver,
                    ElevateTarget::Ports
                ]
            );
            assert_eq!(
                targets(Some(ElevateTarget::Resolver)),
                vec![ElevateTarget::Resolver]
            );
        }
    }
}
