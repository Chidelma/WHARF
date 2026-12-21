use std::fs;

use tempfile::TempDir;
use wharf_files::{DriveRoot, FileError, FreeName};

fn drive() -> (TempDir, DriveRoot) {
    let folder = TempDir::new().unwrap();
    fs::create_dir(folder.path().join("Photos")).unwrap();
    fs::write(folder.path().join("Photos").join("beach.jpg"), "jpg").unwrap();
    let root = DriveRoot::open(folder.path()).unwrap();
    (folder, root)
}

#[test]
fn item_knows_its_relative_path() {
    let (_folder, root) = drive();
    assert_eq!(
        root.item("Photos/beach.jpg").unwrap().relative,
        "Photos/beach.jpg"
    );
}

#[test]
fn item_knows_its_name() {
    let (_folder, root) = drive();
    assert_eq!(root.item("Photos/beach.jpg").unwrap().name, "beach.jpg");
}

#[test]
fn missing_item_is_not_found() {
    let (_folder, root) = drive();
    assert!(matches!(
        root.item("Photos/none.jpg"),
        Err(FileError::NotFound)
    ));
}

#[test]
fn parent_step_in_item_is_refused() {
    let (_folder, root) = drive();
    assert!(matches!(root.item("Photos/../x"), Err(FileError::BadPath)));
}

#[test]
fn new_item_in_top_folder_has_plain_path() {
    let (_folder, root) = drive();
    assert_eq!(root.new_item("", "Music").unwrap().relative, "Music");
}

#[test]
fn new_item_with_bad_name_is_refused() {
    let (_folder, root) = drive();
    assert!(matches!(root.new_item("", "a/b"), Err(FileError::BadName)));
}

#[cfg(unix)]
#[test]
fn folder_through_outside_link_is_refused() {
    let (folder, root) = drive();
    let outside = TempDir::new().unwrap();
    std::os::unix::fs::symlink(outside.path(), folder.path().join("escape")).unwrap();
    assert!(matches!(
        root.folder("escape"),
        Err(FileError::OutsideDrive)
    ));
}

#[test]
fn free_name_counts_up() {
    let (folder, _root) = drive();
    assert_eq!(
        FreeName::in_folder(&folder.path().join("Photos"), "beach.jpg"),
        "beach 2.jpg"
    );
}

#[test]
fn free_name_keeps_dot_files_whole() {
    let (folder, _root) = drive();
    assert_eq!(FreeName::in_folder(folder.path(), ".env"), ".env 2");
}
