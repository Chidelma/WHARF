use std::path::Path as FilePath;
use std::sync::Arc;

use axum::body::{Body, BodyDataStream, Bytes};
use axum::extract::{Path, Query, State};
use axum::{Extension, Json};
use futures_util::StreamExt;
use sluice_files::{ClashRule, DriveRoot, FileError, UploadFile, UploadStart};

use crate::{
    BlockingWork, BrowseError, Clock, Job, PathsAnswer, ServerState, UploadQuery, UploadState,
    Visitor,
};

pub struct UploadRoutes;

type Shared = State<Arc<ServerState>>;

impl UploadRoutes {
    const BATCH_BYTES: usize = 4 * 1024 * 1024;

    pub async fn check(
        State(state): Shared,
        Path(id): Path<String>,
        Json(start): Json<UploadStart>,
    ) -> Result<Json<UploadState>, BrowseError> {
        let root = state.catalog().writable_root(&id)?;
        let upload = BlockingWork::run(move || Self::upload(&root, start)).await?;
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
        let root = state.catalog().writable_root(&id)?;
        let (rule, offset) = (query.clash, query.offset);
        let title = format!("Uploading {}", query.name);
        let upload = Arc::new(BlockingWork::run(move || Self::upload(&root, query.start())).await?);
        let job = state.jobs().start(visitor.owner(), title);
        job.progress.set_total(upload.size());
        job.progress.add_done(upload.offset());
        let received = Self::receive(&upload, &job, offset, body.into_data_stream()).await;
        let placed = Self::placed(upload, received, rule).await;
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

    fn upload(root: &FilePath, start: UploadStart) -> Result<UploadFile, BrowseError> {
        let drive = DriveRoot::open(root)?;
        Ok(UploadFile::open(&drive, start)?)
    }
}
