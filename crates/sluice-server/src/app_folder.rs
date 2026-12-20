use std::fs;
use std::path::{Path, PathBuf};

use sluice_accounts::AccountError;

pub struct AppFolder;

impl AppFolder {
    const NAME: &'static str = "Apps";

    pub fn of(drive: &Path, app: &str) -> PathBuf {
        drive.join(Self::NAME).join(app)
    }

    pub fn make_new(drive: &Path, app: &str) -> Result<(), AccountError> {
        let folder = Self::of(drive, app);
        fs::create_dir_all(&folder).map_err(Self::not_made)?;
        let empty = Self::is_empty(&folder).map_err(Self::not_made)?;
        empty
            .then_some(())
            .ok_or_else(|| AccountError::AppFolderInUse(app.to_string()))
    }

    fn is_empty(folder: &Path) -> std::io::Result<bool> {
        let real = fs::symlink_metadata(folder)?.is_dir();
        Ok(real && fs::read_dir(folder)?.next().is_none())
    }

    fn not_made(error: std::io::Error) -> AccountError {
        AccountError::NotSaved(format!("the folder of the app cannot be made: {error}"))
    }
}
