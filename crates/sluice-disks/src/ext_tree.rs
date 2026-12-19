use std::io::Write;
use std::ops::Range;

use ext4_view::{DirEntry, Ext4, Ext4Error, File, FileType, Metadata};
use sluice_archives::{ArchiveError, ReadTree, TreeEntry};

use crate::{DiskReader, ExtSource, NamedTree};

pub struct ExtTree {
    volume: Ext4,
}

impl ExtTree {
    const CHUNK_BYTES: u64 = 256 * 1024;
    const SHOWN: [FileType; 2] = [FileType::Directory, FileType::Regular];
    const DOTS: [&'static str; 2] = [".", ".."];

    pub fn open(reader: DiskReader) -> Result<NamedTree, ArchiveError> {
        let volume = Ext4::load(Box::new(ExtSource::new(reader))).map_err(Self::error)?;
        Ok(NamedTree {
            name: volume.label().to_str().unwrap_or_default().to_string(),
            tree: Box::new(Self { volume }),
        })
    }

    fn item(entry: &DirEntry) -> Result<Option<TreeEntry>, ArchiveError> {
        let name = entry.file_name().display().to_string();
        match Self::DOTS.contains(&name.as_str()) {
            true => Ok(None),
            false => Self::shown(name, &entry.metadata().map_err(Self::error)?),
        }
    }

    fn shown(name: String, metadata: &Metadata) -> Result<Option<TreeEntry>, ArchiveError> {
        Ok(Self::SHOWN
            .contains(&metadata.file_type())
            .then(|| Self::entry_of(name, metadata)))
    }

    fn entry_of(name: String, metadata: &Metadata) -> TreeEntry {
        TreeEntry {
            name,
            folder: metadata.is_dir(),
            size_bytes: [metadata.len(), 0][usize::from(metadata.is_dir())],
            modified_seconds: u64::try_from(metadata.modified().seconds()).ok(),
        }
    }

    fn rooted(path: &str) -> String {
        format!("/{path}")
    }

    fn copy_chunk(
        file: &mut File,
        buffer: &mut [u8],
        out: &mut dyn Write,
    ) -> Result<u64, ArchiveError> {
        let count = file.read_bytes(buffer).map_err(Self::error)?;
        out.write_all(&buffer[..count])?;
        Ok(count as u64)
    }

    fn error(error: Ext4Error) -> ArchiveError {
        match error {
            Ext4Error::NotFound => ArchiveError::NotFound,
            Ext4Error::NotADirectory => ArchiveError::NotAFolder,
            Ext4Error::IsADirectory => ArchiveError::NotAFile,
            Ext4Error::Encrypted => ArchiveError::Locked,
            other => ArchiveError::Unreadable(other.to_string()),
        }
    }
}

impl ReadTree for ExtTree {
    fn list(&mut self, folder: &str) -> Result<Vec<TreeEntry>, ArchiveError> {
        self.volume
            .read_dir(Self::rooted(folder).as_str())
            .map_err(Self::error)?
            .map(|entry| Self::item(&entry.map_err(Self::error)?))
            .filter_map(Result::transpose)
            .collect()
    }

    fn find(&mut self, path: &str) -> Result<TreeEntry, ArchiveError> {
        let metadata = self
            .volume
            .symlink_metadata(Self::rooted(path).as_str())
            .map_err(Self::error)?;
        let name = path.rsplit('/').next().unwrap_or_default().to_string();
        Self::shown(name, &metadata)?.ok_or(ArchiveError::NotFound)
    }

    fn copy(
        &mut self,
        path: &str,
        part: Range<u64>,
        out: &mut dyn Write,
    ) -> Result<(), ArchiveError> {
        let mut file = self
            .volume
            .open(Self::rooted(path).as_str())
            .map_err(Self::error)?;
        file.seek_to(part.start).map_err(Self::error)?;
        let mut rest = part.end.saturating_sub(part.start);
        let mut buffer = vec![0; rest.min(Self::CHUNK_BYTES) as usize];
        while rest > 0 {
            let wanted = rest.min(Self::CHUNK_BYTES) as usize;
            let count = Self::copy_chunk(&mut file, &mut buffer[..wanted], out)?;
            rest -= (count > 0)
                .then_some(count)
                .ok_or(ArchiveError::Unreadable(String::from(
                    "the file inside ends too early",
                )))?;
        }
        Ok(())
    }
}
