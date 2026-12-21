use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SearchQuery {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub extensions: String,
    #[serde(default)]
    pub after: u64,
    #[serde(default)]
    pub min_bytes: u64,
    #[serde(default)]
    pub max_bytes: u64,
}
