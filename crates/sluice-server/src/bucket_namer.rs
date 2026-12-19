use crate::SharedDrive;

pub struct BucketNamer;

impl BucketNamer {
    const UNNAMED: &'static str = "drive";
    const SHORTEST: usize = 3;
    const LONGEST: usize = 56;
    const FILLER: &'static str = "0";
    const JOINER: &'static str = "-";
    const SECOND: usize = 2;

    pub fn free_name(drive: &str, taken: &[SharedDrive]) -> String {
        let plain = Self::plain_name(drive);
        let numbered = (Self::SECOND..).map(|number| format!("{plain}-{number}"));
        std::iter::once(plain.clone())
            .chain(numbered)
            .find(|name| Self::is_free(name, taken))
            .unwrap_or(plain)
    }

    fn plain_name(drive: &str) -> String {
        let words = Self::words_of(drive);
        let name = Self::or_unnamed(Self::shortened(&words));
        let missing = Self::SHORTEST.saturating_sub(name.len());
        name + &Self::FILLER.repeat(missing)
    }

    fn words_of(drive: &str) -> String {
        drive
            .to_lowercase()
            .split(|letter: char| !letter.is_ascii_alphanumeric())
            .filter(|word| !word.is_empty())
            .collect::<Vec<&str>>()
            .join(Self::JOINER)
    }

    fn shortened(words: &str) -> String {
        let start: String = words.chars().take(Self::LONGEST).collect();
        start.trim_end_matches(Self::JOINER).to_string()
    }

    fn or_unnamed(name: String) -> String {
        match name.is_empty() {
            true => Self::UNNAMED.to_string(),
            false => name,
        }
    }

    fn is_free(name: &str, taken: &[SharedDrive]) -> bool {
        !taken.iter().any(|drive| drive.bucket == name)
    }
}
