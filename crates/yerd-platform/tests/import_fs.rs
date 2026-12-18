//! `FsImportFs` against a temp directory: containment, caps and links.

#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::os::unix::fs::symlink;
use std::path::PathBuf;

use yerd_platform::{EntryKind, FsImportFs, ImportFs, ReadOutcome};

fn setup() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let base = std::fs::canonicalize(tmp.path()).unwrap();
    let root = base.join("root");
    let outside = base.join("outside");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    (tmp, root, outside)
}

#[test]
fn escaping_symlink_is_refused_and_in_root_symlink_is_read() {
    let (_tmp, root, outside) = setup();
    std::fs::write(outside.join("secret"), b"nope").unwrap();
    std::fs::write(root.join("real.yml"), b"php: 8.3").unwrap();
    symlink(outside.join("secret"), root.join("escape.yml")).unwrap();
    symlink(root.join("real.yml"), root.join("alias.yml")).unwrap();
    let fs = FsImportFs::with_home(root.clone());
    assert_eq!(
        fs.read_capped(&root, &root.join("escape.yml"), 1024),
        ReadOutcome::Refused
    );
    assert_eq!(
        fs.read_head(&root, &root.join("escape.yml"), 1024),
        ReadOutcome::Refused
    );
    assert_eq!(
        fs.read_capped(&root, &root.join("alias.yml"), 1024),
        ReadOutcome::Bytes(b"php: 8.3".to_vec())
    );
    assert_eq!(
        fs.read_capped(&root, &root.join("absent"), 1024),
        ReadOutcome::Missing
    );
    assert_eq!(fs.read_capped(&root, &root, 1024), ReadOutcome::Refused);
}

#[test]
fn oversize_file_is_too_large_but_head_reads_the_start() {
    let (_tmp, root, _outside) = setup();
    std::fs::write(root.join("big"), vec![b'x'; 100]).unwrap();
    let fs = FsImportFs::with_home(root.clone());
    assert_eq!(
        fs.read_capped(&root, &root.join("big"), 99),
        ReadOutcome::TooLarge
    );
    assert_eq!(
        fs.read_head(&root, &root.join("big"), 10),
        ReadOutcome::Bytes(vec![b'x'; 10])
    );
    assert_eq!(
        fs.read_capped(&root, &root.join("big"), 100),
        ReadOutcome::Bytes(vec![b'x'; 100])
    );
}

#[test]
fn links_listing_and_home() {
    let (_tmp, root, outside) = setup();
    let sites = root.join("Sites");
    std::fs::create_dir_all(&sites).unwrap();
    symlink(&outside, sites.join("app")).unwrap();
    symlink(root.join("missing"), sites.join("dangling")).unwrap();
    std::fs::write(sites.join("file"), b"").unwrap();
    std::fs::create_dir(sites.join("dir")).unwrap();
    let fs = FsImportFs::with_home(root.clone());
    assert_eq!(
        fs.resolve_dir_link(&sites.join("app")),
        Some(outside.clone())
    );
    assert_eq!(fs.resolve_dir_link(&sites.join("dangling")), None);
    assert_eq!(fs.resolve_dir_link(&sites.join("dir")), None);
    let mut entries = fs.list_dir(&sites, 100);
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    let kinds: Vec<(&str, EntryKind)> = entries.iter().map(|e| (e.name.as_str(), e.kind)).collect();
    assert_eq!(
        kinds,
        vec![
            ("app", EntryKind::Symlink),
            ("dangling", EntryKind::Symlink),
            ("dir", EntryKind::Dir),
            ("file", EntryKind::File),
        ]
    );
    assert_eq!(fs.list_dir(&sites, 2).len(), 2);
    assert_eq!(fs.home(), Some(root.clone()));
    assert_eq!(fs.env("HOME"), None);
    assert_eq!(fs.env("PATH"), None);
}

#[test]
fn a_fifo_in_the_root_is_refused_without_blocking() {
    let (_tmp, root, _outside) = setup();
    nix::unistd::mkfifo(&root.join("pipe"), nix::sys::stat::Mode::S_IRWXU).unwrap();
    let fs = FsImportFs::with_home(root.clone());
    assert_eq!(
        fs.read_capped(&root, &root.join("pipe"), 1024),
        ReadOutcome::Refused
    );
    assert_eq!(
        fs.read_head(&root, &root.join("pipe"), 1024),
        ReadOutcome::Refused
    );
}

#[test]
fn a_symlinked_ancestor_leaving_the_root_is_refused() {
    let (_tmp, root, outside) = setup();
    std::fs::write(outside.join("herd.yml"), b"php: 8.1").unwrap();
    std::fs::create_dir(root.join("inner")).unwrap();
    std::fs::write(root.join("inner/herd.yml"), b"php: 8.3").unwrap();
    symlink(&outside, root.join("project")).unwrap();
    symlink(root.join("inner"), root.join("alias")).unwrap();
    let fs = FsImportFs::with_home(root.clone());
    assert_eq!(
        fs.read_capped(&root, &root.join("project/herd.yml"), 1024),
        ReadOutcome::Refused
    );
    assert_eq!(
        fs.read_capped(&root, &root.join("alias/herd.yml"), 1024),
        ReadOutcome::Bytes(b"php: 8.3".to_vec())
    );
    assert_eq!(
        fs.read_capped(&root, &root.join("inner/herd.yml"), 1024),
        ReadOutcome::Bytes(b"php: 8.3".to_vec())
    );
}

#[cfg(target_os = "macos")]
#[test]
fn a_file_hard_linked_from_outside_is_still_read() {
    let (_tmp, root, outside) = setup();
    std::fs::write(outside.join("herd.yml"), b"php: 8.3").unwrap();
    let held = std::fs::File::open(outside.join("herd.yml")).unwrap();
    std::fs::hard_link(outside.join("herd.yml"), root.join("herd.yml")).unwrap();
    let fs = FsImportFs::with_home(root.clone());
    for _ in 0..5 {
        std::fs::metadata(outside.join("herd.yml")).unwrap();
        assert_eq!(
            fs.read_capped(&root, &root.join("herd.yml"), 1024),
            ReadOutcome::Bytes(b"php: 8.3".to_vec())
        );
    }
    drop(held);
}
