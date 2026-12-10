//! Static-file serving - the `try_files`-style short-circuit in front of the
//! PHP front controller.
//!
//! A GET/HEAD whose URL resolves to a real, non-PHP file under the served root
//! is streamed from disk with a guessed `Content-Type`. Anything else (missing
//! file, directory, PHP source, non-idempotent method, traversal attempt)
//! reports [`StaticOutcome::NotFound`], and the caller forwards to FastCGI
//! (`index.php`) exactly as before. Without this, `/favicon.ico` and other
//! static assets were handed to the PHP framework, which has no route for
//! them.
//!
//! A candidate is allowed to resolve, via a symlink, anywhere within the
//! site's `document_root` - not just the served subdirectory - so a symlink
//! like Laravel's `public/storage -> ../storage/app/public` is served
//! normally. A candidate that resolves outside `document_root` entirely is
//! reported as [`StaticOutcome::SymlinkEscape`], which the caller turns into
//! an explicit `403` via [`symlink_escape_response`] instead of silently
//! falling through to PHP-FPM. The resolved path and the allowed root are
//! logged, not echoed in the response body, since a site can be exposed
//! beyond loopback via `yerd-tunnel`.
//!
//! A directory request (trailing `/`, including the site root) with no
//! `index.php` falls to [`try_serve_index`], which serves `index.html` or
//! `index.htm` from that directory - the same fallback Caddy/nginx apply, so
//! plain static sites work without a PHP front controller.
//!
//! Hidden (dot-prefixed) paths such as `.git/config` or `.env` are never
//! served. The server refuses a dot-prefixed request path before reaching
//! this module, and [`try_serve`] / [`try_serve_index`] additionally report
//! [`StaticOutcome::Hidden`] when a non-dot URL resolves, via a symlink, to a
//! dot-prefixed file or directory below the site roots. The caller answers
//! both with a `403` via [`hidden_path_response`].

use std::path::{Path, PathBuf};

use bytes::Bytes;
use http::{header, HeaderValue, Method, StatusCode};
use http_body_util::BodyExt;
use hyper::Response;

use crate::forward::{empty_body, owned_bytes_body, BoxBody};
use crate::pure::try_files::{
    content_type_for, directory_candidate, is_hidden_resolved, is_php_source, static_candidate,
};

/// Outcome of a static-file or directory-index lookup.
pub enum StaticOutcome {
    /// A file was found and served - return this response as-is.
    Served(Response<BoxBody>),
    /// Not a static-file match (missing, directory, PHP source, wrong
    /// method, no index file present) - fall through to the front
    /// controller, exactly as a `None` result did before this type existed.
    NotFound,
    /// The candidate resolved, via a symlink, to a real path outside
    /// `allowed_root`. The caller must answer with a 403, not fall through -
    /// falling through here previously handed the request to PHP-FPM, which
    /// rejected it with its own unexplained, unlogged 403.
    SymlinkEscape {
        /// The original request-URI path, as received.
        requested_path: String,
        /// The canonicalised real path the candidate resolved to.
        resolved: PathBuf,
        /// The canonicalised root the resolved path must stay within.
        allowed_root: PathBuf,
    },
    /// The candidate resolved to a hidden (dot-prefixed) file or directory.
    /// The caller must answer with a 403, never fall through to PHP.
    Hidden {
        /// The original request-URI path, as received.
        requested_path: String,
    },
}

/// Try to serve `uri_path` as a static file under `served_root`, allowing
/// symlinks that resolve anywhere within `allowed_root` (the site's
/// `document_root` - a superset of `served_root` when the site is served
/// from a subdirectory, e.g. Laravel's `public/`).
///
/// When `symlink_protection` is `false` (the global setting is off), a symlink
/// that resolves *outside* `allowed_root` is served from its resolved location
/// instead of being reported as a [`StaticOutcome::SymlinkEscape`] - the
/// user-opt-in behaviour behind issue #112 (a shared theme symlinked in from a
/// sibling directory).
///
/// A candidate whose resolved path reaches a dot-prefixed file or directory
/// below the site roots is reported as [`StaticOutcome::Hidden`].
pub async fn try_serve(
    method: &Method,
    uri_path: &str,
    served_root: &Path,
    allowed_root: &Path,
    symlink_protection: bool,
) -> StaticOutcome {
    let Some(rel) = static_candidate(uri_path) else {
        return StaticOutcome::NotFound;
    };

    serve_contained_file(
        method,
        uri_path,
        served_root,
        allowed_root,
        &rel,
        symlink_protection,
        true,
    )
    .await
}

