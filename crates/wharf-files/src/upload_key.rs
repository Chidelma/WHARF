use sha2::{Digest, Sha256};

use crate::{FileError, UploadStart};

pub struct UploadKey;

impl UploadKey {
    const LENGTH: usize = 32;
    const HASH_LENGTH: usize = 64;

    pub fn of(start: &UploadStart) -> String {
        let text = format!(
            "{}\n{}\n{}\n{}",
            start.path, start.name, start.size, start.sha256
        );
        Self::hex(&Sha256::digest(text.as_bytes()))[..Self::LENGTH].to_string()
    }

    pub fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    pub fn check_hash(hash: &str) -> Result<&str, FileError> {
        Self::well_formed(hash)
            .then_some(hash)
            .ok_or(FileError::WrongHash)
    }

    fn well_formed(hash: &str) -> bool {
        hash.len() == Self::HASH_LENGTH
            && hash
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    }
}
