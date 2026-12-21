use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrivePlaceSaved {
    pub drive: PathBuf,
    pub drive_id: String,
    pub volume_id: Option<String>,
}

impl DrivePlaceSaved {
    pub fn new(drive: &Path, drive_id: &str, volume_id: Option<&str>) -> Self {
        Self {
            drive: drive.to_path_buf(),
            drive_id: drive_id.to_string(),
            volume_id: volume_id.map(str::to_string),
        }
    }
}
