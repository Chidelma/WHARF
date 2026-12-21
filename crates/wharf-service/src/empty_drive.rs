use std::ffi::OsString;
use std::fs;
use std::path::Path;

use crate::{RestoreMark, ServiceError};

pub struct EmptyDrive;

impl EmptyDrive {
    const SYSTEM_NAMES: [&'static str; 13] = [
        ".DS_Store",
        ".Spotlight-V100",
        ".fseventsd",
        ".Trashes",
        ".TemporaryItems",
        ".DocumentRevisions-V100",
        ".VolumeIcon.icns",
        "._.DS_Store",
        "._.Trashes",
        "System Volume Information",
        "$RECYCLE.BIN",
        "lost+found",
        RestoreMark::FILE_NAME,
    ];

    pub fn check(drive: &Path, pair_id: &str) -> Result<(), ServiceError> {
        let names = Self::user_names(drive)?;
        let resuming = RestoreMark::new(drive, pair_id).present();
        Self::refuse_when(Self::full(&names, resuming), drive)
    }

    fn full(names: &[OsString], resuming: bool) -> bool {
        if resuming {
            return false;
        }
        !names.is_empty()
    }

    fn user_names(drive: &Path) -> Result<Vec<OsString>, ServiceError> {
        let entries = fs::read_dir(drive)
            .map_err(|_| ServiceError::MissingDrive(drive.display().to_string()))?;
        Ok(entries
            .flatten()
            .map(|entry| entry.file_name())
            .filter(|name| !Self::is_system(name))
            .collect())
    }

    fn is_system(name: &OsString) -> bool {
        Self::SYSTEM_NAMES.iter().any(|system| name == system)
    }

    fn refuse_when(full: bool, drive: &Path) -> Result<(), ServiceError> {
        match full {
            true => Err(ServiceError::DriveNotEmpty(drive.display().to_string())),
            false => Ok(()),
        }
    }
}
