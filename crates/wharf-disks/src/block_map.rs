use std::io;

use crate::{DiskBlock, ImageFile};

pub trait BlockMap: Send {
    fn size(&self) -> u64;

    fn block(&mut self, file: &mut ImageFile, offset: u64) -> io::Result<DiskBlock>;
}
