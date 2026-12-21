use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct RecentQuery {
    pub drive: String,
}
