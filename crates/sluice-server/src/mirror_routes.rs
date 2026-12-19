use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::{Extension, Json};
use futures_util::stream::{self, BoxStream, Stream, StreamExt};
use sluice_service::PairSetup;

use crate::{
    BlockingWork, BrowseError, LocalOnly, MirrorHost, MirrorList, MirrorRequest, MirrorRestore,
    MirrorView, PauseRequest, PeerAddress, ServerState, Visitor,
};

pub struct MirrorRoutes;

type Shared = State<Arc<ServerState>>;
type Answer = Result<Json<MirrorList>, BrowseError>;
type News = BoxStream<'static, Result<Event, Infallible>>;
type Watch = (Arc<ServerState>, Option<Vec<MirrorView>>);

impl MirrorRoutes {
    const EVENT: &'static str = "mirrors";
    const HEARTBEAT: &'static str = "heartbeat";
    const HEARTBEAT_EVERY: Duration = Duration::from_secs(15);
    const CHECK_EVERY: Duration = Duration::from_secs(1);
    const NOT_ON: &'static str =
        "Mirrors are not ready yet. Try again in a moment; if this stays, the server log says why";

    pub async fn list(State(state): Shared) -> Json<MirrorList> {
        Json(Self::list_of(&state))
    }

    pub async fn watch(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
    ) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
        let events = Self::news_for(&visitor, state);
        let heartbeat = Event::default().event(Self::HEARTBEAT).data("");
        let keep_alive = KeepAlive::new()
            .interval(Self::HEARTBEAT_EVERY)
            .event(heartbeat);
        Sse::new(events).keep_alive(keep_alive)
    }

    pub async fn add(
        State(state): Shared,
        peer: PeerAddress,
        Json(request): Json<MirrorRequest>,
    ) -> Result<(StatusCode, Json<MirrorList>), BrowseError> {
        LocalOnly::check(peer)?;
        let shared = Arc::clone(&state);
        let start = move |host: &MirrorHost| Self::start(&shared, &request, host);
        let answer = Self::act(&state, start).await?;
        Ok((StatusCode::CREATED, answer))
    }

    pub async fn remove(State(state): Shared, peer: PeerAddress, Path(id): Path<String>) -> Answer {
        LocalOnly::check(peer)?;
        Self::act(&state, move |host| host.remove(&id)).await
    }

    pub async fn sync(State(state): Shared, Path(id): Path<String>) -> Answer {
        Self::act(&state, move |host| host.sync_now(&id)).await
    }

    pub async fn allow_deletes(
        State(state): Shared,
        peer: PeerAddress,
        Path(id): Path<String>,
    ) -> Answer {
        LocalOnly::check(peer)?;
        Self::act(&state, move |host| host.allow_deletes(&id)).await
    }

    pub async fn use_drive(
        State(state): Shared,
        peer: PeerAddress,
        Path(id): Path<String>,
    ) -> Answer {
        LocalOnly::check(peer)?;
        Self::act(&state, move |host| host.use_drive(&id)).await
    }

    pub async fn pause(
        State(state): Shared,
        peer: PeerAddress,
        Path(id): Path<String>,
        Json(request): Json<PauseRequest>,
    ) -> Answer {
        LocalOnly::check(peer)?;
        Self::act(&state, move |host| host.set_paused(&id, request.paused)).await
    }

    pub async fn restore(
        State(state): Shared,
        peer: PeerAddress,
        Path(id): Path<String>,
        Json(request): Json<MirrorRestore>,
    ) -> Answer {
        LocalOnly::check(peer)?;
        let drive = state.catalog().writable_root(&request.drive)?;
        Self::act(&state, move |host| host.restore(&id, &drive)).await
    }

    fn news_for(visitor: &Visitor, state: Arc<ServerState>) -> News {
        match visitor.is_admin() {
            true => stream::unfold((state, None), Self::next).boxed(),
            false => stream::pending().boxed(),
        }
    }

    async fn act<F>(state: &Arc<ServerState>, work: F) -> Answer
    where
        F: FnOnce(&MirrorHost) -> Result<(), BrowseError> + Send + 'static,
    {
        let host = Self::host(state)?;
        BlockingWork::run(move || work(&host)).await?;
        Ok(Json(Self::list_of(state)))
    }

    fn start(
        state: &ServerState,
        request: &MirrorRequest,
        host: &MirrorHost,
    ) -> Result<(), BrowseError> {
        let setup = Self::setup_of(state, request)?;
        host.add(&setup).map(|_| ())
    }

    fn setup_of(state: &ServerState, request: &MirrorRequest) -> Result<PairSetup, BrowseError> {
        let drive = state.catalog().shared_root(&request.drive)?;
        let name = state.catalog().name_of(&request.drive)?;
        let bucket = state.buckets().connected(&request.bucket)?;
        Ok(PairSetup {
            name,
            drive: drive.display().to_string(),
            endpoint: bucket.endpoint,
            region: bucket.region,
            bucket: bucket.bucket,
            profile: bucket.profile,
        })
    }

    fn host(state: &ServerState) -> Result<Arc<MirrorHost>, BrowseError> {
        state
            .mirrors()
            .cloned()
            .ok_or_else(|| BrowseError::BadSetting(String::from(Self::NOT_ON)))
    }

    fn list_of(state: &ServerState) -> MirrorList {
        MirrorList {
            mirrors: state.mirror_views(),
        }
    }

    async fn next(watch: Watch) -> Option<(Result<Event, Infallible>, Watch)> {
        let (state, last) = watch;
        let mirrors = Self::changed(&state, last.as_ref()).await;
        let event = Event::default()
            .event(Self::EVENT)
            .json_data(MirrorList {
                mirrors: mirrors.clone(),
            })
            .unwrap_or_default();
        Some((Ok(event), (state, Some(mirrors))))
    }

    async fn changed(state: &ServerState, last: Option<&Vec<MirrorView>>) -> Vec<MirrorView> {
        loop {
            let mirrors = state.mirror_views();
            if last != Some(&mirrors) {
                return mirrors;
            }
            tokio::time::sleep(Self::CHECK_EVERY).await;
        }
    }
}
