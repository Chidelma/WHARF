use std::collections::HashMap;

use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::HeaderMap;
use sluice_files::DriveRoot;

use crate::{AppVisit, S3Error, SentBody};

pub struct ObjectCall {
    pub visit: AppVisit,
    pub key: String,
    pub query: HashMap<String, String>,
    pub request: Request,
}

impl ObjectCall {
    const MOST_XML_BYTES: usize = 2 * 1024 * 1024;

    pub fn has(&self, name: &str) -> bool {
        self.query.contains_key(name)
    }

    pub fn text(&self, name: &str) -> String {
        self.query.get(name).cloned().unwrap_or_default()
    }

    pub fn headers(&self) -> &HeaderMap {
        self.request.headers()
    }

    pub fn writable_root(&self) -> Result<DriveRoot, S3Error> {
        self.visit.place.writable_root()
    }

    pub fn into_body(self) -> SentBody {
        SentBody {
            body: self.request.into_body(),
            chunks: self.visit.chunks,
        }
    }

    pub async fn xml_text(body: Body) -> Result<String, S3Error> {
        let bytes = to_bytes(body, Self::MOST_XML_BYTES)
            .await
            .map_err(|error| S3Error::of_body(error, S3Error::MalformedXml))?;
        String::from_utf8(bytes.to_vec()).map_err(|_| S3Error::MalformedXml)
    }
}
