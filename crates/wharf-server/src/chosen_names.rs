use std::collections::BTreeSet;

use crate::BrowseError;

pub struct ChosenNames;

impl ChosenNames {
    const SEPARATOR: char = '/';
    const MOST: usize = 10_000;
    const TOO_MANY: &'static str = "Choose at most 10000 items for one zip";

    pub fn parse(text: &str) -> Result<Vec<String>, BrowseError> {
        let names = Self::present(text);
        Self::check_count(names.len())?;
        Ok(names.into_iter().collect())
    }

    fn present(text: &str) -> BTreeSet<String> {
        text.split(Self::SEPARATOR)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect()
    }

    fn check_count(count: usize) -> Result<(), BrowseError> {
        match count {
            0 => Err(BrowseError::BadName),
            count if count > Self::MOST => Err(BrowseError::Unopened(Self::TOO_MANY.to_string())),
            _ => Ok(()),
        }
    }
}
