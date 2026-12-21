use std::time::SystemTime;

use axum::http::StatusCode;
use axum::http::header::{CONTENT_TYPE, ETAG};
use axum::response::{IntoResponse, Response};

use crate::{CivilTime, S3Xml};

pub struct S3Answers;

impl S3Answers {
    const XML: &'static str = "application/xml";

    pub fn xml(body: String) -> Response {
        (StatusCode::OK, [(CONTENT_TYPE, Self::XML)], body).into_response()
    }

    pub fn with_etag(etag: &str) -> Response {
        (StatusCode::OK, [(ETAG, etag.to_string())]).into_response()
    }

    pub fn no_content() -> Response {
        StatusCode::NO_CONTENT.into_response()
    }

    pub fn copied(root: &str, etag: &str, modified: SystemTime) -> Response {
        let mut xml = S3Xml::document();
        xml.open_root(root);
        xml.text("LastModified", &CivilTime::of(modified).iso());
        xml.text("ETag", etag);
        xml.close(root);
        Self::xml(xml.finish())
    }

    pub fn fields(root: &str, fields: &[(&str, &str)]) -> Response {
        let mut xml = S3Xml::document();
        xml.open_root(root);
        fields.iter().for_each(|(tag, value)| xml.text(tag, value));
        xml.close(root);
        Self::xml(xml.finish())
    }
}
