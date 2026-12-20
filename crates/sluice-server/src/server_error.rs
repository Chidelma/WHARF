use std::io;
use std::net::IpAddr;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    #[error(
        "refusing to listen on {0}: use a loopback, private network or VPN address (inside a container, SLUICE_IN_CONTAINER=1 also allows 0.0.0.0 and [::])"
    )]
    PublicAddress(IpAddr),
    #[error("cannot read the settings file {path}: {source}")]
    ConfigRead { path: PathBuf, source: io::Error },
    #[error("the settings file {path} is not valid: {message}")]
    ConfigFormat { path: PathBuf, message: String },
    #[error(
        "\"{0}\" cannot be a bucket name: use 3 to 63 lower-case letters, digits, dots or hyphens, starting and ending with a letter or digit"
    )]
    BucketName(String),
    #[error("the settings file is not valid: {0}")]
    PeopleSource(&'static str),
    #[error(
        "{drive} is open for people in server.json, and the security group {group} keeps its files there (apps.json). A drive is for people or for apps, not both: close the drive for people or remove the group, then start Sluice again"
    )]
    MixedDrive { drive: PathBuf, group: String },
    #[error("{0}")]
    Io(#[from] io::Error),
}
