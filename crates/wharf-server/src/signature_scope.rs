use crate::S3Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureScope {
    pub access_key: String,
    pub date: String,
    region: String,
}

impl SignatureScope {
    const SERVICE: &'static str = "s3";
    const END: &'static str = "aws4_request";
    const SEPARATOR: char = '/';

    pub fn parse(credential: &str) -> Result<Self, S3Error> {
        let parts: Vec<&str> = credential.split(Self::SEPARATOR).collect();
        match parts.as_slice() {
            [access_key, date, region, Self::SERVICE, Self::END] => Ok(Self {
                access_key: access_key.to_string(),
                date: date.to_string(),
                region: region.to_string(),
            }),
            _ => Err(S3Error::BadAuthorization),
        }
    }

    pub fn steps(&self) -> [&str; 4] {
        [&self.date, &self.region, Self::SERVICE, Self::END]
    }

    pub fn text(&self) -> String {
        self.steps().join("/")
    }
}
