use wharf_core::{PathError, RelativePath};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectPrefix {
    text: String,
}

impl ObjectPrefix {
    const SEPARATOR: char = '/';

    pub fn parse(text: &str) -> Result<Self, PathError> {
        let trimmed = text.trim_end_matches(Self::SEPARATOR);
        let text = Self::folder_text(trimmed)?;
        Ok(Self { text })
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn key_for(&self, path: &RelativePath) -> String {
        format!("{}{}", self.text, path.as_str())
    }

    pub fn path_for(&self, key: &str) -> Option<RelativePath> {
        let rest = key.strip_prefix(&self.text)?;
        RelativePath::parse(rest).ok()
    }

    fn folder_text(trimmed: &str) -> Result<String, PathError> {
        match trimmed.is_empty() {
            true => Ok(String::new()),
            false => Ok(format!(
                "{}{}",
                RelativePath::parse(trimmed)?,
                Self::SEPARATOR
            )),
        }
    }
}
