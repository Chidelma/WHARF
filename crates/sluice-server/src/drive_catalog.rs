use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use sluice_accounts::{AccountError, AccountStore, ShareStore};
use sluice_volumes::Volume;

use crate::{
    AdminNetwork, BrowseError, BucketNamer, ConfigFile, DriveAccess, DriveKey, DriveView,
    NetworkFolders, PeopleBoard, PeopleLimits, PeopleSetup, PeopleSource, ServerConfig,
    ShareKeeper, SharedDrive, VaultFolder, Visitor,
};

pub struct DriveCatalog {
    drives: RwLock<Vec<SharedDrive>>,
    folders: NetworkFolders,
    admin_from: Vec<AdminNetwork>,
    config: Option<PathBuf>,
    people: Arc<PeopleBoard>,
    setup: RwLock<PeopleSetup>,
    people_from: Option<PeopleSource>,
}

impl DriveCatalog {
    const NO_FILE: &'static str = "This server has no settings file to save shared drives in.";

    pub fn new(config: ServerConfig, folders: NetworkFolders) -> Self {
        Self {
            drives: RwLock::new(config.shared_drives),
            people: Arc::new(PeopleBoard::new(
                AccountStore::default(),
                ShareStore::default(),
            )),
            setup: RwLock::new(config.people),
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

    pub fn join(&self, name: &str, password: &str) -> Result<String, BrowseError> {
        self.check_joining()?;
        let drives = self.setup().drives;
        self.check_all_connected(&drives)?;
        self.people
            .join(name, password, &drives, &self.known_drives())
    }

    pub fn network_visitor(&self, name: &str) -> Result<Visitor, BrowseError> {
        let drives: Vec<PathBuf> = self
            .people_drives()
            .into_iter()
            .map(|drive| drive.path)
            .collect();
        Self::check_any(&drives)?;
        self.people.network_visitor(name, &drives)
    }

    pub fn can_join(&self) -> bool {
        self.check_joining().is_ok() && !self.people_drives().is_empty()
    }

    fn check_all_connected(&self, drives: &[PathBuf]) -> Result<(), BrowseError> {
        Self::check_any(drives)?;
        drives
            .iter()
            .try_for_each(|drive| self.folders.check(drive))
            .map_err(|_| BrowseError::DriveAway)
    }

    fn check_any(drives: &[PathBuf]) -> Result<(), BrowseError> {
        match drives.is_empty() {
            true => Err(BrowseError::NoVaults),
            false => Ok(()),
        }
    }

    pub fn limits(&self) -> PeopleLimits {
        self.setup().limits
    }

    pub fn setup(&self) -> PeopleSetup {
        self.setup
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn set_limits(&self, limits: PeopleLimits) -> Result<(), BrowseError> {
        self.change_setup(&|setup| setup.limits = limits)
    }

    pub fn open_for_people(&self, volume: &Volume) -> Result<(), BrowseError> {
        self.folders.check(&volume.path)?;
        Self::make_vaults_folder(&volume.path)?;
        self.share(volume, DriveAccess::ReadWrite)?;
        self.change_setup(&|setup| setup.open(&volume.path))
    }

    pub fn close_for_people(&self, id: &str) -> Result<(), BrowseError> {
        self.change_setup(&|setup| setup.drives.retain(|drive| DriveKey::of(drive) != id))
    }

    fn make_vaults_folder(drive: &Path) -> Result<(), BrowseError> {
        fs::create_dir_all(VaultFolder::on_drive(drive)).map_err(|error| {
            let text = format!("the Vaults folder cannot be made: {error}");
            AccountError::NotSaved(text).into()
        })
    }

    fn change_setup(&self, change: &dyn Fn(&mut PeopleSetup)) -> Result<(), BrowseError> {
        let mut setup = self.setup.write().unwrap_or_else(PoisonError::into_inner);
        let mut next = setup.clone();
        change(&mut next);
        ConfigFile::save_people(self.config_path()?, &next)?;
        *setup = next;
        Ok(())
    }

    pub fn people_drives(&self) -> Vec<SharedDrive> {
        let setup = self.setup();
        self.connected_drives()
            .into_iter()
            .filter(|drive| setup.is_open(&drive.path))
            .collect()
    }

    pub fn people_drive(&self, id: &str) -> Result<SharedDrive, BrowseError> {
        let drive = self.connected(id)?;
        match self.setup().is_open(&drive.path) {
            true => Ok(drive),
            false => Err(BrowseError::NotShared),
        }
    }

    pub fn share_keeper(&self) -> ShareKeeper {
        let drives = self.known_drives().into_iter();
        let drives = drives.map(|drive| (DriveKey::of(&drive), drive)).collect();
        ShareKeeper::new(self.people(), drives)
    }

    fn known_drives(&self) -> Vec<PathBuf> {
        let shared = self.buckets().into_iter().map(|drive| drive.path);
        let mut drives = self.setup().drives;
        drives.extend(shared);
        drives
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
        self.close_when_open(&path)?;
        let mut drives = self.write();
        self.change(&mut drives, &|kept| kept.retain(|drive| drive.path != path))
    }

    fn close_when_open(&self, path: &Path) -> Result<(), BrowseError> {
        match self.setup().is_open(path) {
            true => self.change_setup(&|setup| setup.close(path)),
            false => Ok(()),
        }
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
            drive: DriveKey::of(&volume.path),
            drive_name: volume.name.clone(),
            open: self.setup().is_open(&volume.path),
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
