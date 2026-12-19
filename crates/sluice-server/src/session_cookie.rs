use axum::http::header::{COOKIE, InvalidHeaderValue};
use axum::http::{HeaderMap, HeaderValue};
use sluice_accounts::AccountStore;

pub struct SessionCookie;

impl SessionCookie {
    const NAME: &'static str = "sluice_session";
    const RULES: &'static str = "Path=/; HttpOnly; SameSite=Lax";
    const SECURE: &'static str = "; Secure";

    pub fn read(headers: &HeaderMap) -> Option<String> {
        headers
            .get_all(COOKIE)
            .iter()
            .filter_map(|line| line.to_str().ok())
            .flat_map(|line| line.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(name, _)| *name == Self::NAME)
            .map(|(_, token)| token.to_string())
    }

    pub fn start(token: &str, secure: bool) -> Result<HeaderValue, InvalidHeaderValue> {
        Self::line(token, AccountStore::SESSION_SECONDS, secure)
    }

    pub fn end(secure: bool) -> Result<HeaderValue, InvalidHeaderValue> {
        Self::line("", 0, secure)
    }

    fn line(token: &str, seconds: u64, secure: bool) -> Result<HeaderValue, InvalidHeaderValue> {
        let ending = secure.then_some(Self::SECURE).unwrap_or_default();
        HeaderValue::from_str(&format!(
            "{}={token}; Max-Age={seconds}; {}{ending}",
            Self::NAME,
            Self::RULES
        ))
    }
}
