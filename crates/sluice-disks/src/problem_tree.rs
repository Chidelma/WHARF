use std::io::Write;
use std::ops::Range;

use sluice_archives::{ArchiveError, ReadTree, TreeEntry};

use crate::NamedTree;

pub struct ProblemTree {
    problem: ArchiveError,
}

impl ProblemTree {
    const LOCKED: &'static str = "Locked volume";
    const DAMAGED: &'static str = "Unreadable volume";

    pub fn named(problem: ArchiveError) -> NamedTree {
        let name = [Self::DAMAGED, Self::LOCKED][usize::from(problem == ArchiveError::Locked)];
        NamedTree {
            name: name.to_string(),
            tree: Box::new(Self { problem }),
        }
    }
}

impl ReadTree for ProblemTree {
    fn list(&mut self, _folder: &str) -> Result<Vec<TreeEntry>, ArchiveError> {
        Err(self.problem.clone())
    }

    fn find(&mut self, _path: &str) -> Result<TreeEntry, ArchiveError> {
        Err(self.problem.clone())
    }

    fn copy(
        &mut self,
        _path: &str,
        _part: Range<u64>,
        _out: &mut dyn Write,
    ) -> Result<(), ArchiveError> {
        Err(self.problem.clone())
    }
}
