use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};

use crate::{
    AdminRequest, BlockingWork, BrowseError, LocalOnly, NewPasswordRequest, PeerAddress,
    PeopleDriveRequest, PeopleLimits, PeopleReport, ServerState,
};

pub struct PeopleRoutes;

type Shared = State<Arc<ServerState>>;
type Answer = Result<Json<PeopleReport>, BrowseError>;

impl PeopleRoutes {
    pub async fn report(State(state): Shared, peer: PeerAddress) -> Answer {
        Self::act(state, peer, |_| Ok(())).await
    }

    pub async fn set_drive(
        State(state): Shared,
        peer: PeerAddress,
        Path(id): Path<String>,
        Json(request): Json<PeopleDriveRequest>,
    ) -> Answer {
        Self::act(state, peer, move |state| {
            Self::change_drive(state, &id, request.open)
        })
        .await
    }

    pub async fn set_limits(
        State(state): Shared,
        peer: PeerAddress,
        Json(limits): Json<PeopleLimits>,
    ) -> Answer {
        Self::act(state, peer, move |state| state.catalog().set_limits(limits)).await
    }

    fn change_drive(state: &ServerState, id: &str, open: bool) -> Result<(), BrowseError> {
        match open {
            true => state.catalog().open_for_people(&state.volume(id)?),
            false => state.catalog().close_for_people(id),
        }
    }

    pub async fn set_admin(
        State(state): Shared,
        peer: PeerAddress,
        Path(id): Path<String>,
        Json(request): Json<AdminRequest>,
    ) -> Answer {
        Self::act(state, peer, move |state| {
            state.catalog().people().set_admin(&id, request.admin)
        })
        .await
    }

    pub async fn set_password(
        State(state): Shared,
        peer: PeerAddress,
        Path(id): Path<String>,
        Json(request): Json<NewPasswordRequest>,
    ) -> Answer {
        Self::act(state, peer, move |state| {
            let people = state.catalog().people();
            people.set_password(&id, &request.password)
        })
        .await
    }

    pub async fn remove(State(state): Shared, peer: PeerAddress, Path(id): Path<String>) -> Answer {
        Self::act(state, peer, move |state| {
            state.catalog().people().remove(&id)
        })
        .await
    }

    async fn act<F>(state: Arc<ServerState>, peer: PeerAddress, work: F) -> Answer
    where
        F: FnOnce(&ServerState) -> Result<(), BrowseError> + Send + 'static,
    {
        LocalOnly::check(peer)?;
        let report = BlockingWork::run(move || {
            work(&state)?;
            Ok(state.people_report())
        })
        .await?;
        Ok(Json(report))
    }
}
