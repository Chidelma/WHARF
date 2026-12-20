use std::sync::Arc;

use axum::body::{BodyDataStream, Bytes};
use futures_util::StreamExt;
use sluice_files::{ClashRule, FileError, UploadFile};

use crate::{BlockingWork, BrowseError, Clock, Job, SpaceHold};

pub struct UploadWork {
    pub upload: Arc<UploadFile>,
    pub job: Arc<Job>,
    pub clash: ClashRule,
    pub held: Option<SpaceHold>,
}

impl UploadWork {
    const BATCH_BYTES: usize = 4 * 1024 * 1024;

    pub async fn run(
        self,
        offset: u64,
        stream: BodyDataStream,
    ) -> Result<Option<String>, BrowseError> {
        let received = Self::receive(&self.upload, &self.job, offset, stream).await;
        let placed = Self::placed(self.upload, received, self.clash).await;
        let kept = self.held.filter(|_| placed.is_ok());
        kept.into_iter().for_each(SpaceHold::keep);
        self.job
            .finish(placed.as_ref().map(|_| 1).map_err(Self::file_error));
        placed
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
}
