use serde::Serialize;
use sluice_accounts::KeyScope;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyView {
    pub name: String,
    pub scope: KeyScope,
    pub made_at: u64,
}
