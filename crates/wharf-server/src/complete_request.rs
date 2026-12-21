use serde::Deserialize;

use crate::{CompletePart, S3Error};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CompleteRequest {
    #[serde(rename = "Part", default)]
    pub parts: Vec<CompletePart>,
}

impl CompleteRequest {
    pub fn parse(text: &str) -> Result<Self, S3Error> {
        quick_xml::de::from_str(text).map_err(|_| S3Error::MalformedXml)
    }
}
