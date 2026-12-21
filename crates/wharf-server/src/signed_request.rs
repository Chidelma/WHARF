use axum::http::HeaderMap;
use axum::http::header::HOST;
use axum::http::request::Parts;
use sha2::{Digest, Sha256};

use crate::{
    CanonicalRequest, ChunkSignature, CivilTime, PayloadKind, S3Error, SignatureClaim, SigningKey,
};

pub struct SignedRequest {
    claim: SignatureClaim,
    text: String,
    payload: PayloadKind,
}

impl SignedRequest {
    const MOST_SKEW_SECONDS: u64 = 15 * 60;
    const AMAZON_START: &'static str = "x-amz-";
    const LINK_ENDED: &'static str = "Request has expired";

    pub fn of(parts: &Parts) -> Result<Self, S3Error> {
        let claim = SignatureClaim::of(parts)?;
        Self::check_headers(&parts.headers, &claim.signed_headers)?;
        let payload = PayloadKind::parse(&claim.payload)?;
        let request = CanonicalRequest::text(parts, &claim.signed_headers, &claim.payload);
        let text = format!(
            "{}\n{}\n{}\n{}",
            SignatureClaim::METHOD,
            claim.time,
            claim.scope.text(),
            hex::encode(Sha256::digest(request.as_bytes()))
        );
        Ok(Self {
            claim,
            text,
            payload,
        })
    }

    pub fn access_key(&self) -> &str {
        &self.claim.scope.access_key
    }

    pub fn payload(&self) -> &PayloadKind {
        &self.payload
    }

    pub fn check(&self, secret: &str, now: u64) -> Result<Option<ChunkSignature>, S3Error> {
        let key = SigningKey::of(secret, &self.claim.scope);
        key.signs(&self.text, &self.claim.signature)
            .then_some(())
            .ok_or(S3Error::SignatureDoesNotMatch)?;
        self.check_time(now)?;
        Ok(self.payload.has_signed_chunks().then(|| ChunkSignature {
            key,
            time: self.claim.time.clone(),
            scope: self.claim.scope.text(),
            previous: self.claim.signature.clone(),
        }))
    }

    fn check_time(&self, now: u64) -> Result<(), S3Error> {
        let time = CivilTime::parse_compact(&self.claim.time)
            .filter(|_| self.claim.time.starts_with(&self.claim.scope.date))
            .ok_or(S3Error::BadAuthorization)?
            .seconds();
        match self.claim.lasts {
            Some(lasts) => Self::check_link(time, lasts, now),
            None => Self::check_skew(time.abs_diff(now)),
        }
    }

    fn check_link(time: u64, lasts: u64, now: u64) -> Result<(), S3Error> {
        let started = time <= now + Self::MOST_SKEW_SECONDS;
        let open = now <= time + lasts;
        (started && open)
            .then_some(())
            .ok_or(S3Error::LinkEnded(Self::LINK_ENDED))
    }

    fn check_skew(skew: u64) -> Result<(), S3Error> {
        match skew <= Self::MOST_SKEW_SECONDS {
            true => Ok(()),
            false => Err(S3Error::RequestTimeTooSkewed),
        }
    }

    fn check_headers(headers: &HeaderMap, signed: &[String]) -> Result<(), S3Error> {
        let mut needed = headers
            .keys()
            .map(|name| name.as_str())
            .filter(|name| name.starts_with(Self::AMAZON_START))
            .chain([HOST.as_str()]);
        needed
            .all(|name| signed.iter().any(|known| known == name))
            .then_some(())
            .ok_or(S3Error::UnsignedHeaders)
    }
}
