use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppView {
    pub name: String,
    pub drive_name: String,
    pub connected: bool,
    pub writable: bool,
    pub access_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub space_bytes: Option<u64>,
}
