use std::collections::BTreeMap;

use wharf_core::{LocalFile, RelativePath};

use crate::SkippedEntry;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocalScan {
    pub files: BTreeMap<RelativePath, LocalFile>,
    pub skipped: Vec<SkippedEntry>,
}
