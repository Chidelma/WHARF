use serde::Serialize;
use sluice_accounts::{Share, ShareLevel};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShareMark {
    pub owner: String,
    pub level: ShareLevel,
    pub everyone: bool,
}

impl ShareMark {
    pub fn of_own(share: &Share) -> Self {
        Self {
            owner: String::new(),
            level: ShareLevel::Edit,
            everyone: share.everyone.is_some(),
        }
    }
}
