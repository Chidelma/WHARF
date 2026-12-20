use std::convert::Infallible;
use std::path::{Path as FilePath, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::{Extension, Json};
use futures_util::Stream;
use sluice_files::{ItemName, TransferAction, TrashRecord};

use crate::{
    BlockingWork, BrowseError, FileChanges, JobList, JobView, NameRequest, PathsAnswer,
    PathsRequest, Places, RestoreRequest, ServerState, ShareKeeper, Spot, TransferRequest,
    TransferStart, Visitor,
};

pub struct FileRoutes;

type Shared = State<Arc<ServerState>>;

impl FileRoutes {
    const WHOLE_DRIVE: &'static str = "Only the trash of My files can be emptied here";
    const JOBS_EVENT: &'static str = "jobs";
    const HEARTBEAT: &'static str = "heartbeat";
    const HEARTBEAT_EVERY: Duration = Duration::from_secs(15);
    const JOBS_EVERY: Duration = Duration::from_millis(500);

    pub async fn new_folder(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Json(request): Json<NameRequest>,
    ) -> Result<Json<PathsAnswer>, BrowseError> {
        let spot = Places::new(state.catalog(), &visitor).write(&id, &request.path)?;
        let keeper = state.catalog().share_keeper();
        let path = BlockingWork::run(move || {
            ItemName::check(&request.name)?;
            keeper.new_at(&spot.full().join(&request.name))?;
            let made = FileChanges::new_folder(&spot.root, &spot.path, &request.name)?;
            Ok(spot.shown(&made))
        })
        .await?;
        Ok(Json(PathsAnswer { paths: vec![path] }))
    }

    pub async fn rename(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Json(request): Json<NameRequest>,
    ) -> Result<Json<PathsAnswer>, BrowseError> {
        let spot = Places::new(state.catalog(), &visitor).change(&id, &request.path)?;
        let keeper = state.catalog().share_keeper();
        let path = BlockingWork::run(move || {
            ItemName::check(&request.name)?;
            let target = spot.full().with_file_name(&request.name);
            keeper.make_way_when_free(&spot.full(), &target)?;
            let renamed = FileChanges::rename(&spot.root, &spot.path, &request.name)?;
            keeper.moved(&spot.full(), &target)?;
            Ok(spot.shown(&renamed))
        })
        .await?;
        Ok(Json(PathsAnswer { paths: vec![path] }))
    }

    pub async fn trash(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Json(request): Json<PathsRequest>,
    ) -> Result<Json<PathsAnswer>, BrowseError> {
        let places = Places::new(state.catalog(), &visitor);
        let spots = request
            .paths
            .iter()
            .map(|path| places.change(&id, path))
            .collect::<Result<Vec<_>, _>>()?;
        let root = Self::one_root(&spots)?;
        let keeper = state.catalog().share_keeper();
        let paths = BlockingWork::run(move || Self::put_away(&root, &spots, &keeper)).await?;
        Ok(Json(PathsAnswer { paths }))
    }

    fn put_away(
        root: &FilePath,
        spots: &[Spot],
        keeper: &ShareKeeper,
    ) -> Result<Vec<String>, BrowseError> {
        let paths: Vec<String> = spots.iter().map(|spot| spot.path.clone()).collect();
        let gone = FileChanges::trash(root, &paths, &|path| keeper.gone(path))?;
        Ok(spots
            .iter()
            .zip(gone)
            .map(|(spot, path)| spot.shown(&path))
            .collect())
    }

    fn one_root(spots: &[Spot]) -> Result<PathBuf, BrowseError> {
        let first = spots.first().ok_or(BrowseError::BadPath)?;
        spots
            .iter()
            .all(|spot| spot.root == first.root)
            .then(|| first.root.clone())
            .ok_or(BrowseError::BadPath)
    }

    pub async fn trash_list(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
    ) -> Result<Json<Vec<TrashRecord>>, BrowseError> {
        let spot = Places::new(state.catalog(), &visitor).own(&id)?;
        let records = BlockingWork::run(move || FileChanges::trash_list(&spot.root)).await?;
        Ok(Json(records))
    }

    pub async fn empty_trash(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
    ) -> Result<StatusCode, BrowseError> {
        let spot = Places::new(state.catalog(), &visitor).own(&id)?;
        Self::check_own_vault(&spot)?;
        let rule = state.space_rule();
        BlockingWork::run(move || {
            let emptied = FileChanges::empty_trash(&spot.root);
            rule.count_again(&spot);
            emptied.map(drop)
        })
        .await?;
        Ok(StatusCode::NO_CONTENT)
    }

    fn check_own_vault(spot: &Spot) -> Result<(), BrowseError> {
        match spot.counted {
            true => Ok(()),
            false => Err(BrowseError::NotYours(Self::WHOLE_DRIVE)),
        }
    }

    pub async fn restore(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Json(request): Json<RestoreRequest>,
    ) -> Result<Json<PathsAnswer>, BrowseError> {
        let spot = Places::new(state.catalog(), &visitor).own(&id)?;
        let keeper = state.catalog().share_keeper();
        let paths =
            BlockingWork::run(move || Self::bring_back(&spot.root, &request.ids, &keeper)).await?;
        Ok(Json(PathsAnswer { paths }))
    }

    fn bring_back(
        root: &FilePath,
        ids: &[String],
        keeper: &ShareKeeper,
    ) -> Result<Vec<String>, BrowseError> {
        let records = FileChanges::trash_list(root)?;
        records
            .iter()
            .filter(|record| ids.contains(&record.id))
            .try_for_each(|record| keeper.new_at(&root.join(&record.path)))?;
        let paths = FileChanges::restore(root, ids)?;
        paths
            .iter()
            .try_for_each(|path| keeper.gone(&root.join(path)))?;
        Ok(paths)
    }

    pub async fn transfer(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Json(request): Json<TransferRequest>,
    ) -> Result<(StatusCode, Json<JobView>), BrowseError> {
        let places = Places::new(state.catalog(), &visitor);
        let origins = Self::origins_of(&places, &id, &request)?;
        let target = places.write(&id, &request.to)?;
        let title = Self::title_of(&request);
        let start = TransferStart {
            origins,
            target,
            keeper: state.catalog().share_keeper(),
            rule: state.space_rule(),
        };
        let library = state.archives();
        let ready = BlockingWork::run(move || start.prepare(library, &request)).await?;
        let job = state.jobs().start(visitor.owner(), title);
        let view = job.view();
        tokio::task::spawn_blocking(move || ready.run(&job));
        Ok((StatusCode::ACCEPTED, Json(view)))
    }

    fn origins_of(
        places: &Places<'_>,
        id: &str,
        request: &TransferRequest,
    ) -> Result<Vec<Spot>, BrowseError> {
        let from = request.from.as_deref().unwrap_or(id);
        request
            .paths
            .iter()
            .map(|path| Self::origin_of(places, from, path, request.action))
            .collect()
    }

    pub async fn jobs(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
    ) -> Json<JobList> {
        Json(JobList {
            jobs: state.jobs().views(visitor.vault()),
        })
    }

    pub async fn cancel(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<u64>,
    ) -> Result<Json<JobView>, BrowseError> {
        Ok(Json(state.jobs().cancel(visitor.vault(), id)?))
    }

    pub async fn clear(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
    ) -> Json<JobList> {
        state.jobs().clear_finished(visitor.vault());
        Json(JobList {
            jobs: state.jobs().views(visitor.vault()),
        })
    }

    pub async fn watch_jobs(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
    ) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
        let events = futures_util::stream::unfold((state, visitor, None), Self::next_jobs);
        let heartbeat = Event::default().event(Self::HEARTBEAT).data("");
        let keep_alive = KeepAlive::new()
            .interval(Self::HEARTBEAT_EVERY)
            .event(heartbeat);
        Sse::new(events).keep_alive(keep_alive)
    }

    async fn next_jobs(
        watch: (Arc<ServerState>, Visitor, Option<Vec<JobView>>),
    ) -> Option<(
        Result<Event, Infallible>,
        (Arc<ServerState>, Visitor, Option<Vec<JobView>>),
    )> {
        let (state, visitor, last) = watch;
        let jobs = Self::changed_jobs(&state, visitor.vault(), last.as_ref()).await;
        let event = Event::default()
            .event(Self::JOBS_EVENT)
            .json_data(JobList { jobs: jobs.clone() })
            .unwrap_or_default();
        Some((Ok(event), (state, visitor, Some(jobs))))
    }

    async fn changed_jobs(
        state: &ServerState,
        owner: Option<&str>,
        last: Option<&Vec<JobView>>,
    ) -> Vec<JobView> {
        loop {
            let jobs = state.jobs().views(owner);
            if last != Some(&jobs) {
                return jobs;
            }
            tokio::time::sleep(Self::JOBS_EVERY).await;
        }
    }

    fn origin_of(
        places: &Places<'_>,
        from: &str,
        path: &str,
        action: TransferAction,
    ) -> Result<Spot, BrowseError> {
        match action {
            TransferAction::Copy => places.read(from, path),
            TransferAction::Move => places.change(from, path),
        }
    }

    fn title_of(request: &TransferRequest) -> String {
        let verb = Self::verb_of(request.action);
        let count = request.paths.len();
        let first = request
            .paths
            .first()
            .map(|path| Self::last_part(path))
            .unwrap_or_default();
        Self::title_with(verb, count, first)
    }

    fn title_with(verb: &str, count: usize, first: &str) -> String {
        match count {
            1 => format!("{verb} {first}"),
            _ => format!("{verb} {count} items"),
        }
    }

    fn verb_of(action: TransferAction) -> &'static str {
        match action {
            TransferAction::Copy => "Copying",
            TransferAction::Move => "Moving",
        }
    }

    fn last_part(path: &str) -> &str {
        path.rsplit('/').next().unwrap_or(path)
    }
}
