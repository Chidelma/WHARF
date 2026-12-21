use serde::{Deserialize, Serialize};

use crate::PairSettings;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsDocument {
    pub version: u32,
    pub pairs: Vec<PairSettings>,
}
