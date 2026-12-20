use serde::Deserialize;
use sluice_files::{ClashRule, TransferAction};

#[derive(Debug, Clone, Deserialize)]
pub struct TransferRequest {
    pub action: TransferAction,
    #[serde(default)]
    pub from: Option<String>,
    pub paths: Vec<String>,
    pub to: String,
    #[serde(default)]
    pub clash: ClashRule,
}
