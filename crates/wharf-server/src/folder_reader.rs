use std::collections::BTreeMap;
use std::fs::{self, DirEntry, Metadata};
use std::path::Path;
use std::time::UNIX_EPOCH;

use wharf_files::ItemName;

use crate::{
    BrowseError, ContainerLibrary, DriveFolder, FolderView, ItemKind, ItemView, PrivateFolders,
};

pub struct FolderReader;

impl FolderReader {
    const MOST_ITEMS: usize = 50_000;
    const HIDDEN_START: char = '.';

    pub fn read(
        root: &Path,
        path: &str,
        private: &PrivateFolders,
    ) -> Result<FolderView, BrowseError> {
        let folder = DriveFolder::resolve(root, path)?;
        let entries = fs::read_dir(&folder)
            .map_err(|error| BrowseError::Unreadable(error.kind().to_string()))?;
        let mut items: Vec<ItemView> = entries
            .flatten()
            .filter(|entry| !private.hides(&entry.path()))
            .filter_map(Self::item_of)
            .collect();
        items.sort_by_key(|item| (item.kind, item.name.to_lowercase()));
        let truncated = items.len() > Self::MOST_ITEMS;
        items.truncate(Self::MOST_ITEMS);
        Ok(FolderView {
            path: path.to_string(),
            items,
            truncated,
            read_only: false,
            archive: false,
            shares: BTreeMap::new(),
        })
    }

    fn item_of(entry: DirEntry) -> Option<ItemView> {
        let name = entry.file_name().to_string_lossy().into_owned();
        let metadata = fs::metadata(entry.path()).ok()?;
        Self::shown(&name)
            .then(|| Self::view(name, &metadata))
            .flatten()
    }

    fn shown(name: &str) -> bool {
        !ItemName::is_own(name)
    }

    pub fn view(name: String, metadata: &Metadata) -> Option<ItemView> {
        Self::kind_of(metadata).map(|kind| ItemView {
            hidden: name.starts_with(Self::HIDDEN_START),
            opens: kind == ItemKind::File && ContainerLibrary::opens(&name),
            name,
            kind,
            size_bytes: metadata.len(),
            modified_seconds: Self::modified_of(metadata),
        })
    }

    fn kind_of(metadata: &Metadata) -> Option<ItemKind> {
        match (metadata.is_dir(), metadata.is_file()) {
            (true, _) => Some(ItemKind::Folder),
            (false, true) => Some(ItemKind::File),
            (false, false) => None,
        }
    }

    fn modified_of(metadata: &Metadata) -> Option<u64> {
        metadata
            .modified()
            .ok()?
            .duration_since(UNIX_EPOCH)
            .ok()
            .map(|age| age.as_secs())
    }
}
