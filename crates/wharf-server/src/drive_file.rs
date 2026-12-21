use std::path::{Path, PathBuf};

use wharf_files::ItemName;

use crate::{BrowseError, DriveFolder};

pub struct DriveFile;

impl DriveFile {
    pub fn resolve(root: &Path, path: &str) -> Result<PathBuf, BrowseError> {
        Self::not_own(path)?;
        Self::file(DriveFolder::item(root, path)?)
    }

    fn not_own(path: &str) -> Result<(), BrowseError> {
        match path.split('/').any(ItemName::is_own) {
            true => Err(BrowseError::NotFound),
            false => Ok(()),
        }
    }

    fn file(real: PathBuf) -> Result<PathBuf, BrowseError> {
        match real.is_file() {
            true => Ok(real),
            false => Err(BrowseError::NotAFile),
        }
    }
}
