use std::path::PathBuf;

use crate::{BrowseError, DriveFolder, ItemKind, ItemView, PrivateFolders, SharedItem, Spot};

#[derive(Debug, Clone, Default)]
pub struct WalkStart {
    pub folders: Vec<(PathBuf, String)>,
    pub files: Vec<ItemView>,
    pub private: PrivateFolders,
}

impl WalkStart {
    pub fn of_folder(spot: &Spot, shown: &str) -> Result<Self, BrowseError> {
        let folder = DriveFolder::resolve(&spot.root, &spot.path)?;
        Ok(Self {
            folders: vec![(folder, shown.to_string())],
            files: Vec::new(),
            private: spot.private.clone(),
        })
    }

    pub fn of_shares(shared: Vec<SharedItem>) -> Self {
        let folders = shared
            .iter()
            .filter(|found| found.folder)
            .map(|found| (found.path.clone(), found.label.clone()));
        Self {
            folders: folders.collect(),
            files: shared
                .into_iter()
                .map(|found| found.item)
                .filter(|item| item.kind == ItemKind::File)
                .collect(),
            private: PrivateFolders::default(),
        }
    }
}
