use std::collections::{BTreeMap, HashMap};

use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_ENCODING, CONTENT_LANGUAGE, CONTENT_TYPE, EXPIRES,
};
use axum::http::{HeaderMap, HeaderName, HeaderValue};

use crate::S3Error;

pub struct S3Meta;

impl S3Meta {
    const PREFIX: &'static str = "x-amz-meta-";
    const MOST_BYTES: usize = 2048;
    const KEPT: [HeaderName; 6] = [
        CACHE_CONTROL,
        CONTENT_DISPOSITION,
        CONTENT_ENCODING,
        CONTENT_LANGUAGE,
        CONTENT_TYPE,
        EXPIRES,
    ];
    const SENT_ENCODING: &'static str = "aws-chunked";
    const ANSWER: &'static str = "response-";

    pub fn from_headers(headers: &HeaderMap) -> Result<BTreeMap<String, String>, S3Error> {
        let meta: BTreeMap<String, String> = headers
            .iter()
            .filter(|(name, _)| Self::is_kept(name))
            .filter_map(|(name, value)| Self::pair_of(name, value))
            .collect();
        Self::check_size(meta)
    }

    pub fn apply(headers: &mut HeaderMap, meta: &BTreeMap<String, String>) {
        for (name, value) in meta {
            let pair = Self::header_of(name, value);
            pair.into_iter()
                .for_each(|(name, value)| drop(headers.insert(name, value)));
        }
    }

    pub fn asked_for(query: &HashMap<String, String>) -> BTreeMap<String, String> {
        query
            .iter()
            .filter_map(|(name, value)| Some((name.strip_prefix(Self::ANSWER)?, value)))
            .filter(|(name, _)| Self::KEPT.iter().any(|kept| kept.as_str() == *name))
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect()
    }

    fn is_kept(name: &HeaderName) -> bool {
        name.as_str().starts_with(Self::PREFIX) || Self::KEPT.contains(name)
    }

    fn pair_of(name: &HeaderName, value: &HeaderValue) -> Option<(String, String)> {
        let value = match *name == CONTENT_ENCODING {
            true => Self::own_encoding(value.to_str().ok()?),
            false => value.to_str().ok()?.to_string(),
        };
        (!value.is_empty()).then(|| (name.as_str().to_string(), value))
    }

    fn own_encoding(text: &str) -> String {
        let codings: Vec<&str> = text
            .split(',')
            .map(str::trim)
            .filter(|coding| *coding != Self::SENT_ENCODING)
            .collect();
        codings.join(", ")
    }

    fn check_size(meta: BTreeMap<String, String>) -> Result<BTreeMap<String, String>, S3Error> {
        let bytes: usize = meta
            .iter()
            .map(|(name, value)| name.len() + value.len())
            .sum();
        match bytes > Self::MOST_BYTES {
            true => Err(S3Error::MetadataTooLarge),
            false => Ok(meta),
        }
    }

    fn header_of(name: &str, value: &str) -> Option<(HeaderName, HeaderValue)> {
        let name = HeaderName::try_from(name).ok()?;
        Some((name, HeaderValue::from_str(value).ok()?))
    }
}
