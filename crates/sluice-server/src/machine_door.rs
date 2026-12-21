use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use sluice_accounts::{AccountError, AttemptLimit, SessionToken};

use crate::{BrowseError, Clock, MachineLogin};

pub struct MachineDoor {
    login: MachineLogin,
    sessions: Mutex<HashMap<String, u64>>,
    attempts: AttemptLimit,
}

impl MachineDoor {
    pub const SESSION_SECONDS: u64 = 12 * 60 * 60;

    pub fn new(login: MachineLogin) -> Self {
        Self {
            login,
            sessions: Mutex::new(HashMap::new()),
            attempts: AttemptLimit::default(),
        }
    }

    pub fn is_open(&self) -> bool {
        self.login.is_on()
    }

    pub fn sign_in(&self, name: &str, password: &str, source: &str) -> Result<String, BrowseError> {
        self.check_open()?;
        self.attempts.check(source, Clock::now_seconds())?;
        self.check_login(name, password, source)?;
        self.attempts.clear(source);
        Ok(self.start())
    }

    pub fn knows(&self, token: &str) -> bool {
        self.forget_old(Clock::now_seconds());
        self.locked()
            .contains_key(&SessionToken::fingerprint(token))
    }

    pub fn sign_out(&self, token: &str) {
        self.locked().remove(&SessionToken::fingerprint(token));
    }

    fn check_open(&self) -> Result<(), BrowseError> {
        match self.login.is_on() {
            true => Ok(()),
            false => Err(BrowseError::MachineSignInOff),
        }
    }

    fn check_login(&self, name: &str, password: &str, source: &str) -> Result<(), BrowseError> {
        match self.login.matches(name, password) {
            true => Ok(()),
            false => {
                self.attempts.missed(source, Clock::now_seconds());
                Err(AccountError::WrongPassword.into())
            }
        }
    }

    fn start(&self) -> String {
        let token = SessionToken::fresh();
        let ends_at = Clock::now_seconds() + Self::SESSION_SECONDS;
        self.locked()
            .insert(SessionToken::fingerprint(&token), ends_at);
        token
    }

    fn forget_old(&self, now: u64) {
        self.locked().retain(|_, ends_at| *ends_at > now);
    }

    fn locked(&self) -> MutexGuard<'_, HashMap<String, u64>> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
