use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::http::header::{HeaderName, InvalidHeaderValue, SET_COOKIE};

use crate::{
    BlockingWork, BrowseError, Caller, PasswordRequest, ServerState, SessionCookie, SessionView,
    SignInRequest,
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
            vaults_ready: state.catalog().people().folder().is_some(),
        })
    }

    pub async fn join(
        State(state): Shared,
        caller: Caller,
        Json(request): Json<SignInRequest>,
    ) -> Answer {
        let people = state.catalog().people();
        let token =
            BlockingWork::run(move || people.join(&request.name, &request.password)).await?;
        Self::with_cookie(SessionCookie::start(&token, caller.secure))
    }

    pub async fn sign_in(
        State(state): Shared,
        caller: Caller,
        Json(request): Json<SignInRequest>,
    ) -> Answer {
        let people = state.catalog().people();
        let token = BlockingWork::run(move || {
            let accounts = people.accounts();
            Ok(accounts.sign_in(&request.name, &request.password, &caller.source)?)
        })
        .await?;
        Self::with_cookie(SessionCookie::start(&token, caller.secure))
    }

    pub async fn sign_out(State(state): Shared, caller: Caller) -> Answer {
        let people = state.catalog().people();
        let token = caller.token.unwrap_or_default();
        BlockingWork::run(move || Ok(people.accounts().sign_out(&token)?)).await?;
        Self::with_cookie(SessionCookie::end(caller.secure))
    }

    pub async fn change_password(
        State(state): Shared,
        caller: Caller,
        Json(request): Json<PasswordRequest>,
    ) -> Answer {
        let people = state.catalog().people();
        let name = caller
            .visitor
            .name()
            .ok_or(BrowseError::SignInNeeded)?
            .to_string();
        let token = BlockingWork::run(move || {
            Ok(people.accounts().change_password(
                &name,
                &request.old_password,
                &request.new_password,
                &caller.source,
            )?)
        })
        .await?;
        Self::with_cookie(SessionCookie::start(&token, caller.secure))
    }

    fn with_cookie(line: Result<axum::http::HeaderValue, InvalidHeaderValue>) -> Answer {
        let line = line.map_err(|error| BrowseError::Unreadable(error.to_string()))?;
        Ok((StatusCode::NO_CONTENT, [(SET_COOKIE, line)]))
    }
}
