//! `ClickHouse`'s own GitHub Releases: which server builds exist, which one fits
//! this host, and which release lines Yerd offers.
//!
//! Yerd hosts nothing for `ClickHouse`. The daemon reads the first page of the
//! upstream releases API ([`RELEASES_URL`]), and this module keeps only the
//! official builds Yerd can run unmodified: the bare `clickhouse-macos` and
//! `clickhouse-macos-aarch64` binaries, and the Linux
//! `clickhouse-common-static-<version>-{amd64,arm64}.tgz` archives. Each asset
//! must carry the `sha256:` digest GitHub computes and a download URL under
//! [`DOWNLOAD_PREFIX`], so a release entry can never point an install at
//! another host or an unverifiable file.
//!
//! The picker offers every LTS line seen on the page plus the newest stable
//! line, the newest patch of each ([`offered_versions`]).
//!
//! Pure: no I/O. The daemon fetches the page and the asset and unpacks it; this
//! module only parses and decides.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::error::ServiceError;
use crate::release::{Arch, Os};
use crate::version::ServiceVersion;

/// The upstream releases API page Yerd reads: page 1, which spans the last few
/// weeks and so holds every live release line.
pub const RELEASES_URL: &str =
    "https://api.github.com/repos/ClickHouse/ClickHouse/releases?per_page=100";

/// The only URL prefix a `ClickHouse` asset may be downloaded from.
pub const DOWNLOAD_PREFIX: &str = "https://github.com/ClickHouse/ClickHouse/releases/download/";

/// The release channel a `ClickHouse` tag belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// A long-term-support line (`v<version>-lts`).
    Lts,
    /// A regular stable line (`v<version>-stable`).
    Stable,
}

/// One host build attached to a release, already checked to be verifiable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseAsset {
    /// The asset file name, e.g. `clickhouse-macos-aarch64`.
    pub name: String,
    /// The download URL, always under [`DOWNLOAD_PREFIX`].
    pub url: String,
    /// The lowercase or uppercase hex SHA-256 GitHub published for it.
    pub sha256: String,
}

/// One parsed `ClickHouse` release with the host builds Yerd can use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// The four-part version, e.g. `26.8.78.4`.
    pub version: ServiceVersion,
    /// LTS or stable.
    pub channel: Channel,
    /// The verifiable host builds among the release's assets.
    pub assets: Vec<ReleaseAsset>,
}

/// How a downloaded asset is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactKind {
    /// A bare self-extracting binary (macOS).
    Binary,
    /// A gzip tarball holding `usr/bin/clickhouse` (Linux).
    TarGz,
}

/// One asset to download for this host and the digest it must match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClickHouseDownload {
    /// The download URL under [`DOWNLOAD_PREFIX`].
    pub url: String,
    /// The published hex SHA-256.
    pub sha256: String,
    /// How the asset is laid out.
    pub kind: ArtifactKind,
}

#[derive(Deserialize)]
struct ApiRelease {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    #[serde(default)]
    name: String,
    #[serde(default)]
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

/// Parse a releases API page into the releases Yerd can offer. Drafts,
/// prereleases and tags that are not `v<a>.<b>.<c>.<d>-lts` or `-stable` are
/// skipped, and only verifiable host assets are kept.
///
/// # Errors
///
/// [`ServiceError::ListingParse`] when the body is not a JSON array of
/// releases.
pub fn parse_releases(body: &[u8]) -> Result<Vec<Release>, ServiceError> {
    let parsed: Vec<ApiRelease> =
        serde_json::from_slice(body).map_err(|e| ServiceError::ListingParse {
            detail: format!("ClickHouse releases: {e}"),
        })?;
    Ok(parsed
        .into_iter()
        .filter(|r| !r.draft && !r.prerelease)
        .filter_map(|r| {
            let (version, channel) = parse_tag(&r.tag_name)?;
            let assets = r
                .assets
                .iter()
                .filter(|a| is_host_asset(&a.name, version.as_str()))
                .filter_map(verifiable)
                .collect();
            Some(Release {
                version,
                channel,
                assets,
            })
        })
        .collect())
}

/// The version and channel of a `v<a>.<b>.<c>.<d>-(lts|stable)` tag.
fn parse_tag(tag: &str) -> Option<(ServiceVersion, Channel)> {
    let rest = tag.strip_prefix('v')?;
    let (number, channel) = if let Some(n) = rest.strip_suffix("-lts") {
        (n, Channel::Lts)
    } else if let Some(n) = rest.strip_suffix("-stable") {
        (n, Channel::Stable)
    } else {
        return None;
    };
    let parts: Vec<&str> = number.split('.').collect();
    let well_formed = parts.len() == 4
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    if !well_formed {
        return None;
    }
    Some((number.parse().ok()?, channel))
}

fn host_asset_names(version: &str) -> [String; 4] {
    [
        "clickhouse-macos".to_owned(),
        "clickhouse-macos-aarch64".to_owned(),
        format!("clickhouse-common-static-{version}-amd64.tgz"),
        format!("clickhouse-common-static-{version}-arm64.tgz"),
    ]
}

fn is_host_asset(name: &str, version: &str) -> bool {
    host_asset_names(version).iter().any(|n| n == name)
}

/// The asset when its URL is under [`DOWNLOAD_PREFIX`] and it carries a
/// `sha256:` digest of 64 hex characters.
fn verifiable(asset: &ApiAsset) -> Option<ReleaseAsset> {
    let hex = asset.digest.as_deref()?.strip_prefix("sha256:")?;
    let digest_ok = hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit());
    let url_ok = asset.browser_download_url.starts_with(DOWNLOAD_PREFIX);
    (digest_ok && url_ok).then(|| ReleaseAsset {
        name: asset.name.clone(),
        url: asset.browser_download_url.clone(),
        sha256: hex.to_owned(),
    })
}

