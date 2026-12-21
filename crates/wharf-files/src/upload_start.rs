use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadStart {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub sha256: String,
}
