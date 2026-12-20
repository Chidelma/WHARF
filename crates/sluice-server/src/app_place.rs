use std::fs;
use std::path::PathBuf;

use sluice_accounts::App;
use sluice_files::DriveRoot;

use crate::{
    AppFolder, AppRoom, DriveAccess, PeopleLimits, S3Error, ServerState, SharedDrive, Spot,
};

#[derive(Clone)]
pub struct AppPlace {
    pub bucket: String,
    pub folder: PathBuf,
    access: DriveAccess,
    room: AppRoom,
}

impl AppPlace {
    pub fn open(state: &ServerState, app: App) -> Result<Self, S3Error> {
        let drives = state.catalog().connected_drives();
        let drive = drives
            .into_iter()
            .find(|drive| drive.path == app.drive)
            .ok_or(S3Error::DriveAway)?;
        let folder = AppFolder::of(&drive.path, &app.name);
        Self::make_missing(&folder, &drive)?;
        let limits = PeopleLimits {
            file_bytes: app.file_bytes,
            person_bytes: app.space_bytes,
        };
        let spot = Spot::in_vault(folder.clone(), "");
        Ok(Self {
            bucket: app.name,
            folder,
            access: drive.access,
            room: AppRoom::new(state.space_rule_of(limits), spot),
        })
    }

    pub fn check_bucket(&self, bucket: &str) -> Result<(), S3Error> {
        match self.bucket == bucket {
            true => Ok(()),
            false => Err(S3Error::AccessDenied),
        }
    }

    pub fn writable_root(&self) -> Result<DriveRoot, S3Error> {
        match self.access {
            DriveAccess::ReadWrite => Ok(DriveRoot::open(&self.folder)?),
            DriveAccess::ReadOnly => Err(S3Error::AccessDenied),
        }
    }

    pub fn room(&self) -> AppRoom {
        self.room.clone()
    }

    fn make_missing(folder: &PathBuf, drive: &SharedDrive) -> Result<(), S3Error> {
        let needed = drive.access == DriveAccess::ReadWrite && !folder.is_dir();
        match needed {
            true => Ok(fs::create_dir_all(folder)?),
            false => Ok(()),
        }
    }
}
