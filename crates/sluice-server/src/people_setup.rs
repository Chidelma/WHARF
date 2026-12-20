use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::PeopleLimits;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PeopleSetup {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drives: Vec<PathBuf>,
    #[serde(default)]
    pub limits: PeopleLimits,
}

impl PeopleSetup {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn is_open(&self, drive: &Path) -> bool {
        self.drives.iter().any(|open| open == drive)
    }

    pub fn open(&mut self, drive: &Path) {
        self.close(drive);
        self.drives.push(drive.to_path_buf());
    }

    pub fn close(&mut self, drive: &Path) {
        self.drives.retain(|open| open != drive);
    }
}
