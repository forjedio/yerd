//! Render and parse round-trip of a `.yerd.toml`, pinned to exact bytes.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use yerd_config::{LocalFile, ProjectFile};

const EXAMPLE: &str = r#"# Yerd project file. Commit it, then teammates run `yerd init`.
# Reference: https://yerd.app/reference/project-file

name = "acme"
php = "8.4"
secure = true
node = "22"
domains = ["*.acme", "admin.acme"]
extensions = ["imagick", "redis"]

[headers]
Access-Control-Allow-Origin = "*"

[proxy_rules]
"/app" = "http://127.0.0.1:3000"

[services]
mysql = "8.4"
redis = "*"

[worktrees]
include = ["auth.json", "storage/keys"]

[worktrees.env]
SESSION_DOMAIN = ".{{domain}}"
"#;

#[test]
fn example_renders_byte_for_byte() {
    let file = ProjectFile::from_toml(EXAMPLE).unwrap();
    assert_eq!(file.to_toml(), EXAMPLE);
}

#[test]
fn render_parse_round_trip_is_stable() {
    let inputs = [
        EXAMPLE,
        "",
        "secure = false",
        "php = \"8.3\"\n[services]\npostgres = \"17\"",
        "[headers]\nX-B = \"2\"\nx-a = \"1\"",
        "[worktrees.env]\nA = \"x y\"\n[[processes]]\nname = \"vite\"\ncommand = \"vite\"",
        "[proxy_rules]\n\"/ws\" = \"https://[::1]:6001\"\n\"/\" = \"http://localhost\"",
    ];
    for input in inputs {
        let file = ProjectFile::from_toml(input).unwrap();
        let rendered = file.to_toml();
        let reparsed = ProjectFile::from_toml(&rendered).unwrap();
        assert_eq!(reparsed, file, "{input:?}");
        assert_eq!(reparsed.to_toml(), rendered, "{input:?}");
    }
}

#[test]
fn headers_render_sorted_ignoring_case() {
    let file = ProjectFile::from_toml("[headers]\nX-B = \"2\"\nx-a = \"1\"").unwrap();
    assert!(file
        .to_toml()
        .ends_with("[headers]\nx-a = \"1\"\nX-B = \"2\"\n"));
}

const LOCAL_EXAMPLE: &str = r#"# Yerd local overrides for this machine. Add .yerd.local.toml to .gitignore; do not commit it.
# These win over .yerd.toml. Reference: https://yerd.app/reference/project-file#local-overrides

db_isolated = true

secure = false
node = "20"
domains = ["api.acme"]
idle_timeout = 60

[headers]
X-Debug = "1"

[proxy_rules]
"/app" = "http://127.0.0.1:4000"

[removed]
php = true
domains = ["admin.acme"]
headers = ["X-Frame-Options"]
proxy_rules = ["/ws"]
"#;

#[test]
fn local_example_renders_byte_for_byte() {
    let file = LocalFile::from_toml(LOCAL_EXAMPLE).unwrap();
    assert_eq!(file.to_toml(), LOCAL_EXAMPLE);
}

#[test]
fn local_removed_keys_render_in_a_fixed_order() {
    let file = LocalFile::from_toml(
        "[removed]\nproxy_rules = [\"/ws\"]\nheaders = [\"X-A\"]\nidle_timeout = true\n\
         domains = [\"admin.acme\"]\nnode = true\nphp = true",
    )
    .unwrap();
    assert!(file.to_toml().ends_with(
        "\n\n[removed]\nphp = true\nnode = true\ndomains = [\"admin.acme\"]\n\
         idle_timeout = true\nheaders = [\"X-A\"]\nproxy_rules = [\"/ws\"]\n"
    ));
}

#[test]
fn local_render_parse_round_trip_is_stable() {
    let inputs = [
        LOCAL_EXAMPLE,
        "",
        "php = \"8.3\"",
        "db_isolated = true",
        "db_isolated = false",
        "[removed]\nnode = true",
        "[removed]\nidle_timeout = true",
        "[headers]\nX-B = \"2\"\nx-a = \"1\"\n[removed]\nheaders = [\"X-D\", \"x-c\"]",
    ];
    for input in inputs {
        let file = LocalFile::from_toml(input).unwrap();
        let rendered = file.to_toml();
        let reparsed = LocalFile::from_toml(&rendered).unwrap();
        assert_eq!(reparsed, file, "{input:?}");
        assert_eq!(reparsed.to_toml(), rendered, "{input:?}");
    }
}
