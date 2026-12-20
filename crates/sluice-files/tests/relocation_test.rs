use std::fs;

use sluice_files::{FileError, Relocation};
use tempfile::TempDir;

fn folder() -> TempDir {
    let folder = TempDir::new().unwrap();
    fs::create_dir_all(folder.path().join("Trip/Day 1")).unwrap();
    fs::write(folder.path().join("Trip/Day 1/plan.txt"), "plan").unwrap();
    folder
}

#[test]
fn an_item_is_moved() {
    let folder = folder();
    Relocation::run(&folder.path().join("Trip"), &folder.path().join("Kept")).unwrap();
    assert!(folder.path().join("Kept/Day 1/plan.txt").exists());
}

#[test]
fn a_missing_item_is_not_found() {
    let folder = folder();
    let result = Relocation::run(&folder.path().join("Gone"), &folder.path().join("Kept"));
    assert!(matches!(result, Err(FileError::NotFound)));
}

#[test]
fn a_copy_to_another_disk_holds_every_file() {
    let folder = folder();
    let kept = folder.path().join("Kept");
    Relocation::copy_then_remove(&folder.path().join("Trip"), &kept).unwrap();
    let text = fs::read_to_string(kept.join("Day 1/plan.txt")).unwrap();
    assert_eq!(text, "plan");
}

#[test]
fn a_copy_to_another_disk_takes_the_original_away() {
    let folder = folder();
    let trip = folder.path().join("Trip");
    Relocation::copy_then_remove(&trip, &folder.path().join("Kept")).unwrap();
    assert!(!trip.exists());
}

#[test]
fn a_folder_with_files_only_can_be_copied_whole() {
    assert!(Relocation::can_copy_all(folder().path()));
}

#[cfg(unix)]
#[test]
fn a_folder_with_a_link_cannot_be_copied_whole() {
    let folder = folder();
    std::os::unix::fs::symlink("plan.txt", folder.path().join("Trip/Day 1/link")).unwrap();
    assert!(!Relocation::can_copy_all(folder.path()));
}
