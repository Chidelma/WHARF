use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::S3Error;

pub struct S3Folders;

impl S3Folders {
    pub fn make(root: &Path, segments: &[&str]) -> Result<PathBuf, S3Error> {
        let mut folder = root.to_path_buf();
        for segment in segments {
            folder = folder.join(segment);
            Self::ensure(&folder)?;
        }
        Ok(folder)
    }

    fn ensure(folder: &Path) -> Result<(), S3Error> {
        match fs::symlink_metadata(folder) {
            Ok(metadata) => Self::real_folder(metadata.is_dir()),
            Err(error) if error.kind() == ErrorKind::NotFound => Self::created(folder),
            Err(error) => Err(S3Error::from(error)),
        }
    }

    fn real_folder(is_folder: bool) -> Result<(), S3Error> {
        match is_folder {
            true => Ok(()),
            false => Err(S3Error::NameInUse(String::from(
                "A file or link is in the place of a folder in this key.",
            ))),
        }
    }

    fn created(folder: &Path) -> Result<(), S3Error> {
        match fs::create_dir(folder) {
            Err(error) if error.kind() != ErrorKind::AlreadyExists => Err(S3Error::from(error)),
            _ => Ok(()),
        }
    }
}
