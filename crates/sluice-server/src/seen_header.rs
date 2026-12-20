use axum::http::{HeaderName, HeaderValue};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SeenHeader {
    pub name: String,
    pub value: String,
}

impl SeenHeader {
    const HIDDEN: &'static str = "(hidden, because it looks like a secret)";
    const LONGEST: usize = 100;
    const SECRET_WORDS: [&'static str; 6] =
        ["token", "jwt", "secret", "key", "assertion", "signature"];

    pub fn of(name: &HeaderName, value: &HeaderValue) -> Self {
        let shown = value
            .to_str()
            .ok()
            .filter(|text| Self::is_plain(name, text));
        Self {
            name: name.to_string(),
            value: shown.unwrap_or(Self::HIDDEN).to_string(),
        }
    }

    fn is_plain(name: &HeaderName, text: &str) -> bool {
        text.len() <= Self::LONGEST
            && !Self::SECRET_WORDS
                .iter()
                .any(|word| name.as_str().contains(word))
    }
}
