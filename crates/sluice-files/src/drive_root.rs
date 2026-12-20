use std::fs;
use std::path::{Path, PathBuf};

use sluice_core::{RelativePath, SparseBundle};

use crate::{FileError, ItemName, ItemPath};

#[derive(Debug, Clone)]
pub struct DriveRoot {
    real: PathBuf,
}

impl DriveRoot {
    const SEPARATOR: char = '/';

    pub fn open(root: &Path) -> Result<Self, FileError> {
        Ok(Self {
            real: fs::canonicalize(root)?,
        })
    }

    pub fn real(&self) -> &Path {
        &self.real
    }

    pub fn folder(&self, path: &str) -> Result<PathBuf, FileError> {
        let wanted = self.joined(path)?;
        let real = fs::canonicalize(wanted)?;
        self.inside(&real)?;
        Self::outside_bundle(&real)?;
        Self::directory(real)
    }

    pub fn item(&self, path: &str) -> Result<ItemPath, FileError> {
        let (parent, name) = Self::split(path)?;
        let folder = self.folder(parent)?;
        fs::symlink_metadata(folder.join(name))?;
        Ok(self.item_path(folder, parent, name))
    }

    pub fn new_item(&self, folder: &str, name: &str) -> Result<ItemPath, FileError> {
        let name = ItemName::check(name)?;
        let parent = self.folder(folder)?;
        Ok(self.item_path(parent, folder, name))
    }

    pub fn path_of(&self, path: &str) -> Result<PathBuf, FileError> {
        self.joined(path)
    }

    pub fn relative_of(&self, path: &Path) -> String {
        path.strip_prefix(&self.real)
            .map(Self::slashed)
            .unwrap_or_default()
    }

    fn item_path(&self, parent: PathBuf, folder: &str, name: &str) -> ItemPath {
        ItemPath {
            root: self.real.clone(),
            parent,
            name: name.to_string(),
            relative: Self::relative_join(folder, name),
        }
    }

    fn relative_join(folder: &str, name: &str) -> String {
        [folder, name]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("/")
    }

    fn slashed(path: &Path) -> String {
        path.components()
            .map(|part| part.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/")
    }

    fn split(path: &str) -> Result<(&str, &str), FileError> {
        RelativePath::parse(path).map_err(|_| FileError::BadPath)?;
        let (parent, name) = path.rsplit_once(Self::SEPARATOR).unwrap_or(("", path));
        ItemName::check(name)?;
        Ok((parent, name))
    }

    fn joined(&self, path: &str) -> Result<PathBuf, FileError> {
        match path.is_empty() {
            true => Ok(self.real.clone()),
            false => self.below(path),
        }
    }

    fn below(&self, path: &str) -> Result<PathBuf, FileError> {
        let relative = RelativePath::parse(path).map_err(|_| FileError::BadPath)?;
        Ok(relative
            .segments()
            .fold(self.real.clone(), |folder, part| folder.join(part)))
    }

    fn inside(&self, real: &Path) -> Result<(), FileError> {
        real.starts_with(&self.real)
            .then_some(())
            .ok_or(FileError::OutsideDrive)
    }

    fn outside_bundle(real: &Path) -> Result<(), FileError> {
        match SparseBundle::holds(real) {
            true => Err(FileError::InDiskImage),
            false => Ok(()),
        }
    }

    fn directory(real: PathBuf) -> Result<PathBuf, FileError> {
        match real.is_dir() {
            true => Ok(real),
            false => Err(FileError::NotAFolder),
        }
    }
}
