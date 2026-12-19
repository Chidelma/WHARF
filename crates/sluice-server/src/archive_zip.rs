use std::io::Write;
use std::time::{Duration, UNIX_EPOCH};

use sluice_archives::{ReadTree, TreeEntry};
use zip::write::{SimpleFileOptions, StreamWriter};
use zip::{CompressionMethod, ZipWriter};

use crate::{BrowseError, ZipTime};

pub struct ArchiveZip<'a, W: Write> {
    tree: &'a mut dyn ReadTree,
    out: ZipWriter<StreamWriter<W>>,
}

impl<'a, W: Write> ArchiveZip<'a, W> {
    const LARGE_BYTES: u64 = 0xFFFF_FFFF;

    pub fn write(tree: &'a mut dyn ReadTree, folder: &str, out: W) -> Result<(), BrowseError> {
        let mut archive = Self {
            tree,
            out: ZipWriter::new_stream(out),
        };
        archive.add_folder(folder, "")?;
        archive.out.finish().map_err(Self::failed)?;
        Ok(())
    }

    fn add_folder(&mut self, folder: &str, prefix: &str) -> Result<(), BrowseError> {
        let entries = self.tree.list(folder)?;
        entries.iter().try_for_each(|entry| {
            let source = Self::joined(folder, &entry.name);
            self.add(entry, &source, &format!("{prefix}{}", entry.name))
        })
    }

    fn add(&mut self, entry: &TreeEntry, source: &str, name: &str) -> Result<(), BrowseError> {
        match entry.folder {
            true => self.add_subfolder(entry, source, &format!("{name}/")),
            false => self.add_file(entry, source, name),
        }
    }

    fn add_subfolder(
        &mut self,
        entry: &TreeEntry,
        source: &str,
        name: &str,
    ) -> Result<(), BrowseError> {
        self.out
            .add_directory(name, Self::options(entry))
            .map_err(Self::failed)?;
        self.add_folder(source, name)
    }

    fn add_file(&mut self, entry: &TreeEntry, source: &str, name: &str) -> Result<(), BrowseError> {
        self.out
            .start_file(name, Self::options(entry))
            .map_err(Self::failed)?;
        self.tree.copy(source, 0..entry.size_bytes, &mut self.out)?;
        Ok(())
    }

    fn options(entry: &TreeEntry) -> SimpleFileOptions {
        let changed = UNIX_EPOCH + Duration::from_secs(entry.modified_seconds.unwrap_or_default());
        SimpleFileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .last_modified_time(ZipTime::of(changed))
            .large_file(entry.size_bytes >= Self::LARGE_BYTES)
    }

    fn joined(folder: &str, name: &str) -> String {
        match folder.is_empty() {
            true => name.to_string(),
            false => format!("{folder}/{name}"),
        }
    }

    fn failed(error: zip::result::ZipError) -> BrowseError {
        BrowseError::Unreadable(error.to_string())
    }
}
