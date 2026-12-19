//! Paths that Insights never records because they belong to developer tooling
//! rather than the app, currently Laravel Boost's `/_boost` routes.
//!
//! The match is on the raw, case-sensitive URL path with no percent-decoding:
//! `/_boost` itself or anything under `/_boost/`. See [`is_insights_ignored`].

const BOOST_PREFIX: &str = "/_boost";

/// Whether Insights should skip recording a request for `url_path`.
///
/// True for `/_boost` and any path under `/_boost/`. Look-alikes such as
/// `/_boosted` or `/api/_boost` are still recorded. The request itself is
/// served normally either way.
#[must_use]
pub fn is_insights_ignored(url_path: &str) -> bool {
    url_path
        .strip_prefix(BOOST_PREFIX)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boost_paths_are_ignored() {
        let cases: &[(&str, bool)] = &[
            ("/_boost", true),
            ("/_boost/", true),
            ("/_boost/browser-logs", true),
            ("/_boost/a/b", true),
            ("/_boosted", false),
            ("/_boost.json", false),
            ("/_BOOST/x", false),
            ("/_Boost", false),
            ("/%5Fboost/x", false),
            ("/api/_boost", false),
            ("/api/_boost/x", false),
            ("//_boost/x", false),
            ("/", false),
            ("", false),
            ("/admin/login", false),
        ];
        for (path, expected) in cases {
            assert_eq!(is_insights_ignored(path), *expected, "{path}");
        }
    }
}
