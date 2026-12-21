use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrashRecord {
    pub id: String,
    pub path: String,
    pub folder: bool,
    pub size_bytes: u64,
    pub deleted_seconds: u64,
}
