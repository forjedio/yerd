//! Elasticsearch's own release sources: which versions exist, which ones Yerd
//! offers, where this host's tarball lives, and whether a downloaded tarball
//! is the one Elastic published.
//!
//! Yerd hosts nothing for Elasticsearch. The candidate versions come from
//! Elastic's version API ([`VERSIONS_URL`]), which also lists versions whose
//! downloads are not published yet, so the daemon confirms each candidate by
//! fetching its `.sha512` before offering it ([`probe_order`]). Tarballs are
//! fetched unmodified from [`DOWNLOAD_BASE`] under the Elastic License 2.0;
//! their URLs are built from constants and a validated label, never taken
//! from a feed, and each is checked against the SHA-512 Elastic publishes
//! beside it.
//!
//! This module also names the Yerd-owned config directory Elasticsearch reads
//! through `ES_PATH_CONF` ([`CONFIG_DIR`] and the files in it), which the
//! manager lays out before every start.
//!
//! Pure: no I/O. The daemon fetches and unpacks; this module only parses and
//! decides.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::ServiceError;
use crate::release::{Arch, Os};
use crate::version::ServiceVersion;

/// Elastic's version API: every published (and some not yet published)
/// version label.
pub const VERSIONS_URL: &str = "https://artifacts-api.elastic.co/v1/versions";

/// The URL prefix every Elasticsearch tarball and `.sha512` is fetched from.
pub const DOWNLOAD_BASE: &str = "https://artifacts.elastic.co/downloads/elasticsearch/";

/// The message id of the licence notice shown whenever Elasticsearch is
/// installed. Its text lives in the `yerd-i18n` catalogs (`common.ftl`).
pub const LICENSE_NOTICE_ID: &str = "common-elasticsearch-license-notice";

/// The most candidates per offered line the daemon probes, newest first,
/// before leaving the line out of the listing.
pub const PROBE_LIMIT: usize = 3;

/// The managed JVM heap options: a fixed 1 GiB heap instead of Elasticsearch's
/// default of half the machine's RAM.
pub const HEAP_OPTIONS: &str = "-Xms1g\n-Xmx1g\n";

/// The config directory inside the service's state dir that `ES_PATH_CONF`
/// points at. It holds the rendered config, the copied JVM and logging files,
/// the heap options, and the `elasticsearch.keystore` Elasticsearch creates on
/// first start, so it lives outside the install dir.
pub const CONFIG_DIR: &str = "config";

/// The main config file inside [`CONFIG_DIR`], rendered by Yerd on every start.
pub const MAIN_CONFIG: &str = "elasticsearch.yml";

/// Files copied from the selected install into [`CONFIG_DIR`] on every start,
/// so a version change brings that version's own JVM and logging defaults.
pub const INSTALL_CONFIG_FILES: [&str; 2] = ["config/jvm.options", "config/log4j2.properties"];

/// The managed heap options file inside [`CONFIG_DIR`]. Other files a user
/// puts in `jvm.options.d/` are left alone and read after it in name order.
pub const HEAP_OPTIONS_FILE: &str = "jvm.options.d/10-yerd-heap.options";

/// The node's own log directory (`path.logs`), a sibling of the instance log.
pub const LOGS_DIR: &str = "logs";

/// The JVM temp directory (`ES_TMPDIR`), a sibling of the instance log, so
/// nothing is written to the system temp dir or the install dir.
pub const TMP_DIR: &str = "tmp";

#[derive(Deserialize)]
struct VersionsBody {
    versions: Vec<String>,
}

/// The platform token in Elastic's tarball names for this host, or `None`
/// on an Intel Mac: Elastic no longer publishes `darwin-x86_64` builds for
/// current releases (8.19 and 9.x).
#[must_use]
pub fn platform(os: Os, arch: Arch) -> Option<&'static str> {
    match (os, arch) {
        (Os::Macos, Arch::Aarch64) => Some("darwin-aarch64"),
        (Os::Macos, Arch::X86_64) => None,
        (Os::Linux, Arch::X86_64) => Some("linux-x86_64"),
        (Os::Linux, Arch::Aarch64) => Some("linux-aarch64"),
    }
}

