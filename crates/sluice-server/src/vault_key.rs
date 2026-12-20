use std::path::Path;

use sluice_accounts::AccountName;

use crate::DriveKey;

pub struct VaultKey;

impl VaultKey {
    const START: &'static str = "vault-";
    pub const SHARED: &'static str = "vault-shared";

    pub fn of(name: &str) -> String {
        let key = AccountName::key(name);
        format!("{}{}", Self::START, DriveKey::of(Path::new(&key)))
    }
}
