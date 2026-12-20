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
    #[error("the network gave the name \"{0}\", and Sluice cannot use it for a folder")]
    BadNetworkName(String),
    #[error(
        "the name {0} already belongs to a person with a password. Sign in with that password, or ask the person who runs this server to remove that person: the files stay, and the next visit from the network opens them"
    )]
    HasPassword(String),
    #[error("the network signs this person in, so there is no password to change")]
    NoPassword,
    #[error(
        "an app name has 3 to 32 small letters, numbers or dashes, and starts and ends with a letter or a number"
    )]
    BadAppName,
    #[error("there is no app with this name")]
    NoSuchApp,
    #[error(
        "the folder Apps/{0} on this drive already has files. Rename or move that folder first, or choose another name"
    )]
    AppFolderInUse(String),
    #[error(
        "the name of a security group has 3 to 32 small letters, numbers or dashes, and starts and ends with a letter or a number"
    )]
    BadGroupName,
    #[error("there is no security group with the name {0}")]
    NoSuchGroup(String),
    #[error("these apps still use the security group {group}: {apps}. Take it off them first")]
    GroupInUse { group: String, apps: String },
    #[error(
        "the name of an admin key has 3 to 32 small letters, numbers or dashes, and starts and ends with a letter or a number"
    )]
    BadKeyName,
    #[error("there is no admin key with this name")]
    NoSuchKey,
    #[error("the accounts cannot be saved: {0}")]
    NotSaved(String),
}
