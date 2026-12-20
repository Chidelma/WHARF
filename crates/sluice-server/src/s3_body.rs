use axum::body::{BodyDataStream, Bytes};
use futures_util::StreamExt;

use crate::{AwsChunkedReader, ByteSink, PutDetails, S3Error, SentBody};

pub struct S3Body;

type Pumped<S> = (Option<S>, Result<(), S3Error>);

impl S3Body {
    const BATCH_BYTES: usize = 4 * 1024 * 1024;

    pub async fn receive<S: ByteSink>(
        sink: S,
        details: &PutDetails,
        sent: SentBody,
    ) -> Result<S, S3Error> {
        let SentBody { body, chunks } = sent;
        let reader = details.chunked.then(|| AwsChunkedReader::new(chunks));
        let (sink, result) = Self::pump(sink, reader, body.into_data_stream(), details).await;
        let checked = result.and_then(|_| Self::check_count(sink.as_ref(), details));
        Self::kept(sink, checked)
    }

    async fn pump<S: ByteSink>(
        sink: S,
        mut reader: Option<AwsChunkedReader>,
        mut stream: BodyDataStream,
        details: &PutDetails,
    ) -> Pumped<S> {
        let mut sink = Some(sink);
        let mut batch = Vec::with_capacity(Self::BATCH_BYTES);
        while let Some(frame) = stream.next().await {
            let decoded = Self::decode(reader.as_mut(), frame, &mut batch);
            let full = decoded.is_ok() && batch.len() >= Self::BATCH_BYTES;
            if decoded.is_err() {
                return (sink, decoded);
            }
            if full {
                let (back, saved) = Self::flush(sink, std::mem::take(&mut batch)).await;
                let saved = saved.and_then(|_| Self::check_most(back.as_ref(), details));
                sink = back;
                if saved.is_err() {
                    return (sink, saved);
                }
            }
        }
        let (sink, saved) = Self::flush(sink, batch).await;
        let ended = reader.as_ref().map_or(Ok(()), AwsChunkedReader::finish);
        (sink, saved.and(ended))
    }

    fn decode(
        reader: Option<&mut AwsChunkedReader>,
        frame: Result<Bytes, axum::Error>,
        batch: &mut Vec<u8>,
    ) -> Result<(), S3Error> {
        let bytes = frame.map_err(|error| S3Error::of_body(error, S3Error::IncompleteBody))?;
        match reader {
            Some(reader) => reader.push(&bytes, batch),
            None => {
                batch.extend_from_slice(&bytes);
                Ok(())
            }
        }
    }

    async fn flush<S: ByteSink>(sink: Option<S>, batch: Vec<u8>) -> Pumped<S> {
        let Some(mut sink) = sink else {
            return (None, Err(S3Error::IncompleteBody));
        };
        let joined = tokio::task::spawn_blocking(move || {
            let saved = sink.put(&batch);
            (Some(sink), saved)
        })
        .await;
        joined.unwrap_or_else(|error| (None, Err(S3Error::InternalError(error.to_string()))))
    }

    fn check_most<S: ByteSink>(sink: Option<&S>, details: &PutDetails) -> Result<(), S3Error> {
        let received = sink.map(ByteSink::count).unwrap_or_default();
        match details.length.is_some_and(|length| received > length) {
            true => Err(S3Error::IncompleteBody),
            false => Ok(()),
        }
    }

    fn check_count<S: ByteSink>(sink: Option<&S>, details: &PutDetails) -> Result<(), S3Error> {
        details.check_length(sink.map(ByteSink::count).unwrap_or_default())
    }

    fn kept<S: ByteSink>(sink: Option<S>, result: Result<(), S3Error>) -> Result<S, S3Error> {
        match (sink, result) {
            (Some(sink), Ok(())) => Ok(sink),
            (Some(sink), Err(error)) => {
                sink.discard();
                Err(error)
            }
            (None, result) => Err(result.err().unwrap_or(S3Error::IncompleteBody)),
        }
    }
}
