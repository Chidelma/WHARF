use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::header::{HOST, ORIGIN};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::{HostRule, OriginRule};

pub struct RequestGuard {
    hosts: HostRule,
}

impl RequestGuard {
    const FETCH_SITE: &'static str = "sec-fetch-site";

    pub fn new(hosts: HostRule) -> Self {
        Self { hosts }
    }

    pub async fn check(
        State(guard): State<Arc<RequestGuard>>,
        request: Request,
        next: Next,
    ) -> Response {
        let refusal = guard.refusal(request.headers());
        Self::answer(refusal, request, next).await
    }

    fn refusal(&self, headers: &HeaderMap) -> Option<StatusCode> {
        let host = Self::text_of(headers, HOST.as_str()).unwrap_or_default();
        let origin = Self::text_of(headers, ORIGIN.as_str());
        let fetch_site = Self::text_of(headers, Self::FETCH_SITE);
        let wrong_host = (!self.hosts.allows(host)).then_some(StatusCode::MISDIRECTED_REQUEST);
        let wrong_origin =
            (!OriginRule::allows(origin, host, fetch_site)).then_some(StatusCode::FORBIDDEN);
        wrong_host.or(wrong_origin)
    }

    fn text_of<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
        headers.get(name).and_then(|value| value.to_str().ok())
    }

    async fn answer(refusal: Option<StatusCode>, request: Request, next: Next) -> Response {
        match refusal {
            Some(status) => status.into_response(),
            None => next.run(request).await,
        }
    }
}
