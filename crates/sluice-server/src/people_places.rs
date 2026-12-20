use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PeoplePlaces {
    pub vaults: Option<PathBuf>,
    pub shared: Option<PathBuf>,
}

impl PeoplePlaces {
    const VAULTS: &'static str = "Vaults";
    const SHARED: &'static str = "Shared";

    pub fn on_drive(root: &Path) -> Self {
        Self {
            vaults: Some(root.join(Self::VAULTS)),
            shared: Some(root.join(Self::SHARED)),
        }
    }
}
