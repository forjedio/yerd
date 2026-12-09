//! Pure static-file routing: turn a request URL path into a safe relative path
//! under the served root, plus a `Content-Type` lookup by extension.
//!
//! This is the *pure* half of nginx/Caddy's `try_files $uri /index.php`: decide
//! whether a request *could* map to a static file (returning a traversal-safe
//! relative path) or whether it belongs to the PHP front controller (`None`).
//! The caller performs the filesystem existence/type check - that's the I/O
//! half, in `forward::static_file`.
//!
//! Dot-prefixed paths (`.git`, `.env`, ...) are not mapped here: the caller
//! refuses them outright with `403` via [`is_hidden_request`] and
//! [`is_hidden_resolved`] rather than letting them fall through to PHP.

use std::path::{Path, PathBuf};

/// Turn a request URL path into a safe relative path under the served root, or
/// `None` when the request should go to the front controller (`index.php`).
///
/// Returns `None` for the site root (`/`), any directory request (trailing
/// `/`), and any path that fails the traversal guard. Every returned segment is
/// percent-decoded and verified to be a single, real path component (no `.`,
/// `..`, empty, or embedded `/`/NUL after decoding), so `root.join(rel)` cannot
/// escape `root` by string manipulation alone. The caller still canonicalises
/// as defence-in-depth against symlinks.
#[must_use]
pub fn static_candidate(url_path: &str) -> Option<PathBuf> {
    let path = url_path.split('?').next().unwrap_or(url_path);
    if path.is_empty() || path.ends_with('/') {
        return None;
    }

    let rel = resolve_segments(path)?;
    if rel.as_os_str().is_empty() {
        return None;
    }
    Some(rel)
}

/// Turn a request URL path into a safe relative **directory** path under the
/// served root, for resolving a directory-index file (`index.html` /
/// `index.htm`) when no `index.php` is present there.
///
/// `None` for anything that isn't a directory request (no trailing `/`, and
/// not the bare root `/`), or that fails the traversal guard. Percent-decoding
/// and traversal rules match [`static_candidate`]; unlike it, this accepts a
/// trailing `/` and returns the directory itself (the root `/` decodes to an
/// empty relative path, i.e. `served_root` itself).
#[must_use]
pub fn directory_candidate(url_path: &str) -> Option<PathBuf> {
    let path = url_path.split('?').next().unwrap_or(url_path);
    if !path.starts_with('/') || (path != "/" && !path.ends_with('/')) {
        return None;
    }

    resolve_segments(path)
}

/// Percent-decode and traversal-guard every `/`-separated segment of `path`,
/// building the safe relative path. `None` if any segment is a malformed
/// escape, empty, `.`/`..`, or contains an embedded `/`, `\`, or NUL after
/// decoding. Shared by [`static_candidate`] and [`directory_candidate`] so
/// the traversal guard can't drift between the two; each caller applies its
/// own path-shape gate (root/trailing-slash rules) before calling this.
fn resolve_segments(path: &str) -> Option<PathBuf> {
    let mut rel = PathBuf::new();
    for raw in path.split('/') {
        if raw.is_empty() {
            continue;
        }
        let seg = percent_decode(raw)?;
        if seg.is_empty() || seg == "." || seg == ".." {
            return None;
        }
        if seg.bytes().any(|b| b == b'/' || b == b'\\' || b == 0) {
            return None;
        }
        rel.push(seg);
    }
    Some(rel)
}

