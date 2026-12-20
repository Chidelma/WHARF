use std::path::{Path, PathBuf};

use sluice_accounts::AccountStore;
use sluice_server::{
    BrowseError, DriveAccess, DriveCatalog, DriveKey, NetworkFolders, PeopleBoard, PeoplePlaces,
    ServerConfig, SharedDrive,
};

const DISK: &str = "/server/disk";
const SHARE: &str = "/network/photos";

fn folders() -> NetworkFolders {
    NetworkFolders::fixed(vec![PathBuf::from(SHARE)])
}

fn drive(path: &str, bucket: &str) -> SharedDrive {
    SharedDrive {
        path: PathBuf::from(path),
        bucket: String::from(bucket),
        access: DriveAccess::ReadWrite,
    }
}

fn catalog() -> DriveCatalog {
    let config = ServerConfig {
        shared_drives: vec![drive(DISK, "disk"), drive(SHARE, "photos")],
        ..ServerConfig::default()
    };
    DriveCatalog::new(config, folders())
}

fn people(vaults: &str) -> PeopleBoard {
    let places = PeoplePlaces {
        vaults: Some(PathBuf::from(vaults)),
        shared: None,
    };
    PeopleBoard::new(AccountStore::default(), places, folders())
}

fn id(path: &str) -> String {
    DriveKey::of(Path::new(path))
}

#[test]
fn a_network_drive_opens() {
    assert_eq!(
        catalog().writable_root(&id(SHARE)).unwrap(),
        Path::new(SHARE)
    );
}

#[test]
fn a_disk_of_the_server_does_not_open() {
    assert!(matches!(
        catalog().shared_root(&id(DISK)),
        Err(BrowseError::NoSuchDrive)
    ));
}

#[test]
fn a_disk_of_the_server_takes_no_files() {
    assert!(matches!(
        catalog().writable_root(&id(DISK)),
        Err(BrowseError::NoSuchDrive)
    ));
}

#[test]
fn s3_apps_cannot_open_a_disk_of_the_server() {
    assert!(matches!(
        catalog().bucket("disk"),
        Err(BrowseError::NotShared)
    ));
}

#[test]
fn s3_apps_see_only_network_drives() {
    assert_eq!(catalog().connected_drives(), vec![drive(SHARE, "photos")]);
}

#[test]
fn a_folder_of_a_network_drive_is_on_the_network() {
    assert!(folders().check(Path::new("/network/photos/2026")).is_ok());
}

#[test]
fn a_name_that_only_starts_the_same_is_not_on_the_network() {
    assert!(folders().check(Path::new("/network/photos-old")).is_err());
}

#[test]
fn the_system_disk_is_not_on_the_network() {
    let here = std::env::current_dir().unwrap();
    let disk = here.ancestors().last().unwrap();
    assert!(NetworkFolders::system().check(disk).is_err());
}

#[test]
fn vaults_on_a_network_drive_are_open() {
    assert_eq!(
        people("/network/photos/Vaults").open_folder().unwrap(),
        Path::new("/network/photos/Vaults")
    );
}

#[test]
fn no_vault_is_made_on_a_disk_of_the_server() {
    let disk = tempfile::TempDir::new().unwrap();
    let board = people(&disk.path().display().to_string());
    let answer = board.join("Ada", "a long password");
    assert!(matches!(answer, Err(BrowseError::NoSuchDrive)));
    assert!(!disk.path().join("Ada").exists());
}

#[test]
fn no_person_from_the_network_gets_a_vault_on_a_disk_of_the_server() {
    let disk = tempfile::TempDir::new().unwrap();
    let board = people(&disk.path().display().to_string());
    assert!(board.network_visitor("ada@example.com").is_err());
    assert!(!disk.path().join("ada@example.com").exists());
}
