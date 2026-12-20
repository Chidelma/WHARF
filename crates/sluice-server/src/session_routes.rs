use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::http::header::{HeaderName, InvalidHeaderValue, SET_COOKIE};

use crate::{
    BlockingWork, BrowseError, Caller, PasswordRequest, PeopleBoard, ServerState, SessionCookie,
    SessionView, SignInRequest, Visitor,
};

pub struct SessionRoutes;

type Shared = State<Arc<ServerState>>;
type Cookie = [(HeaderName, axum::http::HeaderValue); 1];
type Answer = Result<(StatusCode, Cookie), BrowseError>;

impl SessionRoutes {
    pub async fn view(State(state): Shared, caller: Caller) -> Json<SessionView> {
        let name = caller.visitor.name().unwrap_or_default();
        let people = state.catalog().people();
        let joining = state.catalog().check_joining();
        Json(SessionView {
            name: name.to_string(),
            admin: caller.visitor.is_admin(),
            vaults_ready: Self::may_join(&people, &joining),
            network: people.is_from_network(name),
            problem: Self::problem_of(&caller.visitor, joining),
        })
    }

    fn may_join(people: &PeopleBoard, joining: &Result<(), BrowseError>) -> bool {
        people.open_folder().is_ok() && joining.is_ok()
    }

    fn problem_of(visitor: &Visitor, joining: Result<(), BrowseError>) -> String {
        let closed = || joining.err().map(|error| error.to_string());
        visitor
            .reason()
            .map(String::from)
            .or_else(closed)
            .unwrap_or_default()
    }

    pub async fn join(
        State(state): Shared,
        caller: Caller,
        Json(request): Json<SignInRequest>,
    ) -> Answer {
        state.catalog().check_joining()?;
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
