use std::collections::BTreeMap;
use std::fs;

use sluice_server::{NoteShelf, ObjectNotes, ObjectRecord};
use tempfile::TempDir;

fn record_for(path: &std::path::Path) -> ObjectRecord {
    let meta = BTreeMap::from([(String::from("color"), String::from("blue"))]);
    ObjectRecord::of(&fs::metadata(path).unwrap(), String::from("\"tag\""), meta)
}

#[test]
fn written_notes_read_back() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("file.txt");
    fs::write(&path, "hello").unwrap();
    let record = record_for(&path);
    ObjectNotes::of(folder.path())
        .write(&path, &record)
        .unwrap();
    assert_eq!(ObjectNotes::of(folder.path()).read(&path), Some(record));
}

#[test]
fn notes_of_a_changed_file_are_ignored() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("file.txt");
    fs::write(&path, "hello").unwrap();
    ObjectNotes::of(folder.path())
        .write(&path, &record_for(&path))
        .unwrap();
    fs::write(&path, "hello again").unwrap();
    assert_eq!(ObjectNotes::of(folder.path()).read(&path), None);
}

#[test]
fn a_file_without_notes_has_none() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("file.txt");
    fs::write(&path, "hello").unwrap();
    assert_eq!(ObjectNotes::of(folder.path()).read(&path), None);
}

#[test]
fn a_drive_without_attributes_uses_the_notes_folder() {
    let folder = TempDir::new().unwrap();
    let root = fs::canonicalize(folder.path()).unwrap();
    let path = root.join("file.txt");
    fs::write(&path, "hello").unwrap();
    let record = record_for(&path);
    let shelf = NoteShelf::new(&root);
    shelf.write(&path, &record).unwrap();
    assert_eq!(ObjectNotes::of(&root).read(&path), Some(record));
    ObjectNotes::of(&root).forget(&path);
    assert_eq!(shelf.read(&path), None);
}
