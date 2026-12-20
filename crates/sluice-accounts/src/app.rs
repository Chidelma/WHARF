use std::net::IpAddr;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::AddressRange;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct App {
    pub name: String,
    pub drive: PathBuf,
    pub access_key: String,
    pub secret_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_bytes: Option<u64>,
    #[serde(default)]
    pub allow: Vec<AddressRange>,
}

impl App {
    pub fn admits(&self, address: IpAddr) -> bool {
        self.allow.iter().any(|range| range.contains(address))
    }
}
