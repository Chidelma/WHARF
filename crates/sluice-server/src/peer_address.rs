use std::sync::Arc;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::{ServerState, Visitor};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerAddress {
    pub local: bool,
    pub keeps_apps: bool,
}

impl FromRequestParts<Arc<ServerState>> for PeerAddress {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &Arc<ServerState>,
    ) -> Result<Self, Self::Rejection> {
        let visitor = parts.extensions.get::<Visitor>();
        Ok(Self {
            local: visitor.is_some_and(Visitor::is_admin),
            keeps_apps: visitor.is_some_and(Visitor::keeps_apps),
        })
    }
}
