use crate::S3Error;

pub trait ByteSink: Send + 'static {
    fn put(&mut self, bytes: &[u8]) -> Result<(), S3Error>;

    fn count(&self) -> u64;

    fn discard(self);
}
