use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MirrorView {
    pub id: String,
    pub drive_id: String,
    pub drive_path: String,
    pub drive_name: String,
    pub bucket_id: String,
    pub bucket_name: String,
    pub bucket_text: String,
    #[serde(skip_serializing)]
    pub endpoint: String,
    #[serde(skip_serializing)]
    pub bucket: String,
    pub state: &'static str,
    pub detail: String,
    pub done: u64,
    pub total: u64,
    pub paused: bool,
    pub last_synced_seconds: Option<i64>,
    pub uploaded: u64,
    pub deleted: u64,
    pub matched: u64,
    pub failed: u64,
    pub problems: Vec<String>,
    pub clashes: Vec<String>,
}
