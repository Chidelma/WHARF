use std::path::PathBuf;

use crate::PrivateFolders;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZipItem {
    pub path: PathBuf,
    pub name: String,
    pub private: PrivateFolders,
}
