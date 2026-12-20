use std::collections::HashMap;

use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;

use crate::{CanonicalRequest, S3Error, SignatureScope};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureClaim {
    pub scope: SignatureScope,
    pub signed_headers: Vec<String>,
    pub signature: String,
    pub time: String,
    pub payload: String,
    pub lasts: Option<u64>,
}

impl SignatureClaim {
    pub const METHOD: &'static str = "AWS4-HMAC-SHA256";
    pub const PAYLOAD: &'static str = "x-amz-content-sha256";
    const TIME: &'static str = "x-amz-date";
    const UNSIGNED: &'static str = "UNSIGNED-PAYLOAD";
    const LINK_METHOD: &'static str = "X-Amz-Algorithm";
    const LONGEST_SECONDS: u64 = 7 * 24 * 60 * 60;
    const OLD_SIGNATURE: &'static str = "Please use AWS4-HMAC-SHA256.";

    pub fn of(parts: &Parts) -> Result<Self, S3Error> {
        let values = CanonicalRequest::query_values(parts);
        let header = Self::text(&parts.headers, AUTHORIZATION.as_str());
        match (header, values.contains_key(Self::LINK_METHOD)) {
            (Some(header), _) => Self::of_header(header, &parts.headers),
            (None, true) => Self::of_link(&values, &parts.headers),
            (None, false) => Err(S3Error::AccessDenied),
        }
    }

    fn of_header(header: &str, headers: &HeaderMap) -> Result<Self, S3Error> {
        let fields = header.strip_prefix(Self::METHOD).ok_or_else(Self::old)?;
        let fields: HashMap<&str, &str> = fields
            .split(',')
            .filter_map(|field| field.trim().split_once('='))
            .collect();
        Ok(Self {
            scope: SignatureScope::parse(Self::field(&fields, "Credential")?)?,
            signed_headers: Self::names(Self::field(&fields, "SignedHeaders")?),
            signature: Self::field(&fields, "Signature")?.to_string(),
            time: Self::needed(headers, Self::TIME)?,
            payload: Self::needed(headers, Self::PAYLOAD)?,
            lasts: None,
        })
    }

    fn of_link(values: &HashMap<String, String>, headers: &HeaderMap) -> Result<Self, S3Error> {
        Self::check_method(Self::value(values, Self::LINK_METHOD)?)?;
        Ok(Self {
            scope: SignatureScope::parse(Self::value(values, "X-Amz-Credential")?)?,
            signed_headers: Self::names(Self::value(values, "X-Amz-SignedHeaders")?),
            signature: Self::value(values, CanonicalRequest::SIGNATURE)?.to_string(),
            time: Self::value(values, "X-Amz-Date")?.to_string(),
            payload: Self::text(headers, Self::PAYLOAD)
                .unwrap_or(Self::UNSIGNED)
                .to_string(),
            lasts: Some(Self::seconds(Self::value(values, "X-Amz-Expires")?)?),
        })
    }

    fn check_method(method: &str) -> Result<(), S3Error> {
        match method == Self::METHOD {
            true => Ok(()),
            false => Err(Self::old()),
        }
    }

    fn seconds(text: &str) -> Result<u64, S3Error> {
        text.parse()
            .ok()
            .filter(|seconds| (1..=Self::LONGEST_SECONDS).contains(seconds))
            .ok_or(S3Error::BadAuthorization)
    }

    fn names(text: &str) -> Vec<String> {
        text.split(';').map(str::to_ascii_lowercase).collect()
    }

    fn field<'a>(fields: &HashMap<&str, &'a str>, name: &str) -> Result<&'a str, S3Error> {
        fields.get(name).copied().ok_or(S3Error::BadAuthorization)
    }

    fn value<'a>(values: &'a HashMap<String, String>, name: &str) -> Result<&'a str, S3Error> {
        values
            .get(name)
            .map(String::as_str)
            .ok_or(S3Error::BadAuthorization)
    }

    fn needed(headers: &HeaderMap, name: &str) -> Result<String, S3Error> {
        Self::text(headers, name)
            .map(String::from)
            .ok_or(S3Error::BadAuthorization)
    }

    fn text<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
        headers.get(name).and_then(|value| value.to_str().ok())
    }

    fn old() -> S3Error {
        S3Error::InvalidRequest(String::from(Self::OLD_SIGNATURE))
    }
}
