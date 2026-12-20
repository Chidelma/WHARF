use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use sluice_accounts::KeyStore;

pub struct BearerKey;

impl BearerKey {
    const KIND: &'static str = "Bearer ";

    pub fn read(headers: &HeaderMap) -> Option<String> {
        headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|text| text.strip_prefix(Self::KIND))
            .filter(|key| key.starts_with(KeyStore::START))
            .map(String::from)
    }
}
