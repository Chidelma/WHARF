use crate::{ByteSink, S3Error};

#[derive(Debug, Default)]
pub struct EmptyBody {
    received: u64,
}

impl ByteSink for EmptyBody {
    fn put(&mut self, bytes: &[u8]) -> Result<(), S3Error> {
        self.received += bytes.len() as u64;
        Ok(())
    }

    fn count(&self) -> u64 {
        self.received
    }

    fn discard(self) {}
}
