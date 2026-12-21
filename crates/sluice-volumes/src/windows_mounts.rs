use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
use windows_sys::Win32::System::WindowsProgramming::{DRIVE_FIXED, DRIVE_REMOTE, DRIVE_REMOVABLE};

use crate::MountEntry;

pub struct WindowsMounts;

impl WindowsMounts {
    const FIRST_LETTER: u8 = b'A';
    const LETTER_COUNT: u8 = 26;
    const LOCAL_NAME: &'static str = "Local Disk";
    const REMOVABLE_NAME: &'static str = "USB Drive";

    pub fn read() -> Vec<MountEntry> {
        Self::letters().filter_map(Self::entry_of).collect()
    }

    pub fn read_machine() -> Vec<MountEntry> {
        Self::letters().filter_map(Self::machine_entry_of).collect()
    }

    fn letters() -> impl Iterator<Item = char> {
        let mask = unsafe { GetLogicalDrives() };
        (0..Self::LETTER_COUNT)
            .filter(move |bit| Self::has_letter(mask, *bit))
            .map(|bit| char::from(Self::FIRST_LETTER + bit))
    }

    fn machine_entry_of(letter: char) -> Option<MountEntry> {
        let path = PathBuf::from(format!("{letter}:\\"));
        let kind = unsafe { GetDriveTypeW(Self::wide(&path).as_ptr()) };
        Self::machine_name(kind).map(|name| MountEntry {
            name: format!("{name} ({letter}:)"),
            path,
        })
    }

    fn machine_name(kind: u32) -> Option<&'static str> {
        match kind {
            DRIVE_FIXED => Some(Self::LOCAL_NAME),
            DRIVE_REMOVABLE => Some(Self::REMOVABLE_NAME),
            _ => None,
        }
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
