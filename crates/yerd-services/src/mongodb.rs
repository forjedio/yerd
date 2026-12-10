//! `MongoDB`'s own release feeds: which server and `mongosh` builds exist, which
//! one fits this host, and whether a downloaded archive is the one `MongoDB`
//! published.
//!
//! Yerd hosts nothing for `MongoDB`. Versions come from `MongoDB`'s downloads
//! feed ([`MONGODB_FEED_URL`], the newest patch of each release line) and the
//! shell from the `mongosh` feed ([`MONGOSH_FEED_URL`]); archives are fetched
//! unmodified from `MongoDB`'s servers. Because the archive host is outside
//! Yerd's control, every archive is checked against the SHA-256 the feed
//! publishes, and only entries on `MongoDB`'s own download hosts are accepted,
//! so a feed entry can never point an install at another host or an
//! unverifiable file.
//!
//! Pure: no I/O. The daemon fetches the feeds, reads `/etc/os-release` and
//! unpacks the archives; this module only parses and decides.

use serde::Deserialize;

use crate::error::ServiceError;
use crate::release::Arch;
use crate::s3::sigv4::sha256_hex;
use crate::version::ServiceVersion;

/// `MongoDB`'s downloads feed listing the current patch of each release line.
pub const MONGODB_FEED_URL: &str = "https://downloads.mongodb.org/current.json";

/// `MongoDB`'s `mongosh` downloads feed.
pub const MONGOSH_FEED_URL: &str = "https://downloads.mongodb.com/compass/mongosh.json";

/// The message id of the licence notice shown whenever `MongoDB` is
/// installed. Its text lives in the `yerd-i18n` catalogs (`common.ftl`).
pub const MONGODB_LICENSE_NOTICE_ID: &str = "common-mongodb-license-notice";

/// The only URL prefix a server archive may be downloaded from.
pub const SERVER_ARCHIVE_PREFIX: &str = "https://fastdl.mongodb.org/";

/// The only URL prefix a `mongosh` archive may be downloaded from.
pub const SHELL_ARCHIVE_PREFIX: &str = "https://downloads.mongodb.com/compass/";

/// The oldest Ubuntu build used as the fallback for hosts with no build of
/// their own: the OpenSSL 3 baseline with the oldest glibc.
const UBUNTU_FALLBACK_FLOOR: u32 = 2204;

/// The oldest Ubuntu release (`major`, `minor`) that may run the fallback build.
const UBUNTU_FALLBACK_HOST_FLOOR: (u32, u32) = (22, 4);

/// The oldest Debian release that may run the fallback build: Debian 12 has
/// glibc 2.36 and OpenSSL 3, and the `ubuntu2204` `aarch64` build is known to
/// run on it.
const DEBIAN_FALLBACK_HOST_FLOOR: (u32, u32) = (12, 0);

/// The fields of an `os-release` file that pick a Linux build. Values are
/// lowercased; a missing key is empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OsRelease {
    /// `ID`, e.g. `ubuntu`, `rocky`, `amzn`.
    pub id: String,
    /// `ID_LIKE`, split on whitespace, e.g. `["rhel", "centos", "fedora"]`.
    pub id_like: Vec<String>,
    /// `VERSION_ID`, e.g. `24.04`, `9.4`, `2023`.
    pub version_id: String,
}

/// The host a `MongoDB` build is chosen for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MongoHost {
    /// macOS on the given architecture.
    Macos(Arch),
    /// Linux on the given architecture, with its parsed `os-release` when one
    /// could be read.
    Linux {
        /// The CPU architecture.
        arch: Arch,
        /// The parsed `os-release`, or `None` when it was unreadable.
        os_release: Option<OsRelease>,
    },
}

/// The container format of a downloaded archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    /// A gzip-compressed tarball.
    TarGz,
    /// A zip archive (`mongosh` on macOS).
    Zip,
}

/// One archive to download and the digest it must match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MongoDownload {
    /// The archive URL on one of `MongoDB`'s download hosts.
    pub url: String,
    /// The published lowercase or uppercase hex SHA-256.
    pub sha256: String,
    /// The archive format.
    pub kind: ArchiveKind,
}

#[derive(Deserialize)]
struct ServerFeed {
    #[serde(default)]
    versions: Vec<ServerRelease>,
}

#[derive(Deserialize)]
struct ServerRelease {
    #[serde(default)]
    version: String,
    #[serde(default)]
    production_release: bool,
    #[serde(default)]
    downloads: Vec<ServerBuild>,
}

#[derive(Deserialize)]
struct ServerBuild {
    #[serde(default)]
    edition: String,
    #[serde(default)]
    target: String,
    #[serde(default)]
    arch: String,
    #[serde(default)]
    archive: Option<FeedArchive>,
}

#[derive(Deserialize)]
struct FeedArchive {
    #[serde(default, rename = "type")]
    kind: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    sha256: Option<String>,
}

#[derive(Deserialize)]
struct ShellFeed {
    #[serde(default)]
    versions: Vec<ShellRelease>,
}

#[derive(Deserialize)]
struct ShellRelease {
    #[serde(default)]
    version: String,
    #[serde(default)]
    downloads: Vec<ShellBuild>,
}

#[derive(Deserialize)]
struct ShellBuild {
    #[serde(default)]
    arch: String,
    #[serde(default)]
    distro: String,
    #[serde(default)]
    archive: Option<FeedArchive>,
}

