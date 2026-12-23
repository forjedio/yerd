//! `ResolverInstaller` trait.

use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;

use crate::PlatformError;

/// A Yerd-written resolver file found on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledResolver {
    /// The TLD the file routes.
    pub tld: String,
    /// Where the file lives.
    pub path: PathBuf,
}

/// OS resolver redirection abstraction.
///
/// `install` and `uninstall` always return `NeedsHelper` in Phase 1; the
/// daemon materialises a `HelperInvocation::InstallResolver` /
/// `UninstallResolver` from the same `tld` and `addr` it passed here.
/// `is_installed` reads public files and is unprivileged.
///
/// Both `uninstall(tld)` for an absent TLD and `is_installed(tld)` for an
/// absent TLD return `Ok(())` / `Ok(false)` - idempotent.
pub trait ResolverInstaller {
    /// Request resolver redirection for `tld` to `addr`.
    ///
    /// `addr` is the IP+port the OS resolver should forward to. Phase 1
    /// daemon always passes `127.0.0.1:<port>`; the trait accepts
    /// `SocketAddr` so v2 can move the DNS responder elsewhere without a
    /// breaking change.
    fn install(&self, tld: &str, addr: SocketAddr) -> Result<(), PlatformError>;

    /// Request resolver redirection removal for `tld`. Idempotent.
    fn uninstall(&self, tld: &str) -> Result<(), PlatformError>;

    /// Probe whether the OS resolver is currently redirecting `tld` to Yerd at
    /// `addr`. Idempotent.
    ///
    /// `addr` is the IP+port the resolver should forward to (the daemon's live
    /// DNS responder). Implementations verify the on-disk config points there -
    /// a stale file aimed elsewhere (e.g. a Valet/Herd leftover on `:53`) must
    /// report `false` so the redirect gets (re)installed.
    fn is_installed(&self, tld: &str, addr: SocketAddr) -> Result<bool, PlatformError>;

    /// Whether the system configuration itself routes `tld` to `addr`, with a
    /// file that Yerd neither writes nor removes. Read-only.
    fn provided_by_system(&self, _tld: &str, _addr: SocketAddr) -> bool {
        false
    }

    /// The address the resolver file for `tld` points at, whoever wrote it.
    /// `None` when there is no file or it cannot be parsed. Read-only.
    fn resolver_target(&self, _tld: &str) -> Result<Option<SocketAddr>, PlatformError> {
        Ok(None)
    }

    /// Every Yerd-owned resolver file on disk, whatever TLD it routes and
    /// whatever address it points at, so a file left for an old TLD or an old
    /// DNS port is found too. Where the OS has no Yerd mark for older files,
    /// a file pointing at Yerd's DNS responder `addr` also counts. Read-only;
    /// a scan that fails part-way is an error, never a shorter list.
    fn yerd_resolvers(&self, _addr: SocketAddr) -> Result<Vec<InstalledResolver>, PlatformError> {
        Ok(Vec::new())
    }

    /// Resolve `host` through the system resolver. `None` when the lookup
    /// failed or this OS does not support it. Blocking.
    fn lookup(&self, _host: &str) -> Option<Vec<IpAddr>> {
        None
    }
}

/// Test fake answering every probe from its fields. `install` and
/// `uninstall` return `NeedsHelper`, like the real impls.
#[derive(Debug, Default, Clone)]
pub struct FakeResolverInstaller {
    /// TLDs [`ResolverInstaller::is_installed`] reports as installed, for any
    /// address.
    pub installed: BTreeSet<String>,
    /// What [`ResolverInstaller::resolver_target`] returns for every TLD.
    pub target: Option<SocketAddr>,
    /// What [`ResolverInstaller::yerd_resolvers`] returns.
    pub resolvers: Vec<InstalledResolver>,
    /// What [`ResolverInstaller::lookup`] returns.
    pub lookup: Option<Vec<IpAddr>>,
}

impl ResolverInstaller for FakeResolverInstaller {
    fn install(&self, _tld: &str, _addr: SocketAddr) -> Result<(), PlatformError> {
        Err(PlatformError::NeedsHelper {
            operation: crate::error::ops::INSTALL_RESOLVER,
        })
    }

    fn uninstall(&self, _tld: &str) -> Result<(), PlatformError> {
        Err(PlatformError::NeedsHelper {
            operation: crate::error::ops::UNINSTALL_RESOLVER,
        })
    }

    fn is_installed(&self, tld: &str, _addr: SocketAddr) -> Result<bool, PlatformError> {
        Ok(self.installed.contains(tld))
    }

    fn resolver_target(&self, _tld: &str) -> Result<Option<SocketAddr>, PlatformError> {
        Ok(self.target)
    }

    fn yerd_resolvers(&self, _addr: SocketAddr) -> Result<Vec<InstalledResolver>, PlatformError> {
        Ok(self.resolvers.clone())
    }

    fn lookup(&self, _host: &str) -> Option<Vec<IpAddr>> {
        self.lookup.clone()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn fake_answers_from_its_fields() {
        let addr: SocketAddr = "127.0.0.1:1053".parse().unwrap();
        let fake = FakeResolverInstaller {
            installed: BTreeSet::from(["test".to_owned()]),
            target: Some(addr),
            resolvers: vec![InstalledResolver {
                tld: "test".to_owned(),
                path: PathBuf::from("/etc/resolver/test"),
            }],
            lookup: Some(vec![IpAddr::from([127, 0, 0, 1])]),
        };
        assert!(fake.is_installed("test", addr).unwrap());
        assert!(!fake.is_installed("yerd", addr).unwrap());
        assert_eq!(fake.resolver_target("test").unwrap(), Some(addr));
        assert_eq!(fake.yerd_resolvers(addr).unwrap().len(), 1);
        assert_eq!(
            fake.lookup("x.test"),
            Some(vec![IpAddr::from([127, 0, 0, 1])])
        );
        assert!(matches!(
            fake.install("test", addr),
            Err(PlatformError::NeedsHelper { .. })
        ));
    }
}
