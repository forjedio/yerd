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

/// Why `name` can't be a new Laravel Go app, or `None` when it can; see
/// [`crate::laravel_app::app_name_error`].
#[must_use]
pub fn app_name_error(name: &str) -> Option<String> {
    crate::laravel_app::app_name_error(crate::laravel_app::AppFramework::Go, name)
}

/// The starter's database driver package, imported by [`APP_FILE`].
const POSTGRES_IMPORT: &str = "\"go.laravel.com/db/postgres\"";

/// The starter's driver value in the `Drivers:` option of [`APP_FILE`].
const POSTGRES_DRIVER: &str = "postgres.Driver";

/// `app_go` (the contents of [`APP_FILE`]) switched from the starter's
/// `PostgreSQL` driver to `driver` (`sqlite`, `mysql` or `postgres`), the switch
/// the framework's installation guide prescribes: the `go.laravel.com/db/postgres`
/// import becomes `go.laravel.com/db/<driver>` and `postgres.Driver` in the
/// `Drivers:` option becomes `<driver>.Driver`. `go mod tidy` must run
/// afterwards, since `go.sum` only lists the `PostgreSQL` driver's modules.
///
/// Only the first import line that is exactly the quoted package and the first
/// uncommented `Drivers:` line naming `postgres.Driver` change; every other byte,
/// line endings included, is kept. `"postgres"` returns the input unchanged.
/// `None` when either line is missing (an aliased import, a changed starter or
/// a file already switched), so the caller fails loudly.
#[must_use]
pub fn set_database_driver(app_go: &str, driver: &str) -> Option<String> {
    if driver == "postgres" {
        return Some(app_go.to_owned());
    }
    let import = format!("\"go.laravel.com/db/{driver}\"");
    let value = format!("{driver}.Driver");
    let mut out = String::with_capacity(app_go.len() + 8);
    let (mut imported, mut listed) = (false, false);
    for line in app_go.split_inclusive('\n') {
        let code = line.trim();
        if !imported && code == POSTGRES_IMPORT {
            out.push_str(&line.replacen(POSTGRES_IMPORT, &import, 1));
            imported = true;
        } else if !listed
            && !code.starts_with("//")
            && code.contains("Drivers:")
            && code.contains(POSTGRES_DRIVER)
        {
            out.push_str(&line.replacen(POSTGRES_DRIVER, &value, 1));
            listed = true;
        } else {
            out.push_str(line);
        }
    }
    (imported && listed).then_some(out)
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

    #[test]
    fn app_name_error_table() {
        let cases = [
            ("blog", true),
            ("my-app2", true),
            ("3d", false),
            ("my_app", false),
        ];
        for (name, ok) in cases {
            assert_eq!(app_name_error(name).is_none(), ok, "{name}");
        }
        assert!(app_name_error("3d")
            .is_some_and(|e| e.starts_with("Laravel Go app names must start with a letter")));
    }

    /// `bootstrap/app.go` from the `laravel/go` starter, as `laravel new --go`
    /// writes it.
    const STARTER_APP_GO: &str = r#"package bootstrap

import (
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/postgres"
	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"app/commands"
	"app/database/migrations"
	"app/database/schema"
	"app/database/seeders"
	"app/jobs"
	"app/listeners"
	"app/models"
	"app/resources"
	"app/routes"
	"app/services"
)

func Options() laravel.Options {
	return laravel.Options{
		Routes: laravel.Routes{
			Web:      routes.Web,
			API:      routes.API,
			Channels: routes.Channels,
			Health:   "/up",
		},
		Middleware: func(m *laravel.Middleware, cfg *config.Config) {
			m.Web.Append(auth.Session[models.User]{})

			m.Web.Append(inertia.Middleware{
				Share:     share,
				ErrorPage: "Error",
			})
		},
		Views: resources.Views,

		Drivers:    []db.Driver{postgres.Driver},
		Migrations: migrations.All,
		Schema:     schema.Dumps,
		Seeders:    seeders.All,

		Commands:  commands.All,
		Schedule:  commands.Schedule,
		Listeners: listeners.All,
		Jobs:      jobs.All,

		Services: laravel.BuildServices(services.New),
	}
}

func share(r *web.Request) (inertia.Props, error) {
	return inertia.Props{
		"name":   config.From(r).App.Name,
		"status": r.Session().Get("status"),
	}, nil
}
"#;

    #[test]
    fn set_database_driver_swaps_import_and_driver_only() {
        for driver in ["sqlite", "mysql"] {
            let want = STARTER_APP_GO
                .replace(
                    "\t\"go.laravel.com/db/postgres\"\n",
                    &format!("\t\"go.laravel.com/db/{driver}\"\n"),
                )
                .replace(
                    "[]db.Driver{postgres.Driver}",
                    &format!("[]db.Driver{{{driver}.Driver}}"),
                );
            assert_eq!(
                set_database_driver(STARTER_APP_GO, driver).as_deref(),
                Some(want.as_str()),
                "{driver}"
            );
        }
        assert_eq!(
            set_database_driver(STARTER_APP_GO, "postgres").as_deref(),
            Some(STARTER_APP_GO)
        );
    }

    #[test]
    fn set_database_driver_refuses_an_unexpected_file() {
        let cases = [
            (
                "no import",
                STARTER_APP_GO.replace("\t\"go.laravel.com/db/postgres\"\n", ""),
            ),
            (
                "no Drivers line",
                STARTER_APP_GO.replace("\t\tDrivers:    []db.Driver{postgres.Driver},\n", ""),
            ),
            (
                "aliased import",
                STARTER_APP_GO.replace(
                    "\t\"go.laravel.com/db/postgres\"",
                    "\tpg \"go.laravel.com/db/postgres\"",
                ),
            ),
            (
                "already switched",
                set_database_driver(STARTER_APP_GO, "sqlite").unwrap(),
            ),
        ];
        for (label, app_go) in cases {
            assert_eq!(set_database_driver(&app_go, "mysql"), None, "{label}");
        }
    }

    #[test]
    fn set_database_driver_skips_commented_lines_and_keeps_crlf() {
        let commented = STARTER_APP_GO.replace(
            "\t\tViews: resources.Views,\n",
            "\t\t// Drivers: []db.Driver{postgres.Driver},\n\t\tViews: resources.Views,\n",
        );
        let got = set_database_driver(&commented, "sqlite").unwrap();
        assert!(
            got.contains("// Drivers: []db.Driver{postgres.Driver},"),
            "{got}"
        );
        assert!(
            got.contains("Drivers:    []db.Driver{sqlite.Driver},"),
            "{got}"
        );
        let commented_import = STARTER_APP_GO.replace(
            "\t\"go.laravel.com/db/postgres\"\n",
            "\t// \"go.laravel.com/db/postgres\"\n\t\"go.laravel.com/db/postgres\"\n",
        );
        let got = set_database_driver(&commented_import, "sqlite").unwrap();
        assert!(
            got.contains("\t// \"go.laravel.com/db/postgres\"\n\t\"go.laravel.com/db/sqlite\"\n"),
            "{got}"
        );

        let crlf = STARTER_APP_GO.replace('\n', "\r\n");
        let got = set_database_driver(&crlf, "mysql").unwrap();
        assert_eq!(got.matches("\r\n").count(), crlf.matches("\r\n").count());
        assert!(got.contains("\t\"go.laravel.com/db/mysql\"\r\n"), "{got}");
        assert!(got.contains("{mysql.Driver},\r\n"), "{got}");
    }
}
