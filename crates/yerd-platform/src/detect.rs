//! Project-signal gathering (I/O) for web-root detection.
//!
//! This is the I/O half of framework detection: it reads a project directory on
//! disk and produces an in-memory [`ProjectSignals`]. The decision - turning
//! signals into a served subpath - is the pure [`yerd_core::detect::detect`].
//!
//! Per the platform crate's "side effects behind traits" rule, gathering is
//! exposed through the [`ProjectSignalSource`] trait so callers can inject a
//! fake in tests; [`FsSignalSource`] is the real filesystem-backed impl.

use std::path::Path;

use yerd_core::detect::{ProjectSignals, ROOT_MARKERS, WEB_DIR_CANDIDATES};

/// A source of [`ProjectSignals`] for a project directory.
///
/// The real impl reads the filesystem ([`FsSignalSource`]); tests can supply a
/// mock that returns canned signals without touching disk.
pub trait ProjectSignalSource {
    /// Gather signals for the project rooted at `project_root`. Best-effort:
    /// implementations must not error - missing/unreadable inputs simply yield
    /// fewer signals.
    fn gather(&self, project_root: &Path) -> ProjectSignals;
}

/// Filesystem-backed [`ProjectSignalSource`].
#[derive(Debug, Default, Clone, Copy)]
pub struct FsSignalSource;

impl ProjectSignalSource for FsSignalSource {
    fn gather(&self, project_root: &Path) -> ProjectSignals {
        gather_project_signals(project_root)
    }
}

/// Probe `project_root` on disk and build its [`ProjectSignals`].
///
/// Best-effort and infallible: a missing or malformed `composer.json`, an
/// unreadable directory, etc. just contribute no signals. Reads are limited to
/// the project root and the immediate candidate web dirs - never recursive.
#[must_use]
pub fn gather_project_signals(project_root: &Path) -> ProjectSignals {
    let mut signals = ProjectSignals::default();

    gather_composer_requires(project_root, &mut signals);
    gather_cargo_dependencies(project_root, &mut signals);
    gather_go_requires(project_root, &mut signals);

    for marker in ROOT_MARKERS {
        if project_root.join(marker).exists() {
            signals.markers.insert((*marker).to_string());
        }
    }

    for cand in WEB_DIR_CANDIDATES {
        if project_root.join(cand).join("index.php").is_file() {
            signals.web_dirs_with_index.insert((*cand).to_string());
        }
    }

    signals
}

/// Collect lowercased composer `require` + `require-dev` package names from
/// `project_root/composer.json` into `signals`. Best-effort: a missing or
/// malformed file contributes nothing.
fn gather_composer_requires(project_root: &Path, signals: &mut ProjectSignals) {
    let Ok(bytes) = std::fs::read(project_root.join("composer.json")) else {
        return;
    };
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return;
    };
    for section in ["require", "require-dev"] {
        let Some(map) = json.get(section).and_then(serde_json::Value::as_object) else {
            continue;
        };
        for key in map.keys() {
            signals.composer_requires.insert(key.to_ascii_lowercase());
        }
    }
}

/// Collect the crate names of `project_root/Cargo.toml`'s `[dependencies]`
/// into `signals` (see [`cargo_dependency_names`]). Best-effort: a missing
/// file contributes nothing.
fn gather_cargo_dependencies(project_root: &Path, signals: &mut ProjectSignals) {
    let Ok(text) = std::fs::read_to_string(project_root.join("Cargo.toml")) else {
        return;
    };
    signals
        .cargo_dependencies
        .extend(cargo_dependency_names(&text));
}

/// The lowercased crate names a `Cargo.toml` lists under `[dependencies]`: a
/// renamed dependency's `package`, otherwise its key. Malformed TOML yields
/// none.
fn cargo_dependency_names(manifest: &str) -> Vec<String> {
    let Ok(table) = manifest.parse::<toml::Table>() else {
        return Vec::new();
    };
    let Some(deps) = table.get("dependencies").and_then(toml::Value::as_table) else {
        return Vec::new();
    };
    deps.iter()
        .map(|(key, spec)| {
            spec.get("package")
                .and_then(toml::Value::as_str)
                .unwrap_or(key)
                .to_ascii_lowercase()
        })
        .collect()
}

/// Collect the module paths `project_root/go.mod` requires into `signals`
/// (see [`go_mod_requires`]). Best-effort: a missing file contributes nothing.
fn gather_go_requires(project_root: &Path, signals: &mut ProjectSignals) {
    let Ok(text) = std::fs::read_to_string(project_root.join("go.mod")) else {
        return;
    };
    signals.go_requires.extend(go_mod_requires(&text));
}

