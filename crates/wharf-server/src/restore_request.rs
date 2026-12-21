use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct RestoreRequest {
    pub ids: Vec<String>,
}
