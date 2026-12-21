use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct PathsRequest {
    pub paths: Vec<String>,
}
