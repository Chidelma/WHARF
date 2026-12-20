use serde::{Deserialize, Serialize};

use crate::KeyScope;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdminKey {
    pub name: String,
    pub scope: KeyScope,
    pub made_at: u64,
    pub fingerprint: String,
}
