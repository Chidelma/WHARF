use std::sync::Arc;

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};

use crate::{AccessRule, BrowseError, Caller, ServerState, Visitor};

pub struct VisitorGuard;

impl VisitorGuard {
    pub async fn check(
        State(state): State<Arc<ServerState>>,
        mut request: Request,
        next: Next,
    ) -> Response {
        let visitor = Caller::find(&state, request.headers(), request.extensions()).await;
        let path = request.uri().path();
        let page = AccessRule::other_page(&visitor, path);
        let access = AccessRule::check(&visitor, path);
        request.extensions_mut().insert::<Visitor>(visitor);
        Self::answer(page, access, request, next).await
    }

    async fn answer(
        page: Option<&'static str>,
        access: Result<(), BrowseError>,
        request: Request,
        next: Next,
    ) -> Response {
        match (page, access) {
            (Some(page), _) => Redirect::to(page).into_response(),
            (None, Err(error)) => error.into_response(),
            (None, Ok(())) => next.run(request).await,
        }
    }
}
