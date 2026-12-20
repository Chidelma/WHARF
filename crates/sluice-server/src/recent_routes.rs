use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::State;
use axum::{Extension, Json};

use crate::{
    BlockingWork, BrowseError, DriveCatalog, DriveView, PlaceList, RecentFile, RecentWalk,
    ServerState, Visitor,
};

pub struct RecentRoutes;

impl RecentRoutes {
    pub async fn list(
        State(state): State<Arc<ServerState>>,
        Extension(visitor): Extension<Visitor>,
    ) -> Result<Json<Vec<RecentFile>>, BrowseError> {
        let places = Self::places_of(state.catalog(), &visitor);
        let files = BlockingWork::run(move || Ok(RecentWalk::newest(&places))).await?;
        Ok(Json(files))
    }

    fn places_of(catalog: &DriveCatalog, visitor: &Visitor) -> Vec<(DriveView, PathBuf)> {
        PlaceList::homes(&catalog.people(), visitor, &[])
            .into_iter()
            .filter_map(|place| {
                let root = catalog.shared_root(&place.id).ok()?;
                Some((place, root))
            })
            .collect()
    }
}
