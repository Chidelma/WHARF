use std::fs::{self, Metadata};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use wharf_core::{LocalFile, RelativePath};

use crate::file_stamp::FileStamp;
use crate::folder_walk::FolderWalk;
use crate::{IgnoreRules, LocalScan, ScanError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalRoot {
    root: PathBuf,
}

impl LocalRoot {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn path_of(&self, path: &RelativePath) -> PathBuf {
        path.segments()
            .fold(self.root.clone(), |folder, part| folder.join(part))
    }

    pub fn scan(&self, rules: &IgnoreRules) -> Result<LocalScan, ScanError> {
        FolderWalk::run(&self.root, rules)
    }

    pub fn stat(&self, path: &RelativePath) -> Result<Option<LocalFile>, ScanError> {
        let location = self.path_of(path);
        Self::file_or_none(&location, fs::symlink_metadata(&location))
    }

    fn file_or_none(
        location: &Path,
        result: io::Result<Metadata>,
    ) -> Result<Option<LocalFile>, ScanError> {
        match result {
            Ok(metadata) if metadata.is_file() => Ok(Some(FileStamp::of(&metadata))),
            Ok(_) => Ok(None),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(ScanError::io(location, error)),
        }
    }
}
