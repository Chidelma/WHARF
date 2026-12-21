use std::io::{self, Write};

use axum::body::Bytes;
use tokio::sync::mpsc::Sender;

pub struct ChannelWriter {
    sender: Sender<Bytes>,
}

impl ChannelWriter {
    pub fn new(sender: Sender<Bytes>) -> Self {
        Self { sender }
    }
}

impl Write for ChannelWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.sender
            .blocking_send(Bytes::copy_from_slice(buffer))
            .map_err(|_| io::Error::from(io::ErrorKind::BrokenPipe))?;
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
