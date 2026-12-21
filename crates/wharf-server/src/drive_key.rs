use std::path::Path;

use sha2::{Digest, Sha256};

pub struct DriveKey;

impl DriveKey {
    const LENGTH: usize = 16;

    pub fn of(path: &Path) -> String {
        let digest = Sha256::digest(path.to_string_lossy().as_bytes());
        let text: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        text[..Self::LENGTH].to_string()
    }
}
