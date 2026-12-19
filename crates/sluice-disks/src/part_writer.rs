use std::io::{self, Write};
use std::ops::Range;

pub struct PartWriter<'a> {
    out: &'a mut dyn Write,
    part: Range<u64>,
    position: u64,
}

impl<'a> PartWriter<'a> {
    pub fn new(out: &'a mut dyn Write, part: Range<u64>) -> Self {
        Self {
            out,
            part,
            position: 0,
        }
    }
}

impl Write for PartWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let length = bytes.len() as u64;
        let first = self.part.start.saturating_sub(self.position).min(length);
        let last = self.part.end.saturating_sub(self.position).min(length);
        self.out
            .write_all(&bytes[first as usize..last.max(first) as usize])?;
        self.position += length;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}
