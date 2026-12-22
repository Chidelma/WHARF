use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::time::SystemTime;

use wharf_files::ItemName;
use zip::write::{SimpleFileOptions, StreamWriter};
use zip::{CompressionMethod, ZipWriter};

use crate::{BrowseError, PrivateFolders, ZipItem, ZipTime};

pub struct ZipFolder<'a> {
    private: &'a PrivateFolders,
}

type Archive<W> = ZipWriter<StreamWriter<W>>;

impl ZipFolder<'_> {
    const LARGE_BYTES: u64 = 0xFFFF_FFFF;

    pub fn write<W: Write>(
        folder: &Path,
        private: &PrivateFolders,
        out: W,
    ) -> Result<(), BrowseError> {
        let mut archive = ZipWriter::new_stream(out);
        ZipFolder { private }.add_folder(&mut archive, folder, "")?;
        archive.finish().map_err(Self::failed)?;
        Ok(())
    }

    pub fn write_items<W: Write>(items: &[ZipItem], out: W) -> Result<(), BrowseError> {
        let mut archive = ZipWriter::new_stream(out);
        Self::add_items(&mut archive, items)?;
        archive.finish().map_err(Self::failed)?;
        Ok(())
    }

    fn add_items<W: Write>(archive: &mut Archive<W>, items: &[ZipItem]) -> Result<(), BrowseError> {
        items.iter().try_for_each(|item| {
            ZipFolder {
                private: &item.private,
            }
            .add_named(archive, &item.path, &item.name, "")
        })
    }

    fn add_folder<W: Write>(
        &self,
        archive: &mut Archive<W>,
        folder: &Path,
        prefix: &str,
    ) -> Result<(), BrowseError> {
        let mut entries = fs::read_dir(folder)
            .map_err(Self::unreadable)?
            .filter_map(Result::ok)
            .collect::<Vec<_>>();
        entries.sort_by_key(|entry| entry.file_name());
        entries
            .iter()
            .try_for_each(|entry| self.add_entry(archive, &entry.path(), prefix))
    }

    fn add_entry<W: Write>(
        &self,
        archive: &mut Archive<W>,
        path: &Path,
        prefix: &str,
    ) -> Result<(), BrowseError> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        self.add_named(archive, path, &name, prefix)
    }

    fn add_named<W: Write>(
        &self,
        archive: &mut Archive<W>,
        path: &Path,
        name: &str,
        prefix: &str,
    ) -> Result<(), BrowseError> {
        match self.is_left_out(path, name) {
            true => Ok(()),
            false => self.add_item(archive, path, &format!("{prefix}{name}")),
        }
    }

    fn is_left_out(&self, path: &Path, name: &str) -> bool {
        ItemName::is_own(name) || self.private.hides(path)
    }

    fn add_item<W: Write>(
        &self,
        archive: &mut Archive<W>,
        path: &Path,
        name: &str,
    ) -> Result<(), BrowseError> {
        let metadata = fs::symlink_metadata(path).map_err(Self::unreadable)?;
        let options = Self::options_of(&metadata);
        match (metadata.is_dir(), metadata.is_file()) {
            (true, _) => self.add_subfolder(archive, path, name, options),
            (_, true) => self.add_file(archive, path, name, options),
            _ => Ok(()),
        }
    }

    fn options_of(metadata: &fs::Metadata) -> SimpleFileOptions {
        let changed = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        SimpleFileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .last_modified_time(ZipTime::of(changed))
            .large_file(metadata.len() >= Self::LARGE_BYTES)
    }

    fn add_subfolder<W: Write>(
        &self,
        archive: &mut Archive<W>,
        path: &Path,
        name: &str,
        options: SimpleFileOptions,
    ) -> Result<(), BrowseError> {
        let folder_name = format!("{name}/");
        archive
            .add_directory(&folder_name, options)
            .map_err(Self::failed)?;
        self.add_folder(archive, path, &folder_name)
    }

    fn add_file<W: Write>(
        &self,
        archive: &mut Archive<W>,
        path: &Path,
        name: &str,
        options: SimpleFileOptions,
    ) -> Result<(), BrowseError> {
        archive.start_file(name, options).map_err(Self::failed)?;
        let mut file = File::open(path).map_err(Self::unreadable)?;
        io::copy(&mut file, archive).map_err(Self::unreadable)?;
        Ok(())
    }

    fn unreadable(error: io::Error) -> BrowseError {
        BrowseError::Unreadable(error.to_string())
    }

    fn failed(error: zip::result::ZipError) -> BrowseError {
        BrowseError::Unreadable(error.to_string())
    }
}
