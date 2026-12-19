use std::io;
use std::sync::Arc;

use crate::{DiskImage, RecentBlocks};

pub struct PagedImage<T> {
    inner: T,
    pages: RecentBlocks,
}

impl<T: DiskImage> PagedImage<T> {
    const PAGE_BYTES: u64 = 64 * 1024;
    const PAGES: usize = 128;

    pub fn new(inner: T) -> Self {
        Self {
            inner,
            pages: RecentBlocks::new(Self::PAGES),
        }
    }

    fn page(&mut self, number: u64) -> io::Result<Arc<Vec<u8>>> {
        match self.pages.find(number) {
            Some(page) => Ok(page),
            None => self.load(number),
        }
    }

    fn load(&mut self, number: u64) -> io::Result<Arc<Vec<u8>>> {
        let start = number * Self::PAGE_BYTES;
        let length = self.inner.size().saturating_sub(start);
        let bytes = self
            .inner
            .bytes(start, length.min(Self::PAGE_BYTES) as usize)?;
        Ok(self.pages.keep(number, bytes))
    }
}

impl<T: DiskImage> DiskImage for PagedImage<T> {
    fn size(&self) -> u64 {
        self.inner.size()
    }

    fn read_at(&mut self, offset: u64, out: &mut [u8]) -> io::Result<usize> {
        let page = self.page(offset / Self::PAGE_BYTES)?;
        let start = (offset % Self::PAGE_BYTES) as usize;
        let rest = page.get(start..).unwrap_or_default();
        let count = rest.len().min(out.len());
        out[..count].copy_from_slice(&rest[..count]);
        Ok(count)
    }
}
