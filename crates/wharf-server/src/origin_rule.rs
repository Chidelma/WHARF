use axum::http::Uri;

pub struct OriginRule;

impl OriginRule {
    pub fn allows(origin: Option<&str>, host: &str) -> bool {
        origin.is_none_or(|value| Self::matches_host(value, host))
    }

    fn matches_host(origin: &str, host: &str) -> bool {
        Self::authority_of(origin).eq_ignore_ascii_case(host)
    }

    fn authority_of(origin: &str) -> String {
        origin
            .parse::<Uri>()
            .ok()
            .and_then(|uri| uri.authority().map(ToString::to_string))
            .unwrap_or_default()
    }
}
