use std::io::Write;
use std::ops::Range;

use apfs::superblock::{
    APFS_VOL_ROLE_PREBOOT, APFS_VOL_ROLE_RECOVERY, APFS_VOL_ROLE_UPDATE, APFS_VOL_ROLE_VM,
};
use apfs::{ApfsError, ApfsVolume, DirEntry, EntryKind, VolumeDetails};
use sluice_archives::{ArchiveError, ReadTree, TreeEntry};

use crate::{DiskReader, NamedTree, PartWriter, SeekCopy};

pub struct ApfsTree {
    volume: ApfsVolume<DiskReader>,
}

impl ApfsTree {
    const NANOS: i64 = 1_000_000_000;
    const HIDDEN_ROLES: [u16; 4] = [
        APFS_VOL_ROLE_PREBOOT,
        APFS_VOL_ROLE_RECOVERY,
        APFS_VOL_ROLE_UPDATE,
        APFS_VOL_ROLE_VM,
    ];

    pub fn open_all(reader: &DiskReader) -> Vec<Result<NamedTree, ArchiveError>> {
        let volumes = ApfsVolume::volumes(&mut reader.clone());
        match volumes {
            Ok(volumes) => volumes
                .into_iter()
                .filter_map(|entry| Some((entry.index, entry.details.ok()?)))
                .filter(|(_, details)| !Self::HIDDEN_ROLES.contains(&details.role))
                .map(|(index, details)| Self::open(reader, index, details))
                .collect(),
            Err(error) => vec![Err(Self::error(error))],
        }
    }

    fn open(
        reader: &DiskReader,
        index: usize,
        details: VolumeDetails,
    ) -> Result<NamedTree, ArchiveError> {
        match details.encrypted {
            true => Err(ArchiveError::Locked),
            false => Ok(NamedTree {
                name: details.name,
                tree: Box::new(Self {
                    volume: ApfsVolume::open_volume(reader.clone(), index).map_err(Self::error)?,
                }),
            }),
        }
    }

    fn entry_of(entry: DirEntry) -> TreeEntry {
        TreeEntry {
            folder: entry.kind == EntryKind::Directory,
            size_bytes: entry.size,
            modified_seconds: u64::try_from(entry.modify_time / Self::NANOS).ok(),
            name: entry.name,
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

    fn rooted(path: &str) -> String {
        format!("/{path}")
    }

    fn error(error: ApfsError) -> ArchiveError {
        match error {
            ApfsError::FileNotFound(_) => ArchiveError::NotFound,
            ApfsError::NotADirectory(_) => ArchiveError::NotAFolder,
            other => ArchiveError::Unreadable(other.to_string()),
        }
    }
}

impl ReadTree for ApfsTree {
    fn list(&mut self, folder: &str) -> Result<Vec<TreeEntry>, ArchiveError> {
        let entries = self
            .volume
            .list_directory(&Self::rooted(folder))
            .map_err(Self::error)?;
        Ok(entries
            .into_iter()
            .filter(|entry| entry.kind != EntryKind::Symlink)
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
            modified_seconds: u64::try_from(stat.modify_time / Self::NANOS).ok(),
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
        match stat.compression.is_some() {
            true => self
                .volume
                .read_file_to(&path, &mut PartWriter::new(out, part))
                .map(drop)
                .map_err(Self::error),
            false => SeekCopy::run(
                self.volume.open_file(&path).map_err(Self::error)?,
                part,
                out,
            ),
        }
    }
}
