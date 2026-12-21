use std::path::PathBuf;

use crate::MountEntry;

pub struct LinuxMounts;

impl LinuxMounts {
    const FIELD_COUNT: usize = 3;
    const ROOT_NAME: &'static str = "Computer";
    const MACHINE_SYSTEMS: [&'static str; 16] = [
        "ext2", "ext3", "ext4", "xfs", "btrfs", "bcachefs", "f2fs", "jfs", "zfs", "vfat", "exfat",
        "ntfs", "ntfs3", "fuseblk", "hfsplus", "apfs",
    ];
    const HIDDEN_PLACES: [&'static str; 3] = ["/boot", "/snap", "/var/lib"];
    const NETWORK_SYSTEMS: [&'static str; 9] = [
        "nfs",
        "nfs4",
        "cifs",
        "smb3",
        "smbfs",
        "afpfs",
        "davfs",
        "fuse.sshfs",
        "fuse.rclone",
    ];
    const ESCAPES: [(&'static str, &'static str); 4] = [
        ("\\040", " "),
        ("\\011", "\t"),
        ("\\012", "\n"),
        ("\\134", "\\"),
    ];

    pub fn parse(text: &str) -> Vec<MountEntry> {
        text.lines().filter_map(Self::entry_of).collect()
    }

    pub fn parse_machine(text: &str) -> Vec<MountEntry> {
        text.lines().filter_map(Self::machine_entry_of).collect()
    }

    #[cfg(target_os = "linux")]
    pub fn read() -> Vec<MountEntry> {
        Self::existing(Self::parse(&Self::table()))
    }

    #[cfg(target_os = "linux")]
    pub fn read_machine() -> Vec<MountEntry> {
        Self::existing(Self::parse_machine(&Self::table()))
    }

    #[cfg(target_os = "linux")]
    fn table() -> String {
        std::fs::read_to_string("/proc/self/mounts").unwrap_or_default()
    }

    #[cfg(target_os = "linux")]
    fn existing(entries: Vec<MountEntry>) -> Vec<MountEntry> {
        entries
            .into_iter()
            .filter(|entry| entry.path.is_dir())
            .collect()
    }

    fn machine_entry_of(line: &str) -> Option<MountEntry> {
        let fields: Vec<&str> = line.split_whitespace().take(Self::FIELD_COUNT).collect();
        let [_, path, system] = fields.as_slice() else {
            return None;
        };
        let path = PathBuf::from(Self::unescape(path));
        Self::is_machine_disk(system, &path).then(|| Self::machine_entry(path))
    }

    fn is_machine_disk(system: &str, path: &std::path::Path) -> bool {
        let hidden = Self::HIDDEN_PLACES
            .iter()
            .any(|place| path.starts_with(place));
        Self::MACHINE_SYSTEMS.contains(&system) && !hidden
    }

    fn machine_entry(path: PathBuf) -> MountEntry {
        let name = path.file_name().map_or_else(
            || String::from(Self::ROOT_NAME),
            |name| name.to_string_lossy().into_owned(),
        );
        MountEntry { name, path }
    }

    fn entry_of(line: &str) -> Option<MountEntry> {
        let fields: Vec<&str> = line.split_whitespace().take(Self::FIELD_COUNT).collect();
        let [_, path, system] = fields.as_slice() else {
            return None;
        };
        Self::NETWORK_SYSTEMS
            .contains(system)
            .then(|| MountEntry::at(PathBuf::from(Self::unescape(path))))
    }

    fn unescape(path: &str) -> String {
        Self::ESCAPES
            .iter()
            .fold(path.to_string(), |text, (code, plain)| {
                text.replace(code, plain)
            })
    }
}
