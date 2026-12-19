use axum::http::HeaderValue;

pub struct ContentType;

impl ContentType {
    const UNKNOWN: &'static str = "application/octet-stream";

    pub fn of(path: &str) -> HeaderValue {
        let guess = mime_guess::from_path(path).first_or_octet_stream();
        HeaderValue::from_str(guess.essence_str())
            .unwrap_or(HeaderValue::from_static(Self::UNKNOWN))
    }
}
