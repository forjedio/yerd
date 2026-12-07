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

    use yerd_ipc::{Request, Response};
    use yerd_platform::{CaFingerprint, HelperInvocation};

    use crate::cli::ElevateTarget;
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
        if (target == ElevateTarget::Ports || target == ElevateTarget::Lan) && undo {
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
                if !undo && (target == ElevateTarget::Ports || target == ElevateTarget::Lan) {
                    #[cfg(not(target_os = "macos"))]
                    {
                        println!("    {}", crate::t!("cli-system-elevate-restart-for-ports"));
                        println!("    {}", crate::t!("cli-system-elevate-setcap-reset-note"));
                    }
                    #[cfg(target_os = "macos")]
                    if target == ElevateTarget::Ports {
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
                    } else {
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
                    }
                }
                Ok(())
            }
            Some(78) => {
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
                if let Some(port) = facts.dns_unbound {
                    return Err(ClientError::Usage(crate::t!(
                        "cli-system-elevate-dns-unbound",
                        port = port.to_string()
                    )));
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
                    let (dns_unbound, dns_health_error) = if needs_dns_health {
                        match transport::exchange_at(&sock, &Request::Status).await {
                            Ok(Response::Status { report }) => (report.dns_unbound, None),
                            Ok(other) => {
                                (None, Some(format!("unexpected Status response: {other:?}")))
                            }
                            Err(error) => (None, Some(error.to_string())),
                        }
                    } else {
                        (None, None)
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
