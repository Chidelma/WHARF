use std::collections::BTreeMap;

use serde::Serialize;
use sluice_accounts::ShareLevel;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SharingView {
    pub everyone: Option<ShareLevel>,
    pub people: BTreeMap<String, ShareLevel>,
    pub names: Vec<String>,
}
