use std::fs;
use std::io::{Error, ErrorKind, Result};
use std::path::Path;

use sluice_accounts::{PrivateFile, SessionToken};

#[derive(Default)]
pub struct MachineKey {
    fingerprint: Option<String>,
}

impl MachineKey {
    pub const START: &'static str = "sluice_";
    pub const FILE: &'static str = "admin.key";
    const NOT_A_KEY: &'static str =
        "admin.key does not hold a Sluice key; remove it, and Sluice makes a new one";

    pub fn open(config_path: &Path) -> Result<Self> {
        let path = config_path.with_file_name(Self::FILE);
        let text = Self::read_or_make(&path)?;
        let key = Self::checked(text.trim())?;
        Ok(Self {
            fingerprint: Some(SessionToken::fingerprint(key)),
        })
    }

    pub fn matches(&self, text: &str) -> bool {
        self.fingerprint.as_deref() == Some(SessionToken::fingerprint(text).as_str())
    }

    fn checked(text: &str) -> Result<&str> {
        Some(text)
            .filter(|key| key.starts_with(Self::START))
            .ok_or_else(|| Error::new(ErrorKind::InvalidData, Self::NOT_A_KEY))
    }

    fn read_or_make(path: &Path) -> Result<String> {
        match fs::read_to_string(path) {
            Err(error) if error.kind() == ErrorKind::NotFound => Self::make(path),
            other => other,
        }
    }

    fn make(path: &Path) -> Result<String> {
        let text = format!("{}{}", Self::START, SessionToken::fresh());
        PrivateFile::write(path, format!("{text}\n").as_bytes())?;
        Ok(text)
    }
}
