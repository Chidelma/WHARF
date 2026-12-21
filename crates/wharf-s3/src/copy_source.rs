pub struct CopySource;

impl CopySource {
    const KEPT: &'static [u8] = b"-_.~/";
    const SEPARATOR: char = '/';

    pub fn text(bucket: &str, key: &str) -> String {
        format!("{bucket}{}{}", Self::SEPARATOR, Self::encode(key))
    }

    fn encode(key: &str) -> String {
        key.bytes().map(Self::encode_byte).collect()
    }

    fn encode_byte(byte: u8) -> String {
        if byte.is_ascii_alphanumeric() || Self::KEPT.contains(&byte) {
            return char::from(byte).to_string();
        }
        format!("%{byte:02X}")
    }
}
