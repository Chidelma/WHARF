use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use sluice_archives::{ArchiveError, ReadTree};
use sluice_files::{CopySource, FileError, ItemName, ProgressFile, TransferProgress};

use crate::ContainerLibrary;

pub struct ArchiveSource {
    library: Arc<ContainerLibrary>,
    file: PathBuf,
}

impl ArchiveSource {
    pub fn new(library: Arc<ContainerLibrary>, file: PathBuf) -> Self {
        Self { library, file }
    }

    fn inner(&self, path: &Path) -> String {
        let below = path.strip_prefix(&self.file).unwrap_or(Path::new(""));
        below
            .components()
            .filter_map(Self::text_of)
            .collect::<Vec<_>>()
            .join("/")
    }

    fn text_of(part: Component<'_>) -> Option<String> {
        match part {
            Component::Normal(text) => Some(text.to_string_lossy().into_owned()),
            _ => None,
        }
    }

    fn size(
        tree: &mut dyn ReadTree,
        path: &str,
        join: fn(u64, u64) -> u64,
    ) -> Result<u64, ArchiveError> {
        let entry = tree.find(path)?;
        match entry.folder {
            true => Self::folder_size(tree, path, join),
            false => Ok(entry.size_bytes),
        }
    }

    fn folder_size(
        tree: &mut dyn ReadTree,
        path: &str,
        join: fn(u64, u64) -> u64,
    ) -> Result<u64, ArchiveError> {
        tree.list(path)?.iter().try_fold(0, |total, entry| {
            let size = Self::size(tree, &format!("{path}/{}", entry.name), join)?;
            Ok(join(total, size))
        })
    }

    fn copy_item(
        tree: &mut dyn ReadTree,
        path: &str,
        target: &Path,
        progress: &TransferProgress,
    ) -> Result<(), FileError> {
        let entry = tree.find(path).map_err(Self::file_error)?;
        match entry.folder {
            true => Self::copy_folder(tree, path, target, progress),
            false => Self::copy_file(tree, (path, entry.size_bytes), target, progress),
        }
    }

    fn copy_folder(
        tree: &mut dyn ReadTree,
        path: &str,
        target: &Path,
        progress: &TransferProgress,
    ) -> Result<(), FileError> {
        fs::create_dir(target)?;
        for entry in tree.list(path).map_err(Self::file_error)? {
            let name = ItemName::check(&entry.name)?;
            let inner = format!("{path}/{name}");
            Self::copy_item(tree, &inner, &target.join(name), progress)?;
        }
        Ok(())
    }

    fn copy_file(
        tree: &mut dyn ReadTree,
        file: (&str, u64),
        target: &Path,
        progress: &TransferProgress,
    ) -> Result<(), FileError> {
        let (path, size) = file;
        let mut out = ProgressFile::create(target, progress)?;
        let copied = tree.copy(path, 0..size, &mut out);
        out.finish(copied.map_err(Self::file_error))
    }

    fn file_error(error: ArchiveError) -> FileError {
        match error {
            ArchiveError::NotFound => FileError::NotFound,
            other => FileError::Io(other.to_string()),
        }
    }
}

impl CopySource for ArchiveSource {
    fn measure(&self, path: &Path, join: fn(u64, u64) -> u64) -> u64 {
        self.library
            .open(&self.file)
            .and_then(|mut tree| Self::size(tree.as_mut(), &self.inner(path), join))
            .unwrap_or_default()
    }

    fn copy_into(
        &self,
        path: &Path,
        target: &Path,
        progress: &TransferProgress,
    ) -> Result<(), FileError> {
        let mut tree = self.library.open(&self.file).map_err(Self::file_error)?;
        Self::copy_item(tree.as_mut(), &self.inner(path), target, progress)
    }
}
