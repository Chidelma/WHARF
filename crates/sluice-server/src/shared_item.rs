use std::fs::{self, Metadata};
use std::path::PathBuf;

use sluice_accounts::{Share, ShareLevel};

use crate::{FolderReader, ItemView, ShareMark, Spot};

#[derive(Debug, Clone)]
pub struct SharedItem {
    pub label: String,
    pub path: PathBuf,
    pub folder: bool,
    pub item: ItemView,
    pub mark: ShareMark,
}

impl SharedItem {
    pub fn find(spot: &Spot, owner: String, share: Share) -> Option<Self> {
        let path = spot.full();
        let details = fs::metadata(&path).ok()?;
        Some(Self {
            folder: details.is_dir(),
            item: Self::item_of(&share.label, &details)?,
            mark: Self::mark_of(owner, spot.level, &share),
            label: share.label,
            path,
        })
    }

    fn item_of(label: &str, details: &Metadata) -> Option<ItemView> {
        FolderReader::view(label.to_string(), details)
    }

    fn mark_of(owner: String, level: ShareLevel, share: &Share) -> ShareMark {
        ShareMark {
            owner,
            level,
            everyone: share.everyone.is_some(),
        }
    }
}
