use std::fmt;

use crate::PathError;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelativePath {
    text: String,
}

impl RelativePath {
    const SEPARATOR: char = '/';
    const FORBIDDEN_CHARACTERS: [char; 2] = ['\\', '\0'];
    const BAD_SEGMENTS: [&'static str; 3] = ["", ".", ".."];

    pub fn parse(text: &str) -> Result<Self, PathError> {
        Self::check_characters(text)?;
        Self::check_segments(text)?;
        Ok(Self {
            text: text.to_string(),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn segments(&self) -> impl Iterator<Item = &str> {
        self.text.split(Self::SEPARATOR)
    }

    pub fn file_name(&self) -> &str {
        self.text.rsplit(Self::SEPARATOR).next().unwrap_or_default()
    }

    fn check_characters(text: &str) -> Result<(), PathError> {
        match text.find(Self::FORBIDDEN_CHARACTERS) {
            Some(_) => Err(PathError::ForbiddenCharacter {
                path: text.to_string(),
            }),
            None => Ok(()),
        }
    }

    fn check_segments(text: &str) -> Result<(), PathError> {
        match text.split(Self::SEPARATOR).any(Self::is_bad_segment) {
            true => Err(PathError::BadSegment {
                path: text.to_string(),
            }),
            false => Ok(()),
        }
    }

    fn is_bad_segment(segment: &str) -> bool {
        Self::BAD_SEGMENTS.contains(&segment)
    }
}

impl fmt::Display for RelativePath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text)
    }
}
