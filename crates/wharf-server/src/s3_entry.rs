use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum S3Entry {
    Object {
        key: String,
        size: u64,
        modified: SystemTime,
        etag: String,
    },
    Prefix(String),
}

impl S3Entry {
    pub fn key(&self) -> &str {
        match self {
            Self::Object { key, .. } => key,
            Self::Prefix(prefix) => prefix,
        }
    }
}
