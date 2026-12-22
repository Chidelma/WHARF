use std::collections::BTreeMap;
use std::convert::Infallible;
use std::path::Path as FilePath;
use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{Path, State};
use axum::http::header::{ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use wharf_core::RelativePath;
use wharf_s3::{ByteStream, RemoteEntry, RemoteStore};

use crate::{
    BrowseError, BucketPrivacy, BucketRequest, BucketView, ContentType, FileQuery, FolderView,
    ItemKind, ItemView, LocalOnly, PeerAddress, PreviewHeaders, RemoteProblem, ServerState,
    SettingsView, TextReader, TextView,
};

pub struct BucketRoutes;

type Shared = State<Arc<ServerState>>;

impl BucketRoutes {
    const MOST_ITEMS: usize = 50_000;
    const HIDDEN_START: char = '.';
    const HEARTBEAT: &'static str = "heartbeat";
    const HEARTBEAT_EVERY: Duration = Duration::from_secs(15);
    const BYTES: &'static str = "bytes";
    const MIRROR_USES: &'static str =
        "A mirror uses this bucket. Stop the mirror first, then disconnect the bucket";

    pub async fn list(State(state): Shared) -> Json<Vec<BucketView>> {
        Json(state.buckets().views())
    }

    pub async fn settings(State(state): Shared, peer: PeerAddress) -> Json<SettingsView> {
        Json(SettingsView {
            local: peer.local,
            profiles: state.buckets().profiles(),
            credentials_file: state.buckets().credentials_file(),
            problems: state.buckets().problems(),
        })
    }

    pub async fn refresh(State(state): Shared) -> Json<Vec<BucketView>> {
        state.buckets().refresh_account().await;
        Json(state.buckets().views())
    }

    pub async fn add(
        State(state): Shared,
        peer: PeerAddress,
        Json(request): Json<BucketRequest>,
    ) -> Result<(StatusCode, Json<BucketView>), BrowseError> {
        LocalOnly::check(peer)?;
        let view = state.buckets().add(request).await?;
        Ok((StatusCode::CREATED, Json(view)))
    }

    pub async fn remove(
        State(state): Shared,
        peer: PeerAddress,
        Path(id): Path<String>,
    ) -> Result<StatusCode, BrowseError> {
        LocalOnly::check(peer)?;
        state.check_not_mirrored(&id, Self::MIRROR_USES)?;
        state.buckets().remove(&id)?;
        Ok(StatusCode::NO_CONTENT)
    }

    pub async fn items(
        state: &ServerState,
        place: &str,
        path: &str,
    ) -> Result<Json<FolderView>, BrowseError> {
        Self::check_path(path)?;
        let privacy = BucketPrivacy::of(state, place)?;
        privacy.check(path)?;
        let store = state.buckets().store(place)?;
        let folder = store
            .browser()
            .folder(path, Self::MOST_ITEMS)
            .await
            .map_err(Self::remote)?;
        let shown = folder
            .entries
            .into_iter()
            .filter(|entry| privacy.shows(path, &entry.name));
        Ok(Json(FolderView {
            path: path.to_string(),
            items: shown.map(Self::item_of).collect(),
            truncated: folder.truncated,
            read_only: false,
            archive: false,
            shares: BTreeMap::new(),
        }))
    }

    pub async fn file(
        state: &ServerState,
        place: &str,
        query: &FileQuery,
        headers: &HeaderMap,
    ) -> Result<Response, BrowseError> {
        let store = Self::file_store(state, place, &query.path).await?;
        let range = Self::text_of(headers.get(RANGE));
        let opened = store
            .browser()
            .open(&query.path, range)
            .await
            .map_err(Self::remote)?;
        let mut response = Body::from_stream(Self::chunks(opened.body)).into_response();
        Self::set_headers(&mut response, opened.length, opened.content_range);
        response
            .headers_mut()
            .insert(CONTENT_TYPE, ContentType::of(&query.path));
        PreviewHeaders::apply(
            response.headers_mut(),
            FilePath::new(&query.path),
            query.download,
        );
        Ok(response)
    }

    pub async fn text(
        state: &ServerState,
        place: &str,
        path: &str,
    ) -> Result<Json<TextView>, BrowseError> {
        let store = Self::file_store(state, place, path).await?;
        let size_bytes = Self::size(&store, path).await?;
        let text = Self::first_bytes(&store, path, size_bytes).await?;
        Ok(Json(TextView {
            text: String::from_utf8_lossy(&text).into_owned(),
            truncated: size_bytes > TextReader::LIMIT_BYTES,
            size_bytes,
        }))
    }

    pub fn quiet_watch() -> Response {
        let heartbeat = Event::default().event(Self::HEARTBEAT).data("");
        let keep_alive = KeepAlive::new()
            .interval(Self::HEARTBEAT_EVERY)
            .event(heartbeat);
        let events = futures_util::stream::pending::<Result<Event, Infallible>>();
        Sse::new(events).keep_alive(keep_alive).into_response()
    }

    async fn file_store(
        state: &ServerState,
        place: &str,
        path: &str,
    ) -> Result<RemoteStore, BrowseError> {
        Self::check_path(path)?;
        Self::check_filled(path)?;
        BucketPrivacy::of(state, place)?.check(path)?;
        let store = state.buckets().store(place)?;
        Self::size(&store, path).await?;
        Ok(store)
    }

    async fn size(store: &RemoteStore, path: &str) -> Result<u64, BrowseError> {
        let size = store.browser().size_of(path).await.map_err(Self::remote)?;
        size.ok_or(BrowseError::NotFound)
    }

    async fn first_bytes(
        store: &RemoteStore,
        path: &str,
        size: u64,
    ) -> Result<Vec<u8>, BrowseError> {
        match size {
            0 => Ok(Vec::new()),
            _ => Self::read_start(store, path).await,
        }
    }

    async fn read_start(store: &RemoteStore, path: &str) -> Result<Vec<u8>, BrowseError> {
        let range = format!("bytes=0-{}", TextReader::LIMIT_BYTES - 1);
        let opened = store
            .browser()
            .open(path, Some(range))
            .await
            .map_err(Self::remote)?;
        let bytes = opened
            .body
            .collect()
            .await
            .map_err(|error| BrowseError::Unreadable(error.to_string()))?;
        Ok(bytes.into_bytes().to_vec())
    }

    fn chunks(body: ByteStream) -> impl futures_util::Stream<Item = Result<Bytes, std::io::Error>> {
        futures_util::stream::unfold(Some(body), Self::next_chunk)
    }

    async fn next_chunk(
        body: Option<ByteStream>,
    ) -> Option<(Result<Bytes, std::io::Error>, Option<ByteStream>)> {
        let mut body = body?;
        match body.try_next().await {
            Ok(Some(bytes)) => Some((Ok(bytes), Some(body))),
            Ok(None) => None,
            Err(error) => Some((Err(std::io::Error::other(error)), None)),
        }
    }

    fn set_headers(response: &mut Response, length: u64, content_range: Option<String>) {
        let partial = content_range.is_some();
        let headers = response.headers_mut();
        headers.insert(CONTENT_LENGTH, HeaderValue::from(length));
        headers.insert(ACCEPT_RANGES, HeaderValue::from_static(Self::BYTES));
        let range = content_range.and_then(|text| HeaderValue::from_str(&text).ok());
        range
            .into_iter()
            .for_each(|value| drop(headers.insert(CONTENT_RANGE, value)));
        *response.status_mut() =
            [StatusCode::OK, StatusCode::PARTIAL_CONTENT][usize::from(partial)];
    }

    fn item_of(entry: RemoteEntry) -> ItemView {
        ItemView {
            hidden: entry.name.starts_with(Self::HIDDEN_START),
            kind: [ItemKind::File, ItemKind::Folder][usize::from(entry.folder)],
            size_bytes: entry.size,
            modified_seconds: entry.modified_seconds,
            opens: false,
            name: entry.name,
        }
    }

    fn check_path(path: &str) -> Result<(), BrowseError> {
        match path.is_empty() {
            true => Ok(()),
            false => RelativePath::parse(path)
                .map(|_| ())
                .map_err(|_| BrowseError::BadPath),
        }
    }

    fn check_filled(path: &str) -> Result<(), BrowseError> {
        match path.is_empty() {
            true => Err(BrowseError::NotAFile),
            false => Ok(()),
        }
    }

    fn text_of(value: Option<&HeaderValue>) -> Option<String> {
        value
            .and_then(|value| value.to_str().ok())
            .map(String::from)
    }

    fn remote(error: wharf_s3::RemoteError) -> BrowseError {
        BrowseError::Remote(RemoteProblem::sentence(&error))
    }
}
