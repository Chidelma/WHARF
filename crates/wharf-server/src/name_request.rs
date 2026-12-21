use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct NameRequest {
    pub path: String,
    pub name: String,
}
