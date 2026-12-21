use std::collections::HashMap;

use crate::{S3Error, S3KeyCode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S3ListQuery {
    pub version_two: bool,
    pub prefix: String,
    pub delimiter: String,
    pub most: usize,
    pub after: String,
    pub start_after: String,
    pub marker: String,
    pub token: String,
    pub url_encoded: bool,
}

impl S3ListQuery {
    const MOST_KEYS: usize = 1000;
    const SEPARATOR: &'static str = "/";
    const URL: &'static str = "url";

    pub fn of(query: &HashMap<String, String>) -> Result<Self, S3Error> {
        let text = |name: &str| query.get(name).cloned().unwrap_or_default();
        let token = text("continuation-token");
        let version_two = text("list-type") == "2";
        let start_after = text("start-after");
        let marker = text("marker");
        let after = Self::after_of(version_two, &token, &start_after, &marker)?;
        Ok(Self {
            version_two,
            prefix: text("prefix"),
            delimiter: Self::delimiter_of(text("delimiter"))?,
            most: Self::most_of(query.get("max-keys"))?,
            after,
            start_after,
            marker,
            token,
            url_encoded: text("encoding-type") == Self::URL,
        })
    }

    pub fn rolled(&self) -> bool {
        self.delimiter == Self::SEPARATOR
    }

    fn after_of(
        version_two: bool,
        token: &str,
        start_after: &str,
        marker: &str,
    ) -> Result<String, S3Error> {
        match (version_two, token.is_empty()) {
            (true, false) => S3KeyCode::key_of_token(token).ok_or_else(|| {
                S3Error::InvalidArgument(String::from("The continuation token is not valid."))
            }),
            (true, true) => Ok(start_after.to_string()),
            (false, _) => Ok(marker.to_string()),
        }
    }

    fn delimiter_of(delimiter: String) -> Result<String, S3Error> {
        match delimiter.is_empty() || delimiter == Self::SEPARATOR {
            true => Ok(delimiter),
            false => Err(S3Error::NotImplemented),
        }
    }

    fn most_of(text: Option<&String>) -> Result<usize, S3Error> {
        text.map(|value| value.parse::<usize>())
            .transpose()
            .map_err(|_| S3Error::InvalidArgument(String::from("max-keys must be a number.")))
            .map(|most| most.unwrap_or(Self::MOST_KEYS).min(Self::MOST_KEYS))
    }
}
