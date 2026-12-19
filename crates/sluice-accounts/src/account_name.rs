use crate::AccountError;

pub struct AccountName;

impl AccountName {
    const MOST_LETTERS: usize = 32;
    const BETWEEN: [char; 4] = [' ', '.', '-', '_'];
    const DEVICE_NAMES: [&'static str; 4] = ["con", "prn", "aux", "nul"];
    const NUMBERED_DEVICES: [&'static str; 2] = ["com", "lpt"];
    const NUMBERED_LENGTH: usize = 4;

    pub fn check(text: &str) -> Result<String, AccountError> {
        let name = text.trim();
        Self::fits(name)
            .then(|| name.to_string())
            .ok_or(AccountError::BadName)
    }

    pub fn same(first: &str, second: &str) -> bool {
        Self::key(first) == Self::key(second)
    }

    pub fn key(name: &str) -> String {
        name.trim().to_lowercase()
    }

    fn fits(name: &str) -> bool {
        [
            (1..=Self::MOST_LETTERS).contains(&name.chars().count()),
            name.chars().all(Self::allowed),
            name.starts_with(char::is_alphanumeric),
            name.ends_with(char::is_alphanumeric),
            !Self::is_device(name),
        ]
        .iter()
        .all(|fine| *fine)
    }

    fn allowed(letter: char) -> bool {
        letter.is_alphanumeric() || Self::BETWEEN.contains(&letter)
    }

    fn is_device(name: &str) -> bool {
        let key = Self::key(name);
        let stem = key.split('.').next().unwrap_or_default().trim();
        Self::DEVICE_NAMES.contains(&stem) || Self::is_numbered_device(stem)
    }

    fn is_numbered_device(stem: &str) -> bool {
        stem.chars().count() == Self::NUMBERED_LENGTH
            && Self::NUMBERED_DEVICES
                .iter()
                .any(|device| stem.starts_with(device))
    }
}
