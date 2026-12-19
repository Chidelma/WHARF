use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::SERVER;
use axum::middleware::from_fn_with_state;
use axum::routing::any;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::{HostRule, RequestGuard, S3Routes, ServerState, VisitorGuard};

pub struct S3App;

impl S3App {
    const SERVER_NAME: &'static str = "Sluice";

    pub fn router(listen: SocketAddr, hosts: &[String], state: Arc<ServerState>) -> Router {
        let guard = Arc::new(RequestGuard::new(HostRule::new(listen, hosts)));
        Router::new()
            .route("/", any(S3Routes::buckets))
            .route("/{bucket}", any(S3Routes::bucket))
            .route("/{bucket}/", any(S3Routes::bucket))
            .route("/{bucket}/{*key}", any(S3Routes::object))
            .with_state(Arc::clone(&state))
            .layer(from_fn_with_state(state, VisitorGuard::check_admin_address))
            .layer(from_fn_with_state(guard, RequestGuard::check))
            .layer(SetResponseHeaderLayer::overriding(
                SERVER,
                HeaderValue::from_static(Self::SERVER_NAME),
            ))
    }
}