/// Split a `PATH_INFO`-style URL path at its first PHP-source segment - the
/// non-greedy half of nginx's `fastcgi_split_path_info ^(.+?\.php)(/.*)$` -
/// into the candidate script path and the decoded `PATH_INFO` remainder
/// (always starting with `/`).
///
/// `None` when no segment with trailing path data is PHP source (a plain
/// `/foo.php` has no remainder and is not a split; `/foo.php/` has the
/// slash-only remainder `/`), or when the script half fails the
/// same percent-decoding/traversal guard as [`static_candidate`]. Remainder
/// segments are decoded with the same escapes rule but deliberately allow
/// `.`/`..` and empty segments - `PATH_INFO` is opaque data for the script,
/// not a filesystem path, so `/file.php/a//b/` yields `/a//b/` exactly as
/// nginx's regex captures it - while still refusing embedded `/`, `\`, and
/// NUL after decoding. The caller must still verify the script half is a
/// real, on-disk file before trusting the split.
#[must_use]
pub fn php_split_candidate(url_path: &str) -> Option<(PathBuf, String)> {
    let path = url_path.split('?').next().unwrap_or(url_path);
    let components: Vec<&str> = path.split('/').collect();

    let split_at = components
        .iter()
        .take(components.len().saturating_sub(1))
        .position(|raw| {
            !raw.is_empty() && percent_decode(raw).is_some_and(|seg| is_php_source(Path::new(&seg)))
        })?;

    let mut script = PathBuf::new();
    for raw in components
        .get(..=split_at)?
        .iter()
        .filter(|s| !s.is_empty())
    {
        let seg = percent_decode(raw)?;
        if seg.is_empty() || seg == "." || seg == ".." {
            return None;
        }
        if seg.bytes().any(|b| b == b'/' || b == b'\\' || b == 0) {
            return None;
        }
        script.push(seg);
    }

    let mut info = String::new();
    for raw in components.get(split_at + 1..)? {
        let seg = percent_decode(raw)?;
        if seg.bytes().any(|b| b == b'/' || b == b'\\' || b == 0) {
            return None;
        }
        info.push('/');
        info.push_str(&seg);
    }

    Some((script, info))
}

/// Whether a request URL path names a hidden (dot-prefixed) file or directory
/// that must be refused with `403` instead of being served or handed to PHP.
///
/// Modelled on nginx's `location ~ /\.(?!well-known) { deny all; }`, but
/// nginx-like rather than identical: a segment is hidden when it starts with
/// `.` (raw or percent-encoded as `%2e`), and only a segment that decodes to
/// exactly `.well-known` is exempt. An undecodable segment that starts with a
/// dot is still hidden. The walk stops at the first PHP-source segment that
/// has more segments after it (the [`php_split_candidate`] split point), so the
/// opaque `PATH_INFO` remainder is never inspected.
#[must_use]
pub fn is_hidden_request(url_path: &str) -> bool {
    let path = url_path.split('?').next().unwrap_or(url_path);
    let mut segments = path.split('/').peekable();
    while let Some(raw) = segments.next() {
        if is_hidden_segment(raw) {
            return true;
        }
        let splits_here = segments.peek().is_some()
            && !raw.is_empty()
            && percent_decode(raw).is_some_and(|seg| is_php_source(Path::new(&seg)));
        if splits_here {
            return false;
        }
    }
    false
}

/// Whether a canonical `resolved` path reaches a hidden (dot-prefixed) file or
/// directory below the site roots. Callers pass canonical paths.
///
/// Only the components below `served_root` (preferred) or else `allowed_root`
/// are checked, never the absolute path, because a project may itself live
/// under a dot directory. When `resolved` is under neither root (an escape
/// served with symlink protection off) only its final file name is checked.
///
/// Besides `.well-known`, the only exemption is a package-manager store
/// directory (`.pnpm`, `.bun`, `.deno`, `.store`) directly inside a
/// `node_modules` directory: isolated installs resolve `node_modules/<pkg>`
/// into it, so a symlink to a package asset would otherwise be refused. Every other dot component follows the
/// normal rule, so `node_modules/.cache/...` and `node_modules/x/.git/...`
/// stay hidden, and the final component is always checked.
#[must_use]
pub fn is_hidden_resolved(resolved: &Path, served_root: &Path, allowed_root: &Path) -> bool {
    let below = resolved
        .strip_prefix(served_root)
        .or_else(|_| resolved.strip_prefix(allowed_root));
    match below {
        Ok(rel) => has_hidden_component(rel),
        Err(_) => resolved
            .file_name()
            .is_some_and(|name| is_hidden_name(&name.to_string_lossy())),
    }
}

