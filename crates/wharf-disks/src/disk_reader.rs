use std::io::{self, Read, Seek, SeekFrom};
use std::sync::{Arc, Mutex, PoisonError};

use crate::DiskImage;

#[derive(Clone)]
pub struct DiskReader {
    image: Arc<Mutex<Box<dyn DiskImage>>>,
    start: u64,
    length: u64,
    position: u64,
}

impl DiskReader {
    pub fn new(image: Box<dyn DiskImage>) -> Self {
        let length = image.size();
        Self {
            image: Arc::new(Mutex::new(image)),
            start: 0,
            length,
            position: 0,
        }
    }

    pub fn length(&self) -> u64 {
        self.length
    }

    pub fn window(&self, start: u64, length: u64) -> Self {
        let start = start.min(self.length);
        Self {
            image: Arc::clone(&self.image),
            start: self.start + start,
            length: length.min(self.length - start),
            position: 0,
        }
    }

    pub fn start_bytes(&self, offset: u64, length: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut window = self.window(offset, length as u64);
        let read = window.read_to_end(&mut bytes);
        read.map(|_| bytes).unwrap_or_default()
    }
}

impl Read for DiskReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let rest = self.length.saturating_sub(self.position);
        let count = usize::try_from(rest).unwrap_or(usize::MAX).min(out.len());
        let mut image = self.image.lock().unwrap_or_else(PoisonError::into_inner);
        let done = match count {
            0 => 0,
            _ => image.read_at(self.start + self.position, &mut out[..count])?,
        };
        self.position += done as u64;
        Ok(done)
    }
}

impl Seek for DiskReader {
    fn seek(&mut self, target: SeekFrom) -> io::Result<u64> {
        let position = match target {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::End(change) => self.length.checked_add_signed(change),
            SeekFrom::Current(change) => self.position.checked_add_signed(change),
        };
        self.position = position.ok_or(io::Error::from(io::ErrorKind::InvalidInput))?;
        Ok(self.position)
    }
}
