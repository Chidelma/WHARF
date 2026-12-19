use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::request::Parts;
use axum::http::{Extensions, HeaderMap};

use crate::{DriveCatalog, ServerState, SessionCookie, Visitor};

#[derive(Debug, Clone)]
pub struct Caller {
    pub visitor: Visitor,
    pub source: String,
    pub token: Option<String>,
    pub secure: bool,
}

impl Caller {
    const PROXY_MARKS: [&'static str; 4] = [
        "forwarded",
        "x-forwarded-for",
        "x-forwarded-host",
        "x-real-ip",
    ];
    const PROTOCOL: &'static str = "x-forwarded-proto";
    const SAFE_PROTOCOL: &'static str = "https";

    pub fn find(state: &ServerState, headers: &HeaderMap, extensions: &Extensions) -> Visitor {
        let person = || Self::signed_in(state, headers);
        Self::address_admin(state.catalog(), headers, extensions)
            .or_else(person)
            .unwrap_or(Visitor::Nobody)
    }

    pub fn address_admin(
        catalog: &DriveCatalog,
        headers: &HeaderMap,
        extensions: &Extensions,
    ) -> Option<Visitor> {
        Self::address_of(extensions)
            .filter(|_| !Self::came_through_proxy(headers))
            .filter(|address| catalog.may_change_settings(*address))
            .map(|_| Visitor::Admin { name: None })
    }

    fn signed_in(state: &ServerState, headers: &HeaderMap) -> Option<Visitor> {
        state
            .catalog()
            .people()
            .visitor(&SessionCookie::read(headers)?)
    }

    fn address_of(extensions: &Extensions) -> Option<IpAddr> {
        extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|peer| peer.0.ip())
    }

    fn came_through_proxy(headers: &HeaderMap) -> bool {
        Self::PROXY_MARKS
            .iter()
            .any(|mark| headers.contains_key(*mark))
    }

    fn is_secure(headers: &HeaderMap) -> bool {
        headers
            .get(Self::PROTOCOL)
            .is_some_and(|protocol| protocol == Self::SAFE_PROTOCOL)
    }
}

impl FromRequestParts<Arc<ServerState>> for Caller {
    type Rejection = Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &Arc<ServerState>,
    ) -> Result<Self, Self::Rejection> {
        let visitor = parts.extensions.get::<Visitor>().cloned();
        Ok(Self {
            visitor: visitor.unwrap_or(Visitor::Nobody),
            source: Self::address_of(&parts.extensions)
                .map(|address| address.to_string())
                .unwrap_or_default(),
            token: SessionCookie::read(&parts.headers),
            secure: Self::is_secure(&parts.headers),
        })
    }
}
