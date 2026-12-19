use std::io::{BufWriter, Write};

use axum::body::{Body, Bytes};
use futures_util::{StreamExt, stream};
use tokio::sync::mpsc::{self, Receiver};
use tokio::task::JoinHandle;

use crate::{BrowseError, ChannelWriter};

pub struct ChunkBody;

type Work = JoinHandle<Result<(), BrowseError>>;

impl ChunkBody {
    const BUFFER_BYTES: usize = 256 * 1024;
    const WAITING_CHUNKS: usize = 8;

    pub async fn from_writer<F>(write: F) -> Result<Body, BrowseError>
    where
        F: FnOnce(&mut dyn Write) -> Result<(), BrowseError> + Send + 'static,
    {
        let (sender, mut receiver) = mpsc::channel::<Bytes>(Self::WAITING_CHUNKS);
        let work = tokio::task::spawn_blocking(move || {
            let mut out = BufWriter::with_capacity(Self::BUFFER_BYTES, ChannelWriter::new(sender));
            write(&mut out)?;
            out.flush()
                .map_err(|error| BrowseError::Unreadable(error.to_string()))
        });
        match receiver.recv().await {
            Some(first) => Ok(Self::body(first, receiver, work)),
            None => Self::empty(work).await,
        }
    }

    async fn empty(work: Work) -> Result<Body, BrowseError> {
        work.await
            .map_err(|error| BrowseError::Unreadable(error.to_string()))??;
        Ok(Body::empty())
    }

    fn body(first: Bytes, receiver: Receiver<Bytes>, work: Work) -> Body {
        let rest = stream::unfold(receiver, |mut receiver| async move {
            let chunk = receiver.recv().await?;
            Some((Ok(chunk), receiver))
        });
        let end = stream::once(Self::problem(work)).filter_map(|problem| async { problem });
        Body::from_stream(stream::once(async { Ok(first) }).chain(rest).chain(end))
    }

    async fn problem(work: Work) -> Option<Result<Bytes, std::io::Error>> {
        let result = work.await.map_err(std::io::Error::other);
        let failed = result.and_then(|done| done.map_err(std::io::Error::other));
        failed.err().map(Err)
    }
}
