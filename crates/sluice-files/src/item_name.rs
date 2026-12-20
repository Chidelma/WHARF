use crate::FileError;

pub struct ItemName;

impl ItemName {
    const MOST_BYTES: usize = 255;
    const FORBIDDEN: [char; 3] = ['/', '\\', '\0'];
    const DRIVE_LETTER_MARK: char = ':';
    const RESERVED: [&'static str; 5] = ["", ".", "..", ".sluice-trash", ".sluice"];
    const DRIVE_ID: &'static str = ".sluice-drive";
    const WORK_ENDINGS: [&'static str; 2] = [".sluice-part", ".sluice-upload"];
    const SYSTEM: [&'static str; 8] = [
        ".fseventsd",
        ".Spotlight-V100",
        ".Trashes",
        ".TemporaryItems",
        ".DocumentRevisions-V100",
        ".DS_Store",
        "$RECYCLE.BIN",
        "System Volume Information",
    ];

    pub fn check(name: &str) -> Result<&str, FileError> {
        Self::fits(name).then_some(name).ok_or(FileError::BadName)
    }

    pub fn is_own(name: &str) -> bool {
        Self::RESERVED[3..].contains(&name) || name == Self::DRIVE_ID || Self::is_work(name)
    }

    pub fn is_work(name: &str) -> bool {
        Self::WORK_ENDINGS
            .iter()
            .any(|ending| name.ends_with(ending))
    }

    pub fn is_system(name: &str) -> bool {
        Self::SYSTEM.contains(&name)
    }

    pub fn is_hidden_from_apps(name: &str) -> bool {
        Self::is_own(name) || Self::is_system(name)
    }

    fn fits(name: &str) -> bool {
        name.len() <= Self::MOST_BYTES && Self::is_plain(name) && !Self::taken(name)
    }

    fn is_plain(name: &str) -> bool {
        !name.contains(Self::FORBIDDEN) && !Self::leads_away(name)
    }

    fn leads_away(name: &str) -> bool {
        cfg!(windows) && name.contains(Self::DRIVE_LETTER_MARK)
    }

    fn taken(name: &str) -> bool {
        Self::RESERVED.contains(&name) || name == Self::DRIVE_ID || Self::is_work(name)
    }
}
