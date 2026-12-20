use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;

use axum::body::Body;
use axum::extract::{Path, Query, Request, State};
use axum::http::header::{CONTENT_TYPE, ETAG};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use sluice_files::ItemName;
use tower::ServiceExt;
use tower_http::services::ServeFile;

use crate::{
    CivilTime, DriveFile, ObjectCall, ObjectNotes, S3Error, S3Etag, S3ListAnswer, S3ListQuery,
    S3Lister, S3Meta, S3MultipartRoutes, S3WriteRoutes, S3Xml, ServerState, SharedDrive,
};

pub struct S3Routes;

type Shared = State<Arc<ServerState>>;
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
    const LIST_SUBRESOURCES: [&'static str; 3] = ["uploads", "versions", "versioning"];
    const OBJECT_SUBRESOURCES: [&'static str; 6] = [
        "acl",
        "attributes",
        "legal-hold",
        "retention",
        "torrent",
        "uploadId",
    ];
    const TAGGING: &'static str = "tagging";

    pub async fn buckets(State(state): Shared, method: Method) -> Answer {
        match method {
            Method::GET | Method::HEAD => Ok(Self::xml(Self::bucket_list_xml(
                &state.catalog().connected_drives(),
            ))),
            _ => Err(S3Error::NotImplemented),
        }
    }

    pub async fn bucket(
        State(state): Shared,
        Path(bucket): Path<String>,
        Query(query): Query<HashMap<String, String>>,
        method: Method,
        body: Body,
    ) -> Answer {
        match method {
            Method::GET | Method::HEAD => Self::read_bucket(&state, &bucket, query, method).await,
            Method::PUT => Self::make_bucket(&state, &bucket),
            Method::POST => Self::post_bucket(&state, &bucket, &query, body).await,
            _ => Err(S3Error::NotImplemented),
        }
    }

    pub async fn object(
        State(state): Shared,
        Path((bucket, key)): Path<(String, String)>,
        Query(query): Query<HashMap<String, String>>,
        request: Request,
    ) -> Answer {
        let call = ObjectCall {
            state,
            bucket,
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
        state: &ServerState,
        bucket: &str,
        query: HashMap<String, String>,
        method: Method,
    ) -> Answer {
        let drive = state.catalog().bucket(bucket)?;
        Self::supported(&query, &Self::BUCKET_SUBRESOURCES)?;
        Self::supported(&query, &Self::LIST_SUBRESOURCES)?;
        match (method == Method::HEAD, query.contains_key(Self::LOCATION)) {
            (true, _) => Ok(StatusCode::OK.into_response()),
            (false, true) => Ok(Self::xml(Self::location_xml())),
            (false, false) => Self::list(drive, query).await,
        }
    }

    fn make_bucket(state: &ServerState, bucket: &str) -> Answer {
        let known = state.catalog().bucket(bucket).is_ok();
        match known {
            true => Err(S3Error::BucketAlreadyOwnedByYou),
            false => Err(S3Error::AccessDenied),
        }
    }

    async fn post_bucket(
        state: &ServerState,
        bucket: &str,
        query: &HashMap<String, String>,
        body: Body,
    ) -> Answer {
        match query.contains_key(Self::DELETE) {
            true => S3WriteRoutes::delete_objects(state, bucket, body).await,
            false => Err(S3Error::NotImplemented),
        }
    }

    async fn read_object(call: ObjectCall) -> Answer {
        let drive = call.readable(&call.bucket)?;
        Self::supported(&call.query, &Self::OBJECT_SUBRESOURCES)?;
        Self::visible(&call.key)?;
        let file = DriveFile::resolve(&drive.path, &call.key)?;
        match call.has(Self::TAGGING) {
            true => Ok(Self::xml(Self::no_tags_xml())),
            false => Self::serve(file, call.request).await,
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

    async fn list(drive: SharedDrive, query: HashMap<String, String>) -> Answer {
        let list_query = S3ListQuery::of(&query)?;
        let bucket = drive.bucket.clone();
        let listing = tokio::task::spawn_blocking(move || {
            let lister = S3Lister {
                root: &drive.path,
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

    async fn serve(file: PathBuf, request: Request) -> Answer {
        let metadata = fs::metadata(&file).map_err(|_| S3Error::NoSuchKey)?;
        let served = ServeFile::new(&file)
            .oneshot(request)
            .await
            .map_err(|error| S3Error::InternalError(error.to_string()))?;
        let mut response = served.map(Body::new);
        let etag = HeaderValue::from_str(&S3Etag::of(&file, &metadata));
        etag.into_iter()
            .for_each(|value| drop(response.headers_mut().insert(ETAG, value)));
        let meta = ObjectNotes::read(&file)
            .map(|record| record.meta)
            .unwrap_or_default();
        S3Meta::apply(response.headers_mut(), &meta);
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

    fn bucket_list_xml(drives: &[SharedDrive]) -> String {
        let mut xml = S3Xml::document();
        xml.open_root("ListAllMyBucketsResult");
        xml.open("Owner");
        xml.text("ID", "sluice");
        xml.text("DisplayName", "sluice");
        xml.close("Owner");
        xml.open("Buckets");
        drives
            .iter()
            .for_each(|drive| Self::write_bucket(&mut xml, drive));
        xml.close("Buckets");
        xml.close("ListAllMyBucketsResult");
        xml.finish()
    }

    fn write_bucket(xml: &mut S3Xml, drive: &SharedDrive) {
        let created = fs::metadata(&drive.path)
            .and_then(|metadata| metadata.created().or_else(|_| metadata.modified()))
            .unwrap_or(SystemTime::UNIX_EPOCH);
        xml.open("Bucket");
        xml.text("Name", &drive.bucket);
        xml.text("CreationDate", &CivilTime::of(created).iso());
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
