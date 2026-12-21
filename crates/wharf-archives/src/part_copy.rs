use std::io::{self, Read, Write};
use std::ops::Range;

use crate::ArchiveError;

pub struct PartCopy;

impl PartCopy {
    pub fn run(
        source: &mut dyn Read,
        part: Range<u64>,
        out: &mut dyn Write,
    ) -> Result<(), ArchiveError> {
        io::copy(&mut source.take(part.start), &mut io::sink())?;
        let wanted = part.end.saturating_sub(part.start);
        let copied = io::copy(&mut source.take(wanted), out)?;
        Self::check(copied, wanted)
    }

    fn check(copied: u64, wanted: u64) -> Result<(), ArchiveError> {
        match copied == wanted {
            true => Ok(()),
            false => Err(ArchiveError::Unreadable(String::from(
                "the file inside ends too early",
            ))),
        }
    }
}
