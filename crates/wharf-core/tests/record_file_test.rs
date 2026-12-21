use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;
use wharf_core::{
    LocalFile, RecordError, RecordFile, RelativePath, RemoteObject, SyncRecord, SyncedFile,
};

fn record_path(folder: &TempDir) -> PathBuf {
    folder.path().join("pair").join("sync-record.jsonl")
}

fn path(text: &str) -> RelativePath {
    RelativePath::parse(text).unwrap()
}

fn sample_record() -> SyncRecord {
    let mut record = SyncRecord::new();
    record.set(
        path("photos/beach.jpg"),
        SyncedFile::new(
            LocalFile::new(2048, 1_700_000_000_000),
            RemoteObject::new(2048, "abc"),
        ),
    );
    record.set(
        path("notes\twith tab\nand line.txt"),
        SyncedFile::new(LocalFile::new(5, -12), RemoteObject::new(5, "\"quoted\"")),
    );
    record
}

#[test]
fn a_missing_file_loads_as_an_empty_record() {
    let folder = TempDir::new().unwrap();
    let record = RecordFile::new(record_path(&folder)).load().unwrap();
    assert!(record.is_empty());
}

#[test]
fn a_saved_record_loads_back_the_same() {
    let folder = TempDir::new().unwrap();
    let file = RecordFile::new(record_path(&folder));
    file.save(&sample_record()).unwrap();
    assert_eq!(file.load().unwrap(), sample_record());
}

#[test]
fn saving_replaces_the_old_record() {
    let folder = TempDir::new().unwrap();
    let file = RecordFile::new(record_path(&folder));
    file.save(&sample_record()).unwrap();
    file.save(&SyncRecord::new()).unwrap();
    assert!(file.load().unwrap().is_empty());
}

#[test]
fn saving_leaves_no_temporary_file() {
    let folder = TempDir::new().unwrap();
    RecordFile::new(record_path(&folder))
        .save(&sample_record())
        .unwrap();
    let names: Vec<String> = fs::read_dir(folder.path().join("pair"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["sync-record.jsonl".to_string()]);
}

#[test]
fn an_empty_file_is_an_error() {
    let folder = TempDir::new().unwrap();
    let location = record_path(&folder);
    fs::create_dir_all(location.parent().unwrap()).unwrap();
    fs::write(&location, "").unwrap();
    assert!(matches!(
        RecordFile::new(location).load(),
        Err(RecordError::Empty)
    ));
}

#[test]
fn a_record_from_another_version_is_an_error() {
    let folder = TempDir::new().unwrap();
    let location = record_path(&folder);
    fs::create_dir_all(location.parent().unwrap()).unwrap();
    fs::write(&location, "{\"format\":\"wharf-record\",\"version\":99}\n").unwrap();
    assert!(matches!(
        RecordFile::new(location).load(),
        Err(RecordError::UnknownFormat)
    ));
}

#[test]
fn an_unsafe_path_in_the_record_is_an_error() {
    let folder = TempDir::new().unwrap();
    let location = record_path(&folder);
    fs::create_dir_all(location.parent().unwrap()).unwrap();
    fs::write(
        &location,
        "{\"format\":\"wharf-record\",\"version\":1}\n{\"path\":\"../escape\",\"local_size\":1,\"local_modified_millis\":1,\"remote_size\":1,\"etag\":\"x\"}\n",
    )
    .unwrap();
    assert!(matches!(
        RecordFile::new(location).load(),
        Err(RecordError::BadPath(_))
    ));
}

#[test]
fn a_broken_line_is_an_error() {
    let folder = TempDir::new().unwrap();
    let location = record_path(&folder);
    fs::create_dir_all(location.parent().unwrap()).unwrap();
    fs::write(
        &location,
        "{\"format\":\"wharf-record\",\"version\":1}\n{\"path\":\"a\"\n",
    )
    .unwrap();
    assert!(matches!(
        RecordFile::new(location).load(),
        Err(RecordError::BadLine(_))
    ));
}
