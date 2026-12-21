use std::path::Path;

use crate::{
    ArchiveError, ArchiveIndex, ArchiveKind, IndexCache, ReadTree, SevenZipTree, TarTree, ZipTree,
};

#[derive(Default)]
pub struct ArchiveLibrary {
    indexes: IndexCache,
}

impl ArchiveLibrary {
    pub fn opens(name: &str) -> bool {
        ArchiveKind::of(name).is_some()
    }

    pub fn open(&self, path: &Path) -> Result<Box<dyn ReadTree>, ArchiveError> {
        let kind = Self::kind_of(path)?;
        let index = self.indexes.get(path, || Self::index(path, kind))?;
        Ok(match kind {
            ArchiveKind::Zip => Box::new(ZipTree::open(path, index)?),
            ArchiveKind::SevenZip => Box::new(SevenZipTree::new(path, index)),
            tar => Box::new(TarTree::new(path, tar, index)),
        })
    }

    fn kind_of(path: &Path) -> Result<ArchiveKind, ArchiveError> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        ArchiveKind::of(&name).ok_or(ArchiveError::NotAFolder)
    }

    fn index(path: &Path, kind: ArchiveKind) -> Result<ArchiveIndex, ArchiveError> {
        match kind {
            ArchiveKind::Zip => ZipTree::index(path),
            ArchiveKind::SevenZip => SevenZipTree::index(path),
            tar => TarTree::index(path, tar),
        }
    }
}
