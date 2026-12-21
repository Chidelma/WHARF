use std::fs;
use std::path::{Path, PathBuf};

use crate::{DriveMarker, DriveSearch, QuietErrors, VolumeId};

#[derive(Debug, Clone)]
pub struct DriveFinder {
    saved: PathBuf,
    drive_id: String,
    volume_id: Option<String>,
    read_volume: fn(&Path) -> Option<String>,
}

impl DriveFinder {
    pub fn new(saved: &Path, drive_id: &str, volume_id: Option<&str>) -> Self {
        Self::with_volume_reader(saved, drive_id, volume_id, VolumeId::of)
    }

    pub fn with_volume_reader(
        saved: &Path,
        drive_id: &str,
        volume_id: Option<&str>,
        read_volume: fn(&Path) -> Option<String>,
    ) -> Self {
        Self {
            saved: saved.to_path_buf(),
            drive_id: drive_id.to_string(),
            volume_id: volume_id.map(str::to_string),
            read_volume,
        }
    }

    pub fn drive_id(&self) -> &str {
        &self.drive_id
    }

    pub fn volume_id(&self) -> Option<&str> {
        self.volume_id.as_deref()
    }

    pub fn volume_of(&self, drive: &Path) -> Option<String> {
        (self.read_volume)(drive)
    }

    pub fn matches(&self, drive: &Path, volume_id: Option<&str>) -> bool {
        self.saved == drive && self.volume_id.as_deref() == volume_id
    }

    pub fn moved_to(&self, drive: &Path, volume_id: Option<&str>) -> Self {
        Self::with_volume_reader(drive, &self.drive_id, volume_id, self.read_volume)
    }

    pub fn find(&self) -> DriveSearch {
        let _quiet = QuietErrors::start();
        let places = self.places();
        self.marked(&places)
            .map(DriveSearch::Found)
            .unwrap_or_else(|| self.unmarked(&places))
    }

    fn places(&self) -> Vec<PathBuf> {
        let mut places = vec![self.saved.clone()];
        places.extend(self.other_places());
        places
    }

    fn marked(&self, places: &[PathBuf]) -> Option<PathBuf> {
        places.iter().find(|place| self.holds_mark(place)).cloned()
    }

    fn holds_mark(&self, place: &Path) -> bool {
        DriveMarker::new(place, &self.drive_id).present()
    }

    fn unmarked(&self, places: &[PathBuf]) -> DriveSearch {
        self.volume_id
            .as_deref()
            .and_then(|volume| self.place_with_volume(places, volume))
            .map(DriveSearch::Unmarked)
            .unwrap_or(DriveSearch::Missing)
    }

    fn place_with_volume(&self, places: &[PathBuf], volume: &str) -> Option<PathBuf> {
        places
            .iter()
            .find(|place| self.unmarked_volume(place, volume))
            .cloned()
    }

    fn unmarked_volume(&self, place: &Path, volume: &str) -> bool {
        DriveMarker::read(place).is_none() && self.volume_of(place).as_deref() == Some(volume)
    }

    fn other_places(&self) -> Vec<PathBuf> {
        match self.saved.parent() {
            Some(parent) => Self::children(parent),
            None => Self::drive_roots(),
        }
    }

    fn children(parent: &Path) -> Vec<PathBuf> {
        fs::read_dir(parent)
            .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
            .unwrap_or_default()
    }

    #[cfg(windows)]
    fn drive_roots() -> Vec<PathBuf> {
        crate::DriveLetters::usable()
    }

    #[cfg(not(windows))]
    fn drive_roots() -> Vec<PathBuf> {
        Vec::new()
    }
}
