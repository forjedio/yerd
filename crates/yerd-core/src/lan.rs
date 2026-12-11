//! Pure rules for serving one site on its own LAN port (`yerd lan open`).
//!
//! A site opened on the LAN gets a stable port from [`PORT_RANGE`], saved in
//! config, and is served at `http://<lan-ip>:<port>` with no `.test` name, so
//! a phone that can't resolve `.test` still reaches it. This module owns the
//! port pool, the URL shape and the `.env` checks that warn when a site would
//! still send the device to a `.test` URL. It does no I/O: the port probe
//! arrives as a closure and the `.env` text as a string.

use std::collections::BTreeSet;
use std::net::Ipv4Addr;
use std::ops::RangeInclusive;

/// Ports handed out to sites opened on the LAN. Kept clear of the app-site
/// pool (`8100..=8999`), the rootless web ports (`8080`/`8443`) and the
/// remote-setup port (`7073`).
pub const PORT_RANGE: RangeInclusive<u16> = 7400..=7599;

/// The `.env` keys whose value, when it points at a `.test` host, makes the
/// app send a LAN device to a URL the device can't resolve.
pub const URL_ENV_KEYS: [&str; 2] = ["APP_URL", "ASSET_URL"];

/// The first port in [`PORT_RANGE`] that is neither in `taken` nor reported
/// busy by `is_free`. `None` when the range is exhausted.
#[must_use]
pub fn allocate_port(taken: &BTreeSet<u16>, is_free: impl Fn(u16) -> bool) -> Option<u16> {
    PORT_RANGE
        .into_iter()
        .find(|p| !taken.contains(p) && is_free(*p))
}

/// The URL a LAN device opens for a site on `port`.
#[must_use]
pub fn site_url(ip: Ipv4Addr, port: u16) -> String {
    format!("http://{ip}:{port}")
}

/// Whether a `Host` header value (`host` or `host:port`) names an IP literal,
/// IPv4 or bracketed IPv6.
///
/// A site's LAN port serves one fixed site, so it can't route by name. It
/// accepts an IP literal, which is what a device on the LAN sends, and refuses
/// other hostnames: a DNS-rebinding page can only send its own hostname, never
/// an IP literal.
#[must_use]
pub fn host_is_ip_literal(raw_host: &str) -> bool {
    let raw_host = raw_host.trim();
    if let Some(rest) = raw_host.strip_prefix('[') {
        let Some((inside, after)) = rest.split_once(']') else {
            return false;
        };
        let port_ok = after.is_empty() || after.strip_prefix(':').is_some_and(is_port);
        return port_ok && inside.parse::<std::net::Ipv6Addr>().is_ok();
    }
    let (host, port_ok) = match raw_host.split_once(':') {
        Some((host, port)) => (host, is_port(port)),
        None => (raw_host, true),
    };
    port_ok && host.parse::<Ipv4Addr>().is_ok()
}

fn is_port(s: &str) -> bool {
    !s.is_empty() && s.parse::<u16>().is_ok()
}

/// The [`URL_ENV_KEYS`] whose active value in `env` (the text of a `.env`
/// file) is a URL on a `.{tld}` host, in [`URL_ENV_KEYS`] order.
///
/// Only active `KEY=value` lines count; a commented-out line is ignored. The
/// value may be quoted, and an `export ` prefix is allowed. When a key appears
/// more than once the last line wins, as it does for most `.env` loaders.
#[must_use]
pub fn local_url_keys(env: &str, tld: &str) -> Vec<&'static str> {
    URL_ENV_KEYS
        .into_iter()
        .filter(|key| last_value(env, key).is_some_and(|value| url_host_in_tld(value, tld)))
        .collect()
}

fn last_value<'a>(env: &'a str, key: &str) -> Option<&'a str> {
    env.lines().rev().find_map(|line| {
        let line = line.trim();
        let line = line.strip_prefix("export ").unwrap_or(line);
        let (k, v) = line.split_once('=')?;
        (k.trim() == key).then(|| dotenv_value(v))
    })
}

/// A `.env` value with its quotes and any trailing ` # comment` removed. A `#`
/// inside quotes, or one not preceded by whitespace, is part of the value.
fn dotenv_value(raw: &str) -> &str {
    let raw = raw.trim();
    for quote in ['"', '\''] {
        if let Some(rest) = raw.strip_prefix(quote) {
            return rest.split_once(quote).map_or(rest, |(inner, _)| inner);
        }
    }
    let end = raw
        .char_indices()
        .find(|&(i, c)| {
            c == '#'
                && raw
                    .get(..i)
                    .is_some_and(|before| before.ends_with(char::is_whitespace))
        })
        .map_or(raw.len(), |(i, _)| i);
    raw.get(..end).unwrap_or(raw).trim_end()
}

