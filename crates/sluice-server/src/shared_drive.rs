use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::DriveAccess;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SharedDrive {
    pub path: PathBuf,
    pub access: DriveAccess,
}
