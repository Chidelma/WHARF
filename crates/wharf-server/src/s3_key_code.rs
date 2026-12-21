pub struct S3KeyCode;

impl S3KeyCode {
    pub fn url(text: &str) -> String {
        text.bytes().map(Self::url_byte).collect()
    }

    pub fn token(key: &str) -> String {
        key.bytes().map(|byte| format!("{byte:02x}")).collect()
    }

    pub fn key_of_token(token: &str) -> Option<String> {
        let bytes: Option<Vec<u8>> = (0..token.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(token.get(index..index + 2)?, 16).ok())
            .collect();
        String::from_utf8(bytes?).ok()
    }

    fn url_byte(byte: u8) -> String {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                char::from(byte).to_string()
            }
            other => format!("%{other:02X}"),
        }
    }
}
