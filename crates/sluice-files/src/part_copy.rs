use std::fs;
use std::path::{Path, PathBuf};

use crate::{CopySource, FileError, TransferProgress};

pub struct PartCopy {
    path: PathBuf,
}

impl PartCopy {
    const ENDING: &'static str = ".sluice-part";

    pub fn make(
        reader: &dyn CopySource,
        source: &Path,
        folder: &Path,
        progress: &TransferProgress,
    ) -> Result<Self, FileError> {
        let id = uuid::Uuid::new_v4().simple();
        let part = Self {
            path: folder.join(format!(".{id}{}", Self::ENDING)),
        };
        reader
            .copy_into(source, &part.path, progress)
            .inspect_err(|_| part.remove())?;
        Ok(part)
    }

    pub fn place(&self, target: &Path) -> Result<(), FileError> {
        Ok(fs::rename(&self.path, target)?)
    }

    pub fn remove(&self) {
        Self::remove_item(&self.path).ok();
    }

    pub fn remove_item(path: &Path) -> std::io::Result<()> {
        match fs::symlink_metadata(path)?.is_dir() {
            true => fs::remove_dir_all(path),
            false => fs::remove_file(path),
        }
    }
}
