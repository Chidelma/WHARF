use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedPart {
    pub number: u32,
    pub etag: String,
    pub size: u64,
    pub modified: SystemTime,
}