/// Whether a relative path (such as a resolved `script_rel`) has a hidden
/// (dot-prefixed) component, under the same rules as [`is_hidden_resolved`].
#[must_use]
pub fn has_hidden_component(rel: &Path) -> bool {
    let mut names = rel
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(name) => Some(name.to_string_lossy()),
            _ => None,
        })
        .peekable();
    let mut after_node_modules = false;
    while let Some(name) = names.next() {
        let is_last = names.peek().is_none();
        let is_store = after_node_modules && !is_last && is_package_store(&name);
        if !is_store && is_hidden_name(&name) {
            return true;
        }
        after_node_modules = name == "node_modules";
    }
    false
}

fn is_package_store(name: &str) -> bool {
    matches!(name, ".pnpm" | ".bun" | ".deno" | ".store")
}

fn is_hidden_name(name: &str) -> bool {
    name.starts_with('.') && name != ".well-known"
}

fn is_hidden_segment(raw: &str) -> bool {
    let dotted = raw.starts_with('.')
        || raw
            .get(..3)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("%2e"));
    dotted && percent_decode(raw).as_deref() != Some(".well-known")
}

/// Whether `path` looks like PHP source - these must never be served as a static
/// file (it would leak source), so the front controller handles them instead.
#[must_use]
pub fn is_php_source(path: &Path) -> bool {
    matches!(
        ext_lower(path).as_deref(),
        Some("php" | "phtml" | "php3" | "php4" | "php5" | "php7" | "phps" | "pht")
    )
}

/// The `Content-Type` to serve a static file with, keyed on its extension.
/// Falls back to `application/octet-stream` for anything unrecognised.
#[must_use]
pub fn content_type_for(path: &Path) -> &'static str {
    match ext_lower(path).as_deref() {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js" | "mjs" | "cjs") => "text/javascript; charset=utf-8",
        Some("json" | "map") => "application/json",
        Some("webmanifest") => "application/manifest+json",
        Some("svg") => "image/svg+xml",
        Some("ico") => "image/x-icon",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("avif") => "image/avif",
        Some("bmp") => "image/bmp",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        Some("eot") => "application/vnd.ms-fontobject",
        Some("txt") => "text/plain; charset=utf-8",
        Some("xml") => "application/xml",
        Some("pdf") => "application/pdf",
        Some("wasm") => "application/wasm",
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("zip") => "application/zip",
        _ => "application/octet-stream",
    }
}

/// Lowercased file extension, if any.
fn ext_lower(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
}

