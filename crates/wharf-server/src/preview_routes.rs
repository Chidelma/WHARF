use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, Query, Request, State};
use axum::response::Response;
use axum::{Extension, Json};
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::{
    ArchivePlace, ArchiveRoutes, BlockingWork, BrowseError, BucketBoard, BucketRoutes, DriveFile,
    FileQuery, Places, PreviewHeaders, ServerState, Spot, TextReader, TextView, Visitor,
};

pub struct PreviewRoutes;

impl PreviewRoutes {
    pub async fn file(
        State(state): State<Arc<ServerState>>,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Query(query): Query<FileQuery>,
        request: Request,
    ) -> Result<Response, BrowseError> {
        match BucketBoard::is_place(&id) {
            true => BucketRoutes::file(&state, &id, &query, request.headers()).await,
            false => {
                Self::drive_file(
                    &state,
                    &Places::new(state.catalog(), &visitor).read(&id, &query.path)?,
                    &query,
                    request,
                )
                .await
            }
        }
    }

    pub async fn text(
        State(state): State<Arc<ServerState>>,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Query(query): Query<FileQuery>,
    ) -> Result<Json<TextView>, BrowseError> {
        match BucketBoard::is_place(&id) {
            true => BucketRoutes::text(&state, &id, &query.path).await,
            false => {
                Self::drive_text(
                    &state,
                    &Places::new(state.catalog(), &visitor).read(&id, &query.path)?,
                )
                .await
            }
        }
    }

    async fn drive_file(
        state: &ServerState,
        spot: &Spot,
        query: &FileQuery,
        request: Request,
    ) -> Result<Response, BrowseError> {
        match ArchivePlace::find_inside(&spot.root, &spot.path)? {
            Some(place) => {
                let library = state.archives();
                ArchiveRoutes::file(library, place, request.headers(), query.download).await
            }
            None => Self::plain_file(spot, query, request).await,
        }
    }

    async fn plain_file(
        spot: &Spot,
        query: &FileQuery,
        request: Request,
    ) -> Result<Response, BrowseError> {
        let file = DriveFile::resolve(&spot.root, &spot.path)?;
        let served = ServeFile::new(&file).oneshot(request).await;
        let mut response = served
            .map_err(|error| BrowseError::Unreadable(error.to_string()))?
            .map(Body::new);
        PreviewHeaders::apply(response.headers_mut(), &file, query.download);
        Ok(response)
    }

    async fn drive_text(state: &ServerState, spot: &Spot) -> Result<Json<TextView>, BrowseError> {
        let view = match ArchivePlace::find_inside(&spot.root, &spot.path)? {
            Some(place) => ArchiveRoutes::text(state.archives(), place).await?,
            None => Self::plain_text(spot).await?,
        };
        Ok(Json(view))
    }

    async fn plain_text(spot: &Spot) -> Result<TextView, BrowseError> {
        let file = DriveFile::resolve(&spot.root, &spot.path)?;
        BlockingWork::run(move || TextReader::read(&file)).await
    }
}
