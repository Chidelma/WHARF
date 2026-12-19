use std::sync::{Mutex, PoisonError};

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};

use crate::AccountError;

#[derive(Default)]
pub struct PasswordRule {
    turn: Mutex<()>,
}

impl PasswordRule {
    const FEWEST: usize = 8;
    const MOST: usize = 128;

    pub fn hash(&self, password: &str) -> Result<String, AccountError> {
        Self::check(password)?;
        let _turn = self.turn.lock().unwrap_or_else(PoisonError::into_inner);
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|error| AccountError::NotSaved(error.to_string()))
    }

    pub fn matches(&self, password: &str, hash: &str) -> bool {
        let _turn = self.turn.lock().unwrap_or_else(PoisonError::into_inner);
        PasswordHash::new(hash).is_ok_and(|hash| {
            Argon2::default()
                .verify_password(password.as_bytes(), &hash)
                .is_ok()
        })
    }

    fn check(password: &str) -> Result<(), AccountError> {
        (Self::FEWEST..=Self::MOST)
            .contains(&password.chars().count())
            .then_some(())
            .ok_or(AccountError::BadPassword)
    }
}
