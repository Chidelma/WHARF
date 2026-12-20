use std::fs::{self, File};
use std::io;
use std::path::Path;

use crate::{NoteShelf, ObjectRecord};

pub struct ObjectNotes {
    shelf: NoteShelf,
}

impl ObjectNotes {
    #[cfg(unix)]
    const NAME: &'static str = "user.sluice.s3";
    #[cfg(windows)]
    const STREAM: &'static str = ":sluice.s3";
    #[cfg(unix)]
    const MOST_BYTES: usize = 8192;
    #[cfg(target_os = "macos")]
    const NATIVE_KINDS: [&'static str; 2] = ["apfs", "hfs"];

    pub fn of(root: &Path) -> Self {
        let real = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        Self {
            shelf: NoteShelf::new(&real),
        }
    }

    pub fn read(&self, path: &Path) -> Option<ObjectRecord> {
        let metadata = fs::symlink_metadata(path).ok()?;
        Self::attached(path)
            .filter(|record| record.fits(&metadata))
            .or_else(|| {
                self.shelf
                    .read(path)
                    .filter(|record| record.fits(&metadata))
            })
    }

    pub fn write(&self, path: &Path, record: &ObjectRecord) -> io::Result<()> {
        self.write_ahead(path, path, record)
    }

    pub fn write_ahead(&self, part: &Path, target: &Path, record: &ObjectRecord) -> io::Result<()> {
        Self::attach(part, record).or_else(|_| self.shelf.write(target, record))
    }

    pub fn forget(&self, path: &Path) {
        self.shelf.forget(path);
    }

    fn attached(path: &Path) -> Option<ObjectRecord> {
        serde_json::from_slice(&Self::load(path)?).ok()
    }

    fn attach(path: &Path, record: &ObjectRecord) -> io::Result<()> {
        let modified = fs::metadata(path)?.modified()?;
        let bytes = serde_json::to_vec(record).map_err(io::Error::other)?;
        Self::store(path, &bytes)?;
        File::options()
            .write(true)
            .open(path)?
            .set_modified(modified)
    }

    #[cfg(target_os = "macos")]
    fn store(path: &Path, bytes: &[u8]) -> io::Result<()> {
        let (file, name) = Self::names(path)?;
        Self::check_native(&file)?;
        let options = libc::XATTR_NOFOLLOW;
        let result = unsafe {
            libc::setxattr(
                file.as_ptr(),
                name.as_ptr(),
                bytes.as_ptr().cast(),
                bytes.len(),
                0,
                options,
            )
        };
        Self::checked(result)
    }

    #[cfg(target_os = "macos")]
    fn check_native(file: &std::ffi::CStr) -> io::Result<()> {
        let mut status: libc::statfs = unsafe { std::mem::zeroed() };
        let result = unsafe { libc::statfs(file.as_ptr(), &mut status) };
        Self::checked(result)?;
        let kind = unsafe { std::ffi::CStr::from_ptr(status.f_fstypename.as_ptr()) };
        let native = Self::NATIVE_KINDS.contains(&kind.to_string_lossy().as_ref());
        native
            .then_some(())
            .ok_or_else(|| io::Error::from(io::ErrorKind::Unsupported))
    }

    #[cfg(target_os = "macos")]
    fn load(path: &Path) -> Option<Vec<u8>> {
        let (file, name) = Self::names(path).ok()?;
        let mut buffer = vec![0u8; Self::MOST_BYTES];
        let read = unsafe {
            libc::getxattr(
                file.as_ptr(),
                name.as_ptr(),
                buffer.as_mut_ptr().cast(),
                buffer.len(),
                0,
                libc::XATTR_NOFOLLOW,
            )
        };
        Self::filled(buffer, read)
    }

    #[cfg(target_os = "linux")]
    fn store(path: &Path, bytes: &[u8]) -> io::Result<()> {
        let (file, name) = Self::names(path)?;
        let result = unsafe {
            libc::lsetxattr(
                file.as_ptr(),
                name.as_ptr(),
                bytes.as_ptr().cast(),
                bytes.len(),
                0,
            )
        };
        Self::checked(result)
    }

    #[cfg(target_os = "linux")]
    fn load(path: &Path) -> Option<Vec<u8>> {
        let (file, name) = Self::names(path).ok()?;
        let mut buffer = vec![0u8; Self::MOST_BYTES];
        let read = unsafe {
            libc::lgetxattr(
                file.as_ptr(),
                name.as_ptr(),
                buffer.as_mut_ptr().cast(),
                buffer.len(),
            )
        };
        Self::filled(buffer, read)
    }

    #[cfg(unix)]
    fn names(path: &Path) -> io::Result<(std::ffi::CString, std::ffi::CString)> {
        use std::os::unix::ffi::OsStrExt;
        let file = std::ffi::CString::new(path.as_os_str().as_bytes())?;
        let name = std::ffi::CString::new(Self::NAME)?;
        Ok((file, name))
    }

    #[cfg(unix)]
    fn checked(result: libc::c_int) -> io::Result<()> {
        match result {
            0 => Ok(()),
            _ => Err(io::Error::last_os_error()),
        }
    }

    #[cfg(unix)]
    fn filled(mut buffer: Vec<u8>, read: libc::ssize_t) -> Option<Vec<u8>> {
        let length = usize::try_from(read).ok()?;
        buffer.truncate(length);
        Some(buffer)
    }

    #[cfg(windows)]
    fn store(path: &Path, bytes: &[u8]) -> io::Result<()> {
        fs::write(Self::stream_of(path), bytes)
    }

    #[cfg(windows)]
    fn load(path: &Path) -> Option<Vec<u8>> {
        fs::read(Self::stream_of(path)).ok()
    }

    #[cfg(windows)]
    fn stream_of(path: &Path) -> std::path::PathBuf {
        let mut text = path.as_os_str().to_os_string();
        text.push(Self::STREAM);
        std::path::PathBuf::from(text)
    }
}
