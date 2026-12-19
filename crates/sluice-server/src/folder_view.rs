use serde::Serialize;

use crate::ItemView;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FolderView {
    pub path: String,
    pub items: Vec<ItemView>,
    pub truncated: bool,
    pub read_only: bool,
}
