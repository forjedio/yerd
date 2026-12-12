//! Adminer installer - fetch the latest `adminer-<version>.php` from the
//! vrana/adminer GitHub releases into `{data}/tools/adminer/adminer.php`.
//!
//! Adminer is one PHP file with no commands: the daemon serves it as a web
//! tool through its own `index.php` wrapper (see `crate::web_tools`).
//! Integrity is **fail-closed** against the per-asset GitHub `digest`
//! (`sha256:<hex>`), as for pnpm and zrok. Each release also publishes
//! per-language and per-driver builds and the Adminer Editor, so the asset
//! is matched by its exact name.

use std::path::PathBuf;

use serde::Deserialize;
use yerd_core::Language;
use yerd_i18n::tr;
use yerd_php::Downloader;
use yerd_platform::PlatformDirs;

use super::{
    note, stage_and_swap, tool_dir, valid_tag, verify_sha256, ProgressTx, TempDownload, Tool,
    ToolError,
};

/// The GitHub "latest release" endpoint for Adminer.
pub(crate) const LATEST_API: &str = "https://api.github.com/repos/vrana/adminer/releases/latest";

/// Base of the release asset download URLs.
const RELEASE_BASE: &str = "https://github.com/vrana/adminer/releases/download";

/// File name of the installed script inside the tool dir.
const SCRIPT: &str = "adminer.php";

#[derive(Debug, Deserialize)]
struct LatestRelease {
    tag_name: String,
    #[serde(default)]
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    #[serde(default)]
    digest: Option<String>,
}

/// `{data}/tools/adminer/adminer.php`, the script the web tool wrapper
/// includes.
#[must_use]
pub fn script_path(dirs: &PlatformDirs) -> PathBuf {
    tool_dir(dirs, Tool::Adminer).join(SCRIPT)
}

/// `adminer-<version>.php` for a `v`-prefixed `tag`.
fn asset_name(tag: &str) -> Option<String> {
    let version = tag.strip_prefix('v')?;
    Some(format!("adminer-{version}.php"))
}

/// The lowercase SHA-256 hex GitHub publishes for the asset named exactly
/// `asset`, from its `sha256:<hex>` digest. `None` if the asset or a
/// well-formed SHA-256 digest is missing.
fn asset_sha256(release: &LatestRelease, asset: &str) -> Option<String> {
    let digest = release
        .assets
        .iter()
        .find(|a| a.name == asset)?
        .digest
        .as_deref()?;
    let hex = digest.strip_prefix("sha256:")?;
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| hex.to_ascii_lowercase())
}

/// Fetch and parse the latest release, refusing a tag that is not a safe
/// `v<semver>`.
async fn fetch_release(dl: &dyn Downloader) -> Result<LatestRelease, ToolError> {
    let body = dl
        .download(LATEST_API)
        .await
        .map_err(|e| ToolError::Download(format!("adminer latest release: {e}")))?;
    let release: LatestRelease = serde_json::from_slice(&body)
        .map_err(|e| ToolError::Download(format!("adminer release parse: {e}")))?;
    if !valid_tag(&release.tag_name) {
        return Err(ToolError::Download(format!(
            "unexpected adminer tag {:?}",
            release.tag_name
        )));
    }
    Ok(release)
}

/// The latest Adminer release tag (`v6.3.2`), for the update poll.
pub(crate) async fn latest(dl: &dyn Downloader) -> Result<String, ToolError> {
    Ok(fetch_release(dl).await?.tag_name)
}

/// Install the latest Adminer release into `{data}/tools/adminer/`.
pub async fn install(
    dirs: &PlatformDirs,
    dl: &dyn Downloader,
    lang: Language,
    progress: Option<&ProgressTx>,
) -> Result<(), ToolError> {
    note(
        progress,
        tr!(lang, "daemon-tools-fetching-release", tool = "Adminer"),
    );
    let release = fetch_release(dl).await?;
    let tag = release.tag_name.as_str();
    let asset = asset_name(tag)
        .ok_or_else(|| ToolError::Download(format!("unexpected adminer tag {tag:?}")))?;
    let want_sha = asset_sha256(&release, &asset).ok_or_else(|| {
        ToolError::Download(format!("adminer: no sha256 digest published for {asset}"))
    })?;

    note(
        progress,
        tr!(lang, "daemon-tools-downloading", asset = asset.as_str()),
    );
    let url = format!("{RELEASE_BASE}/{tag}/{asset}");
    let script = crate::download::fetch(
        dl,
        &crate::download::downloads_dir(dirs),
        &url,
        &crate::download::no_progress,
    )
    .await
    .map_err(|e| ToolError::Download(format!("{asset}: {e}")))?;
    super::go::off_executor(|| verify_and_place(dirs, tag, &asset, &script, &want_sha))?;
    note(
        progress,
        tr!(
            lang,
            "daemon-tools-installed-version",
            tool = "Adminer",
            version = tag
        ),
    );
    tracing::info!(version = %tag, "installed adminer");
    Ok(())
}

