#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpaceLimits {
    pub file_bytes: Option<u64>,
    pub space_bytes: Option<u64>,
}
