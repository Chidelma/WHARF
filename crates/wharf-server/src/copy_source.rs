use axum::http::HeaderMap;
use percent_encoding::percent_decode_str;

use crate::S3Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopySource {
    pub bucket: String,
    pub key: String,
}

impl CopySource {
    pub const HEADER: &'static str = "x-amz-copy-source";
    const RANGE_HEADER: &'static str = "x-amz-copy-source-range";
    const VERSION: &'static str = "?versionId=";
    const BYTES: &'static str = "bytes=";

    pub fn of(headers: &HeaderMap) -> Option<Result<Self, S3Error>> {
        let text = headers.get(Self::HEADER)?.to_str().ok()?;
        Some(Self::parse(text))
    }

    pub fn parse(text: &str) -> Result<Self, S3Error> {
        let without_version = text.split(Self::VERSION).next().unwrap_or_default();
        let decoded = percent_decode_str(without_version)
            .decode_utf8()
            .map_err(|_| Self::bad())?;
        let (bucket, key) = decoded
            .trim_start_matches('/')
            .split_once('/')
            .ok_or_else(Self::bad)?;
        Ok(Self {
            bucket: bucket.to_string(),
            key: key.to_string(),
        })
    }

    pub fn range_of(headers: &HeaderMap) -> Result<Option<(u64, u64)>, S3Error> {
        let text = headers
            .get(Self::RANGE_HEADER)
            .and_then(|value| value.to_str().ok());
        text.map(Self::parse_range).transpose()
    }

    fn parse_range(text: &str) -> Result<(u64, u64), S3Error> {
        let (first, last) = text
            .strip_prefix(Self::BYTES)
            .and_then(|range| range.split_once('-'))
            .ok_or_else(Self::bad_range)?;
        let first: u64 = first.parse().map_err(|_| Self::bad_range())?;
        let last: u64 = last.parse().map_err(|_| Self::bad_range())?;
        (first <= last)
            .then_some((first, last))
            .ok_or_else(Self::bad_range)
    }

    fn bad() -> S3Error {
        S3Error::InvalidArgument(String::from("The copy source must be bucket/key."))
    }

    fn bad_range() -> S3Error {
        S3Error::InvalidArgument(String::from(
            "The copy source range must be bytes=first-last.",
        ))
    }
}
