use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    pub part: PathBuf,
    pub target: PathBuf,
    pub etag: String,
    pub meta: BTreeMap<String, String>,
}
