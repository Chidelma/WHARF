use crate::{AppPlace, ChunkSignature};

#[derive(Clone)]
pub struct AppVisit {
    pub place: AppPlace,
    pub chunks: Option<ChunkSignature>,
}
