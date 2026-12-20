use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};

use sluice_core::AtomicFile;

use crate::{DriveRoot, FileError, FreeName, ItemName, ItemPath, Relocation, TrashRecord};

pub struct TrashBin {
    root: DriveRoot,
    folder: PathBuf,
}

impl TrashBin {
    const FOLDER: &'static str = ".sluice-trash";
    const LIST: &'static str = "items.jsonl";
    const NEW_LINE: char = '\n';
    const SECONDS_A_DAY: u64 = 86_400;
    const ID_LENGTH: usize = 32;
    pub const KEEP_DAYS: u64 = 30;

    pub fn open(root: &DriveRoot) -> Self {
        Self {
            root: root.clone(),
            folder: root.real().join(Self::FOLDER),
        }
    }

    pub fn put(&self, item: &ItemPath, now: u64) -> Result<TrashRecord, FileError> {
        let _guard = Self::guard();
        fs::create_dir_all(&self.folder)?;
        let record = Self::record_of(item, now)?;
        Relocation::run(&item.full(), &self.folder.join(&record.id))?;
        self.append(&record)?;
        Ok(record)
    }

    pub fn list(&self) -> Vec<TrashRecord> {
        let text = fs::read_to_string(self.folder.join(Self::LIST)).unwrap_or_default();
        text.lines().filter_map(Self::parse).collect()
    }

    pub fn restore(&self, ids: &[String]) -> Result<Vec<String>, FileError> {
        let _guard = Self::guard();
        let (chosen, kept): (Vec<_>, Vec<_>) = self
            .list()
            .into_iter()
            .partition(|record| ids.contains(&record.id));
        let restored = chosen
            .iter()
            .map(|record| self.bring_back(record))
            .collect::<Result<Vec<_>, _>>()?;
        self.write(&kept)?;
        Ok(restored)
    }

    pub fn purge(&self, now: u64) -> Result<usize, FileError> {
        let _guard = Self::guard();
        let limit = now.saturating_sub(Self::KEEP_DAYS * Self::SECONDS_A_DAY);
        let (old, kept): (Vec<_>, Vec<_>) = self
            .list()
            .into_iter()
            .partition(|record| record.deleted_seconds < limit);
        old.iter()
            .try_for_each(|record| self.remove_stored(record))?;
        self.write_when(!old.is_empty(), &kept)?;
        Ok(old.len())
    }

    pub fn clear(&self) -> Result<usize, FileError> {
        let _guard = Self::guard();
        let records = self.list();
        records
            .iter()
            .try_for_each(|record| self.remove_stored(record))?;
        self.write_when(!records.is_empty(), &[])?;
        Ok(records.len())
    }

    fn guard() -> MutexGuard<'static, ()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        let lock = LOCK.get_or_init(Mutex::default);
        lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn record_of(item: &ItemPath, now: u64) -> Result<TrashRecord, FileError> {
        let metadata = fs::symlink_metadata(item.full())?;
        Ok(TrashRecord {
            id: uuid::Uuid::new_v4().simple().to_string(),
            path: item.relative.clone(),
            folder: metadata.is_dir(),
            size_bytes: metadata.len(),
            deleted_seconds: now,
        })
    }

    fn parse(line: &str) -> Option<TrashRecord> {
        serde_json::from_str(line).ok()
    }

    fn append(&self, record: &TrashRecord) -> Result<(), FileError> {
        let mut line =
            serde_json::to_string(record).map_err(|error| FileError::Io(error.to_string()))?;
        line.push(Self::NEW_LINE);
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.folder.join(Self::LIST))?;
        file.write_all(line.as_bytes())?;
        file.sync_all()?;
        Ok(())
    }

    fn write_when(&self, changed: bool, records: &[TrashRecord]) -> Result<(), FileError> {
        match changed {
            true => self.write(records),
            false => Ok(()),
        }
    }

    fn write(&self, records: &[TrashRecord]) -> Result<(), FileError> {
        let text: String = records.iter().filter_map(Self::line_of).collect();
        AtomicFile::write(&self.folder.join(Self::LIST), &text)?;
        Ok(())
    }

    fn line_of(record: &TrashRecord) -> Option<String> {
        serde_json::to_string(record).ok().map(|line| line + "\n")
    }

    fn bring_back(&self, record: &TrashRecord) -> Result<String, FileError> {
        let (folder, name) = record.path.rsplit_once('/').unwrap_or(("", &record.path));
        ItemName::check(name)?;
        Self::check_id(&record.id)?;
        let parent = self.parent_for(folder)?;
        let free = Self::free_in(&parent, name);
        Relocation::run(&self.folder.join(&record.id), &parent.join(&free))?;
        Ok(self.root.relative_of(&parent.join(free)))
    }

    fn check_id(id: &str) -> Result<(), FileError> {
        let fits =
            id.len() == Self::ID_LENGTH && id.chars().all(|letter| letter.is_ascii_hexdigit());
        fits.then_some(()).ok_or(FileError::BadPath)
    }

    fn parent_for(&self, folder: &str) -> Result<PathBuf, FileError> {
        let wanted = self.root.path_of(folder)?;
        fs::create_dir_all(&wanted)?;
        self.root.folder(folder)
    }

    fn free_in(parent: &Path, name: &str) -> String {
        match parent.join(name).symlink_metadata().is_ok() {
            true => FreeName::in_folder(parent, name),
            false => name.to_string(),
        }
    }

    fn remove_stored(&self, record: &TrashRecord) -> Result<(), FileError> {
        Self::check_id(&record.id)?;
        let stored = self.folder.join(&record.id);
        let removed = match record.folder {
            true => fs::remove_dir_all(&stored),
            false => fs::remove_file(&stored),
        };
        Self::gone_is_fine(removed)
    }

    fn gone_is_fine(result: std::io::Result<()>) -> Result<(), FileError> {
        match result {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }
}
