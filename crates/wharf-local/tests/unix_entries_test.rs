#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;

use tempfile::TempDir;
use wharf_local::{IgnoreRules, LocalRoot, SkipReason};

#[test]
fn a_link_is_skipped_and_named() {
    let folder = TempDir::new().unwrap();
    fs::write(folder.path().join("real.txt"), "x").unwrap();
    symlink(
        folder.path().join("real.txt"),
        folder.path().join("link.txt"),
    )
    .unwrap();
    let scan = LocalRoot::new(folder.path())
        .scan(&IgnoreRules::default())
        .unwrap();
    assert_eq!(scan.files.len(), 1);
    assert_eq!(scan.skipped[0].path, "link.txt");
    assert_eq!(scan.skipped[0].reason, SkipReason::Link);
}

#[test]
fn a_name_with_a_backslash_is_skipped() {
    let folder = TempDir::new().unwrap();
    fs::write(folder.path().join("odd\\name.txt"), "x").unwrap();
    let scan = LocalRoot::new(folder.path())
        .scan(&IgnoreRules::default())
        .unwrap();
    assert!(scan.files.is_empty());
    assert_eq!(scan.skipped[0].reason, SkipReason::UnsafeName);
}
