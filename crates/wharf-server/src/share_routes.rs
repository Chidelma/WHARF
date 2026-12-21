use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

use crate::{
    BlockingWork, BrowseError, DriveAccess, LocalOnly, PeerAddress, ServerState, ShareRequest,
};

pub struct ShareRoutes;

type Shared = State<Arc<ServerState>>;
type Answer = Result<StatusCode, BrowseError>;

impl ShareRoutes {
    const MIRROR_USES: &'static str =
        "A mirror uses this drive. Stop the mirror first, then stop sharing the drive";

    pub async fn share(
        State(state): Shared,
        peer: PeerAddress,
        Path(id): Path<String>,
        Json(request): Json<ShareRequest>,
    ) -> Answer {
        LocalOnly::check(peer)?;
        BlockingWork::run(move || Self::start(&state, &id, request.access)).await?;
        Ok(StatusCode::NO_CONTENT)
    }

    pub async fn stop(State(state): Shared, peer: PeerAddress, Path(id): Path<String>) -> Answer {
        LocalOnly::check(peer)?;
        BlockingWork::run(move || Self::end(&state, &id)).await?;
        Ok(StatusCode::NO_CONTENT)
    }

    fn start(state: &ServerState, id: &str, access: DriveAccess) -> Result<(), BrowseError> {
        let volume = state.volume(id)?;
        state.catalog().share(&volume, access)
    }

    fn end(state: &ServerState, id: &str) -> Result<(), BrowseError> {
        state.check_drive_not_mirrored(id, Self::MIRROR_USES)?;
        state.catalog().stop_sharing(id)
    }
}
