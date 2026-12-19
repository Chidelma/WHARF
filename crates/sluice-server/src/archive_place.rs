use std::path::{Path, PathBuf};

use sluice_core::SparseBundle;

use crate::{BrowseError, ContainerLibrary, DriveFile, DriveFolder};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivePlace {
    pub file: PathBuf,
    pub inner: String,
}

impl ArchivePlace {
    const SEPARATOR: char = '/';

    pub fn find(root: &Path, path: &str) -> Result<Option<Self>, BrowseError> {
        Self::ends(path)
            .filter(|end| ContainerLibrary::opens(&path[..*end]))
            .find_map(|end| Self::at(root, path, end))
            .transpose()
    }

    pub fn find_inside(root: &Path, path: &str) -> Result<Option<Self>, BrowseError> {
        Ok(Self::find(root, path)?.filter(|place| !place.inner.is_empty()))
    }

    pub fn is_whole_bundle(&self) -> bool {
        self.inner.is_empty() && self.file.is_dir()
    }

    fn ends(path: &str) -> impl Iterator<Item = usize> {
        path.match_indices(Self::SEPARATOR)
            .map(|(end, _)| end)
            .chain([path.len()])
    }

    fn at(root: &Path, path: &str, end: usize) -> Option<Result<Self, BrowseError>> {
        let inner = path[end..].trim_start_matches(Self::SEPARATOR).to_string();
        match DriveFile::resolve(root, &path[..end]) {
            Ok(file) => Some(Ok(Self { file, inner })),
            Err(BrowseError::NotAFile) => Self::in_bundle(root, &path[..end], inner).map(Ok),
            Err(error) => Some(Err(error)),
        }
    }

    fn in_bundle(root: &Path, path: &str, inner: String) -> Option<Self> {
        DriveFolder::resolve(root, path)
            .ok()
            .filter(|folder| SparseBundle::is_bundle(folder))
            .map(|file| Self { file, inner })
    }
}