/// Verify the downloaded script and stage it as `adminer.php`. Synchronous
/// for the reason `pnpm::verify_and_place` documents.
fn verify_and_place(
    dirs: &PlatformDirs,
    tag: &str,
    asset: &str,
    script: &TempDownload,
    want_sha: &str,
) -> Result<(), ToolError> {
    verify_sha256(script, want_sha, asset)?;
    stage_and_swap(dirs, Tool::Adminer, tag, |staging| {
        let dest = staging.join(SCRIPT);
        std::fs::copy(script.path(), &dest)
            .map(|_| ())
            .map_err(|e| ToolError::Io(format!("{}: {e}", dest.display())))
    })
}

/// A "latest release" payload shaped like GitHub's for Adminer 6.3.2, with
/// per-language, per-driver and Editor decoys. Shared with the `tools` and
/// `tool_updates` tests.
#[cfg(test)]
pub(crate) const RELEASE_FIXTURE: &str = r#"{
  "tag_name": "v6.3.2",
  "assets": [
    { "name": "adminer-6.3.2-en.php", "digest": "sha256:1111111111111111111111111111111111111111111111111111111111111111" },
    { "name": "adminer-6.3.2-mysql.php", "digest": "sha256:2222222222222222222222222222222222222222222222222222222222222222" },
    { "name": "adminer-6.3.2.php", "digest": "sha256:3333333333333333333333333333333333333333333333333333333333333333" },
    { "name": "editor-6.3.2.php", "digest": "sha256:4444444444444444444444444444444444444444444444444444444444444444" }
  ]
}"#;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::test_support::{dirs_in, UrlDl};

    const BODY: &[u8] = b"<?php echo 'adminer';\n";

    fn decoy_digest(c: char) -> String {
        format!("sha256:{}", c.to_string().repeat(64))
    }

    fn served(tag: &str, digest: Option<&str>) -> UrlDl {
        let version = tag.strip_prefix('v').unwrap_or(tag);
        let asset = format!("adminer-{version}.php");
        let json = serde_json::json!({
            "tag_name": tag,
            "assets": [
                { "name": format!("adminer-{version}-en.php"), "digest": decoy_digest('1') },
                { "name": format!("adminer-{version}-mysql.php"), "digest": decoy_digest('2') },
                { "name": asset, "digest": digest },
                { "name": format!("editor-{version}.php"), "digest": decoy_digest('4') },
            ],
        });
        let mut dl = UrlDl::default().with(LATEST_API, &json.to_string());
        dl.0.insert(format!("{RELEASE_BASE}/{tag}/{asset}"), BODY.to_vec());
        dl.0.insert(
            format!("{RELEASE_BASE}/{tag}/adminer-{version}-en.php"),
            b"decoy".to_vec(),
        );
        dl
    }

    fn good_digest() -> String {
        format!("sha256:{}", crate::ext_install::sha256_hex(BODY))
    }

    #[test]
    fn asset_name_cases() {
        let cases = [
            ("v6.3.2", Some("adminer-6.3.2.php")),
            ("v5.4.1", Some("adminer-5.4.1.php")),
            ("6.3.2", None),
        ];
        for (tag, want) in cases {
            assert_eq!(asset_name(tag).as_deref(), want, "{tag}");
        }
    }

    #[test]
    fn asset_sha256_picks_the_exact_asset_among_decoys() {
        let release: LatestRelease = serde_json::from_str(RELEASE_FIXTURE).unwrap();
        let cases = [
            ("adminer-6.3.2.php", Some("3".repeat(64))),
            ("adminer-6.3.2-en.php", Some("1".repeat(64))),
            ("adminer-6.3.php", None),
            ("adminer.php", None),
        ];
        for (asset, want) in cases {
            assert_eq!(asset_sha256(&release, asset), want, "{asset}");
        }
    }

    #[tokio::test]
    async fn latest_reads_the_tag() {
        let dl = UrlDl::default().with(LATEST_API, RELEASE_FIXTURE);
        assert_eq!(latest(&dl).await.unwrap(), "v6.3.2");
        assert!(latest(&UrlDl::default()).await.is_err());
    }

    #[tokio::test]
    async fn install_places_the_script_and_marker() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        install(
            &dirs,
            &served("v6.3.2", Some(&good_digest())),
            Language::En,
            None,
        )
        .await
        .unwrap();
        assert_eq!(std::fs::read(script_path(&dirs)).unwrap(), BODY);
        assert_eq!(
            super::super::installed_version(&dirs, Tool::Adminer, None).as_deref(),
            Some("v6.3.2")
        );
    }

    #[tokio::test]
    async fn install_rejects_a_wrong_digest() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let err = install(
            &dirs,
            &served("v6.3.2", Some(&decoy_digest('f'))),
            Language::En,
            None,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, ToolError::Sha256Mismatch(_)), "{err:?}");
        assert!(!tool_dir(&dirs, Tool::Adminer).exists());
    }

    #[tokio::test]
    async fn install_requires_a_published_digest() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let err = install(&dirs, &served("v6.3.2", None), Language::En, None)
            .await
            .unwrap_err();
        assert!(matches!(err, ToolError::Download(_)), "{err:?}");
        assert!(!tool_dir(&dirs, Tool::Adminer).exists());
    }

    #[tokio::test]
    async fn install_refuses_a_hostile_tag() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs = dirs_in(tmp.path());
        let err = install(
            &dirs,
            &served("v6.3.2/../x", Some(&good_digest())),
            Language::En,
            None,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, ToolError::Download(_)), "{err:?}");
        assert!(!tool_dir(&dirs, Tool::Adminer).exists());
    }
}
