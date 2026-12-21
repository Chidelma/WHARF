use std::time::SystemTime;

use crate::{CivilTime, S3Entry, S3KeyCode, S3ListQuery, S3Listing, S3Xml};

pub struct S3ListAnswer;

impl S3ListAnswer {
    const ROOT: &'static str = "ListBucketResult";

    pub fn xml(bucket: &str, query: &S3ListQuery, listing: &S3Listing) -> String {
        let mut xml = S3Xml::document();
        xml.open_root(Self::ROOT);
        xml.text("Name", bucket);
        xml.text("Prefix", &Self::coded(query, &query.prefix));
        Self::write_paging(&mut xml, query, listing);
        xml.text("MaxKeys", &query.most.to_string());
        Self::write_optional(&mut xml, "Delimiter", &Self::coded(query, &query.delimiter));
        xml.text("IsTruncated", &listing.truncated.to_string());
        Self::write_optional(&mut xml, "EncodingType", Self::encoding(query));
        Self::write_objects(&mut xml, query, listing);
        Self::write_prefixes(&mut xml, query, listing);
        xml.close(Self::ROOT);
        xml.finish()
    }

    fn write_paging(xml: &mut S3Xml, query: &S3ListQuery, listing: &S3Listing) {
        match query.version_two {
            true => Self::write_version_two(xml, query, listing),
            false => Self::write_version_one(xml, query, listing),
        }
    }

    fn write_version_two(xml: &mut S3Xml, query: &S3ListQuery, listing: &S3Listing) {
        xml.text("KeyCount", &listing.entries.len().to_string());
        Self::write_optional(xml, "ContinuationToken", &query.token);
        Self::write_optional(xml, "StartAfter", &Self::coded(query, &query.start_after));
        let next = S3KeyCode::token(&listing.last_key());
        Self::write_optional(
            xml,
            "NextContinuationToken",
            Self::when(listing.truncated, &next),
        );
    }

    fn write_version_one(xml: &mut S3Xml, query: &S3ListQuery, listing: &S3Listing) {
        xml.text("Marker", &Self::coded(query, &query.marker));
        let next = Self::coded(query, &listing.last_key());
        Self::write_optional(xml, "NextMarker", Self::when(listing.truncated, &next));
    }

    fn write_objects(xml: &mut S3Xml, query: &S3ListQuery, listing: &S3Listing) {
        for entry in &listing.entries {
            if let S3Entry::Object {
                key,
                size,
                modified,
                etag,
            } = entry
            {
                Self::write_object(xml, &Self::coded(query, key), *size, *modified, etag);
            }
        }
    }

    fn write_object(xml: &mut S3Xml, key: &str, size: u64, modified: SystemTime, etag: &str) {
        xml.open("Contents");
        xml.text("Key", key);
        xml.text("LastModified", &CivilTime::of(modified).iso());
        xml.text("ETag", etag);
        xml.text("Size", &size.to_string());
        xml.text("StorageClass", "STANDARD");
        xml.close("Contents");
    }

    fn write_prefixes(xml: &mut S3Xml, query: &S3ListQuery, listing: &S3Listing) {
        for entry in &listing.entries {
            if let S3Entry::Prefix(prefix) = entry {
                xml.open("CommonPrefixes");
                xml.text("Prefix", &Self::coded(query, prefix));
                xml.close("CommonPrefixes");
            }
        }
    }

    fn write_optional(xml: &mut S3Xml, tag: &str, value: &str) {
        if !value.is_empty() {
            xml.text(tag, value);
        }
    }

    fn when(condition: bool, value: &str) -> &str {
        match condition {
            true => value,
            false => "",
        }
    }

    fn encoding(query: &S3ListQuery) -> &'static str {
        match query.url_encoded {
            true => "url",
            false => "",
        }
    }

    fn coded(query: &S3ListQuery, text: &str) -> String {
        match query.url_encoded {
            true => S3KeyCode::url(text),
            false => text.to_string(),
        }
    }
}
