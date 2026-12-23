use std::fs;
use std::path::Path;

use tempfile::TempDir;
use wharf_server::PrivateFolders;

fn disk_with_drive() -> TempDir {
    let disk = TempDir::new().unwrap();
    fs::create_dir_all(disk.path().join("HAVEN/Vaults/ada")).unwrap();
    fs::create_dir_all(disk.path().join("HAVEN/Docs")).unwrap();
    disk
}

fn folders(disk: &Path) -> PrivateFolders {
    PrivateFolders::of(&[disk.join("HAVEN"), disk.to_path_buf()])
}

#[test]
fn the_vaults_of_a_drive_are_covered_from_the_disk_above() {
    let disk = disk_with_drive();
    assert!(folders(disk.path()).covers(disk.path(), "HAVEN/Vaults/ada"));
}

#[test]
fn other_folders_of_the_drive_are_not_covered() {
    let disk = disk_with_drive();
    assert!(!folders(disk.path()).covers(disk.path(), "HAVEN/Docs"));
}

#[test]
fn a_folder_that_only_starts_with_the_name_is_not_covered() {
    let disk = disk_with_drive();
    fs::create_dir(disk.path().join("HAVEN/Vaults-old")).unwrap();
    assert!(!folders(disk.path()).covers(disk.path(), "HAVEN/Vaults-old"));
}

#[test]
fn the_vaults_folder_is_hidden_in_a_listing() {
    let disk = disk_with_drive();
    let real = fs::canonicalize(disk.path()).unwrap();
    assert!(folders(disk.path()).hides(&real.join("HAVEN/Vaults")));
}

#[test]
fn a_folder_inside_a_vault_is_not_listed_by_name_alone() {
    let disk = disk_with_drive();
    assert!(!folders(disk.path()).hides(&disk.path().join("HAVEN/Docs")));
}

#[cfg(unix)]
#[test]
fn a_path_through_a_link_is_covered() {
    let disk = disk_with_drive();
    let other = TempDir::new().unwrap();
    std::os::unix::fs::symlink(disk.path().join("HAVEN"), other.path().join("link")).unwrap();
    assert!(folders(disk.path()).covers(other.path(), "link/Vaults/ada"));
}

#[test]
fn no_drive_covers_nothing() {
    let disk = disk_with_drive();
    assert!(!PrivateFolders::default().covers(disk.path(), "HAVEN/Vaults"));
}

#[test]
fn the_system_areas_are_closed_when_asked() {
    let folders = PrivateFolders::default().with_system_areas();
    for path in ["dev/zero", ".vol/1/2", ".nofollow/tmp", ".resolve/1/tmp"] {
        assert!(folders.covers(Path::new("/"), path), "{path}");
        assert!(folders.hides(&Path::new("/").join(path.split('/').next().unwrap())));
    }
}

#[test]
fn a_folder_of_the_same_name_elsewhere_is_not_hidden() {
    let disk = disk_with_drive();
    fs::create_dir_all(disk.path().join("other/Vaults")).unwrap();
    assert!(!folders(disk.path()).hides(&disk.path().join("other/Vaults")));
}

#[cfg(target_os = "macos")]
fn through_the_data_volume(disk: &Path) -> std::path::PathBuf {
    let real = fs::canonicalize(disk).unwrap();
    Path::new("/System/Volumes/Data").join(real.strip_prefix("/").unwrap())
}

#[cfg(target_os = "macos")]
#[test]
fn a_path_through_the_data_volume_is_covered() {
    let disk = disk_with_drive();
    let other = through_the_data_volume(disk.path());
    assert!(other.join("HAVEN/Vaults/ada").is_dir());
    assert!(folders(disk.path()).covers(&other, "HAVEN/Vaults/ada"));
    assert!(!folders(disk.path()).covers(&other, "HAVEN/Docs"));
}

#[cfg(target_os = "macos")]
#[test]
fn the_vaults_folder_is_hidden_through_the_data_volume() {
    let disk = disk_with_drive();
    let other = through_the_data_volume(disk.path());
    assert!(folders(disk.path()).hides(&other.join("HAVEN/Vaults")));
    assert!(!folders(disk.path()).hides(&other.join("HAVEN/Docs")));
}
