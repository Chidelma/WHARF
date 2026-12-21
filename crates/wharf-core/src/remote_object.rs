#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteObject {
    pub size: u64,
    pub etag: String,
}

impl RemoteObject {
    pub fn new(size: u64, etag: &str) -> Self {
        Self {
            size,
            etag: etag.to_string(),
        }
    }
}
