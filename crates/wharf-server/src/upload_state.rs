use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UploadState {
    pub offset: u64,
    pub clash: bool,
}
