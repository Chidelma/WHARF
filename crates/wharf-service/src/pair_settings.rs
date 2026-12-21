use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use wharf_core::PathError;
use wharf_s3::RemoteSettings;

use crate::{BucketClaim, DriveFinder, DriveMarker, PairSetup};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairSettings {
    pub id: String,
    pub name: String,
    pub drive: PathBuf,
    #[serde(default)]
    pub drive_id: String,
    #[serde(default)]
    pub volume_id: Option<String>,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub path_style: bool,
    pub profile: String,
    pub paused: bool,
    pub check_minutes: u32,
    pub extra_ignored: Vec<String>,
}

impl PairSettings {
    const CHECK_MINUTES: u32 = 5;
    const WHOLE_BUCKET: &'static str = "";
    const SLASH: char = '/';

    pub fn from_setup(id: &str, setup: &PairSetup) -> Self {
        Self {
            id: id.to_string(),
            name: setup.name.clone(),
            drive: PathBuf::from(&setup.drive),
            drive_id: String::new(),
            volume_id: None,
            endpoint: setup.endpoint.clone(),
            region: setup.region.clone(),
            bucket: setup.bucket.clone(),
            path_style: true,
            profile: setup.profile.clone(),
            paused: false,
            check_minutes: Self::CHECK_MINUTES,
            extra_ignored: Vec::new(),
        }
    }

    pub fn remote_settings(&self) -> Result<RemoteSettings, PathError> {
        let mut settings = RemoteSettings::new(
            &self.endpoint,
            &self.region,
            &self.bucket,
            Self::WHOLE_BUCKET,
        )?;
        settings.path_style = self.path_style;
        Ok(settings)
    }

    pub fn marker(&self) -> DriveMarker {
        DriveMarker::new(&self.drive, self.drive_key())
    }

    pub fn finder(&self) -> DriveFinder {
        DriveFinder::new(&self.drive, self.drive_key(), self.volume_id.as_deref())
    }

    pub fn claim(&self) -> BucketClaim {
        BucketClaim::new(self.drive_key(), &self.bucket)
    }

    fn drive_key(&self) -> &str {
        if self.drive_id.is_empty() {
            return &self.id;
        }
        &self.drive_id
    }

    pub fn remote_text(&self) -> String {
        format!("{} at {}", self.bucket, self.endpoint)
    }

    pub fn same_bucket(&self, endpoint: &str, bucket: &str) -> bool {
        (Self::plain(&self.endpoint), self.bucket.trim()) == (Self::plain(endpoint), bucket.trim())
    }

    fn plain(endpoint: &str) -> String {
        endpoint.trim().trim_end_matches(Self::SLASH).to_lowercase()
    }

    pub fn overlaps(&self, folder: &Path) -> bool {
        self.drive.starts_with(folder) || folder.starts_with(&self.drive)
    }
}
