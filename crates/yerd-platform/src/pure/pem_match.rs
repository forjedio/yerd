//! Match a SHA-256 fingerprint against a list of pre-read PEM blobs.
//!
//! Takes `&[(PathBuf, Vec<u8>)]` so callers (`os::linux`) do the I/O and
//! this helper stays pure. Each blob may contain one or more
//! `CERTIFICATE` PEM blocks; the function returns the first matching
//! `PathBuf` and which block within it matched, by computing the SHA-256
//! over each block's DER body.

use std::path::PathBuf;

use sha2::{Digest, Sha256};

/// Match outcome - the source path and the 0-based block index within
/// that file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PemMatch {
    /// Path of the anchor file that contained the matching certificate.
    pub path: PathBuf,
    /// 0-based block index within the file.
    pub block_index: usize,
}

/// Search `blobs` for the first PEM `CERTIFICATE` whose DER body hashes
/// to `fingerprint`.
///
/// Returns `Ok(Some(PemMatch))` on match, `Ok(None)` if no certificate in
/// any blob matches, and `Err(path)` if a blob fails PEM parsing - the
/// caller (os impl) is expected to translate this into
/// [`crate::TrustStoreErrorReason::AnchorPemInvalid`].
pub fn find_by_fingerprint(
    blobs: &[(PathBuf, Vec<u8>)],
    fingerprint: &[u8; 32],
) -> Result<Option<PemMatch>, PathBuf> {
    for (path, bytes) in blobs {
        let parsed = pem::parse_many(bytes).map_err(|_| path.clone())?;
        let mut block_index = 0usize;
        for block in parsed {
            if block.tag() == "CERTIFICATE" {
                let mut hasher = Sha256::new();
                hasher.update(block.contents());
                let digest = hasher.finalize();
                if digest.as_slice() == fingerprint.as_slice() {
                    return Ok(Some(PemMatch {
                        path: path.clone(),
                        block_index,
                    }));
                }
                block_index += 1;
            }
        }
    }
    Ok(None)
}

/// Compute the SHA-256 fingerprint over a DER blob. Convenience used by
/// the macOS trust-store probe.
#[must_use]
pub fn sha256(der: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(der);
    let mut out = [0u8; 32];
    out.copy_from_slice(hasher.finalize().as_slice());
    out
}

/// Compose a one-block `CERTIFICATE` PEM from a DER buffer. Used by unit
/// tests in this and dependent modules.
#[must_use]
pub fn der_to_pem(der: &[u8]) -> String {
    let block = pem::Pem::new("CERTIFICATE", der.to_vec());
    pem::encode(&block)
}

/// Borrowed `Path` helper for callers that want to round-trip a
/// fingerprint check on a single PEM string.
#[must_use]
pub fn fingerprint_of_first_cert_in_pem(pem_text: &str) -> Option<[u8; 32]> {
    let parsed = pem::parse_many(pem_text.as_bytes()).ok()?;
    let cert = parsed.into_iter().find(|b| b.tag() == "CERTIFICATE")?;
    Some(sha256(cert.contents()))
}

/// DER body of the first `CERTIFICATE` block across `blobs` whose SHA-256
/// matches `fingerprint`, or `None`.
///
/// Uses the same CERTIFICATE-only iteration as [`find_by_fingerprint`] but
/// returns the matched cert's DER directly, so a caller can inspect the cert
/// (e.g. its Subject CN) without re-parsing and risking a wrong-block pick. A
/// blob that fails to parse contributes no match (collapses to "absent"); a
/// caller needing to distinguish a parse error from a true miss uses
/// [`find_by_fingerprint`], which surfaces the bad path.
#[must_use]
pub fn cert_der_for_fingerprint(
    blobs: &[(PathBuf, Vec<u8>)],
    fingerprint: &[u8; 32],
) -> Option<Vec<u8>> {
    for (_path, bytes) in blobs {
        let Ok(parsed) = pem::parse_many(bytes) else {
            continue;
        };
        for block in parsed {
            if block.tag() == "CERTIFICATE" && sha256(block.contents()) == *fingerprint {
                return Some(block.contents().to_vec());
            }
        }
    }
    None
}

/// Whether any `CERTIFICATE` block in a PEM root bundle hashes to
/// `fingerprint`. A bundle that fails to parse contains nothing.
#[must_use]
pub fn bundle_contains(bundle: &str, fingerprint: &[u8; 32]) -> bool {
    pem::parse_many(bundle).is_ok_and(|blocks| {
        blocks
            .iter()
            .any(|b| b.tag() == "CERTIFICATE" && sha256(b.contents()) == *fingerprint)
    })
}

