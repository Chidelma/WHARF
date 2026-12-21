use serde::Deserialize;

use crate::{GroupKey, RefusedVisit};

#[derive(Debug, Clone, Deserialize)]
pub struct App {
    pub name: String,
    pub drive: String,
    pub drive_name: String,
    pub allow: Vec<String>,
    pub refused: Option<RefusedVisit>,
    pub file_bytes: Option<u64>,
    pub space_bytes: Option<u64>,
    #[serde(default)]
    pub keys: Vec<GroupKey>,
}
