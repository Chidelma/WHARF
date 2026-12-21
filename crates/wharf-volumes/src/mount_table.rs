use crate::MountEntry;

pub struct MountTable;

impl MountTable {
    #[cfg(target_os = "macos")]
    pub fn read() -> Vec<MountEntry> {
        crate::MacMounts::read()
    }

    #[cfg(target_os = "linux")]
    pub fn read() -> Vec<MountEntry> {
        crate::LinuxMounts::read()
    }

    #[cfg(windows)]
    pub fn read() -> Vec<MountEntry> {
        crate::WindowsMounts::read()
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    pub fn read() -> Vec<MountEntry> {
        Vec::new()
    }

    #[cfg(target_os = "macos")]
    pub fn read_machine() -> Vec<MountEntry> {
        crate::MacMounts::read_machine()
    }

    #[cfg(target_os = "linux")]
    pub fn read_machine() -> Vec<MountEntry> {
        crate::LinuxMounts::read_machine()
    }

    #[cfg(windows)]
    pub fn read_machine() -> Vec<MountEntry> {
        crate::WindowsMounts::read_machine()
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    pub fn read_machine() -> Vec<MountEntry> {
        Vec::new()
    }
}
