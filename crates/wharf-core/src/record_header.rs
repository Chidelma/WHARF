use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordHeader {
    pub format: String,
    pub version: u32,
}

impl RecordHeader {
    const FORMAT: &'static str = "wharf-record";
    const VERSION: u32 = 1;

    pub fn current() -> Self {
        Self {
            format: Self::FORMAT.to_string(),
            version: Self::VERSION,
        }
    }
}
