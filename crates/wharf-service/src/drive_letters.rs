use std::path::PathBuf;

#[derive(Debug, Default, Clone, Copy)]
pub struct DriveLetters;

impl DriveLetters {
    const FIRST_LETTER: u8 = b'A';
    const LETTER_COUNT: u8 = 26;
    #[cfg(windows)]
    const USABLE_KINDS: [u32; 3] = [
        windows_sys::Win32::System::WindowsProgramming::DRIVE_REMOVABLE,
        windows_sys::Win32::System::WindowsProgramming::DRIVE_FIXED,
        windows_sys::Win32::System::WindowsProgramming::DRIVE_REMOTE,
    ];

    pub fn in_mask(mask: u32) -> Vec<char> {
        (0..Self::LETTER_COUNT)
            .filter(|bit| Self::has_bit(mask, *bit))
            .map(|bit| char::from(Self::FIRST_LETTER + bit))
            .collect()
    }

    pub fn root(letter: char) -> PathBuf {
        PathBuf::from(format!("{letter}:\\"))
    }

    fn has_bit(mask: u32, bit: u8) -> bool {
        mask & (1 << bit) != 0
    }

    #[cfg(windows)]
    pub fn usable() -> Vec<PathBuf> {
        let mask = unsafe { windows_sys::Win32::Storage::FileSystem::GetLogicalDrives() };
        Self::in_mask(mask)
            .into_iter()
            .map(Self::root)
            .filter(|root| Self::is_usable(root))
            .collect()
    }

    #[cfg(windows)]
    pub fn is_usable(root: &std::path::Path) -> bool {
        let wide = Self::wide(root);
        let kind = unsafe { windows_sys::Win32::Storage::FileSystem::GetDriveTypeW(wide.as_ptr()) };
        Self::USABLE_KINDS.contains(&kind)
    }

    #[cfg(windows)]
    pub fn wide(path: &std::path::Path) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        path.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }
}
