use std::fs::DirEntry;

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemFlags;

impl SystemFlags {
    pub const HIDDEN: u32 = 0x2;
    pub const SYSTEM: u32 = 0x4;
    pub const FOLDER: u32 = 0x10;
    pub const DEVICE: u32 = 0x40;
    pub const TEMPORARY: u32 = 0x100;

    pub fn skips(flags: u32) -> bool {
        Self::has(flags, Self::DEVICE)
            || Self::has(flags, Self::TEMPORARY)
            || Self::system_file(flags)
            || Self::protected_folder(flags)
    }

    fn has(flags: u32, flag: u32) -> bool {
        flags & flag == flag
    }

    fn system_file(flags: u32) -> bool {
        Self::has(flags, Self::SYSTEM) && !Self::has(flags, Self::FOLDER)
    }

    fn protected_folder(flags: u32) -> bool {
        Self::has(flags, Self::SYSTEM | Self::HIDDEN | Self::FOLDER)
    }

    #[cfg(windows)]
    pub fn hidden_from_sync(entry: &DirEntry) -> bool {
        use std::os::windows::fs::MetadataExt;
        entry
            .metadata()
            .is_ok_and(|metadata| Self::skips(metadata.file_attributes()))
    }

    #[cfg(not(windows))]
    pub fn hidden_from_sync(_entry: &DirEntry) -> bool {
        false
    }
}
