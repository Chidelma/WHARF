use std::path::{Path, PathBuf};

use sluice_volumes::{Volume, VolumeKind};

use crate::{DriveCatalog, DriveView, HomePlace, PeopleBoard, VaultKey, Visitor};

pub struct PlaceList;

impl PlaceList {
    pub fn of(catalog: &DriveCatalog, visitor: &Visitor, volumes: Vec<Volume>) -> Vec<DriveView> {
        let homes = Self::homes(&catalog.people(), visitor, &volumes);
        let drives = Self::drives(catalog, visitor, volumes);
        homes.into_iter().chain(drives).collect()
    }

    fn drives(catalog: &DriveCatalog, visitor: &Visitor, volumes: Vec<Volume>) -> Vec<DriveView> {
        match visitor.is_admin() {
            true => catalog.views(volumes),
            false => Vec::new(),
        }
    }

    pub fn homes(people: &PeopleBoard, visitor: &Visitor, volumes: &[Volume]) -> Vec<DriveView> {
        let places = people.places();
        let mine = visitor.name().map(VaultKey::of).zip(places.vaults);
        let shared = places
            .shared
            .map(|folder| (VaultKey::SHARED.to_string(), folder));
        [(HomePlace::Mine, mine), (HomePlace::Shared, shared)]
            .into_iter()
            .filter_map(|(place, found)| found.map(|(id, folder)| (place, id, folder)))
            .map(|found| Self::view(found, visitor, volumes))
            .collect()
    }

    fn view(
        (place, id, folder): (HomePlace, String, PathBuf),
        visitor: &Visitor,
        volumes: &[Volume],
    ) -> DriveView {
        let volume = Self::holder(&folder, volumes);
        let space = volume.and_then(|volume| volume.space);
        DriveView {
            id,
            name: place.title().to_string(),
            path: String::new(),
            kind: volume.map_or(VolumeKind::Internal, |volume| volume.kind),
            total_bytes: space.map(|space| space.total_bytes),
            free_bytes: space.map(|space| space.free_bytes),
            shared: true,
            writable: true,
            vault: !visitor.is_admin(),
            place: Some(place),
        }
    }

    fn holder<'a>(folder: &Path, volumes: &'a [Volume]) -> Option<&'a Volume> {
        volumes
            .iter()
            .filter(|volume| folder.starts_with(&volume.path))
            .max_by_key(|volume| volume.path.components().count())
    }
}
