use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
use windows_sys::Win32::System::WindowsProgramming::DRIVE_REMOTE;

use crate::MountEntry;

pub struct WindowsMounts;

impl WindowsMounts {
    const FIRST_LETTER: u8 = b'A';
    const LETTER_COUNT: u8 = 26;

    pub fn read() -> Vec<MountEntry> {
        let mask = unsafe { GetLogicalDrives() };
        (0..Self::LETTER_COUNT)
            .filter(|bit| Self::has_letter(mask, *bit))
            .map(|bit| char::from(Self::FIRST_LETTER + bit))
            .filter_map(Self::entry_of)
            .collect()
    }

    fn has_letter(mask: u32, bit: u8) -> bool {
        mask & (1 << bit) != 0
    }

    fn entry_of(letter: char) -> Option<MountEntry> {
        let path = PathBuf::from(format!("{letter}:\\"));
        let kind = unsafe { GetDriveTypeW(Self::wide(&path).as_ptr()) };
        (kind == DRIVE_REMOTE).then(|| MountEntry {
            name: format!("Network Drive ({letter}:)"),
            path,
        })
    }

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }
}
