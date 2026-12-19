use serde::{Deserialize, Serialize};

use crate::{Account, AccountError, AccountName, Session, SignedIn};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountBook {
    #[serde(default)]
    pub accounts: Vec<Account>,
    #[serde(default)]
    pub sessions: Vec<Session>,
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
        self.end_sessions(name);
    }

    pub fn end_sessions(&mut self, name: &str) {
        self.sessions
            .retain(|session| !AccountName::same(&session.name, name));
    }

    pub fn drop_ended(&mut self, now: u64) {
        self.sessions.retain(|session| session.ends_at > now);
    }

    pub fn signed_in(&self, token: &str, now: u64) -> Option<SignedIn> {
        let session = self
            .sessions
            .iter()
            .find(|session| session.token == token && session.ends_at > now)?;
        self.account(&session.name).map(|account| SignedIn {
            name: account.name.clone(),
            admin: account.admin,
        })
    }
}
