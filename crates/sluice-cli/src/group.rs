use serde::Deserialize;

use crate::Rule;

#[derive(Debug, Clone, Deserialize)]
pub struct Group {
    pub name: String,
    pub rules: Vec<Rule>,
    pub apps: Vec<String>,
}
