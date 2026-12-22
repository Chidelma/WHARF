use std::collections::BTreeMap;

use serde::Serialize;
use wharf_accounts::ShareLevel;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SharingView {
    pub everyone: Option<ShareLevel>,
    pub people: BTreeMap<String, ShareLevel>,
    pub names: Vec<String>,
    pub mixed: bool,
}
