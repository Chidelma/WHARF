use std::net::IpAddr;

use serde::{Deserialize, Serialize};

use crate::AddressRange;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupRule {
    pub from: AddressRange,
    pub port: u16,
}

impl GroupRule {
    pub fn admits(&self, address: IpAddr, port: u16) -> bool {
        self.port == port && self.from.contains(address)
    }
}
