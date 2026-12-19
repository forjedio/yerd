//! Compose and match systemd-resolved drop-in files
//! (`/etc/systemd/resolved.conf.d/yerd-<tld>.conf`).
//!
//! The file format is documented by `resolved.conf(5)`:
//!
//! ```text
//! [Resolve]
//! DNS=127.0.0.1:5353
//! Domains=~test
//! ```
//!
//! Yerd's compose function emits exactly that shape. The parser is
//! tolerant of comments, blank lines, and extra unrelated keys so the
//! Linux `is_installed` probe is robust against operator additions.
//!
//! The same two keys appear in a `systemd.dns-delegate(5)` file, under a
//! `[Delegate]` section. Yerd never writes one, but it accepts one that the
//! system configuration provides (see [`delegate_target`]).

use std::net::{IpAddr, SocketAddr};

/// The two fields Yerd writes into the drop-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropIn {
    /// `DNS=` value as a `SocketAddr`.
    pub dns: SocketAddr,
    /// `Domains=` value with the routing `~` prefix stripped.
    pub domain: String,
}

/// Compose a systemd-resolved drop-in body for `tld` and `addr`.
#[must_use]
pub fn compose(tld: &str, addr: SocketAddr) -> String {
    format!("[Resolve]\nDNS={addr}\nDomains=~{tld}\n")
}

/// Parse a drop-in body.
///
/// Returns `None` if either `DNS=` or `Domains=` is missing or malformed.
#[must_use]
pub fn parse(text: &str) -> Option<DropIn> {
    let mut dns: Option<SocketAddr> = None;
    let mut domain: Option<String> = None;
    for (key, value) in section_entries(text, "Resolve") {
        match key {
            "DNS" => {
                if let Ok(addr) = value.parse::<SocketAddr>() {
                    dns = Some(addr);
                }
            }
            "Domains" => {
                let stripped = value.strip_prefix('~').unwrap_or(value);
                domain = Some(stripped.to_owned());
            }
            _ => {}
        }
    }
    Some(DropIn {
        dns: dns?,
        domain: domain?,
    })
}

/// Where a `systemd.dns-delegate(5)` body routes `tld`.
///
/// Follows systemd: both keys take a space-separated list, repeated lines add to
/// it, an empty value clears it, and a server without a port uses 53. `None`
/// unless the delegate names `tld` and has exactly one server, because with more
/// than one systemd may ask a server that isn't Yerd.
#[must_use]
pub fn delegate_target(text: &str, tld: &str) -> Option<SocketAddr> {
    let mut servers: Vec<&str> = Vec::new();
    let mut domains: Vec<&str> = Vec::new();
    for (key, value) in section_entries(text, "Delegate") {
        let list = match key {
            "DNS" => &mut servers,
            "Domains" => &mut domains,
            _ => continue,
        };
        if value.is_empty() {
            list.clear();
        }
        list.extend(value.split_whitespace());
    }
    let [server] = servers.as_slice() else {
        return None;
    };
    domains
        .iter()
        .any(|domain| domain.strip_prefix('~').unwrap_or(domain) == tld)
        .then(|| parse_server(server))
        .flatten()
}

fn parse_server(server: &str) -> Option<SocketAddr> {
    let portless = || Some(SocketAddr::new(server.parse::<IpAddr>().ok()?, 53));
    server.parse().ok().or_else(portless)
}

/// The trimmed `key=value` pairs of one section, without comments.
fn section_entries<'a>(
    text: &'a str,
    wanted: &'a str,
) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
    let mut in_section = false;
    text.lines().filter_map(move |raw| {
        let line = raw.trim();
        if line.starts_with('#') || line.starts_with(';') {
            return None;
        }
        if let Some(section) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            in_section = section == wanted;
            return None;
        }
        let (key, value) = line.split_once('=').filter(|_| in_section)?;
        Some((key.trim(), value.trim()))
    })
}

