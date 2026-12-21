use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::http::header::{HeaderName, InvalidHeaderValue, SET_COOKIE};

use crate::{
    BlockingWork, BrowseError, Caller, ServerState, SessionCookie, SessionView, SignInRequest,
};

pub struct SessionRoutes;

type Shared = State<Arc<ServerState>>;
type Cookie = [(HeaderName, axum::http::HeaderValue); 1];
type Answer = Result<(StatusCode, Cookie), BrowseError>;

impl SessionRoutes {
    pub async fn view(State(state): Shared, caller: Caller) -> Json<SessionView> {
        Json(SessionView {
            name: caller.visitor.name().unwrap_or_default().to_string(),
            admin: caller.visitor.is_admin(),
            machine: caller.visitor.is_machine(),
            can_sign_in: state.machine_door().is_open(),
            problem: caller.visitor.reason().unwrap_or_default().to_string(),
        })
    }

    pub async fn sign_in(
        State(state): Shared,
        caller: Caller,
        Json(request): Json<SignInRequest>,
    ) -> Answer {
        let source = caller.source.clone();
        let token = BlockingWork::run(move || {
            state
                .machine_door()
                .sign_in(&request.name, &request.password, &source)
        })
        .await?;
        Self::with_cookie(SessionCookie::start(&token, caller.secure))
    }

    pub async fn sign_out(State(state): Shared, caller: Caller) -> Answer {
        state
            .machine_door()
            .sign_out(&caller.token.unwrap_or_default());
        Self::with_cookie(SessionCookie::end(caller.secure))
    }

    fn with_cookie(line: Result<axum::http::HeaderValue, InvalidHeaderValue>) -> Answer {
        let line = line.map_err(|error| BrowseError::Unreadable(error.to_string()))?;
        Ok((StatusCode::NO_CONTENT, [(SET_COOKIE, line)]))
    }
}
