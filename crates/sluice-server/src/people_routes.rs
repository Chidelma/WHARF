use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};

use crate::{
    AdminRequest, BlockingWork, BrowseError, LocalOnly, NewPasswordRequest, PeerAddress,
    PeopleReport, ServerState, VaultsRequest,
};

pub struct PeopleRoutes;

type Shared = State<Arc<ServerState>>;
type Answer = Result<Json<PeopleReport>, BrowseError>;

impl PeopleRoutes {
    pub async fn report(State(state): Shared, peer: PeerAddress) -> Answer {
        Self::act(state, peer, |_| Ok(())).await
    }

    pub async fn choose_vaults(
        State(state): Shared,
        peer: PeerAddress,
        Json(request): Json<VaultsRequest>,
    ) -> Answer {
        Self::act(state, peer, move |state| {
            state.catalog().keep_vaults_on(&request.drive)
        })
        .await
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
            Ok(state.catalog().people().report())
        })
        .await?;
        Ok(Json(report))
    }
}
