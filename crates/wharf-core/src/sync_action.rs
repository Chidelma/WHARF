#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncAction {
    Nothing,
    Upload,
    Trash,
    ForgetRecord,
    CompareContent,
}
