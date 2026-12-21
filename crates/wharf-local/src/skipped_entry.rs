use crate::SkipReason;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedEntry {
    pub path: String,
    pub reason: SkipReason,
}

impl SkippedEntry {
    pub fn new(path: &str, reason: SkipReason) -> Self {
        Self {
            path: path.to_string(),
            reason,
        }
    }
}
