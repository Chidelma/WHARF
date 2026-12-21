use crate::S3Entry;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct S3Listing {
    pub entries: Vec<S3Entry>,
    pub truncated: bool,
}

impl S3Listing {
    pub fn last_key(&self) -> String {
        self.entries
            .last()
            .map(|entry| entry.key().to_string())
            .unwrap_or_default()
    }
}
