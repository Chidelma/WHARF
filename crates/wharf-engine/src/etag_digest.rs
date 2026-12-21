pub struct EtagDigest;

impl EtagDigest {
    const QUOTE: char = '"';
    const MD5_HEX_LENGTH: usize = 32;

    pub fn md5_hex(etag: &str) -> Option<String> {
        let text = etag.trim_matches(Self::QUOTE);
        Self::plain_md5(text).then(|| text.to_lowercase())
    }

    fn plain_md5(text: &str) -> bool {
        text.len() == Self::MD5_HEX_LENGTH && text.chars().all(|letter| letter.is_ascii_hexdigit())
    }
}
