use std::path::Path;

use sluice_archives::{ArchiveError, ArchiveLibrary, ReadTree};
use sluice_core::SparseBundle;
use sluice_disks::DiskOpener;

#[derive(Default)]
pub struct ContainerLibrary {
    archives: ArchiveLibrary,
}

impl ContainerLibrary {
    pub fn opens(name: &str) -> bool {
        ArchiveLibrary::opens(name) || DiskOpener::opens(name)
    }

    pub fn open(&self, path: &Path) -> Result<Box<dyn ReadTree>, ArchiveError> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        match DiskOpener::opens(&name) || SparseBundle::is_bundle(path) {
            true => DiskOpener::open(path),
            false => self.archives.open(path),
        }
    }
}
