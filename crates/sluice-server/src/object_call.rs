use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::HeaderMap;
use sluice_files::DriveRoot;

use crate::{S3Blocking, S3Error, ServerState, ShareKeeper, SharedDrive};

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

    pub fn end_lost_shares(&self) -> impl Future<Output = Result<(), S3Error>> + use<> {
        let found = self.share_target();
        async move {
            let (keeper, path) = found?;
            S3Blocking::run(move || Ok(keeper.new_at(&path)?)).await
        }
    }

    fn share_target(&self) -> Result<(ShareKeeper, PathBuf), S3Error> {
        let catalog = self.state.catalog();
        let drive = catalog.writable_bucket(&self.bucket)?;
        let path = drive.path.join(self.key.trim_matches('/'));
        Ok((catalog.share_keeper(), path))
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
