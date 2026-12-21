use std::error::Error;
use std::io::{Read, Seek, SeekFrom};

use ext4_view::Ext4Read;

use crate::DiskReader;

pub struct ExtSource {
    reader: DiskReader,
}

impl ExtSource {
    pub fn new(reader: DiskReader) -> Self {
        Self { reader }
    }
}

impl Ext4Read for ExtSource {
    fn read(
        &mut self,
        start: u64,
        out: &mut [u8],
    ) -> Result<(), Box<dyn Error + Send + Sync + 'static>> {
        self.reader.seek(SeekFrom::Start(start))?;
        Ok(self.reader.read_exact(out)?)
    }
}
