use serde::Deserialize;

use crate::RuleRequest;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupRequest {
    #[serde(default)]
    pub rules: Vec<RuleRequest>,
}
