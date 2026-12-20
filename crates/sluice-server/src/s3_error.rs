use std::error::Error;
use std::iter::successors;

use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};

use crate::{BrowseError, S3Xml};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum S3Error {
    #[error("The specified bucket does not exist.")]
    NoSuchBucket,
    #[error("The specified key does not exist.")]
    NoSuchKey,
    #[error("Access Denied.")]
    AccessDenied,
    #[error("{0}")]
    InvalidArgument(String),
    #[error("This request is not supported by Sluice yet.")]
    NotImplemented,
    #[error("{0}")]
    InternalError(String),
    #[error("{0}")]
    InvalidRequest(String),
    #[error("{0}")]
    NameInUse(String),
    #[error("The Content-MD5 you specified did not match what we received.")]
    BadDigest,
    #[error("You did not provide the number of bytes specified by the Content-Length.")]
    IncompleteBody,
    #[error("The XML you provided was not well-formed.")]
    MalformedXml,
    #[error("The specified multipart upload does not exist.")]
    NoSuchUpload,
    #[error("One or more of the specified parts could not be found or did not match.")]
    InvalidPart,
    #[error("The list of parts was not in ascending order.")]
    InvalidPartOrder,
    #[error("This bucket is already yours.")]
    BucketAlreadyOwnedByYou,
    #[error("Your metadata headers exceed the maximum allowed metadata size.")]
    MetadataTooLarge,
    #[error("The drive is full.")]
    DriveFull,
    #[error("The drive of this app is not connected to the server now. Try again later.")]
    DriveAway,
    #[error("{0}")]
    AddressRefused(String),
    #[error("The access key does not exist. Ask the admin of this server for a key.")]
    InvalidAccessKeyId,
    #[error("The signature does not match. Check the secret key and the signing method.")]
    SignatureDoesNotMatch,
    #[error("The authorization of this request is not complete or not well-formed.")]
    BadAuthorization,
    #[error("The host header and every x-amz header of a request must be signed.")]
    UnsignedHeaders,
    #[error("The difference between the request time and the time of this server is too large.")]
    RequestTimeTooSkewed,
    #[error("{0}")]
    LinkEnded(&'static str),
    #[error("The body does not match x-amz-content-sha256.")]
    BodyHashMismatch,
    #[error("You must provide the Content-Length header.")]
    MissingContentLength,
    #[error("{0}")]
    TooLarge(String),
    #[error("{0}")]
    NoRoom(String),
}

impl S3Error {
    const XML: &'static str = "application/xml";

    pub fn code(&self) -> &'static str {
        match self {
            Self::NoSuchBucket => "NoSuchBucket",
            Self::NoSuchKey => "NoSuchKey",
            Self::AccessDenied => "AccessDenied",
            Self::InvalidArgument(_) => "InvalidArgument",
            Self::NotImplemented => "NotImplemented",
            Self::InternalError(_) => "InternalError",
            Self::InvalidRequest(_) => "InvalidRequest",
            Self::NameInUse(_) => "XSluiceNameInUse",
            Self::BadDigest => "BadDigest",
            Self::IncompleteBody => "IncompleteBody",
            Self::MalformedXml => "MalformedXML",
            Self::NoSuchUpload => "NoSuchUpload",
            Self::InvalidPart => "InvalidPart",
            Self::InvalidPartOrder => "InvalidPartOrder",
            Self::BucketAlreadyOwnedByYou => "BucketAlreadyOwnedByYou",
            Self::MetadataTooLarge => "MetadataTooLarge",
            Self::DriveFull => "XSluiceDriveFull",
            Self::DriveAway => "ServiceUnavailable",
            Self::InvalidAccessKeyId => "InvalidAccessKeyId",
            Self::SignatureDoesNotMatch => "SignatureDoesNotMatch",
            Self::BadAuthorization => "AuthorizationHeaderMalformed",
            Self::UnsignedHeaders | Self::LinkEnded(_) | Self::AddressRefused(_) => "AccessDenied",
            Self::RequestTimeTooSkewed => "RequestTimeTooSkewed",
            Self::BodyHashMismatch => "XAmzContentSHA256Mismatch",
            Self::MissingContentLength => "MissingContentLength",
            Self::TooLarge(_) => "EntityTooLarge",
            Self::NoRoom(_) => "QuotaExceeded",
        }
    }

    pub fn of_body(error: axum::Error, usual: Self) -> Self {
        let first: &(dyn Error + 'static) = &error;
        successors(Some(first), |error| Error::source(*error))
            .find_map(|error| error.downcast_ref::<Self>().cloned())
            .unwrap_or(usual)
    }

    fn status(&self) -> StatusCode {
        match self {
            Self::NoSuchBucket | Self::NoSuchKey | Self::NoSuchUpload => StatusCode::NOT_FOUND,
            Self::NameInUse(_) | Self::BucketAlreadyOwnedByYou => StatusCode::CONFLICT,
            Self::AccessDenied
            | Self::InvalidAccessKeyId
            | Self::SignatureDoesNotMatch
            | Self::UnsignedHeaders
            | Self::AddressRefused(_)
            | Self::RequestTimeTooSkewed
            | Self::LinkEnded(_)
            | Self::NoRoom(_) => StatusCode::FORBIDDEN,
            Self::MissingContentLength => StatusCode::LENGTH_REQUIRED,
            Self::DriveAway => StatusCode::SERVICE_UNAVAILABLE,
            Self::InvalidArgument(_)
            | Self::InvalidRequest(_)
            | Self::BadDigest
            | Self::IncompleteBody
            | Self::MalformedXml
            | Self::InvalidPart
            | Self::InvalidPartOrder
            | Self::BadAuthorization
            | Self::BodyHashMismatch
            | Self::TooLarge(_)
            | Self::MetadataTooLarge => StatusCode::BAD_REQUEST,
            Self::NotImplemented => StatusCode::NOT_IMPLEMENTED,
            Self::InternalError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::DriveFull => StatusCode::INSUFFICIENT_STORAGE,
        }
    }

    fn body(&self) -> String {
        let mut xml = S3Xml::document();
        xml.open("Error");
        xml.text("Code", self.code());
        xml.text("Message", &self.to_string());
        xml.close("Error");
        xml.finish()
    }
}

impl From<BrowseError> for S3Error {
    fn from(error: BrowseError) -> Self {
        match error {
            BrowseError::NotShared => Self::NoSuchBucket,
            BrowseError::NotFound | BrowseError::NotAFile | BrowseError::NotAFolder => {
                Self::NoSuchKey
            }
            BrowseError::BadPath | BrowseError::OutsideDrive => Self::NoSuchKey,
            BrowseError::ReadOnly => Self::AccessDenied,
            error @ BrowseError::TooLarge { .. } => Self::TooLarge(error.to_string()),
            BrowseError::NoRoom { used, limit } => Self::NoRoom(format!(
                "This app has no room left: {used} of {limit} are used."
            )),
            BrowseError::BadName => Self::InvalidArgument(String::from(
                "This key holds a name that cannot be used on a drive.",
            )),
            other => Self::InternalError(other.to_string()),
        }
    }
}

impl IntoResponse for S3Error {
    fn into_response(self) -> Response {
        let status = self.status();
        if status.is_server_error() {
            eprintln!("sluice-server: S3 request failed: {self}");
        }
        (status, [(CONTENT_TYPE, Self::XML)], self.body()).into_response()
    }
}

impl From<std::io::Error> for S3Error {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            std::io::ErrorKind::StorageFull => Self::DriveFull,
            _ => Self::InternalError(error.to_string()),
        }
    }
}

impl From<sluice_files::FileError> for S3Error {
    fn from(error: sluice_files::FileError) -> Self {
        Self::from(BrowseError::from(error))
    }
}
