use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DeleteTarget {
    #[serde(rename = "Key")]
    pub key: String,
}