/// Parse the version API body, keeping only plain `<major>.<minor>.<patch>`
/// labels (so `-SNAPSHOT` builds are dropped), ascending.
///
/// # Errors
///
/// [`ServiceError::ListingParse`] when the body is not a JSON object with a
/// `versions` array of strings.
pub fn parse_versions(body: &[u8]) -> Result<Vec<ServiceVersion>, ServiceError> {
    let parsed: VersionsBody =
        serde_json::from_slice(body).map_err(|e| ServiceError::ListingParse {
            detail: format!("Elasticsearch versions: {e}"),
        })?;
    let mut out: Vec<ServiceVersion> = parsed
        .versions
        .iter()
        .filter(|label| is_numeric_triple(label))
        .filter_map(|label| label.parse().ok())
        .collect();
    out.sort();
    out.dedup();
    Ok(out)
}

/// Whether `label` is exactly three dot-separated runs of ASCII digits.
#[must_use]
pub fn is_numeric_triple(label: &str) -> bool {
    let parts: Vec<&str> = label.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether `version` belongs to a line Yerd offers: any 9.x, or exactly 8.19.
#[must_use]
pub fn is_offered_line(version: &ServiceVersion) -> bool {
    version.major() == "9" || version.release_line() == "8.19"
}

/// The candidates to probe for downloadability: all 9.x versions newest first,
/// then all 8.19.x newest first, each group cut to [`PROBE_LIMIT`]. The daemon
/// offers the first candidate of each group whose `.sha512` is published.
#[must_use]
pub fn probe_order(versions: &[ServiceVersion]) -> Vec<Vec<ServiceVersion>> {
    let group = |keep: fn(&ServiceVersion) -> bool| {
        let mut picked: Vec<ServiceVersion> = versions
            .iter()
            .filter(|v| is_numeric_triple(v.as_str()) && keep(v))
            .cloned()
            .collect();
        picked.sort_by(|a, b| b.cmp(a));
        picked.truncate(PROBE_LIMIT);
        picked
    };
    vec![
        group(|v| v.major() == "9"),
        group(|v| v.release_line() == "8.19"),
    ]
}

/// The tarball file name, e.g. `elasticsearch-9.6.0-darwin-aarch64.tar.gz`.
#[must_use]
pub fn tarball_name(version: &ServiceVersion, platform: &str) -> String {
    format!("elasticsearch-{version}-{platform}.tar.gz")
}

/// The tarball URL under [`DOWNLOAD_BASE`].
#[must_use]
pub fn tarball_url(version: &ServiceVersion, platform: &str) -> String {
    format!("{DOWNLOAD_BASE}{}", tarball_name(version, platform))
}

/// The URL of the SHA-512 file Elastic publishes beside the tarball.
#[must_use]
pub fn sha512_url(version: &ServiceVersion, platform: &str) -> String {
    format!("{}.sha512", tarball_url(version, platform))
}

/// The hex digest from a `.sha512` body: the first line must be 128 hex
/// characters, whitespace, then exactly `expected_name`.
///
/// # Errors
///
/// [`ServiceError::Integrity`] when the body does not have that shape or
/// names another file.
pub fn parse_sha512(body: &str, expected_name: &str) -> Result<String, ServiceError> {
    let bad = |detail: String| ServiceError::Integrity {
        what: expected_name.to_owned(),
        detail,
    };
    let line = body.lines().next().unwrap_or_default();
    let mut fields = line.split_whitespace();
    let (Some(hex), Some(name), None) = (fields.next(), fields.next(), fields.next()) else {
        return Err(bad("malformed sha512 file".to_owned()));
    };
    if hex.len() != 128 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(bad("malformed sha512 digest".to_owned()));
    }
    if name != expected_name {
        return Err(bad(format!("sha512 file names {name}")));
    }
    Ok(hex.to_owned())
}

