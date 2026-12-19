use std::fmt::Display;
use std::io::Write;
use std::ops::Range;

use hadris_fs::sync::{FileSystem, Volume};
use hadris_fs::{DateTime, ErrorKind, FileType, Metadata, OpenOptions};
use sluice_archives::{ArchiveError, LocalTime, ReadTree, TreeEntry};

use crate::NamedTree;

pub struct VolumeTree<F> {
    volume: Volume<F>,
}

impl<F: FileSystem + Send + 'static> VolumeTree<F>
where
    F::DeviceError: Display,
{
    const CHUNK_BYTES: u64 = 256 * 1024;
    const LABEL_BYTES: usize = 512;
    const SHOWN: [FileType; 2] = [FileType::Dir, FileType::File];

    pub fn named(mut system: F) -> NamedTree {
        let mut label = vec![0; Self::LABEL_BYTES];
        let name = system.label(&mut label).ok().flatten().unwrap_or_default();
        NamedTree {
            name: name.trim().to_string(),
            tree: Box::new(Self {
                volume: Volume::new(system),
            }),
        }
    }

    fn entry_of(name: String, metadata: &Metadata) -> TreeEntry {
        let folder = metadata.file_type() == FileType::Dir;
        TreeEntry {
            name,
            folder,
            size_bytes: [metadata.len(), 0][usize::from(folder)],
            modified_seconds: metadata.modified().and_then(Self::seconds),
        }
    }

    fn seconds(time: DateTime) -> Option<u64> {
        match time.utc_offset_minutes() {
            Some(_) => u64::try_from(time.unix_seconds()).ok(),
            None => Self::local(time),
        }
    }

    fn local(time: DateTime) -> Option<u64> {
        let (date, time) = time.to_civil();
        LocalTime::seconds(
            (date.year(), date.month(), date.day()),
            (time.hour(), time.minute(), time.second()),
        )
    }

    fn rooted(path: &str) -> String {
        format!("/{path}")
    }

    fn error(error: hadris_io::Error<F::DeviceError>) -> ArchiveError {
        match error.kind() {
            ErrorKind::NotFound => ArchiveError::NotFound,
            ErrorKind::NotADirectory => ArchiveError::NotAFolder,
            ErrorKind::IsADirectory => ArchiveError::NotAFile,
            _ => ArchiveError::Unreadable(error.to_string()),
        }
    }
}

impl<F: FileSystem + Send + 'static> ReadTree for VolumeTree<F>
where
    F::DeviceError: Display,
{
    fn list(&mut self, folder: &str) -> Result<Vec<TreeEntry>, ArchiveError> {
        let mut entries = Vec::new();
        for entry in self
            .volume
            .read_dir(Self::rooted(folder))
            .map_err(Self::error)?
        {
            let entry = entry.map_err(Self::error)?;
            let name = String::from_utf8_lossy(entry.name().as_bytes()).into_owned();
            let shown = Self::SHOWN.contains(&entry.file_type());
            entries.extend(shown.then(|| Self::entry_of(name, entry.metadata())));
        }
        Ok(entries)
    }

    fn find(&mut self, path: &str) -> Result<TreeEntry, ArchiveError> {
        let metadata = self
            .volume
            .symlink_metadata(Self::rooted(path))
            .map_err(Self::error)?;
        let name = path.rsplit('/').next().unwrap_or_default().to_string();
        Self::SHOWN
            .contains(&metadata.file_type())
            .then(|| Self::entry_of(name, &metadata))
            .ok_or(ArchiveError::NotFound)
    }

    fn copy(
        &mut self,
        path: &str,
        part: Range<u64>,
        out: &mut dyn Write,
    ) -> Result<(), ArchiveError> {
        let file = self
            .volume
            .open(Self::rooted(path), OpenOptions::new().read())
            .map_err(Self::error)?;
        let mut position = part.start;
        let mut buffer = vec![0; Self::CHUNK_BYTES as usize];
        while position < part.end {
            let wanted = (part.end - position).min(Self::CHUNK_BYTES) as usize;
            let count = file
                .read_at(position, &mut buffer[..wanted])
                .map_err(Self::error)?;
            out.write_all(&buffer[..count])?;
            position += (count > 0)
                .then_some(count as u64)
                .ok_or(ArchiveError::Unreadable(String::from(
                    "the file inside ends too early",
                )))?;
        }
        Ok(())
    }
}
