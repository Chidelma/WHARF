#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ArchiveError {
    #[error("this item is not inside this file")]
    NotFound,
    #[error("this is not a folder")]
    NotAFolder,
    #[error("this is not a file")]
    NotAFile,
    #[error("this file is locked with a password")]
    Locked,
    #[error("there are too many items to show")]
    TooMany,
    #[error("this file cannot be opened: {0}")]
    Unreadable(String),
}

impl From<std::io::Error> for ArchiveError {
    fn from(error: std::io::Error) -> Self {
        Self::Unreadable(error.to_string())
    }
}

impl From<zip::result::ZipError> for ArchiveError {
    fn from(error: zip::result::ZipError) -> Self {
        Self::Unreadable(error.to_string())
    }
}

impl From<sevenz_rust2::Error> for ArchiveError {
    fn from(error: sevenz_rust2::Error) -> Self {
        match error {
            sevenz_rust2::Error::PasswordRequired => Self::Locked,
            other => Self::Unreadable(other.to_string()),
        }
    }
}
