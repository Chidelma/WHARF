use serde::Deserialize;

use crate::{DeleteTarget, S3Error};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DeleteRequest {
    #[serde(rename = "Object", default)]
    pub objects: Vec<DeleteTarget>,
    #[serde(rename = "Quiet", default)]
    pub quiet: bool,
}

impl DeleteRequest {
    const MOST_KEYS: usize = 1000;

    pub fn parse(text: &str) -> Result<Self, S3Error> {
        let request: Self = quick_xml::de::from_str(text).map_err(|_| S3Error::MalformedXml)?;
        match request.objects.len() > Self::MOST_KEYS {
            true => Err(S3Error::MalformedXml),
            false => Ok(request),
        }
    }
}
