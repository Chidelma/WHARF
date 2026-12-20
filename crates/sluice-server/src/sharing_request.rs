use std::collections::BTreeMap;

use serde::Deserialize;
use sluice_accounts::ShareLevel;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharingRequest {
    pub path: String,
    #[serde(default)]
    pub everyone: Option<ShareLevel>,
    #[serde(default)]
    pub people: BTreeMap<String, ShareLevel>,
}
