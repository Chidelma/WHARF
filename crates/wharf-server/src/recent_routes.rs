use std::sync::Arc;

use axum::extract::{Query, State};
use axum::{Extension, Json};

use crate::{
    BlockingWork, BrowseError, HomePlace, PlaceId, Places, RecentFile, RecentQuery, RecentWalk,
    ServerState, Visitor,
};

pub struct RecentRoutes;

impl RecentRoutes {
    pub async fn list(
        State(state): State<Arc<ServerState>>,
        Extension(visitor): Extension<Visitor>,
        Query(query): Query<RecentQuery>,
    ) -> Result<Json<Vec<RecentFile>>, BrowseError> {
        let files = BlockingWork::run(move || Self::newest(&state, &visitor, &query.drive)).await?;
        Ok(Json(files))
    }

    fn newest(
        state: &ServerState,
        visitor: &Visitor,
        drive: &str,
    ) -> Result<Vec<RecentFile>, BrowseError> {
        let places = Places::new(state.catalog(), visitor);
        let starts = [
            (HomePlace::Mine, PlaceId::mine(drive)),
            (HomePlace::Shared, PlaceId::shared(drive)),
        ]
        .into_iter()
        .map(|(place, id)| Ok((places.walk_start(&id, "")?, id, place.title())))
        .collect::<Result<Vec<_>, BrowseError>>()?;
        Ok(RecentWalk::newest(starts))
    }
}
