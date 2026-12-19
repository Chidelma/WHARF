use std::path::{Path as FilePath, PathBuf};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::HeaderValue;
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::Response;

use crate::{
    ArchivePlace, ArchiveRoutes, BrowseError, ChunkBody, DriveFolder, FolderQuery, PreviewHeaders,
    ServerState, ZipFolder,
};

pub struct ZipRoutes;

impl ZipRoutes {
    const TOP_NAME: &'static str = "drive";

    pub async fn folder(
        State(state): State<Arc<ServerState>>,
        Path(id): Path<String>,
        Query(query): Query<FolderQuery>,
    ) -> Result<Response, BrowseError> {
        let root = state.catalog().shared_root(&id)?;
        let file_name = PathBuf::from(format!("{}.zip", Self::name_of(&query.path)));
        let body = match ArchivePlace::find(&root, &query.path)?
            .filter(|place| !place.is_whole_bundle())
        {
            Some(place) => ArchiveRoutes::zip(state.archives(), place).await?,
            None => Self::folder_body(&root, &query.path).await?,
        };
        let mut response = Response::new(body);
        let headers = response.headers_mut();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/zip"));
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
        headers.insert(
            CONTENT_DISPOSITION,
            PreviewHeaders::disposition(&file_name, true),
        );
        Ok(response)
    }

    async fn folder_body(root: &FilePath, path: &str) -> Result<Body, BrowseError> {
        let folder = DriveFolder::resolve(root, path)?;
        ChunkBody::from_writer(move |out| ZipFolder::write(&folder, out)).await
    }

    fn name_of(path: &str) -> &str {
        path.rsplit('/')
            .find(|part| !part.is_empty())
            .unwrap_or(Self::TOP_NAME)
    }
}
