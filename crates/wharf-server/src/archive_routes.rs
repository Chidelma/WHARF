use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::header::{ACCEPT_RANGES, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::Response;
use wharf_archives::{ReadTree, TreeEntry};

use crate::{
    ArchivePlace, ArchiveZip, BlockingWork, BrowseError, ByteRange, ChunkBody, ContainerLibrary,
    ContentType, FolderView, ItemKind, ItemView, PreviewHeaders, TextReader, TextView,
};

pub struct ArchiveRoutes;

type Library = Arc<ContainerLibrary>;

impl ArchiveRoutes {
    const MOST_ITEMS: usize = 50_000;
    const HIDDEN_START: char = '.';
    const BYTES: &'static str = "bytes";

    pub async fn items(
        library: Library,
        place: ArchivePlace,
        path: String,
    ) -> Result<FolderView, BrowseError> {
        BlockingWork::run(move || {
            let entries = library.open(&place.file)?.list(&place.inner)?;
            Ok(Self::view(path, entries))
        })
        .await
    }

    pub async fn text(library: Library, place: ArchivePlace) -> Result<TextView, BrowseError> {
        BlockingWork::run(move || {
            let mut tree = library.open(&place.file)?;
            let size_bytes = Self::file_entry(tree.as_mut(), &place.inner)?.size_bytes;
            let mut bytes = Vec::new();
            let part = 0..size_bytes.min(TextReader::LIMIT_BYTES);
            tree.copy(&place.inner, part, &mut bytes)?;
            Ok(TextView {
                text: String::from_utf8_lossy(&bytes).into_owned(),
                truncated: size_bytes > TextReader::LIMIT_BYTES,
                size_bytes,
            })
        })
        .await
    }

    pub async fn file(
        library: Library,
        place: ArchivePlace,
        headers: &HeaderMap,
        download: bool,
    ) -> Result<Response, BrowseError> {
        let asked = headers.get(RANGE).and_then(|value| value.to_str().ok());
        let name = place.inner.clone();
        let size = Self::size(Arc::clone(&library), place.clone()).await?;
        let range = ByteRange::of(asked, size);
        let part = range.part.clone();
        let body = ChunkBody::from_writer(move |out| {
            library.open(&place.file)?.copy(&place.inner, part, out)?;
            Ok(())
        })
        .await?;
        Ok(Self::response(body, &name, &range, download))
    }

    pub async fn zip(library: Library, place: ArchivePlace) -> Result<Body, BrowseError> {
        ChunkBody::from_writer(move |out| {
            let mut tree = library.open(&place.file)?;
            ArchiveZip::write(tree.as_mut(), &place.inner, out)
        })
        .await
    }

    async fn size(library: Library, place: ArchivePlace) -> Result<u64, BrowseError> {
        BlockingWork::run(move || {
            let mut tree = library.open(&place.file)?;
            Ok(Self::file_entry(tree.as_mut(), &place.inner)?.size_bytes)
        })
        .await
    }

    fn file_entry(tree: &mut dyn ReadTree, path: &str) -> Result<TreeEntry, BrowseError> {
        let entry = tree.find(path)?;
        match entry.folder {
            true => Err(BrowseError::NotAFile),
            false => Ok(entry),
        }
    }

    fn response(body: Body, name: &str, range: &ByteRange, download: bool) -> Response {
        let mut response = Response::new(body);
        *response.status_mut() =
            [StatusCode::OK, StatusCode::PARTIAL_CONTENT][usize::from(range.asked)];
        let headers = response.headers_mut();
        headers.insert(CONTENT_TYPE, ContentType::of(name));
        headers.insert(CONTENT_LENGTH, HeaderValue::from(range.length()));
        headers.insert(ACCEPT_RANGES, HeaderValue::from_static(Self::BYTES));
        range
            .content_range()
            .and_then(|text| HeaderValue::from_str(&text).ok())
            .into_iter()
            .for_each(|value| drop(headers.insert(CONTENT_RANGE, value)));
        PreviewHeaders::apply(headers, Path::new(name), download);
        response
    }

    fn view(path: String, entries: Vec<TreeEntry>) -> FolderView {
        let truncated = entries.len() > Self::MOST_ITEMS;
        let mut items: Vec<ItemView> = entries.into_iter().map(Self::item_of).collect();
        items.sort_by_key(|item| (item.kind, item.name.to_lowercase()));
        items.truncate(Self::MOST_ITEMS);
        FolderView {
            path,
            items,
            truncated,
            read_only: true,
            archive: true,
            shares: BTreeMap::new(),
        }
    }

    fn item_of(entry: TreeEntry) -> ItemView {
        ItemView {
            hidden: entry.name.starts_with(Self::HIDDEN_START),
            kind: [ItemKind::File, ItemKind::Folder][usize::from(entry.folder)],
            size_bytes: entry.size_bytes,
            modified_seconds: entry.modified_seconds,
            opens: false,
            name: entry.name,
        }
    }
}
