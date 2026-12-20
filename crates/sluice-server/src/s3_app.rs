use std::sync::Arc;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::SERVER;
use axum::middleware::from_fn_with_state;
use axum::routing::any;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::{AppGuard, S3Routes, ServerState};

pub struct S3App;

impl S3App {
    const SERVER_NAME: &'static str = "Sluice";

    pub fn router(state: Arc<ServerState>) -> Router {
        Router::new()
            .route("/", any(S3Routes::buckets))
            .route("/{bucket}", any(S3Routes::bucket))
            .route("/{bucket}/", any(S3Routes::bucket))
            .route("/{bucket}/{*key}", any(S3Routes::object))
            .layer(from_fn_with_state(state, AppGuard::check))
            .layer(SetResponseHeaderLayer::overriding(
                SERVER,
                HeaderValue::from_static(Self::SERVER_NAME),
            ))
    }
}