/// True iff `text` parses to a `DropIn` equal to `(tld, addr)`.
#[must_use]
pub fn matches(text: &str, tld: &str, addr: SocketAddr) -> bool {
    parse(text)
        == Some(DropIn {
            dns: addr,
            domain: tld.to_owned(),
        })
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

    fn addr(port: u16) -> SocketAddr {
        format!("127.0.0.1:{port}").parse().unwrap()
    }

    #[test]
    fn compose_shape_matches_expected_lines() {
        let s = compose("test", addr(5353));
        assert_eq!(s, "[Resolve]\nDNS=127.0.0.1:5353\nDomains=~test\n");
    }

    #[test]
    fn parse_roundtrips_compose() {
        let s = compose("test", addr(53));
        let parsed = parse(&s).unwrap();
        assert_eq!(parsed.dns, addr(53));
        assert_eq!(parsed.domain, "test");
    }

    #[test]
    fn parse_tolerates_comments_and_extra_keys() {
        let text = "\
# operator note
[Resolve]
DNS=127.0.0.1:5353
Domains=~test
DNSSEC=allow-downgrade
LLMNR=no
";
        let parsed = parse(text).unwrap();
        assert_eq!(parsed.dns, addr(5353));
        assert_eq!(parsed.domain, "test");
    }

    #[test]
    fn parse_ignores_keys_outside_resolve_section() {
        let text = "\
[Other]
DNS=8.8.8.8:53
Domains=~example

[Resolve]
DNS=127.0.0.1:53
Domains=~test
";
        let parsed = parse(text).unwrap();
        assert_eq!(parsed.dns, addr(53));
        assert_eq!(parsed.domain, "test");
    }

    #[test]
    fn each_reader_uses_only_its_own_section() {
        let cases = [
            ("Resolve", true, false),
            ("Delegate", false, true),
            ("Other", false, false),
        ];
        for (section, drop_in, delegate) in cases {
            let text = format!("[{section}]\nDNS=127.0.0.1:1053\nDomains=~test\n");
            assert_eq!(parse(&text).is_some(), drop_in, "{section}");
            assert_eq!(
                delegate_target(&text, "test").is_some(),
                delegate,
                "{section}"
            );
        }
    }

    #[test]
    fn delegate_target_table() {
        let cases = [
            ("DNS=127.0.0.1:1053\nDomains=~test", Some("127.0.0.1:1053")),
            (
                "# note\nDNS = 127.0.0.1:1053\nDomains = test",
                Some("127.0.0.1:1053"),
            ),
            ("DNS=127.0.0.1\nDomains=~test", Some("127.0.0.1:53")),
            ("DNS=::1\nDomains=~test", Some("[::1]:53")),
            (
                "DNS=127.0.0.1:1053\nDomains=~dev ~test",
                Some("127.0.0.1:1053"),
            ),
            (
                "DNS=127.0.0.1:1053\nDomains=~dev\nDomains=~test",
                Some("127.0.0.1:1053"),
            ),
            (
                "DNS=127.0.0.1:1053\nDomains=~test\nDomains=\nDomains=~dev",
                None,
            ),
            ("DNS=127.0.0.1:1053\nDNS=\nDomains=~test", None),
            (
                "DNS=127.0.0.1:53\nDNS=\nDNS=127.0.0.1:1053\nDomains=~test",
                Some("127.0.0.1:1053"),
            ),
            ("DNS=127.0.0.1:1053 1.1.1.1\nDomains=~test", None),
            ("DNS=localhost\nDomains=~test", None),
            ("DNS=127.0.0.1:1053\nDomains=~mytest ~test.dev", None),
            ("DNS=127.0.0.1:1053", None),
            ("Domains=~test", None),
        ];
        for (body, want) in cases {
            let got = delegate_target(&format!("[Delegate]\n{body}\n"), "test");
            assert_eq!(got, want.map(|w| w.parse().unwrap()), "{body}");
        }
    }

    #[test]
    fn a_drop_in_needs_a_port() {
        assert!(parse("[Resolve]\nDNS=127.0.0.1\nDomains=~test\n").is_none());
    }

    #[test]
    fn parse_missing_dns_returns_none() {
        let text = "[Resolve]\nDomains=~test\n";
        assert!(parse(text).is_none());
    }

    #[test]
    fn parse_missing_domains_returns_none() {
        let text = "[Resolve]\nDNS=127.0.0.1:53\n";
        assert!(parse(text).is_none());
    }

    #[test]
    fn matches_ignores_comments() {
        let s = format!("# managed by yerd\n{}", compose("test", addr(53)));
        assert!(matches(&s, "test", addr(53)));
    }

    #[test]
    fn matches_false_on_tld_mismatch() {
        let s = compose("test", addr(53));
        assert!(!matches(&s, "dev", addr(53)));
    }

    #[test]
    fn matches_false_on_addr_mismatch() {
        let s = compose("test", addr(53));
        assert!(!matches(&s, "test", addr(5353)));
    }

    #[test]
    fn parse_handles_domains_without_tilde_prefix() {
        let text = "[Resolve]\nDNS=127.0.0.1:53\nDomains=test\n";
        let parsed = parse(text).unwrap();
        assert_eq!(parsed.domain, "test");
    }
}
