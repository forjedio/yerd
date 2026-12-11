//! Archive extraction containment (issue #304): every scenario unpacks a crafted
//! `.tar.gz` into a real temp dir and checks nothing lands outside it.

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::path::{Path, PathBuf};

use yerd_services::ServiceError;
use yerdd::service_install::extract_tar_gz;

enum Member<'a> {
    File(&'a str, &'a [u8]),
    Dir(&'a str),
    Symlink(&'a str, &'a str),
    Hardlink(&'a str, &'a str),
}

fn tar_gz_members(members: &[Member<'_>]) -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    for member in members {
        let mut header = tar::Header::new_gnu();
        let (path, kind, link, body): (&str, tar::EntryType, Option<&str>, &[u8]) = match member {
            Member::File(p, b) => (p, tar::EntryType::Regular, None, b),
            Member::Dir(p) => (p, tar::EntryType::Directory, None, b""),
            Member::Symlink(p, t) => (p, tar::EntryType::Symlink, Some(t), b""),
            Member::Hardlink(p, t) => (p, tar::EntryType::Link, Some(t), b""),
        };
        header.set_path(path).unwrap();
        header.set_entry_type(kind);
        if let Some(link) = link {
            header.set_link_name(link).unwrap();
        }
        header.set_size(body.len() as u64);
        header.set_mode(if kind.is_dir() { 0o755 } else { 0o644 });
        header.set_cksum();
        builder.append(&header, body).unwrap();
    }
    let tar = builder.into_inner().unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    std::io::Write::write_all(&mut gz, &tar).unwrap();
    gz.finish().unwrap()
}

fn nested_dest(tmp: &Path) -> PathBuf {
    let dest = tmp.join("a/b/c/dest");
    std::fs::create_dir_all(&dest).unwrap();
    dest
}

#[allow(clippy::unnecessary_wraps)]
fn identity(p: &Path) -> Option<PathBuf> {
    Some(p.to_path_buf())
}

fn assert_unsafe(result: &Result<(), ServiceError>, needle: &str) {
    assert!(
        matches!(result, Err(ServiceError::Extract { detail, .. }) if detail.contains(needle)),
        "{result:?}"
    );
}

#[cfg(unix)]
#[test]
fn extract_tar_gz_refuses_the_issue_304_symlink_escape() {
    let tmp = tempfile::tempdir().unwrap();
    let dest = nested_dest(tmp.path());
    let bytes = tar_gz_members(&[
        Member::Symlink("root/bin/x", "../../../../.."),
        Member::File("root/bin/x/marker.txt", b"pwned"),
    ]);

    let result = extract_tar_gz(bytes.as_slice(), &dest, "a.tgz", &identity);

    assert_unsafe(&result, "unsafe");
    assert!(dest.join("root/bin/x").symlink_metadata().is_err());
    assert!(!tmp.path().join("a/marker.txt").exists());
}

#[cfg(unix)]
#[test]
fn extract_tar_gz_from_a_file_reader_keeps_containment() {
    let tmp = tempfile::tempdir().unwrap();
    let dest = nested_dest(tmp.path());
    let archive = tmp.path().join("escape.tar.gz");
    std::fs::write(
        &archive,
        tar_gz_members(&[
            Member::Symlink("root/bin/x", "../../../../.."),
            Member::File("root/bin/x/marker.txt", b"pwned"),
        ]),
    )
    .unwrap();

    let file = std::fs::File::open(&archive).unwrap();
    let result = extract_tar_gz(file, &dest, "a.tgz", &identity);

    assert_unsafe(&result, "unsafe");
    assert!(dest.join("root/bin/x").symlink_metadata().is_err());
    assert!(!tmp.path().join("a/marker.txt").exists());
}

#[cfg(unix)]
#[test]
fn extract_tar_gz_refuses_an_absolute_symlink_target() {
    let tmp = tempfile::tempdir().unwrap();
    let dest = nested_dest(tmp.path());
    let bytes = tar_gz_members(&[Member::Symlink("root/lib/l", "/etc/hosts")]);

    let result = extract_tar_gz(bytes.as_slice(), &dest, "a.tgz", &identity);

    assert_unsafe(&result, "leaves the archive");
    assert!(dest.join("root/lib/l").symlink_metadata().is_err());
}

