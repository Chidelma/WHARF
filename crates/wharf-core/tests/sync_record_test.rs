use wharf_core::{
    LocalFile, PathState, RelativePath, RemoteObject, SyncAction, SyncDecision, SyncRecord,
    SyncedFile,
};

fn path(text: &str) -> RelativePath {
    RelativePath::parse(text).unwrap()
}

fn synced() -> SyncedFile {
    SyncedFile::new(LocalFile::new(3, 30), RemoteObject::new(3, "tag"))
}

#[test]
fn a_new_record_is_empty() {
    assert_eq!(SyncRecord::new().len(), 0);
}

#[test]
fn set_then_get_returns_the_file() {
    let mut record = SyncRecord::new();
    record.set(path("a.txt"), synced());
    assert_eq!(record.get(&path("a.txt")), Some(&synced()));
}

#[test]
fn remove_forgets_the_file() {
    let mut record = SyncRecord::new();
    record.set(path("a.txt"), synced());
    record.remove(&path("a.txt"));
    assert!(record.is_empty());
}

#[test]
fn path_state_uses_the_recorded_file() {
    let mut record = SyncRecord::new();
    record.set(path("a.txt"), synced());
    let state: PathState =
        record.path_state(&path("a.txt"), None, Some(RemoteObject::new(3, "tag")));
    assert_eq!(SyncDecision::decide(&state), SyncAction::Trash);
}

#[test]
fn path_state_without_a_record_treats_files_as_new() {
    let state = SyncRecord::new().path_state(&path("a.txt"), Some(LocalFile::new(3, 30)), None);
    assert_eq!(SyncDecision::decide(&state), SyncAction::Upload);
}
