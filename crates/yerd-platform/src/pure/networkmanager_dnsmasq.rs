//! Compose and match Yerd-owned `NetworkManager` dnsmasq configuration.

use std::net::{IpAddr, SocketAddr};

/// Enable `NetworkManager`'s supported dnsmasq DNS plugin.
#[must_use]
pub fn compose_networkmanager() -> String {
    "# Managed by Yerd.\n[main]\ndns=dnsmasq\n".to_owned()
}

/// Whether a `NetworkManager` snippet selects dnsmasq in its `[main]` section.
#[must_use]
pub fn matches_networkmanager(text: &str) -> bool {
    let mut in_main = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(section) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            in_main = section.eq_ignore_ascii_case("main");
            continue;
        }
        if in_main {
            if let Some((key, value)) = line.split_once('=') {
                if key.trim().eq_ignore_ascii_case("dns") {
                    return value.trim().eq_ignore_ascii_case("dnsmasq");
                }
            }
        }
    }
    false
}

/// Compose a dnsmasq route for exactly one domain suffix.
#[must_use]
pub fn compose_dnsmasq(tld: &str, addr: SocketAddr) -> String {
    format!(
        "# Managed by Yerd.\nserver=/{tld}/{}#{}\n",
        addr.ip(),
        addr.port()
    )
}

/// Whether a dnsmasq snippet contains Yerd's exact domain, address and port.
#[must_use]
pub fn matches_dnsmasq(text: &str, tld: &str, addr: SocketAddr) -> bool {
    text.lines().map(str::trim).any(|line| {
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            return false;
        }
        let Some(value) = line.strip_prefix("server=/") else {
            return false;
        };
        let Some((domain, server)) = value.split_once('/') else {
            return false;
        };
        let Some((ip, port)) = server.rsplit_once('#') else {
            return false;
        };
        domain == tld
            && ip.parse::<IpAddr>() == Ok(addr.ip())
            && port.parse::<u16>() == Ok(addr.port())
    })
}

/// Where a dnsmasq snippet routes `tld`: the address of its first
/// `server=/<tld>/<ip>#<port>` line. `None` when there is none or it is
/// malformed.
#[must_use]
pub fn parse_target(text: &str, tld: &str) -> Option<SocketAddr> {
    text.lines().map(str::trim).find_map(|line| {
        if line.starts_with('#') || line.starts_with(';') {
            return None;
        }
        let (domain, server) = line.strip_prefix("server=/")?.split_once('/')?;
        if domain != tld {
            return None;
        }
        let (ip, port) = server.rsplit_once('#')?;
        Some(SocketAddr::new(ip.parse().ok()?, port.parse().ok()?))
    })
}

/// The TLD a Yerd resolver file name routes: `yerd-<tld>.conf` gives `<tld>`,
/// any other name gives `None`. Only for listings of `dnsmasq.d` and
/// `resolved.conf.d`: the shared `yerd-dnsmasq.conf` switch lives in
/// `NetworkManager/conf.d`, so in these directories that name is the per-TLD
/// file for a TLD named `dnsmasq`.
#[must_use]
pub fn yerd_file_tld(file_name: &str) -> Option<&str> {
    let tld = file_name.strip_prefix("yerd-")?.strip_suffix(".conf")?;
    (!tld.is_empty()).then_some(tld)
}

/// Whether the shared `NetworkManager` dnsmasq switch must stay after the
/// resolver for `removing_tld` goes: true while any other Yerd TLD file
/// remains among `dnsmasq_file_names` (the `dnsmasq.d` listing).
#[must_use]
pub fn shared_config_needed<S: AsRef<str>>(dnsmasq_file_names: &[S], removing_tld: &str) -> bool {
    dnsmasq_file_names
        .iter()
        .filter_map(|name| yerd_file_tld(name.as_ref()))
        .any(|tld| tld != removing_tld)
}

