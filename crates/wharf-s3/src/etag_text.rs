pub struct EtagText;

impl EtagText {
    const QUOTE: char = '"';

    pub fn quoted(text: &str) -> String {
        let bare = text.trim().trim_matches(Self::QUOTE);
        Self::wrap(bare)
    }

    fn wrap(bare: &str) -> String {
        match bare.is_empty() {
            true => String::new(),
            false => format!("{quote}{bare}{quote}", quote = Self::QUOTE),
        }
    }
}
