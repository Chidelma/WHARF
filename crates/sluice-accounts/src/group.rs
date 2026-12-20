use std::net::IpAddr;

use serde::{Deserialize, Serialize};

use crate::GroupRule;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Group {
    pub name: String,
    #[serde(default)]
    pub rules: Vec<GroupRule>,
}

impl Group {
    pub fn admits(&self, address: IpAddr, port: u16) -> bool {
        self.rules.iter().any(|rule| rule.admits(address, port))
    }
}
