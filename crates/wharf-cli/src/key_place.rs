use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyPlace {
    Shown,
    NewFile(PathBuf),
    File(PathBuf),
    Folder(PathBuf),
}

impl KeyPlace {
    const ENDING: &'static str = "env";

    pub fn path_for(&self, app: &str) -> Option<PathBuf> {
        match self {
            Self::Shown => None,
            Self::NewFile(path) | Self::File(path) => Some(path.clone()),
            Self::Folder(folder) => Some(folder.join(app).with_extension(Self::ENDING)),
        }
    }

    pub fn may_replace(&self) -> bool {
        matches!(self, Self::File(_))
    }
}
