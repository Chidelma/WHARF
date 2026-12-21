use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use wharf_core::RelativePath;

use crate::BrowseError;

pub struct DriveFolder;

impl DriveFolder {
    pub fn resolve(root: &Path, path: &str) -> Result<PathBuf, BrowseError> {
        Self::folder(Self::item(root, path)?)
    }

    pub fn item(root: &Path, path: &str) -> Result<PathBuf, BrowseError> {
        let wanted = Self::joined(root, path)?;
        let real_root = Self::real(root)?;
        let real = Self::real(&wanted)?;
        Self::inside(&real, &real_root)?;
        Ok(real)
    }

    fn joined(root: &Path, path: &str) -> Result<PathBuf, BrowseError> {
        match path.is_empty() {
            true => Ok(root.to_path_buf()),
            false => Self::below(root, path),
        }
    }

    fn below(root: &Path, path: &str) -> Result<PathBuf, BrowseError> {
        let relative = RelativePath::parse(path).map_err(|_| BrowseError::BadPath)?;
        Ok(relative
            .segments()
            .fold(root.to_path_buf(), |folder, part| folder.join(part)))
    }

    fn real(path: &Path) -> Result<PathBuf, BrowseError> {
        fs::canonicalize(path).map_err(|error| Self::error_of(error.kind()))
    }

    fn error_of(kind: ErrorKind) -> BrowseError {
        match kind {
            ErrorKind::NotFound => BrowseError::NotFound,
            other => BrowseError::Unreadable(other.to_string()),
        }
    }

    fn inside(real: &Path, real_root: &Path) -> Result<(), BrowseError> {
        real.starts_with(real_root)
            .then_some(())
            .ok_or(BrowseError::OutsideDrive)
    }

    fn folder(real: PathBuf) -> Result<PathBuf, BrowseError> {
        match real.is_dir() {
            true => Ok(real),
            false => Err(BrowseError::NotAFolder),
        }
    }
}
