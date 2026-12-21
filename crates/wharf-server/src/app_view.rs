use serde::Serialize;

use crate::{KeyView, Refusal};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppView {
    pub name: String,
    pub drive: String,
    pub drive_name: String,
    pub connected: bool,
    pub writable: bool,
    pub access_key: String,
    pub allow: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused: Option<Refusal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub space_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<KeyView>,
}
