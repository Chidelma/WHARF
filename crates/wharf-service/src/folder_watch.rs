use std::path::Path;

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use tokio::sync::mpsc::UnboundedSender;

pub struct FolderWatch {
    _watcher: RecommendedWatcher,
}

impl FolderWatch {
    const PART_SUFFIX: &'static str = ".wharf-part";

    pub fn start(folder: &Path, changes: UnboundedSender<()>) -> notify::Result<Self> {
        let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
            Self::forward(&changes, event);
        })?;
        watcher.watch(folder, RecursiveMode::Recursive)?;
        Ok(Self { _watcher: watcher })
    }

    fn forward(changes: &UnboundedSender<()>, event: notify::Result<Event>) {
        let matters = event.map(|event| Self::matters(&event)).unwrap_or(true);
        Self::send_when(matters, changes);
    }

    fn send_when(matters: bool, changes: &UnboundedSender<()>) {
        if matters {
            changes.send(()).ok();
        }
    }

    fn matters(event: &Event) -> bool {
        !event.kind.is_access()
            && (event.paths.is_empty() || event.paths.iter().any(|path| Self::is_user_file(path)))
    }

    fn is_user_file(path: &Path) -> bool {
        !path.to_string_lossy().ends_with(Self::PART_SUFFIX)
    }
}
