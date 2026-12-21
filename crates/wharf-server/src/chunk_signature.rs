use sha2::{Digest, Sha256};

use crate::{S3Error, SigningKey};

#[derive(Clone)]
pub struct ChunkSignature {
    pub key: SigningKey,
    pub time: String,
    pub scope: String,
    pub previous: String,
}

impl ChunkSignature {
    const METHOD: &'static str = "AWS4-HMAC-SHA256-PAYLOAD";

    pub fn check_next(&mut self, data_hash: &str, given: &str) -> Result<(), S3Error> {
        let text = format!(
            "{}\n{}\n{}\n{}\n{}\n{data_hash}",
            Self::METHOD,
            self.time,
            self.scope,
            self.previous,
            hex::encode(Sha256::digest([]))
        );
        self.previous = given.to_string();
        self.key
            .signs(&text, given)
            .then_some(())
            .ok_or(S3Error::SignatureDoesNotMatch)
    }
}
