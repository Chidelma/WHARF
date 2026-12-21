use std::path::Path;

pub struct FreeName;

impl FreeName {
    const FIRST_NUMBER: u32 = 2;
    const DOT: char = '.';

    pub fn in_folder(folder: &Path, name: &str) -> String {
        Self::candidates(name)
            .find(|candidate| !Self::taken(folder, candidate))
            .unwrap_or_else(|| name.to_string())
    }

    pub fn candidates(name: &str) -> impl Iterator<Item = String> + '_ {
        let (stem, extension) = Self::parts(name);
        (Self::FIRST_NUMBER..).map(move |number| format!("{stem} {number}{extension}"))
    }

    fn taken(folder: &Path, name: &str) -> bool {
        folder.join(name).symlink_metadata().is_ok()
    }

    fn parts(name: &str) -> (&str, &str) {
        match name.rfind(Self::DOT) {
            Some(index) if index > 0 => name.split_at(index),
            _ => (name, ""),
        }
    }
}
