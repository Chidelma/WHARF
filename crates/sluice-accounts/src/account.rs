use serde::{Deserialize, Serialize};

use crate::SignedIn;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub name: String,
    #[serde(default)]
    pub admin: bool,
}

impl Account {
    pub fn person(&self) -> SignedIn {
        SignedIn {
            name: self.name.clone(),
            admin: self.admin,
        }
    }
}