fn url_host_in_tld(value: &str, tld: &str) -> bool {
    let Some((_, rest)) = value.split_once("://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let authority = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    let host = authority.split(':').next().unwrap_or_default();
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let tld = tld.trim_start_matches('.').to_ascii_lowercase();
    !tld.is_empty() && (host == tld || host.ends_with(&format!(".{tld}")))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn allocate_port_skips_taken_and_busy_ports() {
        let cases: [(&[u16], &[u16], Option<u16>); 4] = [
            (&[], &[], Some(7400)),
            (&[7400], &[], Some(7401)),
            (&[7400], &[7401, 7402], Some(7403)),
            (&[], &[7400, 7401], Some(7402)),
        ];
        for (taken, busy, want) in cases {
            let taken: BTreeSet<u16> = taken.iter().copied().collect();
            assert_eq!(allocate_port(&taken, |p| !busy.contains(&p)), want);
        }
    }

    #[test]
    fn allocate_port_is_none_when_the_range_is_exhausted() {
        let taken: BTreeSet<u16> = PORT_RANGE.collect();
        assert_eq!(allocate_port(&taken, |_| true), None);
        assert_eq!(allocate_port(&BTreeSet::new(), |_| false), None);
    }

    #[test]
    fn site_url_is_plain_http_on_the_lan_ip() {
        assert_eq!(
            site_url(Ipv4Addr::new(192, 168, 1, 42), 7400),
            "http://192.168.1.42:7400"
        );
    }

    #[test]
    fn local_url_keys_table() {
        let cases: [(&str, &str, &[&str]); 17] = [
            ("no keys", "APP_NAME=x\n", &[]),
            ("app url on tld", "APP_URL=http://app.test\n", &["APP_URL"]),
            (
                "both keys",
                "APP_URL=https://app.test\nASSET_URL=https://cdn.app.test/x\n",
                &["APP_URL", "ASSET_URL"],
            ),
            ("quoted", "APP_URL=\"http://app.test\"\n", &["APP_URL"]),
            (
                "single quoted",
                "ASSET_URL='http://app.test'\n",
                &["ASSET_URL"],
            ),
            (
                "export prefix",
                "export APP_URL=http://app.test\n",
                &["APP_URL"],
            ),
            ("with port", "APP_URL=http://app.test:8080/\n", &["APP_URL"]),
            ("commented", "# APP_URL=http://app.test\n", &[]),
            ("other host", "APP_URL=http://192.168.1.4:7400\n", &[]),
            ("tld as substring", "APP_URL=http://app.testing.dev\n", &[]),
            ("empty value", "APP_URL=\n", &[]),
            (
                "last line wins",
                "APP_URL=http://app.test\nAPP_URL=http://localhost\n",
                &[],
            ),
            ("upper case host", "APP_URL=HTTP://APP.TEST\n", &["APP_URL"]),
            (
                "trailing comment",
                "APP_URL=http://app.test # local URL\n",
                &["APP_URL"],
            ),
            (
                "quoted with trailing comment",
                "APP_URL=\"http://app.test\" # local URL\n",
                &["APP_URL"],
            ),
            (
                "hash inside quotes",
                "APP_URL=\"http://app.test/#top\"\n",
                &["APP_URL"],
            ),
            (
                "comment naming a test URL",
                "APP_URL=http://192.168.1.4:7400 # was http://app.test\n",
                &[],
            ),
        ];
        for (label, env, want) in cases {
            assert_eq!(local_url_keys(env, "test"), want, "{label}");
        }
    }

    #[test]
    fn host_is_ip_literal_table() {
        let cases: [(&str, bool); 14] = [
            ("192.168.1.42", true),
            ("192.168.1.42:7400", true),
            ("127.0.0.1:7400", true),
            ("[::1]", true),
            ("[::1]:7400", true),
            ("[fe80::1]:7400", true),
            ("attacker.example", false),
            ("attacker.example:7400", false),
            ("shop.test:7400", false),
            ("localhost:7400", false),
            ("192.168.1.42:", false),
            ("192.168.1.42:port", false),
            ("[::1]x", false),
            ("", false),
        ];
        for (host, want) in cases {
            assert_eq!(host_is_ip_literal(host), want, "{host:?}");
        }
    }

    #[test]
    fn local_url_keys_follows_the_configured_tld() {
        assert_eq!(
            local_url_keys("APP_URL=http://app.localhost\n", "localhost"),
            ["APP_URL"]
        );
        assert!(local_url_keys("APP_URL=http://app.test\n", "localhost").is_empty());
        assert!(local_url_keys("APP_URL=http://app.test\n", "").is_empty());
    }

    #[test]
    fn local_url_keys_ignores_userinfo() {
        assert!(local_url_keys("APP_URL=http://x.test@example.com\n", "test").is_empty());
        assert_eq!(
            local_url_keys("APP_URL=http://user@app.test\n", "test"),
            ["APP_URL"]
        );
    }
}
