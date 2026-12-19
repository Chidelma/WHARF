use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::Path;

use crate::{CopySource, FileError, ProgressFile, TransferProgress};

pub struct DiskSource;

impl DiskSource {
    const CHUNK_BYTES: usize = 1024 * 1024;

    fn size_with(path: &Path, metadata: &fs::Metadata) -> u64 {
        match metadata.is_dir() {
            true => Self::folder_size(path),
            false => Self::file_size(metadata),
        }
    }

    fn file_size(metadata: &fs::Metadata) -> u64 {
        match metadata.is_file() {
            true => metadata.len(),
            false => 0,
        }
    }

    fn folder_size(path: &Path) -> u64 {
        let entries = fs::read_dir(path).into_iter().flatten().flatten();
        entries.map(|entry| Self.size_of(&entry.path())).sum()
    }

    fn copy_folder(
        source: &Path,
        target: &Path,
        progress: &TransferProgress,
    ) -> Result<(), FileError> {
        fs::create_dir(target)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            Self.copy_into(&entry.path(), &target.join(entry.file_name()), progress)?;
        }
        Ok(())
    }

    fn copy_file(
        source: &Path,
        target: &Path,
        progress: &TransferProgress,
    ) -> Result<(), FileError> {
        let mut reader = BufReader::with_capacity(Self::CHUNK_BYTES, File::open(source)?);
        let mut writer = ProgressFile::create(target, progress)?;
        let copied = io::copy(&mut reader, &mut writer).map(drop);
        writer.finish(copied)
    }
}

impl CopySource for DiskSource {
    fn size_of(&self, path: &Path) -> u64 {
        fs::symlink_metadata(path)
            .map(|metadata| Self::size_with(path, &metadata))
            .unwrap_or(0)
    }

    fn copy_into(
        &self,
        path: &Path,
        target: &Path,
        progress: &TransferProgress,
    ) -> Result<(), FileError> {
        let metadata = fs::symlink_metadata(path)?;
        match (metadata.is_dir(), metadata.is_file()) {
            (true, _) => Self::copy_folder(path, target, progress),
            (false, true) => Self::copy_file(path, target, progress),
            (false, false) => Ok(()),
        }
    }
}