/// Serve `rel` (relative to `served_root`) once it has been derived by a
/// caller: gate the method, canonicalise `allowed_root`, apply the
/// containment/`symlink_protection` escape policy, refuse PHP source on the
/// *resolved* path, optionally refuse a hidden resolved path, require a
/// regular file, then stream it.
///
/// Shared by [`try_serve`] and [`serve_target_file`], which differ only in how
/// they arrive at `rel` (URL parsing versus a validated routing-rule target).
/// `requested_path` is the original request path, used only to label a
/// [`StaticOutcome::SymlinkEscape`] or [`StaticOutcome::Hidden`].
/// `refuse_hidden` applies the hidden-path rule to the resolved file, and only
/// request-derived paths set it.
async fn serve_contained_file(
    method: &Method,
    requested_path: &str,
    served_root: &Path,
    allowed_root: &Path,
    rel: &Path,
    symlink_protection: bool,
    refuse_hidden: bool,
) -> StaticOutcome {
    if *method != Method::GET && *method != Method::HEAD {
        return StaticOutcome::NotFound;
    }

    let Ok(real_root) = tokio::fs::canonicalize(allowed_root).await else {
        return StaticOutcome::NotFound;
    };

    let real_file = match canonical_within(&served_root.join(rel), &real_root).await {
        Some(Containment::Ok(path)) => path,
        Some(Containment::Escaped(resolved)) if !symlink_protection => resolved,
        Some(Containment::Escaped(resolved)) => {
            return StaticOutcome::SymlinkEscape {
                requested_path: requested_path.to_owned(),
                resolved,
                allowed_root: real_root,
            };
        }
        None => return StaticOutcome::NotFound,
    };

    if is_php_source(&real_file) {
        return StaticOutcome::NotFound;
    }

    if refuse_hidden {
        let Some(real_served) = canonical_served_root(served_root, allowed_root, &real_root).await
        else {
            return StaticOutcome::NotFound;
        };
        if is_hidden_resolved(&real_file, &real_served, &real_root) {
            return StaticOutcome::Hidden {
                requested_path: requested_path.to_owned(),
            };
        }
    }

    let Ok(meta) = tokio::fs::metadata(&real_file).await else {
        return StaticOutcome::NotFound;
    };
    if !meta.is_file() {
        return StaticOutcome::NotFound;
    }

    match respond_with_file(method, &real_file).await {
        Some(resp) => StaticOutcome::Served(resp),
        None => StaticOutcome::NotFound,
    }
}

/// Try to serve a directory-index file (`index.html`, then `index.htm`) for a
/// directory-style request under `served_root`, when that directory has no
/// `index.php` - the front controller wins if one is present, matching the
/// FastCGI "everything to index.php" policy in `pure::cgi_params`.
///
/// Each candidate index file is canonicalised and re-checked against
/// `allowed_root` (not just the directory it lives in), so a symlinked
/// `index.html`/`index.htm` cannot serve a file - PHP source included -
/// from outside the site's document root. If one candidate escapes but
/// another is servable, the servable one still wins; an escape is only
/// reported when it's the reason nothing could be served.
///
/// A directory that resolves to a hidden (dot-prefixed) directory below the
/// site roots is reported as [`StaticOutcome::Hidden`]. An escaping directory
/// served with protection off is the root of the tree it reaches, so its own
/// name is not checked, matching a dot-named `served_root`. An index file that
/// resolves to a hidden file is skipped like an escape, and whichever refusal
/// came first is reported when nothing could be served.
///
/// `allowed_root` is the site's `document_root` - a superset of
/// `served_root` when the site is served from a subdirectory.
///
/// `symlink_protection` behaves as in [`try_serve`]: when `false`, an escaping
/// directory or index-file symlink is served from its resolved location rather
/// than reported as an escape.
pub async fn try_serve_index(
    method: &Method,
    uri_path: &str,
    served_root: &Path,
    allowed_root: &Path,
    symlink_protection: bool,
) -> StaticOutcome {
    if *method != Method::GET && *method != Method::HEAD {
        return StaticOutcome::NotFound;
    }

    let Some(rel) = directory_candidate(uri_path) else {
        return StaticOutcome::NotFound;
    };
    let Ok(real_root) = tokio::fs::canonicalize(allowed_root).await else {
        return StaticOutcome::NotFound;
    };
    let Some(real_served) = canonical_served_root(served_root, allowed_root, &real_root).await
    else {
        return StaticOutcome::NotFound;
    };

    let real_dir = match resolve_index_dir(
        &served_root.join(&rel),
        &real_served,
        &real_root,
        uri_path,
        symlink_protection,
    )
    .await
    {
        Ok(path) => path,
        Err(outcome) => return outcome,
    };

    if !is_index_eligible_dir(&real_dir).await {
        return StaticOutcome::NotFound;
    }

    let mut first_refusal: Option<StaticOutcome> = None;

    for name in ["index.html", "index.htm"] {
        let probe = canonical_within(&real_dir.join(name), &real_root).await;
        let Some(real_file) = index_candidate(
            probe,
            symlink_protection,
            uri_path,
            &real_root,
            &mut first_refusal,
        ) else {
            continue;
        };
        if let Some(outcome) = serve_index_candidate(
            method,
            &real_file,
            &real_served,
            &real_root,
            uri_path,
            &mut first_refusal,
        )
        .await
        {
            return outcome;
        }
    }

    first_refusal.unwrap_or(StaticOutcome::NotFound)
}

