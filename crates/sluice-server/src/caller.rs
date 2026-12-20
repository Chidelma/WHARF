use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::request::Parts;
use axum::http::{Extensions, HeaderMap};

use sluice_accounts::KeyScope;

use crate::{
    BearerKey, BlockingWork, BrowseError, Clock, DriveCatalog, ServerState, SessionCookie, Visitor,
};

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

    pub async fn find(
        state: &Arc<ServerState>,
        headers: &HeaderMap,
        extensions: &Extensions,
    ) -> Visitor {
        match BearerKey::read(headers) {
            Some(key) => Self::with_key(state, &key),
            None => Self::without_key(state, headers, extensions).await,
        }
    }

    fn with_key(state: &ServerState, key: &str) -> Visitor {
        match state.keys().scope_of(key) {
            Some(KeyScope::Everything) => Visitor::Admin { name: None },
            Some(KeyScope::Apps) => Visitor::AppKeeper,
            None => Visitor::Nobody,
        }
    }

    async fn without_key(
        state: &Arc<ServerState>,
        headers: &HeaderMap,
        extensions: &Extensions,
    ) -> Visitor {
        let name = Self::network_name(state.catalog(), headers, extensions);
        Self::note_visit(state, headers, extensions);
        match Self::address_admin(state.catalog(), headers, extensions) {
            Some(_) => Self::admin_here(state, headers),
            None => Self::person(state, headers, name).await,
        }
    }

    fn note_visit(state: &ServerState, headers: &HeaderMap, extensions: &Extensions) {
        if let Some(address) = Self::address_of(extensions) {
            state.visits().note(address, headers, Clock::now_seconds());
        }
    }

    fn address_admin(
        catalog: &DriveCatalog,
        headers: &HeaderMap,
        extensions: &Extensions,
    ) -> Option<Visitor> {
        Self::address_of(extensions)
            .filter(|_| !Self::came_through_proxy(catalog, headers))
            .filter(|address| catalog.may_change_settings(*address))
            .map(|_| Visitor::Admin { name: None })
    }

    fn admin_here(state: &ServerState, headers: &HeaderMap) -> Visitor {
        let person = Self::signed_in(state, headers);
        let name = person.and_then(|person| person.name().map(String::from));
        Visitor::Admin { name }
    }

    async fn person(
        state: &Arc<ServerState>,
        headers: &HeaderMap,
        name: Option<String>,
    ) -> Visitor {
        let guest = Self::network_visitor(state, name).await;
        let known = match guest {
            Visitor::Person { .. } | Visitor::Admin { .. } => None,
            _ => Self::signed_in(state, headers),
        };
        known.unwrap_or(guest)
    }

    async fn network_visitor(state: &Arc<ServerState>, name: Option<String>) -> Visitor {
        let state = Arc::clone(state);
        match name {
            Some(name) => BlockingWork::run(move || state.catalog().network_visitor(&name))
                .await
                .unwrap_or_else(Self::refused),
            None => Visitor::Nobody,
        }
    }

    fn refused(error: BrowseError) -> Visitor {
        Visitor::Refused {
            reason: error.to_string(),
        }
    }

    fn network_name(
        catalog: &DriveCatalog,
        headers: &HeaderMap,
        extensions: &Extensions,
    ) -> Option<String> {
        let source = catalog.people_from()?;
        source.name_in(Self::address_of(extensions)?, headers)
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

    fn came_through_proxy(catalog: &DriveCatalog, headers: &HeaderMap) -> bool {
        let named = catalog
            .people_from()
            .is_some_and(|source| source.marks(headers));
        let marked = Self::PROXY_MARKS
            .iter()
            .any(|mark| headers.contains_key(*mark));
        [named, marked].contains(&true)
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
