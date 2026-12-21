use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub struct AtomicFile;

impl AtomicFile {
    const TEMPORARY_SUFFIX: &'static str = ".tmp";

    pub fn write(path: &Path, text: &str) -> io::Result<()> {
        let temporary = Self::temporary_path(path);
        fs::create_dir_all(path.parent().unwrap_or(Path::new("")))?;
        Self::write_and_flush(&temporary, text)?;
        fs::rename(&temporary, path)
    }

    fn temporary_path(path: &Path) -> PathBuf {
        let mut name = path.as_os_str().to_owned();
        name.push(Self::TEMPORARY_SUFFIX);
        PathBuf::from(name)
    }

    fn write_and_flush(path: &Path, text: &str) -> io::Result<()> {
        let mut file = File::create(path)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()
    }
}
