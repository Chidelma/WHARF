#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilePart {
    pub number: i32,
    pub offset: u64,
    pub length: u64,
}
