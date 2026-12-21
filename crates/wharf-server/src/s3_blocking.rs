use crate::S3Error;

pub struct S3Blocking;

impl S3Blocking {
    pub async fn run<T, F>(work: F) -> Result<T, S3Error>
    where
        T: Send + 'static,
        F: FnOnce() -> Result<T, S3Error> + Send + 'static,
    {
        let joined = tokio::task::spawn_blocking(work).await;
        joined.map_err(|error| S3Error::InternalError(error.to_string()))?
    }
}