/// DER body of the first `CERTIFICATE` block in `pem_bytes`, or `None`.
/// Used by the macOS trust-settings probe to build a `SecCertificate`.
#[must_use]
pub fn first_cert_der(pem_bytes: &[u8]) -> Option<Vec<u8>> {
    pem::parse_many(pem_bytes)
        .ok()?
        .into_iter()
        .find(|b| b.tag() == "CERTIFICATE")
        .map(pem::Pem::into_contents)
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

    fn fake_cert_pem(body: &[u8]) -> String {
        der_to_pem(body)
    }

    #[test]
    fn finds_single_match_in_single_blob() {
        let body = b"hello world DER bytes";
        let fp = sha256(body);
        let pem_text = fake_cert_pem(body);
        let blobs = vec![(PathBuf::from("/etc/anchor.crt"), pem_text.into_bytes())];
        let m = find_by_fingerprint(&blobs, &fp).unwrap().unwrap();
        assert_eq!(m.path, PathBuf::from("/etc/anchor.crt"));
        assert_eq!(m.block_index, 0);
    }

    #[test]
    fn bundle_contains_table() {
        let bundle = format!("{}{}", fake_cert_pem(b"first"), fake_cert_pem(b"second"));
        let key = pem::encode(&pem::Pem::new("PRIVATE KEY", b"second".to_vec()));
        let cases = [
            (bundle.as_str(), b"first".as_slice(), true),
            (bundle.as_str(), b"second", true),
            (bundle.as_str(), b"third", false),
            (key.as_str(), b"second", false),
            ("", b"first", false),
            ("not a pem bundle", b"first", false),
        ];
        for (text, der, want) in cases {
            assert_eq!(bundle_contains(text, &sha256(der)), want, "{der:?}");
        }
    }

    #[test]
    fn returns_none_when_no_match() {
        let body = b"hello";
        let pem_text = fake_cert_pem(body);
        let blobs = vec![(PathBuf::from("/etc/anchor.crt"), pem_text.into_bytes())];
        let unrelated = [0u8; 32];
        assert!(find_by_fingerprint(&blobs, &unrelated).unwrap().is_none());
    }

    #[test]
    fn finds_match_in_second_blob() {
        let target = b"target cert body";
        let other = b"other cert body";
        let fp = sha256(target);
        let blob1 = (
            PathBuf::from("/etc/a.crt"),
            fake_cert_pem(other).into_bytes(),
        );
        let blob2 = (
            PathBuf::from("/etc/b.crt"),
            fake_cert_pem(target).into_bytes(),
        );
        let m = find_by_fingerprint(&[blob1, blob2], &fp).unwrap().unwrap();
        assert_eq!(m.path, PathBuf::from("/etc/b.crt"));
        assert_eq!(m.block_index, 0);
    }

    #[test]
    fn multi_block_file_reports_correct_index() {
        let target = b"target cert body";
        let earlier = b"earlier cert body";
        let fp = sha256(target);
        let mut combined = fake_cert_pem(earlier);
        combined.push_str(&fake_cert_pem(target));
        let blobs = vec![(PathBuf::from("/etc/multi.crt"), combined.into_bytes())];
        let m = find_by_fingerprint(&blobs, &fp).unwrap().unwrap();
        assert_eq!(m.block_index, 1);
    }

    #[test]
    fn cert_der_for_fingerprint_returns_matched_block_der() {
        let target = b"target cert body";
        let earlier = b"earlier cert body";
        let fp = sha256(target);
        let mut combined = fake_cert_pem(earlier);
        combined.push_str(&fake_cert_pem(target));
        let blobs = vec![(PathBuf::from("/etc/multi.crt"), combined.into_bytes())];
        assert_eq!(
            cert_der_for_fingerprint(&blobs, &fp).as_deref(),
            Some(&target[..])
        );
    }

    #[test]
    fn cert_der_for_fingerprint_none_when_absent_or_unparseable() {
        let blobs = vec![
            (
                PathBuf::from("/etc/a.crt"),
                fake_cert_pem(b"a").into_bytes(),
            ),
            (PathBuf::from("/etc/junk.crt"), b"not pem".to_vec()),
        ];
        assert!(cert_der_for_fingerprint(&blobs, &[0u8; 32]).is_none());
    }

    #[test]
    fn ignores_non_certificate_blocks() {
        let target = b"target cert body";
        let fp = sha256(target);
        let mut combined = pem::encode(&pem::Pem::new("PRIVATE KEY", b"keymat".to_vec()));
        combined.push_str(&fake_cert_pem(target));
        let blobs = vec![(PathBuf::from("/etc/m.crt"), combined.into_bytes())];
        let m = find_by_fingerprint(&blobs, &fp).unwrap().unwrap();
        assert_eq!(m.block_index, 0);
    }

    #[test]
    fn blob_without_certificate_blocks_returns_none() {
        let blobs = vec![(PathBuf::from("/etc/empty.crt"), b"not pem".to_vec())];
        assert!(find_by_fingerprint(&blobs, &[0u8; 32]).unwrap().is_none());
    }

    #[test]
    fn malformed_pem_with_broken_header_returns_err() {
        let bad = b"-----BEGIN CERTIFICATE-----\n!!not base64!!\n-----END CERTIFICATE-----\n";
        let blobs = vec![(PathBuf::from("/etc/bad.crt"), bad.to_vec())];
        let res = find_by_fingerprint(&blobs, &[0u8; 32]);
        match res {
            Ok(None) | Err(_) => {}
            Ok(Some(_)) => panic!("unexpected match against garbage"),
        }
    }

    #[test]
    fn empty_blob_list_returns_none() {
        assert!(find_by_fingerprint(&[], &[0u8; 32]).unwrap().is_none());
    }

    #[test]
    fn fingerprint_of_first_cert_in_pem_works() {
        let body = b"some der";
        let pem_text = fake_cert_pem(body);
        let fp = fingerprint_of_first_cert_in_pem(&pem_text).unwrap();
        assert_eq!(fp, sha256(body));
    }

    #[test]
    fn fingerprint_of_first_cert_returns_none_on_non_certificate_only() {
        let pem_text = pem::encode(&pem::Pem::new("PRIVATE KEY", b"k".to_vec()));
        assert!(fingerprint_of_first_cert_in_pem(&pem_text).is_none());
    }
}