/// The module paths a `go.mod` names in `require` directives, both the
/// single-line form and `require ( ... )` blocks, unquoted and with `//`
/// comments ignored. Every other directive (`replace`, `exclude`, ...) is
/// skipped, and text that isn't a `go.mod` simply yields nothing.
fn go_mod_requires(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_block = false;
    for raw in text.lines() {
        let line = raw.split("//").next().unwrap_or_default().trim();
        if in_block {
            if line.starts_with(')') {
                in_block = false;
            } else if let Some(module) = first_module(line) {
                out.push(module);
            }
            continue;
        }
        let Some(rest) = line.strip_prefix("require") else {
            continue;
        };
        if let Some(inner) = rest.trim_start().strip_prefix('(') {
            in_block = !inner.trim_start().starts_with(')');
        } else if rest.starts_with(char::is_whitespace) {
            if let Some(module) = first_module(rest) {
                out.push(module);
            }
        }
    }
    out
}

/// The first whitespace-separated token of `line`, with surrounding `"` or
/// backtick quotes removed.
fn first_module(line: &str) -> Option<String> {
    let token = line.split_whitespace().next()?;
    let unquoted = ['"', '`']
        .into_iter()
        .find_map(|q| token.strip_prefix(q).and_then(|t| t.strip_suffix(q)))
        .unwrap_or(token);
    (!unquoted.is_empty()).then(|| unquoted.to_owned())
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
    use std::fs;
    use std::path::PathBuf;
    use tempfile::TempDir;
    use yerd_core::detect::detect;

    fn touch(path: PathBuf) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, b"").unwrap();
    }

    #[test]
    fn laravel_fixture_resolves_public() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        touch(root.join("artisan"));
        touch(root.join("public/index.php"));
        fs::write(
            root.join("composer.json"),
            br#"{"require":{"laravel/framework":"^11.0","PHP":">=8.2"}}"#,
        )
        .unwrap();

        let sig = gather_project_signals(root);
        assert!(sig.composer_requires.contains("laravel/framework"));
        assert!(sig.markers.contains("artisan"));
        assert!(sig.web_dirs_with_index.contains("public"));

        let d = detect(&sig);
        assert_eq!(d.subpath, PathBuf::from("public"));
        assert!(d.resolved);
    }

    #[test]
    fn cargo_dependency_names_table() {
        let cases: &[(&str, &str, &[&str])] = &[
            (
                "inline table dependency",
                "[package]\nname = \"app\"\n\n[dependencies]\nlaravel-rust = { version = \"0.1\" }\nSerde = \"1\"\n",
                &["laravel-rust", "serde"],
            ),
            (
                "dotted dependency table",
                "[dependencies.laravel-rust]\nversion = \"0.1\"\n",
                &["laravel-rust"],
            ),
            (
                "renamed dependency uses its package",
                "[dependencies]\nlaravel_rust = { package = \"laravel-rust\", version = \"0.1\" }\n",
                &["laravel-rust"],
            ),
            (
                "renamed dotted dependency",
                "[dependencies.framework]\npackage = \"Laravel-Rust\"\nversion = \"0.1\"\n",
                &["laravel-rust"],
            ),
            ("malformed file", "[dependencies\nlaravel-rust = ", &[]),
            (
                "dev dependency only",
                "[dev-dependencies]\nlaravel-rust = \"0.1\"\n",
                &[],
            ),
        ];
        for (name, manifest, want) in cases {
            let mut got = cargo_dependency_names(manifest);
            got.sort();
            assert_eq!(got, *want, "{name}");
        }
    }

    const SKELETON_GO_MOD: &str = "module app\n\ngo 1.27\n\nignore ./node_modules\n\nrequire go.laravel.com v0.1.1\n\nrequire (\n\tgithub.com/air-verse/air v1.67.4 // indirect\n\tgithub.com/jackc/pgx/v5 v5.7.1 // indirect\n)\n";

    #[test]
    fn go_mod_requires_table() {
        let cases: &[(&str, &str, &[&str])] = &[
            (
                "skeleton",
                SKELETON_GO_MOD,
                &[
                    "github.com/air-verse/air",
                    "github.com/jackc/pgx/v5",
                    "go.laravel.com",
                ],
            ),
            (
                "block form",
                "module app\n\nrequire (\n\tgo.laravel.com v0.1.1\n\tgithub.com/x/y v1.0.0\n)\n",
                &["github.com/x/y", "go.laravel.com"],
            ),
            (
                "quoted single line",
                "require \"go.laravel.com\" v0.1.1\n",
                &["go.laravel.com"],
            ),
            (
                "quoted inside a block",
                "require (\n\t\"go.laravel.com\" v0.1.1\n)\n",
                &["go.laravel.com"],
            ),
            (
                "commented-out require",
                "module app\n// require go.laravel.com v0.1.1\n",
                &[],
            ),
            (
                "replace only",
                "module app\n\nreplace go.laravel.com => ../fw\n",
                &[],
            ),
            (
                "replace block is not a require block",
                "replace (\n\tgo.laravel.com => ../fw\n)\nrequire github.com/x/y v1.0.0\n",
                &["github.com/x/y"],
            ),
            ("empty block", "require ()\nrequire a.b/c v1\n", &["a.b/c"]),
            ("malformed", "{{ not a go.mod ))\nrequirement x\n", &[]),
            ("empty", "", &[]),
        ];
        for (name, text, want) in cases {
            let mut got = go_mod_requires(text);
            got.sort();
            assert_eq!(got, *want, "{name}");
        }
    }

    #[test]
    fn go_requires_are_read_from_go_mod() {
        let dir = TempDir::new().unwrap();
        assert!(gather_project_signals(dir.path()).go_requires.is_empty());
        fs::write(dir.path().join("go.mod"), SKELETON_GO_MOD).unwrap();
        let sig = gather_project_signals(dir.path());
        assert!(sig.go_requires.contains("go.laravel.com"));
        assert_eq!(
            yerd_core::detect::detect_framework(&sig),
            Some(yerd_core::detect::SiteFramework::LaravelGo)
        );
    }

    #[test]
    fn cargo_dependencies_are_read_from_the_manifest() {
        let dir = TempDir::new().unwrap();
        assert!(gather_project_signals(dir.path())
            .cargo_dependencies
            .is_empty());
        fs::write(
            dir.path().join("Cargo.toml"),
            "[dependencies]\nlaravel-rust = \"0.1\"\n",
        )
        .unwrap();
        assert!(gather_project_signals(dir.path())
            .cargo_dependencies
            .contains("laravel-rust"));
    }

    #[test]
    fn composer_require_keys_are_lowercased() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("composer.json"),
            br#"{"require-dev":{"PHPUnit/PHPUnit":"^11"}}"#,
        )
        .unwrap();
        let sig = gather_project_signals(dir.path());
        assert!(sig.composer_requires.contains("phpunit/phpunit"));
    }

    #[test]
    fn wordpress_fixture_resolves_root() {
        let dir = TempDir::new().unwrap();
        touch(dir.path().join("wp-config.php"));
        touch(dir.path().join("index.php"));
        let d = detect(&gather_project_signals(dir.path()));
        assert_eq!(d.subpath, PathBuf::from(""));
        assert!(d.resolved);
    }

    #[test]
    fn plain_php_fixture_resolves_root() {
        let dir = TempDir::new().unwrap();
        touch(dir.path().join("index.php"));
        let d = detect(&gather_project_signals(dir.path()));
        assert_eq!(d.subpath, PathBuf::from(""));
        assert!(d.resolved);
    }

    #[test]
    fn empty_dir_is_unresolved() {
        let dir = TempDir::new().unwrap();
        let d = detect(&gather_project_signals(dir.path()));
        assert!(!d.resolved);
    }

    #[test]
    fn malformed_composer_json_is_ignored() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("composer.json"), b"{ not valid json").unwrap();
        touch(dir.path().join("public/index.php"));
        let sig = gather_project_signals(dir.path());
        assert!(sig.composer_requires.is_empty());
        assert_eq!(detect(&sig).subpath, PathBuf::from("public"));
    }

    #[test]
    fn missing_project_dir_yields_empty_signals() {
        let sig = gather_project_signals(Path::new("/nonexistent/yerd/path/xyz"));
        assert_eq!(sig, ProjectSignals::default());
    }

    #[test]
    fn fs_source_trait_matches_free_fn() {
        let dir = TempDir::new().unwrap();
        touch(dir.path().join("public/index.php"));
        assert_eq!(
            FsSignalSource.gather(dir.path()),
            gather_project_signals(dir.path())
        );
    }
}
