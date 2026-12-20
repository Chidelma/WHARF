use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
pub struct Drive {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub shared: bool,
    #[serde(default)]
    pub writable: bool,
    #[serde(default)]
    pub open: bool,
    #[serde(default)]
    pub place: Value,
}
