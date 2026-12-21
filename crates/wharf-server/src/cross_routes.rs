use std::path::Path;
use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::{Extension, Json};
use tokio::runtime::Handle;
use wharf_accounts::ShareLevel;
use wharf_files::{DriveRoot, FileError};

use crate::{
    ArchivePlace, BrowseError, BucketDownload, BucketPrivacy, BucketUpload, CrossDirection,
    CrossNames, CrossRequest, CrossStep, JobView, Places, ServerState, ShareKeeper, Visitor,
};

pub struct CrossRoutes;

type Started = Result<(StatusCode, Json<JobView>), BrowseError>;

impl CrossRoutes {
    const MIRROR_TARGET: &'static str =
        "This bucket is the mirror of a drive. Copy the files to that drive instead";

    const INSIDE_ARCHIVE: &'static str = "These files are inside a compressed file or a disk image. Copy them to a drive first, then to the bucket";

    pub async fn copy(
        State(state): State<Arc<ServerState>>,
        Extension(visitor): Extension<Visitor>,
        Json(request): Json<CrossRequest>,
    ) -> Started {
        let direction = CrossDirection::of(&request)?;
        Self::start(state, &visitor, request, direction).await
    }

    async fn start(
        state: Arc<ServerState>,
        visitor: &Visitor,
        request: CrossRequest,
        direction: CrossDirection,
    ) -> Started {
        match direction {
            CrossDirection::Upload => Self::upload(state, visitor, request).await,
            CrossDirection::Download => Self::download(state, visitor, request).await,
        }
    }

    async fn upload(state: Arc<ServerState>, visitor: &Visitor, request: CrossRequest) -> Started {
        let places = Places::new(state.catalog(), visitor);
        let root = places.whole(&request.from, ShareLevel::View)?;
        Self::check_sources(&places, &request)?;
        Self::check_on_disk(&root, &request.paths)?;
        state.check_not_mirrored(&request.to, Self::MIRROR_TARGET)?;
        let store = state.buckets().store(&request.to)?;
        let title = CrossNames::title(&request.paths, &state.buckets().name_of(&request.to)?);
        let upload = BucketUpload::new(root, store);
        let steps = upload.plan(&request).await?;
        let job = state.jobs().start(None, title);
        let view = job.view();
        let handle = Handle::current();
        tokio::task::spawn_blocking(move || {
            job.finish(handle.block_on(upload.run(&steps, &job.progress)))
        });
        Ok((StatusCode::ACCEPTED, Json(view)))
    }

    fn check_sources(places: &Places<'_>, request: &CrossRequest) -> Result<(), BrowseError> {
        request
            .paths
            .iter()
            .try_for_each(|path| places.check_open(&request.from, path))
    }

    fn check_targets(places: &Places<'_>, request: &CrossRequest) -> Result<(), BrowseError> {
        request.paths.iter().try_for_each(|path| {
            let target = CrossNames::join(&request.folder, CrossNames::last_part(path));
            places.check_open(&request.to, &target)
        })
    }

    fn check_mirror_sources(
        state: &ServerState,
        request: &CrossRequest,
    ) -> Result<(), BrowseError> {
        let privacy = BucketPrivacy::of(state, &request.from)?;
        request
            .paths
            .iter()
            .try_for_each(|path| privacy.check(path))
    }

    fn check_on_disk(root: &Path, paths: &[String]) -> Result<(), BrowseError> {
        let places = paths
            .iter()
            .filter_map(|path| ArchivePlace::find_inside(root, path).transpose())
            .collect::<Result<Vec<_>, _>>()?;
        match places.is_empty() {
            true => Ok(()),
            false => Err(BrowseError::BadSetting(String::from(Self::INSIDE_ARCHIVE))),
        }
    }

    async fn download(
        state: Arc<ServerState>,
        visitor: &Visitor,
        request: CrossRequest,
    ) -> Started {
        let places = Places::new(state.catalog(), visitor);
        let folder = places.whole(&request.to, ShareLevel::Edit)?;
        Self::check_targets(&places, &request)?;
        Self::check_mirror_sources(&state, &request)?;
        let root = DriveRoot::open(&folder)?;
        let keeper = state.catalog().share_keeper();
        let store = state.buckets().store(&request.from)?;
        let title = CrossNames::title(&request.paths, &places.name_of(&request.to)?);
        let download = BucketDownload::new(root, store);
        let steps = download.plan(&request).await?;
        let job = state.jobs().start(None, title);
        let view = job.view();
        let handle = Handle::current();
        tokio::task::spawn_blocking(move || {
            let make_way = |step: &CrossStep| Self::end_share(&keeper, &folder.join(&step.target));
            job.finish(handle.block_on(download.run(&steps, &job.progress, &make_way)))
        });
        Ok((StatusCode::ACCEPTED, Json(view)))
    }

    fn end_share(keeper: &ShareKeeper, target: &Path) -> Result<(), FileError> {
        keeper
            .gone(target)
            .and_then(|()| keeper.new_at(target))
            .map_err(|error| FileError::Io(error.to_string()))
    }
}
