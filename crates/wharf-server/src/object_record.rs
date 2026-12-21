use std::collections::BTreeMap;
use std::fs::Metadata;
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ObjectRecord {
    pub size: u64,
    pub modified: u64,
    pub etag: String,
    #[serde(default)]
    pub meta: BTreeMap<String, String>,
}

impl ObjectRecord {
    pub fn of(metadata: &Metadata, etag: String, meta: BTreeMap<String, String>) -> Self {
        Self {
            size: metadata.len(),
            modified: Self::nanos_of(metadata),
            etag,
            meta,
        }
    }

    pub fn fits(&self, metadata: &Metadata) -> bool {
        self.size == metadata.len() && self.modified == Self::nanos_of(metadata)
    }

    fn nanos_of(metadata: &Metadata) -> u64 {
        metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|since| u64::try_from(since.as_nanos()).unwrap_or(u64::MAX))
            .unwrap_or_default()
    }
}
