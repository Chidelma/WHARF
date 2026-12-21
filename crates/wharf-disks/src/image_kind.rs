#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    Plain,
    Locked,
    Split,
    Dmg,
    Sparse,
    Qcow,
    Vmdk,
    Vdi,
    Vhd,
    Vhdx,
}

impl ImageKind {
    pub const MARK_BYTES: usize = 512;
    const HEAD_MARKS: [(usize, &'static [u8], Self); 7] = [
        (0, b"encrcdsa", Self::Locked),
        (0, b"sprs", Self::Sparse),
        (0, b"QFI\xFB", Self::Qcow),
        (0, b"KDMV", Self::Vmdk),
        (0, b"# Disk DescriptorFile", Self::Split),
        (0x40, b"\x7F\x10\xDA\xBE", Self::Vdi),
        (0, b"vhdxfile", Self::Vhdx),
    ];
    const FOOT_MARKS: [(usize, &'static [u8], Self); 3] = [
        (0, b"koly", Self::Dmg),
        (0, b"conectix", Self::Vhd),
        (Self::MARK_BYTES - 8, b"cdsaencr", Self::Locked),
    ];

    pub fn of(head: &[u8], foot: &[u8]) -> Self {
        Self::marked(&Self::HEAD_MARKS, head)
            .or_else(|| Self::marked(&Self::FOOT_MARKS, foot))
            .unwrap_or(Self::Plain)
    }

    fn marked(marks: &[(usize, &'static [u8], Self)], bytes: &[u8]) -> Option<Self> {
        marks
            .iter()
            .find(|(at, mark, _)| bytes.get(*at..).is_some_and(|rest| rest.starts_with(mark)))
            .map(|(_, _, kind)| *kind)
    }
}
