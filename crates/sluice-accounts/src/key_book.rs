use serde::{Deserialize, Serialize};

use crate::{AccountError, AdminKey};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyBook {
    #[serde(default)]
    pub keys: Vec<AdminKey>,
}

impl KeyBook {
    pub fn add(&mut self, key: AdminKey) -> Result<(), AccountError> {
        match self.keys.iter().any(|known| known.name == key.name) {
            true => Err(AccountError::NameTaken),
            false => {
                self.keys.push(key);
                Ok(())
            }
        }
    }

    pub fn remove(&mut self, name: &str) -> Result<(), AccountError> {
        let before = self.keys.len();
        self.keys.retain(|key| key.name != name);
        (self.keys.len() < before)
            .then_some(())
            .ok_or(AccountError::NoSuchKey)
    }
}
