use sha2::{Digest, Sha256};

use crate::{ChunkSignature, S3Error};

pub struct ChunkCheck {
    signature: ChunkSignature,
    given: String,
    hasher: Sha256,
}

impl ChunkCheck {
    const FIELD: &'static str = "chunk-signature=";

    pub fn new(signature: ChunkSignature) -> Self {
        Self {
            signature,
            given: String::new(),
            hasher: Sha256::new(),
        }
    }

    pub fn start(&mut self, line: &str) {
        self.given = line
            .split(';')
            .find_map(|field| field.trim().strip_prefix(Self::FIELD))
            .unwrap_or_default()
            .to_string();
    }

    pub fn add(&mut self, bytes: &[u8]) {
        self.hasher.update(bytes);
    }

    pub fn finish(&mut self) -> Result<(), S3Error> {
        let hash = hex::encode(self.hasher.finalize_reset());
        self.signature.check_next(&hash, &self.given)
    }
}
