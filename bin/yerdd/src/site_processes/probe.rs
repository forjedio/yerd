//! Readiness probes for `daemon` site processes (`ready = { tcp = .. }` and
//! `ready = { file = .. }`), behind a trait so the driver is tested with a fake.

use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;

/// How long one TCP connect attempt may take before it counts as not ready.
const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);

/// Checks whether a starting process is ready.
#[async_trait]
pub trait ReadyProbe: Send + Sync + 'static {
    /// Whether a TCP connection to `port` on loopback succeeds.
    async fn tcp(&self, port: u16) -> bool;

    /// Whether `path` exists and was modified at or after `since` (see
    /// [`fresh_since`]), so a file left behind by an earlier, killed run of
    /// the process does not count.
    async fn file(&self, path: &Path, since: SystemTime) -> bool;

    /// The wall-clock time a process is spawned at, compared against a
    /// readiness file's modification time.
    fn wall_now(&self) -> SystemTime;
}

/// Whether a file modified at `modified` is fresh relative to a spawn at
/// `since`. `since` is rounded down to the whole second first because some
/// filesystems (HFS+, for one) keep only whole-second modification times, and
/// a file written just after the spawn must still count.
#[must_use]
pub fn fresh_since(modified: SystemTime, since: SystemTime) -> bool {
    let floor = since
        .duration_since(UNIX_EPOCH)
        .map_or(since, |d| UNIX_EPOCH + Duration::from_secs(d.as_secs()));
    modified >= floor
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

    async fn file(&self, path: &Path, since: SystemTime) -> bool {
        tokio::fs::metadata(path)
            .await
            .and_then(|m| m.modified())
            .is_ok_and(|modified| fresh_since(modified, since))
    }

    fn wall_now(&self) -> SystemTime {
        SystemTime::now()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn real_probe_sees_an_open_port_and_an_existing_file() {
        let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(RealReadyProbe.tcp(port).await);
        drop(listener);

        let tmp = tempfile::tempdir().unwrap();
        let hot = tmp.path().join("hot");
        let spawned = RealReadyProbe.wall_now();
        assert!(!RealReadyProbe.file(&hot, spawned).await);
        std::fs::write(&hot, b"x").unwrap();
        assert!(RealReadyProbe.file(&hot, spawned).await);
        let later = spawned + Duration::from_secs(3600);
        assert!(!RealReadyProbe.file(&hot, later).await);
    }

    #[test]
    fn fresh_since_table() {
        let at = |secs: u64, millis: u64| {
            UNIX_EPOCH + Duration::from_secs(secs) + Duration::from_millis(millis)
        };
        let cases = [
            (at(100, 0), at(100, 0), true),
            (at(100, 500), at(100, 0), true),
            (at(100, 0), at(100, 700), true),
            (at(101, 0), at(100, 700), true),
            (at(99, 999), at(100, 700), false),
            (at(50, 0), at(100, 0), false),
            (at(0, 0), at(0, 0), true),
        ];
        for (modified, since, want) in cases {
            assert_eq!(fresh_since(modified, since), want, "{modified:?} {since:?}");
        }
    }
}
