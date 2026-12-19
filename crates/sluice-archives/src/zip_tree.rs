use std::fs::File;
use std::io::{BufReader, Write};
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use zip::read::ZipFile;
use zip::{DateTime, ZipArchive};

use crate::{ArchiveError, ArchiveIndex, CivilSeconds, PartCopy, ReadTree, TreeEntry};

pub struct ZipTree {
    archive: ZipArchive<BufReader<File>>,
    index: Arc<ArchiveIndex>,
}

impl ZipTree {
    pub fn open(path: &Path, index: Arc<ArchiveIndex>) -> Result<Self, ArchiveError> {
        let archive = Self::archive(path)?;
        Ok(Self { archive, index })
    }

    pub fn index(path: &Path) -> Result<ArchiveIndex, ArchiveError> {
        let mut archive = Self::archive(path)?;
        let mut index = ArchiveIndex::default();
        (0..archive.len()).try_for_each(|position| {
            let file = archive.by_index_raw(position)?;
            Self::add(&mut index, &file, position)
        })?;
        Ok(index)
    }

    fn archive(path: &Path) -> Result<ZipArchive<BufReader<File>>, ArchiveError> {
        Ok(ZipArchive::new(BufReader::new(File::open(path)?))?)
    }

    fn add(
        index: &mut ArchiveIndex,
        file: &ZipFile<'_, BufReader<File>>,
        position: usize,
    ) -> Result<(), ArchiveError> {
        let entry = TreeEntry {
            name: String::new(),
            folder: file.is_dir(),
            size_bytes: file.size(),
            modified_seconds: file.last_modified().and_then(Self::seconds),
        };
        match file.is_symlink() {
            true => Ok(()),
            false => index.add(&file.name()?, entry, position),
        }
    }

    fn seconds(time: DateTime) -> Option<u64> {
        CivilSeconds::of(
            (time.year().into(), time.month().into(), time.day().into()),
            (
                time.hour().into(),
                time.minute().into(),
                time.second().into(),
            ),
        )
    }

    fn check_unlocked(&mut self, position: usize) -> Result<(), ArchiveError> {
        match self.archive.by_index_raw(position)?.encrypted() {
            true => Err(ArchiveError::Locked),
            false => Ok(()),
        }
    }
}

impl ReadTree for ZipTree {
    fn list(&mut self, folder: &str) -> Result<Vec<TreeEntry>, ArchiveError> {
        self.index.list(folder)
    }

    fn find(&mut self, path: &str) -> Result<TreeEntry, ArchiveError> {
        self.index.find(path)
    }

    fn copy(
        &mut self,
        path: &str,
        part: Range<u64>,
        out: &mut dyn Write,
    ) -> Result<(), ArchiveError> {
        let position = self.index.position(path)?;
        self.check_unlocked(position)?;
        let mut file = self.archive.by_index(position)?;
        PartCopy::run(&mut file, part, out)
    }
}
