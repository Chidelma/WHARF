use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use crate::{CopySource, DiskSource, FileError, PartCopy, TransferProgress};

pub struct Relocation;

impl Relocation {
    pub fn run(from: &Path, to: &Path) -> Result<(), FileError> {
        match fs::rename(from, to) {
            Err(error) if error.kind() == ErrorKind::CrossesDevices => Self::copy(from, to, error),
            renamed => Ok(renamed?),
        }
    }

    fn copy(from: &Path, to: &Path, error: io::Error) -> Result<(), FileError> {
        match Self::can_copy_all(from) {
            true => Self::copy_then_remove(from, to),
            false => Err(error.into()),
        }
    }

    pub fn copy_then_remove(from: &Path, to: &Path) -> Result<(), FileError> {
        DiskSource
            .copy_into(from, to, &TransferProgress::default())
            .inspect_err(|_| drop(PartCopy::remove_item(to)))?;
        Ok(PartCopy::remove_item(from)?)
    }

    pub fn can_copy_all(path: &Path) -> bool {
        let kind = fs::symlink_metadata(path).map(|metadata| metadata.file_type());
        kind.is_ok_and(|kind| kind.is_file() || (kind.is_dir() && Self::can_copy_inside(path)))
    }

    fn can_copy_inside(folder: &Path) -> bool {
        fs::read_dir(folder).is_ok_and(|mut entries| {
            entries.all(|entry| entry.is_ok_and(|entry| Self::can_copy_all(&entry.path())))
        })
    }
}
