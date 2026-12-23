use std::path::{Path, PathBuf};
use std::sync::Arc;

use wharf_volumes::MountTable;

use crate::BrowseError;

#[derive(Clone)]
pub struct NetworkFolders {
    read: Arc<dyn Fn() -> Vec<PathBuf> + Send + Sync>,
}

impl NetworkFolders {
    pub fn system() -> Self {
        Self {
            read: Arc::new(Self::mounted),
        }
    }

    pub fn fixed(folders: Vec<PathBuf>) -> Self {
        Self {
            read: Arc::new(move || folders.clone()),
        }
    }

    pub fn all(&self) -> Vec<PathBuf> {
        (self.read)()
    }

    pub fn check(&self, path: &Path) -> Result<(), BrowseError> {
        (self.read)()
            .iter()
            .find(|folder| path.starts_with(folder))
            .map(drop)
            .ok_or(BrowseError::NoSuchDrive)
    }

    fn mounted() -> Vec<PathBuf> {
        MountTable::read()
            .into_iter()
            .map(|entry| entry.path)
            .collect()
    }
}
