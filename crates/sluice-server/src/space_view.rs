use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SpaceView {
    pub used_bytes: Option<u64>,
    pub person_bytes: Option<u64>,
    pub file_bytes: Option<u64>,
}
