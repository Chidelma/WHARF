use std::io;

#[derive(Debug, thiserror::Error)]
pub enum FileError {
    #[error("this name is not allowed")]
    BadName,
    #[error("this path is not allowed")]
    BadPath,
    #[error("this path leads outside its drive")]
    OutsideDrive,
    #[error("this item does not exist")]
    NotFound,
    #[error("the files in a disk image are read-only")]
    InDiskImage,
    #[error("this is not a folder")]
    NotAFolder,
    #[error("an item with this name is already there")]
    Clash { names: Vec<String> },
    #[error("a folder cannot go inside itself")]
    IntoItself,
    #[error("this would replace the folder that the item is in")]
    HoldsItem,
    #[error("the action was cancelled")]
    Cancelled,
    #[error("the upload is at byte {offset}")]
    WrongOffset { offset: u64 },
    #[error("the upload is longer than the file")]
    TooLong,
    #[error("the upload is not complete")]
    NotComplete,
    #[error("the uploaded bytes do not match the file")]
    WrongHash,
    #[error("the drive answered: {0}")]
    Io(String),
}

impl From<io::Error> for FileError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => Self::NotFound,
            _ => Self::Io(error.to_string()),
        }
    }
}
