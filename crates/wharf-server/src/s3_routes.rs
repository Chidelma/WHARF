use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

use axum::Extension;
use axum::body::Body;
use axum::extract::{Path, Query, Request};
use axum::http::header::{CONTENT_TYPE, ETAG};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use tower::ServiceExt;
use tower_http::services::ServeFile;
use wharf_files::ItemName;

use crate::{
    AppPlace, AppVisit, CivilTime, DriveFile, ObjectCall, ObjectNotes, S3Error, S3Etag,
    S3ListAnswer, S3ListQuery, S3Lister, S3Meta, S3MultipartRoutes, S3UploadLists, S3WriteRoutes,
    S3Xml,
};

pub struct S3Routes;

type Visit = Extension<AppVisit>;
type Answer = Result<Response, S3Error>;

impl S3Routes {
    const XML: &'static str = "application/xml";
    const LOCATION: &'static str = "location";
    const DELETE: &'static str = "delete";
    const BUCKET_SUBRESOURCES: [&'static str; 19] = [
        "accelerate",
        "acl",
        "analytics",
        "cors",
        "encryption",
        "intelligent-tiering",
        "inventory",
        "lifecycle",
        "logging",
        "metrics",
        "notification",
        "object-lock",
        "ownershipControls",
        "policy",
        "publicAccessBlock",
        "replication",
        "requestPayment",
        "tagging",
        "website",
    ];
    const LIST_SUBRESOURCES: [&'static str; 2] = ["versions", "versioning"];
    const OBJECT_SUBRESOURCES: [&'static str; 5] =
        ["acl", "attributes", "legal-hold", "retention", "torrent"];
    const UPLOADS: &'static str = "uploads";
    const UPLOAD_ID: &'static str = "uploadId";
    const TAGGING: &'static str = "tagging";

    pub async fn buckets(Extension(visit): Visit, method: Method) -> Answer {
        match method {
            Method::GET | Method::HEAD => Ok(Self::xml(Self::bucket_list_xml(&visit.place))),
            _ => Err(S3Error::NotImplemented),
        }
    }

    pub async fn bucket(
        Extension(visit): Visit,
        Path(bucket): Path<String>,
        Query(query): Query<HashMap<String, String>>,
        method: Method,
        body: Body,
    ) -> Answer {
        visit.place.check_bucket(&bucket)?;
        match method {
            Method::GET | Method::HEAD => Self::read_bucket(visit.place, query, method).await,
            Method::PUT => Err(S3Error::BucketAlreadyOwnedByYou),
            Method::POST => Self::post_bucket(visit, &query, body).await,
            _ => Err(S3Error::NotImplemented),
        }
    }

    pub async fn object(
        Extension(visit): Visit,
        Path((bucket, key)): Path<(String, String)>,
        Query(query): Query<HashMap<String, String>>,
        request: Request,
    ) -> Answer {
        visit.place.check_bucket(&bucket)?;
        visit.place.check_key(&key)?;
        let call = ObjectCall {
            visit,
            key,
            query,
            request,
        };
        match call.request.method().clone() {
            Method::GET | Method::HEAD => Self::read_object(call).await,
            Method::PUT => S3WriteRoutes::put(call).await,
            Method::POST => S3MultipartRoutes::post(call).await,
            Method::DELETE => S3WriteRoutes::delete(call).await,
            _ => Err(S3Error::NotImplemented),
        }
    }

    async fn read_bucket(
        place: AppPlace,
        query: HashMap<String, String>,
        method: Method,
    ) -> Answer {
        match query.contains_key(Self::UPLOADS) {
            true => S3UploadLists::uploads(place, &query).await,
            false => Self::read_plain_bucket(place, query, method).await,
        }
    }

    async fn read_plain_bucket(
        place: AppPlace,
        query: HashMap<String, String>,
        method: Method,
    ) -> Answer {
        Self::supported(&query, &Self::BUCKET_SUBRESOURCES)?;
        Self::supported(&query, &Self::LIST_SUBRESOURCES)?;
        match (method == Method::HEAD, query.contains_key(Self::LOCATION)) {
            (true, _) => Ok(StatusCode::OK.into_response()),
            (false, true) => Ok(Self::xml(Self::location_xml())),
            (false, false) => Self::list(place, query).await,
        }
    }

    async fn post_bucket(visit: AppVisit, query: &HashMap<String, String>, body: Body) -> Answer {
        match query.contains_key(Self::DELETE) {
            true => S3WriteRoutes::delete_objects(&visit.place, body).await,
            false => Err(S3Error::NotImplemented),
        }
    }

    async fn read_object(call: ObjectCall) -> Answer {
        match call.has(Self::UPLOAD_ID) {
            true => S3UploadLists::parts(call).await,
            false => Self::read_file(call).await,
        }
    }

    async fn read_file(call: ObjectCall) -> Answer {
        let root = call.visit.place.folder.clone();
        Self::supported(&call.query, &Self::OBJECT_SUBRESOURCES)?;
        Self::visible(&call.key)?;
        let file = DriveFile::resolve(&root, &call.key)?;
        match call.has(Self::TAGGING) {
            true => Ok(Self::xml(Self::no_tags_xml())),
            false => Self::serve(&ObjectNotes::of(&root), file, call).await,
        }
    }

    fn no_tags_xml() -> String {
        let mut xml = S3Xml::document();
        xml.open_root("Tagging");
        xml.open("TagSet");
        xml.close("TagSet");
        xml.close("Tagging");
        xml.finish()
    }

    async fn list(place: AppPlace, query: HashMap<String, String>) -> Answer {
        let list_query = S3ListQuery::of(&query)?;
        place.check_key(&list_query.prefix)?;
        let bucket = place.bucket.clone();
        let listing = tokio::task::spawn_blocking(move || {
            let notes = ObjectNotes::of(&place.folder);
            let lister = S3Lister {
                root: &place.folder,
                notes: &notes,
                prefix: &list_query.prefix,
                rolled: list_query.rolled(),
                after: &list_query.after,
                most: list_query.most,
            };
            (lister.list(), list_query)
        })
        .await
        .map_err(|error| S3Error::InternalError(error.to_string()))?;
        Ok(Self::xml(S3ListAnswer::xml(
            &bucket, &listing.1, &listing.0,
        )))
    }

    async fn serve(notes: &ObjectNotes, file: PathBuf, call: ObjectCall) -> Answer {
        let metadata = fs::metadata(&file).map_err(|_| S3Error::NoSuchKey)?;
        let served = ServeFile::new(&file)
            .oneshot(call.request)
            .await
            .map_err(|error| S3Error::InternalError(error.to_string()))?;
        let mut response = served.map(Body::new);
        let etag = HeaderValue::from_str(&S3Etag::of(notes, &file, &metadata));
        etag.into_iter()
            .for_each(|value| drop(response.headers_mut().insert(ETAG, value)));
        let meta = notes.read(&file).map(|record| record.meta);
        S3Meta::apply(response.headers_mut(), &meta.unwrap_or_default());
        S3Meta::apply(response.headers_mut(), &S3Meta::asked_for(&call.query));
        Ok(response)
    }

    fn visible(key: &str) -> Result<(), S3Error> {
        match key.split('/').any(ItemName::is_hidden_from_apps) {
            true => Err(S3Error::NoSuchKey),
            false => Ok(()),
        }
    }

    fn supported(query: &HashMap<String, String>, unsupported: &[&str]) -> Result<(), S3Error> {
        match unsupported.iter().any(|name| query.contains_key(*name)) {
            true => Err(S3Error::NotImplemented),
            false => Ok(()),
        }
    }

    fn bucket_list_xml(place: &AppPlace) -> String {
        let mut xml = S3Xml::document();
        xml.open_root("ListAllMyBucketsResult");
        xml.open("Owner");
        xml.text("ID", "wharf");
        xml.text("DisplayName", "wharf");
        xml.close("Owner");
        xml.open("Buckets");
        Self::write_bucket(&mut xml, place);
        xml.close("Buckets");
        xml.close("ListAllMyBucketsResult");
        xml.finish()
    }

    fn write_bucket(xml: &mut S3Xml, place: &AppPlace) {
        let changed = fs::metadata(&place.folder)
            .and_then(|metadata| metadata.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        xml.open("Bucket");
        xml.text("Name", &place.bucket);
        xml.text("CreationDate", &CivilTime::of(changed).iso());
        xml.close("Bucket");
    }

    fn location_xml() -> String {
        let mut xml = S3Xml::document();
        xml.open_root("LocationConstraint");
        xml.close("LocationConstraint");
        xml.finish()
    }

    fn xml(body: String) -> Response {
        (StatusCode::OK, [(CONTENT_TYPE, Self::XML)], body).into_response()
    }
}
