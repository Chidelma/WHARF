#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferSizes {
    pub multipart_threshold: u64,
    pub part_size: u64,
}

impl TransferSizes {
    const MEBIBYTE: u64 = 1024 * 1024;
    const DEFAULT_THRESHOLD: u64 = 64 * Self::MEBIBYTE;
    const DEFAULT_PART_SIZE: u64 = 16 * Self::MEBIBYTE;
}

impl Default for TransferSizes {
    fn default() -> Self {
        Self {
            multipart_threshold: Self::DEFAULT_THRESHOLD,
            part_size: Self::DEFAULT_PART_SIZE,
        }
    }
}
