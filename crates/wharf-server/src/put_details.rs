use std::collections::BTreeMap;

use axum::http::HeaderMap;
use axum::http::header::CONTENT_LENGTH;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::{S3Error, S3Meta};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PutDetails {
    pub meta: BTreeMap<String, String>,
    pub content_md5: Option<Vec<u8>>,
    pub length: Option<u64>,
    pub chunked: bool,
}

impl PutDetails {
    const CONTENT_MD5: &'static str = "content-md5";
    const PAYLOAD: &'static str = "x-amz-content-sha256";
    const STREAMING: &'static str = "STREAMING-";
    const CONTENT_ENCODING: &'static str = "content-encoding";
    const AWS_CHUNKED: &'static str = "aws-chunked";
    const DECODED_LENGTH: &'static str = "x-amz-decoded-content-length";
    const NOT_READY: [&'static str; 3] = [
        "if-match",
        "if-none-match",
        "x-amz-server-side-encryption-customer-algorithm",
    ];

    pub fn of(headers: &HeaderMap) -> Result<Self, S3Error> {
        Self::check_ready(headers)?;
        let chunked = Self::is_chunked(headers);
        Ok(Self {
            meta: S3Meta::from_headers(headers)?,
            content_md5: Self::md5_of(Self::text(headers, Self::CONTENT_MD5))?,
            length: Self::length_of(headers, chunked),
            chunked,
        })
    }

    pub fn check_digest(&self, digest: &[u8]) -> Result<(), S3Error> {
        let wrong = self
            .content_md5
            .as_deref()
            .is_some_and(|wanted| wanted != digest);
        match wrong {
            true => Err(S3Error::BadDigest),
            false => Ok(()),
        }
    }

    pub fn check_length(&self, received: u64) -> Result<(), S3Error> {
        let short = self.length.is_some_and(|wanted| wanted != received);
        match short {
            true => Err(S3Error::IncompleteBody),
            false => Ok(()),
        }
    }

    fn check_ready(headers: &HeaderMap) -> Result<(), S3Error> {
        match Self::NOT_READY
            .iter()
            .any(|name| headers.contains_key(*name))
        {
            true => Err(S3Error::NotImplemented),
            false => Ok(()),
        }
    }

    fn is_chunked(headers: &HeaderMap) -> bool {
        let streaming = Self::text(headers, Self::PAYLOAD).starts_with(Self::STREAMING);
        let encoded = Self::text(headers, Self::CONTENT_ENCODING).contains(Self::AWS_CHUNKED);
        streaming || encoded
    }

    fn length_of(headers: &HeaderMap, chunked: bool) -> Option<u64> {
        let name = [CONTENT_LENGTH.as_str(), Self::DECODED_LENGTH][usize::from(chunked)];
        Self::text(headers, name).parse().ok()
    }

    fn md5_of(text: &str) -> Result<Option<Vec<u8>>, S3Error> {
        match text.is_empty() {
            true => Ok(None),
            false => STANDARD
                .decode(text)
                .map(Some)
                .map_err(|_| S3Error::InvalidArgument(String::from("Content-MD5 is not valid."))),
        }
    }

    fn text<'a>(headers: &'a HeaderMap, name: &str) -> &'a str {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
    }
}
