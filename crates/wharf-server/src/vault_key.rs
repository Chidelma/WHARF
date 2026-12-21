use std::path::Path;

use wharf_accounts::AccountName;

use crate::DriveKey;

pub struct VaultKey;

impl VaultKey {
    const START: &'static str = "vault-";

    pub fn of(name: &str) -> String {
        let key = AccountName::key(name);
        format!("{}{}", Self::START, DriveKey::of(Path::new(&key)))
    }
}
