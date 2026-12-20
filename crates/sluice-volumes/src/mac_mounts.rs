use std::ffi::CStr;
use std::path::PathBuf;

use crate::MountEntry;

pub struct MacMounts;

impl MacMounts {
    const LOCAL_FLAG: u32 = 0x0000_1000;
    const HIDDEN_FLAG: u32 = 0x0010_0000;

    pub fn read() -> Vec<MountEntry> {
        Self::mounts()
            .iter()
            .filter(|mount| mount.f_flags & (Self::LOCAL_FLAG | Self::HIDDEN_FLAG) == 0)
            .map(|mount| MountEntry::at(Self::path_of(mount)))
            .collect()
    }

    fn mounts() -> Vec<libc::statfs> {
        let count = unsafe { libc::getfsstat(std::ptr::null_mut(), 0, libc::MNT_NOWAIT) };
        let capacity = usize::try_from(count).unwrap_or_default();
        let mut mounts: Vec<libc::statfs> = vec![unsafe { std::mem::zeroed() }; capacity];
        let bytes =
            i32::try_from(capacity * std::mem::size_of::<libc::statfs>()).unwrap_or_default();
        let filled = unsafe { libc::getfsstat(mounts.as_mut_ptr(), bytes, libc::MNT_NOWAIT) };
        mounts.truncate(usize::try_from(filled).unwrap_or_default());
        mounts
    }

    fn path_of(mount: &libc::statfs) -> PathBuf {
        let text = unsafe { CStr::from_ptr(mount.f_mntonname.as_ptr()) };
        PathBuf::from(text.to_string_lossy().into_owned())
    }
}
