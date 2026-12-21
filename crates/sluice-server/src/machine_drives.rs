use std::path::PathBuf;
use std::sync::Arc;

use sluice_volumes::{MountEntry, MountTable, Volume, VolumeList};

use crate::{BrowseError, DriveKey};

#[derive(Clone)]
pub struct MachineDrives {
    list: Arc<dyn Fn() -> Vec<Volume> + Send + Sync>,
    mounts: Arc<dyn Fn() -> Vec<MountEntry> + Send + Sync>,
}

impl MachineDrives {
    pub fn system() -> Self {
        Self {
            list: Arc::new(VolumeList::read_machine),
            mounts: Arc::new(MountTable::read_machine),
        }
    }

    pub fn fixed(volumes: Vec<Volume>) -> Self {
        let mounts: Vec<MountEntry> = volumes
            .iter()
            .map(|volume| MountEntry {
                name: volume.name.clone(),
                path: volume.path.clone(),
            })
            .collect();
        Self {
            list: Arc::new(move || volumes.clone()),
            mounts: Arc::new(move || mounts.clone()),
        }
    }

    pub fn read(&self) -> Vec<Volume> {
        (self.list)()
    }

    pub fn root(&self, id: &str) -> Result<PathBuf, BrowseError> {
        self.find(id).map(|mount| mount.path)
    }

    pub fn name_of(&self, id: &str) -> Result<String, BrowseError> {
        self.find(id).map(|mount| mount.name)
    }

    fn find(&self, id: &str) -> Result<MountEntry, BrowseError> {
        (self.mounts)()
            .into_iter()
            .find(|mount| DriveKey::of(&mount.path) == id)
            .ok_or(BrowseError::NoSuchDrive)
    }
}

impl Default for MachineDrives {
    fn default() -> Self {
        Self::fixed(Vec::new())
    }
}
