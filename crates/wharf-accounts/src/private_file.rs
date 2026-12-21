use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Result, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

pub struct PrivateFile;

impl PrivateFile {
    const WORK_ENDING: &'static str = "new";
    #[cfg(unix)]
    const OWNER_ONLY: u32 = 0o600;

    pub fn load<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
        match fs::read(path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(T::default()),
            Err(error) => Err(error),
        }
    }

    pub fn save<T: Serialize>(path: &Path, book: &T) -> Result<()> {
        Self::write(path, &serde_json::to_vec_pretty(book)?)
    }

    pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
        let work = Self::work_path(path);
        fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
        let mut file = Self::private(&work)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&work, path)
    }

    fn work_path(path: &Path) -> PathBuf {
        path.with_extension(Self::WORK_ENDING)
    }

    #[cfg(unix)]
    fn private(path: &Path) -> Result<File> {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(Self::OWNER_ONLY)
            .open(path)?;
        file.set_permissions(fs::Permissions::from_mode(Self::OWNER_ONLY))?;
        Ok(file)
    }

    #[cfg(not(unix))]
    fn private(path: &Path) -> Result<File> {
        OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
    }
}
