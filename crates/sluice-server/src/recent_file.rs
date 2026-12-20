use serde::Serialize;

use crate::ItemView;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RecentFile {
    pub drive: String,
    pub place: String,
    pub folder: String,
    pub item: ItemView,
}
