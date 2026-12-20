use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct RefusedVisit {
    pub address: String,
}
