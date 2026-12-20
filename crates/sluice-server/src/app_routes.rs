use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};

use crate::{
    AppGroups, AppKeyView, AppLimits, AppReport, AppRequest, BlockingWork, BrowseError,
    GroupRequest, LocalOnly, PeerAddress, ServerState,
};

pub struct AppRoutes;

type Shared = State<Arc<ServerState>>;
type Answer<T> = Result<Json<T>, BrowseError>;

impl AppRoutes {
    pub async fn report(State(state): Shared, peer: PeerAddress) -> Answer<AppReport> {
        Self::act(state, peer, |_| Ok(())).await
    }

    pub async fn add(
        State(state): Shared,
        peer: PeerAddress,
        Json(request): Json<AppRequest>,
    ) -> Answer<AppKeyView> {
        Self::work(state, peer, move |state| {
            state.apps().add(state.catalog(), &request)
        })
        .await
    }

    pub async fn renew_key(
        State(state): Shared,
        peer: PeerAddress,
        Path(name): Path<String>,
    ) -> Answer<AppKeyView> {
        Self::work(state, peer, move |state| state.apps().renew_key(&name)).await
    }

    pub async fn set_limits(
        State(state): Shared,
        peer: PeerAddress,
        Path(name): Path<String>,
        Json(limits): Json<AppLimits>,
    ) -> Answer<AppReport> {
        Self::act(state, peer, move |state| {
            state.apps().set_limits(&name, limits)
        })
        .await
    }

    pub async fn set_groups(
        State(state): Shared,
        peer: PeerAddress,
        Path(name): Path<String>,
        Json(chosen): Json<AppGroups>,
    ) -> Answer<AppReport> {
        Self::act(state, peer, move |state| {
            Ok(state.apps().store().set_groups(&name, &chosen.groups)?)
        })
        .await
    }

    pub async fn save_group(
        State(state): Shared,
        peer: PeerAddress,
        Path(name): Path<String>,
        Json(request): Json<GroupRequest>,
    ) -> Answer<AppReport> {
        Self::act(state, peer, move |state| {
            state.apps().save_group(&name, &request)
        })
        .await
    }

    pub async fn remove_group(
        State(state): Shared,
        peer: PeerAddress,
        Path(name): Path<String>,
    ) -> Answer<AppReport> {
        Self::act(state, peer, move |state| {
            Ok(state.apps().store().remove_group(&name)?)
        })
        .await
    }

    pub async fn remove(
        State(state): Shared,
        peer: PeerAddress,
        Path(name): Path<String>,
    ) -> Answer<AppReport> {
        Self::act(state, peer, move |state| state.apps().remove(&name)).await
    }

    async fn act<F>(state: Arc<ServerState>, peer: PeerAddress, change: F) -> Answer<AppReport>
    where
        F: FnOnce(&ServerState) -> Result<(), BrowseError> + Send + 'static,
    {
        Self::work(state, peer, move |state| {
            change(state)?;
            Ok(state.apps().report(state.catalog()))
        })
        .await
    }

    async fn work<T, F>(state: Arc<ServerState>, peer: PeerAddress, work: F) -> Answer<T>
    where
        T: Send + 'static,
        F: FnOnce(&ServerState) -> Result<T, BrowseError> + Send + 'static,
    {
        LocalOnly::check_apps(peer)?;
        Ok(Json(BlockingWork::run(move || work(&state)).await?))
    }
}
