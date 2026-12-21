use std::collections::BTreeSet;

use wharf_core::RelativePath;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgnoreRules {
    names: BTreeSet<String>,
    prefixes: Vec<String>,
    suffixes: Vec<String>,
}

impl IgnoreRules {
    const DEFAULT_NAMES: [&'static str; 24] = [
        ".git",
        ".hg",
        ".svn",
        "node_modules",
        "__pycache__",
        ".venv",
        ".gradle",
        ".tox",
        ".DS_Store",
        ".AppleDouble",
        ".Spotlight-V100",
        ".Trashes",
        ".fseventsd",
        ".TemporaryItems",
        ".DocumentRevisions-V100",
        "Thumbs.db",
        "desktop.ini",
        "$RECYCLE.BIN",
        "System Volume Information",
        ".Trash-1000",
        ".directory",
        "Icon\r",
        ".tmp.driveupload",
        ".tmp.drivedownload",
    ];
    const DEFAULT_PREFIXES: [&'static str; 3] = ["~$", ".~", "._"];
    const DEFAULT_SUFFIXES: [&'static str; 10] = [
        ".wharf-part",
        ".swp",
        ".crdownload",
        ".download",
        ".part",
        ".partial",
        ".tmp",
        ".temp",
        ".~tmp",
        ".opdownload",
    ];
    const TEMPORARY_NAME_LENGTH: usize = 8;

    pub fn empty() -> Self {
        Self {
            names: BTreeSet::new(),
            prefixes: Vec::new(),
            suffixes: Vec::new(),
        }
    }

    pub fn add_name(&mut self, name: &str) {
        self.names.insert(name.to_string());
    }

    pub fn add_prefix(&mut self, prefix: &str) {
        self.prefixes.push(prefix.to_string());
    }

    pub fn add_suffix(&mut self, suffix: &str) {
        self.suffixes.push(suffix.to_lowercase());
    }

    pub fn is_temporary_file_name(name: &str) -> bool {
        name.len() == Self::TEMPORARY_NAME_LENGTH
            && name.chars().all(|letter| letter.is_ascii_hexdigit())
            && name.chars().any(|letter| letter.is_ascii_alphabetic())
    }

    pub fn is_ignored(&self, name: &str) -> bool {
        self.matches(name)
    }

    pub fn is_ignored_path(&self, path: &RelativePath) -> bool {
        path.segments().any(|segment| self.matches(segment))
            || Self::is_temporary_file_name(path.file_name())
    }

    fn matches(&self, name: &str) -> bool {
        self.names.contains(name) || self.has_prefix(name) || self.has_suffix(name)
    }

    fn has_prefix(&self, name: &str) -> bool {
        self.prefixes
            .iter()
            .any(|prefix| name.starts_with(prefix.as_str()))
    }

    fn has_suffix(&self, name: &str) -> bool {
        let lower = name.to_lowercase();
        self.suffixes
            .iter()
            .any(|suffix| lower.ends_with(suffix.as_str()))
    }
}

impl Default for IgnoreRules {
    fn default() -> Self {
        Self {
            names: Self::DEFAULT_NAMES
                .iter()
                .map(|name| name.to_string())
                .collect(),
            prefixes: Self::DEFAULT_PREFIXES
                .iter()
                .map(|prefix| prefix.to_string())
                .collect(),
            suffixes: Self::DEFAULT_SUFFIXES
                .iter()
                .map(|suffix| suffix.to_string())
                .collect(),
        }
    }
}
