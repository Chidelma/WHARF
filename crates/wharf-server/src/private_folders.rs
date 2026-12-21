use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::VaultFolder;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrivateFolders {
    folders: Vec<PathBuf>,
}

impl PrivateFolders {
    pub fn of(drives: &[PathBuf]) -> Self {
        let mut folders: Vec<PathBuf> = drives
            .iter()
            .map(|drive| VaultFolder::on_drive(drive))
            .flat_map(Self::both_forms)
            .collect();
        folders.sort();
        folders.dedup();
        Self { folders }
    }

    pub fn covers(&self, root: &Path, path: &str) -> bool {
        let wanted = root.join(path);
        let real = Self::real_part(&wanted);
        self.holds_either(&wanted, &real)
    }

    pub fn hides(&self, entry: &Path) -> bool {
        self.folders
            .iter()
            .any(|folder| Self::same_names(entry, folder))
    }

    fn holds_either(&self, wanted: &Path, real: &Path) -> bool {
        [wanted, real].into_iter().any(|path| self.holds(path))
    }

    fn holds(&self, path: &Path) -> bool {
        self.folders
            .iter()
            .any(|folder| Self::starts_with(path, folder))
    }

    fn both_forms(folder: PathBuf) -> Vec<PathBuf> {
        let real = fs::canonicalize(&folder).ok();
        [folder].into_iter().chain(real).collect()
    }

    fn real_part(path: &Path) -> PathBuf {
        let found = path.ancestors().find_map(|known| {
            let real = fs::canonicalize(known).ok()?;
            Some((real, path.strip_prefix(known).ok()?.to_path_buf()))
        });
        found.map_or_else(|| path.to_path_buf(), |(real, rest)| real.join(rest))
    }

    fn starts_with(path: &Path, folder: &Path) -> bool {
        let (wanted, private) = (Self::names_of(path), Self::names_of(folder));
        wanted.len() >= private.len() && wanted[..private.len()] == private[..]
    }

    fn same_names(path: &Path, folder: &Path) -> bool {
        Self::names_of(path) == Self::names_of(folder)
    }

    fn names_of(path: &Path) -> Vec<String> {
        path.components()
            .filter(|part| !matches!(part, Component::CurDir))
            .map(|part| part.as_os_str().to_string_lossy().to_lowercase())
            .collect()
    }
}
