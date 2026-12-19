#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Packing {
    Deflate,
    Zlib,
    Bzip2,
    Lzfse,
    Xz,
    Zstd,
}
