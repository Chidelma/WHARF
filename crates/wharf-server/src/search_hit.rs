use serde::Serialize;

use crate::ItemView;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SearchHit {
    pub query: String,
    pub folder: String,
    pub item: Option<ItemView>,
    pub scanned: u64,
    pub done: bool,
    pub truncated: bool,
}
