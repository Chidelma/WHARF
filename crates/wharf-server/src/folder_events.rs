use std::convert::Infallible;
use std::path::Path;
use std::time::Duration;

use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::Stream;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use crate::{BrowseError, FolderChange};

pub struct FolderEvents;

type Allowed = Box<dyn Fn() -> bool + Send>;
type EventState = (UnboundedReceiver<()>, RecommendedWatcher, String, Allowed);

impl FolderEvents {
    const CHANGED: &'static str = "changed";
    const HEARTBEAT: &'static str = "heartbeat";
    const HEARTBEAT_EVERY: Duration = Duration::from_secs(15);

    pub fn stream(
        folder: &Path,
        path: &str,
        allowed: Allowed,
    ) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>> + use<>>, BrowseError> {
        let (sender, receiver) = mpsc::unbounded_channel();
        let watcher = Self::watcher(folder, sender)?;
        let state = (receiver, watcher, path.to_string(), allowed);
        let events = futures_util::stream::unfold(state, Self::next);
        let heartbeat = Event::default().event(Self::HEARTBEAT).data("");
        let keep_alive = KeepAlive::new()
            .interval(Self::HEARTBEAT_EVERY)
            .event(heartbeat);
        Ok(Sse::new(events).keep_alive(keep_alive))
    }

    async fn next(state: EventState) -> Option<(Result<Event, Infallible>, EventState)> {
        let (mut receiver, watcher, path, allowed) = state;
        let change = receiver.recv().await.filter(|()| allowed());
        change.map(|()| {
            (
                Ok(Self::event_for(&path)),
                (receiver, watcher, path, allowed),
            )
        })
    }

    fn event_for(path: &str) -> Event {
        let change = FolderChange {
            path: path.to_string(),
        };
        Event::default()
            .event(Self::CHANGED)
            .json_data(change)
            .unwrap_or_default()
    }

    fn watcher(
        folder: &Path,
        sender: UnboundedSender<()>,
    ) -> Result<RecommendedWatcher, BrowseError> {
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                Self::forward(&sender, event);
            })
            .map_err(Self::unwatchable)?;
        watcher
            .watch(folder, RecursiveMode::NonRecursive)
            .map_err(Self::unwatchable)?;
        Ok(watcher)
    }

    fn forward(sender: &UnboundedSender<()>, event: notify::Result<notify::Event>) {
        let matters = event.map(|event| !event.kind.is_access()).unwrap_or(true);
        matters.then(|| sender.send(()).ok());
    }

    fn unwatchable(error: notify::Error) -> BrowseError {
        BrowseError::Unreadable(error.to_string())
    }
}
