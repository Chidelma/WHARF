use serde::{Deserialize, Serialize};

use crate::{LimitsArgs, Size};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WantedLimits {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<Size>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space: Option<Size>,
}

impl From<LimitsArgs> for WantedLimits {
    fn from(limits: LimitsArgs) -> Self {
        Self {
            file_size: limits.file_size,
            space: limits.space,
        }
    }
}
