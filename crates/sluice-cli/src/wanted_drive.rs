use serde::{Deserialize, Serialize};

use crate::WantedAccess;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WantedDrive {
    pub name: String,
    #[serde(default)]
    pub access: WantedAccess,
    #[serde(default)]
    pub open: bool,
}
