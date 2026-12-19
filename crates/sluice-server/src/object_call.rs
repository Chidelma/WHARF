use std::collections::HashMap;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::HeaderMap;
use sluice_files::DriveRoot;

use crate::{S3Error, ServerState, SharedDrive};

pub struct ObjectCall {
    pub state: Arc<ServerState>,
    pub bucket: String,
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

    pub fn readable(&self, bucket: &str) -> Result<SharedDrive, S3Error> {
        Ok(self.state.catalog().bucket(bucket)?)
    }

    pub fn writable_root(&self) -> Result<DriveRoot, S3Error> {
        let drive = self.state.catalog().writable_bucket(&self.bucket)?;
        Ok(DriveRoot::open(&drive.path)?)
    }

    pub fn into_body(self) -> Body {
        self.request.into_body()
    }

    pub async fn xml_text(body: Body) -> Result<String, S3Error> {
        let bytes = to_bytes(body, Self::MOST_XML_BYTES)
            .await
            .map_err(|_| S3Error::MalformedXml)?;
        String::from_utf8(bytes.to_vec()).map_err(|_| S3Error::MalformedXml)
    }
}
