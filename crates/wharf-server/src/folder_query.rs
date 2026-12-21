use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct FolderQuery {
    #[serde(default)]
    pub path: String,
}
