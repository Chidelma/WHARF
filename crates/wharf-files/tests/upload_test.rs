use std::fs;

use sha2::{Digest, Sha256};
use tempfile::TempDir;
use wharf_files::{ClashRule, DriveRoot, FileError, TrashBin, UploadFile, UploadKey, UploadStart};

fn drive() -> (TempDir, DriveRoot) {
    let drive = TempDir::new().unwrap();
    fs::create_dir(drive.path().join("Photos")).unwrap();
    fs::write(drive.path().join("Photos").join("old.jpg"), "old").unwrap();
    let root = DriveRoot::open(drive.path()).unwrap();
    (drive, root)
}

fn hash_of(bytes: &[u8]) -> String {
    UploadKey::hex(&Sha256::digest(bytes))
}

fn start_with(name: &str, bytes: &[u8]) -> UploadStart {
    UploadStart {
        path: String::from("Photos"),
        name: name.to_string(),
        size: bytes.len() as u64,
        sha256: hash_of(bytes),
    }
}

fn start(name: &str, size: u64) -> UploadStart {
    let bytes = [b"helloworld".as_slice(), &[0; 16]].concat();
    start_with(name, &bytes[..size as usize])
}

#[test]
fn new_upload_starts_at_zero() {
    let (_drive, root) = drive();
    let upload = UploadFile::open(&root, start("a.jpg", 10)).unwrap();
    assert_eq!(upload.offset(), 0);
}

#[test]
fn parts_add_up() {
    let (_drive, root) = drive();
    let upload = UploadFile::open(&root, start("a.jpg", 10)).unwrap();
    upload.append(0, b"hello").unwrap();
    assert_eq!(upload.append(5, b"world").unwrap(), 10);
}

#[test]
fn upload_resumes_after_reopening() {
    let (_drive, root) = drive();
    UploadFile::open(&root, start("a.jpg", 10))
        .unwrap()
        .append(0, b"hello")
        .unwrap();
    let again = UploadFile::open(&root, start("a.jpg", 10)).unwrap();
    assert_eq!(again.offset(), 5);
}

#[test]
fn wrong_offset_says_where_the_upload_is() {
    let (_drive, root) = drive();
    let upload = UploadFile::open(&root, start("a.jpg", 10)).unwrap();
    upload.append(0, b"hello").unwrap();
    assert!(matches!(
        upload.append(7, b"x"),
        Err(FileError::WrongOffset { offset: 5 })
    ));
}

#[test]
fn upload_cannot_grow_past_its_size() {
    let (_drive, root) = drive();
    let upload = UploadFile::open(&root, start("a.jpg", 3)).unwrap();
    assert!(matches!(
        upload.append(0, b"hello"),
        Err(FileError::TooLong)
    ));
}

#[test]
fn finished_upload_takes_its_name() {
    let (drive, root) = drive();
    let upload = UploadFile::open(&root, start("a.jpg", 5)).unwrap();
    upload.append(0, b"hello").unwrap();
    upload.finish(ClashRule::Ask, 0).unwrap();
    assert_eq!(
        fs::read(drive.path().join("Photos").join("a.jpg")).unwrap(),
        b"hello"
    );
}

#[test]
fn finished_upload_leaves_no_part() {
    let (drive, root) = drive();
    let upload = UploadFile::open(&root, start("a.jpg", 5)).unwrap();
    upload.append(0, b"hello").unwrap();
    upload.finish(ClashRule::Ask, 0).unwrap();
    assert_eq!(
        fs::read_dir(drive.path().join("Photos")).unwrap().count(),
        2
    );
}

#[test]
fn unfinished_upload_cannot_finish() {
    let (_drive, root) = drive();
    let upload = UploadFile::open(&root, start("a.jpg", 5)).unwrap();
    upload.append(0, b"he").unwrap();
    assert!(matches!(
        upload.finish(ClashRule::Ask, 0),
        Err(FileError::NotComplete)
    ));
}

#[test]
fn empty_file_can_be_uploaded() {
    let (drive, root) = drive();
    let upload = UploadFile::open(&root, start("empty.txt", 0)).unwrap();
    upload.finish(ClashRule::Ask, 0).unwrap();
    assert!(drive.path().join("Photos").join("empty.txt").exists());
}

