use wharf_core::{LocalFile, PathState, RemoteObject, SyncAction, SyncDecision, SyncedFile};

fn local(modified_millis: i64) -> LocalFile {
    LocalFile::new(10, modified_millis)
}

fn remote(etag: &str) -> RemoteObject {
    RemoteObject::new(10, etag)
}

fn synced() -> SyncedFile {
    SyncedFile::new(local(1000), remote("first"))
}

fn decide(
    local_file: Option<LocalFile>,
    record: Option<SyncedFile>,
    remote_object: Option<RemoteObject>,
) -> SyncAction {
    SyncDecision::decide(&PathState::new(local_file, record, remote_object))
}

#[test]
fn nothing_when_the_file_is_missing_everywhere() {
    assert_eq!(decide(None, None, None), SyncAction::Nothing);
}

#[test]
fn upload_a_new_file_on_the_drive() {
    assert_eq!(decide(Some(local(1000)), None, None), SyncAction::Upload);
}

#[test]
fn an_object_that_is_not_on_the_drive_goes_to_the_trash() {
    assert_eq!(decide(None, None, Some(remote("first"))), SyncAction::Trash);
}

#[test]
fn nothing_when_both_sides_are_unchanged() {
    assert_eq!(
        decide(Some(local(1000)), Some(synced()), Some(remote("first"))),
        SyncAction::Nothing
    );
}

#[test]
fn upload_a_file_edited_on_the_drive() {
    assert_eq!(
        decide(Some(local(2000)), Some(synced()), Some(remote("first"))),
        SyncAction::Upload
    );
}

#[test]
fn the_drive_wins_over_an_edit_in_the_bucket() {
    assert_eq!(
        decide(Some(local(1000)), Some(synced()), Some(remote("second"))),
        SyncAction::Upload
    );
}

#[test]
fn the_drive_wins_when_both_sides_changed() {
    assert_eq!(
        decide(Some(local(2000)), Some(synced()), Some(remote("second"))),
        SyncAction::Upload
    );
}

#[test]
fn upload_again_when_the_object_was_deleted_from_the_bucket() {
    assert_eq!(
        decide(Some(local(1000)), Some(synced()), None),
        SyncAction::Upload
    );
}

#[test]
fn a_file_deleted_on_the_drive_goes_to_the_trash() {
    assert_eq!(
        decide(None, Some(synced()), Some(remote("first"))),
        SyncAction::Trash
    );
}

#[test]
fn a_file_deleted_on_the_drive_goes_to_the_trash_even_after_a_bucket_edit() {
    assert_eq!(
        decide(None, Some(synced()), Some(remote("second"))),
        SyncAction::Trash
    );
}

#[test]
fn forget_a_file_deleted_on_both_sides() {
    assert_eq!(decide(None, Some(synced()), None), SyncAction::ForgetRecord);
}

#[test]
fn compare_when_both_sides_are_new() {
    assert_eq!(
        decide(Some(local(1000)), None, Some(remote("first"))),
        SyncAction::CompareContent
    );
}
