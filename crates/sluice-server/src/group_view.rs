use serde::Serialize;
use sluice_accounts::GroupRule;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GroupView {
    pub name: String,
    pub rules: Vec<GroupRule>,
    pub apps: Vec<String>,
}