/// Check an already computed hex SHA-512 `got` against the published `want`,
/// case-insensitively.
///
/// # Errors
///
/// [`ServiceError::Integrity`] naming `what` when the digests differ.
pub fn verify_sha512_hex(got: &str, want: &str, what: &str) -> Result<(), ServiceError> {
    if got.eq_ignore_ascii_case(want.trim()) {
        Ok(())
    } else {
        Err(ServiceError::Integrity {
            what: what.to_owned(),
            detail: format!("expected sha512 {}, got {got}", want.trim()),
        })
    }
}

/// The node's log directory ([`LOGS_DIR`]) beside the instance log file.
#[must_use]
pub fn logs_dir(log_path: &Path) -> PathBuf {
    log_path.with_file_name(LOGS_DIR)
}

/// The JVM temp directory ([`TMP_DIR`]) beside the instance log file.
#[must_use]
pub fn tmp_dir(log_path: &Path) -> PathBuf {
    log_path.with_file_name(TMP_DIR)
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

    /// Trimmed from the live `artifacts-api.elastic.co/v1/versions` body
    /// (2026-12-28), plus one 8.18 entry the live list no longer carries.
    const FIXTURE: &str = r#"{"versions":["8.18.8","8.19.24","8.19.25","8.19.26","8.19.27-SNAPSHOT","8.19.27","9.4.11","9.5.8-SNAPSHOT","9.5.9","9.6.0","9.6.1-SNAPSHOT","9.6.1","9.7.0-SNAPSHOT"],"aliases":["8.19","9.6"],"manifests":{}}"#;

    const REAL_SHA: &str = "be99ef30cef9ed83564bf810e7128e76aa8050d7c1d0cc455e1a996765aa5b891d48546eee99adf067158c83cf16fb7bb91edac91b797725cbf84b25c16d4464";

    fn ver(s: &str) -> ServiceVersion {
        s.parse().unwrap()
    }

    fn vers(list: &[&str]) -> Vec<ServiceVersion> {
        list.iter().map(|s| ver(s)).collect()
    }

    #[test]
    fn parse_versions_drops_snapshots_and_sorts() {
        let got = parse_versions(FIXTURE.as_bytes()).unwrap();
        assert_eq!(
            got,
            vers(&[
                "8.18.8", "8.19.24", "8.19.25", "8.19.26", "8.19.27", "9.4.11", "9.5.9", "9.6.0",
                "9.6.1"
            ])
        );
    }

    #[test]
    fn parse_versions_rejects_other_bodies() {
        let services_json = r#"{"schema":1,"services":{"redis":{"versions":[]}}}"#;
        for body in ["", "not json", "[]", services_json, r#"{"versions":[1,2]}"#] {
            assert!(
                matches!(
                    parse_versions(body.as_bytes()),
                    Err(ServiceError::ListingParse { .. })
                ),
                "{body:?}"
            );
        }
    }

    #[test]
    fn probe_order_groups_nine_then_eight_nineteen_newest_first() {
        let all = parse_versions(FIXTURE.as_bytes()).unwrap();
        assert_eq!(
            probe_order(&all),
            vec![
                vers(&["9.6.1", "9.6.0", "9.5.9"]),
                vers(&["8.19.27", "8.19.26", "8.19.25"]),
            ]
        );
        let mut with_next = all.clone();
        with_next.push(ver("9.7.0"));
        assert_eq!(
            probe_order(&with_next).first().unwrap(),
            &vers(&["9.7.0", "9.6.1", "9.6.0"])
        );
        assert_eq!(
            probe_order(&vers(&["8.18.8", "10.0.0"])),
            vec![Vec::new(), Vec::new()]
        );
    }

    #[test]
    fn offered_lines_are_nine_and_eight_nineteen() {
        let cases = [
            ("8.19.3", true),
            ("8.19.27", true),
            ("8.18.9", false),
            ("9.0.0", true),
            ("9.6.1", true),
            ("10.0.0", false),
            ("7.17.29", false),
        ];
        for (label, want) in cases {
            assert_eq!(is_offered_line(&ver(label)), want, "{label}");
        }
    }

    #[test]
    fn numeric_triples_only() {
        let cases = [
            ("9.6.0", true),
            ("10.11.12", true),
            ("9.6", false),
            ("9.6.0.1", false),
            ("9.6.0-SNAPSHOT", false),
            ("9..0", false),
            ("v9.6.0", false),
            ("", false),
        ];
        for (label, want) in cases {
            assert_eq!(is_numeric_triple(label), want, "{label}");
        }
    }

    #[test]
    fn platform_tokens_per_host() {
        let cases = [
            (Os::Macos, Arch::Aarch64, Some("darwin-aarch64")),
            (Os::Macos, Arch::X86_64, None),
            (Os::Linux, Arch::X86_64, Some("linux-x86_64")),
            (Os::Linux, Arch::Aarch64, Some("linux-aarch64")),
        ];
        for (os, arch, want) in cases {
            assert_eq!(platform(os, arch), want, "{os:?} {arch:?}");
        }
    }

    #[test]
    fn urls_are_built_from_constants() {
        let v = ver("9.6.0");
        assert_eq!(
            tarball_url(&v, "darwin-aarch64"),
            "https://artifacts.elastic.co/downloads/elasticsearch/elasticsearch-9.6.0-darwin-aarch64.tar.gz"
        );
        assert_eq!(
            sha512_url(&v, "linux-x86_64"),
            "https://artifacts.elastic.co/downloads/elasticsearch/elasticsearch-9.6.0-linux-x86_64.tar.gz.sha512"
        );
        assert_eq!(
            tarball_name(&ver("8.19.27"), "linux-aarch64"),
            "elasticsearch-8.19.27-linux-aarch64.tar.gz"
        );
    }

    #[test]
    fn parse_sha512_accepts_the_published_shape() {
        let name = "elasticsearch-9.6.0-darwin-aarch64.tar.gz";
        let body = format!("{REAL_SHA}  {name}\n");
        assert_eq!(parse_sha512(&body, name).unwrap(), REAL_SHA);
        assert_eq!(
            parse_sha512(&format!("{REAL_SHA} {name}"), name).unwrap(),
            REAL_SHA
        );
    }

    #[test]
    fn parse_sha512_rejects_bad_bodies() {
        let name = "elasticsearch-9.6.0-darwin-aarch64.tar.gz";
        let short = REAL_SHA.get(..127).unwrap();
        let long = format!("{REAL_SHA}0");
        let non_hex = format!("{}g", REAL_SHA.get(..127).unwrap());
        let cases = [
            format!("{REAL_SHA}  elasticsearch-9.6.0-linux-x86_64.tar.gz\n"),
            format!("{short}  {name}\n"),
            format!("{long}  {name}\n"),
            format!("{non_hex}  {name}\n"),
            format!("{REAL_SHA}\n"),
            format!("{REAL_SHA}  {name} extra\n"),
            String::new(),
        ];
        for body in cases {
            assert!(
                matches!(
                    parse_sha512(&body, name),
                    Err(ServiceError::Integrity { .. })
                ),
                "{body:?}"
            );
        }
    }

    #[test]
    fn verify_sha512_hex_is_case_insensitive() {
        assert!(verify_sha512_hex(REAL_SHA, &REAL_SHA.to_ascii_uppercase(), "x").is_ok());
        assert!(verify_sha512_hex(&REAL_SHA.to_ascii_uppercase(), REAL_SHA, "x").is_ok());
        match verify_sha512_hex(&"0".repeat(128), REAL_SHA, "the tarball") {
            Err(ServiceError::Integrity { what, detail }) => {
                assert_eq!(what, "the tarball");
                assert!(detail.contains("expected sha512"), "{detail}");
                assert!(detail.contains(REAL_SHA), "{detail}");
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn logs_and_tmp_dirs_sit_beside_the_log_file() {
        let log = Path::new("/s/services/elasticsearch/elasticsearch.log");
        assert_eq!(
            logs_dir(log),
            PathBuf::from("/s/services/elasticsearch/logs")
        );
        assert_eq!(tmp_dir(log), PathBuf::from("/s/services/elasticsearch/tmp"));
    }
}