#[cfg(unix)]
#[test]
fn extract_tar_gz_refuses_writing_through_an_in_tree_symlink() {
    let tmp = tempfile::tempdir().unwrap();
    let dest = nested_dest(tmp.path());
    let bytes = tar_gz_members(&[
        Member::File("root/bin/keep", b"k"),
        Member::Symlink("root/lnk", "bin"),
        Member::File("root/lnk/f", b"f"),
    ]);

    let result = extract_tar_gz(bytes.as_slice(), &dest, "a.tgz", &identity);

    assert_unsafe(&result, "written through a symlink");
    assert!(!dest.join("root/bin/f").exists());
}

#[cfg(unix)]
#[test]
fn extract_tar_gz_refuses_a_link_placed_through_a_self_symlink() {
    let tmp = tempfile::tempdir().unwrap();
    let dest = nested_dest(tmp.path());
    let bytes = tar_gz_members(&[
        Member::Symlink("d", "."),
        Member::Symlink("d/d/d/x", "../../.."),
    ]);

    let result = extract_tar_gz(bytes.as_slice(), &dest, "a.tgz", &identity);

    assert_unsafe(&result, "written through a symlink");
    assert!(dest
        .join("d")
        .symlink_metadata()
        .unwrap()
        .file_type()
        .is_symlink());
}

#[test]
fn extract_tar_gz_refuses_escaping_hard_links() {
    for target in ["/etc/hosts", "../outside", "missing", "root/dir"] {
        let tmp = tempfile::tempdir().unwrap();
        let dest = nested_dest(tmp.path());
        std::fs::write(tmp.path().join("a/b/c/outside"), b"secret").unwrap();
        let bytes = tar_gz_members(&[Member::Dir("root/dir/"), Member::Hardlink("root/h", target)]);

        let result = extract_tar_gz(bytes.as_slice(), &dest, "a.tgz", &identity);

        assert_unsafe(&result, "unsafe");
        assert!(dest.join("root/h").symlink_metadata().is_err(), "{target}");
    }
}

#[test]
fn extract_tar_gz_refuses_a_hard_link_to_a_skipped_member() {
    let tmp = tempfile::tempdir().unwrap();
    let dest = nested_dest(tmp.path());
    let bytes = tar_gz_members(&[
        Member::File("root/skip", b"x"),
        Member::Hardlink("root/h", "root/skip"),
    ]);
    let map = |p: &Path| (p != Path::new("root/skip")).then(|| p.to_path_buf());

    let result = extract_tar_gz(bytes.as_slice(), &dest, "a.tgz", &map);

    assert_unsafe(&result, "unsafe");
    assert!(dest.join("root/h").symlink_metadata().is_err());
}

#[cfg(unix)]
#[test]
fn extract_tar_gz_keeps_in_tree_symlinks_and_hard_links() {
    let tmp = tempfile::tempdir().unwrap();
    let dest = nested_dest(tmp.path());
    let bytes = tar_gz_members(&[
        Member::File("root/lib/libfoo.so.1.2", b"so"),
        Member::Symlink("root/lib/libfoo.so", "libfoo.so.1.2"),
        Member::Symlink("root/bin/tool", "../lib/libfoo.so"),
        Member::Hardlink("root/lib/copy", "root/lib/libfoo.so.1.2"),
    ]);
    let map = |p: &Path| p.strip_prefix("root").ok().map(Path::to_path_buf);

    extract_tar_gz(bytes.as_slice(), &dest, "a.tgz", &map).unwrap();

    assert_eq!(
        std::fs::read_link(dest.join("lib/libfoo.so")).unwrap(),
        Path::new("libfoo.so.1.2")
    );
    assert_eq!(
        std::fs::read_link(dest.join("bin/tool")).unwrap(),
        Path::new("../lib/libfoo.so")
    );
    assert_eq!(std::fs::read(dest.join("bin/tool")).unwrap(), b"so");
    assert_eq!(std::fs::read(dest.join("lib/copy")).unwrap(), b"so");
}