/// Parse an `os-release` file: `KEY=value` lines, values optionally wrapped in
/// single or double quotes, blank lines and `#` comments skipped. Only `ID`,
/// `ID_LIKE` and `VERSION_ID` are kept, lowercased.
#[must_use]
pub fn parse_os_release(text: &str) -> OsRelease {
    let mut out = OsRelease::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = unquote(value.trim()).to_ascii_lowercase();
        match key.trim() {
            "ID" => out.id = value,
            "ID_LIKE" => out.id_like = value.split_whitespace().map(str::to_owned).collect(),
            "VERSION_ID" => out.version_id = value,
            _ => {}
        }
    }
    out
}

fn unquote(value: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

/// Every production server version in `feed` that has a build for `host`,
/// ascending. A malformed feed yields an empty list, like
/// [`crate::release::available_versions`].
#[must_use]
pub fn server_versions(feed: &[u8], host: &MongoHost) -> Vec<ServiceVersion> {
    let Ok(parsed) = serde_json::from_slice::<ServerFeed>(feed) else {
        return Vec::new();
    };
    let mut out: Vec<ServiceVersion> = parsed
        .versions
        .iter()
        .filter(|r| r.production_release && pick_build(&r.downloads, host).is_some())
        .filter_map(|r| r.version.parse::<ServiceVersion>().ok())
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The server archive for `version` on `host`. Only versions in the current
/// feed resolve, so a superseded patch is [`ServiceError::VersionUnavailable`].
///
/// # Errors
///
/// [`ServiceError::ListingParse`] for a malformed feed, and
/// [`ServiceError::VersionUnavailable`] when the version or a build for this
/// host is missing.
pub fn resolve_server(
    feed: &[u8],
    version: &ServiceVersion,
    host: &MongoHost,
) -> Result<MongoDownload, ServiceError> {
    let parsed: ServerFeed =
        serde_json::from_slice(feed).map_err(|e| ServiceError::ListingParse {
            detail: format!("MongoDB downloads feed: {e}"),
        })?;
    parsed
        .versions
        .iter()
        .filter(|r| r.production_release && r.version == version.as_str())
        .find_map(|r| pick_build(&r.downloads, host))
        .and_then(|build| build.archive.as_ref())
        .and_then(|archive| {
            Some(MongoDownload {
                url: archive.url.clone(),
                sha256: archive.sha256.clone()?,
                kind: ArchiveKind::TarGz,
            })
        })
        .ok_or_else(|| ServiceError::VersionUnavailable {
            service: "mongodb".to_owned(),
            version: version.clone(),
        })
}

/// The stable `mongosh` archives for `host`, newest first, one per release: a
/// zip on macOS, and on Linux the self-contained tarball (no `-openssl`
/// suffix), which also runs on hosts that fell back to the Ubuntu server build.
///
/// More than one is returned because the feed has published a wrong digest for
/// its newest release before (2.14.3); the installer tries the next older
/// release when a download fails its check, rather than skipping the check.
///
/// # Errors
///
/// [`ServiceError::ListingParse`] for a malformed feed, and
/// [`ServiceError::VersionUnavailable`] (for `mongosh`) when no stable release
/// has a build for this host.
pub fn shell_candidates(feed: &[u8], host: &MongoHost) -> Result<Vec<MongoDownload>, ServiceError> {
    let parsed: ShellFeed =
        serde_json::from_slice(feed).map_err(|e| ServiceError::ListingParse {
            detail: format!("mongosh downloads feed: {e}"),
        })?;
    let mut releases: Vec<(ServiceVersion, &ShellRelease)> = parsed
        .versions
        .iter()
        .filter(|r| !r.version.contains('-'))
        .filter_map(|r| r.version.parse::<ServiceVersion>().ok().map(|v| (v, r)))
        .collect();
    releases.sort_by(|a, b| b.0.cmp(&a.0));
    let (distro, kind, archive_type) = match host {
        MongoHost::Macos(_) => ("darwin", ArchiveKind::Zip, "zip"),
        MongoHost::Linux { .. } => ("linux", ArchiveKind::TarGz, "tgz"),
    };
    let arch = match host_arch(host) {
        Arch::Aarch64 => "arm64",
        Arch::X86_64 => "x86_64",
    };
    let found: Vec<MongoDownload> = releases
        .iter()
        .filter_map(|(_, release)| {
            release.downloads.iter().find_map(|build| {
                let archive = build.archive.as_ref()?;
                let sha256 = verifiable(archive, SHELL_ARCHIVE_PREFIX)?;
                let file = archive.url.rsplit('/').next().unwrap_or_default();
                let fits = build.distro == distro
                    && build.arch == arch
                    && archive.kind == archive_type
                    && !file.contains("-openssl");
                fits.then(|| MongoDownload {
                    url: archive.url.clone(),
                    sha256: sha256.to_owned(),
                    kind,
                })
            })
        })
        .collect();
    if found.is_empty() {
        return Err(ServiceError::VersionUnavailable {
            service: "mongosh".to_owned(),
            version: "latest".parse()?,
        });
    }
    Ok(found)
}

fn host_arch(host: &MongoHost) -> Arch {
    match host {
        MongoHost::Macos(arch) | MongoHost::Linux { arch, .. } => *arch,
    }
}

/// The archive's SHA-256 when its URL is under `prefix` and a non-empty digest
/// is published, else `None`.
fn verifiable<'a>(archive: &'a FeedArchive, prefix: &str) -> Option<&'a str> {
    let sha = archive.sha256.as_deref().filter(|s| !s.trim().is_empty())?;
    archive.url.starts_with(prefix).then_some(sha)
}

/// The Linux distro family a build target is chosen by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    Ubuntu,
    Debian,
    Rhel,
    Amazon,
    Suse,
}

fn family_of(id: &str) -> Option<Family> {
    match id {
        "ubuntu" => Some(Family::Ubuntu),
        "debian" => Some(Family::Debian),
        "rhel" | "centos" | "rocky" | "almalinux" | "ol" => Some(Family::Rhel),
        "amzn" => Some(Family::Amazon),
        "sles" | "opensuse-leap" => Some(Family::Suse),
        _ => None,
    }
}

