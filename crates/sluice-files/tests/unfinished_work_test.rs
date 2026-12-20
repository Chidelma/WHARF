use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use sluice_files::UnfinishedWork;
use tempfile::TempDir;

fn folder() -> TempDir {
    let folder = TempDir::new().unwrap();
    fs::create_dir(folder.path().join("Trip")).unwrap();
    fs::write(
        folder
            .path()
            .join("Trip/.0123456789abcdef0123456789abcdef.sluice-upload"),
        "half",
    )
    .unwrap();
    fs::write(folder.path().join("Trip/plan.txt"), "plan").unwrap();
    folder
}

fn remove_after(folder: &Path, time: Duration) {
    UnfinishedWork::remove_old(folder, SystemTime::now() + time);
}

#[test]
fn an_old_unfinished_upload_is_removed() {
    let folder = folder();
    remove_after(folder.path(), UnfinishedWork::KEEP * 2);
    assert!(
        !folder
            .path()
            .join("Trip/.0123456789abcdef0123456789abcdef.sluice-upload")
            .exists()
    );
}

#[test]
fn a_new_unfinished_upload_stays() {
    let folder = folder();
    remove_after(folder.path(), Duration::ZERO);
    assert!(
        folder
            .path()
            .join("Trip/.0123456789abcdef0123456789abcdef.sluice-upload")
            .exists()
    );
}

#[test]
fn other_files_stay() {
    let folder = folder();
    remove_after(folder.path(), UnfinishedWork::KEEP * 2);
    assert!(folder.path().join("Trip/plan.txt").exists());
}

#[test]
fn a_file_of_a_person_with_the_same_ending_stays() {
    let folder = folder();
    let own = folder.path().join("Trip/notes.sluice-part");
    fs::write(&own, "mine").unwrap();
    remove_after(folder.path(), UnfinishedWork::KEEP * 2);
    assert!(own.exists());
}
