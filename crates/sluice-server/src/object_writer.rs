use std::fs;
use std::path::{Path, PathBuf};

use sluice_files::DriveRoot;

use crate::{
    HashedFile, ObjectNotes, ObjectRecord, Placement, PutDetails, S3Error, S3Folders, S3Key,
};

pub struct ObjectWriter {
    file: HashedFile,
    target: PathBuf,
}

impl ObjectWriter {
    const WORK_ENDING: &'static str = ".sluice-upload";
    const COPY_BYTES: usize = 4 * 1024 * 1024;
    const FOLDER_TRIES: usize = 3;

    pub fn open(root: &DriveRoot, key: &S3Key) -> Result<Self, S3Error> {
        (1..Self::FOLDER_TRIES)
            .find_map(|_| Self::open_once(root, key).ok())
            .map_or_else(|| Self::open_once(root, key), Ok)
    }

    fn open_once(root: &DriveRoot, key: &S3Key) -> Result<Self, S3Error> {
        let folder = S3Folders::make(root.real(), &key.segments())?;
        let target = folder.join(&key.name);
        let part = folder.join(format!(
            ".{}{}",
            uuid::Uuid::new_v4().simple(),
            Self::WORK_ENDING
        ));
        Ok(Self {
            file: HashedFile::create(&part)?,
            target,
        })
    }

    pub fn write(&mut self, bytes: &[u8]) -> Result<(), S3Error> {
        self.file.write(bytes).map_err(S3Error::from)
    }

    pub fn written(&self) -> u64 {
        self.file.written()
    }

    pub fn cancel(self) {
        self.file.remove();
    }

    pub fn finish(self, root: &DriveRoot, details: &PutDetails) -> Result<ObjectRecord, S3Error> {
        let (part, digest) = self.file.close()?;
        let checked = details.check_digest(&digest);
        checked.inspect_err(|_| drop(fs::remove_file(&part)))?;
        let etag = format!("\"{}\"", hex::encode(digest));
        let placement = Placement {
            part,
            target: self.target,
            etag,
            meta: details.meta.clone(),
        };
        Self::place(root, placement)
    }

    pub fn copy_from(&mut self, source: &Path) -> Result<(), S3Error> {
        let mut input = fs::File::open(source)?;
        let mut buffer = vec![0u8; Self::COPY_BYTES];
        loop {
            let read = std::io::Read::read(&mut input, &mut buffer)?;
            if read == 0 {
                return Ok(());
            }
            self.write(&buffer[..read])?;
        }
    }

    pub fn place(root: &DriveRoot, placement: Placement) -> Result<ObjectRecord, S3Error> {
        let Placement {
            part,
            target,
            etag,
            meta,
        } = placement;
        let record = ObjectRecord::of(&fs::metadata(&part)?, etag, meta);
        let notes = ObjectNotes::of(root.real());
        let placed = Self::check_target(&target).and_then(|_| {
            notes.write_ahead(&part, &target, &record)?;
            Self::rename(&part, &target)
        });
        placed.inspect_err(|_| drop(fs::remove_file(&part)))?;
        Ok(notes.read(&target).unwrap_or(record))
    }

    fn rename(part: &Path, target: &Path) -> Result<(), S3Error> {
        fs::rename(part, target).map_err(S3Error::from)
    }

    fn check_target(target: &Path) -> Result<(), S3Error> {
        let taken = fs::symlink_metadata(target).is_ok_and(|metadata| !metadata.is_file());
        match taken {
            true => Err(S3Error::NameInUse(String::from(
                "A folder or link already has this key's name.",
            ))),
            false => Ok(()),
        }
    }
}

impl crate::ByteSink for ObjectWriter {
    fn put(&mut self, bytes: &[u8]) -> Result<(), S3Error> {
        self.write(bytes)
    }

    fn count(&self) -> u64 {
        self.written()
    }

    fn discard(self) {
        self.cancel();
    }
}
