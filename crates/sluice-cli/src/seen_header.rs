use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct SeenHeader {
    pub name: String,
    pub value: String,
}
