use std::fs;
use std::path::{Path, PathBuf};

use sluice_server::{ConfigFile, DriveAccess, ServerError};
use tempfile::TempDir;

fn config_with(text: &str) -> (TempDir, PathBuf) {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("server.json");
    fs::write(&path, text).unwrap();
    (folder, path)
}

const GOOD: &str = r#"{"shared_drives":[{"path":"/Volumes/Photos","access":"read-write"}]}"#;

#[test]
fn missing_file_means_nothing_is_shared() {
    let folder = TempDir::new().unwrap();
    let config = ConfigFile::load(&folder.path().join("none.json")).unwrap();
    assert!(config.shared_drives.is_empty());
}

#[test]
fn shared_drive_path_is_read() {
    let (_folder, path) = config_with(GOOD);
    let config = ConfigFile::load(&path).unwrap();
    assert_eq!(config.shared_drives[0].path, Path::new("/Volumes/Photos"));
}

#[test]
fn shared_drive_access_is_read() {
    let (_folder, path) = config_with(GOOD);
    assert_eq!(
        ConfigFile::load(&path).unwrap().shared_drives[0].access,
        DriveAccess::ReadWrite
    );
}

#[test]
fn empty_object_means_nothing_is_shared() {
    let (_folder, path) = config_with("{}");
    assert!(ConfigFile::load(&path).unwrap().shared_drives.is_empty());
}

#[test]
fn broken_json_is_refused() {
    let (_folder, path) = config_with("{");
    assert!(matches!(
        ConfigFile::load(&path),
        Err(ServerError::ConfigFormat { .. })
    ));
}

#[test]
fn unknown_setting_is_refused() {
    let (_folder, path) = config_with(r#"{"shared":[]}"#);
    assert!(matches!(
        ConfigFile::load(&path),
        Err(ServerError::ConfigFormat { .. })
    ));
}

#[test]
fn folder_in_place_of_file_is_refused() {
    let folder = TempDir::new().unwrap();
    assert!(matches!(
        ConfigFile::load(folder.path()),
        Err(ServerError::ConfigRead { .. })
    ));
}

#[test]
fn usual_file_is_named_server_json() {
    assert!(ConfigFile::usual_path().ends_with("Sluice/server.json"));
}

#[test]
fn an_old_space_limit_for_people_is_left_out() {
    let (_folder, path) = config_with(r#"{"people":{"limits":{"file_bytes":5,"person_bytes":9}}}"#);
    let config = ConfigFile::load(&path).unwrap();
    assert_eq!(config.people.limits.file_bytes, Some(5));
}
