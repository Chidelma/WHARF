use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use wharf_s3::AwsFiles;
use wharf_service::{AnyFolder, PairSettings, PairSetup, PairStatus, ServiceError, SyncService};

use crate::{BrowseError, MirrorProblem, MirrorState, MirrorView};

pub struct MirrorHost {
    service: Option<SyncService>,
}

impl MirrorHost {
    const FOLDER: &'static str = "server-mirrors";
    const MILLIS_PER_SECOND: i64 = 1000;

    pub fn folder_for(config: &Path) -> PathBuf {
        config.parent().unwrap_or(Path::new(".")).join(Self::FOLDER)
    }

    pub fn open(config: &Path, aws: AwsFiles) -> Result<Self, ServiceError> {
        let folder = Self::folder_for(config);
        fs::create_dir_all(&folder)?;
        let service = SyncService::open(&folder, aws, Arc::new(AnyFolder))?;
        Ok(Self {
            service: Some(service),
        })
    }

    pub fn views(&self) -> Vec<MirrorView> {
        self.service
            .as_ref()
            .map(Self::views_of)
            .unwrap_or_default()
    }

    fn views_of(service: &SyncService) -> Vec<MirrorView> {
        let settings = service.settings();
        let mut views: Vec<MirrorView> = service
            .statuses()
            .iter()
            .filter_map(|status| Self::view_of(status, &settings))
            .collect();
        views.sort_by(|left, right| left.id.cmp(&right.id));
        views
    }

    pub fn uses_bucket(&self, endpoint: &str, bucket: &str) -> bool {
        self.settings()
            .iter()
            .any(|pair| pair.same_bucket(endpoint, bucket))
    }

    pub fn add(&self, setup: &PairSetup) -> Result<String, BrowseError> {
        self.service()?.add_pair(setup).map_err(MirrorProblem::of)
    }

    pub fn remove(&self, id: &str) -> Result<(), BrowseError> {
        self.service()?.remove_pair(id).map_err(MirrorProblem::of)
    }

    pub fn sync_now(&self, id: &str) -> Result<(), BrowseError> {
        self.service()?.sync_now(id).map_err(MirrorProblem::of)
    }

    pub fn allow_deletes(&self, id: &str) -> Result<(), BrowseError> {
        self.service()?.allow_deletes(id).map_err(MirrorProblem::of)
    }

    pub fn use_drive(&self, id: &str) -> Result<(), BrowseError> {
        self.service()?.use_drive(id).map_err(MirrorProblem::of)
    }

    pub fn set_paused(&self, id: &str, paused: bool) -> Result<(), BrowseError> {
        self.service()?
            .set_paused(id, paused)
            .map_err(MirrorProblem::of)
    }

    pub fn restore(&self, id: &str, drive: &Path) -> Result<(), BrowseError> {
        let text = drive.display().to_string();
        self.service()?
            .restore_pair(id, &text)
            .map_err(MirrorProblem::of)
    }

    fn settings(&self) -> Vec<PairSettings> {
        self.service
            .as_ref()
            .map(SyncService::settings)
            .unwrap_or_default()
    }

    fn service(&self) -> Result<&SyncService, BrowseError> {
        self.service.as_ref().ok_or(BrowseError::NotFound)
    }

    fn view_of(status: &PairStatus, settings: &[PairSettings]) -> Option<MirrorView> {
        let pair = settings.iter().find(|pair| pair.id == status.id)?;
        let summary = status.last_summary.clone().unwrap_or_default();
        let (done, total) = MirrorState::progress_of(&status.state);
        Some(MirrorView {
            id: status.id.clone(),
            drive_id: String::new(),
            drive_path: pair.drive.display().to_string(),
            drive_name: String::new(),
            bucket_id: String::new(),
            bucket_name: pair.bucket.clone(),
            endpoint: pair.endpoint.clone(),
            bucket: pair.bucket.clone(),
            bucket_text: status.remote_text.clone(),
            state: MirrorState::kind_of(&status.state),
            detail: MirrorState::detail_of(&status.state),
            done,
            total,
            paused: pair.paused,
            last_synced_seconds: status
                .last_synced_millis
                .map(|millis| millis / Self::MILLIS_PER_SECOND),
            uploaded: summary.uploaded,
            deleted: summary.deleted,
            matched: summary.matched,
            failed: summary.failed,
            problems: status.problems.clone(),
            clashes: status.clashes.clone(),
        })
    }
}

impl Drop for MirrorHost {
    fn drop(&mut self) {
        self.service
            .take()
            .into_iter()
            .for_each(|service| drop(std::thread::spawn(move || service.shutdown())));
    }
}
