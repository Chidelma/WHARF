use axum::body::{Body, BodyDataStream, Bytes};
use futures_util::{StreamExt, stream};
use sha2::{Digest, Sha256};

use crate::S3Error;

pub struct CheckedBody {
    stream: BodyDataStream,
    hasher: Sha256,
    wanted: String,
    ended: bool,
}

type Frame = Result<Bytes, S3Error>;

impl CheckedBody {
    pub fn wrap(body: Body, wanted: Option<String>) -> Body {
        match wanted {
            Some(wanted) => Self::checked(body, wanted),
            None => body,
        }
    }

    fn checked(body: Body, wanted: String) -> Body {
        let start = Self {
            stream: body.into_data_stream(),
            hasher: Sha256::new(),
            wanted,
            ended: false,
        };
        Body::from_stream(stream::unfold(start, Self::next))
    }

    async fn next(mut self) -> Option<(Frame, Self)> {
        if self.ended {
            return None;
        }
        match self.stream.next().await {
            Some(frame) => Some(self.pass(frame)),
            None => self.end(),
        }
    }

    fn pass(mut self, frame: Result<Bytes, axum::Error>) -> (Frame, Self) {
        let frame = frame.map_err(|_| S3Error::IncompleteBody);
        self.ended = frame.is_err();
        frame.iter().for_each(|bytes| self.hasher.update(bytes));
        (frame, self)
    }

    fn end(mut self) -> Option<(Frame, Self)> {
        self.ended = true;
        let hash = hex::encode(self.hasher.finalize_reset());
        (hash != self.wanted).then_some((Err(S3Error::BodyHashMismatch), self))
    }
}
