use std::sync::Arc;

use axum::body::{Body, BodyDataStream, Bytes};
use axum::extract::{Path, Query, State};
use axum::{Extension, Json};
use futures_util::StreamExt;
use sluice_files::{ClashRule, DriveRoot, FileError, ItemName, UploadFile, UploadStart};

use crate::{
    BlockingWork, BrowseError, Clock, Job, PathsAnswer, Places, ServerState, SpaceHold, SpaceRule,
    Spot, UploadQuery, UploadState, Visitor,
};

pub struct UploadRoutes;

type Shared = State<Arc<ServerState>>;

impl UploadRoutes {
    const ONE_VERSION: &'static str = "A second copy cannot be kept next to a shared file. Choose Replace, or put the copy in My files";
    const BATCH_BYTES: usize = 4 * 1024 * 1024;

    pub async fn check(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Json(start): Json<UploadStart>,
    ) -> Result<Json<UploadState>, BrowseError> {
        let (spot, start) = Self::place(&state, &visitor, &id, start)?;
        let rule = state.space_rule();
        let upload = BlockingWork::run(move || Self::room(&rule, &spot, start))
            .await?
            .0;
        Ok(Json(UploadState {
            offset: upload.offset(),
            clash: upload.clashes(),
        }))
    }

    pub async fn send(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Query(query): Query<UploadQuery>,
        body: Body,
    ) -> Result<Json<PathsAnswer>, BrowseError> {
        let (clash, offset) = (query.clash, query.offset);
        let title = format!("Uploading {}", query.name);
        Self::check_version(&id, &query.path, clash)?;
        let (spot, start) = Self::place(&state, &visitor, &id, query.start())?;
        let (rule, counted) = (state.space_rule(), spot.clone());
        let keeper = state.catalog().share_keeper();
        let (upload, held) = BlockingWork::run(move || {
            keeper.new_at(&spot.full().join(&start.name))?;
            Self::room(&rule, &spot, start)
        })
        .await?;
        let upload = Arc::new(upload);
        let job = state.jobs().start(visitor.owner(), title);
        job.progress.set_total(upload.size());
        job.progress.add_done(upload.offset());
        let received = Self::receive(&upload, &job, offset, body.into_data_stream()).await;
        let placed = Self::placed(upload, received, clash).await;
        let done = placed.is_ok();
        let rule = state.space_rule();
        BlockingWork::run(move || {
            Self::settle(held, done, &rule, &counted);
            Ok(())
        })
        .await?;
        job.finish(placed.as_ref().map(|_| 1).map_err(Self::file_error));
        Ok(Json(PathsAnswer {
            paths: placed?.into_iter().collect(),
        }))
    }

    async fn receive(
        upload: &Arc<UploadFile>,
        job: &Job,
        start: u64,
        mut stream: BodyDataStream,
    ) -> Result<(), BrowseError> {
        let mut offset = start;
        let mut batch = Vec::with_capacity(Self::BATCH_BYTES);
        while let Some(frame) = stream.next().await {
            Self::still_wanted(job)?;
            batch.extend_from_slice(
                &frame.map_err(|error| BrowseError::Unreadable(error.to_string()))?,
            );
            offset = Self::flush_when_full(upload, job, offset, &mut batch).await?;
        }
        Self::flush(upload, job, offset, &mut batch)
            .await
            .map(|_| ())
    }

    async fn flush_when_full(
        upload: &Arc<UploadFile>,
        job: &Job,
        offset: u64,
        batch: &mut Vec<u8>,
    ) -> Result<u64, BrowseError> {
        match batch.len() >= Self::BATCH_BYTES {
            true => Self::flush(upload, job, offset, batch).await,
            false => Ok(offset),
        }
    }

    async fn flush(
        upload: &Arc<UploadFile>,
        job: &Job,
        offset: u64,
        batch: &mut Vec<u8>,
    ) -> Result<u64, BrowseError> {
        let bytes = Bytes::from(std::mem::take(batch));
        let sent = bytes.len() as u64;
        let file = Arc::clone(upload);
        let saved = BlockingWork::run(move || Ok(file.append(offset, &bytes)?)).await?;
        job.progress
            .add_done(saved.saturating_sub(job.progress.done_bytes()));
        Ok(offset + sent)
    }

    async fn placed(
        upload: Arc<UploadFile>,
        received: Result<(), BrowseError>,
        rule: ClashRule,
    ) -> Result<Option<String>, BrowseError> {
        received.or_else(|error| Self::dropped(&upload, error))?;
        BlockingWork::run(move || Ok(upload.finish(rule, Clock::now_seconds())?)).await
    }

    fn dropped(upload: &UploadFile, error: BrowseError) -> Result<(), BrowseError> {
        match error {
            BrowseError::Cancelled => upload.cancel().map_err(BrowseError::from).and(Err(error)),
            _ => Err(error),
        }
    }

    fn still_wanted(job: &Job) -> Result<(), BrowseError> {
        match job.progress.is_cancelled() {
            true => Err(BrowseError::Cancelled),
            false => Ok(()),
        }
    }

    fn file_error(error: &BrowseError) -> FileError {
        match error {
            BrowseError::Cancelled => FileError::Cancelled,
            other => FileError::Io(other.to_string()),
        }
    }

    fn place(
        state: &ServerState,
        visitor: &Visitor,
        id: &str,
        start: UploadStart,
    ) -> Result<(Spot, UploadStart), BrowseError> {
        ItemName::check(&start.name)?;
        let places = Places::new(state.catalog(), visitor);
        let (spot, name) = places.upload(id, &start.path, &start.name)?;
        let path = spot.path.clone();
        Ok((
            spot,
            UploadStart {
                path,
                name,
                ..start
            },
        ))
    }

    fn check_version(id: &str, path: &str, clash: ClashRule) -> Result<(), BrowseError> {
        match Places::is_shared_list(id, path) && clash == ClashRule::KeepBoth {
            true => Err(BrowseError::NotYours(Self::ONE_VERSION)),
            false => Ok(()),
        }
    }

    fn room(
        rule: &SpaceRule,
        spot: &Spot,
        start: UploadStart,
    ) -> Result<(UploadFile, Option<SpaceHold>), BrowseError> {
        rule.check_file(spot, start.size)?;
        let upload = UploadFile::open(&DriveRoot::open(&spot.root)?, start)?;
        let held = rule.hold(spot, upload.size().saturating_sub(upload.offset()))?;
        Ok((upload, held))
    }

    fn settle(held: Option<SpaceHold>, placed: bool, rule: &SpaceRule, spot: &Spot) {
        match placed {
            true => held.into_iter().for_each(SpaceHold::keep),
            false => {
                drop(held);
                rule.count_again(spot);
            }
        }
    }
}
