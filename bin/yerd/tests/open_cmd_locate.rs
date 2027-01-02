//! `yerd edit`/`yerd term` site lookup against real directories: the current
//! directory and the site roots are canonicalized on the filesystem, so a
//! path reached through a symlink still finds its site.

#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::path::Path;

use yerd::open_cmd::locate;
use yerd_core::{PhpVersion, Site};
use yerd_ipc::SiteEntry;

fn site_entry(name: &str, root: &Path) -> SiteEntry {
    SiteEntry {
        php_pinned: false,
        site: Site::linked(name, root.to_path_buf(), PhpVersion::new(8, 3)).unwrap(),
        is_wordpress: false,
        primary_domain: None,
        domains: Vec::new(),
        apex_shadowed_by: None,
        uses_front_controller: false,
        is_laravel: false,
        favourite: false,
        framework: None,
        added_at: None,
        lan_port: None,
        worktree: None,
    }
}

#[test]
fn locate_canonicalizes_the_directory_and_the_site_roots() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("blog");
    std::fs::create_dir_all(root.join("routes")).unwrap();
    std::fs::create_dir_all(tmp.path().join("elsewhere")).unwrap();
    let link = tmp.path().join("link");
    std::os::unix::fs::symlink(&root, &link).unwrap();
    let sites = vec![site_entry("blog", &root)];

    let (name, dir) = locate(&sites, None, Some(&link.join("routes"))).unwrap();
    assert_eq!((name.as_str(), dir), ("blog", root));

    let outside = locate(&sites, None, Some(&tmp.path().join("elsewhere"))).unwrap_err();
    assert_eq!(outside.code, 2);
}
