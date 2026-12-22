use std::collections::BTreeMap;

use serde::Deserialize;
use wharf_accounts::ShareLevel;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharingManyRequest {
    pub paths: Vec<String>,
    #[serde(default)]
    pub everyone: Option<ShareLevel>,
    #[serde(default)]
    pub people: BTreeMap<String, ShareLevel>,
}
