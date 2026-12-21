use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use md5::{Digest, Md5};

pub struct HashedFile {
    path: PathBuf,
    file: File,
    hasher: Md5,
    written: u64,
}

impl HashedFile {
    pub fn create(path: &Path) -> std::io::Result<Self> {
        Ok(Self {
            path: path.to_path_buf(),
            file: File::options().write(true).create_new(true).open(path)?,
            hasher: Md5::new(),
            written: 0,
        })
    }

    pub fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.file.write_all(bytes)?;
        self.hasher.update(bytes);
        self.written += bytes.len() as u64;
        Ok(())
    }

    pub fn written(&self) -> u64 {
        self.written
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn close(self) -> std::io::Result<(PathBuf, [u8; 16])> {
        self.file.sync_all()?;
        let digest: [u8; 16] = self.hasher.finalize().into();
        Ok((self.path, digest))
    }

    pub fn remove(self) {
        drop(self.file);
        let _ = std::fs::remove_file(&self.path);
    }
}

impl crate::ByteSink for HashedFile {
    fn put(&mut self, bytes: &[u8]) -> Result<(), crate::S3Error> {
        self.write(bytes).map_err(crate::S3Error::from)
    }

    fn count(&self) -> u64 {
        self.written()
    }

    fn discard(self) {
        self.remove();
    }
}