/// Percent-decode one URL path segment. Returns `None` on a malformed escape
/// (`%` not followed by two hex digits) or non-UTF-8 result.
fn percent_decode(s: &str) -> Option<String> {
    let mut out: Vec<u8> = Vec::with_capacity(s.len());
    let mut bytes = s.bytes();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let hi = hex_val(bytes.next()?)?;
            let lo = hex_val(bytes.next()?)?;
            out.push(hi * 16 + lo);
        } else {
            out.push(b);
        }
    }
    String::from_utf8(out).ok()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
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
    use super::*;

    #[test]
    fn root_and_directories_go_to_front_controller() {
        assert_eq!(static_candidate("/"), None);
        assert_eq!(static_candidate(""), None);
        assert_eq!(static_candidate("/foo/"), None);
        assert_eq!(static_candidate("/foo/bar/"), None);
    }

    #[test]
    fn plain_file_paths_resolve() {
        assert_eq!(
            static_candidate("/favicon.ico"),
            Some(PathBuf::from("favicon.ico"))
        );
        assert_eq!(
            static_candidate("/build/assets/app.css"),
            Some(PathBuf::from("build/assets/app.css"))
        );
    }

    #[test]
    fn query_string_is_ignored() {
        assert_eq!(
            static_candidate("/app.js?v=123"),
            Some(PathBuf::from("app.js"))
        );
    }

    #[test]
    fn percent_encoded_segments_decode() {
        assert_eq!(
            static_candidate("/my%20file.png"),
            Some(PathBuf::from("my file.png"))
        );
    }

    #[test]
    fn traversal_is_rejected() {
        assert_eq!(static_candidate("/../etc/passwd"), None);
        assert_eq!(static_candidate("/foo/../../bar"), None);
        assert_eq!(static_candidate("/."), None);
        assert_eq!(static_candidate("/%2e%2e/secret"), None);
        assert_eq!(static_candidate("/foo%2fbar"), None);
        assert_eq!(static_candidate("/foo%2"), None);
        assert_eq!(static_candidate("/foo%zz"), None);
    }

    #[test]
    fn directory_candidate_accepts_root_and_trailing_slashes() {
        assert_eq!(directory_candidate("/"), Some(PathBuf::new()));
        assert_eq!(directory_candidate("/foo/"), Some(PathBuf::from("foo")));
        assert_eq!(
            directory_candidate("/foo/bar/"),
            Some(PathBuf::from("foo/bar"))
        );
        assert_eq!(directory_candidate("/foo/?x=1"), Some(PathBuf::from("foo")));
    }

    #[test]
    fn directory_candidate_rejects_non_directory_paths() {
        assert_eq!(directory_candidate(""), None);
        assert_eq!(directory_candidate("/foo"), None);
        assert_eq!(directory_candidate("/foo/bar"), None);
    }

    #[test]
    fn directory_candidate_rejects_traversal() {
        assert_eq!(directory_candidate("/../"), None);
        assert_eq!(directory_candidate("/foo/../../bar/"), None);
        assert_eq!(directory_candidate("/%2e%2e/"), None);
        assert_eq!(directory_candidate("/foo%2fbar/"), None);
    }

    #[test]
    fn php_split_finds_first_php_segment() {
        assert_eq!(
            php_split_candidate("/theme/styles.php/moove/123/all"),
            Some((
                PathBuf::from("theme/styles.php"),
                "/moove/123/all".to_owned()
            ))
        );
        assert_eq!(
            php_split_candidate("/lib/javascript.php/1/lib/javascript-static.js"),
            Some((
                PathBuf::from("lib/javascript.php"),
                "/1/lib/javascript-static.js".to_owned()
            ))
        );
        assert_eq!(
            php_split_candidate("/a.php/b.php/c"),
            Some((PathBuf::from("a.php"), "/b.php/c".to_owned()))
        );
    }

    #[test]
    fn php_split_yields_slash_only_path_info_for_trailing_slash() {
        assert_eq!(
            php_split_candidate("/file.php/"),
            Some((PathBuf::from("file.php"), "/".to_owned()))
        );
    }

    #[test]
    fn php_split_preserves_repeated_slashes_in_path_info() {
        assert_eq!(
            php_split_candidate("/file.php/a//b"),
            Some((PathBuf::from("file.php"), "/a//b".to_owned()))
        );
        assert_eq!(
            php_split_candidate("/file.php//"),
            Some((PathBuf::from("file.php"), "//".to_owned()))
        );
        assert_eq!(
            php_split_candidate("//dir//file.php/x"),
            Some((PathBuf::from("dir/file.php"), "/x".to_owned()))
        );
    }

    #[test]
    fn php_split_keeps_trailing_slash_and_decodes() {
        assert_eq!(
            php_split_candidate("/file.php/dir/"),
            Some((PathBuf::from("file.php"), "/dir/".to_owned()))
        );
        assert_eq!(
            php_split_candidate("/file.php/my%20arg?x=1"),
            Some((PathBuf::from("file.php"), "/my arg".to_owned()))
        );
    }

    #[test]
    fn php_split_ignores_plain_and_non_php_paths() {
        assert_eq!(php_split_candidate("/wp-login.php"), None);
        assert_eq!(php_split_candidate("/assets/app.css"), None);
        assert_eq!(php_split_candidate("/foo/bar"), None);
        assert_eq!(php_split_candidate("/"), None);
    }

    #[test]
    fn php_split_rejects_traversal_in_script_half() {
        assert_eq!(php_split_candidate("/../evil.php/x"), None);
        assert_eq!(php_split_candidate("/%2e%2e/evil.php/x"), None);
        assert_eq!(php_split_candidate("/a%2fb.php/x"), None);
    }

    #[test]
    fn hidden_requests_are_detected() {
        let cases: &[(&str, bool)] = &[
            ("/.env", true),
            ("/.git/config", true),
            ("/.git/", true),
            ("/.htpasswd", true),
            ("/a/b/.env", true),
            ("/%2egit/config", true),
            ("/%2Egit/config", true),
            ("/.git%zz", true),
            ("/%2egit%zz", true),
            ("/.hidden/x.php/foo", true),
            ("/.x.php", true),
            ("/.well-known/.secret", true),
            ("/..", true),
            ("/./x", true),
            ("/.well-knownx", true),
            ("/", false),
            ("/app.css", false),
            ("/a.b/c", false),
            ("/assets/", false),
            ("/.well-known/acme-challenge/tok", false),
            ("/%2ewell-known/x", false),
            ("/foo/.well-known/x", false),
            ("/index.php/.env", false),
            ("/x.php/.git/config", false),
            ("/x.php/", false),
            ("/a?b=/.env", false),
            ("", false),
        ];
        for (path, expected) in cases {
            assert_eq!(is_hidden_request(path), *expected, "{path}");
        }
    }

    #[test]
    fn hidden_resolved_paths_are_detected() {
        let cases: &[(&str, &str, &str, bool)] = &[
            ("/r/public/app.css", "/r/public", "/r", false),
            ("/r/public/.env", "/r/public", "/r", true),
            ("/r/.env", "/r/public", "/r", true),
            ("/r/storage/app/public/logo.png", "/r/public", "/r", false),
            ("/r/.git/config", "/r/public", "/r", true),
            ("/r/.dist/index.html", "/r/.dist", "/r", false),
            (
                "/.tmpabc/r/public/x",
                "/.tmpabc/r/public",
                "/.tmpabc/r",
                false,
            ),
            ("/elsewhere/.secret", "/r/public", "/r", true),
            ("/home/.cfg/theme.css", "/r/public", "/r", false),
            (
                "/r/node_modules/.pnpm/somelib@1/node_modules/somelib/dist/lib.js",
                "/r/public",
                "/r",
                false,
            ),
            ("/r/node_modules/x/.env", "/r/public", "/r", true),
            ("/r/.git/node_modules/x/a.js", "/r/public", "/r", true),
            ("/r/node_modules/x/.git/config", "/r/public", "/r", true),
            (
                "/r/node_modules/.cache/babel/x.json",
                "/r/public",
                "/r",
                true,
            ),
            ("/r/node_modules/.bun/x/a.js", "/r/public", "/r", false),
            ("/r/node_modules/.deno/x/a.js", "/r/public", "/r", false),
            ("/r/node_modules/.store/x/a.js", "/r/public", "/r", false),
            ("/r/node_modules/x/.pnpm/a.js", "/r/public", "/r", true),
            ("/r/node_modules/.pnpm", "/r/public", "/r", true),
        ];
        for (resolved, served, allowed, expected) in cases {
            assert_eq!(
                is_hidden_resolved(Path::new(resolved), Path::new(served), Path::new(allowed)),
                *expected,
                "{resolved}"
            );
        }
    }

    #[test]
    fn php_sources_are_flagged() {
        assert!(is_php_source(Path::new("index.php")));
        assert!(is_php_source(Path::new("legacy.PHTML")));
        assert!(!is_php_source(Path::new("favicon.ico")));
        assert!(!is_php_source(Path::new("app.js")));
    }

    #[test]
    fn content_types_cover_common_assets() {
        assert_eq!(
            content_type_for(Path::new("index.html")),
            "text/html; charset=utf-8"
        );
        assert_eq!(
            content_type_for(Path::new("index.htm")),
            "text/html; charset=utf-8"
        );
        assert_eq!(content_type_for(Path::new("favicon.ico")), "image/x-icon");
        assert_eq!(
            content_type_for(Path::new("app.css")),
            "text/css; charset=utf-8"
        );
        assert_eq!(
            content_type_for(Path::new("app.js")),
            "text/javascript; charset=utf-8"
        );
        assert_eq!(content_type_for(Path::new("logo.SVG")), "image/svg+xml");
        assert_eq!(content_type_for(Path::new("font.woff2")), "font/woff2");
        assert_eq!(
            content_type_for(Path::new("data.bin")),
            "application/octet-stream"
        );
        assert_eq!(
            content_type_for(Path::new("noext")),
            "application/octet-stream"
        );
    }
}
