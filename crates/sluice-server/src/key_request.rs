use serde::Deserialize;
use sluice_accounts::KeyScope;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyRequest {
    pub name: String,
    pub scope: KeyScope,
}
