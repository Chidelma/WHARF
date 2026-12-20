use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use sluice_accounts::AccountStore;
use sluice_volumes::Volume;

use crate::{
    AdminNetwork, BrowseError, BucketNamer, ConfigFile, DriveAccess, DriveKey, DriveView,
    NetworkFolders, PeopleBoard, PeoplePlaces, PeopleSource, ServerConfig, SharedDrive,
};

pub struct DriveCatalog {
    drives: RwLock<Vec<SharedDrive>>,
    folders: NetworkFolders,
    admin_from: Vec<AdminNetwork>,
    config: Option<PathBuf>,
    people: Arc<PeopleBoard>,
    people_from: Option<PeopleSource>,
}

impl DriveCatalog {
    const NO_FILE: &'static str = "This server has no settings file to save shared drives in.";

    pub fn new(config: ServerConfig, folders: NetworkFolders) -> Self {
        Self {
            drives: RwLock::new(config.shared_drives),
            people: Arc::new(PeopleBoard::new(
                AccountStore::default(),
                PeoplePlaces::default(),
                folders.clone(),
            )),
            folders,
            admin_from: config.admin_from,
            config: None,
            people_from: config.people_from,
        }
    }

    pub fn with_file(self, path: PathBuf) -> Self {
        Self {
            config: Some(path),
            ..self
        }
    }

    pub fn with_people(self, people: PeopleBoard) -> Self {
        Self {
            people: Arc::new(people),
            ..self
        }
    }

    pub fn people(&self) -> Arc<PeopleBoard> {
        Arc::clone(&self.people)
    }

    pub fn people_from(&self) -> Option<&PeopleSource> {
        self.people_from.as_ref()
    }

    pub fn check_joining(&self) -> Result<(), BrowseError> {
        match self.people_from {
            Some(_) => Err(BrowseError::JoinThroughNetwork),
            None => Ok(()),
        }
    }

    pub fn keep_vaults_on(&self, id: &str) -> Result<(), BrowseError> {
        let places = PeoplePlaces::on_drive(&self.writable_root(id)?);
        let path = self.config_path()?;
        self.people
            .move_to(&places, &|places| ConfigFile::save_vaults(path, places))
    }

    pub fn share(&self, volume: &Volume, access: DriveAccess) -> Result<(), BrowseError> {
        let mut drives = self.write();
        let drive = SharedDrive {
            path: volume.path.clone(),
            bucket: Self::bucket_for(volume, &drives),
            access,
        };
        self.change(&mut drives, &|kept| Self::place(kept, &drive))
    }

    pub fn stop_sharing(&self, id: &str) -> Result<(), BrowseError> {
        let path = self.shared(id)?.path;
        let mut drives = self.write();
        self.change(&mut drives, &|kept| kept.retain(|drive| drive.path != path))
    }

    fn change(
        &self,
        drives: &mut Vec<SharedDrive>,
        change: &dyn Fn(&mut Vec<SharedDrive>),
    ) -> Result<(), BrowseError> {
        ConfigFile::change_drives(self.config_path()?, change)?;
        change(drives);
        Ok(())
    }

    fn config_path(&self) -> Result<&Path, BrowseError> {
        self.config
            .as_deref()
            .ok_or_else(|| BrowseError::BadSetting(String::from(Self::NO_FILE)))
    }

    fn place(drives: &mut Vec<SharedDrive>, drive: &SharedDrive) {
        let end = drives.len();
        let spot = drives
            .iter()
            .position(|kept| kept.path == drive.path)
            .unwrap_or(end);
        drives.splice(spot..end.min(spot + 1), [drive.clone()]);
    }

    fn bucket_for(volume: &Volume, drives: &[SharedDrive]) -> String {
        drives
            .iter()
            .find(|drive| drive.path == volume.path)
            .map(|drive| drive.bucket.clone())
            .unwrap_or_else(|| BucketNamer::free_name(&volume.name, drives))
    }

