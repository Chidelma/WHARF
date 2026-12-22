use std::collections::BTreeMap;

use serde::Serialize;

use crate::{ItemView, ShareMark, SharedItem};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FolderView {
    pub path: String,
    pub items: Vec<ItemView>,
    pub truncated: bool,
    pub read_only: bool,
    pub archive: bool,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub shares: BTreeMap<String, ShareMark>,
}

impl FolderView {
    pub fn of_shares(shared: Vec<SharedItem>) -> Self {
        let shares = shared
            .iter()
            .map(|found| (found.label.clone(), found.mark.clone()))
            .collect();
        let mut items: Vec<ItemView> = shared.into_iter().map(|found| found.item).collect();
        items.sort_by_key(|item| (item.kind, item.name.to_lowercase()));
        Self {
            path: String::new(),
            items,
            truncated: false,
            read_only: true,
            archive: false,
            shares,
        }
    }
}
