use std::collections::HashMap;

use axum::http::HeaderMap;
use axum::http::request::Parts;
use percent_encoding::percent_decode_str;

use crate::S3KeyCode;

pub struct CanonicalRequest;

impl CanonicalRequest {
    pub const SIGNATURE: &'static str = "X-Amz-Signature";

    pub fn text(parts: &Parts, signed_headers: &[String], payload: &str) -> String {
        let path = S3KeyCode::url(&Self::decoded(parts.uri.path()));
        let query = Self::query(parts);
        let headers: String = signed_headers
            .iter()
            .map(|name| Self::header_line(&parts.headers, name))
            .collect();
        let names = signed_headers.join(";");
        format!(
            "{}\n{path}\n{query}\n{headers}\n{names}\n{payload}",
            parts.method
        )
    }

    pub fn query_values(parts: &Parts) -> HashMap<String, String> {
        Self::pairs(parts).into_iter().collect()
    }

    fn query(parts: &Parts) -> String {
        let mut pairs: Vec<(String, String)> = Self::pairs(parts)
            .into_iter()
            .filter(|(name, _)| name != Self::SIGNATURE)
            .map(|(name, value)| (Self::coded(&name), Self::coded(&value)))
            .collect();
        pairs.sort();
        let pairs: Vec<String> = pairs
            .into_iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect();
        pairs.join("&")
    }

    fn pairs(parts: &Parts) -> Vec<(String, String)> {
        parts
            .uri
            .query()
            .unwrap_or_default()
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
            .map(|(name, value)| (Self::from_query(name), Self::from_query(value)))
            .collect()
    }

    fn from_query(text: &str) -> String {
        Self::decoded(&text.replace('+', " "))
    }

    fn decoded(text: &str) -> String {
        percent_decode_str(text).decode_utf8_lossy().into_owned()
    }

    fn coded(text: &str) -> String {
        S3KeyCode::url(text).replace('/', "%2F")
    }

    fn header_line(headers: &HeaderMap, name: &str) -> String {
        let values: Vec<String> = headers
            .get_all(name)
            .iter()
            .map(|value| Self::one_space(&String::from_utf8_lossy(value.as_bytes())))
            .collect();
        format!("{name}:{}\n", values.join(","))
    }

    fn one_space(text: &str) -> String {
        let words: Vec<&str> = text.split(' ').filter(|word| !word.is_empty()).collect();
        words.join(" ")
    }
}
