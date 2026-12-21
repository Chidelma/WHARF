use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriveSearch {
    Found(PathBuf),
    Unmarked(PathBuf),
    Missing,
}
