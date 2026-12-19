use std::io::{Read, Seek, SeekFrom, Write};
use std::ops::Range;

use sluice_archives::{ArchiveError, PartCopy};

pub struct SeekCopy;

impl SeekCopy {
    pub fn run(
        mut source: impl Read + Seek,
        part: Range<u64>,
        out: &mut dyn Write,
    ) -> Result<(), ArchiveError> {
        source.seek(SeekFrom::Start(part.start))?;
        PartCopy::run(&mut source, 0..part.end.saturating_sub(part.start), out)
    }
}
