use std::collections::HashMap;
use std::time::{Duration, SystemTime};

use axum::response::Response;
use wharf_files::DriveRoot;

use crate::{
    AppPlace, CivilTime, MultipartStore, ObjectCall, S3Answers, S3Blocking, S3Error, S3Xml,
    SavedPart, UploadInfo,
};

pub struct S3UploadLists;

type Answer = Result<Response, S3Error>;

impl S3UploadLists {
    const PREFIX: &'static str = "prefix";
    const UPLOAD_ID: &'static str = "uploadId";
    const MOST: &'static str = "1000";
    const STANDARD: &'static str = "STANDARD";
    const NOT_TRUNCATED: &'static str = "false";

    pub async fn uploads(place: AppPlace, query: &HashMap<String, String>) -> Answer {
        let prefix = query.get(Self::PREFIX).cloned().unwrap_or_default();
        place.check_key(&prefix)?;
        let root = DriveRoot::open(&place.folder)?;
        let wanted = prefix.clone();
        let uploads = S3Blocking::run(move || {
            let all = MultipartStore::open(&root).uploads();
            Ok(Self::inside(all, &wanted))
        })
        .await?;
        Ok(S3Answers::xml(Self::uploads_xml(
            &place.bucket,
            &prefix,
            &uploads,
        )))
    }

    pub async fn parts(call: ObjectCall) -> Answer {
        let root = DriveRoot::open(&call.visit.place.folder)?;
        let (upload, key) = (call.text(Self::UPLOAD_ID), call.key.clone());
        let (asked, named) = (upload.clone(), key.clone());
        let parts = S3Blocking::run(move || {
            let store = MultipartStore::open(&root);
            Self::check_owner(&store.info(&asked)?, &named)?;
            store.parts(&asked)
        })
        .await?;
        Ok(S3Answers::xml(Self::parts_xml(
            &call.visit.place.bucket,
            &key,
            &upload,
            &parts,
        )))
    }

    fn inside(uploads: Vec<(String, UploadInfo)>, prefix: &str) -> Vec<(String, UploadInfo)> {
        uploads
            .into_iter()
            .filter(|(_, info)| info.key.starts_with(prefix))
            .collect()
    }

    fn check_owner(info: &UploadInfo, key: &str) -> Result<(), S3Error> {
        match info.key == key {
            true => Ok(()),
            false => Err(S3Error::NoSuchUpload),
        }
    }

    fn uploads_xml(bucket: &str, prefix: &str, uploads: &[(String, UploadInfo)]) -> String {
        let mut xml = S3Xml::document();
        xml.open_root("ListMultipartUploadsResult");
        xml.text("Bucket", bucket);
        xml.text("KeyMarker", "");
        xml.text("UploadIdMarker", "");
        xml.text("NextKeyMarker", "");
        xml.text("NextUploadIdMarker", "");
        xml.text("Prefix", prefix);
        xml.text("MaxUploads", Self::MOST);
        xml.text("IsTruncated", Self::NOT_TRUNCATED);
        for (id, info) in uploads {
            Self::write_upload(&mut xml, id, info);
        }
        xml.close("ListMultipartUploadsResult");
        xml.finish()
    }

    fn write_upload(xml: &mut S3Xml, id: &str, info: &UploadInfo) {
        let started = SystemTime::UNIX_EPOCH + Duration::from_secs(info.started);
        xml.open("Upload");
        xml.text("Key", &info.key);
        xml.text("UploadId", id);
        xml.text("Initiated", &CivilTime::of(started).iso());
        xml.text("StorageClass", Self::STANDARD);
        xml.close("Upload");
    }

    fn parts_xml(bucket: &str, key: &str, upload: &str, parts: &[SavedPart]) -> String {
        let last = parts.last().map_or(0, |part| part.number);
        let mut xml = S3Xml::document();
        xml.open_root("ListPartsResult");
        xml.text("Bucket", bucket);
        xml.text("Key", key);
        xml.text("UploadId", upload);
        xml.text("PartNumberMarker", "0");
        xml.text("NextPartNumberMarker", &last.to_string());
        xml.text("MaxParts", Self::MOST);
        xml.text("IsTruncated", Self::NOT_TRUNCATED);
        xml.text("StorageClass", Self::STANDARD);
        for part in parts {
            Self::write_part(&mut xml, part);
        }
        xml.close("ListPartsResult");
        xml.finish()
    }

    fn write_part(xml: &mut S3Xml, part: &SavedPart) {
        xml.open("Part");
        xml.text("PartNumber", &part.number.to_string());
        xml.text("LastModified", &CivilTime::of(part.modified).iso());
        xml.text("ETag", &part.etag);
        xml.text("Size", &part.size.to_string());
        xml.close("Part");
    }
}
