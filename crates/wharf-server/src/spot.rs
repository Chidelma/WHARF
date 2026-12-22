use std::path::{Path, PathBuf};

use wharf_accounts::ShareLevel;
use wharf_files::{DriveRoot, ItemPath};

use crate::{BrowseError, CrossNames, DriveFolder, PrivateFolders};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spot {
    pub root: PathBuf,
    pub path: String,
    pub level: ShareLevel,
    pub counted: bool,
    pub private: PrivateFolders,
    base: String,
    label: String,
}

impl Spot {
    pub fn on_drive(root: PathBuf, path: &str) -> Self {
        Self {
            root,
            path: path.to_string(),
            level: ShareLevel::Edit,
            counted: false,
            private: PrivateFolders::default(),
            base: String::new(),
            label: String::new(),
        }
    }

    pub fn in_vault(root: PathBuf, path: &str) -> Self {
        Self {
            counted: true,
            ..Self::on_drive(root, path)
        }
    }

    pub fn in_share(root: PathBuf, base: &str, label: &str, rest: &str) -> Self {
        Self {
            base: base.to_string(),
            label: label.to_string(),
            ..Self::in_vault(root, &CrossNames::join(base, rest))
        }
    }

    pub fn with_level(self, level: ShareLevel) -> Self {
        Self { level, ..self }
    }

    pub fn keeping_private(self, private: PrivateFolders) -> Self {
        Self { private, ..self }
    }

    pub fn full(&self) -> PathBuf {
        self.root.join(&self.path)
    }

    pub fn shown(&self, path: &str) -> String {
        let rest = path.strip_prefix(&self.base).unwrap_or(path);
        CrossNames::join(&self.label, rest.trim_start_matches('/'))
    }

    pub fn is_shared(&self) -> bool {
        !self.base.is_empty()
    }

    pub fn is_item(&self, item: &ItemPath) -> bool {
        let root = DriveRoot::open(&self.root);
        self.path == item.relative && root.is_ok_and(|root| root.real() == item.root)
    }

    pub fn check_new(&self, name: &str) -> Result<(), BrowseError> {
        match self
            .private
            .covers(&self.root, &CrossNames::join(&self.path, name))
        {
            true => Err(BrowseError::NotFound),
            false => Ok(()),
        }
    }

    pub fn is_top(&self) -> bool {
        self.is_shared() && self.path == self.base
    }

    pub fn folder_of(&self) -> (Self, String) {
        let (folder, name) = self.path.rsplit_once('/').unwrap_or(("", &self.path));
        let spot = Self {
            path: folder.to_string(),
            ..self.clone()
        };
        (spot, name.to_string())
    }

    pub fn checked(self) -> Result<Self, BrowseError> {
        let limit = DriveFolder::item(&self.root, &self.base)?;
        let real = self.nearest_real().unwrap_or_default();
        real.starts_with(&limit)
            .then_some(self)
            .ok_or(BrowseError::OutsideDrive)
    }

    fn nearest_real(&self) -> Option<PathBuf> {
        Path::new(&self.path)
            .ancestors()
            .find_map(|path| DriveFolder::item(&self.root, path.to_str()?).ok())
    }
}
