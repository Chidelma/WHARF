use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use crate::VolumeSpace;

pub struct SpaceReader;

impl SpaceReader {
    pub fn start(path: &Path) -> Receiver<Option<VolumeSpace>> {
        let (sender, receiver) = mpsc::channel();
        let path: PathBuf = path.to_path_buf();
        thread::spawn(move || sender.send(Self::query(&path)));
        receiver
    }

    #[cfg(unix)]
    #[allow(clippy::unnecessary_cast, clippy::useless_conversion)]
    fn query(path: &Path) -> Option<VolumeSpace> {
        use std::os::unix::ffi::OsStrExt;
        let name = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
        let mut status: libc::statvfs = unsafe { std::mem::zeroed() };
        let result = unsafe { libc::statvfs(name.as_ptr(), &mut status) };
        let block = status.f_frsize as u64;
        let space = VolumeSpace {
            total_bytes: block * status.f_blocks as u64,
            free_bytes: block * status.f_bavail as u64,
        };
        (result == 0).then_some(space)
    }

    #[cfg(windows)]
    fn query(path: &Path) -> Option<VolumeSpace> {
        use std::os::windows::ffi::OsStrExt;
        let wide: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let mut free = 0u64;
        let mut total = 0u64;
        let result = unsafe {
            windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut free,
                &mut total,
                std::ptr::null_mut(),
            )
        };
        let space = VolumeSpace {
            total_bytes: total,
            free_bytes: free,
        };
        (result != 0).then_some(space)
    }
}
