use serde::Deserialize;
use wharf_files::ClashRule;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrossRequest {
    pub from: String,
    pub paths: Vec<String>,
    pub to: String,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub clash: ClashRule,
}
