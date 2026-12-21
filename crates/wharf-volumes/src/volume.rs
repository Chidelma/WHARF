use std::path::PathBuf;

use crate::VolumeSpace;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Volume {
    pub name: String,
    pub path: PathBuf,
    pub space: Option<VolumeSpace>,
}
