//! The tree copy command run for real.

#![cfg(any(target_os = "linux", target_os = "macos"))]
#![allow(clippy::unwrap_used)]

use std::path::Path;

use yerd_platform::tree_copy_command;

#[test]
fn copies_a_tree_and_keeps_relative_symlinks() {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("node_modules");
    std::fs::create_dir_all(source.join(".store/pkg")).unwrap();
    std::fs::write(source.join(".store/pkg/index.js"), "x").unwrap();
    std::os::unix::fs::symlink(".store/pkg", source.join("pkg")).unwrap();
    let target = tmp.path().join("copy with space");

    let command = tree_copy_command(&source, &target).unwrap();
    let status = std::process::Command::new(command.program)
        .args(&command.args)
        .status()
        .unwrap();

    assert!(status.success());
    assert_eq!(
        std::fs::read_link(target.join("pkg")).unwrap(),
        Path::new(".store/pkg")
    );
    assert_eq!(
        std::fs::read_to_string(target.join("pkg/index.js")).unwrap(),
        "x"
    );
    std::fs::write(target.join("pkg/index.js"), "changed").unwrap();
    assert_eq!(
        std::fs::read_to_string(source.join("pkg/index.js")).unwrap(),
        "x"
    );
}
