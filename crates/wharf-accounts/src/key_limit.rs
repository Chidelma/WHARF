use serde::{Deserialize, Serialize};

use crate::AccountError;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyLimit {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub prefix: String,
    #[serde(default)]
    pub read_only: bool,
}

impl KeyLimit {
    const MOST_PREFIX_BYTES: usize = 512;

    pub fn allows_key(&self, key: &str) -> bool {
        key.starts_with(&self.prefix)
    }

    pub fn allows_writes(&self) -> bool {
        !self.read_only
    }

    pub fn check(&self) -> Result<(), AccountError> {
        match Self::is_plain(&self.prefix) {
            true => Ok(()),
            false => Err(AccountError::BadPrefix),
        }
    }

    fn is_plain(prefix: &str) -> bool {
        let parts_are_plain = prefix
            .split('/')
            .all(|part| part != "." && part != ".." && !part.contains('\\'));
        prefix.len() <= Self::MOST_PREFIX_BYTES && !prefix.starts_with('/') && parts_are_plain
    }
}