/// The host's family by `ID` first, then by the first recognised `ID_LIKE`
/// entry, so Amazon Linux (`ID=amzn`, `ID_LIKE` naming `rhel`) stays Amazon.
fn host_family(os: &OsRelease) -> Option<Family> {
    family_of(&os.id).or_else(|| os.id_like.iter().find_map(|like| family_of(like)))
}

/// `VERSION_ID` with the dots removed (`24.04` to `2404`), or `None` when it is
/// empty or holds anything but digits and dots.
fn version_digits(version_id: &str) -> Option<String> {
    let ok = !version_id.is_empty() && version_id.chars().all(|c| c.is_ascii_digit() || c == '.');
    ok.then(|| version_id.chars().filter(char::is_ascii_digit).collect())
}

/// The community build in `downloads` that fits `host`, or `None`.
fn pick_build<'a>(downloads: &'a [ServerBuild], host: &MongoHost) -> Option<&'a ServerBuild> {
    match host {
        MongoHost::Macos(arch) => {
            let want = match arch {
                Arch::Aarch64 => "arm64",
                Arch::X86_64 => "x86_64",
            };
            downloads.iter().find(|b| {
                b.edition == "base" && b.target == "macos" && b.arch == want && eligible(b)
            })
        }
        MongoHost::Linux { arch, os_release } => {
            let candidates: Vec<&ServerBuild> = downloads
                .iter()
                .filter(|b| b.edition == "targeted" && b.arch == arch.as_str() && eligible(b))
                .collect();
            match os_release.as_ref() {
                Some(os) => match host_family(os) {
                    Some(family) => distro_build(&candidates, os, family).or_else(|| {
                        fallback_runs_on(family, os)
                            .then(|| ubuntu_fallback(&candidates))
                            .flatten()
                    }),
                    None => ubuntu_fallback(&candidates),
                },
                None => ubuntu_fallback(&candidates),
            }
        }
    }
}

/// Whether a recognised host with no build of its own can run the Ubuntu
/// fallback: Ubuntu 22.04+ and Debian 12+ only, since both ship glibc 2.35+
/// and OpenSSL 3. The RHEL family, Amazon Linux and SUSE never fall back.
///
/// The release check applies only when `ID` names the family itself; a
/// derivative found through `ID_LIKE` (Linux Mint, Pop!_OS) numbers its own
/// releases, so it gets the fallback as an unrecognised distro does. Debian
/// testing and unstable publish no `VERSION_ID` and are newer than any stable
/// release, so an empty one passes on Debian.
fn fallback_runs_on(family: Family, os: &OsRelease) -> bool {
    let floor = match family {
        Family::Ubuntu => UBUNTU_FALLBACK_HOST_FLOOR,
        Family::Debian => DEBIAN_FALLBACK_HOST_FLOOR,
        Family::Rhel | Family::Amazon | Family::Suse => return false,
    };
    if family_of(&os.id) != Some(family) {
        return true;
    }
    if family == Family::Debian && os.version_id.is_empty() {
        return true;
    }
    release_number(&os.version_id).is_some_and(|release| release >= floor)
}

/// `VERSION_ID` as (`major`, `minor`), the minor `0` when absent; `None`
/// unless both parts are plain numbers.
fn release_number(version_id: &str) -> Option<(u32, u32)> {
    let mut parts = version_id.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = match parts.next() {
        Some(minor) => minor.parse().ok()?,
        None => 0,
    };
    Some((major, minor))
}

fn eligible(build: &ServerBuild) -> bool {
    build
        .archive
        .as_ref()
        .and_then(|a| verifiable(a, SERVER_ARCHIVE_PREFIX))
        .is_some()
}

fn find_target<'a>(candidates: &[&'a ServerBuild], target: &str) -> Option<&'a ServerBuild> {
    candidates.iter().copied().find(|b| b.target == target)
}

fn distro_build<'a>(
    candidates: &[&'a ServerBuild],
    os: &OsRelease,
    family: Family,
) -> Option<&'a ServerBuild> {
    let digits = version_digits(&os.version_id)?;
    let major = os.version_id.split('.').next().unwrap_or_default();
    match family {
        Family::Ubuntu => find_target(candidates, &format!("ubuntu{digits}")),
        Family::Debian => find_target(candidates, &format!("debian{digits}")),
        Family::Amazon => find_target(candidates, &format!("amazon{digits}")),
        Family::Suse => find_target(candidates, &format!("suse{major}")),
        Family::Rhel => rhel_build(candidates, &os.version_id),
    }
}

/// The RHEL-family build for a host `VERSION_ID` of `M` or `M.m`: among the
/// `rhel{M}` (minor 0) and `rhel{M}{d}` targets, the highest minor not above the
/// host's (any minor when the host gives none), else the lowest of that major.
fn rhel_build<'a>(candidates: &[&'a ServerBuild], version_id: &str) -> Option<&'a ServerBuild> {
    let mut parts = version_id.split('.');
    let major = parts.next().filter(|m| !m.is_empty())?;
    let host_minor: Option<u32> = parts.next().and_then(|m| m.parse().ok());
    let mut ranked: Vec<(u32, &ServerBuild)> = candidates
        .iter()
        .filter_map(|b| {
            let rest = b.target.strip_prefix("rhel")?.strip_prefix(major)?;
            match rest.len() {
                0 => Some((0, *b)),
                1 => rest.parse().ok().map(|minor| (minor, *b)),
                _ => None,
            }
        })
        .collect();
    ranked.sort_by_key(|(minor, _)| *minor);
    ranked
        .iter()
        .rev()
        .find(|(minor, _)| host_minor.map_or(true, |h| *minor <= h))
        .or_else(|| ranked.first())
        .map(|(_, b)| *b)
}

