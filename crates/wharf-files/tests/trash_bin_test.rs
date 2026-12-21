use std::fs;

use tempfile::TempDir;
use wharf_files::{DriveRoot, TrashBin};

const NOW: u64 = 1_800_000_000;
const DAY: u64 = 86_400;

fn drive() -> (TempDir, DriveRoot) {
    let folder = TempDir::new().unwrap();
    fs::create_dir(folder.path().join("Photos")).unwrap();
    fs::write(folder.path().join("Photos").join("beach.jpg"), "jpg").unwrap();
    let root = DriveRoot::open(folder.path()).unwrap();
    (folder, root)
}

fn trashed() -> (TempDir, DriveRoot, String) {
    let (folder, root) = drive();
    let item = root.item("Photos/beach.jpg").unwrap();
    let record = TrashBin::open(&root).put(&item, NOW).unwrap();
    (folder, root, record.id)
}

#[test]
fn trashed_item_leaves_its_folder() {
    let (folder, _root, _id) = trashed();
    assert!(!folder.path().join("Photos").join("beach.jpg").exists());
}

#[test]
fn trashed_item_is_listed() {
    let (_folder, root, _id) = trashed();
    assert_eq!(TrashBin::open(&root).list()[0].path, "Photos/beach.jpg");
}

#[test]
fn restore_puts_item_back() {
    let (folder, root, id) = trashed();
    TrashBin::open(&root).restore(&[id]).unwrap();
    assert!(folder.path().join("Photos").join("beach.jpg").exists());
}

#[test]
fn restore_empties_the_list() {
    let (_folder, root, id) = trashed();
    TrashBin::open(&root).restore(&[id]).unwrap();
    assert!(TrashBin::open(&root).list().is_empty());
}

#[test]
fn restore_keeps_both_on_clash() {
    let (folder, root, id) = trashed();
    fs::write(folder.path().join("Photos").join("beach.jpg"), "new").unwrap();
    let restored = TrashBin::open(&root).restore(&[id]).unwrap();
    assert_eq!(restored, vec![String::from("Photos/beach 2.jpg")]);
}

#[test]
fn restore_makes_a_missing_folder_again() {
    let (folder, root, id) = trashed();
    fs::remove_dir(folder.path().join("Photos")).unwrap();
    TrashBin::open(&root).restore(&[id]).unwrap();
    assert!(folder.path().join("Photos").join("beach.jpg").exists());
}

#[test]
fn purge_removes_items_older_than_thirty_days() {
    let (_folder, root, _id) = trashed();
    let removed = TrashBin::open(&root).purge(NOW + 31 * DAY).unwrap();
    assert_eq!(removed, 1);
}

#[test]
fn purge_keeps_recent_items() {
    let (_folder, root, _id) = trashed();
    TrashBin::open(&root).purge(NOW + 29 * DAY).unwrap();
    assert_eq!(TrashBin::open(&root).list().len(), 1);
}

#[test]
fn purge_deletes_the_stored_file() {
    let (folder, root, id) = trashed();
    TrashBin::open(&root).purge(NOW + 31 * DAY).unwrap();
    assert!(!folder.path().join(".wharf-trash").join(id).exists());
}

#[test]
fn record_with_a_bad_id_is_not_restored() {
    let (folder, root, _id) = trashed();
    let line = r#"{"id":"../../x","path":"a","folder":false,"size_bytes":0,"deleted_seconds":0}"#;
    fs::write(
        folder.path().join(".wharf-trash").join("items.jsonl"),
        format!("{line}\n"),
    )
    .unwrap();
    assert!(
        TrashBin::open(&root)
            .restore(&[String::from("../../x")])
            .is_err()
    );
}

#[test]
fn record_with_a_parent_step_is_not_restored() {
    let (folder, root, id) = trashed();
    let line = format!(
        r#"{{"id":"{id}","path":"../out/beach.jpg","folder":false,"size_bytes":0,"deleted_seconds":0}}"#
    );
    fs::write(
        folder.path().join(".wharf-trash").join("items.jsonl"),
        format!("{line}\n"),
    )
    .unwrap();
    assert!(TrashBin::open(&root).restore(&[id]).is_err());
}
