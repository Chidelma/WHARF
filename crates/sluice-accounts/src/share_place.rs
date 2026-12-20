use serde::{Deserialize, Serialize};

use crate::AccountName;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharePlace {
    pub owner: String,
    pub drive: String,
    pub path: String,
}

impl SharePlace {
    pub fn new(owner: &str, drive: &str, path: &str) -> Self {
        Self {
            owner: AccountName::key(owner),
            drive: drive.to_string(),
            path: path.to_string(),
        }
    }

    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    pub fn holds(&self, other: &Self) -> bool {
        self.same_vault(other) && Self::rest(&self.path, &other.path).is_some()
    }

    pub fn holds_directly(&self, other: &Self) -> bool {
        let folder = other.path.rsplit_once('/').map_or("", |(folder, _)| folder);
        self.same_vault(other) && folder == self.path
    }

    pub fn moved(&self, from: &Self, to: &Self) -> Option<Self> {
        let rest = Self::rest(&from.path, &self.path).filter(|_| self.same_vault(from))?;
        Some(Self {
            path: format!("{}{rest}", to.path),
            ..to.clone()
        })
    }

    fn same_vault(&self, other: &Self) -> bool {
        self.owner == other.owner && self.drive == other.drive
    }

    fn rest<'a>(folder: &str, path: &'a str) -> Option<&'a str> {
        path.strip_prefix(folder)
            .filter(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}
