use std::path::Path;

use sluice_volumes::Volume;

use crate::{
    DriveAccess, DriveCatalog, DriveKey, DriveView, HomePlace, PlaceId, SharedDrive, Visitor,
};

pub struct PlaceList;

impl PlaceList {
    pub fn of(
        catalog: &DriveCatalog,
        visitor: &Visitor,
        volumes: Vec<Volume>,
        machine: Vec<Volume>,
    ) -> Vec<DriveView> {
        let homes = Self::homes(catalog, visitor, &volumes);
        let drives = Self::drives(catalog, visitor, volumes);
        let machine = machine.into_iter().map(Self::machine_view);
        homes.into_iter().chain(drives).chain(machine).collect()
    }

    fn machine_view(volume: Volume) -> DriveView {
        let key = DriveKey::of(&volume.path);
        DriveView {
            id: PlaceId::machine(&key),
            name: volume.name.clone(),
            path: volume.path.display().to_string(),
            drive: key,
            drive_name: volume.name,
            open: false,
            total_bytes: volume.space.map(|space| space.total_bytes),
            free_bytes: volume.space.map(|space| space.free_bytes),
            shared: false,
            writable: false,
            vault: false,
            place: None,
            machine: true,
        }
    }

    fn drives(catalog: &DriveCatalog, visitor: &Visitor, volumes: Vec<Volume>) -> Vec<DriveView> {
        match visitor.is_admin() {
            true => catalog.views(volumes),
            false => Vec::new(),
        }
    }

    fn homes(catalog: &DriveCatalog, visitor: &Visitor, volumes: &[Volume]) -> Vec<DriveView> {
        let drives = visitor.name().map(|_| catalog.people_drives());
        drives
            .unwrap_or_default()
            .iter()
            .flat_map(|drive| Self::of_drive(drive, visitor, volumes))
            .collect()
    }

    fn of_drive(drive: &SharedDrive, visitor: &Visitor, volumes: &[Volume]) -> [DriveView; 2] {
        let key = DriveKey::of(&drive.path);
        let volume = volumes.iter().find(|volume| volume.path == drive.path);
        let space = volume.and_then(|volume| volume.space);
        let name = volume.map_or_else(|| Self::last_part(&drive.path), |found| found.name.clone());
        [
            (HomePlace::Mine, PlaceId::mine(&key)),
            (HomePlace::Shared, PlaceId::shared(&key)),
        ]
        .map(|(place, id)| DriveView {
            id,
            name: place.title().to_string(),
            path: String::new(),
            drive: key.clone(),
            drive_name: name.clone(),
            open: false,
            total_bytes: space.map(|space| space.total_bytes),
            free_bytes: space.map(|space| space.free_bytes),
            shared: true,
            writable: drive.access == DriveAccess::ReadWrite,
            vault: !visitor.is_admin(),
            place: Some(place),
            machine: false,
        })
    }

    fn last_part(path: &Path) -> String {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}
