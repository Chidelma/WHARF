use std::fs;
use std::path::{Path, PathBuf};

use wharf_service::{DriveFinder, DriveLetters, DriveMarker, DriveSearch, VolumeId};

fn volume_of_photos(drive: &Path) -> Option<String> {
    Some(drive)
        .filter(|drive| drive.exists())
        .and_then(Path::file_name)
        .filter(|name| name.to_string_lossy().starts_with("Photos"))
        .map(|_| "VOLUME-1".to_string())
}

fn drives_folder() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let first = folder.path().join("Photos");
    let second = folder.path().join("Photos 1");
    fs::create_dir(&first).unwrap();
    (folder, first, second)
}

#[test]
fn a_drive_with_its_mark_is_found() {
    let (_folder, first, _) = drives_folder();
    DriveMarker::new(&first, "drive-1").write().unwrap();
    let finder =
        DriveFinder::with_volume_reader(&first, "drive-1", Some("VOLUME-1"), volume_of_photos);
    assert_eq!(finder.find(), DriveSearch::Found(first));
}

#[test]
fn a_renamed_drive_with_its_mark_is_found() {
    let (_folder, first, second) = drives_folder();
    fs::rename(&first, &second).unwrap();
    DriveMarker::new(&second, "drive-1").write().unwrap();
    let finder = DriveFinder::with_volume_reader(&first, "drive-1", None, volume_of_photos);
    assert_eq!(finder.find(), DriveSearch::Found(second));
}

#[test]
fn the_same_disk_without_its_mark_is_unmarked() {
    let (_folder, first, second) = drives_folder();
    fs::rename(&first, &second).unwrap();
    let finder =
        DriveFinder::with_volume_reader(&first, "drive-1", Some("VOLUME-1"), volume_of_photos);
    assert_eq!(finder.find(), DriveSearch::Unmarked(second));
}

#[test]
fn a_disk_with_another_mark_is_not_taken() {
    let (_folder, first, _) = drives_folder();
    DriveMarker::new(&first, "drive-2").write().unwrap();
    let finder =
        DriveFinder::with_volume_reader(&first, "drive-1", Some("VOLUME-1"), volume_of_photos);
    assert_eq!(finder.find(), DriveSearch::Missing);
}

#[test]
fn without_a_saved_disk_id_a_missing_mark_means_missing() {
    let (_folder, first, _) = drives_folder();
    let finder = DriveFinder::with_volume_reader(&first, "drive-1", None, volume_of_photos);
    assert_eq!(finder.find(), DriveSearch::Missing);
}

#[test]
fn another_disk_is_not_taken() {
    let (_folder, first, _) = drives_folder();
    let finder =
        DriveFinder::with_volume_reader(&first, "drive-1", Some("VOLUME-2"), volume_of_photos);
    assert_eq!(finder.find(), DriveSearch::Missing);
}

#[test]
fn the_letter_mask_lists_each_drive_letter() {
    assert_eq!(
        DriveLetters::in_mask((1 << 25) | 0b101),
        vec!['A', 'C', 'Z']
    );
    assert!(DriveLetters::in_mask(0).is_empty());
}

#[test]
fn a_drive_root_ends_with_a_backslash() {
    assert_eq!(DriveLetters::root('E'), PathBuf::from("E:\\"));
}

#[test]
fn the_mount_source_is_read_from_mount_info() {
    let mount_info = "36 25 8:1 / / rw,relatime shared:1 - ext4 /dev/sda1 rw\n\
        98 36 8:17 / /media/sam/My\\040Photos rw,nosuid shared:50 - exfat /dev/sdb1 rw\n";
    assert_eq!(
        VolumeId::mount_source(mount_info, Path::new("/media/sam/My Photos")),
        Some("/dev/sdb1".to_string())
    );
    assert_eq!(
        VolumeId::mount_source(mount_info, Path::new("/media/sam")),
        None
    );
}

#[test]
fn a_disk_uuid_is_written_in_capitals() {
    let bytes = [0xab_u8; 16];
    assert_eq!(
        VolumeId::uuid_text(&bytes),
        Some("ABABABAB-ABAB-ABAB-ABAB-ABABABABABAB".to_string())
    );
    assert_eq!(VolumeId::uuid_text(&[0_u8; 16]), None);
}

#[cfg(target_os = "macos")]
#[test]
fn the_start_disk_has_a_disk_id_and_a_plain_folder_has_none() {
    assert!(VolumeId::of(Path::new("/")).is_some());
    let folder = tempfile::tempdir().unwrap();
    assert_eq!(VolumeId::of(folder.path()), None);
}

#[cfg(windows)]
#[test]
fn the_system_drive_is_a_usable_drive() {
    let system = std::env::var("SystemDrive").unwrap();
    let root = PathBuf::from(format!("{system}\\"));
    assert!(DriveLetters::is_usable(&root));
    assert!(DriveLetters::usable().contains(&root));
    assert!(VolumeId::of(&root).is_some());
}
