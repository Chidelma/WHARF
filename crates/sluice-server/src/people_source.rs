use std::net::IpAddr;

use axum::http::{HeaderMap, HeaderName};
use serde::{Deserialize, Serialize};

use sluice_accounts::AddressRange;

use crate::ServerError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PeopleSource {
    pub header: String,
    pub proxies: Vec<AddressRange>,
}

impl PeopleSource {
    const BAD_HEADER: &'static str =
        "\"header\" in \"people_from\" is not the name of a header, such as Tailscale-User-Login";
    const NOT_A_PERSON: &'static str = "\"header\" in \"people_from\" names a header that says nothing about a person, or that every browser can send. Choose the header in which your VPN or sign-in service puts the name";
    const NEVER: &'static [&'static str] = &[
        "accept",
        "accept-encoding",
        "accept-language",
        "authorization",
        "cache-control",
        "connection",
        "content-length",
        "content-type",
        "cookie",
        "dnt",
        "forwarded",
        "host",
        "expect",
        "if-modified-since",
        "if-none-match",
        "if-range",
        "keep-alive",
        "last-event-id",
        "origin",
        "pragma",
        "priority",
        "range",
        "referer",
        "save-data",
        "te",
        "transfer-encoding",
        "upgrade",
        "upgrade-insecure-requests",
        "user-agent",
        "via",
        "x-forwarded-for",
        "x-forwarded-host",
        "x-forwarded-proto",
        "x-real-ip",
    ];
    const BROWSER_START: &'static str = "sec-";
    const NO_PROXIES: &'static str =
        "\"proxies\" in \"people_from\" is empty, so no address may give the names of people";

    pub fn check(&self) -> Result<(), ServerError> {
        self.header
            .parse::<HeaderName>()
            .map_err(|_| ServerError::PeopleSource(Self::BAD_HEADER))?;
        Self::may_name_people(&self.header)
            .then_some(())
            .ok_or(ServerError::PeopleSource(Self::NOT_A_PERSON))?;
        (!self.proxies.is_empty())
            .then_some(())
            .ok_or(ServerError::PeopleSource(Self::NO_PROXIES))
    }

    pub fn may_name_people(header: &str) -> bool {
        let name = header.to_ascii_lowercase();
        !Self::NEVER.contains(&name.as_str()) && !name.starts_with(Self::BROWSER_START)
    }

    pub fn marks(&self, headers: &HeaderMap) -> bool {
        headers.contains_key(&self.header)
    }

    pub fn name_in(&self, address: IpAddr, headers: &HeaderMap) -> Option<String> {
        self.proxies
            .iter()
            .find(|proxy| proxy.contains(address))
            .and_then(|_| self.only_value(headers))
            .filter(|name| !name.is_empty())
    }

    fn only_value(&self, headers: &HeaderMap) -> Option<String> {
        let mut values = headers.get_all(&self.header).iter();
        let first = values.next()?;
        values
            .next()
            .is_none()
            .then(|| String::from_utf8_lossy(first.as_bytes()).trim().to_string())
    }
}
