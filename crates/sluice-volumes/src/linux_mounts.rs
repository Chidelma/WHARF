use std::path::PathBuf;

use crate::MountEntry;

pub struct LinuxMounts;

impl LinuxMounts {
    const FIELD_COUNT: usize = 3;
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

    #[cfg(target_os = "linux")]
    pub fn read() -> Vec<MountEntry> {
        let text = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
        Self::parse(&text)
            .into_iter()
            .filter(|entry| entry.path.is_dir())
            .collect()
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
