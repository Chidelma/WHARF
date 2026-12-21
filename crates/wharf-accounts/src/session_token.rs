use sha2::{Digest, Sha256};
use uuid::Uuid;

pub struct SessionToken;

impl SessionToken {
    pub fn fresh() -> String {
        format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
    }

    pub fn fingerprint(token: &str) -> String {
        hex::encode(Sha256::digest(token.as_bytes()))
    }
}
