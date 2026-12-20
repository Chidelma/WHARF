use crate::S3Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayloadKind {
    Hash(String),
    Unsigned,
    SignedChunks,
}

impl PayloadKind {
    const HASH_LETTERS: usize = 64;

    pub fn parse(text: &str) -> Result<Self, S3Error> {
        match text {
            "UNSIGNED-PAYLOAD" | "STREAMING-UNSIGNED-PAYLOAD-TRAILER" => Ok(Self::Unsigned),
            "STREAMING-AWS4-HMAC-SHA256-PAYLOAD" | "STREAMING-AWS4-HMAC-SHA256-PAYLOAD-TRAILER" => {
                Ok(Self::SignedChunks)
            }
            hash if Self::is_hash(hash) => Ok(Self::Hash(hash.to_ascii_lowercase())),
            _ => Err(S3Error::InvalidArgument(String::from(
                "x-amz-content-sha256 must be UNSIGNED-PAYLOAD, a known STREAMING value or a SHA-256 hash.",
            ))),
        }
    }

    pub fn has_signed_chunks(&self) -> bool {
        *self == Self::SignedChunks
    }

    pub fn hash(&self) -> Option<String> {
        match self {
            Self::Hash(hash) => Some(hash.clone()),
            _ => None,
        }
    }

    fn is_hash(text: &str) -> bool {
        text.len() == Self::HASH_LETTERS && text.bytes().all(|byte| byte.is_ascii_hexdigit())
    }
}
