use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};

use wharf_s3::AwsFiles;
use wharf_volumes::Volume;

use crate::{
    AppBoard, ArchivePlace, ArchiveRoutes, BlockingWork, BrowseError, BucketBoard, BucketRoutes,
    ContainerLibrary, DriveCatalog, DriveFolder, DriveKey, DriveView, FolderEvents, FolderQuery,
    FolderReader, FolderView, JobBoard, MachineDoor, MachineDrives, MachineKey, MachineLogin,
    MirrorHost, MirrorView, PeopleDrive, PeopleReport, PeopleSetup, PlaceList, Places, ShareMark,
    SpaceBook, SpaceLimits, SpaceRule, Spot, VisitBook, Visitor, VolumeSource,
};

pub struct ServerState {
    catalog: DriveCatalog,
    volumes: VolumeSource,
    jobs: JobBoard,
    buckets: BucketBoard,
    mirrors: Arc<OnceLock<Arc<MirrorHost>>>,
    archives: Arc<ContainerLibrary>,
    space: Arc<SpaceBook>,
    apps: AppBoard,
    machine_key: MachineKey,
    machine_door: Arc<MachineDoor>,
    visits: VisitBook,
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
            space: Arc::default(),
            apps: AppBoard::default(),
            machine_key: MachineKey::default(),
            machine_door: Arc::new(MachineDoor::new(MachineLogin::off())),
            visits: VisitBook::default(),
        }
    }

    pub fn with_apps(self, apps: AppBoard) -> Self {
        Self { apps, ..self }
    }

    pub fn with_machine_key(self, machine_key: MachineKey) -> Self {
        Self {
            machine_key,
            ..self
        }
    }

    pub fn visits(&self) -> &VisitBook {
        &self.visits
    }

    pub fn machine_key(&self) -> &MachineKey {
        &self.machine_key
    }

    pub fn with_machine_login(self, login: MachineLogin) -> Self {
        Self {
            machine_door: Arc::new(MachineDoor::new(login)),
            ..self
        }
    }

    pub fn machine_door(&self) -> &MachineDoor {
        &self.machine_door
    }

    pub fn apps(&self) -> &AppBoard {
        &self.apps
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
        Self::refuse_when(self.is_mirror_bucket(place)?, message)
    }

    pub fn is_mirror_bucket(&self, place: &str) -> Result<bool, BrowseError> {
        let bucket = self.buckets.connected(place)?;
        Ok(self
            .mirrors
            .get()
            .is_some_and(|host| host.uses_bucket(&bucket.endpoint, &bucket.bucket)))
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

    pub fn space_rule(&self) -> SpaceRule {
        self.space_rule_of(SpaceLimits {
            file_bytes: self.catalog.limits().file_bytes,
            space_bytes: None,
        })
    }

    pub fn space_rule_of(&self, limits: SpaceLimits) -> SpaceRule {
        SpaceRule::new(limits, Arc::clone(&self.space))
    }

    pub fn people_report(&self) -> PeopleReport {
        let setup = self.catalog.setup();
        let volumes = self.volumes.read();
        let away = setup
            .drives
            .iter()
            .filter(|drive| !volumes.iter().any(|volume| volume.path == **drive))
            .map(|drive| Self::away_drive(drive));
        let here = self.catalog.views(volumes.clone()).into_iter();
        PeopleReport {
            drives: here
                .map(|view| self.people_drive(view, &setup))
                .chain(away)
                .collect(),
            limits: setup.limits,
            people: self.catalog.people().views(),
        }
    }

    pub fn open_for_people(&self, id: &str) -> Result<(), BrowseError> {
        let volume = self.volume(id)?;
        self.apps.check_free(&volume.path)?;
        self.catalog.open_for_people(&volume)
    }

    fn people_drive(&self, view: DriveView, setup: &PeopleSetup) -> PeopleDrive {
        let path = std::path::Path::new(&view.path);
        PeopleDrive {
            group: self.apps.group_on(path).unwrap_or_default(),
            open: view.shared && setup.is_open(path),
            writable: view.writable,
            connected: true,
            id: view.id,
            name: view.name,
            path: view.path,
        }
    }

    fn away_drive(drive: &std::path::Path) -> PeopleDrive {
        let name = drive.file_name().unwrap_or(drive.as_os_str());
        PeopleDrive {
            id: DriveKey::of(drive),
            name: name.to_string_lossy().into_owned(),
            path: drive.display().to_string(),
            open: true,
            connected: false,
            writable: false,
            group: String::new(),
        }
    }

    pub fn jobs(&self) -> &JobBoard {
        &self.jobs
    }

    pub async fn drives(
        State(state): State<Arc<ServerState>>,
        Extension(visitor): Extension<Visitor>,
    ) -> Json<Vec<DriveView>> {
        let source = state.volumes.clone();
        let machine = state.catalog.machine().clone();
        let wanted = visitor.is_machine();
        let (volumes, computer) = tokio::task::spawn_blocking(move || {
            (source.read(), Self::machine_volumes(&machine, wanted))
        })
        .await
        .unwrap_or_default();
        Json(PlaceList::of(&state.catalog, &visitor, volumes, computer))
    }

    fn machine_volumes(machine: &MachineDrives, wanted: bool) -> Vec<Volume> {
        match wanted {
            true => machine.read(),
            false => Vec::new(),
        }
    }

    pub async fn items(
        State(state): State<Arc<ServerState>>,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Query(query): Query<FolderQuery>,
    ) -> Result<Json<FolderView>, BrowseError> {
        match BucketBoard::is_place(&id) {
            true => BucketRoutes::items(&state, &id, &query.path).await,
            false => Self::place_items(state, visitor, id, query.path).await,
        }
    }

    async fn place_items(
        state: Arc<ServerState>,
        visitor: Visitor,
        id: String,
        path: String,
    ) -> Result<Json<FolderView>, BrowseError> {
        match Places::is_shared_list(&id, &path) {
            true => Self::shared_list(state, visitor, id).await,
            false => Self::folder_items(&state, &visitor, &id, path).await,
        }
    }

    async fn shared_list(
        state: Arc<ServerState>,
        visitor: Visitor,
        id: String,
    ) -> Result<Json<FolderView>, BrowseError> {
        let view = BlockingWork::run(move || {
            let shared = Places::new(&state.catalog, &visitor).shared_items(&id)?;
            Ok(FolderView::of_shares(shared))
        })
        .await?;
        Ok(Json(view))
    }

    async fn folder_items(
        state: &ServerState,
        visitor: &Visitor,
        id: &str,
        path: String,
    ) -> Result<Json<FolderView>, BrowseError> {
        let places = Places::new(&state.catalog, visitor);
        let spot = places.read(id, &path)?;
        let locked = places.write(id, &path).is_err();
        let shown = path.clone();
        let shares = state.own_shares(&places, id, &path);
        let view = match ArchivePlace::find(&spot.root, &spot.path)? {
            Some(place) => ArchiveRoutes::items(state.archives(), place, path).await?,
            None => {
                BlockingWork::run(move || FolderReader::read(&spot.root, &spot.path, &spot.private))
                    .await?
            }
        };
        Ok(Json(FolderView {
            read_only: view.read_only || locked,
            shares,
            path: shown,
            ..view
        }))
    }

    fn own_shares(&self, places: &Places<'_>, id: &str, path: &str) -> BTreeMap<String, ShareMark> {
        let book = self.catalog.people().shares().book();
        let inside = places
            .share_place(id, path)
            .map(|place| book.inside(&place))
            .unwrap_or_default();
        inside
            .into_iter()
            .map(|share| (share.place.name().to_string(), ShareMark::of_own(&share)))
            .collect()
    }

    pub async fn watch(
        State(state): State<Arc<ServerState>>,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Query(query): Query<FolderQuery>,
    ) -> Result<Response, BrowseError> {
        let quiet = [
            BucketBoard::is_place(&id),
            Places::is_shared_list(&id, &query.path),
        ];
        match quiet.contains(&true) {
            true => Ok(BucketRoutes::quiet_watch()),
            false => Self::drive_watch(&state, visitor, id, query.path),
        }
    }

    fn drive_watch(
        state: &Arc<Self>,
        visitor: Visitor,
        id: String,
        path: String,
    ) -> Result<Response, BrowseError> {
        let spot = Places::new(&state.catalog, &visitor).read(&id, &path)?;
        let (state, shown) = (Arc::clone(state), path.clone());
        let allowed = move || {
            let places = Places::new(&state.catalog, &visitor);
            places.read(&id, &path).is_ok()
        };
        match ArchivePlace::find(&spot.root, &spot.path)? {
            Some(_) => Ok(BucketRoutes::quiet_watch()),
            None => Self::folder_watch(&spot, &shown, Box::new(allowed)),
        }
    }

    fn folder_watch(
        spot: &Spot,
        path: &str,
        allowed: Box<dyn Fn() -> bool + Send>,
    ) -> Result<Response, BrowseError> {
        let folder = DriveFolder::resolve(&spot.root, &spot.path)?;
        Ok(FolderEvents::stream(&folder, path, allowed)?.into_response())
    }
}
