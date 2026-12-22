use axum::http::Uri;

pub struct OriginRule;

impl OriginRule {
    const HIDDEN_ORIGIN: &'static str = "null";
    const SAME_ORIGIN: &'static str = "same-origin";

    pub fn allows(origin: Option<&str>, host: &str, fetch_site: Option<&str>) -> bool {
        origin.is_none_or(|value| Self::is_own_page(value, host, fetch_site))
    }

    fn is_own_page(origin: &str, host: &str, fetch_site: Option<&str>) -> bool {
        Self::matches_host(origin, host) || Self::is_hidden_own_page(origin, fetch_site)
    }

    fn is_hidden_own_page(origin: &str, fetch_site: Option<&str>) -> bool {
        origin == Self::HIDDEN_ORIGIN && fetch_site == Some(Self::SAME_ORIGIN)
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
