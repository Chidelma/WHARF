use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PathsAnswer {
    pub paths: Vec<String>,
}
