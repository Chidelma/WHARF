use serde::Deserialize;

use crate::DriveAccess;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareRequest {
    pub access: DriveAccess,
}
