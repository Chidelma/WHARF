use thiserror::Error;

#[derive(Debug, Error)]
pub enum CliError {
    #[error("{0}")]
    Refused(String),
    #[error("{0}")]
    BadInput(String),
    #[error(
        "{0}. Give the file admin.key that is next to server.json with --admin-key-file, or set SLUICE_KEY_FILE"
    )]
    NoAccess(String),
    #[error("{0}")]
    NotFound(String),
    #[error("Sluice does not answer at {address}: {reason}")]
    NotReached { address: String, reason: String },
    #[error("the key file {path} cannot be written: {reason}")]
    KeyFile { path: String, reason: String },
}

impl CliError {
    const REFUSED: u8 = 1;
    const BAD_INPUT: u8 = 2;
    const NO_ACCESS: u8 = 3;
    const NOT_FOUND: u8 = 4;
    const NOT_REACHED: u8 = 5;
    const KEY_FILE: u8 = 6;

    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Refused(_) => Self::REFUSED,
            Self::BadInput(_) => Self::BAD_INPUT,
            Self::NoAccess(_) => Self::NO_ACCESS,
            Self::NotFound(_) => Self::NOT_FOUND,
            Self::NotReached { .. } => Self::NOT_REACHED,
            Self::KeyFile { .. } => Self::KEY_FILE,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Refused(_) => "refused",
            Self::BadInput(_) => "bad-input",
            Self::NoAccess(_) => "no-access",
            Self::NotFound(_) => "not-found",
            Self::NotReached { .. } => "not-reached",
            Self::KeyFile { .. } => "key-file",
        }
    }
}
