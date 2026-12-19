use std::io::Write;
use std::ops::Range;

use hfsplus::{DirEntry, EntryKind, HfsPlusError, HfsVolume, catalog};
use sluice_archives::{ArchiveError, ReadTree, TreeEntry};

use crate::{DiskReader, NamedTree, PartWriter, SeekCopy};

pub struct HfsTree {
    volume: HfsVolume<DiskReader>,
}

impl HfsTree {
    const SECONDS_BEFORE_UNIX: u32 = 2_082_844_800;
    const MOST_DIRECT_PARTS: u32 = 8;

    pub fn open(reader: DiskReader) -> Result<NamedTree, ArchiveError> {
        let mut volume = HfsVolume::open(reader).map_err(Self::error)?;
        Ok(NamedTree {
            name: volume.volume_name().map_err(Self::error)?,
            tree: Box::new(Self { volume }),
        })
    }

    fn is_shown(entry: &DirEntry) -> bool {
        entry.kind != EntryKind::Symlink && !entry.name.contains(char::is_control)
    }

    fn entry_of(entry: DirEntry) -> TreeEntry {
        TreeEntry {
            name: catalog::name_to_path_component(&entry.name),
            folder: entry.kind == EntryKind::Directory,
            size_bytes: entry.size,
            modified_seconds: Self::seconds(entry.modify_date),
        }
    }

    fn with_size(&mut self, folder: &str, entry: TreeEntry) -> TreeEntry {
        match entry.folder || entry.size_bytes > 0 {
            true => entry,
            false => self
                .find(&format!("{folder}/{}", entry.name))
                .unwrap_or(entry),
        }
    }

    fn check_folder(entry: &TreeEntry) -> Result<(), ArchiveError> {
        match entry.folder {
            true => Ok(()),
            false => Err(ArchiveError::NotAFolder),
        }
    }

    fn seconds(date: u32) -> Option<u64> {
        date.checked_sub(Self::SECONDS_BEFORE_UNIX).map(u64::from)
    }

    fn rooted(path: &str) -> String {
        format!("/{path}")
    }

    fn error(error: HfsPlusError) -> ArchiveError {
        match error {
            HfsPlusError::FileNotFound(_) => ArchiveError::NotFound,
            HfsPlusError::NotADirectory(_) => ArchiveError::NotAFolder,
            other => ArchiveError::Unreadable(other.to_string()),
        }
    }
}

impl ReadTree for HfsTree {
    fn list(&mut self, folder: &str) -> Result<Vec<TreeEntry>, ArchiveError> {
        Self::check_folder(&self.find(folder)?)?;
        let entries = self
            .volume
            .list_directory(&Self::rooted(folder))
            .map_err(Self::error)?;
        Ok(entries
            .into_iter()
            .filter(Self::is_shown)
            .map(Self::entry_of)
            .map(|entry| self.with_size(folder, entry))
            .collect())
    }

    fn find(&mut self, path: &str) -> Result<TreeEntry, ArchiveError> {
        let stat = self.volume.stat(&Self::rooted(path)).map_err(Self::error)?;
        Ok(TreeEntry {
            name: path.rsplit('/').next().unwrap_or_default().to_string(),
            folder: stat.kind == EntryKind::Directory,
            size_bytes: stat.size,
            modified_seconds: Self::seconds(stat.modify_date),
        })
    }

    fn copy(
        &mut self,
        path: &str,
        part: Range<u64>,
        out: &mut dyn Write,
    ) -> Result<(), ArchiveError> {
        let path = Self::rooted(path);
        let stat = self.volume.stat(&path).map_err(Self::error)?;
        let direct = stat.compression.is_none() && stat.data_fork_extents < Self::MOST_DIRECT_PARTS;
        match direct {
            true => SeekCopy::run(
                self.volume.open_file(&path).map_err(Self::error)?,
                part,
                out,
            ),
            false => self
                .volume
                .read_file_to(&path, PartWriter::new(out, part))
                .map(drop)
                .map_err(Self::error),
        }
    }
}
