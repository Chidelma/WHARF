use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::{Extension, Json};
use futures_util::Stream;
use sluice_files::{DriveRoot, TransferAction, TransferRunner, TrashRecord};

use crate::{
    BlockingWork, BrowseError, Clock, FileChanges, Job, JobList, JobView, NameRequest, PathsAnswer,
    PathsRequest, RestoreRequest, ServerState, Transfer, TransferRequest, Visitor,
};

pub struct FileRoutes;

type Shared = State<Arc<ServerState>>;

impl FileRoutes {
    const JOBS_EVENT: &'static str = "jobs";
    const HEARTBEAT: &'static str = "heartbeat";
    const HEARTBEAT_EVERY: Duration = Duration::from_secs(15);
    const JOBS_EVERY: Duration = Duration::from_millis(500);

    pub async fn new_folder(
        State(state): Shared,
        Path(id): Path<String>,
        Json(request): Json<NameRequest>,
    ) -> Result<Json<PathsAnswer>, BrowseError> {
        let root = state.catalog().writable_root(&id)?;
        let path =
            BlockingWork::run(move || FileChanges::new_folder(&root, &request.path, &request.name))
                .await?;
        Ok(Json(PathsAnswer { paths: vec![path] }))
    }

    pub async fn rename(
        State(state): Shared,
        Path(id): Path<String>,
        Json(request): Json<NameRequest>,
    ) -> Result<Json<PathsAnswer>, BrowseError> {
        let root = state.catalog().writable_root(&id)?;
        let path =
            BlockingWork::run(move || FileChanges::rename(&root, &request.path, &request.name))
                .await?;
        Ok(Json(PathsAnswer { paths: vec![path] }))
    }

    pub async fn trash(
        State(state): Shared,
        Path(id): Path<String>,
        Json(request): Json<PathsRequest>,
    ) -> Result<Json<PathsAnswer>, BrowseError> {
        let root = state.catalog().writable_root(&id)?;
        let paths = BlockingWork::run(move || FileChanges::trash(&root, &request.paths)).await?;
        Ok(Json(PathsAnswer { paths }))
    }

    pub async fn trash_list(
        State(state): Shared,
        Path(id): Path<String>,
    ) -> Result<Json<Vec<TrashRecord>>, BrowseError> {
        let root = state.catalog().writable_root(&id)?;
        let records = BlockingWork::run(move || FileChanges::trash_list(&root)).await?;
        Ok(Json(records))
    }

    pub async fn restore(
        State(state): Shared,
        Path(id): Path<String>,
        Json(request): Json<RestoreRequest>,
    ) -> Result<Json<PathsAnswer>, BrowseError> {
        let root = state.catalog().writable_root(&id)?;
        let paths = BlockingWork::run(move || FileChanges::restore(&root, &request.ids)).await?;
        Ok(Json(PathsAnswer { paths }))
    }

    pub async fn transfer(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Json(request): Json<TransferRequest>,
    ) -> Result<(StatusCode, Json<JobView>), BrowseError> {
        let from = request.from.clone().unwrap_or_else(|| id.clone());
        visitor.check_place(&from)?;
        let origin = DriveRoot::open(&Self::origin_of(&state, &from, request.action)?)?;
        let root = DriveRoot::open(&state.catalog().writable_root(&id)?)?;
        let planned = root.clone();
        let library = state.archives();
        let title = Self::title_of(&request);
        let transfer =
            BlockingWork::run(move || Transfer::plan(&origin, &planned, library, &request)).await?;
        let job = state.jobs().start(visitor.owner(), title);
        let view = job.view();
        tokio::task::spawn_blocking(move || Self::run(&root, &transfer, &job));
        Ok((StatusCode::ACCEPTED, Json(view)))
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
        state: &ServerState,
        from: &str,
        action: TransferAction,
    ) -> Result<PathBuf, BrowseError> {
        match action {
            TransferAction::Copy => state.catalog().shared_root(from),
            TransferAction::Move => state.catalog().writable_root(from),
        }
    }

    fn run(root: &DriveRoot, transfer: &Transfer, job: &Job) {
        let runner = TransferRunner {
            root,
            source: transfer.source.as_ref(),
            progress: &job.progress,
            now: Clock::now_seconds(),
        };
        job.finish(runner.run(transfer.action, &transfer.plan));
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
