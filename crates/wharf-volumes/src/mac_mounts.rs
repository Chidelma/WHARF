use std::ffi::CStr;
use std::fs;
use std::path::{Path, PathBuf};

use crate::MountEntry;

pub struct MacMounts;

impl MacMounts {
    const LOCAL_FLAG: u32 = 0x0000_1000;
    const HIDDEN_FLAG: u32 = 0x0010_0000;
    const VOLUMES_FOLDER: &'static str = "/Volumes";
    const ROOT: &'static str = "/";
    const ROOT_FALLBACK_NAME: &'static str = "Macintosh HD";

    pub fn read() -> Vec<MountEntry> {
        Self::mounts()
            .iter()
            .filter(|mount| mount.f_flags & (Self::LOCAL_FLAG | Self::HIDDEN_FLAG) == 0)
            .map(|mount| MountEntry::at(Self::path_of(mount)))
            .collect()
    }

    pub fn read_machine() -> Vec<MountEntry> {
        let root_name = Self::root_name();
        Self::mounts()
            .iter()
            .filter(|mount| Self::is_machine_disk(mount))
            .map(|mount| Self::machine_entry(&Self::path_of(mount), &root_name))
            .collect()
    }

    fn is_machine_disk(mount: &libc::statfs) -> bool {
        let shown = mount.f_flags & (Self::LOCAL_FLAG | Self::HIDDEN_FLAG) == Self::LOCAL_FLAG;
        shown && Self::is_browsable_place(&Self::path_of(mount))
    }

    fn is_browsable_place(path: &Path) -> bool {
        let in_volumes = path.parent() == Some(Path::new(Self::VOLUMES_FOLDER));
        [path == Path::new(Self::ROOT), in_volumes].contains(&true)
    }

    fn machine_entry(path: &Path, root_name: &str) -> MountEntry {
        let name = path.file_name().map_or_else(
            || root_name.to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        MountEntry {
            name,
            path: path.to_path_buf(),
        }
    }

    fn root_name() -> String {
        fs::read_dir(Self::VOLUMES_FOLDER)
            .into_iter()
            .flatten()
            .flatten()
            .find(|item| Self::points_to_root(&item.path()))
            .map_or_else(
                || String::from(Self::ROOT_FALLBACK_NAME),
                |item| item.file_name().to_string_lossy().into_owned(),
            )
    }

    fn points_to_root(path: &Path) -> bool {
        fs::read_link(path).is_ok_and(|target| target == Path::new(Self::ROOT))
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
