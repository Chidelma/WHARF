use serde::{Deserialize, Serialize};

use crate::Size;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WantedApp {
    pub name: String,
    pub drive: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<Size>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space: Option<Size>,
}
