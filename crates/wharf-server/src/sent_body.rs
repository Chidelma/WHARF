use axum::body::Body;

use crate::ChunkSignature;

pub struct SentBody {
    pub body: Body,
    pub chunks: Option<ChunkSignature>,
}
