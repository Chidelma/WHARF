use std::io::{self, ErrorKind};

pub trait DiskImage: Send {
    fn size(&self) -> u64;

    fn read_at(&mut self, offset: u64, out: &mut [u8]) -> io::Result<usize>;

    fn bytes(&mut self, offset: u64, length: usize) -> io::Result<Vec<u8>> {
        let mut bytes = vec![0; length];
        let mut done = 0;
        while done < length {
            let count = self.read_at(offset + done as u64, &mut bytes[done..])?;
            done += (count > 0)
                .then_some(count)
                .ok_or(io::Error::from(ErrorKind::UnexpectedEof))?;
        }
        Ok(bytes)
    }
}
