use serde::Serialize;

use crate::ItemKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ItemView {
    pub name: String,
    pub kind: ItemKind,
    pub size_bytes: u64,
    pub modified_seconds: Option<u64>,
    pub hidden: bool,
    pub opens: bool,
}
