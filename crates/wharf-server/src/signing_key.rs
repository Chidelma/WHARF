use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::SignatureScope;

type KeyedHash = Hmac<Sha256>;

#[derive(Clone)]
pub struct SigningKey {
    key: Vec<u8>,
}

impl SigningKey {
    const START: &'static str = "AWS4";

    pub fn of(secret: &str, scope: &SignatureScope) -> Self {
        let start = format!("{}{secret}", Self::START).into_bytes();
        let key = scope
            .steps()
            .iter()
            .fold(start, |key, step| Self::sign(&key, step));
        Self { key }
    }

    pub fn signs(&self, text: &str, signature: &str) -> bool {
        let given = hex::decode(signature).unwrap_or_default();
        Self::hash_of(&self.key, text).is_some_and(|hash| hash.verify_slice(&given).is_ok())
    }

    fn sign(key: &[u8], text: &str) -> Vec<u8> {
        Self::hash_of(key, text)
            .map(|hash| hash.finalize().into_bytes().to_vec())
            .unwrap_or_default()
    }

    fn hash_of(key: &[u8], text: &str) -> Option<KeyedHash> {
        let mut hash = KeyedHash::new_from_slice(key).ok()?;
        hash.update(text.as_bytes());
        Some(hash)
    }
}
