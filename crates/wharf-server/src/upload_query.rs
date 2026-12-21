use serde::Deserialize;
use wharf_files::{ClashRule, UploadStart};

#[derive(Debug, Clone, Deserialize)]
pub struct UploadQuery {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub sha256: String,
    #[serde(default)]
    pub offset: u64,
    #[serde(default)]
    pub clash: ClashRule,
}

impl UploadQuery {
    pub fn start(&self) -> UploadStart {
        UploadStart {
            path: self.path.clone(),
            name: self.name.clone(),
            size: self.size,
            sha256: self.sha256.clone(),
        }
    }
}
