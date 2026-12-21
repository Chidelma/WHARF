use serde::{Deserialize, Serialize};

use crate::{Account, AccountError, AccountName};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountBook {
    #[serde(default)]
    pub accounts: Vec<Account>,
}

impl AccountBook {
    pub fn account(&self, name: &str) -> Option<&Account> {
        self.accounts
            .iter()
            .find(|account| AccountName::same(&account.name, name))
    }

    pub fn change(
        &mut self,
        name: &str,
        change: &dyn Fn(&mut Account),
    ) -> Result<(), AccountError> {
        self.accounts
            .iter_mut()
            .find(|account| AccountName::same(&account.name, name))
            .map(change)
            .ok_or(AccountError::NoSuchAccount)
    }

    pub fn remove(&mut self, name: &str) {
        self.accounts
            .retain(|account| !AccountName::same(&account.name, name));
    }
}
