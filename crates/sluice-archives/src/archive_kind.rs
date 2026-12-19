#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    Zip,
    SevenZip,
    Tar,
    TarGzip,
    TarBzip2,
    TarXz,
    TarZstd,
}

impl ArchiveKind {
    const ENDINGS: [(&'static str, Self); 11] = [
        (".zip", Self::Zip),
        (".7z", Self::SevenZip),
        (".tar", Self::Tar),
        (".tar.gz", Self::TarGzip),
        (".tgz", Self::TarGzip),
        (".tar.bz2", Self::TarBzip2),
        (".tbz2", Self::TarBzip2),
        (".tar.xz", Self::TarXz),
        (".txz", Self::TarXz),
        (".tar.zst", Self::TarZstd),
        (".tzst", Self::TarZstd),
    ];

    pub fn of(name: &str) -> Option<Self> {
        let lower = name.to_ascii_lowercase();
        Self::ENDINGS
            .iter()
            .find(|(ending, _)| lower.ends_with(ending))
            .map(|(_, kind)| *kind)
    }
}
