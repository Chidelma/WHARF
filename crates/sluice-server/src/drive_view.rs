use serde::Serialize;
use sluice_volumes::VolumeKind;

use crate::HomePlace;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DriveView {
    pub id: String,
    pub name: String,
    pub path: String,
    pub kind: VolumeKind,
    pub total_bytes: Option<u64>,
    pub free_bytes: Option<u64>,
    pub shared: bool,
    pub writable: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub vault: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<HomePlace>,
}