/// The resolver target of the active backend for one TLD. While Yerd's
/// `NetworkManager` dnsmasq switch is on (`nm_active`) its dnsmasq file wins;
/// otherwise the systemd-resolved drop-in does, falling back to the dnsmasq file
/// when there is no drop-in. Keeps a stale file of the inactive backend from
/// being reported as where the TLD resolves.
#[must_use]
pub fn active_target(
    nm_active: bool,
    drop_in: Option<SocketAddr>,
    dnsmasq: Option<SocketAddr>,
) -> Option<SocketAddr> {
    if nm_active && dnsmasq.is_some() {
        return dnsmasq;
    }
    drop_in.or(dnsmasq)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn addr() -> SocketAddr {
        "127.0.0.1:1053".parse().unwrap()
    }

    #[test]
    fn networkmanager_round_trip_and_comments() {
        assert!(matches_networkmanager(&compose_networkmanager()));
        assert!(matches_networkmanager(
            "# note\n[main]\nfoo=bar\ndns = dnsmasq\n"
        ));
        assert!(!matches_networkmanager("[main]\ndns=systemd-resolved\n"));
        assert!(!matches_networkmanager("dns=dnsmasq\n"));
    }

    #[test]
    fn dnsmasq_round_trip_and_comments() {
        assert_eq!(
            compose_dnsmasq("test", addr()),
            "# Managed by Yerd.\nserver=/test/127.0.0.1#1053\n"
        );
        assert!(matches_dnsmasq(
            "# note\nserver=/test/127.0.0.1#1053\n",
            "test",
            addr()
        ));
    }

    #[test]
    fn dnsmasq_rejects_malformed_or_stale_values() {
        assert!(!matches_dnsmasq("server=/test/127.0.0.1\n", "test", addr()));
        assert!(!matches_dnsmasq(
            "server=/dev/127.0.0.1#1053\n",
            "test",
            addr()
        ));
        assert!(!matches_dnsmasq(
            "server=/test/127.0.0.2#1053\n",
            "test",
            addr()
        ));
        assert!(!matches_dnsmasq(
            "server=/test/127.0.0.1#5353\n",
            "test",
            addr()
        ));
    }

    #[test]
    fn dnsmasq_matches_equivalent_ipv6_spellings() {
        let addr: SocketAddr = "[2001:db8::1]:1053".parse().unwrap();
        assert!(matches_dnsmasq(
            "server=/test/2001:0db8:0:0:0:0:0:1#1053\n",
            "test",
            addr
        ));
    }

    #[test]
    fn parse_target_table() {
        let cases: &[(&str, &str, Option<&str>)] = &[
            (
                "server=/test/127.0.0.1#1053\n",
                "test",
                Some("127.0.0.1:1053"),
            ),
            (
                "# Managed by Yerd.\nserver=/yerd/127.0.0.2#5353\n",
                "yerd",
                Some("127.0.0.2:5353"),
            ),
            ("server=/test/127.0.0.1#1053\n", "yerd", None),
            ("# server=/test/127.0.0.1#1053\n", "test", None),
            ("server=/test/127.0.0.1\n", "test", None),
            ("server=/test/nope#1053\n", "test", None),
            ("", "test", None),
        ];
        for (text, tld, want) in cases {
            let want = want.map(|w| w.parse::<SocketAddr>().unwrap());
            assert_eq!(parse_target(text, tld), want, "{text:?} {tld}");
        }
    }

    #[test]
    fn yerd_file_tld_table() {
        let cases: &[(&str, Option<&str>)] = &[
            ("yerd-test.conf", Some("test")),
            ("yerd-internal-dev.conf", Some("internal-dev")),
            ("yerd-dnsmasq.conf", Some("dnsmasq")),
            ("other.conf", None),
            ("yerd-.conf", None),
            ("yerd-test.conf.bak", None),
        ];
        for (name, want) in cases {
            assert_eq!(yerd_file_tld(name), *want, "{name}");
        }
    }

    #[test]
    fn shared_config_needed_table() {
        let cases: &[(&[&str], &str, bool)] = &[
            (&["yerd-test.conf"], "test", false),
            (&["yerd-test.conf", "yerd-yerd.conf"], "test", true),
            (&["yerd-yerd.conf"], "test", true),
            (&["other.conf", "yerd-test.conf"], "test", false),
            (&["yerd-test.conf", "yerd-dnsmasq.conf"], "test", true),
            (&["yerd-dnsmasq.conf"], "dnsmasq", false),
            (&[], "test", false),
        ];
        for (names, removing, want) in cases {
            assert_eq!(
                shared_config_needed(names, removing),
                *want,
                "{names:?} {removing}"
            );
        }
    }

    #[test]
    fn active_target_prefers_the_active_backend() {
        let yerd = Some(addr());
        let other: Option<SocketAddr> = Some("127.0.0.1:53".parse().unwrap());
        let cases = [
            (true, other, yerd, yerd),
            (true, other, None, other),
            (false, other, yerd, other),
            (false, None, yerd, yerd),
            (true, None, None, None),
            (false, None, None, None),
        ];
        for (nm_active, drop_in, dnsmasq, want) in cases {
            assert_eq!(
                active_target(nm_active, drop_in, dnsmasq),
                want,
                "{nm_active} {drop_in:?} {dnsmasq:?}"
            );
        }
    }
}