/// Canonical directory for an index request, or the outcome to return
/// instead (hidden, escaped with protection on, or missing).
async fn resolve_index_dir(
    dir: &Path,
    real_served: &Path,
    real_root: &Path,
    uri_path: &str,
    symlink_protection: bool,
) -> Result<PathBuf, StaticOutcome> {
    match canonical_within(dir, real_root).await {
        Some(Containment::Ok(path)) => {
            if is_hidden_resolved(&path, real_served, real_root) {
                return Err(StaticOutcome::Hidden {
                    requested_path: uri_path.to_owned(),
                });
            }
            Ok(path)
        }
        Some(Containment::Escaped(resolved)) if !symlink_protection => Ok(resolved),
        Some(Containment::Escaped(resolved)) => Err(StaticOutcome::SymlinkEscape {
            requested_path: uri_path.to_owned(),
            resolved,
            allowed_root: real_root.to_path_buf(),
        }),
        None => Err(StaticOutcome::NotFound),
    }
}

/// A directory with an `index.php` belongs to the front controller.
async fn is_index_eligible_dir(real_dir: &Path) -> bool {
    let Ok(dir_meta) = tokio::fs::metadata(real_dir).await else {
        return false;
    };
    if !dir_meta.is_dir() {
        return false;
    }
    tokio::fs::metadata(real_dir.join("index.php"))
        .await
        .is_err()
}

fn index_candidate(
    probe: Option<Containment>,
    symlink_protection: bool,
    uri_path: &str,
    real_root: &Path,
    first_refusal: &mut Option<StaticOutcome>,
) -> Option<PathBuf> {
    match probe {
        Some(Containment::Ok(real_file)) => Some(real_file),
        Some(Containment::Escaped(resolved)) if !symlink_protection => Some(resolved),
        Some(Containment::Escaped(resolved)) => {
            if first_refusal.is_none() {
                *first_refusal = Some(StaticOutcome::SymlinkEscape {
                    requested_path: uri_path.to_owned(),
                    resolved,
                    allowed_root: real_root.to_path_buf(),
                });
            }
            None
        }
        None => None,
    }
}

async fn serve_index_candidate(
    method: &Method,
    real_file: &Path,
    real_served: &Path,
    real_root: &Path,
    uri_path: &str,
    first_refusal: &mut Option<StaticOutcome>,
) -> Option<StaticOutcome> {
    if is_php_source(real_file) {
        return None;
    }
    if is_hidden_resolved(real_file, real_served, real_root) {
        if first_refusal.is_none() {
            *first_refusal = Some(StaticOutcome::Hidden {
                requested_path: uri_path.to_owned(),
            });
        }
        return None;
    }
    let is_file = tokio::fs::metadata(real_file)
        .await
        .is_ok_and(|meta| meta.is_file());
    if !is_file {
        return None;
    }
    respond_with_file(method, real_file)
        .await
        .map(StaticOutcome::Served)
}

