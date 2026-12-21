use std::path::{Path as FilePath, PathBuf};
use std::sync::Arc;

use axum::Extension;
use axum::body::Body;
use axum::extract::{Form, Path, Query, State};
use axum::http::HeaderValue;
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::Response;

use crate::{
    ArchivePlace, ArchiveRoutes, BrowseError, ChosenNames, ChunkBody, DriveFolder, FolderQuery,
    Places, PreviewHeaders, PrivateFolders, ServerState, Spot, Visitor, ZipFolder, ZipForm,
    ZipItem,
};

pub struct ZipRoutes;

impl ZipRoutes {
    const TOP_NAME: &'static str = "drive";
    const ONE_AT_A_TIME: &'static str = "Download the items of an archive one at a time";

    pub async fn folder(
        State(state): State<Arc<ServerState>>,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Query(query): Query<FolderQuery>,
    ) -> Result<Response, BrowseError> {
        let spot = Places::new(state.catalog(), &visitor).read(&id, &query.path)?;
        let body = Self::one_body(&state, spot).await?;
        Ok(Self::response(body, &query.path))
    }

    pub async fn many(
        State(state): State<Arc<ServerState>>,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Form(form): Form<ZipForm>,
    ) -> Result<Response, BrowseError> {
        let places = Places::new(state.catalog(), &visitor);
        let items = Self::items(&places, &id, &form.path, &form.names)?;
        let body = Self::many_body(items).await?;
        Ok(Self::response(body, &form.path))
    }

    async fn one_body(state: &ServerState, spot: Spot) -> Result<Body, BrowseError> {
        match ArchivePlace::find(&spot.root, &spot.path)?.filter(|place| !place.is_whole_bundle()) {
            Some(place) => ArchiveRoutes::zip(state.archives(), place).await,
            None => Self::folder_body(&spot.root, &spot.path, spot.private.clone()).await,
        }
    }

    async fn folder_body(
        root: &FilePath,
        path: &str,
        private: PrivateFolders,
    ) -> Result<Body, BrowseError> {
        let folder = DriveFolder::resolve(root, path)?;
        ChunkBody::from_writer(move |out| ZipFolder::write(&folder, &private, out)).await
    }

    async fn many_body(items: Vec<ZipItem>) -> Result<Body, BrowseError> {
        ChunkBody::from_writer(move |out| ZipFolder::write_items(&items, out)).await
    }

    fn items(
        places: &Places<'_>,
        id: &str,
        folder: &str,
        names: &str,
    ) -> Result<Vec<ZipItem>, BrowseError> {
        ChosenNames::parse(names)?
            .into_iter()
            .map(|name| Self::item(places, id, folder, name))
            .collect()
    }

    fn item(
        places: &Places<'_>,
        id: &str,
        folder: &str,
        name: String,
    ) -> Result<ZipItem, BrowseError> {
        let spot = places.read(id, &Self::joined(folder, &name))?;
        Self::refuse_archive(&spot)?;
        let path = DriveFolder::item(&spot.root, &spot.path)?;
        Ok(ZipItem {
            path,
            name,
            private: spot.private,
        })
    }

    fn joined(folder: &str, name: &str) -> String {
        match folder.is_empty() {
            true => name.to_string(),
            false => format!("{folder}/{name}"),
        }
    }

    fn refuse_archive(spot: &Spot) -> Result<(), BrowseError> {
        match ArchivePlace::find_inside(&spot.root, &spot.path)? {
            Some(_) => Err(BrowseError::Unopened(Self::ONE_AT_A_TIME.to_string())),
            None => Ok(()),
        }
    }

    fn response(body: Body, path: &str) -> Response {
        let file_name = PathBuf::from(format!("{}.zip", Self::name_of(path)));
        let mut response = Response::new(body);
        let headers = response.headers_mut();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/zip"));
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
        headers.insert(
            CONTENT_DISPOSITION,
            PreviewHeaders::disposition(&file_name, true),
        );
        response
    }

    fn name_of(path: &str) -> &str {
        path.rsplit('/')
            .find(|part| !part.is_empty())
            .unwrap_or(Self::TOP_NAME)
    }
}
