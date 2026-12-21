use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use sluice_volumes::SpaceReader;

#[test]
fn space_of_a_folder_is_read() {
    let folder = tempfile::TempDir::new().unwrap();
    let space = SpaceReader::start(folder.path())
        .recv_timeout(Duration::from_secs(5))
        .unwrap()
        .unwrap();
    assert!(space.total_bytes >= space.free_bytes);
}

#[test]
fn space_of_a_missing_folder_is_unknown() {
    let folder = tempfile::TempDir::new().unwrap();
    let missing = folder.path().join("missing");
    let answer = SpaceReader::start(&missing).recv_timeout(Duration::from_secs(5));
    assert!(matches!(
        answer,
        Ok(None) | Err(RecvTimeoutError::Disconnected)
    ));
}

#[test]
fn the_system_disk_is_not_listed() {
    let root = std::env::current_dir().unwrap();
    let disk = root.ancestors().last().unwrap().to_path_buf();
    let listed = sluice_volumes::VolumeList::read();
    assert!(listed.iter().all(|volume| volume.path != disk));
}

#[cfg(target_os = "macos")]
#[test]
fn the_start_disk_is_a_disk_of_the_computer() {
    let listed = sluice_volumes::VolumeList::read_machine();
    let root = listed
        .iter()
        .find(|volume| volume.path == std::path::Path::new("/"));
    assert!(root.is_some_and(|volume| !volume.name.is_empty()));
}

#[cfg(windows)]
#[test]
fn the_system_drive_is_a_disk_of_the_computer() {
    let listed = sluice_volumes::VolumeList::read_machine();
    assert!(
        listed
            .iter()
            .any(|volume| volume.name.starts_with("Local Disk"))
    );
}

#[test]
fn a_network_drive_is_never_a_disk_of_the_computer() {
    let network = sluice_volumes::VolumeList::read();
    let machine = sluice_volumes::VolumeList::read_machine();
    assert!(network.iter().all(|volume| !machine.contains(volume)));
}
