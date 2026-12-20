use std::io::{Read, stdin};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{CliError, WantedApp, WantedDrive, WantedGroup, WantedLimits, WantedNetwork};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drives: Vec<WantedDrive>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<WantedLimits>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<WantedNetwork>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<WantedGroup>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub apps: Vec<WantedApp>,
}

impl Settings {
    const INPUT: &'static str = "-";

    pub fn read(file: &Path) -> Result<Self, CliError> {
        let text = Self::text_of(file).map_err(|error| Self::problem(file, &error.to_string()))?;
        serde_json::from_str(&text).map_err(|error| Self::problem(file, &error.to_string()))
    }

    fn text_of(file: &Path) -> std::io::Result<String> {
        let mut text = String::new();
        match file == Path::new(Self::INPUT) {
            true => stdin().read_to_string(&mut text).map(|_| text),
            false => std::fs::read_to_string(file),
        }
    }

    fn problem(file: &Path, reason: &str) -> CliError {
        CliError::BadInput(format!(
            "the file {} cannot be used: {reason}",
            file.display()
        ))
    }
}