/// Serve a routing rule's static target (`target_rel`, relative to
/// `served_root`) for a GET/HEAD request.
///
/// Like [`try_serve`] but for an already-validated relative path rather than a
/// URL to parse, so there is no percent-decoding or traversal guard to repeat -
/// `yerd_core::RouteRule` rejected an unsafe target at construction. Everything
/// after that is identical: canonicalise, check containment against
/// `allowed_root`, refuse PHP source on the *resolved* path (so a symlinked
/// `index.html` pointing at `secret.php` cannot leak source, mirroring
/// [`try_serve_index`]'s guard), then stream it.
///
/// The hidden-path rule does not apply: a configured target may live in a dot
/// directory (e.g. a build output dir), and only request-derived paths are
/// subject to it.
///
/// `requested_path` is the original request path, used only to label a
/// [`StaticOutcome::SymlinkEscape`] for the log and 403 body.
pub(crate) async fn serve_target_file(
    method: &Method,
    requested_path: &str,
    served_root: &Path,
    allowed_root: &Path,
    target_rel: &Path,
    symlink_protection: bool,
) -> StaticOutcome {
    serve_contained_file(
        method,
        requested_path,
        served_root,
        allowed_root,
        target_rel,
        symlink_protection,
        false,
    )
    .await
}

/// Canonical `served_root`, reusing the already-canonical `real_root` when the
/// site is served from its document root itself.
async fn canonical_served_root(
    served_root: &Path,
    allowed_root: &Path,
    real_root: &Path,
) -> Option<PathBuf> {
    if served_root == allowed_root {
        return Some(real_root.to_path_buf());
    }
    tokio::fs::canonicalize(served_root).await.ok()
}

/// Whether canonicalising a path candidate stayed within `real_root` or
/// escaped it. Returned by [`canonical_within`] so callers can tell "escaped"
/// apart from "doesn't exist" (`None`), which they need to treat differently.
/// `pub(crate)` - also used by `forward::script_file` for the same
/// symlink-containment check on a resolved PHP script.
pub(crate) enum Containment {
    /// Canonicalised and still within `real_root`.
    Ok(PathBuf),
    /// Canonicalised fine, but resolved outside `real_root`.
    Escaped(PathBuf),
}

/// Canonicalise `candidate` and check it against `real_root`, defence-in-depth
/// against symlink traversal beyond the string-level guard in the `pure`
/// candidate functions. `real_root` is an already-canonicalised `allowed_root`,
/// passed in so a caller checking several candidates against the same root
/// (e.g. `try_serve_index`'s directory plus each index-file probe) only
/// resolves it once. `None` means `candidate` doesn't exist or otherwise
/// failed to canonicalise (missing file, broken symlink, permission error) -
/// distinct from [`Containment::Escaped`], which means it resolved to a real
/// path that just isn't under `real_root`. `pub(crate)` for the same reason
/// as [`Containment`].
pub(crate) async fn canonical_within(candidate: &Path, real_root: &Path) -> Option<Containment> {
    let real = tokio::fs::canonicalize(candidate).await.ok()?;
    if real.starts_with(real_root) {
        Some(Containment::Ok(real))
    } else {
        Some(Containment::Escaped(real))
    }
}

/// Build the `403 Forbidden` response for a [`StaticOutcome::SymlinkEscape`],
/// logging it first so the escape shows up in daemon logs even though the
/// client only sees the response body.
///
/// The resolved path and allowed root are only logged, not returned in the
/// body: sites can be exposed beyond loopback via `yerd-tunnel`, so absolute
/// local filesystem paths (which could reveal the OS username and directory
/// layout to a remote client) stay in the daemon log, which never leaves the
/// machine.
pub fn symlink_escape_response(
    requested_path: &str,
    resolved: &Path,
    allowed_root: &Path,
) -> Response<BoxBody> {
    tracing::warn!(
        target: "yerd_proxy::static_file",
        requested_path = %requested_path,
        resolved = %resolved.display(),
        allowed_root = %allowed_root.display(),
        "symlink escapes site's document root, refusing to serve",
    );

    let body = format!(
        "403 Forbidden\n\n\
The requested path \"{requested_path}\" resolves, via a symlink, to a location \
outside this site's root directory.\n\n\
See the yerdd daemon log for the resolved path and the site's document root.\n",
    );

    Response::builder()
        .status(StatusCode::FORBIDDEN)
        .header(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/plain; charset=utf-8"),
        )
        .header(
            header::SERVER,
            HeaderValue::from_static(yerd_core::PROXY_SERVER_ID),
        )
        .body(owned_bytes_body(body.into_bytes()))
        .unwrap_or_else(|_| Response::new(empty_body()))
}

