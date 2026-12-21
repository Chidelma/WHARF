use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::{Account, AccountBook, AccountError, AccountName, PrivateFile, SignedIn};

#[derive(Default)]
pub struct AccountStore {
    path: Option<PathBuf>,
    book: Mutex<AccountBook>,
}

impl AccountStore {
    pub fn open(path: PathBuf) -> std::io::Result<Self> {
        let book = PrivateFile::load(&path)?;
        Ok(Self {
            path: Some(path),
            book: Mutex::new(book),
        })
    }

    pub fn from_network(
        &self,
        name: &str,
        prepare: &dyn Fn(&str) -> Result<(), AccountError>,
    ) -> Result<SignedIn, AccountError> {
        let name = AccountName::check_network(name)?;
        self.known(&name)
            .map_or_else(|| self.add_from_network(&name, prepare), Ok)
    }

    pub fn set_admin(&self, name: &str, admin: bool) -> Result<(), AccountError> {
        self.save_with(|book| book.change(name, &|account| account.admin = admin))
    }

    pub fn remove(&self, name: &str) -> Result<(), AccountError> {
        self.save_with(|book| {
            book.change(name, &|_| ())?;
            book.remove(name);
            Ok(())
        })
    }

    pub fn people(&self) -> Vec<SignedIn> {
        self.locked().accounts.iter().map(Account::person).collect()
    }

    fn known(&self, name: &str) -> Option<SignedIn> {
        self.locked().account(name).map(Account::person)
    }

    fn add_from_network(
        &self,
        name: &str,
        prepare: &dyn Fn(&str) -> Result<(), AccountError>,
    ) -> Result<SignedIn, AccountError> {
        let added = self.save_with(|book| {
            Self::check_free(book, name)?;
            prepare(name)?;
            book.accounts.push(Account {
                name: name.to_string(),
                admin: false,
            });
            Ok(())
        });
        self.known(name)
            .ok_or_else(|| added.err().unwrap_or(AccountError::NoSuchAccount))
    }

    fn check_free(book: &AccountBook, name: &str) -> Result<(), AccountError> {
        match book.account(name) {
            Some(_) => Err(AccountError::NameTaken),
            None => Ok(()),
        }
    }

    fn save_with(
        &self,
        change: impl FnOnce(&mut AccountBook) -> Result<(), AccountError>,
    ) -> Result<(), AccountError> {
        let mut book = self.locked();
        let mut next = book.clone();
        change(&mut next)?;
        self.write(&next)?;
        *book = next;
        Ok(())
    }

    fn write(&self, book: &AccountBook) -> Result<(), AccountError> {
        self.path
            .as_ref()
            .map_or(Ok(()), |path| PrivateFile::save(path, book))
            .map_err(|error| AccountError::NotSaved(error.to_string()))
    }

    fn locked(&self) -> MutexGuard<'_, AccountBook> {
        self.book.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