#[test]
fn clash_asks_first() {
    let (_drive, root) = drive();
    let upload = UploadFile::open(&root, start_with("old.jpg", b"new")).unwrap();
    upload.append(0, b"new").unwrap();
    assert!(matches!(
        upload.finish(ClashRule::Ask, 0),
        Err(FileError::Clash { .. })
    ));
}

#[test]
fn keep_both_finds_a_free_name() {
    let (_drive, root) = drive();
    let upload = UploadFile::open(&root, start_with("old.jpg", b"new")).unwrap();
    upload.append(0, b"new").unwrap();
    assert_eq!(
        upload.finish(ClashRule::KeepBoth, 0).unwrap(),
        Some(String::from("old 2.jpg"))
    );
}

#[test]
fn replace_sends_the_old_file_to_trash() {
    let (drive, root) = drive();
    let upload = UploadFile::open(&root, start_with("old.jpg", b"new")).unwrap();
    upload.append(0, b"new").unwrap();
    upload.finish(ClashRule::Replace, 0).unwrap();
    assert_eq!(TrashBin::open(&root).list().len(), 1);
    assert_eq!(
        fs::read(drive.path().join("Photos").join("old.jpg")).unwrap(),
        b"new"
    );
}

#[test]
fn skip_drops_the_upload() {
    let (drive, root) = drive();
    let upload = UploadFile::open(&root, start_with("old.jpg", b"new")).unwrap();
    upload.append(0, b"new").unwrap();
    upload.finish(ClashRule::Skip, 0).unwrap();
    assert_eq!(
        fs::read_dir(drive.path().join("Photos")).unwrap().count(),
        1
    );
}

#[test]
fn cancel_removes_the_part() {
    let (_drive, root) = drive();
    let upload = UploadFile::open(&root, start("a.jpg", 10)).unwrap();
    upload.append(0, b"hello").unwrap();
    upload.cancel().unwrap();
    assert_eq!(upload.offset(), 0);
}

#[test]
fn bad_name_is_refused() {
    let (_drive, root) = drive();
    assert!(UploadFile::open(&root, start("../x", 1)).is_err());
}

#[test]
fn work_file_names_are_refused() {
    let (_drive, root) = drive();
    assert!(UploadFile::open(&root, start("a.wharf-upload", 1)).is_err());
}

#[test]
fn key_changes_with_the_file() {
    assert_ne!(
        UploadKey::of(&start("a.jpg", 10)),
        UploadKey::of(&start("a.jpg", 11))
    );
}

#[test]
fn bad_hash_is_refused() {
    let mut wanted = start("a.jpg", 1);
    wanted.sha256 = String::from("../../etc");
    assert!(matches!(
        UploadFile::open(&drive().1, wanted),
        Err(FileError::WrongHash)
    ));
}

#[test]
fn resent_bytes_are_skipped() {
    let (_drive, root) = drive();
    let upload = UploadFile::open(&root, start("a.jpg", 10)).unwrap();
    upload.append(0, b"hello").unwrap();
    assert_eq!(upload.append(0, b"helloworld").unwrap(), 10);
    upload.finish(ClashRule::Ask, 0).unwrap();
}

#[test]
fn bytes_already_saved_change_nothing() {
    let (_drive, root) = drive();
    let upload = UploadFile::open(&root, start("a.jpg", 10)).unwrap();
    upload.append(0, b"hello").unwrap();
    assert_eq!(upload.append(0, b"hel").unwrap(), 5);
}

#[test]
fn changed_bytes_fail_the_check() {
    let (drive, root) = drive();
    let upload = UploadFile::open(&root, start("a.jpg", 5)).unwrap();
    upload.append(0, b"HELLO").unwrap();
    assert!(matches!(
        upload.finish(ClashRule::Ask, 0),
        Err(FileError::WrongHash)
    ));
    assert!(!drive.path().join("Photos").join("a.jpg").exists());
    assert_eq!(upload.offset(), 0);
}

#[test]
fn clash_is_known_before_sending() {
    let (_drive, root) = drive();
    assert!(
        UploadFile::open(&root, start_with("old.jpg", b"new"))
            .unwrap()
            .clashes()
    );
}
