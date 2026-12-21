use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

use sha2::{Digest, Sha256};

use crate::{
    ClashRule, DriveRoot, FileError, FreeName, ItemPath, TrashBin, UploadKey, UploadStart,
};

pub struct UploadFile {
    root: DriveRoot,
    target: ItemPath,
    part: PathBuf,
    start: UploadStart,
}

impl UploadFile {
    pub fn open(root: &DriveRoot, start: UploadStart) -> Result<Self, FileError> {
        UploadKey::check_hash(&start.sha256)?;
        let target = root.new_item(&start.path, &start.name)?;
        let part = target
            .parent
            .join(format!(".{}.wharf-upload", UploadKey::of(&start)));
        Ok(Self {
            root: root.clone(),
            target,
            part,
            start,
        })
    }

    pub fn offset(&self) -> u64 {
        fs::metadata(&self.part).map(|data| data.len()).unwrap_or(0)
    }

    pub fn size(&self) -> u64 {
        self.start.size
    }

    pub fn clashes(&self) -> bool {
        self.target.full().symlink_metadata().is_ok()
    }

    pub fn append(&self, offset: u64, bytes: &[u8]) -> Result<u64, FileError> {
        let current = self.offset();
        let fresh = Self::fresh_part(current, offset, bytes)?;
        self.fits(current, fresh.len() as u64)?;
        self.write(fresh)?;
        Ok(current + fresh.len() as u64)
    }

    pub fn finish(&self, rule: ClashRule, now: u64) -> Result<Option<String>, FileError> {
        self.complete()?;
        self.same_bytes()?;
        let name = self.place_name(rule, now)?;
        self.move_into_place(name)
    }

    pub fn cancel(&self) -> Result<(), FileError> {
        match fs::remove_file(&self.part) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }

    fn fresh_part(current: u64, offset: u64, bytes: &[u8]) -> Result<&[u8], FileError> {
        match offset.checked_add(bytes.len() as u64) {
            _ if offset > current => Err(FileError::WrongOffset { offset: current }),
            Some(end) if end > current => Ok(&bytes[(current - offset) as usize..]),
            _ => Ok(&[]),
        }
    }

    fn fits(&self, current: u64, length: u64) -> Result<(), FileError> {
        match current + length <= self.start.size {
            true => Ok(()),
            false => Err(FileError::TooLong),
        }
    }

    fn write(&self, bytes: &[u8]) -> Result<(), FileError> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.part)?;
        file.write_all(bytes)?;
        file.sync_data()?;
        Ok(())
    }

    fn complete(&self) -> Result<(), FileError> {
        self.write(&[])?;
        match self.offset() == self.start.size {
            true => Ok(()),
            false => Err(FileError::NotComplete),
        }
    }

    fn same_bytes(&self) -> Result<(), FileError> {
        let mut hash = Sha256::new();
        io::copy(&mut File::open(&self.part)?, &mut hash)?;
        match UploadKey::hex(&hash.finalize()) == self.start.sha256 {
            true => Ok(()),
            false => self.cancel().and(Err(FileError::WrongHash)),
        }
    }

    fn place_name(&self, rule: ClashRule, now: u64) -> Result<Option<String>, FileError> {
        match (self.clashes(), rule) {
            (false, _) => Ok(Some(self.start.name.clone())),
            (true, ClashRule::Ask) => Err(FileError::Clash {
                names: vec![self.start.name.clone()],
            }),
            (true, ClashRule::Skip) => Ok(None),
            (true, ClashRule::KeepBoth) => Ok(Some(FreeName::in_folder(
                &self.target.parent,
                &self.start.name,
            ))),
            (true, ClashRule::Replace) => self.trash_old(now),
        }
    }

    fn trash_old(&self, now: u64) -> Result<Option<String>, FileError> {
        TrashBin::open(&self.root).put(&self.target, now)?;
        Ok(Some(self.start.name.clone()))
    }

    fn move_into_place(&self, name: Option<String>) -> Result<Option<String>, FileError> {
        match name {
            Some(name) => self.renamed(name),
            None => self.cancel().map(|_| None),
        }
    }

    fn renamed(&self, name: String) -> Result<Option<String>, FileError> {
        fs::rename(&self.part, self.target.parent.join(&name))?;
        Ok(Some(name))
    }
}
