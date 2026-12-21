pub struct FieldReader;

impl FieldReader {
    pub fn be_u16(bytes: &[u8], at: usize) -> u16 {
        u16::from_be_bytes(Self::field(bytes, at))
    }

    pub fn be_u32(bytes: &[u8], at: usize) -> u32 {
        u32::from_be_bytes(Self::field(bytes, at))
    }

    pub fn be_u64(bytes: &[u8], at: usize) -> u64 {
        u64::from_be_bytes(Self::field(bytes, at))
    }

    pub fn le_u16(bytes: &[u8], at: usize) -> u16 {
        u16::from_le_bytes(Self::field(bytes, at))
    }

    pub fn le_u32(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(Self::field(bytes, at))
    }

    pub fn le_u64(bytes: &[u8], at: usize) -> u64 {
        u64::from_le_bytes(Self::field(bytes, at))
    }

    fn field<const LENGTH: usize>(bytes: &[u8], at: usize) -> [u8; LENGTH] {
        bytes
            .get(at..at + LENGTH)
            .and_then(|field| field.try_into().ok())
            .unwrap_or([0; LENGTH])
    }
}
