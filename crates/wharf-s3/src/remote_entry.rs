#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteEntry {
    pub name: String,
    pub folder: bool,
    pub size: u64,
    pub modified_seconds: Option<u64>,
}