/// Build the `403 Forbidden` response for a request whose path names, or
/// resolves to, a hidden (dot-prefixed) file or directory.
///
/// The request path is echoed in the body but no filesystem path is. Logged at
/// debug level, not warn, because scanners probe paths like `/.env` constantly
/// on shared sites.
pub fn hidden_path_response(requested_path: &str) -> Response<BoxBody> {
    tracing::debug!(
        target: "yerd_proxy::static_file",
        requested_path = %requested_path,
        "hidden (dot-prefixed) path, refusing to serve",
    );

    let body = format!(
        "403 Forbidden\n\n\
The requested path \"{requested_path}\" names or resolves to a hidden (dot-prefixed) \
file or directory, which is not served.\n",
    );

    Response::builder()
        .status(StatusCode::FORBIDDEN)
        .header(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/plain; charset=utf-8"),
        )
        .header(
            header::SERVER,
            HeaderValue::from_static(yerd_core::PROXY_SERVER_ID),
        )
        .body(owned_bytes_body(body.into_bytes()))
        .unwrap_or_else(|_| Response::new(empty_body()))
}

/// Build a 200 response with a guessed `Content-Type`. `HEAD` stats `path`
/// for its length and returns an empty body without reading the file's
/// contents; any other method reads and returns the full body.
async fn respond_with_file(method: &Method, path: &Path) -> Option<Response<BoxBody>> {
    let content_type = content_type_for(path);

    let (body, len): (BoxBody, u64) = if *method == Method::HEAD {
        (empty_body(), tokio::fs::metadata(path).await.ok()?.len())
    } else {
        let bytes = tokio::fs::read(path).await.ok()?;
        let len = bytes.len() as u64;
        let body = if bytes.is_empty() {
            empty_body()
        } else {
            http_body_util::Full::new(Bytes::from(bytes))
                .map_err(|never| match never {})
                .boxed()
        };
        (body, len)
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, HeaderValue::from_static(content_type))
        .header(header::CONTENT_LENGTH, len.to_string())
        .header(
            header::SERVER,
            HeaderValue::from_static(yerd_core::PROXY_SERVER_ID),
        )
        .body(body)
        .ok()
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

    async fn body_bytes(resp: Response<BoxBody>) -> Vec<u8> {
        resp.into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec()
    }

    #[tokio::test]
    async fn try_serve_serves_plain_file_under_served_root() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("app.css"), b"body{}").unwrap();

        let outcome = try_serve(&Method::GET, "/app.css", root.path(), root.path(), true).await;
        match outcome {
            StaticOutcome::Served(resp) => {
                assert_eq!(resp.status(), StatusCode::OK);
                assert_eq!(body_bytes(resp).await, b"body{}");
            }
            _ => panic!("expected Served"),
        }
    }

    #[tokio::test]
    async fn try_serve_missing_file_is_not_found() {
        let root = tempfile::tempdir().unwrap();
        let outcome = try_serve(&Method::GET, "/nope.css", root.path(), root.path(), true).await;
        assert!(matches!(outcome, StaticOutcome::NotFound));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_serves_symlink_inside_document_root_but_outside_served_root() {
        let docroot = tempfile::tempdir().unwrap();
        let storage_dir = docroot.path().join("storage/app/public");
        std::fs::create_dir_all(&storage_dir).unwrap();
        std::fs::write(storage_dir.join("logo.png"), b"logo-bytes").unwrap();

        let served_root = docroot.path().join("public");
        std::fs::create_dir_all(&served_root).unwrap();
        std::os::unix::fs::symlink(&storage_dir, served_root.join("storage")).unwrap();

        let outcome = try_serve(
            &Method::GET,
            "/storage/logo.png",
            &served_root,
            docroot.path(),
            true,
        )
        .await;
        match outcome {
            StaticOutcome::Served(resp) => {
                assert_eq!(body_bytes(resp).await, b"logo-bytes");
            }
            _ => panic!("expected Served"),
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_symlink_escaping_document_root_is_reported() {
        let docroot = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("secret.txt"), b"leaked").unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("secret.txt"),
            docroot.path().join("evil.txt"),
        )
        .unwrap();

        let outcome = try_serve(
            &Method::GET,
            "/evil.txt",
            docroot.path(),
            docroot.path(),
            true,
        )
        .await;
        match outcome {
            StaticOutcome::SymlinkEscape {
                requested_path,
                resolved,
                allowed_root,
            } => {
                assert_eq!(requested_path, "/evil.txt");
                assert_eq!(
                    resolved,
                    tokio::fs::canonicalize(outside.path().join("secret.txt"))
                        .await
                        .unwrap()
                );
                assert_eq!(
                    allowed_root,
                    tokio::fs::canonicalize(docroot.path()).await.unwrap()
                );
            }
            _ => panic!("expected SymlinkEscape"),
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_serves_escaping_symlink_when_protection_off() {
        let docroot = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("shared.css"), b"shared-bytes").unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("shared.css"),
            docroot.path().join("shared.css"),
        )
        .unwrap();

        let outcome = try_serve(
            &Method::GET,
            "/shared.css",
            docroot.path(),
            docroot.path(),
            false,
        )
        .await;
        match outcome {
            StaticOutcome::Served(resp) => {
                assert_eq!(body_bytes(resp).await, b"shared-bytes");
            }
            _ => panic!("expected Served with protection off"),
        }
    }

    #[tokio::test]
    async fn try_serve_index_serves_index_html() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("index.html"), b"<h1>hi</h1>").unwrap();

        let outcome = try_serve_index(&Method::GET, "/", root.path(), root.path(), true).await;
        match outcome {
            StaticOutcome::Served(resp) => {
                assert_eq!(body_bytes(resp).await, b"<h1>hi</h1>");
            }
            _ => panic!("expected Served"),
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_index_falls_back_to_index_htm_when_index_html_escapes() {
        let docroot = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("secret.html"), b"leaked").unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("secret.html"),
            docroot.path().join("index.html"),
        )
        .unwrap();
        std::fs::write(docroot.path().join("index.htm"), b"fallback").unwrap();

        let outcome =
            try_serve_index(&Method::GET, "/", docroot.path(), docroot.path(), true).await;
        match outcome {
            StaticOutcome::Served(resp) => {
                assert_eq!(body_bytes(resp).await, b"fallback");
            }
            _ => panic!("expected Served"),
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_index_reports_escape_when_no_candidate_is_servable() {
        let docroot = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("secret.html"), b"leaked").unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("secret.html"),
            docroot.path().join("index.html"),
        )
        .unwrap();

        let outcome =
            try_serve_index(&Method::GET, "/", docroot.path(), docroot.path(), true).await;
        assert!(matches!(outcome, StaticOutcome::SymlinkEscape { .. }));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_index_directory_symlink_escaping_document_root_is_reported() {
        let docroot = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("index.html"), b"leaked").unwrap();
        std::os::unix::fs::symlink(outside.path(), docroot.path().join("photos")).unwrap();

        let outcome = try_serve_index(
            &Method::GET,
            "/photos/",
            docroot.path(),
            docroot.path(),
            true,
        )
        .await;
        assert!(matches!(outcome, StaticOutcome::SymlinkEscape { .. }));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_index_serves_escaping_directory_symlink_when_protection_off() {
        let docroot = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("index.html"), b"shared-index").unwrap();
        std::os::unix::fs::symlink(outside.path(), docroot.path().join("photos")).unwrap();

        let outcome = try_serve_index(
            &Method::GET,
            "/photos/",
            docroot.path(),
            docroot.path(),
            false,
        )
        .await;
        match outcome {
            StaticOutcome::Served(resp) => {
                assert_eq!(body_bytes(resp).await, b"shared-index");
            }
            _ => panic!("expected Served with protection off"),
        }
    }

    #[tokio::test]
    async fn symlink_escape_response_shape() {
        let resp = symlink_escape_response(
            "/storage/x.png",
            Path::new("/outside/x.png"),
            Path::new("/project"),
        );
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
        assert_eq!(
            resp.headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok()),
            Some("text/plain; charset=utf-8")
        );
        assert_eq!(
            resp.headers()
                .get(header::SERVER)
                .and_then(|v| v.to_str().ok()),
            Some(yerd_core::PROXY_SERVER_ID)
        );
        let body = String::from_utf8(body_bytes(resp).await).unwrap();
        assert!(body.contains("/storage/x.png"));
        assert!(!body.contains("/outside/x.png"));
        assert!(!body.contains("/project"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_refuses_symlink_to_dotfile() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join(".env"), b"APP_KEY=secret").unwrap();
        std::os::unix::fs::symlink(root.path().join(".env"), root.path().join("env.txt")).unwrap();

        let outcome = try_serve(&Method::GET, "/env.txt", root.path(), root.path(), true).await;
        match outcome {
            StaticOutcome::Hidden { requested_path } => assert_eq!(requested_path, "/env.txt"),
            _ => panic!("expected Hidden"),
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_refuses_symlink_into_dot_directory_of_document_root() {
        let docroot = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(docroot.path().join(".git")).unwrap();
        std::fs::write(docroot.path().join(".git/config"), b"[core]").unwrap();
        let served_root = docroot.path().join("public");
        std::fs::create_dir_all(&served_root).unwrap();
        std::os::unix::fs::symlink("../.git/config", served_root.join("cfg")).unwrap();

        let outcome = try_serve(&Method::GET, "/cfg", &served_root, docroot.path(), true).await;
        assert!(matches!(outcome, StaticOutcome::Hidden { .. }));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_serves_symlink_into_pnpm_store_under_document_root() {
        let docroot = tempfile::tempdir().unwrap();
        let pkg = docroot
            .path()
            .join("node_modules/.pnpm/somelib@1/node_modules/somelib");
        std::fs::create_dir_all(pkg.join("dist")).unwrap();
        std::fs::write(pkg.join("dist/lib.js"), b"lib-bytes").unwrap();
        std::os::unix::fs::symlink(
            ".pnpm/somelib@1/node_modules/somelib",
            docroot.path().join("node_modules/somelib"),
        )
        .unwrap();
        let served_root = docroot.path().join("public");
        std::fs::create_dir_all(served_root.join("js")).unwrap();
        std::os::unix::fs::symlink("../../node_modules/somelib", served_root.join("js/lib"))
            .unwrap();

        let outcome = try_serve(
            &Method::GET,
            "/js/lib/dist/lib.js",
            &served_root,
            docroot.path(),
            true,
        )
        .await;
        match outcome {
            StaticOutcome::Served(resp) => assert_eq!(body_bytes(resp).await, b"lib-bytes"),
            _ => panic!("expected Served"),
        }
    }

    #[tokio::test]
    async fn try_serve_serves_files_when_served_root_is_a_dot_directory() {
        let docroot = tempfile::tempdir().unwrap();
        let served_root = docroot.path().join(".dist");
        std::fs::create_dir_all(&served_root).unwrap();
        std::fs::write(served_root.join("app.css"), b"body{}").unwrap();

        let outcome = try_serve(&Method::GET, "/app.css", &served_root, docroot.path(), true).await;
        match outcome {
            StaticOutcome::Served(resp) => assert_eq!(body_bytes(resp).await, b"body{}"),
            _ => panic!("expected Served"),
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_php_symlinked_into_dot_directory_is_not_found() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join(".hidden")).unwrap();
        std::fs::write(root.path().join(".hidden/x.php"), b"<?php echo 1;").unwrap();
        std::os::unix::fs::symlink(root.path().join(".hidden/x.php"), root.path().join("x.php"))
            .unwrap();

        let outcome = try_serve(&Method::GET, "/x.php", root.path(), root.path(), true).await;
        assert!(matches!(outcome, StaticOutcome::NotFound));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_index_refuses_directory_symlink_to_dot_directory() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join(".git")).unwrap();
        std::fs::write(root.path().join(".git/index.html"), b"leaked").unwrap();
        std::os::unix::fs::symlink(root.path().join(".git"), root.path().join("docs")).unwrap();

        let outcome = try_serve_index(&Method::GET, "/docs/", root.path(), root.path(), true).await;
        assert!(matches!(outcome, StaticOutcome::Hidden { .. }));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn try_serve_index_refuses_index_html_symlinked_to_dotfile() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join(".secret.html"), b"leaked").unwrap();
        std::os::unix::fs::symlink(
            root.path().join(".secret.html"),
            root.path().join("index.html"),
        )
        .unwrap();

        let outcome = try_serve_index(&Method::GET, "/", root.path(), root.path(), true).await;
        assert!(matches!(outcome, StaticOutcome::Hidden { .. }));

        std::fs::write(root.path().join("index.htm"), b"fallback").unwrap();
        let outcome = try_serve_index(&Method::GET, "/", root.path(), root.path(), true).await;
        match outcome {
            StaticOutcome::Served(resp) => assert_eq!(body_bytes(resp).await, b"fallback"),
            _ => panic!("expected Served"),
        }
    }

    #[tokio::test]
    async fn serve_target_file_serves_target_in_dot_directory() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join(".output")).unwrap();
        std::fs::write(root.path().join(".output/index.html"), b"built").unwrap();

        let outcome = serve_target_file(
            &Method::GET,
            "/dashboard",
            root.path(),
            root.path(),
            Path::new(".output/index.html"),
            true,
        )
        .await;
        match outcome {
            StaticOutcome::Served(resp) => assert_eq!(body_bytes(resp).await, b"built"),
            _ => panic!("expected Served"),
        }
    }

    #[tokio::test]
    async fn hidden_path_response_shape() {
        let resp = hidden_path_response("/.git/config");
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
        assert_eq!(
            resp.headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok()),
            Some("text/plain; charset=utf-8")
        );
        assert_eq!(
            resp.headers()
                .get(header::SERVER)
                .and_then(|v| v.to_str().ok()),
            Some(yerd_core::PROXY_SERVER_ID)
        );
        let body = String::from_utf8(body_bytes(resp).await).unwrap();
        assert!(body.contains("/.git/config"));
        assert!(body.contains("names or resolves to a hidden"));
    }

    #[tokio::test]
    async fn serve_target_file_serves_the_rule_target() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("index.html"), b"<html>spa</html>").unwrap();

        let outcome = serve_target_file(
            &Method::GET,
            "/dashboard/settings",
            root.path(),
            root.path(),
            Path::new("index.html"),
            true,
        )
        .await;
        match outcome {
            StaticOutcome::Served(resp) => {
                assert_eq!(resp.status(), StatusCode::OK);
                assert_eq!(body_bytes(resp).await, b"<html>spa</html>");
            }
            _ => panic!("expected Served"),
        }
    }

    #[tokio::test]
    async fn serve_target_file_head_has_no_body() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("index.html"), b"<html>spa</html>").unwrap();

        let outcome = serve_target_file(
            &Method::HEAD,
            "/dashboard",
            root.path(),
            root.path(),
            Path::new("index.html"),
            true,
        )
        .await;
        match outcome {
            StaticOutcome::Served(resp) => {
                assert_eq!(resp.status(), StatusCode::OK);
                assert!(body_bytes(resp).await.is_empty());
            }
            _ => panic!("expected Served"),
        }
    }

    #[tokio::test]
    async fn serve_target_file_refuses_non_get_head() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("index.html"), b"spa").unwrap();

        let outcome = serve_target_file(
            &Method::POST,
            "/dashboard",
            root.path(),
            root.path(),
            Path::new("index.html"),
            true,
        )
        .await;
        assert!(matches!(outcome, StaticOutcome::NotFound));
    }

    #[tokio::test]
    async fn serve_target_file_missing_target_is_not_found() {
        let root = tempfile::tempdir().unwrap();
        let outcome = serve_target_file(
            &Method::GET,
            "/dashboard",
            root.path(),
            root.path(),
            Path::new("index.html"),
            true,
        )
        .await;
        assert!(matches!(outcome, StaticOutcome::NotFound));
    }

    #[tokio::test]
    async fn serve_target_file_refuses_a_directory_target() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("assets")).unwrap();
        let outcome = serve_target_file(
            &Method::GET,
            "/x",
            root.path(),
            root.path(),
            Path::new("assets"),
            true,
        )
        .await;
        assert!(matches!(outcome, StaticOutcome::NotFound));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn serve_target_file_refuses_php_source_reached_through_a_symlink() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("secret.php"), b"<?php $key = 1;").unwrap();
        std::os::unix::fs::symlink(
            root.path().join("secret.php"),
            root.path().join("index.html"),
        )
        .unwrap();

        let outcome = serve_target_file(
            &Method::GET,
            "/dashboard",
            root.path(),
            root.path(),
            Path::new("index.html"),
            true,
        )
        .await;
        assert!(matches!(outcome, StaticOutcome::NotFound));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn serve_target_file_reports_escape_with_protection_on() {
        let docroot = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("secret.html"), b"leaked").unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("secret.html"),
            docroot.path().join("index.html"),
        )
        .unwrap();

        let outcome = serve_target_file(
            &Method::GET,
            "/dashboard",
            docroot.path(),
            docroot.path(),
            Path::new("index.html"),
            true,
        )
        .await;
        match outcome {
            StaticOutcome::SymlinkEscape {
                requested_path,
                resolved,
                ..
            } => {
                assert_eq!(requested_path, "/dashboard");
                assert!(resolved.ends_with("secret.html"));
            }
            _ => panic!("expected SymlinkEscape"),
        }
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn serve_target_file_serves_escape_with_protection_off() {
        let docroot = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("secret.html"), b"shared").unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("secret.html"),
            docroot.path().join("index.html"),
        )
        .unwrap();

        let outcome = serve_target_file(
            &Method::GET,
            "/dashboard",
            docroot.path(),
            docroot.path(),
            Path::new("index.html"),
            false,
        )
        .await;
        match outcome {
            StaticOutcome::Served(resp) => {
                assert_eq!(body_bytes(resp).await, b"shared");
            }
            _ => panic!("expected Served"),
        }
    }
}
