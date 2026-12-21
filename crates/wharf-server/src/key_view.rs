use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyView {
    pub name: String,
    pub access_key: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub prefix: String,
    pub read_only: bool,
}
