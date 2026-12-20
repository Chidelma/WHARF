use std::fs::{self, DirEntry, Metadata};
use std::path::Path;
use std::time::{Duration, SystemTime};

use crate::{FileError, ItemName, PartCopy};

pub struct UnfinishedWork;

impl UnfinishedWork {
    pub const KEEP: Duration = Duration::from_secs(86_400);

    pub fn remove_old(folder: &Path, now: SystemTime) -> Result<(), FileError> {
        fs::read_dir(folder)?
            .flatten()
            .try_for_each(|entry| Self::visit(&entry, now))
    }

    fn visit(entry: &DirEntry, now: SystemTime) -> Result<(), FileError> {
        let metadata = entry.metadata()?;
        let work = ItemName::is_work(&entry.file_name().to_string_lossy());
        match (work, metadata.is_dir()) {
            (true, _) => Self::remove_when_old(&entry.path(), &metadata, now),
            (false, true) => Self::remove_old(&entry.path(), now),
            (false, false) => Ok(()),
        }
    }

    fn remove_when_old(path: &Path, metadata: &Metadata, now: SystemTime) -> Result<(), FileError> {
        let age = now.duration_since(metadata.modified()?).unwrap_or_default();
        match age > Self::KEEP {
            true => Ok(PartCopy::remove_item(path)?),
            false => Ok(()),
        }
    }
}
