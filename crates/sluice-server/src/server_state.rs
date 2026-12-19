use std::sync::{Arc, OnceLock};

use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};

use sluice_s3::AwsFiles;
use sluice_volumes::Volume;

use crate::{
    ArchivePlace, ArchiveRoutes, BlockingWork, BrowseError, BucketBoard, BucketRoutes,
    ContainerLibrary, DriveCatalog, DriveFolder, DriveKey, DriveView, FolderEvents, FolderQuery,
    FolderReader, FolderView, JobBoard, MirrorHost, MirrorView, Visitor, VolumeSource,
};

pub struct ServerState {
    catalog: DriveCatalog,
    volumes: VolumeSource,
    jobs: JobBoard,
    buckets: BucketBoard,
    mirrors: Arc<OnceLock<Arc<MirrorHost>>>,
    archives: Arc<ContainerLibrary>,
}

impl ServerState {
    pub fn new(catalog: DriveCatalog, volumes: VolumeSource) -> Self {
        Self {
            catalog,
            volumes,
            jobs: JobBoard::default(),
            buckets: BucketBoard::new(None, Vec::new(), AwsFiles::usual()),
            mirrors: Arc::new(OnceLock::new()),
            archives: Arc::new(ContainerLibrary::default()),
        }
    }

    pub fn with_mirrors(self, mirrors: MirrorHost) -> Self {
        drop(self.mirrors.set(Arc::new(mirrors)));
        self
    }

    pub fn mirror_slot(&self) -> Arc<OnceLock<Arc<MirrorHost>>> {
        Arc::clone(&self.mirrors)
    }

    pub fn mirrors(&self) -> Option<&Arc<MirrorHost>> {
        self.mirrors.get()
    }

    pub fn mirror_views(&self) -> Vec<MirrorView> {
        let views = self
            .mirrors
            .get()
            .map(|host| host.views())
            .unwrap_or_default();
        views
            .into_iter()
            .map(|view| self.with_names(view))
            .collect()
    }

    fn with_names(&self, view: MirrorView) -> MirrorView {
        let drive_id = self.catalog.id_of(std::path::Path::new(&view.drive_path));
        let drive_name = self
            .catalog
            .name_of(&drive_id)
            .unwrap_or_else(|_| view.drive_path.clone());
        let bucket = self.buckets.matching(&view.endpoint, &view.bucket);
        MirrorView {
            drive_id,
            drive_name,
            bucket_id: bucket
                .as_ref()
                .map(|found| found.id.clone())
                .unwrap_or_default(),
            bucket_name: bucket.map_or_else(|| view.bucket.clone(), |found| found.name),
            ..view
        }
    }

    pub fn check_not_mirrored(&self, place: &str, message: &str) -> Result<(), BrowseError> {
        let bucket = self.buckets.connected(place)?;
        let used = self
            .mirrors
            .get()
            .is_some_and(|host| host.uses_bucket(&bucket.endpoint, &bucket.bucket));
        Self::refuse_when(used, message)
    }

    fn refuse_when(used: bool, message: &str) -> Result<(), BrowseError> {
        match used {
            true => Err(BrowseError::InUse(message.to_string())),
            false => Ok(()),
        }
    }

    pub fn check_drive_not_mirrored(&self, id: &str, message: &str) -> Result<(), BrowseError> {
        let used = self.mirror_views().iter().any(|view| view.drive_id == id);
        Self::refuse_when(used, message)
    }

    pub fn volume(&self, id: &str) -> Result<Volume, BrowseError> {
        self.volumes
            .read()
            .into_iter()
            .find(|volume| DriveKey::of(&volume.path) == id)
            .ok_or(BrowseError::NoSuchDrive)
    }

    pub fn with_buckets(self, buckets: BucketBoard) -> Self {
        Self { buckets, ..self }
    }

    pub fn buckets(&self) -> &BucketBoard {
        &self.buckets
    }

    pub fn catalog(&self) -> &DriveCatalog {
        &self.catalog
    }

    pub fn archives(&self) -> Arc<ContainerLibrary> {
        Arc::clone(&self.archives)
    }

    pub fn jobs(&self) -> &JobBoard {
        &self.jobs
    }

    pub async fn drives(
        State(state): State<Arc<ServerState>>,
        Extension(visitor): Extension<Visitor>,
    ) -> Json<Vec<DriveView>> {
        match visitor.vault() {
            Some(vault) => Json(Vec::from_iter(state.catalog.people().vault_view(vault))),
            None => Self::all_drives(&state).await,
        }
    }

    async fn all_drives(state: &ServerState) -> Json<Vec<DriveView>> {
        let source = state.volumes.clone();
        let volumes = tokio::task::spawn_blocking(move || source.read())
            .await
            .unwrap_or_default();
        Json(state.catalog.views(volumes))
    }

    pub async fn items(
        State(state): State<Arc<ServerState>>,
        Path(id): Path<String>,
        Query(query): Query<FolderQuery>,
    ) -> Result<Json<FolderView>, BrowseError> {
        Self::items_of(&state, &id, &query.path).await
    }

    async fn items_of(
        state: &Arc<ServerState>,
        id: &str,
        path: &str,
    ) -> Result<Json<FolderView>, BrowseError> {
        match BucketBoard::is_place(id) {
            true => BucketRoutes::items(state, id, path).await,
            false => Self::drive_items(state, id, path.to_string()).await,
        }
    }

    async fn drive_items(
        state: &ServerState,
        id: &str,
        path: String,
    ) -> Result<Json<FolderView>, BrowseError> {
        let root = state.catalog.shared_root(id)?;
        let view = match ArchivePlace::find(&root, &path)? {
            Some(place) => ArchiveRoutes::items(state.archives(), place, path).await?,
            None => BlockingWork::run(move || FolderReader::read(&root, &path)).await?,
        };
        Ok(Json(view))
    }

    pub async fn watch(
        State(state): State<Arc<ServerState>>,
        Path(id): Path<String>,
        Query(query): Query<FolderQuery>,
    ) -> Result<Response, BrowseError> {
        match BucketBoard::is_place(&id) {
            true => Ok(BucketRoutes::quiet_watch()),
            false => Self::drive_watch(&state, &id, &query.path),
        }
    }

    fn drive_watch(state: &ServerState, id: &str, path: &str) -> Result<Response, BrowseError> {
        let root = state.catalog.shared_root(id)?;
        match ArchivePlace::find(&root, path)? {
            Some(_) => Ok(BucketRoutes::quiet_watch()),
            None => Self::folder_watch(&root, path),
        }
    }

    fn folder_watch(root: &std::path::Path, path: &str) -> Result<Response, BrowseError> {
        let folder = DriveFolder::resolve(root, path)?;
        Ok(FolderEvents::stream(&folder, path)?.into_response())
    }
}
