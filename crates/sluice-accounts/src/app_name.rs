use crate::{AccountError, AccountName};

pub struct AppName;

impl AppName {
    const FEWEST_LETTERS: usize = 3;
    const MOST_LETTERS: usize = 32;
    const DASH: char = '-';

    pub fn check(text: &str) -> Result<String, AccountError> {
        let name = text.trim();
        Self::fits(name)
            .then(|| name.to_string())
            .ok_or(AccountError::BadAppName)
    }

    fn fits(name: &str) -> bool {
        name.len() >= Self::FEWEST_LETTERS
            && name.chars().all(Self::allowed)
            && AccountName::is_folder_name(name, Self::MOST_LETTERS)
    }

    fn allowed(letter: char) -> bool {
        letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == Self::DASH
    }
}
