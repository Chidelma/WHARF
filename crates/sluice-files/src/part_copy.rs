use std::fs::{self, File};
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
        let part = Self::new(folder);
        reader
            .copy_into(source, &part.path, progress)
            .inspect_err(|_| part.remove())?;
        Ok(part)
    }

    pub fn can_rename(from: &Path, to: &Path) -> bool {
        let (probe, moved) = (Self::new(from), Self::new(to));
        let renamed =
            File::create_new(&probe.path).and_then(|_| fs::rename(&probe.path, &moved.path));
        [&probe, &moved].into_iter().for_each(Self::remove);
        renamed.is_ok()
    }

    fn new(folder: &Path) -> Self {
        let id = uuid::Uuid::new_v4().simple();
        Self {
            path: folder.join(format!(".{id}{}", Self::ENDING)),
        }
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
