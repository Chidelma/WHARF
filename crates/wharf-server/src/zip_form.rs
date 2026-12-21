use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ZipForm {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub names: String,
}
