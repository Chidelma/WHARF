use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use sluice_accounts::AccountError;
use sluice_archives::ArchiveError;
use sluice_files::FileError;

#[derive(Debug, thiserror::Error)]
pub enum BrowseError {
    #[error("this drive is not shared")]
    NotShared,
    #[error("the server is not connected to this network drive now")]
    NoSuchDrive,
    #[error("this path is not allowed")]
    BadPath,
    #[error("this folder leads outside its drive")]
    OutsideDrive,
    #[error("this folder does not exist")]
    NotFound,
    #[error("this is not a folder")]
    NotAFolder,
    #[error("the folder cannot be read: {0}")]
    Unreadable(String),
    #[error("this drive is shared for reading only")]
    ReadOnly,
    #[error("the files in an archive or a disk image are read-only")]
    InContainer,
    #[error("this name is not allowed")]
    BadName,
    #[error("an item with this name is already there")]
    Clash(Vec<String>),
    #[error("a folder cannot go inside itself")]
    IntoItself,
    #[error("this would replace the folder that the item is in")]
    HoldsItem,
    #[error("the action was cancelled")]
    Cancelled,
    #[error("this job does not exist")]
    NoSuchJob,
    #[error("{0}")]
    Unopened(String),
    #[error("this file is locked with a password")]
    Locked,
    #[error("this is not a file")]
    NotAFile,
    #[error("the upload is at byte {0}")]
    WrongOffset(u64),
    #[error("the upload is longer than the file")]
    TooLong,
    #[error("the upload is not complete")]
    NotComplete,
    #[error("the uploaded bytes do not match the file")]
    WrongHash,
    #[error("only an admin can do this")]
    NotLocal,
    #[error("sign in first")]
    SignInNeeded,
    #[error("new vaults cannot be made on this server yet, ask the person who runs it")]
    NoVaults,
    #[error(
        "this visit did not come with a name from the network. Open Sluice at the address that the person who runs the network gave you, and your vault is made by itself"
    )]
    JoinThroughNetwork,
    #[error(
        "a network drive is not connected to this server now, so no account can be made. Try again later"
    )]
    DriveAway,
    #[error("{0}")]
    NotYours(&'static str),
    #[error("you can only view this. Ask the person who shared it for the right to edit")]
    ViewOnly,
    #[error("this file has {size}. The largest file allowed here is {limit}")]
    TooLarge { size: String, limit: String },
    #[error(
        "there is not enough room: {used} of {limit} are used here. Delete what is not needed and empty the trash, then try again"
    )]
    NoRoom { used: String, limit: String },
    #[error("{0}")]
    Account(#[from] AccountError),
    #[error("{0}")]
    BadSetting(String),
    #[error("{0}")]
    Remote(String),
    #[error("{0}")]
    InUse(String),
    #[error(
        "the security group {0} keeps its files on this drive, so it cannot be opened for people. A drive is for people or for apps, not both"
    )]
    UsedByApps(String),
    #[error(
        "this drive is open for people, so an app cannot use it. A drive is for people or for apps, not both: choose another drive, or close this one for people first"
    )]
    OpenForPeople,
}

#[derive(Serialize)]
struct ErrorBody {
    message: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    clashes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<u64>,
}

impl BrowseError {
    fn status(&self) -> StatusCode {
        match self {
            Self::NotShared | Self::NoSuchDrive | Self::NotFound | Self::NoSuchJob => {
                StatusCode::NOT_FOUND
            }
            Self::BadPath
            | Self::NotAFolder
            | Self::NotAFile
            | Self::TooLong
            | Self::WrongHash
            | Self::BadName
            | Self::IntoItself
            | Self::HoldsItem
            | Self::BadSetting(_) => StatusCode::BAD_REQUEST,
            Self::Unopened(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::NotLocal | Self::JoinThroughNetwork | Self::NotYours(_) | Self::ViewOnly => {
                StatusCode::FORBIDDEN
            }
            Self::TooLarge { .. } => StatusCode::PAYLOAD_TOO_LARGE,
            Self::NoRoom { .. } => StatusCode::INSUFFICIENT_STORAGE,
            Self::SignInNeeded => StatusCode::UNAUTHORIZED,
            Self::NoVaults | Self::DriveAway => StatusCode::CONFLICT,
            Self::Account(error) => Self::account_status(error),
            Self::Remote(_) => StatusCode::BAD_GATEWAY,
            Self::OutsideDrive | Self::ReadOnly | Self::InContainer | Self::Locked => {
                StatusCode::FORBIDDEN
            }
            Self::InUse(_)
            | Self::UsedByApps(_)
            | Self::OpenForPeople
            | Self::Clash(_)
            | Self::Cancelled
            | Self::WrongOffset(_)
            | Self::NotComplete => StatusCode::CONFLICT,
            Self::Unreadable(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl BrowseError {
    fn account_status(error: &AccountError) -> StatusCode {
        match error {
            AccountError::BadName
            | AccountError::BadAppName
            | AccountError::BadNetworkName(_)
            | AccountError::BadPassword => StatusCode::BAD_REQUEST,
            AccountError::NameTaken
            | AccountError::AppFolderInUse(_)
            | AccountError::HasPassword(_)
            | AccountError::NoPassword => StatusCode::CONFLICT,
            AccountError::WrongPassword => StatusCode::FORBIDDEN,
            AccountError::TooManyAttempts => StatusCode::TOO_MANY_REQUESTS,
            AccountError::NoSuchAccount | AccountError::NoSuchApp => StatusCode::NOT_FOUND,
            AccountError::NotSaved(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn offset(&self) -> Option<u64> {
        match self {
            Self::WrongOffset(offset) => Some(*offset),
            _ => None,
        }
    }

    fn clashes(&self) -> Vec<String> {
        match self {
            Self::Clash(names) => names.clone(),
            _ => Vec::new(),
        }
    }
}

impl From<FileError> for BrowseError {
    fn from(error: FileError) -> Self {
        match error {
            FileError::BadName => Self::BadName,
            FileError::BadPath => Self::BadPath,
            FileError::OutsideDrive => Self::OutsideDrive,
            FileError::NotFound => Self::NotFound,
            FileError::InDiskImage => Self::InContainer,
            FileError::NotAFolder => Self::NotAFolder,
            FileError::Clash { names } => Self::Clash(names),
            FileError::IntoItself => Self::IntoItself,
            FileError::HoldsItem => Self::HoldsItem,
            FileError::Cancelled => Self::Cancelled,
            FileError::WrongOffset { offset } => Self::WrongOffset(offset),
            FileError::TooLong => Self::TooLong,
            FileError::NotComplete => Self::NotComplete,
            FileError::WrongHash => Self::WrongHash,
            FileError::Io(message) => Self::Unreadable(message),
        }
    }
}

impl From<ArchiveError> for BrowseError {
    fn from(error: ArchiveError) -> Self {
        match error {
            ArchiveError::NotFound => Self::NotFound,
            ArchiveError::NotAFolder => Self::NotAFolder,
            ArchiveError::NotAFile => Self::NotAFile,
            ArchiveError::Locked => Self::Locked,
            other => Self::Unopened(other.to_string()),
        }
    }
}

impl IntoResponse for BrowseError {
    fn into_response(self) -> Response {
        let body = ErrorBody {
            message: self.to_string(),
            clashes: self.clashes(),
            offset: self.offset(),
        };
        (self.status(), Json(body)).into_response()
    }
}
