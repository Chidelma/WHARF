use serde::{Deserialize, Serialize};

use crate::Size;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WantedLimits {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<Size>,
}
