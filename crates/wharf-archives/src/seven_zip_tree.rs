use std::io::{Read, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use sevenz_rust2::{Archive, ArchiveEntry, ArchiveReader, EntryDecision, Password};

use crate::{ArchiveError, ArchiveIndex, InnerPath, PartCopy, ReadTree, TreeEntry};

pub struct SevenZipTree {
    path: PathBuf,
    index: Arc<ArchiveIndex>,
}

type Copied = Option<Result<(), ArchiveError>>;

impl SevenZipTree {
    pub fn new(path: &Path, index: Arc<ArchiveIndex>) -> Self {
        Self {
            path: path.to_path_buf(),
            index,
        }
    }

    pub fn index(path: &Path) -> Result<ArchiveIndex, ArchiveError> {
        let archive = Archive::open(path)?;
        let mut index = ArchiveIndex::default();
        archive
            .files
            .iter()
            .filter(|file| !file.is_anti_item)
            .enumerate()
            .try_for_each(|(position, file)| {
                index.add(&file.name, Self::entry_of(file), position)
            })?;
        Ok(index)
    }

    fn entry_of(file: &ArchiveEntry) -> TreeEntry {
        TreeEntry {
            name: String::new(),
            folder: file.is_directory,
            size_bytes: file.size,
            modified_seconds: file
                .has_last_modified_date
                .then(|| Self::seconds(file.last_modified_date.into()))
                .flatten(),
        }
    }

    fn seconds(time: SystemTime) -> Option<u64> {
        time.duration_since(UNIX_EPOCH)
            .ok()
            .map(|since| since.as_secs())
    }

    fn visit(
        file: &ArchiveEntry,
        source: &mut dyn Read,
        wanted: (&str, &Range<u64>),
        out: &mut dyn Write,
    ) -> Copied {
        let (path, part) = wanted;
        let matches = InnerPath::clean(&file.name).is_some_and(|name| name == path);
        matches.then(|| PartCopy::run(source, part.clone(), out))
    }

    fn decision(copied: &Copied) -> EntryDecision {
        match copied {
            Some(_) => EntryDecision::Stop,
            None => EntryDecision::Continue,
        }
    }
}

impl ReadTree for SevenZipTree {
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
        self.index.position(path)?;
        let mut reader = ArchiveReader::open(&self.path, Password::empty())?;
        let mut copied: Copied = None;
        reader.for_each_entries_with_decision(|file, source| {
            copied = Self::visit(file, source, (path, &part), out);
            Ok(Self::decision(&copied))
        })?;
        copied.unwrap_or(Err(ArchiveError::NotFound))
    }
}
