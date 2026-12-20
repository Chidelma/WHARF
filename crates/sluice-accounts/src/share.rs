use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{AccountName, ShareLevel, SharePlace};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Share {
    pub id: String,
    pub label: String,
    pub place: SharePlace,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub everyone: Option<ShareLevel>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub people: BTreeMap<String, ShareLevel>,
}

impl Share {
    pub fn level_for(&self, name: &str) -> Option<ShareLevel> {
        let chosen = self.people.get(&AccountName::key(name)).copied();
        self.everyone.max(chosen)
    }

    pub fn is_open(&self) -> bool {
        self.everyone.is_some() || !self.people.is_empty()
    }
}
