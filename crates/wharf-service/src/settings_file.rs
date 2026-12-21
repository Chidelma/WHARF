use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use wharf_core::AtomicFile;

use crate::settings_document::SettingsDocument;
use crate::{PairSettings, ServiceError};

#[derive(Debug, Clone)]
pub struct SettingsFile {
    path: PathBuf,
}

impl SettingsFile {
    const FILE_NAME: &'static str = "pairs.json";
    const VERSION: u32 = 1;

    pub fn in_folder(folder: &Path) -> Self {
        Self {
            path: folder.join(Self::FILE_NAME),
        }
    }

    pub fn load(&self) -> Result<Vec<PairSettings>, ServiceError> {
        let text = self.read_text()?;
        let document = text.as_deref().map(Self::parse).transpose()?;
        Ok(document.map(|document| document.pairs).unwrap_or_default())
    }

    pub fn save(&self, pairs: &[PairSettings]) -> Result<(), ServiceError> {
        let document = SettingsDocument {
            version: Self::VERSION,
            pairs: pairs.to_vec(),
        };
        let text = serde_json::to_string_pretty(&document).map_err(Self::failed)?;
        AtomicFile::write(&self.path, &text).map_err(Self::failed)
    }

    fn read_text(&self) -> Result<Option<String>, ServiceError> {
        match fs::read_to_string(&self.path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(Self::failed(error)),
        }
    }

    fn parse(text: &str) -> Result<SettingsDocument, ServiceError> {
        let document: SettingsDocument = serde_json::from_str(text).map_err(Self::failed)?;
        Self::check_version(document)
    }

    fn check_version(document: SettingsDocument) -> Result<SettingsDocument, ServiceError> {
        match document.version == Self::VERSION {
            true => Ok(document),
            false => Err(ServiceError::Settings(format!(
                "the settings file has version {}, which this Wharf does not know",
                document.version
            ))),
        }
    }

    fn failed<E: std::fmt::Display>(error: E) -> ServiceError {
        ServiceError::Settings(error.to_string())
    }
}
