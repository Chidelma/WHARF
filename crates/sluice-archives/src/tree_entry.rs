#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeEntry {
    pub name: String,
    pub folder: bool,
    pub size_bytes: u64,
    pub modified_seconds: Option<u64>,
}
