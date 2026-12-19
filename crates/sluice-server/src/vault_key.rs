use std::path::Path;

use sluice_accounts::AccountName;

use crate::DriveKey;

pub struct VaultKey;

impl VaultKey {
    const START: &'static str = "vault-";

    pub fn of(name: &str) -> String {
        let key = AccountName::key(name);
        format!("{}{}", Self::START, DriveKey::of(Path::new(&key)))
    }

    pub fn owner(drive: &str) -> Option<String> {
        drive.starts_with(Self::START).then(|| drive.to_string())
    }
}
