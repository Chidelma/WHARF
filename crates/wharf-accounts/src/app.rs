use std::net::IpAddr;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{AddressRange, AppPass, LimitedKey};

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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<LimitedKey>,
}

impl App {
    pub fn admits(&self, address: IpAddr) -> bool {
        self.allow.iter().any(|range| range.contains(address))
    }

    pub fn pass_for(&self, access_key: &str) -> Option<AppPass> {
        match self.access_key == access_key {
            true => Some(AppPass::whole(self)),
            false => self.limited_pass(access_key),
        }
    }

    pub fn limited_key(&self, name: &str) -> Option<&LimitedKey> {
        self.keys.iter().find(|key| key.name == name)
    }

    fn limited_pass(&self, access_key: &str) -> Option<AppPass> {
        let key = self.keys.iter().find(|key| key.access_key == access_key);
        key.map(|key| AppPass::limited(self, key))
    }
}
