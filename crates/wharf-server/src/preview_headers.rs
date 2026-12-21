use std::path::Path;

use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_SECURITY_POLICY, HeaderMap, HeaderValue,
    X_FRAME_OPTIONS,
};

pub struct PreviewHeaders;

impl PreviewHeaders {
    const SANDBOX: &'static str = "sandbox; default-src 'none'; img-src 'self' data:; media-src 'self'; style-src 'unsafe-inline'";

    pub fn apply(headers: &mut HeaderMap, file: &Path, download: bool) {
        headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("SAMEORIGIN"));
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
        headers.insert(CONTENT_DISPOSITION, Self::disposition(file, download));
        Self::sandbox_unless_pdf(headers, file);
    }

    pub fn disposition(file: &Path, download: bool) -> HeaderValue {
        let name = file
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let value = format!(
            "{}; filename*=UTF-8''{}",
            Self::kind(download),
            Self::encoded(&name)
        );
        HeaderValue::from_str(&value).unwrap_or_else(|_| HeaderValue::from_static("attachment"))
    }

    pub fn is_pdf(file: &Path) -> bool {
        file.extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
    }

    fn sandbox_unless_pdf(headers: &mut HeaderMap, file: &Path) {
        if !Self::is_pdf(file) {
            headers.insert(
                CONTENT_SECURITY_POLICY,
                HeaderValue::from_static(Self::SANDBOX),
            );
        }
    }

    fn kind(download: bool) -> &'static str {
        match download {
            true => "attachment",
            false => "inline",
        }
    }

    fn encoded(name: &str) -> String {
        name.bytes().map(Self::encoded_byte).collect()
    }

    fn encoded_byte(byte: u8) -> String {
        match byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            true => char::from(byte).to_string(),
            false => format!("%{byte:02X}"),
        }
    }
}
