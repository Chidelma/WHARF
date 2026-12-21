use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::request::Parts;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::{
    AppPlace, AppVisit, CheckedBody, Clock, S3Blocking, S3Error, ServerState, SignedRequest,
};

pub struct AppGuard;

impl AppGuard {
    pub async fn check(
        State(state): State<Arc<ServerState>>,
        request: Request,
        next: Next,
    ) -> Response {
        let (parts, body) = request.into_parts();
        match Self::admitted(state, parts, body).await {
            Ok(request) => next.run(request).await,
            Err(error) => error.into_response(),
        }
    }

    async fn admitted(
        state: Arc<ServerState>,
        mut parts: Parts,
        body: Body,
    ) -> Result<Request, S3Error> {
        let signed = SignedRequest::of(&parts)?;
        let hash = signed.payload().hash();
        let address = Self::address_of(&parts);
        let visit = S3Blocking::run(move || Self::visit(&state, &signed, address)).await?;
        parts.extensions.insert(visit);
        Ok(Request::from_parts(parts, CheckedBody::wrap(body, hash)))
    }

    fn address_of(parts: &Parts) -> Option<IpAddr> {
        let peer = parts.extensions.get::<ConnectInfo<SocketAddr>>();
        peer.map(|peer| peer.0.ip())
    }

    fn visit(
        state: &ServerState,
        signed: &SignedRequest,
        address: Option<IpAddr>,
    ) -> Result<AppVisit, S3Error> {
        let pass = state
            .apps()
            .store()
            .pass_for(signed.access_key())
            .ok_or(S3Error::InvalidAccessKeyId)?;
        let chunks = signed.check(&pass.secret_key, Clock::now_seconds())?;
        state.apps().check_address(&pass.app, address)?;
        Ok(AppVisit {
            place: AppPlace::open(state, pass.app, pass.limit)?,
            chunks,
        })
    }
}
