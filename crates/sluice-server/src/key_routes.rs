use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use sluice_accounts::KeyStore;

use crate::{
    BearerKey, BlockingWork, BrowseError, Clock, KeyRequest, KeyView, LocalOnly, NewKeyView,
    PeerAddress, ServerState,
};

pub struct KeyRoutes;

type Shared = State<Arc<ServerState>>;
type Answer<T> = Result<Json<T>, BrowseError>;

impl KeyRoutes {
    const FOR_PEOPLE: &'static str =
        "a key cannot see, make or remove admin keys. A person does that in Settings";

    pub async fn list(
        State(state): Shared,
        peer: PeerAddress,
        headers: HeaderMap,
    ) -> Answer<Vec<KeyView>> {
        Self::work(state, peer, &headers, |keys| Ok(Self::views(keys))).await
    }

    pub async fn add(
        State(state): Shared,
        peer: PeerAddress,
        headers: HeaderMap,
        Json(request): Json<KeyRequest>,
    ) -> Answer<NewKeyView> {
        Self::work(state, peer, &headers, move |keys| {
            let key = keys.add(&request.name, request.scope, Clock::now_seconds())?;
            Ok(NewKeyView {
                name: request.name,
                key,
            })
        })
        .await
    }

    pub async fn remove(
        State(state): Shared,
        peer: PeerAddress,
        headers: HeaderMap,
        Path(name): Path<String>,
    ) -> Answer<Vec<KeyView>> {
        Self::work(state, peer, &headers, move |keys| {
            keys.remove(&name)?;
            Ok(Self::views(keys))
        })
        .await
    }

    fn views(keys: &KeyStore) -> Vec<KeyView> {
        let keys = keys.keys().into_iter();
        keys.map(|key| KeyView {
            name: key.name,
            scope: key.scope,
            made_at: key.made_at,
        })
        .collect()
    }

    async fn work<T, F>(
        state: Arc<ServerState>,
        peer: PeerAddress,
        headers: &HeaderMap,
        work: F,
    ) -> Answer<T>
    where
        T: Send + 'static,
        F: FnOnce(&KeyStore) -> Result<T, BrowseError> + Send + 'static,
    {
        LocalOnly::check(peer)?;
        Self::check_person(headers)?;
        Ok(Json(BlockingWork::run(move || work(state.keys())).await?))
    }

    fn check_person(headers: &HeaderMap) -> Result<(), BrowseError> {
        match BearerKey::read(headers) {
            Some(_) => Err(BrowseError::NotYours(Self::FOR_PEOPLE)),
            None => Ok(()),
        }
    }
}