    pub fn may_change_settings(&self, address: IpAddr) -> bool {
        let address = address.to_canonical();
        [address.is_loopback(), self.listed_admin(address)].contains(&true)
    }

    fn listed_admin(&self, address: IpAddr) -> bool {
        self.admin_from
            .iter()
            .any(|network| network.contains(address))
    }

    pub fn views(&self, volumes: Vec<Volume>) -> Vec<DriveView> {
        volumes
            .into_iter()
            .map(|volume| self.view_of(volume))
            .collect()
    }

    pub fn shared_root(&self, id: &str) -> Result<PathBuf, BrowseError> {
        self.connected(id).map(|drive| drive.path)
    }

    pub fn writable_root(&self, id: &str) -> Result<PathBuf, BrowseError> {
        let drive = self.connected(id)?;
        Self::check_writable(&drive)?;
        Ok(drive.path)
    }

    pub fn name_of(&self, id: &str) -> Result<String, BrowseError> {
        let drive = self.shared(id)?;
        let name = drive
            .path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        Ok(name.unwrap_or_else(|| drive.bucket.clone()))
    }

    pub fn buckets(&self) -> Vec<SharedDrive> {
        self.read().clone()
    }

    pub fn connected_drives(&self) -> Vec<SharedDrive> {
        self.buckets()
            .into_iter()
            .filter(|drive| self.folders.check(&drive.path).is_ok())
            .collect()
    }

    pub fn bucket(&self, name: &str) -> Result<SharedDrive, BrowseError> {
        self.connected_drives()
            .into_iter()
            .find(|drive| drive.bucket == name)
            .ok_or(BrowseError::NotShared)
    }

    pub fn writable_bucket(&self, name: &str) -> Result<SharedDrive, BrowseError> {
        let drive = self.bucket(name)?;
        Self::check_writable(&drive)?;
        Ok(drive)
    }

    pub fn id_of(&self, path: &Path) -> String {
        let real = Self::real(path);
        self.buckets()
            .iter()
            .find(|drive| Self::real(&drive.path) == real)
            .map_or_else(|| DriveKey::of(path), |drive| DriveKey::of(&drive.path))
    }

    fn real(path: &Path) -> PathBuf {
        fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    }

    fn connected(&self, id: &str) -> Result<SharedDrive, BrowseError> {
        let drive = self.shared(id)?;
        self.folders.check(&drive.path)?;
        Ok(drive)
    }

    fn shared(&self, id: &str) -> Result<SharedDrive, BrowseError> {
        self.read()
            .iter()
            .find(|drive| DriveKey::of(&drive.path) == id)
            .cloned()
            .or_else(|| self.people.home(id))
            .ok_or(BrowseError::NotShared)
    }

    fn check_writable(drive: &SharedDrive) -> Result<(), BrowseError> {
        match drive.access {
            DriveAccess::ReadWrite => Ok(()),
            DriveAccess::ReadOnly => Err(BrowseError::ReadOnly),
        }
    }

    fn view_of(&self, volume: Volume) -> DriveView {
        DriveView {
            id: DriveKey::of(&volume.path),
            path: volume.path.display().to_string(),
            shared: self.is_shared(&volume.path),
            writable: self.is_writable(&volume.path),
            total_bytes: volume.space.map(|space| space.total_bytes),
            free_bytes: volume.space.map(|space| space.free_bytes),
            name: volume.name,
            vault: false,
            place: None,
        }
    }

    fn is_writable(&self, path: &Path) -> bool {
        self.read()
            .iter()
            .any(|drive| drive.path == path && drive.access == DriveAccess::ReadWrite)
    }

    fn is_shared(&self, path: &Path) -> bool {
        self.read().iter().any(|drive| drive.path == path)
    }

    fn read(&self) -> RwLockReadGuard<'_, Vec<SharedDrive>> {
        self.drives
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn write(&self) -> RwLockWriteGuard<'_, Vec<SharedDrive>> {
        self.drives
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
