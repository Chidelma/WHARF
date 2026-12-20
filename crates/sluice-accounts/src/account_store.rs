use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{
    Account, AccountBook, AccountError, AccountFile, AccountName, AttemptLimit, PasswordRule,
    Session, SessionToken, SignedIn,
};

#[derive(Default)]
pub struct AccountStore {
    path: Option<PathBuf>,
    book: Mutex<AccountBook>,
    passwords: PasswordRule,
    attempts: AttemptLimit,
}

impl AccountStore {
    pub const SESSION_SECONDS: u64 = 30 * 24 * 60 * 60;

    pub fn open(path: PathBuf) -> std::io::Result<Self> {
        let book = AccountFile::load(&path)?;
        Ok(Self {
            path: Some(path),
            book: Mutex::new(book),
            ..Self::default()
        })
    }

    pub fn create(
        &self,
        name: &str,
        password: &str,
        prepare: &dyn Fn(&str) -> Result<(), AccountError>,
    ) -> Result<String, AccountError> {
        let name = AccountName::check(name)?;
        let password = self.passwords.hash(password)?;
        let token = SessionToken::fresh();
        let session = Self::session(&name, &token);
        self.save_with(|book| {
            Self::check_free(book, &name)?;
            prepare(&name)?;
            book.accounts.push(Account {
                name: name.clone(),
                password,
                admin: false,
                network: false,
            });
            book.sessions.push(session);
            Ok(())
        })?;
        Ok(token)
    }

    pub fn from_network(
        &self,
        name: &str,
        prepare: &dyn Fn(&str) -> Result<(), AccountError>,
    ) -> Result<SignedIn, AccountError> {
        let name = AccountName::check_network(name)?;
        let person = self
            .known(&name)
            .map_or_else(|| self.add_from_network(&name, prepare), Ok)?;
        Self::check_from_network(person)
    }

    pub fn sign_in(
        &self,
        name: &str,
        password: &str,
        source: &str,
    ) -> Result<String, AccountError> {
        let key = format!("{}\n{source}", AccountName::key(name));
        self.attempts.check(&key, Self::now())?;
        self.check_password(name, password)
            .inspect_err(|_| self.attempts.missed(&key, Self::now()))?;
        self.attempts.clear(&key);
        self.start_session(name)
    }

    pub fn signed_in(&self, token: &str) -> Option<SignedIn> {
        self.locked()
            .signed_in(&SessionToken::fingerprint(token), Self::now())
    }

    pub fn sign_out(&self, token: &str) -> Result<(), AccountError> {
        let token = SessionToken::fingerprint(token);
        self.save_with(|book| {
            book.sessions.retain(|session| session.token != token);
            Ok(())
        })
    }

    pub fn change_password(
        &self,
        name: &str,
        old: &str,
        new: &str,
        source: &str,
    ) -> Result<String, AccountError> {
        drop(self.sign_in(name, old, source)?);
        self.set_password(name, new)?;
        self.start_session(name)
    }

    pub fn set_password(&self, name: &str, password: &str) -> Result<(), AccountError> {
        let password = self.passwords.hash(password)?;
        self.save_with(|book| {
            Self::check_has_password(book, name)?;
            book.change(name, &|account| account.password.clone_from(&password))?;
            book.end_sessions(name);
            Ok(())
        })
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
                password: String::new(),
                admin: false,
                network: true,
            });
            Ok(())
        });
        self.known(name)
            .ok_or_else(|| added.err().unwrap_or(AccountError::NoSuchAccount))
    }

    fn check_from_network(person: SignedIn) -> Result<SignedIn, AccountError> {
        match person.network {
            true => Ok(person),
            false => Err(AccountError::HasPassword(person.name)),
        }
    }

    fn check_has_password(book: &AccountBook, name: &str) -> Result<(), AccountError> {
        book.account(name)
            .is_none_or(|account| !account.network)
            .then_some(())
            .ok_or(AccountError::NoPassword)
    }

    fn check_password(&self, name: &str, password: &str) -> Result<(), AccountError> {
        let hash = self
            .locked()
            .account(name)
            .map(|account| account.password.clone())
            .ok_or(AccountError::WrongPassword)?;
        self.passwords
            .matches(password, &hash)
            .then_some(())
            .ok_or(AccountError::WrongPassword)
    }

    fn start_session(&self, name: &str) -> Result<String, AccountError> {
        let token = SessionToken::fresh();
        let session = Self::session(name, &token);
        self.save_with(|book| {
            book.account(name).ok_or(AccountError::WrongPassword)?;
            book.sessions.push(session);
            Ok(())
        })?;
        Ok(token)
    }

    fn session(name: &str, token: &str) -> Session {
        Session {
            token: SessionToken::fingerprint(token),
            name: AccountName::key(name),
            ends_at: Self::now() + Self::SESSION_SECONDS,
        }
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
        next.drop_ended(Self::now());
        change(&mut next)?;
        self.write(&next)?;
        *book = next;
        Ok(())
    }

    fn write(&self, book: &AccountBook) -> Result<(), AccountError> {
        self.path
            .as_ref()
            .map_or(Ok(()), |path| AccountFile::save(path, book))
            .map_err(|error| AccountError::NotSaved(error.to_string()))
    }

    fn now() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

    fn locked(&self) -> MutexGuard<'_, AccountBook> {
        self.book.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