#[cfg(unix)]
#[test]
fn extract_tar_gz_strips_special_and_group_write_bits_and_skips_the_root() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let dest = nested_dest(tmp.path());
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o7777;
    let before = mode(&dest);
    let mut builder = tar::Builder::new(Vec::new());
    for (path, kind, bits) in [
        ("./", tar::EntryType::Directory, 0o777),
        ("bin/", tar::EntryType::Directory, 0o777),
        ("bin/server", tar::EntryType::Regular, 0o4777),
    ] {
        let mut header = tar::Header::new_gnu();
        header.set_path(path).unwrap();
        header.set_entry_type(kind);
        header.set_mode(bits);
        header.set_size(0);
        header.set_cksum();
        builder.append(&header, std::io::empty()).unwrap();
    }
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    std::io::Write::write_all(&mut gz, &builder.into_inner().unwrap()).unwrap();

    extract_tar_gz(gz.finish().unwrap().as_slice(), &dest, "a.tgz", &identity).unwrap();

    assert_eq!(mode(&dest), before);
    assert_eq!(mode(&dest.join("bin")), 0o755);
    assert_eq!(mode(&dest.join("bin/server")), 0o755);
}

#[cfg(unix)]
#[test]
fn extract_tar_gz_replaces_a_symlink_instead_of_writing_through_it() {
    let tmp = tempfile::tempdir().unwrap();
    let dest = nested_dest(tmp.path());
    let bytes = tar_gz_members(&[
        Member::File("root/t", b"target"),
        Member::Symlink("root/l", "t"),
        Member::File("root/l", b"new"),
    ]);

    extract_tar_gz(bytes.as_slice(), &dest, "a.tgz", &identity).unwrap();

    assert_eq!(std::fs::read(dest.join("root/t")).unwrap(), b"target");
    let l = dest.join("root/l");
    assert!(l.symlink_metadata().unwrap().file_type().is_file());
    assert_eq!(std::fs::read(l).unwrap(), b"new");
}

#[cfg(unix)]
#[test]
fn extract_tar_gz_refuses_a_directory_member_over_a_symlink() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let dest = nested_dest(tmp.path());
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o7777;
    let before = mode(&dest);
    let mut builder = tar::Builder::new(Vec::new());
    let mut link = tar::Header::new_gnu();
    link.set_path("d").unwrap();
    link.set_entry_type(tar::EntryType::Symlink);
    link.set_link_name(".").unwrap();
    link.set_mode(0o777);
    link.set_size(0);
    link.set_cksum();
    builder.append(&link, std::io::empty()).unwrap();
    let mut dir = tar::Header::new_gnu();
    dir.set_path("d/").unwrap();
    dir.set_entry_type(tar::EntryType::Directory);
    dir.set_mode(0o000);
    dir.set_size(0);
    dir.set_cksum();
    builder.append(&dir, std::io::empty()).unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    std::io::Write::write_all(&mut gz, &builder.into_inner().unwrap()).unwrap();

    let result = extract_tar_gz(gz.finish().unwrap().as_slice(), &dest, "a.tgz", &identity);

    assert_unsafe(&result, "directory over a symlink");
    assert_eq!(mode(&dest), before);
}

#[test]
fn extract_tar_gz_skips_a_member_mapped_to_the_root() {
    let tmp = tempfile::tempdir().unwrap();
    let dest = nested_dest(tmp.path());
    let bytes = tar_gz_members(&[Member::Dir("root/"), Member::File("root/bin/server", b"s")]);
    let map = |p: &Path| p.strip_prefix("root").ok().map(Path::to_path_buf);

    extract_tar_gz(bytes.as_slice(), &dest, "a.tgz", &map).unwrap();

    assert_eq!(std::fs::read(dest.join("bin/server")).unwrap(), b"s");
}
