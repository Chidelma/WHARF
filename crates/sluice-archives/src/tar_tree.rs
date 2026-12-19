use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tar::{Archive, Entry};

use crate::{ArchiveError, ArchiveIndex, ArchiveKind, PartCopy, ReadTree, TreeEntry};

pub struct TarTree {
    path: PathBuf,
    kind: ArchiveKind,
    index: Arc<ArchiveIndex>,
}

type Source = Box<dyn Read>;

impl TarTree {
    pub fn new(path: &Path, kind: ArchiveKind, index: Arc<ArchiveIndex>) -> Self {
        Self {
            path: path.to_path_buf(),
            kind,
            index,
        }
    }

    pub fn index(path: &Path, kind: ArchiveKind) -> Result<ArchiveIndex, ArchiveError> {
        let mut archive = Archive::new(Self::source(path, kind)?);
        let mut index = ArchiveIndex::default();
        archive
            .entries()?
            .enumerate()
            .try_for_each(|(position, entry)| Self::add(&mut index, &entry?, position))?;
        Ok(index)
    }

    fn source(path: &Path, kind: ArchiveKind) -> Result<Source, ArchiveError> {
        let file = BufReader::new(File::open(path)?);
        Ok(match kind {
            ArchiveKind::TarGzip => Box::new(flate2::bufread::MultiGzDecoder::new(file)),
            ArchiveKind::TarBzip2 => Box::new(bzip2::bufread::MultiBzDecoder::new(file)),
            ArchiveKind::TarXz => Box::new(lzma_rust2::XzReader::new(file, true)),
            ArchiveKind::TarZstd => Self::zstd(file)?,
            _ => Box::new(file),
        })
    }

    fn zstd(file: BufReader<File>) -> Result<Source, ArchiveError> {
        let decoder = ruzstd::decoding::StreamingDecoder::new(file)
            .map_err(|error| ArchiveError::Unreadable(error.to_string()))?;
        Ok(Box::new(decoder))
    }

    fn add(
        index: &mut ArchiveIndex,
        entry: &Entry<'_, Source>,
        position: usize,
    ) -> Result<(), ArchiveError> {
        let kind = entry.header().entry_type();
        let shown = TreeEntry {
            name: String::new(),
            folder: kind.is_dir(),
            size_bytes: entry.size(),
            modified_seconds: entry.header().mtime().ok(),
        };
        let path = String::from_utf8_lossy(&entry.path_bytes()).into_owned();
        match [kind.is_dir(), kind.is_file()].contains(&true) {
            true => index.add(&path, shown, position),
            false => Ok(()),
        }
    }
}

impl ReadTree for TarTree {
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
        let mut archive = Archive::new(Self::source(&self.path, self.kind)?);
        let mut entry = archive
            .entries()?
            .nth(position)
            .ok_or(ArchiveError::NotFound)??;
        PartCopy::run(&mut entry, part, out)
    }
}
