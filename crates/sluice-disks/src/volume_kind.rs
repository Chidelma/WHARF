use crate::DiskReader;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeKind {
    Apfs,
    Hfs,
    Ext,
    Ntfs,
    ExFat,
    Fat,
    Udf,
    Iso,
    Locked,
}

impl VolumeKind {
    const MARKS: [(u64, &'static [u8], Self); 15] = [
        (32, b"NXSB", Self::Apfs),
        (1024, b"H+", Self::Hfs),
        (1024, b"HX", Self::Hfs),
        (3, b"NTFS    ", Self::Ntfs),
        (3, b"EXFAT   ", Self::ExFat),
        (3, b"-FVE-FS-", Self::Locked),
        (0, b"LUKS\xBA\xBE", Self::Locked),
        (54, b"FAT1", Self::Fat),
        (82, b"FAT32", Self::Fat),
        (1080, b"\x53\xEF", Self::Ext),
        (34_817, b"NSR0", Self::Udf),
        (36_865, b"NSR0", Self::Udf),
        (38_913, b"NSR0", Self::Udf),
        (40_961, b"NSR0", Self::Udf),
        (32_769, b"CD001", Self::Iso),
    ];
    const LONGEST_MARK: usize = 8;

    pub fn of(reader: &DiskReader) -> Option<Self> {
        Self::MARKS
            .iter()
            .find(|(at, mark, _)| {
                reader
                    .start_bytes(*at, Self::LONGEST_MARK)
                    .starts_with(mark)
            })
            .map(|(_, _, kind)| *kind)
    }
}
