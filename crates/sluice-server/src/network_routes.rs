use std::sync::Arc;

use axum::Json;
use axum::extract::State;

use crate::{
    BlockingWork, BrowseError, LocalOnly, NetworkRequest, NetworkView, PeerAddress, PeopleSource,
    ServerState,
};

pub struct NetworkRoutes;

type Shared = State<Arc<ServerState>>;
type Answer = Result<Json<NetworkView>, BrowseError>;

impl NetworkRoutes {
    pub async fn view(State(state): Shared, peer: PeerAddress) -> Answer {
        LocalOnly::check(peer)?;
        Ok(Self::answer(&state))
    }

    pub async fn save(
        State(state): Shared,
        peer: PeerAddress,
        Json(request): Json<NetworkRequest>,
    ) -> Answer {
        LocalOnly::check(peer)?;
        Self::set(state, Some(request.source()?)).await
    }

    pub async fn remove(State(state): Shared, peer: PeerAddress) -> Answer {
        LocalOnly::check(peer)?;
        Self::set(state, None).await
    }

    async fn set(state: Arc<ServerState>, source: Option<PeopleSource>) -> Answer {
        BlockingWork::run(move || {
            state.catalog().set_people_from(source)?;
            Ok(Self::answer(&state))
        })
        .await
    }

    fn answer(state: &ServerState) -> Json<NetworkView> {
        Json(NetworkView {
            people_from: state.catalog().people_from(),
            last_visit: state.visits().last(),
        })
    }
}
