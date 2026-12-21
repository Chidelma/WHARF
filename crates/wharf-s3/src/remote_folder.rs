use crate::RemoteEntry;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RemoteFolder {
    pub entries: Vec<RemoteEntry>,
    pub truncated: bool,
}
