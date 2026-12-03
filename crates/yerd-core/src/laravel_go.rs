//! Pure facts about Laravel Go sites.
//!
//! A Laravel Go project (a root `go.mod` requiring [`MODULE`]) is served by its
//! own HTTP server on a loopback port, never by PHP, exactly like Laravel Rust:
//! the port pool, server command and managed process live in
//! [`crate::laravel_app`]. This module holds only what is Go-specific: the
//! detection marker and the `m.Proxies` scan of `bootstrap/app.go`.
//!
//! `GOTOOLCHAIN`: Yerd neither sets nor overrides it for the managed process,
//! so a Go 1.27 or newer can still fetch a newer toolchain a `go.mod` asks for.
//! The daemon's Go check (`tools::go` in `yerdd`) probes the local toolchain
//! with `GOTOOLCHAIN=local` and blocks the managed server below 1.27 rather
//! than relying on an auto-switch: packagers may default `GOTOOLCHAIN` to
//! `local`, and switching needs network access and a checksum database. The
//! probe runs in the site root so a version-manager shim picks the project's
//! pinned Go, as it will for the server.

/// The module whose presence in a `go.mod` `require` marks a Laravel Go site.
pub const MODULE: &str = "go.laravel.com";

/// Whether `module` is the Laravel Go framework module: [`MODULE`] itself or a
/// major-version path such as `go.laravel.com/v2`. Sub-packages such as
/// `go.laravel.com/inertia` don't count.
#[must_use]
pub fn is_framework_module(module: &str) -> bool {
    match module.strip_prefix(MODULE) {
        Some("") => true,
        Some(rest) => rest
            .strip_prefix("/v")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())),
        None => false,
    }
}

/// The file, relative to the site root, where the app's middleware is set up.
pub const APP_FILE: &str = "bootstrap/app.go";

/// The line that tells a Laravel Go app to trust Yerd's proxy headers, placed
/// inside the `Middleware` func of [`APP_FILE`].
pub const TRUST_PROXIES_SNIPPET: &str = r#"m.Proxies = []string{"127.0.0.1", "::1"}"#;

/// Whether `app_go` (the contents of [`APP_FILE`]) assigns a `.Proxies` field
/// outside a `//` line comment or a `/* */` block comment. A comparison such
/// as `m.Proxies == nil` does not count.
#[must_use]
pub fn proxies_configured(app_go: &str) -> bool {
    let source = crate::laravel_app::strip_comments(app_go);
    source.match_indices(".Proxies").any(|(at, needle)| {
        let rest = source
            .get(at + needle.len()..)
            .unwrap_or_default()
            .trim_start();
        rest.starts_with('=') && !rest.starts_with("==")
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn is_framework_module_table() {
        let cases = [
            ("go.laravel.com", true),
            ("go.laravel.com/v2", true),
            ("go.laravel.com/v12", true),
            ("go.laravel.com/inertia", false),
            ("go.laravel.com/v2/inertia", false),
            ("go.laravel.com/v", false),
            ("go.laravel.com/vx", false),
            ("go.laravel.community", false),
            ("github.com/x/y", false),
        ];
        for (module, want) in cases {
            assert_eq!(is_framework_module(module), want, "{module}");
        }
    }

    #[test]
    fn proxies_configured_ignores_a_glob_in_a_string() {
        let src =
            "m.ValidateCsrf(laravel.Except(\"stripe/*\"))\nm.Proxies = []string{\"127.0.0.1\"}\n";
        assert!(proxies_configured(src));
    }

    const SKELETON_APP_GO: &str = "package bootstrap\n\nimport (\n\t\"app/config\"\n\n\tlaravel \"go.laravel.com\"\n)\n\nfunc App() *laravel.App {\n\treturn laravel.New(laravel.Options{\n\t\tMiddleware: func(m *laravel.Middleware, cfg *config.Config) {\n\t\t\tm.Web(middleware.EncryptCookies)\n\t\t},\n\t})\n}\n";

    #[test]
    fn proxies_configured_table() {
        let with_snippet = SKELETON_APP_GO.replace(
            "\t\t\tm.Web(",
            &format!("\t\t\t{TRUST_PROXIES_SNIPPET}\n\t\t\tm.Web("),
        );
        let line_commented = SKELETON_APP_GO.replace(
            "\t\t\tm.Web(",
            &format!("\t\t\t// {TRUST_PROXIES_SNIPPET}\n\t\t\tm.Web("),
        );
        let block_commented = SKELETON_APP_GO.replace(
            "\t\t\tm.Web(",
            &format!("\t\t\t/* {TRUST_PROXIES_SNIPPET} */\n\t\t\tm.Web("),
        );
        let cases: &[(&str, &str, bool)] = &[
            ("skeleton", SKELETON_APP_GO, false),
            ("snippet inside the middleware func", &with_snippet, true),
            ("commented out with //", &line_commented, false),
            ("commented out with /* */", &block_commented, false),
            ("comparison", "if m.Proxies == nil {}\n", false),
            (
                "append assignment",
                "m.Proxies = append(m.Proxies, \"127.0.0.1\")\n",
                true,
            ),
            ("unrelated identifier", "myProxies := 1\n", false),
            ("no space before =", "m.Proxies= nil\n", true),
            ("empty", "", false),
        ];
        for (name, src, want) in cases {
            assert_eq!(proxies_configured(src), *want, "{name}");
        }
    }

    #[test]
    fn snippet_lists_both_loopbacks() {
        assert_eq!(
            TRUST_PROXIES_SNIPPET,
            "m.Proxies = []string{\"127.0.0.1\", \"::1\"}"
        );
    }
}
