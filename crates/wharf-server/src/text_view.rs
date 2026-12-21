use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TextView {
    pub text: String,
    pub truncated: bool,
    pub size_bytes: u64,
}
