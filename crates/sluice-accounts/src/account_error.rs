#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AccountError {
    #[error(
        "a name has 1 to 32 letters or numbers, and may have spaces, dots, dashes and underscores between them"
    )]
    BadName,
    #[error("a password has at least 8 characters, and at most 128")]
    BadPassword,
    #[error("this name is already used, choose another one")]
    NameTaken,
    #[error("the name or the password is not right")]
    WrongPassword,
    #[error("too many wrong passwords, try again in one minute")]
    TooManyAttempts,
    #[error("there is no account with this name")]
    NoSuchAccount,
    #[error("the accounts cannot be saved: {0}")]
    NotSaved(String),
}
