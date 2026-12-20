use serde::{Deserialize, Serialize};

use crate::SignedIn;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub password: String,
    #[serde(default)]
    pub admin: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub network: bool,
}

impl Account {
    pub fn person(&self) -> SignedIn {
        SignedIn {
            name: self.name.clone(),
            admin: self.admin,
            network: self.network,
        }
    }
}