/// The build of `release` for this host, if it has one.
#[must_use]
pub fn pick(release: &Release, os: Os, arch: Arch) -> Option<ClickHouseDownload> {
    let version = release.version.as_str();
    let (name, kind) = match (os, arch) {
        (Os::Macos, Arch::Aarch64) => ("clickhouse-macos-aarch64".to_owned(), ArtifactKind::Binary),
        (Os::Macos, Arch::X86_64) => ("clickhouse-macos".to_owned(), ArtifactKind::Binary),
        (Os::Linux, Arch::X86_64) => (
            format!("clickhouse-common-static-{version}-amd64.tgz"),
            ArtifactKind::TarGz,
        ),
        (Os::Linux, Arch::Aarch64) => (
            format!("clickhouse-common-static-{version}-arm64.tgz"),
            ArtifactKind::TarGz,
        ),
    };
    release
        .assets
        .iter()
        .find(|a| a.name == name)
        .map(|a| ClickHouseDownload {
            url: a.url.clone(),
            sha256: a.sha256.clone(),
            kind,
        })
}

/// The release lines Yerd offers on this host: every LTS line plus the newest
/// stable line, among releases with a build for the host.
fn offered_lines(releases: &[Release], os: Os, arch: Arch) -> BTreeSet<String> {
    let hosted: Vec<&Release> = releases
        .iter()
        .filter(|r| pick(r, os, arch).is_some())
        .collect();
    let mut lines: BTreeSet<String> = hosted
        .iter()
        .filter(|r| r.channel == Channel::Lts)
        .map(|r| r.version.release_line().to_owned())
        .collect();
    let newest_stable = hosted
        .iter()
        .filter(|r| r.channel == Channel::Stable)
        .map(|r| &r.version)
        .max();
    if let Some(v) = newest_stable {
        lines.insert(v.release_line().to_owned());
    }
    lines
}

/// The versions the picker offers on this host: the newest patch of every LTS
/// line and of the newest stable line, ascending.
#[must_use]
pub fn offered_versions(releases: &[Release], os: Os, arch: Arch) -> Vec<ServiceVersion> {
    let lines = offered_lines(releases, os, arch);
    let mut newest: BTreeMap<&str, &ServiceVersion> = BTreeMap::new();
    for release in releases.iter().filter(|r| pick(r, os, arch).is_some()) {
        let line = release.version.release_line();
        if !lines.contains(line) {
            continue;
        }
        let entry = newest.entry(line).or_insert(&release.version);
        if release.version > **entry {
            *entry = &release.version;
        }
    }
    let mut out: Vec<ServiceVersion> = newest.into_values().cloned().collect();
    out.sort();
    out
}

/// The download for `version` on this host. Any release on the page with a
/// host build resolves when its line is offered, so a patch a stale picker
/// still shows installs after a newer one appears.
///
/// # Errors
///
/// [`ServiceError::VersionUnavailable`] when the version is not on the page,
/// has no build for this host, or belongs to a line Yerd does not offer.
pub fn resolve(
    releases: &[Release],
    version: &ServiceVersion,
    os: Os,
    arch: Arch,
) -> Result<ClickHouseDownload, ServiceError> {
    let lines = offered_lines(releases, os, arch);
    releases
        .iter()
        .filter(|r| r.version == *version && lines.contains(r.version.release_line()))
        .find_map(|r| pick(r, os, arch))
        .ok_or_else(|| ServiceError::VersionUnavailable {
            service: "clickhouse".to_owned(),
            version: version.clone(),
        })
}

