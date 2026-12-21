use crate::BrowseError;

pub struct BlockingWork;

impl BlockingWork {
    pub async fn run<T, F>(work: F) -> Result<T, BrowseError>
    where
        T: Send + 'static,
        F: FnOnce() -> Result<T, BrowseError> + Send + 'static,
    {
        let joined = tokio::task::spawn_blocking(work).await;
        joined.map_err(|error| BrowseError::Unreadable(error.to_string()))?
    }
}
