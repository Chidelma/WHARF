use std::io::Write;
use std::ops::Range;

use crate::{ArchiveError, TreeEntry};

pub trait ReadTree: Send {
    fn list(&mut self, folder: &str) -> Result<Vec<TreeEntry>, ArchiveError>;

    fn find(&mut self, path: &str) -> Result<TreeEntry, ArchiveError>;

    fn copy(
        &mut self,
        path: &str,
        part: Range<u64>,
        out: &mut dyn Write,
    ) -> Result<(), ArchiveError>;
}
