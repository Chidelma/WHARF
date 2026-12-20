use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct PersonLimits {
    pub file_bytes: Option<u64>,
    pub person_bytes: Option<u64>,
}
