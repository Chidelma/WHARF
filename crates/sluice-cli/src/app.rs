use serde::Deserialize;

use crate::RefusedVisit;

#[derive(Debug, Clone, Deserialize)]
pub struct App {
    pub name: String,
    pub drive: String,
    pub drive_name: String,
    pub groups: Vec<String>,
    pub refused: Option<RefusedVisit>,
    pub file_bytes: Option<u64>,
    pub space_bytes: Option<u64>,
}
