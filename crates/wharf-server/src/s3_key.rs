use wharf_core::RelativePath;
use wharf_files::ItemName;

use crate::S3Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S3Key {
    pub folders: Vec<String>,
    pub name: String,
}

impl S3Key {
    const SEPARATOR: char = '/';

    pub fn parse(key: &str) -> Result<Self, S3Error> {
        let trimmed = key.trim_end_matches(Self::SEPARATOR);
        RelativePath::parse(trimmed).map_err(|_| Self::bad_key())?;
        let mut parts: Vec<String> = trimmed.split(Self::SEPARATOR).map(String::from).collect();
        parts.iter().try_for_each(|part| Self::check(part))?;
        let name = parts.pop().unwrap_or_default();
        Ok(Self {
            folders: parts,
            name,
        })
    }

    pub fn is_folder(key: &str) -> bool {
        key.ends_with(Self::SEPARATOR)
    }

    pub fn folder_path(&self) -> String {
        self.folders.join("/")
    }

    pub fn segments(&self) -> Vec<&str> {
        self.folders.iter().map(String::as_str).collect()
    }

    pub fn all_segments(&self) -> Vec<&str> {
        let mut all = self.segments();
        all.push(&self.name);
        all
    }

    fn check(part: &str) -> Result<(), S3Error> {
        let usable = ItemName::check(part).is_ok() && !ItemName::is_hidden_from_apps(part);
        usable.then_some(()).ok_or_else(Self::bad_key)
    }

    fn bad_key() -> S3Error {
        S3Error::InvalidArgument(String::from(
            "This key holds a name that cannot be used on a drive.",
        ))
    }
}