/// Whether a Linux tarball member is the server binary,
/// `<root>/usr/bin/clickhouse` (a leading `./` is tolerated). Every other
/// member, including the symlinks beside it, is skipped.
#[must_use]
pub fn binary_member(member: &str) -> bool {
    let member = member.strip_prefix("./").unwrap_or(member);
    match member.split_once('/') {
        Some((root, rest)) => {
            !root.is_empty() && root != "." && root != ".." && rest == "usr/bin/clickhouse"
        }
        None => false,
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use serde_json::{json, Value};

    use super::*;

    const SHA: &str = "aa11bb22cc33dd44ee55ff66aa11bb22cc33dd44ee55ff66aa11bb22cc33dd44";

    fn url(tag: &str, name: &str) -> String {
        format!("{DOWNLOAD_PREFIX}{tag}/{name}")
    }

    fn asset(tag: &str, name: &str) -> Value {
        json!({
            "name": name,
            "browser_download_url": url(tag, name),
            "digest": format!("sha256:{SHA}"),
        })
    }

    fn release(version: &str, channel: &str) -> Value {
        let tag = format!("v{version}-{channel}");
        json!({
            "tag_name": tag,
            "draft": false,
            "prerelease": false,
            "body": null,
            "assets": [
                asset(&tag, "clickhouse-macos"),
                asset(&tag, "clickhouse-macos-aarch64"),
                asset(&tag, &format!("clickhouse-common-static-{version}-amd64.tgz")),
                asset(&tag, &format!("clickhouse-common-static-{version}-arm64.tgz")),
                asset(&tag, &format!("clickhouse-common-static-dbg-{version}-amd64.tgz")),
                asset(&tag, "clickhouse-freebsd"),
            ],
        })
    }

    fn parse(page: &Value) -> Vec<Release> {
        parse_releases(page.to_string().as_bytes()).unwrap()
    }

    fn v(s: &str) -> ServiceVersion {
        s.parse().unwrap()
    }

    fn fixture() -> Value {
        json!([
            release("26.12.9.19", "stable"),
            release("26.12.8.2", "stable"),
            release("26.11.5.1", "stable"),
            release("26.10.7.3", "stable"),
            release("26.8.78.4", "lts"),
            release("26.8.70.13", "lts"),
            release("26.3.90.1", "lts"),
        ])
    }

    const HOSTS: [(Os, Arch); 4] = [
        (Os::Macos, Arch::Aarch64),
        (Os::Macos, Arch::X86_64),
        (Os::Linux, Arch::X86_64),
        (Os::Linux, Arch::Aarch64),
    ];

    #[test]
    fn offers_every_lts_line_and_the_newest_stable_line() {
        let releases = parse(&fixture());
        for (os, arch) in HOSTS {
            assert_eq!(
                offered_versions(&releases, os, arch),
                vec![v("26.3.90.1"), v("26.8.78.4"), v("26.12.9.19")],
                "{os:?} {arch:?}"
            );
        }
    }

    #[test]
    fn keeps_only_the_four_host_assets() {
        let releases = parse(&fixture());
        let names: Vec<&str> = releases[0].assets.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "clickhouse-macos",
                "clickhouse-macos-aarch64",
                "clickhouse-common-static-26.12.9.19-amd64.tgz",
                "clickhouse-common-static-26.12.9.19-arm64.tgz",
            ]
        );
    }

    #[test]
    fn picks_the_build_for_each_host() {
        let releases = parse(&json!([release("26.8.78.4", "lts")]));
        let tag = "v26.8.78.4-lts";
        let cases: &[(Os, Arch, &str, ArtifactKind)] = &[
            (
                Os::Macos,
                Arch::Aarch64,
                "clickhouse-macos-aarch64",
                ArtifactKind::Binary,
            ),
            (
                Os::Macos,
                Arch::X86_64,
                "clickhouse-macos",
                ArtifactKind::Binary,
            ),
            (
                Os::Linux,
                Arch::X86_64,
                "clickhouse-common-static-26.8.78.4-amd64.tgz",
                ArtifactKind::TarGz,
            ),
            (
                Os::Linux,
                Arch::Aarch64,
                "clickhouse-common-static-26.8.78.4-arm64.tgz",
                ArtifactKind::TarGz,
            ),
        ];
        for (os, arch, name, kind) in cases {
            assert_eq!(
                pick(&releases[0], *os, *arch),
                Some(ClickHouseDownload {
                    url: url(tag, name),
                    sha256: SHA.to_owned(),
                    kind: *kind,
                }),
                "{os:?} {arch:?}"
            );
        }
    }

    #[test]
    fn a_release_missing_a_host_asset_is_skipped_for_that_host_only() {
        let mut newest = release("26.8.78.4", "lts");
        newest["assets"]
            .as_array_mut()
            .unwrap()
            .retain(|a| a["name"] != "clickhouse-macos-aarch64");
        let releases = parse(&json!([newest, release("26.8.70.13", "lts")]));
        assert_eq!(
            offered_versions(&releases, Os::Macos, Arch::Aarch64),
            vec![v("26.8.70.13")]
        );
        assert_eq!(
            offered_versions(&releases, Os::Linux, Arch::X86_64),
            vec![v("26.8.78.4")]
        );
    }

    #[test]
    fn unverifiable_assets_are_ineligible() {
        let cases: &[(&str, Value)] = &[
            ("missing digest", Value::Null),
            ("sha512 digest", json!(format!("sha512:{SHA}"))),
            ("short digest", json!("sha256:abcd")),
            (
                "non-hex digest",
                json!(format!("sha256:{}", "z".repeat(64))),
            ),
        ];
        for (label, digest) in cases {
            let mut r = release("26.8.78.4", "lts");
            for a in r["assets"].as_array_mut().unwrap() {
                a["digest"] = digest.clone();
            }
            assert!(parse(&json!([r]))[0].assets.is_empty(), "{label}");
        }
        let mut off_prefix = release("26.8.78.4", "lts");
        for a in off_prefix["assets"].as_array_mut().unwrap() {
            a["browser_download_url"] = json!("https://example.com/clickhouse-macos");
        }
        assert!(parse(&json!([off_prefix]))[0].assets.is_empty());
    }

    #[test]
    fn drafts_prereleases_and_other_channels_are_ignored() {
        let mut draft = release("26.12.9.19", "stable");
        draft["draft"] = json!(true);
        let mut pre = release("26.12.8.2", "stable");
        pre["prerelease"] = json!(true);
        let page = json!([
            draft,
            pre,
            release("26.13.1.1", "testing"),
            release("26.13.1.2", "prestable"),
            { "tag_name": "v26.12-stable", "assets": [] },
            { "tag_name": "26.12.1.1-stable", "assets": [] },
            release("26.11.5.1", "stable"),
        ]);
        let releases = parse(&page);
        let versions: Vec<&str> = releases.iter().map(|r| r.version.as_str()).collect();
        assert_eq!(versions, vec!["26.11.5.1"]);
        assert_eq!(releases[0].channel, Channel::Stable);
    }

    #[test]
    fn resolve_accepts_any_patch_of_an_offered_line() {
        let releases = parse(&fixture());
        let got = resolve(&releases, &v("26.8.70.13"), Os::Linux, Arch::X86_64).unwrap();
        assert_eq!(
            got.url,
            url(
                "v26.8.70.13-lts",
                "clickhouse-common-static-26.8.70.13-amd64.tgz"
            )
        );
        assert_eq!(got.kind, ArtifactKind::TarGz);
    }

    #[test]
    fn resolve_refuses_absent_patches_and_lines_not_offered() {
        let releases = parse(&fixture());
        for version in ["26.8.1.1", "26.11.5.1", "26.10.7.3"] {
            assert!(
                matches!(
                    resolve(&releases, &v(version), Os::Macos, Arch::Aarch64),
                    Err(ServiceError::VersionUnavailable { ref service, .. }) if service == "clickhouse"
                ),
                "{version}"
            );
        }
    }

    #[test]
    fn binary_member_matches_only_the_server_binary() {
        let cases: &[(&str, bool)] = &[
            (
                "clickhouse-common-static-26.8.78.4/usr/bin/clickhouse",
                true,
            ),
            (
                "./clickhouse-common-static-26.8.78.4/usr/bin/clickhouse",
                true,
            ),
            (
                "clickhouse-common-static-26.8.78.4/usr/bin/clickhouse-extract-from-config",
                false,
            ),
            ("../usr/bin/clickhouse", false),
            ("usr/bin/clickhouse", false),
            ("clickhouse-common-static-26.8.78.4/usr/bin/", false),
            (
                "clickhouse-common-static-26.8.78.4/usr/share/clickhouse",
                false,
            ),
            ("clickhouse", false),
        ];
        for (member, want) in cases {
            assert_eq!(binary_member(member), *want, "{member}");
        }
    }

    #[test]
    fn malformed_json_is_a_listing_parse_error() {
        for body in [&b"not json"[..], b"{\"message\":\"rate limited\"}"] {
            assert!(matches!(
                parse_releases(body),
                Err(ServiceError::ListingParse { .. })
            ));
        }
    }
}
