use serde::{Deserialize, Serialize};

use crate::KeyLimit;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LimitedKey {
    pub name: String,
    pub access_key: String,
    pub secret_key: String,
    #[serde(flatten)]
    pub limit: KeyLimit,
}
