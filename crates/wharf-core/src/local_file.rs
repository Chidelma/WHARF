#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalFile {
    pub size: u64,
    pub modified_millis: i64,
}

impl LocalFile {
    pub fn new(size: u64, modified_millis: i64) -> Self {
        Self {
            size,
            modified_millis,
        }
    }
}
