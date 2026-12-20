use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use sluice_accounts::AccountError;

pub struct VaultFolder;

impl VaultFolder {
    const NAME: &'static str = "Vaults";

    pub fn on_drive(drive: &Path) -> PathBuf {
        drive.join(Self::NAME)
    }

    pub fn of(drive: &Path, person: &str) -> PathBuf {
        Self::on_drive(drive).join(person)
    }

    pub fn make_new(drives: &[PathBuf], person: &str) -> Result<(), AccountError> {
        drives
            .iter()
            .try_for_each(|drive| Self::open(drive, person))
            .inspect_err(|_| Self::take_back(drives, person))
    }

    pub fn open(drive: &Path, person: &str) -> Result<(), AccountError> {
        Self::make(&Self::on_drive(drive))?;
        Self::make(&Self::of(drive, person))
    }

    fn make(folder: &Path) -> Result<(), AccountError> {
        match fs::create_dir(folder) {
            Err(error) if error.kind() != ErrorKind::AlreadyExists => Err(AccountError::NotSaved(
                format!("the vault folder cannot be made: {error}"),
            )),
            _ => Ok(()),
        }
    }

    pub fn take_back(drives: &[PathBuf], person: &str) {
        drives
            .iter()
            .for_each(|drive| drop(fs::remove_dir(Self::of(drive, person))));
    }

    pub fn check_unused(drives: &[PathBuf], person: &str) -> Result<(), AccountError> {
        let used = drives
            .iter()
            .any(|drive| Self::of(drive, person).symlink_metadata().is_ok());
        match used {
            true => Err(AccountError::NameTaken),
            false => Ok(()),
        }
    }
}
