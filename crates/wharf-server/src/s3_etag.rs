use std::fs::Metadata;
use std::path::Path;
use std::time::UNIX_EPOCH;

use sha2::{Digest, Sha256};

use crate::ObjectNotes;

pub struct S3Etag;

impl S3Etag {
    const LENGTH: usize = 32;

    pub fn of(notes: &ObjectNotes, path: &Path, metadata: &Metadata) -> String {
        notes
            .read(path)
            .map(|record| record.etag)
            .unwrap_or_else(|| Self::guessed(metadata))
    }

    fn guessed(metadata: &Metadata) -> String {
        let changed = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|since| since.as_nanos())
            .unwrap_or_default();
        let digest = Sha256::digest(format!("{}:{changed}", metadata.len()).as_bytes());
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        format!("\"{}-1\"", &hex[..Self::LENGTH])
    }
}
