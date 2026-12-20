use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use sluice_files::{DriveRoot, FileError, ItemPath};

use crate::{ObjectNotes, S3Error, S3Key};

pub struct S3Deleter;

impl S3Deleter {
    pub fn delete(root: &DriveRoot, key: &str) -> Result<(), S3Error> {
        let parsed = S3Key::parse(key);
        let Ok(parsed) = parsed else {
            return Ok(());
        };
        let path = parsed.all_segments().join("/");
        match S3Key::is_folder(key) {
            true => Self::remove_empty_folder(root, &path),
            false => Self::remove_key(root, &path),
        }
    }

    fn remove_empty_folder(root: &DriveRoot, path: &str) -> Result<(), S3Error> {
        let folder = root.folder(path);
        folder
            .iter()
            .for_each(|folder| Self::clear_empty(root.real(), folder));
        Ok(())
    }

    fn remove_key(root: &DriveRoot, path: &str) -> Result<(), S3Error> {
        match root.item(path) {
            Ok(item) => Self::remove_when_file(root, &item),
            Err(error) => Self::gone_is_fine(error),
        }
    }

    fn remove_when_file(root: &DriveRoot, item: &ItemPath) -> Result<(), S3Error> {
        let file = item.full();
        let is_file = fs::symlink_metadata(&file).is_ok_and(|metadata| metadata.is_file());
        match is_file {
            true => Self::remove_file(root.real(), &file),
            false => Ok(()),
        }
    }

    fn remove_file(root: &Path, file: &Path) -> Result<(), S3Error> {
        fs::remove_file(file).or_else(Self::missing_is_fine)?;
        ObjectNotes::of(root).forget(file);
        Self::clear_empty(root, file.parent().unwrap_or(root));
        Ok(())
    }

    fn clear_empty(root: &Path, folder: &Path) {
        folder
            .ancestors()
            .take_while(|folder| *folder != root && folder.starts_with(root))
            .all(|folder| fs::remove_dir(folder).is_ok());
    }

    fn missing_is_fine(error: std::io::Error) -> std::io::Result<()> {
        match error.kind() {
            ErrorKind::NotFound => Ok(()),
            _ => Err(error),
        }
    }

    fn gone_is_fine(error: FileError) -> Result<(), S3Error> {
        match error {
            FileError::NotFound | FileError::NotAFolder | FileError::BadPath => Ok(()),
            other => Err(S3Error::from(other)),
        }
    }
}
