use std::path::PathBuf;

use crate::{AccountError, AdminKey, AppName, KeptBook, KeyBook, KeyScope, SessionToken};

#[derive(Default)]
pub struct KeyStore {
    kept: KeptBook<KeyBook>,
}

impl KeyStore {
    pub const START: &'static str = "sluice_";

    pub fn open(path: PathBuf) -> std::io::Result<Self> {
        Ok(Self {
            kept: KeptBook::open(path)?,
        })
    }

    pub fn keys(&self) -> Vec<AdminKey> {
        self.kept.book().keys
    }

    pub fn add(&self, name: &str, scope: KeyScope, made_at: u64) -> Result<String, AccountError> {
        let name = AppName::check(name).map_err(|_| AccountError::BadKeyName)?;
        let text = format!("{}{}", Self::START, SessionToken::fresh());
        let key = AdminKey {
            name,
            scope,
            made_at,
            fingerprint: SessionToken::fingerprint(&text),
        };
        self.kept.change(|book| book.add(key))?;
        Ok(text)
    }

    pub fn scope_of(&self, text: &str) -> Option<KeyScope> {
        let fingerprint = SessionToken::fingerprint(text);
        self.keys()
            .into_iter()
            .find(|key| key.fingerprint == fingerprint)
            .map(|key| key.scope)
    }

    pub fn remove(&self, name: &str) -> Result<(), AccountError> {
        self.kept.change(|book| book.remove(name))
    }
}