/// The lowest `ubuntu{NNNN}` build with `NNNN` at least [`UBUNTU_FALLBACK_FLOOR`].
fn ubuntu_fallback<'a>(candidates: &[&'a ServerBuild]) -> Option<&'a ServerBuild> {
    candidates
        .iter()
        .filter_map(|b| {
            let n: u32 = b.target.strip_prefix("ubuntu")?.parse().ok()?;
            (n >= UBUNTU_FALLBACK_FLOOR).then_some((n, *b))
        })
        .min_by_key(|(n, _)| *n)
        .map(|(_, b)| b)
}

/// `member` with its first path component (the archive's top-level dir)
/// removed, or `None` for that root entry itself.
#[must_use]
pub fn strip_archive_root(member: &str) -> Option<&str> {
    let member = member.strip_prefix("./").unwrap_or(member);
    let (_, rest) = member.split_once('/')?;
    (!rest.is_empty()).then_some(rest)
}

/// Whether a server archive member (root already stripped) is unpacked. Drops
/// `mongos` (the sharding router, unused locally and large) and
/// `install_compass`; licence texts stay beside the binary.
#[must_use]
pub fn keep_server_member(rel: &str) -> bool {
    !matches!(rel, "bin/mongos" | "bin/install_compass")
}

/// Whether a `mongosh` archive member (root already stripped) is unpacked: the
/// `bin/` tree and the top-level `LICENSE-*` files.
#[must_use]
pub fn keep_shell_member(rel: &str) -> bool {
    rel == "bin" || rel.starts_with("bin/") || (rel.starts_with("LICENSE-") && !rel.contains('/'))
}

/// Check `bytes` against the published hex SHA-256 `want` (case-insensitive).
///
/// # Errors
///
/// [`ServiceError::Integrity`] naming `what` when the digests differ.
pub fn verify_sha256(bytes: &[u8], want: &str, what: &str) -> Result<(), ServiceError> {
    verify_sha256_hex(&sha256_hex(bytes), want, what)
}

