use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileNumber {
    device: u64,
    number: u64,
}

impl FileNumber {
    #[cfg(unix)]
    pub fn of(path: &Path) -> Option<Self> {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(path).ok().map(|found| Self {
            device: found.dev(),
            number: found.ino(),
        })
    }

    #[cfg(not(unix))]
    pub fn of(_path: &Path) -> Option<Self> {
        None
    }
}
