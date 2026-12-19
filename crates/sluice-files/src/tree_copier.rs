use std::fs;
use std::path::Path;

use crate::{CopySource, FileError, TransferProgress};

pub struct TreeCopier<'a> {
    pub source: &'a dyn CopySource,
    pub progress: &'a TransferProgress,
}

impl TreeCopier<'_> {
    const PART_SUFFIX: &'static str = ".sluice-part";

    pub fn copy(&self, source: &Path, folder: &Path, name: &str) -> Result<(), FileError> {
        let part = folder.join(format!(".{name}{}", Self::PART_SUFFIX));
        let copied = self.source.copy_into(source, &part, self.progress);
        Self::finish(copied, &part, &folder.join(name))
    }

    fn finish(copied: Result<(), FileError>, part: &Path, target: &Path) -> Result<(), FileError> {
        match copied {
            Ok(()) => Ok(fs::rename(part, target)?),
            Err(error) => Self::clean(part, error),
        }
    }

    fn clean(part: &Path, error: FileError) -> Result<(), FileError> {
        let metadata = fs::symlink_metadata(part);
        metadata
            .map(|metadata| Self::remove(part, metadata.is_dir()))
            .ok();
        Err(error)
    }

    fn remove(path: &Path, folder: bool) -> std::io::Result<()> {
        match folder {
            true => fs::remove_dir_all(path),
            false => fs::remove_file(path),
        }
    }
}
