use std::io::Write;
use std::ops::Range;

use sluice_archives::{ArchiveError, ReadTree, TreeEntry};

use crate::NamedTree;

pub struct VolumesTree {
    volumes: Vec<NamedTree>,
}

impl VolumesTree {
    const SEPARATOR: char = '/';

    pub fn new(volumes: Vec<NamedTree>) -> Self {
        let mut named: Vec<NamedTree> = Vec::new();
        for volume in volumes {
            let name = Self::free_name(&named, &volume.name);
            named.push(NamedTree { name, ..volume });
        }
        Self { volumes: named }
    }

    fn free_name(taken: &[NamedTree], label: &str) -> String {
        let label = label.replace(Self::SEPARATOR, "-");
        let number = taken.len() + 1;
        let used = label.is_empty() || taken.iter().any(|volume| volume.name == label);
        match used {
            true => format!("{label} Volume {number}").trim().to_string(),
            false => label,
        }
    }

    fn volume<'a>(
        &mut self,
        path: &'a str,
    ) -> Result<(&mut Box<dyn ReadTree>, &'a str), ArchiveError> {
        let (name, inner) = path.split_once(Self::SEPARATOR).unwrap_or((path, ""));
        self.volumes
            .iter_mut()
            .find(|volume| volume.name == name)
            .map(|volume| (&mut volume.tree, inner))
            .ok_or(ArchiveError::NotFound)
    }

    fn folder(name: &str) -> TreeEntry {
        TreeEntry {
            name: name.to_string(),
            folder: true,
            size_bytes: 0,
            modified_seconds: None,
        }
    }

    fn find_in(&mut self, path: &str) -> Result<TreeEntry, ArchiveError> {
        let (tree, inner) = self.volume(path)?;
        match inner.is_empty() {
            true => Ok(Self::folder(path)),
            false => tree.find(inner),
        }
    }
}

impl ReadTree for VolumesTree {
    fn list(&mut self, folder: &str) -> Result<Vec<TreeEntry>, ArchiveError> {
        match folder.is_empty() {
            true => Ok(self
                .volumes
                .iter()
                .map(|volume| Self::folder(&volume.name))
                .collect()),
            false => {
                let (tree, inner) = self.volume(folder)?;
                tree.list(inner)
            }
        }
    }

    fn find(&mut self, path: &str) -> Result<TreeEntry, ArchiveError> {
        match path.is_empty() {
            true => Ok(Self::folder("")),
            false => self.find_in(path),
        }
    }

    fn copy(
        &mut self,
        path: &str,
        part: Range<u64>,
        out: &mut dyn Write,
    ) -> Result<(), ArchiveError> {
        let (tree, inner) = self.volume(path)?;
        tree.copy(inner, part, out)
    }
}