/// Check an already computed hex SHA-256 `got` against the published `want`
/// (case-insensitive, surrounding whitespace in `want` ignored). The daemon
/// hashes downloaded archives from disk and checks the digest here.
///
/// # Errors
///
/// [`ServiceError::Integrity`] naming `what` when the digests differ.
pub fn verify_sha256_hex(got: &str, want: &str, what: &str) -> Result<(), ServiceError> {
    if got.eq_ignore_ascii_case(want.trim()) {
        Ok(())
    } else {
        Err(ServiceError::Integrity {
            what: what.to_owned(),
            detail: format!("expected sha256 {}, got {got}", want.trim()),
        })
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

    fn ver(s: &str) -> ServiceVersion {
        s.parse().unwrap()
    }

    fn os(id: &str, like: &[&str], version_id: &str) -> OsRelease {
        OsRelease {
            id: id.to_owned(),
            id_like: like.iter().map(|s| (*s).to_owned()).collect(),
            version_id: version_id.to_owned(),
        }
    }

    type TargetCase = (&'static [&'static str], Option<OsRelease>, &'static str);

    fn assert_picks(cases: &[TargetCase]) {
        for (targets, os_release, want) in cases {
            let bytes = linux_targets("8.0.38", targets);
            for (arch, token) in [(Arch::X86_64, "x86_64"), (Arch::Aarch64, "aarch64")] {
                let host = linux(arch, os_release.clone());
                assert_eq!(
                    picked_target(&bytes, "8.0.38", &host),
                    Some(format!("mongodb-linux-{token}-{want}-8.0.38")),
                    "targets {targets:?} os {os_release:?} arch {token}"
                );
            }
        }
    }

    fn linux(arch: Arch, os_release: Option<OsRelease>) -> MongoHost {
        MongoHost::Linux { arch, os_release }
    }

    fn server_url(target: &str, arch: &str, version: &str) -> String {
        format!("https://fastdl.mongodb.org/linux/mongodb-linux-{arch}-{target}-{version}.tgz")
    }

    fn targeted(version: &str, target: &str, arch: &str) -> Value {
        json!({
            "edition": "targeted",
            "target": target,
            "arch": arch,
            "archive": {"url": server_url(target, arch, version), "sha256": SHA, "sha1": "x"}
        })
    }

    fn macos(version: &str, arch: &str) -> Value {
        json!({
            "edition": "base",
            "target": "macos",
            "arch": arch,
            "archive": {
                "url": format!("https://fastdl.mongodb.org/osx/mongodb-macos-{arch}-{version}.tgz"),
                "sha256": SHA
            }
        })
    }

    fn release(version: &str, production: bool, downloads: Vec<Value>) -> Value {
        json!({
            "version": version,
            "production_release": production,
            "development_release": false,
            "release_candidate": false,
            "continuous_release": false,
            "downloads": downloads
        })
    }

    fn feed(releases: Vec<Value>) -> Vec<u8> {
        serde_json::to_vec(&json!({ "versions": releases })).unwrap()
    }

    fn linux_targets(version: &str, targets: &[&str]) -> Vec<u8> {
        let downloads = targets
            .iter()
            .flat_map(|t| {
                [
                    targeted(version, t, "x86_64"),
                    targeted(version, t, "aarch64"),
                ]
            })
            .collect();
        feed(vec![release(version, true, downloads)])
    }

    fn picked_target(feed: &[u8], version: &str, host: &MongoHost) -> Option<String> {
        resolve_server(feed, &ver(version), host).ok().map(|d| {
            let file = d.url.rsplit('/').next().unwrap().to_owned();
            file.trim_end_matches(".tgz").to_owned()
        })
    }

    #[test]
    fn parse_os_release_handles_quotes_comments_and_lists() {
        let cases: &[(&str, OsRelease)] = &[
            (
                "NAME=\"Ubuntu\"\nID=ubuntu\nID_LIKE=debian\nVERSION_ID=\"24.04\"\n",
                OsRelease {
                    id: "ubuntu".into(),
                    id_like: vec!["debian".into()],
                    version_id: "24.04".into(),
                },
            ),
            (
                "# comment\n\nID='rocky'\nID_LIKE=\"rhel centos fedora\"\nVERSION_ID=\"9.4\"",
                OsRelease {
                    id: "rocky".into(),
                    id_like: vec!["rhel".into(), "centos".into(), "fedora".into()],
                    version_id: "9.4".into(),
                },
            ),
            (
                "  ID=Arch  \nBUILD_ID=rolling\n",
                OsRelease {
                    id: "arch".into(),
                    id_like: vec![],
                    version_id: String::new(),
                },
            ),
            ("", OsRelease::default()),
            ("garbage line\n=\n", OsRelease::default()),
        ];
        for (text, want) in cases {
            assert_eq!(&parse_os_release(text), want, "{text:?}");
        }
    }

    #[test]
    fn linux_target_choice_follows_the_distro_rules() {
        assert_picks(&[
            (
                &["ubuntu2204", "ubuntu2404"],
                Some(os("ubuntu", &["debian"], "22.04")),
                "ubuntu2204",
            ),
            (
                &["ubuntu2204", "ubuntu2404"],
                Some(os("ubuntu", &["debian"], "24.04")),
                "ubuntu2404",
            ),
            (
                &["ubuntu2204", "ubuntu2404"],
                Some(os("ubuntu", &["debian"], "26.04")),
                "ubuntu2204",
            ),
            (
                &["ubuntu2204", "debian12"],
                Some(os("debian", &[], "12")),
                "debian12",
            ),
            (
                &["ubuntu2204", "debian12"],
                Some(os("debian", &[], "13")),
                "ubuntu2204",
            ),
            (
                &["ubuntu2204", "amazon2", "rhel8"],
                Some(os("amzn", &["centos", "rhel", "fedora"], "2")),
                "amazon2",
            ),
            (
                &["ubuntu2204", "amazon2023"],
                Some(os("amzn", &["fedora"], "2023")),
                "amazon2023",
            ),
            (
                &["ubuntu2204", "suse15"],
                Some(os("sles", &[], "15.5")),
                "suse15",
            ),
            (
                &["ubuntu2204", "suse15"],
                Some(os("opensuse-leap", &["suse", "opensuse"], "15.6")),
                "suse15",
            ),
            (
                &["ubuntu2004", "ubuntu2204", "ubuntu2404"],
                Some(os("arch", &[], "")),
                "ubuntu2204",
            ),
            (
                &["ubuntu2204", "ubuntu2404"],
                Some(os("fedora", &[], "41")),
                "ubuntu2204",
            ),
            (&["ubuntu2404", "ubuntu2204"], None, "ubuntu2204"),
            (
                &["ubuntu2204", "debian12"],
                Some(os("debian", &[], "")),
                "ubuntu2204",
            ),
            (
                &["ubuntu2204", "ubuntu2404"],
                Some(os("linuxmint", &["ubuntu", "debian"], "21.3")),
                "ubuntu2204",
            ),
            (&["ubuntu2204"], Some(os("debian", &[], "12")), "ubuntu2204"),
            (
                &["ubuntu2204"],
                Some(os("ubuntu", &["debian"], "22.10")),
                "ubuntu2204",
            ),
        ]);
    }

    /// RHEL clones pick the highest `rhel{M}{d}` not above the host minor, else the
    /// lowest of the host major, and never the Ubuntu fallback.
    #[test]
    fn rhel_family_target_choice_ranks_minors() {
        assert_picks(&[
            (
                &["ubuntu2204", "rhel90", "rhel93"],
                Some(os("rocky", &["rhel", "centos", "fedora"], "9.4")),
                "rhel93",
            ),
            (
                &["ubuntu2204", "rhel90", "rhel93"],
                Some(os("rhel", &["fedora"], "9.2")),
                "rhel90",
            ),
            (
                &["ubuntu2204", "rhel93"],
                Some(os("rhel", &["fedora"], "9.1")),
                "rhel93",
            ),
            (
                &["ubuntu2204", "rhel90", "rhel93"],
                Some(os("centos", &["rhel", "fedora"], "9")),
                "rhel93",
            ),
            (
                &["ubuntu2204", "rhel90", "rhel93"],
                Some(os("ol", &["fedora"], "9.4")),
                "rhel93",
            ),
            (
                &["ubuntu2204", "rhel8", "rhel93"],
                Some(os("rhel", &["fedora"], "8.10")),
                "rhel8",
            ),
            (
                &["ubuntu2204", "rhel10", "rhel93"],
                Some(os("rhel", &["fedora"], "10.0")),
                "rhel10",
            ),
            (
                &["ubuntu2204", "rhel10", "rhel93"],
                Some(os("rhel", &["fedora"], "9.4")),
                "rhel93",
            ),
            (
                &["ubuntu2204", "rhel8", "rhel82"],
                Some(os("rhel", &["fedora"], "8.1")),
                "rhel8",
            ),
            (
                &["ubuntu2204", "rhel8", "rhel82"],
                Some(os("rhel", &["fedora"], "8.9")),
                "rhel82",
            ),
            (
                &["ubuntu2204", "rhel93"],
                Some(os("nobara", &["rhel", "fedora"], "9.4")),
                "rhel93",
            ),
        ]);
    }

    #[test]
    fn linux_with_no_usable_target_is_unavailable() {
        let cases: &[(&[&str], Option<OsRelease>)] = &[
            (&["ubuntu2004", "debian11"], Some(os("arch", &[], ""))),
            (&["rhel93"], None),
            (&[], Some(os("ubuntu", &[], "24.04"))),
            (
                &["ubuntu2204", "rhel93"],
                Some(os("almalinux", &["rhel"], "8.9")),
            ),
            (&["ubuntu2204"], Some(os("rhel", &["fedora"], "9.4"))),
            (
                &["ubuntu2204"],
                Some(os("nobara", &["rhel", "fedora"], "9.4")),
            ),
            (
                &["ubuntu2204", "amazon2023"],
                Some(os("amzn", &["centos", "rhel", "fedora"], "2")),
            ),
            (&["ubuntu2204"], Some(os("sles", &[], "15.5"))),
            (&["ubuntu2204"], Some(os("ubuntu", &["debian"], "20.04"))),
            (&["ubuntu2204"], Some(os("ubuntu", &["debian"], ""))),
            (&["ubuntu2204"], Some(os("debian", &[], "11"))),
            (&["ubuntu2204"], Some(os("debian", &[], "11.9"))),
        ];
        for (targets, os_release) in cases {
            let bytes = linux_targets("8.0.38", targets);
            let host = linux(Arch::X86_64, os_release.clone());
            assert!(
                matches!(
                    resolve_server(&bytes, &ver("8.0.38"), &host),
                    Err(ServiceError::VersionUnavailable { .. })
                ),
                "targets {targets:?} os {os_release:?}"
            );
            assert!(
                server_versions(&bytes, &host).is_empty(),
                "targets {targets:?} os {os_release:?}"
            );
        }
    }

    #[test]
    fn linux_picks_only_the_host_arch() {
        let bytes = feed(vec![release(
            "8.0.38",
            true,
            vec![targeted("8.0.38", "ubuntu2404", "aarch64")],
        )]);
        let ubuntu = Some(os("ubuntu", &[], "24.04"));
        assert!(picked_target(&bytes, "8.0.38", &linux(Arch::X86_64, ubuntu.clone())).is_none());
        assert_eq!(
            picked_target(&bytes, "8.0.38", &linux(Arch::Aarch64, ubuntu)),
            Some("mongodb-linux-aarch64-ubuntu2404-8.0.38".to_owned())
        );
    }

    #[test]
    fn macos_picks_the_base_build_for_the_arch() {
        let bytes = feed(vec![release(
            "8.0.38",
            true,
            vec![macos("8.0.38", "arm64"), macos("8.0.38", "x86_64")],
        )]);
        let cases = [(Arch::Aarch64, "arm64"), (Arch::X86_64, "x86_64")];
        for (arch, token) in cases {
            let got = resolve_server(&bytes, &ver("8.0.38"), &MongoHost::Macos(arch)).unwrap();
            assert_eq!(
                got,
                MongoDownload {
                    url: format!("https://fastdl.mongodb.org/osx/mongodb-macos-{token}-8.0.38.tgz"),
                    sha256: SHA.to_owned(),
                    kind: ArchiveKind::TarGz,
                }
            );
        }
    }

    /// The 6.0.30 shape: a release with Linux builds only is not listed on macOS.
    #[test]
    fn macos_skips_versions_without_a_macos_build() {
        let bytes = feed(vec![
            release(
                "6.0.30",
                true,
                vec![targeted("6.0.30", "ubuntu2204", "x86_64")],
            ),
            release("8.0.38", true, vec![macos("8.0.38", "arm64")]),
        ]);
        assert_eq!(
            server_versions(&bytes, &MongoHost::Macos(Arch::Aarch64)),
            vec![ver("8.0.38")]
        );
        assert!(matches!(
            resolve_server(&bytes, &ver("6.0.30"), &MongoHost::Macos(Arch::Aarch64)),
            Err(ServiceError::VersionUnavailable { .. })
        ));
    }

    #[test]
    fn ineligible_builds_are_ignored() {
        let mut enterprise = macos("8.0.38", "arm64");
        enterprise["edition"] = json!("enterprise");
        let mut subscription = macos("8.0.38", "arm64");
        subscription["edition"] = json!("subscription");
        let mut no_sha = macos("8.0.38", "arm64");
        no_sha["archive"].as_object_mut().unwrap().remove("sha256");
        let mut empty_sha = macos("8.0.38", "arm64");
        empty_sha["archive"]["sha256"] = json!("");
        let mut off_host = macos("8.0.38", "arm64");
        off_host["archive"]["url"] =
            json!("https://evil.example.com/mongodb-macos-arm64-8.0.38.tgz");
        let mut http = macos("8.0.38", "arm64");
        http["archive"]["url"] =
            json!("http://fastdl.mongodb.org/osx/mongodb-macos-arm64-8.0.38.tgz");
        let mut no_archive = macos("8.0.38", "arm64");
        no_archive.as_object_mut().unwrap().remove("archive");
        for build in [
            enterprise,
            subscription,
            no_sha,
            empty_sha,
            off_host,
            http,
            no_archive,
        ] {
            let bytes = feed(vec![release("8.0.38", true, vec![build.clone()])]);
            let host = MongoHost::Macos(Arch::Aarch64);
            assert!(server_versions(&bytes, &host).is_empty(), "{build}");
            assert!(
                resolve_server(&bytes, &ver("8.0.38"), &host).is_err(),
                "{build}"
            );
        }
    }

    #[test]
    fn server_versions_lists_production_releases_ascending() {
        let bytes = feed(vec![
            release("9.0.8", true, vec![macos("9.0.8", "arm64")]),
            release("8.3.0-rc1", false, vec![macos("8.3.0-rc1", "arm64")]),
            release("10.0.0", false, vec![macos("10.0.0", "arm64")]),
            release("8.0.38", true, vec![macos("8.0.38", "arm64")]),
            release("7.0.48", true, vec![macos("7.0.48", "arm64")]),
        ]);
        assert_eq!(
            server_versions(&bytes, &MongoHost::Macos(Arch::Aarch64)),
            vec![ver("7.0.48"), ver("8.0.38"), ver("9.0.8")]
        );
        assert!(matches!(
            resolve_server(&bytes, &ver("10.0.0"), &MongoHost::Macos(Arch::Aarch64)),
            Err(ServiceError::VersionUnavailable { .. })
        ));
    }

    #[test]
    fn unknown_or_superseded_versions_are_unavailable() {
        let bytes = feed(vec![release(
            "7.0.48",
            true,
            vec![macos("7.0.48", "arm64")],
        )]);
        for v in ["7.0.45", "7", "5.0.35"] {
            match resolve_server(&bytes, &ver(v), &MongoHost::Macos(Arch::Aarch64)) {
                Err(ServiceError::VersionUnavailable { service, version }) => {
                    assert_eq!(service, "mongodb");
                    assert_eq!(version, ver(v));
                }
                other => panic!("{v}: unexpected {other:?}"),
            }
        }
    }

    #[test]
    fn malformed_feed_is_empty_or_a_parse_error() {
        for bytes in [&b"not json"[..], b"{\"versions\": 3}", b""] {
            let host = MongoHost::Macos(Arch::Aarch64);
            assert!(server_versions(bytes, &host).is_empty());
            assert!(matches!(
                resolve_server(bytes, &ver("8.0.38"), &host),
                Err(ServiceError::ListingParse { .. })
            ));
            assert!(matches!(
                shell_candidates(bytes, &host),
                Err(ServiceError::ListingParse { .. })
            ));
        }
    }

    fn shell_build(version: &str, distro: &str, arch: &str, kind: &str, file: &str) -> Value {
        json!({
            "arch": arch,
            "distro": distro,
            "targets": ["x"],
            "archive": {
                "type": kind,
                "url": format!("https://downloads.mongodb.com/compass/{file}"),
                "sha256": format!("{version}-{file}")
            }
        })
    }

    fn shell_release(version: &str) -> Value {
        json!({
            "version": version,
            "downloads": [
                shell_build(version, "darwin", "arm64", "zip", &format!("mongosh-{version}-darwin-arm64.zip")),
                shell_build(version, "darwin", "x86_64", "zip", &format!("mongosh-{version}-darwin-x64.zip")),
                shell_build(version, "linux", "x86_64", "tgz", &format!("mongosh-{version}-linux-x64-openssl11.tgz")),
                shell_build(version, "linux", "x86_64", "tgz", &format!("mongosh-{version}-linux-x64.tgz")),
                shell_build(version, "linux", "x86_64", "tgz", &format!("mongosh-{version}-linux-x64-openssl3.tgz")),
                shell_build(version, "linux", "arm64", "tgz", &format!("mongosh-{version}-linux-arm64-openssl3.tgz")),
                shell_build(version, "linux", "arm64", "tgz", &format!("mongosh-{version}-linux-arm64.tgz")),
                shell_build(version, "win32", "x86_64", "zip", &format!("mongosh-{version}-win32-x64.zip"))
            ]
        })
    }

    #[test]
    fn shell_candidates_put_the_newest_stable_build_first() {
        let bytes = serde_json::to_vec(&json!({
            "versions": [
                shell_release("2.15.0-beta.1"),
                shell_release("2.14.3"),
                shell_release("2.2.0"),
                shell_release("2.14.2")
            ]
        }))
        .unwrap();
        let cases = [
            (
                MongoHost::Macos(Arch::Aarch64),
                "mongosh-2.14.3-darwin-arm64.zip",
                ArchiveKind::Zip,
            ),
            (
                MongoHost::Macos(Arch::X86_64),
                "mongosh-2.14.3-darwin-x64.zip",
                ArchiveKind::Zip,
            ),
            (
                linux(Arch::X86_64, None),
                "mongosh-2.14.3-linux-x64.tgz",
                ArchiveKind::TarGz,
            ),
            (
                linux(Arch::Aarch64, Some(os("ubuntu", &[], "24.04"))),
                "mongosh-2.14.3-linux-arm64.tgz",
                ArchiveKind::TarGz,
            ),
        ];
        for (host, file, kind) in cases {
            let candidates = shell_candidates(&bytes, &host).unwrap();
            assert_eq!(
                candidates[0],
                MongoDownload {
                    url: format!("https://downloads.mongodb.com/compass/{file}"),
                    sha256: format!("2.14.3-{file}"),
                    kind,
                },
                "{host:?}"
            );
        }
    }

    /// Older stable releases follow the newest, one archive each, so the
    /// installer has a fallback when the newest entry's digest is wrong.
    #[test]
    fn shell_candidates_list_every_stable_release_newest_first() {
        let bytes = serde_json::to_vec(&json!({
            "versions": [
                shell_release("2.15.0-beta.1"),
                shell_release("2.14.3"),
                shell_release("2.2.0"),
                shell_release("2.14.2")
            ]
        }))
        .unwrap();
        let urls: Vec<String> = shell_candidates(&bytes, &linux(Arch::X86_64, None))
            .unwrap()
            .into_iter()
            .map(|d| d.url)
            .collect();
        assert_eq!(
            urls,
            [
                "https://downloads.mongodb.com/compass/mongosh-2.14.3-linux-x64.tgz",
                "https://downloads.mongodb.com/compass/mongosh-2.14.2-linux-x64.tgz",
                "https://downloads.mongodb.com/compass/mongosh-2.2.0-linux-x64.tgz",
            ]
        );
    }

    #[test]
    fn shell_candidates_without_a_fitting_build_is_unavailable() {
        let only_openssl = json!({
            "versions": [{
                "version": "2.14.3",
                "downloads": [
                    shell_build("2.14.3", "linux", "x86_64", "tgz", "mongosh-2.14.3-linux-x64-openssl3.tgz"),
                    shell_build("2.14.3", "darwin", "arm64", "tgz", "mongosh-2.14.3-darwin-arm64.tgz")
                ]
            }]
        });
        let mut off_host = shell_release("2.14.3");
        for d in off_host["downloads"].as_array_mut().unwrap() {
            d["archive"]["url"] = json!("https://example.com/mongosh.tgz");
        }
        let cases = [
            (only_openssl.clone(), linux(Arch::X86_64, None)),
            (only_openssl, MongoHost::Macos(Arch::Aarch64)),
            (json!({ "versions": [off_host] }), linux(Arch::X86_64, None)),
            (json!({ "versions": [] }), MongoHost::Macos(Arch::X86_64)),
        ];
        for (value, host) in cases {
            let bytes = serde_json::to_vec(&value).unwrap();
            match shell_candidates(&bytes, &host) {
                Err(ServiceError::VersionUnavailable { service, .. }) => {
                    assert_eq!(service, "mongosh");
                }
                other => panic!("{host:?}: unexpected {other:?}"),
            }
        }
    }

    #[test]
    fn strip_archive_root_drops_the_top_level_dir() {
        let cases = [
            (
                "mongodb-macos-aarch64--8.0.16/bin/mongod",
                Some("bin/mongod"),
            ),
            (
                "mongodb-macos-aarch64--8.0.16/LICENSE-Community.txt",
                Some("LICENSE-Community.txt"),
            ),
            ("mongosh-2.14.3-linux-x64/bin/", Some("bin/")),
            ("./root/bin/mongosh", Some("bin/mongosh")),
            ("mongodb-macos-aarch64--8.0.16/", None),
            ("mongodb-macos-aarch64--8.0.16", None),
            ("", None),
        ];
        for (member, want) in cases {
            assert_eq!(strip_archive_root(member), want, "{member}");
        }
    }

    #[test]
    fn member_filters_keep_the_expected_files() {
        let server = [
            ("bin/mongod", true),
            ("bin/mongos", false),
            ("bin/install_compass", false),
            ("bin/", true),
            ("LICENSE-Community.txt", true),
            ("THIRD-PARTY-NOTICES", true),
            ("bin/mongos.pdb", true),
        ];
        for (rel, want) in server {
            assert_eq!(keep_server_member(rel), want, "server {rel}");
        }
        let shell = [
            ("bin/mongosh", true),
            ("bin/mongosh_crypt_v1.so", true),
            ("bin", true),
            ("bin/", true),
            ("LICENSE-mongosh", true),
            ("LICENSE-crypt-library", true),
            ("README", false),
            ("mongosh.1.gz", false),
            ("THIRD_PARTY_NOTICES", false),
            ("docs/LICENSE-x", false),
            ("binary", false),
        ];
        for (rel, want) in shell {
            assert_eq!(keep_shell_member(rel), want, "shell {rel}");
        }
    }

    #[test]
    fn verify_sha256_matches_case_insensitively() {
        let digest = sha256_hex(b"mongod");
        let cases = [
            (digest.clone(), true),
            (digest.to_ascii_uppercase(), true),
            (format!(" {digest}\n"), true),
            (sha256_hex(b"other"), false),
            (String::new(), false),
        ];
        for (want, ok) in cases {
            let got = verify_sha256(b"mongod", &want, "https://fastdl.mongodb.org/x.tgz");
            match (got, ok) {
                (Ok(()), true) => {}
                (Err(ServiceError::Integrity { what, detail }), false) => {
                    assert_eq!(what, "https://fastdl.mongodb.org/x.tgz");
                    assert!(detail.contains(&digest), "{detail}");
                }
                (other, _) => panic!("{want:?}: unexpected {other:?}"),
            }
        }
    }

    #[test]
    fn verify_sha256_hex_compares_digests() {
        let digest = sha256_hex(b"mongod");
        let cases = [
            ("match", digest.clone(), digest.clone(), true),
            (
                "case-insensitive",
                digest.to_ascii_uppercase(),
                digest.clone(),
                true,
            ),
            (
                "trimmed want",
                digest.clone(),
                format!("  {digest}\n"),
                true,
            ),
            ("mismatch", digest.clone(), sha256_hex(b"other"), false),
        ];
        for (name, got, want, ok) in cases {
            match (verify_sha256_hex(&got, &want, "x.tgz"), ok) {
                (Ok(()), true) => {}
                (Err(ServiceError::Integrity { what, detail }), false) => {
                    assert_eq!(what, "x.tgz", "{name}");
                    assert!(detail.contains(&got), "{name}: {detail}");
                    assert!(detail.contains(want.trim()), "{name}: {detail}");
                }
                (other, _) => panic!("{name}: unexpected {other:?}"),
            }
        }
    }

    #[test]
    fn notice_names_the_sspl_and_mongodb_hosts_are_https() {
        assert_eq!(MONGODB_LICENSE_NOTICE_ID, "common-mongodb-license-notice");
        for url in [
            MONGODB_FEED_URL,
            MONGOSH_FEED_URL,
            SERVER_ARCHIVE_PREFIX,
            SHELL_ARCHIVE_PREFIX,
        ] {
            assert!(url.starts_with("https://"), "{url}");
        }
    }
}
