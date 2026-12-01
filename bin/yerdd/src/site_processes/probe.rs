//! Readiness probes for `daemon` site processes (`ready = { tcp = .. }` and
//! `ready = { file = .. }`), behind a trait so the driver is tested with a fake.

use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::Path;
use std::time::{Duration, SystemTime};

use async_trait::async_trait;

/// How long one TCP connect attempt may take before it counts as not ready.
const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);

/// Checks whether a starting process is ready.
#[async_trait]
pub trait ReadyProbe: Send + Sync + 'static {
    /// Whether a TCP connection to `port` on loopback succeeds.
    async fn tcp(&self, port: u16) -> bool;

    /// The modification time of the regular file at `path`, following
    /// symlinks; `None` when it is missing or not a regular file. Read once
    /// before a spawn and again while waiting (see [`file_ready`]).
    async fn file_mtime(&self, path: &Path) -> Option<SystemTime>;
}

/// Whether a readiness file counts as written by the current run: it exists
/// now and either did not exist before the spawn (`baseline` is `None`) or its
/// modification time has changed since. Comparing against the file's own
/// earlier state rather than the spawn time keeps a file left by an earlier,
/// killed run from counting, even on filesystems with whole-second times.
#[must_use]
pub fn file_ready(baseline: Option<SystemTime>, current: Option<SystemTime>) -> bool {
    match (baseline, current) {
        (_, None) => false,
        (None, Some(_)) => true,
        (Some(before), Some(now)) => now != before,
    }
}

/// The production probe.
pub struct RealReadyProbe;

#[async_trait]
impl ReadyProbe for RealReadyProbe {
    /// Tries `127.0.0.1` and then `[::1]`, since Vite on Node 17+ may bind
    /// IPv6 loopback only.
    async fn tcp(&self, port: u16) -> bool {
        for ip in [
            std::net::IpAddr::V4(Ipv4Addr::LOCALHOST),
            std::net::IpAddr::V6(Ipv6Addr::LOCALHOST),
        ] {
            let addr = SocketAddr::new(ip, port);
            let connect = tokio::net::TcpStream::connect(addr);
            if matches!(
                tokio::time::timeout(CONNECT_TIMEOUT, connect).await,
                Ok(Ok(_))
            ) {
                return true;
            }
        }
        false
    }

    async fn file_mtime(&self, path: &Path) -> Option<SystemTime> {
        tokio::fs::metadata(path)
            .await
            .ok()
            .filter(std::fs::Metadata::is_file)
            .and_then(|m| m.modified().ok())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    #[tokio::test]
    async fn real_probe_sees_an_open_port_and_only_regular_files() {
        let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(RealReadyProbe.tcp(port).await);
        drop(listener);

        let tmp = tempfile::tempdir().unwrap();
        let hot = tmp.path().join("hot");
        assert_eq!(RealReadyProbe.file_mtime(&hot).await, None);
        std::fs::write(&hot, b"x").unwrap();
        assert!(RealReadyProbe.file_mtime(&hot).await.is_some());
        let dir = tmp.path().join("dir");
        std::fs::create_dir(&dir).unwrap();
        assert_eq!(RealReadyProbe.file_mtime(&dir).await, None);
        #[cfg(unix)]
        {
            let link = tmp.path().join("link");
            std::os::unix::fs::symlink(&hot, &link).unwrap();
            assert!(RealReadyProbe.file_mtime(&link).await.is_some());
            let dangling = tmp.path().join("dangling");
            std::os::unix::fs::symlink(tmp.path().join("missing"), &dangling).unwrap();
            assert_eq!(RealReadyProbe.file_mtime(&dangling).await, None);
        }
    }

    #[test]
    fn file_ready_table() {
        let at = |secs: u64, millis: u64| {
            Some(UNIX_EPOCH + Duration::from_secs(secs) + Duration::from_millis(millis))
        };
        let cases = [
            (None, None, false),
            (None, at(100, 0), true),
            (at(100, 0), None, false),
            (at(100, 0), at(100, 0), false),
            (at(100, 300), at(100, 300), false),
            (at(100, 0), at(101, 0), true),
            (at(100, 300), at(100, 800), true),
            (at(100, 0), at(99, 0), true),
        ];
        for (baseline, current, want) in cases {
            assert_eq!(
                file_ready(baseline, current),
                want,
                "{baseline:?} {current:?}"
            );
        }
    }
}
