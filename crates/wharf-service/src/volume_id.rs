use std::path::Path;

use uuid::Uuid;

#[derive(Debug, Default, Clone, Copy)]
pub struct VolumeId;

impl VolumeId {
    const SEPARATOR: &'static str = " - ";
    const SPACE: char = ' ';
    const MOUNT_POINT_FIELD: usize = 4;
    const SOURCE_FIELD: usize = 1;
    const ESCAPES: [(&'static str, &'static str); 4] = [
        ("\\040", " "),
        ("\\011", "\t"),
        ("\\012", "\n"),
        ("\\134", "\\"),
    ];
    #[cfg(target_os = "linux")]
    const MOUNT_INFO: &'static str = "/proc/self/mountinfo";
    #[cfg(target_os = "linux")]
    const BY_UUID: &'static str = "/dev/disk/by-uuid";
    #[cfg(target_os = "macos")]
    const UUID_START: usize = 4;
    #[cfg(target_os = "macos")]
    const UUID_END: usize = 20;
    #[cfg(target_os = "macos")]
    const ANSWER_SIZE: usize = 32;

    pub fn uuid_text(bytes: &[u8]) -> Option<String> {
        Uuid::from_slice(bytes)
            .ok()
            .filter(|uuid| !uuid.is_nil())
            .map(|uuid| uuid.hyphenated().to_string().to_uppercase())
    }

    pub fn mount_source(mount_info: &str, drive: &Path) -> Option<String> {
        mount_info
            .lines()
            .find_map(|line| Self::source_if_mounted_at(line, drive))
    }

    fn source_if_mounted_at(line: &str, drive: &Path) -> Option<String> {
        let (mount, filesystem) = line.split_once(Self::SEPARATOR)?;
        let mount_point = mount.split(Self::SPACE).nth(Self::MOUNT_POINT_FIELD)?;
        let source = filesystem.split(Self::SPACE).nth(Self::SOURCE_FIELD)?;
        (Path::new(&Self::unescape(mount_point)) == drive).then(|| source.to_string())
    }

    fn unescape(text: &str) -> String {
        Self::ESCAPES
            .iter()
            .fold(text.to_string(), |text, (code, plain)| {
                text.replace(code, plain)
            })
    }

    #[cfg(target_os = "linux")]
    pub fn of(drive: &Path) -> Option<String> {
        let mount_info = std::fs::read_to_string(Self::MOUNT_INFO).ok()?;
        let source = Self::mount_source(&mount_info, drive)?;
        Self::uuid_for(Path::new(&source))
    }

    #[cfg(target_os = "linux")]
    fn uuid_for(device: &Path) -> Option<String> {
        let device = std::fs::canonicalize(device).ok()?;
        std::fs::read_dir(Self::BY_UUID)
            .ok()?
            .flatten()
            .find(|entry| Self::points_to(&entry.path(), &device))
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
    }

    #[cfg(target_os = "linux")]
    fn points_to(link: &Path, device: &Path) -> bool {
        std::fs::canonicalize(link).is_ok_and(|target| target == device)
    }

    #[cfg(target_os = "macos")]
    pub fn of(drive: &Path) -> Option<String> {
        Self::volume_root(drive).and_then(Self::read_uuid)
    }

    #[cfg(target_os = "macos")]
    fn volume_root(drive: &Path) -> Option<&Path> {
        let parent = drive.parent().unwrap_or(drive);
        let root = parent == drive || Self::device(drive) != Self::device(parent);
        root.then_some(drive)
    }

    #[cfg(target_os = "macos")]
    fn device(path: &Path) -> Option<u64> {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(path).ok().map(|metadata| metadata.dev())
    }

    #[cfg(target_os = "macos")]
    fn read_uuid(drive: &Path) -> Option<String> {
        use std::os::unix::ffi::OsStrExt;
        let path = std::ffi::CString::new(drive.as_os_str().as_bytes()).ok()?;
        let mut request = Self::request();
        let mut answer = [0_u8; Self::ANSWER_SIZE];
        let done = unsafe {
            libc::getattrlist(
                path.as_ptr(),
                (&raw mut request).cast(),
                answer.as_mut_ptr().cast(),
                answer.len(),
                0,
            )
        };
        Self::answered_uuid(done, &answer)
    }

    #[cfg(target_os = "macos")]
    fn request() -> libc::attrlist {
        libc::attrlist {
            bitmapcount: libc::ATTR_BIT_MAP_COUNT,
            reserved: 0,
            commonattr: 0,
            volattr: libc::ATTR_VOL_INFO | libc::ATTR_VOL_UUID,
            dirattr: 0,
            fileattr: 0,
            forkattr: 0,
        }
    }

    #[cfg(target_os = "macos")]
    fn answered_uuid(done: libc::c_int, answer: &[u8]) -> Option<String> {
        if done != 0 {
            return None;
        }
        Self::uuid_text(&answer[Self::UUID_START..Self::UUID_END])
    }

    #[cfg(windows)]
    pub fn of(drive: &Path) -> Option<String> {
        use windows_sys::Win32::Storage::FileSystem::GetVolumeInformationW;
        let root = crate::DriveLetters::wide(drive);
        let mut serial = 0_u32;
        let done = unsafe {
            GetVolumeInformationW(
                root.as_ptr(),
                std::ptr::null_mut(),
                0,
                &mut serial,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
            )
        };
        Self::serial_text(done, serial)
    }

    #[cfg(windows)]
    fn serial_text(done: i32, serial: u32) -> Option<String> {
        if done == 0 {
            return None;
        }
        Some(format!("{serial:08X}"))
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    pub fn of(_drive: &Path) -> Option<String> {
        None
    }
}
