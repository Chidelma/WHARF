use std::path::{Path, PathBuf};

use sluice_archives::ArchiveLibrary;

use crate::{BrowseError, DriveFile};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivePlace {
    pub file: PathBuf,
    pub inner: String,
}

impl ArchivePlace {
    const SEPARATOR: char = '/';

    pub fn find(root: &Path, path: &str) -> Result<Option<Self>, BrowseError> {
        Self::ends(path)
            .filter(|end| ArchiveLibrary::opens(&path[..*end]))
            .find_map(|end| Self::at(root, path, end))
            .transpose()
    }

    pub fn find_inside(root: &Path, path: &str) -> Result<Option<Self>, BrowseError> {
        Ok(Self::find(root, path)?.filter(|place| !place.inner.is_empty()))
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
            Err(BrowseError::NotAFile) => None,
            Err(error) => Some(Err(error)),
        }
    }
}
